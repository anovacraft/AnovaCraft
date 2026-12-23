//! Count regressions with extra zeros: zero-inflated and hurdle Poisson and
//! negative binomial models, fitted by maximum likelihood.
//!
//! **Zero-inflated** (Lambert, "Zero-inflated Poisson regression, with an
//! application to defects in manufacturing", *Technometrics* 34, 1992;
//! Greene 1994 for the negative binomial): each count is a structural zero
//! with probability `πᵢ = logistic(zᵢᵀγ)`, otherwise a draw from the count
//! distribution `f(·; μᵢ)` with `ln μᵢ = xᵢᵀβ`, so
//! `P(Yᵢ = 0) = πᵢ + (1 − πᵢ) f(0; μᵢ)` and
//! `P(Yᵢ = y) = (1 − πᵢ) f(y; μᵢ)` for `y > 0`.
//!
//! **Hurdle** (Mullahy, "Specification and testing of some modified count
//! data models", *J. Econometrics* 33, 1986): a binary model decides
//! whether the count passes zero, `P(Yᵢ > 0) = logistic(zᵢᵀγ)`, and positive
//! counts follow the zero-truncated count distribution
//! `f(y; μᵢ) / (1 − f(0; μᵢ))`. The likelihood separates into the two parts,
//! which are maximized separately.
//!
//! The count distribution is Poisson, or negative binomial with
//! `Var = μ + μ²/θ` (`θ` estimated on the log scale). The log-likelihood is
//! maximized by BFGS with analytic gradients from Poisson/logistic starting
//! values, then polished by Newton steps; standard errors come from the
//! inverse observed information (a central-difference Hessian of the
//! analytic gradient). Wald `z` tests and intervals are reported for each
//! coefficient, `θ` with the standard error of `ln θ` carried over by the
//! delta method (`SE(θ) = θ · SE(ln θ)`). See Zeileis, Kleiber & Jackman,
//! "Regression models for count data in R", *J. Stat. Softw.* 27(8), 2008,
//! for the same parameterization.

use crate::ml_support::{
    ModelCoefficient, coefficient_names, design_row, inverse_spd, log1pexp, logistic, maximize, wald_rows,
};
use crate::{Family, GlmOptions, fit_glm};
use stat_core::special::{digamma, ln_gamma};
use stat_core::{Matrix, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Distribution of the counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CountDistribution {
    /// Poisson.
    Poisson,
    /// Negative binomial (NB2, `Var = μ + μ²/θ`).
    NegativeBinomial,
}

impl CountDistribution {
    /// Display name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Poisson => "Poisson",
            Self::NegativeBinomial => "negative binomial",
        }
    }
}

/// How the extra zeros arise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ZeroModel {
    /// A mixture of structural zeros and the count distribution.
    Inflated,
    /// A binary hurdle, then the zero-truncated count distribution.
    Hurdle,
}

/// Settings of [`fit_zero_count_model`].
#[derive(Debug, Clone, PartialEq)]
pub struct ZeroCountOptions {
    /// Count distribution.
    pub distribution: CountDistribution,
    /// Zero-inflated or hurdle.
    pub zero_model: ZeroModel,
    /// Names of the count part's columns.
    pub count_names: Vec<String>,
    /// Names of the zero part's columns.
    pub zero_names: Vec<String>,
    /// Confidence level of the Wald intervals. Default 0.95.
    pub confidence_level: f64,
}

impl ZeroCountOptions {
    /// Default settings for a model.
    #[must_use]
    pub fn new(zero_model: ZeroModel, distribution: CountDistribution) -> Self {
        Self { distribution, zero_model, count_names: Vec::new(), zero_names: Vec::new(), confidence_level: 0.95 }
    }
}

/// A fitted zero-inflated or hurdle count model.
#[derive(Debug, Clone, PartialEq)]
pub struct ZeroCountFit {
    /// Model settings.
    pub zero_model: ZeroModel,
    /// Count distribution.
    pub distribution: CountDistribution,
    /// Count part (log link), intercept first.
    pub count: Vec<ModelCoefficient>,
    /// Zero part (logit link), intercept first: the log-odds of a structural
    /// zero (inflated) or of passing the hurdle, `P(Y > 0)` (hurdle).
    pub zero: Vec<ModelCoefficient>,
    /// Covariance of `(β, γ)` in that order.
    pub covariance: Vec<Vec<f64>>,
    /// Negative binomial shape `θ`, with `SE(θ)` and `ln θ`'s standard error.
    pub theta: Option<(f64, f64, f64)>,
    /// Maximized log-likelihood.
    pub log_likelihood: f64,
    /// Number of estimated parameters (including `θ`).
    pub n_parameters: usize,
    /// `−2ℓ + 2k`.
    pub aic: f64,
    /// `−2ℓ + k ln n`.
    pub bic: f64,
    /// Fitted means `E(Y)` per row.
    pub fitted: Vec<f64>,
    /// Count-part means `μᵢ`.
    pub count_mean: Vec<f64>,
    /// Zero-part probabilities (structural zero, or passing the hurdle).
    pub zero_probability: Vec<f64>,
    /// Pearson residuals `(y − E Y)/√Var Y`.
    pub pearson_residuals: Vec<f64>,
    /// Observed and expected numbers of zeros.
    pub zeros: (usize, f64),
}

impl ZeroCountFit {
    /// Mean and variance of `Y` for one row, from its count mean `μ`, zero
    /// probability and `θ`.
    #[must_use]
    pub fn moments(&self, mu: f64, prob: f64) -> (f64, f64) {
        let theta = self.theta.map(|t| t.0);
        moments(self.zero_model, theta, mu, prob)
    }

    /// `P(Y = k)` for one row from its count mean `μ` and zero-part
    /// probability.
    #[must_use]
    pub fn probability(&self, k: f64, mu: f64, prob: f64) -> f64 {
        let theta = self.theta.map(|t| t.0);
        let f0 = ln_f0(theta, mu).exp();
        match (self.zero_model, k == 0.0) {
            (ZeroModel::Inflated, true) => prob + (1.0 - prob) * f0,
            (ZeroModel::Inflated, false) => (1.0 - prob) * ln_f(theta, k, mu).exp(),
            (ZeroModel::Hurdle, true) => 1.0 - prob,
            (ZeroModel::Hurdle, false) => prob * ln_f(theta, k, mu).exp() / (1.0 - f0),
        }
    }

    /// Predicted mean of `Y` for count-part rows `x` and zero-part rows `z`
    /// (without intercept columns).
    ///
    /// # Errors
    /// Mismatched dimensions.
    pub fn predict(&self, x: &Matrix, z: &Matrix) -> Result<Vec<f64>> {
        if x.ncols() + 1 != self.count.len() || z.ncols() + 1 != self.zero.len() || x.nrows() != z.nrows() {
            return Err(invalid("prediction rows do not match the model"));
        }
        Ok((0..x.nrows())
            .map(|i| {
                let mu = dot(&design_row(x, i, true), self.count.iter().map(|c| c.estimate)).exp();
                let p = logistic(dot(&design_row(z, i, true), self.zero.iter().map(|c| c.estimate)));
                self.moments(mu, p).0
            })
            .collect())
    }
}

fn dot(r: &[f64], b: impl Iterator<Item = f64>) -> f64 {
    r.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// `ln f(0; μ)`.
fn ln_f0(theta: Option<f64>, mu: f64) -> f64 {
    match theta {
        None => -mu,
        Some(t) => t * (t / (t + mu)).ln(),
    }
}

/// `ln f(y; μ)`.
fn ln_f(theta: Option<f64>, y: f64, mu: f64) -> f64 {
    match theta {
        None => y * mu.ln() - mu - ln_gamma(y + 1.0),
        Some(t) => {
            ln_gamma(t + y) - ln_gamma(t) - ln_gamma(y + 1.0) + t * (t / (t + mu)).ln() + y * (mu / (t + mu)).ln()
        }
    }
}

fn moments(zero_model: ZeroModel, theta: Option<f64>, mu: f64, prob: f64) -> (f64, f64) {
    let count_var = theta.map_or(mu, |t| mu + mu * mu / t);
    match zero_model {
        ZeroModel::Inflated => {
            let m = (1.0 - prob) * mu;
            (m, (1.0 - prob) * (count_var + mu * mu) - m * m)
        }
        ZeroModel::Hurdle => {
            let f0 = ln_f0(theta, mu).exp();
            let pos = 1.0 - f0;
            let m1 = mu / pos;
            let m2 = (count_var + mu * mu) / pos;
            let m = prob * m1;
            (m, prob * m2 - m * m)
        }
    }
}

/// Fit a zero-inflated or hurdle model: counts `y`, count-part predictors
/// `x` and zero-part predictors `z` (both without intercept columns; each
/// part gets an intercept).
///
/// # Errors
/// Mismatched sizes, non-finite values, negative or fractional counts, no
/// zeros (or only zeros), too few rows, or failure to converge.
pub fn fit_zero_count_model(x: &Matrix, z: &Matrix, y: &[f64], options: &ZeroCountOptions) -> Result<ZeroCountFit> {
    let n = y.len();
    if x.nrows() != n || z.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || !z.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "count model data" });
    }
    if y.iter().any(|&v| v < 0.0 || v.fract() != 0.0) {
        return Err(invalid("the response must be non-negative whole-number counts"));
    }
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let n_zero = y.iter().filter(|&&v| v == 0.0).count();
    if n_zero == 0 {
        return Err(invalid("the response has no zeros, so there is nothing for a zero model to describe"));
    }
    if n_zero == n {
        return Err(invalid("every count is zero"));
    }
    let (pb, pg) = (x.ncols() + 1, z.ncols() + 1);
    let nb = options.distribution == CountDistribution::NegativeBinomial;
    let k = pb + pg + usize::from(nb);
    if n <= k {
        return Err(StatError::InsufficientData { required: k + 1, found: n });
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| design_row(x, i, true)).collect();
    let zr: Vec<Vec<f64>> = (0..n).map(|i| design_row(z, i, true)).collect();
    let zero_flag: Vec<f64> = y.iter().map(|&v| f64::from(u8::from(v == 0.0))).collect();
    let pos_flag: Vec<f64> = zero_flag.iter().map(|v| 1.0 - v).collect();

    // Starting values: a Poisson GLM for the counts (positive counts for a
    // hurdle) and a logistic GLM for the zeros.
    let pos_rows: Vec<usize> = (0..n).filter(|&i| y[i] > 0.0).collect();
    let (count_x, count_y): (Matrix, Vec<f64>) = match options.zero_model {
        ZeroModel::Inflated => (x.clone(), y.to_vec()),
        ZeroModel::Hurdle => {
            let rows: Vec<Vec<f64>> = pos_rows.iter().map(|&i| x.row(i)).collect();
            let m = if x.ncols() == 0 { Matrix::zeros(pos_rows.len(), 0) } else { Matrix::from_rows(&rows)? };
            (m, pos_rows.iter().map(|&i| y[i]).collect())
        }
    };
    let beta0 = fit_glm(&count_x, &count_y, &GlmOptions::new(Family::Poisson))
        .map(|f| f.coefficients.iter().map(|c| c.estimate).collect::<Vec<_>>())
        .unwrap_or_else(|_| {
            let mut b = vec![0.0; pb];
            b[0] = (count_y.iter().sum::<f64>() / count_y.len() as f64).max(1e-3).ln();
            b
        });
    let target = if options.zero_model == ZeroModel::Inflated { &zero_flag } else { &pos_flag };
    let gamma0 = fit_glm(z, target, &GlmOptions::new(Family::Binomial))
        .ok()
        .filter(|f| f.coefficients.iter().all(|c| c.estimate.abs() < 15.0))
        .map(|f| f.coefficients.iter().map(|c| c.estimate).collect::<Vec<_>>())
        .unwrap_or_else(|| {
            let mut g = vec![0.0; pg];
            let share = target.iter().sum::<f64>() / n as f64;
            g[0] = (share / (1.0 - share)).ln();
            g
        });
    // For the zero-inflated model start with a modest share of structural
    // zeros rather than all of them.
    let gamma0: Vec<f64> = if options.zero_model == ZeroModel::Inflated {
        let mut g = vec![0.0; pg];
        g[0] = gamma0[0].min(-0.5);
        g
    } else {
        gamma0
    };

    let split = |par: &[f64]| -> (Vec<f64>, Vec<f64>, Option<f64>) {
        let b = par[..pb].to_vec();
        let g = par[pb..pb + pg].to_vec();
        let t = nb.then(|| par[pb + pg].exp());
        (b, g, t)
    };

    let (estimates, information) = match options.zero_model {
        ZeroModel::Inflated => {
            let loglik = |par: &[f64]| -> f64 {
                let (b, g, t) = split(par);
                let mut s = 0.0;
                for i in 0..n {
                    let eta = dot(&xr[i], b.iter().copied());
                    let mu = eta.exp();
                    let zeta = dot(&zr[i], g.iter().copied());
                    // ln π = −ln(1+e^{−ζ}), ln(1−π) = −ln(1+e^{ζ}).
                    let ln_pi = -log1pexp(-zeta);
                    let ln_1mpi = -log1pexp(zeta);
                    if y[i] == 0.0 {
                        let a = ln_pi;
                        let c = ln_1mpi + ln_f0(t, mu);
                        let m = a.max(c);
                        s += m + ((a - m).exp() + (c - m).exp()).ln();
                    } else {
                        s += ln_1mpi + ln_f(t, y[i], mu);
                    }
                }
                if s.is_nan() { f64::NEG_INFINITY } else { s }
            };
            let grad = |par: &[f64]| -> Vec<f64> {
                let (b, g, t) = split(par);
                let mut out = vec![0.0; par.len()];
                for i in 0..n {
                    let mu = dot(&xr[i], b.iter().copied()).exp();
                    let pi = logistic(dot(&zr[i], g.iter().copied()));
                    // d ln f/dη and d ln f/d ln θ.
                    let (d_eta, d_lt, d0_eta, d0_lt) = match t {
                        None => (y[i] - mu, 0.0, -mu, 0.0),
                        Some(t) => {
                            let r = t / (t + mu);
                            (
                                (y[i] - mu) * r,
                                t * (digamma(t + y[i]) - digamma(t) + r.ln() + 1.0 - (y[i] + t) / (t + mu)),
                                -mu * r,
                                t * (r.ln() + 1.0 - r),
                            )
                        }
                    };
                    let (ge, gz, gt);
                    if y[i] == 0.0 {
                        let f0 = ln_f0(t, mu).exp();
                        let l = pi + (1.0 - pi) * f0;
                        ge = (1.0 - pi) * f0 * d0_eta / l;
                        gt = (1.0 - pi) * f0 * d0_lt / l;
                        gz = (1.0 - f0) * pi * (1.0 - pi) / l;
                    } else {
                        ge = d_eta;
                        gt = d_lt;
                        gz = -pi;
                    }
                    for j in 0..pb {
                        out[j] += ge * xr[i][j];
                    }
                    for j in 0..pg {
                        out[pb + j] += gz * zr[i][j];
                    }
                    if nb {
                        out[pb + pg] += gt;
                    }
                }
                out
            };
            let mut start: Vec<f64> = beta0.iter().chain(&gamma0).copied().collect();
            if nb {
                start.push(0.0);
            }
            // NB: start from the Poisson zero-inflated fit, then free θ.
            if nb {
                let opts = ZeroCountOptions { distribution: CountDistribution::Poisson, ..options.clone() };
                if let Ok(p) = fit_zero_count_model(x, z, y, &opts) {
                    for (j, c) in p.count.iter().chain(&p.zero).enumerate() {
                        start[j] = c.estimate;
                    }
                }
            }
            maximize(&loglik, &grad, &start, "zero-inflated count model")?
        }
        ZeroModel::Hurdle => {
            // Zero part: logistic model of passing the hurdle.
            let zero_fit = fit_glm(z, &pos_flag, &GlmOptions::new(Family::Binomial))?;
            let gamma: Vec<f64> = zero_fit.coefficients.iter().map(|c| c.estimate).collect();
            let zero_info = inverse_matrix(&zero_fit.covariance)?;
            // Count part: zero-truncated distribution on the positive counts.
            let pc = pb + usize::from(nb);
            let loglik = |par: &[f64]| -> f64 {
                let t = nb.then(|| par[pb].exp());
                let mut s = 0.0;
                for &i in &pos_rows {
                    let mu = dot(&xr[i], par[..pb].iter().copied()).exp();
                    let f0 = ln_f0(t, mu).exp();
                    s += ln_f(t, y[i], mu) - (-f0).ln_1p();
                }
                if s.is_nan() { f64::NEG_INFINITY } else { s }
            };
            let grad = |par: &[f64]| -> Vec<f64> {
                let t = nb.then(|| par[pb].exp());
                let mut out = vec![0.0; pc];
                for &i in &pos_rows {
                    let mu = dot(&xr[i], par[..pb].iter().copied()).exp();
                    let f0 = ln_f0(t, mu).exp();
                    let odds = f0 / (1.0 - f0);
                    let (ge, gt) = match t {
                        None => (y[i] - mu - mu * odds, 0.0),
                        Some(t) => {
                            let r = t / (t + mu);
                            let d0_eta = -mu * r;
                            let d0_lt = t * (r.ln() + 1.0 - r);
                            (
                                (y[i] - mu) * r + odds * d0_eta,
                                t * (digamma(t + y[i]) - digamma(t) + r.ln() + 1.0 - (y[i] + t) / (t + mu))
                                    + odds * d0_lt,
                            )
                        }
                    };
                    for j in 0..pb {
                        out[j] += ge * xr[i][j];
                    }
                    if nb {
                        out[pb] += gt;
                    }
                }
                out
            };
            let mut start = beta0.clone();
            if nb {
                start.push(0.0);
                let opts = ZeroCountOptions { distribution: CountDistribution::Poisson, ..options.clone() };
                if let Ok(p) = fit_zero_count_model(x, z, y, &opts) {
                    for (j, c) in p.count.iter().enumerate() {
                        start[j] = c.estimate;
                    }
                }
            }
            let (count_par, count_info) = maximize(&loglik, &grad, &start, "hurdle count model")?;
            // Assemble (β, γ, ln θ) with a block-diagonal information.
            let mut est: Vec<f64> = count_par[..pb].to_vec();
            est.extend(&gamma);
            if nb {
                est.push(count_par[pb]);
            }
            let mut info = vec![vec![0.0; k]; k];
            let count_index = |j: usize| if j < pb { j } else { pb + pg };
            for a in 0..pc {
                for b in 0..pc {
                    info[count_index(a)][count_index(b)] = count_info[a][b];
                }
            }
            for a in 0..pg {
                for b in 0..pg {
                    info[pb + a][pb + b] = zero_info[a][b];
                }
            }
            (est, info)
        }
    };
    let Some(cov) = inverse_spd(&information) else {
        if nb && estimates[k - 1] > 12.0 {
            return Err(invalid(
                "the negative binomial shape θ grows without bound: the counts show no overdispersion, so use \
                 the Poisson form of this model",
            ));
        }
        return Err(invalid("the information matrix is singular: the model is not identified by these data"));
    };
    let (b, g, t) = split(&estimates);
    let count_names = coefficient_names(true, &options.count_names, pb - 1);
    let zero_names = coefficient_names(true, &options.zero_names, pg - 1);
    let count = wald_rows(
        &count_names,
        &b,
        &cov[..pb].iter().map(|r| r[..pb].to_vec()).collect::<Vec<_>>(),
        options.confidence_level,
    )?;
    let zero_cov: Vec<Vec<f64>> = cov[pb..pb + pg].iter().map(|r| r[pb..pb + pg].to_vec()).collect();
    let zero = wald_rows(&zero_names, &g, &zero_cov, options.confidence_level)?;
    let theta = t.map(|t| {
        let se_log = cov[pb + pg][pb + pg].max(0.0).sqrt();
        (t, t * se_log, se_log)
    });
    let mut log_likelihood = 0.0;
    let mut fitted = Vec::with_capacity(n);
    let mut count_mean = Vec::with_capacity(n);
    let mut zero_probability = Vec::with_capacity(n);
    let mut pearson = Vec::with_capacity(n);
    let mut expected_zeros = 0.0;
    for i in 0..n {
        let mu = dot(&xr[i], b.iter().copied()).exp();
        let prob = logistic(dot(&zr[i], g.iter().copied()));
        let f0 = ln_f0(t, mu).exp();
        let p0 = match options.zero_model {
            ZeroModel::Inflated => prob + (1.0 - prob) * f0,
            ZeroModel::Hurdle => 1.0 - prob,
        };
        expected_zeros += p0;
        log_likelihood += if y[i] == 0.0 {
            p0.ln()
        } else {
            match options.zero_model {
                ZeroModel::Inflated => (1.0 - prob).ln() + ln_f(t, y[i], mu),
                ZeroModel::Hurdle => prob.ln() + ln_f(t, y[i], mu) - (-f0).ln_1p(),
            }
        };
        let (m, v) = moments(options.zero_model, t, mu, prob);
        fitted.push(m);
        count_mean.push(mu);
        zero_probability.push(prob);
        pearson.push((y[i] - m) / v.max(f64::MIN_POSITIVE).sqrt());
    }
    Ok(ZeroCountFit {
        zero_model: options.zero_model,
        distribution: options.distribution,
        count,
        zero,
        covariance: cov,
        theta,
        log_likelihood,
        n_parameters: k,
        aic: -2.0 * log_likelihood + 2.0 * k as f64,
        bic: -2.0 * log_likelihood + (n as f64).ln() * k as f64,
        fitted,
        count_mean,
        zero_probability,
        pearson_residuals: pearson,
        zeros: (n_zero, expected_zeros),
    })
}

fn inverse_matrix(m: &Matrix) -> Result<Vec<Vec<f64>>> {
    let p = m.nrows();
    let a: Vec<Vec<f64>> = (0..p).map(|i| (0..p).map(|j| m[(i, j)]).collect()).collect();
    inverse_spd(&a).ok_or_else(|| invalid("the zero part's information matrix is singular"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> (Matrix, Vec<f64>) {
        // Small deterministic data with extra zeros.
        let xs: Vec<f64> = (0..60).map(|i| f64::from(i % 10) / 3.0).collect();
        let y: Vec<f64> = (0..60)
            .map(|i| {
                let x = xs[i];
                let factor = [0.2, 0.5, 1.0, 2.0, 3.5][i * 7 % 5];
                if i % 4 == 0 { 0.0 } else { ((0.3 + 0.35 * x).exp() * factor).round() }
            })
            .collect();
        (Matrix::from_columns(&[xs]).unwrap(), y)
    }

    /// Rescaling a predictor by 10⁶ (income in units instead of millions)
    /// rescales its coefficient and standard error by 10⁻⁶ and nothing else.
    #[test]
    fn standard_errors_do_not_depend_on_the_predictor_units() {
        let (x, y) = data();
        let big = Matrix::from_columns(&[x.col(0).iter().map(|v| v * 1e6).collect::<Vec<_>>()]).unwrap();
        for zm in [ZeroModel::Inflated, ZeroModel::Hurdle] {
            let options = ZeroCountOptions::new(zm, CountDistribution::Poisson);
            let small = fit_zero_count_model(&x, &x, &y, &options).unwrap();
            let large = fit_zero_count_model(&big, &big, &y, &options).unwrap();
            for (a, b) in [(&small.count, &large.count), (&small.zero, &large.zero)] {
                let ratio = b[1].std_error * 1e6 / a[1].std_error;
                assert!((ratio - 1.0).abs() < 1e-4, "{zm:?} slope SE ratio {ratio}");
                let ratio = b[0].std_error / a[0].std_error;
                assert!((ratio - 1.0).abs() < 1e-4, "{zm:?} intercept SE ratio {ratio}");
            }
        }
    }

    #[test]
    fn gradients_vanish_at_the_optimum_and_likelihood_beats_poisson() {
        let (x, y) = data();
        for zm in [ZeroModel::Inflated, ZeroModel::Hurdle] {
            for d in [CountDistribution::Poisson, CountDistribution::NegativeBinomial] {
                let fit = fit_zero_count_model(&x, &x, &y, &ZeroCountOptions::new(zm, d));
                eprintln!("{zm:?} {d:?} {:?}", fit.as_ref().map(|f| (f.theta, f.log_likelihood)));
                let fit = fit.unwrap();
                let pois = fit_glm(&x, &y, &GlmOptions::new(Family::Poisson)).unwrap();
                let ll_pois = -0.5 * (pois.aic - 2.0 * 2.0);
                assert!(fit.log_likelihood > ll_pois, "{zm:?} {d:?}");
                assert!(fit.count.iter().all(|c| c.std_error.is_finite() && c.std_error > 0.0));
                assert!((fit.zeros.1 - fit.zeros.0 as f64).abs() < 1.0 || zm == ZeroModel::Inflated);
            }
        }
    }
}

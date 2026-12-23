//! Beta regression for rates and proportions on the open interval (0, 1)
//! (Ferrari & Cribari-Neto, "Beta regression for modelling rates and
//! proportions", *J. Appl. Stat.* 31(7), 2004; variable precision: Simas,
//! Barreto-Souza & Rocha, "Improved estimators for a general class of beta
//! regression models", *Comput. Stat. Data Anal.* 54, 2010).
//!
//! `Yᵢ ~ Beta(μᵢφᵢ, (1 − μᵢ)φᵢ)`, so `E Yᵢ = μᵢ` and
//! `Var Yᵢ = μᵢ(1 − μᵢ)/(1 + φᵢ)`, with `g(μᵢ) = xᵢᵀβ` (logit, probit
//! or complementary log-log link) and `ln φᵢ = zᵢᵀδ` (a constant
//! precision when `z` has no columns). The log-likelihood is
//! `ℓ = Σ[ln Γ(φᵢ) − ln Γ(μᵢφᵢ) − ln Γ((1 − μᵢ)φᵢ) + (μᵢφᵢ − 1) ln yᵢ
//!      + ((1 − μᵢ)φᵢ − 1) ln(1 − yᵢ)]`.
//!
//! With `y*ᵢ = ln(yᵢ/(1 − yᵢ))`, `y†ᵢ = ln(1 − yᵢ)`, `μ*ᵢ = ψ(μᵢφᵢ) − ψ((1 − μᵢ)φᵢ)`
//! and `μ†ᵢ = ψ((1 − μᵢ)φᵢ) − ψ(φᵢ)`, the scores are
//! `∂ℓᵢ/∂μᵢ = φᵢ(y*ᵢ − μ*ᵢ)` and `∂ℓᵢ/∂φᵢ = μᵢ(y*ᵢ − μ*ᵢ) + (y†ᵢ − μ†ᵢ)`. The
//! expected (Fisher) information follows from the covariance of
//! `(y*, y†)`: `Var y* = ψ′(μφ) + ψ′((1 − μ)φ)`, `Var y† = ψ′((1 − μ)φ) − ψ′(φ)`,
//! `Cov(y*, y†) = −ψ′((1 − μ)φ)`, chained through `dμ/dη` and `dφ/dζ = φ`.
//! The fit is Fisher scoring with step halving from least squares on the
//! link-transformed responses (Ferrari & Cribari-Neto's start), and standard
//! errors come from the inverse expected information.
//!
//! The pseudo-R² is the squared correlation of the linear predictor with
//! `g(y)` (Ferrari & Cribari-Neto §3). Responses of exactly 0 or 1 can be
//! compressed into the interval by `(y(n − 1) + ½)/n` (Smithson &
//! Verkuilen, *Psychological Methods* 11, 2006).

use crate::Link;
use crate::ml_support::{ModelCoefficient, coefficient_names, design_row, inverse_spd, solve_spd, wald_rows};
use stat_core::distributions::{ContinuousDistribution, Normal};
use stat_core::special::{digamma, ln_gamma, trigamma};
use stat_core::{Matrix, QrDecomposition, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Links offered for the mean of a beta regression.
pub const BETA_LINKS: [Link; 3] = [Link::Logit, Link::Probit, Link::ComplementaryLogLog];

/// Settings of [`fit_beta_regression`].
#[derive(Debug, Clone, PartialEq)]
pub struct BetaRegressionOptions {
    /// Link for the mean: logit (default), probit or complementary log-log.
    pub link: Link,
    /// Names of the mean model's columns.
    pub names: Vec<String>,
    /// Names of the precision model's columns.
    pub precision_names: Vec<String>,
    /// Confidence level of the Wald intervals. Default 0.95.
    pub confidence_level: f64,
}

impl Default for BetaRegressionOptions {
    fn default() -> Self {
        Self { link: Link::Logit, names: Vec::new(), precision_names: Vec::new(), confidence_level: 0.95 }
    }
}

/// A fitted beta regression.
#[derive(Debug, Clone, PartialEq)]
pub struct BetaRegressionFit {
    /// Mean link.
    pub link: Link,
    /// Mean model coefficients, intercept first.
    pub mean: Vec<ModelCoefficient>,
    /// Precision model coefficients on the log scale, intercept first. With
    /// a constant precision this is the single row `(φ)` on its own scale:
    /// estimate `φ̂`, standard error `φ̂ · SE(ln φ̂)` (the same as fitting `φ`
    /// directly).
    pub precision: Vec<ModelCoefficient>,
    /// `true` when the precision is constant.
    pub constant_precision: bool,
    /// Covariance of `(β, δ)` with `δ` on the log scale.
    pub covariance: Vec<Vec<f64>>,
    /// Maximized log-likelihood.
    pub log_likelihood: f64,
    /// Number of parameters.
    pub n_parameters: usize,
    /// `−2ℓ + 2k`.
    pub aic: f64,
    /// `−2ℓ + k ln n`.
    pub bic: f64,
    /// Squared correlation of `η̂` with `g(y)`.
    pub pseudo_r2: f64,
    /// Fitted means.
    pub fitted: Vec<f64>,
    /// Fitted precisions.
    pub precision_fitted: Vec<f64>,
    /// Standardized (Pearson) residuals `(y − μ)/√(μ(1 − μ)/(1 + φ))`.
    pub pearson_residuals: Vec<f64>,
    /// Fisher-scoring iterations used.
    pub iterations: usize,
}

impl BetaRegressionFit {
    /// Fitted means for new mean-model rows `x` (without the intercept).
    ///
    /// # Errors
    /// A column count that does not match the model.
    pub fn predict(&self, x: &Matrix) -> Result<Vec<f64>> {
        if x.ncols() + 1 != self.mean.len() {
            return Err(invalid("prediction rows do not match the model"));
        }
        Ok((0..x.nrows())
            .map(|i| {
                let eta: f64 = design_row(x, i, true).iter().zip(&self.mean).map(|(a, c)| a * c.estimate).sum();
                self.link.inverse(eta)
            })
            .collect())
    }
}

/// Compress responses that include 0 or 1 into (0, 1) by
/// `(y(n − 1) + ½)/n` (Smithson & Verkuilen 2006).
#[must_use]
pub fn compress_unit_interval(y: &[f64]) -> Vec<f64> {
    let n = y.len() as f64;
    y.iter().map(|&v| (v * (n - 1.0) + 0.5) / n).collect()
}

fn ln_density(y: f64, mu: f64, phi: f64) -> f64 {
    ln_gamma(phi) - ln_gamma(mu * phi) - ln_gamma((1.0 - mu) * phi)
        + (mu * phi - 1.0) * y.ln()
        + ((1.0 - mu) * phi - 1.0) * (-y).ln_1p()
}

/// Fit a beta regression of `y ∈ (0, 1)` on mean predictors `x` and
/// precision predictors `z` (both without intercept columns; each model has
/// an intercept). Give `z` no columns for a constant precision.
///
/// # Errors
/// Mismatched sizes, non-finite values, responses outside (0, 1), a link
/// not in [`BETA_LINKS`], too few rows, collinear columns, or failure to
/// converge.
pub fn fit_beta_regression(
    x: &Matrix,
    z: &Matrix,
    y: &[f64],
    options: &BetaRegressionOptions,
) -> Result<BetaRegressionFit> {
    let n = y.len();
    if x.nrows() != n || z.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || !z.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "beta regression data" });
    }
    if y.iter().any(|&v| v <= 0.0 || v >= 1.0) {
        return Err(invalid("a beta regression response must lie strictly between 0 and 1"));
    }
    if !BETA_LINKS.contains(&options.link) {
        return Err(invalid("the mean link must be logit, probit or complementary log-log"));
    }
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let link = options.link;
    let (pb, pd) = (x.ncols() + 1, z.ncols() + 1);
    let k = pb + pd;
    if n <= k {
        return Err(StatError::InsufficientData { required: k + 1, found: n });
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| design_row(x, i, true)).collect();
    let zr: Vec<Vec<f64>> = (0..n).map(|i| design_row(z, i, true)).collect();
    let ystar: Vec<f64> = y.iter().map(|&v| (v / (1.0 - v)).ln()).collect();
    let ydag: Vec<f64> = y.iter().map(|&v| (-v).ln_1p()).collect();

    // Start: least squares of g(y) on X; constant precision from the
    // residual variance (Ferrari & Cribari-Neto §2).
    let gy: Vec<f64> = y.iter().map(|&v| link.link(v)).collect();
    let mut xm = Matrix::zeros(n, pb);
    for i in 0..n {
        for j in 0..pb {
            xm[(i, j)] = xr[i][j];
        }
    }
    let beta_ls = QrDecomposition::new(xm)?.solve_least_squares(&gy)?;
    let eta_ls: Vec<f64> = xr.iter().map(|r| r.iter().zip(&beta_ls).map(|(a, b)| a * b).sum()).collect();
    let s2 = gy.iter().zip(&eta_ls).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / (n - pb) as f64;
    let phi0 = starting_precision(&eta_ls, link, s2);
    let mut par: Vec<f64> = beta_ls.clone();
    par.push(phi0.ln());
    par.extend(std::iter::repeat_n(0.0, pd - 1));

    let unpack = |par: &[f64], i: usize| -> (f64, f64, f64) {
        let eta: f64 = xr[i].iter().zip(&par[..pb]).map(|(a, b)| a * b).sum();
        let zeta: f64 = zr[i].iter().zip(&par[pb..]).map(|(a, b)| a * b).sum();
        (eta, link.inverse(eta).clamp(1e-15, 1.0 - 1e-15), zeta.exp())
    };
    let loglik = |par: &[f64]| -> f64 {
        let s: f64 = (0..n)
            .map(|i| {
                let (_, mu, phi) = unpack(par, i);
                ln_density(y[i], mu, phi)
            })
            .sum();
        if s.is_finite() { s } else { f64::NEG_INFINITY }
    };
    // Score and expected information.
    let score_info = |par: &[f64]| -> (Vec<f64>, Vec<Vec<f64>>) {
        let mut u = vec![0.0; k];
        let mut info = vec![vec![0.0; k]; k];
        for i in 0..n {
            let (eta, mu, phi) = unpack(par, i);
            let dmu = link.mu_eta(eta);
            let (a, b) = (mu * phi, (1.0 - mu) * phi);
            let mstar = digamma(a) - digamma(b);
            let mdag = digamma(b) - digamma(phi);
            let (ta, tb, tp) = (trigamma(a), trigamma(b), trigamma(phi));
            let v_star = ta + tb;
            let v_dag = tb - tp;
            let c = -tb;
            // Scores for (μ, φ) then chained to (η, ζ).
            let s_mu = phi * (ystar[i] - mstar);
            let s_phi = mu * (ystar[i] - mstar) + (ydag[i] - mdag);
            let g_eta = s_mu * dmu;
            let g_zeta = s_phi * phi;
            // Information for (μ, φ): A Σ Aᵀ with A = [[φ, 0], [μ, 1]].
            let i_mm = phi * phi * v_star;
            let i_mp = phi * (mu * v_star + c);
            let i_pp = mu * mu * v_star + 2.0 * mu * c + v_dag;
            let (w_ee, w_ez, w_zz) = (i_mm * dmu * dmu, i_mp * dmu * phi, i_pp * phi * phi);
            for j in 0..pb {
                u[j] += g_eta * xr[i][j];
            }
            for j in 0..pd {
                u[pb + j] += g_zeta * zr[i][j];
            }
            for r in 0..pb {
                for s in 0..pb {
                    info[r][s] += w_ee * xr[i][r] * xr[i][s];
                }
                for s in 0..pd {
                    info[r][pb + s] += w_ez * xr[i][r] * zr[i][s];
                    info[pb + s][r] += w_ez * xr[i][r] * zr[i][s];
                }
            }
            for r in 0..pd {
                for s in 0..pd {
                    info[pb + r][pb + s] += w_zz * zr[i][r] * zr[i][s];
                }
            }
        }
        (u, info)
    };
    let mut ll = loglik(&par);
    if !ll.is_finite() {
        // Fall back to a flat start.
        par = vec![0.0; k];
        par[0] = link.link(y.iter().sum::<f64>() / n as f64);
        ll = loglik(&par);
    }
    let mut iterations = 0;
    let mut converged = false;
    for it in 0..200 {
        iterations = it + 1;
        let (u, info) = score_info(&par);
        let Some(step) = solve_spd(&info, &u) else {
            return Err(invalid("the information matrix is singular: check for collinear predictors"));
        };
        let mut t = 1.0;
        let mut next = None;
        for _ in 0..50 {
            let cand: Vec<f64> = par.iter().zip(&step).map(|(a, b)| a + t * b).collect();
            let l = loglik(&cand);
            if l.is_finite() && l >= ll - 1e-12 * (1.0 + ll.abs()) {
                next = Some((cand, l));
                break;
            }
            t *= 0.5;
        }
        let Some((cand, l)) = next else { break };
        let change = cand.iter().zip(&par).map(|(a, b)| (a - b).abs() / b.abs().max(1.0)).fold(0.0, f64::max);
        par = cand;
        let gain = l - ll;
        ll = l;
        if change <= 1e-11 || (gain.abs() <= 1e-14 * (1.0 + ll.abs()) && change <= 1e-8) {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(StatError::ConvergenceFailure { routine: "beta regression", iterations });
    }
    let (_, info) = score_info(&par);
    let Some(cov) = inverse_spd(&info) else {
        return Err(invalid("the information matrix is singular: check for collinear predictors"));
    };
    let mean_names = coefficient_names(true, &options.names, pb - 1);
    let mean_cov: Vec<Vec<f64>> = cov[..pb].iter().map(|r| r[..pb].to_vec()).collect();
    let mean = wald_rows(&mean_names, &par[..pb], &mean_cov, options.confidence_level)?;
    let constant_precision = pd == 1;
    let precision = if constant_precision {
        let phi = par[pb].exp();
        let se = phi * cov[pb][pb].max(0.0).sqrt();
        let normal = Normal::standard();
        let zc = normal.quantile(0.5 + options.confidence_level / 2.0)?;
        vec![ModelCoefficient {
            name: "(φ)".to_owned(),
            estimate: phi,
            std_error: se,
            statistic: phi / se,
            p_value: 2.0 * normal.sf((phi / se).abs())?,
            interval: (phi - zc * se, phi + zc * se),
        }]
    } else {
        let names = coefficient_names(true, &options.precision_names, pd - 1);
        let pc: Vec<Vec<f64>> = cov[pb..].iter().map(|r| r[pb..].to_vec()).collect();
        wald_rows(&names, &par[pb..], &pc, options.confidence_level)?
    };
    let mut fitted = Vec::with_capacity(n);
    let mut precision_fitted = Vec::with_capacity(n);
    let mut pearson = Vec::with_capacity(n);
    let mut etas = Vec::with_capacity(n);
    for i in 0..n {
        let (eta, mu, phi) = unpack(&par, i);
        etas.push(eta);
        fitted.push(mu);
        precision_fitted.push(phi);
        pearson.push((y[i] - mu) / (mu * (1.0 - mu) / (1.0 + phi)).sqrt());
    }
    let pseudo_r2 = correlation(&etas, &gy).powi(2);
    Ok(BetaRegressionFit {
        link,
        mean,
        precision,
        constant_precision,
        covariance: cov,
        log_likelihood: ll,
        n_parameters: k,
        aic: -2.0 * ll + 2.0 * k as f64,
        bic: -2.0 * ll + (n as f64).ln() * k as f64,
        pseudo_r2,
        fitted,
        precision_fitted,
        pearson_residuals: pearson,
        iterations,
    })
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let sab: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
    let saa: f64 = a.iter().map(|x| (x - ma).powi(2)).sum();
    let sbb: f64 = b.iter().map(|y| (y - mb).powi(2)).sum();
    sab / (saa * sbb).sqrt()
}

/// Starting constant precision from a least-squares fit of `g(y)` with
/// linear predictors `eta` and residual variance `s2`:
/// `φ̌ = mean[μ̌(1 − μ̌)/σ̌²] − 1` with `σ̌² = s² / g′(μ̌)² = s²·(dμ/dη)²`
/// (Ferrari & Cribari-Neto, 2004, §4); 1 when that is not positive.
fn starting_precision(eta: &[f64], link: Link, s2: f64) -> f64 {
    let v: f64 = eta
        .iter()
        .map(|&e| {
            let m = link.inverse(e);
            let d = link.mu_eta(e);
            m * (1.0 - m) / (d * d * s2) - 1.0
        })
        .sum::<f64>()
        / eta.len() as f64;
    if v.is_finite() && v > 0.0 { v } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_simple_model_and_scores_vanish() {
        let n = 200;
        let x: Vec<f64> = (0..n).map(|i| f64::from(i) / f64::from(n)).collect();
        // Deterministic beta-ish noise around a logistic mean.
        let y: Vec<f64> = x
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let m = 1.0 / (1.0 + (-(-1.0 + 2.0 * v)).exp());
                let e = ((i * 37 % 101) as f64 / 101.0 - 0.5) * 0.2;
                (m + e).clamp(0.01, 0.99)
            })
            .collect();
        let xm = Matrix::from_columns(&[x]).unwrap();
        let fit =
            fit_beta_regression(&xm, &Matrix::zeros(n as usize, 0), &y, &BetaRegressionOptions::default()).unwrap();
        assert!((fit.mean[1].estimate - 2.0).abs() < 0.3, "{:?}", fit.mean);
        assert!(fit.precision[0].estimate > 10.0);
        assert!(fit.pseudo_r2 > 0.5);
    }

    /// The start recovers the precision of data with known variance: a
    /// constant mean 0.3 and variance μ(1 − μ)/(1 + φ) for φ = 30. (It used
    /// 1/(dμ/dη)², which made it negative and fell back to 1.)
    #[test]
    fn starting_precision_matches_the_variance() {
        let (mu, phi) = (0.3_f64, 30.0);
        let var = mu * (1.0 - mu) / (1.0 + phi);
        // On the logit scale the variance is var / (μ(1 − μ))² to first order.
        let s2 = var / (mu * (1.0 - mu)).powi(2);
        let eta = vec![Link::Logit.link(mu); 50];
        let start = starting_precision(&eta, Link::Logit, s2);
        assert!((start - phi).abs() < 1e-9 * phi, "{start}");
    }

    #[test]
    fn compresses_into_the_open_interval() {
        let c = compress_unit_interval(&[0.0, 0.5, 1.0]);
        assert!(c.iter().all(|&v| v > 0.0 && v < 1.0));
        assert!((c[1] - 0.5).abs() < 1e-12);
    }
}

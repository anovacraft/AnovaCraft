//! Tweedie regression for non-negative responses with exact zeros and a
//! continuous positive part (insurance claims, rainfall, biomass): the
//! compound Poisson–gamma members of the Tweedie family, `1 < p < 2`
//! (Jørgensen, *The Theory of Dispersion Models*, 1997; Smyth & Jørgensen,
//! "Fitting Tweedie's compound Poisson model to insurance claims data",
//! *ASTIN Bulletin* 32, 2002).
//!
//! `E Y = μ`, `Var Y = φ μᵖ`, `ln μᵢ = xᵢᵀβ`. For fixed power `p` the
//! coefficients are the GLM solution by iteratively reweighted least
//! squares (working weights `μ^{2−p}`), independent of `φ`; the reported
//! dispersion is Pearson's `φ̂ = Σ(y − μ)²/μᵖ / (n − k)`, standard errors are
//! `√(φ̂ · diag (XᵀWX)⁻¹)` with `t` tests on `n − k` df, and the unit deviance
//! is `d(y, μ) = 2[y^{2−p}/((1−p)(2−p)) − yμ^{1−p}/(1−p) + μ^{2−p}/(2−p)]`
//! (McCullagh & Nelder, *Generalized Linear Models*, 2nd ed., §2.2).
//!
//! The density is the Poisson mixture of gammas: `N ~ Poisson(λ)`,
//! `λ = μ^{2−p}/(φ(2−p))`, each claim `Gamma(α, γ)` with `α = (2−p)/(p−1)`,
//! `γ = φ(p−1)μ^{p−1}`; `P(Y = 0) = e^{−λ}` and for `y > 0`
//! `f(y) = Σⱼ e^{−λ}λʲ/j! · y^{jα−1}e^{−y/γ}/(Γ(jα)γ^{jα})`, summed in log space
//! outward from its largest term until terms fall below `e^{−40}` of it
//! (Dunn & Smyth, "Series evaluation of Tweedie exponential dispersion model
//! densities", *Stat. Comput.* 15, 2005). With it the log-likelihood, the
//! maximum-likelihood `φ` and AIC are available, and the power can be
//! estimated by maximizing the profile likelihood over `p` (a grid on
//! [1.05, 1.95] refined by golden-section search, `φ` at its maximum for each `p`).

use crate::ml_support::{ModelCoefficient, coefficient_names, design_row};
use stat_core::distributions::{ContinuousDistribution, StudentsT};
use stat_core::special::ln_gamma;
use stat_core::{Matrix, QrDecomposition, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Settings of [`fit_tweedie`].
#[derive(Debug, Clone, PartialEq)]
pub struct TweedieOptions {
    /// Variance power in (1, 2); `None` estimates it by profile likelihood.
    pub power: Option<f64>,
    /// Column names.
    pub names: Vec<String>,
    /// Confidence level of the intervals. Default 0.95.
    pub confidence_level: f64,
}

impl Default for TweedieOptions {
    fn default() -> Self {
        Self { power: Some(1.5), names: Vec::new(), confidence_level: 0.95 }
    }
}

/// A fitted Tweedie regression (log link).
#[derive(Debug, Clone, PartialEq)]
pub struct TweedieFit {
    /// Variance power used.
    pub power: f64,
    /// `true` when the power was estimated.
    pub power_estimated: bool,
    /// Coefficients with `t` tests, intercept first.
    pub coefficients: Vec<ModelCoefficient>,
    /// Covariance `φ̂ (XᵀWX)⁻¹`.
    pub covariance: Vec<Vec<f64>>,
    /// Pearson dispersion.
    pub dispersion: f64,
    /// Maximum-likelihood dispersion (used for the log-likelihood).
    pub dispersion_ml: f64,
    /// Residual deviance.
    pub deviance: f64,
    /// Deviance of the intercept-only model.
    pub null_deviance: f64,
    /// Residual degrees of freedom.
    pub df_residual: usize,
    /// Log-likelihood at `φ̂_ML`.
    pub log_likelihood: f64,
    /// `−2ℓ + 2k` with `k` counting the coefficients, `φ` and an estimated `p`.
    pub aic: f64,
    /// `−2ℓ + k ln n`.
    pub bic: f64,
    /// Fitted means.
    pub fitted: Vec<f64>,
    /// Profile log-likelihood over the power grid (when estimated).
    pub profile: Vec<(f64, f64)>,
}

impl TweedieFit {
    /// Fitted means for new rows `x` (without the intercept).
    ///
    /// # Errors
    /// A column count that does not match the model.
    pub fn predict(&self, x: &Matrix) -> Result<Vec<f64>> {
        if x.ncols() + 1 != self.coefficients.len() {
            return Err(invalid("prediction rows do not match the model"));
        }
        Ok((0..x.nrows())
            .map(|i| {
                design_row(x, i, true).iter().zip(&self.coefficients).map(|(a, c)| a * c.estimate).sum::<f64>().exp()
            })
            .collect())
    }
}

/// Log density of the Tweedie distribution with `1 < p < 2`.
#[must_use]
pub fn tweedie_ln_density(y: f64, mu: f64, phi: f64, p: f64) -> f64 {
    let lambda = mu.powf(2.0 - p) / (phi * (2.0 - p));
    if y == 0.0 {
        return -lambda;
    }
    if y < 0.0 {
        return f64::NEG_INFINITY;
    }
    let alpha = (2.0 - p) / (p - 1.0);
    let gamma = phi * (p - 1.0) * mu.powf(p - 1.0);
    let (ln_l, ln_y, ln_g) = (lambda.ln(), y.ln(), gamma.ln());
    let term = |j: f64| -> f64 {
        -lambda + j * ln_l - ln_gamma(j + 1.0) + (j * alpha - 1.0) * ln_y
            - y / gamma
            - ln_gamma(j * alpha)
            - j * alpha * ln_g
    };
    // Largest term near j = y^{2−p}/(φ(2−p)). The series spans about
    // ±9√j₀ terms; beyond a million (φ tiny against y^{2−p}) the saddlepoint
    // density (Dunn & Smyth 2001, *J. Comput. Graph. Stat.* 10(4)) is exact
    // to O(φ) and is used instead. Summing there took millions of terms per
    // row, and above 2⁵³ the index stopped moving and the sum never ended.
    let j0 = (y.powf(2.0 - p) / (phi * (2.0 - p))).round().max(1.0);
    if j0 > 1e6 {
        return -0.5 * (2.0 * std::f64::consts::PI * phi * y.powf(p)).ln() - unit_deviance(y, mu, p) / (2.0 * phi);
    }
    // Log-sum-exp kept as it goes: the largest term and the sum relative to it.
    let t0 = term(j0);
    if !t0.is_finite() {
        return t0;
    }
    let mut sum = 1.0;
    let mut j = j0 + 1.0;
    loop {
        let t = term(j);
        sum += (t - t0).exp();
        if t < t0 - 40.0 || j > j0 + 1e6 {
            break;
        }
        j += 1.0;
    }
    let mut j = j0 - 1.0;
    while j >= 1.0 {
        let t = term(j);
        sum += (t - t0).exp();
        if t < t0 - 40.0 {
            break;
        }
        j -= 1.0;
    }
    t0 + sum.ln()
}

fn unit_deviance(y: f64, mu: f64, p: f64) -> f64 {
    let a = if y > 0.0 { y.powf(2.0 - p) / ((1.0 - p) * (2.0 - p)) } else { 0.0 };
    2.0 * (a - y * mu.powf(1.0 - p) / (1.0 - p) + mu.powf(2.0 - p) / (2.0 - p))
}

/// IRLS for the log link with variance `μᵖ`; returns `(β, μ, (XᵀWX)⁻¹)`.
fn irls(xr: &[Vec<f64>], y: &[f64], p: f64) -> Result<(Vec<f64>, Vec<f64>, Matrix)> {
    let (n, k) = (y.len(), xr[0].len());
    let ybar = y.iter().sum::<f64>() / n as f64;
    let mut mu: Vec<f64> = y.iter().map(|&v| (v + ybar) / 2.0 + 1e-8).collect();
    let mut eta: Vec<f64> = mu.iter().map(|m| m.ln()).collect();
    let mut dev_old = f64::INFINITY;
    let mut beta = vec![0.0; k];
    for _ in 0..200 {
        let mut wx = Matrix::zeros(n, k);
        let mut wz = vec![0.0; n];
        for i in 0..n {
            let w = mu[i].powf(2.0 - p).sqrt();
            for j in 0..k {
                wx[(i, j)] = w * xr[i][j];
            }
            wz[i] = w * (eta[i] + (y[i] - mu[i]) / mu[i]);
        }
        let qr = QrDecomposition::new(wx)?;
        let b = qr.solve_least_squares(&wz)?;
        // Step halving if the deviance grows or μ overflows.
        let mut t = 1.0;
        let mut accepted = false;
        for _ in 0..30 {
            let cand: Vec<f64> = if dev_old.is_finite() {
                beta.iter().zip(&b).map(|(o, nw)| o + t * (nw - o)).collect()
            } else {
                b.clone()
            };
            let e: Vec<f64> = xr.iter().map(|r| r.iter().zip(&cand).map(|(a, c)| a * c).sum()).collect();
            let m: Vec<f64> = e.iter().map(|v| v.exp()).collect();
            let dev: f64 = y.iter().zip(&m).map(|(&yi, &mi)| unit_deviance(yi, mi, p)).sum();
            if dev.is_finite() && (dev <= dev_old * (1.0 + 1e-12) || !dev_old.is_finite()) {
                let done = (dev_old - dev).abs() <= 1e-12 * (dev.abs() + 0.1);
                beta = cand;
                eta = e;
                mu = m;
                dev_old = dev;
                accepted = true;
                if done {
                    let mut wx = Matrix::zeros(n, k);
                    for i in 0..n {
                        let w = mu[i].powf(2.0 - p).sqrt();
                        for j in 0..k {
                            wx[(i, j)] = w * xr[i][j];
                        }
                    }
                    let inv = QrDecomposition::new(wx)?.inverse_gram()?;
                    return Ok((beta, mu, inv));
                }
                break;
            }
            t *= 0.5;
        }
        if !accepted {
            break;
        }
    }
    Err(StatError::ConvergenceFailure { routine: "Tweedie regression", iterations: 200 })
}

/// Maximum-likelihood dispersion for fixed means and power (golden-section
/// search on `ln φ` around the Pearson estimate), with the log-likelihood.
fn phi_ml(y: &[f64], mu: &[f64], p: f64, pearson: f64) -> (f64, f64) {
    let ll = |lphi: f64| -> f64 {
        let phi = lphi.exp();
        y.iter().zip(mu).map(|(&yi, &m)| tweedie_ln_density(yi, m, phi, p)).sum()
    };
    let center = pearson.max(1e-12).ln();
    let (mut a, mut b) = (center - 3.0, center + 3.0);
    // Widen the bracket if the maximum sits at an edge.
    for _ in 0..10 {
        let (fa, fc, fb) = (ll(a), ll(center), ll(b));
        if fa > fc {
            a -= 3.0;
        } else if fb > fc {
            b += 3.0;
        } else {
            break;
        }
    }
    let r = 0.5 * (5.0_f64.sqrt() - 1.0);
    let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
    let (mut fc, mut fd) = (ll(c), ll(d));
    // To 1e-7 in ln φ: the maximum is flat to first order, so golden-section
    // steps below about √ε cannot be resolved from rounding of the likelihood
    // (the former 1e-10 took about 15 more evaluations of the series per power).
    while b - a > 1e-7 {
        if fc > fd {
            b = d;
            d = c;
            fd = fc;
            c = b - r * (b - a);
            fc = ll(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + r * (b - a);
            fd = ll(d);
        }
    }
    let l = 0.5 * (a + b);
    (l.exp(), ll(l))
}

/// Fit `ln μ = Xβ` (plus an intercept) to non-negative `y` with
/// `Var Y = φμᵖ`.
///
/// # Errors
/// Mismatched sizes, non-finite or negative responses, all responses zero,
/// a power outside (1, 2), too few rows, collinear columns, or failure to
/// converge.
pub fn fit_tweedie(x: &Matrix, y: &[f64], options: &TweedieOptions) -> Result<TweedieFit> {
    let n = y.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "Tweedie regression data" });
    }
    if y.iter().any(|&v| v < 0.0) {
        return Err(invalid("a Tweedie response must be non-negative"));
    }
    if y.iter().all(|&v| v == 0.0) {
        return Err(invalid("every response is zero"));
    }
    if let Some(p) = options.power
        && !(p > 1.0 && p < 2.0)
    {
        return Err(invalid("the variance power must lie strictly between 1 and 2"));
    }
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let k = x.ncols() + 1;
    if n <= k {
        return Err(StatError::InsufficientData { required: k + 1, found: n });
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| design_row(x, i, true)).collect();
    crate::ml_support::check_full_rank(|i, j| xr[i][j], n, k)?;
    let pearson_of = |mu: &[f64], p: f64| -> f64 {
        y.iter().zip(mu).map(|(&yi, &m)| (yi - m).powi(2) / m.powf(p)).sum::<f64>() / (n - k) as f64
    };
    // A response fitted exactly leaves no dispersion to estimate (relative
    // noise below 10⁻¹² of the mean response).
    let ybar = y.iter().sum::<f64>() / n as f64;
    let dispersion_of = |mu: &[f64], p: f64| -> Result<f64> {
        let phi = pearson_of(mu, p);
        if phi > 1e-24 * ybar.powf(2.0 - p) {
            Ok(phi)
        } else {
            Err(invalid("the model fits the response exactly, so its dispersion cannot be estimated"))
        }
    };
    let profile_at = |p: f64| -> Result<f64> {
        let (_, mu, _) = irls(&xr, y, p)?;
        Ok(phi_ml(y, &mu, p, dispersion_of(&mu, p)?).1)
    };
    let mut profile = Vec::new();
    let power = match options.power {
        Some(p) => p,
        None => {
            for i in 0..=18 {
                let p = 1.05 + 0.05 * f64::from(i);
                profile.push((p, profile_at(p)?));
            }
            let best = profile.iter().enumerate().max_by(|a, b| a.1.1.total_cmp(&b.1.1)).map_or(9, |(i, _)| i);
            let lo = profile[best.saturating_sub(1)].0;
            let hi = profile[(best + 1).min(profile.len() - 1)].0;
            let (mut a, mut b) = (lo.max(1.001), hi.min(1.999));
            let r = 0.5 * (5.0_f64.sqrt() - 1.0);
            let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
            let (mut fc, mut fd) = (profile_at(c)?, profile_at(d)?);
            while b - a > 1e-6 {
                if fc > fd {
                    b = d;
                    d = c;
                    fd = fc;
                    c = b - r * (b - a);
                    fc = profile_at(c)?;
                } else {
                    a = c;
                    c = d;
                    fc = fd;
                    d = a + r * (b - a);
                    fd = profile_at(d)?;
                }
            }
            0.5 * (a + b)
        }
    };
    let (beta, mu, inv) = irls(&xr, y, power)?;
    let dispersion = dispersion_of(&mu, power)?;
    let (dispersion_ml, log_likelihood) = phi_ml(y, &mu, power, dispersion);
    let deviance: f64 = y.iter().zip(&mu).map(|(&yi, &m)| unit_deviance(yi, m, power)).sum();
    let null_deviance: f64 = y.iter().map(|&yi| unit_deviance(yi, ybar, power)).sum();
    let df = (n - k) as f64;
    let t = StudentsT::new(df)?;
    let tc = t.quantile(0.5 + options.confidence_level / 2.0)?;
    let names = coefficient_names(true, &options.names, k - 1);
    let covariance: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| dispersion * inv[(i, j)]).collect()).collect();
    let coefficients = names
        .into_iter()
        .enumerate()
        .map(|(j, name)| {
            let se = covariance[j][j].max(0.0).sqrt();
            let stat = beta[j] / se;
            Ok(ModelCoefficient {
                name,
                estimate: beta[j],
                std_error: se,
                statistic: stat,
                p_value: 2.0 * t.sf(stat.abs())?,
                interval: (beta[j] - tc * se, beta[j] + tc * se),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let n_par = k + 1 + usize::from(options.power.is_none());
    Ok(TweedieFit {
        power,
        power_estimated: options.power.is_none(),
        coefficients,
        covariance,
        dispersion,
        dispersion_ml,
        deviance,
        null_deviance,
        df_residual: n - k,
        log_likelihood,
        aic: -2.0 * log_likelihood + 2.0 * n_par as f64,
        bic: -2.0 * log_likelihood + (n as f64).ln() * n_par as f64,
        fitted: mu,
        profile,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_integrates_to_one() {
        let (mu, phi, p) = (2.0, 1.3, 1.4);
        let p0 = tweedie_ln_density(0.0, mu, phi, p).exp();
        // Trapezoid on a fine grid for the continuous part.
        let h = 1e-3;
        let mut s = 0.0;
        let mut y = h;
        while y < 60.0 {
            s += tweedie_ln_density(y, mu, phi, p).exp() * h;
            y += h;
        }
        assert!((p0 + s - 1.0).abs() < 2e-3, "{}", p0 + s);
    }

    /// A predictor that is another times 10⁶ (the same quantity in other
    /// units) is collinear, whatever the units; NB regression refuses it too.
    #[test]
    fn collinear_columns_are_refused_in_any_units() {
        let n = 30;
        let x1: Vec<f64> = (0..n).map(|i| f64::from(i) / 10.0).collect();
        let x = Matrix::from_columns(&[x1.clone(), x1.iter().map(|v| 1e6 * v).collect()]).unwrap();
        let y: Vec<f64> = (0..n).map(|i| if i % 4 == 0 { 0.0 } else { 1.0 + f64::from(i % 7) }).collect();
        let tweedie = fit_tweedie(&x, &y, &TweedieOptions { power: Some(1.5), ..TweedieOptions::default() });
        assert!(matches!(tweedie, Err(StatError::RankDeficient { rank: 2, columns: 3 })), "{tweedie:?}");
        let nb = crate::negative_binomial::fit_negative_binomial(&x, &y, &Default::default());
        assert!(matches!(nb, Err(StatError::RankDeficient { rank: 2, columns: 3 })), "{nb:?}");
        // Independent predictors in very different units still fit.
        let x = Matrix::from_columns(&[x1.clone(), x1.iter().map(|v| 1e6 * (v * v)).collect()]).unwrap();
        assert!(fit_tweedie(&x, &y, &TweedieOptions { power: Some(1.5), ..TweedieOptions::default() }).is_ok());
    }

    #[test]
    fn deviance_of_the_saturated_point_is_zero() {
        assert!(unit_deviance(3.0, 3.0, 1.6).abs() < 1e-12);
        assert!(unit_deviance(0.0, 2.0, 1.5) > 0.0);
    }

    /// Where the series grows long, the saddlepoint density takes over; the
    /// two agree where both apply, and the density stays quick (and finite)
    /// for a dispersion far below rounding, where the series never ended.
    #[test]
    fn small_dispersion_density_is_quick_and_continuous() {
        let (y, mu, p) = (5.0_f64, 4.8_f64, 1.5_f64);
        let saddle = |phi: f64| -0.5 * (2.0 * std::f64::consts::PI * phi * y.powf(p)).ln() - unit_deviance(y, mu, p) / (2.0 * phi);
        // j0 = y^{0.5} / (0.5 φ): 4.5·10⁵ here, summed.
        let phi = 1e-5;
        let series = tweedie_ln_density(y, mu, phi, p);
        assert!((series - saddle(phi)).abs() < 1e-4 * series.abs(), "{series} vs {}", saddle(phi));
        let started = std::time::Instant::now();
        for phi in [1e-9, 1e-12, 1e-20] {
            let d = tweedie_ln_density(y, mu, phi, p);
            assert!(d.is_finite() || d == f64::NEG_INFINITY, "{phi}: {d}");
            assert_eq!(d, saddle(phi));
        }
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }

    /// A response the model fits exactly has no dispersion: refused at once
    /// rather than shrinking it until the density sums never end.
    #[test]
    fn exact_fit_is_refused() {
        let x = Matrix::from_rows(&[vec![1.0], vec![2.0], vec![3.0], vec![4.0], vec![5.0]]).unwrap();
        let started = std::time::Instant::now();
        let e = fit_tweedie(&x, &[5.0; 5], &TweedieOptions::default()).unwrap_err().to_string();
        assert!(e.contains("fits the response exactly"), "{e}");
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }
}

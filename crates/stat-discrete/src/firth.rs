//! Firth's bias-reduced logistic regression (Firth, "Bias reduction of
//! maximum likelihood estimates", *Biometrika* 80, 1993), with penalized
//! likelihood-ratio tests and profile penalized-likelihood intervals
//! (Heinze & Schemper, "A solution to the problem of separation in logistic
//! regression", *Stat. Med.* 21, 2002).
//!
//! The estimate maximizes the penalized log-likelihood
//! `ℓ*(β) = ℓ(β) + ½ ln |I(β)|`, `I(β) = XᵀWX`, `W = diag πᵢ(1 − πᵢ)`, which
//! stays finite under complete or quasi-complete separation. Newton steps use
//! the modified score `U*(β) = Xᵀ(y − π + h ∘ (½ − π))`, where `hᵢ` are the
//! diagonal elements of `W^{½}X(XᵀWX)⁻¹XᵀW^{½}`, with `I(β)` as the
//! information; steps longer than 5 are shortened and steps that lower `ℓ*`
//! are halved. Standard errors come from the information of the equivalent
//! augmented data — each row split into the observed outcome with weight
//! `1 + hᵢ/2` and the other outcome with weight `hᵢ/2`, whose maximum
//! likelihood is the Firth estimate (Puhr, Heinze, Nold, Lusa & Geroldinger,
//! "Firth's logistic regression with rare events", *Stat. Med.* 36, 2017) —
//! `(Xᵀ W (1 + h) X)⁻¹`.
//!
//! A coefficient (or a set of them) is tested by maximizing `ℓ*` with it
//! fixed at zero — the penalty still computed from the full design — and
//! referring `2(ℓ*(β̂) − ℓ*(β̃))` to χ². The profile interval for `βⱼ` holds
//! the values `b` whose constrained maximum satisfies
//! `2(ℓ*(β̂) − ℓ*_j(b)) ≤ χ²₁(level)`, found by bisection on each side.

use crate::ml_support::{
    ModelCoefficient, coefficient_names, design_row, inverse_spd, ln_det_spd, logistic, solve_spd,
};
use stat_core::distributions::{ChiSquared, ContinuousDistribution};
use stat_core::{Matrix, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Settings of [`fit_firth_logistic`].
#[derive(Debug, Clone, PartialEq)]
pub struct FirthOptions {
    /// Column names.
    pub names: Vec<String>,
    /// Confidence level of the profile intervals. Default 0.95.
    pub confidence_level: f64,
    /// Compute profile penalized-likelihood intervals (else Wald). Default `true`.
    pub profile_intervals: bool,
}

impl Default for FirthOptions {
    fn default() -> Self {
        Self { names: Vec::new(), confidence_level: 0.95, profile_intervals: true }
    }
}

/// A fitted Firth logistic regression.
#[derive(Debug, Clone, PartialEq)]
pub struct FirthFit {
    /// Coefficients, intercept first: the statistic is the penalized
    /// likelihood-ratio χ² (1 df), the p-value its, and the interval the
    /// profile penalized-likelihood interval (or Wald, when profiles are off).
    pub coefficients: Vec<ModelCoefficient>,
    /// `(Xᵀ W (1 + h) X)⁻¹` at `β̂`.
    pub covariance: Vec<Vec<f64>>,
    /// Maximized penalized log-likelihood `ℓ*`.
    pub penalized_log_likelihood: f64,
    /// Unpenalized log-likelihood at `β̂`.
    pub log_likelihood: f64,
    /// Penalized likelihood-ratio test of all slopes (χ², df, p).
    pub whole_model: (f64, usize, f64),
    /// Fitted probabilities.
    pub fitted: Vec<f64>,
    /// Newton iterations used.
    pub iterations: usize,
    /// Whether the intervals are profile intervals.
    pub profile_intervals: bool,
}

impl FirthFit {
    /// Fitted probabilities for new rows `x` (without the intercept).
    ///
    /// # Errors
    /// A column count that does not match the model.
    pub fn predict(&self, x: &Matrix) -> Result<Vec<f64>> {
        if x.ncols() + 1 != self.coefficients.len() {
            return Err(invalid("prediction rows do not match the model"));
        }
        Ok((0..x.nrows())
            .map(|i| logistic(design_row(x, i, true).iter().zip(&self.coefficients).map(|(a, c)| a * c.estimate).sum()))
            .collect())
    }
}

/// The penalized problem on a fixed design.
pub(crate) struct Firth<'a> {
    xr: &'a [Vec<f64>],
    y: &'a [f64],
}

impl Firth<'_> {
    fn info(&self, beta: &[f64]) -> (Vec<f64>, Vec<Vec<f64>>) {
        let k = beta.len();
        let mut info = vec![vec![0.0; k]; k];
        let mut pi = Vec::with_capacity(self.y.len());
        for r in self.xr {
            let p = logistic(r.iter().zip(beta).map(|(a, b)| a * b).sum());
            let w = p * (1.0 - p);
            for a in 0..k {
                for b in 0..=a {
                    info[a][b] += w * r[a] * r[b];
                }
            }
            pi.push(p);
        }
        for a in 0..k {
            for b in 0..a {
                info[b][a] = info[a][b];
            }
        }
        (pi, info)
    }

    /// `Xᵀ W (1 + h) X`, the information of the augmented data.
    fn augmented_information(&self, beta: &[f64], info: &[Vec<f64>]) -> Result<Vec<Vec<f64>>> {
        let k = beta.len();
        let Some(inv) = inverse_spd(info) else {
            return Err(invalid("the information matrix is singular: check for collinear predictors"));
        };
        let mut out = vec![vec![0.0; k]; k];
        for r in self.xr {
            let p = logistic(r.iter().zip(beta).map(|(a, b)| a * b).sum());
            let w = p * (1.0 - p);
            let mut h = 0.0;
            for a in 0..k {
                for b in 0..k {
                    h += r[a] * inv[a][b] * r[b];
                }
            }
            let weight = w * (1.0 + w * h);
            for a in 0..k {
                for b in 0..k {
                    out[a][b] += weight * r[a] * r[b];
                }
            }
        }
        Ok(out)
    }

    fn penalized(&self, beta: &[f64]) -> f64 {
        let (pi, info) = self.info(beta);
        let ll: f64 = self
            .y
            .iter()
            .zip(&pi)
            .map(|(&y, &p)| if y > 0.5 { p.max(1e-300).ln() } else { (1.0 - p).max(1e-300).ln() })
            .sum();
        match ln_det_spd(&info) {
            Some(d) => ll + 0.5 * d,
            None => f64::NEG_INFINITY,
        }
    }

    /// Maximize `ℓ*` with the coefficients in `fixed` held at their values
    /// in `start`.
    fn fit(&self, start: &[f64], fixed: &[usize]) -> Result<(Vec<f64>, f64, usize)> {
        let k = start.len();
        let free: Vec<usize> = (0..k).filter(|j| !fixed.contains(j)).collect();
        let mut beta = start.to_vec();
        let mut obj = self.penalized(&beta);
        if free.is_empty() {
            return Ok((beta, obj, 0));
        }
        let mut previous: Option<Vec<f64>> = None;
        for it in 0..500 {
            let (pi, info) = self.info(&beta);
            let Some(inv) = inverse_spd(&info) else {
                return Err(invalid("the information matrix is singular: check for collinear predictors"));
            };
            // Modified score U* = Xᵀ(y − π + h(½ − π)).
            let mut u = vec![0.0; k];
            for (i, r) in self.xr.iter().enumerate() {
                let w = pi[i] * (1.0 - pi[i]);
                let mut h = 0.0;
                for a in 0..k {
                    for b in 0..k {
                        h += r[a] * inv[a][b] * r[b];
                    }
                }
                h *= w;
                let resid = self.y[i] - pi[i] + h * (0.5 - pi[i]);
                for a in 0..k {
                    u[a] += resid * r[a];
                }
            }
            let sub_info: Vec<Vec<f64>> = free.iter().map(|&a| free.iter().map(|&b| info[a][b]).collect()).collect();
            let sub_u: Vec<f64> = free.iter().map(|&a| u[a]).collect();
            let Some(mut step) = solve_spd(&sub_info, &sub_u) else {
                return Err(invalid("the information matrix is singular: check for collinear predictors"));
            };
            // The modified score's Jacobian is only approximately the
            // information; damp steps that reverse the previous one.
            if let Some(prev) = &previous
                && step.iter().zip(prev).map(|(a, b)| a * b).sum::<f64>() < 0.0
            {
                for v in &mut step {
                    *v *= 0.5;
                }
            }
            previous = Some(step.clone());
            let longest = step.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
            if longest > 5.0 {
                for v in &mut step {
                    *v *= 5.0 / longest;
                }
            }
            let mut t = 1.0;
            let mut next = None;
            for _ in 0..40 {
                let mut cand = beta.clone();
                for (s, &j) in step.iter().zip(&free) {
                    cand[j] += t * s;
                }
                let o = self.penalized(&cand);
                if o.is_finite() && o >= obj - 1e-12 * (1.0 + obj.abs()) {
                    next = Some((cand, o));
                    break;
                }
                t *= 0.5;
            }
            let Some((cand, o)) = next else { return Ok((beta, obj, it)) };
            let change = step.iter().map(|s| (t * s).abs()).fold(0.0, f64::max);
            let score = sub_u.iter().map(|v| v.abs()).fold(0.0, f64::max);
            beta = cand;
            obj = o;
            if (change <= 1e-10 && score <= 1e-6) || change <= 1e-13 || score <= 1e-10 {
                return Ok((beta, obj, it + 1));
            }
        }
        Err(StatError::ConvergenceFailure { routine: "Firth logistic regression", iterations: 500 })
    }
}

/// Fit Firth's logistic regression of a 0/1 response `y` on `x` (plus an
/// intercept).
///
/// # Errors
/// Mismatched sizes, non-finite values, responses other than 0 and 1, a
/// response with one value only, too few rows, collinear columns, or
/// failure to converge.
pub fn fit_firth_logistic(x: &Matrix, y: &[f64], options: &FirthOptions) -> Result<FirthFit> {
    let n = y.len();
    let k = check_data(x, y)?;
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| design_row(x, i, true)).collect();
    let problem = Firth { xr: &xr, y };
    let (beta, obj, iterations) = problem.fit(&vec![0.0; k], &[])?;
    let (pi, info) = problem.info(&beta);
    let augmented = problem.augmented_information(&beta, &info)?;
    let Some(cov) = inverse_spd(&augmented) else {
        return Err(invalid("the information matrix is singular: check for collinear predictors"));
    };
    let chi1 = ChiSquared::new(1.0)?;
    let crit = chi1.quantile(options.confidence_level)?;
    let names = coefficient_names(true, &options.names, k - 1);
    let mut coefficients = Vec::with_capacity(k);
    for j in 0..k {
        let se = cov[j][j].max(0.0).sqrt();
        let mut start = beta.clone();
        start[j] = 0.0;
        let (_, restricted, _) = problem.fit(&start, &[j])?;
        let chi = (2.0 * (obj - restricted)).max(0.0);
        let p = chi1.sf(chi)?;
        let interval = if options.profile_intervals {
            let side = |dir: f64| -> Result<f64> {
                // Find b on this side where the profile deviance reaches crit.
                let dev = |b: f64, warm: &mut Vec<f64>| -> Result<f64> {
                    warm[j] = b;
                    let (sol, o, _) = problem.fit(warm, &[j])?;
                    *warm = sol;
                    Ok(2.0 * (obj - o))
                };
                let mut warm = beta.clone();
                let mut inner = beta[j];
                let mut width = se.max(1e-3);
                let mut outer = beta[j] + dir * width;
                let mut d = dev(outer, &mut warm)?;
                let mut expansions = 0;
                while d < crit {
                    inner = outer;
                    width *= 2.0;
                    outer = beta[j] + dir * width;
                    d = dev(outer, &mut warm)?;
                    expansions += 1;
                    if expansions > 40 {
                        return Ok(dir * f64::INFINITY);
                    }
                }
                let mut warm = beta.clone();
                for _ in 0..60 {
                    let mid = 0.5 * (inner + outer);
                    if dev(mid, &mut warm)? < crit {
                        inner = mid;
                    } else {
                        outer = mid;
                    }
                    if (outer - inner).abs() <= 1e-9 * (1.0 + mid.abs()) {
                        break;
                    }
                }
                Ok(0.5 * (inner + outer))
            };
            (side(-1.0)?, side(1.0)?)
        } else {
            let z = stat_core::Normal::standard().quantile(0.5 + options.confidence_level / 2.0)?;
            (beta[j] - z * se, beta[j] + z * se)
        };
        coefficients.push(ModelCoefficient {
            name: names[j].clone(),
            estimate: beta[j],
            std_error: se,
            statistic: chi,
            p_value: p,
            interval,
        });
    }
    let whole_model = if k > 1 {
        let slopes: Vec<usize> = (1..k).collect();
        let mut start = beta.clone();
        for &j in &slopes {
            start[j] = 0.0;
        }
        let (_, restricted, _) = problem.fit(&start, &slopes)?;
        let chi = (2.0 * (obj - restricted)).max(0.0);
        (chi, k - 1, ChiSquared::new((k - 1) as f64)?.sf(chi)?)
    } else {
        (0.0, 0, 1.0)
    };
    let log_likelihood = y.iter().zip(&pi).map(|(&v, &p)| if v > 0.5 { p.ln() } else { (1.0 - p).ln() }).sum::<f64>();
    Ok(FirthFit {
        coefficients,
        covariance: cov,
        penalized_log_likelihood: obj,
        log_likelihood,
        whole_model,
        fitted: pi,
        iterations,
        profile_intervals: options.profile_intervals,
    })
}

/// The checks both entry points make: rows of `x` match `y`, finite values,
/// a 0/1 response taking both values, and at least as many rows as
/// coefficients. Returns the number of coefficients (with the intercept).
fn check_data(x: &Matrix, y: &[f64]) -> Result<usize> {
    let n = y.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "Firth logistic data" });
    }
    if y.iter().any(|&v| v != 0.0 && v != 1.0) {
        return Err(invalid("the response must be coded 0 and 1"));
    }
    let events = y.iter().filter(|&&v| v == 1.0).count();
    if events == 0 || events == n {
        return Err(invalid("the response takes only one value"));
    }
    let k = x.ncols() + 1;
    if n < k {
        return Err(StatError::InsufficientData { required: k, found: n });
    }
    Ok(k)
}

/// Penalized likelihood-ratio test that the coefficients at positions
/// `columns` (0 is the intercept) are all zero: `(χ², df, p)`.
///
/// # Errors
/// As [`fit_firth_logistic`].
pub fn firth_lr_test(x: &Matrix, y: &[f64], columns: &[usize]) -> Result<(f64, usize, f64)> {
    let n = y.len();
    let k = check_data(x, y)?;
    if columns.is_empty() || columns.iter().any(|&c| c >= k) {
        return Err(invalid("choose coefficients of the model to test"));
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| design_row(x, i, true)).collect();
    let problem = Firth { xr: &xr, y };
    let (beta, obj, _) = problem.fit(&vec![0.0; k], &[])?;
    let mut start = beta;
    for &c in columns {
        start[c] = 0.0;
    }
    let (_, restricted, _) = problem.fit(&start, columns)?;
    let chi = (2.0 * (obj - restricted)).max(0.0);
    Ok((chi, columns.len(), ChiSquared::new(columns.len() as f64)?.sf(chi)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test makes the same checks as the fit (a short `x` panicked).
    #[test]
    fn lr_test_checks_its_data() {
        let x = Matrix::from_columns(&[vec![1.0, 2.0, 3.0]]).unwrap();
        assert!(firth_lr_test(&x, &[0.0, 1.0, 0.0, 1.0], &[1]).is_err());
        assert!(firth_lr_test(&x, &[0.0, 2.0, 1.0], &[1]).is_err());
        assert!(firth_lr_test(&x, &[1.0, 1.0, 1.0], &[1]).is_err());
        assert!(firth_lr_test(&x, &[0.0, f64::NAN, 1.0], &[1]).is_err());
        assert!(firth_lr_test(&x, &[0.0, 1.0, 0.0], &[1]).is_ok());
    }

    #[test]
    fn finite_under_complete_separation() {
        let x = Matrix::from_columns(&[vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]]).unwrap();
        let y = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let fit = fit_firth_logistic(&x, &y, &FirthOptions::default()).unwrap();
        assert!(fit.coefficients[1].estimate.is_finite() && fit.coefficients[1].estimate > 0.0);
        assert!(fit.coefficients[1].interval.0 < fit.coefficients[1].estimate);
        assert!(fit.coefficients[1].interval.1 > fit.coefficients[1].estimate);
    }

    #[test]
    fn intercept_only_matches_closed_form() {
        // Firth's intercept-only estimate is logit((events + ½)/(n + 1)).
        let x = Matrix::zeros(10, 0);
        let y = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let fit = fit_firth_logistic(&x, &y, &FirthOptions::default()).unwrap();
        let expected = ((2.5_f64) / 8.5).ln();
        assert!((fit.coefficients[0].estimate - expected).abs() < 1e-9);
    }
}

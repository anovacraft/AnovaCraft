//! Robust linear regression by M-estimation (Huber, "Robust estimation of a
//! location parameter", *Ann. Math. Stat.* 35, 1964; Huber, *Robust
//! Statistics*, 1981, §7; Venables & Ripley, *Modern Applied Statistics with
//! S*, 4th ed., 2002, §6.5).
//!
//! `β̂` solves `Σ ψ((yᵢ − xᵢᵀβ)/s) xᵢ = 0` for
//! * Huber's `ψ(u) = max(−k, min(k, u))`, `k = 1.345` by default (95%
//!   efficiency at the normal), or
//! * Tukey's bisquare `ψ(u) = u(1 − (u/c)²)²` for `|u| < c`, else 0,
//!   `c = 4.685` by default (95% efficiency),
//!
//! by iteratively reweighted least squares with weights `w(u) = ψ(u)/u`,
//! re-estimating the scale each iteration as the median absolute residual
//! divided by 0.6745 (the MAD scale, consistent at the normal). Huber's fit
//! starts from least squares; the bisquare, whose objective is not convex,
//! starts from the Huber fit so that gross outliers already carry little
//! weight. Iteration stops when the residuals change by less than 10⁻¹²
//! relative to their size.
//!
//! **Standard errors** use Huber's (1981, §7.6) correction for the
//! estimated scale: with `uᵢ = rᵢ/s`, `m = mean ψ′(uᵢ)`,
//! `κ = 1 + p · var ψ′(uᵢ) / (n m²)` and `S = Σ (s ψ(uᵢ))² / (n − p)`,
//! `Cov β̂ = (κ √S / m)² (XᵀX)⁻¹`; `t` tests and intervals use `n − p` df.

use crate::quantile::RegressionCoefficient;
use stat_core::distributions::{ContinuousDistribution, StudentsT};
use stat_core::{Matrix, QrDecomposition, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// The ψ function of an M-estimator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RobustLoss {
    /// Huber's ψ with tuning constant `k`.
    Huber(f64),
    /// Tukey's bisquare with tuning constant `c`.
    Bisquare(f64),
}

impl RobustLoss {
    /// Huber with `k = 1.345`.
    pub const HUBER: Self = Self::Huber(1.345);
    /// Bisquare with `c = 4.685`.
    pub const BISQUARE: Self = Self::Bisquare(4.685);

    /// Display name.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Huber(k) => format!("Huber (k = {k})"),
            Self::Bisquare(c) => format!("Tukey bisquare (c = {c})"),
        }
    }

    /// Weight `ψ(u)/u`.
    #[must_use]
    pub fn weight(self, u: f64) -> f64 {
        match self {
            Self::Huber(k) => {
                if u.abs() <= k {
                    1.0
                } else {
                    k / u.abs()
                }
            }
            Self::Bisquare(c) => {
                if u.abs() < c {
                    (1.0 - (u / c).powi(2)).powi(2)
                } else {
                    0.0
                }
            }
        }
    }

    /// `ψ(u)`.
    #[must_use]
    pub fn psi(self, u: f64) -> f64 {
        u * self.weight(u)
    }

    /// `ψ′(u)`.
    #[must_use]
    pub fn psi_derivative(self, u: f64) -> f64 {
        match self {
            Self::Huber(k) => f64::from(u8::from(u.abs() <= k)),
            Self::Bisquare(c) => {
                if u.abs() < c {
                    let a = (u / c).powi(2);
                    (1.0 - a) * (1.0 - 5.0 * a)
                } else {
                    0.0
                }
            }
        }
    }
}

/// Settings of [`fit_robust_regression`].
#[derive(Debug, Clone, PartialEq)]
pub struct RobustRegressionOptions {
    /// The ψ function.
    pub loss: RobustLoss,
    /// Column names of `x`.
    pub names: Vec<String>,
    /// Confidence level of the intervals. Default 0.95.
    pub confidence_level: f64,
    /// Limit on the reweighting iterations. Default 500.
    pub max_iterations: usize,
}

impl Default for RobustRegressionOptions {
    fn default() -> Self {
        Self { loss: RobustLoss::HUBER, names: Vec::new(), confidence_level: 0.95, max_iterations: 500 }
    }
}

/// A fitted robust regression.
#[derive(Debug, Clone, PartialEq)]
pub struct RobustFit {
    /// The ψ function used.
    pub loss: RobustLoss,
    /// Coefficients, intercept first.
    pub coefficients: Vec<RegressionCoefficient>,
    /// Covariance of the coefficients.
    pub covariance: Vec<Vec<f64>>,
    /// Residual scale `s` (MAD).
    pub scale: f64,
    /// Final weights `ψ(uᵢ)/uᵢ` (0 = rejected, 1 = full weight).
    pub weights: Vec<f64>,
    /// Fitted values.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
    /// Residual degrees of freedom `n − p`.
    pub df_residual: usize,
    /// Reweighting iterations used.
    pub iterations: usize,
    /// Least-squares coefficients, for comparison.
    pub least_squares: Vec<f64>,
}

impl RobustFit {
    /// Fitted values for new rows `x` (without the intercept).
    ///
    /// # Errors
    /// A column count that does not match the model.
    pub fn predict(&self, x: &Matrix) -> Result<Vec<f64>> {
        if x.ncols() + 1 != self.coefficients.len() {
            return Err(invalid("prediction rows do not match the model"));
        }
        Ok((0..x.nrows())
            .map(|i| {
                self.coefficients[0].estimate
                    + (0..x.ncols()).map(|j| x[(i, j)] * self.coefficients[j + 1].estimate).sum::<f64>()
            })
            .collect())
    }
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

fn weighted_ls(xr: &[Vec<f64>], y: &[f64], w: &[f64]) -> Result<Vec<f64>> {
    let (n, p) = (y.len(), xr[0].len());
    let mut m = Matrix::zeros(n, p);
    let mut b = vec![0.0; n];
    for i in 0..n {
        let s = w[i].sqrt();
        for j in 0..p {
            m[(i, j)] = s * xr[i][j];
        }
        b[i] = s * y[i];
    }
    QrDecomposition::new(m)?.solve_least_squares(&b)
}

fn irls(
    xr: &[Vec<f64>],
    y: &[f64],
    loss: RobustLoss,
    start: &[f64],
    max_iter: usize,
) -> Result<(Vec<f64>, f64, usize)> {
    let n = y.len();
    let resid = |b: &[f64]| -> Vec<f64> {
        (0..n).map(|i| y[i] - xr[i].iter().zip(b).map(|(a, c)| a * c).sum::<f64>()).collect()
    };
    let mut beta = start.to_vec();
    let mut r = resid(&beta);
    let mut previous = f64::INFINITY;
    for it in 1..=max_iter {
        let scale = median(&mut r.iter().map(|v| v.abs()).collect::<Vec<_>>()) / 0.6745;
        if scale.is_nan() || scale <= 0.0 {
            return Err(invalid("more than half the residuals are zero, so the scale is zero"));
        }
        let w: Vec<f64> = r.iter().map(|&v| loss.weight(v / scale)).collect();
        if w.iter().filter(|&&v| v > 0.0).count() < xr[0].len() {
            return Err(invalid("too few observations keep any weight"));
        }
        beta = weighted_ls(xr, y, &w)?;
        let next = resid(&beta);
        let change = next.iter().zip(&r).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
        let size = r.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-20);
        r = next;
        let relative = change / size;
        // Rounding level of y − Xβ: about ε times the size of the terms.
        let terms = (0..n)
            .map(|i| (y[i].abs() + xr[i].iter().zip(&beta).map(|(a, c)| (a * c).abs()).sum::<f64>()).powi(2))
            .sum::<f64>()
            .sqrt();
        let at_rounding = change <= 64.0 * f64::EPSILON * terms;
        // Converged at 1e-12; or, once below 1e-8, when the change stops
        // shrinking: rounding in `y − Xβ` (about ε·|y| per row, magnified by
        // the design's conditioning) can sit above 1e-12 of the residuals for
        // responses far from zero, and the iterations then only stir it.
        let stalled = relative <= 1e-8 && (relative >= previous || it == max_iter);
        if relative <= 1e-12 || at_rounding || stalled {
            let scale = median(&mut r.iter().map(|v| v.abs()).collect::<Vec<_>>()) / 0.6745;
            return Ok((beta, scale, it));
        }
        previous = relative;
    }
    Err(StatError::ConvergenceFailure { routine: "robust regression", iterations: max_iter })
}

/// Fit a robust regression of `y` on `x` (plus an intercept).
///
/// # Errors
/// Mismatched sizes, non-finite values, a non-positive tuning constant, no
/// more rows than coefficients, collinear columns, a zero scale, or failure
/// to converge.
pub fn fit_robust_regression(x: &Matrix, y: &[f64], options: &RobustRegressionOptions) -> Result<RobustFit> {
    let n = y.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "robust regression data" });
    }
    let tuning = match options.loss {
        RobustLoss::Huber(k) => k,
        RobustLoss::Bisquare(c) => c,
    };
    if !(tuning > 0.0 && tuning.is_finite()) {
        return Err(invalid("the tuning constant must be positive"));
    }
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let q = x.ncols();
    let p = q + 1;
    if n <= p {
        return Err(StatError::InsufficientData { required: p + 1, found: n });
    }
    let xr: Vec<Vec<f64>> = (0..n).map(|i| std::iter::once(1.0).chain((0..q).map(|j| x[(i, j)])).collect()).collect();
    let least_squares = weighted_ls(&xr, y, &vec![1.0; n])?;
    let (start, mut iterations) = match options.loss {
        RobustLoss::Huber(_) => (least_squares.clone(), 0),
        RobustLoss::Bisquare(_) => {
            let (b, _, it) = irls(&xr, y, RobustLoss::HUBER, &least_squares, options.max_iterations)?;
            (b, it)
        }
    };
    let (beta, scale, it) = irls(&xr, y, options.loss, &start, options.max_iterations)?;
    iterations += it;
    let fitted: Vec<f64> = xr.iter().map(|r| r.iter().zip(&beta).map(|(a, b)| a * b).sum()).collect();
    let residuals: Vec<f64> = y.iter().zip(&fitted).map(|(a, b)| a - b).collect();
    let u: Vec<f64> = residuals.iter().map(|r| r / scale).collect();
    let weights: Vec<f64> = u.iter().map(|&v| options.loss.weight(v)).collect();
    let df = n - p;
    let s_sq = u.iter().map(|&v| (scale * options.loss.psi(v)).powi(2)).sum::<f64>() / df as f64;
    let d: Vec<f64> = u.iter().map(|&v| options.loss.psi_derivative(v)).collect();
    let m = d.iter().sum::<f64>() / n as f64;
    let var_d = d.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (n - 1) as f64;
    let kappa = 1.0 + p as f64 * var_d / (n as f64 * m * m);
    let factor = (kappa * s_sq.sqrt() / m).powi(2);
    let mut plain = Matrix::zeros(n, p);
    for i in 0..n {
        for j in 0..p {
            plain[(i, j)] = xr[i][j];
        }
    }
    let xtx_inv = QrDecomposition::new(plain)?.inverse_gram()?;
    let covariance: Vec<Vec<f64>> = (0..p).map(|a| (0..p).map(|b| factor * xtx_inv[(a, b)]).collect()).collect();
    let t = StudentsT::new(df as f64)?;
    let tc = t.quantile(0.5 + options.confidence_level / 2.0)?;
    let names: Vec<String> = std::iter::once("Intercept".to_owned())
        .chain((0..q).map(|j| options.names.get(j).cloned().unwrap_or_else(|| format!("x{}", j + 1))))
        .collect();
    let coefficients = names
        .into_iter()
        .enumerate()
        .map(|(j, name)| {
            let se = covariance[j][j].max(0.0).sqrt();
            let tv = beta[j] / se;
            Ok(RegressionCoefficient {
                name,
                estimate: beta[j],
                std_error: se,
                t: tv,
                p_value: if tv.is_finite() { 2.0 * t.sf(tv.abs())? } else { f64::NAN },
                interval: (beta[j] - tc * se, beta[j] + tc * se),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(RobustFit {
        loss: options.loss,
        coefficients,
        covariance,
        scale,
        weights,
        fitted,
        residuals,
        df_residual: df,
        iterations,
        least_squares,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use stat_core::rng::Rng;

    /// Precise data far from zero (years as x, responses near 10⁵ or 10⁶ with
    /// small t₃ errors) converge to rounding level, not to 1e-12 of the
    /// residuals; the fit must still be returned.
    #[test]
    fn converges_on_precise_data_far_from_zero() {
        let mut rng = Rng::new(20_261_221);
        let t3 = |rng: &mut Rng| rng.normal() / (rng.chi_square(3.0) / 3.0).sqrt();
        let cases: [(f64, f64, f64, f64); 5] = [
            (1990.0, 100.0, 3.0, 0.1),
            (1.0, 1.0, 33.0, 0.01),
            (0.0, 1e5, 2.0, 1.0),
            (0.0, 1e6, 2.0, 0.1),
            (0.0, 1e9, 2.0, 0.1),
        ];
        for (x0, a, slope, sd) in cases {
            for _ in 0..25 {
                let xs: Vec<f64> = (0..30).map(|i| x0 + f64::from(i)).collect();
                let y: Vec<f64> = xs.iter().map(|x| a + slope * (x - x0) + sd * t3(&mut rng)).collect();
                let x = Matrix::from_columns(&[xs]).unwrap();
                for loss in [RobustLoss::HUBER, RobustLoss::BISQUARE] {
                    let fit = fit_robust_regression(&x, &y, &RobustRegressionOptions { loss, ..Default::default() });
                    let fit = fit.unwrap_or_else(|e| panic!("{loss:?}, y near {a}: {e}"));
                    assert!((fit.coefficients[1].estimate - slope).abs() < 10.0 * sd, "{:?}", fit.coefficients);
                }
            }
        }
    }

    #[test]
    fn outlier_gets_down_weighted() {
        let xs: Vec<f64> = (0..20).map(f64::from).collect();
        let mut y: Vec<f64> = xs.iter().map(|x| 2.0 + 0.5 * x + 0.1 * (x * 1.7).sin()).collect();
        y[15] += 30.0;
        let x = Matrix::from_columns(&[xs]).unwrap();
        for loss in [RobustLoss::HUBER, RobustLoss::BISQUARE] {
            let fit = fit_robust_regression(&x, &y, &RobustRegressionOptions { loss, ..Default::default() }).unwrap();
            assert!((fit.coefficients[1].estimate - 0.5).abs() < 0.02, "{loss:?} {:?}", fit.coefficients);
            assert!(fit.weights[15] < 0.1);
        }
    }
}

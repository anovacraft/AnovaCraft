//! Small dense helpers shared by the maximum-likelihood regressions in this
//! crate (zero-inflated and hurdle counts, beta regression, Firth logistic):
//! symmetric solves and inverses by Cholesky factorization, a quasi-Newton
//! (BFGS) maximizer with backtracking line search followed by Newton steps
//! on a central-difference Hessian, and the coefficient table rows they
//! all report.
//!
//! BFGS follows Nocedal & Wright, *Numerical Optimization*, 2nd ed., 2006,
//! Algorithm 6.1 (inverse-Hessian update, Armijo backtracking); the Hessian
//! of an analytic gradient is differenced centrally with steps starting at
//! `h = 10⁻⁵·max(|θⱼ|, 1)` and quartered until two agree, and symmetrized.

use stat_core::distributions::{ContinuousDistribution, Normal};
use stat_core::{Result, StatError};

/// Lower Cholesky factor, or `None` when the matrix is not numerically
/// positive definite (the shared pivot test of [`stat_core::eigen::cholesky`],
/// relative to each diagonal element, so the variables' units do not matter).
pub(crate) fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    stat_core::eigen::cholesky(a)
}

/// Solve `A x = b` for symmetric positive-definite `A`.
pub(crate) fn solve_spd(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let l = cholesky(a)?;
    let p = b.len();
    let mut z = vec![0.0; p];
    for i in 0..p {
        z[i] = (b[i] - (0..i).map(|k| l[i][k] * z[k]).sum::<f64>()) / l[i][i];
    }
    let mut x = vec![0.0; p];
    for i in (0..p).rev() {
        x[i] = (z[i] - (i + 1..p).map(|k| l[k][i] * x[k]).sum::<f64>()) / l[i][i];
    }
    Some(x)
}

/// Inverse of a symmetric positive-definite matrix.
pub(crate) fn inverse_spd(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let p = a.len();
    let mut inv = vec![vec![0.0; p]; p];
    for j in 0..p {
        let mut e = vec![0.0; p];
        e[j] = 1.0;
        let col = solve_spd(a, &e)?;
        for i in 0..p {
            inv[i][j] = col[i];
        }
    }
    // Symmetrize against rounding.
    for i in 0..p {
        for j in 0..i {
            let m = 0.5 * (inv[i][j] + inv[j][i]);
            inv[i][j] = m;
            inv[j][i] = m;
        }
    }
    Some(inv)
}

/// `ln |A|` of a symmetric positive-definite matrix.
pub(crate) fn ln_det_spd(a: &[Vec<f64>]) -> Option<f64> {
    let l = cholesky(a)?;
    Some(2.0 * (0..a.len()).map(|i| l[i][i].ln()).sum::<f64>())
}

/// Column `j` of the Jacobian of `f` at `x` by central differences, starting
/// from step `step` and quartering it until two successive steps agree to
/// 1e-4 of the column's size (at most twelve times).
///
/// A step that is small for `θⱼ` can still be large for the model: a slope
/// on a predictor of size 10⁶ moves the linear predictor by `step·10⁶`, and
/// an exponential mean then makes the difference far too large. Checking the
/// step against its quarter finds the range where the difference is linear,
/// whatever the parameter's units. For ordinary data the first step passes
/// and its column is returned unchanged.
pub(crate) fn difference_column(f: &dyn Fn(&[f64]) -> Vec<f64>, x: &[f64], j: usize, step: f64) -> Vec<f64> {
    let mut xp = x.to_vec();
    let mut column = |h: f64| -> Vec<f64> {
        xp[j] = x[j] + h;
        let up = f(&xp);
        xp[j] = x[j] - h;
        let down = f(&xp);
        xp[j] = x[j];
        up.iter().zip(&down).map(|(u, d)| (u - d) / (2.0 * h)).collect()
    };
    let mut h = step;
    let mut current = column(h);
    // The column whose agreement with its quarter step was closest, in case
    // rounding noise keeps the two from ever agreeing to 1e-4.
    let mut best = (f64::INFINITY, current.clone());
    for _ in 0..12 {
        let finer = column(h / 4.0);
        let size = finer.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let gap = current.iter().zip(&finer).fold(0.0_f64, |m, (a, b)| m.max((a - b).abs()));
        if gap.is_finite() && gap <= 1e-4 * size {
            return current;
        }
        // Only once the two agree roughly (the linear range) can a gap that
        // stops shrinking be rounding; far outside it the gap may grow first.
        if gap.is_finite() && gap <= 1e-2 * size {
            if gap >= best.0 {
                // Shrinking no longer helps: rounding has taken over.
                return best.1;
            }
            best = (gap, current);
        }
        h /= 4.0;
        current = finer;
    }
    if best.0.is_finite() { best.1 } else { current }
}

/// Central-difference Hessian of an analytic gradient, symmetrized. Steps
/// start at `10⁻⁵·max(|θⱼ|, 1)` and shrink where needed
/// ([`difference_column`]).
pub(crate) fn numeric_hessian(grad: &dyn Fn(&[f64]) -> Vec<f64>, x: &[f64]) -> Vec<Vec<f64>> {
    let p = x.len();
    let mut h = vec![vec![0.0; p]; p];
    for j in 0..p {
        let column = difference_column(grad, x, j, 1e-5 * x[j].abs().max(1.0));
        for i in 0..p {
            h[i][j] = column[i];
        }
    }
    for i in 0..p {
        for j in 0..i {
            let m = 0.5 * (h[i][j] + h[j][i]);
            h[i][j] = m;
            h[j][i] = m;
        }
    }
    h
}

/// Maximize `f` (a log-likelihood; `−∞` or NaN outside its domain) with
/// analytic gradient `grad`, from `x0`: BFGS until the gradient is small,
/// then Newton steps on the differenced Hessian to polish the optimum.
/// Returns the maximizer and the observed information `−H` there.
///
/// # Errors
/// A start outside the domain, or no convergence.
pub(crate) fn maximize(
    f: &dyn Fn(&[f64]) -> f64,
    grad: &dyn Fn(&[f64]) -> Vec<f64>,
    x0: &[f64],
    routine: &'static str,
) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let p = x0.len();
    let mut x = x0.to_vec();
    let mut fx = f(&x);
    if !fx.is_finite() {
        return Err(StatError::InvalidArgument { message: format!("{routine}: the starting values are infeasible") });
    }
    let mut g = grad(&x);
    // Inverse Hessian approximation of −f, started at a scaled identity.
    let mut hinv: Vec<Vec<f64>> = (0..p).map(|i| (0..p).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    let gnorm = |g: &[f64]| g.iter().map(|v| v * v).sum::<f64>().sqrt();
    let mut first = true;
    for _ in 0..2000 {
        if gnorm(&g) <= 1e-8 * (1.0 + fx.abs()) {
            break;
        }
        // Ascent direction d = H⁻¹ g.
        let mut d: Vec<f64> = (0..p).map(|i| (0..p).map(|j| hinv[i][j] * g[j]).sum()).collect();
        let mut slope: f64 = d.iter().zip(&g).map(|(a, b)| a * b).sum();
        if slope.is_nan() || slope <= 0.0 {
            for (i, row) in hinv.iter_mut().enumerate() {
                for (j, v) in row.iter_mut().enumerate() {
                    *v = if i == j { 1.0 } else { 0.0 };
                }
            }
            d = g.clone();
            slope = d.iter().zip(&g).map(|(a, b)| a * b).sum();
        }
        if first {
            // Keep the first step modest.
            let scale = (1.0 / gnorm(&d)).min(1.0);
            for v in &mut d {
                *v *= scale;
            }
            slope *= scale;
            first = false;
        }
        let mut t = 1.0;
        let mut accepted = None;
        for _ in 0..60 {
            let xn: Vec<f64> = x.iter().zip(&d).map(|(a, b)| a + t * b).collect();
            let fnew = f(&xn);
            if fnew.is_finite() && fnew >= fx + 1e-4 * t * slope {
                accepted = Some((xn, fnew));
                break;
            }
            t *= 0.5;
        }
        let Some((xn, fnew)) = accepted else { break };
        let gn = grad(&xn);
        let s: Vec<f64> = xn.iter().zip(&x).map(|(a, b)| a - b).collect();
        // y for minimizing −f: −(gₙ − g).
        let yv: Vec<f64> = gn.iter().zip(&g).map(|(a, b)| b - a).collect();
        let sy: f64 = s.iter().zip(&yv).map(|(a, b)| a * b).sum();
        let improvement = fnew - fx;
        x = xn;
        fx = fnew;
        g = gn;
        if sy > 1e-12 {
            let hy: Vec<f64> = (0..p).map(|i| (0..p).map(|j| hinv[i][j] * yv[j]).sum()).collect();
            let yhy: f64 = yv.iter().zip(&hy).map(|(a, b)| a * b).sum();
            for i in 0..p {
                for j in 0..p {
                    hinv[i][j] += (sy + yhy) * s[i] * s[j] / (sy * sy) - (hy[i] * s[j] + s[i] * hy[j]) / sy;
                }
            }
        }
        if improvement.abs() <= 1e-15 * (1.0 + fx.abs()) && gnorm(&g) <= 1e-5 * (1.0 + fx.abs()) {
            break;
        }
    }
    // Newton polish on the differenced Hessian.
    let mut converged = false;
    for _ in 0..50 {
        let h = numeric_hessian(grad, &x);
        let info: Vec<Vec<f64>> = h.iter().map(|r| r.iter().map(|v| -v).collect()).collect();
        let Some(step) = solve_spd(&info, &g) else { break };
        let mut t = 1.0;
        let mut moved = false;
        for _ in 0..40 {
            let xn: Vec<f64> = x.iter().zip(&step).map(|(a, b)| a + t * b).collect();
            let fnew = f(&xn);
            if fnew.is_finite() && fnew >= fx - 1e-12 * (1.0 + fx.abs()) {
                x = xn;
                fx = fnew;
                g = grad(&x);
                moved = true;
                break;
            }
            t *= 0.5;
        }
        let size = step.iter().zip(&x).map(|(s, v)| (s / v.abs().max(1.0)).abs()).fold(0.0, f64::max);
        if !moved || size <= 1e-10 {
            converged = gnorm(&g) <= 1e-6 * (1.0 + fx.abs()) || size <= 1e-10;
            break;
        }
    }
    let h = numeric_hessian(grad, &x);
    let info: Vec<Vec<f64>> = h.iter().map(|r| r.iter().map(|v| -v).collect()).collect();
    if !converged && gnorm(&g) > 1e-4 * (1.0 + fx.abs()) {
        return Err(StatError::ConvergenceFailure { routine, iterations: 2000 });
    }
    Ok((x, info))
}

/// One estimated coefficient with a Wald test and interval.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelCoefficient {
    /// Name (`Intercept` first when present).
    pub name: String,
    /// Estimate.
    pub estimate: f64,
    /// Standard error.
    pub std_error: f64,
    /// Test statistic (`z`, or `t` where the model says so).
    pub statistic: f64,
    /// Two-sided p-value.
    pub p_value: f64,
    /// Confidence interval.
    pub interval: (f64, f64),
}

/// Wald `z` rows from estimates and their covariance.
pub(crate) fn wald_rows(
    names: &[String],
    estimates: &[f64],
    covariance: &[Vec<f64>],
    confidence_level: f64,
) -> Result<Vec<ModelCoefficient>> {
    let normal = Normal::standard();
    let z_crit = normal.quantile(0.5 + confidence_level / 2.0)?;
    names
        .iter()
        .enumerate()
        .map(|(j, name)| {
            let se = covariance[j][j].max(0.0).sqrt();
            let z = estimates[j] / se;
            Ok(ModelCoefficient {
                name: name.clone(),
                estimate: estimates[j],
                std_error: se,
                statistic: z,
                p_value: if z.is_finite() { 2.0 * normal.sf(z.abs())? } else { f64::NAN },
                interval: (estimates[j] - z_crit * se, estimates[j] + z_crit * se),
            })
        })
        .collect()
}

/// Coefficient names: `Intercept` (when present) then the given or default
/// column names.
pub(crate) fn coefficient_names(intercept: bool, names: &[String], q: usize) -> Vec<String> {
    intercept
        .then(|| "Intercept".to_owned())
        .into_iter()
        .chain((0..q).map(|j| names.get(j).cloned().unwrap_or_else(|| format!("x{}", j + 1))))
        .collect()
}

/// Refuse an `n × p` design (`design(i, j)`) whose columns are linearly
/// dependent to working precision. Each column is first scaled to unit
/// length, so the test does not depend on the predictors' units; a
/// column of zeros is dependent. Uses the pivoted QR's rank with its
/// default tolerance `max(n, p)·ε`.
///
/// # Errors
/// [`StatError::RankDeficient`] with the rank found.
pub(crate) fn check_full_rank(design: impl Fn(usize, usize) -> f64, n: usize, p: usize) -> Result<()> {
    let mut m = stat_core::Matrix::zeros(n, p);
    for j in 0..p {
        let column: Vec<f64> = (0..n).map(|i| design(i, j)).collect();
        let norm = column.iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm > 0.0 && norm.is_finite() {
            for (i, v) in column.iter().enumerate() {
                m[(i, j)] = v / norm;
            }
        }
    }
    let qr = stat_core::QrDecomposition::new(m)?;
    let rank = qr.rank(qr.default_rank_tolerance());
    if rank < p {
        return Err(StatError::RankDeficient { rank, columns: p });
    }
    Ok(())
}

/// Row `i` of the design with an optional leading intercept.
pub(crate) fn design_row(x: &stat_core::Matrix, i: usize, intercept: bool) -> Vec<f64> {
    let mut r = Vec::with_capacity(x.ncols() + 1);
    if intercept {
        r.push(1.0);
    }
    r.extend((0..x.ncols()).map(|j| x[(i, j)]));
    r
}

/// Logistic function, stable in both tails.
pub(crate) fn logistic(eta: f64) -> f64 {
    if eta >= 0.0 {
        1.0 / (1.0 + (-eta).exp())
    } else {
        let e = eta.exp();
        e / (1.0 + e)
    }
}

/// `ln(1 + eˣ)`, stable.
pub(crate) fn log1pexp(x: f64) -> f64 {
    if x > 35.0 {
        x
    } else if x < -35.0 {
        x.exp()
    } else {
        x.exp().ln_1p()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximizes_a_concave_quadratic() {
        let f = |x: &[f64]| -(x[0] - 1.0).powi(2) - 2.0 * (x[1] + 3.0).powi(2) - x[0] * x[1];
        let g = |x: &[f64]| vec![-2.0 * (x[0] - 1.0) - x[1], -4.0 * (x[1] + 3.0) - x[0]];
        let (x, info) = maximize(&f, &g, &[0.0, 0.0], "test").unwrap();
        // Solve 2(x0−1)+x1 = 0, 4(x1+3)+x0 = 0.
        let (x0, x1) = (20.0 / 7.0, -26.0 / 7.0);
        assert!((x[0] - x0).abs() < 1e-8 && (x[1] - x1).abs() < 1e-8, "{x:?}");
        assert!((info[0][0] - 2.0).abs() < 1e-6 && (info[1][1] - 4.0).abs() < 1e-6 && (info[0][1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn spd_inverse_round_trips() {
        let a = vec![vec![4.0, 1.0, 0.5], vec![1.0, 3.0, 0.2], vec![0.5, 0.2, 2.0]];
        let inv = inverse_spd(&a).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                let v: f64 = (0..3).map(|k| a[i][k] * inv[k][j]).sum();
                assert!((v - if i == j { 1.0 } else { 0.0 }).abs() < 1e-12);
            }
        }
        assert!(
            (ln_det_spd(&a).unwrap() - (4.0_f64 * (6.0 - 0.04) - 1.0 * (2.0 - 0.1) + 0.5 * (0.2 - 1.5)).ln()).abs()
                < 1e-12
        );
    }
}

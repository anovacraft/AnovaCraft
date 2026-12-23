//! Linear quantile regression (Koenker & Bassett, "Regression quantiles",
//! *Econometrica* 46, 1978): for `0 < τ < 1`, `β̂(τ)` minimizes
//! `Σ ρ_τ(yᵢ − xᵢᵀβ)` with the check function `ρ_τ(u) = u(τ − 1{u < 0})`.
//!
//! **Solution.** The problem is a linear program whose optimum is attained
//! at a *basic* solution that fits `p` observations exactly. The fit starts
//! from an iteratively reweighted least-squares approximation, takes the
//! `p` observations nearest it (linearly independent) as the first basis,
//! and then moves between basic solutions as in the simplex method of
//! Barrodale & Roberts ("An improved algorithm for discrete ℓ₁ linear
//! approximation", *SIAM J. Numer. Anal.* 10, 1973; Koenker, *Quantile
//! Regression*, 2005, §6.2): for each basic observation and each sign, the
//! directional derivative of the objective along the edge that frees that
//! observation is computed; the steepest descending edge is followed to the
//! minimum of the (convex, piecewise-linear) objective along it, a weighted
//! median of the breakpoints, where the observation reaching zero enters the
//! basis. When no edge descends, the subgradient optimality condition holds
//! and the solution is exact.
//!
//! **Standard errors** are the Hendricks–Koenker sandwich ("Hierarchical
//! spline models for conditional quantiles and the demand for
//! electricity", *JASA* 87, 1992; Koenker 2005, §3.4.2), which lets the
//! conditional density vary between observations ("nid"):
//! `V = τ(1 − τ) (XᵀFX)⁻¹ XᵀX (XᵀFX)⁻¹`, `F = diag fᵢ`,
//! `fᵢ = max(0, 2h / (xᵢᵀ(β̂(τ + h) − β̂(τ − h)) − ε))` with `ε = 2.2·10⁻¹⁶^{1/2}`
//! and the Hall–Sheather bandwidth
//! `h = n^{−1/3} z_{0.975}^{2/3} [1.5 φ(Φ⁻¹(τ))² / (2Φ⁻¹(τ)² + 1)]^{1/3}`
//! (halved until `τ ± h` lies in (0, 1)). Coefficients get `t` tests and
//! intervals on `n − p` df. The goodness of fit is Koenker & Machado's
//! `R¹(τ) = 1 − V̂(τ)/Ṽ(τ)` (*JASA* 94, 1999), `Ṽ` from the intercept-only fit.

use stat_core::distributions::{ContinuousDistribution, Normal, StudentsT};
use stat_core::{Matrix, QrDecomposition, Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Settings of [`fit_quantile_regression`].
#[derive(Debug, Clone, PartialEq)]
pub struct QuantileRegressionOptions {
    /// Column names of `x`.
    pub names: Vec<String>,
    /// Confidence level of the intervals. Default 0.95.
    pub confidence_level: f64,
}

impl Default for QuantileRegressionOptions {
    fn default() -> Self {
        Self { names: Vec::new(), confidence_level: 0.95 }
    }
}

/// One coefficient of a robust or quantile regression with its `t` test.
#[derive(Debug, Clone, PartialEq)]
pub struct RegressionCoefficient {
    /// Name (`Intercept` first).
    pub name: String,
    /// Estimate.
    pub estimate: f64,
    /// Standard error.
    pub std_error: f64,
    /// `t = estimate / std_error`.
    pub t: f64,
    /// Two-sided p-value on the residual df.
    pub p_value: f64,
    /// Confidence interval.
    pub interval: (f64, f64),
}

/// A fitted regression quantile.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantileFit {
    /// The quantile `τ`.
    pub tau: f64,
    /// Coefficients, intercept first.
    pub coefficients: Vec<RegressionCoefficient>,
    /// Sandwich covariance of the coefficients.
    pub covariance: Vec<Vec<f64>>,
    /// `Σ ρ_τ(rᵢ)` at the solution.
    pub objective: f64,
    /// The same for the intercept-only fit.
    pub null_objective: f64,
    /// Koenker–Machado `R¹(τ)`.
    pub pseudo_r1: f64,
    /// Fitted quantiles.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
    /// Hall–Sheather bandwidth used for the standard errors.
    pub bandwidth: f64,
    /// Residual degrees of freedom `n − p`.
    pub df_residual: usize,
    /// Notes (e.g. crossing quantiles at the bandwidth).
    pub warnings: Vec<String>,
}

impl QuantileFit {
    /// Fitted quantiles for new rows `x` (without the intercept).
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

fn check(u: f64, tau: f64) -> f64 {
    if u < 0.0 { (tau - 1.0) * u } else { tau * u }
}

/// Inverse of a small square matrix by Gauss–Jordan elimination with
/// partial pivoting; `None` when singular.
fn invert(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let p = a.len();
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut row = r.clone();
            row.extend((0..p).map(|j| if i == j { 1.0 } else { 0.0 }));
            row
        })
        .collect();
    let scale = a.iter().flatten().fold(0.0_f64, |s, v| s.max(v.abs())).max(f64::MIN_POSITIVE);
    for c in 0..p {
        let piv = (c..p).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[piv][c].abs() <= 1e-13 * scale {
            return None;
        }
        m.swap(c, piv);
        let d = m[c][c];
        for v in &mut m[c] {
            *v /= d;
        }
        for r in 0..p {
            if r != c {
                let f = m[r][c];
                if f != 0.0 {
                    for k in 0..2 * p {
                        m[r][k] -= f * m[c][k];
                    }
                }
            }
        }
    }
    Some(m.into_iter().map(|r| r[p..].to_vec()).collect())
}

/// Exact regression quantile of `y` on the rows `xr` (each including any
/// intercept column).
///
/// # Errors
/// A rank-deficient design or failure to reach the optimum.
pub fn regression_quantile(xr: &[Vec<f64>], y: &[f64], tau: f64) -> Result<Vec<f64>> {
    let n = y.len();
    let p = xr.first().map_or(0, Vec::len);
    if p == 0 || n < p {
        return Err(StatError::InsufficientData { required: p.max(1), found: n });
    }
    let scale = y.iter().fold(0.0_f64, |s, v| s.max(v.abs())).max(1.0);
    let zero_tol = 1e-11 * scale;
    // IRLS approximation for a good first basis.
    let lsq = |w: &[f64]| -> Result<Vec<f64>> {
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
    };
    let resid = |b: &[f64]| -> Vec<f64> {
        (0..n).map(|i| y[i] - xr[i].iter().zip(b).map(|(a, c)| a * c).sum::<f64>()).collect()
    };
    let mut beta = lsq(&vec![1.0; n])?;
    let spread = resid(&beta).iter().map(|r| r.abs()).sum::<f64>() / n as f64;
    for _ in 0..40 {
        let r = resid(&beta);
        let w: Vec<f64> = r
            .iter()
            .map(|&u| if u >= 0.0 { tau } else { 1.0 - tau } / u.abs().max(1e-6 * spread.max(1e-300)))
            .collect();
        match lsq(&w) {
            Ok(b) => beta = b,
            Err(_) => break,
        }
    }
    // First basis: nearest observations that are linearly independent.
    let r = resid(&beta);
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| r[a].abs().total_cmp(&r[b].abs()));
    let mut basis: Vec<usize> = Vec::with_capacity(p);
    let mut ortho: Vec<Vec<f64>> = Vec::new();
    for &i in &order {
        let mut v = xr[i].clone();
        let norm0 = v.iter().map(|a| a * a).sum::<f64>().sqrt();
        for q in &ortho {
            let d: f64 = v.iter().zip(q).map(|(a, b)| a * b).sum();
            for (a, b) in v.iter_mut().zip(q) {
                *a -= d * b;
            }
        }
        let norm = v.iter().map(|a| a * a).sum::<f64>().sqrt();
        if norm > 1e-9 * norm0.max(f64::MIN_POSITIVE) {
            for a in &mut v {
                *a /= norm;
            }
            ortho.push(v);
            basis.push(i);
            if basis.len() == p {
                break;
            }
        }
    }
    if basis.len() < p {
        return Err(invalid("the predictors are linearly dependent"));
    }
    let max_iter = 50 * n + 1000;
    for _ in 0..max_iter {
        let b_mat: Vec<Vec<f64>> = basis.iter().map(|&i| xr[i].clone()).collect();
        let Some(binv) = invert(&b_mat) else {
            return Err(invalid("the predictors are linearly dependent"));
        };
        let yb: Vec<f64> = basis.iter().map(|&i| y[i]).collect();
        let beta: Vec<f64> = (0..p).map(|r| (0..p).map(|c| binv[r][c] * yb[c]).sum()).collect();
        let mut r = resid(&beta);
        let mut in_basis = vec![false; n];
        for &i in &basis {
            in_basis[i] = true;
            r[i] = 0.0;
        }
        for v in r.iter_mut() {
            if v.abs() <= zero_tol {
                *v = 0.0;
            }
        }
        // Z = X B⁻¹: column j is xᵢᵀdⱼ with X_B dⱼ = eⱼ.
        let z: Vec<Vec<f64>> =
            xr.iter().map(|row| (0..p).map(|j| (0..p).map(|k| row[k] * binv[k][j]).sum()).collect()).collect();
        let rate_cost =
            |res: f64, v: f64| -> f64 { if res > 0.0 || (res == 0.0 && v > 0.0) { tau * v } else { -(1.0 - tau) * v } };
        // Best descending edge.
        let mut best: Option<(usize, f64, f64)> = None;
        for j in 0..p {
            for sigma in [1.0, -1.0] {
                // β + tσdⱼ: rᵢ changes at −σ zᵢⱼ; the freed basic residual at −σ.
                let mut d = rate_cost(0.0, -sigma);
                for i in 0..n {
                    if !in_basis[i] {
                        d += rate_cost(r[i], -sigma * z[i][j]);
                    }
                }
                if best.is_none_or(|(_, _, bd)| d < bd) {
                    best = Some((j, sigma, d));
                }
            }
        }
        let Some((j, sigma, slope0)) = best else { break };
        if slope0 >= -1e-12 * (n as f64) {
            return Ok(beta);
        }
        // Line search over the breakpoints.
        let mut breaks: Vec<(f64, f64, usize)> = Vec::new();
        for i in 0..n {
            if in_basis[i] {
                continue;
            }
            let v = -sigma * z[i][j];
            if r[i] != 0.0 && v != 0.0 && (r[i] > 0.0) != (v > 0.0) {
                breaks.push((-r[i] / v, v.abs(), i));
            }
        }
        breaks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut slope = slope0;
        let mut entering = None;
        for &(_, jump, i) in &breaks {
            slope += jump;
            if slope >= 0.0 {
                entering = Some(i);
                break;
            }
        }
        let Some(i) = entering else {
            return Err(invalid("the quantile regression is unbounded"));
        };
        basis[j] = i;
    }
    Err(StatError::ConvergenceFailure { routine: "quantile regression", iterations: max_iter })
}

/// Hall–Sheather bandwidth for quantile `tau` and `n` observations
/// (`α = 0.05`).
#[must_use]
pub fn hall_sheather_bandwidth(tau: f64, n: usize) -> f64 {
    let normal = Normal::standard();
    let x0 = normal.quantile(tau).unwrap_or(0.0);
    let f0 = normal.pdf(x0);
    let z = normal.quantile(0.975).unwrap_or(1.959_963_984_540_054);
    (n as f64).powf(-1.0 / 3.0) * z.powf(2.0 / 3.0) * ((1.5 * f0 * f0) / (2.0 * x0 * x0 + 1.0)).powf(1.0 / 3.0)
}

/// Fit the `tau` regression quantile of `y` on `x` (plus an intercept).
///
/// # Errors
/// Mismatched sizes, non-finite values, `tau` outside (0, 1), no more rows
/// than coefficients, or linearly dependent predictors.
pub fn fit_quantile_regression(
    x: &Matrix,
    y: &[f64],
    tau: f64,
    options: &QuantileRegressionOptions,
) -> Result<QuantileFit> {
    let n = y.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch {
            context: "response vs. design rows",
            expected: n,
            found: x.nrows(),
        });
    }
    if !x.is_finite() || y.iter().any(|v| !v.is_finite()) {
        return Err(StatError::NonFiniteInput { context: "quantile regression data" });
    }
    if !(tau > 0.0 && tau < 1.0) {
        return Err(invalid("the quantile must lie strictly between 0 and 1"));
    }
    if !(options.confidence_level > 0.0 && options.confidence_level < 1.0) {
        return Err(invalid("the confidence level must lie in (0, 1)"));
    }
    let q = x.ncols();
    let p = q + 1;
    if n <= p {
        return Err(StatError::InsufficientData { required: p + 1, found: n });
    }
    // Work with centred and scaled predictors, z = (x − m)/s: the fit is
    // equivariant under this change of coordinates, β = Aγ, and the simplex
    // and its rank tests then see unit-scale columns (raw columns such as
    // times in seconds, 1.6·10⁹ plus small steps, looked parallel to the
    // intercept).
    let centre: Vec<f64> = (0..q).map(|j| (0..n).map(|i| x[(i, j)]).sum::<f64>() / n as f64).collect();
    let spread: Vec<f64> = (0..q)
        .map(|j| {
            let s = (0..n).fold(0.0_f64, |a, i| a.max((x[(i, j)] - centre[j]).abs()));
            if s > 0.0 { s } else { 1.0 }
        })
        .collect();
    let zr: Vec<Vec<f64>> = (0..n)
        .map(|i| std::iter::once(1.0).chain((0..q).map(|j| (x[(i, j)] - centre[j]) / spread[j])).collect())
        .collect();
    // A maps γ (standardized) to β (original units).
    let mut a_map = vec![vec![0.0; p]; p];
    a_map[0][0] = 1.0;
    for j in 0..q {
        a_map[0][j + 1] = -centre[j] / spread[j];
        a_map[j + 1][j + 1] = 1.0 / spread[j];
    }
    let to_original = |g: &[f64]| -> Vec<f64> { (0..p).map(|r| (0..p).map(|c| a_map[r][c] * g[c]).sum()).collect() };
    let gamma = regression_quantile(&zr, y, tau)?;
    let beta = to_original(&gamma);
    let fitted: Vec<f64> = zr.iter().map(|r| r.iter().zip(&gamma).map(|(a, b)| a * b).sum()).collect();
    let residuals: Vec<f64> = y.iter().zip(&fitted).map(|(a, b)| a - b).collect();
    let objective: f64 = residuals.iter().map(|&u| check(u, tau)).sum();
    let ones: Vec<Vec<f64>> = vec![vec![1.0]; n];
    let b0 = regression_quantile(&ones, y, tau)?[0];
    let null_objective: f64 = y.iter().map(|&v| check(v - b0, tau)).sum();
    // Sandwich standard errors.
    let mut h = hall_sheather_bandwidth(tau, n);
    while tau - h <= 0.0 || tau + h >= 1.0 {
        h /= 2.0;
    }
    let hi = regression_quantile(&zr, y, tau + h)?;
    let lo = regression_quantile(&zr, y, tau - h)?;
    // The guard against dividing by zero is quantreg's √ε, scaled down for
    // responses below 1 in size, so that responses in small units (10⁻⁹)
    // are not all given density 0.
    let y_size = y.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    let eps = f64::EPSILON.sqrt() * y_size.clamp(f64::MIN_POSITIVE, 1.0);
    let mut warnings = Vec::new();
    let mut nonpositive = 0usize;
    let f: Vec<f64> = zr
        .iter()
        .map(|r| {
            let dy: f64 = r.iter().zip(hi.iter().zip(&lo)).map(|(a, (u, l))| a * (u - l)).sum();
            if dy <= 0.0 {
                nonpositive += 1;
            }
            (2.0 * h / (dy - eps)).max(0.0)
        })
        .collect();
    if nonpositive > 0 && nonpositive < n {
        warnings.push(format!(
            "{nonpositive} of {n} rows have crossing quantiles at τ ± h; their density estimates are set to zero"
        ));
    }
    let mut fx = Matrix::zeros(n, p);
    for i in 0..n {
        let s = f[i].sqrt();
        for j in 0..p {
            fx[(i, j)] = s * zr[i][j];
        }
    }
    // With heavily tied y the fits at τ ± h coincide and every density is
    // 0: the estimates stand, without standard errors.
    let fxx_inv = QrDecomposition::new(fx).and_then(|qr| qr.inverse_gram()).ok().filter(|_| nonpositive < n);
    let mut ztz = vec![vec![0.0; p]; p];
    for r in &zr {
        for a in 0..p {
            for b in 0..p {
                ztz[a][b] += r[a] * r[b];
            }
        }
    }
    let covariance = match &fxx_inv {
        Some(inv) => {
            let mut standardized = vec![vec![0.0; p]; p];
            for a in 0..p {
                for b in 0..p {
                    let mut s = 0.0;
                    for c in 0..p {
                        for d in 0..p {
                            s += inv[(a, c)] * ztz[c][d] * inv[(d, b)];
                        }
                    }
                    standardized[a][b] = tau * (1.0 - tau) * s;
                }
            }
            // Cov(β) = A Cov(γ) Aᵀ.
            (0..p)
                .map(|r| {
                    (0..p)
                        .map(|c| {
                            (0..p)
                                .flat_map(|k| (0..p).map(move |l| (k, l)))
                                .map(|(k, l)| a_map[r][k] * standardized[k][l] * a_map[c][l])
                                .sum()
                        })
                        .collect()
                })
                .collect()
        }
        None => {
            warnings.push(
                "Standard errors could not be estimated: the quantiles at τ ± h coincide (many tied responses), \
                 so the density of the errors is unknown"
                    .to_owned(),
            );
            vec![vec![f64::NAN; p]; p]
        }
    };
    let df = n - p;
    let t = StudentsT::new(df as f64)?;
    let tc = t.quantile(0.5 + options.confidence_level / 2.0)?;
    let names: Vec<String> = std::iter::once("Intercept".to_owned())
        .chain((0..q).map(|j| options.names.get(j).cloned().unwrap_or_else(|| format!("x{}", j + 1))))
        .collect();
    let coefficients = names
        .into_iter()
        .enumerate()
        .map(|(j, name)| {
            let v: f64 = covariance[j][j];
            let se = if v.is_nan() { f64::NAN } else { v.max(0.0).sqrt() };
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
    Ok(QuantileFit {
        tau,
        coefficients,
        covariance,
        objective,
        null_objective,
        pseudo_r1: if null_objective > 0.0 { 1.0 - objective / null_objective } else { f64::NAN },
        fitted,
        residuals,
        bandwidth: h,
        df_residual: df,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn objective(xr: &[Vec<f64>], y: &[f64], b: &[f64], tau: f64) -> f64 {
        xr.iter().zip(y).map(|(r, &v)| check(v - r.iter().zip(b).map(|(a, c)| a * c).sum::<f64>(), tau)).sum()
    }

    #[test]
    fn intercept_only_is_a_sample_quantile() {
        let y = [3.0, 1.0, 4.0, 1.5, 5.0, 9.0, 2.0, 6.0];
        let xr = vec![vec![1.0]; 8];
        let b = regression_quantile(&xr, &y, 0.5).unwrap();
        // Any value in [3, 4] is a median; the basic solution is a data point.
        assert!((3.0..=4.0).contains(&b[0]));
        let b = regression_quantile(&xr, &y, 0.2).unwrap();
        assert_eq!(b[0], 1.5);
    }

    #[test]
    fn no_coordinate_move_improves_the_solution() {
        let n = 80;
        let xr: Vec<Vec<f64>> = (0..n).map(|i| vec![1.0, f64::from(i) / 10.0, f64::from((i * 7) % 11)]).collect();
        let y: Vec<f64> = (0..n)
            .map(|i| 1.0 + 0.5 * xr[i as usize][1] + 0.2 * xr[i as usize][2] + f64::from((i * 13) % 9) - 4.0)
            .collect();
        for tau in [0.1, 0.5, 0.9] {
            let b = regression_quantile(&xr, &y, tau).unwrap();
            let base = objective(&xr, &y, &b, tau);
            for j in 0..3 {
                for d in [1e-4, -1e-4] {
                    let mut c = b.clone();
                    c[j] += d;
                    assert!(objective(&xr, &y, &c, tau) >= base - 1e-9);
                }
            }
        }
    }

    /// Predictors with a large offset (times in seconds, 1.6·10⁹ plus
    /// steps) are fitted, with the same slopes as the shifted data (they
    /// were refused as linearly dependent).
    #[test]
    fn large_predictor_offsets_are_fitted() {
        let n = 40;
        let step: Vec<f64> = (0..n).map(|i| f64::from(i) * 86_400.0).collect();
        let y: Vec<f64> = (0..n).map(|i| 2.0 + 0.5 * f64::from(i) + f64::from((i * 7) % 5) - 2.0).collect();
        let near = Matrix::from_columns(std::slice::from_ref(&step)).unwrap();
        let far = Matrix::from_columns(&[step.iter().map(|s| 1.6e9 + s).collect::<Vec<f64>>()]).unwrap();
        let o = QuantileRegressionOptions::default();
        let a = fit_quantile_regression(&near, &y, 0.5, &o).unwrap();
        let b = fit_quantile_regression(&far, &y, 0.5, &o).unwrap();
        let (sa, sb) = (a.coefficients[1].estimate, b.coefficients[1].estimate);
        assert!((sa - sb).abs() <= 1e-9 * sa.abs(), "{sa} vs {sb}");
        let (ea, eb) = (a.coefficients[1].std_error, b.coefficients[1].std_error);
        assert!((ea - eb).abs() <= 1e-6 * ea, "{ea} vs {eb}");
        assert!((b.objective - a.objective).abs() <= 1e-9 * a.objective.max(1.0));
        // Spread over 1e9 to 3e9.
        let wide = Matrix::from_columns(&[(0..n).map(|i| 1e9 + f64::from(i) * 5e7).collect::<Vec<f64>>()]).unwrap();
        assert!(fit_quantile_regression(&wide, &y, 0.5, &o).is_ok());
    }

    /// Responses in small units (10⁻⁹) get standard errors that scale
    /// with them, and heavily tied responses keep their estimates (without
    /// standard errors) instead of failing.
    #[test]
    fn small_and_tied_responses() {
        let n = 30;
        let x = Matrix::from_columns(&[(0..n).map(f64::from).collect::<Vec<f64>>()]).unwrap();
        let y: Vec<f64> = (0..n).map(|i| 1.0 + 0.1 * f64::from(i) + f64::from((i * 7) % 5) * 0.3).collect();
        let o = QuantileRegressionOptions::default();
        let big = fit_quantile_regression(&x, &y, 0.5, &o).unwrap();
        let small = fit_quantile_regression(&x, &y.iter().map(|v| v * 1e-9).collect::<Vec<_>>(), 0.5, &o).unwrap();
        for (a, b) in big.coefficients.iter().zip(&small.coefficients) {
            assert!((a.estimate * 1e-9 - b.estimate).abs() <= 1e-9 * b.estimate.abs(), "{a:?} {b:?}");
            assert!((a.std_error * 1e-9 - b.std_error).abs() <= 1e-6 * b.std_error, "{a:?} {b:?}");
        }
        let tied: Vec<f64> = (0..n).map(|i| if i % 3 == 0 { 2.0 } else { 1.0 }).collect();
        let t = fit_quantile_regression(&x, &tied, 0.5, &o).unwrap();
        assert!(t.coefficients.iter().all(|c| c.estimate.is_finite()));
        if t.coefficients[0].std_error.is_nan() {
            assert!(t.warnings.iter().any(|w| w.contains("could not be estimated")), "{:?}", t.warnings);
        }
    }
}

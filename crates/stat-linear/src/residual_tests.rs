//! Tests on the residuals of a least-squares fit: lack of fit against pure
//! error, the Durbin–Watson test of first-order autocorrelation, and the
//! Breusch–Pagan test of constant variance.
//!
//! # Lack of fit
//! When several rows share exactly the same predictor values, the scatter of
//! their responses about their own mean estimates σ² without any assumption
//! about the form of the model ("pure error"). The residual sum of squares
//! splits as `SS_error = SS_lack-of-fit + SS_pure-error`, with
//!
//! ```text
//! SS_PE = Σ_groups Σ_i (y_gi − ȳ_g)²,      df_PE = n − m
//! SS_LOF = SS_error − SS_PE,               df_LOF = df_error − df_PE
//! F = (SS_LOF / df_LOF) / (SS_PE / df_PE) ~ F(df_LOF, df_PE)
//! ```
//!
//! where `m` is the number of distinct predictor settings (Draper & Smith,
//! *Applied Regression Analysis*, 3rd ed., 1998, §2.1; NIST/SEMATECH
//! e-Handbook §4.4.4.3). The test needs at least one repeated setting
//! (`df_PE > 0`) and more distinct settings than parameters (`df_LOF > 0`).
//!
//! # Durbin–Watson
//! `d = Σ_{t≥2}(e_t − e_{t−1})² / Σ e_t²` for the residuals in row order
//! (Durbin & Watson 1950, 1951). Under independent normal errors
//! `d = εᵀMAMε / εᵀMε`, with `M` the residual projector and `A` the
//! first-difference matrix, so `P(d ≤ d₀) = P(Σ (νᵢ − d₀) zᵢ² ≤ 0)`, where `νᵢ`
//! are the `n − k` eigenvalues of `A` on the residual space and `zᵢ` are
//! independent standard normals. For `n ≤ 400` this probability is computed
//! exactly by Imhof's (1961) inversion formula; above that, `d` is taken as
//! normal with its exact mean and variance
//! `E d = tr(MA)/(n − k)`,
//! `Var d = 2[(n − k) tr((MA)²) − (tr MA)²] / [(n − k)²(n − k + 2)]`
//! (Durbin & Watson 1971), as in R's `lmtest::dwtest`.
//!
//! # Breusch–Pagan
//! Koenker's (1981) studentized form of the Breusch & Pagan (1979) test:
//! the squared residuals are regressed on the model's predictor columns with
//! an intercept and `LM = n R²` is referred to `χ²(q)`, `q` the number of
//! predictor columns. It is robust to non-normal errors and matches R's
//! `lmtest::bptest` default.

use crate::ols::{OlsOptions, fit_linear_model};
use stat_core::distributions::{ChiSquared, ContinuousDistribution, FisherSnedecor, Normal};
use stat_core::eigen::symmetric_eigenvalues;
use stat_core::quadrature::CompositeRule;
use stat_core::summation::sum_iter;
use stat_core::{Matrix, QrDecomposition, Result, StatError};
use std::collections::HashMap;

/// Largest sample size for which the Durbin–Watson p-value is computed
/// exactly (Imhof); larger samples use the normal approximation.
pub const DURBIN_WATSON_EXACT_MAX_N: usize = 400;

/// Lack-of-fit test against pure error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LackOfFit {
    /// Degrees of freedom for lack of fit, `df_error − df_PE`.
    pub lack_of_fit_df: usize,
    /// Lack-of-fit sum of squares `SS_error − SS_PE` (never below zero).
    pub lack_of_fit_ss: f64,
    /// Pure-error degrees of freedom `n − m`.
    pub pure_error_df: usize,
    /// Pure-error sum of squares.
    pub pure_error_ss: f64,
    /// Number of distinct predictor settings `m`.
    pub distinct_settings: usize,
    /// `F = MS_LOF / MS_PE`; `None` when the pure-error mean square is zero.
    pub f_statistic: Option<f64>,
    /// `P(F(df_LOF, df_PE) ≥ F)`; `None` when `F` is undefined.
    pub p_value: Option<f64>,
}

impl LackOfFit {
    /// Lack-of-fit mean square.
    #[must_use]
    pub fn lack_of_fit_ms(&self) -> f64 {
        self.lack_of_fit_ss / self.lack_of_fit_df as f64
    }

    /// Pure-error mean square.
    #[must_use]
    pub fn pure_error_ms(&self) -> f64 {
        self.pure_error_ss / self.pure_error_df as f64
    }
}

/// Split the residual sum of squares of a fit into lack of fit and pure
/// error. `x` holds the predictor columns (rows with identical values form a
/// group; the intercept, if any, need not be included), `y` the responses,
/// and `error_ss`, `error_df` the fit's residual sum of squares and degrees of
/// freedom.
///
/// Returns `Ok(None)` when the test does not apply: no repeated settings, or
/// as many distinct settings as parameters (a saturated model).
///
/// # Errors
/// [`StatError::DimensionMismatch`] if `y` and `x` differ in length;
/// [`StatError::NonFiniteInput`] for a non-finite value.
pub fn lack_of_fit(x: &Matrix, y: &[f64], error_ss: f64, error_df: usize) -> Result<Option<LackOfFit>> {
    let n = x.nrows();
    if y.len() != n {
        return Err(StatError::DimensionMismatch { context: "response length vs. predictor rows", expected: n, found: y.len() });
    }
    if !x.is_finite() || y.iter().any(|v| !v.is_finite()) || !error_ss.is_finite() {
        return Err(StatError::NonFiniteInput { context: "lack-of-fit test" });
    }
    let mut groups: HashMap<Vec<u64>, Vec<usize>> = HashMap::new();
    for i in 0..n {
        // −0.0 and 0.0 are the same setting.
        let key: Vec<u64> = x.row(i).iter().map(|v| (v + 0.0).to_bits()).collect();
        groups.entry(key).or_default().push(i);
    }
    let m = groups.len();
    let pure_df = n - m;
    if pure_df == 0 || error_df <= pure_df {
        return Ok(None);
    }
    let pure_ss = sum_iter(groups.values().filter(|g| g.len() > 1).map(|g| {
        let mean = sum_iter(g.iter().map(|&i| y[i])) / g.len() as f64;
        sum_iter(g.iter().map(|&i| (y[i] - mean).powi(2)))
    }));
    let lof_df = error_df - pure_df;
    let lof_ss = (error_ss - pure_ss).max(0.0);
    let (f, p) = if pure_ss > 0.0 {
        let f = (lof_ss / lof_df as f64) / (pure_ss / pure_df as f64);
        let p = FisherSnedecor::new(lof_df as f64, pure_df as f64)?.sf(f)?;
        (Some(f), Some(p))
    } else {
        (None, None)
    };
    Ok(Some(LackOfFit {
        lack_of_fit_df: lof_df,
        lack_of_fit_ss: lof_ss,
        pure_error_df: pure_df,
        pure_error_ss: pure_ss,
        distinct_settings: m,
        f_statistic: f,
        p_value: p,
    }))
}

/// How a Durbin–Watson p-value was computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurbinWatsonMethod {
    /// Exact distribution by Imhof's inversion formula.
    Exact,
    /// Normal approximation with the exact mean and variance of `d`.
    NormalApproximation,
}

/// Durbin–Watson test of first-order autocorrelation of the residuals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DurbinWatson {
    /// `d = Σ(e_t − e_{t−1})² / Σe_t²`, between 0 and 4.
    pub statistic: f64,
    /// Lag-1 autocorrelation of the residuals, `Σ e_t e_{t−1} / Σ e_t²`.
    pub autocorrelation: f64,
    /// `P(D ≤ d)`: the p-value against positive autocorrelation.
    pub p_positive: f64,
    /// `P(D ≥ d)`: the p-value against negative autocorrelation.
    pub p_negative: f64,
    /// How the p-values were computed.
    pub method: DurbinWatsonMethod,
}

/// The model matrix with an intercept column first when `intercept`.
fn model_matrix(x: &Matrix, intercept: bool) -> Result<Matrix> {
    let n = x.nrows();
    let mut cols: Vec<Vec<f64>> = Vec::with_capacity(x.ncols() + 1);
    if intercept {
        cols.push(vec![1.0; n]);
    }
    cols.extend((0..x.ncols()).map(|j| x.col(j).to_vec()));
    if cols.is_empty() {
        return Err(StatError::InvalidArgument { message: "the model has no columns".into() });
    }
    Matrix::from_columns(&cols)
}

/// `A v` for the first-difference matrix `A = DᵀD` (tridiagonal: 1, 2, …, 2, 1
/// on the diagonal and −1 beside it).
fn apply_difference(v: &[f64]) -> Vec<f64> {
    let n = v.len();
    (0..n)
        .map(|i| {
            let mut s = 0.0;
            if i > 0 {
                s += v[i] - v[i - 1];
            }
            if i + 1 < n {
                s += v[i] - v[i + 1];
            }
            s
        })
        .collect()
}

/// Durbin–Watson test for the residuals `residuals` (in row order) of a
/// least-squares fit of the predictor columns `x`, with or without an
/// intercept.
///
/// # Errors
/// [`StatError::DimensionMismatch`] if the lengths differ;
/// [`StatError::InsufficientData`] unless `n > k + 1`;
/// [`StatError::InvalidArgument`] when every residual is zero.
pub fn durbin_watson(x: &Matrix, residuals: &[f64], intercept: bool) -> Result<DurbinWatson> {
    let n = residuals.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch { context: "residuals vs. predictor rows", expected: x.nrows(), found: n });
    }
    let z = model_matrix(x, intercept)?;
    let k = z.ncols();
    if n < k + 2 {
        return Err(StatError::InsufficientData { required: k + 2, found: n });
    }
    let sse = sum_iter(residuals.iter().map(|e| e * e));
    if sse <= 0.0 || !sse.is_finite() {
        return Err(StatError::InvalidArgument {
            message: "the residuals are all zero, so the Durbin–Watson statistic is undefined".into(),
        });
    }
    let d = sum_iter(residuals.windows(2).map(|w| (w[1] - w[0]).powi(2))) / sse;
    let r1 = sum_iter(residuals.windows(2).map(|w| w[1] * w[0])) / sse;
    let qr = QrDecomposition::new(z)?;
    let m = n - k;
    let (p_positive, method) = if n <= DURBIN_WATSON_EXACT_MAX_N {
        // Orthonormal basis W of the residual space: the last n − k columns of Q.
        let basis: Vec<Vec<f64>> = (k..n)
            .map(|j| {
                let mut e = vec![0.0; n];
                e[j] = 1.0;
                qr.apply_q(&mut e).map(|()| e)
            })
            .collect::<Result<_>>()?;
        let aw: Vec<Vec<f64>> = basis.iter().map(|w| apply_difference(w)).collect();
        let b: Vec<Vec<f64>> = (0..m)
            .map(|i| (0..m).map(|j| sum_iter(basis[i].iter().zip(&aw[j]).map(|(a, c)| a * c))).collect())
            .collect();
        let nu = symmetric_eigenvalues(&b)?;
        let lambdas: Vec<f64> = nu.iter().map(|v| v - d).collect();
        (1.0 - imhof_upper(&lambdas), DurbinWatsonMethod::Exact)
    } else {
        let q = qr.thin_q();
        let aq: Vec<Vec<f64>> = (0..k).map(|j| apply_difference(q.col(j))).collect();
        // QᵀAQ and QᵀA²Q.
        let qaq: Vec<Vec<f64>> =
            (0..k).map(|i| (0..k).map(|j| sum_iter(q.col(i).iter().zip(&aq[j]).map(|(a, b)| a * b))).collect()).collect();
        let qa2q: Vec<Vec<f64>> =
            (0..k).map(|i| (0..k).map(|j| sum_iter(aq[i].iter().zip(&aq[j]).map(|(a, b)| a * b))).collect()).collect();
        let tr_a = 2.0 * (n as f64) - 2.0;
        let tr_a2 = 6.0 * (n as f64) - 8.0; // diagonal² sum + 2·(n − 1)
        let tr_qaq: f64 = (0..k).map(|i| qaq[i][i]).sum();
        let tr_qa2q: f64 = (0..k).map(|i| qa2q[i][i]).sum();
        let tr_qaq_sq: f64 = (0..k).flat_map(|i| (0..k).map(move |j| (i, j))).map(|(i, j)| qaq[i][j] * qaq[j][i]).sum();
        let tr_ma = tr_a - tr_qaq;
        let tr_mama = tr_a2 - 2.0 * tr_qa2q + tr_qaq_sq;
        let mf = m as f64;
        let mean = tr_ma / mf;
        let var = 2.0 * (mf * tr_mama - tr_ma * tr_ma) / (mf * mf * (mf + 2.0));
        let p = Normal::new(mean, var.sqrt())?.cdf(d)?;
        (p, DurbinWatsonMethod::NormalApproximation)
    };
    let p_positive = p_positive.clamp(0.0, 1.0);
    Ok(DurbinWatson { statistic: d, autocorrelation: r1, p_positive, p_negative: 1.0 - p_positive, method })
}

/// `P(Σ λᵢ zᵢ² > 0)` by Imhof's (1961) formula
/// `½ + (1/π) ∫₀^∞ sin θ(u) / (u ρ(u)) du`, `θ(u) = ½ Σ atan(λᵢ u)`,
/// `ρ(u) = Π (1 + λᵢ² u²)^{1/4}`.
fn imhof_upper(lambdas: &[f64]) -> f64 {
    let scale = lambdas.iter().fold(0.0_f64, |m, l| m.max(l.abs()));
    if scale == 0.0 {
        return 0.5;
    }
    let l: Vec<f64> = lambdas.iter().map(|v| v / scale).filter(|v| v.abs() > 1e-14).collect();
    let half_m = l.len() as f64 / 2.0;
    let integrand = |u: f64| {
        if u == 0.0 {
            return 0.5 * l.iter().sum::<f64>();
        }
        let mut theta = 0.0;
        let mut ln_rho = 0.0;
        for &li in &l {
            theta += (li * u).atan();
            ln_rho += 0.25 * (li * li * u * u).ln_1p();
        }
        (0.5 * theta).sin() / (u * ln_rho.exp())
    };
    // Truncation point U: the tail beyond U is below
    // 1 / (π (m/2) U^{m/2} Π|λᵢ|^{1/2}) (Imhof 1961, eq. 3.3); aim for 1e−12.
    let ln_prod: f64 = l.iter().map(|v| 0.5 * v.abs().ln()).sum();
    let target = (1e-12_f64).ln();
    // ln bound(U) = −ln π − ln(m/2) − (m/2) ln U − ln_prod ≤ target.
    let ln_u = (-std::f64::consts::PI.ln() - half_m.ln() - ln_prod - target) / half_m;
    let upper = ln_u.exp().clamp(1.0, 1e7);
    // Integrate on a geometric set of intervals to follow the decay.
    let rule = CompositeRule::new(20, 8);
    let mut total = rule.integrate(0.0, 1.0, integrand);
    let mut a = 1.0;
    while a < upper {
        let b = (a * 2.0).min(upper);
        total += rule.integrate(a, b, integrand);
        a = b;
    }
    0.5 + total / std::f64::consts::PI
}

/// Breusch–Pagan (Koenker studentized) test of constant residual variance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreuschPagan {
    /// `LM = n R²` of the squared residuals on the predictors.
    pub statistic: f64,
    /// Degrees of freedom: the number of predictor columns.
    pub df: usize,
    /// `P(χ²(df) ≥ LM)`.
    pub p_value: f64,
}

/// Koenker's studentized Breusch–Pagan test: regress `e²` on the predictor
/// columns `x` with an intercept; `LM = n R²` against `χ²(q)`.
///
/// # Errors
/// [`StatError::InvalidArgument`] when `x` has no columns or the residuals
/// are all zero; errors of the auxiliary least-squares fit.
pub fn breusch_pagan(x: &Matrix, residuals: &[f64]) -> Result<BreuschPagan> {
    let n = residuals.len();
    if x.nrows() != n {
        return Err(StatError::DimensionMismatch { context: "residuals vs. predictor rows", expected: x.nrows(), found: n });
    }
    if x.ncols() == 0 {
        return Err(StatError::InvalidArgument { message: "the model has no predictor columns".into() });
    }
    let u: Vec<f64> = residuals.iter().map(|e| e * e).collect();
    if u.iter().all(|&v| v == 0.0) {
        return Err(StatError::InvalidArgument { message: "the residuals are all zero".into() });
    }
    let aux = fit_linear_model(x, &u, &OlsOptions::default())?;
    let statistic = n as f64 * aux.summary().r_squared;
    let df = x.ncols();
    let p_value = ChiSquared::new(df as f64)?.sf(statistic)?;
    Ok(BreuschPagan { statistic, df, p_value })
}

#[cfg(test)]
mod tests;

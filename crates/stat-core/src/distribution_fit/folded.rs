//! The folded normal distribution: `X = |Y|`, `Y ~ N(μ, σ²)`, `μ ≥ 0`
//! (Leone, Nelson & Nottingham 1961, *Technometrics* 3(4)).
//!
//! For `x ≥ 0`, with `a = (x − μ)/σ` and `b = (x + μ)/σ`,
//!
//! ```text
//! f(x) = [φ(a) + φ(b)] / σ
//! F(x) = Φ(a) − Φ(−b) = ½[erfc((μ − x)/(σ√2)) − erfc((μ + x)/(σ√2))]
//! 1 − F(x) = Q(a) + Q(b)
//! ```
//!
//! # Maximum likelihood
//! Setting the score for `σ²` to zero gives `σ̂² = (1/n) Σ xᵢ² − μ̂²`
//! (Tsagris, Beneki & Hassani 2014, *Stats* / arXiv:1402.3559, §3), so the
//! likelihood is maximized over `μ ∈ [0, √(Σxᵢ²/n))` alone: a grid locates
//! the best region and a golden-section search refines it. The boundary
//! `μ̂ = 0` (a half-normal fit) is allowed.

use super::{FitFamily, FittedDistribution, LN_SQRT_2PI, ln_normal_sf};
use crate::distributions::{ContinuousDistribution, Normal};
use crate::error::{Result, invalid};
use crate::special::erfc;
use std::f64::consts::FRAC_1_SQRT_2;

/// `ln(eᵘ + eᵛ)`.
fn log_add(u: f64, v: f64) -> f64 {
    let m = u.max(v);
    if m == f64::NEG_INFINITY { m } else { m + ((u - m).exp() + (v - m).exp()).ln() }
}

/// `ln f(x)`.
pub(super) fn ln_pdf(mu: f64, sigma: f64, x: f64) -> f64 {
    if x < 0.0 || x.is_nan() {
        return f64::NEG_INFINITY;
    }
    let a = (x - mu) / sigma;
    let b = (x + mu) / sigma;
    log_add(-0.5 * a * a, -0.5 * b * b) - LN_SQRT_2PI - sigma.ln()
}

/// `ln(1 − F(x))`.
pub(super) fn ln_sf(mu: f64, sigma: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    log_add(ln_normal_sf((x - mu) / sigma), ln_normal_sf((x + mu) / sigma))
}

/// `F(x)` computed directly (accurate in the lower tail).
fn cdf_direct(mu: f64, sigma: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let s = sigma / FRAC_1_SQRT_2; // σ√2
    (0.5 * (erfc((mu - x) / s) - erfc((mu + x) / s))).max(0.0)
}

/// `ln F(x)`.
pub(super) fn ln_cdf(mu: f64, sigma: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NEG_INFINITY;
    }
    let sf = ln_sf(mu, sigma, x).exp();
    if sf < 0.5 { (-sf).ln_1p() } else { cdf_direct(mu, sigma, x).ln() }
}

/// `F⁻¹(p)` for `0 < p < 1`: a safeguarded Newton iteration inside the
/// bracket `[max(0, μ + σ z_p), μ + σ z_{(1+p)/2}]`, which holds because
/// `Φ(a) − Φ(−b) ≤ Φ(a)` and `Q(a) + Q(b) ≤ 2Q(a)`.
pub(super) fn quantile(mu: f64, sigma: f64, p: f64) -> f64 {
    let z = |q: f64| Normal::standard().quantile(q).unwrap_or(f64::NAN);
    // g(x) increasing with root at the quantile; the complement is used in
    // the upper half for accuracy.
    let upper = p > 0.5;
    let g = |x: f64| if upper { (1.0 - p) - ln_sf(mu, sigma, x).exp() } else { cdf_direct(mu, sigma, x) - p };
    // The bracket, widened by σ against rounding in the normal quantiles and
    // checked.
    let mut lo = (mu + sigma * (z(p) - 1.0)).max(0.0);
    let mut hi = mu + sigma * (z(0.5 + 0.5 * p) + 1.0);
    while lo > 0.0 && g(lo) > 0.0 {
        lo = (lo - sigma).max(0.0);
    }
    while g(hi) < 0.0 {
        hi += sigma;
    }
    let mut x = 0.5 * (lo + hi);
    for _ in 0..200 {
        let gx = g(x);
        if gx == 0.0 {
            return x;
        }
        if gx < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let d = ln_pdf(mu, sigma, x).exp();
        let step = gx / d;
        if d > 0.0 && step.abs() <= 2.0 * f64::EPSILON * x.abs() {
            return x - step;
        }
        let newton = x - step;
        x = if d > 0.0 && newton >= lo && newton <= hi { newton } else { 0.5 * (lo + hi) };
        if hi - lo <= 4.0 * f64::EPSILON * hi.abs().max(f64::MIN_POSITIVE) {
            break;
        }
    }
    x
}

/// Profile log-likelihood at `μ`, with `σ² = m₂ − μ²`.
fn profile(sorted: &[f64], m2: f64, mu: f64) -> f64 {
    let s2 = m2 - mu * mu;
    // NaN fails the test too.
    if s2.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return f64::NEG_INFINITY;
    }
    let sigma = s2.sqrt();
    sorted.iter().map(|&x| ln_pdf(mu, sigma, x)).sum()
}

/// Maximum-likelihood fit to sorted, non-negative data.
pub(super) fn fit(sorted: &[f64]) -> Result<FittedDistribution> {
    if sorted[0] < 0.0 {
        return Err(invalid("the folded normal distribution needs every value to be zero or more"));
    }
    let n = sorted.len();
    let m2 = sorted.iter().map(|x| x * x).sum::<f64>() / n as f64;
    let top = m2.sqrt();
    // Grid over [0, √m₂), then golden section around the best point.
    const GRID: usize = 400;
    let mut best = (0usize, f64::NEG_INFINITY);
    for i in 0..GRID {
        let mu = top * i as f64 / GRID as f64;
        let l = profile(sorted, m2, mu);
        if l > best.1 {
            best = (i, l);
        }
    }
    let step = top / GRID as f64;
    let (mut a, mut b) = ((best.0 as f64 - 1.0).max(0.0) * step, ((best.0 + 1) as f64 * step).min(top * (1.0 - 1e-12)));
    let ratio = 0.5 * (5f64.sqrt() - 1.0);
    let mut c = b - ratio * (b - a);
    let mut d = a + ratio * (b - a);
    let (mut fc, mut fd) = (profile(sorted, m2, c), profile(sorted, m2, d));
    for _ in 0..200 {
        if (b - a) <= 1e-15 * top.max(f64::MIN_POSITIVE) {
            break;
        }
        if fc >= fd {
            b = d;
            d = c;
            fd = fc;
            c = b - ratio * (b - a);
            fc = profile(sorted, m2, c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + ratio * (b - a);
            fd = profile(sorted, m2, d);
        }
    }
    let mut mu = 0.5 * (a + b);
    // The boundary μ = 0 (half-normal) may be the maximum.
    if profile(sorted, m2, 0.0) >= profile(sorted, m2, mu) {
        mu = 0.0;
    }
    let sigma = (m2 - mu * mu).sqrt();
    let log_likelihood = profile(sorted, m2, mu);
    if !log_likelihood.is_finite() {
        return Err(invalid("the folded normal distribution could not be fitted"));
    }
    Ok(FittedDistribution {
        family: FitFamily::FoldedNormal,
        threshold: 0.0,
        location: mu,
        scale: sigma,
        shape: 1.0,
        log_likelihood,
        n,
    })
}

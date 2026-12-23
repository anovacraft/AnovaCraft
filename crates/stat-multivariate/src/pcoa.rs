//! Principal coordinates analysis (PCoA, metric multidimensional scaling of
//! any distance matrix; Gower 1966, “Some distance properties of latent
//! root and vector methods used in multivariate analysis”, *Biometrika* 53).
//!
//! From distances `dᵢⱼ` form `A = [−½ dᵢⱼ²]` and Gower's centred matrix
//! `Δ₁ = J A J` with `J = I − 11ᵀ/n`. Its eigenvalues `λ₁ ≥ λ₂ ≥ …` and
//! unit eigenvectors `vₖ` give the coordinates `√λₖ vₖ` on every axis with
//! `λₖ > 0`. One eigenvalue always belongs to the constant vector `1` and
//! is zero; the other `n − 1` are reported. When the distances are not
//! Euclidean some eigenvalues are negative: the axes they would define are
//! imaginary and carry no coordinates.
//!
//! Two classical corrections add a constant to the distances so that every
//! eigenvalue becomes non-negative (Legendre & Legendre 2012, *Numerical
//! Ecology*, 3rd ed., §9.3.4; Legendre & Anderson 1999, *Ecological
//! Monographs* 69):
//!
//! * **Lingoes** (1971): `d′ᵢⱼ = √(dᵢⱼ² + 2c)` for `i ≠ j`, with
//!   `c = |λₘᵢₙ|` the magnitude of the most negative eigenvalue of `Δ₁`;
//! * **Cailliez** (1983, “The analytical solution of the additive constant
//!   problem”, *Psychometrika* 48): `d′ᵢⱼ = dᵢⱼ + c` for `i ≠ j`, with `c`
//!   the largest (real) eigenvalue of the `2n × 2n` matrix
//!   `[[0, 2Δ₁], [−I, −4Δ₂]]`, where `Δ₂ = J [−½ dᵢⱼ] J`.
//!
//! The corrected matrix is analysed in the same way; its eigenvalues
//! include one more zero. A correction is only applied when there is a
//! negative eigenvalue.
//!
//! Eigenvalues within `10⁻¹⁰ · max |λ|` of zero are set to zero. The
//! relative eigenvalues are `λₖ / Σ λ⁺` (the sum over positive eigenvalues),
//! and the broken-stick expectations for `k` positive axes are
//! `bⱼ = (1/k) Σᵢ₌ⱼᵏ 1/i` (Frontier 1976; Jackson 1993, *Ecology* 74).
//! Eigenvector signs are arbitrary: each axis is flipped so that its
//! largest absolute coordinate is positive.
//!
//! The Cailliez constant needs eigenvalues of a non-symmetric matrix; they
//! are found by Householder reduction to Hessenberg form and the shifted
//! double-step QR algorithm (Wilkinson & Reinsch 1971, *Handbook for
//! Automatic Computation* vol. II, procedures `orthes` and `hqr`, as in the
//! public-domain JAMA translation).

use stat_core::{Result, StatError};

use crate::distance::DistanceMatrix;
use crate::sym_eigen::symmetric_eigen;

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// Correction for negative eigenvalues of non-Euclidean distances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NegativeCorrection {
    /// Analyse the distances as given; negative eigenvalues are reported.
    None,
    /// Lingoes' correction, `√(d² + 2c)`.
    Lingoes,
    /// Cailliez's additive constant, `d + c`.
    Cailliez,
}

impl NegativeCorrection {
    /// Every option, in menu order.
    pub const ALL: [Self; 3] = [Self::None, Self::Lingoes, Self::Cailliez];

    /// Display name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Lingoes => "Lingoes (add to squared distances)",
            Self::Cailliez => "Cailliez (add to distances)",
        }
    }

    /// Stable key used in saved requests and scripts.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Lingoes => "lingoes",
            Self::Cailliez => "cailliez",
        }
    }

    /// The option with this [`key`](Self::key), if any.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// A principal coordinates solution.
#[derive(Debug, Clone, PartialEq)]
pub struct PrincipalCoordinates {
    /// The `n − 1` eigenvalues of Gower's centred matrix (the constant
    /// vector's zero left out), largest first, negatives kept; after the
    /// correction when one was applied.
    pub eigenvalues: Vec<f64>,
    /// Each eigenvalue over the sum of the positive eigenvalues.
    pub relative: Vec<f64>,
    /// Running sums of [`relative`](Self::relative).
    pub cumulative: Vec<f64>,
    /// Broken-stick expected shares, one per positive eigenvalue.
    pub broken_stick: Vec<f64>,
    /// Coordinates: `n` rows, one column per positive eigenvalue up to the
    /// requested maximum.
    pub coordinates: Vec<Vec<f64>>,
    /// The constant `c` added by the correction, when one was applied.
    pub correction_constant: Option<f64>,
    /// The `n − 1` eigenvalues before any correction.
    pub raw_eigenvalues: Vec<f64>,
}

impl PrincipalCoordinates {
    /// Number of axes with a positive eigenvalue.
    #[must_use]
    pub fn positive_axes(&self) -> usize {
        self.broken_stick.len()
    }

    /// Whether the (uncorrected) distances had negative eigenvalues,
    /// meaning they are not Euclidean.
    #[must_use]
    pub fn has_negative_eigenvalues(&self) -> bool {
        self.raw_eigenvalues.iter().any(|v| *v < 0.0)
    }
}

/// Principal coordinates of the distances `d`, with an optional correction
/// for negative eigenvalues, keeping at most `max_axes` axes.
///
/// # Errors
/// [`StatError::InvalidArgument`] for fewer than two objects,
/// `max_axes == 0`, or distances that are all zero;
/// [`StatError::ConvergenceFailure`] if an eigenvalue iteration fails (not
/// expected for finite input).
pub fn principal_coordinates(
    d: &DistanceMatrix,
    correction: NegativeCorrection,
    max_axes: usize,
) -> Result<PrincipalCoordinates> {
    let n = d.n();
    if n < 2 {
        return Err(StatError::InsufficientData { required: 2, found: n });
    }
    if max_axes == 0 {
        return Err(invalid("keep at least one axis"));
    }
    let raw = gower_eigen(n, |i, j| d.get(i, j).powi(2))?;
    let min = raw.values.last().copied().unwrap_or(0.0);
    let (fit, constant) = if min < 0.0 && correction != NegativeCorrection::None {
        let c = match correction {
            NegativeCorrection::Lingoes => -min,
            NegativeCorrection::Cailliez => cailliez_constant(d)?,
            NegativeCorrection::None => unreachable!("handled above"),
        };
        let corrected = match correction {
            NegativeCorrection::Lingoes => {
                gower_eigen(n, |i, j| if i == j { 0.0 } else { d.get(i, j).powi(2) + 2.0 * c })?
            }
            _ => gower_eigen(n, |i, j| if i == j { 0.0 } else { (d.get(i, j) + c).powi(2) })?,
        };
        (corrected, Some(c))
    } else {
        (raw.clone(), None)
    };
    let positive: f64 = fit.values.iter().filter(|v| **v > 0.0).sum();
    let relative: Vec<f64> = fit.values.iter().map(|v| v / positive).collect();
    let cumulative = relative
        .iter()
        .scan(0.0, |s, v| {
            *s += v;
            Some(*s)
        })
        .collect();
    let k = fit.values.iter().filter(|v| **v > 0.0).count();
    let broken_stick = (1..=k).map(|j| (j..=k).map(|i| 1.0 / i as f64).sum::<f64>() / k as f64).collect::<Vec<_>>();
    let axes = k.min(max_axes);
    let mut coordinates: Vec<Vec<f64>> =
        (0..n).map(|i| (0..axes).map(|a| fit.vectors[i][a] * fit.values[a].sqrt()).collect()).collect();
    for a in 0..axes {
        let big = coordinates.iter().map(|r| r[a]).fold(0.0_f64, |m, v| if v.abs() > m.abs() { v } else { m });
        if big < 0.0 {
            coordinates.iter_mut().for_each(|r| r[a] = -r[a]);
        }
    }
    Ok(PrincipalCoordinates {
        eigenvalues: fit.values,
        relative,
        cumulative,
        broken_stick,
        coordinates,
        correction_constant: constant,
        raw_eigenvalues: raw.values,
    })
}

/// The `n − 1` eigenpairs of a Gower-centred matrix.
#[derive(Debug, Clone)]
struct GowerEigen {
    values: Vec<f64>,
    /// `vectors[i][k]`: component `i` of the eigenvector of `values[k]`.
    vectors: Vec<Vec<f64>>,
}

/// `J m J` for the symmetric `n × n` matrix `m`.
fn centre(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = m.len();
    let row: Vec<f64> = m.iter().map(|r| r.iter().sum::<f64>() / n as f64).collect();
    let grand = row.iter().sum::<f64>() / n as f64;
    (0..n).map(|i| (0..n).map(|j| m[i][j] - row[i] - row[j] + grand).collect()).collect()
}

/// Eigen-decomposition of `J [−½ sq(i, j)] J`, leaving out the eigenvalue
/// of the constant vector and zeroing negligible eigenvalues.
fn gower_eigen(n: usize, sq: impl Fn(usize, usize) -> f64) -> Result<GowerEigen> {
    let a: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| -0.5 * sq(i, j)).collect()).collect();
    let (mut values, vectors) = symmetric_eigen(&centre(&a))?;
    let scale = values.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if scale == 0.0 {
        return Err(invalid("all distances are zero, so there are no principal coordinates"));
    }
    let tol = 1e-10 * scale;
    for v in &mut values {
        if v.abs() <= tol {
            *v = 0.0;
        }
    }
    // The constant vector's eigenvalue: among the zero eigenvalues, the one
    // whose eigenvector is most nearly constant.
    let sum = |k: usize| vectors.iter().map(|r| r[k]).sum::<f64>().abs();
    let candidates: Vec<usize> = (0..n).filter(|&k| values[k] == 0.0).collect();
    let pool = if candidates.is_empty() { (0..n).collect() } else { candidates };
    let drop = pool.into_iter().fold(None, |best: Option<usize>, k| match best {
        Some(b) if sum(b) >= sum(k) => Some(b),
        _ => Some(k),
    });
    let drop = drop.unwrap_or(n - 1);
    let keep: Vec<usize> = (0..n).filter(|&k| k != drop).collect();
    Ok(GowerEigen {
        values: keep.iter().map(|&k| values[k]).collect(),
        vectors: vectors.iter().map(|r| keep.iter().map(|&k| r[k]).collect()).collect(),
    })
}

/// Cailliez's additive constant: the largest real eigenvalue of
/// `[[0, 2Δ₁], [−I, −4Δ₂]]`.
///
/// Those eigenvalues are the `c` at which `A(c) = Δ₁ + 2cΔ₂ + ½c²I` is
/// singular (`A(c)` is the Gower matrix of `dᵢⱼ + c`, with `½c²` added on the
/// constant vector), and the largest is the smallest `c > 0` beyond which
/// `A(c)` stays positive definite (Cailliez 1983). It is found from the
/// right: Newton steps on the smallest eigenvalue of `A(c)` (by inverse
/// iteration on its Cholesky factor, its slope `vᵀ(2Δ₂ + cI)v` by
/// Hellmann–Feynman), kept inside a bracket whose upper end factors and
/// whose lower end does not, with bisection when a step leaves it. Each step
/// costs one `n × n` factorization, where the `2n × 2n` QR algorithm took
/// minutes at a few hundred objects and hours at the allowed 3000.
fn cailliez_constant(d: &DistanceMatrix) -> Result<f64> {
    let n = d.n();
    let half = |p: i32| -> Vec<Vec<f64>> {
        centre(&(0..n).map(|i| (0..n).map(|j| -0.5 * d.get(i, j).powi(p)).collect()).collect::<Vec<_>>())
    };
    let (d1, d2) = (half(2), half(1));
    let a_at = |c: f64| -> Vec<f64> {
        let mut a = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = d1[i][j] + 2.0 * c * d2[i][j];
            }
            a[i * n + i] += 0.5 * c * c;
        }
        a
    };
    // An upper end from Gershgorin's discs: λₘᵢₙ(A(c)) ≥ ½c² + 2c·g₂ + g₁.
    let disc = |m: &[Vec<f64>]| {
        (0..n)
            .map(|i| m[i][i] - (0..n).filter(|&j| j != i).map(|j| m[i][j].abs()).sum::<f64>())
            .fold(f64::INFINITY, f64::min)
    };
    let (g1, g2) = (disc(&d1), disc(&d2));
    let scale = d1.iter().flatten().fold(0.0_f64, |m, v| m.max(v.abs())).sqrt().max(f64::MIN_POSITIVE);
    let mut good = (-2.0 * g2 + (4.0 * g2 * g2 - 2.0 * g1).max(0.0).sqrt()).max(scale) * 1.01;
    let mut factor = None;
    for _ in 0..200 {
        factor = cholesky_flat(&a_at(good), n);
        if factor.is_some() {
            break;
        }
        good *= 2.0;
    }
    let Some(mut l) = factor else {
        return Err(StatError::ConvergenceFailure { routine: "Cailliez constant", iterations: 200 });
    };
    let mut bad = 0.0_f64;
    let newton = |c: f64, l: &[f64]| -> f64 {
        let (lambda, v) = smallest_eigen(&a_at(c), l, n);
        let slope: f64 = (0..n)
            .map(|i| v[i] * ((0..n).map(|j| 2.0 * d2[i][j] * v[j]).sum::<f64>() + c * v[i]))
            .sum();
        if slope > 0.0 { c - lambda / slope } else { f64::NAN }
    };
    // λₘᵢₙ(A(c)) is the minimum of quadratics in c, so the positive
    // definite set can have pockets below the largest root. A root c₀ is the
    // largest when A(c₀ + s) = A(c₀) + s(2Δ₂ + c₀I) + ½s²I is positive
    // definite for every s > 0, which holds when 2Δ₂ + c₀I is positive
    // semidefinite; otherwise the eigenvalues of the 2n × 2n matrix decide.
    let lowest_d2 = stat_core::eigen::symmetric_eigenvalues(&d2)?.into_iter().fold(f64::INFINITY, f64::min);
    let certified = |c: f64| -> Result<f64> {
        if c + 2.0 * lowest_d2 >= -1e-12 * c.abs().max(1.0) { Ok(c) } else { cailliez_by_qr(d) }
    };
    for _ in 0..200 {
        stat_core::interrupt::check()?;
        let step = newton(good, &l);
        if (good - step).abs() <= 1e-13 * good || good - bad <= 1e-13 * good {
            return certified(step.clamp(bad, good));
        }
        let c = if step > bad && step < good { step } else { 0.5 * (bad + good) };
        match cholesky_flat(&a_at(c), n) {
            Some(f) => {
                good = c;
                l = f;
            }
            None => bad = c,
        }
    }
    certified(newton(good, &l).clamp(bad, good))
}

/// The Cailliez constant as the largest real eigenvalue of the 2n × 2n
/// matrix [[0, 2Δ₁], [−I, −4Δ₂]] (Cailliez 1983), by Hessenberg QR: the
/// fallback when the Newton search cannot certify its root, and the tests'
/// independent check.
fn cailliez_by_qr(d: &DistanceMatrix) -> Result<f64> {
    let n = d.n();
    let half = |p: i32| -> Vec<Vec<f64>> {
        centre(&(0..n).map(|i| (0..n).map(|j| -0.5 * d.get(i, j).powi(p)).collect()).collect::<Vec<_>>())
    };
    let (d1, d2) = (half(2), half(1));
    let mut m = vec![vec![0.0; 2 * n]; 2 * n];
    for i in 0..n {
        for j in 0..n {
            m[i][n + j] = 2.0 * d1[i][j];
            m[n + i][n + j] = -4.0 * d2[i][j];
        }
        m[n + i][i] = -1.0;
    }
    Ok(real_eigenvalues(m)?.iter().map(|e| e.0).fold(f64::NEG_INFINITY, f64::max))
}

/// Lower Cholesky factor (row-major) of a symmetric matrix, or `None` at the
/// first pivot that is not positive.
fn cholesky_flat(a: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut l = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..=i {
            let (li, lj) = (&l[i * n..i * n + j], &l[j * n..j * n + j]);
            let s = a[i * n + j] - li.iter().zip(lj).map(|(x, y)| x * y).sum::<f64>();
            if i == j {
                if s.is_nan() || s <= 0.0 {
                    return None;
                }
                l[i * n + i] = s.sqrt();
            } else {
                l[i * n + j] = s / l[j * n + j];
            }
        }
    }
    Some(l)
}

/// The smallest eigenvalue (as a Rayleigh quotient) and its unit vector of
/// the positive definite `a`, by inverse iteration with its Cholesky factor.
fn smallest_eigen(a: &[f64], l: &[f64], n: usize) -> (f64, Vec<f64>) {
    let mut x: Vec<f64> = (0..n).map(|i| 1.0 + ((i * 7919) % 101) as f64 / 101.0).collect();
    let norm = |v: &[f64]| v.iter().map(|t| t * t).sum::<f64>().sqrt();
    let nx = norm(&x);
    x.iter_mut().for_each(|t| *t /= nx);
    let rayleigh = |x: &[f64]| -> f64 { (0..n).map(|i| x[i] * (0..n).map(|j| a[i * n + j] * x[j]).sum::<f64>()).sum() };
    let mut last = f64::INFINITY;
    for _ in 0..100 {
        // Solve L Lᵀ y = x.
        let mut y = x.clone();
        for i in 0..n {
            let s: f64 = (0..i).map(|k| l[i * n + k] * y[k]).sum();
            y[i] = (y[i] - s) / l[i * n + i];
        }
        for i in (0..n).rev() {
            let s: f64 = (i + 1..n).map(|k| l[k * n + i] * y[k]).sum();
            y[i] = (y[i] - s) / l[i * n + i];
        }
        let ny = norm(&y);
        if !(ny.is_finite() && ny > 0.0) {
            break;
        }
        x = y.into_iter().map(|t| t / ny).collect();
        let estimate = 1.0 / ny;
        if (last - estimate).abs() <= 1e-14 * estimate.abs().max(f64::MIN_POSITIVE) {
            break;
        }
        last = estimate;
    }
    (rayleigh(&x), x)
}

/// Eigenvalues `(real, imaginary)` of a general real square matrix, by
/// Householder reduction to upper Hessenberg form (`orthes`) and the
/// shifted double-step QR algorithm (`hqr`).
#[allow(clippy::many_single_char_names, clippy::too_many_lines, unused_assignments)]
fn real_eigenvalues(mut h: Vec<Vec<f64>>) -> Result<Vec<(f64, f64)>> {
    let nn = h.len();
    if nn == 0 {
        return Ok(Vec::new());
    }
    // Hessenberg reduction.
    let high = nn - 1;
    let mut ort = vec![0.0; nn];
    for m in 1..high {
        let scale: f64 = (m..=high).map(|i| h[i][m - 1].abs()).sum();
        if scale == 0.0 {
            continue;
        }
        let mut hh = 0.0;
        for i in (m..=high).rev() {
            ort[i] = h[i][m - 1] / scale;
            hh += ort[i] * ort[i];
        }
        let g = if ort[m] > 0.0 { -hh.sqrt() } else { hh.sqrt() };
        hh -= ort[m] * g;
        ort[m] -= g;
        for j in m..nn {
            let f = (m..=high).rev().map(|i| ort[i] * h[i][j]).sum::<f64>() / hh;
            for i in m..=high {
                h[i][j] -= f * ort[i];
            }
        }
        for row in h.iter_mut().take(high + 1) {
            let f = (m..=high).rev().map(|j| ort[j] * row[j]).sum::<f64>() / hh;
            for j in m..=high {
                row[j] -= f * ort[j];
            }
        }
        ort[m] *= scale;
        h[m][m - 1] = scale * g;
    }

    // QR iterations on the Hessenberg matrix.
    let mut d = vec![0.0; nn];
    let mut e = vec![0.0; nn];
    let eps = f64::EPSILON;
    let mut exshift = 0.0;
    let (mut p, mut q, mut r, mut s, mut z) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let mut norm = 0.0;
    for i in 0..nn {
        for j in i.saturating_sub(1)..nn {
            norm += h[i][j].abs();
        }
    }
    let mut n = nn as isize - 1;
    let mut iter = 0usize;
    let mut total = 0usize;
    while n >= 0 {
        let nu = n as usize;
        // Look for a single small sub-diagonal element.
        let mut l = nu;
        while l > 0 {
            s = h[l - 1][l - 1].abs() + h[l][l].abs();
            if s == 0.0 {
                s = norm;
            }
            if h[l][l - 1].abs() < eps * s {
                break;
            }
            l -= 1;
        }
        if l == nu {
            // One root found.
            h[nu][nu] += exshift;
            d[nu] = h[nu][nu];
            e[nu] = 0.0;
            n -= 1;
            iter = 0;
        } else if l + 1 == nu {
            // Two roots found.
            let w = h[nu][nu - 1] * h[nu - 1][nu];
            p = (h[nu - 1][nu - 1] - h[nu][nu]) / 2.0;
            q = p * p + w;
            z = q.abs().sqrt();
            h[nu][nu] += exshift;
            h[nu - 1][nu - 1] += exshift;
            let x = h[nu][nu];
            if q >= 0.0 {
                z = if p >= 0.0 { p + z } else { p - z };
                d[nu - 1] = x + z;
                d[nu] = d[nu - 1];
                if z != 0.0 {
                    d[nu] = x - w / z;
                }
                e[nu - 1] = 0.0;
                e[nu] = 0.0;
            } else {
                d[nu - 1] = x + p;
                d[nu] = x + p;
                e[nu - 1] = z;
                e[nu] = -z;
            }
            n -= 2;
            iter = 0;
        } else {
            // No convergence yet: form the shift.
            let mut x = h[nu][nu];
            let mut y = 0.0;
            let mut w = 0.0;
            if l < nu {
                y = h[nu - 1][nu - 1];
                w = h[nu][nu - 1] * h[nu - 1][nu];
            }
            if iter == 10 {
                // Wilkinson's exceptional shift.
                exshift += x;
                for i in 0..=nu {
                    h[i][i] -= x;
                }
                s = h[nu][nu - 1].abs() + h[nu - 1][nu - 2].abs();
                x = 0.75 * s;
                y = x;
                w = -0.4375 * s * s;
            }
            if iter == 30 {
                // A second exceptional shift.
                s = (y - x) / 2.0;
                s = s * s + w;
                if s > 0.0 {
                    s = s.sqrt();
                    if y < x {
                        s = -s;
                    }
                    s = x - w / ((y - x) / 2.0 + s);
                    for i in 0..=nu {
                        h[i][i] -= s;
                    }
                    exshift += s;
                    x = 0.964;
                    y = x;
                    w = x;
                }
            }
            iter += 1;
            total += 1;
            if total > 60 * nn {
                return Err(StatError::ConvergenceFailure { routine: "Hessenberg QR eigenvalues", iterations: total });
            }
            // Look for two consecutive small sub-diagonal elements.
            let mut m = nu - 2;
            loop {
                z = h[m][m];
                r = x - z;
                s = y - z;
                p = (r * s - w) / h[m + 1][m] + h[m][m + 1];
                q = h[m + 1][m + 1] - z - r - s;
                r = h[m + 2][m + 1];
                s = p.abs() + q.abs() + r.abs();
                p /= s;
                q /= s;
                r /= s;
                if m == l {
                    break;
                }
                if h[m][m - 1].abs() * (q.abs() + r.abs())
                    < eps * (p.abs() * (h[m - 1][m - 1].abs() + z.abs() + h[m + 1][m + 1].abs()))
                {
                    break;
                }
                m -= 1;
            }
            for i in m + 2..=nu {
                h[i][i - 2] = 0.0;
                if i > m + 2 {
                    h[i][i - 3] = 0.0;
                }
            }
            // Double QR step on rows l..=n and columns m..=n.
            for k in m..nu {
                let notlast = k + 1 != nu;
                let mut xk = 0.0;
                if k != m {
                    p = h[k][k - 1];
                    q = h[k + 1][k - 1];
                    r = if notlast { h[k + 2][k - 1] } else { 0.0 };
                    xk = p.abs() + q.abs() + r.abs();
                    if xk == 0.0 {
                        continue;
                    }
                    p /= xk;
                    q /= xk;
                    r /= xk;
                }
                s = (p * p + q * q + r * r).sqrt();
                if p < 0.0 {
                    s = -s;
                }
                if s != 0.0 {
                    if k != m {
                        h[k][k - 1] = -s * xk;
                    } else if l != m {
                        h[k][k - 1] = -h[k][k - 1];
                    }
                    p += s;
                    let xs = p / s;
                    let ys = q / s;
                    z = r / s;
                    q /= p;
                    r /= p;
                    for j in k..nn {
                        p = h[k][j] + q * h[k + 1][j];
                        if notlast {
                            p += r * h[k + 2][j];
                            h[k + 2][j] -= p * z;
                        }
                        h[k][j] -= p * xs;
                        h[k + 1][j] -= p * ys;
                    }
                    for i in 0..=nu.min(k + 3) {
                        p = xs * h[i][k] + ys * h[i][k + 1];
                        if notlast {
                            p += z * h[i][k + 2];
                            h[i][k + 2] -= p * r;
                        }
                        h[i][k] -= p;
                        h[i][k + 1] -= p * q;
                    }
                }
            }
        }
    }
    Ok(d.into_iter().zip(e).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distance::{DistanceColumn, DistanceMetric, VariableKind, distance_matrix};
    use crate::embedding::Proximity;
    use crate::mds::classical_scaling;

    fn points() -> Vec<Vec<f64>> {
        let m = crate::pca::tests::data();
        (0..m.nrows()).map(|i| m.row(i)).collect()
    }

    fn columns(points: &[Vec<f64>]) -> Vec<DistanceColumn> {
        (0..points[0].len())
            .map(|k| DistanceColumn { values: points.iter().map(|r| r[k]).collect(), kind: VariableKind::Numeric })
            .collect()
    }

    #[test]
    fn keys_round_trip() {
        for c in NegativeCorrection::ALL {
            assert_eq!(NegativeCorrection::from_key(c.key()), Some(c));
        }
        assert_eq!(NegativeCorrection::from_key("other"), None);
    }

    /// On Euclidean distances PCoA equals classical scaling (and so the
    /// principal component scores), up to the sign of each axis.
    #[test]
    fn euclidean_distances_give_classical_scaling() {
        let pts = points();
        let d = distance_matrix(&columns(&pts), DistanceMetric::Euclidean).unwrap();
        let p = principal_coordinates(&d, NegativeCorrection::Lingoes, 2).unwrap();
        assert!(p.correction_constant.is_none(), "Euclidean distances need no correction");
        assert!(!p.has_negative_eigenvalues());
        let c = classical_scaling(&Proximity::Points(&pts), 2).unwrap();
        for k in 0..2 {
            assert!((p.eigenvalues[k] - c.eigenvalues[k]).abs() < 1e-10 * c.eigenvalues[0]);
            let sign = if p.coordinates[0][k] * c.coordinates[0][k] < 0.0 { -1.0 } else { 1.0 };
            for (a, b) in p.coordinates.iter().zip(&c.coordinates) {
                assert!((a[k] - sign * b[k]).abs() < 1e-9, "axis {k}");
            }
        }
        assert_eq!(p.eigenvalues.len(), pts.len() - 1);
        assert_eq!(p.positive_axes(), pts[0].len().min(pts.len() - 1));
        assert!((p.broken_stick.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((p.cumulative.last().unwrap() - 1.0).abs() < 1e-12);
    }

    /// Both corrections remove the negative eigenvalues, and the corrected
    /// distances are Euclidean with (at least) one more zero eigenvalue.
    #[test]
    fn corrections_make_the_distances_euclidean() {
        let pts = points();
        let d = distance_matrix(&columns(&pts), DistanceMetric::BrayCurtis).unwrap();
        let none = principal_coordinates(&d, NegativeCorrection::None, usize::MAX).unwrap();
        assert!(none.has_negative_eigenvalues());
        assert!(none.correction_constant.is_none());
        assert_eq!(none.coordinates[0].len(), none.positive_axes());
        for corr in [NegativeCorrection::Lingoes, NegativeCorrection::Cailliez] {
            let p = principal_coordinates(&d, corr, usize::MAX).unwrap();
            let c = p.correction_constant.unwrap();
            assert!(c > 0.0);
            assert!(p.eigenvalues.iter().all(|v| *v >= 0.0), "{corr:?}: {:?}", p.eigenvalues);
            assert_eq!(*p.eigenvalues.last().unwrap(), 0.0, "{corr:?}");
            assert_eq!(p.raw_eigenvalues, none.eigenvalues);
            // A slightly smaller constant leaves a negative eigenvalue.
            let n = d.n();
            let shrunk: Vec<f64> = (0..n * n)
                .map(|ij| {
                    let (i, j) = (ij / n, ij % n);
                    if i == j {
                        0.0
                    } else if corr == NegativeCorrection::Lingoes {
                        (d.get(i, j).powi(2) + 2.0 * 0.99 * c).sqrt()
                    } else {
                        d.get(i, j) + 0.99 * c
                    }
                })
                .collect();
            let s =
                principal_coordinates(&DistanceMatrix::new(n, shrunk).unwrap(), NegativeCorrection::None, 1).unwrap();
            assert!(s.has_negative_eigenvalues(), "{corr:?}");
        }
    }

    /// The Newton search from the right finds the largest real eigenvalue,
    /// for several metrics and sizes.
    #[test]
    fn cailliez_search_equals_the_largest_real_eigenvalue() {
        let mut rng = stat_core::rng::Rng::new(12);
        let mut checked = 0;
        for (n, metric) in [
            (12, DistanceMetric::BrayCurtis),
            (40, DistanceMetric::BrayCurtis),
            (60, DistanceMetric::Manhattan),
            (25, DistanceMetric::Manhattan),
            (30, DistanceMetric::BrayCurtis),
            (80, DistanceMetric::BrayCurtis),
            (18, DistanceMetric::Manhattan),
            (50, DistanceMetric::Manhattan),
        ] {
            let pts: Vec<Vec<f64>> = (0..n).map(|_| (0..4).map(|_| rng.next_f64() * 5.0 + 0.1).collect()).collect();
            let d = distance_matrix(&columns(&pts), metric).unwrap();
            let none = principal_coordinates(&d, NegativeCorrection::None, 1).unwrap();
            if !none.has_negative_eigenvalues() {
                continue;
            }
            let (fast, qr) = (cailliez_constant(&d).unwrap(), cailliez_by_qr(&d).unwrap());
            assert!((fast - qr).abs() <= 1e-9 * qr, "n {n}: {fast} vs {qr}");
            checked += 1;
        }
        assert!(checked >= 5, "{checked} non-Euclidean cases");
    }

    /// The general eigenvalue routine on a companion matrix with known
    /// roots 1, 2, 3 and ±2i: x⁵ − 6x⁴ + 15x³ − 30x² + 44x − 24.
    #[test]
    fn hessenberg_qr_finds_real_and_complex_roots() {
        let coef = [-6.0, 15.0, -30.0, 44.0, -24.0];
        let mut m = vec![vec![0.0; 5]; 5];
        for (j, c) in coef.iter().enumerate() {
            m[0][j] = -c;
        }
        for i in 1..5 {
            m[i][i - 1] = 1.0;
        }
        let mut eig = real_eigenvalues(m).unwrap();
        eig.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let want = [(0.0, -2.0), (0.0, 2.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)];
        for (g, w) in eig.iter().zip(want) {
            assert!((g.0 - w.0).abs() < 1e-9 && (g.1 - w.1).abs() < 1e-9, "{eig:?}");
        }
    }

    #[test]
    fn rejects_bad_input() {
        let d = DistanceMatrix::new(1, vec![0.0]).unwrap();
        assert!(principal_coordinates(&d, NegativeCorrection::None, 2).is_err());
        let z = DistanceMatrix::new(3, vec![0.0; 9]).unwrap();
        assert!(principal_coordinates(&z, NegativeCorrection::None, 2).is_err());
        let ok = DistanceMatrix::new(2, vec![0.0, 1.0, 1.0, 0.0]).unwrap();
        assert!(principal_coordinates(&ok, NegativeCorrection::None, 0).is_err());
        let p = principal_coordinates(&ok, NegativeCorrection::None, 3).unwrap();
        assert_eq!(p.eigenvalues.len(), 1);
        assert!((p.eigenvalues[0] - 0.5).abs() < 1e-15);
        assert!((p.coordinates[0][0].abs() - 0.5).abs() < 1e-15);
    }
}

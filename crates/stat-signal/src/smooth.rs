//! Smoothing filters for evenly spaced signals.
//!
//! # Savitzky–Golay
//! Savitzky & Golay ("Smoothing and differentiation of data by simplified
//! least squares procedures", *Analytical Chemistry* 36, 1964): at each point
//! a polynomial of degree `k` is fitted by least squares to the `w = 2m + 1`
//! points centred on it, and the smoothed value (or its `d`-th derivative)
//! is the polynomial's value (derivative) at the centre. For evenly spaced
//! data the fit is a fixed linear combination of the window's values,
//!
//! ```text
//! ŷᵢ⁽ᵈ⁾ = Σⱼ₌₋ₘᵐ hⱼ yᵢ₊ⱼ,   hⱼ = d! · [(AᵀA)⁻¹Aᵀ]_{d,j} / Δᵈ,
//! ```
//!
//! with `A` the `w × (k+1)` Vandermonde matrix of offsets `−m … m` and `Δ`
//! the spacing. Near the ends, where a centred window does not fit, a single
//! polynomial is fitted to the first (last) `w` points and evaluated at the
//! first (last) `m` positions (SciPy's `mode="interp"`).
//!
//! # Other filters
//! Centred filters see the signal extended beyond its ends by mirror
//! reflection including the end value (`… y₂ y₁ y₀ | y₀ y₁ y₂ …`, SciPy's
//! `mode="reflect"`):
//!
//! * **moving average** of `w` points (centred), or of the current and up to
//!   `w − 1` previous points (trailing, fewer at the start);
//! * **exponential smoothing** `sᵢ = α yᵢ + (1 − α) sᵢ₋₁`, `s₀ = y₀`;
//! * **running median** of `w` points (Tukey, *Exploratory Data Analysis*,
//!   1977), resistant to spikes; the **running percentile** takes the value
//!   of rank `⌊w·p/100⌋` (from 0; `w − 1` at p = 100) of the sorted window;
//! * **Gaussian kernel** with standard deviation `σ` samples, weights
//!   `exp(−j²/2σ²)` normalized over `|j| ≤ ⌊4σ + ½⌋`.

use stat_core::matrix::Matrix;
use stat_core::qr::QrDecomposition;

use crate::{Result, invalid};

/// Which window a moving average uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovingAverage {
    /// `w` points centred on each point (w odd).
    Centred,
    /// The current point and the `w − 1` before it.
    Trailing,
}

/// A smoothing filter and its settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Smoother {
    /// Savitzky–Golay polynomial smoothing (or a derivative).
    SavitzkyGolay {
        /// Window length `w` (odd, greater than `order`).
        window: usize,
        /// Polynomial degree `k`.
        order: usize,
        /// Derivative `d` (0: the smoothed values; at most `order`).
        derivative: usize,
    },
    /// Moving average of `window` points.
    MovingAverage {
        /// Window length (odd for a centred average).
        window: usize,
        /// Centred or trailing.
        kind: MovingAverage,
    },
    /// Exponential smoothing with weight `alpha` on the newest value.
    Exponential {
        /// Smoothing weight, `0 < α ≤ 1`.
        alpha: f64,
    },
    /// Running median of `window` points (odd).
    RunningMedian {
        /// Window length.
        window: usize,
    },
    /// Running percentile of `window` points (odd).
    RunningPercentile {
        /// Window length.
        window: usize,
        /// Percentile, 0–100.
        percentile: f64,
    },
    /// Gaussian kernel with standard deviation `sigma` samples.
    Gaussian {
        /// Kernel standard deviation in samples (positive).
        sigma: f64,
    },
}

impl Smoother {
    /// A short description, e.g. `"Savitzky–Golay (11 points, degree 3)"`.
    #[must_use]
    pub fn label(&self) -> String {
        match *self {
            Self::SavitzkyGolay { window, order, derivative: 0 } => {
                format!("Savitzky–Golay ({window} points, degree {order})")
            }
            Self::SavitzkyGolay { window, order, derivative } => {
                format!("Savitzky–Golay derivative {derivative} ({window} points, degree {order})")
            }
            Self::MovingAverage { window, kind: MovingAverage::Centred } => {
                format!("Centred moving average ({window} points)")
            }
            Self::MovingAverage { window, kind: MovingAverage::Trailing } => {
                format!("Trailing moving average ({window} points)")
            }
            Self::Exponential { alpha } => format!("Exponential smoothing (α = {alpha})"),
            Self::RunningMedian { window } => format!("Running median ({window} points)"),
            Self::RunningPercentile { window, percentile } => {
                format!("Running {percentile}th percentile ({window} points)")
            }
            Self::Gaussian { sigma } => format!("Gaussian kernel (σ = {sigma} samples)"),
        }
    }
}

/// Index of the reflected extension (`… y₁ y₀ | y₀ y₁ …`) of a signal of
/// length `n` at position `i`.
fn reflect(i: isize, n: usize) -> usize {
    let n = n as isize;
    let period = 2 * n;
    let mut j = i.rem_euclid(period);
    if j >= n {
        j = period - 1 - j;
    }
    j as usize
}

fn odd_window(window: usize, what: &str) -> Result<usize> {
    if window == 0 || window % 2 == 0 {
        return Err(invalid(format!("the {what} window must be an odd number of points (got {window})")));
    }
    Ok(window / 2)
}

/// Coefficients of a polynomial of degree `order` fitted by least squares to
/// `y` at positions `z`.
fn polyfit(z: &[f64], y: &[f64], order: usize) -> Result<Vec<f64>> {
    let mut a = Matrix::zeros(z.len(), order + 1);
    for (i, &zi) in z.iter().enumerate() {
        let mut p = 1.0;
        for q in 0..=order {
            a[(i, q)] = p;
            p *= zi;
        }
    }
    QrDecomposition::new(a)?.solve_least_squares(y)
}

/// `d`-th derivative at `z` of the polynomial with coefficients `c`.
fn poly_derivative(c: &[f64], d: usize, z: f64) -> f64 {
    let mut sum = 0.0;
    let mut power = 1.0;
    for q in d..c.len() {
        let falling: f64 = ((q - d + 1)..=q).map(|v| v as f64).product();
        sum += c[q] * falling * power;
        power *= z;
    }
    sum
}

/// Savitzky–Golay coefficients `h₋ₘ … hₘ` for a centred window of `window`
/// points, polynomial degree `order`, derivative `derivative` and spacing
/// `delta`: the filtered value is `Σ hⱼ yᵢ₊ⱼ`.
///
/// # Errors
/// [`crate::StatError::InvalidArgument`] for an even window, a degree not below
/// the window, a derivative above the degree, or a non-positive spacing.
pub fn savitzky_golay_coefficients(window: usize, order: usize, derivative: usize, delta: f64) -> Result<Vec<f64>> {
    let m = odd_window(window, "Savitzky–Golay")?;
    check_sg(window, order, derivative, delta)?;
    let z: Vec<f64> = (0..window).map(|j| j as f64 - m as f64).collect();
    let mut a = Matrix::zeros(window, order + 1);
    for (i, &zi) in z.iter().enumerate() {
        let mut p = 1.0;
        for q in 0..=order {
            a[(i, q)] = p;
            p *= zi;
        }
    }
    let qr = QrDecomposition::new(a)?;
    let factorial: f64 = (1..=derivative).map(|v| v as f64).product();
    let scale = factorial / delta.powi(derivative as i32);
    let mut h = Vec::with_capacity(window);
    let mut e = vec![0.0; window];
    for j in 0..window {
        e.fill(0.0);
        e[j] = 1.0;
        h.push(qr.solve_least_squares(&e)?[derivative] * scale);
    }
    Ok(h)
}

fn check_sg(window: usize, order: usize, derivative: usize, delta: f64) -> Result<()> {
    if order >= window {
        return Err(invalid(format!(
            "the polynomial degree ({order}) must be less than the window length ({window})"
        )));
    }
    if derivative > order {
        return Err(invalid(format!("the derivative ({derivative}) cannot exceed the polynomial degree ({order})")));
    }
    if !(delta.is_finite() && delta > 0.0) {
        return Err(invalid("the spacing between points must be positive"));
    }
    Ok(())
}

/// Savitzky–Golay smoothing (`derivative = 0`) or derivative of the evenly
/// spaced signal `y` with spacing `delta`, with polynomial fits to the first
/// and last `window` points near the ends (see the module documentation).
///
/// # Errors
/// [`crate::StatError::InvalidArgument`] for invalid settings (see
/// [`savitzky_golay_coefficients`]) or a signal shorter than the window.
pub fn savitzky_golay(y: &[f64], window: usize, order: usize, derivative: usize, delta: f64) -> Result<Vec<f64>> {
    let n = y.len();
    // Before the coefficients, whose work grows with the window.
    if n < window {
        return Err(invalid(format!("the signal has {n} points, fewer than the {window}-point window")));
    }
    let h = savitzky_golay_coefficients(window, order, derivative, delta)?;
    let m = window / 2;
    let mut out = vec![0.0; n];
    for i in m..n - m {
        out[i] = h.iter().zip(&y[i - m..=i + m]).map(|(a, b)| a * b).sum();
    }
    if m > 0 {
        // Edges: one polynomial through the first (last) `window` points.
        let z: Vec<f64> = (0..window).map(|j| j as f64 - m as f64).collect();
        let scale = delta.powi(derivative as i32);
        let left = polyfit(&z, &y[..window], order)?;
        let right = polyfit(&z, &y[n - window..], order)?;
        for i in 0..m {
            out[i] = poly_derivative(&left, derivative, z[i]) / scale;
            out[n - m + i] = poly_derivative(&right, derivative, z[window - m + i]) / scale;
        }
    }
    Ok(out)
}

fn window_values(y: &[f64], i: usize, m: usize, buf: &mut Vec<f64>) {
    buf.clear();
    let n = y.len();
    for k in -(m as isize)..=(m as isize) {
        buf.push(y[reflect(i as isize + k, n)]);
    }
}

/// The longest window taken for a signal shorter than half of it: work and
/// memory stay small, and a short group still gets its reflected result.
const LONGEST_WINDOW: usize = 100_001;

/// Windows up to this length are summed or selected afresh at each point;
/// longer ones slide (running sums, or counts by value rank).
const SLIDING_WINDOW: usize = 64;

fn rank_filter(y: &[f64], window: usize, rank: usize) -> Vec<f64> {
    if window > SLIDING_WINDOW {
        return sliding_rank_filter(y, window, rank);
    }
    let m = window / 2;
    let mut buf = Vec::with_capacity(window);
    (0..y.len())
        .map(|i| {
            window_values(y, i, m, &mut buf);
            let (_, v, _) = buf.select_nth_unstable_by(rank, f64::total_cmp);
            *v
        })
        .collect()
}

/// [`rank_filter`] by sliding the window: each value's place in the sorted
/// signal is counted in a Fenwick tree, so a step costs `O(log n)` and the
/// `rank`-th smallest of the window is found by descending the tree.
fn sliding_rank_filter(y: &[f64], window: usize, rank: usize) -> Vec<f64> {
    let n = y.len();
    let m = window / 2;
    let mut by_value: Vec<usize> = (0..n).collect();
    by_value.sort_by(|&a, &b| y[a].total_cmp(&y[b]).then(a.cmp(&b)));
    let mut place = vec![0; n];
    for (p, &i) in by_value.iter().enumerate() {
        place[i] = p;
    }
    let mut tree = vec![0usize; n + 1];
    let update = |tree: &mut Vec<usize>, p: usize, add: bool| {
        let mut k = p + 1;
        while k <= n {
            if add {
                tree[k] += 1;
            } else {
                tree[k] -= 1;
            }
            k += k & k.wrapping_neg();
        }
    };
    let at = |k: isize| place[reflect(k, n)];
    for k in -(m as isize)..=(m as isize) {
        update(&mut tree, at(k), true);
    }
    let top = n.next_power_of_two();
    (0..n)
        .map(|i| {
            if i > 0 {
                update(&mut tree, at(i as isize - 1 - m as isize), false);
                update(&mut tree, at(i as isize + m as isize), true);
            }
            // The place holding the (rank + 1)-th counted value.
            let (mut pos, mut left) = (0, rank);
            let mut step = top;
            while step > 0 {
                let next = pos + step;
                if next <= n && tree[next] <= left {
                    pos = next;
                    left -= tree[next];
                }
                step /= 2;
            }
            y[by_value[pos]]
        })
        .collect()
}

/// A running sum with Neumaier's compensation, so adding and removing
/// values along a long signal does not accumulate rounding.
#[derive(Default)]
struct RunningSum {
    sum: f64,
    compensation: f64,
}

impl RunningSum {
    fn add(&mut self, v: f64) {
        let t = self.sum + v;
        if self.sum.abs() >= v.abs() {
            self.compensation += (self.sum - t) + v;
        } else {
            self.compensation += (v - t) + self.sum;
        }
        self.sum = t;
    }

    fn sum(&self) -> f64 {
        self.sum + self.compensation
    }
}

/// Equal-weight centred average over the reflected signal: a running sum
/// (compensated, so the error does not grow along the signal) for long
/// windows, the direct sums for short ones.
fn centred_average(y: &[f64], window: usize) -> Vec<f64> {
    if window <= SLIDING_WINDOW {
        return correlate_reflect(y, &vec![1.0 / window as f64; window]);
    }
    let n = y.len();
    let m = (window / 2) as isize;
    let value = |k: isize| y[reflect(k, n)];
    let mut sum = RunningSum::default();
    for k in -m..=m {
        sum.add(value(k));
    }
    let w = window as f64;
    (0..n)
        .map(|i| {
            if i > 0 {
                let i = i as isize;
                sum.add(-value(i - 1 - m));
                sum.add(value(i + m));
            }
            sum.sum() / w
        })
        .collect()
}

/// Trailing average of up to `window` points ending at each point.
fn trailing_average(y: &[f64], window: usize) -> Vec<f64> {
    if window <= SLIDING_WINDOW {
        return (0..y.len())
            .map(|i| {
                let from = (i + 1).saturating_sub(window);
                y[from..=i].iter().sum::<f64>() / (i + 1 - from) as f64
            })
            .collect();
    }
    let mut sum = RunningSum::default();
    (0..y.len())
        .map(|i| {
            sum.add(y[i]);
            if i >= window {
                sum.add(-y[i - window]);
            }
            sum.sum() / (i + 1).min(window) as f64
        })
        .collect()
}

fn correlate_reflect(y: &[f64], weights: &[f64]) -> Vec<f64> {
    let m = weights.len() / 2;
    let n = y.len();
    (0..n)
        .map(|i| {
            weights.iter().enumerate().map(|(j, w)| w * y[reflect(i as isize + j as isize - m as isize, n)]).sum()
        })
        .collect()
}

/// Apply `smoother` to the evenly spaced signal `y` (spacing `delta`, used
/// only by Savitzky–Golay derivatives).
///
/// # Errors
/// [`crate::StatError::InvalidArgument`] for an empty signal, a non-finite
/// value, or invalid settings (even or zero windows, α outside (0, 1], a
/// percentile outside 0–100, a non-positive σ).
pub fn smooth(y: &[f64], smoother: &Smoother, delta: f64) -> Result<Vec<f64>> {
    if y.is_empty() {
        return Err(invalid("the signal has no values"));
    }
    if y.iter().any(|v| !v.is_finite()) {
        return Err(invalid("the signal must not contain missing or infinite values"));
    }
    // Windows past twice the signal only repeat its reflections, and an
    // unbounded one asked for terabytes of weights. A short signal (a small
    // group of a formula column, say) still takes any window up to
    // `LONGEST_WINDOW`, smoothed over its reflections as always.
    let n = y.len();
    let longest = (2 * n + 1).max(LONGEST_WINDOW);
    let check_window = |window: usize| -> Result<()> {
        if window > longest {
            return Err(invalid(format!("the window ({window} points) is longer than the most allowed, {longest}")));
        }
        Ok(())
    };
    match *smoother {
        Smoother::SavitzkyGolay { window, order, derivative } => savitzky_golay(y, window, order, derivative, delta),
        Smoother::MovingAverage { window, kind: MovingAverage::Centred } => {
            odd_window(window, "moving average")?;
            check_window(window)?;
            Ok(centred_average(y, window))
        }
        Smoother::MovingAverage { window, kind: MovingAverage::Trailing } => {
            if window == 0 {
                return Err(invalid("the moving average needs at least one point"));
            }
            Ok(trailing_average(y, window))
        }
        Smoother::Exponential { alpha } => {
            if !(alpha > 0.0 && alpha <= 1.0) {
                return Err(invalid("the smoothing weight α must lie in (0, 1]"));
            }
            let mut s = y[0];
            Ok(y.iter()
                .map(|&v| {
                    s = alpha * v + (1.0 - alpha) * s;
                    s
                })
                .collect())
        }
        Smoother::RunningMedian { window } => {
            let m = odd_window(window, "running median")?;
            check_window(window)?;
            Ok(rank_filter(y, window, m))
        }
        Smoother::RunningPercentile { window, percentile } => {
            odd_window(window, "running percentile")?;
            check_window(window)?;
            if !(0.0..=100.0).contains(&percentile) {
                return Err(invalid("the percentile must lie between 0 and 100"));
            }
            let rank = if percentile == 100.0 {
                window - 1
            } else {
                ((window as f64 * percentile / 100.0) as usize).min(window - 1)
            };
            Ok(rank_filter(y, window, rank))
        }
        Smoother::Gaussian { sigma } => {
            if !(sigma.is_finite() && sigma > 0.0) {
                return Err(invalid("the kernel's standard deviation must be positive"));
            }
            // The kernel reaches 4σ to each side: as for the windows above.
            let widest = (n as f64).max(LONGEST_WINDOW as f64 / 8.0);
            if sigma > widest {
                return Err(invalid(format!(
                    "the kernel's standard deviation ({sigma}) is larger than the most allowed, {widest}"
                )));
            }
            let radius = (4.0 * sigma + 0.5) as usize;
            let mut w: Vec<f64> =
                (0..=2 * radius).map(|j| (-0.5 * ((j as f64 - radius as f64) / sigma).powi(2)).exp()).collect();
            let total: f64 = w.iter().sum();
            for v in &mut w {
                *v /= total;
            }
            Ok(correlate_reflect(y, &w))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn savitzky_golay_classic_coefficients() {
        // Savitzky & Golay (1964), Table I: 5 points, quadratic: (−3, 12, 17, 12, −3)/35.
        let h = savitzky_golay_coefficients(5, 2, 0, 1.0).unwrap();
        for (a, b) in h.iter().zip([-3.0, 12.0, 17.0, 12.0, -3.0]) {
            assert!((a - b / 35.0).abs() < 1e-14);
        }
        // First derivative, 5 points, quadratic: (−2, −1, 0, 1, 2)/10.
        let d = savitzky_golay_coefficients(5, 2, 1, 1.0).unwrap();
        for (a, b) in d.iter().zip([-2.0, -1.0, 0.0, 1.0, 2.0]) {
            assert!((a - b / 10.0).abs() < 1e-14);
        }
    }

    #[test]
    fn savitzky_golay_reproduces_polynomials() {
        let x: Vec<f64> = (0..30).map(|i| 0.5 * i as f64).collect();
        let y: Vec<f64> = x.iter().map(|t| 1.0 + 2.0 * t - 0.3 * t * t + 0.01 * t * t * t).collect();
        let s = savitzky_golay(&y, 9, 3, 0, 0.5).unwrap();
        let d = savitzky_golay(&y, 9, 3, 1, 0.5).unwrap();
        for i in 0..30 {
            assert!((s[i] - y[i]).abs() < 1e-9, "{i}");
            let t = x[i];
            assert!((d[i] - (2.0 - 0.6 * t + 0.03 * t * t)).abs() < 1e-9, "{i}");
        }
    }

    #[test]
    fn sliding_windows_equal_the_direct_windows() {
        let n = 3_000;
        let y: Vec<f64> = (0..n).map(|i| 1e3 + (i as f64 * 0.01).sin() + ((i * 7919) % 97) as f64 / 97.0).collect();
        for window in [65, 401, 2 * n + 1] {
            let m = window / 2;
            let direct = correlate_reflect(&y, &vec![1.0 / window as f64; window]);
            let sliding = centred_average(&y, window);
            for (a, b) in direct.iter().zip(&sliding) {
                assert!((a - b).abs() <= 1e-12 * a.abs(), "{window}: {a} {b}");
            }
            let mut buf = Vec::new();
            for rank in [0, m, window - 1, window / 10] {
                let fast = sliding_rank_filter(&y, window, rank);
                for (i, v) in fast.iter().enumerate() {
                    window_values(&y, i, m, &mut buf);
                    let (_, want, _) = buf.select_nth_unstable_by(rank, f64::total_cmp);
                    assert_eq!(v, want, "{window} {rank} {i}");
                }
            }
        }
        let trailing = trailing_average(&y, 500);
        for (i, t) in trailing.iter().enumerate() {
            let from = (i + 1).saturating_sub(500);
            let want = y[from..=i].iter().sum::<f64>() / (i + 1 - from) as f64;
            assert!((t - want).abs() <= 1e-12 * want.abs(), "{i}");
        }
        // A long window on a long signal slides instead of re-summing.
        let long: Vec<f64> = (0..1_000_000).map(|i| (i as f64 * 1e-3).sin()).collect();
        let start = std::time::Instant::now();
        smooth(&long, &Smoother::MovingAverage { window: 10_001, kind: MovingAverage::Centred }, 1.0).unwrap();
        smooth(&long, &Smoother::RunningMedian { window: 10_001 }, 1.0).unwrap();
        assert!(start.elapsed().as_secs_f64() < 5.0, "{:?}", start.elapsed());
    }

    #[test]
    fn reflected_filters() {
        let y = [1.0, 5.0, 2.0, 8.0, 3.0];
        // Reflect: 1 | 1 5 2 8 3 | 3.
        let ma = smooth(&y, &Smoother::MovingAverage { window: 3, kind: MovingAverage::Centred }, 1.0).unwrap();
        assert!((ma[0] - 7.0 / 3.0).abs() < 1e-14 && (ma[4] - 14.0 / 3.0).abs() < 1e-14);
        let med = smooth(&y, &Smoother::RunningMedian { window: 3 }, 1.0).unwrap();
        assert_eq!(med, vec![1.0, 2.0, 5.0, 3.0, 3.0]);
        let tr = smooth(&y, &Smoother::MovingAverage { window: 2, kind: MovingAverage::Trailing }, 1.0).unwrap();
        assert_eq!(tr, vec![1.0, 3.0, 3.5, 5.0, 5.5]);
        let ex = smooth(&y, &Smoother::Exponential { alpha: 0.5 }, 1.0).unwrap();
        assert_eq!(ex, vec![1.0, 3.0, 2.5, 5.25, 4.125]);
        assert!(smooth(&y, &Smoother::RunningMedian { window: 4 }, 1.0).is_err());
        // Windows and kernels far beyond the signal are refused, not
        // allocated (σ = 10¹² asked for 64 TB).
        assert!(smooth(&y, &Smoother::Gaussian { sigma: 1e12 }, 1.0).is_err());
        assert!(smooth(&y, &Smoother::MovingAverage { window: 1_000_001, kind: MovingAverage::Centred }, 1.0).is_err());
        // A signal shorter than the window is smoothed over its reflections:
        // one point stays as it is, whatever the window.
        let one = [3.0];
        for smoother in [
            Smoother::MovingAverage { window: 5, kind: MovingAverage::Centred },
            Smoother::MovingAverage { window: 201, kind: MovingAverage::Centred },
            Smoother::RunningMedian { window: 7 },
            Smoother::RunningMedian { window: 301 },
            Smoother::RunningPercentile { window: 9, percentile: 90.0 },
            Smoother::Gaussian { sigma: 1.5 },
        ] {
            let out = smooth(&one, &smoother, 1.0).unwrap();
            assert!(out.len() == 1 && (out[0] - 3.0).abs() < 1e-14, "{smoother:?}: {out:?}");
        }
        // Two points 1, 5 reflect to … 5 5 1 | 1 5 | 5 1 1 …: a window of 7
        // centred on the first holds 5 5 1 1 5 5 1, mean 23/7.
        let two =
            smooth(&[1.0, 5.0], &Smoother::MovingAverage { window: 7, kind: MovingAverage::Centred }, 1.0).unwrap();
        assert!((two[0] - 23.0 / 7.0).abs() < 1e-14, "{two:?}");
        assert!(smooth(&y, &Smoother::RunningMedian { window: 11 }, 1.0).is_ok());
        assert!(smooth(&y, &Smoother::RunningMedian { window: 13 }, 1.0).is_ok());
        assert!(smooth(&y, &Smoother::RunningMedian { window: LONGEST_WINDOW + 2 }, 1.0).is_err());
        assert!(savitzky_golay(&y, 1_000_001, 2, 0, 1.0).is_err());
    }
}

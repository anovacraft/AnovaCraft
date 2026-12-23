//! The smoothing spline with thousands of distinct x, against the exact
//! spline from `tests/data/spline_many_knots_reference.py` (Reinsch form in
//! 50-digit arithmetic with mpmath, on every distinct x).
//!
//! The double-precision Reinsch system has entries of order λ/h², so the tiny
//! gaps between thousands of random x made it lose the curve (an error of
//! 0.16 at 5,000 points and λ = 0.1) and, from about 20,000 points, fail to
//! factor, leaving no curve at all.

use stat_viz::stats::SmoothingSpline;

/// SplitMix64 (Steele, Lea & Flood 2014), as in the reference script.
struct SplitMix(u64);

impl SplitMix {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2f64.powi(53) + 0.5 / 2f64.powi(53)
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

/// `y = sin 2x + 0.3 e` at normally distributed x.
fn data(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut g = SplitMix(2026);
    (0..n)
        .map(|_| {
            let x = g.normal();
            (x, (2.0 * x).sin() + 0.3 * g.normal())
        })
        .unzip()
}

const AT: [f64; 9] = [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0];

#[test]
fn spline_of_five_thousand_x_matches_the_exact_solution() {
    let (x, y) = data(5000);
    let cases: [(f64, [f64; 9]); 2] = [
        (
            1e-3,
            [
                0.676_209_810_981,
                -0.121_671_029_194,
                -0.904_614_641_778,
                -0.840_168_892_236,
                -0.003_078_084_425_04,
                0.826_517_591_504,
                0.903_428_987_79,
                0.155_878_549_621,
                -0.732_416_301_175,
            ],
        ),
        (
            0.1,
            [
                0.222_371_431_461,
                -0.344_564_241_811,
                -0.734_806_448_536,
                -0.623_430_934_876,
                -0.004_888_462_942_55,
                0.612_310_069_572,
                0.722_091_224_278,
                0.327_729_035_589,
                -0.231_588_301_04,
            ],
        ),
    ];
    for (lambda, want) in cases {
        let s = SmoothingSpline::fit(&x, &y, lambda).expect("a curve");
        for (&at, &w) in AT.iter().zip(&want) {
            let got = s.value(at);
            assert!((got - w).abs() < 2e-3, "λ = {lambda}, x = {at}: {got} vs exact {w}");
        }
    }
}

#[test]
fn spline_of_many_x_still_draws_a_curve() {
    for n in [20_000, 100_000] {
        let (x, y) = data(n);
        for lambda in [1e-6, 1e-3, 1.0, 10.0] {
            let fit = SmoothingSpline::fit_with_band(&x, &y, &[], lambda, 0.95, 200)
                .unwrap_or_else(|| panic!("no curve for {n} points at λ = {lambda}"));
            assert!(fit.curve.iter().all(|p| p[1].is_finite()));
            assert!(fit.band.is_some(), "band for {n} points at λ = {lambda}");
            if lambda == 1e-3 {
                let s = SmoothingSpline::fit(&x, &y, lambda).unwrap();
                for at in AT {
                    let got = s.value(at);
                    assert!((got - (2.0 * at).sin()).abs() < 0.06, "n = {n}, x = {at}: {got}");
                }
            }
        }
    }
}

/// Skewed x (log-normal, spread over a range about 3,000 times the dense
/// part): merging by rank keeps knots where the data are, so the curve still
/// follows `sin 3x` there. Rounding x to 1,000 evenly spaced positions put
/// all of 0 < x < 2 into one or two of them.
#[test]
fn skewed_x_keep_their_knots_where_the_data_are() {
    let mut g = SplitMix(7);
    let (x, y): (Vec<f64>, Vec<f64>) = (0..20_000)
        .map(|_| {
            let x = (2.0 * g.normal()).exp();
            (x, (3.0 * x).sin() + 0.1 * g.normal())
        })
        .unzip();
    let s = SmoothingSpline::fit(&x, &y, 1e-12).expect("a curve");
    for at in [0.3, 0.6, 0.9, 1.2, 1.5] {
        let got = s.value(at);
        assert!((got - (3.0_f64 * at).sin()).abs() < 0.1, "x = {at}: {got}");
    }
}

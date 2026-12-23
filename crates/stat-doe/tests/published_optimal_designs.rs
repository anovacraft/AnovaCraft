//! D- and I-optimal designs checked against optimal designs published in
//! the literature (closing the "D/I-optimal vs published designs" known gap
//! of `docs/validation.md`).
//!
//! References:
//! - Guest, P. G. (1958). The spacing of observations in polynomial
//!   regression. *Annals of Mathematical Statistics* 29, 294–299: the
//!   D-optimal design for a degree-d polynomial on [−1, 1] puts equal weight
//!   on the d + 1 zeros of (1 − x²) P′_d(x) (P_d the Legendre polynomial):
//!   {−1, 0, 1} for the quadratic, {±1, ±1/√5} for the cubic.
//! - Kiefer, J. & Wolfowitz, J. (1960). The equivalence of two extremum
//!   problems. *Canadian Journal of Mathematics* 12, 363–366: a design is
//!   D-optimal if and only if its standardized prediction variance
//!   n·f(x)ᵀ(XᵀX)⁻¹f(x) never exceeds p, with equality at the support.
//! - Atkinson, A. C., Donev, A. N. & Tobias, R. D. (2007). *Optimum
//!   Experimental Designs, with SAS*. Oxford: for the quadratic on [−1, 1]
//!   with uniform weight, the I-optimal design puts weights 1/4, 1/2, 1/4 on
//!   −1, 0, 1 (average variance 32/15 per unit weight).
//! - Plackett, R. L. & Burman, J. P. (1946); Box, Hunter & Hunter (2005):
//!   orthogonal two-level designs (XᵀX = nI) are D-optimal for the
//!   first-order model on the cube, D-efficiency 100%.

use stat_core::accuracy::record_value;
use stat_doe::optimal::{
    ModelFormula, OptimalOptions, average_prediction_variance, d_optimal, i_optimal, log_det_information,
};

fn check(what: &str, got: f64, want: f64, allowed: f64) {
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: got {got}, published {want}");
}

fn sorted_points(runs: &[Vec<f64>]) -> Vec<f64> {
    let mut x: Vec<f64> = runs.iter().map(|r| r[0]).collect();
    x.sort_by(f64::total_cmp);
    x
}

fn cubic() -> ModelFormula {
    ModelFormula::from_powers(1, vec![vec![1], vec![2], vec![3]])
}

/// Largest standardized prediction variance n·f(x)ᵀ(XᵀX)⁻¹f(x) over a fine
/// grid of [−1, 1], computed from the design's own information matrix.
fn max_standardized_variance(formula: &ModelFormula, runs: &[Vec<f64>]) -> f64 {
    let p = formula.n_terms();
    let mut a = vec![vec![0.0; p]; p];
    for r in runs {
        let f = formula.expand(r);
        for i in 0..p {
            for j in 0..p {
                a[i][j] += f[i] * f[j];
            }
        }
    }
    let inv = invert(a);
    let n = runs.len() as f64;
    (0..=4000)
        .map(|i| {
            let x = -1.0 + f64::from(i) / 2000.0;
            let f = formula.expand(&[x]);
            n * (0..p).map(|i| (0..p).map(|j| f[i] * inv[i][j] * f[j]).sum::<f64>()).sum::<f64>()
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Gauss–Jordan inverse of a small symmetric positive definite matrix.
fn invert(mut a: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let p = a.len();
    let mut inv: Vec<Vec<f64>> = (0..p).map(|i| (0..p).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for c in 0..p {
        let piv = (c..p).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
        a.swap(c, piv);
        inv.swap(c, piv);
        let d = a[c][c];
        for j in 0..p {
            a[c][j] /= d;
            inv[c][j] /= d;
        }
        for i in 0..p {
            if i != c {
                let f = a[i][c];
                for j in 0..p {
                    a[i][j] -= f * a[c][j];
                    inv[i][j] -= f * inv[c][j];
                }
            }
        }
    }
    inv
}

#[test]
fn quadratic_d_optimal_is_guests_three_point_design() {
    let formula = ModelFormula::quadratic(1);
    for (runs, det) in [(3usize, 4.0f64), (6, 32.0), (9, 108.0)] {
        let design = d_optimal(&formula, &OptimalOptions::new(runs)).unwrap();
        let x = sorted_points(&design.design.runs);
        let m = runs / 3;
        let want: Vec<f64> = [-1.0, 0.0, 1.0].iter().flat_map(|&v| std::iter::repeat_n(v, m)).collect();
        for (i, (g, w)) in x.iter().zip(&want).enumerate() {
            check(&format!("quadratic D-optimal n={runs} support[{i}]"), *g, *w, 1e-12);
        }
        // det(XᵀX) = m³ · (Vandermonde of {−1, 0, 1})² = 4 m³.
        check(&format!("quadratic D-optimal n={runs} ln det(XᵀX)"), design.log_det, det.ln(), 1e-12);
        // Kiefer–Wolfowitz: the variance function peaks at p = 3.
        let peak = max_standardized_variance(&formula, &design.design.runs);
        check(&format!("quadratic D-optimal n={runs} max n·d(x)"), peak, 3.0, 1e-9);
    }
}

#[test]
fn guests_cubic_design_satisfies_the_equivalence_theorem() {
    let formula = cubic();
    let a = 1.0 / 5.0f64.sqrt();
    let guest = [vec![-1.0], vec![-a], vec![a], vec![1.0]];
    // det(XᵀX) = Vandermonde² = (4a(1 − a²)²)² = 4096/3125.
    check("Guest cubic ln det(XᵀX)", log_det_information(&formula, &guest), (4096.0f64 / 3125.0).ln(), 1e-12);
    check("Guest cubic max n·d(x)", max_standardized_variance(&formula, &guest), 4.0, 1e-9);
    // Coordinate exchange searches the grid {−1, −1/3, 1/3, 1} plus the
    // midpoint, so its 4-run design can come close to Guest's but never beat it.
    let found = d_optimal(&formula, &OptimalOptions::new(4)).unwrap();
    let ratio = ((found.log_det - log_det_information(&formula, &guest)) / 4.0).exp();
    assert!(ratio <= 1.0 + 1e-12, "exchange design beats Guest's optimum: relative D-efficiency {ratio}");
    assert!(ratio > 0.95, "exchange design far from Guest's optimum: relative D-efficiency {ratio}");
    record_value(file!(), "cubic exchange design relative D-efficiency vs Guest", ratio, 1.0, 0.05);
}

#[test]
fn quadratic_i_optimal_has_weights_one_quarter_one_half_one_quarter() {
    let formula = ModelFormula::quadratic(1);
    for runs in [4usize, 8] {
        let design = i_optimal(&formula, &OptimalOptions::new(runs)).unwrap();
        let x = sorted_points(&design.design.runs);
        let q = runs / 4;
        let want: Vec<f64> = [(-1.0, q), (0.0, 2 * q), (1.0, q)]
            .iter()
            .flat_map(|&(v, c)| std::iter::repeat_n(v, c))
            .collect();
        for (i, (g, w)) in x.iter().zip(&want).enumerate() {
            check(&format!("quadratic I-optimal n={runs} support[{i}]"), *g, *w, 1e-12);
        }
        // Average variance of the continuous optimum, 32/15, divided by n.
        let iv = average_prediction_variance(&formula, &design.design.runs);
        check(&format!("quadratic I-optimal n={runs} average variance"), iv, 32.0 / 15.0 / runs as f64, 1e-12);
        check(&format!("quadratic I-optimal n={runs} reported average variance"), design.average_variance, iv, 1e-12);
    }
}

#[test]
fn first_order_designs_reach_the_orthogonal_bound() {
    // Orthogonal ±1 designs: XᵀX = nI, det = n^p, D-efficiency 100%.
    for (k, runs) in [(2usize, 4usize), (3, 4), (3, 8), (7, 8), (11, 12)] {
        let formula = ModelFormula::main_effects(k);
        let mut options = OptimalOptions::new(runs);
        options.starts = 40;
        let design = d_optimal(&formula, &options).unwrap();
        let p = (k + 1) as f64;
        check(&format!("main effects k={k} n={runs} ln det(XᵀX)"), design.log_det, p * (runs as f64).ln(), 1e-9);
        check(&format!("main effects k={k} n={runs} D-efficiency"), design.d_efficiency, 100.0, 1e-9);
    }
    // Two-factor interaction model in three factors: the 2³ factorial.
    let formula = ModelFormula::interactions(3);
    let design = d_optimal(&formula, &OptimalOptions::new(8)).unwrap();
    check("interactions k=3 n=8 D-efficiency", design.d_efficiency, 100.0, 1e-9);
}

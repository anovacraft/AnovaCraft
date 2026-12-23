use super::*;

fn data() -> Vec<Vec<f64>> {
    let mut rng = Rng::new(11);
    (0..30)
        .map(|_| {
            let f = rng.normal();
            vec![f + 0.1 * rng.normal(), 2.0 * f + 0.1 * rng.normal(), -f + 0.1 * rng.normal(), rng.normal()]
        })
        .collect()
}

#[test]
fn all_components_leave_no_residual() {
    let x = data();
    let c =
        pca_chart(&x, None, &PcaChartOptions { components: ComponentChoice::Fixed(4), ..Default::default() }).unwrap();
    assert!(c.spe.iter().all(|p| p.statistic.abs() < 1e-20 && !p.signal));
    assert!(c.spe_limit.is_nan());
    assert!((c.explained() - 1.0).abs() < 1e-12);
    assert!(c.t2_monitoring_limit.is_nan(), "every point is in the reference");
}

#[test]
fn limits_methods_and_errors() {
    // Jackson–Mudholkar and the scaled χ² agree closely for a single
    // residual eigenvalue: both are then λ·χ²₁ exactly or nearly.
    let one = [2.0];
    let jm = spe_limit(&one, 0.01, SpeLimitMethod::JacksonMudholkar).unwrap();
    let chi = spe_limit(&one, 0.01, SpeLimitMethod::ScaledChiSquare).unwrap();
    assert!((chi - 2.0 * 6.634_896_601_021_214).abs() < 1e-9, "{chi}");
    assert!((jm / chi - 1.0).abs() < 0.05, "{jm} vs {chi}");
    assert!(spe_limit(&[0.0, 0.0], 0.01, SpeLimitMethod::JacksonMudholkar).is_none());
    for k in SpeLimitMethod::ALL {
        assert_eq!(SpeLimitMethod::from_key(k.key()), Some(k));
    }
    let x = data();
    let fixed = |a| PcaChartOptions { components: ComponentChoice::Fixed(a), ..Default::default() };
    assert!(pca_chart(&x, None, &fixed(0)).is_err());
    assert!(pca_chart(&x, None, &fixed(5)).is_err());
    assert!(pca_chart(&x, Some(2), &fixed(1)).is_err());
    assert!(pca_chart(&x, None, &PcaChartOptions { alpha: 1.0, ..fixed(1) }).is_err());
    assert!(pca_chart(&[vec![1.0], vec![2.0], vec![3.0]], None, &fixed(1)).is_err());
    assert!(pca_cross_validation(&x, true, 1, 3).is_err());
    let cv = pca_chart(&x, None, &PcaChartOptions::default()).unwrap();
    assert_eq!(cv.components, 1, "one latent factor drives three of the four variables: {:?}", cv.press);
}

#[test]
fn change_point_finds_a_shift() {
    let mut rng = Rng::new(5);
    let y: Vec<Vec<f64>> =
        (0..40).map(|i| vec![rng.normal() + if i >= 25 { 3.0 } else { 0.0 }, rng.normal()]).collect();
    let cp = mean_change_point(&y, 199, 1).unwrap();
    assert_eq!(cp.before, 25);
    assert!(cp.p_value < 0.01, "{}", cp.p_value);
    assert_eq!(cp.statistics.len(), 39);
    assert!(mean_change_point(&y[..2], 9, 1).is_err());
}

/// With h₀ < 0 (one large residual eigenvalue and many small ones) the
/// Jackson–Mudholkar formula would give a lower-tail limit; the limit must
/// be the scaled χ² one, and in-control SPE values must rarely exceed it.
#[test]
fn spe_limit_is_an_upper_limit_when_h0_is_negative() {
    let alpha = 0.0027;
    for (large, count, small) in [(1.0, 20, 0.05), (1.0, 100, 0.01), (2.0, 30, 0.1)] {
        let lam: Vec<f64> = std::iter::once(large).chain(std::iter::repeat_n(small, count)).collect();
        let jm = spe_limit(&lam, alpha, SpeLimitMethod::JacksonMudholkar).unwrap();
        let chi = spe_limit(&lam, alpha, SpeLimitMethod::ScaledChiSquare).unwrap();
        assert_eq!(jm, chi);
        let mut rng = stat_core::rng::Rng::new(32);
        let draws = 20_000;
        let above =
            (0..draws).filter(|_| lam.iter().map(|l| l * rng.normal().powi(2)).sum::<f64>() > jm).count();
        let rate = above as f64 / f64::from(draws);
        assert!(rate < 0.01, "limit {jm}: {rate} of in-control points above it");
    }
    // Where h₀ > 0 Jackson–Mudholkar is kept.
    let lam = [3.0, 2.0, 1.0, 0.5];
    assert_ne!(
        spe_limit(&lam, alpha, SpeLimitMethod::JacksonMudholkar),
        spe_limit(&lam, alpha, SpeLimitMethod::ScaledChiSquare)
    );
}


// The per-variable solves as first written, kept as the oracle.
/// `(P₋ⱼᵀP₋ⱼ)⁻¹P₋ⱼᵀz₋ⱼ` predictions `pⱼᵀt̂` for every variable `j` of the
/// standardized row `z`, with the first `a` loadings of `pca`.
fn ekf_errors_by_solves(pca: &Pca, a: usize, z: &[f64]) -> f64 {
    let p = z.len();
    let load = |j: usize, k: usize| pca.loadings[(j, k)];
    // PᵀP and Pᵀz over all variables; leaving out j subtracts its terms.
    let mut ptp = vec![vec![0.0; a]; a];
    let mut ptz = vec![0.0; a];
    for j in 0..p {
        for k in 0..a {
            ptz[k] += load(j, k) * z[j];
            for l in 0..a {
                ptp[k][l] += load(j, k) * load(j, l);
            }
        }
    }
    let mut press = 0.0;
    for j in 0..p {
        let mut m = ptp.clone();
        let mut rhs = ptz.clone();
        for k in 0..a {
            rhs[k] -= load(j, k) * z[j];
            for l in 0..a {
                m[k][l] -= load(j, k) * load(j, l);
            }
        }
        let t = match cholesky(&m) {
            Some(lower) => solve_cholesky(&lower, &rhs),
            None => vec![0.0; a],
        };
        let pred: f64 = (0..a).map(|k| load(j, k) * t[k]).sum();
        press += (z[j] - pred).powi(2);
    }
    press
}

fn solve_cholesky(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut y = vec![0.0; n];
    for i in 0..n {
        y[i] = (b[i] - (0..i).map(|k| l[i][k] * y[k]).sum::<f64>()) / l[i][i];
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (y[i] - (i + 1..n).map(|k| l[k][i] * x[k]).sum::<f64>()) / l[i][i];
    }
    x
}


/// The leverage form of the left-out errors equals solving each
/// variable's system, for every number of components.
#[test]
fn leverage_form_equals_the_solves() {
    let mut rng = Rng::new(31);
    let rows: Vec<Vec<f64>> = (0..40)
        .map(|_| {
            let f = rng.normal();
            (0..9).map(|j| f * (j as f64 * 0.3 - 1.0) + 0.5 * rng.normal()).collect()
        })
        .collect();
    for standardize in [false, true] {
        let refs: Vec<&Vec<f64>> = rows.iter().collect();
        let pca = principal_components(&to_matrix(&refs).unwrap(), standardize).unwrap();
        for row in rows.iter().take(5) {
            let z: Vec<f64> = (0..9).map(|j| (row[j] - pca.means[j]) / pca.scales[j]).collect();
            let all = ekf_press(&pca, pca.n_components().min(8), &z);
            assert_eq!(all.len(), pca.n_components().min(8));
            for (a, fast) in all.iter().enumerate() {
                let slow = ekf_errors_by_solves(&pca, a + 1, &z);
                assert!((fast - slow).abs() <= 1e-9 * slow.max(1e-12), "a {}: {fast} vs {slow}", a + 1);
            }
        }
    }
}

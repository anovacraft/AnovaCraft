//! The graph builder's smoothers and fits against outside references, from
//! `tests/data/smoother_reference.py` and `smoother_reference.R`
//! (`tests/data/smoother_reference.json`):
//!
//! - LOESS against R 4.3 `loess(surface = "direct", statistics = "exact")`
//!   (fitted curve, equivalent number of parameters, and the band rebuilt
//!   from R's `predict(se = TRUE)` with this module's `n − ν` degrees of
//!   freedom) and statsmodels `lowess` (degree 1, no robustness steps);
//! - kernel densities against SciPy `gaussian_kde`, statsmodels
//!   `KDEMultivariate` (product Gaussian kernel) and R `bw.nrd0`;
//! - polynomial fits and their confidence and prediction bands, unweighted
//!   and with frequencies and weights, against R `lm` + `predict(interval =)`
//!   and statsmodels `WLS.get_prediction`.

use stat_core::accuracy::record_value;
use stat_core::{ContinuousDistribution, StudentsT};
use stat_data::{JsonValue, parse_json};
use stat_viz::density::{kde_1d, kde_2d, silverman_bandwidth};
use stat_viz::loess::loess;
use stat_viz::stats::poly_fit_weighted;

fn reference() -> JsonValue {
    parse_json(include_str!("data/smoother_reference.json")).unwrap()
}

fn nums(v: &JsonValue) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn get<'a>(v: &'a JsonValue, key: &str) -> &'a JsonValue {
    v.get(key).unwrap_or_else(|| panic!("missing {key}"))
}

/// `|got − want| ≤ rel·max(|want|, floor)`, recorded for the validation study.
fn close(got: f64, want: f64, rel: f64, floor: f64, what: &str) {
    let allowed = rel * want.abs().max(floor);
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want} (allowed {allowed:e})");
}

#[test]
fn loess_matches_r_loess_and_statsmodels_lowess() {
    let r = reference();
    let (x, y) = (nums(get(&r, "x")), nums(get(&r, "y")));
    let n = x.len() as f64;
    for case in get(&r, "loess").as_array().unwrap() {
        let span = get(case, "span").as_f64().unwrap();
        let degree = get(case, "degree").as_f64().unwrap() as usize;
        let grid = nums(get(case, "grid"));
        let fit = loess(&x, &y, &[], span, degree, 0.95, grid.len()).unwrap();
        let rr = get(case, "r");
        let label = format!("LOESS span {span} degree {degree}");
        for (c, &g) in fit.curve.iter().zip(&grid) {
            close(c[0], g, 1e-13, 1.0, &format!("{label} grid x"));
        }
        for (k, (c, &w)) in fit.curve.iter().zip(&nums(get(rr, "fit"))).enumerate() {
            close(c[1], w, 1e-10, 1.0, &format!("{label} fit at grid point {k} vs R loess"));
        }
        let trace = get(rr, "trace").as_f64().unwrap();
        close(fit.equivalent_df, trace, 1e-10, 1.0, &format!("{label} equivalent number of parameters vs R trace.hat"));
        // Band: fit ± t(n − ν) · √(RSS / (n − ν)) · ‖l(x₀)‖, with R's RSS and ‖l‖.
        let rss = get(rr, "rss").as_f64().unwrap();
        let df = n - trace;
        let t = StudentsT::new(df).unwrap().quantile(0.975).unwrap();
        let (lower, upper) = fit.band.as_ref().unwrap();
        for (k, ((lo, hi), &l)) in lower.iter().zip(upper).zip(&nums(get(rr, "l_norm"))).enumerate() {
            let half = t * (rss / df).sqrt() * l;
            let centre = fit.curve[k][1];
            close(hi[1] - centre, half, 1e-9, 1e-3, &format!("{label} band half-width at grid point {k} vs R"));
            close(centre - lo[1], half, 1e-9, 1e-3, &format!("{label} band half-width at grid point {k} vs R"));
        }
        if let Some(sm) = case.get("statsmodels_fit") {
            for (k, (c, &w)) in fit.curve.iter().zip(&nums(sm)).enumerate() {
                close(c[1], w, 1e-10, 1.0, &format!("{label} fit at grid point {k} vs statsmodels lowess"));
            }
        }
    }
}

#[test]
fn kernel_densities_match_scipy_statsmodels_and_r() {
    let r = reference();
    let kde = get(&r, "kde");
    let v = nums(get(kde, "values"));
    let h = silverman_bandwidth(&v, &[]);
    close(h, get(kde, "r_bw_nrd0").as_f64().unwrap(), 1e-13, 0.0, "Silverman bandwidth vs R bw.nrd0");
    let grid = nums(get(kde, "grid_1d"));
    let dens = kde_1d(&v, &[], h, grid[0], grid[grid.len() - 1], grid.len());
    let want = nums(get(kde, "scipy_density"));
    let peak = want.iter().copied().fold(0.0, f64::max);
    for (k, (d, &w)) in dens.iter().zip(&want).enumerate() {
        close(d[0], grid[k], 1e-12, 1.0, "kernel density grid x");
        close(d[1], w, 1e-12, peak, &format!("kernel density at grid point {k} vs SciPy gaussian_kde"));
    }

    let (x2, y2) = (nums(get(kde, "x2")), nums(get(kde, "y2")));
    let bw = nums(get(kde, "r_bw_nrd0_2d"));
    close(silverman_bandwidth(&x2, &[]), bw[0], 1e-13, 0.0, "Silverman bandwidth (x) vs R bw.nrd0");
    close(silverman_bandwidth(&y2, &[]), bw[1], 1e-13, 0.0, "Silverman bandwidth (y) vs R bw.nrd0");
    let g2 = get(kde, "grid_2d");
    let (nx, ny) = (get(g2, "nx").as_f64().unwrap() as usize, get(g2, "ny").as_f64().unwrap() as usize);
    let grid2 = kde_2d(&x2, &y2, &[], 1.0, nx, ny).unwrap();
    let want = nums(get(g2, "statsmodels_density"));
    let peak = want.iter().copied().fold(0.0, f64::max);
    for j in 0..ny {
        for i in 0..nx {
            // The engine skips kernel terms below 1e-12 of their peak, so compare
            // relative to the density's peak.
            close(grid2.at(i, j), want[j * nx + i], 1e-10, peak, &format!("2-D kernel density at ({i}, {j}) vs statsmodels"));
        }
    }
}

#[test]
fn polynomial_bands_match_r_lm_and_statsmodels() {
    let r = reference();
    let pd = get(&r, "poly_data");
    let (x, y, f, w) = (nums(get(pd, "x")), nums(get(pd, "y")), nums(get(pd, "freq")), nums(get(pd, "weight")));
    for case in get(&r, "poly").as_array().unwrap() {
        let degree = get(case, "degree").as_f64().unwrap() as usize;
        let weighted = get(case, "weighted").as_bool().unwrap();
        let level = get(case, "level").as_f64().unwrap();
        let (fq, wt) = if weighted { (f.as_slice(), w.as_slice()) } else { (&[][..], &[][..]) };
        let fit = poly_fit_weighted(&x, &y, fq, wt, degree, level).unwrap();
        let label = format!("polynomial degree {degree}{}", if weighted { " with frequencies and weights" } else { "" });
        let grid = nums(get(case, "grid"));
        let (mean, obs) = (fit.band.as_ref().unwrap(), fit.prediction_band.as_ref().unwrap());
        for tool in ["r", "statsmodels"] {
            let want = get(case, tool);
            let name = if tool == "r" { "R lm" } else { "statsmodels WLS" };
            for (k, &g) in grid.iter().enumerate() {
                close(fit.curve[k][0], g, 1e-13, 1.0, &format!("{label} grid x"));
                close(fit.curve[k][1], nums(get(want, "fit"))[k], 1e-11, 1.0, &format!("{label} fit at {k} vs {name}"));
                close(mean.0[k][1], nums(get(want, "mean_lo"))[k], 1e-11, 1.0, &format!("{label} lower mean limit at {k} vs {name}"));
                close(mean.1[k][1], nums(get(want, "mean_hi"))[k], 1e-11, 1.0, &format!("{label} upper mean limit at {k} vs {name}"));
                close(obs.0[k][1], nums(get(want, "obs_lo"))[k], 1e-11, 1.0, &format!("{label} lower prediction limit at {k} vs {name}"));
                close(obs.1[k][1], nums(get(want, "obs_hi"))[k], 1e-11, 1.0, &format!("{label} upper prediction limit at {k} vs {name}"));
            }
            close(fit.r_squared.unwrap(), get(want, "r2").as_f64().unwrap(), 1e-12, 0.0, &format!("{label} R² vs {name}"));
            close(fit.rmse.unwrap(), get(want, "rmse").as_f64().unwrap(), 1e-12, 0.0, &format!("{label} RMSE vs {name}"));
            close(fit.p_value.unwrap(), get(want, "p").as_f64().unwrap(), 1e-9, 0.0, &format!("{label} overall F p-value vs {name}"));
        }
    }
}

//! Quantile regression against R 4.3.3 quantreg (`rq` with the
//! Barrodale–Roberts simplex; `summary.rq(se = "nid")`) and robust
//! M-estimation against MASS (`rlm` with `psi.huber` and `psi.bisquare`,
//! `summary.rlm`), on Engel's food expenditure data, the stack loss data,
//! the phone calls data and simulated heteroscedastic data. The script is
//! `tests/data/quantile_robust_reference.R`; it wrote the data and the
//! reference values to `tests/data/quantile_robust_reference.json`.
//!
//! The stack loss quantiles are not unique (rq warns), so there only the
//! minimized objective is compared; elsewhere estimates agree to 1e-9 and
//! standard errors (which depend on the solutions at τ ± h) to 1e-7. rlm
//! was run with a convergence tolerance of 1e-13, so its estimates agree
//! to 1e-8.

use stat_core::Matrix;
use stat_data::{JsonValue, parse_json};
use stat_linear::{
    QuantileRegressionOptions, RobustLoss, RobustRegressionOptions, fit_quantile_regression, fit_robust_regression,
};

fn reference() -> JsonValue {
    parse_json(include_str!("data/quantile_robust_reference.json")).unwrap()
}

fn nums(v: &JsonValue) -> Vec<f64> {
    match v.as_array() {
        Some(a) => a.iter().map(|x| x.as_f64().unwrap()).collect(),
        None => vec![v.as_f64().unwrap()],
    }
}

fn matrix(v: &JsonValue) -> Matrix {
    let a = v.as_array().unwrap();
    if a[0].as_array().is_some() {
        let r: Vec<Vec<f64>> = a.iter().map(nums).collect();
        Matrix::from_rows(&r).unwrap()
    } else {
        Matrix::from_columns(&[nums(v)]).unwrap()
    }
}

fn close(what: &str, a: f64, b: f64, tol: f64) {
    let allowed = tol * b.abs().max(1e-2);
    stat_core::accuracy::record_value(file!(), what, a, b, allowed);
    assert!((a - b).abs() <= allowed, "{what}: {a} vs {b}");
}

#[test]
fn quantile_regression_matches_quantreg() {
    let r = reference();
    for (data, cases, unique) in [
        ("engel", "quantile", true),
        ("simulated", "quantile_simulated", true),
        ("stackloss", "quantile_stackloss", false),
    ] {
        let d = r.get(data).unwrap();
        let x = matrix(d.get("x").unwrap());
        let y = nums(d.get("y").unwrap());
        for case in r.get(cases).unwrap().as_array().unwrap() {
            let tau = case.get("tau").unwrap().as_f64().unwrap();
            let fit = fit_quantile_regression(&x, &y, tau, &QuantileRegressionOptions::default()).unwrap();
            let what = format!("{data} τ={tau}");
            close(&format!("{what} objective"), fit.objective, case.get("objective").unwrap().as_f64().unwrap(), 1e-10);
            close(
                &format!("{what} null objective"),
                fit.null_objective,
                case.get("null_objective").unwrap().as_f64().unwrap(),
                1e-10,
            );
            if !unique {
                continue;
            }
            for (j, c) in fit.coefficients.iter().enumerate() {
                close(&format!("{what} coef[{j}]"), c.estimate, nums(case.get("coef").unwrap())[j], 1e-9);
                close(&format!("{what} SE[{j}]"), c.std_error, nums(case.get("se").unwrap())[j], 1e-7);
                close(&format!("{what} t[{j}]"), c.t, nums(case.get("t").unwrap())[j], 1e-7);
                close(&format!("{what} p[{j}]"), c.p_value, nums(case.get("p").unwrap())[j], 1e-6);
            }
        }
    }
}

#[test]
fn robust_regression_matches_rlm() {
    let r = reference();
    let stack = r.get("stackloss").unwrap();
    let phones = r.get("phones").unwrap();
    for case in r.get("robust").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        let d = if name.starts_with("stackloss") { stack } else { phones };
        let x = matrix(d.get("x").unwrap());
        let y = nums(d.get("y").unwrap());
        let loss = if name.ends_with("huber") { RobustLoss::HUBER } else { RobustLoss::BISQUARE };
        let fit = fit_robust_regression(&x, &y, &RobustRegressionOptions { loss, ..Default::default() }).unwrap();
        for (j, c) in fit.coefficients.iter().enumerate() {
            close(&format!("{name} coef[{j}]"), c.estimate, nums(case.get("coef").unwrap())[j], 1e-8);
            close(&format!("{name} SE[{j}]"), c.std_error, nums(case.get("se").unwrap())[j], 1e-7);
        }
        close(&format!("{name} scale"), fit.scale, case.get("scale").unwrap().as_f64().unwrap(), 1e-8);
        for (i, (&w, rw)) in fit.weights.iter().zip(nums(case.get("weights").unwrap())).enumerate() {
            close(&format!("{name} weight[{i}]"), w, rw, 1e-7);
        }
    }
}

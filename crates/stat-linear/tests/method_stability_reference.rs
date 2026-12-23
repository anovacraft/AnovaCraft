//! Method comparison and shelf life against second references
//! (`tests/data/method_stability_reference.py` and `.R`):
//!
//! - Deming regression with jackknife limits against orthogonal distance
//!   regression (SciPy `odr`, an iterative fit of the same line; jackknife by
//!   refitting without each pair), and against R `mcr` (Deming, jackknife;
//!   Passing–Bablok, analytical limits) when the R file holds them (mcr
//!   needs CRAN, so it runs only where R can install it);
//! - ICH Q1E shelf life against statsmodels OLS and R `lm`: F tests of equal
//!   slopes and intercepts, the chosen model, its lines and RMSE, and each
//!   batch's crossing of the one-sided 95% bound (two-sided 90% interval
//!   from `get_prediction` / `predict`, root by `brentq` / `uniroot`).

use stat_core::accuracy::record_value;
use stat_data::{JsonValue, parse_json};
use stat_linear::{PoolingModel, ShelfLifeOptions, deming_regression, passing_bablok, shelf_life};

fn num(v: &JsonValue, key: &str) -> f64 {
    v.get(key).unwrap().as_f64().unwrap()
}

fn nums(v: &JsonValue) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn close(got: f64, want: f64, rel: f64, what: &str) {
    let allowed = rel * want.abs().max(1e-300);
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want}");
}

fn python() -> JsonValue {
    parse_json(include_str!("data/method_stability_reference.json")).unwrap()
}

fn r() -> JsonValue {
    parse_json(include_str!("data/method_stability_reference_r.json")).unwrap()
}

#[test]
fn deming_matches_orthogonal_distance_regression_and_mcr() {
    let py = python();
    let mc = py.get("method_comparison").unwrap();
    let (x, y) = (nums(mc.get("x").unwrap()), nums(mc.get("y").unwrap()));
    let rr = r();
    let from_r = rr.get("deming").and_then(JsonValue::as_array);
    for (i, want) in mc.get("deming").unwrap().as_array().unwrap().iter().enumerate() {
        let lambda = num(want, "lambda");
        let fit = deming_regression(&x, &y, lambda, 0.95).unwrap();
        // ODR stops at its own convergence tolerance (about 1e-7 relative here).
        let mut references = vec![("SciPy odr", want, 2e-6)];
        if let Some(r) = from_r {
            references.push(("R mcr", &r[i], 1e-8));
        }
        for (tool, w, rel) in references {
            let tag = format!("Deming λ={lambda} vs {tool}");
            close(fit.intercept.estimate, num(w, "intercept"), rel, &format!("{tag} intercept"));
            close(fit.slope.estimate, num(w, "slope"), rel, &format!("{tag} slope"));
            close(fit.intercept.std_error.unwrap(), num(w, "intercept_se"), rel * 10.0, &format!("{tag} intercept SE"));
            close(fit.slope.std_error.unwrap(), num(w, "slope_se"), rel * 10.0, &format!("{tag} slope SE"));
            let (il, sl) = (nums(w.get("intercept_limits").unwrap()), nums(w.get("slope_limits").unwrap()));
            close(fit.intercept.lower, il[0], rel * 100.0, &format!("{tag} intercept lower"));
            close(fit.intercept.upper, il[1], rel * 10.0, &format!("{tag} intercept upper"));
            close(fit.slope.lower, sl[0], rel, &format!("{tag} slope lower"));
            close(fit.slope.upper, sl[1], rel, &format!("{tag} slope upper"));
        }
    }
    if let Some(pb) = rr.get("passing_bablok") {
        let fit = passing_bablok(&x, &y, 0.95).unwrap();
        close(fit.slope.estimate, num(pb, "slope"), 1e-10, "Passing–Bablok slope vs R mcr");
        close(fit.intercept.estimate, num(pb, "intercept"), 1e-10, "Passing–Bablok intercept vs R mcr");
        let (il, sl) = (nums(pb.get("intercept_limits").unwrap()), nums(pb.get("slope_limits").unwrap()));
        close(fit.slope.lower, sl[0], 1e-10, "Passing–Bablok slope lower vs R mcr");
        close(fit.slope.upper, sl[1], 1e-10, "Passing–Bablok slope upper vs R mcr");
        close(fit.intercept.lower, il[0], 1e-8, "Passing–Bablok intercept lower vs R mcr");
        close(fit.intercept.upper, il[1], 1e-10, "Passing–Bablok intercept upper vs R mcr");
    }
}

fn check_test(got: &stat_linear::PoolingTest, want: &JsonValue, tag: &str) {
    let df = nums(want.get("df").unwrap());
    assert_eq!((got.df_numerator as f64, got.df_denominator as f64), (df[0], df[1]), "{tag} df");
    close(got.f, num(want, "f"), 1e-10, &format!("{tag} F"));
    close(got.p_value, num(want, "p"), 1e-9, &format!("{tag} p"));
}

#[test]
fn shelf_life_matches_statsmodels_and_r() {
    let py = python();
    let rr = r();
    let st = py.get("stability").unwrap();
    let time = nums(st.get("time").unwrap());
    let batch: Vec<String> =
        st.get("batch").unwrap().as_array().unwrap().iter().map(|b| b.as_str().unwrap().to_owned()).collect();
    for case in st.get("cases").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        let assay = nums(case.get("assay").unwrap());
        let res = shelf_life(&time, &assay, &batch, &ShelfLifeOptions::lower(95.0)).unwrap();
        let r_case = rr.get("stability").unwrap().get(name).unwrap();
        for (tool, want) in [("statsmodels", case.get("python").unwrap()), ("R", r_case)] {
            let tag = format!("shelf life {name} vs {tool}");
            check_test(res.slope_test.as_ref().unwrap(), want.get("slope_test").unwrap(), &format!("{tag} equal slopes"));
            match want.get("intercept_test") {
                Some(w) => check_test(res.intercept_test.as_ref().unwrap(), w, &format!("{tag} equal intercepts")),
                None => assert!(res.intercept_test.is_none(), "{tag}: intercept test"),
            }
            let model = match want.get("model").unwrap().as_str().unwrap() {
                "separate" => PoolingModel::Separate,
                "common_slope" => PoolingModel::CommonSlope,
                _ => PoolingModel::Pooled,
            };
            assert_eq!(res.model, model, "{tag}: model");
            assert_eq!(res.df_error as f64, num(want, "df_error"), "{tag}: error df");
            close(res.rmse, num(want, "rmse"), 1e-11, &format!("{tag} RMSE"));
            for (line, w) in res.lines.iter().zip(want.get("lines").unwrap().as_array().unwrap()) {
                let b = w.get("batch").unwrap().as_str().unwrap();
                assert_eq!(line.batch, b);
                close(line.intercept, num(w, "intercept"), 1e-12, &format!("{tag} batch {b} intercept"));
                close(line.slope, num(w, "slope"), 1e-10, &format!("{tag} batch {b} slope"));
                let life = w.get("shelf_life").and_then(JsonValue::as_f64).unwrap();
                match line.shelf_life {
                    Some(got) => close(got, life, 1e-9, &format!("{tag} batch {b} shelf life")),
                    // Not reported: the crossing lies beyond the search horizon.
                    None => assert!(life > res.horizon, "{tag} batch {b}: crossing {life} within {}", res.horizon),
                }
            }
        }
    }
}

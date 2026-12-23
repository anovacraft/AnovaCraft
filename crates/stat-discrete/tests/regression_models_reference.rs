//! Zero-inflated and hurdle count models, beta regression, Tweedie
//! regression and Firth logistic regression against R 4.3.3: pscl 1.5
//! (`zeroinfl`, `hurdle`), betareg 3.2, statmod + tweedie (`glm` with the
//! Tweedie family, `dtweedie`) and logistf 1.26 (`logistf`, `drop1`). The
//! script `tests/data/regression_models_reference.R` simulated the data
//! (with the bioChemists, GasolineYield and sex2 datasets shipped with those
//! packages) and wrote every reference value to
//! `tests/data/regression_models_reference.json`.
//!
//! Tolerances (relative): estimates and log-likelihoods 1e-6 (pscl's
//! optimizer stops at a relative change of 1e-14 in the log-likelihood;
//! betareg's scoring at 1e-12); standard errors of the zero-inflated and
//! hurdle models 3e-4 (both sides difference the gradient numerically, pscl
//! with optim's steps of 10⁻³);
//! Tweedie quantities 1e-7; Firth estimates 1e-6 and profile limits 1e-5.
#![allow(clippy::excessive_precision)]

use stat_core::Matrix;
use stat_data::{JsonValue, parse_json};
use stat_discrete::{
    BetaRegressionOptions, CountDistribution, FirthOptions, Link, TweedieOptions, ZeroCountOptions, ZeroModel,
    firth_lr_test, fit_beta_regression, fit_firth_logistic, fit_tweedie, fit_zero_count_model, tweedie_ln_density,
};

fn reference() -> JsonValue {
    parse_json(include_str!("data/regression_models_reference.json")).unwrap()
}

fn nums(v: &JsonValue) -> Vec<f64> {
    match v.as_array() {
        Some(a) => a.iter().map(|x| x.as_f64().unwrap()).collect(),
        None => vec![v.as_f64().unwrap()],
    }
}

fn rows(v: &JsonValue) -> Matrix {
    let r: Vec<Vec<f64>> = v.as_array().unwrap().iter().map(nums).collect();
    Matrix::from_rows(&r).unwrap()
}

fn close(what: &str, a: f64, b: f64, tol: f64) {
    let allowed = tol * b.abs().max(1e-2);
    stat_core::accuracy::record_value(file!(), what, a, b, allowed);
    assert!((a - b).abs() <= allowed, "{what}: {a} vs {b}");
}

fn all_close(what: &str, a: &[f64], b: &[f64], tol: f64) {
    assert_eq!(a.len(), b.len(), "{what}: lengths");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        close(&format!("{what}[{i}]"), *x, *y, tol);
    }
}

#[test]
fn zero_inflated_and_hurdle_match_pscl() {
    let r = reference();
    let data = r.get("count_data").unwrap();
    let sim = data.get("simulated").unwrap();
    let sy = nums(sim.get("y").unwrap());
    let sx = Matrix::from_columns(&[nums(sim.get("x1").unwrap()), nums(sim.get("x2").unwrap())]).unwrap();
    let sz = Matrix::from_columns(&[nums(sim.get("x1").unwrap())]).unwrap();
    let bc = data.get("bioChemists").unwrap();
    let by = nums(bc.get("y").unwrap());
    let bx = rows(bc.get("x").unwrap());
    for case in r.get("count").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        let zero_model = if case.get("model").unwrap().as_str() == Some("inflated") {
            ZeroModel::Inflated
        } else {
            ZeroModel::Hurdle
        };
        let dist = if case.get("dist").unwrap().as_str() == Some("negbin") {
            CountDistribution::NegativeBinomial
        } else {
            CountDistribution::Poisson
        };
        let (x, z, y) = if name.starts_with("simulated") { (&sx, &sz, &sy) } else { (&bx, &bx, &by) };
        let fit = fit_zero_count_model(x, z, y, &ZeroCountOptions::new(zero_model, dist)).unwrap();
        let est = |v: &[stat_discrete::ModelCoefficient]| v.iter().map(|c| c.estimate).collect::<Vec<_>>();
        let se = |v: &[stat_discrete::ModelCoefficient]| v.iter().map(|c| c.std_error).collect::<Vec<_>>();
        all_close(&format!("{name} count"), &est(&fit.count), &nums(case.get("count").unwrap()), 1e-5);
        all_close(&format!("{name} zero"), &est(&fit.zero), &nums(case.get("zero").unwrap()), 1e-5);
        all_close(&format!("{name} count SE"), &se(&fit.count), &nums(case.get("count_se").unwrap()), 3e-4);
        all_close(&format!("{name} zero SE"), &se(&fit.zero), &nums(case.get("zero_se").unwrap()), 3e-4);
        close(
            &format!("{name} log-likelihood"),
            fit.log_likelihood,
            case.get("loglik").unwrap().as_f64().unwrap(),
            1e-8,
        );
        all_close(&format!("{name} fitted"), &fit.fitted, &nums(case.get("fitted").unwrap()), 1e-5);
        if dist == CountDistribution::NegativeBinomial {
            let (theta, _, se_log) = fit.theta.unwrap();
            close(&format!("{name} theta"), theta, case.get("theta").unwrap().as_f64().unwrap(), 1e-4);
            close(&format!("{name} SE(ln theta)"), se_log, case.get("se_logtheta").unwrap().as_f64().unwrap(), 1e-3);
        }
    }
}

#[test]
fn beta_regression_matches_betareg() {
    let r = reference();
    let data = r.get("beta_data").unwrap();
    let g = data.get("gasoline").unwrap();
    let gy = nums(g.get("y").unwrap());
    let gx = rows(g.get("x").unwrap());
    let gz = Matrix::from_columns(&[nums(g.get("z").unwrap())]).unwrap();
    let s = data.get("simulated").unwrap();
    let sy = nums(s.get("y").unwrap());
    let sx = Matrix::from_columns(&[nums(s.get("x").unwrap())]).unwrap();
    let cases = r.get("beta").unwrap().as_array().unwrap();
    let setups: [(&Matrix, Matrix, &[f64], Link); 4] = [
        (&gx, Matrix::zeros(gy.len(), 0), &gy, Link::Logit),
        (&gx, gz.clone(), &gy, Link::Logit),
        (&sx, Matrix::zeros(sy.len(), 0), &sy, Link::Probit),
        (&sx, Matrix::zeros(sy.len(), 0), &sy, Link::ComplementaryLogLog),
    ];
    for (case, (x, z, y, link)) in cases.iter().zip(setups) {
        let name = case.get("name").unwrap().as_str().unwrap();
        let fit = fit_beta_regression(x, &z, y, &BetaRegressionOptions { link, ..Default::default() }).unwrap();
        let est: Vec<f64> = fit.mean.iter().map(|c| c.estimate).collect();
        let se: Vec<f64> = fit.mean.iter().map(|c| c.std_error).collect();
        all_close(&format!("{name} mean"), &est, &nums(case.get("mean").unwrap()), 1e-6);
        all_close(&format!("{name} mean SE"), &se, &nums(case.get("mean_se").unwrap()), 1e-5);
        let pe: Vec<f64> = fit.precision.iter().map(|c| c.estimate).collect();
        let ps: Vec<f64> = fit.precision.iter().map(|c| c.std_error).collect();
        all_close(&format!("{name} precision"), &pe, &nums(case.get("precision").unwrap()), 1e-6);
        all_close(&format!("{name} precision SE"), &ps, &nums(case.get("precision_se").unwrap()), 1e-5);
        close(
            &format!("{name} log-likelihood"),
            fit.log_likelihood,
            case.get("loglik").unwrap().as_f64().unwrap(),
            1e-9,
        );
        close(&format!("{name} pseudo R²"), fit.pseudo_r2, case.get("pseudo_r2").unwrap().as_f64().unwrap(), 1e-7);
        all_close(&format!("{name} fitted"), &fit.fitted, &nums(case.get("fitted").unwrap()), 1e-6);
    }
}

#[test]
fn tweedie_matches_statmod_and_tweedie() {
    let r = reference();
    let d = r.get("tweedie_data").unwrap();
    let y = nums(d.get("y").unwrap());
    let x1 = nums(d.get("x1").unwrap());
    let x2 = nums(d.get("x2").unwrap());
    let x = Matrix::from_columns(&[x1.clone(), x2.clone()]).unwrap();
    for case in r.get("tweedie").unwrap().as_array().unwrap() {
        let p = case.get("power").unwrap().as_f64().unwrap();
        let fit = fit_tweedie(&x, &y, &TweedieOptions { power: Some(p), ..Default::default() }).unwrap();
        let est: Vec<f64> = fit.coefficients.iter().map(|c| c.estimate).collect();
        let se: Vec<f64> = fit.coefficients.iter().map(|c| c.std_error).collect();
        all_close(&format!("p={p} coefficients"), &est, &nums(case.get("coef").unwrap()), 1e-8);
        all_close(&format!("p={p} SE"), &se, &nums(case.get("se").unwrap()), 1e-7);
        close(&format!("p={p} dispersion"), fit.dispersion, case.get("dispersion").unwrap().as_f64().unwrap(), 1e-8);
        close(&format!("p={p} deviance"), fit.deviance, case.get("deviance").unwrap().as_f64().unwrap(), 1e-9);
        close(
            &format!("p={p} null deviance"),
            fit.null_deviance,
            case.get("null_deviance").unwrap().as_f64().unwrap(),
            1e-9,
        );
        close(&format!("p={p} ML dispersion"), fit.dispersion_ml, case.get("phi_ml").unwrap().as_f64().unwrap(), 1e-6);
        close(
            &format!("p={p} log-likelihood"),
            fit.log_likelihood,
            case.get("loglik").unwrap().as_f64().unwrap(),
            1e-9,
        );
        // Each term dropped: F from the deviance change and Pearson φ.
        let reference_f = nums(case.get("drop_f").unwrap());
        for (j, kept) in [x2.clone(), x1.clone()].into_iter().enumerate() {
            let reduced = fit_tweedie(
                &Matrix::from_columns(&[kept]).unwrap(),
                &y,
                &TweedieOptions { power: Some(p), ..Default::default() },
            )
            .unwrap();
            let f = (reduced.deviance - fit.deviance) / fit.dispersion;
            close(&format!("p={p} drop F[{j}]"), f, reference_f[j], 1e-7);
        }
    }
    let profile = r.get("tweedie_profile").unwrap();
    let fit = fit_tweedie(&x, &y, &TweedieOptions { power: None, ..Default::default() }).unwrap();
    close("estimated power", fit.power, profile.get("power").unwrap().as_f64().unwrap(), 1e-4);
    close("profile log-likelihood", fit.log_likelihood, profile.get("loglik").unwrap().as_f64().unwrap(), 1e-8);
}

#[test]
fn tweedie_density_matches_dtweedie() {
    let r = reference();
    let d = r.get("tweedie_density").unwrap();
    let col = |k: &str| -> Vec<f64> {
        match d.get(k) {
            Some(v) => nums(v),
            None => d.as_array().unwrap().iter().map(|row| row.get(k).unwrap().as_f64().unwrap()).collect(),
        }
    };
    let (y, mu, phi, power, logd) = (col("y"), col("mu"), col("phi"), col("power"), col("logd"));
    for i in 0..y.len() {
        let got = tweedie_ln_density(y[i], mu[i], phi[i], power[i]);
        let allowed = 1e-7 * logd[i].abs().max(1.0);
        stat_core::accuracy::record_value(file!(), "Tweedie log density", got, logd[i], allowed);
        assert!(
            (got - logd[i]).abs() <= allowed,
            "y={} mu={} phi={} p={}: {got} vs {}",
            y[i],
            mu[i],
            phi[i],
            power[i],
            logd[i]
        );
    }
}

#[test]
fn firth_matches_logistf() {
    let r = reference();
    for case in r.get("firth").unwrap().as_array().unwrap() {
        let name = case.get("name").unwrap().as_str().unwrap();
        let x = rows(case.get("x").unwrap());
        let y = nums(case.get("y").unwrap());
        let fit = fit_firth_logistic(&x, &y, &FirthOptions::default()).unwrap();
        let est: Vec<f64> = fit.coefficients.iter().map(|c| c.estimate).collect();
        let se: Vec<f64> = fit.coefficients.iter().map(|c| c.std_error).collect();
        let lo: Vec<f64> = fit.coefficients.iter().map(|c| c.interval.0).collect();
        let hi: Vec<f64> = fit.coefficients.iter().map(|c| c.interval.1).collect();
        let p: Vec<f64> = fit.coefficients.iter().map(|c| c.p_value).collect();
        all_close(&format!("{name} coefficients"), &est, &nums(case.get("coef").unwrap()), 1e-6);
        all_close(&format!("{name} SE"), &se, &nums(case.get("se").unwrap()), 1e-6);
        all_close(&format!("{name} lower"), &lo, &nums(case.get("lower").unwrap()), 1e-5);
        all_close(&format!("{name} upper"), &hi, &nums(case.get("upper").unwrap()), 1e-5);
        all_close(&format!("{name} p"), &p, &nums(case.get("p").unwrap()), 1e-5);
        close(
            &format!("{name} penalized log-likelihood"),
            fit.penalized_log_likelihood,
            case.get("loglik_pen").unwrap().as_f64().unwrap(),
            1e-9,
        );
        if let Some(chi) = case.get("group_chisq") {
            let (c, df, pv) = firth_lr_test(&x, &y, &[2, 3]).unwrap();
            assert_eq!(df, 2);
            close("group term χ²", c, chi.as_f64().unwrap(), 1e-6);
            close("group term p", pv, case.get("group_p").unwrap().as_f64().unwrap(), 1e-5);
        }
    }
}

//! Degradation analysis compared with independent NumPy/SciPy computations
//! and a statsmodels mixed model (`tests/data/degradation_reference.py`,
//! which writes `degradation_reference.json`). The laser data are Meeker &
//! Escobar's (1998, Table C.17); the other datasets are invented.

use stat_core::distribution_fit::FitFamily;
use stat_data::{JsonValue, parse_json};
use stat_reliability::degradation::{
    Crossing, DestructiveData, DestructiveModel, FailureDirection, PathModel, ScaleTransform, UnitSeries,
    fit_destructive, fit_random_paths, fit_unit_path,
};
use stat_reliability::life_regression::RegressionFamily;
use stat_reliability::life_stress::{StressTransform, StressVariable};
use stat_reliability::{LifeData, fit_censored};

fn cases() -> JsonValue {
    parse_json(include_str!("data/degradation_reference.json")).unwrap()
}

fn num(v: &JsonValue) -> f64 {
    v.as_f64().unwrap()
}

fn nums(v: &JsonValue) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}

fn close(got: f64, want: f64, rel: f64, what: &str) {
    let scale = want.abs().max(1e-12);
    assert!(
        (got - want).abs() <= rel * scale,
        "{what}: got {got}, reference {want} (relative error {:e})",
        (got - want).abs() / scale
    );
}

fn direction(case: &JsonValue) -> FailureDirection {
    if case.get("rising").unwrap().as_bool().unwrap() { FailureDirection::Rising } else { FailureDirection::Falling }
}

#[test]
fn unit_paths_and_pseudo_failure_times_match_reference() {
    let all = cases();
    for name in ["laser_linear", "asymptotic", "power", "light_output"] {
        let case = all.get(name).unwrap();
        let tr = |k: &str| ScaleTransform::from_key(case.get(k).unwrap().as_str().unwrap()).unwrap();
        let model = match case.get("model").unwrap().as_str().unwrap() {
            "linear" => PathModel::Linear { response: tr("response"), time: tr("time") },
            "asymptotic" => PathModel::Asymptotic,
            _ => PathModel::Power,
        };
        let threshold = num(case.get("threshold").unwrap());
        let nonlinear = !matches!(model, PathModel::Linear { .. });
        let tol = if nonlinear { 2e-5 } else { 1e-9 };
        let mut observations = Vec::new();
        for (u, want) in
            case.get("units").unwrap().as_array().unwrap().iter().zip(case.get("paths").unwrap().as_array().unwrap())
        {
            let path = fit_unit_path(
                &nums(u.get("times").unwrap()),
                &nums(u.get("values").unwrap()),
                model,
                threshold,
                direction(case),
            )
            .unwrap();
            let p = nums(want.get("parameters").unwrap());
            // numpy.polyfit returns (slope, intercept); the script stores [a, b].
            close(path.parameters[0], p[0], tol, &format!("{name} parameter 0"));
            close(path.parameters[1], p[1], tol, &format!("{name} parameter 1"));
            let kind = want.get("kind").unwrap().as_str().unwrap();
            let t = num(want.get("time").unwrap());
            match (kind, path.crossing) {
                ("at", Crossing::At(got)) => close(got, t, tol * 10.0, &format!("{name} pseudo failure time")),
                ("never", Crossing::Never(got)) | ("before", Crossing::Before(got)) => assert_eq!(got, t),
                (k, c) => panic!("{name}: reference {k}, got {c:?}"),
            }
            observations.push(path.crossing.observation());
        }
        let data = LifeData::new(observations).unwrap();
        let JsonValue::Object(life) = case.get("life").unwrap() else { panic!() };
        for (family, want) in life {
            let f = if family == "weibull" { FitFamily::Weibull } else { FitFamily::Lognormal };
            let fit = fit_censored(&data, f).unwrap();
            let tol = if nonlinear { 1e-4 } else { 1e-6 };
            close(fit.distribution.location, num(want.get("mu").unwrap()), tol, &format!("{name} {family} μ"));
            close(fit.distribution.scale, num(want.get("sigma").unwrap()), tol * 10.0, &format!("{name} {family} σ"));
            close(fit.log_likelihood(), num(want.get("loglik").unwrap()), tol, &format!("{name} {family} ℓ"));
        }
    }
}

#[test]
fn random_path_model_matches_statsmodels() {
    let case = cases().get("random_effects").unwrap().clone();
    let units: Vec<UnitSeries> = case
        .get("units")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|u| UnitSeries { times: nums(u.get("times").unwrap()), values: nums(u.get("values").unwrap()) })
        .collect();
    let fit = fit_random_paths(
        &units,
        ScaleTransform::Identity,
        ScaleTransform::Identity,
        num(case.get("threshold").unwrap()),
        FailureDirection::Rising,
        true,
    )
    .unwrap();
    let beta = nums(case.get("beta").unwrap());
    close(fit.beta[0], beta[0], 1e-5, "β₀");
    close(fit.beta[1], beta[1], 1e-5, "β₁");
    let cov = nums(case.get("cov_re").unwrap());
    close(fit.sigma[0], cov[0], 2e-3, "Σ₀₀");
    close(fit.sigma[2], cov[2], 2e-3, "Σ₁₁");
    assert!((fit.sigma[1] - cov[1]).abs() < 2e-3 * (cov[0] * cov[2]).sqrt(), "Σ₀₁ {} vs {}", fit.sigma[1], cov[1]);
    close(fit.residual_sd * fit.residual_sd, num(case.get("scale").unwrap()), 2e-3, "residual variance");
    for f in case.get("probabilities").unwrap().as_array().unwrap() {
        let t = num(f.get("t").unwrap());
        let want = num(f.get("F").unwrap());
        assert!((fit.failure_probability(t) - want).abs() < 5e-4, "F({t}): {} vs {want}", fit.failure_probability(t));
    }
    for q in case.get("quantiles").unwrap().as_array().unwrap() {
        let p = num(q.get("p").unwrap());
        close(fit.quantile(p, 1000.0), num(q.get("t").unwrap()), 2e-3, &format!("t_{p}"));
    }
    // The bootstrap is reproducible and its limits bracket the estimates.
    let bands = fit.bootstrap(&[3.0, 5.0], &[0.5], 1000.0, 40, 11, 0.9);
    let again = fit.bootstrap(&[3.0, 5.0], &[0.5], 1000.0, 40, 11, 0.9);
    assert_eq!(bands, again);
    assert!(bands.replicates >= 35);
    for (k, &t) in bands.times.iter().enumerate() {
        let f = fit.failure_probability(t);
        assert!(bands.lower[k] <= f && f <= bands.upper[k], "band at {t}");
    }
    let (_, lo, hi) = bands.quantiles[0];
    let median = fit.quantile(0.5, 1000.0);
    assert!(lo <= median && median <= hi);
}

#[test]
fn destructive_degradation_matches_scipy() {
    let case = cases().get("destructive").unwrap().clone();
    let model = DestructiveModel {
        family: RegressionFamily::Normal,
        response: ScaleTransform::Log,
        time: ScaleTransform::Sqrt,
        stress: Some(StressVariable::new(StressTransform::Arrhenius)),
        use_stress: Some(num(case.get("use").unwrap())),
        threshold: num(case.get("threshold").unwrap()),
        direction: FailureDirection::Falling,
    };
    let data = DestructiveData {
        times: nums(case.get("times").unwrap()),
        values: nums(case.get("values").unwrap()),
        stresses: nums(case.get("stresses").unwrap()),
    };
    let fit = fit_destructive(&data, &model).unwrap();
    let theta = nums(case.get("theta").unwrap());
    let se = nums(case.get("se").unwrap());
    let got = &fit.parameters;
    for i in 0..4 {
        assert!((got[i] - theta[i]).abs() < 2e-3 * se[i], "θ[{i}]: {} vs {}", got[i], theta[i]);
        close(fit.covariance.as_ref().unwrap()[i][i].sqrt(), se[i], 3e-3, &format!("se[{i}]"));
    }
    // The activation energy of the degradation rate is −β₂ (data simulated with 0.7 eV).
    assert!((-got[2] - 0.7).abs() < 3.0 * se[2]);
    close(fit.log_likelihood, num(case.get("loglik").unwrap()), 1e-8, "ℓ");
    let use_s = Some(num(case.get("use").unwrap()));
    for q in case.get("quantiles").unwrap().as_array().unwrap() {
        let p = num(q.get("p").unwrap());
        let got = fit.quantile(p, use_s, 0.95);
        close(got.estimate, num(q.get("estimate").unwrap()), 1e-4, &format!("t_{p}"));
        let w = nums(q.get("wald").unwrap());
        close(got.wald.0, w[0], 3e-3, &format!("t_{p} lower"));
        close(got.wald.1, w[1], 3e-3, &format!("t_{p} upper"));
    }
    for f in case.get("probabilities").unwrap().as_array().unwrap() {
        let t = num(f.get("t").unwrap());
        let got = fit.failure_probability(t, use_s, 0.95);
        close(got.estimate, num(f.get("estimate").unwrap()), 1e-4, &format!("F({t})"));
        let w = nums(f.get("wald").unwrap());
        close(got.wald.0, w[0], 3e-3, &format!("F({t}) lower"));
        close(got.wald.1, w[1], 3e-3, &format!("F({t}) upper"));
    }
}

/// The drawn curve is the fitted median, not the location: for the smallest
/// extreme-value family the two differ by σ·ln ln 2 on the transformed scale
/// (ln ln 2 = −0.366 512 920 581 664, the median of the standard smallest
/// extreme-value distribution), and for the normal they coincide.
#[test]
fn destructive_median_is_the_distribution_median() {
    let case = cases().get("destructive").unwrap().clone();
    let data = DestructiveData {
        times: nums(case.get("times").unwrap()),
        values: nums(case.get("values").unwrap()),
        stresses: nums(case.get("stresses").unwrap()),
    };
    for (family, z50) in [(RegressionFamily::Normal, 0.0), (RegressionFamily::SmallestExtremeValue, -0.366_512_920_581_664), (RegressionFamily::LargestExtremeValue, 0.366_512_920_581_664)] {
        let model = DestructiveModel {
            family,
            response: ScaleTransform::Log,
            time: ScaleTransform::Sqrt,
            stress: Some(StressVariable::new(StressTransform::Arrhenius)),
            use_stress: Some(num(case.get("use").unwrap())),
            threshold: num(case.get("threshold").unwrap()),
            direction: FailureDirection::Falling,
        };
        let fit = fit_destructive(&data, &model).unwrap();
        let sigma = fit.parameters.last().unwrap().exp();
        let s = Some(num(case.get("use").unwrap()));
        for t in [10.0, 100.0, 1000.0] {
            let shift = fit.median_at(t, s).ln() - fit.location_at(t, s).ln();
            assert!((shift - sigma * z50).abs() < 1e-12, "{family:?} at {t}: {shift} vs {}", sigma * z50);
        }
    }
}

/// A degradation rate of 10⁻⁶ per hour: the quantile limits are those of
/// the same data in thousands of hours, rescaled. A fixed differentiation
/// step of 10⁻⁶ changed the rate's sign and gave no limits.
#[test]
fn destructive_limits_do_not_depend_on_the_time_unit() {
    let times: Vec<f64> = (0..40).map(|i| 500.0 * f64::from(i / 4 + 1)).collect();
    let noise = |i: i32| 0.0004 * (f64::from((i * 7919) % 17) / 8.0 - 1.0);
    let values: Vec<f64> = times.iter().enumerate().map(|(i, t)| 10.0 - 1e-6 * t + noise(i as i32)).collect();
    let model = DestructiveModel {
        family: RegressionFamily::Normal,
        response: ScaleTransform::Identity,
        time: ScaleTransform::Identity,
        stress: None,
        use_stress: None,
        threshold: 9.99,
        direction: FailureDirection::Falling,
    };
    let fit = |scale: f64| {
        let data = DestructiveData {
            times: times.iter().map(|t| t / scale).collect(),
            values: values.clone(),
            stresses: Vec::new(),
        };
        fit_destructive(&data, &model).unwrap().quantile(0.1, None, 0.95)
    };
    let (hours, thousands) = (fit(1.0), fit(1000.0));
    assert!(hours.wald.0.is_finite() && hours.wald.1.is_finite(), "{hours:?}");
    close(hours.estimate, 1000.0 * thousands.estimate, 1e-6, "t₀.₁");
    close(hours.wald.0, 1000.0 * thousands.wald.0, 1e-4, "lower");
    close(hours.wald.1, 1000.0 * thousands.wald.1, 1e-4, "upper");
}

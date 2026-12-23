//! Dose–response (probit, logit, complementary log-log) analysis compared
//! with two outside references on Martin's (1942) rotenone data, the worked
//! example of Finney (1971, *Probit Analysis*), and a heterogeneous series:
//!
//! - a 50-digit mpmath fit (`tests/data/probit_reference.py`: Newton on the
//!   binomial log-likelihood, Fisher-information covariance, Fieller limits
//!   by root finding), the high-precision reference;
//! - R 4.3 `glm(binomial)` with `MASS::dose.p` effective doses and Fieller
//!   limits by `uniroot` (`tests/data/probit_reference.R`), and statsmodels
//!   0.15 `GLM`: library fits that stop at their own convergence tolerance,
//!   so they are held to 10⁻⁶ relative.

use stat_core::accuracy::record_value;
use stat_data::{JsonValue, parse_json};
use stat_discrete::{DoseResponseOptions, Link, fit_dose_response};

fn num(v: &JsonValue, key: &str) -> f64 {
    v.get(key).unwrap().as_f64().unwrap()
}

fn close(got: f64, want: f64, rel: f64, what: &str) {
    let allowed = rel * want.abs();
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want}");
}

#[test]
fn dose_response_matches_mpmath_r_and_statsmodels() {
    let reference = parse_json(include_str!("data/probit_reference.json")).unwrap();
    let dose = reference.get("dose").unwrap().as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let trials =
        reference.get("trials").unwrap().as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    for name in ["rotenone_probit", "rotenone_logit", "rotenone_cloglog", "heterogeneous_probit"] {
        let case = reference.get("cases").unwrap().get(name).unwrap();
        let link = match case.get("link").unwrap().as_str().unwrap() {
            "probit" => Link::Probit,
            "logit" => Link::Logit,
            _ => Link::ComplementaryLogLog,
        };
        let responded = case
            .get("responded")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect::<Vec<_>>();
        let options = DoseResponseOptions { link, ..DoseResponseOptions::default() };
        let fit = fit_dose_response(&dose, &responded, &trials, &options).unwrap();
        let (a, b) = fit.coefficients();
        let got = [
            ("alpha", a),
            ("beta", b),
            ("se_alpha", fit.glm.coefficients[0].std_error),
            ("se_beta", fit.glm.coefficients[1].std_error),
            ("deviance", fit.glm.deviance),
            ("chi_square", fit.chi_square),
        ];
        // Library fits stop at their convergence tolerance; the mpmath fit is
        // converged to 40 digits. The heterogeneous series' outer limits sit
        // where the Fieller quadratic is nearly flat (g close to 1), so they
        // amplify every rounding of the fit.
        let (tight, limits) = if name == "heterogeneous_probit" { (1e-9, 1e-6) } else { (1e-9, 1e-9) };
        for (tool, rel, ed_rel) in [("mpmath", tight, limits), ("R", 1e-6, 1e-4), ("statsmodels", 1e-6, 0.0)] {
            let r = case.get(tool).unwrap();
            for (key, value) in got {
                close(value, num(r, key), rel, &format!("{name} {key} vs {tool}"));
            }
            if tool == "statsmodels" {
                continue;
            }
            assert_eq!(fit.heterogeneity_applied, r.get("heterogeneity_applied").unwrap().as_bool().unwrap());
            close(fit.critical, num(r, "critical"), 1e-12, &format!("{name} critical value vs {tool}"));
            close(fit.g, num(r, "g"), rel, &format!("{name} g vs {tool}"));
            for (ed, want) in fit.effective_doses.iter().zip(r.get("effective_doses").unwrap().as_array().unwrap()) {
                let p = num(want, "p");
                assert_eq!(ed.probability, p);
                close(ed.dose, num(want, "dose"), rel, &format!("{name} ED{} vs {tool}", p * 100.0));
                close(ed.std_error, num(want, "se"), rel, &format!("{name} ED{} se vs {tool}", p * 100.0));
                let (lo, hi) = ed.fiducial.unwrap();
                let f = want.get("fiducial").unwrap().as_array().unwrap();
                close(lo, f[0].as_f64().unwrap(), ed_rel, &format!("{name} ED{} fiducial lower vs {tool}", p * 100.0));
                close(hi, f[1].as_f64().unwrap(), ed_rel, &format!("{name} ED{} fiducial upper vs {tool}", p * 100.0));
                let d = want.get("delta").unwrap().as_array().unwrap();
                close(ed.delta.0, d[0].as_f64().unwrap(), rel, &format!("{name} ED{} delta lower vs {tool}", p * 100.0));
                close(ed.delta.1, d[1].as_f64().unwrap(), rel, &format!("{name} ED{} delta upper vs {tool}", p * 100.0));
            }
        }
    }
}

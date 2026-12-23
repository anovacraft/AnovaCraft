//! Wilkinson's "Statistics Quiz" (Wilkinson 1985; Sawitzki 1994, "Testing
//! numerical reliability of data analysis systems", *Computational Statistics &
//! Data Analysis* 18(2)): the NASTY data set of nine rows whose columns are the
//! same sequence 1…9 shifted, scaled or rounded to stress summary statistics,
//! correlation and regression.
//!
//! | Column | Values |
//! |---|---|
//! | X | 1, 2, …, 9 |
//! | ZERO | 0 throughout |
//! | MISS | missing throughout |
//! | BIG | 99999991 … 99999999 |
//! | LITTLE | 0.99999991 … 0.99999999 |
//! | HUGE | 1e12 … 9e12 |
//! | TINY | 1e-12 … 9e-12 |
//! | ROUND | 0.5 … 8.5 |
//!
//! Every column but ZERO and MISS is an exact linear function of X, so all
//! their correlations are 1 and every regression on X fits exactly. The
//! reference values below were computed with exact rational arithmetic on the
//! binary64 values the test stores (Python `fractions`, square roots with
//! mpmath at 40 digits), so they are the correctly rounded answers for these
//! inputs. LITTLE and TINY are decimals that binary64 cannot store exactly; their
//! references are for the stored values (LITTLE's SD is 2.73861278608…e-8, not
//! the decimal data's 2.73861278753…e-8).

#![allow(clippy::excessive_precision)] // references carry every digit of the exact value

use stat_core::Matrix;
use stat_core::accuracy::{allowed_for_lre, record_value};
use stat_core::correlation::pearson;
use stat_core::descriptive::moments;
use stat_linear::{OlsOptions, fit_linear_model};
use stat_strd::log_relative_error;

/// Required LRE for each quantity scored relative to its reference.
const REQUIRED: f64 = 12.0;

fn x() -> Vec<f64> {
    (1..=9).map(f64::from).collect()
}

fn column(name: &str) -> Vec<f64> {
    match name {
        "X" => x(),
        "BIG" => (1..=9).map(|i| 99_999_990.0 + f64::from(i)).collect(),
        "LITTLE" => (1..=9).map(|i| format!("0.9999999{i}").parse().unwrap()).collect(),
        "HUGE" => (1..=9).map(|i| f64::from(i) * 1e12).collect(),
        "TINY" => (1..=9).map(|i| format!("{i}e-12").parse().unwrap()).collect(),
        "ROUND" => (1..=9).map(|i| f64::from(i) - 0.5).collect(),
        "ZERO" => vec![0.0; 9],
        _ => unreachable!(),
    }
}

/// (column, mean, SD, correlation with X, slope on X, intercept on X).
const REFERENCE: [(&str, f64, f64, f64, f64, f64); 6] = [
    ("X", 5.0, 2.7386127875258305673, 1.0, 1.0, 0.0),
    ("BIG", 99999995.0, 2.7386127875258305673, 1.0, 1.0, 99999990.0),
    (
        "LITTLE",
        0.99999994999999999548,
        2.7386127860843457133e-8,
        0.99999999999999999943,
        9.999999994736441522e-9,
        0.9999999000000000218,
    ),
    ("HUGE", 5000000000000.0, 2738612787525.8305673, 1.0, 1000000000000.0, 0.0),
    (
        "TINY",
        4.9999999999999999443e-12,
        2.7386127875258304938e-12,
        1.0,
        9.9999999999999997316e-13,
        7.8535485675336286405e-29,
    ),
    ("ROUND", 4.5, 2.7386127875258305673, 1.0, 1.0, -0.5),
];

fn check(failures: &mut Vec<String>, what: &str, got: f64, want: f64, allowed: f64) {
    record_value(file!(), &format!("Wilkinson NASTY {what}"), got, want, allowed);
    if (got - want).abs().is_nan() || (got - want).abs() > allowed {
        failures
            .push(format!("{what}: {got} vs {want} (allowed {allowed:e}, LRE {:.1})", log_relative_error(got, want)));
    }
}

#[test]
fn summaries_correlations_and_regressions_of_the_nasty_data() {
    let mut failures = Vec::new();
    let xs = x();
    for (name, mean, sd, r, slope, intercept) in REFERENCE {
        let v = column(name);
        let m = moments(&v).unwrap();
        check(&mut failures, &format!("{name} mean"), m.mean, mean, allowed_for_lre(mean, REQUIRED));
        check(&mut failures, &format!("{name} SD"), m.std_dev.unwrap(), sd, allowed_for_lre(sd, REQUIRED));
        if name != "X" {
            let p = pearson(&xs, &v, 0.95).unwrap();
            check(&mut failures, &format!("r(X, {name})"), p.correlation.estimate, r, allowed_for_lre(r, REQUIRED));
        }
        let fit =
            fit_linear_model(&Matrix::from_columns(std::slice::from_ref(&xs)).unwrap(), &v, &OlsOptions::default())
                .unwrap();
        let b = fit.parameters();
        check(&mut failures, &format!("{name} on X slope"), b[1].estimate, slope, allowed_for_lre(slope, REQUIRED));
        // An intercept of (nearly) zero is scored on the scale of the response.
        let scale = mean.abs().max(sd);
        let allowed = if intercept.abs() < 1e-6 * scale {
            scale * 10f64.powf(-REQUIRED)
        } else {
            allowed_for_lre(intercept, REQUIRED)
        };
        check(&mut failures, &format!("{name} on X intercept"), b[0].estimate, intercept, allowed);
        // An exact linear function of X: R² = 1 (LITTLE's too: its stored
        // values are as close to a line as binary64 allows, and the residual
        // sum of squares rounds to zero against its total).
        check(&mut failures, &format!("{name} on X R²"), fit.summary().r_squared, 1.0, 1e-12);
    }
    assert!(failures.is_empty(), "Wilkinson quiz failures:\n{}", failures.join("\n"));
}

#[test]
fn constant_and_missing_columns_fail_cleanly() {
    let xs = x();
    // ZERO: mean 0, SD 0; its correlation with anything is undefined and is
    // refused rather than returned as a number.
    let zero = column("ZERO");
    let m = moments(&zero).unwrap();
    assert_eq!((m.mean, m.std_dev), (0.0, Some(0.0)));
    assert!(pearson(&xs, &zero, 0.95).is_err(), "correlation with a constant must be refused");
    // ZERO on X: slope and intercept exactly 0, residuals 0.
    let fit =
        fit_linear_model(&Matrix::from_columns(std::slice::from_ref(&xs)).unwrap(), &zero, &OlsOptions::default())
            .unwrap();
    assert_eq!(fit.parameters()[1].estimate, 0.0);
    assert_eq!(fit.parameters()[0].estimate, 0.0);
    // MISS: every value missing. Summaries refuse it instead of returning NaN
    // dressed as a result.
    let miss = vec![f64::NAN; 9];
    assert!(moments(&miss).is_err() || moments(&miss).is_ok_and(|m| m.n == 0), "all-missing column");
}

#[test]
fn polynomials_in_x_are_fitted_exactly() {
    // Wilkinson's polynomial test in the form least squares can answer: with
    // nine points, Y = 1 + X + X² + … + X⁷ regressed on X, …, X⁷ (eight
    // parameters, one residual degree of freedom) has every coefficient exactly
    // 1, though the powers are nearly collinear (X⁷ reaches 4.8e6). Y is a sum
    // of integers below 2⁵³, so it is stored exactly.
    let xs = x();
    let powers: Vec<Vec<f64>> = (1..=7).map(|k| xs.iter().map(|v| v.powi(k)).collect()).collect();
    let y: Vec<f64> = xs.iter().map(|v| (0..=7).map(|k| v.powi(k)).sum()).collect();
    let fit = fit_linear_model(&Matrix::from_columns(&powers).unwrap(), &y, &OlsOptions::default()).unwrap();
    let mut failures = Vec::new();
    for (k, p) in fit.parameters().iter().enumerate() {
        check(&mut failures, &format!("polynomial coefficient of X^{k}"), p.estimate, 1.0, allowed_for_lre(1.0, 8.0));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    // X on X², …, X⁹ with an intercept has as many parameters as points, which
    // leaves no residual degrees of freedom: refused, not reported as a fit.
    let saturated: Vec<Vec<f64>> = (2..=9).map(|k| xs.iter().map(|v| v.powi(k)).collect()).collect();
    let refused = fit_linear_model(&Matrix::from_columns(&saturated).unwrap(), &xs, &OlsOptions::default());
    assert!(refused.is_err(), "a saturated fit must be refused");
}

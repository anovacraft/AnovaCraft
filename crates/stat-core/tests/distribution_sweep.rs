//! Distribution sweep: the catalogue's distribution function, its complement
//! and the quantile, scored against 50-digit mpmath references
//! (`tests/data/distribution_sweep.py`) over ordinary and extreme parameters
//! and probabilities from 1e-300 to 1 − 1e-12.
//!
//! Every value is scored by its log relative error (LRE, McCullough 1998) and
//! recorded for the validation study. The test fails when any value falls
//! below the accuracy this file requires of its kind (see `required`).

use stat_core::accuracy::{allowed_for_lre, log_relative_error, record_value};
use stat_core::catalog::{Distribution, Family};

const DATA: &str = include_str!("data/distribution_sweep.txt");

/// One reference line.
struct Case<'a> {
    family: &'a str,
    params: Vec<f64>,
    kind: &'a str,
    arg: f64,
    reference: f64,
}

fn cases() -> Vec<Case<'static>> {
    DATA.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split('|').collect();
            assert_eq!(f.len(), 5, "bad line {line}");
            Case {
                family: f[0],
                params: f[1].split(',').map(|v| v.parse().unwrap()).collect(),
                kind: f[2],
                arg: f[3].parse().unwrap(),
                reference: f[4].trim().parse().unwrap(),
            }
        })
        .collect()
}

/// The digits required of each kind of value: eleven for distribution
/// functions, their complements and continuous quantiles (wherever the result
/// is a normal binary64 number; the references are for the exact binary64
/// inputs, so no representation error enters), and an exact whole number for
/// a discrete quantile.
fn required(case: &Case<'_>, discrete: bool) -> f64 {
    if case.kind == "quantile" && discrete { 15.0 } else { 11.0 }
}

#[test]
fn catalogue_matches_fifty_digit_references() {
    let cases = cases();
    assert!(cases.len() > 500, "only {} reference values", cases.len());
    let mut failures = Vec::new();
    let mut worst: Vec<(f64, String)> = Vec::new();
    for case in &cases {
        let family = Family::from_key(case.family).unwrap_or_else(|| panic!("unknown family {}", case.family));
        let dist = Distribution::new(family, &case.params).unwrap();
        let computed = match case.kind {
            "cdf" => dist.cdf(case.arg),
            "sf" => dist.sf(case.arg),
            "quantile" => dist.quantile(case.arg).unwrap_or(f64::NAN),
            other => panic!("unknown kind {other}"),
        };
        let need = required(case, family.is_discrete());
        let label = format!(
            "{}({}) {} at {:e}",
            case.family,
            case.params.iter().map(|p| format!("{p}")).collect::<Vec<_>>().join(", "),
            case.kind,
            case.arg
        );
        record_value(file!(), &label, computed, case.reference, allowed_for_lre(case.reference, need));
        let lre = log_relative_error(computed, case.reference);
        worst.push((lre, format!("{label}: {computed:e} vs {:e}", case.reference)));
        if lre < need {
            failures.push(format!("{label}: LRE {lre:.1} < {need} ({computed:e} vs {:e})", case.reference));
        }
    }
    worst.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (lre, what) in worst.iter().take(15) {
        eprintln!("LRE {lre:5.1}  {what}");
    }
    assert!(
        failures.is_empty(),
        "{} of {} values below the required accuracy:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

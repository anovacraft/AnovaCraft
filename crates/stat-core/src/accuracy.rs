//! Accuracy scoring and the validation results record.
//!
//! Numerical accuracy is reported as the **log relative error** (LRE) of a
//! computed value `c` against a reference value `r` (McCullough 1998,
//! "Assessing the reliability of statistical software: Part I",
//! *The American Statistician* 52(4)):
//!
//! ```text
//! LRE(c, r) = −log₁₀(|c − r| / |r|)   when r ≠ 0
//! LRE(c, 0) = −log₁₀(|c|)             (log absolute error)
//! ```
//!
//! It is roughly the number of significant digits the two values share. It is
//! capped at [`MAX_LRE`] (binary64 carries about 15.95 decimal digits, and
//! published reference values rarely carry more than 15) and floored at zero.
//!
//! # Validation record
//!
//! Reference tests call [`record`] for every value they compare with an outside
//! reference. When the environment variable [`RESULTS_ENV`]
//! (`ANOVACRAFT_VALIDATION_OUT`) names a file, each call appends one JSON line
//! to it describing the comparison: where it was made, what was compared, the
//! two values, the error allowed and the LRE achieved. `validation/run-all.sh`
//! collects these lines from the whole test suite and summarizes them for the
//! validation study. When the variable is unset, [`record`] does nothing beyond
//! one cached environment lookup, so ordinary test runs are unaffected.
//!
//! [`record`] never asserts: the calling test keeps its own assertion, so the
//! record shows the achieved accuracy whether the check passes or fails.
//!
//! # Failure modes
//!
//! Writing the record is best effort. If the file cannot be opened or written,
//! the line is dropped and a message is printed to standard error once; the
//! test itself is unaffected.

use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Largest LRE reported: about the number of decimal digits binary64 carries
/// and the most that published reference values provide.
pub const MAX_LRE: f64 = 15.0;

/// Environment variable naming the file that [`record`] appends to.
pub const RESULTS_ENV: &str = "ANOVACRAFT_VALIDATION_OUT";

/// Log relative error of `computed` against `reference`, in `[0, MAX_LRE]`.
///
/// Uses the relative error when `reference` is non-zero and the absolute error
/// when it is zero. Returns `0.0` when `computed` is not finite (unless both
/// values are the same infinity, which scores [`MAX_LRE`]) or when the values
/// share no significant digit.
#[must_use]
pub fn log_relative_error(computed: f64, reference: f64) -> f64 {
    if computed == reference {
        return MAX_LRE;
    }
    if !computed.is_finite() || !reference.is_finite() {
        return 0.0;
    }
    let err = if reference == 0.0 { computed.abs() } else { ((computed - reference) / reference).abs() };
    if err == 0.0 { MAX_LRE } else { (-err.log10()).clamp(0.0, MAX_LRE) }
}

/// One comparison of a computed value with a reference value.
#[derive(Debug, Clone, Copy)]
pub struct Check<'a> {
    /// Source file of the test making the comparison (pass `file!()`).
    pub source: &'a str,
    /// What was compared, for example `"Longley B3 estimate"`.
    pub quantity: &'a str,
    /// The value AnovaCraft computed.
    pub computed: f64,
    /// The reference value (certified, published or from other software).
    pub reference: f64,
    /// Largest absolute difference the test accepts, `|computed − reference| ≤ allowed`.
    /// Tests that state a relative tolerance pass `tol × scale` with the scale they use.
    pub allowed: f64,
}

impl Check<'_> {
    /// Whether the difference is within the allowed error (both values the
    /// same infinity, or both NaN where a test expects NaN, also pass).
    #[must_use]
    pub fn passes(&self) -> bool {
        self.computed == self.reference
            || (self.computed.is_nan() && self.reference.is_nan())
            || (self.computed - self.reference).abs() <= self.allowed
    }

    /// The comparison as one line of JSON (no trailing newline).
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut s = String::with_capacity(256);
        s.push_str("{\"source\":");
        push_json_string(&mut s, self.source);
        s.push_str(",\"quantity\":");
        push_json_string(&mut s, self.quantity);
        s.push_str(",\"computed\":");
        push_json_number(&mut s, self.computed);
        s.push_str(",\"reference\":");
        push_json_number(&mut s, self.reference);
        s.push_str(",\"allowed\":");
        push_json_number(&mut s, self.allowed);
        s.push_str(",\"lre\":");
        push_json_number(&mut s, log_relative_error(self.computed, self.reference));
        s.push_str(",\"required_lre\":");
        push_json_number(&mut s, required_lre(self.reference, self.allowed));
        let _ = write!(s, ",\"pass\":{}}}", self.passes());
        s
    }
}

/// The LRE that the allowed error corresponds to at this reference value.
fn required_lre(reference: f64, allowed: f64) -> f64 {
    if allowed.is_nan() || allowed <= 0.0 {
        return MAX_LRE;
    }
    let scale = if reference == 0.0 || !reference.is_finite() { 1.0 } else { reference.abs() };
    (-(allowed / scale).log10()).clamp(0.0, MAX_LRE)
}

fn push_json_number(s: &mut String, v: f64) {
    if v.is_finite() {
        // `{:?}` prints the shortest representation that reads back exactly.
        let _ = write!(s, "{v:?}");
    } else if v.is_nan() {
        s.push_str("\"NaN\"");
    } else if v > 0.0 {
        s.push_str("\"Infinity\"");
    } else {
        s.push_str("\"-Infinity\"");
    }
}

fn push_json_string(s: &mut String, text: &str) {
    s.push('"');
    for c in text.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

fn results_path() -> Option<&'static PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os(RESULTS_ENV).filter(|v| !v.is_empty()).map(PathBuf::from)).as_ref()
}

/// Whether comparisons are being recorded (the results variable is set).
#[must_use]
pub fn recording() -> bool {
    results_path().is_some()
}

/// Append `check` to the validation record, if one is being kept.
///
/// Each call writes one complete line with a single append, so lines from
/// test threads and test binaries running at the same time do not interleave.
pub fn record(check: &Check<'_>) {
    let Some(path) = results_path() else { return };
    let mut line = check.to_json();
    line.push('\n');
    let written =
        OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| f.write_all(line.as_bytes()));
    if let Err(e) = written {
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            eprintln!("validation record: cannot write {}: {e}", path.display());
        }
    }
}

/// The absolute error that corresponds to `lre` correct digits at `reference`
/// (its inverse is the `required_lre` written with each record).
#[must_use]
pub fn allowed_for_lre(reference: f64, lre: f64) -> f64 {
    let scale = if reference == 0.0 || !reference.is_finite() { 1.0 } else { reference.abs() };
    scale * 10f64.powf(-lre)
}

/// Shorthand for [`record`]: `source` is the test's `file!()`, `allowed` the
/// absolute error it accepts.
pub fn record_value(source: &str, quantity: &str, computed: f64, reference: f64, allowed: f64) {
    if recording() {
        record(&Check { source, quantity, computed, reference, allowed });
    }
}

/// [`record_value`] for each pair of `computed` and `reference`, labelled
/// `quantity[i]`, every one allowed the same absolute error.
pub fn record_values(source: &str, quantity: &str, computed: &[f64], reference: &[f64], allowed: f64) {
    if recording() {
        for (i, (&c, &r)) in computed.iter().zip(reference).enumerate() {
            record(&Check { source, quantity: &format!("{quantity}[{i}]"), computed: c, reference: r, allowed });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lre_counts_shared_digits() {
        assert_eq!(log_relative_error(1.0, 1.0), MAX_LRE);
        assert!((log_relative_error(1.000_001, 1.0) - 6.0).abs() < 1e-6);
        assert!((log_relative_error(1e-9, 0.0) - 9.0).abs() < 1e-9);
        assert_eq!(log_relative_error(f64::NAN, 1.0), 0.0);
        assert_eq!(log_relative_error(5.0, 1.0), 0.0);
        assert_eq!(log_relative_error(f64::INFINITY, f64::INFINITY), MAX_LRE);
        assert_eq!(log_relative_error(f64::INFINITY, 1.0), 0.0);
    }

    #[test]
    fn json_line_is_valid_and_complete() {
        let c = Check {
            source: "crates/x/tests/a.rs",
            quantity: "say \"hi\"\n",
            computed: 1.5,
            reference: 1.5000015,
            allowed: 1e-5,
        };
        let j = c.to_json();
        assert!(j.starts_with("{\"source\":\"crates/x/tests/a.rs\",\"quantity\":\"say \\\"hi\\\"\\n\""), "{j}");
        assert!(j.contains("\"computed\":1.5,"), "{j}");
        assert!(j.contains("\"pass\":true}"), "{j}");
        let lre = log_relative_error(1.5, 1.5000015);
        assert!((lre - 6.0).abs() < 1e-6);
        let bad = Check { allowed: 1e-9, ..c };
        assert!(bad.to_json().ends_with("\"pass\":false}"));
        let nan = Check { computed: f64::NAN, ..c };
        assert!(nan.to_json().contains("\"computed\":\"NaN\""));
    }

    #[test]
    fn required_lre_matches_the_allowed_error() {
        assert!((required_lre(2.0, 2e-8) - 8.0).abs() < 1e-12);
        assert!((required_lre(0.0, 1e-6) - 6.0).abs() < 1e-12);
        assert_eq!(required_lre(1.0, 0.0), MAX_LRE);
        assert!((required_lre(-3.0, allowed_for_lre(-3.0, 9.5)) - 9.5).abs() < 1e-12);
    }
}

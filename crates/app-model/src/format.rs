//! Number formatting for report tables.
//!
//! Reports round their numbers for reading (`format_number`'s `sig`
//! significant digits, p-values to four decimals). Validation needs the
//! numbers as computed, so [`with_full_precision`] runs a closure in which
//! every formatter here writes the shortest decimal that reads back to the
//! exact binary64 value instead. The switch is per thread and is restored
//! when the closure returns or panics, so reports built on other threads
//! (the app's own) are never affected.

use std::cell::Cell;

thread_local! {
    static FULL_PRECISION: Cell<bool> = const { Cell::new(false) };
}

/// Whether report numbers on this thread are written at full precision.
#[must_use]
pub fn full_precision() -> bool {
    FULL_PRECISION.with(Cell::get)
}

/// Run `f` with report numbers on this thread written at full precision when
/// `on` is true (and rounded as usual when false), restoring the previous
/// setting afterwards.
pub fn with_full_precision<R>(on: bool, f: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            FULL_PRECISION.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(FULL_PRECISION.with(|c| c.replace(on)));
    f()
}

/// `v` as the shortest decimal that reads back to the same binary64 value:
/// plain notation from 10⁻⁵ to 10¹⁶, scientific outside it.
#[must_use]
pub fn format_exact(v: f64) -> String {
    let a = v.abs();
    if a == 0.0 || (1e-5..1e16).contains(&a) { format!("{v}") } else { format!("{v:e}") }
}

/// Format `v` with about `sig` significant digits, switching to scientific
/// notation for very large or very small magnitudes. Trailing zeros are trimmed.
#[must_use]
pub fn format_number(v: f64, sig: usize) -> String {
    if v.is_nan() {
        return "—".to_owned();
    }
    if v.is_infinite() {
        return if v > 0.0 { "∞".to_owned() } else { "−∞".to_owned() };
    }
    if v == 0.0 {
        return "0".to_owned();
    }
    if full_precision() {
        return format_exact(v);
    }
    let sig = sig.max(1);
    let magnitude = v.abs().log10().floor() as i32;
    if !(-4..9).contains(&magnitude) {
        return format!("{:.*e}", sig - 1, v);
    }
    let decimals = (sig as i32 - 1 - magnitude).max(0) as usize;
    trim_zeros(format!("{v:.decimals$}"))
}

/// Format a p-value: four decimals down to 0.0001, then two significant digits
/// in scientific notation (so very small p-values remain informative).
#[must_use]
pub fn format_p_value(p: f64) -> String {
    if p.is_nan() {
        "—".to_owned()
    } else if p == 0.0 {
        "0".to_owned()
    } else if full_precision() {
        format_exact(p)
    } else if p >= 1e-4 {
        format!("{p:.4}")
    } else {
        format!("{p:.1e}")
    }
}

/// Format `v` with a fixed number of decimals (percentages, proportions,
/// diagnostics), or exactly under [`with_full_precision`].
#[must_use]
pub fn format_fixed(v: f64, decimals: usize) -> String {
    if full_precision() && v.is_finite() { format_exact(v) } else { format!("{v:.decimals$}") }
}

/// Format an optional value, using "—" for `None`.
#[must_use]
pub fn format_optional(v: Option<f64>, sig: usize) -> String {
    v.map_or_else(|| "—".to_owned(), |x| format_number(x, sig))
}

fn trim_zeros(s: String) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_precision_writes_exact_values_only_inside_the_closure() {
        let x = 0.1 + 0.2;
        assert_eq!(format_number(x, 4), "0.3");
        assert_eq!(with_full_precision(true, || format_number(x, 4)), "0.30000000000000004");
        assert_eq!(with_full_precision(true, || format_p_value(3.2e-9)), "3.2e-9");
        assert_eq!(with_full_precision(true, || format_number(12.0, 4)), "12");
        assert_eq!(with_full_precision(true, || format_number(-1.5e300, 4)), "-1.5e300");
        assert_eq!(with_full_precision(true, || format_number(f64::NAN, 4)), "—");
        for v in [std::f64::consts::PI, -2.5e-7, 123_456_789.123_456_78, 7.0e15, 1.0e16] {
            let back: f64 = with_full_precision(true, || format_number(v, 3)).parse().unwrap();
            assert_eq!(back.to_bits(), v.to_bits(), "{v}");
        }
        let nested = with_full_precision(true, || with_full_precision(false, || format_number(x, 4)));
        assert_eq!(nested, "0.3");
        assert!(!full_precision());
        let _ = std::panic::catch_unwind(|| with_full_precision(true, || panic!("boom")));
        assert!(!full_precision(), "restored after a panic");
    }

    #[test]
    fn numbers() {
        assert_eq!(format_number(1.234_567_8, 4), "1.235");
        assert_eq!(format_number(1234.5, 6), "1234.5");
        assert_eq!(format_number(-0.000_123_456, 3), "-0.000123");
        assert_eq!(format_number(2.0, 6), "2");
        assert_eq!(format_number(1.5e-7, 3), "1.50e-7");
        assert_eq!(format_number(-3_482_258.634_6, 6), "-3482259");
        assert_eq!(format_number(-3_482_258.634_6, 9), "-3482258.63");
        assert_eq!(format_number(4.2e12, 3), "4.20e12");
        assert_eq!(format_number(0.0, 6), "0");
        assert_eq!(format_number(f64::NAN, 6), "—");
    }

    #[test]
    fn p_values() {
        assert_eq!(format_p_value(0.031_234), "0.0312");
        assert_eq!(format_p_value(0.000_1), "0.0001");
        assert_eq!(format_p_value(3.2e-15), "3.2e-15");
        assert_eq!(format_optional(None, 4), "—");
    }
}

//! Stem-and-leaf displays (Tukey, *Exploratory Data Analysis*, 1977, ch. 1).
//!
//! Each value is cut, not rounded, to a whole number of leaf units; its last
//! digit is the leaf and the digits before it are the stem. The display
//! aims at about `⌊10·log₁₀ n⌋` lines (Velleman & Hoaglin, *Applications,
//! Basics, and Computing of Exploratory Data Analysis*, 1981, ch. 1), so a
//! line covers 10, 2 or 5 leaf digits: one, five or two lines per stem. Lines
//! that split a stem are marked as Tukey marks them: `*` (leaves 0–1), `t`
//! (2–3), `f` (4–5), `s` (6–7) and `.` (8–9) with five lines per stem, `*`
//! (0–4) and `.` (5–9) with two. Values outside the inner fences (more than
//! 1.5 interquartile ranges beyond the quartiles of Tukey's hinges) are
//! listed apart on `LO` and `HI` lines rather than stretching the display.
//! Negative values have their own stems, `-0` included. The depth of a line
//! is the count of values from the nearer end of the batch up to and
//! including that line; the line holding the median shows its own count in
//! parentheses instead.

use crate::error::{Result, StatError};

/// One line of a stem-and-leaf display.
#[derive(Debug, Clone, PartialEq)]
pub struct StemLine {
    /// Depth: values from the nearer end up to this line, or `(k)` for the
    /// line holding the median.
    pub depth: String,
    /// The stem with its line mark (`12`, `-0`, `3*`, `3t`, `LO`, `HI`).
    pub stem: String,
    /// Leaf digits in increasing order of value, or the listed values on a
    /// `LO` or `HI` line.
    pub leaves: String,
    /// Number of values on the line.
    pub count: usize,
}

/// A stem-and-leaf display.
#[derive(Debug, Clone, PartialEq)]
pub struct StemAndLeaf {
    /// Lines from the smallest values to the largest.
    pub lines: Vec<StemLine>,
    /// Size of one leaf digit (a power of ten).
    pub leaf_unit: f64,
    /// Leaf digits each line covers (10: one line per stem; 2: five; 5: two).
    pub digits_per_line: u32,
    /// Values shown (non-finite values are left out).
    pub n: usize,
}

impl StemAndLeaf {
    /// A key such as `12|3 means 1.23` for this display's leaf unit.
    #[must_use]
    pub fn key(&self) -> String {
        let shown = 123.0 * self.leaf_unit;
        format!("Leaf unit {}: 12|3 means {}", format_unit(self.leaf_unit), format_unit(shown))
    }
}

fn format_unit(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let e = x.abs().log10().floor() as i32;
    let decimals = usize::try_from((-e).max(0)).unwrap_or(0) + 2;
    let s = format!("{x:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s }
}

/// Tukey's hinges (the medians of the lower and upper halves, the median
/// itself included in both when n is odd).
fn hinges(sorted: &[f64]) -> (f64, f64) {
    let n = sorted.len();
    let median_of = |v: &[f64]| {
        let m = v.len();
        if m % 2 == 1 { v[m / 2] } else { 0.5 * (v[m / 2 - 1] + v[m / 2]) }
    };
    let half = n.div_ceil(2);
    (median_of(&sorted[..half]), median_of(&sorted[n - half..]))
}

/// A value's place in units of `unit`: sign and magnitude cut toward zero
/// (with a tolerance of a few ulps, so 0.3 / 0.1 counts as 3).
fn cut(x: f64, unit: f64) -> (bool, u64) {
    let v = (x / unit).abs();
    let v = (v * (1.0 + 4.0 * f64::EPSILON)).floor();
    (x < 0.0, if v.is_finite() && v < 9e15 { v as u64 } else { 9_000_000_000_000_000 })
}

/// Build the stem-and-leaf display of `values` (non-finite values are left
/// out). `lines` overrides the target number of lines (`None`: about
/// `⌊10·log₁₀ n⌋`, at least 1).
///
/// # Errors
/// [`StatError::InsufficientData`] when no value is finite.
pub fn stem_and_leaf(values: &[f64], lines: Option<usize>) -> Result<StemAndLeaf> {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return Err(StatError::InsufficientData { required: 1, found: 0 });
    }
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let (h1, h3) = hinges(&sorted);
    let step = 1.5 * (h3 - h1);
    let (lo_fence, hi_fence) = (h1 - step, h3 + step);
    let low: Vec<f64> = sorted.iter().copied().filter(|v| *v < lo_fence).collect();
    let high: Vec<f64> = sorted.iter().copied().filter(|v| *v > hi_fence).collect();
    let body: Vec<f64> = sorted.iter().copied().filter(|v| *v >= lo_fence && *v <= hi_fence).collect();
    let (min, max) = (body[0], body[body.len() - 1]);
    let target = lines.unwrap_or_else(|| ((10.0 * (n as f64).log10()).floor() as usize).max(1)).max(1);
    // Smallest line width 10^k, 2 × 10^k or 5 × 10^k giving at most
    // `target` lines. A width of 10^k is one line per stem with leaf unit
    // 10^(k−1) (written m = 10, the digits a line covers); the others keep
    // leaf unit 10^k with five (m = 2) or two (m = 5) lines per stem. When
    // every value shown is the same, the leaf is its leading digit (1 for 0).
    let range = max - min;
    let (unit, m) = if range > 0.0 {
        let raw = range / target as f64;
        let mut k = raw.log10().floor() as i32 - 1;
        'search: loop {
            for m in [10u32, 2, 5] {
                let unit = if m == 10 { 10f64.powi(k - 1) } else { 10f64.powi(k) };
                let width = f64::from(m) * unit;
                if width * target as f64 >= range * (1.0 - 1e-12) {
                    // Lines actually spanned, counting partial ones at the ends.
                    let place = |x: f64| line_of(cut(x, unit), m);
                    if (place(max) - place(min) + 1) as usize <= target.max(1) || k > 300 {
                        break 'search (unit, m);
                    }
                }
            }
            k += 1;
        }
    } else if min == 0.0 {
        (1.0, 10)
    } else {
        (10f64.powi(min.abs().log10().floor() as i32), 10)
    };
    let per_stem = 10 / m;
    let mut out: Vec<StemLine> = Vec::new();
    let (first, last) = (line_of(cut(min, unit), m), line_of(cut(max, unit), m));
    let mut by_line: std::collections::BTreeMap<i64, Vec<u64>> = std::collections::BTreeMap::new();
    for &x in &body {
        let c = cut(x, unit);
        by_line.entry(line_of(c, m)).or_default().push(c.1 % 10);
    }
    if !low.is_empty() {
        out.push(StemLine { depth: String::new(), stem: "LO".to_owned(), leaves: list(&low), count: low.len() });
    }
    for line in first..=last {
        let leaves = by_line.get(&line).cloned().unwrap_or_default();
        let (neg, stem, sub) = if line < 0 {
            let l = u64::try_from(-line - 1).unwrap_or(0);
            (true, l / u64::from(per_stem), l % u64::from(per_stem))
        } else {
            let l = u64::try_from(line).unwrap_or(0);
            (false, l / u64::from(per_stem), l % u64::from(per_stem))
        };
        let mark = match (m, sub) {
            (10, _) => "",
            (2, 0) => "*",
            (2, 1) => "t",
            (2, 2) => "f",
            (2, 3) => "s",
            (2, _) => ".",
            (_, 0) => "*",
            _ => ".",
        };
        let digits: String = leaves.iter().map(|d| char::from(b'0' + u8::try_from(*d).unwrap_or(0))).collect();
        out.push(StemLine {
            depth: String::new(),
            stem: format!("{}{stem}{mark}", if neg { "-" } else { "" }),
            leaves: digits,
            count: leaves.len(),
        });
    }
    if !high.is_empty() {
        out.push(StemLine { depth: String::new(), stem: "HI".to_owned(), leaves: list(&high), count: high.len() });
    }
    set_depths(&mut out, n);
    Ok(StemAndLeaf { lines: out, leaf_unit: unit, digits_per_line: m, n })
}

/// The line index of a cut value: lines ascend with value; negative lines
/// are below −1, so `-0` lines sit just under `0`.
fn line_of((neg, mag): (bool, u64), m: u32) -> i64 {
    let per_stem = u64::from(10 / m);
    let stem = mag / 10;
    let sub = (mag % 10) / u64::from(m);
    let l = i64::try_from(stem * per_stem + sub).unwrap_or(i64::MAX / 2);
    if neg { -l - 1 } else { l }
}

fn list(v: &[f64]) -> String {
    v.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(", ")
}

/// Depths counted from the nearer end; the median's line shows `(count)`.
fn set_depths(lines: &mut [StemLine], n: usize) {
    let mut below = 0usize;
    for line in lines.iter_mut() {
        let above = n - below - line.count;
        // The median's position(s): values below and above are both < n/2
        // once this line is included from either side.
        if line.count > 0 && 2 * below < n && 2 * above < n {
            line.depth = format!("({})", line.count);
        } else if 2 * (below + line.count) <= n {
            line.depth = (below + line.count).to_string();
        } else {
            line.depth = (n - below).to_string();
        }
        below += line.count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(s: &StemAndLeaf) -> Vec<(String, String, String)> {
        s.lines.iter().map(|l| (l.depth.clone(), l.stem.clone(), l.leaves.clone())).collect()
    }

    /// Twenty values from 12 to 57 give ⌊10·log₁₀ 20⌋ = 13 lines at most:
    /// width 5 (two lines per stem) spans 10* … 50. in 10 lines.
    #[test]
    fn two_lines_per_stem_with_depths() {
        let v = [12.0, 15.0, 18.0, 21.0, 22.0, 24.0, 26.0, 27.0, 29.0, 31.0, 33.0, 33.0, 35.0, 38.0, 41.0, 44.0, 46.0, 52.0, 55.0, 57.0];
        let s = stem_and_leaf(&v, None).unwrap();
        assert_eq!((s.leaf_unit, s.digits_per_line, s.n), (1.0, 5, 20));
        let r = rows(&s);
        let want = [
            ("1", "1*", "2"),
            ("3", "1.", "58"),
            ("6", "2*", "124"),
            ("9", "2.", "679"),
            ("(3)", "3*", "133"),
            ("8", "3.", "58"),
            ("6", "4*", "14"),
            ("4", "4.", "6"),
            ("3", "5*", "2"),
            ("2", "5.", "57"),
        ];
        // Depths: 1, 3, 6, 9 from below; the median (between the 10th and
        // 11th values, 31 and 33) is on 3*; above it counted from the top.
        assert_eq!(r.len(), want.len());
        for (got, w) in r.iter().zip(want) {
            assert_eq!((got.1.as_str(), got.2.as_str()), (w.1, w.2));
        }
        let depths: Vec<&str> = r.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(depths, ["1", "3", "6", "9", "(3)", "8", "6", "4", "3", "2"]);
        assert!(s.key().starts_with("Leaf unit 1: 12|3 means 123"));
    }

    /// Decimals are cut, not rounded; negative values get their own stems
    /// with `-0` below `0`; outliers go to LO and HI.
    #[test]
    fn cuts_negatives_and_outliers() {
        let v = [-1.27, -0.35, -0.04, 0.0, 0.3, 0.38, 0.99, 1.04, 1.5, 1.61, 2.2, 2.29, 30.0];
        let s = stem_and_leaf(&v, Some(10)).unwrap();
        let r = rows(&s);
        assert_eq!(r.last().unwrap().1, "HI");
        assert_eq!(r.last().unwrap().2, "30");
        assert!(r.iter().any(|x| x.1.starts_with("-0")));
        // Every shown leaf rebuilds its value cut to the leaf unit.
        let total: usize = s.lines.iter().map(|l| l.count).sum();
        assert_eq!(total, v.len());
        assert_eq!(rows(&s)[..3].iter().map(|x| (x.1.as_str(), x.2.as_str())).collect::<Vec<_>>(), [
            ("-1*", "2"),
            ("-0.", ""),
            ("-0*", "30")
        ]);
        assert_eq!(rows(&s)[3].1, "0*");
        assert_eq!(rows(&s)[3].2, "033");
        // 0.3 / 0.1 is 3 (not 2.999…), and 0.7 / 0.1 is 7.
        assert_eq!(cut(0.3, 0.1), (false, 3));
        assert_eq!(cut(0.7, 0.1), (false, 7));
        assert_eq!(cut(-0.29, 0.1), (true, 2));
        // All equal: one line.
        let c = stem_and_leaf(&[5.0; 4], None).unwrap();
        assert_eq!(c.lines.iter().filter(|l| l.count > 0).count(), 1);
        assert!(stem_and_leaf(&[f64::NAN], None).is_err());
    }

    /// A line width that is a power of ten is one line per stem, with the
    /// next digit as the leaf (not ten lines of one repeated digit).
    #[test]
    fn power_of_ten_width_is_one_line_per_stem() {
        let v: Vec<f64> = (10..20).flat_map(|x| [f64::from(x), f64::from(x)]).chain([20.0, 25.0]).collect();
        let s = stem_and_leaf(&v, Some(3)).unwrap();
        assert_eq!((s.leaf_unit, s.digits_per_line), (1.0, 10));
        let r = rows(&s);
        assert_eq!(r.iter().map(|x| (x.1.as_str(), x.2.as_str())).collect::<Vec<_>>(), [
            ("1", "00112233445566778899"),
            ("2", "05")
        ]);
        assert!(s.key().starts_with("Leaf unit 1: 12|3 means 123"));
    }

    /// Every value shown equal to 0 (a constant column, or counts whose
    /// hinges are both 0): leaf unit 1, one line `0|000…`.
    #[test]
    fn all_zero_values_shown() {
        let s = stem_and_leaf(&[0.0; 5], None).unwrap();
        assert_eq!(s.leaf_unit, 1.0);
        let r = rows(&s);
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].1.as_str(), r[0].2.as_str()), ("0", "00000"));
        assert_eq!(s.key(), "Leaf unit 1: 12|3 means 123");
        let counts = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 7.0];
        let z = stem_and_leaf(&counts, None).unwrap();
        let r = rows(&z);
        assert_eq!((r[0].1.as_str(), r[0].2.as_str()), ("0", "00000000"));
        assert_eq!((r[1].1.as_str(), r[1].2.as_str()), ("HI", "3, 7"));
        let c = stem_and_leaf(&[0.25; 3], None).unwrap();
        assert_eq!(c.leaf_unit, 0.1);
        assert_eq!(rows(&c)[0].2, "222");
    }
}

//! Stata data files (`.dta`), formats 113 to 119, read from the format
//! description Stata publishes (`help dta`, "Description of .dta file
//! format"; formats 113–115 in the Stata 8–12 manuals).
//!
//! * **Formats 113, 114 and 115** (Stata 8 to 12) are a fixed binary header
//!   (format, byte order, variable and observation counts, data label, time
//!   stamp) followed by the descriptors (type list, names, sort list,
//!   display formats, value-label names), variable labels, expansion
//!   fields, the data and the value-label tables.
//! * **Formats 117, 118 and 119** (Stata 13 and later) wrap the same parts
//!   in `<tag>` sections located through a map of 14 file offsets; 118 and
//!   119 store text as UTF-8 and allow longer names and labels, 119 allows
//!   more than 32,767 variables. Long strings (`strL`) are stored once, in
//!   the `<strls>` section, and each cell refers to one by its
//!   (variable, observation) key.
//!
//! Text before format 118 is decoded as Windows-1252. Numbers are read in
//! the file's byte order. Stata's missing values (`.` and the extended
//! missing values `.a`–`.z`, coded above the largest valid value of each
//! storage type) become missing. Columns with a value-label table keep their
//! numeric codes, with the labels attached as value labels and the column
//! nominal. Columns displayed with a date format (`%td`, `%tc`, `%tC`,
//! `%tw`, `%tm`, `%tq`, `%th`, `%ty`) become date or date-time columns
//! (Stata counts from 1 January 1960).

use std::collections::{BTreeMap, HashMap};

use stat_data::temporal::{TemporalDisplay, TemporalFormat, seconds_from_civil};
use stat_data::{Column, ColumnData, DataTable, MeasurementLevel, format_number};

use super::ForeignError;
use super::bytes::{Cursor, Order, decode, fixed_text, uint};

/// A variable's storage type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StorageType {
    Byte,
    Int,
    Long,
    Float,
    Double,
    /// Fixed-width text of this many bytes.
    Str(usize),
    /// A long string stored in the `<strls>` section.
    StrL,
}

impl StorageType {
    fn width(self) -> usize {
        match self {
            Self::Byte => 1,
            Self::Int => 2,
            Self::Long | Self::Float => 4,
            Self::Double | Self::StrL => 8,
            Self::Str(n) => n,
        }
    }

    fn old(code: u8) -> Result<Self, ForeignError> {
        Ok(match code {
            1..=244 => Self::Str(usize::from(code)),
            251 => Self::Byte,
            252 => Self::Int,
            253 => Self::Long,
            254 => Self::Float,
            255 => Self::Double,
            _ => return Err(ForeignError(format!("unknown variable type code {code}"))),
        })
    }

    fn new(code: u16) -> Result<Self, ForeignError> {
        Ok(match code {
            1..=2045 => Self::Str(usize::from(code)),
            32768 => Self::StrL,
            65526 => Self::Double,
            65527 => Self::Float,
            65528 => Self::Long,
            65529 => Self::Int,
            65530 => Self::Byte,
            _ => return Err(ForeignError(format!("unknown variable type code {code}"))),
        })
    }
}

/// Everything about the file except the data values.
struct Layout {
    version: u16,
    order: Order,
    nobs: usize,
    types: Vec<StorageType>,
    names: Vec<String>,
    formats: Vec<String>,
    label_names: Vec<String>,
    var_labels: Vec<String>,
    data_start: usize,
    /// Offset of `<strls>` (formats 117+).
    strls: Option<usize>,
    /// Offset of the value-label tables (old formats: right after the data;
    /// new formats: the `<value_labels>` tag).
    value_labels: usize,
}

impl Layout {
    fn utf8(&self) -> bool {
        self.version >= 118
    }

    fn row_width(&self) -> usize {
        self.types.iter().map(|t| t.width()).sum()
    }
}

/// `true` if `bytes` look like a Stata data file this reader handles.
#[must_use]
pub fn is_stata(bytes: &[u8]) -> bool {
    bytes.starts_with(b"<stata_dta>") || matches!(bytes.first(), Some(113..=115))
}

/// Read a Stata data file (formats 113–119) into a table named `name`, with
/// notes on what was converted.
///
/// # Errors
/// Formats other than 113–119, or a file that is cut short or inconsistent.
pub fn read_stata(bytes: &[u8], name: &str) -> Result<(DataTable, Vec<String>), ForeignError> {
    let layout = if bytes.starts_with(b"<stata_dta>") { new_layout(bytes)? } else { old_layout(bytes)? };
    let utf8 = layout.utf8();
    let strls = match layout.strls {
        Some(at) => read_strls(bytes, at, &layout)?,
        None => HashMap::new(),
    };
    let tables = read_value_labels(bytes, &layout)?;

    let n = layout.nobs;
    let width = layout.row_width();
    let data_len = n.checked_mul(width).ok_or_else(|| ForeignError("the file is too large".into()))?;
    let data = bytes
        .get(layout.data_start..layout.data_start + data_len)
        .ok_or_else(|| ForeignError(format!("the file ends before its {n} observations")))?;

    let mut offsets = Vec::with_capacity(layout.types.len());
    let mut at = 0;
    for t in &layout.types {
        offsets.push(at);
        at += t.width();
    }

    let mut extended_missing = 0usize;
    let mut labelled = 0usize;
    let mut columns = Vec::with_capacity(layout.types.len());
    for (j, &kind) in layout.types.iter().enumerate() {
        let cell = |row: usize| &data[row * width + offsets[j]..row * width + offsets[j] + kind.width()];
        let column = match kind {
            StorageType::Str(_) => {
                Column::text(layout.names[j].clone(), (0..n).map(|r| fixed_text(cell(r), utf8)).collect())
            }
            StorageType::StrL => {
                let texts = (0..n)
                    .map(|r| {
                        let key = strl_key(cell(r), layout.version, layout.order);
                        if key == (0, 0) { String::new() } else { strls.get(&key).cloned().unwrap_or_default() }
                    })
                    .collect();
                Column::text(layout.names[j].clone(), texts)
            }
            _ => {
                let mut values = Vec::with_capacity(n);
                for r in 0..n {
                    let (x, extended) = number(cell(r), kind, layout.order);
                    extended_missing += usize::from(extended);
                    values.push(x);
                }
                let mut column = match date_kind(&layout.formats[j]) {
                    Some(date) => {
                        let format = if date == 'c' { TemporalFormat::DateTime } else { TemporalFormat::Date };
                        let seconds = values.iter().map(|&v| date_seconds(v, date)).collect();
                        Column::date_time(layout.names[j].clone(), seconds, TemporalDisplay::new(format))
                    }
                    None => Column::numeric(layout.names[j].clone(), values),
                };
                if let Some(labels) = tables.get(&layout.label_names[j]).filter(|_| !layout.label_names[j].is_empty())
                    && matches!(column.data, ColumnData::Numeric(_))
                {
                    column.value_labels = labels.clone();
                    column.level = MeasurementLevel::Nominal;
                    labelled += 1;
                }
                column
            }
        };
        columns.push(column);
    }

    let mut notes = Vec::new();
    notes.push(format!("Read as a Stata data file (format {}).", layout.version));
    if labelled > 0 {
        notes.push(format!(
            "{labelled} column{} with value labels: analyses and plots show the labels; the cells keep the codes.",
            if labelled == 1 { "" } else { "s" }
        ));
    }
    if extended_missing > 0 {
        notes.push(format!("{extended_missing} extended missing values (.a to .z) were read as missing."));
    }
    let with_labels = layout.var_labels.iter().filter(|l| !l.trim().is_empty()).count();
    if with_labels > 0 {
        notes.push(format!(
            "{with_labels} variable label{} not kept: columns are named by their Stata variable names.",
            if with_labels == 1 { " was" } else { "s were" }
        ));
    }
    let table = DataTable::new(name, columns).map_err(|e| ForeignError(e.to_string()))?;
    Ok((table, notes))
}

/// A numeric cell as `f64` (`NaN` for any missing value) and whether it was
/// an extended missing value (`.a`–`.z`).
fn number(b: &[u8], kind: StorageType, order: Order) -> (f64, bool) {
    let raw = uint(b, order);
    match kind {
        StorageType::Byte => {
            let v = raw as u8 as i8;
            if v > 100 { (f64::NAN, v > 101) } else { (f64::from(v), false) }
        }
        StorageType::Int => {
            let v = raw as u16 as i16;
            if v > 32_740 { (f64::NAN, v > 32_741) } else { (f64::from(v), false) }
        }
        StorageType::Long => {
            let v = raw as u32 as i32;
            if v > 2_147_483_620 { (f64::NAN, v > 2_147_483_621) } else { (f64::from(v), false) }
        }
        StorageType::Float => {
            let bits = raw as u32;
            let v = f32::from_bits(bits);
            // Missing values are 2^127 and above (0x7F000000 for `.`).
            if (0x7F00_0000..0x8000_0000).contains(&bits) {
                (f64::NAN, bits > 0x7F00_0000)
            } else {
                // The shortest decimal that reads back as the stored single,
                // so 1.1 stays 1.1 rather than 1.100000023841858.
                (format!("{v}").parse().unwrap_or(f64::from(v)), false)
            }
        }
        StorageType::Double => {
            let v = f64::from_bits(raw);
            // Missing values are 2^1023 and above (0x7FE0000000000000 for `.`).
            if (0x7FE0_0000_0000_0000..0x8000_0000_0000_0000).contains(&raw) {
                (f64::NAN, raw > 0x7FE0_0000_0000_0000)
            } else {
                (v, false)
            }
        }
        StorageType::Str(_) | StorageType::StrL => (f64::NAN, false),
    }
}

/// The (variable, observation) key of a `strL` cell. Format 117 stores two
/// 4-byte numbers; 118 a 2-byte variable and a 6-byte observation; 119 a
/// 3-byte variable and a 5-byte observation.
fn strl_key(b: &[u8], version: u16, order: Order) -> (u64, u64) {
    let v_len = match version {
        117 => 4,
        118 => 2,
        _ => 3,
    };
    match order {
        Order::Little => (uint(&b[..v_len], order), uint(&b[v_len..], order)),
        Order::Big => (uint(&b[..v_len], order), uint(&b[v_len..], order)),
    }
}

/// The kind of date a display format shows: `d` (days), `c` (milliseconds),
/// `w`, `m`, `q`, `h` (weeks, months, quarters, half-years) or `y` (years),
/// all counted from 1960; `None` for other formats.
fn date_kind(format: &str) -> Option<char> {
    let f = format.strip_prefix('%')?;
    let f = f.strip_prefix('-').unwrap_or(f);
    if f.starts_with('d') {
        // The old `%d` date format of Stata 9 and earlier.
        return Some('d');
    }
    let mut chars = f.strip_prefix('t')?.chars();
    match chars.next()? {
        'd' => Some('d'),
        'c' | 'C' => Some('c'),
        k @ ('w' | 'm' | 'q' | 'h' | 'y') => Some(k),
        _ => None,
    }
}

/// Seconds since 1970 for a Stata date value of kind `kind` (see
/// [`date_kind`]); `NaN` stays `NaN`.
fn date_seconds(v: f64, kind: char) -> f64 {
    if !v.is_finite() {
        return f64::NAN;
    }
    let epoch = seconds_from_civil(1960, 1, 1, 0, 0, 0.0);
    let first_of = |year: i64, month: u32| seconds_from_civil(year, month, 1, 0, 0, 0.0);
    let n = v.floor() as i64;
    match kind {
        'd' => epoch + v * 86_400.0,
        'c' => epoch + v / 1000.0,
        'w' => {
            // Week 1 of a year starts on 1 January; the 52nd week holds the
            // last 8 or 9 days.
            first_of(1960 + n.div_euclid(52), 1) + (n.rem_euclid(52) * 7) as f64 * 86_400.0
        }
        'm' => first_of(1960 + n.div_euclid(12), n.rem_euclid(12) as u32 + 1),
        'q' => first_of(1960 + n.div_euclid(4), n.rem_euclid(4) as u32 * 3 + 1),
        'h' => first_of(1960 + n.div_euclid(2), n.rem_euclid(2) as u32 * 6 + 1),
        _ => first_of(n, 1),
    }
}

fn old_layout(bytes: &[u8]) -> Result<Layout, ForeignError> {
    let version = u16::from(*bytes.first().ok_or_else(|| ForeignError("the file is empty".into()))?);
    if !(113..=115).contains(&version) {
        return Err(ForeignError(format!(
            "Stata format {version} is not supported (formats 113 to 119, from Stata 8 onwards, are)"
        )));
    }
    let order = match bytes.get(1) {
        Some(1) => Order::Big,
        Some(2) => Order::Little,
        _ => return Err(ForeignError("unknown byte order".into())),
    };
    let mut c = Cursor::new(bytes, order);
    c.skip(4)?;
    let nvar = usize::from(c.u16()?);
    let nobs = c.u32()? as usize;
    c.skip(81 + 18)?;
    let types = c.take(nvar)?.iter().map(|&t| StorageType::old(t)).collect::<Result<Vec<_>, _>>()?;
    let names = fields(&mut c, nvar, 33, false)?;
    c.skip(2 * (nvar + 1))?;
    let formats = fields(&mut c, nvar, if version == 113 { 12 } else { 49 }, false)?;
    let label_names = fields(&mut c, nvar, 33, false)?;
    let var_labels = fields(&mut c, nvar, 81, false)?;
    // Expansion fields: (type, length) records ending with (0, 0).
    loop {
        let kind = c.u8()?;
        let len = c.u32()? as usize;
        if kind == 0 && len == 0 {
            break;
        }
        c.skip(len)?;
    }
    let data_start = c.pos;
    let width: usize = types.iter().map(|t| t.width()).sum();
    Ok(Layout {
        version,
        order,
        nobs,
        types,
        names,
        formats,
        label_names,
        var_labels,
        data_start,
        strls: None,
        value_labels: data_start + nobs * width,
    })
}

fn new_layout(bytes: &[u8]) -> Result<Layout, ForeignError> {
    let mut c = Cursor::new(bytes, Order::Little);
    c.expect("<stata_dta><header><release>")?;
    let release = std::str::from_utf8(c.take(3)?).ok().and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
    if !(117..=119).contains(&release) {
        return Err(ForeignError(format!(
            "Stata format {release} is not supported (formats 113 to 119, from Stata 8 onwards, are)"
        )));
    }
    c.expect("</release><byteorder>")?;
    c.order = match c.take(3)? {
        b"MSF" => Order::Big,
        b"LSF" => Order::Little,
        _ => return Err(ForeignError("unknown byte order".into())),
    };
    c.expect("</byteorder><K>")?;
    let nvar = c.uint(if release == 119 { 4 } else { 2 })? as usize;
    c.expect("</K><N>")?;
    let nobs = usize::try_from(c.uint(if release == 117 { 4 } else { 8 })?)
        .map_err(|_| ForeignError("too many observations".into()))?;
    c.expect("</N><label>")?;
    let label_len = c.uint(if release == 117 { 1 } else { 2 })? as usize;
    c.skip(label_len)?;
    c.expect("</label><timestamp>")?;
    let stamp_len = usize::from(c.u8()?);
    c.skip(stamp_len)?;
    c.expect("</timestamp></header><map>")?;
    let mut map = [0usize; 14];
    for m in &mut map {
        *m = usize::try_from(c.u64()?).map_err(|_| ForeignError("bad section offset".into()))?;
    }
    let utf8 = release >= 118;
    let name_len = if utf8 { 129 } else { 33 };

    c.seek(map[2])?;
    c.expect("<variable_types>")?;
    let types = (0..nvar).map(|_| StorageType::new(c.u16()?)).collect::<Result<Vec<_>, _>>()?;
    c.seek(map[3])?;
    c.expect("<varnames>")?;
    let names = fields(&mut c, nvar, name_len, utf8)?;
    c.seek(map[5])?;
    c.expect("<formats>")?;
    let formats = fields(&mut c, nvar, if utf8 { 57 } else { 49 }, utf8)?;
    c.seek(map[6])?;
    c.expect("<value_label_names>")?;
    let label_names = fields(&mut c, nvar, name_len, utf8)?;
    c.seek(map[7])?;
    c.expect("<variable_labels>")?;
    let var_labels = fields(&mut c, nvar, if utf8 { 321 } else { 81 }, utf8)?;
    c.seek(map[9])?;
    c.expect("<data>")?;
    Ok(Layout {
        version: release,
        order: c.order,
        nobs,
        types,
        names,
        formats,
        label_names,
        var_labels,
        data_start: c.pos,
        strls: Some(map[10]),
        value_labels: map[11],
    })
}

/// `count` fixed-width text fields of `width` bytes.
fn fields(c: &mut Cursor<'_>, count: usize, width: usize, utf8: bool) -> Result<Vec<String>, ForeignError> {
    (0..count).map(|_| c.take(width).map(|b| fixed_text(b, utf8))).collect()
}

/// The long strings of the `<strls>` section, by (variable, observation).
fn read_strls(bytes: &[u8], at: usize, layout: &Layout) -> Result<HashMap<(u64, u64), String>, ForeignError> {
    let mut c = Cursor::new(bytes, layout.order);
    c.seek(at)?;
    c.expect("<strls>")?;
    let mut out = HashMap::new();
    while c.bytes.get(c.pos..c.pos + 3) == Some(b"GSO") {
        c.skip(3)?;
        let v = u64::from(c.u32()?);
        let o = if layout.version == 117 { u64::from(c.u32()?) } else { c.u64()? };
        let kind = c.u8()?;
        let len = c.u32()? as usize;
        let content = c.take(len)?;
        let text = if kind == 130 {
            // Text, stored with its terminating NUL.
            let body = content.strip_suffix(&[0]).unwrap_or(content);
            decode(body, layout.utf8())
        } else {
            String::from_utf8_lossy(content).into_owned()
        };
        out.insert((v, o), text);
    }
    c.expect("</strls>")?;
    Ok(out)
}

/// Every value-label table, by name: the label of each labelled value,
/// keyed by the value's cell text. Labels of extended missing values are
/// left out, as those values are read as missing.
fn read_value_labels(bytes: &[u8], layout: &Layout) -> Result<HashMap<String, BTreeMap<String, String>>, ForeignError> {
    let mut c = Cursor::new(bytes, layout.order);
    c.seek(layout.value_labels)?;
    let new = layout.version >= 117;
    let name_len = if layout.utf8() { 129 } else { 33 };
    if new {
        c.expect("<value_labels>")?;
    }
    let mut out = HashMap::new();
    loop {
        if new {
            if c.bytes.get(c.pos..c.pos + 5) != Some(b"<lbl>") {
                break;
            }
            c.skip(5)?;
        } else if c.bytes.len() - c.pos < 4 + name_len + 3 {
            break;
        }
        let len = c.u32()? as usize;
        let name = fixed_text(c.take(name_len)?, layout.utf8());
        c.skip(3)?;
        let table = c.take(len)?;
        out.insert(name, label_table(table, layout)?);
        if new {
            c.expect("</lbl>")?;
        }
    }
    Ok(out)
}

fn label_table(table: &[u8], layout: &Layout) -> Result<BTreeMap<String, String>, ForeignError> {
    let mut t = Cursor::new(table, layout.order);
    let n = t.u32()? as usize;
    let text_len = t.u32()? as usize;
    let offsets: Vec<usize> = (0..n).map(|_| t.u32().map(|o| o as usize)).collect::<Result<_, _>>()?;
    let values: Vec<i32> = (0..n).map(|_| t.u32().map(|v| v as i32)).collect::<Result<_, _>>()?;
    let text = t.take(text_len)?;
    let mut labels = BTreeMap::new();
    for (&off, &value) in offsets.iter().zip(&values) {
        if value > 2_147_483_620 {
            continue;
        }
        let label = text.get(off..).map(|b| fixed_text(b, layout.utf8())).unwrap_or_default();
        labels.insert(format_number(f64::from(value)), label);
    }
    Ok(labels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_codes_of_each_type() {
        let le = Order::Little;
        assert_eq!(number(&[100], StorageType::Byte, le).0, 100.0);
        assert!(number(&[101], StorageType::Byte, le).0.is_nan());
        assert!(!number(&[101], StorageType::Byte, le).1);
        assert!(number(&[102], StorageType::Byte, le).1);
        assert_eq!(number(&[0x81], StorageType::Byte, le).0, -127.0);
        assert_eq!(number(&32_740i16.to_le_bytes(), StorageType::Int, le).0, 32_740.0);
        assert!(number(&32_741i16.to_le_bytes(), StorageType::Int, le).0.is_nan());
        assert!(number(&2_147_483_621i32.to_le_bytes(), StorageType::Long, le).0.is_nan());
        assert_eq!(number(&(-5i32).to_le_bytes(), StorageType::Long, le).0, -5.0);
        assert!(number(&0x7F00_0000u32.to_le_bytes(), StorageType::Float, le).0.is_nan());
        assert_eq!(number(&1.1f32.to_le_bytes(), StorageType::Float, le).0, 1.1);
        assert!(number(&0x7FE0_0000_0000_0000u64.to_be_bytes(), StorageType::Double, Order::Big).0.is_nan());
        assert_eq!(number(&(-2.5f64).to_be_bytes(), StorageType::Double, Order::Big).0, -2.5);
    }

    #[test]
    fn dates_count_from_1960() {
        let day = |y, m, d| seconds_from_civil(y, m, d, 0, 0, 0.0);
        assert_eq!(date_seconds(0.0, 'd'), day(1960, 1, 1));
        assert_eq!(date_seconds(-1.0, 'd'), day(1959, 12, 31));
        assert_eq!(date_seconds(86_400_000.0, 'c'), day(1960, 1, 2));
        assert_eq!(date_seconds(13.0, 'm'), day(1961, 2, 1));
        assert_eq!(date_seconds(-1.0, 'q'), day(1959, 10, 1));
        assert_eq!(date_seconds(3.0, 'h'), day(1961, 7, 1));
        assert_eq!(date_seconds(2024.0, 'y'), day(2024, 1, 1));
        assert_eq!(date_seconds(53.0, 'w'), day(1961, 1, 8));
        assert_eq!(date_kind("%td"), Some('d'));
        assert_eq!(date_kind("%-tdDD/NN/CCYY"), Some('d'));
        assert_eq!(date_kind("%tcHH:MM"), Some('c'));
        assert_eq!(date_kind("%dD_m_Y"), Some('d'));
        assert_eq!(date_kind("%9.0g"), None);
        assert_eq!(date_kind("%tm"), Some('m'));
    }
}

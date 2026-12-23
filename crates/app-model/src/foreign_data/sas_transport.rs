//! SAS transport files (`.xpt`, the XPORT format), version 5 and the
//! version 8 extension, read from the record layouts SAS publishes
//! (technical papers TS-140, "The record layout of a data set in SAS
//! transport (XPORT) format", and "Record layout of a SAS Version 8 or 9
//! data set in SAS transport format").
//!
//! The file is a sequence of 80-byte records: a library header, then for
//! each data set (member) a member header, a descriptor (name, label), one
//! 140-byte *namestr* per variable (type, length, name, label, display
//! format, position in the observation), optionally (version 8) long labels,
//! and the observations packed end to end, the last record padded with
//! blanks. Numbers are IBM System/360 hexadecimal floating point, big-endian,
//! 2 to 8 bytes long (shorter lengths drop low-order fraction bytes).
//! Missing values are `.`, `._` and `.A`–`.Z`, stored as that character
//! followed by zero bytes. Character values are blank-padded and decoded as
//! UTF-8 when valid, else as Windows-1252.
//!
//! Numeric variables displayed with a SAS date, time or date-time format
//! become date, time-of-day or date-time columns (SAS counts days and
//! seconds from 1 January 1960).

use stat_data::temporal::{TemporalDisplay, TemporalFormat, seconds_from_civil};
use stat_data::{Column, DataTable};

use super::ForeignError;
use super::bytes::{Order, uint};

const RECORD: usize = 80;

/// One data set (member) of a transport file.
#[derive(Debug, Clone)]
pub struct TransportMember {
    /// The data set's name.
    pub name: String,
    /// The data set's label (may be empty).
    pub label: String,
    /// Its data.
    pub table: DataTable,
    /// Notes on what was converted.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
struct Variable {
    numeric: bool,
    length: usize,
    name: String,
    label: String,
    format: String,
    position: usize,
}

fn record_is(bytes: &[u8], at: usize, kind: &str) -> bool {
    let tag = format!("HEADER RECORD*******{kind:<8}HEADER RECORD!!!!!!!");
    bytes.get(at..at + tag.len()) == Some(tag.as_bytes())
}

fn text(b: &[u8]) -> String {
    let s = super::bytes::decode(b, std::str::from_utf8(b).is_ok());
    s.trim_end_matches([' ', '\0']).to_owned()
}

/// Read every data set of a transport file, each as a table. A file with
/// one data set names its table `file_name`; with several, each table is
/// named `file_name – data set`.
///
/// # Errors
/// A file that is not a transport file, or whose records are cut short or
/// inconsistent.
pub fn read_transport(bytes: &[u8], file_name: &str) -> Result<Vec<TransportMember>, ForeignError> {
    let v8 = if bytes.starts_with(b"HEADER RECORD*******LIBRARY HEADER RECORD!!!!!!!") {
        false
    } else if bytes.starts_with(b"HEADER RECORD*******LIBV8   HEADER RECORD!!!!!!!") {
        true
    } else {
        return Err(ForeignError("not a SAS transport (XPORT) file".into()));
    };
    let (member_tag, descriptor_tag, namestr_tag, obs_tag) =
        if v8 { ("MEMBV8", "DSCPTV8", "NAMSTV8", "OBSV8") } else { ("MEMBER", "DSCRPTR", "NAMESTR", "OBS") };
    // Library header and its two real-header records.
    let mut at = 3 * RECORD;
    let mut members = Vec::new();
    while at + RECORD <= bytes.len() && record_is(bytes, at, member_tag) {
        let header = &bytes[at..at + RECORD];
        // The namestr length: 140, or 136 on VAX/VMS.
        let namestr_len = std::str::from_utf8(&header[74..78])
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .filter(|&n| n == 140 || n == 136)
            .unwrap_or(140);
        at += RECORD;
        if !record_is(bytes, at, descriptor_tag) {
            return Err(ForeignError("missing data set descriptor".into()));
        }
        at += RECORD;
        let first = bytes.get(at..at + RECORD).ok_or_else(|| ForeignError("the file ends early".into()))?;
        let name = if v8 { text(&first[8..40]) } else { text(&first[8..16]) };
        at += RECORD;
        let second = bytes.get(at..at + RECORD).ok_or_else(|| ForeignError("the file ends early".into()))?;
        let label = text(&second[32..72]);
        at += RECORD;
        if !record_is(bytes, at, namestr_tag) {
            return Err(ForeignError("missing variable descriptors".into()));
        }
        let count = bytes
            .get(at + 48..at + 58)
            .and_then(|b| std::str::from_utf8(b).ok())
            .and_then(|s| s.trim().parse::<usize>().ok())
            .ok_or_else(|| ForeignError("unreadable variable count".into()))?;
        at += RECORD;
        // Every descriptor must be in the file before room is made for them.
        if count.checked_mul(namestr_len).is_none_or(|need| need > bytes.len().saturating_sub(at)) {
            return Err(ForeignError("the file ends early".into()));
        }
        let mut variables = Vec::with_capacity(count);
        for k in 0..count {
            let s = at + k * namestr_len;
            let n = bytes.get(s..s + namestr_len).ok_or_else(|| ForeignError("the file ends early".into()))?;
            let short = text(&n[8..16]);
            let long = if v8 && namestr_len >= 120 { text(&n[88..120]) } else { String::new() };
            variables.push(Variable {
                numeric: uint(&n[0..2], Order::Big) == 1,
                length: uint(&n[4..6], Order::Big) as usize,
                name: if long.is_empty() { short } else { long },
                label: text(&n[16..56]),
                format: text(&n[56..64]),
                position: uint(&n[84..88], Order::Big) as usize,
            });
        }
        at += (count * namestr_len).div_ceil(RECORD) * RECORD;
        // Version 8: labels longer than 40 characters (and long formats).
        if v8 && (record_is(bytes, at, "LABELV8") || record_is(bytes, at, "LABELV9")) {
            let v9 = record_is(bytes, at, "LABELV9");
            let n_labels = bytes
                .get(at + 48..at + 80)
                .and_then(|b| std::str::from_utf8(b).ok())
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(0);
            let mut p = at + RECORD;
            let field = |p: usize| -> Result<usize, ForeignError> {
                bytes
                    .get(p..p + 2)
                    .map(|b| uint(b, Order::Big) as usize)
                    .ok_or_else(|| ForeignError("the file ends early".into()))
            };
            for _ in 0..n_labels {
                let number = field(p)?;
                let name_len = field(p + 2)?;
                let label_len = field(p + 4)?;
                let (format_len, informat_len, head) = if v9 { (field(p + 6)?, field(p + 8)?, 10) } else { (0, 0, 6) };
                let start = p + head;
                let end = start + name_len + label_len + format_len + informat_len;
                let body = bytes.get(start..end).ok_or_else(|| ForeignError("the file ends early".into()))?;
                if let Some(v) = number.checked_sub(1).and_then(|i| variables.get_mut(i)) {
                    v.label = text(&body[name_len..name_len + label_len]);
                    if format_len > 0 {
                        v.format = text(&body[name_len + label_len..name_len + label_len + format_len]);
                    }
                }
                p = end;
            }
            at = at + RECORD + (p - at - RECORD).div_ceil(RECORD) * RECORD;
        }
        if !record_is(bytes, at, obs_tag) {
            return Err(ForeignError("missing observation header".into()));
        }
        let stated_count = if v8 {
            bytes.get(at + 48..at + 80).and_then(|b| std::str::from_utf8(b).ok()).and_then(|s| s.trim().parse::<usize>().ok())
        } else {
            None
        };
        at += RECORD;
        // The observations run to the next member header or the end.
        let mut end = at;
        while end + RECORD <= bytes.len() && !record_is(bytes, end, member_tag) {
            end += RECORD;
        }
        let end = if end + RECORD > bytes.len() { bytes.len() } else { end };
        let data = bytes.get(at..end).ok_or_else(|| ForeignError("the file ends early".into()))?;
        let width: usize = variables.iter().map(|v| v.position + v.length).max().unwrap_or(0);
        let n_obs = match stated_count.filter(|&c| c > 0 || data.iter().all(|&b| b == b' ')) {
            Some(c) => c,
            None => observation_count(data, width),
        };
        if n_obs.checked_mul(width).is_none_or(|need| need > data.len()) || (width == 0 && n_obs > 0) {
            return Err(ForeignError(format!("data set {name}: the file ends before its {n_obs} observations")));
        }
        members.push((name, label, variables, data, n_obs, width));
        at = end;
    }
    if members.is_empty() {
        return Err(ForeignError("the transport file holds no data sets".into()));
    }
    let several = members.len() > 1;
    members
        .into_iter()
        .map(|(name, label, variables, data, n_obs, width)| {
            let table_name = if several { format!("{file_name} \u{2013} {name}") } else { file_name.to_owned() };
            let (table, notes) = member_table(&table_name, &variables, data, n_obs, width)
                .map_err(|e| ForeignError(format!("data set {name}: {}", e.0)))?;
            Ok(TransportMember { name, label, table, notes })
        })
        .collect()
}

/// How many observations of `width` bytes a member's data hold: the
/// records are padded with blanks to a multiple of 80 bytes, so the count
/// is the fewest observations that cover every byte before the trailing
/// blanks (padding is always shorter than one record).
fn observation_count(data: &[u8], width: usize) -> usize {
    if width == 0 || (data.len() <= RECORD && data.iter().all(|&b| b == b' ')) {
        // A data set with no observations may still carry one blank record.
        return 0;
    }
    let trailing = data.iter().rev().take(RECORD - 1).take_while(|&&b| b == b' ').count();
    let covered = (data.len() - trailing).div_ceil(width);
    let at_least = data.len().saturating_sub(RECORD - 1).div_ceil(width);
    covered.max(at_least).min(data.len() / width)
}

/// An IBM System/360 floating-point number of 2 to 8 big-endian bytes, or
/// `None` for a SAS missing value.
fn ibm_number(b: &[u8]) -> Option<f64> {
    let first = b[0];
    let rest_zero = b[1..].iter().all(|&x| x == 0);
    if rest_zero && (first == b'.' || first == b'_' || first.is_ascii_uppercase()) {
        return None;
    }
    let mut full = [0u8; 8];
    full[..b.len()].copy_from_slice(b);
    let bits = u64::from_be_bytes(full);
    let fraction = bits & 0x00FF_FFFF_FFFF_FFFF;
    if fraction == 0 {
        return Some(0.0);
    }
    let sign = if first & 0x80 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from(first & 0x7F) - 64;
    // value = 0.fraction (56 bits) × 16^exponent
    Some(sign * (fraction as f64) * 2f64.powi(4 * exponent - 56))
}

/// What a SAS display format shows, judged by its name.
fn temporal_kind(format: &str) -> Option<TemporalFormat> {
    let f: String = format.trim().trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_ascii_uppercase();
    const DATE_TIMES: [&str; 6] = ["DATETIME", "DATEAMPM", "E8601DT", "B8601DT", "IS8601DT", "MDYAMPM"];
    const TIMES: [&str; 8] = ["TIME", "TIMEAMPM", "HHMM", "HOUR", "MMSS", "TOD", "E8601TM", "B8601TM"];
    const DATES: [&str; 24] = [
        "DATE", "DDMMYY", "MMDDYY", "YYMMDD", "DDMMYYB", "DDMMYYC", "DDMMYYD", "DDMMYYN", "DDMMYYP", "DDMMYYS",
        "MMDDYYB", "MMDDYYC", "MMDDYYD", "MMDDYYN", "MMDDYYP", "MMDDYYS", "YYMMDDN", "E8601DA", "B8601DA", "WEEKDATE",
        "WORDDATE", "WEEKDATX", "WORDDATX", "MONYY",
    ];
    if DATE_TIMES.contains(&f.as_str()) {
        Some(TemporalFormat::DateTime)
    } else if TIMES.contains(&f.as_str()) {
        Some(TemporalFormat::TimeOfDay)
    } else if DATES.contains(&f.as_str())
        || ["YYMMDD", "YYMM", "MMYY", "YYQ", "YEAR", "JULIAN", "NENGO", "MINGUO", "QTR", "DOWNAME", "MONNAME", "WEEKDAY"]
            .iter()
            .any(|p| f.starts_with(p) && f.len() <= p.len() + 1)
    {
        Some(TemporalFormat::Date)
    } else {
        None
    }
}

fn member_table(
    name: &str,
    variables: &[Variable],
    data: &[u8],
    n_obs: usize,
    width: usize,
) -> Result<(DataTable, Vec<String>), ForeignError> {
    let epoch = seconds_from_civil(1960, 1, 1, 0, 0, 0.0);
    let mut columns = Vec::with_capacity(variables.len());
    let mut special = 0usize;
    for v in variables {
        if !(v.numeric && (2..=8).contains(&v.length) || !v.numeric && v.length > 0) {
            return Err(ForeignError(format!("variable {} has an invalid length {}", v.name, v.length)));
        }
        let cell = |r: usize| &data[r * width + v.position..r * width + v.position + v.length];
        let column = if v.numeric {
            let mut values = Vec::with_capacity(n_obs);
            for r in 0..n_obs {
                let b = cell(r);
                let x = ibm_number(b);
                if x.is_none() && b[0] != b'.' {
                    special += 1;
                }
                values.push(x.unwrap_or(f64::NAN));
            }
            match temporal_kind(&v.format) {
                Some(TemporalFormat::Date) => Column::date_time(
                    v.name.clone(),
                    values.iter().map(|d| epoch + d * 86_400.0).collect(),
                    TemporalDisplay::new(TemporalFormat::Date),
                ),
                Some(TemporalFormat::DateTime) => Column::date_time(
                    v.name.clone(),
                    values.iter().map(|s| epoch + s).collect(),
                    TemporalDisplay::new(TemporalFormat::DateTime),
                ),
                Some(f) => Column::date_time(v.name.clone(), values, TemporalDisplay::new(f)),
                None => Column::numeric(v.name.clone(), values),
            }
        } else {
            Column::text(v.name.clone(), (0..n_obs).map(|r| text(cell(r)).trim_start().to_owned()).collect())
        };
        columns.push(column);
    }
    let names: Vec<String> = stat_data::unique_names(columns.iter().map(|c| c.name.clone()).collect());
    for (c, n) in columns.iter_mut().zip(names) {
        c.name = n;
    }
    let mut notes = vec!["Read as a SAS transport (XPORT) data set.".to_owned()];
    if special > 0 {
        notes.push(format!("{special} special missing values (.A to .Z and ._) were read as missing."));
    }
    let labels = variables.iter().filter(|v| !v.label.is_empty()).count();
    if labels > 0 {
        notes.push(format!(
            "{labels} variable label{} not kept: columns are named by their SAS variable names.",
            if labels == 1 { " was" } else { "s were" }
        ));
    }
    let table = DataTable::new(name, columns).map_err(|e| ForeignError(e.to_string()))?;
    Ok((table, notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ibm_floats() {
        assert_eq!(ibm_number(&[0x41, 0x10, 0, 0, 0, 0, 0, 0]), Some(1.0));
        assert_eq!(ibm_number(&[0x41, 0x18, 0, 0, 0, 0, 0, 0]), Some(1.5));
        assert_eq!(ibm_number(&[0xC1, 0x18, 0, 0, 0, 0, 0, 0]), Some(-1.5));
        assert_eq!(ibm_number(&[0x42, 0x64, 0, 0, 0, 0, 0, 0]), Some(100.0));
        assert_eq!(ibm_number(&[0x40, 0x80, 0, 0]), Some(0.5));
        assert_eq!(ibm_number(&[0; 8]), Some(0.0));
        // 0.1 = 0x401999999999999A
        assert!((ibm_number(&[0x40, 0x19, 0x99, 0x99, 0x99, 0x99, 0x99, 0x9A]).unwrap() - 0.1).abs() < 1e-16);
        assert_eq!(ibm_number(&[b'.', 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(ibm_number(&[b'A', 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(ibm_number(&[b'_', 0, 0]), None);
    }

    #[test]
    fn observation_counts_ignore_padding() {
        // Three 24-byte observations in 80 bytes: 72 data + 8 blanks.
        let mut d = vec![b'x'; 72];
        d.extend([b' '; 8]);
        assert_eq!(observation_count(&d, 24), 3);
        // The last observation ends in blanks of its own.
        let mut d = vec![b'x'; 60];
        d.extend([b' '; 20]);
        assert_eq!(observation_count(&d, 24), 3);
        assert_eq!(observation_count(&[b' '; 80], 8), 0);
    }

    #[test]
    fn date_formats() {
        assert_eq!(temporal_kind("DATE9."), Some(TemporalFormat::Date));
        assert_eq!(temporal_kind("DATE"), Some(TemporalFormat::Date));
        assert_eq!(temporal_kind("YYMMDD10"), Some(TemporalFormat::Date));
        assert_eq!(temporal_kind("DATETIME20"), Some(TemporalFormat::DateTime));
        assert_eq!(temporal_kind("TIME8"), Some(TemporalFormat::TimeOfDay));
        assert_eq!(temporal_kind("BEST12"), None);
        for f in ["WORDDATX18", "WEEKDATX29", "MMYY7", "MMYYS7", "MMYYD"] {
            assert_eq!(temporal_kind(f), Some(TemporalFormat::Date), "{f}");
        }
        assert_eq!(temporal_kind("TIMEAMPM11"), Some(TemporalFormat::TimeOfDay));
        assert_eq!(temporal_kind(""), None);
    }
}

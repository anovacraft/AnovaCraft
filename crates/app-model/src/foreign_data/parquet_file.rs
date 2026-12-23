//! Apache Parquet files (`.parquet`), read with the `parquet` crate (the
//! Apache Arrow project's Rust implementation of the Parquet format
//! specification). Pages compressed with Snappy, Zstandard or gzip, or not
//! compressed, are read; other codecs are refused with a message naming
//! them.
//!
//! Every primitive column becomes a column of the table, in schema order;
//! fields of a nested group are named by their path (`group.field`).
//! Repeated (list and map) columns have no flat form and are left out with
//! a note, as are the `__index_level_N__` columns pandas writes for a row
//! index. Values convert by their logical type:
//!
//! | Parquet | Column |
//! |---|---|
//! | integers, floats, decimals (any physical form) | numeric |
//! | booleans | numeric 0/1, nominal |
//! | `DATE` | date |
//! | `TIMESTAMP` (ms, µs, ns; legacy `INT96`) | date and time (UTC) |
//! | `TIME` | time of day |
//! | strings, enums, JSON, UUIDs, other bytes | text, nominal |
//!
//! Nulls become missing values. Single-precision floats keep the shortest
//! decimal that reads back as the stored value (1.1, not 1.100000023841858).

use parquet::basic::{ConvertedType, LogicalType, TimeUnit, Type as PhysicalType};
use parquet::column::reader::{ColumnReader, ColumnReaderImpl};
use parquet::data_type::DataType;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::schema::types::ColumnDescriptor;
use stat_data::temporal::{TemporalDisplay, TemporalFormat};
use stat_data::{Column, DataTable, MeasurementLevel};

use super::ForeignError;

/// `true` if `bytes` start with the Parquet magic number.
#[must_use]
pub fn is_parquet(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PAR1")
}

/// How a column's stored values turn into cells.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Conversion {
    Number,
    Unsigned,
    Boolean,
    /// Divide by 10^scale.
    Decimal(i32),
    Date,
    /// Timestamp or time of day, with the number of units per second.
    Timestamp(f64),
    Time(f64),
    Text,
    Float16,
    Uuid,
}

fn units_per_second(unit: &TimeUnit) -> f64 {
    match unit {
        TimeUnit::MILLIS => 1e3,
        TimeUnit::MICROS => 1e6,
        TimeUnit::NANOS => 1e9,
    }
}

fn conversion(d: &ColumnDescriptor) -> Conversion {
    if let Some(logical) = d.logical_type_ref() {
        return match logical {
            LogicalType::String | LogicalType::Enum | LogicalType::Json => Conversion::Text,
            LogicalType::Decimal(t) => Conversion::Decimal(t.scale),
            LogicalType::Date => Conversion::Date,
            LogicalType::Timestamp(t) => Conversion::Timestamp(units_per_second(&t.unit)),
            LogicalType::Time(t) => Conversion::Time(units_per_second(&t.unit)),
            LogicalType::Integer(t) if !t.is_signed => Conversion::Unsigned,
            LogicalType::Float16 => Conversion::Float16,
            LogicalType::Uuid => Conversion::Uuid,
            _ => physical_default(d),
        };
    }
    match d.converted_type() {
        ConvertedType::UTF8 | ConvertedType::ENUM | ConvertedType::JSON => Conversion::Text,
        ConvertedType::DECIMAL => Conversion::Decimal(d.type_scale()),
        ConvertedType::DATE => Conversion::Date,
        ConvertedType::TIMESTAMP_MILLIS => Conversion::Timestamp(1e3),
        ConvertedType::TIMESTAMP_MICROS => Conversion::Timestamp(1e6),
        ConvertedType::TIME_MILLIS => Conversion::Time(1e3),
        ConvertedType::TIME_MICROS => Conversion::Time(1e6),
        ConvertedType::UINT_8 | ConvertedType::UINT_16 | ConvertedType::UINT_32 | ConvertedType::UINT_64 => {
            Conversion::Unsigned
        }
        _ => physical_default(d),
    }
}

fn physical_default(d: &ColumnDescriptor) -> Conversion {
    match d.physical_type() {
        PhysicalType::BOOLEAN => Conversion::Boolean,
        PhysicalType::INT96 => Conversion::Timestamp(1e9),
        PhysicalType::BYTE_ARRAY | PhysicalType::FIXED_LEN_BYTE_ARRAY => Conversion::Text,
        _ => Conversion::Number,
    }
}

/// Cells of one column as they are read: numbers or texts.
enum Cells {
    Numbers(Vec<f64>),
    Texts(Vec<String>),
}

const BATCH: usize = 8192;

/// Read every record of a column chunk, mapping each stored value with
/// `map` and each null to `missing`.
fn read_chunk<T: DataType, C>(
    mut reader: ColumnReaderImpl<T>,
    max_def: i16,
    rows: usize,
    out: &mut Vec<C>,
    missing: impl Fn() -> C,
    map: impl Fn(&T::T) -> C,
) -> Result<(), ForeignError> {
    let mut defs: Vec<i16> = Vec::with_capacity(BATCH);
    let mut values: Vec<T::T> = Vec::with_capacity(BATCH);
    let mut done = 0;
    while done < rows {
        defs.clear();
        values.clear();
        let want = (rows - done).min(BATCH);
        let (records, _, levels) = reader
            .read_records(want, if max_def > 0 { Some(&mut defs) } else { None }, None, &mut values)
            .map_err(|e| ForeignError(e.to_string()))?;
        if records == 0 {
            break;
        }
        if max_def > 0 {
            let mut v = values.iter();
            for &d in &defs[..levels] {
                if d == max_def {
                    out.push(map(v.next().ok_or_else(|| ForeignError("a column chunk is cut short".into()))?));
                } else {
                    out.push(missing());
                }
            }
        } else {
            out.extend(values.iter().map(&map));
        }
        done += records;
    }
    Ok(())
}

/// A big-endian two's-complement integer of any length, as `f64`.
fn be_signed(b: &[u8]) -> f64 {
    let Some((&first, rest)) = b.split_first() else { return 0.0 };
    let mut x = f64::from(first as i8);
    for &byte in rest {
        x = x * 256.0 + f64::from(byte);
    }
    x
}

fn text_of(b: &[u8], conversion: Conversion) -> String {
    if conversion == Conversion::Uuid && b.len() == 16 {
        let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
        return format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]);
    }
    String::from_utf8_lossy(b).into_owned()
}

fn half_to_f64(bits: u16) -> f64 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = i32::from((bits >> 10) & 0x1F);
    let frac = f64::from(bits & 0x3FF);
    sign * match exp {
        0 => frac * 2f64.powi(-24),
        31 => {
            if frac == 0.0 {
                f64::INFINITY
            } else {
                f64::NAN
            }
        }
        _ => (1.0 + frac / 1024.0) * 2f64.powi(exp - 15),
    }
}

/// Read a Parquet file's bytes into a table named `name`, with notes on
/// columns left out.
///
/// # Errors
/// A file the `parquet` crate cannot read (not Parquet, cut short, or
/// compressed with a codec other than Snappy, Zstandard or gzip).
pub fn read_parquet(bytes: Vec<u8>, name: &str) -> Result<(DataTable, Vec<String>), ForeignError> {
    let reader = SerializedFileReader::new(bytes::Bytes::from(bytes)).map_err(|e| ForeignError(e.to_string()))?;
    let meta = reader.metadata();
    let schema = meta.file_metadata().schema_descr();
    let mut notes = vec!["Read as a Parquet file.".to_owned()];
    let mut skipped_nested = Vec::new();
    let mut chosen: Vec<(usize, Conversion)> = Vec::new();
    for (i, d) in schema.columns().iter().enumerate() {
        let path = d.path().string();
        if d.max_rep_level() > 0 {
            skipped_nested.push(path);
            continue;
        }
        if path.starts_with("__index_level_") && path.ends_with("__") {
            continue;
        }
        chosen.push((i, conversion(d)));
    }
    let mut cells: Vec<Cells> = chosen
        .iter()
        .map(|&(_, c)| match c {
            Conversion::Text | Conversion::Uuid => Cells::Texts(Vec::new()),
            _ => Cells::Numbers(Vec::new()),
        })
        .collect();
    for g in 0..reader.num_row_groups() {
        let group = reader.get_row_group(g).map_err(|e| ForeignError(e.to_string()))?;
        let rows = usize::try_from(group.metadata().num_rows()).unwrap_or(0);
        for (k, &(i, conv)) in chosen.iter().enumerate() {
            let d = schema.column(i);
            let max_def = d.max_def_level();
            let column = group.get_column_reader(i).map_err(|e| ForeignError(e.to_string()))?;
            let scale = |x: f64| match conv {
                Conversion::Decimal(s) => x / 10f64.powi(s),
                Conversion::Date => x * 86_400.0,
                Conversion::Timestamp(u) | Conversion::Time(u) => x / u,
                _ => x,
            };
            let nan = || f64::NAN;
            match (column, &mut cells[k]) {
                (ColumnReader::BoolColumnReader(r), Cells::Numbers(out)) => {
                    read_chunk(r, max_def, rows, out, nan, |&b| if b { 1.0 } else { 0.0 })?;
                }
                (ColumnReader::Int32ColumnReader(r), Cells::Numbers(out)) => {
                    let unsigned = conv == Conversion::Unsigned;
                    read_chunk(r, max_def, rows, out, nan, |&v| {
                        scale(if unsigned { f64::from(v as u32) } else { f64::from(v) })
                    })?;
                }
                (ColumnReader::Int64ColumnReader(r), Cells::Numbers(out)) => {
                    let unsigned = conv == Conversion::Unsigned;
                    read_chunk(r, max_def, rows, out, nan, |&v| {
                        if let Conversion::Timestamp(u) | Conversion::Time(u) = conv {
                            // Whole seconds and the remainder apart, to keep
                            // sub-second digits of large counts.
                            let per = u as i64;
                            return v.div_euclid(per) as f64 + v.rem_euclid(per) as f64 / u;
                        }
                        scale(if unsigned { v as u64 as f64 } else { v as f64 })
                    })?;
                }
                (ColumnReader::Int96ColumnReader(r), Cells::Numbers(out)) => {
                    read_chunk(r, max_def, rows, out, nan, |v| int96_seconds(v.data()))?;
                }
                (ColumnReader::FloatColumnReader(r), Cells::Numbers(out)) => {
                    read_chunk(r, max_def, rows, out, nan, |&v| format!("{v}").parse().unwrap_or(f64::from(v)))?;
                }
                (ColumnReader::DoubleColumnReader(r), Cells::Numbers(out)) => {
                    read_chunk(r, max_def, rows, out, nan, |&v| v)?;
                }
                (ColumnReader::ByteArrayColumnReader(r), Cells::Numbers(out)) => {
                    read_chunk(r, max_def, rows, out, nan, |v| scale(be_signed(v.data())))?;
                }
                (ColumnReader::FixedLenByteArrayColumnReader(r), Cells::Numbers(out)) => {
                    let half = conv == Conversion::Float16;
                    read_chunk(r, max_def, rows, out, nan, |v| {
                        let b = v.data();
                        if half && b.len() == 2 {
                            half_to_f64(u16::from_le_bytes([b[0], b[1]]))
                        } else {
                            scale(be_signed(b))
                        }
                    })?;
                }
                (ColumnReader::ByteArrayColumnReader(r), Cells::Texts(out)) => {
                    read_chunk(r, max_def, rows, out, String::new, |v| text_of(v.data(), conv))?;
                }
                (ColumnReader::FixedLenByteArrayColumnReader(r), Cells::Texts(out)) => {
                    read_chunk(r, max_def, rows, out, String::new, |v| text_of(v.data(), conv))?;
                }
                (_, _) => {
                    return Err(ForeignError(format!("column {}: unexpected physical type", d.path().string())));
                }
            }
            let len = match &cells[k] {
                Cells::Numbers(v) => v.len(),
                Cells::Texts(v) => v.len(),
            };
            let expected = cells.iter().take(k).next().map_or(len, |c| match c {
                Cells::Numbers(v) => v.len(),
                Cells::Texts(v) => v.len(),
            });
            if len != expected {
                return Err(ForeignError(format!("column {}: row count does not match", d.path().string())));
            }
        }
    }
    let names = stat_data::unique_names(chosen.iter().map(|&(i, _)| schema.column(i).path().string()).collect());
    let columns: Vec<Column> = chosen
        .iter()
        .zip(cells)
        .zip(names)
        .map(|((&(_, conv), data), name)| match data {
            Cells::Texts(t) => Column::text(name, t),
            Cells::Numbers(v) => match conv {
                Conversion::Date => Column::date_time(name, v, TemporalDisplay::new(TemporalFormat::Date)),
                Conversion::Timestamp(_) => Column::date_time(name, v, TemporalDisplay::new(TemporalFormat::DateTime)),
                Conversion::Time(_) => Column::date_time(name, v, TemporalDisplay::new(TemporalFormat::TimeOfDay)),
                Conversion::Boolean => Column { level: MeasurementLevel::Nominal, ..Column::numeric(name, v) },
                _ => Column::numeric(name, v),
            },
        })
        .collect();
    if !skipped_nested.is_empty() {
        notes.push(format!(
            "{} list or map column{} left out, as {} no flat form: {}.",
            skipped_nested.len(),
            if skipped_nested.len() == 1 { " was" } else { "s were" },
            if skipped_nested.len() == 1 { "it has" } else { "they have" },
            skipped_nested.join(", ")
        ));
    }
    if columns.is_empty() {
        return Err(ForeignError("the file has no columns that can be read as a table".into()));
    }
    let table = DataTable::new(name, columns).map_err(|e| ForeignError(e.to_string()))?;
    Ok((table, notes))
}

/// Seconds since 1970 of an INT96 timestamp (nanoseconds of the day in the
/// first eight bytes, Julian day in the last four), computed from its parts:
/// the parquet crate's own conversion wraps outside 1677–2262, where the
/// placeholder dates 0001-01-01 and 9999-12-31 of older writers fall.
fn int96_seconds(d: &[u32]) -> f64 {
    let d: [u32; 3] = [0, 1, 2].map(|i| d.get(i).copied().unwrap_or(0));
    const JULIAN_DAY_OF_1970: i64 = 2_440_588;
    let nanos_of_day = u64::from(d[0]) | (u64::from(d[1]) << 32);
    let days = i64::from(d[2]) - JULIAN_DAY_OF_1970;
    (days * 86_400) as f64 + nanos_of_day as f64 / 1e9
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Placeholder dates far outside 1677–2262 keep their day (the parquet
    /// crate's own conversion wraps them).
    #[test]
    fn int96_timestamps_outside_the_nanosecond_range() {
        let noon = 43_200_u64 * 1_000_000_000;
        let parts = |nanos: u64, day: u32| [nanos as u32, (nanos >> 32) as u32, day];
        assert_eq!(int96_seconds(&parts(noon, 2_440_588)), 43_200.0);
        assert_eq!(int96_seconds(&parts(0, 5_373_484)), 253_402_214_400.0, "9999-12-31");
        assert_eq!(int96_seconds(&parts(0, 1_721_426)), -62_135_596_800.0, "0001-01-01");
        assert_eq!(int96_seconds(&parts(1_500_000_000, 2_440_587)), -86_398.5);
    }

    #[test]
    fn decimals_and_halves() {
        assert_eq!(be_signed(&[0x01, 0x00]), 256.0);
        assert_eq!(be_signed(&[0xFF, 0xFE]), -2.0);
        assert_eq!(be_signed(&[0xFF, 0x00, 0x00]), -65536.0);
        assert_eq!(half_to_f64(0x3C00), 1.0);
        assert_eq!(half_to_f64(0xC000), -2.0);
        assert_eq!(half_to_f64(0x3555), 0.333_251_953_125);
    }
}

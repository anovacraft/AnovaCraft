//! Parquet, Stata and SAS transport files read back as pandas (and, for SAS
//! transport version 8, pyreadstat) reads them. The files and the reference
//! are written by `tests/data/foreign/make_foreign_files.py`.

use std::path::{Path, PathBuf};

use app_model::file_formats::Opened;
use app_model::files::{open_path, open_path_with};
use stat_core::accuracy::record_value;
use stat_data::temporal::seconds_from_civil;
use stat_data::{ColumnData, JsonValue, MeasurementLevel, TemporalFormat, parse_json};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/foreign")
}

fn reference() -> JsonValue {
    let text = std::fs::read_to_string(dir().join("foreign_reference.json")).expect("reference");
    parse_json(&text).expect("reference JSON")
}

fn tables(file: &str) -> Vec<(stat_data::DataTable, Vec<String>)> {
    open_path(&dir().join(file))
        .unwrap_or_else(|e| panic!("{file}: {e}"))
        .into_iter()
        .map(|o| match o {
            Opened::Table(t, n) => (t, n),
            Opened::Project(_) => panic!("{file}: a project"),
        })
        .collect()
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs()).max(1.0)
}

/// Every reference file, every table, every column and value.
#[test]
fn every_file_reads_as_pandas_reads_it() {
    let reference = reference();
    let files = match reference.get("files") {
        Some(JsonValue::Object(f)) => f.clone(),
        _ => panic!("no files"),
    };
    assert!(files.len() >= 20, "expected the full set of reference files");
    let mut checked_values = 0usize;
    for (file, entries) in &files {
        let JsonValue::Array(entries) = entries else { panic!() };
        let read = tables(file);
        assert_eq!(read.len(), entries.len(), "{file}: number of tables");
        for (entry, (table, _notes)) in entries.iter().zip(&read) {
            let rows = entry.get("rows").and_then(JsonValue::as_f64).unwrap() as usize;
            assert_eq!(table.n_rows(), rows, "{file}: rows");
            let JsonValue::Array(columns) = entry.get("columns").unwrap() else { panic!() };
            let names: Vec<&str> = columns.iter().map(|c| c.get("name").and_then(JsonValue::as_str).unwrap()).collect();
            let ours: Vec<&str> = table.columns().iter().map(|c| c.name.as_str()).collect();
            assert_eq!(ours, names, "{file}: column names");
            for (col, refc) in table.columns().iter().zip(columns) {
                let kind = refc.get("kind").and_then(JsonValue::as_str).unwrap();
                let JsonValue::Array(values) = refc.get("values").unwrap() else { panic!() };
                let what = format!("{file}: column {}", col.name);
                // Single and half precision floats: pandas widens the stored
                // value, the application keeps its shortest decimal.
                let rel = if matches!(col.name.as_str(), "f32" | "half") { 1e-6 } else { 1e-12 };
                match kind {
                    "text" => {
                        let ColumnData::Text(t) = &col.data else { panic!("{what}: not text") };
                        for (r, v) in values.iter().enumerate() {
                            assert_eq!(t[r], v.as_str().unwrap(), "{what} row {r}");
                        }
                    }
                    "number" => {
                        let ColumnData::Numeric(x) = &col.data else { panic!("{what}: not numeric") };
                        for (r, v) in values.iter().enumerate() {
                            match v.as_f64() {
                                None => assert!(x[r].is_nan(), "{what} row {r}: {} should be missing", x[r]),
                                Some(e) => {
                                    let allowed = rel * x[r].abs().max(e.abs()).max(1.0);
                                    record_value(file!(), &format!("{what} row {r}"), x[r], e, allowed);
                                    assert!(close(x[r], e, rel), "{what} row {r}: {} vs {e}", x[r]);
                                }
                            }
                        }
                    }
                    "date" | "datetime" | "time" => {
                        let ColumnData::DateTime { values: x, display } = &col.data else {
                            panic!("{what}: not a date-time column")
                        };
                        match kind {
                            "date" => assert_eq!(display.format, TemporalFormat::Date, "{what}"),
                            "time" => assert_eq!(display.format, TemporalFormat::TimeOfDay, "{what}"),
                            _ => assert!(
                                matches!(display.format, TemporalFormat::Date | TemporalFormat::DateTime),
                                "{what}"
                            ),
                        }
                        for (r, v) in values.iter().enumerate() {
                            match v.as_f64() {
                                None => assert!(x[r].is_nan(), "{what} row {r}: should be missing"),
                                Some(e) => {
                                    record_value(file!(), &format!("{what} row {r} (s)"), x[r], e, 1e-6);
                                    assert!((x[r] - e).abs() < 1e-6, "{what} row {r}: {} vs {e}", x[r]);
                                }
                            }
                        }
                    }
                    other => panic!("unknown kind {other}"),
                }
                checked_values += values.len();
                if let Some(JsonValue::Array(labels)) = refc.get("labels") {
                    assert_eq!(col.level, MeasurementLevel::Nominal, "{what}: labelled columns are nominal");
                    for (r, l) in labels.iter().enumerate() {
                        assert_eq!(col.level_text(r), l.as_str().unwrap(), "{what} row {r}: label");
                    }
                }
            }
        }
    }
    assert!(checked_values > 900, "only {checked_values} values checked");
}

/// pandas reads the SAS transport dates as raw day and second counts from
/// 1960; the application's dates are the same instants.
#[test]
fn transport_dates_match_pandas_raw_counts() {
    let reference = reference();
    let raw = reference.get("files").unwrap().get("trial_v5.xpt").unwrap();
    let JsonValue::Array(entries) = raw else { panic!() };
    let pandas = entries[0].get("pandas_raw").unwrap();
    let epoch = seconds_from_civil(1960, 1, 1, 0, 0, 0.0);
    let (t, _) = &tables("trial_v5.xpt")[0];
    for (name, unit) in [("VISIT", 86_400.0), ("SEEN", 1.0)] {
        let JsonValue::Array(values) = pandas.get(name).unwrap() else { panic!() };
        let x = t.columns().iter().find(|c| c.name == name).unwrap().as_numeric().unwrap();
        for (r, v) in values.iter().enumerate() {
            match v.as_f64() {
                None => assert!(x[r].is_nan()),
                Some(count) => assert!((x[r] - (epoch + count * unit)).abs() < 1e-6, "{name} row {r}"),
            }
        }
    }
}

#[test]
fn transport_members_by_name() {
    let path = dir().join("two_members.xpt");
    let tables = tables("two_members.xpt");
    assert_eq!(tables[0].0.name(), "two_members \u{2013} TRIAL");
    assert_eq!(tables[1].0.name(), "two_members \u{2013} SECOND");
    let opened = open_path_with(&path, &parse_json(r#"{"member": "second"}"#).unwrap()).unwrap();
    let [Opened::Table(t, _)] = opened.as_slice() else { panic!() };
    assert_eq!(t.name(), "two_members");
    assert_eq!(t.n_rows(), 3);
    let err = open_path_with(&path, &parse_json(r#"{"member": "THIRD"}"#).unwrap()).unwrap_err();
    assert!(err.contains("\"TRIAL\", \"SECOND\""), "{err}");
    let err = open_path_with(&dir().join("study_118_lsf.dta"), &parse_json(r#"{"sheet": "x"}"#).unwrap()).unwrap_err();
    assert!(err.contains("takes no open options"), "{err}");
}

#[test]
fn notes_say_what_was_converted() {
    let (_, notes) = &tables("study_118_lsf.dta")[0];
    assert!(notes.iter().any(|n| n.contains("format 118")), "{notes:?}");
    assert!(notes.iter().any(|n| n.contains("1 column with value labels")), "{notes:?}");
    assert!(notes.iter().any(|n| n.contains("variable label was not kept")), "{notes:?}");
    let (_, notes) = &tables("readstat_115.dta")[0];
    assert!(notes.iter().any(|n| n.contains("2 extended missing values")), "{notes:?}");
    let (_, notes) = &tables("logical_types.parquet")[0];
    assert!(notes.iter().any(|n| n.contains("listcol")), "{notes:?}");
}

#[test]
fn damaged_files_are_refused_with_a_message() {
    for file in ["study_118_lsf.dta", "study_114_lsf.dta", "trial_v5.xpt", "mixed_zstd.parquet"] {
        let bytes = std::fs::read(dir().join(file)).unwrap();
        let ext = Path::new(file).extension().unwrap().to_str().unwrap();
        let format = app_model::foreign_data::ForeignFormat::from_extension(ext).unwrap();
        for cut in [0, 10, bytes.len() / 3, bytes.len() / 2, bytes.len() - 7] {
            let result = app_model::foreign_data::read_foreign(format, bytes[..cut].to_vec(), "cut");
            // A file cut inside its padding may still read; it never panics.
            if cut < bytes.len() / 2 {
                assert!(result.is_err(), "{file} cut at {cut} should fail");
            }
        }
    }
}

/// SAS transport files cut at every byte, or stating impossible counts, are
/// refused with a message (cuts inside the 80-byte headers, and a count of
/// 9,999,999,999 variables, used to stop the program).
#[test]
fn damaged_transport_files_never_panic() {
    for file in ["trial_v5.xpt", "trial_v8.xpt", "two_members.xpt"] {
        let bytes = std::fs::read(dir().join(file)).unwrap();
        let format = app_model::foreign_data::ForeignFormat::from_extension("xpt").unwrap();
        for cut in 0..bytes.len() {
            let _ = app_model::foreign_data::read_foreign(format, bytes[..cut].to_vec(), "cut");
        }
        // The variable count in the first NAMESTR header (bytes 48..58).
        let at = bytes.windows(7).position(|w| w == b"NAMESTR" || w == b"NAMSTV8").unwrap() - 20;
        let mut huge = bytes.clone();
        huge[at + 48..at + 58].copy_from_slice(b"9999999999");
        let e = app_model::foreign_data::read_foreign(format, huge, "huge").unwrap_err().to_string();
        assert!(e.contains("ends early"), "{file}: {e}");
    }
}

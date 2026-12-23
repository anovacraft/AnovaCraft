//! Data files written by other statistics software, opened read-only as new
//! tables: Apache Parquet (`.parquet`), Stata (`.dta`, formats 113–119) and
//! SAS transport (`.xpt`, XPORT versions 5 and 8). Each reader follows the
//! format's published description; see [`parquet_file`], [`stata`] and
//! [`sas_transport`]. The application does not write these formats.

mod bytes;
pub mod parquet_file;
pub mod sas_transport;
pub mod stata;

use std::path::Path;

use stat_data::DataTable;

/// Why a file could not be read, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignError(pub String);

impl std::fmt::Display for ForeignError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ForeignError {}

/// A format of another statistics package that the application opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForeignFormat {
    /// Apache Parquet.
    Parquet,
    /// Stata data file.
    Stata,
    /// SAS transport (XPORT) file.
    SasTransport,
}

impl ForeignFormat {
    /// The format's name, for messages.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Parquet => "Parquet",
            Self::Stata => "Stata",
            Self::SasTransport => "SAS transport",
        }
    }

    /// The format of a file with extension `ext` (case-insensitive).
    #[must_use]
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "parquet" | "parq" => Some(Self::Parquet),
            "dta" => Some(Self::Stata),
            "xpt" => Some(Self::SasTransport),
            _ => None,
        }
    }
}

/// Read a file's `bytes` in `format`: one table for Parquet and Stata, one
/// per data set for a SAS transport file. Tables are named `name` (a
/// transport file with several data sets names each `name – data set`).
/// Each table comes with notes on what was converted or left out.
///
/// # Errors
/// The bytes are not a file of that format, or are cut short or
/// inconsistent.
pub fn read_foreign(
    format: ForeignFormat,
    bytes: Vec<u8>,
    name: &str,
) -> Result<Vec<(DataTable, Vec<String>)>, ForeignError> {
    match format {
        ForeignFormat::Parquet => {
            if !parquet_file::is_parquet(&bytes) {
                return Err(ForeignError("not a Parquet file".into()));
            }
            Ok(vec![parquet_file::read_parquet(bytes, name)?])
        }
        ForeignFormat::Stata => {
            if !stata::is_stata(&bytes) {
                return Err(ForeignError(
                    "not a Stata data file this version reads (formats 113 to 119, from Stata 8 onwards)".into(),
                ));
            }
            Ok(vec![stata::read_stata(&bytes, name)?])
        }
        ForeignFormat::SasTransport => {
            Ok(sas_transport::read_transport(&bytes, name)?.into_iter().map(|m| (m.table, m.notes)).collect())
        }
    }
}

/// Read the file at `path` in `format` (see [`read_foreign`]).
///
/// # Errors
/// The file cannot be read, or [`read_foreign`] fails; the message names
/// the file.
pub fn read_foreign_path(
    format: ForeignFormat,
    path: &Path,
    name: &str,
) -> Result<Vec<(DataTable, Vec<String>)>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    read_foreign(format, bytes, name).map_err(|e| format!("{} ({} file): {e}", path.display(), format.label()))
}

//! The iPhone app's File menu beyond opening and saving projects: reading a
//! data file with chosen settings (its sheets, where the table starts),
//! new tables (empty, or from copied cells), data from the web or a
//! database, projects from templates, and exporting data, pictures and
//! reports.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `open_preview` | `path` | `kind` (`text`, `workbook` or `direct`), `sheets` (`name`, `cells`: the first 40 rows), `settings` |
//! | `open_with` | `path`, `options` (as `open_table`'s in scripts: `header_row`, `data_start`, `first_column`, `sheets`, `stack`, …) | `tables`, `notes` |
//! | `new_table` | `name` (optional) | `tables` |
//! | `table_from_text` | `text`, `name` (optional) | `tables`, `notes` |
//! | `export_data` | `table`, `path`, `format` (`csv`, `tsv`, `json`, `xlsx`), `value_labels` | `path` |
//! | `image_columns` | `table` | `columns` (numeric), `x`, `y`, `value` (suggested) |
//! | `image_range` | `table`, `x`, `y`, `value` | `black`, `white`, `width`, `height` |
//! | `export_image` | `table`, `x`, `y`, `value`, `black`, `white`, `format` (`png`, `tiff`), `path` | `path`, `width`, `height` |
//! | `export_reports` | `table`, `path` (format by extension), `reports` (optional indices), `paper` (`letter`, `a4`) | `files` |
//! | `import_web` | `url`, `format` (`auto`, `json`, `delimited`, `html`), `json_path`, `html_table`, `name` | `tables`, `notes` |
//! | `database_kinds` | | `kinds`: `key`, `label`, `server`, `port` |
//! | `database_tables` | `connection`, `password` | `tables` |
//! | `import_database` | `connection` (`kind`, `path`, `host`, `port`, `database`, `user`, `tls`), `password`, `query` or `table`, `name` | `tables`, `notes` |
//! | `template_info` | `path`, `tables` (open tables to build on, one per template table) | `tables`: `name`, `needs` (`name`, `kind`, `level`, `chosen`), `columns` |
//! | `new_from_template` | `path`, `tables`, `mappings` (per template table, the chosen column for each need) | `tables`, `project`, `notes` |

use std::path::{Path, PathBuf};

use app_model::external::{DatabaseConnection, DatabaseKind, ExternalSource, Secrets, TlsMode, WebFormat, WebRequest};
use app_model::file_formats::{ExportFormat, Opened};
use app_model::image_table::{ImageFileFormat, PixelGrid, encode_image, value_range};
use app_model::project_template::ProjectTemplate;
use app_model::report_export::{ExportOptions, ExportScope, PaperSize, ReportFormat};
use app_model::report_transfer::ColumnMapping;
use serde_json::{Value, json};
use stat_data::{ColumnData, DataTable, RowStateManager};

use super::{bad, document, table_json, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 15] = [
    "open_preview",
    "open_with",
    "new_table",
    "table_from_text",
    "export_data",
    "image_columns",
    "image_range",
    "export_image",
    "export_reports",
    "import_web",
    "database_kinds",
    "database_tables",
    "import_database",
    "template_info",
    "new_from_template",
];

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// Convert serde JSON to the engine's own JSON.
pub(crate) fn engine_json(v: &Value) -> AgentResult<stat_data::JsonValue> {
    stat_data::parse_json(&v.to_string()).map_err(failed)
}

/// Add `table` as a new open table; returns its id.
fn add_table(session: &mut Session, table: DataTable, external: Option<ExternalSource>) -> String {
    session.add_project(app_model::Project {
        rows: RowStateManager::new(table.n_rows()),
        table,
        reports: Vec::new(),
        origin: None,
        external,
        scripts: Vec::new(),
    })
}

fn opened_json(session: &Session, ids: &[String], notes: &[String]) -> Value {
    let tables: Vec<Value> = ids.iter().filter_map(|id| session.document(id)).map(|d| table_json(session, d)).collect();
    json!({ "tables": tables, "notes": notes })
}

/// Run a File menu command (see the module's table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "open_preview" => open_preview(Path::new(text(args, "path")?)),
        "open_with" => {
            let path = PathBuf::from(text(args, "path")?);
            let options = engine_json(args.get("options").unwrap_or(&json!({})))?;
            let opened = app_model::files::open_path_with(&path, &options).map_err(AgentError::Failed)?;
            let mut ids = Vec::new();
            let mut notes = Vec::new();
            for o in opened {
                match o {
                    Opened::Table(t, n) => {
                        notes.extend(n);
                        ids.push(add_table(session, t, None));
                    }
                    Opened::Project(p) => ids.push(session.add_project(*p)),
                }
            }
            // As read from the file: nothing to save yet.
            super::editing::mark_saved(session, &ids);
            Ok(opened_json(session, &ids, &notes))
        }
        "new_table" => {
            let name = args.get("name").and_then(Value::as_str).filter(|n| !n.trim().is_empty()).unwrap_or("Untitled");
            let table = DataTable::new(name, vec![stat_data::Column::numeric("Column 1", Vec::new())]).map_err(failed)?;
            let id = add_table(session, table, None);
            Ok(opened_json(session, &[id], &[]))
        }
        "table_from_text" => {
            let name = args.get("name").and_then(Value::as_str).filter(|n| !n.trim().is_empty()).unwrap_or("Pasted");
            let (table, notes) = app_model::clipboard::table_from_text(name, text(args, "text")?)
                .map_err(|e| AgentError::Failed(app_model::clipboard::error_text(&e)))?;
            let id = add_table(session, table, None);
            Ok(opened_json(session, &[id], &notes))
        }
        "export_data" => export_data(session, args),
        "image_columns" => image_columns(session, args),
        "image_range" => {
            let grid = image_grid(session, args)?;
            let (black, white) = value_range(&grid.values);
            Ok(json!({ "black": black, "white": white, "width": grid.cols, "height": grid.rows }))
        }
        "export_image" => export_image(session, args),
        "export_reports" => export_reports(session, args),
        "import_web" => import_web(session, args),
        "database_kinds" => {
            let kinds: Vec<Value> = [DatabaseKind::Sqlite, DatabaseKind::Postgres, DatabaseKind::MySql]
                .into_iter()
                .filter(|k| k.available())
                .map(|k| json!({ "key": k.key(), "label": k.label(), "server": k.is_server(), "port": k.default_port() }))
                .collect();
            Ok(json!({ "kinds": kinds }))
        }
        "database_tables" => {
            let Arrived::Names(tables) = database_tables(args)?.arrived() else { return Err(bad("not a list")) };
            Ok(json!({ "tables": tables.map_err(AgentError::Failed)? }))
        }
        "import_database" => import_database(session, args),
        "template_info" => template_info(session, args),
        "new_from_template" => new_from_template(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

// ---------------------------------------------------------------- opening

/// The first rows of each sheet (or of the text file), for choosing where
/// the table starts; `direct` for a file that opens without choices.
fn open_preview(path: &Path) -> AgentResult<Value> {
    let Some(raw) = app_model::files::read_raw(path).map_err(AgentError::Failed)? else {
        return Ok(json!({ "kind": "direct", "sheets": [] }));
    };
    // Each sheet's first rows, and where the table seems to start (rows and
    // columns numbered from 1); `plain` when it starts in the top-left cell.
    let sheet = |raw: &app_model::open_data::RawSheet| {
        let d = app_model::open_data::detect_settings(raw, None).block;
        let cells: Vec<Vec<String>> = raw.cells.iter().take(40).map(|r| r.iter().take(30).cloned().collect()).collect();
        let plain = d.header_row == Some(1) && d.first_column == 1 && d.data_start == 2;
        json!({
            "name": raw.name, "cells": cells, "plain": plain,
            "header_row": d.header_row.unwrap_or(0), "data_start": d.data_start, "first_column": d.first_column,
        })
    };
    Ok(match raw {
        app_model::files::RawFile::Text { text, notes, .. } => {
            let cells = app_model::clipboard::parse(&text).unwrap_or_default();
            let name = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            let raw = app_model::open_data::RawSheet::new(name, cells);
            json!({ "kind": "text", "sheets": [sheet(&raw)], "notes": notes })
        }
        app_model::files::RawFile::Workbook(sheets) => {
            let list: Vec<Value> = sheets.iter().filter(|s| !s.is_blank()).map(sheet).collect();
            json!({ "kind": "workbook", "sheets": list })
        }
    })
}

// ---------------------------------------------------------------- exporting

fn export_data(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let path = PathBuf::from(text(args, "path")?);
    let format = match text(args, "format")? {
        "csv" => ExportFormat::Csv,
        "tsv" => ExportFormat::Tsv,
        "json" => ExportFormat::Json,
        "xlsx" => ExportFormat::Excel,
        other => return Err(bad(format!("unknown data format {other:?}"))),
    };
    let labelled = if args.get("value_labels").and_then(Value::as_bool).unwrap_or(false) {
        app_model::files::with_value_labels(&doc.project.table)
    } else {
        None
    };
    let table = labelled.as_ref().unwrap_or(&doc.project.table);
    app_model::files::export_table(table, format, &path).map_err(AgentError::Failed)?;
    Ok(json!({ "path": path.display().to_string() }))
}

fn numeric_columns(table: &DataTable) -> Vec<String> {
    table.columns().iter().filter(|c| matches!(c.data, ColumnData::Numeric(_))).map(|c| c.name.clone()).collect()
}

fn image_columns(session: &Session, args: &Value) -> AgentResult<Value> {
    let table = &document(session, args)?.project.table;
    let columns = numeric_columns(table);
    let pick = |want: &str, fallback: usize| {
        columns.iter().find(|c| c.eq_ignore_ascii_case(want)).or_else(|| columns.get(fallback)).cloned()
    };
    let value = ["Grey", "Gray", "Value", "Brightness", "Intensity"]
        .iter()
        .find_map(|w| columns.iter().find(|c| c.eq_ignore_ascii_case(w)))
        .or_else(|| columns.get(2))
        .cloned();
    Ok(json!({ "columns": columns, "x": pick("x", 0), "y": pick("y", 1), "value": value }))
}

fn image_grid(session: &Session, args: &Value) -> AgentResult<PixelGrid> {
    let doc = document(session, args)?;
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let col = |key: &str| -> AgentResult<&[f64]> {
        let name = text(args, key)?;
        table
            .columns()
            .iter()
            .find(|c| c.name == name)
            .and_then(|c| c.as_numeric())
            .ok_or_else(|| bad(format!("{name:?} is not a numeric column")))
    };
    let (x, y, v) = (col("x")?, col("y")?, col("value")?);
    let names = [text(args, "x")?, text(args, "y")?, text(args, "value")?];
    if names[0] == names[1] || names[0] == names[2] || names[1] == names[2] {
        return Err(bad("choose three different columns"));
    }
    PixelGrid::from_columns(x, y, v, &|r| !(r < rows.len() && rows.is_excluded(r))).map_err(failed)
}

fn export_image(session: &Session, args: &Value) -> AgentResult<Value> {
    let grid = image_grid(session, args)?;
    let (lo, hi) = value_range(&grid.values);
    let black = args.get("black").and_then(Value::as_f64).unwrap_or(lo);
    let white = args.get("white").and_then(Value::as_f64).unwrap_or(hi);
    if white <= black {
        return Err(bad("the white value must be above the black value"));
    }
    let format = match args.get("format").and_then(Value::as_str).unwrap_or("png") {
        "tiff" => ImageFileFormat::Tiff16,
        _ => ImageFileFormat::Png8,
    };
    let path = PathBuf::from(text(args, "path")?);
    let bytes = encode_image(&grid, (black, white), format).map_err(failed)?;
    app_model::safe_write::write_file(&path, bytes).map_err(|e| AgentError::Failed(format!("could not write {}: {e}", path.display())))?;
    Ok(json!({ "path": path.display().to_string(), "width": grid.cols, "height": grid.rows }))
}

/// Paper size from `paper` (`a4` or `letter`; Letter by default).
pub(crate) fn paper(args: &Value) -> PaperSize {
    match args.get("paper").and_then(Value::as_str) {
        Some("a4") => PaperSize::A4,
        _ => PaperSize::Letter,
    }
}

/// Several reports of a table in one document (the format from the path's
/// extension); Markdown writes its pictures beside it.
fn export_reports(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let path = PathBuf::from(text(args, "path")?);
    let format = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(ReportFormat::from_extension)
        .ok_or_else(|| bad("name the file with .pdf, .docx, .pptx, .html, .md or .xlsx"))?;
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let chosen: Vec<usize> = match args.get("reports").and_then(Value::as_array) {
        Some(list) => list.iter().filter_map(Value::as_u64).filter_map(|i| usize::try_from(i).ok()).collect(),
        None => (0..doc.project.reports.len()).collect(),
    };
    let computed: Vec<(usize, Result<std::sync::Arc<app_model::ComputedReport>, String>)> = chosen
        .iter()
        .filter_map(|&i| doc.project.reports.get(i).map(|s| (i, app_model::report_cache::computed(s, table, rows).map_err(|e| e.to_string()))))
        .collect();
    let titles: Vec<String> = computed
        .iter()
        .map(|(i, c)| c.as_ref().map_or_else(|_| app_model::analysis_key(&doc.project.reports[*i], table), |c| c.title.clone()))
        .collect();
    let closed: Vec<Vec<usize>> = computed
        .iter()
        .map(|(_, c)| {
            c.as_ref()
                .map(|c| c.sections.iter().enumerate().filter(|(_, s)| s.kind.starts_closed()).map(|(k, _)| k).collect())
                .unwrap_or_default()
        })
        .collect();
    let reports: Vec<app_model::html_export::HtmlReport<'_>> = computed
        .iter()
        .zip(&titles)
        .zip(&closed)
        .map(|(((i, c), title), closed)| app_model::html_export::HtmlReport {
            title,
            saved: &doc.project.reports[*i],
            sections: c.as_ref().map(|c| c.sections.as_slice()).map_err(String::as_str),
            closed,
        })
        .collect();
    let date = app_model::html_export::export_date();
    let source = app_model::html_export::HtmlSource { table_name: table.name(), rows, data: Some(table), date: &date };
    let name = path.file_name().map_or_else(|| "reports".to_owned(), |n| n.to_string_lossy().into_owned());
    let files = app_model::report_export::render(
        ExportScope::All(&reports),
        source,
        format,
        ExportOptions { paper: paper(args) },
        &name,
    )
    .map_err(AgentError::Failed)?;
    let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut written = Vec::new();
    for (relative, bytes) in files {
        let out = folder.join(relative);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(failed)?;
        }
        app_model::safe_write::write_file(&out, bytes).map_err(|e| AgentError::Failed(format!("could not write {}: {e}", out.display())))?;
        written.push(out.display().to_string());
    }
    Ok(json!({ "files": written }))
}

// ---------------------------------------------------------------- external data

/// Something read over the network (or from a database file).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum External {
    Web { request: WebRequest, name: String },
    Query { connection: DatabaseConnection, password: String, query: String, name: String },
    /// The database's tables, to choose from.
    Tables { connection: DatabaseConnection, password: String },
}

/// What came of reading an [`External`].
#[derive(Debug)]
pub(crate) enum Arrived {
    Table(Result<(DataTable, Vec<String>), String>),
    Names(Result<Vec<String>, String>),
}

impl External {
    pub(crate) fn read(self) -> (Self, Arrived) {
        let arrived = match &self {
            Self::Web { request, name } => Arrived::Table(app_model::external::fetch(request, &Secrets::default(), name)),
            Self::Query { connection, password, query, name } => {
                Arrived::Table(app_model::external::run_query(connection, password, query, name))
            }
            Self::Tables { connection, password } => Arrived::Names(app_model::external::list_tables(connection, password)),
        };
        (self, arrived)
    }

    /// The table this reads: the one that arrived before the command began
    /// ([`with_read`]), or read now.
    pub(super) fn table(self) -> AgentResult<(DataTable, Vec<String>)> {
        match self.arrived() {
            Arrived::Table(t) => t.map_err(AgentError::Failed),
            Arrived::Names(_) => Err(bad("not a table")),
        }
    }

    fn arrived(self) -> Arrived {
        let early = ARRIVED.with(|a| a.borrow_mut().take());
        match early {
            Some((request, arrived)) if request == self => arrived,
            _ => self.read().1,
        }
    }
}

thread_local! {
    /// What was read for the command running on this thread.
    static ARRIVED: std::cell::RefCell<Option<(External, Arrived)>> = const { std::cell::RefCell::new(None) };
}

/// What `command` will read from outside, so that the caller can read it
/// without holding the session; `None` for every other command.
///
/// # Errors
/// As the command itself: missing or wrong arguments.
#[cfg(feature = "ffi")]
pub(crate) fn reads(session: &Session, command: &str, args: &Value) -> AgentResult<Option<External>> {
    Ok(match command {
        "import_web" => {
            let (request, name) = web_request(args)?;
            Some(External::Web { request, name })
        }
        "import_database" => Some(database_query(args)?),
        "database_tables" => Some(database_tables(args)?),
        "refresh_source" => Some(super::report_menu::source_of(session, args)?),
        _ => None,
    })
}

/// Run `body`, a command, with what [`reads`] said it would read.
#[cfg(feature = "ffi")]
pub(crate) fn with_read<T>(read: Option<(External, Arrived)>, body: impl FnOnce() -> T) -> T {
    ARRIVED.with(|a| *a.borrow_mut() = read);
    let out = body();
    ARRIVED.with(|a| *a.borrow_mut() = None);
    out
}

fn password(args: &Value) -> String {
    args.get("password").and_then(Value::as_str).unwrap_or("").to_owned()
}

fn database_tables(args: &Value) -> AgentResult<External> {
    Ok(External::Tables { connection: connection(args)?, password: password(args) })
}

/// The request of `import_web` and the new table's name.
fn web_request(args: &Value) -> AgentResult<(WebRequest, String)> {
    let mut request = WebRequest::new(text(args, "url")?.trim());
    request.format = match args.get("format").and_then(Value::as_str).unwrap_or("auto") {
        "json" => WebFormat::Json,
        "delimited" => WebFormat::Delimited,
        "html" => WebFormat::Html,
        _ => WebFormat::Auto,
    };
    if let Some(p) = args.get("json_path").and_then(Value::as_str) {
        p.clone_into(&mut request.json_path);
    }
    if let Some(t) = args.get("html_table").and_then(Value::as_str) {
        t.clone_into(&mut request.html_table);
    }
    let name = args
        .get("name")
        .and_then(Value::as_str)
        .filter(|n| !n.trim().is_empty())
        .map_or_else(|| web_name(&request.url), str::to_owned);
    Ok((request, name))
}

fn import_web(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (mut request, name) = web_request(args)?;
    let (table, notes) = External::Web { request: request.clone(), name }.table()?;
    request.url = app_model::external::strip_url_secrets(&request.url);
    let id = add_table(session, table, Some(ExternalSource::Web(request)));
    Ok(opened_json(session, &[id], &notes))
}

/// A table name from the last part of a web address.
fn web_name(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url).trim_end_matches('/');
    let last = path.rsplit('/').next().unwrap_or("web data");
    let stem = last.rsplit_once('.').map_or(last, |(s, _)| s);
    if stem.is_empty() || stem.contains(':') { "Web data".to_owned() } else { stem.to_owned() }
}

fn connection(args: &Value) -> AgentResult<DatabaseConnection> {
    let c = args.get("connection").ok_or_else(|| bad("`connection` is missing"))?;
    let field = |k: &str| c.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let kind = DatabaseKind::from_key(&field("kind")).ok_or_else(|| bad("unknown database kind"))?;
    if !kind.available() {
        return Err(bad(format!("{} is not available in this build", kind.label())));
    }
    let mut connection = DatabaseConnection::new(kind);
    connection.path = field("path");
    if kind.is_server() {
        connection.host = field("host");
        connection.database = field("database");
        connection.user = field("user");
        connection.port = c
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|p| u16::try_from(p).ok())
            .unwrap_or_else(|| kind.default_port());
        connection.tls = match c.get("tls").and_then(Value::as_str) {
            Some("disable") => TlsMode::Disable,
            Some("require") => TlsMode::Require,
            _ => TlsMode::Prefer,
        };
    }
    Ok(connection)
}

/// The query of `import_database`.
fn database_query(args: &Value) -> AgentResult<External> {
    let connection = connection(args)?;
    let query = match (args.get("query").and_then(Value::as_str), args.get("table").and_then(Value::as_str)) {
        (Some(q), _) if !q.trim().is_empty() => q.to_owned(),
        (_, Some(t)) => connection.kind.select_all(t),
        _ => return Err(bad("write a query, or choose a table")),
    };
    let name = args
        .get("name")
        .and_then(Value::as_str)
        .or_else(|| args.get("table").and_then(Value::as_str))
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("Query")
        .to_owned();
    Ok(External::Query { connection, password: password(args), query, name })
}

fn import_database(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let request = database_query(args)?;
    let External::Query { connection, query, .. } = request.clone() else { return Err(bad("not a query")) };
    let (table, notes) = request.table()?;
    let id = add_table(session, table, Some(ExternalSource::Database { connection, query }));
    Ok(opened_json(session, &[id], &notes))
}

// ---------------------------------------------------------------- templates

fn template(path: &Path) -> AgentResult<ProjectTemplate> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| AgentError::Failed(format!("could not read {}: {e}", path.display())))?;
    ProjectTemplate::parse(&text).map_err(failed)
}

fn targets<'a>(session: &'a Session, args: &Value, n: usize) -> AgentResult<Vec<&'a DataTable>> {
    let ids = super::ids(args);
    if ids.len() != n {
        return Err(bad(format!("the template needs {n} table{}", if n == 1 { "" } else { "s" })));
    }
    ids.iter()
        .map(|id| session.document(id).map(|d| &d.project.table).ok_or_else(|| bad(format!("no open table is {id:?}"))))
        .collect()
}

fn template_info(session: &Session, args: &Value) -> AgentResult<Value> {
    let t = template(Path::new(text(args, "path")?))?;
    let given = super::ids(args);
    let data: Vec<Option<&DataTable>> = (0..t.tables.len())
        .map(|i| given.get(i).and_then(|id| session.document(id)).map(|d| &d.project.table))
        .collect();
    let tables: Vec<Value> = t
        .tables
        .iter()
        .zip(&data)
        .map(|(tt, target)| {
            let mapping = target.map(|d| ColumnMapping::new(tt.needs.clone(), d));
            let needs: Vec<Value> = tt
                .needs
                .iter()
                .enumerate()
                .map(|(k, n)| {
                    json!({
                        "name": n.name,
                        "kind": n.kind.label(),
                        "level": super::level(n.level),
                        "chosen": mapping.as_ref().and_then(|m| m.chosen[k].clone()),
                    })
                })
                .collect();
            let columns: Vec<String> =
                target.map(|d| d.columns().iter().map(|c| c.name.clone()).collect()).unwrap_or_default();
            json!({ "name": tt.name, "needs": needs, "columns": columns })
        })
        .collect();
    Ok(json!({ "tables": tables }))
}

fn new_from_template(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let t = template(Path::new(text(args, "path")?))?;
    let data: Vec<DataTable> = targets(session, args, t.tables.len())?.into_iter().cloned().collect();
    let given = args.get("mappings").and_then(Value::as_array);
    let mappings: Vec<ColumnMapping> = t
        .tables
        .iter()
        .zip(&data)
        .enumerate()
        .map(|(i, (tt, d))| {
            let mut m = ColumnMapping::new(tt.needs.clone(), d);
            if let Some(list) = given.and_then(|g| g.get(i)).and_then(Value::as_array) {
                for (k, c) in list.iter().enumerate().take(m.chosen.len()) {
                    if let Some(name) = c.as_str() {
                        m.chosen[k] = Some(name.to_owned());
                    }
                }
            }
            m
        })
        .collect();
    let (file, notes) = t.apply(&data, &mappings).map_err(failed)?;
    let mut ids = Vec::new();
    for table in &file.tables {
        ids.push(session.add_project(table.to_project(file.scripts.clone())));
    }
    let attached = super::project::call(session, "project_attach", &json!({ "tables": ids }))?;
    let key = attached.get("project").and_then(Value::as_str).unwrap_or_default().to_owned();
    {
        let parts = super::project::parts_mut(session, &key)?;
        for (m, t) in parts.members.iter_mut().zip(&file.tables) {
            m.id = t.id.clone();
            m.lineage.clone_from(&t.lineage);
        }
        let mut shell = file.clone();
        shell.tables.clear();
        parts.shell = shell;
        parts.changed = true;
    }
    let mut out = opened_json(session, &ids, &notes);
    out["project"] = json!(key);
    Ok(out)
}

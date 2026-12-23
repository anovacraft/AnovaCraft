//! What the iPhone app (SwiftUI, `apple/AnovaCraftPhone`) asks the engine
//! for, as JSON commands over one C function
//! ([`crate::ffi::anovacraft_phone_call`]).
//!
//! The phone draws everything itself with native controls, so these
//! commands hand over data shaped for drawing rather than for an AI agent:
//! report sections in order with their table cells, a ranked list of
//! effects for an Effect Pareto, and plots as pictures drawn by the same
//! figure code that exports them on the desktop. Projects open with every
//! table (the version-3 form too), and reports made on the phone are written
//! back into the project file without touching anything else in it, so the
//! file opens on a Mac or iPad with the new reports added.
//!
//! New analyses use the forms of [`crate::forms`], which the phone draws
//! from data: each field names the setting it fills, which columns may fill
//! it, its default and when it shows. Every analysis still runs through
//! `run_analysis`, so its report is the one the desktop dialog makes.
//!
//! Commands (`args` and results are JSON objects):
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `open` | `path` | `tables` (as `table`), `notes` |
//! | `samples` | | `samples`: `name`, `topic`, `description` |
//! | `open_sample` | `name` | `tables` |
//! | `table` | `table` | `id`, `name`, `rows`, `columns` (`name`, `level`, `numeric`), `reports` (`index`, `title`, `analysis`), `added` |
//! | `rows` | `table`, `start`, `count` | `columns`, `rows` (cell text), `excluded`, `total` |
//! | `report` | `table`, `report`, `collapsed` | `title`, `analysis`, `sections` (plots as `chart` data), `explorer` |
//! | `plot` | `table`, `report`, `section`, `width` (points) | `png` (base64) |
//! | `row_states` | `table` | `total`, `selected`, `excluded`, `hidden` (row numbers) |
//! | `set_rows` | `table`, `action` (select, clear, invert, exclude, include_all, hide, unhide_all), `rows`, `mode` | the states, `reports_changed` |
//! | `explorer` | `table`, `report`, `settings`, `set` (`factor`, `value`) | `explorer`: factors, settings, prediction, panels |
//! | `surface` | `table`, `report`, `settings`, `x`, `y`, `resolution`, `levels` | `surface`: grid, contours, current point, observed rows (a contour and surface plot's: [`three_d`]) |
//! | `report_options` | `table`, `report` | `switches`: `key`, `label`, `on` |
//! | `set_report_option` | `table`, `report`, `key`, `on` | `report` |
//! | `report_settings`, `set_report_settings`, `edit_analysis`, `rerun_analysis` | see [`report_settings`] | |
//! | `bootstrap_choices` | `table`, `report`, `section` | `columns`, `rows`, defaults |
//! | `run_bootstrap` | `table`, `report`, `section`, `columns`, `rows`?, `replicates`, `level`, `seed` | `report`, `title` |
//! | `export_report` | `table`, `report`, `path` | `path` (PDF, HTML, Word, … by extension) |
//! | `forms` | | `analyses` (see [`crate::forms::form_json`]) |
//! | `levels` | `table`, `column` | `levels` (distinct values, first 500) |
//! | `run_form` | `table`, `analysis`, `values` | `report` (index, 0), `title` |
//! | `close` | `tables` | |
//!
//! Data editing commands (cells, rows, columns, formulas, undo and redo)
//! are listed in [`editing`].
//! Model explanations, the several-responses panel and figures of the
//! interactive views: [`model_views`].
//! Scripts, notebooks and recording: [`scripts`] and [`recording`]; formula
//! columns: [`formulas`]; plot settings, figures and copied styles:
//! [`plot_settings`]; 3-D scatter plots, data surfaces and contour looks:
//! [`three_d`].

use std::path::Path;
use std::sync::Arc;

use app_model::project::load_project_file_noting;
use app_model::report_export::PaperSize;
use app_model::{ComputedReport, SavedReport, SectionContent};
use serde_json::{Value, json};
use stat_data::{ColumnData, MeasurementLevel};
use stat_script::{OpenDocument, Report};
use stat_viz::export::VectorFormat;

use crate::{AgentError, AgentResult, Session, table_id};

fn bad(message: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(message.into())
}

fn text<'a>(args: &'a Value, key: &str) -> AgentResult<&'a str> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| bad(format!("`{key}` is missing")))
}

fn index(args: &Value, key: &str) -> usize {
    args.get(key).and_then(Value::as_u64).map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX))
}

fn ids(args: &Value) -> Vec<String> {
    args.get("tables")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn document<'a>(session: &'a Session, args: &Value) -> AgentResult<&'a OpenDocument> {
    let id = text(args, "table")?;
    session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))
}

/// Run `command` with `args` on `session`.
///
/// # Errors
/// Unknown command, missing or invalid arguments, or the step failed (a file
/// that cannot be read or written, a report that cannot be computed).
pub fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    app_model::report_cache::enable();
    session.without_undo_history();
    report_ids::sync(session);
    let answer = run(session, command, args);
    report_ids::sync(session);
    answer
}

/// [`call`] for the app, where every report is named by an id that stays
/// the same while others are added and removed, not by its position.
///
/// # Errors
/// As [`call`], and when a report named was removed meanwhile.
pub fn call_app(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    report_ids::outside(session, command, args)
}

fn run(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    if recording::follows(session, command) {
        return recording::follow(session, command, args);
    }
    if let Some(result) = editing::call(session, command, args) {
        return result;
    }
    match command {
        "open" => open(session, Path::new(text(args, "path")?)),
        "samples" => Ok(samples()),
        "open_sample" => open_sample(session, text(args, "name")?),
        "table" => Ok(table_json(session, document(session, args)?)),
        "rows" => Ok(rows(document(session, args)?, index(args, "start"), args.get("count").and_then(Value::as_u64))),
        "report" => report_view(document(session, args)?, index(args, "report"), args),
        "row_states" => Ok(rows::states_json(&document(session, args)?.project.rows)),
        "set_rows" => rows::set_rows(session, args),
        "explorer" => explorer::explorer(session, args),
        "surface" if three_d::is_data_surface(session, args) => three_d::data_surface(session, args),
        "surface" => surface::surface(session, args),
        "report_options" => options::report_options(session, args),
        "set_report_option" => options::set_report_option(session, args),
        "report_columns" => options::report_columns(session, args),
        "save_report_columns" => options::save_report_columns(session, args),
        "bootstrap_choices" => bootstrap::choices(session, args),
        "run_bootstrap" => bootstrap::run(session, args),
        "plot" => plot(
            document(session, args)?,
            index(args, "report"),
            text(args, "section")?,
            args.get("width").and_then(Value::as_f64),
        ),
        "export_report" => {
            let doc = document(session, args)?;
            let path = text(args, "path")?;
            let computed = report(doc, index(args, "report"))?;
            let report = Report::detached((*computed).clone(), &doc.project.table, &doc.project.rows);
            report.save_to(Path::new(path), PaperSize::default()).map_err(AgentError::Failed)?;
            Ok(json!({ "path": path }))
        }
        "levels" => {
            let doc = session.document(text(args, "table")?).ok_or_else(|| bad("no such open table"))?;
            levels(doc, text(args, "column")?)
        }
        "forms" => Ok(json!({ "analyses": crate::forms::forms_json() })),
        "run_form" => run_form(session, args),
        "designs" | "preview_design" | "create_design" => design::call(session, command, args),
        "close" => {
            let ids = ids(args);
            for id in &ids {
                session.phone_added.remove(id);
            }
            editing::forget(session, &ids);
            session.close(&ids);
            app_model::report_cache::clear();
            Ok(json!({}))
        }
        "script_start" => scripts::script_start(session, args),
        "cell_start" => scripts::cell_start(session, args),
        "script_poll" => scripts::script_poll(session, args),
        "script_stop" => scripts::script_stop(args),
        "notebook_restart" => scripts::notebook_restart(args),
        "script_functions" => Ok(scripts::functions()),
        "project_scripts" => scripts::project_scripts(args),
        "keep_script" => scripts::keep_script(session, args),
        "remove_script" => scripts::remove_script(session, args),
        "save_notebook" => scripts::save_notebook(session, args),
        "remove_notebook" => scripts::remove_notebook(session, args),
        "notebook_as_script" => scripts::notebook_as_script(args),
        "record_start" => recording::start(session),
        "record_stop" => recording::stop(),
        "formula_functions" => Ok(formulas::functions()),
        "formula_preview" => formulas::preview(session, args),
        c if project::COMMANDS.contains(&c) => project::call(session, c, args),
        c if report_menu::COMMANDS.contains(&c) => report_menu::call(session, c, args),
        c if files::COMMANDS.contains(&c) => files::call(session, c, args),
        c if graph::COMMANDS.contains(&c) => graph::call(session, c, args),
        c if three_d::COMMANDS.contains(&c) => three_d::call(session, c, args),
        c if dashboards::COMMANDS.contains(&c) => dashboards::call(session, c, args),
        c if figure::COMMANDS.contains(&c) => figure::call(session, c, args),
        c if extras::COMMANDS.contains(&c) => extras::call(session, c, args),
        c if grid::COMMANDS.contains(&c) => grid::call(session, c, args),
        c if plot_settings::COMMANDS.contains(&c) => plot_settings::call(session, c, args),
        c if report_settings::COMMANDS.contains(&c) => report_settings::call(session, c, args),
        other if data::COMMANDS.contains(&other) => data::call(session, other, args),
        c if model_views::COMMANDS.contains(&c) => model_views::call(session, c, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

// ---------------------------------------------------------------- opening

/// Open a project (every table, in tab order) or a data file.
fn open(session: &mut Session, path: &Path) -> AgentResult<Value> {
    let is_project = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("acraft"));
    let mut opened = Vec::new();
    let mut notes = Vec::new();
    if is_project {
        let text = std::fs::read_to_string(path)
            .map_err(|e| AgentError::Failed(format!("could not read {}: {e}", path.display())))?;
        let (file, file_notes) = load_project_file_noting(&text).map_err(|e| AgentError::Failed(e.to_string()))?;
        notes = file_notes;
        for t in &file.tables {
            opened.push(session.add_project(t.to_project(file.scripts.clone())));
        }
        data::opened_project(session, &file, &opened);
    } else {
        opened = session.open_path(path)?;
    }
    editing::mark_saved(session, &opened);
    let tables: Vec<Value> =
        opened.iter().filter_map(|id| session.document(id)).map(|d| table_json(session, d)).collect();
    Ok(json!({ "tables": tables, "notes": notes, "project": is_project }))
}

fn samples() -> Value {
    let list: Vec<Value> = app_model::sample::catalog()
        .iter()
        .map(|s| json!({ "name": s.name, "topic": s.topic.label(), "description": s.description }))
        .collect();
    json!({ "samples": list })
}

fn open_sample(session: &mut Session, name: &str) -> AgentResult<Value> {
    let info = app_model::sample::catalog()
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| bad(format!("there is no sample {name:?}")))?;
    let sample = (info.build)();
    let project = app_model::Project {
        rows: stat_data::RowStateManager::new(sample.table.n_rows()),
        table: sample.table,
        reports: sample.reports,
        origin: None,
        external: None,
        scripts: Vec::new(),
    };
    let id = session.add_project(project);
    editing::mark_saved(session, std::slice::from_ref(&id));
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the sample did not open".into()))?;
    Ok(json!({ "tables": [table_json(session, doc)] }))
}

// ---------------------------------------------------------------- tables

fn level(level: MeasurementLevel) -> &'static str {
    match level {
        MeasurementLevel::Continuous => "continuous",
        MeasurementLevel::Nominal => "nominal",
        MeasurementLevel::Ordinal => "ordinal",
    }
}

/// The title of each report, computing the reports (a report that cannot be
/// computed is listed by its analysis).
fn report_list(doc: &OpenDocument) -> Vec<Value> {
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    doc.project
        .reports
        .iter()
        .enumerate()
        .map(|(i, saved)| {
            let analysis = app_model::analysis_key(saved, table);
            let title = app_model::report_cache::title(saved, table, rows);
            json!({ "index": i, "title": title, "analysis": analysis })
        })
        .collect()
}

fn table_json(session: &Session, doc: &OpenDocument) -> Value {
    let t = &doc.project.table;
    let id = table_id(doc.key);
    let columns: Vec<Value> = t
        .columns()
        .iter()
        .map(|c| json!({ "name": c.name, "level": level(c.level), "numeric": !matches!(c.data, ColumnData::Text(_)) }))
        .collect();
    let added = session.phone_added.get(&id).copied().unwrap_or(0);
    json!({
        "id": id,
        "name": t.name(),
        "rows": t.n_rows(),
        "columns": columns,
        "reports": report_list(doc),
        "added": added,
        "changed": editing::changed(session, &id),
        "data": t.revision(),
        "source": doc.project.external.as_ref().map(app_model::external::ExternalSource::describe),
        "source_password": doc.project.external.as_ref().is_some_and(|e| matches!(
            e,
            app_model::external::ExternalSource::Database { connection, .. } if connection.kind.is_server()
        )),
    })
}

/// Rows `start..start + count` (at most 500) as cell text, in column order.
fn rows(doc: &OpenDocument, start: usize, count: Option<u64>) -> Value {
    let t = &doc.project.table;
    let n = t.n_rows();
    let take = count.map_or(100, |c| usize::try_from(c).unwrap_or(500)).clamp(1, 500);
    let start = start.min(n);
    let end = (start + take).min(n);
    let cells: Vec<Vec<String>> =
        (start..end).map(|r| t.columns().iter().map(|c| c.cell_text(r)).collect()).collect();
    let excluded: Vec<bool> = (start..end).map(|r| doc.project.rows.is_excluded(r)).collect();
    json!({
        "columns": t.columns().iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "start": start,
        "rows": cells,
        "excluded": excluded,
        "total": n,
    })
}

// ---------------------------------------------------------------- reports

/// Report `i`, computed (or as it was last computed: [`app_model::report_cache`]).
fn report(doc: &OpenDocument, i: usize) -> AgentResult<Arc<ComputedReport>> {
    let saved: &SavedReport = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))?;
    app_model::report_cache::computed(saved, &doc.project.table, &doc.project.rows)
        .map_err(|e| AgentError::Failed(format!("the report could not be computed: {e}")))
}

/// Whether a cell reads as a number (right-aligned in a fixed-width font),
/// such as `12.4`, `-0.3`, `<.0001`, `1.2e-5` or `45%`.
fn numeric_cell(cell: &str) -> bool {
    let c = cell.trim().trim_start_matches(['<', '>', '≤', '≥']).trim_end_matches('%').trim();
    !c.is_empty() && c.replace('−', "-").parse::<f64>().is_ok()
}

/// A report as sections to draw: tables with their cells, notes, formulas,
/// Effect Paretos as ranked effects, and every plot as chart data
/// ([`chart::section_chart`]). `collapsed` (optional) maps a section's
/// index to the decision-tree nodes whose branches it hides. `explorer`
/// says whether the report shows a Response Explorer (fetched with the
/// `explorer` command).
fn report_view(doc: &OpenDocument, i: usize, args: &Value) -> AgentResult<Value> {
    let computed = report(doc, i)?;
    let collapsed = |k: usize| -> Vec<usize> {
        args.get("collapsed")
            .and_then(|c| c.get(k.to_string()))
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_u64).filter_map(|n| usize::try_from(n).ok()).collect())
            .unwrap_or_default()
    };
    let sections: Vec<Value> = computed
        .sections
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let closed = s.kind.starts_closed();
            match &s.content {
                SectionContent::Table(t) => {
                    let numeric: Vec<bool> = (0..t.columns.len())
                        .map(|j| {
                            let filled: Vec<&String> =
                                t.rows.iter().map(|r| &r[j]).filter(|c| !c.trim().is_empty()).collect();
                            !filled.is_empty() && filled.iter().all(|c| numeric_cell(c))
                        })
                        .collect();
                    json!({ "title": s.title, "kind": "table", "closed": closed,
                            "columns": t.columns, "rows": t.rows, "numeric": numeric })
                }
                SectionContent::Note(n) => json!({ "title": s.title, "kind": "note", "closed": closed, "text": n }),
                SectionContent::Formula(f) => {
                    json!({ "title": s.title, "kind": "formula", "closed": closed, "text": f })
                }
                SectionContent::EffectPareto(p) => {
                    let effects: Vec<Value> = p
                        .effects
                        .iter()
                        .map(|e| {
                            let logworth = if e.p_value.is_finite() && e.p_value > 0.0 {
                                -e.p_value.log10()
                            } else if e.p_value == 0.0 {
                                f64::INFINITY
                            } else {
                                f64::NAN
                            };
                            json!({ "name": e.name, "p": finite(e.p_value), "logworth": finite(logworth) })
                        })
                        .collect();
                    json!({ "title": s.title, "kind": "pareto", "closed": closed, "test": p.test, "effects": effects })
                }
                _ => match plot_settings::styled_chart(doc, i, &computed.sections, k, &collapsed(k)) {
                    Some(c) => json!({ "title": s.title, "kind": "chart", "closed": closed, "chart": c,
                                       "contours": s.has_contours() }),
                    None => json!({ "title": s.title, "kind": "plot", "closed": closed, "contours": s.has_contours() }),
                },
            }
        })
        .collect();
    let mut out = json!({
        "report": i,
        "title": computed.title,
        "analysis": app_model::analysis_key(&doc.project.reports[i], &doc.project.table),
        "sections": sections,
        "explorer": app_model::explorer_model::shows_explorer(&doc.project.reports[i]),
        "surface": app_model::explorer_model::shows_surface(&doc.project.reports[i]),
    });
    for (key, value) in three_d::report_members(&doc.project.reports[i]) {
        out[key] = value;
    }
    Ok(out)
}

/// A JSON number, or null for a value that is not finite.
fn finite(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

/// One plot section as a PNG sized for a phone: `width` points wide (the
/// card's width; 340 when not given, never under 280) and three quarters as
/// tall, so its text is close to the size of the phone's own small print.
/// The card already shows the section's title, so the picture has none.
fn plot(doc: &OpenDocument, i: usize, title: &str, width: Option<f64>) -> AgentResult<Value> {
    let computed = report(doc, i)?;
    let section = computed
        .sections
        .iter()
        .find(|s| s.title == title)
        .ok_or_else(|| bad(format!("{:?} has no section {title:?}", computed.title)))?;
    let width = width.filter(|w| w.is_finite()).unwrap_or(340.0).clamp(280.0, 600.0);
    let layout = app_model::report_figure::FigureLayout { width, height: (width * 0.75).round(), ..Default::default() };
    let untitled = app_model::ReportSection { title: String::new(), ..section.clone() };
    let plot_rows = computed.saved.plot_rows(&doc.project.table, &doc.project.rows);
    let bytes =
        app_model::report_figure::section_figure_with(&untitled, Some(&plot_rows), VectorFormat::Png, layout)
            .ok_or_else(|| bad(format!("{title:?} cannot be drawn as a picture")))?;
    Ok(json!({ "png": crate::base64(&bytes) }))
}

// ---------------------------------------------------------------- new analyses

/// The distinct values of a column, in order of first appearance (at most
/// 500), for a form's level fields.
fn levels(doc: &OpenDocument, name: &str) -> AgentResult<Value> {
    let table = &doc.project.table;
    let column =
        table.columns().iter().find(|c| c.name == name).ok_or_else(|| bad(format!("no column {name:?}")))?;
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for r in 0..table.n_rows() {
        let t = column.cell_text(r);
        if !t.is_empty() && seen.insert(t.clone()) {
            out.push(t);
            if out.len() == 500 {
                break;
            }
        }
    }
    Ok(json!({ "levels": out }))
}

/// Run an analysis from its form's values (see [`crate::forms`]).
fn run_form(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let analysis = text(args, "analysis")?;
    let form = crate::forms::find(analysis).ok_or_else(|| bad(format!("no form for {analysis:?}")))?;
    let analysis = form.analysis;
    let doc = session.document(&id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let settings = crate::forms::settings_from_values(form, &doc.project.table, args.get("values").unwrap_or(&Value::Null))
        .map_err(|e| bad(e.0))?;
    // The form's "Show in report" choices, when it set any.
    let settings = extras::with_switches(settings, &doc.project.table, analysis, args.get("options"))?;
    let before = doc.project.reports.len();
    session.call("run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }))?;
    let now = session.document(&id).map_or(0, |d| d.project.reports.len());
    if now > before {
        *session.phone_added.entry(id.clone()).or_insert(0) += 1;
    }
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let computed = report(doc, 0)?;
    Ok(json!({ "report": 0, "title": computed.title }))
}

mod bootstrap;
mod chart;
pub(crate) mod dashboards;
pub(crate) mod data;
pub(crate) mod design;
pub(crate) mod editing;
mod explorer;
pub(crate) mod extras;
pub(crate) mod figure;
pub(crate) mod files;
mod formulas;
mod model_views;
mod grid;
pub(crate) mod graph;
mod options;
mod plot_settings;
pub(crate) mod project;
mod recording;
pub(crate) mod report_ids;
mod report_menu;
mod report_settings;
mod rows;
mod scripts;
mod surface;
mod three_d;

#[cfg(test)]
mod canvas_3d_tests;
#[cfg(test)]
mod file_menu_tests;
#[cfg(test)]
mod keep_work_tests;
#[cfg(test)]
mod tests;

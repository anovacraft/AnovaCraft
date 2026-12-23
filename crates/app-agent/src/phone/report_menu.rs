//! A report's menu on the iPhone beyond its switches: remove the report,
//! open the models a report lists as their own reports, add proposed runs,
//! save forecasts, control limits, a stacked imputation table or a report
//! table as a data table, duplicate the report on another table, the script
//! call that makes it, refresh a table from its source, and the sample
//! projects. Each change goes on the phone's undo list as one step, as on
//! the desktop.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `close_report` | `table`, `report` | `closed` |
//! | `report_actions` | `table`, `report` | `actions`: `id`, `label`, `group` (empty, or a submenu's name) |
//! | `report_action` | `table`, `report`, `action` (an `id`) | `report` (a report opened, as its index) and `opened` (how many), `table` (a table made, as `table`), `message` |
//! | `section_table` | `table`, `report`, `section` (index) | `table` (the new table, as `table`) |
//! | `report_script` | `table`, `report` | `script` (Rhai) |
//! | `duplicate_needs` | `table`, `report`, `target` | `needs` (`name`, `chosen`), `columns` (the target's) |
//! | `duplicate_report` | `table`, `report`, `target`, `pairs` (`[need, target column]`; optional when names match) | `report` (its index on the target) |
//! | `refresh_source` | `table`, `password` (for a server database) | `table`, `message` |
//! | `sample_projects` | | `projects`: `name`, `description` |
//! | `sample_project` | `name` | `path` (a project file to open) |

use std::sync::{Arc, Mutex, PoisonError};

use app_model::report_cache::Kept;
use app_model::report_transfer::{ColumnMapping, duplicate_report, report_needs};
use app_model::{
    BestSubsetsAnalysis, ComparisonReport, ImputationReport, ModelSearch, ReportOptions, SavedReport,
    SequentialAnalysis, StepwiseAnalysis,
};
use serde_json::{Value, json};
use stat_data::{DataTable, RowStateManager};

use super::{bad, editing, index, table_json, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 10] = [
    "close_report",
    "report_actions",
    "report_action",
    "section_table",
    "report_script",
    "duplicate_needs",
    "duplicate_report",
    "refresh_source",
    "sample_projects",
    "sample_project",
];

/// Most entries listed for one submenu (best subsets can list many models).
const MENU_LIMIT: usize = 25;

pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "close_report" => {
            let id = text(args, "table")?.to_owned();
            let i = index(args, "report");
            editing::call_tool(session, "close_report", &json!({ "table": id, "report": i }), "Remove report")?;
            Ok(json!({ "closed": i }))
        }
        "report_actions" => {
            // The menu is asked for each time the report is shown, and some
            // of its entries take a whole model search to name.
            static KEPT: Mutex<Kept<Vec<Value>>> = Mutex::new(Kept::new());
            let kept = || KEPT.lock().unwrap_or_else(PoisonError::into_inner);
            let whole = whole_report(session, args)?;
            let project = &super::document(session, args)?.project;
            if let Some(list) = kept().get(&whole, &project.table, &project.rows) {
                return Ok(json!({ "actions": *list }));
            }
            let (saved, rows) = report_of(session, args)?;
            let list = Arc::new(actions(&saved, &project.table, &rows));
            kept().put(&whole, &project.table, &project.rows, Arc::clone(&list));
            Ok(json!({ "actions": *list }))
        }
        "report_action" => report_action(session, args),
        "section_table" => section_table(session, args),
        "report_script" => {
            let (saved, table) = (whole_report(session, args)?, &super::document(session, args)?.project.table);
            let call = app_model::action::analysis_call("t", &saved, table);
            Ok(json!({ "script": format!("let t = current_table();\n{call}\n") }))
        }
        "duplicate_needs" => {
            let (saved, table) = (whole_report(session, args)?, &super::document(session, args)?.project.table);
            let target = target(session, args)?;
            let mapping = ColumnMapping::new(report_needs(&saved, table), target);
            let needs: Vec<Value> = mapping
                .needs
                .iter()
                .zip(&mapping.chosen)
                .map(|(n, c)| json!({ "name": n.name, "chosen": c }))
                .collect();
            let columns: Vec<&str> = target.columns().iter().map(|c| c.name.as_str()).collect();
            Ok(json!({ "needs": needs, "columns": columns }))
        }
        "duplicate_report" => duplicate(session, args),
        "refresh_source" => refresh(session, args),
        "sample_projects" => {
            let list: Vec<Value> = app_model::sample::project_samples()
                .iter()
                .map(|p| json!({ "name": p.name, "description": p.description }))
                .collect();
            Ok(json!({ "projects": list }))
        }
        "sample_project" => sample_project(text(args, "name")?),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

/// The report's request (its scope's own report) and the rows it uses.
fn report_of(session: &Session, args: &Value) -> AgentResult<(SavedReport, RowStateManager)> {
    let doc = super::document(session, args)?;
    let i = index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))?;
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    Ok(match saved {
        SavedReport::Scoped { scope, report } => {
            ((**report).clone(), scope.apply(table, rows).unwrap_or_else(|| rows.clone()))
        }
        other => (other.clone(), rows.clone()),
    })
}

/// The report as it is kept, with its row filter and column picker.
fn whole_report(session: &Session, args: &Value) -> AgentResult<SavedReport> {
    let doc = super::document(session, args)?;
    doc.project.reports.get(index(args, "report")).cloned().ok_or_else(|| bad("this report was removed"))
}

fn target<'a>(session: &'a Session, args: &Value) -> AgentResult<&'a DataTable> {
    let id = text(args, "target")?;
    session
        .document(id)
        .map(|d| &d.project.table)
        .ok_or_else(|| bad(format!("no open table is {id:?}")))
}

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// What the report's menu can do beyond its switches and saved columns.
fn actions(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Vec<Value> {
    let item = |id: String, label: String, group: &str| json!({ "id": id, "label": label, "group": group });
    let mut out = Vec::new();
    match saved {
        SavedReport::ModelSearch { request } => {
            if let Ok(a) = ModelSearch::run(table, rows, request) {
                for kind in a.ranked() {
                    let best = if a.best() == Some(kind) { " (best)" } else { "" };
                    out.push(item(
                        format!("model:{}", kind.label()),
                        format!("{}{best}", kind.label()),
                        "Open a model's full report",
                    ));
                }
            }
        }
        SavedReport::BestSubsets { request } => {
            if let Ok(a) = BestSubsetsAnalysis::run(table, rows, request) {
                if let Some(best) = a.best_index() {
                    out.push(item(
                        format!("subset:{best}"),
                        format!("Open the best model by {} as a linear model report", request.criterion.label()),
                        "",
                    ));
                }
                for i in 0..a.models().len().min(MENU_LIMIT) {
                    out.push(item(
                        format!("subset:{i}"),
                        format!("{}: {}", a.models()[i].size(), a.model_label(i)),
                        "Open a model as a linear model report",
                    ));
                }
            }
        }
        SavedReport::Stepwise { request, .. } => {
            if StepwiseAnalysis::run(table, rows, request).is_ok_and(|a| a.selected().is_some()) {
                out.push(item("stepwise".into(), "Open selected model as a linear model report".into(), ""));
            }
        }
        SavedReport::MultipleResponses { request } => {
            if app_model::multiple_responses::MultipleResponsesAnalysis::run(table, rows, request)
                .is_ok_and(|a| a.models().iter().any(|m| m.linear().is_some()))
            {
                out.push(item("responses".into(), "Open each response's linear model report".into(), ""));
            }
        }
        SavedReport::Imputation { request } => {
            if ImputationReport::run(table, rows, request).is_ok_and(|a| a.stacked_operation(table).is_some()) {
                out.push(item("stacked".into(), "Make stacked table".into(), ""));
            }
        }
        SavedReport::ExponentialSmoothing { .. } | SavedReport::Arima { .. } => {
            out.push(item("forecasts".into(), "Save forecasts as data table".into(), ""));
        }
        SavedReport::ControlChart { .. } => {
            out.push(item("limits".into(), "Save limits as data table".into(), ""));
        }
        _ => {}
    }
    match ComparisonReport::run(saved, table, rows) {
        Some(Ok(ComparisonReport::Sequential(a))) if !a.proposals().is_empty() => {
            out.push(item("proposed_runs".into(), "Add proposed runs to the table".into(), ""));
        }
        Some(Ok(ComparisonReport::Screening(a))) => {
            for (column, name, q) in a.ranked_responses().into_iter().take(MENU_LIMIT) {
                let label = if q.is_nan() {
                    name
                } else {
                    format!("{name} (q = {})", app_model::format::format_p_value(q))
                };
                out.push(item(format!("response:{column}"), label, "Open a response's full report"));
            }
        }
        _ => {}
    }
    out
}

/// A linear model report of `spec` with the default display options.
fn linear(spec: app_model::LinearModelSpec) -> SavedReport {
    SavedReport::Linear { spec, options: ReportOptions::default() }
}

/// The reports action `id` opens, or the change it makes.
enum Step {
    Reports(Vec<SavedReport>),
    Table(Box<(DataTable, Option<app_model::table_ops::TableOrigin>, RowStateManager)>),
    Edit(app_model::editing::Edit, usize),
}

fn step(id: &str, saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> AgentResult<Step> {
    let (kind, arg) = id.split_once(':').unwrap_or((id, ""));
    let unknown = || bad(format!("this report has no action {id:?}"));
    let number = || arg.parse::<usize>().map_err(|_| unknown());
    Ok(match (kind, saved) {
        ("model", SavedReport::ModelSearch { request }) => {
            let a = ModelSearch::run(table, rows, request).map_err(failed)?;
            let kind = a.ranked().into_iter().find(|k| k.label() == arg).ok_or_else(unknown)?;
            Step::Reports(vec![a.model_report(kind)])
        }
        ("subset", SavedReport::BestSubsets { request }) => {
            let a = BestSubsetsAnalysis::run(table, rows, request).map_err(failed)?;
            Step::Reports(vec![linear(a.model_spec(number()?).ok_or_else(unknown)?)])
        }
        ("stepwise", SavedReport::Stepwise { request, .. }) => {
            let a = StepwiseAnalysis::run(table, rows, request).map_err(failed)?;
            Step::Reports(vec![linear(a.selected().ok_or_else(unknown)?.spec().clone())])
        }
        ("responses", SavedReport::MultipleResponses { request }) => {
            let a = app_model::multiple_responses::MultipleResponsesAnalysis::run(table, rows, request)
                .map_err(failed)?;
            Step::Reports(a.models().iter().filter_map(|m| m.linear()).map(|m| linear(m.spec().clone())).collect())
        }
        ("stacked", SavedReport::Imputation { request }) => {
            let a = ImputationReport::run(table, rows, request).map_err(failed)?;
            let op = a.stacked_operation(table).ok_or_else(unknown)?;
            let source = app_model::table_ops::Source { table, rows };
            let name = op.default_name(&[]);
            let made = op.run(source, &[], &name).map_err(failed)?;
            Step::Table(Box::new((made.table, Some(made.origin), made.rows)))
        }
        ("forecasts", _) => {
            let t = app_model::forecasting::saved_forecast_table(saved, table, rows)
                .ok_or_else(unknown)?
                .map_err(failed)?;
            let n = t.n_rows();
            Step::Table(Box::new((t, None, RowStateManager::new(n))))
        }
        ("limits", _) => {
            let t = app_model::control_chart::saved_limits_table(saved, table, rows)
                .ok_or_else(unknown)?
                .map_err(failed)?;
            let n = t.n_rows();
            Step::Table(Box::new((t, None, RowStateManager::new(n))))
        }
        ("proposed_runs", _) => match ComparisonReport::run(saved, table, rows) {
            Some(Ok(ComparisonReport::Sequential(a))) => {
                let a: &SequentialAnalysis = &a;
                Step::Edit(a.new_runs_edit(table).map_err(failed)?, a.proposals().len())
            }
            _ => return Err(unknown()),
        },
        ("response", _) => match ComparisonReport::run(saved, table, rows) {
            Some(Ok(ComparisonReport::Screening(a))) => Step::Reports(vec![a.response_report(number()?)]),
            _ => return Err(unknown()),
        },
        _ => return Err(unknown()),
    })
}

/// Run `saved` on open table `id` as a new report (report 0), as one undo
/// step called `label`.
fn add_report(session: &mut Session, id: &str, saved: &SavedReport, label: &str) -> AgentResult<()> {
    let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let settings = crate::read::to_value(&app_model::project::report_to_json(saved, &doc.project.table));
    let analysis = settings.get("analysis").and_then(Value::as_str).unwrap_or_default().to_owned();
    editing::call_tool(session, "run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }), label)?;
    Ok(())
}

/// Add `table` as a new open table, on the undo list as `label`; returns its id.
fn add_table(
    session: &mut Session,
    table: DataTable,
    origin: Option<app_model::table_ops::TableOrigin>,
    rows: RowStateManager,
    label: &str,
) -> String {
    let before = session.documents().to_vec();
    let id = session.add_project(app_model::Project {
        rows,
        table,
        reports: Vec::new(),
        origin,
        external: None,
        scripts: Vec::new(),
    });
    editing::record_change(session, &before, label);
    id
}

fn report_action(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let action = text(args, "action")?.to_owned();
    let (saved, rows) = report_of(session, args)?;
    // What a filtered report leads to is of the same rows.
    let scope = match whole_report(session, args)? {
        SavedReport::Scoped { scope, .. } => Some(scope),
        _ => None,
    };
    match step(&action, &saved, &super::document(session, args)?.project.table, &rows)? {
        Step::Reports(mut reports) => {
            if let Some(scope) = scope {
                reports = reports.into_iter().map(|r| r.with_scope(scope.clone())).collect();
            }
            if reports.is_empty() {
                return Err(bad("there is no model to open"));
            }
            // Reports go in at the top: add in reverse so the first ends up first.
            for r in reports.iter().rev() {
                add_report(session, &id, r, "Open report")?;
            }
            let message =
                if reports.len() == 1 { "Opened the report.".to_owned() } else { format!("Opened {} reports.", reports.len()) };
            Ok(json!({ "report": 0, "opened": reports.len(), "message": message }))
        }
        Step::Table(made) => {
            let (t, origin, rows) = *made;
            let new = add_table(session, t, origin, rows, "Save as data table");
            if origin_is_derived(session, &new) {
                super::data::remember_lineage(session, &new, Some(std::slice::from_ref(&id)));
            }
            let d = session.document(&new).ok_or_else(|| AgentError::Failed("the new table closed".into()))?;
            let message = format!("New table “{}”.", d.project.table.name());
            Ok(json!({ "table": table_json(session, d), "message": message }))
        }
        Step::Edit(edit, n) => {
            editing::apply_edit(session, &id, edit)?;
            let message = if n == 1 {
                "Added 1 proposed run at the end of the table. Measure the responses and type them in.".to_owned()
            } else {
                format!("Added {n} proposed runs at the end of the table. Measure the responses and type them in.")
            };
            Ok(json!({ "message": message }))
        }
    }
}

fn origin_is_derived(session: &Session, id: &str) -> bool {
    session.document(id).is_some_and(|d| d.project.origin.is_some())
}

fn section_table(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let computed = super::report(doc, index(args, "report"))?;
    let k = index(args, "section");
    let section = computed.sections.get(k).ok_or_else(|| bad(format!("the report has no section {k}")))?;
    let app_model::SectionContent::Table(t) = &section.content else {
        return Err(bad(format!("{:?} is not a table", section.title)));
    };
    let made = t.to_data_table(&section.title).map_err(failed)?;
    let n = made.n_rows();
    let new = add_table(session, made, None, RowStateManager::new(n), "Save as data table");
    let d = session.document(&new).ok_or_else(|| AgentError::Failed("the new table closed".into()))?;
    Ok(json!({ "table": table_json(session, d) }))
}

fn duplicate(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (saved, table) = (whole_report(session, args)?, &super::document(session, args)?.project.table);
    let target_id = text(args, "target")?.to_owned();
    let target = target(session, args)?;
    let pairs: Vec<(String, String)> = match args.get("pairs").and_then(Value::as_array) {
        Some(list) => list
            .iter()
            .filter_map(|p| {
                let p = p.as_array()?;
                Some((p.first()?.as_str()?.to_owned(), p.get(1)?.as_str()?.to_owned()))
            })
            .collect(),
        None => ColumnMapping::new(report_needs(&saved, table), target).pairs(target).map_err(failed)?,
    };
    let copy = duplicate_report(&saved, table, target, &pairs).map_err(failed)?;
    add_report(session, &target_id, &copy, "Duplicate report")?;
    Ok(json!({ "report": 0, "table": target_id }))
}

/// What Refresh reads: the source the table was imported from.
pub(super) fn source_of(session: &Session, args: &Value) -> AgentResult<super::files::External> {
    use app_model::external::ExternalSource;
    let project = &super::document(session, args)?.project;
    let name = project.table.name().to_owned();
    Ok(match project.external.clone() {
        None => return Err(bad("this table was not imported from a database or the web")),
        Some(ExternalSource::Web(request)) => super::files::External::Web { request, name },
        Some(ExternalSource::Database { connection, query }) => {
            let password = args.get("password").and_then(Value::as_str).unwrap_or("").to_owned();
            super::files::External::Query { connection, password, query, name }
        }
    })
}

fn refresh(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let name = super::document(session, args)?.project.table.name().to_owned();
    let (fresh, _) = source_of(session, args)?.table()?;
    let current = &super::document(session, args)?.project.table;
    let edit = app_model::external::refresh_edit(current, &fresh, &[]).map_err(failed)?;
    editing::apply_edit(session, &id, edit)?;
    let d = super::document(session, args)?;
    let rows = d.project.table.n_rows();
    let message = format!("Refreshed “{name}”: {rows} {}.", if rows == 1 { "row" } else { "rows" });
    Ok(json!({ "table": table_json(session, d), "message": message }))
}

fn sample_project(name: &str) -> AgentResult<Value> {
    let info = app_model::sample::project_samples()
        .into_iter()
        .find(|p| p.name == name)
        .ok_or_else(|| bad(format!("there is no sample project {name:?}")))?;
    let file = (info.build)();
    let short = name.split(" — ").next().unwrap_or(name).replace(['/', ':'], "-");
    let dir = std::env::temp_dir().join("anovacraft-samples");
    std::fs::create_dir_all(&dir).map_err(failed)?;
    let path = dir.join(format!("{short}.acraft"));
    app_model::safe_write::write_file(&path, app_model::project::save_project_file(&file)).map_err(failed)?;
    Ok(json!({ "path": path.to_string_lossy() }))
}

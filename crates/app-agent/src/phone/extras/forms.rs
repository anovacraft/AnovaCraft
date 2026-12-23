//! Form extras: the Rhai lines a form's settings make (the desktop dialogs'
//! Copy script), and the report's on/off "Show in report" choices before it
//! runs, applied by `run_form` ([`with_switches`]).

use app_model::SavedReport;
use serde_json::{Value, json};
use stat_data::DataTable;

use super::super::{bad, document, text};
use crate::{AgentError, AgentResult, Session};

/// The request a form's `values` describe on `table`.
fn request(table: &DataTable, analysis: &str, values: &Value) -> AgentResult<(SavedReport, &'static str)> {
    let form = crate::forms::find(analysis).ok_or_else(|| bad(format!("no form for {analysis:?}")))?;
    let settings = crate::forms::settings_from_values(form, table, values).map_err(|e| bad(e.0))?;
    let report = saved(table, form.analysis, &settings)?;
    Ok((report, form.analysis))
}

fn saved(table: &DataTable, analysis: &str, settings: &Value) -> AgentResult<SavedReport> {
    let mut full = settings.clone();
    if let Value::Object(m) = &mut full {
        m.insert("analysis".into(), json!(analysis));
    }
    let engine = super::super::files::engine_json(&full)?;
    app_model::report_from_json(&engine, table).map_err(|e| AgentError::Failed(e.to_string()))
}

/// `form_script`: the lines that run the form's analysis on the current
/// table from a script.
pub(super) fn script(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let table = &doc.project.table;
    let (report, _) = request(table, text(args, "analysis")?, args.get("values").unwrap_or(&Value::Null))?;
    let call = app_model::action::analysis_call("t", &report, table);
    Ok(json!({ "script": format!("let t = current_table();\n{call}\n") }))
}

/// `form_switches`: the on/off choices of what the report shows, as they
/// would start for the form's settings (`key`, `label`, `on`).
pub(super) fn switches(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let table = &doc.project.table;
    let (report, analysis) = request(table, text(args, "analysis")?, args.get("values").unwrap_or(&Value::Null))?;
    let settings = crate::read::to_value(&app_model::project::report_to_json(&report, table));
    let own = settings.get("report").filter(|r| r.is_object()).unwrap_or(&settings);
    let mut found = Vec::new();
    super::super::options::switches(&settings, "", false, &mut found);
    let list: Vec<Value> = found
        .into_iter()
        .map(|(key, on)| {
            let last = key.rsplit('.').next().unwrap_or(&key).to_owned();
            json!({ "key": key, "label": super::super::options::label(analysis, &last, own, doc), "on": on })
        })
        .collect();
    Ok(json!({ "switches": list }))
}

/// `settings` (of analysis `analysis`) with the on/off choices `options`
/// (dotted key → on) set, in the full form the project file keeps; the
/// settings unchanged when `options` sets nothing.
///
/// # Errors
/// The settings do not describe a report, or a key is not one of its
/// switches.
pub(crate) fn with_switches(
    settings: Value,
    table: &DataTable,
    analysis: &str,
    options: Option<&Value>,
) -> AgentResult<Value> {
    let Some(Value::Object(chosen)) = options else { return Ok(settings) };
    if chosen.is_empty() {
        return Ok(settings);
    }
    let report = saved(table, analysis, &settings)?;
    let mut full = crate::read::to_value(&app_model::project::report_to_json(&report, table));
    for (key, on) in chosen {
        let on = on.as_bool().ok_or_else(|| bad(format!("{key} is on or off")))?;
        let parts: Vec<&str> = key.split('.').collect();
        let mut at = &mut full;
        for part in &parts[..parts.len() - 1] {
            at = at.get_mut(*part).ok_or_else(|| bad(format!("the report has no setting {key:?}")))?;
        }
        match at.get_mut(parts[parts.len() - 1]) {
            Some(v @ Value::Bool(_)) => *v = json!(on),
            _ => return Err(bad(format!("the report has no switch {key:?}"))),
        }
    }
    if let Value::Object(m) = &mut full {
        m.remove("analysis");
    }
    Ok(full)
}

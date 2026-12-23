//! Starting values for a form from the columns and rows selected in the
//! phone's data grid, as the desktop's dialogs pre-fill their main column
//! roles from the grid's selected columns.
//!
//! The selected columns, in the order they were selected, go to the form's
//! column roles that always show, in the form's order: a single-column role
//! takes the first remaining column its measurement levels allow, a
//! several-column role every remaining column they allow, and a list whose
//! entries start with a column (the keys of Sort) one entry per remaining
//! column. So a model's response takes the first selected column and its
//! effects the rest. When rows are selected, a choice of which rows to use
//! starts at the selected rows.

use serde_json::{Map, Value, json};
use stat_data::{DataTable, MeasurementLevel};

use crate::forms::{Field, Form, Kind, Levels};
use crate::{AgentResult, Session};

use super::{bad, doc, find_form};

/// `prefill_form`: `table`, `form` (an analysis kind or a Data operation),
/// `columns` (names, in the order selected), `rows` (how many are selected).
/// Answers `values`: field key → starting value, for the fields it fills.
pub(super) fn prefill_form(session: &Session, args: &Value) -> AgentResult<Value> {
    let d = doc(session, args)?;
    let key = args.get("form").and_then(Value::as_str).ok_or_else(|| bad("form is missing"))?;
    let form: &Form = match crate::forms::find(key) {
        Some(f) => f,
        None => find_form(key)?,
    };
    let names: Vec<String> = args
        .get("columns")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let rows = args.get("rows").and_then(Value::as_u64).unwrap_or(0);
    Ok(json!({ "values": prefill(form.fields, &d.project.table, &names, rows > 0) }))
}

/// The starting values for `fields`.
pub(super) fn prefill(fields: &[Field], table: &DataTable, selected: &[String], rows: bool) -> Map<String, Value> {
    let level = |name: &str| table.find(name).and_then(|i| table.column(i)).map(|c| c.level);
    let mut left: Vec<&str> = selected.iter().map(String::as_str).filter(|n| level(n).is_some()).collect();
    let mut out = Map::new();
    for f in fields.iter().filter(|f| f.when.is_none()) {
        match f.kind {
            Kind::Choice(choices) if rows && f.key == "rows" && choices.iter().any(|c| c.0 == "\"selected\"") => {
                out.insert(f.key.into(), json!("selected"));
            }
            Kind::Column(levels) => {
                if let Some(i) = left.iter().position(|n| allows(levels, level(n))) {
                    out.insert(f.key.into(), json!(left.remove(i)));
                }
            }
            Kind::Columns(levels, _) => {
                let (take, keep): (Vec<&str>, Vec<&str>) = left.iter().partition(|n| allows(levels, level(n)));
                if !take.is_empty() {
                    out.insert(f.key.into(), json!(take));
                    left = keep;
                }
            }
            Kind::Rows { fields: sub, .. } => {
                let Some((first, rest)) = sub.split_first() else { continue };
                let Kind::Column(levels) = first.kind else { continue };
                let (take, keep): (Vec<&str>, Vec<&str>) = left.iter().partition(|n| allows(levels, level(n)));
                if take.is_empty() {
                    continue;
                }
                let entries: Vec<Value> = take
                    .iter()
                    .map(|name| {
                        let mut entry = Map::new();
                        entry.insert(first.key.into(), json!(name));
                        for s in rest {
                            if let Kind::Toggle(on) | Kind::Switch(on) = s.kind {
                                entry.insert(s.key.into(), json!(on));
                            }
                        }
                        Value::Object(entry)
                    })
                    .collect();
                out.insert(f.key.into(), json!(entries));
                left = keep;
            }
            _ => {}
        }
    }
    out
}

fn allows(levels: Levels, level: Option<MeasurementLevel>) -> bool {
    let Some(level) = level else { return false };
    let name = match level {
        MeasurementLevel::Continuous => "continuous",
        MeasurementLevel::Nominal => "nominal",
        MeasurementLevel::Ordinal => "ordinal",
    };
    levels.is_empty() || levels.contains(&name)
}

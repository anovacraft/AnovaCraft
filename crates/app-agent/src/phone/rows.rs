//! Row states for the iPhone app's linked selection: which rows are
//! selected, excluded and hidden, and the changes its gestures and menus
//! make. Selection is shared by every view of a table (plots ring the
//! selected rows, the data grid highlights them); excluding or including
//! rows changes what the analyses use, so reports compute again.

use serde_json::{Value, json};
use stat_data::{RowStateManager, SelectionMode};

use crate::{AgentError, AgentResult, Session};

/// The row states of a table: its row count and the selected, excluded
/// and hidden rows (each in row order).
pub(crate) fn states_json(rows: &RowStateManager) -> Value {
    let n = rows.len();
    let excluded: Vec<usize> = (0..n).filter(|&r| rows.is_excluded(r)).collect();
    let hidden: Vec<usize> = (0..n).filter(|&r| rows.is_hidden(r)).collect();
    json!({ "total": n, "selected": rows.selected_rows(), "excluded": excluded, "hidden": hidden })
}

fn mode(args: &Value) -> AgentResult<SelectionMode> {
    Ok(match args.get("mode").and_then(Value::as_str).unwrap_or("replace") {
        "replace" => SelectionMode::Replace,
        "extend" => SelectionMode::Extend,
        "toggle" => SelectionMode::Toggle,
        "subtract" => SelectionMode::Subtract,
        other => return Err(AgentError::InvalidArguments(format!("unknown selection mode {other:?}"))),
    })
}

/// `set_rows`: `action` is `select` (the `rows`, by `mode`: replace,
/// extend, toggle or subtract), `clear`, `invert`, `exclude` (the selected
/// rows), `include_all`, `hide` (the selected rows) or `unhide_all`.
/// Answers the new states and whether the analyses' rows changed
/// (`reports_changed`).
pub(crate) fn set_rows(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = super::text(args, "table")?;
    let doc = session
        .document_mut(id)
        .ok_or_else(|| AgentError::InvalidArguments(format!("no open table is {id:?}")))?;
    let rows = &mut doc.project.rows;
    let n = rows.len();
    let action = super::text(args, "action")?;
    let mut reports_changed = false;
    match action {
        "select" => {
            let list: Vec<usize> = args
                .get("rows")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_u64).filter_map(|r| usize::try_from(r).ok()).filter(|&r| r < n).collect())
                .unwrap_or_default();
            rows.select(list, mode(args)?);
        }
        "clear" => {
            rows.clear_selection();
        }
        "invert" => rows.invert_selection(),
        "exclude" => reports_changed = rows.exclude_selected(),
        "include_all" => reports_changed = rows.include_all(),
        "hide" => {
            rows.hide_selected();
        }
        "unhide_all" => {
            rows.unhide_all();
        }
        other => return Err(AgentError::InvalidArguments(format!("unknown row action {other:?}"))),
    }
    let mut out = states_json(rows);
    out["reports_changed"] = json!(reports_changed);
    Ok(out)
}

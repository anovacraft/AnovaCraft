//! The iPhone data grid's tools beyond typing in a cell: the clipboard
//! (copy, cut, paste), clearing and filling cells, find and replace,
//! deleting several columns at once, how a date column is shown, and the
//! small charts above the column names.
//!
//! Changes go through [`editing::apply_edit`], so each is one step on the
//! phone's Undo list, made by the same [`Edit`]s the desktop grid makes.
//!
//! Commands (see [`super`] for the calling convention). `rows` and
//! `columns` are lists of indices; a block of cells is every row of `rows`
//! in every column of `columns`.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `copy_cells` | `table`, `rows`, `columns`, `names` (a first line of column names) | `text` (tab-separated) |
//! | `cut_cells` | `table`, `rows`, `columns` | `text`, `state` |
//! | `paste_cells` | `table`, `row`, `column`, `text` | `message`, `size` (`[rows, columns]` pasted), `state` |
//! | `clear_cells` | `table`, `rows`, `columns` | `state` |
//! | `fill_down` | `table`, `rows`, `columns` (the top row is copied into the others) | `state` |
//! | `find_cell` | `table`, `text`, `match_case`, `from` (`[row, column]` or absent), `columns` (empty: all) | `cell` (`[row, column]` or null), `rows` (every row with a match) |
//! | `replace_cells` | `table`, `text`, `match_case`, `with`, `cell` (`[row, column]`; absent: every match), `columns` | `changed`, `skipped`, `state` |
//! | `delete_columns` | `table`, `columns` | `state` |
//! | `date_display` | `table`, `column`, `digits`, `offset` (minutes from UTC) | `state` |
//! | `swap_day_month` | `table`, `column` | `lost`, `state` |
//! | `heading_charts` | `table` | `charts`: per column `kind` (`histogram`, `levels`, `line`, `empty`), `bars` (heights), `labels` (levels), `points` (line values), `missing` |
//! | `heading_rows` | `table`, `column`, `bar` | `rows` (the bar's rows) |

use app_model::clipboard;
use app_model::editing::Edit;
use app_model::heading_chart::{self, HeadingChart};
use app_model::search::{self, Query};
use serde_json::{Value, json};
use stat_data::{ColumnKind, DataTable, TemporalDisplay};

use super::editing;
use crate::{AgentError, AgentResult, Session};

/// The commands this module answers.
pub(crate) const COMMANDS: &[&str] = &[
    "copy_cells",
    "cut_cells",
    "paste_cells",
    "clear_cells",
    "fill_down",
    "find_cell",
    "replace_cells",
    "delete_columns",
    "date_display",
    "swap_day_month",
    "heading_charts",
    "heading_rows",
];

fn bad(message: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(message.into())
}

fn failed(message: impl Into<String>) -> AgentError {
    AgentError::Failed(message.into())
}

/// Run grid command `command`.
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "copy_cells" => copy_cells(session, args),
        "cut_cells" => cut_cells(session, args),
        "paste_cells" => paste_cells(session, args),
        "clear_cells" => change(session, args, Edit::clear_cells),
        "fill_down" => change(session, args, Edit::fill_down),
        "find_cell" => find_cell(session, args),
        "replace_cells" => replace_cells(session, args),
        "delete_columns" => delete_columns(session, args),
        "date_display" => date_display(session, args),
        "swap_day_month" => swap_day_month(session, args),
        "heading_charts" => heading_charts(session, args),
        "heading_rows" => heading_rows(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn id(args: &Value) -> AgentResult<&str> {
    super::text(args, "table")
}

fn table<'a>(session: &'a Session, id: &str) -> AgentResult<&'a DataTable> {
    session.document(id).map(|d| &d.project.table).ok_or_else(|| bad(format!("no open table is {id:?}")))
}

/// Indices in list `key` below `limit`, in the order given, without repeats.
fn indices(args: &Value, key: &str, limit: usize) -> Vec<usize> {
    let mut taken = vec![false; limit];
    let mut seen = Vec::new();
    for i in args.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64) {
        let Ok(i) = usize::try_from(i) else { continue };
        if i < limit && !std::mem::replace(&mut taken[i], true) {
            seen.push(i);
        }
    }
    seen
}

/// A `[row, column]` pair inside `table`.
fn cell(args: &Value, key: &str, table: &DataTable) -> Option<(usize, usize)> {
    let pair = args.get(key)?.as_array()?;
    let r = usize::try_from(pair.first()?.as_u64()?).ok()?;
    let c = usize::try_from(pair.get(1)?.as_u64()?).ok()?;
    (r < table.n_rows() && c < table.n_cols()).then_some((r, c))
}

fn block(args: &Value, table: &DataTable) -> AgentResult<(Vec<usize>, Vec<usize>)> {
    let rows = sorted(indices(args, "rows", table.n_rows()));
    let cols = indices(args, "columns", table.n_cols());
    if rows.is_empty() || cols.is_empty() {
        return Err(bad("name the rows and columns"));
    }
    Ok((rows, cols))
}

fn done(session: &Session, id: &str, mut extra: Value) -> Value {
    extra["state"] = editing::state(session, id);
    extra
}

fn sorted(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v
}

fn copy_cells(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let t = table(session, id(args)?)?;
    let (rows, cols) = block(args, t)?;
    let names = args.get("names").and_then(Value::as_bool).unwrap_or(false);
    Ok(json!({ "text": clipboard::copy_text(t, &rows, &sorted(cols), names) }))
}

fn cut_cells(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let (rows, cols) = block(args, t)?;
    let cols = sorted(cols);
    let text = clipboard::copy_text(t, &rows, &cols, false);
    if let Some(edit) = Edit::clear_cells(t, &rows, &cols) {
        editing::apply_edit(session, id, edit)?;
    }
    Ok(done(session, id, json!({ "text": text })))
}

fn paste_cells(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let row = args.get("row").and_then(Value::as_u64).map_or(0, |r| r as usize);
    let column = args.get("column").and_then(Value::as_u64).map_or(0, |c| c as usize);
    let text = super::text(args, "text")?;
    let (edit, summary) = clipboard::paste_text(t, row, column, text).map_err(|e| failed(clipboard::error_text(&e)))?;
    editing::apply_edit(session, id, edit)?;
    Ok(done(session, id, json!({ "message": summary.describe(), "size": [summary.cells.0, summary.cells.1] })))
}

/// Apply the edit `make` builds for the named block; nothing happens when
/// it would change nothing.
fn change(
    session: &mut Session,
    args: &Value,
    make: impl Fn(&DataTable, &[usize], &[usize]) -> Option<Edit>,
) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let (rows, cols) = block(args, t)?;
    if let Some(edit) = make(t, &rows, &cols) {
        editing::apply_edit(session, id, edit)?;
    }
    Ok(done(session, id, json!({})))
}

fn query(args: &Value) -> AgentResult<Query> {
    Ok(Query {
        text: super::text(args, "text")?.to_owned(),
        match_case: args.get("match_case").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn find_cell(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let t = table(session, id(args)?)?;
    let q = query(args)?;
    let mut cols = indices(args, "columns", t.n_cols());
    let rows = search::matching_rows(t, &q, &cols);
    if cols.is_empty() {
        cols = (0..t.n_cols()).collect();
    }
    cols.sort_unstable();
    let hit =
        |r: usize, c: usize| t.column(c).is_some_and(|col| search::replace_text(&col.cell_text(r), &q, "").is_some());
    // Matching cells read across each row, then down; the next one after
    // `from`, wrapping round to the first.
    let cells: Vec<(usize, usize)> =
        rows.iter().flat_map(|&r| cols.iter().map(move |&c| (r, c))).filter(|&(r, c)| hit(r, c)).collect();
    let found = match cell(args, "from", t) {
        Some(from) => cells.iter().find(|&&c| c > from).or(cells.first()),
        None => cells.first(),
    };
    Ok(json!({ "cell": found.map(|&(r, c)| json!([r, c])), "rows": rows }))
}

fn replace_cells(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let q = query(args)?;
    let with = args.get("with").and_then(Value::as_str).unwrap_or("");
    let cols = indices(args, "columns", t.n_cols());
    let replacement = match cell(args, "cell", t) {
        Some(one) => search::replace_in_cells(t, &q, with, [one]),
        None => search::replace_all(t, &q, with, &cols),
    };
    let (changed, skipped) = (replacement.changed, replacement.skipped);
    if let Some(edit) = replacement.edit {
        editing::apply_edit(session, id, edit)?;
    }
    Ok(done(session, id, json!({ "changed": changed, "skipped": skipped })))
}

fn delete_columns(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let cols = indices(args, "columns", table(session, id)?.n_cols());
    if cols.is_empty() {
        return Err(bad("name the columns to delete"));
    }
    editing::apply_edit(session, id, Edit::remove_columns(&cols))?;
    Ok(done(session, id, json!({})))
}

fn date_column(t: &DataTable, args: &Value) -> AgentResult<(usize, TemporalDisplay)> {
    let j = args.get("column").and_then(Value::as_u64).map(|j| j as usize).filter(|&j| j < t.n_cols());
    let j = j.ok_or_else(|| bad("`column` is missing"))?;
    match t.column(j).map(stat_data::Column::kind) {
        Some(ColumnKind::DateTime(d)) => Ok((j, d)),
        _ => Err(failed("This column does not hold dates or times.")),
    }
}

fn date_display(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let (j, now) = date_column(t, args)?;
    let digits =
        args.get("digits").and_then(Value::as_u64).map_or(now.fraction_digits, |d| u8::try_from(d.min(6)).unwrap_or(6));
    let offset = args
        .get("offset")
        .and_then(Value::as_i64)
        .map_or(now.offset_minutes, |m| i16::try_from(m.clamp(-900, 900)).unwrap_or(0));
    let display = TemporalDisplay { fraction_digits: digits, offset_minutes: offset, ..now };
    if display != now {
        let (edit, _) = Edit::convert_column(t, j, ColumnKind::DateTime(display)).map_err(|e| failed(e.to_string()))?;
        editing::apply_edit(session, id, edit)?;
    }
    Ok(done(session, id, json!({})))
}

fn swap_day_month(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = id(args)?;
    let t = table(session, id)?;
    let (j, _) = date_column(t, args)?;
    let (edit, lost) = Edit::swap_day_month(t, j).map_err(|e| failed(e.to_string()))?;
    editing::apply_edit(session, id, edit)?;
    Ok(done(session, id, json!({ "lost": lost })))
}

fn finite(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

fn heading_charts(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = session.document(id(args)?).ok_or_else(|| bad("no such open table"))?;
    let rows = &doc.project.rows;
    let charts: Vec<Value> = doc
        .project
        .table
        .columns()
        .iter()
        .map(|col| {
            let s = heading_chart::summarize(col, rows);
            let mut out = match &s.chart {
                HeadingChart::Histogram { min, max, counts } => {
                    json!({ "kind": "histogram", "bars": counts, "min": finite(*min), "max": finite(*max) })
                }
                HeadingChart::Levels { levels, .. } => json!({
                    "kind": "levels",
                    "bars": levels.iter().map(|l| l.1).collect::<Vec<_>>(),
                    "labels": levels.iter().map(|l| l.0.clone()).collect::<Vec<_>>(),
                }),
                HeadingChart::Line { points, min, max } => json!({
                    "kind": "line",
                    "points": points.iter().map(|p| p.1).collect::<Vec<_>>(),
                    "min": finite(*min),
                    "max": finite(*max),
                }),
                HeadingChart::Empty => json!({ "kind": "empty" }),
            };
            out["missing"] = json!(s.missing);
            out
        })
        .collect();
    Ok(json!({ "charts": charts }))
}

fn heading_rows(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = session.document(id(args)?).ok_or_else(|| bad("no such open table"))?;
    let t = &doc.project.table;
    let j = args.get("column").and_then(Value::as_u64).map(|j| j as usize).filter(|&j| j < t.n_cols());
    let col = t.column(j.ok_or_else(|| bad("`column` is missing"))?).ok_or_else(|| bad("no such column"))?;
    let bar = args.get("bar").and_then(Value::as_u64).map_or(0, |b| b as usize);
    let summary = heading_chart::summarize(col, &doc.project.rows);
    Ok(json!({ "rows": heading_chart::bar_rows(col, &doc.project.rows, &summary, bar) }))
}

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;

//! Editing a table's data on the iPhone: cells, rows, columns, names, data
//! types, measurement levels, value labels and formula columns, with one
//! Undo and Redo for everything the phone changes.
//!
//! Every change is an [`Edit`] applied through the table's
//! [`EditHistory`], exactly as the desktop data grid applies it, so formula
//! columns recompute and undo restores the same state. Reports follow their
//! columns when columns are inserted, removed or renamed, and a column a
//! report uses cannot be deleted until that report is closed.
//!
//! Steps made through [`Session::call`] (the Data menu's table operations,
//! which use the agent tools) go through [`call_tool`], which keeps a
//! snapshot of the open tables before and after, so the phone's single
//! undo list holds both kinds of step in the order they were made.
//!
//! Commands (see [`super`] for the calling convention):
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `column` | `table`, `column` | `name`, `kind`, `level`, `formula`, `labels` (value → label), `used_by` (report titles), `display` (date columns: `digits`, `offset` minutes from UTC) |
//! | `edit_cell` | `table`, `row`, `column`, `text` | `text` (the cell as stored), `state` |
//! | `insert_rows` | `table`, `at`, `count` | `state` |
//! | `delete_rows` | `table`, `rows` | `state` |
//! | `insert_column` | `table`, `at`, `name`, `kind`, `count` (several are numbered from `name`) | `column` (the first one's index), `state` |
//! | `delete_column` | `table`, `column` | `state` |
//! | `rename_column` | `table`, `column`, `name` | `state` |
//! | `set_type` | `table`, `column`, `kind` | `lost` (values that became missing), `state` |
//! | `set_level` | `table`, `column`, `level` | `state` |
//! | `set_value_labels` | `table`, `column`, `labels` (value → label) | `state` |
//! | `set_formula` | `table`, `column` (absent: new column `name` at `at`), `formula` (null: keep values), `kind` | `column`, `state` |
//! | `rename_table` | `table`, `name` | `state` |
//! | `edit_state` | `table` | `state` |
//! | `undo`, `redo` | `table` | `undone`/`redone` (what), `tables` (ids changed or opened again), `closed` (ids closed), `state` |
//!
//! `state` is `{ "undo": label or null, "redo": label or null, "changed":
//! bool, "data": number, "formulas": [column indices] }`: the step Undo and
//! Redo would take, whether the table differs from the file it was opened
//! from or last saved to, a number that changes whenever its data does (also
//! `data` in every table), and which columns are computed by formulas. `kind` is `numeric`,
//! `text`, or a date-time format (`date`, `datetime`, `time`, `duration`).

use std::collections::{BTreeMap, BTreeSet};

use app_model::SavedReport;
use app_model::editing::{ColumnShift, Edit, EditHistory};
use serde_json::{Value, json};
use stat_data::{ColumnKind, DataTable, MeasurementLevel, TemporalFormat};
use stat_script::OpenDocument;

use super::project::Member;
use crate::{AgentError, AgentResult, Outcome, Session, table_id};

/// One step on the phone's undo or redo list.
#[derive(Debug, Clone)]
// `Tool` steps come from the Data menu's commands, built alongside.
#[allow(dead_code)]
enum Step {
    /// A data edit of one table (by id), undone through its history.
    Grid(String),
    /// A step through [`Session::call`]: the open tables it changed as they
    /// were before and after it, and the tables it opened.
    Tool { label: String, before: Vec<OpenDocument>, after: Vec<OpenDocument>, opened: Vec<String>, members: Vec<Place> },
}

/// Where an opened table stood in a project (its key and tab position), to
/// put it back when Redo opens the table again.
#[derive(Debug, Clone)]
struct Place {
    project: String,
    at: usize,
    member: Member,
}

/// What a table was when it was opened or last saved: its table and
/// row-state revisions, its name (which the table's revision leaves out)
/// and its reports with their settings.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Mark {
    table: u64,
    rows: u64,
    name: String,
    reports: Vec<SavedReport>,
}

/// The phone's edit histories, its undo and redo lists and the state each
/// table was saved in.
#[derive(Debug, Clone, Default)]
pub(crate) struct Edits {
    histories: BTreeMap<String, EditHistory>,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Each table as it was at the last open or save, by table id.
    saved: BTreeMap<String, Mark>,
}

/// Steps undo can go back across both kinds (each table's own history is
/// bounded too, by [`app_model::editing::HISTORY_LIMIT`]).
const UNDO_LIMIT: usize = 500;

/// The step that saves a graph; it counts a new graph among the table's new
/// reports.
pub(crate) const SAVE_GRAPH: &str = "Save graph";

fn bad(message: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(message.into())
}

fn text<'a>(args: &'a Value, key: &str) -> AgentResult<&'a str> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| bad(format!("`{key}` is missing")))
}

fn number(args: &Value, key: &str) -> AgentResult<usize> {
    args.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| bad(format!("`{key}` is missing")))
}

fn revisions(doc: &OpenDocument) -> (u64, u64) {
    (doc.project.table.revision(), doc.project.rows.saved_revision())
}

/// Table `id` as it is now, to compare or save.
pub(crate) fn mark(session: &Session, id: &str) -> Option<Mark> {
    let doc = session.document(id)?;
    let (table, rows) = revisions(doc);
    Some(Mark { table, rows, name: doc.project.table.name().to_owned(), reports: doc.project.reports.clone() })
}

/// Whether table `id` differs from the file it was opened from or last
/// saved to (a table never saved counts as changed).
pub(crate) fn changed(session: &Session, id: &str) -> bool {
    let Some(doc) = session.document(id) else { return false };
    let (table, rows) = revisions(doc);
    session
        .phone_edits
        .saved
        .get(id)
        .is_none_or(|m| {
            m.table != table || m.rows != rows || m.name != doc.project.table.name() || m.reports != doc.project.reports
        })
}

/// Record tables `ids` as they are now as saved (after opening them or
/// writing them to a file).
pub(crate) fn mark_saved(session: &mut Session, ids: &[String]) {
    for id in ids {
        if let Some(m) = mark(session, id) {
            session.phone_edits.saved.insert(id.clone(), m);
        }
    }
}

/// Record that table `id` was saved as it was when `mark` was taken.
pub(crate) fn mark_saved_as(session: &mut Session, id: &str, mark: Mark) {
    if session.document(id).is_some() {
        session.phone_edits.saved.insert(id.to_owned(), mark);
    }
}

/// Forget the histories of tables `ids`, which are closing; undo steps
/// that touch them go too.
pub(crate) fn forget(session: &mut Session, ids: &[String]) {
    let edits = &mut session.phone_edits;
    for id in ids {
        edits.histories.remove(id);
        edits.saved.remove(id);
    }
    let touches = |step: &Step| match step {
        Step::Grid(t) => ids.contains(t),
        Step::Tool { before, after, opened, .. } => {
            opened.iter().any(|t| ids.contains(t))
                || before.iter().chain(after).any(|d| ids.contains(&table_id(d.key)))
        }
    };
    edits.undo.retain(|s| !touches(s));
    edits.redo.retain(|s| !touches(s));
}

/// The `state` member of every answer: what Undo and Redo would do, and
/// whether table `id` has unsaved changes.
pub(crate) fn state(session: &Session, id: &str) -> Value {
    let label = |step: Option<&Step>| match step {
        Some(Step::Grid(t)) => {
            session.phone_edits.histories.get(t).and_then(EditHistory::next_undo).map(|(l, _)| l.to_owned())
        }
        Some(Step::Tool { label, .. }) => Some(label.clone()),
        None => None,
    };
    let redo = match session.phone_edits.redo.last() {
        Some(Step::Grid(t)) => {
            session.phone_edits.histories.get(t).and_then(EditHistory::next_redo).map(|(l, _)| l.to_owned())
        }
        other => label(other),
    };
    let formulas: Vec<usize> = session.document(id).map_or_else(Vec::new, |d| {
        d.project.table.columns().iter().enumerate().filter(|(_, c)| c.formula.is_some()).map(|(j, _)| j).collect()
    });
    json!({
        "undo": label(session.phone_edits.undo.last()),
        "redo": redo,
        "changed": changed(session, id),
        "data": session.document(id).map(|d| d.project.table.revision()),
        "formulas": formulas,
    })
}

/// Why `edit` may not be applied to `doc`: it would remove a column that a
/// report uses.
fn refuse_removal(doc: &OpenDocument, edit: &Edit) -> Option<String> {
    let table = &doc.project.table;
    edit.removed_columns(table.n_cols()).into_iter().find_map(|c| {
        let name = table.column(c).map_or("", |col| col.name.as_str());
        let users: Vec<String> = doc
            .project
            .reports
            .iter()
            .filter(|r| r.columns().contains(&c) || r.column_names().contains(&name))
            .map(|r| format!("“{}”", report_title(r, doc)))
            .collect();
        (!users.is_empty()).then(|| {
            let those = if users.len() == 1 { "that report" } else { "those reports" };
            format!("Column “{name}” is used by {}. Close {those} before deleting it.", users.join(", "))
        })
    })
}

fn report_title(report: &SavedReport, doc: &OpenDocument) -> String {
    app_model::report_cache::title(report, &doc.project.table, &doc.project.rows)
}

/// Keep `reports` on their columns after an edit moved or renamed them
/// (`before`: the column names before it).
fn follow_columns(reports: &mut [SavedReport], shifts: &[ColumnShift], before: &[String], table: &DataTable) {
    for shift in shifts {
        for r in reports.iter_mut() {
            if !matches!(r, SavedReport::Graph { .. }) {
                *r = r.clone().map_columns(|c| shift.map(c).unwrap_or(c));
            }
        }
    }
    if shifts.is_empty() {
        let renamed = app_model::report_transfer::renames(before, table);
        app_model::report_transfer::rename_all(&renamed, |old, new| {
            reports.iter_mut().for_each(|r| r.rename_column(old, new));
        });
    }
}

fn names(table: &DataTable) -> Vec<String> {
    table.columns().iter().map(|c| c.name.clone()).collect()
}

/// Apply `edit` to table `id` through its undo history, keeping its reports
/// on their columns; it becomes the most recent step on the phone's undo
/// list. The Data menu's in-place operations use this too.
///
/// # Errors
/// No open table is `id`, the edit removes a column a report uses, or it
/// does not fit the data; nothing changes then.
pub(crate) fn apply_edit(session: &mut Session, id: &str, edit: Edit) -> AgentResult<()> {
    let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    if let Some(message) = refuse_removal(doc, &edit) {
        return Err(AgentError::Failed(message));
    }
    let mut history = session.phone_edits.histories.remove(id).unwrap_or_default();
    let doc = session.document_mut(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let project = &mut doc.project;
    let before = names(&project.table);
    let applied = history.apply(edit, &mut project.table, &mut project.rows);
    if let Ok(shifts) = &applied {
        follow_columns(&mut project.reports, shifts, &before, &project.table);
    }
    session.phone_edits.histories.insert(id.to_owned(), history);
    applied.map_err(|e| AgentError::Failed(e.to_string()))?;
    push(session, Step::Grid(id.to_owned()));
    Ok(())
}

fn push(session: &mut Session, step: Step) {
    let edits = &mut session.phone_edits;
    edits.undo.push(step);
    if edits.undo.len() > UNDO_LIMIT {
        edits.undo.remove(0);
    }
    edits.redo.clear();
}

/// Run agent tool `name` through [`Session::call`] as one step on the
/// phone's undo list (when it changed or opened tables).
///
/// # Errors
/// As [`Session::call`].
#[allow(dead_code)] // called by the Data menu's commands, built alongside
pub(crate) fn call_tool(session: &mut Session, name: &str, args: &Value, label: &str) -> AgentResult<Outcome> {
    let before: Vec<OpenDocument> = session.documents().to_vec();
    let outcome = session.call(name, args)?;
    record_change(session, &before, label);
    Ok(outcome)
}

/// Put what changed since `before` (the open tables then) on the phone's
/// undo list as one step called `label`, if anything changed or opened.
pub(crate) fn record_change(session: &mut Session, before: &[OpenDocument], label: &str) {
    let keys: BTreeSet<u64> = before.iter().map(|d| d.key).collect();
    let opened: Vec<String> =
        session.documents().iter().filter(|d| !keys.contains(&d.key)).map(|d| table_id(d.key)).collect();
    let after_of = |d: &OpenDocument| session.documents().iter().find(|n| n.key == d.key).cloned();
    let (mut was, mut now) = (Vec::new(), Vec::new());
    for d in before {
        if let Some(n) = after_of(d) {
            if revisions(&n) != revisions(d) || n.project.reports != d.project.reports {
                was.push(d.clone());
                now.push(n);
            }
        }
    }
    if !was.is_empty() || !opened.is_empty() {
        let now_opened = opened.iter().filter_map(|id| session.document(id).cloned());
        now.extend(now_opened);
        push(session, Step::Tool { label: label.to_owned(), before: was, after: now, opened, members: Vec::new() });
    }
}

/// The reports `now`, with the change a step made from `from` to `to` made
/// in them too: only the reports it changed, added or removed are replaced.
/// Reports run since stand in front of those the step saw.
fn replay(from: &[SavedReport], to: &[SavedReport], now: &[SavedReport]) -> Vec<SavedReport> {
    let end = from.iter().rev().zip(to.iter().rev()).take_while(|(a, b)| a == b).count();
    let start = from[..from.len() - end].iter().zip(&to[..to.len() - end]).take_while(|(a, b)| a == b).count();
    let new = now.len().saturating_sub(from.len());
    let (first, last) = ((new + start).min(now.len()), now.len().saturating_sub(end));
    let mut reports = now[..first].to_vec();
    reports.extend_from_slice(&to[start..to.len() - end]);
    reports.extend_from_slice(&now[last.max(first)..]);
    reports
}

/// Whether one of the tables only has columns more than the other, at its
/// end: the same rows in the same order.
fn columns_added(a: &DataTable, b: &DataTable) -> bool {
    a.n_rows() == b.n_rows() && a.columns().iter().zip(b.columns()).all(|(x, y)| x == y)
}

/// `current` as undoing or redoing a step makes it, from the state the step
/// left (`left`) to the one to put back (`target`). Reports run since stay
/// in front. A step that changed only reports, or only added columns, leaves
/// what was done since to the rows and the other reports as it is.
///
/// # Errors
/// A report run since uses a column that would go; nothing may change then.
fn put_back(target: &OpenDocument, left: &OpenDocument, current: &OpenDocument) -> AgentResult<OpenDocument> {
    let mut doc = target.clone();
    let (was, to, now) = (&left.project, &target.project, &current.project);
    let same_data = revisions(target) == revisions(left);
    if same_data || columns_added(&was.table, &to.table) {
        if same_data {
            doc = current.clone();
        } else if was.rows.saved_revision() == to.rows.saved_revision() {
            doc.project.rows = now.rows.clone();
        }
        doc.project.reports = replay(&was.reports, &to.reports, &now.reports);
    } else {
        let new = now.reports.len().saturating_sub(was.reports.len());
        doc.project.reports = now.reports[..new].iter().chain(&to.reports).cloned().collect();
    }
    let kept = |c: usize| {
        let name = |t: &DataTable| t.column(c).map(|c| c.name.clone());
        name(&doc.project.table).is_some_and(|n| name(&now.table) == Some(n))
    };
    let lost = doc.project.reports.iter().filter(|r| !to.reports.contains(r)).find_map(|r| {
        let columns = r.columns().into_iter().filter(|c| !kept(*c));
        let by_place = columns.filter_map(|c| now.table.column(c)).map(|c| c.name.clone()).next();
        let by_name = || r.column_names().into_iter().find(|n| doc.project.table.find(n).is_none()).map(str::to_owned);
        by_place.or_else(by_name).map(|name| (name, report_title(r, current)))
    });
    match lost {
        Some((name, title)) => Err(AgentError::Failed(format!(
            "Column “{name}” is used by “{title}”. Close that report before undoing this."
        ))),
        None => Ok(doc),
    }
}

/// Put `snapshot` back over what a step left (`reference`), as [`put_back`].
///
/// # Errors
/// As [`put_back`]; nothing changes then.
fn restore(session: &mut Session, snapshot: &[OpenDocument], reference: &[OpenDocument]) -> AgentResult<()> {
    let put = snapshot
        .iter()
        .map(|doc| {
            let same = |d: &&OpenDocument| d.key == doc.key;
            match (reference.iter().find(same), session.documents().iter().find(same)) {
                (Some(left), Some(current)) => put_back(doc, left, current),
                _ => Ok(doc.clone()),
            }
        })
        .collect::<AgentResult<Vec<_>>>()?;
    session.restore_documents(put);
    Ok(())
}

/// Keep the count of a table's new reports right when [`SAVE_GRAPH`] put a
/// new graph in front of its list and is undone (`back`) or redone.
fn count_added(session: &mut Session, before: &[OpenDocument], after: &[OpenDocument], back: bool) {
    for now in after {
        let Some(was) = before.iter().find(|d| d.key == now.key) else { continue };
        let (was, now_reports) = (&was.project.reports, &now.project.reports);
        let n = now_reports.len().saturating_sub(was.len());
        if n == 0 || now_reports[n..] != was[..] {
            continue;
        }
        let id = table_id(now.key);
        let count = session.phone_added.get(&id).copied().unwrap_or(0);
        let count = if back { count.saturating_sub(n) } else { count + n };
        if count == 0 {
            session.phone_added.remove(&id);
        } else {
            session.phone_added.insert(id, count);
        }
    }
}

/// What a step of Undo or Redo did.
struct Taken {
    /// What was undone or redone.
    label: String,
    /// The tables it changed or opened again.
    tables: Vec<String>,
    /// The tables it closed.
    closed: Vec<String>,
}

/// Refuse to close tables `ids` while a dashboard shows one.
fn shown_on_dashboard(session: &Session, ids: &[String]) -> AgentResult<()> {
    for p in session.phone_projects.values() {
        if let Some(m) = p.members.iter().find(|m| ids.contains(&m.table) && !p.shell.tiles_using_table(&m.id).is_empty()) {
            let name = session.document(&m.table).map_or("", |d| d.project.table.name());
            return Err(AgentError::Failed(format!("A dashboard shows “{name}”. Remove its tiles first.")));
        }
    }
    Ok(())
}

/// Take tables `ids`, about to close, out of their projects.
fn leave_projects(session: &mut Session, ids: &[String]) -> Vec<Place> {
    let mut places = Vec::new();
    for (key, p) in &mut session.phone_projects {
        for (at, m) in p.members.iter().enumerate().filter(|(_, m)| ids.contains(&m.table)) {
            places.push(Place { project: key.clone(), at, member: m.clone() });
        }
        let had = p.members.len();
        p.members.retain(|m| !ids.contains(&m.table));
        p.changed |= p.members.len() != had;
    }
    places
}

/// Put tables opened again back where they stood in their projects.
fn rejoin_projects(session: &mut Session, places: &[Place]) {
    for place in places {
        let Some(p) = session.phone_projects.get_mut(&place.project) else { continue };
        let mut member = place.member.clone();
        if p.members.iter().any(|m| m.id == member.id) {
            member.id = super::project::unused_id(&p.members);
        }
        p.members.insert(place.at.min(p.members.len()), member);
        p.changed = true;
    }
}

/// Undo (`back`) or redo the most recent step.
fn take_step(session: &mut Session, back: bool) -> AgentResult<Taken> {
    let edits = &mut session.phone_edits;
    let next = if back { edits.undo.pop() } else { edits.redo.pop() };
    let Some(step) = next else {
        return Err(bad(if back { "there is nothing to undo" } else { "there is nothing to redo" }));
    };
    match step {
        Step::Grid(id) => {
            let result = grid_step(session, &id, back);
            let edits = &mut session.phone_edits;
            match result {
                // The table's own history no longer holds the step (it keeps
                // at most its newest edits): pass over it.
                Ok(None) => take_step(session, back),
                Ok(Some(label)) => {
                    let to = if back { &mut edits.redo } else { &mut edits.undo };
                    to.push(Step::Grid(id.clone()));
                    Ok(Taken { label, tables: vec![id], closed: Vec::new() })
                }
                Err(e) => {
                    let to = if back { &mut edits.undo } else { &mut edits.redo };
                    to.push(Step::Grid(id));
                    Err(e)
                }
            }
        }
        Step::Tool { label, before, mut after, opened, members } => {
            let mut tables: Vec<String> = before.iter().map(|d| table_id(d.key)).collect();
            let mut closed = Vec::new();
            if back {
                // Nothing has changed yet when either refuses.
                let undone = shown_on_dashboard(session, &opened).and_then(|()| restore(session, &before, &after));
                if let Err(e) = undone {
                    session.phone_edits.undo.push(Step::Tool { label, before, after, opened, members });
                    return Err(e);
                }
                let members = leave_projects(session, &opened);
                // Redo opens the tables as they are now, with the reports
                // run on them since.
                for doc in after.iter_mut().filter(|d| opened.contains(&table_id(d.key))) {
                    if let Some(now) = session.document(&table_id(doc.key)) {
                        *doc = now.clone();
                    }
                }
                if label == SAVE_GRAPH {
                    count_added(session, &before, &after, true);
                }
                session.close(&opened);
                closed.clone_from(&opened);
                session.phone_edits.redo.push(Step::Tool { label: label.clone(), before, after, opened, members });
            } else {
                if let Err(e) = restore(session, &after, &before) {
                    session.phone_edits.redo.push(Step::Tool { label, before, after, opened, members });
                    return Err(e);
                }
                if label == SAVE_GRAPH {
                    count_added(session, &before, &after, false);
                }
                rejoin_projects(session, &members);
                tables.extend(opened.iter().cloned());
                session.phone_edits.undo.push(Step::Tool { label: label.clone(), before, after, opened, members: Vec::new() });
            }
            Ok(Taken { label, tables, closed })
        }
    }
}

fn grid_step(session: &mut Session, id: &str, back: bool) -> AgentResult<Option<String>> {
    let Some(history) = session.phone_edits.histories.get(id) else { return Ok(None) };
    let next = if back { history.next_undo() } else { history.next_redo() };
    let Some((label, edit)) = next else { return Ok(None) };
    let (label, edit) = (label.to_owned(), edit.clone());
    let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    if let Some(message) = refuse_removal(doc, &edit) {
        return Err(AgentError::Failed(message));
    }
    let mut history = session.phone_edits.histories.remove(id).unwrap_or_default();
    let doc = session.document_mut(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let project = &mut doc.project;
    let before = names(&project.table);
    let result = if back {
        history.undo(&mut project.table, &mut project.rows)
    } else {
        history.redo(&mut project.table, &mut project.rows)
    };
    let shifts = match result {
        Some(Ok(shifts)) => shifts,
        Some(Err(e)) => {
            session.phone_edits.histories.insert(id.to_owned(), history);
            return Err(AgentError::Failed(e.to_string()));
        }
        None => Vec::new(),
    };
    follow_columns(&mut project.reports, &shifts, &before, &project.table);
    session.phone_edits.histories.insert(id.to_owned(), history);
    Ok(Some(label))
}

// ---------------------------------------------------------------- commands

fn kind_key(kind: ColumnKind) -> &'static str {
    match kind {
        ColumnKind::Numeric => "numeric",
        ColumnKind::Text => "text",
        ColumnKind::DateTime(d) => d.format.key(),
    }
}

fn kind_of(key: &str) -> AgentResult<ColumnKind> {
    match key {
        "numeric" => Ok(ColumnKind::Numeric),
        "text" => Ok(ColumnKind::Text),
        other => TemporalFormat::from_key(other)
            .map(ColumnKind::date_time)
            .ok_or_else(|| bad(format!("unknown data type {other:?}"))),
    }
}

fn level_of(key: &str) -> AgentResult<MeasurementLevel> {
    match key {
        "continuous" => Ok(MeasurementLevel::Continuous),
        "nominal" => Ok(MeasurementLevel::Nominal),
        "ordinal" => Ok(MeasurementLevel::Ordinal),
        other => Err(bad(format!("unknown measurement level {other:?}"))),
    }
}

fn table_of<'a>(session: &'a Session, id: &str) -> AgentResult<&'a DataTable> {
    session.document(id).map(|d| &d.project.table).ok_or_else(|| bad(format!("no open table is {id:?}")))
}

fn column_index(table: &DataTable, args: &Value) -> AgentResult<usize> {
    let j = number(args, "column")?;
    if j < table.n_cols() { Ok(j) } else { Err(bad(format!("there is no column {j}"))) }
}

/// Run phone command `command`, or `None` when it is not an editing command.
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> Option<AgentResult<Value>> {
    let run = match command {
        "column" => column,
        "edit_cell" => edit_cell,
        "insert_rows" => insert_rows,
        "delete_rows" => delete_rows,
        "insert_column" => insert_column,
        "delete_column" => delete_column,
        "rename_column" => rename_column,
        "set_type" => set_type,
        "set_level" => set_level,
        "set_value_labels" => set_value_labels,
        "set_formula" => set_formula,
        "rename_table" => rename_table,
        "edit_state" => edit_state,
        "undo" => undo,
        "redo" => redo,
        _ => return None,
    };
    Some(run(session, args))
}

fn done(session: &Session, id: &str, mut extra: Value) -> Value {
    extra["state"] = state(session, id);
    extra
}

fn column(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let table = &doc.project.table;
    let j = column_index(table, args)?;
    let col = table.column(j).ok_or_else(|| bad("no such column"))?;
    let used_by: Vec<String> = doc
        .project
        .reports
        .iter()
        .filter(|r| r.columns().contains(&j) || r.column_names().contains(&col.name.as_str()))
        .map(|r| report_title(r, doc))
        .collect();
    let display = match col.kind() {
        ColumnKind::DateTime(d) => json!({ "digits": d.fraction_digits, "offset": d.offset_minutes }),
        _ => Value::Null,
    };
    Ok(json!({
        "display": display,
        "name": col.name,
        "kind": kind_key(col.kind()),
        "level": super::level(col.level),
        "formula": col.formula,
        "labels": col.value_labels,
        "used_by": used_by,
    }))
}

fn edit_cell(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let j = column_index(table, args)?;
    let row = number(args, "row")?;
    if row >= table.n_rows() {
        return Err(bad(format!("there is no row {}", row + 1)));
    }
    if table.column(j).is_some_and(|c| c.formula.is_some()) {
        return Err(AgentError::Failed("This column is computed by its formula.".into()));
    }
    let edit = Edit::set_cell_text(table, row, j, text(args, "text")?).map_err(|e| AgentError::Failed(e.to_string()))?;
    apply_edit(session, id, edit)?;
    let shown = table_of(session, id)?.column(j).map(|c| c.cell_text(row)).unwrap_or_default();
    Ok(done(session, id, json!({ "text": shown })))
}

fn insert_rows(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let at = args.get("at").and_then(Value::as_u64).map_or(table.n_rows(), |n| n as usize).min(table.n_rows());
    let count = args.get("count").and_then(Value::as_u64).map_or(1, |n| n as usize).clamp(1, 100_000);
    apply_edit(session, id, Edit::insert_empty_rows(table, at, count))?;
    Ok(done(session, id, json!({})))
}

fn delete_rows(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let n = table_of(session, id)?.n_rows();
    let mut rows: Vec<usize> = args
        .get("rows")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_u64).map(|r| r as usize).filter(|&r| r < n).collect())
        .unwrap_or_default();
    rows.sort_unstable();
    rows.dedup();
    if rows.is_empty() {
        return Err(bad("name the rows to delete"));
    }
    apply_edit(session, id, Edit::RemoveRows { rows })?;
    Ok(done(session, id, json!({})))
}

fn insert_column(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let at = args.get("at").and_then(Value::as_u64).map_or(table.n_cols(), |n| n as usize).min(table.n_cols());
    let kind = kind_of(args.get("kind").and_then(Value::as_str).unwrap_or("numeric"))?;
    let name = args.get("name").and_then(Value::as_str).unwrap_or("").trim();
    let count = args.get("count").and_then(Value::as_u64).map_or(1, |n| n as usize).clamp(1, 1000);
    if count == 1 && !name.is_empty() && table.find(name).is_some() {
        return Err(AgentError::Failed(format!("There is already a column called “{name}”.")));
    }
    apply_edit(session, id, Edit::new_columns(table, at, kind, count, name))?;
    Ok(done(session, id, json!({ "column": at })))
}

fn delete_column(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let j = column_index(table_of(session, id)?, args)?;
    apply_edit(session, id, Edit::RemoveColumn { index: j })?;
    Ok(done(session, id, json!({})))
}

fn rename_column(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let j = column_index(table, args)?;
    let name = text(args, "name")?.trim();
    if name.is_empty() {
        return Err(AgentError::Failed("A column needs a name.".into()));
    }
    if table.find(name).is_some_and(|k| k != j) {
        return Err(AgentError::Failed(format!("There is already a column called “{name}”.")));
    }
    if table.column(j).is_some_and(|c| c.name == name) {
        return Ok(done(session, id, json!({})));
    }
    apply_edit(session, id, Edit::RenameColumn { index: j, name: name.to_owned() })?;
    Ok(done(session, id, json!({})))
}

fn set_type(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let j = column_index(table, args)?;
    let kind = kind_of(text(args, "kind")?)?;
    if table.column(j).is_some_and(|c| c.kind() == kind) {
        return Ok(done(session, id, json!({ "lost": 0 })));
    }
    let (edit, lost) = Edit::convert_column(table, j, kind).map_err(|e| AgentError::Failed(e.to_string()))?;
    apply_edit(session, id, edit)?;
    Ok(done(session, id, json!({ "lost": lost })))
}

fn set_level(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let j = column_index(table, args)?;
    let level = level_of(text(args, "level")?)?;
    if table.column(j).is_some_and(|c| c.level == level) {
        return Ok(done(session, id, json!({})));
    }
    apply_edit(session, id, Edit::SetLevel { index: j, level })?;
    Ok(done(session, id, json!({})))
}

fn set_value_labels(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let j = column_index(table, args)?;
    let mut labels = BTreeMap::new();
    if let Some(map) = args.get("labels").and_then(Value::as_object) {
        for (value, label) in map {
            let (value, label) = (value.trim(), label.as_str().unwrap_or("").trim());
            if !value.is_empty() && !label.is_empty() {
                labels.insert(value.to_owned(), label.to_owned());
            }
        }
    }
    if table.column(j).is_some_and(|c| c.value_labels == labels) {
        return Ok(done(session, id, json!({})));
    }
    apply_edit(session, id, Edit::SetValueLabels { index: j, labels })?;
    Ok(done(session, id, json!({})))
}

fn set_formula(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let table = table_of(session, id)?;
    let target = match args.get("column").and_then(Value::as_u64) {
        Some(_) => Some(column_index(table, args)?),
        None => None,
    };
    let kind = match args.get("kind").and_then(Value::as_str) {
        Some(k) => Some(kind_of(k)?),
        None => None,
    };
    let formula = args.get("formula").and_then(Value::as_str).map(str::trim);
    let (edit, column) = match (target, formula) {
        (Some(j), None) => (Edit::SetFormula { index: j, formula: None }, j),
        (_, Some("")) | (None, None) => return Err(AgentError::Failed("Write a formula.".into())),
        (target, Some(formula)) => {
            let at = args.get("at").and_then(Value::as_u64).map_or(table.n_cols(), |n| n as usize).min(table.n_cols());
            let name = args.get("name").and_then(Value::as_str).unwrap_or("").trim();
            let name = if target.is_none() && name.is_empty() { table.unused_column_name("Column") } else { name.to_owned() };
            if target.is_none() && table.find(&name).is_some() {
                return Err(AgentError::Failed(format!("There is already a column called “{name}”.")));
            }
            let edit = Edit::formula_column(table, target, &name, at, formula, kind)
                .map_err(|e| AgentError::Failed(e.to_string()))?;
            (edit, target.unwrap_or(at))
        }
    };
    apply_edit(session, id, edit)?;
    Ok(done(session, id, json!({ "column": column })))
}

fn rename_table(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let name = text(args, "name")?.trim();
    if name.is_empty() {
        return Err(AgentError::Failed("A table needs a name.".into()));
    }
    if table_of(session, id)?.name() == name {
        return Ok(done(session, id, json!({})));
    }
    apply_edit(session, id, Edit::RenameTable { name: name.to_owned() })?;
    Ok(done(session, id, json!({})))
}

fn edit_state(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    Ok(done(session, id, json!({})))
}

fn undo(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = args.get("table").and_then(Value::as_str).unwrap_or("").to_owned();
    let taken = take_step(session, true)?;
    Ok(done(session, &id, json!({ "undone": taken.label, "tables": taken.tables, "closed": taken.closed })))
}

fn redo(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = args.get("table").and_then(Value::as_str).unwrap_or("").to_owned();
    let taken = take_step(session, false)?;
    Ok(done(session, &id, json!({ "redone": taken.label, "tables": taken.tables, "closed": taken.closed })))
}

#[cfg(test)]
mod tests;

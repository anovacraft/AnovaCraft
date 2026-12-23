use serde_json::{Value, json};

use super::call_tool;
use crate::Session;

const SLEEP: &str = "Sleep drug trial (1908) — paired t, two-group tests, power";
const LONGLEY: &str = "Longley economy (NIST) — multiple regression, PCA, lasso";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    crate::phone::call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn fails(session: &mut Session, command: &str, args: Value) -> String {
    crate::phone::call(session, command, &args).expect_err(&format!("{command} {args} should fail")).to_string()
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn cell(session: &Session, id: &str, row: usize, column: usize) -> String {
    session.document(id).unwrap().project.table.column(column).unwrap().cell_text(row)
}

/// The index of the sleep sample's numeric response.
fn extra(session: &Session, id: &str) -> usize {
    session.document(id).unwrap().project.table.find("Extra sleep (h)").unwrap()
}

fn names(session: &Session, id: &str) -> Vec<String> {
    session.document(id).unwrap().project.table.columns().iter().map(|c| c.name.clone()).collect()
}

/// A cell edit shows as unsaved; undo puts the value back and the table
/// counts as unchanged again; redo repeats it.
#[test]
fn cell_edit_undo_redo() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let original = cell(&s, &id, 0, 0);
    let fresh = ok(&mut s, "edit_state", json!({ "table": id }));
    let data = s.document(&id).unwrap().project.table.revision();
    assert_eq!(
        fresh["state"],
        json!({ "undo": null, "redo": null, "changed": false, "data": data, "formulas": [] })
    );

    let edited = ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": 0, "text": "9.5" }));
    assert_eq!(edited["text"], "9.5");
    assert_eq!(edited["state"]["undo"], "cell edit");
    assert_eq!(edited["state"]["changed"], true);
    assert_eq!(ok(&mut s, "table", json!({ "table": id }))["changed"], true);

    let undone = ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(undone["undone"], "cell edit");
    assert_eq!(undone["tables"], json!([id]));
    assert_eq!(cell(&s, &id, 0, 0), original);
    assert_eq!(undone["state"]["changed"], false);
    assert_eq!(undone["state"]["redo"], "cell edit");

    ok(&mut s, "redo", json!({ "table": id }));
    assert_eq!(cell(&s, &id, 0, 0), "9.5");
    assert!(fails(&mut s, "redo", json!({ "table": id })).contains("nothing to redo"));
}

/// Text that is not a number is refused in a numeric column.
#[test]
fn numeric_cells_take_numbers_only() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let x = extra(&s, &id);
    let message = fails(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": x, "text": "abc" }));
    assert!(!message.is_empty());
    assert_eq!(ok(&mut s, "edit_state", json!({ "table": id }))["state"]["changed"], false);
}

/// Rows and columns are added, renamed, retyped and deleted; undoing every
/// step gives back the table as it opened.
#[test]
fn structure_edits_undo_to_the_original() {
    let mut s = Session::default();
    let id = sample(&mut s, LONGLEY);
    let before = s.document(&id).unwrap().project.table.clone();
    let n = before.n_rows();

    ok(&mut s, "insert_rows", json!({ "table": id, "at": 0, "count": 2 }));
    assert_eq!(s.document(&id).unwrap().project.table.n_rows(), n + 2);
    ok(&mut s, "delete_rows", json!({ "table": id, "rows": [0, 1, 5] }));
    assert_eq!(s.document(&id).unwrap().project.table.n_rows(), n - 1);

    let added = ok(&mut s, "insert_column", json!({ "table": id, "at": 1, "name": "Notes", "kind": "text" }));
    assert_eq!(added["column"], 1);
    assert_eq!(names(&s, &id)[1], "Notes");
    assert!(fails(&mut s, "insert_column", json!({ "table": id, "name": "Notes" })).contains("already"));
    ok(&mut s, "rename_column", json!({ "table": id, "column": 1, "name": "Comment" }));
    assert_eq!(names(&s, &id)[1], "Comment");
    ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": 1, "text": "12" }));
    let converted = ok(&mut s, "set_type", json!({ "table": id, "column": 1, "kind": "numeric" }));
    assert_eq!(converted["lost"], 0);
    let col = ok(&mut s, "column", json!({ "table": id, "column": 1 }));
    assert_eq!(col["kind"], "numeric");
    ok(&mut s, "set_level", json!({ "table": id, "column": 1, "level": "ordinal" }));
    assert_eq!(ok(&mut s, "column", json!({ "table": id, "column": 1 }))["level"], "ordinal");
    ok(&mut s, "set_value_labels", json!({ "table": id, "column": 1, "labels": { "12": "Twelve", "": "dropped" } }));
    let col = ok(&mut s, "column", json!({ "table": id, "column": 1 }));
    assert_eq!(col["labels"], json!({ "12": "Twelve" }));
    ok(&mut s, "rename_table", json!({ "table": id, "name": "Economy" }));
    assert_eq!(s.document(&id).unwrap().project.table.name(), "Economy");
    ok(&mut s, "delete_column", json!({ "table": id, "column": 1 }));
    assert!(!names(&s, &id).contains(&"Comment".to_owned()));

    while crate::phone::call(&mut s, "undo", &json!({ "table": id })).is_ok() {}
    let after = &s.document(&id).unwrap().project.table;
    assert_eq!(after.name(), before.name());
    assert_eq!(after.columns(), before.columns());
    assert_eq!(ok(&mut s, "edit_state", json!({ "table": id }))["state"]["changed"], false);
}

/// A formula column computes from the others, recomputes after a cell edit,
/// refuses typed values, and can be turned into plain values.
#[test]
fn formula_columns() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let k = extra(&s, &id);
    let x = names(&s, &id)[k].clone();
    let made = ok(&mut s, "set_formula", json!({ "table": id, "name": "Double", "formula": format!("2 * col(\"{x}\")") }));
    let j = made["column"].as_u64().unwrap() as usize;
    assert_eq!(names(&s, &id)[j], "Double");
    assert_eq!(made["state"]["formulas"], json!([j]));
    let first: f64 = cell(&s, &id, 0, k).parse().unwrap();
    assert_eq!(cell(&s, &id, 0, j).parse::<f64>().unwrap(), 2.0 * first);

    ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": k, "text": "4" }));
    assert_eq!(cell(&s, &id, 0, j).parse::<f64>().unwrap(), 8.0);
    assert!(fails(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": j, "text": "1" })).contains("formula"));
    assert_eq!(ok(&mut s, "column", json!({ "table": id, "column": j }))["formula"], format!("2 * col(\"{x}\")"));

    ok(&mut s, "set_formula", json!({ "table": id, "column": j, "formula": null }));
    assert_eq!(ok(&mut s, "column", json!({ "table": id, "column": j }))["formula"], Value::Null);
    assert_eq!(cell(&s, &id, 0, j).parse::<f64>().unwrap(), 8.0);
    ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": j, "text": "1" }));
}

/// Reports follow their columns when a column is inserted before them, and
/// a column a report uses cannot be deleted.
#[test]
fn reports_follow_and_protect_their_columns() {
    let mut s = Session::default();
    let id = sample(&mut s, LONGLEY);
    let used = s.document(&id).unwrap().project.reports[0].columns();
    assert!(!used.is_empty());
    let title = ok(&mut s, "report", json!({ "table": id, "report": 0 }))["title"].clone();

    ok(&mut s, "insert_column", json!({ "table": id, "at": 0, "name": "First" }));
    let moved = s.document(&id).unwrap().project.reports[0].columns();
    assert_eq!(moved, used.iter().map(|c| c + 1).collect::<Vec<_>>());
    assert_eq!(ok(&mut s, "report", json!({ "table": id, "report": 0 }))["title"], title);

    let message = fails(&mut s, "delete_column", json!({ "table": id, "column": moved[0] }));
    assert!(message.contains("is used by"), "{message}");
    let col = ok(&mut s, "column", json!({ "table": id, "column": moved[0] }));
    assert!(!col["used_by"].as_array().unwrap().is_empty());

    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(s.document(&id).unwrap().project.reports[0].columns(), used);
}

/// Steps made through agent tools share the undo list with grid edits, in
/// the order they were made; undoing one that opened a table closes it.
#[test]
fn tool_steps_share_the_undo_list() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let original = cell(&s, &id, 0, 0);
    ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": 0, "text": "7" }));
    let col = names(&s, &id)[0].clone();
    call_tool(&mut s, "make_table", &json!({ "table": id, "operation": "sort", "settings": { "keys": [col] } }), "sort")
        .unwrap();
    assert_eq!(s.documents().len(), 2);
    let made = crate::table_id(s.documents()[1].key);
    ok(&mut s, "edit_cell", json!({ "table": id, "row": 1, "column": 0, "text": "8" }));

    assert_eq!(ok(&mut s, "undo", json!({ "table": id }))["undone"], "cell edit");
    let undone = ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(undone["undone"], "sort");
    assert_eq!(s.documents().len(), 1);
    assert!(s.document(&made).is_none());
    assert_eq!(cell(&s, &id, 0, 0), "7");

    let redone = ok(&mut s, "redo", json!({ "table": id }));
    assert_eq!(redone["redone"], "sort");
    assert!(s.document(&made).is_some());
    assert_eq!(redone["state"]["redo"], "cell edit");

    ok(&mut s, "undo", json!({ "table": id }));
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(cell(&s, &id, 0, 0), original);
    assert_eq!(ok(&mut s, "edit_state", json!({ "table": id }))["state"]["changed"], false);
}

/// Reports run after a tool step are kept when that step is undone.
#[test]
fn undoing_a_tool_step_keeps_newer_reports() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let col = names(&s, &id)[0].clone();
    call_tool(&mut s, "make_table", &json!({ "table": id, "operation": "sort", "settings": { "keys": [col] } }), "sort")
        .unwrap();
    let before = s.document(&id).unwrap().project.reports.len();
    ok(&mut s, "run_form", json!({ "table": id, "analysis": "distribution", "values": { "column": col } }));
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(s.document(&id).unwrap().project.reports.len(), before + 1);
}

/// Closing a table drops its undo steps.
#[test]
fn closing_forgets_history() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    ok(&mut s, "edit_cell", json!({ "table": id, "row": 0, "column": 0, "text": "7" }));
    ok(&mut s, "close", json!({ "tables": [id] }));
    assert!(fails(&mut s, "undo", json!({})).contains("nothing to undo"));
}

/// A formula that does not compile is refused and changes nothing.
#[test]
fn broken_formula_is_refused() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let n = names(&s, &id).len();
    let message = fails(&mut s, "set_formula", json!({ "table": id, "name": "Bad", "formula": "1 +* (" }));
    assert!(!message.is_empty());
    assert_eq!(names(&s, &id).len(), n);
    assert_eq!(ok(&mut s, "edit_state", json!({ "table": id }))["state"]["undo"], Value::Null);
}

/// Undoing a step that only added columns keeps what was done to the rows
/// and to the reports since.
#[test]
fn undoing_added_columns_keeps_rows_and_reports_as_they_are() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let columns = names(&s, &id);
    let add = |name: &str| json!({ "table": id, "edits": [{ "op": "add_column", "name": name, "values": vec![1.0; 20] }] });
    call_tool(&mut s, "edit_data", &add("Extra"), "added column").unwrap();
    s.document_mut(&id).unwrap().project.rows.set_excluded([3], true);
    let sections = ok(&mut s, "report", json!({ "table": id, "report": 0 }))["title"].clone();
    ok(&mut s, "close_report", json!({ "table": id, "report": 0 }));
    let left = s.document(&id).unwrap().project.reports.clone();
    // The close is a step of its own; drop it so that the added column is next.
    s.phone_edits.undo.pop();
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(names(&s, &id), columns);
    assert!(s.document(&id).unwrap().project.rows.is_excluded(3), "the row stays excluded");
    assert_eq!(s.document(&id).unwrap().project.reports, left, "{sections} stays closed");
    ok(&mut s, "redo", json!({ "table": id }));
    assert_eq!(names(&s, &id).last().unwrap(), "Extra");
    assert!(s.document(&id).unwrap().project.rows.is_excluded(3));
}

/// A step that added a column a newer report uses is not undone under it.
#[test]
fn a_column_a_newer_report_uses_is_not_undone() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let values: Vec<f64> = (0..20).map(f64::from).collect();
    let args = json!({ "table": id, "edits": [{ "op": "add_column", "name": "Extra", "values": values }] });
    call_tool(&mut s, "edit_data", &args, "added column").unwrap();
    ok(&mut s, "run_form", json!({ "table": id, "analysis": "distribution", "values": { "column": "Extra" } }));
    let step = |s: &Session| ok_state(s, &id);
    let next = step(&s);
    let e = fails(&mut s, "undo", json!({ "table": id }));
    assert!(e.contains("Extra") && e.contains("Close that report"), "{e}");
    assert_eq!(names(&s, &id).last().unwrap(), "Extra");
    assert_eq!(step(&s), next, "the step can still be undone later");
    ok(&mut s, "close_report", json!({ "table": id, "report": 0 }));
    s.phone_edits.undo.pop();
    ok(&mut s, "undo", json!({ "table": id }));
    assert!(!names(&s, &id).contains(&"Extra".to_owned()));
}

fn ok_state(session: &Session, id: &str) -> Value {
    super::state(session, id)["undo"].clone()
}

use serde_json::{Value, json};

use crate::Session;

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    crate::phone::call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn fails(session: &mut Session, command: &str, args: Value) -> String {
    crate::phone::call(session, command, &args).expect_err(&format!("{command} {args} should fail")).to_string()
}

fn pasted(session: &mut Session, text: &str) -> String {
    let opened = ok(session, "table_from_text", json!({ "text": text }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn cell(session: &Session, id: &str, row: usize, column: usize) -> String {
    session.document(id).unwrap().project.table.column(column).unwrap().cell_text(row)
}

fn names(session: &Session, id: &str) -> Vec<String> {
    session.document(id).unwrap().project.table.columns().iter().map(|c| c.name.clone()).collect()
}

const SMALL: &str = "Name\tDose\tResponse\nAlpha\t1\t2.5\nbeta\t2\t3.1\nGamma\t3\t4\nalpha\t4\t5.5\n";

/// Copy gives tab-separated text (with names on request); cut clears the
/// block as one step; paste writes a block at a cell, adding rows at the
/// end, and undoes as one step.
#[test]
fn copy_cut_and_paste() {
    let mut s = Session::default();
    let id = pasted(&mut s, SMALL);
    let copied = ok(&mut s, "copy_cells", json!({ "table": id, "rows": [1, 0], "columns": [2, 1], "names": true }));
    assert_eq!(copied["text"], "Dose\tResponse\n1\t2.5\n2\t3.1\n");

    let cut = ok(&mut s, "cut_cells", json!({ "table": id, "rows": [0], "columns": [1, 2] }));
    assert_eq!(cut["text"], "1\t2.5\n");
    assert_eq!(cell(&s, &id, 0, 1), "");
    assert_eq!(cut["state"]["undo"], "clear 2 cells");

    let p = ok(&mut s, "paste_cells", json!({ "table": id, "row": 3, "column": 1, "text": "7\t8\n9\t10\n" }));
    assert_eq!(p["size"], json!([2, 2]));
    assert!(p["message"].as_str().unwrap().contains("added 1 row"), "{p}");
    assert_eq!(cell(&s, &id, 4, 2), "10");
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(s.document(&id).unwrap().project.table.n_rows(), 4);
    assert_eq!(cell(&s, &id, 3, 1), "4");

    let wrong = fails(&mut s, "paste_cells", json!({ "table": id, "row": 0, "column": 1, "text": "abc" }));
    assert!(!wrong.is_empty());
}

/// Clear and fill down act on the whole block as one undoable step; fill
/// down copies the top row into the rest.
#[test]
fn clear_and_fill_down() {
    let mut s = Session::default();
    let id = pasted(&mut s, SMALL);
    let filled = ok(&mut s, "fill_down", json!({ "table": id, "rows": [3, 1, 2], "columns": [1, 2] }));
    assert_eq!(filled["state"]["undo"], "fill down 4 cells");
    assert_eq!((cell(&s, &id, 2, 1), cell(&s, &id, 3, 2)), ("2".into(), "3.1".into()));
    assert_eq!(cell(&s, &id, 0, 1), "1");
    ok(&mut s, "clear_cells", json!({ "table": id, "rows": [0, 1], "columns": [0] }));
    assert_eq!(cell(&s, &id, 1, 0), "");
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(cell(&s, &id, 1, 0), "beta");
    assert!(fails(&mut s, "clear_cells", json!({ "table": id, "rows": [], "columns": [0] })).contains("name the rows"));
}

/// Find steps through matching cells across and then down, wrapping, and
/// lists every matching row; replace changes one cell or every match in
/// the chosen columns and counts cells that cannot take the new text.
#[test]
fn find_and_replace() {
    let mut s = Session::default();
    let id = pasted(&mut s, SMALL);
    let first = ok(&mut s, "find_cell", json!({ "table": id, "text": "alpha" }));
    assert_eq!(first["cell"], json!([0, 0]));
    assert_eq!(first["rows"], json!([0, 3]));
    let next = ok(&mut s, "find_cell", json!({ "table": id, "text": "alpha", "from": [0, 0] }));
    assert_eq!(next["cell"], json!([3, 0]));
    let wrapped = ok(&mut s, "find_cell", json!({ "table": id, "text": "alpha", "from": [3, 0] }));
    assert_eq!(wrapped["cell"], json!([0, 0]));
    let exact = ok(&mut s, "find_cell", json!({ "table": id, "text": "alpha", "match_case": true }));
    assert_eq!(exact["rows"], json!([3]));
    let in_numbers = ok(&mut s, "find_cell", json!({ "table": id, "text": "alpha", "columns": [1, 2] }));
    assert_eq!(in_numbers["cell"], Value::Null);

    let one = ok(&mut s, "replace_cells", json!({ "table": id, "text": "alpha", "with": "Delta", "cell": [3, 0] }));
    assert_eq!((one["changed"].as_u64(), cell(&s, &id, 0, 0)), (Some(1), "Alpha".into()));
    assert_eq!(cell(&s, &id, 3, 0), "Delta");
    let all = ok(&mut s, "replace_cells", json!({ "table": id, "text": "5", "with": "x" }));
    assert_eq!(all["changed"], 0);
    assert_eq!(all["skipped"], 2);
    let numbers = ok(&mut s, "replace_cells", json!({ "table": id, "text": ".5", "with": ".25", "columns": [2] }));
    assert_eq!(numbers["changed"], 2);
    assert_eq!(cell(&s, &id, 0, 2), "2.25");
}

/// Several columns are added (numbered from a name) and deleted as one
/// step each.
#[test]
fn several_columns_at_once() {
    let mut s = Session::default();
    let id = pasted(&mut s, SMALL);
    let added = ok(&mut s, "insert_column", json!({ "table": id, "at": 1, "count": 2, "name": "Rep", "kind": "text" }));
    assert_eq!(added["column"], 1);
    assert_eq!(names(&s, &id), ["Name", "Rep 1", "Rep 2", "Dose", "Response"]);
    let gone = ok(&mut s, "delete_columns", json!({ "table": id, "columns": [4, 1, 2] }));
    assert_eq!(gone["state"]["undo"], "delete 3 columns");
    assert_eq!(names(&s, &id), ["Name", "Dose"]);
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(names(&s, &id).len(), 5);
}

/// A date column's decimals and offset change how it is shown; swap day
/// and month fixes dates read the wrong way round; other columns refuse.
#[test]
fn date_display_options() {
    let mut s = Session::default();
    let id = pasted(&mut s, "When\tN\n2026-03-04 10:00:00\t1\n2026-05-06 23:30:00\t2\n");
    let col = ok(&mut s, "column", json!({ "table": id, "column": 0 }));
    assert_eq!(col["kind"], "datetime", "{col}");
    assert_eq!(col["display"], json!({ "digits": 0, "offset": 0 }));
    ok(&mut s, "date_display", json!({ "table": id, "column": 0, "offset": 60, "digits": 1 }));
    assert_eq!(cell(&s, &id, 1, 0), "2026-05-07 00:30:00.0");
    assert_eq!(ok(&mut s, "column", json!({ "table": id, "column": 0 }))["display"]["offset"], 60);
    ok(&mut s, "date_display", json!({ "table": id, "column": 0, "offset": 0, "digits": 0 }));
    let swapped = ok(&mut s, "swap_day_month", json!({ "table": id, "column": 0 }));
    assert_eq!(swapped["lost"], 0);
    assert!(cell(&s, &id, 0, 0).starts_with("2026-04-03"));
    assert!(fails(&mut s, "date_display", json!({ "table": id, "column": 1, "digits": 2 })).contains("dates"));
    assert_eq!(ok(&mut s, "column", json!({ "table": id, "column": 1 }))["display"], Value::Null);
}

/// Heading charts describe each column, and a bar gives its rows.
#[test]
fn heading_charts_and_their_rows() {
    let mut s = Session::default();
    let id = pasted(&mut s, SMALL);
    let charts = ok(&mut s, "heading_charts", json!({ "table": id }));
    let charts = charts["charts"].as_array().unwrap();
    assert_eq!(charts.len(), 3);
    assert_eq!(charts[0]["kind"], "levels");
    assert_eq!(charts[2]["kind"], "histogram");
    let bars: u64 = charts[2]["bars"].as_array().unwrap().iter().filter_map(Value::as_u64).sum();
    assert_eq!(bars, 4);
    let first = ok(&mut s, "heading_rows", json!({ "table": id, "column": 2, "bar": 0 }));
    assert_eq!(first["rows"], json!([0]));
}

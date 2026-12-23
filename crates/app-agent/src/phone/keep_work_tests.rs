//! Nothing a person does on the iPhone is lost: what counts as unsaved,
//! Save, Save as, autosave copies and Undo across a project's tables, run
//! in the order the app runs them.

use app_model::project::ProjectFile;

use crate::phone::tests::save_as;
use super::*;
use app_model::project::load_project_file_noting;

const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";
const RESISTIVITY: &str = "Silicon resistivity (NIST) — one-way ANOVA";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

/// A folder of the test's own, removed when it ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("anovacraft-keep-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).display().to_string()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn read(path: &str) -> ProjectFile {
    load_project_file_noting(&std::fs::read_to_string(path).unwrap()).unwrap().0
}

/// A project file at `path` of two samples, a script and a notebook.
fn two_tables(path: &str) {
    let mut s = Session::default();
    let tables: Vec<Value> = [PLANTS, RESISTIVITY]
        .iter()
        .map(|n| ok(&mut s, "open_sample", json!({ "name": n }))["tables"][0]["id"].clone())
        .collect();
    save_as(&mut s, &json!({ "path": path, "tables": tables }));
    keep_script(&mut s, path, "First");
}

fn keep_script(s: &mut Session, path: &str, name: &str) {
    ok(s, "keep_script", json!({ "path": path, "name": name, "source": "let t = current_table();" }));
    let notebook = json!({ "name": name, "cells": [] });
    ok(s, "save_notebook", json!({ "path": path, "notebook": notebook }));
}

/// Open the project at `path` as the app does: its tables and its key.
fn open(s: &mut Session, path: &str) -> (Vec<String>, String) {
    let opened = ok(s, "open", json!({ "path": path }));
    let ids: Vec<String> =
        opened["tables"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    let attached = ok(s, "project_attach", json!({ "tables": ids, "path": path }));
    assert_eq!(attached["info"]["changed"], false);
    (ids, attached["project"].as_str().unwrap().to_owned())
}

fn changed(s: &mut Session, key: &str) -> bool {
    ok(s, "project", json!({ "project": key }))["changed"].as_bool().unwrap()
}

fn tables(s: &mut Session, key: &str) -> Vec<String> {
    ok(s, "project", json!({ "project": key }))["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap().to_owned())
        .collect()
}

/// A table made from `from` by the Data menu, added to project `key` as the
/// app does.
fn make_table(s: &mut Session, key: &str, from: &str) -> String {
    let run = ok(
        s,
        "run_data",
        json!({ "table": from, "operation": "sort", "values": {
            "keys": [{ "column": "Height", "descending": true }], "new_table": true } }),
    );
    assert_eq!(run["created"], true, "{run}");
    let new = run["table"]["id"].as_str().unwrap().to_owned();
    ok(s, "add_tables", json!({ "project": key, "tables": [new] }));
    new
}

/// Everything changed on the phone is in the file after Save, and comes
/// back when the project is closed and opened again.
#[test]
fn a_saved_project_reopens_as_it_was() {
    let dir = Folder::new("reopen");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    ok(&mut s, "edit_cell", json!({ "table": ids[0], "row": 0, "column": 1, "text": "12.5" }));
    ok(&mut s, "row_action", json!({ "table": ids[1], "action": "color_by", "column": "Instrument" }));
    ok(
        &mut s,
        "run_form",
        json!({ "table": ids[1], "analysis": "distribution", "values": { "column": "Resistivity" } }),
    );
    ok(&mut s, "set_notes", json!({ "project": key, "text": "Checked" }));
    let board = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "Summary" }));
    ok(
        &mut s,
        "dashboard_edit",
        json!({ "project": key, "dashboard": board["id"], "edit": { "op": "add_report", "table": ids[1], "report": 0 } }),
    );
    let made = make_table(&mut s, &key, &ids[0]);
    keep_script(&mut s, &path, "Second");
    assert!(changed(&mut s, &key));
    ok(&mut s, "save_project", json!({ "project": key }));
    assert!(!changed(&mut s, &key));
    let state = |s: &mut Session, id: &str| {
        let styles = ok(s, "row_styles", json!({ "table": id }));
        let p = &s.document(id).unwrap().project;
        (p.table.clone(), p.reports.clone(), styles)
    };
    let held: Vec<_> = [&ids[0], &ids[1], &made].iter().map(|id| state(&mut s, id)).collect();
    ok(&mut s, "detach_project", json!({ "project": key }));
    ok(&mut s, "close", json!({ "tables": [ids[0], ids[1], made] }));

    let (ids, key) = open(&mut s, &path);
    let back: Vec<_> = ids.iter().map(|id| state(&mut s, id)).collect();
    assert_eq!(back.len(), 3);
    assert!(held == back, "the tables, reports or row states differ");
    let info = ok(&mut s, "project", json!({ "project": key }));
    assert_eq!(info["notes"], "Checked");
    assert_eq!(info["dashboards"][0]["tiles"], 1);
    let file = read(&path);
    assert_eq!(file.scripts.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["First", "Second"]);
    assert_eq!(file.notebooks.len(), 2);
    assert!(file.tables[2].lineage.is_some());
}

/// A changed setting, a new graph look and a removed report are unsaved
/// work, though the data did not change.
#[test]
fn changes_to_reports_are_unsaved_work() {
    let dir = Folder::new("reports");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    let options = ok(&mut s, "report_options", json!({ "table": ids[0], "report": 0 }));
    let switch = &options["switches"][0];
    let on = switch["on"].as_bool().unwrap();
    ok(
        &mut s,
        "set_report_option",
        json!({ "table": ids[0], "report": 0, "key": switch["key"], "on": !on }),
    );
    assert!(changed(&mut s, &key), "a report's option");
    ok(&mut s, "save_project", json!({ "project": key }));
    assert!(!changed(&mut s, &key));
    ok(&mut s, "close_report", json!({ "table": ids[0], "report": 0 }));
    assert!(changed(&mut s, &key), "a removed report");
}

/// Save as counts nothing as saved until the file is placed, then moves the
/// project to it with the scripts and notebooks its old file kept.
#[test]
fn save_as_waits_for_the_file_and_keeps_scripts() {
    let dir = Folder::new("save-as");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    keep_script(&mut s, &path, "Second");
    ok(&mut s, "edit_cell", json!({ "table": ids[0], "row": 0, "column": 1, "text": "12.5" }));
    // Made and then cancelled in the file exporter.
    let copy = dir.file("copy.acraft");
    ok(&mut s, "project_copy", json!({ "project": key, "path": copy }));
    let info = ok(&mut s, "project", json!({ "project": key }));
    assert_eq!((info["changed"].as_bool(), info["path"].as_str()), (Some(true), Some(path.as_str())));
    // Made and placed; an edit made since is still unsaved.
    ok(&mut s, "project_copy", json!({ "project": key, "path": copy }));
    ok(&mut s, "edit_cell", json!({ "table": ids[1], "row": 0, "column": 1, "text": "196" }));
    let info = ok(&mut s, "project_placed", json!({ "project": key, "path": copy }));
    assert_eq!(info["path"].as_str(), Some(copy.as_str()));
    assert_eq!(info["changed"], true);
    assert_eq!(ok(&mut s, "edit_state", json!({ "table": ids[0] }))["state"]["changed"], false);
    ok(&mut s, "save_project", json!({ "project": key }));
    assert!(!changed(&mut s, &key));
    for file in [read(&path), read(&copy)] {
        assert_eq!(file.scripts.len(), 2);
        assert_eq!(file.notebooks.len(), 2);
    }
    // A script kept from now on goes to the new file and stays there.
    keep_script(&mut s, &copy, "Third");
    ok(&mut s, "save_project", json!({ "project": key }));
    assert_eq!((read(&path).scripts.len(), read(&copy).scripts.len()), (2, 3));
}

/// Undo of a new table takes it out of its project, so the project still
/// saves, and Redo puts it back where it stood with the reports run on it.
#[test]
fn undoing_a_new_table_leaves_a_project_that_saves() {
    let dir = Folder::new("undo");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    let made = make_table(&mut s, &key, &ids[0]);
    ok(&mut s, "run_form", json!({ "table": made, "analysis": "distribution", "values": { "column": "Height" } }));
    let reports = s.document(&made).unwrap().project.reports.clone();
    let undone = ok(&mut s, "undo", json!({ "table": made }));
    assert_eq!(undone["closed"], json!([made]));
    assert_eq!(tables(&mut s, &key), ids);
    ok(&mut s, "save_project", json!({ "project": key }));
    let redone = ok(&mut s, "redo", json!({ "table": ids[0] }));
    assert_eq!(redone["tables"], json!([made]));
    assert_eq!(tables(&mut s, &key), [ids[0].clone(), ids[1].clone(), made.clone()]);
    assert_eq!(s.document(&made).unwrap().project.reports, reports);
    ok(&mut s, "save_project", json!({ "project": key }));
    assert_eq!(read(&path).tables.len(), 3);

    // Undone after a save, it leaves the project with something to save.
    ok(&mut s, "undo", json!({ "table": ids[0] }));
    assert_eq!(ok(&mut s, "project", json!({ "project": key }))["changed"], true);
    ok(&mut s, "redo", json!({ "table": ids[0] }));

    // Not while a dashboard shows it, which would be left with nothing.
    let board = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "Summary" }));
    ok(
        &mut s,
        "dashboard_edit",
        json!({ "project": key, "dashboard": board["id"], "edit": { "op": "add_report", "table": made, "report": 0 } }),
    );
    let refused = call(&mut s, "undo", &json!({ "table": ids[0] })).unwrap_err().to_string();
    assert!(refused.contains("dashboard"), "{refused}");
    assert_eq!(tables(&mut s, &key).len(), 3);
}

/// Steps on a table removed from the project do not stand in the way of
/// undoing the steps before them, nor open the table again.
#[test]
fn undo_passes_over_a_removed_table() {
    let dir = Folder::new("remove");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    let before = s.document(&ids[0]).unwrap().project.table.clone();
    ok(&mut s, "edit_cell", json!({ "table": ids[0], "row": 0, "column": 1, "text": "12.5" }));
    ok(&mut s, "edit_cell", json!({ "table": ids[1], "row": 0, "column": 1, "text": "196" }));
    ok(&mut s, "remove_table", json!({ "project": key, "table": ids[1] }));
    ok(&mut s, "undo", json!({ "table": ids[0] }));
    assert_eq!(s.document(&ids[0]).unwrap().project.table, before);
    assert!(call(&mut s, "undo", &json!({ "table": ids[0] })).is_err());
    assert!(s.document(&ids[1]).is_none());
}

/// Autosave writes a copy again only when it would hold something new.
#[test]
fn autosave_writes_only_what_changed() {
    let dir = Folder::new("autosave");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, key) = open(&mut s, &path);
    let copy = dir.file("auto.acraft");
    let args = json!({ "project": key, "path": copy });
    // The copy's text is replaced to see whether it is written again.
    let rewritten = |s: &mut Session, what: &str, expected: bool| {
        std::fs::write(&copy, "same").unwrap();
        ok(s, "autosave_project", args.clone());
        assert_eq!(std::fs::read_to_string(&copy).unwrap() != "same", expected, "{what}");
    };
    rewritten(&mut s, "first", true);
    rewritten(&mut s, "nothing changed", false);
    ok(&mut s, "edit_cell", json!({ "table": ids[0], "row": 0, "column": 1, "text": "12.5" }));
    rewritten(&mut s, "a cell", true);
    ok(&mut s, "close_report", json!({ "table": ids[1], "report": 0 }));
    rewritten(&mut s, "a report", true);
    ok(&mut s, "set_notes", json!({ "project": key, "text": "Checked" }));
    rewritten(&mut s, "the notes", true);
    keep_script(&mut s, &path, "Second");
    rewritten(&mut s, "a script in the project's file", true);
    ok(&mut s, "rename_table", json!({ "table": ids[0], "name": "Renamed" }));
    rewritten(&mut s, "a table's name", true);
    rewritten(&mut s, "nothing since", false);
    std::fs::remove_file(&copy).unwrap();
    ok(&mut s, "autosave_project", args.clone());
    assert!(std::path::Path::new(&copy).exists(), "a copy that went missing");
}

/// Undo of a saved graph takes back the graph alone: rows excluded and
/// options changed since stay, through Redo too.
#[test]
fn undoing_a_saved_graph_keeps_what_was_done_since() {
    let mut s = Session::default();
    let id = ok(&mut s, "open_sample", json!({ "name": PLANTS }))["tables"][0]["id"].as_str().unwrap().to_owned();
    let had = s.document(&id).unwrap().project.reports.len();
    let mut graph = ok(&mut s, "graph_new", json!({ "table": id }));
    let edit = json!({ "op": "assign", "role": "x", "column": "Height" });
    graph = ok(&mut s, "graph_edit", json!({ "table": id, "spec": graph["spec"], "edit": edit }));
    ok(&mut s, "graph_save", json!({ "table": id, "spec": graph["spec"] }));
    assert_eq!(s.phone_added.get(&id), Some(&1));
    ok(&mut s, "set_rows", json!({ "table": id, "action": "select", "rows": [1, 3] }));
    ok(&mut s, "set_rows", json!({ "table": id, "action": "exclude" }));
    let switch = ok(&mut s, "report_options", json!({ "table": id, "report": 1 }))["switches"][0].clone();
    let set = json!({ "table": id, "report": 1, "key": switch["key"], "on": switch["on"] == false });
    ok(&mut s, "set_report_option", set);
    let after = s.document(&id).unwrap().project.clone();
    ok(&mut s, "undo", json!({ "table": id }));
    let now = &s.document(&id).unwrap().project;
    assert_eq!(now.reports.len(), had);
    assert_eq!(now.reports, after.reports[1..]);
    assert!(now.rows.is_excluded(1) && now.rows.is_excluded(3));
    assert_eq!(s.phone_added.get(&id), None);
    ok(&mut s, "redo", json!({ "table": id }));
    assert_eq!(s.document(&id).unwrap().project.reports, after.reports);
    assert!(s.document(&id).unwrap().project.rows.is_excluded(1));
    assert_eq!(s.phone_added.get(&id), Some(&1));
}

/// Renaming a table counts as unsaved, as any other edit does, and Undo
/// back to the saved name counts as unchanged again.
#[test]
fn a_renamed_table_is_unsaved() {
    let dir = Folder::new("rename");
    let path = dir.file("study.acraft");
    two_tables(&path);
    let mut s = Session::default();
    let (ids, _) = open(&mut s, &path);
    let changed = |s: &mut Session| ok(s, "edit_state", json!({ "table": ids[0] }))["state"]["changed"].clone();
    assert_eq!(changed(&mut s), false);
    ok(&mut s, "rename_table", json!({ "table": ids[0], "name": "Renamed" }));
    assert_eq!(changed(&mut s), true);
    ok(&mut s, "undo", json!({ "table": ids[0] }));
    assert_eq!(changed(&mut s), false);
}

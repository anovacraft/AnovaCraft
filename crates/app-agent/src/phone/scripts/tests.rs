use serde_json::{Value, json};

use crate::phone::tests::save_as;
use super::super::call;
use crate::{Policy, Session};

const SLEEP: &str = "Sleep drug trial (1908) — paired t, two-group tests, power";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

/// Poll run `run` until it has finished; every printed line is gathered into
/// the final reply's `lines`.
pub(in crate::phone) fn wait(session: &mut Session, run: u64) -> Value {
    let mut lines = Vec::new();
    for _ in 0..6000 {
        let mut reply = ok(session, "script_poll", json!({ "run": run }));
        lines.extend(reply["lines"].as_array().cloned().unwrap_or_default());
        if reply["done"] == true {
            reply["lines"] = Value::Array(lines);
            return reply;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("run {run} did not finish");
}

fn sample(session: &mut Session) -> String {
    ok(session, "open_sample", json!({ "name": SLEEP }))["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn run_script(session: &mut Session, table: &str, source: &str) -> Value {
    let run = ok(session, "script_start", json!({ "source": source, "table": table }))["run"].as_u64().unwrap();
    wait(session, run)
}

/// A script prints, changes the current table (one undoable step), adds a
/// report and opens a new table; the reply says so.
#[test]
fn script_runs_on_the_current_table() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let reports = session.documents()[0].project.reports.len();
    let done = run_script(
        &mut session,
        &t,
        r#"let t = current_table();
print("rows " + t.rows());
t.set_formula("Twice", "2 * col(\"Extra sleep (h)\")");
t.analyze("distribution", #{ column: "Twice" });
let s = t.summarize(#{ columns: ["Twice"], statistics: ["mean"] });
s.show();"#,
    );
    assert!(done["error"].is_null(), "{done}");
    assert_eq!(done["lines"][0], "rows 20");
    assert_eq!(done["changed"][0]["id"], t.as_str());
    assert_eq!(done["new_tables"].as_array().unwrap().len(), 1);
    let doc = &session.documents()[0].project;
    assert!(doc.table.find("Twice").is_some());
    assert_eq!(doc.reports.len(), reports + 1);
    assert_eq!(done["changed"][0]["added"], 1);
    assert!(done["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("new table")), "{done}");
    // The script is one change for undo.
    ok(&mut session, "undo", json!({ "table": t }));
    assert!(session.documents()[0].project.table.find("Twice").is_none());
}

/// An error names its line; what ran before it is kept; stopping works.
#[test]
fn errors_and_stopping() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let done = run_script(
        &mut session,
        &t,
        "let t = current_table();\nt.exclude_rows([0, 1]);\nprint(\"a\");\nno_such_function();\n",
    );
    assert_eq!(done["error"]["line"], 4, "{done}");
    assert_eq!(done["lines"][0], "a");
    assert!(session.documents()[0].project.rows.is_excluded(0));

    let run = ok(&mut session, "script_start", json!({ "source": "let i = 0; loop { i += 1; }", "table": t }))["run"]
        .as_u64()
        .unwrap();
    ok(&mut session, "script_stop", json!({ "run": run }));
    let done = wait(&mut session, run);
    assert_eq!(done["error"]["stopped"], true, "{done}");
}

/// A table edited while a script ran keeps its edits; the script's version
/// opens as a new table.
#[test]
fn table_edited_meanwhile_is_left_alone() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let run = ok(
        &mut session,
        "script_start",
        json!({ "source": "let i = 0; while i < 200000 { i += 1; } current_table().exclude_rows([3]);", "table": t }),
    )["run"]
        .as_u64()
        .unwrap();
    ok(
        &mut session,
        "run_form",
        json!({ "table": t, "analysis": "distribution", "values": { "column": "Extra sleep (h)" } }),
    );
    let done = wait(&mut session, run);
    assert_eq!(done["new_tables"].as_array().unwrap().len(), 1, "{done}");
    assert!(!session.documents()[0].project.rows.is_excluded(3));
}

/// Notebook cells share variables until restarted; outputs come in the
/// notebook's saved form.
#[test]
fn notebook_cells_share_variables() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let cell = |session: &mut Session, source: &str| {
        let run = ok(session, "cell_start", json!({ "notebook": "n1", "source": source, "table": t }))["run"]
            .as_u64()
            .unwrap();
        wait(session, run)
    };
    let one = cell(&mut session, "let x = 21;\nprint(\"hi\");\nx * 2");
    assert_eq!(one["outputs"][0], json!({ "kind": "printed", "text": "hi" }));
    assert_eq!(one["outputs"][1], json!({ "kind": "value", "text": "42" }));
    assert_eq!(one["variables"], json!(["x"]));
    let two = cell(&mut session, "x + 1");
    assert_eq!(two["outputs"][0]["text"], "22");
    let three = cell(&mut session, "current_table()");
    assert_eq!(three["outputs"][0]["kind"], "table");
    let four = cell(&mut session, "current_table().analyze(\"distribution\", #{ column: \"Extra sleep (h)\" });");
    assert!(four["outputs"].as_array().unwrap().iter().any(|o| o["kind"] == "report"), "{four}");
    ok(&mut session, "notebook_restart", json!({ "notebook": "n1" }));
    let five = cell(&mut session, "x");
    assert_eq!(five["outputs"][0]["kind"], "error", "{five}");
}

/// Scripts and notebooks kept in a project file are listed, added, replaced
/// and removed without touching the rest of the file.
#[test]
fn scripts_and_notebooks_kept_in_projects() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let dir = std::env::temp_dir().join(format!("anovacraft-phone-scripts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("p.acraft");
    let path_text = path.display().to_string();
    save_as(&mut session, &json!({ "path": path_text, "tables": [t] }));
    let before = std::fs::read_to_string(&path).unwrap();

    ok(
        &mut session,
        "keep_script",
        json!({ "path": path_text, "name": "Flag", "source": "print(1);", "run_on_open": true }),
    );
    ok(&mut session, "keep_script", json!({ "path": path_text, "name": "Flag", "source": "print(2);" }));
    let notebook = json!({ "name": "Notes", "cells": [
        { "kind": "text", "source": "# Notes" },
        { "kind": "code", "source": "1 + 1", "run": 1, "outputs": [{ "kind": "value", "text": "2" }] } ] });
    ok(&mut session, "save_notebook", json!({ "path": path_text, "notebook": notebook }));
    let listed = ok(&mut session, "project_scripts", json!({ "path": path_text }));
    assert_eq!(listed["scripts"], json!([{ "name": "Flag", "source": "print(2);", "run_on_open": false }]));
    assert_eq!(listed["notebooks"][0], notebook);

    let mut renamed = notebook.clone();
    renamed["name"] = json!("Renamed");
    ok(&mut session, "save_notebook", json!({ "path": path_text, "notebook": renamed, "old_name": "Notes" }));
    let script = ok(&mut session, "notebook_as_script", json!({ "notebook": renamed }));
    assert_eq!(script["script"], "// # Notes\n\n1 + 1;\n");

    ok(&mut session, "remove_script", json!({ "path": path_text, "name": "Flag" }));
    ok(&mut session, "remove_notebook", json!({ "path": path_text, "name": "Renamed" }));
    let listed = ok(&mut session, "project_scripts", json!({ "path": path_text }));
    assert_eq!(listed["scripts"], json!([]));
    assert_eq!(listed["notebooks"], json!([]));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn function_list_has_signatures() {
    let list = ok(&mut Session::new(Policy::default()), "script_functions", json!({}));
    let analyze = list["functions"].as_array().unwrap().iter().find(|f| f["name"] == "analyze").unwrap();
    assert!(analyze["signatures"][0].as_str().unwrap().starts_with("analyze("));
}

/// A project open on the phone lists the scripts and notebooks just written
/// to its file, and its folders follow a notebook's new name and removal.
#[test]
fn an_open_project_follows_its_file() {
    let mut session = Session::new(Policy::default());
    let t = sample(&mut session);
    let path = std::env::temp_dir().join(format!("anovacraft-phone-open-{}.acraft", std::process::id()));
    let file = path.display().to_string();
    let key = ok(&mut session, "project_attach", json!({ "tables": [t] }))["project"].as_str().unwrap().to_owned();
    ok(&mut session, "save_project", json!({ "project": key, "path": file }));
    let notebook = json!({ "name": "Notes", "cells": [{ "kind": "text", "source": "# Notes" }] });
    ok(&mut session, "save_notebook", json!({ "path": file, "notebook": notebook }));
    ok(&mut session, "keep_script", json!({ "path": file, "name": "Flag", "source": "print(2);" }));
    assert_eq!(session.phone_projects[&key].shell.scripts.len(), 1);
    ok(&mut session, "folder_edit", json!({ "project": key, "op": "new", "name": "Work" }));
    let tree = ok(&mut session, "project_folders", json!({ "project": key }));
    let item = tree["loose"].as_array().unwrap().iter().find(|i| i["kind"] == "notebook").expect("listed").clone();
    ok(&mut session, "folder_edit", json!({ "project": key, "op": "move_item", "item": item["key"], "to": [0] }));

    let mut renamed = notebook.clone();
    renamed["name"] = json!("Renamed");
    ok(&mut session, "save_notebook", json!({ "path": file, "notebook": renamed, "old_name": "Notes" }));
    let tree = ok(&mut session, "project_folders", json!({ "project": key }));
    assert_eq!(tree["folders"][0]["items"][0]["label"], "Renamed", "{tree}");
    ok(&mut session, "remove_notebook", json!({ "path": file, "name": "Renamed" }));
    ok(&mut session, "remove_script", json!({ "path": file, "name": "Flag" }));
    let tree = ok(&mut session, "project_folders", json!({ "project": key }));
    assert_eq!(tree["folders"][0]["items"], json!([]), "{tree}");
    let shell = &session.phone_projects[&key].shell;
    assert!(shell.notebooks.is_empty() && shell.scripts.is_empty());
    let _ = std::fs::remove_file(path);
}

/// A panic while a script or notebook cell runs ends that run with an error
/// (the Scripts tab waited for good, and no later script could be sent).
#[test]
fn a_panicking_job_ends_with_an_error() {
    let caught = super::guarded(|| panic!("an analysis failed"));
    assert!(caught.is_none());
    let finished = super::panicked();
    assert!(finished.result.unwrap_err().message.contains("internal error"));
    let fine = super::guarded(super::panicked);
    assert!(fine.is_some());
}

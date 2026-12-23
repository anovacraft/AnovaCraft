//! End-to-end checks of the tools through a session.

use serde_json::{Value, json};

use super::Session;
use crate::{AgentError, Policy};

fn temp_folder(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anovacraft-agent-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn session_with(folder: &std::path::Path) -> Session {
    Session::new(Policy { folders: vec![folder.to_path_buf()], allow_scripts: false })
}

#[test]
fn an_analysis_run_by_a_tool_matches_the_engine() {
    let mut s = Session::new(Policy::default());
    let opened = s.call("open_sample", &json!({ "name": "Norris" })).unwrap();
    assert!(opened.text.contains("t1"), "{}", opened.text);
    let before = s.documents()[0].project.reports.len();
    let run = s
        .call(
            "run_analysis",
            &json!({ "table": "t1", "analysis": "linear-model", "settings": { "response": "Reading", "predictors": ["Reference"] } }),
        )
        .unwrap();
    assert_eq!(s.documents()[0].project.reports.len(), before + 1);
    assert_eq!(run.data["report"], 0);
    // The slope through the tool equals the slope the engine computes for the same request.
    let section = s.call("get_report", &json!({ "report": 0, "section": "Parameter Estimates" })).unwrap();
    let rows = section.data["data"].as_array().unwrap();
    let slope = rows.iter().find(|r| r["Term"] == "Reference").unwrap();
    let doc = &s.documents()[0].project;
    let computed = app_model::run_report(&doc.reports[0], &doc.table, &doc.rows).unwrap();
    let report = stat_script::Report::detached(computed, &doc.table, &doc.rows);
    let direct = crate::read::to_value(&report.section_json("Parameter Estimates").unwrap());
    let direct_slope = direct.as_array().unwrap().iter().find(|r| r["Term"] == "Reference").unwrap().clone();
    assert_eq!(slope, &direct_slope);
    // NIST certified slope for Norris: 1.00211681802045. Report tables hold
    // the numbers as displayed, so they agree to the shown digits.
    let estimate = slope["Estimate"].as_f64().unwrap();
    assert!((estimate - 1.002_116_818_020_45).abs() < 5e-6, "{estimate}");
    // The session's script repeats the steps.
    let script = s.call("get_script", &json!({})).unwrap();
    let text = script.data["script"].as_str().unwrap();
    assert!(text.contains("open_sample(\"Norris\")") && text.contains(".analyze("), "{text}");
}

#[test]
fn describing_reading_and_summarizing_a_table() {
    let mut s = Session::new(Policy::default());
    s.call("import_text", &json!({ "name": "Shop", "text": "Group,Score\nA,1\nA,3\nB,5\nB,\n" })).unwrap();
    let d = s.call("describe_table", &json!({})).unwrap();
    let cols = d.data["columns"].as_array().unwrap();
    assert_eq!(cols[0]["name"], "Group");
    assert_eq!(cols[0]["n_levels"], 2);
    assert_eq!(cols[1]["missing"], 1);
    assert_eq!(cols[1]["max"], 5.0);
    let rows = s.call("read_rows", &json!({ "count": 2 })).unwrap();
    assert_eq!(rows.data["rows"].as_array().unwrap().len(), 2);
    assert!(rows.text.contains("2 more rows"));
    let sum = s.call("summarize_columns", &json!({ "columns": ["Score"], "by": ["Group"] })).unwrap();
    let out = sum.data["rows"].as_array().unwrap();
    assert_eq!(out.len(), 2);
    let a = out.iter().find(|r| r["Group"] == "A").unwrap();
    let mean = a.as_object().unwrap().iter().find(|(k, _)| k.to_lowercase().contains("mean")).unwrap().1;
    assert_eq!(mean.as_f64().unwrap(), 2.0);
}

#[test]
fn data_edits_and_row_states_change_the_table() {
    let mut s = Session::new(Policy::default());
    s.call("import_text", &json!({ "name": "D", "text": "x,g\n1,a\n2,b\n3,a\n4,b\n" })).unwrap();
    s.call(
        "edit_data",
        &json!({ "edits": [
            { "op": "formula", "column": "x2", "formula": "x * 2" },
            { "op": "recode", "column": "g", "map": { "a": "alpha" }, "to": "g2" },
            { "op": "set_cell", "row": 0, "column": "x", "value": 10 },
            { "op": "rename_column", "column": "g", "to": "group" }
        ] }),
    )
    .unwrap();
    let t = &s.documents()[0].project.table;
    let x2 = t.columns()[t.find("x2").unwrap()].as_numeric().unwrap().to_vec();
    assert_eq!(x2, vec![20.0, 4.0, 6.0, 8.0]);
    let g2 = t.find("g2").unwrap();
    assert_eq!(t.columns()[g2].cell_text(0), "alpha");
    assert_eq!(t.columns()[g2].cell_text(1), "b");
    assert!(t.find("group").is_some());
    let r = s
        .call("set_row_states", &json!({ "action": "exclude", "where": [{ "column": "group", "levels": ["b"] }] }))
        .unwrap();
    assert_eq!(r.data["rows"], json!([1, 3]));
    assert_eq!(r.data["excluded"], 2);
    let sel = s.call("set_row_states", &json!({ "action": "select", "where": [{ "column": "x", "min": 3 }] })).unwrap();
    assert_eq!(sel.data["rows"], json!([0, 2, 3]));
    let bad = s.call("edit_data", &json!({ "edits": [{ "op": "explode" }] }));
    assert!(matches!(bad, Err(AgentError::InvalidArguments(_))));
}

#[test]
fn columns_change_type_and_date_display_in_place() {
    let mut s = Session::new(Policy::default());
    s.call("import_text", &json!({ "name": "Y", "text": "Year,When,Code\n1947,03/04/2026,1\n2001,05/06/2026,2\n" })).unwrap();
    // A column of years becomes dates on 1 January, in place.
    s.call(
        "edit_data",
        &json!({ "edits": [
            { "op": "set_type", "column": "Year", "type": "date", "numbers_are": "years" },
            { "op": "value_labels", "column": "Code", "labels": { "1": "Treated", "2": "Control" } },
            { "op": "formula", "column": "Twice", "formula": "Code * 2" },
            { "op": "clear_formula", "column": "Twice" }
        ] }),
    )
    .unwrap();
    let t = &s.documents()[0].project.table;
    let year = &t.columns()[t.find("Year").unwrap()];
    assert_eq!(year.cell_text(0), "1947-01-01");
    assert_eq!(year.cell_text(1), "2001-01-01");
    assert_eq!(t.columns()[t.find("Code").unwrap()].level_text(0), "Treated");
    assert!(t.columns()[t.find("Twice").unwrap()].formula.is_none());
    let d = s.call("describe_table", &json!({})).unwrap();
    assert_eq!(d.data["columns"][0]["type"], "date");
    // Date display: shown with seconds and a UTC offset, then back to plain numbers.
    s.call(
        "edit_data",
        &json!({ "edits": [{ "op": "set_type", "column": "Year", "type": "datetime", "offset_minutes": 60 }] }),
    )
    .unwrap();
    let t = &s.documents()[0].project.table;
    assert_eq!(t.columns()[t.find("Year").unwrap()].cell_text(0), "1947-01-01 01:00:00");
    // Day-first dates read month first are swapped back.
    let when = t.find("When").unwrap();
    let before = t.columns()[when].cell_text(0);
    s.call("edit_data", &json!({ "edits": [{ "op": "swap_day_month", "column": "When" }] })).unwrap();
    let t = &s.documents()[0].project.table;
    assert_ne!(t.columns()[when].cell_text(0), before);
    s.call("edit_data", &json!({ "edits": [{ "op": "set_type", "column": "Year", "type": "numeric" }] })).unwrap();
    let t = &s.documents()[0].project.table;
    assert!(t.columns()[t.find("Year").unwrap()].temporal().is_none());
    // The recorded script repeats the steps.
    let script = s.call("get_script", &json!({})).unwrap();
    assert!(script.data["script"].as_str().unwrap().contains(".set_type(\"Year\", \"date\", #{ numbers_are: \"years\" });"));
    let bad = s.call("edit_data", &json!({ "edits": [{ "op": "set_type", "column": "Code", "type": "colour" }] }));
    assert!(bad.is_err());
}

#[test]
fn new_tables_subsets_and_undo() {
    let mut s = Session::new(Policy::default());
    s.call("import_text", &json!({ "name": "Wide", "text": "id,a,b\n1,2,3\n2,4,5\n3,6,7\n" })).unwrap();
    s.call("import_text", &json!({ "name": "Info", "text": "id,site\n1,North\n2,South\n3,North\n" })).unwrap();
    // Stack the wide table into a long one, listed as a new table.
    let made = s
        .call("make_table", &json!({ "table": "Wide", "operation": "stack", "settings": { "columns": ["a", "b"], "label": "Which", "value": "Value" } }))
        .unwrap();
    assert_eq!(made.data["rows"], 6, "{}", made.text);
    assert!(made.text.contains("t3"), "{}", made.text);
    assert_eq!(s.documents().len(), 3);
    // Join the site names on.
    let joined = s
        .call("make_table", &json!({ "table": "Wide", "operation": "join", "settings": { "keys": ["id"] }, "others": ["Info"] }))
        .unwrap();
    let cols: Vec<&str> = joined.data["columns"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(cols.contains(&"site"), "{cols:?}");
    assert!(s.call("make_table", &json!({ "table": "Wide", "operation": "join" })).is_err(), "join needs others");
    // A summary table by group.
    let summary = s
        .call("make_table", &json!({ "table": "t3", "operation": "summarize", "settings": { "groups": ["Which"], "columns": ["Value"], "statistics": ["n", "mean"] } }))
        .unwrap();
    assert_eq!(summary.data["rows"], 2);
    // Row subsets, colour by column and a formula condition.
    let r = s
        .call("set_row_states", &json!({ "table": "Wide", "action": "save_subset", "name": "Big", "formula": "a > 2 && b < 7" }))
        .unwrap();
    assert_eq!(r.data["rows"], json!([1]));
    s.call("set_row_states", &json!({ "table": "Wide", "action": "use_subset", "name": "Big" })).unwrap();
    let wide = s.documents().iter().find(|d| d.project.table.name() == "Wide").unwrap();
    assert_eq!(wide.project.rows.counts().excluded, 2);
    s.call("set_row_states", &json!({ "table": "Wide", "action": "use_all_rows" })).unwrap();
    s.call("set_row_states", &json!({ "table": "Info", "action": "color_by_column", "column": "site" })).unwrap();
    s.call("set_row_states", &json!({ "table": "Info", "action": "marker", "rows": [0], "marker": "square" })).unwrap();
    // Undo goes back one change at a time.
    let n = s.documents().len();
    s.call("edit_data", &json!({ "table": "Info", "edits": [{ "op": "set_cell", "row": 0, "column": "site", "value": "East" }] })).unwrap();
    let info = |s: &Session| s.documents().iter().find(|d| d.project.table.name() == "Info").unwrap().project.table.columns()[1].cell_text(0);
    assert_eq!(info(&s), "East");
    s.call("undo", &json!({})).unwrap();
    assert_eq!(info(&s), "North");
    assert_eq!(s.documents().len(), n);
    let script = s.call("get_script", &json!({})).unwrap();
    assert!(!script.data["script"].as_str().unwrap().contains("East"));
}

#[test]
fn reports_update_close_and_save_columns() {
    let mut s = Session::new(Policy::default());
    s.call("open_sample", &json!({ "name": "Norris" })).unwrap();
    let n0 = s.documents()[0].project.reports.len();
    s.call(
        "run_analysis",
        &json!({ "analysis": "linear_model", "settings": { "response": "Reading", "predictors": ["Reference"] } }),
    )
    .unwrap();
    let offered = s.call("save_report_columns", &json!({ "report": 0 })).unwrap();
    assert!(offered.text.contains("predicted"), "{}", offered.text);
    s.call("save_report_columns", &json!({ "report": 0, "columns": ["predicted", "residual"] })).unwrap();
    assert_eq!(s.documents()[0].project.table.n_cols(), 4);
    let got = s.call("get_report", &json!({ "report": 0 })).unwrap();
    let mut settings = got.data["settings"].clone();
    settings["options"] = json!({ "show_diagnostics": false });
    s.call("update_report", &json!({ "report": 0, "settings": settings })).unwrap();
    s.call("close_report", &json!({ "report": 0 })).unwrap();
    assert_eq!(s.documents()[0].project.reports.len(), n0);
    let err = s.call(
        "run_analysis",
        &json!({ "analysis": "linear-model", "settings": { "response": "Nope", "predictors": [] } }),
    );
    assert!(matches!(err, Err(AgentError::Failed(m)) if m.contains("Nope")));
}

#[test]
fn designs_are_created_as_new_tables() {
    let mut s = Session::new(Policy::default());
    let d = s
        .call(
            "create_design",
            &json!({ "design": "central-composite", "factors": [{ "name": "Temp", "low": 150, "high": 200 }, { "name": "Time", "low": 10, "high": 30 }], "response": "Yield" }),
        )
        .unwrap();
    assert!(d.data["runs"].as_u64().unwrap() >= 9);
    let t = &s.documents()[0].project.table;
    assert!(t.find("Temp").is_some() && t.find("Yield").is_some());
    let ff = s.call("create_design", &json!({ "design": "full-factorial", "factors": [{ "name": "A" }, { "name": "B" }, { "name": "C" }], "randomize": false })).unwrap();
    assert_eq!(ff.data["runs"], 8);
    let mix = s
        .call(
            "create_design",
            &json!({ "design": "simplex-centroid", "factors": [{ "name": "P" }, { "name": "Q" }, { "name": "R" }] }),
        )
        .unwrap();
    assert_eq!(mix.data["runs"], 7);
    assert_eq!(s.documents().len(), 3);
}

/// An extreme-vertices component with only one bound takes 0 or the total as
/// the other, not the factor coding's −1 or 1.
#[test]
fn mixture_components_with_one_bound_span_to_zero_or_the_total() {
    let mut s = Session::new(Policy::default());
    s.call(
        "create_design",
        &json!({ "design": "extreme-vertices", "total": 100, "randomize": false, "factors": [
            { "name": "A", "low": 10 }, { "name": "B", "high": 40 }, { "name": "C" }
        ] }),
    )
    .unwrap();
    let t = &s.documents()[0].project.table;
    let col = |name: &str| t.column(t.find(name).unwrap()).unwrap().as_numeric().unwrap().to_vec();
    let (a, b, c) = (col("A"), col("B"), col("C"));
    let max = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    assert!(min(&a) >= 10.0 - 1e-9 && max(&a) > 50.0, "A {a:?}");
    assert!(min(&b) >= -1e-9 && max(&b) <= 40.0 + 1e-9, "B {b:?}");
    assert!(max(&c) > 40.0);
    for i in 0..a.len() {
        assert!((a[i] + b[i] + c[i] - 100.0).abs() < 1e-6);
    }
}

#[test]
fn files_stay_inside_the_allowed_folders() {
    let dir = temp_folder("files");
    let mut s = session_with(&dir);
    std::fs::write(dir.join("w.csv"), "a,b\n1,2\n3,5\n4,4\n").unwrap();
    s.call("open_file", &json!({ "path": "w.csv" })).unwrap();
    s.call("run_analysis", &json!({ "analysis": "bivariate", "settings": { "x": "a", "y": "b" } })).unwrap();
    s.call("export_report", &json!({ "report": 0, "path": "r.md" })).unwrap();
    assert!(std::fs::read_to_string(dir.join("r.md")).unwrap().contains("# "));
    s.call("save_table", &json!({ "path": "w.acraft" })).unwrap();
    assert!(dir.join("w.acraft").is_file());
    let outside = s.call("save_table", &json!({ "path": "/tmp/../tmp/escape.csv" }));
    assert!(matches!(outside, Err(AgentError::NotAllowed(_))));
    let sections = s.call("get_report", &json!({ "report": 0 })).unwrap();
    let plot = sections.data["sections"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .find(|t| t.to_lowercase().contains("plot") || t.to_lowercase().contains("fit"))
        .map(str::to_owned);
    if let Some(plot) = plot {
        if let Ok(img) = s.call("export_plot", &json!({ "report": 0, "section": plot })) {
            assert!(img.images[0].bytes.starts_with(b"\x89PNG"));
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn scripts_run_only_when_the_policy_allows() {
    let mut s = Session::new(Policy::default());
    assert!(matches!(s.call("run_script", &json!({ "source": "print(1)" })), Err(AgentError::UnknownTool(_))));
    let mut s = Session::new(Policy { folders: Vec::new(), allow_scripts: true });
    let out = s.call("run_script", &json!({ "source": "print(1 + 2)" })).unwrap();
    assert_eq!(out.data["printed"], json!(["3"]));
}

#[test]
fn analyses_listing_description_and_manual_search() {
    let mut s = Session::new(Policy::default());
    let list = s.call("list_analyses", &json!({ "menu": "Design" })).unwrap();
    assert!(list.text.contains("response-surface"));
    let d = s.call("describe_analysis", &json!({ "analysis": "linear-model" })).unwrap();
    assert!(d.data["settings_reference"].as_str().unwrap().contains("predictors"));
    assert!(!d.data["examples"].as_array().unwrap().is_empty());
    let m = s.call("search_manual", &json!({ "query": "Tukey multiple comparisons" })).unwrap();
    assert!(!m.data["hits"].as_array().unwrap().is_empty());
    // The iPhone app searches its own books.
    let m = s.call("search_manual", &json!({ "query": "swipe to delete a script", "books": "iphone" })).unwrap();
    let hits = m.data["hits"].as_array().unwrap();
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|h| h["path"].as_str().unwrap().starts_with("docs/iphone-")), "{hits:?}");
    assert!(s.call("search_manual", &json!({ "query": "x", "books": "tablet" })).is_err());
    let samples = s.call("list_samples", &json!({ "topic": "quality" })).unwrap();
    assert!(!samples.data["samples"].as_array().unwrap().is_empty());
    assert!(matches!(s.call("describe_table", &json!({})), Err(AgentError::InvalidArguments(_))));
}

/// The iPhone app undoes through its own edit history, so its session keeps
/// no copies of the open tables for the `undo` tool.
#[test]
fn phone_sessions_keep_no_undo_copies() {
    let mut s = Session::new(Policy::default());
    s.call("create_design", &json!({ "design": "full-factorial", "factors": [{ "name": "A" }, { "name": "B" }] })).unwrap();
    assert_eq!(s.history.len(), 1);
    crate::phone::call(&mut s, "samples", &json!({})).unwrap();
    assert!(s.history.is_empty());
    s.call("create_design", &json!({ "design": "full-factorial", "factors": [{ "name": "A" }, { "name": "B" }] })).unwrap();
    assert!(s.history.is_empty());
}

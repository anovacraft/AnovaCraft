use serde_json::{Value, json};

use crate::Session;
use crate::phone::call;

const SLEEP: &str = "Sleep drug trial (1908) — paired t, two-group tests, power";
const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn fails(session: &mut Session, command: &str, args: Value) -> String {
    match call(session, command, &args) {
        Ok(v) => panic!("{command} {args} should fail, gave {v}"),
        Err(e) => e.to_string(),
    }
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn run(session: &mut Session, table: &str, operation: &str, values: Value) -> Value {
    ok(session, "run_data", json!({ "table": table, "operation": operation, "values": values }))
}

fn cells(session: &Session, table: &str, column: &str) -> Vec<String> {
    let t = &session.document(table).unwrap().project.table;
    let c = t.column(t.find(column).unwrap_or_else(|| panic!("no column {column}"))).unwrap();
    (0..t.n_rows()).map(|r| c.cell_text(r)).collect()
}

fn n_rows(session: &Session, table: &str) -> usize {
    session.document(table).unwrap().project.table.n_rows()
}

#[test]
fn every_data_operation_has_a_form() {
    let mut s = Session::default();
    let forms = ok(&mut s, "data_forms", json!({}));
    let keys: Vec<&str> =
        forms["operations"].as_array().unwrap().iter().map(|f| f["analysis"].as_str().unwrap()).collect();
    assert_eq!(
        keys,
        [
            "sort",
            "remove-duplicates",
            "subset",
            "stack",
            "unstack",
            "transpose",
            "distance-matrix",
            "combine-rows",
            "join",
            "summarize",
            "rank-column",
            "random-column"
        ]
    );
    for f in forms["operations"].as_array().unwrap() {
        assert_eq!(f["menu"], "Data");
    }
    // Each family of the catalog has its own parameters with their defaults.
    let random = &forms["operations"][11]["fields"];
    let weibull_shape =
        random.as_array().unwrap().iter().find(|f| f["key"] == "parameters.weibull.shape").expect("Weibull shape");
    assert_eq!(weibull_shape["default"], 2.0);
    assert_eq!(weibull_shape["when"]["is"], json!(["weibull"]));
}

#[test]
fn sort_in_place_or_into_a_new_table() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let keys = json!([{ "column": "Height", "descending": true }]);
    let done = run(&mut s, &id, "sort", json!({ "keys": keys }));
    assert_eq!(done["created"], false);
    let heights: Vec<f64> = cells(&s, &id, "Height").iter().map(|t| t.parse().unwrap()).collect();
    assert!(heights.windows(2).all(|w| w[0] >= w[1]));

    let made = run(&mut s, &id, "sort", json!({ "keys": [{ "column": "Fertilizer" }], "new_table": true }));
    assert_eq!(made["created"], true);
    let new = made["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &new), n_rows(&s, &id));
    let fert = cells(&s, &new, "Fertilizer");
    assert!(fert.windows(2).all(|w| w[0] <= w[1]));
    let lineage = ok(&mut s, "lineage", json!({ "table": new }));
    assert_eq!(lineage["derived"], true);
    assert_eq!(lineage["sources"][0]["open"], true);
    assert_eq!(lineage["stale"], json!([]));
}

#[test]
fn duplicates_are_removed_in_place_or_left_out_of_a_new_table() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let levels: std::collections::BTreeSet<String> = cells(&s, &id, "Fertilizer").into_iter().collect();
    let made = run(&mut s, &id, "remove-duplicates", json!({ "columns": ["Fertilizer"], "new_table": true }));
    let new = made["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &new), levels.len());
    let before = n_rows(&s, &id);
    run(&mut s, &id, "remove-duplicates", json!({ "columns": ["Fertilizer"] }));
    assert_eq!(n_rows(&s, &id), levels.len());
    assert!(before > levels.len());
    let again = fails(&mut s, "run_data", json!({ "table": id, "operation": "remove-duplicates", "values": {} }));
    assert!(again.contains("no duplicate rows"), "{again}");
}

#[test]
fn subsets_keep_matching_rows_and_samples_are_seeded() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let fert = cells(&s, &id, "Fertilizer");
    let first = fert[0].clone();
    let values = json!({
        "rows": "matching",
        "conditions": [
            { "column": "Fertilizer", "match": "levels", "levels": [first] },
            { "column": "Height", "match": "range", "min": 0 }
        ],
        "columns": ["Fertilizer", "Height"]
    });
    let made = run(&mut s, &id, "subset", values);
    let new = made["table"]["id"].as_str().unwrap().to_owned();
    let kept = cells(&s, &new, "Fertilizer");
    assert_eq!(kept.len(), fert.iter().filter(|f| **f == first).count());
    assert!(kept.iter().all(|f| *f == first));
    assert_eq!(s.document(&new).unwrap().project.table.n_cols(), 2);

    let sample_values = json!({ "sample": { "by": "count", "count": 5, "seed": 7 } });
    let a = run(&mut s, &id, "subset", sample_values.clone());
    let b = run(&mut s, &id, "subset", sample_values);
    let (a, b) = (a["table"]["id"].as_str().unwrap().to_owned(), b["table"]["id"].as_str().unwrap().to_owned());
    assert_eq!(n_rows(&s, &a), 5);
    assert_eq!(cells(&s, &a, "Height"), cells(&s, &b, "Height"));

    let missing =
        fails(&mut s, "run_data", json!({ "table": id, "operation": "subset", "values": { "rows": "matching" } }));
    assert!(missing.contains("conditions"), "{missing}");
}

#[test]
fn unstack_then_stack_gives_the_values_back() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let wide =
        run(&mut s, &id, "unstack", json!({ "label": "Drug", "values": ["Extra sleep (h)"], "ids": ["Patient"] }));
    let wide = wide["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &wide), 10);
    let names: Vec<String> =
        s.document(&wide).unwrap().project.table.columns().iter().map(|c| c.name.clone()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    let long = run(
        &mut s,
        &wide,
        "stack",
        json!({ "columns": [names[1].clone(), names[2].clone()], "label": "Which", "value": "Hours" }),
    );
    let long = long["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &long), 20);
    let mut a: Vec<String> = cells(&s, &long, "Hours");
    let mut b: Vec<String> = cells(&s, &id, "Extra sleep (h)");
    a.sort();
    b.sort();
    assert_eq!(a, b);

    let t = run(&mut s, &id, "transpose", json!({ "columns": ["Extra sleep (h)"], "label": "Patient" }));
    let t = t["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &t), 1);
}

#[test]
fn summaries_take_statistics_and_quantiles() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let made = run(
        &mut s,
        &id,
        "summarize",
        json!({ "columns": ["Extra sleep (h)"], "groups": ["Drug"], "statistics": ["n", "mean"], "quantiles": "25, 75" }),
    );
    let new = made["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &new), 2);
    let t = &s.document(&new).unwrap().project.table;
    // Drug, Rows, then N, mean and the two quantiles.
    assert_eq!(t.n_cols(), 2 + 4, "{:?}", t.columns().iter().map(|c| &c.name).collect::<Vec<_>>());
    // Drug A's mean is 0.75 h (Student 1908).
    let means = t.column(3).unwrap().as_numeric().unwrap().to_vec();
    assert!((means[0] - 0.75).abs() < 1e-12, "{means:?}");
    let bad = fails(
        &mut s,
        "run_data",
        json!({ "table": id, "operation": "summarize",
        "values": { "columns": ["Extra sleep (h)"], "quantiles": "150" } }),
    );
    assert!(bad.contains("percentages"), "{bad}");
}

#[test]
fn distance_matrices_combined_rows_and_joins_make_tables() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let d = run(&mut s, &id, "distance-matrix", json!({ "metric": "gower", "columns": ["Drug", "Extra sleep (h)"] }));
    let d = d["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &d), 20);

    let other = sample(&mut s, SLEEP);
    let c = ok(
        &mut s,
        "run_data",
        json!({ "table": id, "operation": "combine-rows",
        "values": { "record": true, "source_column": "From" }, "others": [other] }),
    );
    let c = c["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &c), 40);
    assert!(s.document(&c).unwrap().project.table.find("From").is_some());
    let lineage = ok(&mut s, "lineage", json!({ "table": c }));
    assert_eq!(lineage["sources"].as_array().unwrap().len(), 2);

    let j = ok(
        &mut s,
        "run_data",
        json!({ "table": id, "operation": "join",
        "values": { "keys": [["Patient", "Patient"], ["Drug", "Drug"]], "kind": "inner" }, "others": [other] }),
    );
    let j = j["table"]["id"].as_str().unwrap().to_owned();
    assert_eq!(n_rows(&s, &j), 20);
    let none = fails(
        &mut s,
        "run_data",
        json!({ "table": id, "operation": "join", "values": { "keys": [] }, "others": [other] }),
    );
    assert!(none.contains("key"), "{none}");
}

#[test]
fn rank_and_random_columns_are_added() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    run(&mut s, &id, "rank-column", json!({ "column": "Extra sleep (h)", "by": "Drug", "ties": "min" }));
    let t = &s.document(&id).unwrap().project.table;
    let rank = t.column(t.find("Rank of Extra sleep (h)").expect("rank column")).unwrap();
    assert!(rank.formula.as_deref().is_some_and(|f| f.contains("rank_ties")));
    let ranks = rank.as_numeric().unwrap();
    assert!(ranks.iter().all(|&r| (1.0..=10.0).contains(&r)));
    let taken = fails(
        &mut s,
        "run_data",
        json!({ "table": id, "operation": "rank-column",
        "values": { "column": "Extra sleep (h)" } }),
    );
    assert!(taken.contains("already"), "{taken}");

    let values = json!({ "family": "normal", "parameters": { "normal": { "mean": 10 } }, "name": "Noise", "seed": 3 });
    run(&mut s, &id, "random-column", values.clone());
    let first = cells(&s, &id, "Noise");
    let other = sample(&mut s, SLEEP);
    run(&mut s, &other, "random-column", values);
    assert_eq!(first, cells(&s, &other, "Noise"));
    let x: Vec<f64> = first.iter().map(|t| t.parse().unwrap()).collect();
    assert!((x.iter().sum::<f64>() / 20.0 - 10.0).abs() < 1.5);
}

#[test]
fn recode_lists_values_and_changes_them() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let values = ok(&mut s, "distinct_values", json!({ "table": id, "column": "Drug" }));
    assert_eq!(values["values"], json!([{ "text": "A", "count": 10 }, { "text": "B", "count": 10 }]));
    ok(&mut s, "recode", json!({ "table": id, "column": "Drug", "map": { "A": "Placebo" }, "to": "Group" }));
    let group = cells(&s, &id, "Group");
    assert_eq!(group[0], "Placebo");
    assert_eq!(group[19], "B");
    ok(&mut s, "recode", json!({ "table": id, "column": "Drug", "map": { "A": "B" } }));
    assert!(cells(&s, &id, "Drug").iter().all(|d| d == "B"));
}

#[test]
fn a_row_can_name_the_columns() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    ok(&mut s, "use_row_as_names", json!({ "table": id, "row": 0 }));
    let t = &s.document(&id).unwrap().project.table;
    assert_eq!(t.n_rows(), 19);
    assert_eq!(t.columns()[0].name, "P01");
    assert_eq!(t.columns()[1].name, "A");
}

#[test]
fn rows_are_chosen_by_conditions_and_coloured_by_a_column() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let states = ok(
        &mut s,
        "row_action",
        json!({ "table": id, "action": "select_where",
        "conditions": [{ "column": "Drug", "match": "levels", "levels": ["B"] }] }),
    );
    assert_eq!(states["selected"], json!((10..20).collect::<Vec<_>>()));
    let states = ok(
        &mut s,
        "row_action",
        json!({ "table": id, "action": "select_where",
        "conditions": [{ "column": "Extra sleep (h)", "match": "range", "min": 3 }], "mode": "subtract" }),
    );
    assert_eq!(states["selected"].as_array().unwrap().len(), 6);
    let states = ok(
        &mut s,
        "row_action",
        json!({ "table": id, "action": "select_where", "formula": "col(\"Extra sleep (h)\") < 0" }),
    );
    assert_eq!(states["selected"], json!([1, 2, 3, 4, 14]));

    // Exclude, then bring back only the selection; select the excluded rows.
    ok(&mut s, "set_rows", json!({ "table": id, "action": "exclude" }));
    ok(
        &mut s,
        "row_action",
        json!({ "table": id, "action": "select_where", "formula": "col(\"Extra sleep (h)\") < -1" }),
    );
    let states = ok(&mut s, "row_action", json!({ "table": id, "action": "include_selected" }));
    assert_eq!(states["reports_changed"], true);
    assert_eq!(states["excluded"], json!([2, 4, 14]));
    let states = ok(&mut s, "row_action", json!({ "table": id, "action": "select_excluded" }));
    assert_eq!(states["selected"], json!([2, 4, 14]));
    let states = ok(&mut s, "row_action", json!({ "table": id, "action": "select_all" }));
    assert_eq!(states["selected"].as_array().unwrap().len(), 20);

    ok(&mut s, "row_action", json!({ "table": id, "action": "color_by", "column": "Drug" }));
    let styles = ok(&mut s, "row_styles", json!({ "table": id }));
    assert_eq!(styles["column"], "Drug");
    assert_eq!(styles["key"]["levels"].as_array().unwrap().len(), 2);
    assert_ne!(styles["colors"][0], styles["colors"][19]);
    assert_ne!(styles["markers"][0], styles["markers"][19]);
    ok(&mut s, "row_action", json!({ "table": id, "action": "clear_styles" }));
    let styles = ok(&mut s, "row_styles", json!({ "table": id }));
    assert!(styles["colors"].as_array().unwrap().iter().all(Value::is_null));
}

#[test]
fn row_subsets_are_saved_used_and_changed() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    ok(&mut s, "set_rows", json!({ "table": id, "action": "select", "rows": [0, 1, 2] }));
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "save", "name": "First three" }));
    assert_eq!(out["subsets"], json!([{ "name": "First three", "rows": 3 }]));
    assert_eq!(out["reports_changed"], false);
    let taken = fails(&mut s, "subset_action", json!({ "table": id, "action": "save", "name": "First three" }));
    assert!(taken.contains("already"), "{taken}");
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "use", "subset": 0 }));
    assert_eq!(out["active"], 0);
    assert_eq!(out["reports_changed"], true);
    ok(&mut s, "set_rows", json!({ "table": id, "action": "clear" }));
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "select" }));
    assert_eq!(out["selected"], json!([0, 1, 2]));
    ok(&mut s, "set_rows", json!({ "table": id, "action": "select", "rows": [5, 6] }));
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "replace" }));
    assert_eq!(out["subsets"][0]["rows"], 2);
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "rename", "name": "Pair" }));
    assert_eq!(out["subsets"][0]["name"], "Pair");
    let out = ok(&mut s, "subset_action", json!({ "table": id, "action": "delete" }));
    assert_eq!(out["subsets"], json!([]));
    assert_eq!(out["active"], Value::Null);
    assert_eq!(out["reports_changed"], true);
}

#[test]
fn derived_tables_notice_changed_sources_and_update() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let made = run(
        &mut s,
        &id,
        "summarize",
        json!({ "columns": ["Extra sleep (h)"], "groups": ["Drug"], "statistics": ["mean"] }),
    );
    let new = made["table"]["id"].as_str().unwrap().to_owned();
    let mean_a = |s: &Session| {
        let t = &s.document(&new).unwrap().project.table;
        t.column(t.find("Extra sleep (h) mean").unwrap()).unwrap().as_numeric().unwrap()[0]
    };
    assert!((mean_a(&s) - 0.75).abs() < 1e-12);
    s.call(
        "edit_data",
        &json!({ "table": id, "edits": [{ "op": "set_cell", "row": 0, "column": "Extra sleep (h)", "value": 10.7 }] }),
    )
    .unwrap();
    let lineage = ok(&mut s, "lineage", json!({ "table": new }));
    assert_eq!(lineage["stale"].as_array().unwrap().len(), 1, "{lineage}");
    ok(&mut s, "update_table", json!({ "table": new }));
    assert!((mean_a(&s) - 1.75).abs() < 1e-12, "{}", mean_a(&s));
    let lineage = ok(&mut s, "lineage", json!({ "table": new }));
    assert_eq!(lineage["stale"], json!([]));
    let plain = ok(&mut s, "lineage", json!({ "table": id }));
    assert_eq!(plain["derived"], false);
}

#[test]
fn previews_leave_the_tables_as_they_were() {
    let mut s = Session::default();
    let id = sample(&mut s, SLEEP);
    let open = s.documents().len();
    let p = ok(
        &mut s,
        "preview_data",
        json!({ "table": id, "operation": "unstack",
        "values": { "label": "Drug", "values": ["Extra sleep (h)"], "ids": ["Patient"] } }),
    );
    assert_eq!(p["total_rows"], 10);
    assert_eq!(p["rows"].as_array().unwrap().len(), 10);
    let p = ok(
        &mut s,
        "preview_data",
        json!({ "table": id, "operation": "sort",
        "values": { "keys": [{ "column": "Extra sleep (h)" }] } }),
    );
    assert_eq!(p["rows"][0][2], "-1.6");
    assert_eq!(s.documents().len(), open);
    assert_eq!(cells(&s, &id, "Extra sleep (h)")[0], "0.7");
}

#[test]
fn forms_start_from_the_selected_columns_and_rows() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let pre = |s: &mut Session, form: &str, columns: Value, rows: usize| {
        ok(s, "prefill_form", json!({ "table": id, "form": form, "columns": columns, "rows": rows }))["values"].clone()
    };
    // The response takes the first continuous column, the predictors the rest.
    let model = pre(&mut s, "linear-model", json!(["Fertilizer", "Height"]), 0);
    assert_eq!(model["response"], "Height");
    assert_eq!(model["predictors"], json!(["Fertilizer"]));
    let run = ok(&mut s, "run_form", json!({ "table": id, "analysis": "linear-model", "values": model }));
    assert!(run["report"].is_number(), "{run}");
    // Sort keys, one per column; Subset starts at the selected rows.
    let sort = pre(&mut s, "sort", json!(["Height"]), 0);
    assert_eq!(sort["keys"], json!([{ "column": "Height", "descending": false }]));
    let subset = pre(&mut s, "subset", json!(["Height", "Fertilizer"]), 3);
    assert_eq!(subset["rows"], "selected");
    assert_eq!(subset["columns"], json!(["Height", "Fertilizer"]));
    assert!(pre(&mut s, "subset", json!([]), 0).as_object().unwrap().is_empty());
    // Unknown columns are left out.
    assert!(pre(&mut s, "sort", json!(["Nope"]), 0).as_object().unwrap().is_empty());
}

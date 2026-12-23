use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::*;
use crate::{Policy, Session};

/// Analyses whose form is not written yet, or does not yet reach every
/// setting its sample reports use. The list only shrinks: the test below
/// fails when a listed analysis has a complete form, so it is taken off.
const NOT_YET: &[&str] = include!("not_yet.txt");

/// Members of a saved report that are not dialog settings: the display
/// switches (the report's options menus), the row filter and the subset a
/// report is scoped to, which the phone sets elsewhere.
const NOT_SETTINGS: &[&str] = &[
    "analysis",
    "options",
    "row_filter",
    "explain",
    "title",
    "scope",
    "by",
    "where",
    "show_profiler",
    "show_surface_profiler",
    "show_observed",
    "filter",
    "marker",
    "label_positions",
    "switchers",
    "legend",
    "page",
    "axes",
];

fn sample_table(name: &str) -> stat_data::DataTable {
    let info = app_model::sample::catalog().into_iter().find(|s| s.name == name).expect("sample");
    (info.build)().table
}

/// The keys of `form` that settings can carry (the first part of a dotted
/// key, fixed settings and rule targets).
fn reachable(form: &Form) -> BTreeSet<&'static str> {
    let head = |k: &'static str| k.split('.').next().unwrap_or(k);
    form.fields
        .iter()
        .map(|f| head(f.key))
        .chain(form.fixed.iter().map(|(k, _)| head(k)))
        .chain(form.rules.iter().map(|r| head(r.key)))
        .collect()
}

#[test]
fn every_analysis_has_a_form() {
    let mut seen = BTreeSet::new();
    for f in forms() {
        assert!(crate::analyses::find(f.analysis).is_some(), "{} is not an analysis kind", f.analysis);
        assert!(seen.insert(f.analysis), "{} has two forms", f.analysis);
        assert!(!f.title.is_empty() && !f.summary.is_empty(), "{} needs a title and summary", f.analysis);
    }
    let missing: Vec<&str> = crate::analyses::analyses()
        .iter()
        .map(|a| a.kind)
        .filter(|k| !seen.contains(k) && !NOT_YET.contains(k))
        .collect();
    assert!(missing.is_empty(), "analyses with no form: {missing:?}");
}

/// Every setting the samples' reports use is reachable from the form, and
/// the same values put through the form make the same report.
#[test]
fn forms_reproduce_the_sample_reports() {
    let mut complete = Vec::new();
    let mut problems = Vec::new();
    for f in forms() {
        let examples = crate::analyses::examples(f.analysis);
        let mut ok = true;
        for (sample, settings) in &examples {
            let keys = reachable(f);
            let unreached: Vec<&String> = settings
                .as_object()
                .map(|m| {
                    m.keys().filter(|k| !NOT_SETTINGS.contains(&k.as_str()) && !keys.contains(k.as_str())).collect()
                })
                .unwrap_or_default();
            if !unreached.is_empty() {
                ok = false;
                problems.push(format!("{} ({sample}): form lacks {unreached:?}", f.analysis));
                continue;
            }
            let table = sample_table(sample);
            let made = match settings_from_values(f, &table, settings) {
                Ok(mut m) => {
                    // Display switches and scope are set on the report, not in the form.
                    if let (Value::Object(m), Some(src)) = (&mut m, settings.as_object()) {
                        for k in NOT_SETTINGS {
                            if let Some(x) = src.get(*k) {
                                m.insert((*k).to_owned(), x.clone());
                            }
                        }
                    }
                    m
                }
                Err(e) => {
                    ok = false;
                    problems.push(format!("{} ({sample}): {e}", f.analysis));
                    continue;
                }
            };
            let run = |s: &Value| -> Result<String, String> {
                let mut session = Session::new(Policy::default());
                let opened = crate::phone::call(&mut session, "open_sample", &json!({ "name": sample }))
                    .map_err(|e| e.to_string())?;
                let id = opened["tables"][0]["id"].as_str().unwrap_or_default().to_owned();
                let r = session
                    .call("run_analysis", &json!({ "table": id, "analysis": f.analysis, "settings": s }))
                    .map_err(|e| e.to_string())?;
                Ok(r.text)
            };
            match (run(settings), run(&made)) {
                (Ok(a), Ok(b)) if a == b => {}
                (Ok(_), Ok(_)) => {
                    ok = false;
                    problems.push(format!("{} ({sample}): the form's report differs", f.analysis));
                }
                (Ok(_), Err(e)) => {
                    ok = false;
                    problems.push(format!("{} ({sample}): the form's settings fail: {e}", f.analysis));
                }
                (Err(_), _) => {}
            }
        }
        if ok {
            complete.push(f.analysis);
        }
    }
    let wrong: Vec<&String> =
        problems.iter().filter(|p| !NOT_YET.iter().any(|k| p.starts_with(&format!("{k} (")))).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let done: Vec<&&str> = complete.iter().filter(|k| NOT_YET.contains(k)).collect();
    assert!(done.is_empty(), "take these off forms/not_yet.txt: {done:?}");
}

#[test]
fn forms_check_their_values() {
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    let f = find("compare-groups").unwrap();
    let e = settings_from_values(f, &table, &json!({ "response": "Height" })).unwrap_err();
    assert!(e.0.contains("groups"), "{e}");
    let e = settings_from_values(f, &table, &json!({ "response": "Fertilizer", "group": "Fertilizer" })).unwrap_err();
    assert!(e.0.contains("continuous"), "{e}");
    let s = settings_from_values(f, &table, &json!({ "response": "Height", "group": "Fertilizer" })).unwrap();
    assert_eq!(s["layout"], "stacked");
    assert_eq!(s["method"], "tukey-kramer");
    assert_eq!(s["level"], 0.95);

    let chart = find("control-chart").unwrap();
    let s = settings_from_values(chart, &table, &json!({ "column": "Height", "subgroup_size": 7 })).unwrap();
    assert_eq!(s["subgroup_size"], 1, "an individuals chart takes no subgroups, whatever the hidden field says");
    let s =
        settings_from_values(chart, &table, &json!({ "column": "Height", "chart": "mean-range", "subgroup_size": 7 }))
            .unwrap();
    assert_eq!(s["subgroup_size"], 7.0);
    let e = settings_from_values(
        chart,
        &table,
        &json!({ "column": "Height", "chart": "mean-range", "subgroup_size": 2.5 }),
    )
    .unwrap_err();
    assert!(e.0.contains("whole"), "{e}");
}

#[test]
fn a_null_choice_is_kept_when_chosen() {
    static F: Form =
        form("distribution", "t", "", "s", &[choice("power", "Power", &[("1.5", "1.5"), ("null", "Estimate")])]);
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    assert_eq!(settings_from_values(&F, &table, &json!({})).unwrap()["power"], 1.5);
    let s = settings_from_values(&F, &table, &json!({ "power": null })).unwrap();
    assert!(s.as_object().unwrap().contains_key("power") && s["power"].is_null());

    static G: Form = form(
        "distribution",
        "t",
        "",
        "s",
        &[
            choice("curve", "Curve", &[("\"logistic\"", "Logistic"), ("null", "Formula")]),
            field("formula", "Formula", Kind::Text("")).when("curve", &["null"]),
        ],
    );
    let s = settings_from_values(&G, &table, &json!({ "curve": null, "formula": "a*x" })).unwrap();
    assert_eq!(s["formula"], "a*x");
    let s = settings_from_values(&G, &table, &json!({ "formula": "a*x" })).unwrap();
    assert!(s.get("formula").is_none(), "hidden with the default curve: {s}");
}

#[test]
fn number_lists_keep_gaps_and_values_follow_their_columns() {
    static F: Form = form(
        "distribution",
        "t",
        "",
        "s",
        &[
            field("specs", "Specs", Kind::Numbers),
            columns("cols", "Columns", ANY, 1),
            field("at", "Settings", Kind::ValuePerColumn { of: "cols" }),
        ],
    );
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    let s = settings_from_values(
        &F,
        &table,
        &json!({ "specs": "66, , 85,", "cols": ["Height", "Fertilizer"], "at": ["4.5", "B"] }),
    )
    .unwrap();
    assert_eq!(s["specs"], json!([66.0, null, 85.0]));
    assert_eq!(s["at"], json!([4.5, "B"]));
    assert_eq!(
        settings_from_values(&F, &table, &json!({ "specs": "1 2", "cols": ["Height"], "at": [""] })).unwrap()["at"],
        json!([null])
    );
    assert!(settings_from_values(&F, &table, &json!({ "cols": ["Height"], "at": ["high"] })).is_err());
}

#[test]
fn a_section_switch_nests_its_fields() {
    static F: Form = form(
        "distribution",
        "t",
        "",
        "s",
        &[section("fit", "Fit a peak model", false), whole("fit.peaks", "Peaks", 2.0, 1.0).when("fit", &["true"])],
    );
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    assert!(settings_from_values(&F, &table, &json!({})).unwrap().get("fit").is_none());
    assert_eq!(settings_from_values(&F, &table, &json!({ "fit": true })).unwrap()["fit"], json!({ "peaks": 2.0 }));
    assert_eq!(
        settings_from_values(&F, &table, &json!({ "fit": { "peaks": 3 } })).unwrap()["fit"],
        json!({ "peaks": 3.0 })
    );
}

#[test]
fn conditions_follow_hidden_fields_and_typed_values() {
    static F: Form = form(
        "distribution",
        "t",
        "",
        "s",
        &[
            choice("operation", "Operation", &[("\"filter\"", "Filter"), ("\"deconvolution\"", "Deconvolution")]),
            choice("method", "Method", &[("\"wiener\"", "Wiener"), ("\"lucy\"", "Lucy")])
                .when("operation", &["\"deconvolution\""]),
            number("noise", "Noise", 0.1).when("method", &["\"wiener\""]),
            choice_or("orders", "Orders", &[("\"automatic\"", "Automatic")], "p d q", &Kind::Numbers),
            toggle("constant", "Constant", true).when("orders", &["other"]),
            toggle("auto_only", "Auto", true).when("orders", &["\"automatic\""]),
        ],
    );
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    let s = settings_from_values(&F, &table, &json!({})).unwrap();
    assert!(s.get("noise").is_none() && s.get("method").is_none(), "{s}");
    assert!(s.get("constant").is_none() && s["auto_only"] == true, "an empty choice-or is its first choice: {s}");
    let s = settings_from_values(&F, &table, &json!({ "operation": "deconvolution", "orders": "1, 0, 1" })).unwrap();
    assert_eq!(s["noise"], 0.1);
    assert_eq!(s["constant"], true);
    assert!(s.get("auto_only").is_none());
}

#[test]
fn a_layer_switch_keeps_its_object_or_puts_null() {
    static F: Form = form(
        "distribution",
        "t",
        "",
        "s",
        &[
            switch("fit", "Fit", false),
            whole("fit.degree", "Degree", 1.0, 1.0).when("fit", &["set"]),
            switch("points", "Points", true),
        ],
    );
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    let s = settings_from_values(&F, &table, &json!({})).unwrap();
    assert!(s["fit"].is_null() && s.get("fit").is_some());
    assert_eq!(s["points"], json!({}));
    let s =
        settings_from_values(&F, &table, &json!({ "fit": { "degree": 2, "bands": true }, "points": null })).unwrap();
    assert_eq!(s["fit"], json!({ "degree": 2.0, "bands": true }));
    assert!(s["points"].is_null());
}

#[test]
fn forms_describe_themselves_as_json() {
    let all = forms_json();
    assert_eq!(all.len(), forms().len());
    for f in &all {
        assert!(!f["menu"].as_str().unwrap().is_empty(), "{f}");
        for field in f["fields"].as_array().unwrap() {
            for key in ["type", "key", "label", "required", "group"] {
                assert!(!field[key].is_null(), "{key} missing in {field}");
            }
            if field["type"] == "choice" {
                assert!(field["choices"].as_array().is_some_and(|c| !c.is_empty()));
            }
        }
    }
    let chart = all.iter().find(|f| f["analysis"] == "control-chart").unwrap();
    let size = chart["fields"].as_array().unwrap().iter().find(|f| f["key"] == "subgroup_size").unwrap();
    assert_eq!(size["when"]["key"], "chart");
    assert_eq!(size["when"]["is"][0], "mean-range");
}

/// "Compare clusters up to k" takes a whole number of at least 2; 5.5 used
/// to be passed on and silently replaced by the default of 8.
#[test]
fn cluster_count_to_compare_must_be_whole() {
    let table = sample_table("Plant growth (simulated) — ANCOVA, outliers");
    let f = find("clustering").unwrap();
    let values = |k: f64| json!({ "method": "k-means", "columns": ["Height"], "choose_k": { "max_k": k } });
    let e = settings_from_values(f, &table, &values(5.5)).unwrap_err();
    assert!(e.0.contains("whole"), "{e}");
    assert!(settings_from_values(f, &table, &values(1.0)).is_err());
    let s = settings_from_values(f, &table, &values(5.0)).unwrap();
    assert_eq!(s["choose_k"]["max_k"], 5.0);
}

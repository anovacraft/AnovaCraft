use serde_json::{Value, json};

use crate::phone::call;
use crate::{Policy, Session};

const MICHELSON: &str = "Michelson light speed (NIST) — distribution, one-sample tests";
const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";
const FILL: &str = "Fill weights (simulated) — X̄/R, phases, EWMA, CUSUM, capability";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

/// The saved settings of report `i`.
fn saved(session: &Session, table: &str, i: usize) -> Value {
    let doc = session.document(table).unwrap();
    crate::read::to_value(&app_model::project::report_to_json(&doc.project.reports[i], &doc.project.table))
}

/// The report's text (titles and cells of every section).
fn text(session: &mut Session, table: &str, i: usize) -> String {
    ok(session, "report", json!({ "table": table, "report": i })).to_string()
}

fn index_of(session: &Session, table: &str, analysis: &str) -> usize {
    (0..session.document(table).unwrap().project.reports.len())
        .find(|&i| saved(session, table, i)["analysis"] == analysis)
        .unwrap_or_else(|| panic!("no {analysis} report"))
}

/// The form's values (field key → value) nested as the phone sends them:
/// empty values left out, a section that is on sends its object, a switch
/// its object or null.
fn nest(fields: &[Value], flat: &Value) -> Value {
    let mut out = json!({});
    let kind = |f: &Value| f["type"].as_str().unwrap_or_default().to_owned();
    for f in fields {
        let key = f["key"].as_str().unwrap();
        let Some(v) = flat.get(key) else { continue };
        let k = kind(f);
        if k == "section" || k == "switch" {
            continue;
        }
        let null_choice = v.is_null()
            && (k == "choice" || k == "choice-or")
            && f["choices"].as_array().is_some_and(|c| c.iter().any(|c| c["value"].is_null()));
        let empty =
            v.is_null() || v.as_str().is_some_and(|t| t.trim().is_empty()) || v.as_array().is_some_and(Vec::is_empty);
        if empty && !null_choice {
            continue;
        }
        let v = if k == "rows" {
            let subs = f["fields"].as_array().cloned().unwrap_or_default();
            Value::Array(v.as_array().unwrap().iter().map(|row| nest(&subs, row)).collect())
        } else {
            v.clone()
        };
        super::put(&mut out, key, v);
    }
    for f in fields {
        let key = f["key"].as_str().unwrap();
        let on = flat.get(key) == Some(&json!(true));
        match kind(f).as_str() {
            "section" if on && super::at(&out, key).is_none() => super::put(&mut out, key, json!({})),
            "switch" if on && super::at(&out, key).is_none() => super::put(&mut out, key, json!({})),
            "switch" if !on => super::put(&mut out, key, Value::Null),
            // An off section is sent as off, so one that starts on stays off.
            "section" if !on => super::put(&mut out, key, json!(false)),
            _ => {}
        }
    }
    out
}

/// Every sample report reopened with Edit analysis and updated with the
/// form's values unchanged comes back with the same settings.
#[test]
fn edit_analysis_keeps_every_sample_report() {
    let mut problems = Vec::new();
    let mut checked = 0;
    for info in app_model::sample::catalog() {
        let mut s = Session::new(Policy::default());
        let id = sample(&mut s, info.name);
        let n = s.document(&id).unwrap().project.reports.len();
        for i in 0..n {
            let before = saved(&s, &id, i);
            let analysis = before["analysis"].as_str().unwrap_or_default().to_owned();
            if crate::forms::find(&analysis).is_none() || super::NOT_EDITABLE.contains(&analysis.as_str()) {
                continue;
            }
            let edit = match call(&mut s, "edit_analysis", &json!({ "table": id, "report": i })) {
                Ok(v) => v,
                Err(e) if e.to_string().contains("differential-equation") => continue,
                Err(e) => {
                    problems.push(format!("{analysis} ({}): edit: {e}", info.name));
                    continue;
                }
            };
            let run = call(
                &mut s,
                "rerun_analysis",
                &json!({ "table": id, "report": i, "values": nest(edit["form"]["fields"].as_array().unwrap(), &edit["values"]), "replace": true }),
            );
            if let Err(e) = run {
                problems.push(format!("{analysis} ({}): update: {e}", info.name));
                continue;
            }
            let after = saved(&s, &id, i);
            if after != before {
                problems.push(format!("{analysis} ({}):\n  was {before}\n  now {after}", info.name));
            }
            checked += 1;
        }
    }
    assert!(checked > 100, "only {checked} reports checked");
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
}

/// Every sample report's settings sheet reads, and sending its values back
/// unchanged leaves the report as it was.
#[test]
fn settings_sheets_read_and_write_back_unchanged() {
    let kinds = super::kinds();
    let with: Vec<&str> = kinds["settings"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    let mut seen = 0;
    for info in app_model::sample::catalog() {
        let mut s = Session::new(Policy::default());
        let id = sample(&mut s, info.name);
        let n = s.document(&id).unwrap().project.reports.len();
        for i in 0..n {
            let before = saved(&s, &id, i);
            let analysis = before["analysis"].as_str().unwrap_or_default().to_owned();
            let sheet = ok(&mut s, "report_settings", json!({ "table": id, "report": i }));
            let fields = sheet["fields"].as_array().unwrap();
            if !with.contains(&analysis.as_str()) {
                assert!(fields.is_empty(), "{analysis} has fields but is not listed");
                continue;
            }
            let keys: Vec<&str> = fields.iter().filter_map(|f| f["key"].as_str()).collect();
            let values: serde_json::Map<String, Value> = sheet["values"]
                .as_object()
                .unwrap()
                .iter()
                .filter(|(k, _)| keys.contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let r = call(&mut s, "set_report_settings", &json!({ "table": id, "report": i, "values": values }));
            assert!(r.is_ok(), "{analysis} ({}): {:?}", info.name, r.err());
            assert_eq!(saved(&s, &id, i), before, "{analysis} ({}) changed", info.name);
            seen += 1;
        }
    }
    assert!(seen > 20, "only {seen} settings sheets");
}

#[test]
fn one_way_models_offer_pairwise_dunnett_and_hsu() {
    let mut s = Session::new(Policy::default());
    let id = sample(&mut s, PLANTS);
    ok(
        &mut s,
        "run_form",
        json!({ "table": id, "analysis": "linear-model", "values": { "response": "Height", "predictors": ["Fertilizer"] } }),
    );
    let sheet = ok(&mut s, "report_settings", json!({ "table": id, "report": 0 }));
    let keys: Vec<&str> = sheet["fields"].as_array().unwrap().iter().filter_map(|f| f["key"].as_str()).collect();
    for k in ["options.pairwise", "options.control_level", "options.best", "options.compare_slices"] {
        assert!(keys.contains(&k), "{k} missing from {keys:?}");
    }
    let control = sheet["fields"].as_array().unwrap().iter().find(|f| f["key"] == "options.control_level").unwrap();
    assert!(control["choices"].as_array().unwrap().len() >= 3, "off and each fertilizer");
    let before = text(&mut s, &id, 0);
    ok(
        &mut s,
        "set_report_settings",
        json!({ "table": id, "report": 0, "values": { "options.pairwise": "games-howell" } }),
    );
    assert_eq!(saved(&s, &id, 0)["options"]["pairwise"], "games-howell");
    ok(&mut s, "set_report_settings", json!({ "table": id, "report": 0, "values": { "options.control_level": 0 } }));
    let after = text(&mut s, &id, 0);
    assert_ne!(before, after);
    assert!(after.contains("Dunnett"), "no Dunnett section");
    // A choice that is not offered is refused.
    assert!(
        call(
            &mut s,
            "set_report_settings",
            &json!({ "table": id, "report": 0, "values": { "options.pairwise": "nonsense" } })
        )
        .is_err()
    );
    // The change is one step on the undo list.
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(saved(&s, &id, 0)["options"]["control_level"], Value::Null);
    // A model with a continuous predictor has no one-way choices.
    let sheet = {
        ok(
            &mut s,
            "run_form",
            json!({ "table": id, "analysis": "linear-model", "values": { "response": "Height", "predictors": ["Light hours"] } }),
        );
        ok(&mut s, "report_settings", json!({ "table": id, "report": 0 }))
    };
    assert!(!sheet["fields"].as_array().unwrap().iter().any(|f| f["key"] == "options.pairwise"));
}

#[test]
fn distribution_tolerance_and_outlier_tests_switch_on_with_settings() {
    let mut s = Session::new(Policy::default());
    let id = sample(&mut s, MICHELSON);
    let i = index_of(&s, &id, "distribution");
    let sheet = ok(&mut s, "report_settings", json!({ "table": id, "report": i }));
    assert_eq!(sheet["values"]["options.tolerance"], true);
    assert_eq!(sheet["values"]["options.tolerance.proportion"], "0.9");
    ok(
        &mut s,
        "set_report_settings",
        json!({ "table": id, "report": i, "values": {
            "options.tolerance.proportion": "0.99", "options.tolerance.sides": "upper",
            "options.outliers": true } }),
    );
    let now = saved(&s, &id, i);
    assert_eq!(now["options"]["tolerance"]["proportion"], 0.99);
    assert_eq!(now["options"]["tolerance"]["sides"], "upper");
    assert!(now["options"]["outliers"].is_object());
    ok(
        &mut s,
        "set_report_settings",
        json!({ "table": id, "report": i, "values": { "options.outliers.method": "dixon", "options.outliers.dixon_ratio": "r11" } }),
    );
    assert_eq!(saved(&s, &id, i)["options"]["outliers"]["dixon_ratio"], "r11");
    assert!(text(&mut s, &id, i).contains("Dixon"));
    ok(&mut s, "set_report_settings", json!({ "table": id, "report": i, "values": { "options.tolerance": false } }));
    assert!(saved(&s, &id, i)["options"]["tolerance"].is_null());
    // Out of bounds is refused.
    let r = call(
        &mut s,
        "set_report_settings",
        &json!({ "table": id, "report": i, "values": { "options.outliers.alpha": "0.9" } }),
    );
    assert!(r.unwrap_err().to_string().contains("at most"));
}

#[test]
fn control_charts_change_type_and_run_rules() {
    let mut s = Session::new(Policy::default());
    let id = sample(&mut s, FILL);
    let i = index_of(&s, &id, "control-chart");
    let sheet = ok(&mut s, "report_settings", json!({ "table": id, "report": i }));
    let chart = sheet["fields"].as_array().unwrap().iter().find(|f| f["key"] == "chart").unwrap();
    assert!(!chart["choices"].as_array().unwrap().iter().any(|c| c["value"] == "short-run"), "needs a part column");
    ok(
        &mut s,
        "set_report_settings",
        json!({ "table": id, "report": i, "values": { "chart": "mean-std-dev", "options.location_rules": [1, 2] } }),
    );
    let now = saved(&s, &id, i);
    assert_eq!(now["chart"], "mean-std-dev");
    assert_eq!(now["options"]["location_rules"], json!([1, 2]));
    assert!(text(&mut s, &id, i).contains("Standard Deviation") || text(&mut s, &id, i).contains(" S "));
}

#[test]
fn comparison_reports_take_their_settings_in_place() {
    let mut s = Session::new(Policy::default());
    let id = sample(&mut s, MICHELSON);
    let i = index_of(&s, &id, "one-sample");
    let sheet = ok(&mut s, "report_settings", json!({ "table": id, "report": i }));
    let keys: Vec<&str> = sheet["fields"].as_array().unwrap().iter().filter_map(|f| f["key"].as_str()).collect();
    assert!(keys.contains(&"level") && keys.contains(&"alternative") && keys.contains(&"null_mean"), "{keys:?}");
    assert!(!keys.contains(&"column"), "columns are chosen in Edit analysis");
    ok(
        &mut s,
        "set_report_settings",
        json!({ "table": id, "report": i, "values": { "level": 0.99, "null_mean": "300" } }),
    );
    let now = saved(&s, &id, i);
    assert_eq!(now["level"], 0.99);
    assert_eq!(now["null_mean"], 300.0);
}

#[test]
fn edit_analysis_updates_in_place_or_runs_as_new_keeping_display_choices() {
    let mut s = Session::new(Policy::default());
    let id = sample(&mut s, PLANTS);
    ok(
        &mut s,
        "run_form",
        json!({ "table": id, "analysis": "linear-model", "values": { "response": "Height", "predictors": ["Fertilizer"] } }),
    );
    ok(&mut s, "set_report_option", json!({ "table": id, "report": 0, "key": "options.show_anova", "on": false }));
    let edit = ok(&mut s, "edit_analysis", json!({ "table": id, "report": 0 }));
    assert_eq!(edit["form"]["analysis"], "linear-model");
    assert_eq!(edit["values"]["response"], "Height");
    assert_eq!(edit["values"]["predictors"], json!(["Fertilizer"]));
    let n = s.document(&id).unwrap().project.reports.len();
    let mut flat = edit["values"].clone();
    flat["predictors"] = json!(["Fertilizer", "Light hours"]);
    let values = nest(edit["form"]["fields"].as_array().unwrap(), &flat);
    let r = ok(&mut s, "rerun_analysis", json!({ "table": id, "report": 0, "values": values, "replace": false }));
    assert_eq!(r["report"], 0);
    assert_eq!(s.document(&id).unwrap().project.reports.len(), n + 1);
    let new = saved(&s, &id, 0);
    assert_eq!(new["predictors"], json!(["Fertilizer", "Light hours"]));
    assert_eq!(new["options"]["show_anova"], false, "display choices kept");
    assert_eq!(saved(&s, &id, 1)["predictors"], json!(["Fertilizer"]), "the old report stays");
    // Update in place.
    let r = ok(&mut s, "rerun_analysis", json!({ "table": id, "report": 1, "values": values, "replace": true }));
    assert_eq!(r["report"], 1);
    assert_eq!(s.document(&id).unwrap().project.reports.len(), n + 1);
    assert_eq!(saved(&s, &id, 1)["predictors"], json!(["Fertilizer", "Light hours"]));
    // A graph is changed on its canvas.
    let kinds = ok(&mut s, "report_settings_kinds", json!({}));
    assert!(!kinds["editable"].as_array().unwrap().contains(&json!("graph")));
}

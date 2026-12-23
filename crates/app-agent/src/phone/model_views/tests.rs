use serde_json::{Value, json};

use crate::Session;

const HOME: &str = "Home heating energy (simulated) — explaining models: partial dependence, Shapley values";
const ENERGY: &str = "Energy (kWh/day)";
const COATING: &str = "Coating formulation (simulated) — several responses, stepwise terms, desirability";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    super::super::call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

/// Open a sample; its table id and the index of its first report of
/// `analysis`.
fn sample(session: &mut Session, name: &str, analysis: &str) -> (String, usize) {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    let t = &opened["tables"][0];
    let report = t["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["analysis"] == analysis)
        .unwrap_or_else(|| panic!("no {analysis} report in {}", t["reports"]))["index"]
        .as_u64()
        .unwrap() as usize;
    (t["id"].as_str().unwrap().to_owned(), report)
}

fn titles(session: &mut Session, id: &str, report: usize) -> Vec<String> {
    let r = ok(session, "report", json!({ "table": id, "report": report }));
    r["sections"].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap().to_owned()).collect()
}

fn temp(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("anovacraft-model-views-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).display().to_string()
}

/// Partial dependence and Shapley values turn on and off as on the desktop's
/// ⋯ Options menu, the explained row follows the selection, and the
/// Shapley columns are offered to the table.
#[test]
fn model_explanations_switch_on_and_save() {
    let mut session = Session::default();
    let (id, r) = sample(&mut session, HOME, "neural-network");
    let start = ok(&mut session, "explain_options", json!({ "table": id, "report": r }))["explain"].clone();
    assert!(start.is_object(), "a predictive model can explain itself");
    ok(&mut session, "set_explain", json!({ "table": id, "report": r, "partial_dependence": false, "shapley": false }));
    let plain = titles(&mut session, &id, r);
    let on = ok(&mut session, "set_explain",
        json!({ "table": id, "report": r, "partial_dependence": true, "centred": true, "shapley": true, "row": 4 }));
    assert_eq!(on["explain"], json!({ "partial_dependence": true, "centred": true, "shapley": true, "row": 4 }));
    let shown = titles(&mut session, &id, r);
    assert!(shown.len() > plain.len(), "{shown:?}");
    assert!(shown.iter().any(|t| t.contains("Shapley")), "{shown:?}");
    assert!(shown.iter().any(|t| t.to_lowercase().contains("partial dependence")), "{shown:?}");
    let saved = ok(&mut session, "explain_options", json!({ "table": id, "report": r }))["explain"].clone();
    assert_eq!(saved["row"], 4);
    let offers = ok(&mut session, "report_columns", json!({ "table": id, "report": r }))["columns"].clone();
    let shapley: Vec<&Value> =
        offers.as_array().unwrap().iter().filter(|c| c["key"].as_str().unwrap().starts_with("shapley_")).collect();
    assert!(!shapley.is_empty(), "{offers}");
    assert!(super::super::call(&mut session, "set_explain", &json!({ "table": id, "report": r, "row": 1_000_000 })).is_err());
    // A report that is not a predictive model has no explanations.
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "distribution",
        "values": { "column": ENERGY } }));
    assert_eq!(ok(&mut session, "explain_options", json!({ "table": id, "report": 0 }))["explain"], Value::Null);
}

/// The several-responses panel: linked rows, settings that move without
/// saving, goals and constraints that are checked and saved, the searches,
/// the simulation and its saved runs.
#[test]
fn several_responses_panel_works_like_the_desktop() {
    let mut session = Session::default();
    let (id, r) = sample(&mut session, COATING, "several-responses");
    let at = |extra: Value| {
        let mut args = json!({ "table": id, "report": r });
        if let (Value::Object(a), Value::Object(e)) = (&mut args, extra) {
            a.extend(e);
        }
        args
    };
    let args = at(json!({}));
    let p = ok(&mut session, "several", args)["several"].clone();
    let responses = p["responses"].as_array().unwrap().len();
    let factors = p["factors"].as_array().unwrap().len();
    assert_eq!(responses, 3);
    assert!(p["has_goal"].as_bool().unwrap());
    assert_eq!(p["rows"].as_array().unwrap().len(), responses + 1, "a row per response, then desirability");
    assert_eq!(p["rows"][0]["panels"].as_array().unwrap().len(), factors);
    assert!(p["overall"].as_f64().is_some());

    // Moving a factor answers the panel there without saving it.
    let hi = p["factors"][0]["range"][1].as_f64().unwrap();
    let mut moved_settings = p["settings"].clone();
    moved_settings[0] = json!(hi);
    let args = at(json!({ "settings": moved_settings }));
    let moved = ok(&mut session, "several", args)["several"].clone();
    assert_eq!(moved["settings"][0].as_f64().unwrap(), hi);
    assert_ne!(moved["predicted"], p["predicted"]);
    let args = at(json!({}));
    assert_eq!(ok(&mut session, "several", args)["several"]["settings"], p["settings"]);
    // Committing saves it with the report.
    let args = at(json!({ "settings": moved_settings }));
    let saved = ok(&mut session, "several_set", args)["several"].clone();
    assert_eq!(saved["settings"][0].as_f64().unwrap(), hi);
    let args = at(json!({}));
    assert_eq!(ok(&mut session, "several", args)["several"]["settings"][0].as_f64().unwrap(), hi);

    // Goals: a bad one is refused, a good one is kept.
    let mut goals = p["goals"].clone();
    goals[0]["low"] = json!(10.0);
    goals[0]["high"] = json!(1.0);
    let args = at(json!({ "goals": goals }));
    assert!(super::super::call(&mut session, "several_set", &args).is_err());
    let mut goals = p["goals"].clone();
    goals[0]["goal"] = json!("none");
    let args = at(json!({ "goals": goals }));
    let changed = ok(&mut session, "several_set", args)["several"].clone();
    assert_eq!(changed["goals"][0]["goal"], "none");
    assert_eq!(changed["desirability"][0], Value::Null);

    // Constraints are checked against the continuous factors.
    let args = at(json!({ "constraints": "Nonsense <= " }));
    assert!(super::super::call(&mut session, "several_set", &args).is_err());
    let f0 = p["factors"][0]["name"].as_str().unwrap();
    let f1 = p["factors"][1]["name"].as_str().unwrap();
    let r0 = p["factors"][0]["range"].clone();
    let r1 = p["factors"][1]["range"].clone();
    let limit = r0[1].as_f64().unwrap() + r1[1].as_f64().unwrap();
    let text = format!("{f0} + {f1} <= {limit}");
    let args = at(json!({ "constraints": text }));
    assert_eq!(ok(&mut session, "several_set", args)["several"]["constraints"], text.as_str());

    let args = at(json!({}));
    let best = ok(&mut session, "several_best", args)["solutions"].clone();
    assert!(!best.as_array().unwrap().is_empty());
    assert_eq!(best[0]["settings"].as_array().unwrap().len(), factors);

    // Simulation: off, it leaves the report; on with noise and a limit, it
    // adds its sections.
    let args = at(json!({ "simulation": null }));
    assert_eq!(ok(&mut session, "several_set", args)["several"]["simulation"], Value::Null);
    let before = titles(&mut session, &id, r);
    let rmse = p["rmse"].clone();
    let predicted = p["predicted"][0].as_f64().unwrap();
    let variation: Vec<Value> = p["factors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| match f["range"].as_array() {
            Some(r) => json!({ "variation": "normal", "spread": (r[1].as_f64().unwrap() - r[0].as_f64().unwrap()) / 20.0 }),
            None => json!({ "variation": "fixed", "spread": 0 }),
        })
        .collect();
    let limits: Vec<Value> =
        (0..responses).map(|k| if k == 0 { json!([predicted - 1.0, Value::Null]) } else { json!([null, null]) }).collect();
    let args = at(json!({ "simulation": { "runs": 2000, "seed": 7, "factors": variation,
        "noise": rmse, "limits": limits } }));
    let sim = ok(&mut session, "several_set", args)["several"]["simulation"].clone();
    assert_eq!(sim["runs"], 2000);
    assert_eq!(sim["factors"][0]["variation"], "normal");
    let after = titles(&mut session, &id, r);
    assert!(after.len() > before.len(), "{before:?} → {after:?}");
    let args = at(json!({}));
    let robust = ok(&mut session, "several_robust", args)["several"].clone();
    assert_eq!(robust["settings"].as_array().unwrap().len(), factors);
    let args = at(json!({}));
    let runs = ok(&mut session, "several_save_runs", args)["tables"][0].clone();
    assert_eq!(runs["rows"], 2000);
    assert_eq!(runs["columns"].as_array().unwrap().len(), factors + responses);

    let path = temp("linked.svg");
    let args = at(json!({ "path": path }));
    ok(&mut session, "several_figure", args);
    assert!(std::fs::read_to_string(&path).unwrap().starts_with("<svg") || std::fs::read_to_string(&path).unwrap().contains("<svg"));
}

/// The Response Explorer and a drawing the phone made are saved as figure
/// files in every format.
#[test]
fn explorer_and_drawings_save_as_figures() {
    let mut session = Session::default();
    let (id, r) = sample(&mut session, HOME, "neural-network");
    let switches = ok(&mut session, "report_options", json!({ "table": id, "report": r }))["switches"].clone();
    let key = switches.as_array().unwrap().iter().find(|s| s["label"] == "Response Explorer").unwrap()["key"].clone();
    ok(&mut session, "set_report_option", json!({ "table": id, "report": r, "key": key, "on": true }));
    let e = ok(&mut session, "explorer", json!({ "table": id, "report": r }))["explorer"].clone();
    assert_eq!(e["defaults"], e["settings"]);
    for ext in ["png", "svg", "pdf", "eps"] {
        let path = temp(&format!("explorer.{ext}"));
        ok(&mut session, "explorer_figure", json!({ "table": id, "report": r, "settings": e["settings"], "path": path }));
        assert!(std::fs::metadata(&path).unwrap().len() > 200, "{ext}");
    }
    let bad = temp("explorer.txt");
    assert!(super::super::call(&mut session, "explorer_figure", &json!({ "table": id, "report": r, "path": bad })).is_err());

    let shapes = json!([
        { "fill": [[10, 10], [100, 10], [100, 80]], "color": [200, 100, 50, 255] },
        { "line": [[0, 0], [120, 90]], "color": [0, 0, 0, 160], "width": 1.5, "dashed": true },
        { "text": "Hardness", "at": [60, 95], "anchor": [0.5, 0], "size": 11, "color": [20, 20, 20, 255] },
    ]);
    let path = temp("surface.svg");
    ok(&mut session, "scene_figure", json!({ "shapes": shapes, "width": 120, "height": 100,
        "title": "3-D Response Surface", "path": path }));
    let svg = std::fs::read_to_string(&path).unwrap();
    assert!(svg.contains("Hardness") && svg.contains("3-D Response Surface"), "{svg}");
    for ext in ["png", "pdf", "eps"] {
        let path = temp(&format!("surface.{ext}"));
        ok(&mut session, "scene_figure", json!({ "shapes": shapes, "width": 120, "height": 100, "title": "", "path": path }));
        assert!(std::fs::metadata(&path).unwrap().len() > 100, "{ext}");
    }
}

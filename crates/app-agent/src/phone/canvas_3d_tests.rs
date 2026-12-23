//! Tests of the iPhone app's 3-D views, contour look and graph canvas
//! extras (`three_d` and `graph::extras`).

use super::*;

const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";
const HILLSIDE: &str = "Hillside survey (invented) — 3-D scatter, contour and surface plots";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anovacraft-phone-3d-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A contour and surface plot shows its 3-D surface through the `surface`
/// command, with the report's switches for the 3-D view, which change what
/// the surface answer holds.
#[test]
fn data_surface_draws_in_three_d_with_its_switches() {
    let mut s = Session::default();
    let id = sample(&mut s, HILLSIDE);
    let report = ok(&mut s, "report", json!({ "table": id, "report": 0 }));
    assert_eq!(report["surface"], true);
    assert_eq!(report["surface_title"], "3-D Surface");
    let switches = report["view_switches"].as_array().unwrap();
    assert_eq!(switches.len(), 6);
    let surface = ok(&mut s, "surface", json!({ "table": id, "report": 0 }))["surface"].clone();
    assert_eq!(surface["wireframe"], false);
    assert_eq!(surface["response"], "Elevation (m)");
    assert!(surface["xs"].as_array().unwrap().len() > 8);
    assert!(!surface["floor"].as_array().unwrap().is_empty());
    assert_eq!(surface["points"].as_array().unwrap().len(), 140);
    assert_eq!(surface["ramp"].as_array().unwrap().len(), 33);
    for key in ["filled", "floor_map", "points"] {
        ok(&mut s, "set_report_option", json!({ "table": id, "report": 0, "key": key, "on": false }));
    }
    let surface = ok(&mut s, "surface", json!({ "table": id, "report": 0 }))["surface"].clone();
    assert_eq!(surface["wireframe"], true);
    assert!(surface["floor"].as_array().unwrap().is_empty());
    assert!(surface["points"].as_array().unwrap().is_empty());
    // The third report turns its 3-D surface off.
    let off = ok(&mut s, "report", json!({ "table": id, "report": 2 }));
    assert_eq!(off["surface"], false);
    assert!(ok(&mut s, "surface", json!({ "table": id, "report": 2 }))["surface"].is_null());
    // The angle the view is left at is kept with the report.
    ok(&mut s, "set_view3d", json!({ "table": id, "report": 0, "turn": 40.0, "tilt": 15.0 }));
    let surface = ok(&mut s, "surface", json!({ "table": id, "report": 0 }))["surface"].clone();
    assert_eq!(surface["camera"]["turn"], 40.0);
    assert_eq!(surface["camera"]["tilt"], 15.0);
}

/// The 3-D scatter plot hands over every row's position, colour, size and
/// marker with the key, and keeps its angle and drop lines.
#[test]
fn scatter_3d_hands_over_points_key_and_view() {
    let mut s = Session::default();
    let id = sample(&mut s, HILLSIDE);
    let report = ok(&mut s, "report", json!({ "table": id, "report": 1 }));
    assert_eq!(report["scatter3d"], true);
    assert_eq!(report["view_switches"][0]["key"], "drop_lines");
    let scatter = ok(&mut s, "scatter3d", json!({ "table": id, "report": 1 }))["scatter"].clone();
    let points = scatter["points"].as_array().unwrap();
    assert_eq!(points.len(), 140);
    assert!(points.iter().all(|p| p["at"].as_array().unwrap().iter().all(Value::is_number)));
    let radii: Vec<f64> = points.iter().map(|p| p["r"].as_f64().unwrap()).collect();
    assert!(radii.iter().all(|r| (3.5..=10.0).contains(r)));
    assert!(radii.iter().any(|r| *r < 5.0) && radii.iter().any(|r| *r > 8.0), "sized by depth");
    let levels = scatter["color"]["levels"].as_array().unwrap();
    assert!(levels.len() >= 2);
    // Each soil type has its own colour and marker, as on the desktop.
    assert_ne!(levels[0]["shape"], levels[1]["shape"]);
    assert_eq!(scatter["size"]["title"], "Soil depth (cm)");
    assert_eq!(scatter["drop_lines"], true);
    assert_eq!(scatter["camera"]["turn"], -30.0);
    ok(&mut s, "set_report_option", json!({ "table": id, "report": 1, "key": "drop_lines", "on": false }));
    ok(&mut s, "set_view3d", json!({ "table": id, "report": 1, "turn": 75.0, "tilt": 40.0 }));
    let scatter = ok(&mut s, "scatter3d", json!({ "table": id, "report": 1 }))["scatter"].clone();
    assert_eq!(scatter["drop_lines"], false);
    assert_eq!(scatter["camera"]["turn"], 75.0);
    // Hidden rows are left out.
    ok(&mut s, "set_rows", json!({ "table": id, "action": "select", "rows": [0, 1, 2] }));
    ok(&mut s, "set_rows", json!({ "table": id, "action": "hide" }));
    let scatter = ok(&mut s, "scatter3d", json!({ "table": id, "report": 1 }))["scatter"].clone();
    assert_eq!(scatter["points"].as_array().unwrap().len(), 137);
    // Other reports have no 3-D scatter.
    assert!(ok(&mut s, "scatter3d", json!({ "table": id, "report": 0 }))["scatter"].is_null());
}

/// The contour look is read and set per report, redraws the contour plot
/// and colours the 3-D surface; null goes back to the default.
#[test]
fn contour_look_is_set_per_report() {
    let mut s = Session::default();
    let id = sample(&mut s, HILLSIDE);
    let report = ok(&mut s, "report", json!({ "table": id, "report": 0 }));
    let contour = report["sections"].as_array().unwrap().iter().find(|s| s["contours"] == true).cloned().unwrap();
    let before = ok(&mut s, "contour_style", json!({ "table": id, "report": 0 }));
    assert_eq!(before["default"], true);
    assert_eq!(before["levels"], 12);
    assert_eq!(before["scales"].as_array().unwrap().len(), 5);
    let ramp_before = ok(&mut s, "surface", json!({ "table": id, "report": 0 }))["surface"]["ramp"].clone();
    let style = json!({ "fill": true, "lines": true, "labels": false, "scale": "diverging", "reverse": true,
                        "opacity": 0.6, "levels": 5, "centre": 50.0 });
    ok(&mut s, "set_contour_style", json!({ "table": id, "report": 0, "style": style }));
    let after = ok(&mut s, "contour_style", json!({ "table": id, "report": 0 }));
    assert_eq!(after["default"], false);
    assert_eq!(after["style"]["scale"], "diverging");
    assert_eq!(after["style"]["levels"], 5);
    assert_eq!(after["style"]["centre"], 50.0);
    let report = ok(&mut s, "report", json!({ "table": id, "report": 0 }));
    let redrawn = report["sections"].as_array().unwrap().iter().find(|s| s["contours"] == true).cloned().unwrap();
    assert_ne!(redrawn["title"], contour["title"], "fewer levels change the title's spacing");
    let ramp_after = ok(&mut s, "surface", json!({ "table": id, "report": 0 }))["surface"]["ramp"].clone();
    assert_ne!(ramp_before, ramp_after);
    ok(&mut s, "set_contour_style", json!({ "table": id, "report": 0, "style": null }));
    assert_eq!(ok(&mut s, "contour_style", json!({ "table": id, "report": 0 }))["default"], true);
    // A report without contours says so.
    assert!(call(&mut s, "contour_style", &json!({ "table": id, "report": 1 })).is_err());
}

/// The graph canvas extras: reference lines and bands, annotations, the key
/// editor, column pickers, filter stepping, axis settings, selection on the
/// picture and pipeline files.
#[test]
fn graph_canvas_extras() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let mut view = ok(&mut s, "graph_new", json!({ "table": id }));
    let edit = |s: &mut Session, view: &mut Value, e: Value| {
        *view = ok(s, "graph_edit", json!({ "table": id, "spec": view["spec"], "edit": e }));
    };
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "x", "column": "Light hours" }));
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "y", "column": "Height" }));
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "color", "column": "Fertilizer" }));

    // Reference lines and bands, typed or from a statistic.
    edit(&mut s, &mut view, json!({ "op": "reference",
        "lines": [{ "orientation": "horizontal", "value": 20.0, "label": "Target" },
                  { "orientation": "vertical", "value": { "stat": "quantile", "parameter": 0.25 }, "pattern": "dotted" }],
        "bands": [{ "orientation": "horizontal", "from": { "stat": "mean-sd", "parameter": -1.0 },
                    "to": { "stat": "mean-sd", "parameter": 1.0 }, "color": "#2e8c60", "opacity": 0.3 }] }));
    assert_eq!(view["reference"]["lines"].as_array().unwrap().len(), 2);
    assert_eq!(view["reference"]["lines"][1]["value"]["parameter"], 0.25);
    assert_eq!(view["reference"]["bands"][0]["color"], "#2e8c60");
    assert_eq!(view["statistics"].as_array().unwrap().len(), 7);
    assert!(call(&mut s, "graph_edit", &json!({ "table": id, "spec": view["spec"],
        "edit": { "op": "reference", "lines": [{ "pattern": "wavy" }] } })).is_err());

    // Selection on the picture: the whole picture boxed or lassoed takes
    // every drawn row; a tap on empty margin takes none.
    let size = json!({ "table": id, "spec": view["spec"], "width": 360, "height": 270 });
    let picture = ok(&mut s, "graph_picture", size.clone());
    assert_eq!(picture["width"], 360.0);
    let n = s.document(&id).unwrap().project.table.n_rows();
    let hit = |s: &mut Session, points: Value, mode: &str| -> Vec<u64> {
        let mut args = size.clone();
        args["points"] = points;
        args["mode"] = json!(mode);
        ok(s, "graph_hit", args)["rows"].as_array().unwrap().iter().map(|r| r.as_u64().unwrap()).collect()
    };
    let areas = graph::extras_areas(&s, &id, &view["spec"], 360.0, 270.0);
    assert_eq!(areas.len(), 1);
    let [x0, y0, x1, y1] = areas[0];
    assert_eq!(hit(&mut s, json!([[x0 + 1.0, y0 + 1.0], [x1 - 1.0, y1 - 1.0]]), "box").len(), n);
    let lasso = json!([[x0 + 0.5, y0 + 0.5], [x1 - 0.5, y0 + 0.5], [x1 - 0.5, y1 - 0.5], [x0 + 0.5, y1 - 0.5]]);
    assert_eq!(hit(&mut s, lasso, "lasso").len(), n);
    let left_half = json!([[x0 + 0.5, y0 + 0.5], [0.5 * (x0 + x1), y1 - 0.5]]);
    let some = hit(&mut s, left_half, "box").len();
    assert!(some > 0 && some < n);
    assert!(hit(&mut s, json!([[2.0, 2.0]]), "tap").is_empty());

    // Annotations placed on the picture land in data units on the panel.
    let centre = json!([0.5 * (x0 + x1), 0.5 * (y0 + y1)]);
    edit(&mut s, &mut view, json!({ "op": "annotate", "shape": "arrow", "at": centre, "to": [x1 - 10.0, y0 + 10.0],
                                     "width": 360, "height": 270, "text": "Outlier" }));
    edit(&mut s, &mut view, json!({ "op": "annotate", "shape": "text", "at": centre, "width": 360, "height": 270,
                                     "text": "Middle" }));
    assert_eq!(view["annotations"].as_array().unwrap().len(), 2);
    let at = view["spec"]["axes"]["style"]["annotations"]["items"][1]["at"].clone();
    let light: Vec<f64> = s.document(&id).unwrap().project.table.find("Light hours")
        .and_then(|i| s.document(&id).unwrap().project.table.column(i)).unwrap().as_numeric().unwrap().to_vec();
    let (lo, hi) = light.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    let x = at[0].as_f64().unwrap();
    assert!(x > lo && x < hi, "{x} within the data's {lo}–{hi}");
    edit(&mut s, &mut view, json!({ "op": "annotation_text", "index": 0, "text": "High" }));
    assert_eq!(view["annotations"][0]["text"], "High");
    edit(&mut s, &mut view, json!({ "op": "annotation_remove", "index": 1 }));
    assert_eq!(view["annotations"].as_array().unwrap().len(), 1);
    assert!(call(&mut s, "graph_edit", &json!({ "table": id, "spec": view["spec"],
        "edit": { "op": "annotate", "shape": "text", "at": [1.0, 1.0], "width": 360, "height": 270 } })).is_err());

    // The key editor: rename, hide and reorder entries, then reset.
    let entries = view["key"].as_array().unwrap().clone();
    assert!(entries.len() >= 2);
    let (first, second) = (entries[0]["id"].clone(), entries[1]["id"].clone());
    edit(&mut s, &mut view, json!({ "op": "key_rename", "id": first, "text": "Control" }));
    assert_eq!(view["key"][0]["text"], "Control");
    edit(&mut s, &mut view, json!({ "op": "key_hide", "id": second, "hidden": true }));
    assert_eq!(view["key"][1]["shown"], false);
    edit(&mut s, &mut view, json!({ "op": "key_move", "id": second, "earlier": true }));
    assert_eq!(view["key"][0]["id"], second);
    edit(&mut s, &mut view, json!({ "op": "key_reset" }));
    assert_eq!(view["key"][0]["id"], first);
    assert_eq!(view["key"][0]["text"], entries[0]["generated"]);

    // A column picker on the Y axis steps through the table's columns.
    edit(&mut s, &mut view, json!({ "op": "switcher_add", "role": "y", "slot": 0 }));
    let picker = view["switchers"][0].clone();
    assert_eq!(picker["label"], "Y axis");
    assert_eq!(picker["current"], "Height");
    assert!(picker["choices"].as_array().unwrap().contains(&json!("Light hours")));
    edit(&mut s, &mut view, json!({ "op": "switcher_step", "index": 0, "steps": 1 }));
    assert_ne!(view["switchers"][0]["current"], "Height");
    edit(&mut s, &mut view, json!({ "op": "switcher_pick", "index": 0, "column": "Height" }));
    assert_eq!(view["shelves"][1]["columns"][0], "Height");
    edit(&mut s, &mut view, json!({ "op": "switcher_choices", "index": 0, "choices": ["Height", "Light hours"] }));
    assert_eq!(view["switchers"][0]["choices"].as_array().unwrap().len(), 2);
    edit(&mut s, &mut view, json!({ "op": "switcher_remove", "index": 0 }));
    assert!(view["switchers"].as_array().unwrap().is_empty());

    // Stepping a filter condition shows one level at a time.
    edit(&mut s, &mut view, json!({ "op": "filter_add", "column": "Fertilizer" }));
    edit(&mut s, &mut view, json!({ "op": "filter_step", "index": 0, "steps": 1 }));
    let c = view["filter"]["conditions"][0].clone();
    assert_eq!(c["levels"].as_array().unwrap().len(), 1);
    let n_levels = c["all"].as_array().unwrap().len();
    assert_eq!(c["step"], json!([1, n_levels]));
    edit(&mut s, &mut view, json!({ "op": "filter_step", "index": 0, "steps": 1 }));
    assert_eq!(view["filter"]["conditions"][0]["step"], json!([2, n_levels]));
    edit(&mut s, &mut view, json!({ "op": "filter_remove", "index": 0 }));

    // Axis settings: a typed range, ticks, grid and a break.
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "range", "value": [0.0, 60.0] }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "major", "value": 10.0 }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "minor", "value": "4" }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "x", "key": "grid", "value": "major-and-minor" }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "x", "key": "tick_labels", "value": false }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "break", "value": [30.0, 40.0] }));
    let axes = view["axes"].clone();
    assert_eq!(axes["y"]["range"], json!([0.0, 60.0]));
    assert_eq!(axes["y"]["major"], 10.0);
    assert_eq!(axes["y"]["minor"], "4");
    assert_eq!(axes["x"]["grid"], "major-and-minor");
    assert_eq!(axes["x"]["tick_labels"], false);
    assert_eq!(axes["y"]["break"], json!([30.0, 40.0]));
    let picture = ok(&mut s, "graph_picture", json!({ "table": id, "spec": view["spec"], "width": 360 }));
    assert!(picture["png"].as_str().unwrap().len() > 1000);
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "break", "value": null }));
    edit(&mut s, &mut view, json!({ "op": "axis", "axis": "y", "key": "range", "value": null }));
    assert!(view["axes"]["y"]["break"].is_null() && view["axes"]["y"]["range"].is_null());

    // Pipeline files: saved and opened on a table with the same columns;
    // a table without them is refused.
    let path = temp("pipeline").join("growth.graph.json");
    ok(&mut s, "graph_pipeline_save", json!({ "spec": view["spec"], "path": path.display().to_string() }));
    let opened = ok(&mut s, "graph_pipeline_open", json!({ "table": id, "path": path.display().to_string() }));
    assert_eq!(opened["spec"], view["spec"]);
    let other = sample(&mut s, HILLSIDE);
    let refused = call(&mut s, "graph_pipeline_open", &json!({ "table": other, "path": path.display().to_string() }));
    assert!(refused.unwrap_err().to_string().contains("Light hours"));
}

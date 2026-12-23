//! Tests of the iPhone app's File menu, graph builder, dashboards and
//! figure pages (`project`, `files`, `graph`, `dashboards`, `figure`).

use crate::phone::tests::save_as;
use super::*;

const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";
const RESISTIVITY: &str = "Silicon resistivity (NIST) — one-way ANOVA";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anovacraft-phone-files-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn columns(session: &Session, id: &str) -> Vec<String> {
    session.document(id).unwrap().project.table.columns().iter().map(|c| c.name.clone()).collect()
}

/// A project opened from a file keeps its notes and dashboards, and Save
/// writes every table with its reports and the parts edited on the phone.
#[test]
fn save_writes_the_whole_project() {
    let mut s = Session::default();
    let a = sample(&mut s, PLANTS);
    let b = sample(&mut s, RESISTIVITY);
    let dir = temp("save");
    let path = dir.join("two.acraft");
    save_as(&mut s, &json!({ "path": path.display().to_string(), "tables": [a, b] }));
    let mut s = Session::default();
    let opened = ok(&mut s, "open", json!({ "path": path.display().to_string() }));
    let ids: Vec<String> = opened["tables"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    let attached = ok(&mut s, "project_attach", json!({ "tables": ids, "path": path.display().to_string() }));
    let key = attached["project"].as_str().unwrap().to_owned();
    assert_eq!(attached["info"]["changed"], false);
    ok(&mut s, "set_notes", json!({ "project": key, "text": "Checked on the phone" }));
    let d = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "Summary" }));
    let did = d["id"].as_str().unwrap().to_owned();
    ok(&mut s, "dashboard_edit", json!({ "project": key, "dashboard": did, "edit": { "op": "add_report", "table": ids[0], "report": 0 } }));
    let info = ok(&mut s, "project", json!({ "project": key }));
    assert_eq!(info["changed"], true);
    ok(&mut s, "save_project", json!({ "project": key }));
    let (file, _) = app_model::project::load_project_file_noting(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(file.notes, "Checked on the phone");
    assert_eq!(file.tables.len(), 2);
    assert_eq!(file.dashboards.len(), 1);
    assert_eq!(file.dashboards[0].tiles.len(), 1);
    assert_eq!(file.tables[0].reports.len(), s.document(&ids[0]).unwrap().project.reports.len());
    assert_eq!(ok(&mut s, "project", json!({ "project": key }))["changed"], false);
    // Save as moves the project to the new file; a template drops the data.
    let other = dir.join("copy.acraft");
    ok(&mut s, "save_project", json!({ "project": key, "path": other.display().to_string() }));
    assert_eq!(ok(&mut s, "project", json!({ "project": key }))["path"], other.display().to_string());
    let template = dir.join("t.acrafttemplate");
    ok(&mut s, "save_template", json!({ "project": key, "path": template.display().to_string() }));
    let info = ok(&mut s, "template_info", json!({ "path": template.display().to_string(), "tables": ids }));
    assert_eq!(info["tables"].as_array().unwrap().len(), 2);
    let built = ok(&mut s, "new_from_template", json!({ "path": template.display().to_string(), "tables": ids }));
    assert_eq!(built["tables"].as_array().unwrap().len(), 2);
    let new_key = built["project"].as_str().unwrap();
    assert_eq!(ok(&mut s, "project", json!({ "project": new_key }))["dashboards"].as_array().unwrap().len(), 1);
    // A table shown on a dashboard cannot be removed from the project.
    assert!(call(&mut s, "remove_table", &json!({ "project": key, "table": ids[0] })).is_err());
    ok(&mut s, "remove_table", json!({ "project": key, "table": ids[1] }));
    assert!(s.document(&ids[1]).is_none());
}

/// New tables: empty, from copied cells, and data files read with chosen
/// settings; exports of data, pictures and reports.
#[test]
fn new_tables_and_exports() {
    let mut s = Session::default();
    let empty = ok(&mut s, "new_table", json!({}));
    assert_eq!(empty["tables"][0]["rows"], 0);
    let pasted = ok(&mut s, "table_from_text", json!({ "text": "Dose\tResponse\n1\t2.5\n2\t3.1\n3\t4.0\n" }));
    let id = pasted["tables"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(columns(&s, &id), ["Dose", "Response"]);
    let dir = temp("exports");
    for (format, name) in [("csv", "d.csv"), ("tsv", "d.tsv"), ("json", "d.json"), ("xlsx", "d.xlsx")] {
        let path = dir.join(name);
        ok(&mut s, "export_data", json!({ "table": id, "format": format, "path": path.display().to_string() }));
        assert!(std::fs::metadata(&path).unwrap().len() > 0, "{format}");
    }
    // A text file whose table starts on its third line.
    let csv = dir.join("offset.csv");
    std::fs::write(&csv, "Lab report\n\nA,B\n1,2\n3,4\n").unwrap();
    let preview = ok(&mut s, "open_preview", json!({ "path": csv.display().to_string() }));
    assert_eq!(preview["kind"], "text");
    let read = ok(&mut s, "open_with", json!({ "path": csv.display().to_string(), "options": { "header_row": 3 } }));
    let t = read["tables"][0]["id"].as_str().unwrap().to_owned();
    assert_eq!(columns(&s, &t), ["A", "B"]);
    // A picture from x, y and a value.
    let pixels = ok(&mut s, "table_from_text", json!({ "text": "x,y,Grey\n0,0,0\n1,0,1\n0,1,2\n1,1,3\n" }));
    let p = pixels["tables"][0]["id"].as_str().unwrap().to_owned();
    let cols = ok(&mut s, "image_columns", json!({ "table": p }));
    assert_eq!(cols["value"], "Grey");
    let png = dir.join("i.png");
    let written = ok(&mut s, "export_image", json!({ "table": p, "x": "x", "y": "y", "value": "Grey", "path": png.display().to_string() }));
    assert_eq!(written["width"], 2);
    // Every report of a sample in one document, in each format.
    let plants = sample(&mut s, PLANTS);
    for ext in ["pdf", "html", "docx", "md"] {
        let path = dir.join(format!("all.{ext}"));
        let out = ok(&mut s, "export_reports", json!({ "table": plants, "path": path.display().to_string(), "paper": "a4" }));
        assert!(!out["files"].as_array().unwrap().is_empty());
        assert!(std::fs::metadata(&path).unwrap().len() > 100, "{ext}");
    }
    // The drivers this build carries (the app turns on all three).
    let kinds = ok(&mut s, "database_kinds", json!({}));
    assert!(kinds["kinds"].is_array());
}

/// The graph builder: shelves, layers, every layer setting and chart form
/// change the graph as the desktop canvas does, and the graph draws, saves
/// and reopens.
#[test]
fn graph_builder_edits_draw_and_save() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let cols = columns(&s, &id);
    let mut view = ok(&mut s, "graph_new", json!({ "table": id }));
    assert_eq!(view["empty"], true);
    let edit = |s: &mut Session, view: &mut Value, e: Value| {
        *view = ok(s, "graph_edit", json!({ "table": id, "spec": view["spec"], "edit": e }));
    };
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "x", "column": cols[1] }));
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "y", "column": cols[2] }));
    edit(&mut s, &mut view, json!({ "op": "assign", "role": "color", "column": cols[0] }));
    assert_eq!(view["shelves"][0]["columns"][0], cols[1].as_str());
    // Every layer turns on, and every setting it shows takes each of its
    // choices (or a value in its range) and reads back.
    let layers: Vec<String> =
        view["layers"].as_array().unwrap().iter().map(|l| l["key"].as_str().unwrap().to_owned()).collect();
    assert_eq!(layers.len(), 19);
    for layer in &layers {
        edit(&mut s, &mut view, json!({ "op": "layer", "layer": layer, "on": true }));
        let on = view["layers"].as_array().unwrap().iter().find(|l| &l["key"] == layer).unwrap()["on"].clone();
        assert_eq!(on, true, "{layer}");
        let fields = view["settings"].as_array().unwrap().iter().find(|g| &g["layer"] == layer).map(|g| g["fields"].clone());
        for field in fields.and_then(|f| f.as_array().cloned()).unwrap_or_default() {
            let key = field["key"].as_str().unwrap();
            let values: Vec<Value> = match field["kind"].as_str().unwrap() {
                "switch" => vec![json!(true), json!(false)],
                "choice" => field["choices"].as_array().unwrap().iter().map(|c| c["value"].clone()).collect(),
                "number" | "whole" | "optional" => vec![field["min"].clone(), field["max"].clone()],
                "several" => vec![json!([field["choices"][0]["value"].clone()])],
                "texts" => vec![json!(["2 + x"])],
                other => panic!("unknown kind {other}"),
            };
            for v in values {
                edit(&mut s, &mut view, json!({ "op": "set", "layer": layer, "key": key, "value": v }));
            }
        }
        edit(&mut s, &mut view, json!({ "op": "layer", "layer": layer, "on": false }));
    }
    edit(&mut s, &mut view, json!({ "op": "layer", "layer": "points", "on": true }));
    edit(&mut s, &mut view, json!({ "op": "layer", "layer": "fit", "on": true }));
    edit(&mut s, &mut view, json!({ "op": "set", "layer": "fit", "key": "degree", "value": 2 }));
    assert_eq!(view["spec"]["fit"]["degree"], 2);
    edit(&mut s, &mut view, json!({ "op": "scale", "axis": "x", "value": "log10" }));
    edit(&mut s, &mut view, json!({ "op": "title", "which": "title", "value": "Growth" }));
    edit(&mut s, &mut view, json!({ "op": "filter_add", "column": cols[0] }));
    assert_eq!(view["filter"]["conditions"].as_array().unwrap().len(), 1);
    edit(&mut s, &mut view, json!({ "op": "filter_remove", "index": 0 }));
    let picture = ok(&mut s, "graph_picture", json!({ "table": id, "spec": view["spec"], "width": 360, "height": 480 }));
    assert!(picture["png"].as_str().unwrap().len() > 1000);
    // Every chart form with its settings.
    let forms: Vec<String> = view["forms"].as_array().unwrap().iter().map(|f| f["value"].as_str().unwrap().to_owned()).collect();
    for form in &forms {
        let mut v = view.clone();
        edit(&mut s, &mut v, json!({ "op": "form", "form": form }));
        assert_eq!(&v["form"], form);
        for field in v["form_fields"].as_array().cloned().unwrap_or_default() {
            let value = match field["kind"].as_str().unwrap() {
                "switch" => json!(true),
                "choice" => field["choices"][0]["value"].clone(),
                _ => field["max"].clone(),
            };
            edit(&mut s, &mut v, json!({ "op": "set", "form": form, "key": field["key"], "value": value }));
        }
    }
    let saved = ok(&mut s, "graph_save", json!({ "table": id, "spec": view["spec"] }));
    assert_eq!(saved["report"], 0);
    assert_eq!(s.phone_added.get(&id), Some(&1));
    let reopened = ok(&mut s, "graph_open", json!({ "table": id, "report": 0 }));
    assert_eq!(reopened["spec"], view["spec"]);
    let dir = temp("graph");
    for ext in ["png", "svg", "pdf", "eps"] {
        let path = dir.join(format!("g.{ext}"));
        ok(&mut s, "graph_export", json!({ "table": id, "spec": view["spec"], "path": path.display().to_string() }));
        assert!(std::fs::metadata(&path).unwrap().len() > 100, "{ext}");
    }
}

/// Dashboards: tiles from reports and notes, filters and pickers, widths
/// and order, plots on the filtered rows, and the HTML page.
#[test]
fn dashboards_build_filter_and_export() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let attached = ok(&mut s, "project_attach", json!({ "tables": [id] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    let d = ok(&mut s, "dashboard_new", json!({ "project": key }));
    let did = d["id"].as_str().unwrap().to_owned();
    let edit = |s: &mut Session, e: Value| ok(s, "dashboard_edit", json!({ "project": key, "dashboard": did, "edit": e }));
    edit(&mut s, json!({ "op": "add_text", "text": "Plant study", "heading": true }));
    let view = edit(&mut s, json!({ "op": "add_report", "table": id, "report": 0 }));
    assert_eq!(view["tiles"].as_array().unwrap().len(), 2);
    let report = view["tiles"].as_array().unwrap().iter().find(|t| t["kind"] == "report").unwrap().clone();
    let tile = report["id"].as_u64().unwrap();
    assert!(report["error"].is_null(), "{report}");
    // The tile shown live: its report as the report screen has it.
    let live = ok(&mut s, "dashboard_tile", json!({ "project": key, "dashboard": did, "tile": tile }));
    let shown = ok(&mut s, "report", json!({ "table": live["table"], "report": live["report"] }));
    assert_eq!(shown["title"], report["title"]);
    let plot = shown["sections"].as_array().unwrap().iter().find(|s| s["kind"] == "chart");
    let plot = plot.expect("a plot section");
    {
        let png = ok(&mut s, "dashboard_plot", json!({ "project": key, "dashboard": did, "tile": tile, "section": plot["title"], "width": 340 }));
        assert!(png["png"].as_str().unwrap().len() > 1000);
    }
    let column = columns(&s, &id)[0].clone();
    let levels = ok(&mut s, "levels", json!({ "table": id, "column": column }))["levels"].clone();
    let view = edit(&mut s, json!({ "op": "filter", "column": column, "levels": [levels[0].clone()] }));
    assert!(view["tiles"].as_array().unwrap().iter().any(|t| t["meta"].as_str().is_some_and(|m| m.contains(" of "))));
    edit(&mut s, json!({ "op": "width", "tile": tile, "columns": 6 }));
    let view = edit(&mut s, json!({ "op": "move", "tile": tile, "up": true }));
    assert_eq!(view["tiles"][0]["id"], tile);
    assert_eq!(view["tiles"][0]["area"]["width"], 6);
    edit(&mut s, json!({ "op": "remove_filter", "column": column }));
    edit(&mut s, json!({ "op": "rename", "name": "Overview" }));
    let path = temp("dash").join("d.html");
    ok(&mut s, "dashboard_export", json!({ "project": key, "dashboard": did, "path": path.display().to_string() }));
    assert!(std::fs::read_to_string(&path).unwrap().contains("Overview"));
    let project = ok(&mut s, "dashboard_remove", json!({ "project": key, "dashboard": did }));
    assert!(project["dashboards"].as_array().unwrap().is_empty());
}

/// A dashboard made from the setup page's picks: named, with its text and
/// report tiles in order; a bad pick adds no dashboard.
#[test]
fn dashboard_new_takes_the_picked_tiles() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let attached = ok(&mut s, "project_attach", json!({ "tables": [id] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    let tiles = json!([
        { "op": "add_text", "text": "Plant study", "heading": true },
        { "op": "add_report", "table": id, "report": 0 }
    ]);
    let d = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "Overview", "tiles": tiles }));
    assert_eq!(d["name"], "Overview");
    let kinds: Vec<&str> = d["tiles"].as_array().unwrap().iter().map(|t| t["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["text", "report"]);
    s.phone_projects.get_mut(&key).unwrap().changed = false;
    let bad = json!([{ "op": "add_report", "table": id, "report": 99 }]);
    assert!(call(&mut s, "dashboard_new", &json!({ "project": key, "tiles": bad })).is_err());
    assert!(!s.phone_projects[&key].changed, "nothing changed");
    let project = ok(&mut s, "project", json!({ "project": key }));
    assert_eq!(project["dashboards"].as_array().unwrap().len(), 1);
}

/// A dashboard's report tile opens live as a working table: the report
/// commands (sections, explorer, 3-D surface) run on the dashboard's
/// filtered rows, and opening it again after a filter keeps its id.
#[test]
fn dashboard_tiles_open_live() {
    let mut s = Session::default();
    let id = sample(&mut s, super::tests::LONGLEY);
    ok(&mut s, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed", "Armed forces"] } }));
    let switches = ok(&mut s, "report_options", json!({ "table": id, "report": 0 }))["switches"].clone();
    for label in ["Response Explorer", "3-D surface profiler"] {
        let Some(sw) = switches.as_array().unwrap().iter().find(|w| w["label"] == label) else { continue };
        ok(&mut s, "set_report_option", json!({ "table": id, "report": 0, "key": sw["key"], "on": true }));
    }
    let attached = ok(&mut s, "project_attach", json!({ "tables": [id] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    let tiles = json!([{ "op": "add_report", "table": id, "report": 0 }]);
    let d = ok(&mut s, "dashboard_new", json!({ "project": key, "tiles": tiles }));
    let (did, tile) = (d["id"].clone(), d["tiles"][0]["id"].clone());
    let open = ok(&mut s, "dashboard_tile", json!({ "project": key, "dashboard": did, "tile": tile }));
    let live = open["table"].as_str().unwrap().to_owned();
    assert_ne!(live, id);
    let report = ok(&mut s, "report", json!({ "table": live, "report": 0 }));
    assert!(report["sections"].as_array().unwrap().iter().any(|x| !x["chart"].is_null()), "{report}");
    assert_eq!(report["explorer"], true);
    assert!(!ok(&mut s, "explorer", json!({ "table": live, "report": 0 }))["explorer"].is_null());
    assert!(!ok(&mut s, "surface", json!({ "table": live, "report": 0 }))["surface"].is_null());
    // A filter: the same working table, now with rows left out.
    ok(&mut s, "dashboard_edit", json!({ "project": key, "dashboard": did,
        "edit": { "op": "filter", "column": "GNP", "min": 0.0, "max": 400.0 } }));
    let again = ok(&mut s, "dashboard_tile", json!({ "project": key, "dashboard": did, "tile": tile }));
    assert_eq!(again["table"], live.as_str());
    let doc = s.document(&live).unwrap();
    assert!((0..doc.project.table.n_rows()).any(|r| doc.project.rows.is_excluded(r)));
    // Removing the dashboard closes the working table.
    ok(&mut s, "dashboard_remove", json!({ "project": key, "dashboard": did }));
    assert!(s.document(&live).is_none());
}

/// A figure page of a report plot and a graph: a preview and each file
/// format.
#[test]
fn figure_page_previews_and_writes() {
    let mut s = Session::default();
    let id = sample(&mut s, PLANTS);
    let report = ok(&mut s, "report", json!({ "table": id, "report": 0 }));
    let plot = report["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["kind"] == "plot" || s["kind"] == "chart")
        .expect("a plot")["title"]
        .clone();
    let cols = columns(&s, &id);
    let mut graph = ok(&mut s, "graph_new", json!({ "table": id }));
    graph = ok(&mut s, "graph_edit", json!({ "table": id, "spec": graph["spec"], "edit": { "op": "assign", "role": "x", "column": cols[1] } }));
    let panels = json!([
        { "table": id, "report": 0, "section": plot, "span": 1 },
        { "table": id, "spec": graph["spec"], "span": 1 }
    ]);
    let preview = ok(&mut s, "figure_page", json!({ "panels": panels, "page": { "columns": 2, "title": "Figure 1" } }));
    assert_eq!(preview["missing"], 0);
    assert!(preview["png"].as_str().unwrap().len() > 1000);
    let dir = temp("figure");
    for ext in ["png", "svg", "pdf", "eps"] {
        let path = dir.join(format!("f.{ext}"));
        ok(&mut s, "figure_page", json!({ "panels": panels, "path": path.display().to_string(), "output": { "dpi": 150 } }));
        assert!(std::fs::metadata(&path).unwrap().len() > 100, "{ext}");
    }
}

/// A scatterplot matrix (several X columns, no Y) draws its panels: the
/// picture is as tall as square panels across the full width need, instead
/// of the phone's 4 × 3 box, where the 4 × 4 panels had no room.
#[test]
fn graph_builder_draws_a_scatterplot_matrix() {
    let mut s = Session::default();
    let id = sample(&mut s, "Flower measurements (simulated) — PCA, clustering, PLS-DA, correlations, outlier distances, MANOVA");
    let i = s.document(&id).unwrap().project.reports.iter().position(|r| matches!(r, SavedReport::Graph { .. })).unwrap();
    let view = ok(&mut s, "graph_open", json!({ "table": id, "report": i }));
    assert_eq!(view["form"], "scatter-matrix");
    let pic = ok(&mut s, "graph_picture", json!({ "table": id, "spec": view["spec"], "width": 360 }));
    let png = super::tests::decode_base64(pic["png"].as_str().unwrap());
    let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    let (w, h) = (size(16), size(20));
    // Square panels across the full width, plus the heading and key below.
    let ratio = f64::from(h) / f64::from(w);
    assert!((1.0..1.3).contains(&ratio), "{w} × {h}");
    if let Ok(dir) = std::env::var("ANOVACRAFT_PHONE_SHOTS") {
        std::fs::write(std::path::Path::new(&dir).join("matrix.png"), &png).unwrap();
    }
}

/// On a dark screen the graph canvas is a dark picture of the same size;
/// saved files keep their white page.
#[test]
fn graph_pictures_follow_the_dark_appearance() {
    let mut s = Session::default();
    let id = sample(&mut s, "Flower measurements (simulated) — PCA, clustering, PLS-DA, correlations, outlier distances, MANOVA");
    let i = s.document(&id).unwrap().project.reports.iter().position(|r| matches!(r, SavedReport::Graph { .. })).unwrap();
    let view = ok(&mut s, "graph_open", json!({ "table": id, "report": i }));
    let mut draw = |dark: bool| {
        let p = ok(&mut s, "graph_picture", json!({ "table": id, "spec": view["spec"], "width": 360, "dark": dark }));
        let png = super::tests::decode_base64(p["png"].as_str().unwrap());
        if let Ok(dir) = std::env::var("ANOVACRAFT_PHONE_SHOTS") {
            std::fs::write(std::path::Path::new(&dir).join(format!("canvas-dark-{dark}.png")), &png).unwrap();
        }
        (png, p["width"].clone(), p["height"].clone())
    };
    let (light, dark) = (draw(false), draw(true));
    assert_eq!((&light.1, &light.2), (&dark.1, &dark.2));
    assert_ne!(light.0, dark.0);
}

/// Autosave writes a copy that reopens with everything, while the project
/// keeps its own file and stays unsaved; relinking the reopened copy gives
/// it back its file and its unsaved state.
#[test]
fn autosave_copies_and_restores_a_project() {
    let mut s = Session::default();
    let a = sample(&mut s, PLANTS);
    let attached = ok(&mut s, "project_attach", json!({ "tables": [a] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    ok(&mut s, "set_notes", json!({ "project": key, "text": "Not saved yet" }));
    let dir = temp("autosave");
    let copy = dir.join("auto.acraft");
    let written = ok(&mut s, "autosave_project", json!({ "project": key, "path": copy.display().to_string() }));
    assert_eq!(written["changed"], true);
    let info = ok(&mut s, "project", json!({ "project": key }));
    assert_eq!(info["changed"], true);
    assert!(info["path"].is_null());
    assert!(!dir.join("auto.partial").exists());

    // As after a restart: open the copy and give it back its own file.
    let mut s = Session::default();
    let opened = ok(&mut s, "open", json!({ "path": copy.display().to_string() }));
    let ids: Vec<String> = opened["tables"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    let attached = ok(&mut s, "project_attach", json!({ "tables": ids, "path": copy.display().to_string() }));
    let key = attached["project"].as_str().unwrap().to_owned();
    assert_eq!(attached["info"]["notes"], "Not saved yet");
    let original = dir.join("mine.acraft");
    let info = ok(&mut s, "project_relink", json!({ "project": key, "path": original.display().to_string(), "changed": true }));
    assert_eq!(info["changed"], true);
    assert_eq!(info["path"], original.display().to_string());
    ok(&mut s, "save_project", json!({ "project": key }));
    assert!(original.exists());
    let info = ok(&mut s, "project_relink", json!({ "project": key, "path": null, "changed": false }));
    assert!(info["path"].is_null());
}

/// Save and Save as name a report the file could not hold (one naming a
/// column its table does not have) instead of leaving it out silently.
#[test]
fn save_names_what_it_left_out() {
    let mut s = Session::default();
    let a = sample(&mut s, PLANTS);
    let dir = temp("left-out");
    let path = dir.join("plants.acraft");
    let attached = ok(&mut s, "project_attach", json!({ "tables": [a] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    let saved = ok(&mut s, "save_project", json!({ "project": key, "path": path.display().to_string() }));
    assert_eq!(saved["left_out"], json!([]), "nothing left out");
    s.document_mut(&a).unwrap().project.reports.push(app_model::project::SavedReport::Distribution {
        request: app_model::DistributionRequest { column: 999, quantile_method: Default::default(), censoring: None },
        options: app_model::DistributionOptions::default(),
    });
    let saved = ok(&mut s, "save_project", json!({ "project": key }));
    let notes = saved["left_out"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{saved}");
    assert!(notes[0].as_str().unwrap().contains("could not be saved"), "{saved}");
    let copy = dir.join("copy.acraft");
    let copied = ok(&mut s, "project_copy", json!({ "project": key, "path": copy.display().to_string() }));
    assert_eq!(copied["left_out"].as_array().unwrap().len(), 1, "{copied}");
    let _ = std::fs::remove_dir_all(dir);
}

use serde_json::{Value, json};

use crate::Session;
use crate::phone::call;

const FILL: &str = "Fill weights (simulated) — X̄/R, phases, EWMA, CUSUM, capability";
const LONGLEY: &str = "Longley economy (NIST) — multiple regression, PCA, lasso";
const SATURATION: &str = "Receptor saturation (simulated) — total and nonspecific binding";
const GROWTH: &str = "Bacterial growth (simulated) — modified Gompertz growth curves";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anovacraft-phone-extras-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A picture opens as a table of pixels; a large one shrinks, or a cut-out
/// keeps full resolution.
#[test]
fn pictures_open_as_tables() {
    let dir = temp("picture");
    let path = dir.join("gradient.png");
    let (w, h) = (1500_u32, 300_u32);
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            rgba.extend([(x % 256) as u8, (y % 256) as u8, 0, 255]);
        }
    }
    std::fs::write(&path, stat_viz::bitmap::Bitmap { width: w, height: h, rgba }.to_png()).unwrap();
    let mut s = Session::default();
    let p = path.display().to_string();
    let preview = ok(&mut s, "image_preview", json!({ "path": p }));
    assert_eq!(preview["width"], 1500);
    assert_eq!(preview["large"], true);
    assert_eq!(preview["colour"], true);
    assert_eq!(preview["reduced"], json!([750, 150]));
    assert!(!preview["thumbnail"].as_str().unwrap().is_empty());

    let reduced = ok(&mut s, "open_image", json!({ "path": p }));
    assert_eq!(reduced["tables"][0]["rows"], 750 * 150);
    let crop = ok(
        &mut s,
        "open_image",
        json!({ "path": p, "size": "crop", "crop": [10, 20, 30, 40], "channels": "rgb", "pixel_size": 0.5 }),
    );
    let t = &crop["tables"][0];
    assert_eq!(t["rows"], 30 * 40);
    let names: Vec<&str> = t["columns"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"red") && names.contains(&"luminance"), "{names:?}");
    assert!(call(&mut s, "open_image", &json!({ "path": p, "size": "crop", "crop": [1, 2] })).is_err());
    std::fs::remove_dir_all(dir).ok();
}

/// A report's own filter narrows its rows without touching the table's row
/// states; its switcher steps it through other columns; a capability
/// study's limits change in place.
#[test]
fn report_filter_switcher_and_limits() {
    let mut s = Session::default();
    let id = sample(&mut s, LONGLEY);
    ok(
        &mut s,
        "run_form",
        json!({ "table": id, "analysis": "linear-model", "values": { "response": "Employed", "predictors": ["GNP"] } }),
    );
    let scope = ok(&mut s, "report_scope", json!({ "table": id, "report": 0 }));
    assert_eq!(scope["role"], "Response");
    assert_eq!(scope["current"], "Employed");
    assert_eq!(scope["rows"], 16);
    assert!(scope["candidates"].as_array().unwrap().iter().any(|c| c == "Unemployed"));

    let narrowed = ok(
        &mut s,
        "set_report_scope",
        json!({ "table": id, "report": 0, "filter": [{ "column": "Year", "min": 1950, "max": 1959 }] }),
    );
    assert_eq!(narrowed["rows"], 10);
    assert_eq!(narrowed["filter"][0]["kind"], "range");
    // A copy on another table and the report's script keep the filter.
    let other = sample(&mut s, LONGLEY);
    ok(&mut s, "duplicate_report", json!({ "table": id, "report": 0, "target": other }));
    assert_eq!(ok(&mut s, "report_scope", json!({ "table": other, "report": 0 }))["rows"], 10);
    let script = ok(&mut s, "report_script", json!({ "table": id, "report": 0 }))["script"].as_str().unwrap().to_owned();
    assert!(script.contains("1950") && script.contains("1959"), "{script}");
    assert!((0..16).all(|r| !s.document(&id).unwrap().project.rows.is_excluded(r)));

    let switcher =
        ok(&mut s, "set_report_scope", json!({ "table": id, "report": 0, "switcher": ["Unemployed", "Armed forces"] }));
    assert_eq!(switcher["switcher"], json!(["Employed", "Unemployed", "Armed forces"]));
    let switched = ok(&mut s, "switch_report_column", json!({ "table": id, "report": 0, "column": "Unemployed" }));
    assert_eq!(switched["current"], "Unemployed");
    // The filter stays with the report.
    assert_eq!(switched["rows"], 10);
    let view = ok(&mut s, "report", json!({ "table": id, "report": 0 }));
    assert!(view["title"].as_str().unwrap().contains("Unemployed"), "{}", view["title"]);
    // The change is one step on the undo list.
    assert!(ok(&mut s, "edit_state", json!({ "table": id }))["state"]["undo"].is_string());
    let cleared = ok(&mut s, "set_report_scope", json!({ "table": id, "report": 0, "filter": [], "switcher": null }));
    assert_eq!(cleared["rows"], 16);
    assert!(cleared["switcher"].is_null());
    assert!(call(&mut s, "switch_report_column", &json!({ "table": id, "report": 0, "column": "GNP" })).is_err());

    let fill = sample(&mut s, FILL);
    ok(
        &mut s,
        "run_form",
        json!({ "table": fill, "analysis": "process-capability", "values": { "column": "Weight (g)", "lower": 495, "upper": 505 } }),
    );
    let limits = ok(
        &mut s,
        "set_report_scope",
        json!({ "table": fill, "report": 0, "limits": { "lower": 494, "upper": 506, "target": 500 } }),
    );
    assert_eq!(limits["limits"]["upper"], 506.0);
    assert_eq!(limits["limits"]["target"], 500.0);
    assert!(call(&mut s, "set_report_scope", &json!({ "table": id, "report": 0, "limits": { "lower": 1 } })).is_err());
}

/// Curve templates are listed with what their forms ask, and fit as
/// nonlinear regressions with the template's own sections.
#[test]
fn curve_templates_fit() {
    let mut s = Session::default();
    let list = ok(&mut s, "curve_templates", json!({}));
    let groups = list["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 5);
    let all: Vec<&Value> = groups.iter().flat_map(|g| g["templates"].as_array().unwrap()).collect();
    let saturation = all.iter().find(|t| t["key"] == "saturation_total_nonspecific").unwrap();
    assert_eq!(saturation["second"]["indicator"], true);
    assert!(!saturation["parameters"].as_array().unwrap().is_empty());
    assert_eq!(list["defaults"]["min_levels"], 6);

    let id = sample(&mut s, SATURATION);
    let before = s.document(&id).unwrap().project.reports.len();
    let run = ok(
        &mut s,
        "run_curve_template",
        json!({ "table": id, "template": "saturation_total_nonspecific", "response": "Binding (cpm)",
                "x": "Radioligand (nM)", "second": "Measured" }),
    );
    assert_eq!(run["report"], 0);
    let doc = s.document(&id).unwrap();
    assert_eq!(doc.project.reports.len(), before + 1);
    assert_eq!(app_model::analysis_key(&doc.project.reports[0], &doc.project.table), "nonlinear-regression");
    let app_model::SavedReport::Nonlinear { request, .. } = &doc.project.reports[0] else { panic!("not nonlinear") };
    assert_eq!(request.template.as_ref().unwrap().template.key(), "saturation_total_nonspecific");
    // Missing columns are refused with what to choose.
    let e = call(
        &mut s,
        "run_curve_template",
        &json!({ "table": id, "template": "saturation_total_nonspecific",
        "response": "Binding (cpm)", "x": "Radioligand (nM)" }),
    )
    .unwrap_err();
    assert!(e.to_string().contains("choose"), "{e}");

    let growth = sample(&mut s, GROWTH);
    let fit = ok(
        &mut s,
        "run_curve_template",
        json!({ "table": growth, "template": "modified_gompertz", "response": "ln(N/N0)", "x": "Time (h)",
                "group": "Strain", "weighting": "equal", "level": 0.9,
                "parameters": [{ "name": "A", "lower": 0, "upper": null, "shared": false }] }),
    );
    assert!(!fit["title"].as_str().unwrap().is_empty());
}

/// A script runs once per file of a folder; the results open as a table.
#[test]
fn scripts_run_over_a_folder() {
    let dir = temp("batch");
    for (name, rows) in [("a.csv", "x\n1\n2\n3\n"), ("b.csv", "x\n10\n20\n"), ("notes.txt", "hello")] {
        std::fs::write(dir.join(name), rows).unwrap();
    }
    let mut s = Session::default();
    let source = "print(batch_name);\nlet t = open_table(batch_file);\n#{ rows: t.rows() }";
    let started =
        ok(&mut s, "batch_start", json!({ "source": source, "folder": dir.display().to_string(), "pattern": "*.csv" }));
    assert_eq!(started["files"], 2);
    let run = started["run"].clone();
    let mut lines = Vec::new();
    let done = loop {
        let poll = ok(&mut s, "batch_poll", json!({ "run": run }));
        lines.extend(poll["lines"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned));
        if poll["done"] == true {
            break poll;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(done["files"], 2, "{done}");
    assert_eq!(done["failed"], 0, "{done}");
    assert!(lines.iter().any(|l| l.starts_with("a.csv:")), "{lines:?}");
    let table = &done["table"];
    assert_eq!(table["rows"], 2);
    let rows = ok(&mut s, "rows", json!({ "table": table["id"] }));
    assert!(rows["columns"].as_array().unwrap().iter().any(|c| c == "rows"));

    // More lines than are kept at once all arrive, a poll at a time.
    let source = "for i in 0..3000 { print(i); let k = 0; for j in 0..100 { k += j; } } #{ n: 1 }";
    let folder = dir.display().to_string();
    let run = ok(&mut s, "batch_start", json!({ "source": source, "folder": folder, "pattern": "a.csv" }))["run"].clone();
    let mut last = String::new();
    loop {
        let poll = ok(&mut s, "batch_poll", json!({ "run": run }));
        if let Some(l) = poll["lines"].as_array().unwrap().iter().filter_map(Value::as_str).rfind(|l| l.contains("29")) {
            last = l.to_owned();
        }
        if poll["done"] == true {
            assert_eq!(poll["failed"], 0, "{poll}");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(last.contains("2999"), "{last}");

    assert!(call(&mut s, "batch_start", &json!({ "source": "1 +", "folder": dir.display().to_string() })).is_err());
    assert!(
        call(&mut s, "batch_start", &json!({ "source": "1", "folder": dir.display().to_string(), "pattern": "*.xyz" }))
            .is_err()
    );
    std::fs::remove_dir_all(dir).ok();
}

/// Folders are made, nested, filled, renamed and removed, are saved in the
/// project file, and keep pointing at the same reports after the phone
/// adds one at the top of a table's list.
#[test]
fn project_folders() {
    let mut s = Session::default();
    let id = sample(&mut s, LONGLEY);
    let attached = ok(&mut s, "project_attach", json!({ "tables": [id] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    ok(
        &mut s,
        "run_form",
        json!({ "table": id, "analysis": "linear-model", "values": { "response": "Employed", "predictors": ["GNP"] } }),
    );
    let tree = ok(&mut s, "project_folders", json!({ "project": key }));
    assert!(tree["folders"].as_array().unwrap().is_empty());
    let report = tree["loose"].as_array().unwrap().iter().find(|i| i["kind"] == "report").unwrap().clone();
    let title = report["label"].clone();

    ok(&mut s, "folder_edit", json!({ "project": key, "op": "new", "name": "Models" }));
    ok(&mut s, "folder_edit", json!({ "project": key, "op": "new", "parent": [0], "name": "Inner" }));
    let tree =
        ok(&mut s, "folder_edit", json!({ "project": key, "op": "move_item", "item": report["key"], "to": [0] }));
    assert_eq!(tree["folders"][0]["items"][0]["label"], title);
    assert_eq!(tree["folders"][0]["folders"][0]["name"], "Inner");
    assert_eq!(tree["project"]["changed"], true);

    // A new report at the top: the folder still holds the same report.
    ok(&mut s, "run_form", json!({ "table": id, "analysis": "distribution", "values": { "column": "GNP" } }));
    let tree = ok(&mut s, "project_folders", json!({ "project": key }));
    assert_eq!(tree["folders"][0]["items"][0]["label"], title);
    assert_eq!(tree["folders"][0]["items"][0]["report"], 1);

    // Removed: the folder's report moves up. One run and one removed at
    // once, and Undo of a removal, keep it too; removed itself, it is gone.
    let held = |s: &mut Session| {
        let tree = ok(s, "project_folders", json!({ "project": key }));
        let items = tree["folders"][0]["items"].as_array().unwrap().clone();
        items.into_iter().map(|i| (i["label"].clone(), i["report"].as_u64().unwrap())).collect::<Vec<_>>()
    };
    ok(&mut s, "close_report", json!({ "table": id, "report": 0 }));
    assert_eq!(held(&mut s), [(title.clone(), 0)]);
    ok(&mut s, "undo", json!({ "table": id }));
    assert_eq!(held(&mut s), [(title.clone(), 1)]);
    ok(&mut s, "run_form", json!({ "table": id, "analysis": "distribution", "values": { "column": "Employed" } }));
    ok(&mut s, "close_report", json!({ "table": id, "report": 1 }));
    assert_eq!(held(&mut s), [(title.clone(), 1)]);
    ok(&mut s, "close_report", json!({ "table": id, "report": 1 }));
    assert_eq!(held(&mut s), []);
    ok(&mut s, "undo", json!({ "table": id }));
    let tree = ok(&mut s, "project_folders", json!({ "project": key }));
    let again = tree["loose"].as_array().unwrap().iter().find(|i| i["label"] == title).unwrap()["key"].clone();
    ok(&mut s, "folder_edit", json!({ "project": key, "op": "move_item", "item": again, "to": [0] }));
    assert_eq!(held(&mut s), [(title.clone(), 1)]);

    let tree = ok(&mut s, "folder_edit", json!({ "project": key, "op": "rename", "path": [0, 0], "name": "Fits" }));
    assert_eq!(tree["folders"][0]["folders"][0]["name"], "Fits");
    ok(&mut s, "folder_edit", json!({ "project": key, "op": "move_folder", "path": [0, 0], "to": [] }));
    assert!(
        call(&mut s, "folder_edit", &json!({ "project": key, "op": "move_folder", "path": [0], "to": [0] })).is_err()
    );

    let dir = temp("folders");
    let path = dir.join("p.acraft");
    ok(&mut s, "save_project", json!({ "project": key, "path": path.display().to_string() }));
    let (file, _) = app_model::project::load_project_file_noting(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(file.folders.len(), 2);
    assert_eq!(
        file.folders[0].items,
        vec![app_model::project::FolderItem::Report { table: file.tables[0].id.clone(), index: 1 }]
    );

    let tree = ok(&mut s, "folder_edit", json!({ "project": key, "op": "remove", "path": [0] }));
    assert_eq!(tree["folders"].as_array().unwrap().len(), 1);
    assert!(tree["loose"].as_array().unwrap().iter().any(|i| i["label"] == title));
    std::fs::remove_dir_all(dir).ok();
}

/// A form's settings as script lines, and its "Show in report" choices,
/// which `run_form` applies.
#[test]
fn form_script_and_show_in_report() {
    let mut s = Session::default();
    let id = sample(&mut s, LONGLEY);
    let values = json!({ "response": "Employed", "predictors": ["GNP"] });
    let script = ok(&mut s, "form_script", json!({ "table": id, "analysis": "linear-model", "values": values }));
    let script = script["script"].as_str().unwrap();
    assert!(script.starts_with("let t = current_table();\nt.analyze("), "{script}");
    assert!(script.contains("Employed"));

    let switches = ok(&mut s, "form_switches", json!({ "table": id, "analysis": "linear-model", "values": values }));
    let list = switches["switches"].as_array().unwrap();
    let profiler = list.iter().find(|w| w["label"] == "Response Explorer").expect("explorer switch");
    let key = profiler["key"].as_str().unwrap().to_owned();
    let on = profiler["on"].as_bool().unwrap();
    ok(
        &mut s,
        "run_form",
        json!({ "table": id, "analysis": "linear-model", "values": values, "options": { key.clone(): !on } }),
    );
    let after = ok(&mut s, "report_options", json!({ "table": id, "report": 0 }));
    let now = after["switches"].as_array().unwrap().iter().find(|w| w["key"] == key.as_str()).unwrap();
    assert_eq!(now["on"], !on);
    assert!(
        call(
            &mut s,
            "run_form",
            &json!({ "table": id, "analysis": "linear-model", "values": values, "options": { "nope": true } })
        )
        .is_err()
    );
}

/// Dashboards: a graph canvas tile, undo and redo, and publishing as a web
/// app (refused without the viewer).
#[test]
fn dashboard_graph_tile_undo_and_publish() {
    let mut s = Session::default();
    let opened = ok(&mut s, "open_sample", json!({ "name": LONGLEY }));
    let id = opened["tables"][0]["id"].as_str().unwrap().to_owned();
    let attached = ok(&mut s, "project_attach", json!({ "tables": [id] }));
    let key = attached["project"].as_str().unwrap().to_owned();
    let d = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "Board" }));
    let dash = d["id"].as_str().unwrap().to_owned();
    assert_eq!(d["undo"], false);
    let d = ok(
        &mut s,
        "dashboard_edit",
        json!({ "project": key, "dashboard": dash, "edit": { "op": "add_graph", "table": id } }),
    );
    assert_eq!(d["tiles"].as_array().unwrap().len(), 1);
    assert_eq!(d["tiles"][0]["graph"], true);
    assert_eq!(d["undo"], true);
    let tile = d["tiles"][0]["id"].clone();

    // Edit the graph in its working table, then keep it.
    let working = ok(&mut s, "dashboard_tile", json!({ "project": key, "dashboard": dash, "tile": tile }));
    let w = working["table"].as_str().unwrap().to_owned();
    let built = ok(&mut s, "graph_open", json!({ "table": w, "report": 0 }));
    let spec = built["spec"].clone();
    let edited = ok(
        &mut s,
        "graph_edit",
        json!({ "table": w, "spec": spec, "edit": { "op": "assign", "role": "x", "column": "GNP" } }),
    );
    ok(&mut s, "graph_save", json!({ "table": w, "spec": edited["spec"], "report": 0 }));
    let d = ok(&mut s, "dashboard_tile_store", json!({ "project": key, "dashboard": dash, "tile": tile }));
    assert!(d["tiles"][0]["error"].is_null(), "{}", d["tiles"][0]);
    let file = crate::phone::project::project_file(&s, &key).unwrap();
    let app_model::dashboard::TileContent::Report { report, .. } = &file.dashboards[0].tiles[0].content else {
        panic!()
    };
    let app_model::SavedReport::Graph { spec } = report.as_ref() else { panic!() };
    assert!(!spec.encoding.is_empty(), "{:?}", spec.encoding);

    let d = ok(&mut s, "dashboard_undo", json!({ "project": key, "dashboard": dash }));
    assert_eq!(d["redo"], true);
    let d = ok(&mut s, "dashboard_undo", json!({ "project": key, "dashboard": dash }));
    assert!(d["tiles"].as_array().unwrap().is_empty());
    assert_eq!(d["undo"], false);
    let d = ok(&mut s, "dashboard_redo", json!({ "project": key, "dashboard": dash }));
    assert_eq!(d["tiles"].as_array().unwrap().len(), 1);

    let dir = temp("publish");
    let site = dir.join("site");
    let viewer = dir.join("viewer");
    std::fs::create_dir_all(&site).unwrap();
    std::fs::create_dir_all(&viewer).unwrap();
    let notices = dir.join("notices.txt");
    std::fs::write(&notices, "notices").unwrap();
    let args = json!({ "project": key, "dashboard": dash, "folder": site.display().to_string(),
        "viewer": viewer.display().to_string(), "notices": notices.display().to_string() });
    assert!(call(&mut s, "dashboard_publish", &args).is_err());
    for f in app_model::web_publish::VIEWER_FILES {
        std::fs::write(viewer.join(f), "viewer").unwrap();
    }
    ok(&mut s, "dashboard_publish", args.clone());
    for f in ["index.html", "project.acraft", "THIRD-PARTY-NOTICES.txt"] {
        assert!(site.join(f).is_file(), "{f}");
    }
    let (published, _) =
        app_model::project::load_project_file_noting(&std::fs::read_to_string(site.join("project.acraft")).unwrap())
            .unwrap();
    assert_eq!(published.dashboards[0].name, "Board");
    std::fs::write(site.join("index.html"), "<html>mine</html>").unwrap();
    assert!(call(&mut s, "dashboard_publish", &args).is_err());
    // A page that is not text is someone else's too.
    std::fs::write(site.join("index.html"), b"<html>\xe9t\xe9</html>").unwrap();
    assert!(call(&mut s, "dashboard_publish", &args).is_err());
    assert_eq!(std::fs::read(site.join("index.html")).unwrap(), b"<html>\xe9t\xe9</html>");
    std::fs::remove_dir_all(dir).ok();
}

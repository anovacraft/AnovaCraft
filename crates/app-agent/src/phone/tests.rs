use super::*;

const MICHELSON: &str = "Michelson light speed (NIST) — distribution, one-sample tests";
const RESISTIVITY: &str = "Silicon resistivity (NIST) — one-way ANOVA";
const SLEEP: &str = "Sleep drug trial (1908) — paired t, two-group tests, power";
const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";
pub(super) const LONGLEY: &str = "Longley economy (NIST) — multiple regression, PCA, lasso";
const FLOWERS: &str = "Flower measurements (simulated) — PCA, clustering, PLS-DA, correlations, outlier distances, MANOVA";
const FILL: &str = "Fill weights (simulated) — X̄/R, phases, EWMA, CUSUM, capability";
const LEUKEMIA: &str = "Leukemia remission (1963) — Kaplan–Meier, log-rank";
const CHURN: &str = "Customer churn (simulated) — logistic & Poisson GLM, lasso, profilers, proportions";

fn ok(session: &mut Session, command: &str, args: Value) -> Value {
    call(session, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
}

/// Open a sample; returns its table id.
fn sample(session: &mut Session, name: &str) -> String {
    let opened = ok(session, "open_sample", json!({ "name": name }));
    opened["tables"][0]["id"].as_str().unwrap().to_owned()
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anovacraft-phone-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Analyses run from their forms on a sample with the values a person
/// would pick, and their reports compute with sections. (The forms tests run
/// every form against the sample reports.)
#[test]
fn every_quick_analysis_runs() {
    let cases: Vec<(&str, &str, Value)> = vec![
        ("distribution", MICHELSON, json!({ "column": "Speed (1000 km/s)" })),
        ("one-sample", MICHELSON, json!({ "column": "Speed (1000 km/s)", "null_mean": 299.792458, "level": "0.99" })),
        ("compare-groups", RESISTIVITY, json!({ "response": "Resistivity", "group": "Instrument", "method": "games-howell" })),
        ("paired", SLEEP, json!({ "response": "Extra sleep (h)", "condition": "Drug", "subject": "Patient" })),
        ("bivariate", PLANTS, json!({ "y": "Height", "x": "Fertilizer" })),
        ("correlations", FLOWERS, json!({ "columns": ["Sepal length", "Sepal width", "Petal length"], "spearman": true })),
        ("linear-model", LONGLEY, json!({ "response": "Employed", "predictors": ["GNP", "Unemployed"] })),
        ("principal-components", LONGLEY, json!({ "columns": ["GNP", "Unemployed", "Year"] })),
        ("proportions", CHURN, json!({ "outcome": "Churned", "group": "Contract" })),
        ("control-chart", FILL, json!({ "column": "Weight (g)", "chart": "mean-range", "subgroup": "Subgroup" })),
        ("control-chart", FILL, json!({ "column": "Weight (g)" })),
        ("process-capability", FILL, json!({ "column": "Weight (g)", "lower": 495, "upper": 505, "target": 500 })),
        ("survival", LEUKEMIA, json!({ "time": "Weeks", "status": "Censored", "group": "Treatment" })),
    ];
    for (analysis, name, values) in cases {
        let mut session = Session::default();
        let id = sample(&mut session, name);
        let before = session.document(&id).unwrap().project.reports.len();
        let run = ok(&mut session, "run_form", json!({ "table": id, "analysis": analysis, "values": values }));
        assert_eq!(run["report"], 0);
        let doc = session.document(&id).unwrap();
        assert_eq!(doc.project.reports.len(), before + 1, "{analysis}");
        assert_eq!(app_model::analysis_key(&doc.project.reports[0], &doc.project.table), analysis);
        let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
        assert!(!view["sections"].as_array().unwrap().is_empty(), "{analysis} has no sections");
        assert_eq!(session.phone_added.get(&id), Some(&1));
    }
}

#[test]
fn quick_forms_check_their_values() {
    let mut session = Session::default();
    let id = sample(&mut session, RESISTIVITY);
    let run = |session: &mut Session, values: Value| {
        call(session, "run_form", &json!({ "table": id, "analysis": "compare-groups", "values": values }))
            .unwrap_err()
            .to_string()
    };
    assert!(run(&mut session, json!({ "group": "Instrument" })).contains("choose response"));
    assert!(run(&mut session, json!({ "response": "Nope", "group": "Instrument" })).contains("no column"));
    assert!(run(&mut session, json!({ "response": "Instrument", "group": "Instrument" })).contains("continuous"));
    assert!(
        run(&mut session, json!({ "response": "Resistivity", "group": "Instrument", "method": "magic" }))
            .contains("not a choice")
    );
    // Nothing was added.
    assert!(!session.phone_added.contains_key(&id));
}

#[test]
fn the_catalog_describes_every_field() {
    for q in crate::forms::forms_json() {
        for f in q["fields"].as_array().unwrap() {
            let kind = f["type"].as_str().unwrap();
            assert!(!kind.is_empty());
            assert!(!f["label"].as_str().unwrap().is_empty(), "{f}");
            if kind == "choice" {
                assert_eq!(f["default"], f["choices"][0]["value"]);
            }
        }
    }
}

/// Reports come back as sections in order: tables with their cells and
/// numeric columns, the Effect Pareto as ranked effects, plots as chart
/// data, and each plot also draws as a PNG (for sharing).
#[test]
fn reports_come_back_as_sections_to_draw() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed", "Armed forces"] } }));
    let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
    let sections = view["sections"].as_array().unwrap();
    let kinds: Vec<&str> = sections.iter().map(|s| s["kind"].as_str().unwrap()).collect();
    assert!(kinds.contains(&"table") && kinds.contains(&"pareto") && kinds.contains(&"chart"), "{kinds:?}");
    let pareto = sections.iter().find(|s| s["kind"] == "pareto").unwrap();
    let effects = pareto["effects"].as_array().unwrap();
    assert_eq!(effects.len(), 3);
    let worth: Vec<f64> = effects.iter().map(|e| e["logworth"].as_f64().unwrap()).collect();
    assert!(worth.windows(2).all(|w| w[0] >= w[1]), "ranked: {worth:?}");
    for e in effects {
        let p = e["p"].as_f64().unwrap();
        assert!((e["logworth"].as_f64().unwrap() + p.log10()).abs() < 1e-12);
    }
    let table = sections.iter().find(|s| s["kind"] == "table").unwrap();
    let columns = table["columns"].as_array().unwrap().len();
    assert_eq!(table["numeric"].as_array().unwrap().len(), columns);
    for row in table["rows"].as_array().unwrap() {
        assert_eq!(row.as_array().unwrap().len(), columns);
    }
    let plot = sections.iter().find(|s| s["kind"] == "chart").unwrap();
    let png = ok(&mut session, "plot", json!({ "table": id, "report": 0, "section": plot["title"] }));
    assert!(png["png"].as_str().unwrap().starts_with("iVBOR"), "a PNG in base64");
    // Sized for the card: a wider card gives a wider picture, never under 280 points.
    let mut width_px = |w: Value| {
        let reply = ok(&mut session, "plot", json!({ "table": id, "report": 0, "section": plot["title"], "width": w }));
        let bytes = decode_base64(reply["png"].as_str().unwrap());
        u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]])
    };
    let (narrow, wide, tiny) = (width_px(json!(300)), width_px(json!(400)), width_px(json!(50)));
    assert!(wide > narrow, "{wide} > {narrow}");
    assert!((f64::from(narrow) / f64::from(wide) - 0.75).abs() < 0.02);
    assert!((f64::from(tiny) / f64::from(narrow) - 280.0 / 300.0).abs() < 0.02);
}

#[test]
fn numeric_cells_are_recognised() {
    for c in ["12.4", "-0.3", "<.0001", "1.2e-5", "45%", "−2.5", " 7 "] {
        assert!(numeric_cell(c), "{c}");
    }
    for c in ["GNP", "", "Tukey–Kramer", "1 to 2"] {
        assert!(!numeric_cell(c), "{c}");
    }
}

#[test]
fn tables_list_columns_rows_and_reports() {
    let mut session = Session::default();
    let id = sample(&mut session, FILL);
    let t = ok(&mut session, "table", json!({ "table": id }));
    let doc = session.document(&id).unwrap().clone();
    assert_eq!(t["rows"], doc.project.table.n_rows());
    assert_eq!(t["reports"].as_array().unwrap().len(), doc.project.reports.len());
    assert!(t["reports"][0]["title"].as_str().is_some_and(|s| !s.is_empty()));
    let weight = t["columns"].as_array().unwrap().iter().find(|c| c["name"] == "Weight (g)").unwrap();
    assert_eq!(weight["level"], "continuous");
    let rows = ok(&mut session, "rows", json!({ "table": id, "start": 3, "count": 2 }));
    assert_eq!(rows["start"], 3);
    assert_eq!(rows["rows"].as_array().unwrap().len(), 2);
    let j = doc.project.table.find("Weight (g)").unwrap();
    assert_eq!(rows["rows"][1][j], doc.project.table.columns()[j].cell_text(4));
    // Past the end: nothing, and no failure.
    let end = ok(&mut session, "rows", json!({ "table": id, "start": 100_000 }));
    assert!(end["rows"].as_array().unwrap().is_empty());
    ok(&mut session, "close", json!({ "tables": [id] }));
    assert!(session.document(&id).is_none());
}

#[test]
fn data_files_save_as_new_projects_and_reports_export() {
    let dir = temp("save-as");
    let csv = dir.join("weights.csv");
    std::fs::write(&csv, "Line,Weight\nA,10.1\nA,10.4\nB,9.8\nB,9.9\nC,10.6\nC,10.2\n").unwrap();
    let mut session = Session::default();
    let opened = ok(&mut session, "open", json!({ "path": csv }));
    assert_eq!(opened["project"], false);
    let id = opened["tables"][0]["id"].as_str().unwrap().to_owned();
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "compare-groups",
        "values": { "response": "Weight", "group": "Line" } }));
    let pdf = dir.join("report.pdf");
    ok(&mut session, "export_report", json!({ "table": id, "report": 0, "path": pdf }));
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
    let project = dir.join("weights.acraft");
    save_as(&mut session, &json!({ "path": project, "tables": [id] }));
    let back = load_project_file_noting(&std::fs::read_to_string(&project).unwrap()).unwrap().0;
    assert_eq!(back.tables.len(), 1);
    assert_eq!(back.tables[0].reports.len(), 1);
    assert_eq!(back.tables[0].table.n_rows(), 6);
    assert!(!session.phone_added.contains_key(&id));
    std::fs::remove_dir_all(dir).ok();
}

/// Save the open tables `tables` as a project file at `path`.
pub(super) fn save_as(session: &mut Session, args: &Value) {
    let project = ok(session, "project_attach", json!({ "tables": args["tables"] }))["project"].clone();
    ok(session, "save_project", json!({ "project": project, "path": args["path"] }));
}

/// Standard base64 back to bytes (test helper).
pub(super) fn decode_base64(text: &str) -> Vec<u8> {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for c in text.bytes().filter(|&c| c != b'=') {
        let v = ABC.iter().position(|&a| a == c).unwrap() as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

// ---------------------------------------------------------------- interactive reports

/// Every plot section of every sample report comes back as chart data: at
/// least one panel with a usable view, marks with known kinds, and targets
/// naming real rows; every row-tied kind (scatter, control chart, bars, box
/// plot, survival, Pareto, tree) has targets.
#[test]
fn every_sample_plot_comes_back_as_chart_data() {
    let kinds = ["points", "line", "band", "polygon", "area", "segments", "arrow", "rule", "span", "text"];
    let mut forms = std::collections::BTreeSet::new();
    for info in app_model::sample::catalog() {
        let mut session = Session::default();
        let id = sample(&mut session, info.name);
        let doc = session.document(&id).unwrap();
        let n_rows = doc.project.table.n_rows();
        for i in 0..doc.project.reports.len() {
            let Ok(view) = call(&mut session, "report", &json!({ "table": id, "report": i })) else { continue };
            for s in view["sections"].as_array().unwrap() {
                assert_ne!(s["kind"], "plot", "{}: {} is not drawn natively", info.name, s["title"]);
                if s["kind"] != "chart" {
                    continue;
                }
                let chart = &s["chart"];
                forms.insert(chart["form"].as_str().unwrap().to_owned());
                let panels = chart["panels"].as_array().unwrap();
                assert!(!panels.is_empty(), "{}: {}", info.name, s["title"]);
                for p in panels {
                    for axis in ["x_range", "y_range"] {
                        let r = p[axis].as_array().unwrap();
                        let (a, b) = (r[0].as_f64().unwrap(), r[1].as_f64().unwrap());
                        assert!(a.is_finite() && b.is_finite() && b > a, "{}: {} {axis} {r:?}", info.name, s["title"]);
                    }
                    for m in p["marks"].as_array().unwrap() {
                        assert!(kinds.contains(&m["t"].as_str().unwrap()), "{m}");
                    }
                }
                let targets = &chart["targets"];
                for t in targets["points"].as_array().unwrap().iter().chain(targets["boxes"].as_array().unwrap()) {
                    for r in t["rows"].as_array().unwrap() {
                        assert!((r.as_u64().unwrap() as usize) < n_rows);
                    }
                }
            }
        }
    }
    for form in ["plot", "tree", "map"] {
        assert!(forms.contains(form), "no sample has a {form} chart: {forms:?}");
    }
}

/// A scatter plot's targets are its rows at their plotted positions, and
/// a control chart's are its subgroups with their rows.
#[test]
fn chart_targets_carry_rows() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP"] } }));
    let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
    let charts: Vec<&Value> = view["sections"].as_array().unwrap().iter().filter(|s| s["kind"] == "chart").collect();
    let with_points = charts.iter().find(|c| !c["chart"]["targets"]["points"].as_array().unwrap().is_empty()).unwrap();
    let points = with_points["chart"]["targets"]["points"].as_array().unwrap();
    assert_eq!(points.len(), 16, "one per Longley year");
    let mut rows: Vec<u64> = points.iter().map(|p| p["rows"][0].as_u64().unwrap()).collect();
    rows.sort_unstable();
    assert_eq!(rows, (0..16).collect::<Vec<_>>());

    let mut session = Session::default();
    let id = sample(&mut session, FILL);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "control-chart",
        "values": { "column": "Weight (g)", "chart": "mean-range", "subgroup": "Subgroup" } }));
    let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
    let chart = view["sections"].as_array().unwrap().iter().find(|s| s["kind"] == "chart").unwrap();
    let points = chart["chart"]["targets"]["points"].as_array().unwrap();
    assert!(!points.is_empty());
    assert!(points.iter().all(|p| p["rows"].as_array().unwrap().len() > 1), "subgroups hold several rows");
}

/// Selecting, inverting and clearing rows changes only the selection;
/// excluding and including rows changes what the reports use.
#[test]
fn row_states_follow_selection_and_exclusion() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    let states = ok(&mut session, "row_states", json!({ "table": id }));
    assert_eq!(states["total"], 16);
    assert_eq!(states["selected"], json!([]));
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "select", "rows": [1, 3, 99] }));
    assert_eq!(s["selected"], json!([1, 3]), "rows past the end are ignored");
    assert_eq!(s["reports_changed"], false);
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "select", "rows": [3, 4], "mode": "toggle" }));
    assert_eq!(s["selected"], json!([1, 4]));
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "select", "rows": [5], "mode": "extend" }));
    assert_eq!(s["selected"], json!([1, 4, 5]));
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "exclude" }));
    assert_eq!(s["excluded"], json!([1, 4, 5]));
    assert_eq!(s["reports_changed"], true);
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "include_all" }));
    assert_eq!(s["excluded"], json!([]));
    assert_eq!(s["reports_changed"], true);
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "invert" }));
    assert_eq!(s["selected"].as_array().unwrap().len(), 13);
    let s = ok(&mut session, "set_rows", json!({ "table": id, "action": "clear" }));
    assert_eq!(s["selected"], json!([]));
    assert!(call(&mut session, "set_rows", &json!({ "table": id, "action": "melt" })).is_err());
}

/// Excluding rows on the phone changes the reports computed from them.
#[test]
fn excluded_rows_leave_the_reports() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "distribution", "values": { "column": "GNP" } }));
    let n = |session: &mut Session| {
        let view = ok(session, "report", json!({ "table": id, "report": 0 }));
        serde_json::to_string(&view["sections"]).unwrap()
    };
    let before = n(&mut session);
    ok(&mut session, "set_rows", json!({ "table": id, "action": "select", "rows": [0, 1, 2] }));
    ok(&mut session, "set_rows", json!({ "table": id, "action": "exclude" }));
    assert_ne!(n(&mut session), before);
    ok(&mut session, "set_rows", json!({ "table": id, "action": "include_all" }));
    assert_eq!(n(&mut session), before);
}

/// A report's switches come from its settings with the desktop's labels,
/// and turning one on runs the report again with the new section; the
/// Response Explorer switch makes the report offer an explorer.
#[test]
fn report_options_switch_sections_and_the_explorer() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed"] } }));
    let options = ok(&mut session, "report_options", json!({ "table": id, "report": 0 }));
    let switches = options["switches"].as_array().unwrap();
    let find = |label: &str| switches.iter().find(|s| s["label"] == label).unwrap_or_else(|| panic!("no {label}: {switches:?}")).clone();
    let explorer = find("Response Explorer");
    let diagnostics = find("Influence diagnostics (leverage, Cook's distance)");
    let titles = |session: &mut Session| -> Vec<String> {
        let view = ok(session, "report", json!({ "table": id, "report": 0 }));
        view["sections"].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap().to_owned()).collect()
    };
    let before = titles(&mut session);
    let on = !diagnostics["on"].as_bool().unwrap();
    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0, "key": diagnostics["key"], "on": on }));
    let after = titles(&mut session);
    assert_ne!(before, after);
    let options = ok(&mut session, "report_options", json!({ "table": id, "report": 0 }));
    let now = options["switches"].as_array().unwrap().iter().find(|s| s["key"] == diagnostics["key"]).unwrap().clone();
    assert_eq!(now["on"], on);

    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0, "key": explorer["key"], "on": false }));
    assert_eq!(ok(&mut session, "report", json!({ "table": id, "report": 0 }))["explorer"], false);
    assert_eq!(ok(&mut session, "explorer", json!({ "table": id, "report": 0 }))["explorer"], Value::Null);
    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0, "key": explorer["key"], "on": true }));
    assert_eq!(ok(&mut session, "report", json!({ "table": id, "report": 0 }))["explorer"], true);
    assert!(call(&mut session, "set_report_option", &json!({ "table": id, "report": 0, "key": "options.nope", "on": true })).is_err());
}

/// The explorer starts at the model's default settings, moves one factor
/// at a time (clamped to the data's range), and its prediction follows.
#[test]
fn the_explorer_moves_factor_settings() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed"] } }));
    let options = ok(&mut session, "report_options", json!({ "table": id, "report": 0 }));
    let key = options["switches"].as_array().unwrap().iter().find(|s| s["label"] == "Response Explorer").unwrap()["key"].clone();
    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0, "key": key, "on": true }));
    let start = ok(&mut session, "explorer", json!({ "table": id, "report": 0 }))["explorer"].clone();
    assert_eq!(start["title"], "Response Explorer");
    let factors = start["factors"].as_array().unwrap();
    assert_eq!(factors.len(), 2);
    assert_eq!(start["panels"].as_array().unwrap().len(), 2);
    let range = factors[0]["range"].as_array().unwrap();
    let hi = range[1].as_f64().unwrap();
    let moved = ok(&mut session, "explorer", json!({ "table": id, "report": 0, "settings": start["settings"],
        "set": { "factor": 0, "value": hi + 1000.0 } }))["explorer"].clone();
    assert_eq!(moved["settings"][0].as_f64().unwrap(), hi, "clamped to the data's range");
    assert_eq!(moved["settings"][1], start["settings"][1], "the other factor stays");
    assert_ne!(moved["predicted"], start["predicted"]);
    let interval = moved["interval"].as_array().unwrap();
    let p = moved["predicted"].as_f64().unwrap();
    assert!(interval[0].as_f64().unwrap() < p && p < interval[1].as_f64().unwrap());
    // Settings that do not fit the model are replaced by its defaults.
    let reset = ok(&mut session, "explorer", json!({ "table": id, "report": 0, "settings": [1] }))["explorer"].clone();
    assert_eq!(reset["settings"], start["settings"]);
}

/// Turning the 3-D surface profiler on makes the report offer a surface:
/// a grid over two continuous factors with contour levels, the current
/// point, and observed rows when asked.
#[test]
fn the_surface_profiler_draws_a_grid() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed", "Armed forces"] } }));
    assert_eq!(ok(&mut session, "surface", json!({ "table": id, "report": 0 }))["surface"], Value::Null);
    let switches = ok(&mut session, "report_options", json!({ "table": id, "report": 0 }))["switches"].clone();
    let key = |label: &str| switches.as_array().unwrap().iter().find(|s| s["label"] == label).unwrap()["key"].clone();
    // The profilers lead the menu.
    let labels: Vec<&str> = switches.as_array().unwrap().iter().filter_map(|s| s["label"].as_str()).collect();
    let at = labels.iter().position(|l| *l == "3-D surface profiler").unwrap();
    assert!(at <= 1, "{labels:?}");
    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0, "key": key("3-D surface profiler"), "on": true }));
    ok(&mut session, "set_report_option", json!({ "table": id, "report": 0,
        "key": key("Observed data in the 3-D surface"), "on": true }));
    assert_eq!(ok(&mut session, "report", json!({ "table": id, "report": 0 }))["surface"], true);
    let s = ok(&mut session, "surface", json!({ "table": id, "report": 0, "resolution": 10, "x": 2, "y": 2 }))["surface"].clone();
    assert_eq!(s["x"], 2);
    assert_ne!(s["y"], 2, "the two axes are different factors");
    assert_eq!(s["xs"].as_array().unwrap().len(), 11);
    assert_eq!(s["z"].as_array().unwrap().len(), 11);
    assert_eq!(s["cells"].as_array().unwrap().len(), 100);
    assert!(!s["levels"].as_array().unwrap().is_empty());
    assert_eq!(s["points"].as_array().unwrap().len(), 16);
    assert_eq!(s["factors"].as_array().unwrap().len(), 3);
    assert!(s["current"][2].as_f64().is_some());
}

/// Bootstrap starts from a report table: the choices list the table's
/// numeric columns and rows, and the run adds a bootstrap report.
#[test]
fn bootstrap_runs_from_a_report_table() {
    let mut session = Session::default();
    let id = sample(&mut session, SLEEP);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "one-sample", "values": { "column": "Extra sleep (h)" } }));
    let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
    let section = view["sections"].as_array().unwrap().iter().position(|s| s["kind"] == "table").unwrap();
    let c = ok(&mut session, "bootstrap_choices", json!({ "table": id, "report": 0, "section": section }));
    assert_eq!(c["bootstrap"], true, "{c}");
    let column = c["columns"][0].as_str().unwrap().to_owned();
    let run = ok(
        &mut session,
        "run_bootstrap",
        json!({ "table": id, "report": 0, "section": section, "columns": [column], "replicates": 200 }),
    );
    assert!(run["title"].as_str().unwrap().starts_with("Bootstrap"), "{run}");
    let doc = session.document(&id).unwrap();
    assert!(matches!(doc.project.reports[0], app_model::SavedReport::Bootstrap { .. }));
    // A bootstrap is not bootstrapped again.
    let again = ok(&mut session, "bootstrap_choices", json!({ "table": id, "report": 0, "section": 0 }));
    assert_eq!(again["bootstrap"], false);
}


/// A model report offers its columns (prediction formula among them); saving
/// one adds a formula column to the table, and Undo takes it away again.
#[test]
fn report_columns_save_a_prediction_formula() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed"] } }));
    let offered = ok(&mut session, "report_columns", json!({ "table": id, "report": 0 }));
    let columns = offered["columns"].as_array().unwrap();
    let formula = columns.iter().find(|c| c["key"] == "prediction_formula").unwrap_or_else(|| panic!("{columns:?}"));
    assert_eq!(formula["label"], "Save prediction formula");
    let before = ok(&mut session, "table", json!({ "table": id }))["columns"].as_array().unwrap().len();
    ok(&mut session, "save_report_columns", json!({ "table": id, "report": 0, "keys": ["prediction_formula"] }));
    let table = ok(&mut session, "table", json!({ "table": id }));
    let cols = table["columns"].as_array().unwrap();
    assert_eq!(cols.len(), before + 1);
    let added = cols.last().unwrap();
    assert_eq!(added["name"], formula["name"]);
    let column = session.document(&id).unwrap().project.table.columns().last().unwrap().clone();
    assert!(column.formula.as_deref().is_some_and(|f| !f.is_empty()), "{column:?}");
    ok(&mut session, "undo", json!({}));
    assert_eq!(ok(&mut session, "table", json!({ "table": id }))["columns"].as_array().unwrap().len(), before);
    assert!(call(&mut session, "save_report_columns", &json!({ "table": id, "report": 0, "keys": [] })).is_err());
}

/// The report menu: remove a report (undoable), save a report table and
/// control limits as data tables, open stepwise's selected model, duplicate
/// a report on another table, copy it as a script, and open a sample project.
#[test]
fn report_menu_actions() {
    let mut session = Session::default();
    let id = sample(&mut session, LONGLEY);
    let reports = |s: &mut Session, id: &str| ok(s, "table", json!({ "table": id }))["reports"].as_array().unwrap().len();
    ok(&mut session, "run_form", json!({ "table": id, "analysis": "linear-model",
        "values": { "response": "Employed", "predictors": ["GNP", "Unemployed"] } }));
    let n = reports(&mut session, &id);

    // A report table as a new data table.
    let view = ok(&mut session, "report", json!({ "table": id, "report": 0 }));
    let k = view["sections"].as_array().unwrap().iter().position(|s| s["kind"] == "table").unwrap();
    let made = ok(&mut session, "section_table", json!({ "table": id, "report": 0, "section": k }));
    assert!(made["table"]["rows"].as_u64().unwrap() > 0, "{made:?}");

    // Copy as script.
    let script = ok(&mut session, "report_script", json!({ "table": id, "report": 0 }));
    assert!(script["script"].as_str().unwrap().contains("current_table()"), "{script:?}");

    // Duplicate on a second copy of the same table: names match by themselves.
    let other = sample(&mut session, LONGLEY);
    let needs = ok(&mut session, "duplicate_needs", json!({ "table": id, "report": 0, "target": other }));
    assert!(needs["needs"].as_array().unwrap().iter().all(|n| n["chosen"] == n["name"]), "{needs:?}");
    let before = reports(&mut session, &other);
    ok(&mut session, "duplicate_report", json!({ "table": id, "report": 0, "target": other }));
    assert_eq!(reports(&mut session, &other), before + 1);

    // Remove the report, then Undo brings it back.
    ok(&mut session, "close_report", json!({ "table": id, "report": 0 }));
    assert_eq!(reports(&mut session, &id), n - 1);
    ok(&mut session, "undo", json!({}));
    assert_eq!(reports(&mut session, &id), n);

    // A control chart saves its limits as a data table.
    let fill = sample(&mut session, FILL);
    ok(&mut session, "run_form", json!({ "table": fill, "analysis": "control-chart",
        "values": { "column": "Weight (g)", "chart": "mean-range", "subgroup": "Subgroup" } }));
    let actions = ok(&mut session, "report_actions", json!({ "table": fill, "report": 0 }));
    assert!(actions["actions"].as_array().unwrap().iter().any(|a| a["id"] == "limits"), "{actions:?}");
    let limits = ok(&mut session, "report_action", json!({ "table": fill, "report": 0, "action": "limits" }));
    assert!(limits["table"]["rows"].as_u64().unwrap() > 0, "{limits:?}");
    assert!(call(&mut session, "report_action", &json!({ "table": fill, "report": 0, "action": "nope" })).is_err());

    // Sample projects open as project files.
    let projects = ok(&mut session, "sample_projects", json!({}));
    let first = projects["projects"][0]["name"].as_str().unwrap().to_owned();
    let path = ok(&mut session, "sample_project", json!({ "name": first }));
    let opened = ok(&mut session, "open", json!({ "path": path["path"] }));
    assert!(opened["tables"].as_array().unwrap().len() >= 2, "{opened:?}");
}

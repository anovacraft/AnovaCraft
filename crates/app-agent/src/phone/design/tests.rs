use super::*;
use crate::Policy;
use app_model::doe::DesignRequest;

fn phone(session: &mut Session, command: &str, args: Value) -> AgentResult<Value> {
    crate::phone::call(session, command, &args)
}

/// The values a design form starts with on the phone: its starting rows
/// (everything else is left to the defaults).
fn starting_values(key: &str) -> Value {
    let mut values = serde_json::Map::new();
    for (field, rows) in starting_rows(key) {
        values.insert(field.to_owned(), rows);
    }
    Value::Object(values)
}

/// The cells of a table, as text.
fn cells(t: &DataTable) -> Vec<Vec<String>> {
    (0..t.n_rows()).map(|r| t.columns().iter().map(|c| c.cell_text(r)).collect()).collect()
}

fn opened(session: &Session, result: &Value) -> DataTable {
    let id = result["tables"][0]["id"].as_str().expect("a new table");
    session.document(id).expect("open").project.table.clone()
}

#[test]
fn every_design_form_is_listed_with_its_starting_rows() {
    let list = designs_json();
    let designs = list["designs"].as_array().unwrap();
    assert_eq!(designs.len(), DESIGNS.len());
    // Every Design menu item that makes a table, and the two that work on one.
    for key in [
        "full-factorial",
        "three-level-factorial",
        "fractional-factorial",
        "mixed-level-factorial",
        "plackett-burman",
        "definitive-screening",
        "categorical-screening",
        "central-composite",
        "box-behnken",
        "d-optimal",
        "i-optimal",
        "split-plot",
        "latin-hypercube",
        "maximin-distance",
        "minimax-distance",
        "uniform",
        "simplex-lattice",
        "simplex-centroid",
        "extreme-vertices",
        "robust-design",
        "gauge-worksheet",
        "augment-design",
        "simulate-responses",
    ] {
        let d = designs.iter().find(|d| d["analysis"] == key).unwrap_or_else(|| panic!("no form for {key}"));
        assert_eq!(d["menu"], "Design");
        assert_eq!(d["needs_table"], json!(matches!(key, "augment-design" | "simulate-responses")), "{key}");
        let rows = d["fields"].as_array().unwrap().iter().find(|f| f["type"] == "rows");
        if let Some(rows) = rows.filter(|_| !matches!(key, "augment-design" | "simulate-responses")) {
            assert!(rows["default"].as_array().is_some_and(|r| !r.is_empty()), "{key} starts with rows");
        }
    }
    // The design kinds' menu names match the desktop's.
    let titles: Vec<&str> = designs.iter().filter_map(|d| d["title"].as_str()).collect();
    for kind in [
        DesignKind::TwoLevelFactorial,
        DesignKind::PlackettBurman,
        DesignKind::BoxBehnken,
        DesignKind::SpaceFilling { criterion: SpaceFillingKind::Uniform, runs: 2, seed: 1 },
    ] {
        assert!(titles.contains(&kind.label()), "{}", kind.label());
    }
}

#[test]
fn every_new_design_previews_and_opens_from_its_starting_form() {
    let mut s = Session::new(Policy::default());
    for (form, needs_table) in DESIGNS.iter().filter(|(_, t)| !t) {
        let _ = needs_table;
        let key = form.analysis;
        let args = json!({ "design": key, "values": starting_values(key) });
        let preview = phone(&mut s, "preview_design", args.clone()).unwrap_or_else(|e| panic!("{key}: {e}"));
        let runs = preview["runs"].as_u64().unwrap() as usize;
        assert!(runs > 0, "{key}");
        assert!(!preview["summary"].as_str().unwrap().is_empty(), "{key}");
        let made = phone(&mut s, "create_design", args).unwrap_or_else(|e| panic!("{key}: {e}"));
        let t = opened(&s, &made);
        assert_eq!(t.n_rows(), runs, "{key}: the preview counts the rows made");
        assert_eq!(made["tables"][0]["rows"], json!(runs));
    }
}

#[test]
fn a_phone_design_is_the_desktop_design() {
    let mut s = Session::new(Policy::default());
    // Central composite with the desktop dialog's starting settings: three
    // factors −1 to +1, rotatable, default center runs, randomized with seed 1.
    let made = phone(
        &mut s,
        "create_design",
        json!({ "design": "central-composite", "values": starting_values("central-composite") }),
    )
    .unwrap();
    let desktop =
        DesignRequest::new(DesignKind::CentralComposite { alpha: AxialDistance::Rotatable, inscribed: false }, 3);
    let (project, _) = design_project(&desktop).unwrap();
    assert_eq!(cells(&opened(&s, &made)), cells(&project.table));

    // A fractional factorial of five named factors in actual units, a
    // quarter fraction with two center runs, not randomized.
    let values = json!({
        "factors": [
            { "name": "Temp", "low": "150", "high": "190" }, { "name": "Time", "low": "10", "high": "30" },
            { "name": "Rate", "low": "1", "high": "3" }, { "name": "Load", "low": "5", "high": "9" },
            { "name": "Speed", "low": "100", "high": "200" }
        ],
        "fraction": 2, "center_points": "2", "randomize": false,
    });
    let made = phone(&mut s, "create_design", json!({ "design": "fractional-factorial", "values": values })).unwrap();
    let mut desktop = DesignRequest::new(DesignKind::FractionalFactorial { p: 2 }, 5);
    desktop.factors = vec![
        Factor::new("Temp", 150.0, 190.0),
        Factor::new("Time", 10.0, 30.0),
        Factor::new("Rate", 1.0, 3.0),
        Factor::new("Load", 5.0, 9.0),
        Factor::new("Speed", 100.0, 200.0),
    ];
    desktop.center_points = Some(2);
    desktop.randomize = None;
    let (project, _) = design_project(&desktop).unwrap();
    let t = opened(&s, &made);
    assert_eq!(t.n_rows(), 10);
    assert_eq!(cells(&t), cells(&project.table));

    // D-optimal for the quadratic model in 10 runs within a constraint: the
    // design opens with its evaluation over the constrained region, as on
    // the desktop.
    let mut values = starting_values("d-optimal");
    values["model"] = json!("quadratic");
    values["runs"] = json!("10");
    values["constraints"] = json!("A + B <= 1");
    let made = phone(&mut s, "create_design", json!({ "design": "d-optimal", "values": values })).unwrap();
    let id = made["tables"][0]["id"].as_str().unwrap();
    let doc = s.document(id).unwrap();
    assert_eq!(doc.project.table.n_rows(), 10);
    assert_eq!(doc.project.reports.len(), 1, "the evaluation over the constrained region");
    let names: Vec<String> = ["A", "B", "C"].map(String::from).to_vec();
    let desktop = DesignRequest {
        kind: DesignKind::DOptimal {
            formula: ModelFormula::quadratic(3).describe(&names),
            runs: 10,
            starts: 20,
            seed: 1,
            constraints: "A + B <= 1".into(),
        },
        ..DesignRequest::new(DesignKind::PlackettBurman, 3)
    };
    assert_eq!(cells(&doc.project.table), cells(&design_project(&desktop).unwrap().0.table));
}

#[test]
fn design_options_reach_the_request() {
    let mut s = Session::new(Policy::default());
    let preview = |s: &mut Session, key: &str, values: Value| {
        phone(s, "preview_design", json!({ "design": key, "values": values }))
    };

    // Definitive screening: extra and center runs, and the comparison of
    // nearby choices with the chosen row marked.
    let mut v = starting_values("definitive-screening");
    v["extra_runs"] = json!("4");
    v["center_runs"] = json!("3");
    let p = preview(&mut s, "definitive-screening", v).unwrap();
    assert_eq!(p["runs"], json!(19));
    let chosen = p["comparison"]["chosen"].as_u64().unwrap() as usize;
    assert_eq!(p["comparison"]["rows"][chosen][0], "4");

    // Screening with categorical factors: the default run count, or typed.
    let p = preview(&mut s, "categorical-screening", starting_values("categorical-screening")).unwrap();
    let kinds = [
        ScreeningFactor::Continuous,
        ScreeningFactor::Categorical { levels: 3 },
        ScreeningFactor::Continuous,
        ScreeningFactor::Continuous,
    ];
    assert_eq!(p["runs"].as_u64().unwrap() as usize, categorical_screening::default_runs(&kinds, false));
    let mut v = starting_values("categorical-screening");
    v["runs"] = json!("15");
    assert_eq!(preview(&mut s, "categorical-screening", v).unwrap()["runs"], json!(15));

    // A split-plot design needs a hard-to-change factor, and has whole plots.
    let made =
        phone(&mut s, "create_design", json!({ "design": "split-plot", "values": starting_values("split-plot") }))
            .unwrap();
    assert!(opened(&s, &made).find("Whole Plot").is_some());
    let mut v = starting_values("split-plot");
    for row in v["factors"].as_array_mut().unwrap() {
        row["changes"] = json!("easy");
    }
    let e = preview(&mut s, "split-plot", v).unwrap_err().to_string();
    assert!(e.contains("hard"), "{e}");

    // Central composite: face-centered puts the axial runs on the faces.
    let mut v = starting_values("central-composite");
    v["alpha"] = json!("face-centered");
    v["center_points"] = json!("1");
    v["units"] = json!("coded");
    let made = phone(&mut s, "create_design", json!({ "design": "central-composite", "values": v })).unwrap();
    let t = opened(&s, &made);
    assert_eq!(t.n_rows(), 8 + 6 + 1);
    let a = t.column(t.find("A").unwrap()).unwrap().as_numeric().unwrap().to_vec();
    assert!(a.iter().all(|x| x.abs() <= 1.0 + 1e-12));

    // Mixed levels: the product of the levels.
    let mut v = starting_values("mixed-level-factorial");
    v["factors"][1]["levels"] = json!("3");
    v["factors"][2]["levels"] = json!("4");
    assert_eq!(preview(&mut s, "mixed-level-factorial", v).unwrap()["runs"], json!(2 * 3 * 4));

    // Space filling: the runs asked for.
    let mut v = starting_values("latin-hypercube");
    v["runs"] = json!("12");
    assert_eq!(preview(&mut s, "latin-hypercube", v).unwrap()["runs"], json!(12));

    // Mixtures: a {3, 3} lattice has 10 blends, in percentages.
    let mut v = starting_values("simplex-lattice");
    v["degree"] = json!("3");
    v["total"] = json!(100);
    let made = phone(&mut s, "create_design", json!({ "design": "simplex-lattice", "values": v })).unwrap();
    let t = opened(&s, &made);
    assert_eq!(t.n_rows(), 10);
    let sum: f64 = ["A", "B", "C"].iter().map(|c| t.column(t.find(c).unwrap()).unwrap().as_numeric().unwrap()[0]).sum();
    assert!((sum - 100.0).abs() < 1e-9);
    let p = preview(&mut s, "extreme-vertices", starting_values("extreme-vertices")).unwrap();
    assert!(p["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("model")));
    let mut v = starting_values("extreme-vertices");
    v["components"][0]["low"] = json!("0.1");
    v["components"][0]["high"] = json!("0.05");
    assert!(preview(&mut s, "extreme-vertices", v).is_err(), "a lower bound above the upper");

    // Robust design: an L8 inner array crossed with an L4 outer array has 8
    // rows with a response column per outer run; replicates instead.
    let made = phone(
        &mut s,
        "create_design",
        json!({ "design": "robust-design", "values": starting_values("robust-design") }),
    )
    .unwrap();
    let t = opened(&s, &made);
    assert_eq!(t.n_rows(), 8);
    let mut v = starting_values("robust-design");
    v["use_outer"] = json!(false);
    v["replicates"] = json!("2");
    v["inner"] = json!("L9");
    v["control"] = json!([{ "name": "A", "levels": "" }, { "name": "B", "levels": "low, mid, high" }]);
    let made = phone(&mut s, "create_design", json!({ "design": "robust-design", "values": v })).unwrap();
    let t = opened(&s, &made);
    assert_eq!(t.n_rows(), 9);
    let b = t.column(t.find("B").unwrap()).unwrap();
    assert!((0..9).any(|r| b.cell_text(r) == "mid"));

    // Gauge worksheet: 10 parts × 3 operators × 3 measurements.
    let p = preview(&mut s, "gauge-worksheet", starting_values("gauge-worksheet")).unwrap();
    assert_eq!(p["runs"], json!(90));
    let mut v = starting_values("gauge-worksheet");
    v["layout"] = json!("nested");
    v["parts"] = json!("4");
    v["operators"] = json!("Ann, Bo");
    v["replicates"] = json!("2");
    assert_eq!(preview(&mut s, "gauge-worksheet", v).unwrap()["runs"], json!(4 * 2 * 2));
}

#[test]
fn augment_and_simulate_work_on_the_design_in_a_table() {
    let mut s = Session::new(Policy::default());
    let made = phone(
        &mut s,
        "create_design",
        json!({ "design": "full-factorial", "values": starting_values("full-factorial") }),
    )
    .unwrap();
    let id = made["tables"][0]["id"].as_str().unwrap().to_owned();
    let factors = json!([{ "column": "A" }, { "column": "B" }, { "column": "C" }]);

    // These need a table.
    let e = phone(&mut s, "preview_design", json!({ "design": "augment-design", "values": { "factors": factors } }));
    assert!(e.is_err());

    // A full fold-over doubles the runs, in a new table.
    let args = json!({ "design": "augment-design", "table": id, "values": { "factors": factors, "responses": ["Y"] } });
    let p = phone(&mut s, "preview_design", args.clone()).unwrap();
    assert_eq!(p["runs"], json!(16));
    let out = phone(&mut s, "create_design", args).unwrap();
    let t = opened(&s, &out);
    assert_eq!(t.n_rows(), 16);
    assert_ne!(out["tables"][0]["id"].as_str().unwrap(), id);

    // Center runs, and folding on one factor that must be a factor.
    let p = phone(
        &mut s,
        "preview_design",
        json!({ "design": "augment-design", "table": id, "values": { "factors": factors, "method": "center", "centers": "4" } }),
    )
    .unwrap();
    assert_eq!(p["runs"], json!(12));
    let e = phone(
        &mut s,
        "preview_design",
        json!({ "design": "augment-design", "table": id, "values": { "factors": factors, "fold": "Y" } }),
    )
    .unwrap_err()
    .to_string();
    assert!(e.contains("not one of the factors"), "{e}");

    // D-optimal runs for the quadratic model.
    let p = phone(
        &mut s,
        "preview_design",
        json!({ "design": "augment-design", "table": id,
                "values": { "factors": factors, "method": "optimal", "model": "quadratic", "runs": "6" } }),
    )
    .unwrap();
    assert_eq!(p["runs"], json!(14));

    // Simulated responses go into the table; their coefficients open as a
    // new table. They are the responses the desktop's request makes.
    let before = s.document(&id).unwrap().project.table.clone();
    let declared: Vec<DeclaredFactor> = ["A", "B", "C"]
        .iter()
        .map(|n| DeclaredFactor { column: before.find(n).unwrap(), low: None, high: None })
        .collect();
    let mut desktop = SimulateRequest::new(declared);
    desktop.count = 3;
    desktop.formula = ModelFormula::interactions(3).describe(&["A", "B", "C"].map(String::from));
    let expected = simulate_design_responses(&before, &desktop).unwrap();
    let args = json!({ "design": "simulate-responses", "table": id, "values": { "factors": factors, "count": "3" } });
    let p = phone(&mut s, "preview_design", args.clone()).unwrap();
    assert_eq!(p["summary"], "3 simulated responses");
    let out = phone(&mut s, "create_design", args).unwrap();
    let after = &s.document(&id).unwrap().project.table;
    assert_eq!(after.n_cols(), before.n_cols() + 3);
    for (j, c) in expected.columns.iter().enumerate() {
        let added = after.column(before.n_cols() + j).unwrap();
        assert_eq!(added.name, c.name);
        assert_eq!(added.as_numeric(), c.as_numeric());
    }
    assert_eq!(out["changed"]["id"], json!(id));
    assert_eq!(opened(&s, &out).n_rows(), 3);
}

/// Simulated responses are one step on the undo list, with the table of
/// their coefficients.
#[test]
fn simulated_responses_undo_as_one_step() {
    let mut s = Session::new(Policy::default());
    let values = starting_values("full-factorial");
    let made = phone(&mut s, "create_design", json!({ "design": "full-factorial", "values": values })).unwrap();
    let id = made["tables"][0]["id"].as_str().unwrap().to_owned();
    let columns = s.document(&id).unwrap().project.table.n_cols();
    let tables = s.documents().len();
    let factors = json!([{ "column": "A" }, { "column": "B" }, { "column": "C" }]);
    let args = json!({ "design": "simulate-responses", "table": id, "values": { "factors": factors, "count": "3" } });
    phone(&mut s, "create_design", args).unwrap();
    assert_eq!(s.documents().len(), tables + 1);
    let undone = phone(&mut s, "undo", json!({ "table": id })).unwrap();
    assert_eq!(undone["undone"], "Simulate responses");
    assert_eq!(s.document(&id).unwrap().project.table.n_cols(), columns);
    assert_eq!(s.documents().len(), tables);
}

/// Components with no upper bound reach the mixture's total, whatever it is.
#[test]
fn mixture_components_reach_a_total_of_100() {
    let mut s = Session::new(Policy::default());
    let mut v = starting_values("extreme-vertices");
    v["total"] = json!("100");
    let made = phone(&mut s, "create_design", json!({ "design": "extreme-vertices", "values": v })).unwrap();
    let t = opened(&s, &made);
    let a = t.column(t.find("A").unwrap()).unwrap().as_numeric().unwrap().to_vec();
    assert!(a.iter().any(|x| (x - 100.0).abs() < 1e-9), "{a:?}");
}

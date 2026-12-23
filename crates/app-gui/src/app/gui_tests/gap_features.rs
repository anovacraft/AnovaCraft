//! Additions of December 2026: the lack-of-fit rows and residual tests of
//! linear models, folded normal capability, stem-and-leaf displays, the
//! empirical CDF layer, stacked areas and margin histograms on the graph
//! canvas.

use super::*;

/// A graph canvas of `spec` on sample `name`, its reports replaced, in a
/// tall window on the results view.
fn canvas(name: &str, spec: stat_viz::GraphSpec) -> Gui {
    let mut gui = Gui::with_sample(name);
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Graph(Box::new(spec)));
    gui.harness.set_size(egui::vec2(1400.0, 1400.0));
    gui.results();
    gui
}

/// The graph canvas's current specification.
fn spec(gui: &Gui) -> stat_viz::GraphSpec {
    let app = gui.app();
    let app_model::SavedReport::Graph { spec } = app.documents[app.active].reports[0].saved() else {
        panic!("a graph")
    };
    *spec
}

/// Whether any painted text contains `part`.
fn painted_part(gui: &Gui, part: &str) -> bool {
    gui.painted_text().iter().any(|t| t.contains(part))
}

/// A straight-line model of a response on a dose given three times at each
/// of five levels: the ANOVA splits its error into lack of fit and pure
/// error, and the options menu adds the residual tests.
#[test]
fn linear_model_shows_lack_of_fit_and_residual_tests() {
    let mut gui = Gui::start();
    let dose: Vec<f64> = [1.0, 2.0, 3.0, 4.0, 5.0].iter().flat_map(|d| [*d; 3]).collect();
    let response: Vec<f64> = dose.iter().enumerate().map(|(i, d)| 2.0 + 1.5 * d - 0.2 * d * d + 0.1 * (i % 3) as f64).collect();
    let table = stat_data::DataTable::new(
        "Dose response",
        vec![stat_data::Column::numeric("Dose", dose), stat_data::Column::numeric("Response", response)],
    )
    .unwrap();
    gui.app_mut().open_table(table, None);
    gui.app_mut().add_report(ReportRequest::Linear(app_model::LinearModelSpec {
        response: 1,
        predictors: vec![0],
        effects: Vec::new(),
        splines: Vec::new(),
    }));
    gui.harness.set_size(egui::vec2(1500.0, 2400.0));
    gui.results();
    assert!(painted_part(&gui, "Lack of fit"), "{:?}", gui.painted_text());
    assert!(painted_part(&gui, "Pure error"));
    assert!(!painted_part(&gui, "Breusch–Pagan"), "the residual tests are off by default");
    gui.click("⋯ Options");
    gui.click("Residual tests (Durbin–Watson, Breusch–Pagan)");
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    assert!(painted_part(&gui, "Residual Tests"), "{:?}", gui.painted_text());
    assert!(painted_part(&gui, "Breusch–Pagan LM (Koenker)"));
    assert!(painted_part(&gui, "Durbin–Watson d"));
    gui.shot("linear-residual-tests");
}

/// The capability dialog lists the folded normal among the distributions,
/// and the report fits it.
#[test]
fn capability_dialog_offers_the_folded_normal() {
    const T: &str = "Process capability";
    let mut gui = Gui::with_sample("Fill weights");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.run();
    gui.menu(&["Quality", "Process capability…"]);
    gui.choose(T, 0, "Weight (g)");
    // Find the distribution list: the drop-down that offers "Folded normal".
    let n = gui.window(T).get_all_by_role(Role::ComboBox).count();
    let mut chosen = false;
    for i in 0..n {
        gui.window(T).get_all_by_role(Role::ComboBox).nth(i).expect("list").simulate_click();
        gui.run();
        let entry = |node: &Node<'_>| {
            node.role() != Role::Label && node.toggled().is_some() && node.label().as_deref() == Some("Folded normal")
        };
        if gui.harness.query_by(entry).is_some() {
            // The list scrolls: bring the entry (near its end) into view.
            let first = |node: &Node<'_>| {
                node.role() != Role::Label && node.toggled().is_some() && node.label().as_deref() == Some("Johnson transformation")
            };
            let b = gui.harness.get_by(first).raw_bounds().expect("placed");
            let at = egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32);
            for _ in 0..12 {
                let events = &mut gui.harness.input_mut().events;
                events.push(egui::Event::PointerMoved(at));
                events.push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -120.0),
                    modifiers: egui::Modifiers::NONE,
                });
                gui.harness.run_steps(4);
            }
            gui.harness.get_by(entry).click();
            gui.run();
            if gui.harness.query_by(entry).is_some() {
                gui.harness.press_key(egui::Key::Escape);
                gui.run();
            }
            chosen = true;
            break;
        }
        gui.harness.press_key(egui::Key::Escape);
        gui.run();
    }
    assert!(chosen, "a list offers the folded normal");
    assert!(painted_part(&gui, "Folded normal"), "the list shows the choice: {:?}", gui.painted_text());
    let upper = |node: &Node<'_>| node.role() == Role::CheckBox && node.label().as_deref() == Some("Upper limit (USL)");
    gui.harness.get_by(upper).simulate_click();
    gui.run();
    let run = |node: &Node<'_>| node.role() == Role::Button && node.toggled().is_none() && node.label().as_deref() == Some("Run");
    gui.harness.get_by(run).simulate_click();
    gui.run();
    let app_model::SavedReport::Capability { request } = gui.app().documents[active].reports[0].saved() else {
        panic!("not a capability report")
    };
    assert_eq!(
        request.model,
        stat_quality::nonnormal::CapabilityModel::Distribution(stat_core::distribution_fit::FitFamily::FoldedNormal)
    );
}

/// The distribution report's options add a stem-and-leaf display.
#[test]
fn distribution_report_adds_a_stem_and_leaf_display() {
    let mut gui = Gui::with_sample("Fill weights");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Distribution(app_model::DistributionRequest::new(1)));
    gui.harness.set_size(egui::vec2(1400.0, 3000.0));
    gui.results();
    assert!(!painted_part(&gui, "Leaf unit"));
    gui.click("⋯ Options");
    gui.click("Stem and leaf");
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    assert!(painted_part(&gui, "Stem and Leaf"), "{:?}", gui.painted_text());
    assert!(painted_part(&gui, "Leaf unit"));
    let app_model::SavedReport::Distribution { options, .. } = gui.app().documents[active].reports[0].saved() else {
        panic!("a distribution report")
    };
    assert!(options.show_stem_leaf);
}

/// The ECDF toggle draws the empirical CDF of the column across (turning
/// the points off) with its own vertical title.
#[test]
fn ecdf_layer_from_the_layer_bar() {
    let mut gui = canvas(
        "Regional climate",
        stat_viz::GraphSpec {
            encoding: stat_viz::EncodingPlan {
                x: vec!["Rainfall (mm)".into()],
                color: Some("Region".into()),
                ..Default::default()
            },
            points: Some(stat_viz::PointsElement::default()),
            ..stat_viz::GraphSpec::default()
        },
    );
    gui.more_layer("ECDF");
    let s = spec(&gui);
    assert!(s.ecdf.is_some() && s.points.is_none());
    assert!(painted_part(&gui, "Cumulative proportion"), "{:?}", gui.painted_text());
    gui.shot("graph-ecdf");
}

/// The line layer's settings stack the subgroups' areas.
#[test]
fn line_layer_stacks_areas() {
    let mut gui = canvas(
        "Energy mix",
        stat_viz::GraphSpec {
            encoding: stat_viz::EncodingPlan {
                x: vec!["Year".into()],
                y: vec!["Output (TWh)".into()],
                color: Some("Source".into()),
                ..Default::default()
            },
            points: None,
            line: Some(stat_viz::LineElement { connect: stat_viz::LineConnect::XOrder, ..Default::default() }),
            ..stat_viz::GraphSpec::default()
        },
    );
    gui.layer_settings("Line");
    gui.click("Stack the subgroups' areas");
    assert_eq!(spec(&gui).line.unwrap().fill, stat_viz::LineFill::Stacked);
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    assert!(painted_part(&gui, "Areas stacked by subgroup"), "{:?}", gui.painted_text());
    gui.shot("graph-stacked-area");
}

/// Choosing the margin-histogram chart from the Chart list draws the
/// scatter with a histogram above and one to its right, the right one in a
/// narrower column than the scatter.
#[test]
fn margin_histograms_from_the_chart_list() {
    let mut gui = canvas(
        "Regional climate",
        stat_viz::GraphSpec {
            encoding: stat_viz::EncodingPlan {
                x: vec!["July (°C)".into()],
                y: vec!["Sunshine (h)".into()],
                color: Some("Region".into()),
                ..Default::default()
            },
            points: Some(stat_viz::PointsElement::default()),
            ..stat_viz::GraphSpec::default()
        },
    );
    let entry = |n: &Node<'_>| {
        n.role() != Role::Label && n.toggled().is_some() && n.label().as_deref() == Some("Scatter with margin histograms")
    };
    gui.harness.get_all_by_role(Role::ComboBox).next().expect("the chart list").simulate_click();
    gui.run();
    gui.harness.get_by(entry).click();
    gui.run();
    if gui.harness.query_by(entry).is_some() {
        gui.harness.press_key(egui::Key::Escape);
        gui.run();
    }
    assert_eq!(spec(&gui).form, stat_viz::GraphForm::Margins);
    assert!(painted_part(&gui, "Count"), "{:?}", gui.painted_text());
    // The graph's title (whole in its heading, maybe shortened in the sidebar).
    let title = "Scatter with Margin Histograms: Sunshine (h) by July (°C)";
    assert!(painted_part(&gui, title) || gui.shows(title));
    gui.shot("graph-margin-histograms");
}

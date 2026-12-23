//! Graph canvas: summary points drawn over the data with their numbers
//! written beside them, stacked panels lined up on the left, and columns
//! dragged off the graph to remove them.

use super::*;
use stat_viz::Mark;
use stat_viz::summary::{SummaryStat, ValueLabel, summarize};

fn saved_spec(gui: &Gui) -> stat_viz::GraphSpec {
    let doc = &gui.app().documents[gui.app().active];
    let app_model::SavedReport::Graph { spec } = doc.reports[0].saved() else { panic!("a graph report") };
    *spec
}

/// `sample` with its own reports closed and a graph canvas of `spec`.
fn canvas(sample: &str, spec: stat_viz::GraphSpec) -> Gui {
    let mut gui = Gui::with_sample(sample);
    gui.harness.set_size(egui::vec2(1700.0, 1500.0));
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().documents[active].workspace = Workspace::Results;
    gui.app_mut().add_report(ReportRequest::Graph(Box::new(spec)));
    gui.run();
    gui
}

fn rect(node: &Node<'_>) -> egui::Rect {
    let b = node.raw_bounds().expect("the control has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

/// The settings menu of the layer `toggle` (the ⚙ on its chip).
fn open_layer_settings(gui: &mut Gui, toggle: &str) {
    gui.layer_settings(toggle);
}

fn button(gui: &mut Gui, pressed: bool, pos: egui::Pos2) {
    gui.harness.input_mut().events.push(egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    });
    gui.harness.step();
}

/// Press on `from` and move to `to` in steps, without letting go.
fn drag_to(gui: &mut Gui, from: egui::Pos2, to: egui::Pos2) {
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(from));
    gui.harness.step();
    button(gui, true, from);
    for i in 1..=8 {
        gui.harness.input_mut().events.push(egui::Event::PointerMoved(from.lerp(to, i as f32 / 8.0)));
        gui.harness.step();
    }
    gui.harness.step();
}

/// Summary diamonds are drawn over the points, and ticking numbers in the
/// Summary settings writes them beside each diamond (saved with the graph).
#[test]
fn summary_numbers_are_written_beside_the_points() {
    let spec = stat_viz::GraphSpec {
        encoding: stat_viz::EncodingPlan {
            x: vec!["Fertilizer".into()],
            y: vec!["Height".into()],
            ..Default::default()
        },
        points: Some(stat_viz::PointsElement::default()),
        summary: Some(stat_viz::SummaryElement::default()),
        ..stat_viz::GraphSpec::default()
    };
    let mut gui = canvas("Plant growth", spec);
    let kinds = saved_spec(&gui).layer_kinds();
    let at = |k| kinds.iter().position(|x| *x == k);
    assert!(at(stat_viz::ElementKind::Points) < at(stat_viz::ElementKind::Summary), "summaries in front: {kinds:?}");
    open_layer_settings(&mut gui, "Summary");
    gui.press("Standard deviation");
    gui.press("Count (n)");
    let spec = saved_spec(&gui);
    let labels = spec.summary.unwrap().value_labels;
    assert_eq!(labels.items(), [ValueLabel::StdDev, ValueLabel::Count]);
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    gui.shot("graph-summary-value-labels");
    // Each level's numbers, from its rows.
    let doc = &gui.app().documents[gui.app().active];
    let col = |n: &str| doc.table.column(doc.table.find(n).unwrap()).unwrap();
    let (f, h) = (col("Fertilizer"), col("Height"));
    let first = f.level_text(0);
    let obs: Vec<(f64, f64, f64)> = (0..doc.table.n_rows())
        .filter(|&r| f.level_text(r) == first)
        .map(|r| (h.as_numeric().unwrap()[r], 1.0, 1.0))
        .collect();
    let sd = summarize(&obs, SummaryStat::StdDev).unwrap();
    let want = format!("  SD {}\n  n = {}", stat_viz::view::format_value(sd), obs.len());
    let painted = gui.painted_text();
    assert!(painted.contains(&want), "{want:?} in {painted:?}");
    // The labels are in the summary layer, drawn after the points.
    let frame = spec.frame(&doc.table, &doc.rows).unwrap();
    let layers = spec.layers(&frame, &doc.rows);
    let texts = layers[0].iter().flat_map(|l| &l.marks).filter(|m| matches!(m, Mark::Text { .. })).count();
    assert_eq!(texts, frame.panels[0].x.levels().len());
}

/// Stacked panels whose tick labels differ in width still start their
/// plot areas at the same left edge.
#[test]
fn stacked_panels_line_up_on_the_left() {
    let spec = stat_viz::GraphSpec {
        encoding: stat_viz::EncodingPlan {
            x: vec!["GNP".into()],
            y: vec!["Employed".into(), "Unemployed".into()],
            ..Default::default()
        },
        points: Some(stat_viz::PointsElement::default()),
        ..stat_viz::GraphSpec::default()
    };
    let gui = canvas("Longley", spec);
    let rulers: Vec<egui::Rect> = gui.harness.get_all_by_label("Vertical axis ruler").map(|n| rect(&n)).collect();
    assert_eq!(rulers.len(), 2, "one per panel");
    assert!(rulers[0].top() < rulers[1].top(), "stacked");
    assert!((rulers[0].right() - rulers[1].right()).abs() < 0.5, "plot areas start together: {rulers:?}");
}

/// A column on a shelf, or an axis title, dragged off the graph leaves
/// it; while it is away from every drop place a tag says so.
#[test]
fn columns_dragged_off_the_graph_are_removed() {
    let spec = stat_viz::GraphSpec {
        encoding: stat_viz::EncodingPlan {
            x: vec!["GNP".into()],
            y: vec!["Employed".into(), "Unemployed".into()],
            ..Default::default()
        },
        points: Some(stat_viz::PointsElement::default()),
        ..stat_viz::GraphSpec::default()
    };
    let mut gui = canvas("Longley", spec);
    // Off the graph: the sidebar, below the variables.
    let away = egui::pos2(120.0, 700.0);
    let title = rect(&gui.harness.get_by_label("Horizontal axis title")).center();
    drag_to(&mut gui, title, away);
    let painted = gui.painted_text();
    assert!(
        painted.iter().any(|t| t == "Let go to remove GNP from X axis"),
        "the tag names what letting go does: {painted:?}"
    );
    gui.shot("graph-drag-off");
    button(&mut gui, false, away);
    gui.run();
    let spec = saved_spec(&gui);
    assert!(spec.encoding.x.is_empty(), "{:?}", spec.encoding);
    assert_eq!(spec.encoding.y, ["Employed", "Unemployed"]);

    // A vertical axis title dropped on the centre zone colours by it
    // instead (a move, not a copy).
    let mut gui = canvas(
        "Longley",
        stat_viz::GraphSpec {
            encoding: stat_viz::EncodingPlan {
                x: vec!["GNP".into()],
                y: vec!["Employed".into(), "Unemployed".into()],
                ..Default::default()
            },
            points: Some(stat_viz::PointsElement::default()),
            ..stat_viz::GraphSpec::default()
        },
    );
    let titles: Vec<egui::Rect> = gui.harness.get_all_by_label("Vertical axis title").map(|n| rect(&n)).collect();
    assert_eq!(titles.len(), 2);
    let rulers: Vec<egui::Rect> = gui.harness.get_all_by_label("Vertical axis ruler").map(|n| rect(&n)).collect();
    let x_ruler = rect(&gui.harness.get_all_by_label("Horizontal axis ruler").last().unwrap());
    let centre = egui::pos2(x_ruler.center().x, rulers[0].bottom());
    drag_to(&mut gui, titles[1].center(), centre);
    button(&mut gui, false, centre);
    gui.run();
    let spec = saved_spec(&gui);
    assert_eq!(spec.encoding.y, ["Employed"]);
    assert_eq!(spec.encoding.color.as_deref(), Some("Unemployed"));

    // A shelf chip let go away from the shelves and panels leaves too (the
    // variables list on the left shows the same name; the chip is right of it).
    let chip = gui
        .harness
        .get_all_by_label("Employed")
        .map(|n| rect(&n))
        .filter(|r| r.left() > 320.0)
        .min_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the Employed chip");
    drag_to(&mut gui, chip.center(), away);
    button(&mut gui, false, away);
    gui.run();
    let spec = saved_spec(&gui);
    assert!(spec.encoding.y.is_empty(), "{:?}", spec.encoding);
    assert_eq!(spec.encoding.x, ["GNP"]);
}

//! The left sidebar can be dragged narrow: its rows shorten their text
//! instead of holding it wide, and the width it was dragged to is kept.
//! Its notes box is resized by dragging, and keeps its height too.

use super::*;

/// The sidebar's current width, from egui's stored panel state.
fn sidebar_width(gui: &Gui) -> f32 {
    egui::containers::panel::PanelState::load(&gui.harness.ctx, egui::Id::new("variables"))
        .expect("the sidebar was drawn")
        .rect
        .width()
}

/// Dragging the sidebar's edge far to the left stops at its narrowest
/// width, not at the width of its longest variable name; the width stays
/// put over later frames and is remembered for the next start.
#[test]
fn the_sidebar_drags_down_to_its_narrowest_width() {
    // Long variable names, which used to hold the sidebar wide.
    let mut gui = Gui::with_sample("Device-A");
    gui.perform(Action::Grid(vec![GridRequest::RenameColumn(
        0,
        "A very long variable name that would not fit a narrow sidebar".to_owned(),
    )]));
    gui.run();
    let start = sidebar_width(&gui);
    assert!(start > 200.0, "the sidebar starts at its default width, not {start}");
    let y = 500.0;
    gui.drag(egui::pos2(start, y), egui::pos2(10.0, y));
    gui.run();
    let narrow = sidebar_width(&gui);
    assert!((narrow - SIDEBAR_MIN_WIDTH).abs() < 1.0, "dragged down to {narrow}, not {SIDEBAR_MIN_WIDTH}");
    gui.harness.run_steps(10);
    assert!((sidebar_width(&gui) - narrow).abs() < 0.5, "the sidebar keeps its width over later frames");
    assert_eq!(gui.app().settings.sidebar_width, Some(SIDEBAR_MIN_WIDTH as u16), "the width is remembered");
    // The long name is still there (shortened on screen), and reachable.
    assert!(gui.shows("A very long variable name that would not fit a narrow sidebar"));

    // Dragging back out widens it again, and that width is remembered.
    gui.drag(egui::pos2(narrow, y), egui::pos2(300.0, y));
    gui.run();
    let wide = sidebar_width(&gui);
    assert!((wide - 300.0).abs() < 2.0, "dragged out to {wide}");
    assert_eq!(gui.app().settings.sidebar_width, Some(wide.round() as u16));
}

/// Nothing in the sidebar runs past its edge, however deep its tree: the
/// clinical trial project nests its imputed tables and their reports three
/// levels in, and every name there is cut to the room its row has.
#[test]
fn deep_sidebar_rows_keep_within_the_sidebar() {
    let mut gui = Gui::start();
    let n = app_model::sample::project_samples()
        .iter()
        .position(|s| s.name.starts_with("Clinical trial with dropout"))
        .expect("the sample project");
    gui.perform(Action::OpenProjectSample(n));
    let index = gui.app().documents.iter().position(|d| d.table.name() == "20 imputations").expect("the table");
    gui.app_mut().set_active(index);
    gui.run();
    gui.harness.run_steps(4);
    let panel = egui::containers::panel::PanelState::load(&gui.harness.ctx, egui::Id::new("variables"))
        .expect("the sidebar was drawn")
        .rect;
    let edge = panel.right();
    let over: Vec<(String, f32)> = gui
        .painted_text_rects()
        .into_iter()
        .filter(|(_, ink, _)| {
            panel.y_range().contains(ink.center().y) && ink.left() < edge - 20.0 && ink.right() > edge - 2.0
        })
        .map(|(t, ink, _)| (t, ink.right()))
        .collect();
    assert!(over.is_empty(), "text running past the sidebar's edge at {edge}: {over:?}");
}

/// Where `node` is on screen.
fn bounds(node: Node<'_>) -> egui::Rect {
    let b = node.raw_bounds().expect("the control has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

/// The sidebar's notes box opens tall, and the grip at its top drags it
/// taller (up) or shorter (down); the height is remembered.
#[test]
fn the_notes_box_resizes_from_the_grip_at_its_top() {
    let mut gui = Gui::with_sample("Longley");
    gui.click("Notes");
    let editor = |gui: &Gui| bounds(gui.harness.get_by_role(Role::MultilineTextInput));
    let start = editor(&gui);
    assert!(start.height() >= notes::NOTES_DEFAULT_HEIGHT - 4.0, "the notes box starts tall, not {}", start.height());
    assert_eq!(gui.app().settings.notes_height, None);
    let grip = bounds(gui.widget("Resize notes"));
    assert!(grip.bottom() <= start.top() + 1.0, "the grip sits at the box's top edge ({grip:?} vs {start:?})");

    // Up makes it taller, with its bottom edge where it was.
    gui.drag(grip.center(), grip.center() - egui::vec2(0.0, 100.0));
    gui.harness.run_steps(4);
    let taller = editor(&gui);
    assert!((taller.height() - start.height() - 100.0).abs() < 4.0, "dragged from {start:?} to {taller:?}");
    assert!((taller.bottom() - start.bottom()).abs() < 1.0, "the box stays pinned to the sidebar's bottom ({start:?} vs {taller:?})");
    let saved = gui.app().settings.notes_height.expect("the height is remembered");
    assert!((f32::from(saved) - (notes::NOTES_DEFAULT_HEIGHT + 100.0)).abs() < 4.0, "remembered {saved}");

    // Far down stops at its shortest.
    let grip = bounds(gui.widget("Resize notes"));
    gui.drag(grip.center(), grip.center() + egui::vec2(0.0, 600.0));
    gui.harness.run_steps(4);
    assert_eq!(gui.app().settings.notes_height, Some(notes::NOTES_MIN_HEIGHT as u16));
    assert!(editor(&gui).height() < start.height() / 2.0, "dragged down to {:?}", editor(&gui));
}

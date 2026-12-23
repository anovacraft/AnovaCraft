//! Workspace polish: the "Undo remove" offer floats above the status bar
//! instead of crowding it, long names in the sidebar are cut in the middle
//! so both ends stay readable, and the start page's short labels.

use super::*;

/// Where `text` was painted, if it was.
fn painted_at(gui: &Gui, text: &str) -> Option<egui::Rect> {
    gui.painted_text_rects().into_iter().find(|(t, _, _)| t == text).map(|(_, r, _)| r)
}

/// Removing a report offers "Undo remove" in a pill above the status bar
/// (not in it, beside the row counts); the link puts the report back.
#[test]
fn undo_remove_floats_above_the_status_bar() {
    let mut gui = Gui::with_sample("Catalyst factorial");
    gui.results();
    let active = gui.app().active;
    let reports = gui.app().documents[active].reports.len();
    assert!(reports > 0, "the sample opens with a report");
    gui.app_mut().documents[active].reports[0].remove_requested = true;
    gui.run();
    assert_eq!(gui.app().documents[active].reports.len(), reports - 1);
    gui.shot("undo-remove-pill");
    assert!(gui.painted_text().iter().any(|t| t.starts_with("Removed “")), "{:?}", gui.painted_text());
    let b = gui.harness.get_by_label("Undo remove").raw_bounds().expect("the link has a position");
    let link = egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
    let counts = gui
        .painted_text_rects()
        .into_iter()
        .filter(|(t, _, _)| t.starts_with("20 rows · ") && t.contains("selected"))
        .map(|(_, r, _)| r)
        .max_by(|a, b| a.top().total_cmp(&b.top()))
        .expect("the row counts are in the status bar");
    assert!(link.bottom() < counts.top(), "the offer sits above the status bar: {link:?} vs {counts:?}");
    gui.harness.get_by_label("Undo remove").simulate_click();
    gui.run();
    assert_eq!(gui.app().documents[active].reports.len(), reports, "the report is back");
    assert!(!gui.shows("Undo remove"), "the offer goes once used");
}

/// A report title too long for the sidebar, with no other report sharing
/// its start, is cut at its end on a word ("Linear Model: Yield ~
/// Temperature + …"), while screen readers and the tooltip have the whole
/// title.
#[test]
fn long_sidebar_names_are_cut_at_their_end() {
    let gui = Gui::with_sample("Catalyst factorial");
    let active = gui.app().active;
    let title = gui.app().documents[active].reports[0].title();
    assert!(title.ends_with("Temperature²"), "{title}");
    assert!(gui.shows(&title), "the whole title is the row's accessible name");
    let shown = gui
        .painted_text()
        .into_iter()
        .find(|t| t.starts_with("Linear Model:") && t != &title)
        .unwrap_or_else(|| panic!("the title is shortened in the sidebar: {:?}", gui.painted_text()));
    assert!(shown.starts_with("Linear Model: Yield") && shown.ends_with('…'), "{shown}");
    assert!(!shown.contains(" …"), "no space before the cut: {shown}");
}

/// The start page's notes are short phrases, and the empty Recent projects
/// box says so in one line.
#[test]
fn start_page_labels_are_short() {
    let gui = Gui::start();
    let samples = app_model::sample::catalog().len();
    let says = |part: &str| gui.painted_text().iter().any(|t| t.contains(part));
    assert!(says(&format!("{samples} datasets with reports")), "{:?}", gui.painted_text());
    assert!(says("Each opens its dialog"));
    if gui.app().welcome_data().recent.is_empty() {
        assert!(painted_at(&gui, "None yet: projects and files you open or save appear here").is_some());
    }
}

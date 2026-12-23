//! The report's ⋯ Options menu: its on/off options are switches under a
//! "Show in report" heading, first in the menu; what can be done with the
//! report follows, and Remove report (in red) comes last. Columns the
//! report can add sit in a "Save to the table" submenu, and options that
//! apply only to one-way models appear only for them.

use super::*;

/// Where `text` was painted (its first painting), top to bottom.
fn top_of(gui: &Gui, text: &str) -> f32 {
    gui.painted_text_rects()
        .into_iter()
        .find(|(t, _, _)| t == text)
        .map(|(_, r, _)| r.top())
        .unwrap_or_else(|| panic!("{text} is not painted"))
}

/// The colour `text` was painted in.
pub(super) fn colour_of(gui: &Gui, text: &str) -> egui::Color32 {
    fn find(shape: &egui::Shape, text: &str) -> Option<egui::Color32> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => t
                .galley
                .job
                .sections
                .first()
                .map(|s| if s.format.color == egui::Color32::PLACEHOLDER { t.fallback_color } else { s.format.color }),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| find(s, text)),
            _ => None,
        }
    }
    gui.harness.output().shapes.iter().find_map(|s| find(&s.shape, text)).expect("painted")
}

/// Whether the switch labelled `label` is on.
fn is_on(gui: &Gui, label: &str) -> bool {
    gui.widget(label).toggled() == Some(egui::accesskit::Toggled::True)
}

/// A one-way model's menu: switches (seen as checkboxes) under the heading,
/// the one-way options among them, then the report's actions, and Remove
/// report last, in red. Flipping a switch changes it in place.
#[test]
fn report_options_are_switches_first_and_remove_comes_last() {
    let mut gui = Gui::with_sample("Silicon resistivity");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Linear(app_model::LinearModelSpec {
        response: 1,
        predictors: vec![0],
        effects: Vec::new(),
        splines: Vec::new(),
    }));
    gui.harness.set_size(egui::vec2(1500.0, 1600.0));
    gui.results();
    gui.click("⋯ Options");
    gui.shot("report-options-menu");

    assert_eq!(gui.widget("Residual plot").role(), Role::CheckBox, "a switch reads as a checkbox");
    assert!(gui.widget("Tests of equal variances (Levene, Brown–Forsythe, Bartlett)").toggled().is_some());
    let heading = top_of(&gui, "Show in report");
    let first = top_of(&gui, "Analysis of variance");
    assert!(heading < first, "the heading sits above the first switch");
    let order = ["Analysis of variance", "Edit analysis…", "Export report…", "Collapse all sections", "Remove report"];
    let tops: Vec<f32> = order.iter().map(|t| top_of(&gui, t)).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{order:?} in order: {tops:?}");
    let chrome = if gui.harness.ctx.style().visuals.dark_mode { theme::Chrome::dark() } else { theme::Chrome::light() };
    assert_eq!(colour_of(&gui, "Remove report"), chrome.destructive);

    let before = is_on(&gui, "Residual plot");
    gui.click("Residual plot");
    assert_eq!(is_on(&gui, "Residual plot"), !before, "the switch flips");
}

/// A model with continuous predictors has no one-way options, and its
/// columns are offered in the "Save to the table" submenu.
#[test]
fn one_way_options_are_hidden_and_save_items_are_in_a_submenu() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    let options = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("⋯ Options");
    gui.harness.get_all_by(options).next().expect("a report").simulate_click();
    gui.run();
    assert!(gui.shows("Analysis of variance"));
    assert!(!gui.shows("Tests of equal variances (Levene, Brown–Forsythe, Bartlett)"), "no one-way options");
    assert!(!gui.shows("Save residuals"), "saving waits in the submenu");
    gui.open_submenu("Save to the table");
    let n_cols = gui.app().documents[gui.app().active].table.n_cols();
    gui.click("Save residuals");
    assert_eq!(gui.app().documents[gui.app().active].table.n_cols(), n_cols + 1, "a column was added");
}

//! Dialogs and other floating windows in the window look: no tinted band
//! behind the title, which is semibold at 14 points; a small close cross
//! that sits on a round fill under the pointer; the contents and the page
//! keep the page's style. And the toolbar's Open in window button: its glyph
//! and label side by side with room between them.

use super::*;

/// The colours of the theme the test runs in.
fn chrome(gui: &Gui) -> theme::Chrome {
    if gui.harness.ctx.style().visuals.dark_mode { theme::Chrome::dark() } else { theme::Chrome::light() }
}

/// Every shape painted in the last frame, nested ones included.
fn shapes(gui: &Gui) -> Vec<egui::Shape> {
    fn collect(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    gui.harness.output().shapes.iter().for_each(|s| collect(&s.shape, &mut out));
    out
}

/// The font size `text` was painted at.
fn size_of(gui: &Gui, text: &str) -> f32 {
    shapes(gui)
        .iter()
        .find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == text => t.galley.job.sections.first().map(|s| s.format.font_id.size),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} is not painted"))
}

fn centre_of(node: &Node<'_>) -> egui::Pos2 {
    let b = node.raw_bounds().expect("a position");
    egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
}

#[test]
fn dialogs_have_a_plain_title_bar_and_a_round_close_button() {
    let mut gui = Gui::with_sample("Longley");
    let page = (*gui.harness.ctx.style()).clone();
    gui.menu(&["Model", "Linear model…"]);
    let window = gui.window("Linear model").raw_bounds().expect("the dialog");
    let top = egui::Rect::from_min_max(
        egui::pos2(window.x0 as f32, window.y0 as f32),
        egui::pos2(window.x1 as f32, window.y0 as f32 + 24.0),
    );
    // egui fills the title bar of the window in front with a band.
    let band = page.visuals.widgets.open.weak_bg_fill;
    let banded = shapes(&gui).iter().any(|s| matches!(s, egui::Shape::Rect(r) if r.fill == band && r.rect.contains(top.center())));
    assert!(!banded, "no band behind the title");
    assert!((size_of(&gui, "Linear model") - 14.0).abs() < 0.01, "a 14-point title");
    assert_eq!(*gui.harness.ctx.style(), page, "the page keeps its style");

    // The close cross sits on a round fill under the pointer, and closes.
    let close = centre_of(&gui.window("Linear model").get_by_label("Close window"));
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(close));
    gui.run();
    let c = chrome(&gui);
    let backed = shapes(&gui)
        .iter()
        .any(|s| matches!(s, egui::Shape::Circle(r) if r.fill == c.control_hover && r.center.distance(close) < 1.5));
    assert!(backed, "a round fill behind the cross");
    gui.window("Linear model").get_by_label("Close window").simulate_click();
    gui.run();
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Linear model").is_none(), "the dialog closes");
}

#[test]
fn the_new_window_button_puts_room_between_its_glyph_and_label() {
    let mut gui = Gui::with_sample("Longley");
    let button = gui.widget("Open in window").raw_bounds().expect("the toolbar's Open in window button");
    let (_, text, _) = gui
        .painted_text_rects()
        .into_iter()
        .filter(|(t, _, _)| t == "Open in window")
        .find(|(_, r, _)| f64::from(r.left()) >= button.x0 && f64::from(r.right()) <= button.x1 + 0.5)
        .expect("its label is painted inside it");
    // Padding, the 14-point glyph and a gap come first.
    assert!(f64::from(text.left()) - button.x0 >= 8.0 + 14.0 + 5.0, "label at {text:?} in {button:?}");
    let rows = gui.app().documents.len();
    gui.click("Open in window");
    assert_eq!(gui.app().documents.len(), rows, "it opens a window, not a table");
}

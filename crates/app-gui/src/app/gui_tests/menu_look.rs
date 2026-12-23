//! Menus, right-click menus and drop-down lists in the menu look: a panel
//! of their own colour with large rounded corners, 24-point rows, the row
//! under the pointer filled with the accent and its text white; on/off
//! options as switches that fill the row, choices and the menu bar's on/off
//! items as ticked rows, shortcuts at the right of their row. The page's
//! own style is left as it was.

use super::options_menu::colour_of;
use super::*;

/// The colours of the theme the test runs in.
fn chrome(gui: &Gui) -> theme::Chrome {
    if gui.harness.ctx.style().visuals.dark_mode { theme::Chrome::dark() } else { theme::Chrome::light() }
}

/// The rectangles painted in the last frame, nested shapes included.
fn painted_rects(gui: &Gui) -> Vec<egui::epaint::RectShape> {
    fn collect(shape: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Rect(r) => out.push(r.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    gui.harness.output().shapes.iter().for_each(|s| collect(&s.shape, &mut out));
    out
}

/// Whether a menu panel is painted: the menu colour, its corner radius.
fn shows_menu_panel(gui: &Gui) -> bool {
    let c = chrome(gui);
    painted_rects(gui)
        .iter()
        .any(|r| r.fill == c.menu && r.corner_radius == egui::CornerRadius::same(theme::MENU_RADIUS))
}

/// The bounds of the control labelled `label`.
fn bounds(gui: &Gui, label: &str) -> egui::Rect {
    let b = gui.widget(label).raw_bounds().expect("the control has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

/// The ⋯ Options menu is a menu panel with roomy rows; the row under the
/// pointer is filled with the accent and its text turns white; closing it
/// leaves the page's style as it was.
#[test]
fn a_report_menu_has_the_menu_look_and_the_page_keeps_its_style() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    let page = (*gui.harness.ctx.style()).clone();
    let options = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("⋯ Options");
    gui.harness.get_all_by(options).next().expect("a report").simulate_click();
    gui.run();
    assert!(shows_menu_panel(&gui), "the menu sits on its own rounded panel");
    let row = bounds(&gui, "Edit analysis…");
    assert!(row.height() >= theme::MENU_ROW - 0.5, "rows are {} points tall", row.height());
    assert_eq!(*gui.harness.ctx.style(), page, "the page keeps its own style");

    let c = chrome(&gui);
    gui.widget("Export report…").hover();
    gui.run();
    assert_eq!(colour_of(&gui, "Export report…"), c.on_accent, "white text on the highlighted row");
    let lit = bounds(&gui, "Export report…");
    assert!(
        painted_rects(&gui).iter().any(|r| r.fill == c.accent && r.rect.contains(lit.center())),
        "the row under the pointer is filled with the accent"
    );
    assert_ne!(colour_of(&gui, "Edit analysis…"), c.on_accent, "other rows keep the text colour");
    gui.shot("menu-look-options");
}

/// Right-click at `at`, then let the UI settle.
fn right_click_at(gui: &mut Gui, at: egui::Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(at));
    gui.harness.step();
    gui.harness.input_mut().events.push(button(true));
    gui.harness.step();
    gui.harness.input_mut().events.push(button(false));
    gui.run();
}

/// On/off options in a right-click menu are switches filling the row; the
/// choices of a submenu are rows that screen readers see as radio buttons,
/// the current one ticked, and picking one works.
#[test]
fn options_are_switches_and_choices_are_ticked_rows() {
    // A column heading's right-click menu, in the data view.
    let mut gui = Gui::with_sample("Longley");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    let name = gui.app().documents[active].table.column(1).expect("a column").name.clone();
    let grid_left = gui.widget("Undo").raw_bounds().expect("a position").x0;
    let heading = gui
        .harness
        .query_all_by_label(&name)
        .filter_map(|n| n.raw_bounds())
        .filter(|b| b.x0 > grid_left)
        .min_by(|a, b| a.y0.total_cmp(&b.y0))
        .expect("the column's heading");
    right_click_at(&mut gui, egui::pos2(((heading.x0 + heading.x1) / 2.0) as f32, ((heading.y0 + heading.y1) / 2.0) as f32));
    assert!(shows_menu_panel(&gui), "a right-click menu is a menu panel");
    assert_eq!(gui.widget("Show on hover in plots").role(), Role::CheckBox, "a switch reads as a checkbox");
    let width = bounds(&gui, "Show on hover in plots").width();
    assert!(width >= 180.0, "the switch's row fills the menu ({width})");
    gui.open_submenu("Data type");
    // The submenu's choices (the menu's Insert column offers types too).
    let choice = |gui: &Gui, label: &str| {
        let is = |n: &Node<'_>| n.role() == Role::RadioButton && n.label().as_deref() == Some(label);
        let mut found = gui.harness.query_all_by(is).map(|n| n.toggled()).collect::<Vec<_>>();
        found.pop().unwrap_or_else(|| panic!("no choice {label}"))
    };
    assert_eq!(choice(&gui, "Numbers"), Some(egui::accesskit::Toggled::True), "the column's type is ticked");
    assert_eq!(choice(&gui, "Text"), Some(egui::accesskit::Toggled::False));
    gui.shot("menu-look-right-click");

    // A report's submenu of choices: picking a row picks that method.
    let mut gui = Gui::with_sample("Silicon resistivity");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Bivariate(app_model::BivariateRequest::new(0, 1)));
    gui.results();
    gui.click("⋯ Options");
    gui.open_submenu("Pairwise comparisons: Tukey–Kramer");
    assert_eq!(gui.widget("Tukey–Kramer").toggled(), Some(egui::accesskit::Toggled::True));
    gui.shot("menu-look-choices");
    gui.click("Games–Howell");
    let saved = gui.app().documents[active].reports[0].saved();
    let app_model::SavedReport::Bivariate { request } = saved else { panic!() };
    assert_eq!(request.pairwise, Some(app_model::ComparisonMethod::GamesHowell), "a ticked row picks");
}

/// The drawn menu bar's items show their shortcut at the right of the row,
/// and its on/off items are ticked rows that flip when picked.
#[test]
fn menu_bar_items_show_shortcuts_at_the_right_and_tick_on_off_items() {
    let mut gui = Gui::with_sample("Longley");
    let file = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("File");
    gui.harness.get_all_by(file).next().expect("a File menu").simulate_click();
    gui.run();
    assert!(shows_menu_panel(&gui));
    let shortcut = gui.harness.ctx.format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::O));
    let (_, at, _) = gui
        .painted_text_rects()
        .into_iter()
        .find(|(t, _, _)| *t == shortcut)
        .unwrap_or_else(|| panic!("{shortcut} is painted"));
    // The menu's Open… (the sidebar has a button of the same name).
    let row = gui
        .harness
        .query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Open…"))
        .filter_map(|n| n.raw_bounds())
        .map(|b| egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
        .find(|r| r.y_range().contains(at.center().y))
        .expect("the shortcut is on the Open… row");
    assert!(row.right() - at.right() < 16.0 && at.left() > row.center().x, "at its right end: {at:?} in {row:?}");

    gui.open_submenu("Export data as");
    let labels = gui.widget("Write value labels");
    assert_eq!(labels.role(), Role::CheckBox);
    let before = labels.toggled();
    gui.click("Write value labels");
    assert_ne!(gui.widget("Write value labels").toggled(), before, "it flips");
    gui.shot("menu-look-menu-bar");
}

/// A drop-down list opens on a menu panel, its entries in menu rows.
#[test]
fn drop_down_lists_have_the_menu_look() {
    let mut gui = Gui::with_sample("Device-A");
    gui.menu(&["Reliability", "Life–stress models…"]);
    let page = (*gui.harness.ctx.style()).clone();
    gui.window("Life–stress models").get_all_by_role(Role::ComboBox).next().expect("a drop-down list").simulate_click();
    gui.run();
    assert!(shows_menu_panel(&gui), "the list is a menu panel");
    let entry = |n: &Node<'_>| n.role() != Role::Label && n.label().as_deref() == Some("Hours") && n.toggled().is_some();
    let b = gui.harness.get_by(entry).raw_bounds().expect("an entry");
    assert!(b.y1 - b.y0 >= f64::from(theme::MENU_ROW) - 0.5, "entries are menu rows");
    assert_eq!(*gui.harness.ctx.style(), page);
    gui.shot("menu-look-drop-down");
}

/// The start page's lists (Sample data, Design an experiment) are menu
/// rows: under the pointer a topic's header row and a sample's row are
/// filled with the accent and their text turns white, so it stays readable
/// (before, a sample's text turned white on the white panel and vanished).
#[test]
fn start_page_lists_keep_hovered_text_readable() {
    let mut gui = Gui::start();
    let c = chrome(&gui);
    let lit_row = |gui: &Gui, label: &str| {
        let row = bounds(gui, label);
        painted_rects(gui).iter().any(|r| r.fill == c.accent && r.rect.contains(row.center()))
    };
    gui.click("Sample data");
    assert!(shows_menu_panel(&gui), "the list sits on the menu panel");
    let topic = app_model::sample::SampleTopic::Graphs;
    let catalog = app_model::sample::catalog();
    let n = catalog.iter().filter(|s| s.topic == topic).count();
    let header = format!("{} ({n})", topic.label());
    gui.widget(&header).hover();
    gui.run();
    assert_eq!(colour_of(&gui, &header), c.on_accent, "the topic's header text is white on the accent");
    assert!(lit_row(&gui, &header), "the topic's header row is filled with the accent");
    gui.click(&header);
    let first = catalog.iter().find(|s| s.topic == topic).expect("a sample in the topic");
    let (dataset, uses) = first.name.split_once(" — ").unwrap_or((first.name, ""));
    let label = if uses.is_empty() { dataset.to_owned() } else { format!("{dataset} — {uses}") };
    gui.widget(&label).hover();
    gui.run();
    assert_eq!(colour_of(&gui, &label), c.on_accent, "the sample's text is white on the accent");
    assert!(lit_row(&gui, &label), "the sample's row is filled with the accent");
    assert_ne!(colour_of(&gui, &header), c.on_accent, "the header is back to the text colour");
    gui.shot("start-page-samples-hover");

    gui.click("Sample data");
    gui.click("Design an experiment");
    gui.widget("Plackett–Burman…").hover();
    gui.run();
    assert_eq!(colour_of(&gui, "Plackett–Burman…"), c.on_accent, "a design's text is white on the accent");
    assert!(lit_row(&gui, "Plackett–Burman…"), "the design's row is filled with the accent");
}

/// The rows of the Design menu filled with the accent in the last frame.
fn lit_rows(gui: &Gui) -> usize {
    let accent = chrome(gui).accent;
    let (first, last) = (bounds(gui, "Factorial"), bounds(gui, "Mixture"));
    let menu = first.union(last);
    painted_rects(gui).iter().filter(|r| r.fill == accent && menu.contains(r.rect.center())).count()
}

/// Moving the pointer from one submenu's row to the next lights only one
/// row in every frame: egui draws the row whose submenu is closing as open
/// and the next row as hovered in the same pass, which is redrawn.
#[test]
fn only_one_menu_row_is_lit_while_the_pointer_moves_between_submenus() {
    let mut gui = Gui::with_sample("Longley");
    let is_design = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("Design");
    gui.harness.get_all_by(is_design).next().expect("the Design menu").simulate_click();
    gui.run();
    let move_to = |gui: &mut Gui, at: egui::Pos2| {
        gui.harness.input_mut().events.push(egui::Event::PointerMoved(at));
        gui.harness.step();
    };

    // Straight down from one submenu's row to the next: the first submenu
    // closes and the next opens in the same pass.
    let optimal = bounds(&gui, "Optimal");
    move_to(&mut gui, optimal.center());
    gui.run();
    assert_eq!(lit_rows(&gui), 1, "the row of the open submenu");
    let filling = bounds(&gui, "Space filling");
    move_to(&mut gui, filling.center());
    assert_eq!(lit_rows(&gui), 1, "one lit row in the frame the submenus change");
    gui.run();
    assert_eq!(lit_rows(&gui), 1);

    gui.shot("menu-one-lit-row");
}

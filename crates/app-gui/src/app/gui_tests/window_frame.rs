//! The main window's title bar and menus: on every system the menus are in
//! a row under the title bar, the analyses gathered under Analyze. The app
//! draws the title bar with the window's title and buttons on Windows; on
//! macOS a transparent title bar holds the title beside the window buttons,
//! or (with the menus in the system menu bar) the window's content runs up
//! under it.

use super::*;
use crate::app::window_frame as frame;

/// The app with sample `name` open and its window framed as `frame`.
fn framed(frame: WindowFrame, name: &str) -> Gui {
    let mut gui = Gui::with_sample(name);
    gui.app_mut().window_frame = frame;
    // A Mac has a system menu bar.
    gui.app_mut().menu.native_in_test = frame == WindowFrame::Unified;
    gui.run();
    gui
}

/// A Mac window with the menus in the system menu bar (the setting).
fn menus_in_system_bar(gui: &mut Gui) {
    gui.app_mut().settings.system_menu_bar = true;
    gui.run();
}

/// Run one frame with `events`, returning the window commands it gave.
fn step(gui: &mut Gui, events: Vec<egui::Event>) -> Vec<egui::ViewportCommand> {
    gui.harness.input_mut().events.extend(events);
    gui.harness.step();
    let output = gui.harness.output();
    output.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.commands.clone()).unwrap_or_default()
}

fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE }
}

/// Drag from `from` to `to`, returning every window command given.
fn drag(gui: &mut Gui, from: egui::Pos2, to: egui::Pos2) -> Vec<egui::ViewportCommand> {
    let mut commands = step(gui, vec![egui::Event::PointerMoved(from)]);
    commands.extend(step(gui, vec![button(from, true)]));
    for i in 1..=6 {
        commands.extend(step(gui, vec![egui::Event::PointerMoved(from.lerp(to, i as f32 / 6.0))]));
    }
    commands.extend(step(gui, vec![button(to, false)]));
    gui.run();
    commands
}

/// Double-click at `at`, returning every window command given.
fn double_click(gui: &mut Gui, at: egui::Pos2) -> Vec<egui::ViewportCommand> {
    let mut commands = step(gui, vec![egui::Event::PointerMoved(at)]);
    // Each step advances the clock a quarter second: one click per step
    // keeps the two within the double-click delay.
    for _ in 0..2 {
        commands.extend(step(gui, vec![button(at, true), button(at, false)]));
    }
    gui.run();
    commands
}

/// Click the control labelled `label`, returning the window commands given.
fn click(gui: &mut Gui, label: &str) -> Vec<egui::ViewportCommand> {
    gui.widget(label).hover();
    gui.harness.step();
    gui.widget(label).simulate_click();
    let commands = step(gui, Vec::new());
    gui.run();
    commands
}

/// The middle of the control labelled `label`.
fn center(gui: &Gui, label: &str) -> egui::Pos2 {
    let b = gui.widget(label).raw_bounds().expect("the control has a position");
    egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
}

fn starts_drag(commands: &[egui::ViewportCommand]) -> bool {
    commands.iter().any(|c| matches!(c, egui::ViewportCommand::StartDrag))
}

fn maximizes(commands: &[egui::ViewportCommand], on: bool) -> bool {
    commands.iter().any(|c| matches!(c, egui::ViewportCommand::Maximized(v) if *v == on))
}

fn set_maximized(gui: &mut Gui, on: bool) {
    let input = gui.harness.input_mut();
    input.viewports.entry(egui::ViewportId::ROOT).or_default().maximized = Some(on);
    gui.run();
}

/// The top of the File menu's button, and that of the window's title.
fn menu_and_title_tops(gui: &Gui) -> (f64, f64) {
    let file = gui.harness.get_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("File")).next();
    let file = file.and_then(|n| n.raw_bounds()).expect("a File menu").y0;
    let title = gui.harness.get_all_by(|n| n.value().as_deref() == Some("Longley (1947–1962) — AnovaCraft")).next();
    let title = title.and_then(|n| n.raw_bounds()).expect("the window's title").y0;
    (file, title)
}

#[test]
fn the_drawn_title_bar_holds_the_title_and_the_window_buttons_above_the_menus() {
    let mut gui = framed(WindowFrame::Drawn, "Longley");
    // The title in the title bar; the menus in a row under it, the
    // analyses under Analyze.
    let (file, title) = menu_and_title_tops(&gui);
    assert!(title < f64::from(frame::TITLE_BAR_HEIGHT), "title at {title}");
    assert!(file >= f64::from(frame::TITLE_BAR_HEIGHT), "File menu at {file}, under the title bar");
    assert!(gui.shows_menu("Analyze") && !gui.shows_menu("Model"), "the analyses are under Analyze");
    let rows = gui.app().documents[0].table.n_rows();
    gui.menu(&["Edit", "Add rows", "Add row at the end"]);
    assert_eq!(gui.app().documents[0].table.n_rows(), rows + 1, "its menus work");

    // The window buttons, at the top right.
    let close = center(&gui, "Close");
    assert!(close.x > 1300.0 && close.y < frame::TITLE_BAR_HEIGHT);
    assert!(click(&mut gui, "Minimize").iter().any(|c| matches!(c, egui::ViewportCommand::Minimized(true))));
    assert!(maximizes(&click(&mut gui, "Maximize"), true));
    // Maximized, the middle button puts the window back.
    set_maximized(&mut gui, true);
    assert!(!gui.shows("Maximize"));
    assert!(maximizes(&click(&mut gui, "Restore"), false));
    // Close asks the app to close, as the system's button would (unsaved
    // work is asked about first).
    assert!(click(&mut gui, "Close").iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
    gui.shot("windows-title-bar");
}

#[test]
fn the_drawn_title_bar_moves_and_zooms_the_window_from_its_empty_part() {
    let mut gui = framed(WindowFrame::Drawn, "Longley");
    let help = center(&gui, "Help");
    let minimize = center(&gui, "Minimize");
    let empty = egui::pos2((help.x + minimize.x) / 2.0, minimize.y);
    assert!(starts_drag(&drag(&mut gui, empty, empty + egui::vec2(60.0, 30.0))), "its empty part moves the window");
    // So does a drag on the title, which takes no clicks.
    let title = egui::pos2(80.0, minimize.y);
    assert!(starts_drag(&drag(&mut gui, title, title + egui::vec2(60.0, 30.0))), "the title moves the window");
    // A drag that starts on a menu or a window button does not.
    assert!(!starts_drag(&drag(&mut gui, help, help + egui::vec2(60.0, 30.0))));
    assert!(!starts_drag(&drag(&mut gui, minimize, minimize + egui::vec2(-60.0, 30.0))));
    assert!(maximizes(&double_click(&mut gui, empty), true), "a double click maximizes");
    set_maximized(&mut gui, true);
    assert!(maximizes(&double_click(&mut gui, empty), false), "and puts it back");
}

#[test]
fn the_window_edges_resize_a_window_without_a_system_frame() {
    let mut gui = framed(WindowFrame::Drawn, "Longley");
    let window = gui.harness.ctx.screen_rect();
    let resizes = |commands: &[egui::ViewportCommand], direction| {
        commands.iter().any(|c| matches!(c, egui::ViewportCommand::BeginResize(d) if *d == direction))
    };
    for (at, direction) in [
        (egui::pos2(window.left() + 1.0, window.center().y), egui::ResizeDirection::West),
        (egui::pos2(window.right() - 1.0, window.center().y), egui::ResizeDirection::East),
        (egui::pos2(window.center().x, window.bottom() - 1.0), egui::ResizeDirection::South),
        (egui::pos2(window.center().x, window.top() + 1.0), egui::ResizeDirection::North),
        (egui::pos2(window.right() - 1.0, window.bottom() - 1.0), egui::ResizeDirection::SouthEast),
    ] {
        step(&mut gui, vec![egui::Event::PointerMoved(at)]);
        let commands = step(&mut gui, vec![button(at, true)]);
        step(&mut gui, vec![button(at, false)]);
        assert!(resizes(&commands, direction), "{direction:?} at {at:?}: {commands:?}");
    }
    // A maximized window has no edges to drag.
    set_maximized(&mut gui, true);
    let at = egui::pos2(window.left() + 1.0, window.center().y);
    step(&mut gui, vec![egui::Event::PointerMoved(at)]);
    let commands = step(&mut gui, vec![button(at, true)]);
    step(&mut gui, vec![button(at, false)]);
    assert!(!commands.iter().any(|c| matches!(c, egui::ViewportCommand::BeginResize(_))));
}

#[test]
fn under_the_mac_title_bar_the_sidebar_leaves_room_and_the_toolbar_moves_the_window() {
    let mut gui = framed(WindowFrame::Unified, "Longley");
    menus_in_system_bar(&mut gui);
    // No menu row: the menus are in the system menu bar.
    let menu_row = gui.harness.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Analyze"));
    assert_eq!(menu_row.count(), 0, "no drawn menus");
    // The sidebar's first row sits below the window buttons.
    let open = gui.widget("Open…").raw_bounds().expect("the sidebar's Open button");
    assert!(open.y0 >= f64::from(frame::MAC_TITLE_BAR), "Open… at {}", open.y0);
    // The toolbar's empty part, and the top of the sidebar, move the window.
    let switcher = center(&gui, "Data");
    assert!(starts_drag(&drag(&mut gui, egui::pos2(switcher.x + 200.0, 4.0), egui::pos2(switcher.x + 260.0, 40.0))));
    assert!(starts_drag(&drag(&mut gui, egui::pos2(120.0, 10.0), egui::pos2(180.0, 50.0))), "from the sidebar's top");
    assert!(maximizes(&double_click(&mut gui, egui::pos2(switcher.x + 200.0, 4.0)), true), "a double click zooms");
    // The switcher keeps its clicks and does not move the window.
    assert!(!starts_drag(&drag(&mut gui, switcher, switcher + egui::vec2(40.0, 30.0))));
    gui.click("Data");
    assert_eq!(gui.app().documents[0].workspace, Workspace::Data);
    gui.shot("mac-title-bar");
}

#[test]
fn under_the_mac_title_bar_the_start_page_keeps_a_strip_that_moves_the_window() {
    let mut gui = Gui::start();
    gui.app_mut().window_frame = WindowFrame::Unified;
    gui.app_mut().menu.native_in_test = true;
    menus_in_system_bar(&mut gui);
    let window = gui.harness.ctx.screen_rect();
    let at = egui::pos2(window.center().x, 10.0);
    assert!(starts_drag(&drag(&mut gui, at, at + egui::vec2(50.0, 40.0))));
    // Not in full screen, where the title bar slides away.
    gui.harness.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().fullscreen = Some(true);
    gui.run();
    assert!(!starts_drag(&drag(&mut gui, at, at + egui::vec2(50.0, 40.0))));
}

#[test]
fn the_mac_title_bar_holds_the_title_beside_the_window_buttons_above_the_menus() {
    let mut gui = framed(WindowFrame::Unified, "Longley");
    // The title sits in the title bar, right of the close, minimise and
    // zoom buttons; the menus are in a row under it, the analyses under
    // Analyze, starting at the window's left edge.
    let (file, title) = menu_and_title_tops(&gui);
    assert!(title < f64::from(frame::MAC_TITLE_BAR), "title at {title}");
    assert!(file >= f64::from(frame::MAC_TITLE_BAR), "File menu at {file}, under the title bar");
    let title_left = gui.harness.get_by_value("Longley (1947–1962) — AnovaCraft").raw_bounds().expect("a title").x0;
    assert!(title_left >= f64::from(frame::MAC_WINDOW_BUTTONS), "clear of the window buttons: {title_left}");
    let left = gui.widget("File").raw_bounds().expect("a File menu").x0;
    assert!(left < f64::from(frame::MAC_WINDOW_BUTTONS), "File menu at {left}, at the left edge");
    assert!(gui.shows_menu("Analyze") && !gui.shows_menu("Model"), "the analyses are under Analyze");
    let rows = gui.app().documents[0].table.n_rows();
    gui.menu(&["Edit", "Add rows", "Add row at the end"]);
    assert_eq!(gui.app().documents[0].table.n_rows(), rows + 1, "its menus work");

    // The title bar moves the window and a double click zooms it; the
    // menu row does not move it.
    let bar = egui::pos2(700.0, 0.5 * frame::MAC_TITLE_BAR);
    assert!(starts_drag(&drag(&mut gui, bar, bar + egui::vec2(60.0, 30.0))));
    assert!(maximizes(&double_click(&mut gui, bar), true));
    let help = center(&gui, "Help");
    assert!(!starts_drag(&drag(&mut gui, help, help + egui::vec2(60.0, 30.0))));
    gui.shot("mac-title-bar-menus");

    // In full screen the title bar slides away with the window buttons:
    // the menus move to the top.
    gui.harness.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().fullscreen = Some(true);
    gui.run();
    let file = gui.widget("File").raw_bounds().expect("a File menu").y0;
    assert!(file < f64::from(frame::MAC_TITLE_BAR), "File menu at {file} in full screen");
}

#[test]
fn the_settings_switch_moves_the_menus_between_the_window_and_the_mac_menu_bar() {
    let mut gui = framed(WindowFrame::Unified, "Longley");
    let drawn = |gui: &Gui| gui.harness.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Analyze")).count();
    assert_eq!(drawn(&gui), 1, "drawn in the window by default");
    gui.app_mut().settings_open = true;
    gui.run();
    gui.click("Show the menus in the Mac menu bar");
    gui.app_mut().settings_open = false;
    gui.run();
    assert!(gui.app().settings.system_menu_bar);
    assert_eq!(drawn(&gui), 0, "in the system menu bar");
    gui.app_mut().settings.system_menu_bar = false;
    gui.run();
    assert_eq!(drawn(&gui), 1, "back in the window");
}

#[test]
fn with_the_menus_in_the_window_the_mac_application_menu_still_works() {
    let mut gui = framed(WindowFrame::Unified, "Longley");
    // About, clicked in the application menu, opens its window.
    gui.app_mut().menu.pick("about", false);
    gui.run();
    assert!(matches!(gui.app().help_window, Some(HelpWindow::About)));
    // ⌘, picked there by its key reaches the window as the key: Settings opens.
    gui.app_mut().menu.pick("settings", true);
    gui.run();
    assert!(gui.app().settings_open);
}

/// Settings shows the options only: not the folder its file is kept in,
/// which people have no use for.
#[test]
fn settings_do_not_show_where_they_are_saved() {
    let mut gui = Gui::with_sample("Longley");
    gui.app_mut().settings_open = true;
    gui.run();
    assert!(gui.shows("Show frame time"), "the Settings window is open");
    assert!(
        !gui.painted_text().iter().any(|t| t.starts_with("Saved in") || t.contains("settings.json")),
        "no settings path in the window"
    );
}

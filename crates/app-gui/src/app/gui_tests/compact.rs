//! The compact layout of a narrow window (an iPad app beside another): the
//! sidebar hides until the menu bar's Sidebar button shows it over the
//! workspace, and a pick in it hides it again; a wide window keeps the
//! sidebar as a panel with no such button. Also the safe-area margins the
//! iPad version keeps clear, and the touch layout's fitting to the iPad:
//! report commands above the title, Results rather than
//! Side by side in a narrow window, the grid toolbar's extras under "⋯ More",
//! a wider sidebar, larger small print, and the analysis menus folded under
//! Analyze on the menu bar.

use super::*;

/// Whether the sidebar's contents are on screen.
fn sidebar_showing(gui: &Gui) -> bool {
    gui.painted_text().iter().any(|t| t == "Open projects")
}

fn has_sidebar_button(gui: &Gui) -> bool {
    gui.harness.query_by_label("Sidebar").is_some()
}

#[test]
fn a_narrow_window_shows_the_sidebar_on_request() {
    let mut gui = Gui::with_sample("Device-A");
    assert!(sidebar_showing(&gui) && !has_sidebar_button(&gui), "a wide window has the sidebar panel");

    gui.harness.set_size(egui::vec2(600.0, 800.0));
    gui.run();
    assert!(!sidebar_showing(&gui), "the sidebar hides in a narrow window");

    gui.harness.get_by_label("Sidebar").simulate_click();
    gui.run();
    assert!(sidebar_showing(&gui), "the Sidebar button shows it");
    assert!(gui.app().sidebar_shown);

    gui.harness.get_by_label("Sidebar").simulate_click();
    gui.run();
    assert!(!sidebar_showing(&gui), "pressed again, it hides");

    gui.harness.set_size(egui::vec2(1360.0, 860.0));
    gui.run();
    assert!(sidebar_showing(&gui) && !has_sidebar_button(&gui), "widened again, the panel is back");
}

#[test]
fn a_pick_in_the_shown_sidebar_hides_it() {
    let mut gui = Gui::with_sample("Device-A");
    gui.perform(Action::NewTable);
    gui.harness.set_size(egui::vec2(600.0, 800.0));
    gui.run();
    gui.harness.get_by_label("Sidebar").simulate_click();
    gui.run();
    let active = gui.app().active;
    // The other table in the open projects' list.
    let name = gui.app().documents[1 - active].name().to_owned();
    // Its row in the sidebar (not its tab along the bottom, which is lower).
    let row = gui
        .harness
        .get_all_by(|n| n.role() != Role::Label && n.label().is_some_and(|l| l.trim_start_matches(['▶', ' ']) == name))
        .min_by(|a, b| {
            let top = |n: &Node<'_>| n.raw_bounds().map_or(f64::MAX, |b| b.y0);
            top(a).total_cmp(&top(b))
        })
        .expect("the table is listed");
    row.simulate_click();
    gui.run();
    assert_ne!(gui.app().active, active, "the pick took effect");
    assert!(!gui.app().sidebar_shown, "and the sidebar hid");
}

#[test]
fn panels_stay_inside_the_safe_area() {
    let inner = std::rc::Rc::new(std::cell::Cell::new(egui::Rect::NOTHING));
    let seen = inner.clone();
    let mut harness = egui_kittest::Harness::builder().with_size([800.0, 600.0]).build(move |ctx| {
        safe_area_margins(ctx, [24.0, 10.0, 20.0, 6.0]);
        egui::CentralPanel::default().frame(egui::Frame::default()).show(ctx, |ui| seen.set(ui.max_rect()));
    });
    harness.run();
    let r = inner.get();
    assert_eq!((r.top(), r.left()), (24.0, 10.0));
    assert_eq!((r.bottom(), r.right()), (580.0, 794.0));
}

/// A harness drawing `contents` in the touch layout.
fn touch_harness(contents: impl FnMut(&egui::Context) + 'static) -> egui_kittest::Harness<'static> {
    let mut contents = contents;
    let mut frame = 0;
    egui_kittest::Harness::builder().with_size([1180.0, 820.0]).build(move |ctx| {
        // The fonts arrive for the frame after the one that installs them.
        frame += 1;
        if frame == 1 {
            theme::install_fonts(ctx);
            theme::apply_window_style(ctx);
            theme::apply_touch_style(ctx);
            theme::apply_text_scale(ctx, 1.0);
            return;
        }
        contents(ctx);
    })
}

#[test]
fn the_touch_layout_has_finger_sized_controls_and_larger_text() {
    let seen = std::rc::Rc::new(std::cell::Cell::new((egui::Rect::NOTHING, 0.0_f32)));
    let out = seen.clone();
    let mut harness = touch_harness(move |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let button = ui.button("Run").rect;
            let body = ui.style().text_styles[&egui::TextStyle::Body].size;
            out.set((button, body));
        });
    });
    harness.run();
    harness.run();
    let (button, body) = seen.get();
    assert!(button.height() >= theme::TOUCH_CONTROL_HEIGHT - 0.5, "buttons are {} points tall", button.height());
    assert!((body - theme::BODY_SIZE * theme::TOUCH_TEXT_SCALE).abs() < 1e-3, "body text is {body} points");
    // The desktop keeps its sizes.
    let ctx = egui::Context::default();
    theme::apply_window_style(&ctx);
    theme::apply_text_scale(&ctx, 1.0);
    assert!(!theme::is_touch(&ctx));
    assert_eq!(ctx.style().text_styles[&egui::TextStyle::Body].size, theme::BODY_SIZE);
}

#[test]
fn the_touch_layout_opens_dialogs_in_the_middle() {
    let rect = std::rc::Rc::new(std::cell::Cell::new(egui::Rect::NOTHING));
    let out = rect.clone();
    let mut harness = touch_harness(move |ctx| {
        egui::CentralPanel::default().show(ctx, |_| {});
        let mut open = true;
        let shown = crate::dialog_window::DialogWindow::new("Sheet test")
            .open(&mut open)
            .show(ctx, |ui| ui.label("Options"));
        if let Some(shown) = shown {
            out.set(shown.rect);
        }
    });
    for _ in 0..5 {
        harness.run();
    }
    let r = rect.get();
    let centre = egui::pos2(590.0, 410.0);
    assert!((r.center() - centre).length() < 2.0, "the dialog sits at {:?}", r.center());
}

/// The iPad as it opens sample `name` in a window of `size` points (the
/// touch layout from the first frame).
fn touch_with_sample(size: [f32; 2], name: &str) -> Gui {
    let mut gui = Gui::touch(size);
    let n = app_model::sample::catalog().iter().position(|s| s.name.starts_with(name)).expect("sample");
    gui.perform(Action::OpenSample(n));
    gui
}

/// Where the control labelled `label` is.
fn widget_rect(gui: &Gui, label: &str) -> egui::Rect {
    let b = gui.widget(label).raw_bounds().expect("the control has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

#[test]
fn a_report_heading_puts_its_commands_above_the_title() {
    // An iPad in portrait: Side by side leaves the report pane narrow.
    let mut gui = touch_with_sample([1032.0, 1376.0], "Device-A");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::SideBySide;
    gui.run();
    let title = widget_rect(&gui, &report_title(&gui));
    let options = widget_rect(&gui, "⋯ Options");
    assert!(options.bottom() <= title.top() + 1.0, "the commands sit above the title ({options:?} vs {title:?})");
    // Shown on Results the pane is wide, and they still sit above it, the
    // title having the whole width.
    gui.app_mut().documents[active].workspace = Workspace::Results;
    gui.run();
    let title = widget_rect(&gui, &report_title(&gui));
    let options = widget_rect(&gui, "⋯ Options");
    assert!(options.bottom() <= title.top() + 1.0, "the commands sit above the title ({options:?} vs {title:?})");
    // Folded, a report is one line with its commands at the right.
    gui.click(&report_title(&gui));
    let line = widget_rect(&gui, &report_title(&gui));
    let options = widget_rect(&gui, "⋯ Options");
    assert!(options.top() < line.bottom() && options.bottom() > line.top(), "beside the folded line");
}

/// The title of the active table's first report.
fn report_title(gui: &Gui) -> String {
    let doc = &gui.app().documents[gui.app().active];
    doc.reports.first().expect("a report").title()
}

#[test]
fn a_narrow_touch_window_opens_reports_on_results() {
    let gui = touch_with_sample([1032.0, 1376.0], "Device-A");
    assert_eq!(gui.app().documents[gui.app().active].workspace, Workspace::Results);
    let gui = touch_with_sample([1376.0, 1032.0], "Device-A");
    assert_eq!(gui.app().documents[gui.app().active].workspace, Workspace::SideBySide);
    // The desktop keeps Side by side at any width.
    let mut gui = Gui::with_sample("Device-A");
    gui.harness.set_size(egui::vec2(1000.0, 800.0));
    gui.run();
    assert_eq!(gui.app().documents[gui.app().active].workspace, Workspace::SideBySide);
}

#[test]
fn the_grid_toolbar_keeps_its_extras_under_more_in_the_touch_layout_only() {
    let mut gui = touch_with_sample([1376.0, 1032.0], "Device-A");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    assert!(gui.shows("⋯ More") && !gui.shows("Delete selected rows"), "touch: the extras are under More");
    gui.click("⋯ More");
    assert!(gui.shows("Delete selected rows") && gui.shows("Column charts"), "More lists them");

    let mut gui = Gui::with_sample("Device-A");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    assert!(!gui.shows("⋯ More") && gui.shows("Delete selected rows"), "desktop: on the bar itself");
}

#[test]
fn the_touch_sidebar_starts_wider() {
    let width = |gui: &Gui| {
        egui::containers::panel::PanelState::load(&gui.harness.ctx, egui::Id::new("variables"))
            .expect("the sidebar is drawn")
            .rect
            .width()
    };
    let gui = touch_with_sample([1376.0, 1032.0], "Device-A");
    assert!((width(&gui) - TOUCH_SIDEBAR_WIDTH).abs() < 1.0, "touch sidebar is {} wide", width(&gui));
    let gui = Gui::with_sample("Device-A");
    assert!(width(&gui) < TOUCH_SIDEBAR_WIDTH - 20.0, "desktop sidebar is {} wide", width(&gui));
}

#[test]
fn touch_small_print_is_larger() {
    let gui = Gui::touch([1376.0, 1032.0]);
    let small = gui.harness.ctx.style().text_styles[&egui::TextStyle::Small].size;
    assert_eq!(small, theme::TOUCH_SMALL_SIZE);
    let gui = Gui::start();
    assert!(gui.harness.ctx.style().text_styles[&egui::TextStyle::Small].size < theme::TOUCH_SMALL_SIZE - 1.0);
}

#[test]
fn the_menu_bar_folds_the_analysis_menus_under_analyze() {
    let top_menus = |gui: &Gui| -> Vec<String> {
        let bar = gui.harness.ctx.style().spacing.interact_size.y + 8.0;
        gui.harness
            .get_all_by(|n| n.role() == Role::Button)
            .filter(|n| n.raw_bounds().is_some_and(|b| (b.y1 as f32) <= bar))
            .filter_map(|n| n.label())
            .collect()
    };
    let mut gui = touch_with_sample([1032.0, 1376.0], "Sleep drug");
    let bar = top_menus(&gui);
    for menu in ["File", "Edit", "Data", "Analyze", "Design", "Visualize", "Scripts", "Help"] {
        assert!(bar.iter().any(|m| m == menu), "{menu} is on the touch bar {bar:?}");
    }
    for menu in ["Describe", "Compare", "Model", "Multivariate", "Quality", "Reliability", "Series and Signals"] {
        assert!(!bar.iter().any(|m| m == menu), "{menu} is under Analyze, not on the bar {bar:?}");
    }
    let order: Vec<&String> =
        bar.iter().filter(|m| ["Analyze", "Design", "Visualize"].contains(&m.as_str())).collect();
    assert_eq!(order, ["Analyze", "Design", "Visualize"]);
    // Analyze ▸ Compare ▸ an item opens its dialog, as Compare ▸ it does on the desktop.
    gui.menu(&["Analyze", "Compare", "Two or more groups…"]);
    assert!(gui.app().compare_dialog.is_some(), "the Compare groups dialog opened");

    // So does the desktop's menu row.
    let gui = Gui::with_sample("Sleep drug");
    let bar = top_menus(&gui);
    assert!(!bar.iter().any(|m| m == "Compare") && bar.iter().any(|m| m == "Analyze"), "{bar:?}");
}

#[test]
fn touch_sheets_stay_on_a_narrow_screen() {
    // A third of an iPad Pro 13" in landscape, beside another app.
    let mut gui = touch_with_sample([440.0, 1032.0], "Device-A");
    gui.perform(Action::StartTask(crate::app::welcome::Task::CompareGroups));
    let b = gui.window("Compare groups").raw_bounds().expect("the sheet has a position");
    assert!(b.x0 >= 0.0 && b.x1 <= 440.0, "the sheet fits across the window: {b:?}");
    assert!(gui.shows("Open in window"), "the Open in window button keeps its name as a glyph");
}

#[test]
fn touch_sheets_have_a_finger_sized_close_button() {
    let mut gui = touch_with_sample([1032.0, 1376.0], "Device-A");
    gui.perform(Action::StartTask(crate::app::welcome::Task::CompareGroups));
    let close = widget_rect(&gui, "Close window");
    assert!(close.height() >= theme::TOUCH_CONTROL_HEIGHT - 0.5, "the sheet's close is {close:?}");
    assert!(close.width() >= theme::TOUCH_CONTROL_HEIGHT - 0.5, "the sheet's close is {close:?}");
    gui.click("Close window");
    assert!(gui.app().compare_dialog.is_none(), "close closes the sheet");
}

/// Document `active`'s id and its first report's.
fn doc_and_report(gui: &Gui) -> (u64, u64) {
    let d = &gui.app().documents[gui.app().active];
    (d.id, d.reports[0].id())
}

#[test]
fn a_view_in_a_window_of_its_own_fills_the_workspace_in_the_touch_layout() {
    let mut gui = touch_with_sample([1376.0, 1032.0], "Device-A");
    let workspace = gui.app().workspace_rect.expect("the workspace was laid out");
    let (doc, report) = doc_and_report(&gui);
    gui.perform(Action::PopOut { doc, view: View::Report(report) });
    assert!(gui.harness.query_by(|n| n.role() == Role::Window).is_none(), "no floating window");
    let back = widget_rect(&gui, "‹ Back");
    assert!((back.left() - workspace.left()).abs() < 24.0 && (back.top() - workspace.top()).abs() < 24.0, "{back:?}");
    // The short title on Back's line (the sidebar lists the report too).
    let in_header = |gui: &Gui| {
        gui.painted_text_rects().into_iter().any(|(t, r, _)| {
            t == "Life–Stress Model: Hours by Temperature (°C)" && r.left() > back.right() && r.center().y < back.bottom()
        })
    };
    assert!(in_header(&gui), "the short title follows Back");
    assert!(sidebar_showing(&gui), "the sidebar stays");
    // A second view covers the first; Back uncovers it, then the workspace.
    gui.perform(Action::PopOut { doc, view: View::Data });
    assert!(gui.shows("‹ Back") && gui.painted_text().iter().any(|t| t.ends_with("· Data")), "the data grid is shown");
    gui.click("‹ Back");
    assert!(in_header(&gui), "the report again");
    gui.click("‹ Back");
    assert!(gui.app().windows.is_empty() && !gui.shows("‹ Back"), "back to the workspace");
}

#[test]
fn the_desktop_keeps_floating_windows() {
    let mut gui = Gui::with_sample("Device-A");
    let (doc, report) = doc_and_report(&gui);
    gui.perform(Action::PopOut { doc, view: View::Report(report) });
    assert!(!gui.shows("‹ Back"), "no full view on the desktop");
    assert!(gui.shows("Back to main window"), "the window's own bar");
}

#[test]
fn a_narrow_sheet_keeps_its_buttons_in_view() {
    // A third of an iPad Pro 13" in landscape.
    let mut gui = touch_with_sample([440.0, 1032.0], "Device-A");
    gui.perform(Action::StartTask(crate::app::welcome::Task::CompareGroups));
    let sheet = gui.window("Compare groups").raw_bounds().expect("the sheet has a position");
    for button in ["Run", "Cancel", "Reset"] {
        let b = widget_rect(&gui, button);
        assert!(
            b.left() >= sheet.x0 as f32 && b.right() <= sheet.x1 as f32 && b.bottom() <= sheet.y1 as f32,
            "{button} is in view in the sheet: {b:?} in {sheet:?}"
        );
    }
}

/// On the iPad, Settings explains the AI features (Shortcuts and Siri, and
/// where assistants connect) instead of offering the desktop's server.
#[test]
fn ipad_settings_explain_ai_and_shortcuts() {
    // Tall enough for the whole sheet (shorter windows scroll it).
    let mut gui = Gui::touch([1376.0, 1600.0]);
    gui.app_mut().settings_open = true;
    gui.run();
    assert!(gui.shows("AI and Shortcuts"));
    assert!(!gui.shows("AI agents…"), "no server on the iPad");
    gui.click("How to use AI with AnovaCraft…");
    assert!(gui.app().ai_help_open);
    assert!(gui.painted_text().iter().any(|t| t.contains("Check Process Stability")), "lists the actions");
    gui.click("Close");
    assert!(!gui.app().ai_help_open);
}


/// In landscape on a small iPad the Settings sheet is taller than the
/// window: its rows scroll, so the title and close button stay on screen.
#[test]
fn settings_fit_a_short_ipad_window() {
    let mut gui = Gui::touch([1180.0, 640.0]);
    gui.app_mut().settings_open = true;
    gui.run();
    let texts = gui.painted_text_rects();
    let (_, title, _) = texts.iter().find(|(t, _, _)| t == "Settings").expect("the sheet's title is drawn");
    assert!(title.top() >= 0.0 && title.bottom() <= 640.0, "the title is on screen: {title:?}");
}

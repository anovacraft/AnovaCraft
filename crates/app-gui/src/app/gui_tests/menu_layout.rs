//! The analysis menus' grouping: menus with sections (Model, Multivariate,
//! Design, Quality, Reliability, Series and Signals) show each section as a
//! submenu, with a section of a single item kept in the menu itself; menus
//! taller than the window scroll inside it; and the cross-listed items
//! (Describe ▸ Summarize by group…, Visualize ▸ Scatterplot matrix…, Edit ▸
//! Add column ▸ Random values…) open the same dialogs as their home menus.

use super::*;
use crate::menu_ui::{MenuEntry, MenuNode};

/// The menus as read for the system menu bar.
fn read_tree(gui: &mut Gui) -> Vec<MenuNode> {
    let ctx = gui.harness.ctx.clone();
    gui.app_mut().read_menus(&ctx, None, &mut Vec::new()).0
}

/// Check that menu `name` holds, in order, `sections` as submenus (each with
/// its first and last items) and then the single items `loose`.
fn check_sections(tree: &[MenuNode], name: &str, sections: &[(&str, &str, &str)], loose: &[&str]) {
    let menu = tree.iter().find(|n| n.text == name).unwrap_or_else(|| panic!("no {name} menu"));
    let entries: Vec<&MenuNode> = menu.children().iter().filter(|n| n.entry != MenuEntry::Separator).collect();
    for (i, (section, first, last)) in sections.iter().enumerate() {
        let node = entries.get(i).unwrap_or_else(|| panic!("{name}: no entry {i}"));
        assert_eq!(node.text, *section, "{name}: entry {i}");
        let items = node.children();
        assert!(matches!(node.entry, MenuEntry::Submenu(_)), "{name} ▸ {section} is not a submenu");
        assert_eq!(items.first().map(|n| n.text.as_str()), Some(*first), "{name} ▸ {section} starts wrongly");
        assert_eq!(items.last().map(|n| n.text.as_str()), Some(*last), "{name} ▸ {section} ends wrongly");
    }
    for (j, item) in loose.iter().enumerate() {
        let node = entries.get(sections.len() + j).unwrap_or_else(|| panic!("{name}: no item {item}"));
        assert_eq!(node.text, *item, "{name}: item after the submenus");
        assert!(matches!(node.entry, MenuEntry::Item { .. }), "{name} ▸ {item} is not an item");
    }
    // Section headings are gone (the submenus name them).
    assert!(
        name == "Design" || !entries.iter().any(|n| n.entry == MenuEntry::Heading),
        "{name} still has a section heading"
    );
}

#[test]
fn sectioned_menus_show_each_section_as_a_submenu() {
    let mut gui = Gui::with_sample("Device-A");
    let tree = read_tree(&mut gui);
    check_sections(
        &tree,
        "Model",
        &[
            ("Linear models", "Linear model…", "Robust regression…"),
            ("Generalized, nonlinear and mixed", "Generalized linear model…", "Treatment effects (observational data)…"),
            ("Method comparison and stability", "Method comparison…", "Shelf life…"),
            ("Predictive models", "Penalized regression (lasso, ridge)…", "Discriminant analysis…"),
            ("Compare and optimize", "Compare models…", "Several responses (desirability, simulation)…"),
        ],
        &[],
    );
    check_sections(
        &tree,
        "Multivariate",
        &[
            ("Relationships", "Correlations…", "Item analysis…"),
            ("Reduce dimensions", "Principal components…", "Principal coordinates…"),
            ("Clusters", "Clustering…", "Latent class analysis…"),
            ("Groups", "Multivariate analysis of variance…", "Discriminant analysis…"),
            ("Text", "Text exploration…", "Sentiment scores…"),
        ],
        &["Functional data…"],
    );
    check_sections(
        &tree,
        "Design",
        &[
            ("Factorial", "Full factorial (2 levels)…", "Full factorial (mixed levels)…"),
            ("Screening", "Plackett–Burman…", "Screening with categorical factors…"),
            ("Response surface", "Central composite…", "Box–Behnken…"),
            ("Optimal", "D-optimal (coordinate exchange)…", "Split-plot (hard-to-change factors)…"),
            ("Space filling", "Latin hypercube (maximin)…", "Uniform (centered L2 discrepancy)…"),
            ("Mixture", "Simplex lattice…", "Extreme vertices…"),
        ],
        &["Robust design (orthogonal arrays)…", "Gauge study worksheet…"],
    );
    check_sections(
        &tree,
        "Quality",
        &[
            ("Control charts", "Control chart…", "Monitoring alert and action limits…"),
            ("Process capability", "Process capability…", "Attribute capability…"),
            ("Measurement systems", "Gauge R&R…", "Attribute gauge bias and repeatability…"),
            ("Problem-solving tools", "Analysis of means…", "Multi-vari chart…"),
        ],
        &["Acceptance sampling plan…"],
    );
    check_sections(
        &tree,
        "Reliability",
        &[
            ("Life data", "Survival curves…", "Competing risks…"),
            ("Life data with predictors", "Proportional hazards…", "Degradation…"),
            ("Field and repair data", "Warranty returns…", "Reliability growth…"),
        ],
        &["Test plans…"],
    );
    check_sections(
        &tree,
        "Series and Signals",
        &[
            ("Explore", "Series description…", "Cross-correlation…"),
            ("Forecasting models", "Exponential smoothing…", "ARIMA…"),
            ("Signals and spectra", "Smoothing…", "Wavelets…"),
            ("Images", "Image spectrum…", "Image registration and deblurring…"),
        ],
        &[],
    );
}

#[test]
fn a_section_submenu_opens_on_hover_and_its_items_work() {
    let mut gui = Gui::with_sample("Device-A");
    gui.open_menu("Quality");
    let painted = gui.painted_text();
    assert!(painted.iter().any(|t| t == "Control charts"), "the section's submenu is listed: {painted:?}");
    assert!(!painted.iter().any(|t| t == "EWMA chart…"), "a section's items wait for its submenu");
    gui.open_submenu("Control charts");
    assert!(gui.painted_text().iter().any(|t| t == "EWMA chart…"), "hovering the section opens it");
    gui.click("Control chart…");
    assert!(gui.app().chart_dialog.is_some(), "Quality ▸ Control charts ▸ Control chart… opened nothing");
}

/// The painted rectangle and clip of the menu row `text`.
fn row(gui: &Gui, text: &str) -> (egui::Rect, egui::Rect) {
    let rows = gui.painted_text_rects();
    let (_, rect, clip) = rows.into_iter().find(|(t, _, _)| t == text).unwrap_or_else(|| panic!("no row {text}"));
    (rect, clip)
}

#[test]
fn a_menu_taller_than_the_window_scrolls_inside_it() {
    let mut gui = Gui::with_sample("Device-A");
    gui.app_mut().settings.tips_dismissed = true;
    gui.harness.set_size(egui::vec2(1100.0, 300.0));
    gui.run();
    let is_menu = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("File");
    let bar = gui.harness.get_all_by(is_menu).next().expect("no File menu");
    let bar_bottom = bar.raw_bounds().expect("bounds").y1 as f32;
    bar.simulate_click();
    gui.run();
    let screen = gui.harness.ctx.screen_rect();
    let last = "Quit AnovaCraft";
    let (first_rect, clip) = row(&gui, "New data table");
    assert!(clip.top() >= bar_bottom - 1.0, "the menu covers the menu bar: {clip:?} vs {bar_bottom}");
    assert!(clip.bottom() <= screen.bottom(), "the menu runs past the window: {clip:?}");
    let shows_last = |gui: &Gui| gui.painted_text().iter().any(|t| t == last);
    assert!(!shows_last(&gui), "the menu's end is out of sight at first");
    assert!(gui.painted_text().iter().any(|t| t == "▾"), "a ▾ marks the rows below");
    assert!(!gui.painted_text().iter().any(|t| t == "▴"), "nothing above yet");
    // Resting the pointer on the bottom edge scrolls the rows up, steadily,
    // until the last one shows.
    let rest = egui::pos2(first_rect.center().x, clip.bottom() - 4.0);
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(rest));
    let mut frames = 0;
    while !shows_last(&gui) && frames < 300 {
        gui.harness.step();
        frames += 1;
    }
    assert!(shows_last(&gui), "the menu never scrolled to its end");
    assert!(frames > 3, "scrolling is gradual, not a jump");
    let (moved, _) = row(&gui, "Settings…");
    assert!(moved.bottom() <= clip.bottom() + 1.0, "rows stay inside the menu");
    let (_, still) = row(&gui, last);
    assert!(still.top() >= bar_bottom - 1.0, "the menu still clears the bar");
    assert!(gui.painted_text().iter().any(|t| t == "▴"), "a ▴ marks the rows above");
}

#[test]
fn cross_listed_items_open_their_dialogs() {
    let mut gui = Gui::with_sample("Device-A");
    gui.menu(&["Describe", "Summarize by group…"]);
    assert!(gui.app().table_op_dialog.is_some(), "Describe ▸ Summarize by group… opened nothing");
    gui.app_mut().table_op_dialog = None;
    gui.run();

    gui.menu(&["Visualize", "Scatterplot matrix…"]);
    assert!(gui.app().method_dialog.is_some(), "Visualize ▸ Scatterplot matrix… opened nothing");
    gui.app_mut().method_dialog = None;
    gui.run();

    gui.menu(&["Edit", "Add column", "Random values…"]);
    assert!(gui.app().compare_dialog.is_some(), "Edit ▸ Add column ▸ Random values… opened nothing");
}

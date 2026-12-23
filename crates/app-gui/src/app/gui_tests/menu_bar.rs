//! The menus read for the system menu bar (macOS), and what its picks do:
//! a click runs the item, a shortcut reaches the window as its key press.

use super::*;
use crate::menu_ui::{MenuEntry, MenuNode};

/// The menus as the system menu bar reads them.
fn read(gui: &mut Gui) -> Vec<MenuNode> {
    let ctx = gui.harness.ctx.clone();
    let mut actions = Vec::new();
    let (menus, fired) = gui.app_mut().read_menus(&ctx, None, &mut actions);
    assert!(!fired && actions.is_empty(), "reading runs nothing");
    menus
}

fn find<'a>(menus: &'a [MenuNode], id: &str) -> Option<&'a MenuNode> {
    menus.iter().find_map(|m| m.find(id))
}

fn copied(gui: &Gui) -> Vec<String> {
    gui.harness
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_menu_and_submenu_is_read_with_its_shortcuts() {
    let mut gui = Gui::with_sample("Longley");
    let menus = read(&mut gui);
    let names: Vec<&str> = menus.iter().map(|m| m.text.as_str()).collect();
    for name in ["File", "Edit", "Data", "Model", "Design", "Visualize", "Scripts", "Help"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    // Items are found by the path of the menus holding them.
    assert!(find(&menus, "Model/Linear models/Linear model…").is_some_and(|n| n.enabled));
    let open = find(&menus, "File/Open…").map(|n| &n.entry);
    assert!(matches!(open, Some(MenuEntry::Item { shortcut: Some(s), .. }) if *s == OPEN_SHORTCUT));
    // Submenus that egui opens on hover are read whole.
    assert!(find(&menus, "File/Open sample data").is_some_and(|n| n.children().len() > 3));
    // An item whose text follows the state keeps a fixed id, and is greyed
    // out like the drawn one.
    let delete = find(&menus, "delete_rows").expect("Delete selected rows");
    assert!(delete.text.starts_with("Delete selected rows") && !delete.enabled);
    // An on/off item carries its check mark.
    let labels = find(&menus, "File/Export data as/Write value labels").map(|n| &n.entry);
    assert!(matches!(labels, Some(MenuEntry::Item { checked: Some(false), .. })));
    // A number field has no place in a native menu: the item uses the
    // count last set.
    assert_eq!(find(&menus, "add_rows").map(|n| n.text.as_str()), Some("Add row at the end"));

    // Selecting rows enables the item and renames it in place.
    gui.app_mut().documents[0].rows.select(0..3, stat_data::SelectionMode::Replace);
    let menus = read(&mut gui);
    let delete = find(&menus, "delete_rows").expect("Delete selected rows");
    assert_eq!((delete.text.as_str(), delete.enabled), ("Delete selected rows (3)", true));
}

#[test]
fn a_click_in_the_system_menu_bar_runs_its_item() {
    let mut gui = Gui::with_sample("Longley");
    gui.app_mut().menu.pick("Model/Linear models/Linear model…", false);
    gui.run();
    let ctx = gui.harness.ctx.clone();
    let mut actions = Vec::new();
    assert!(gui.app_mut().system_menu_frame(&ctx, &mut actions), "a click reads the menus at once");
    gui.run();
    assert!(gui.shows("⚠ Choose a response"), "the linear model dialog opened");

    // A greyed-out item does nothing.
    let rows = gui.app().documents[0].table.n_rows();
    gui.app_mut().menu.pick("delete_rows", false);
    gui.run();
    let mut actions = Vec::new();
    gui.app_mut().system_menu_frame(&ctx, &mut actions);
    assert!(actions.is_empty());
    gui.run();
    assert_eq!(gui.app().documents[0].table.n_rows(), rows);
}

#[test]
fn a_shortcut_in_the_system_menu_bar_reaches_the_window_as_its_key() {
    let mut gui = Gui::with_sample("Longley");
    // Read once, as the menu bar would have been built.
    let menus = read(&mut gui);
    gui.app_mut().menu.tree = menus;

    // ⌘, in the menu bar is ⌘, in the window: Settings opens.
    gui.app_mut().menu.pick("settings", true);
    gui.run();
    assert!(gui.app().settings_open);
    gui.app_mut().settings_open = false;
    gui.run();

    // ⌘C arrives as a copy, which the grid answers with its focused column
    // (and a text field being edited would answer with its text).
    let column = gui.app().documents[0].table.column(1).unwrap().name.clone();
    gui.app_mut().documents[0].grid.focus_column(1);
    gui.run();
    gui.app_mut().menu.pick("copy", true);
    gui.harness.step();
    let copied = copied(&gui);
    assert!(copied.iter().any(|t| t.starts_with(&column)), "{copied:?}");
}

#[test]
fn shortcut_events_are_the_ones_the_keys_give() {
    use crate::app::menu_bar::shortcut_events;
    let copy = KeyboardShortcut::new(Modifiers::COMMAND, Key::C);
    assert_eq!(shortcut_events(&copy, || None), [egui::Event::Copy]);
    let paste = KeyboardShortcut::new(Modifiers::COMMAND, Key::V);
    assert_eq!(shortcut_events(&paste, || Some("a\r\nb".into())), [egui::Event::Paste("a\nb".into())]);
    assert!(shortcut_events(&paste, || None).is_empty(), "nothing to paste");
    let events = shortcut_events(&redo_shortcut(), || None);
    let [egui::Event::Key { key: Key::Z, pressed: true, modifiers, .. }] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert!(modifiers.command && modifiers.shift);
    assert!(modifiers.matches_logically(redo_shortcut().modifiers));
}

/// Two remembered files with the same name get different texts in Open
/// recent (their folders), so the system menu bar, which finds an item by
/// its text, opens the one picked instead of the first of that name.
#[test]
fn recent_files_with_the_same_name_are_told_apart() {
    use std::path::PathBuf;
    let paths: Vec<PathBuf> =
        ["/data/a/trial.csv", "/data/b/trial.csv", "/data/b/other.csv", "/x/c/same.csv", "/y/c/same.csv"]
            .iter()
            .map(PathBuf::from)
            .collect();
    let labels = recent_file_labels(&paths);
    assert_eq!(labels, ["trial.csv — a", "trial.csv — b", "other.csv", "/x/c/same.csv", "/y/c/same.csv"]);

    let mut gui = Gui::start();
    gui.app_mut().settings.recent_files = paths[..2].to_vec();
    let menus = read(&mut gui);
    assert!(find(&menus, "File/Open recent/trial.csv — a").is_some());
    assert!(find(&menus, "File/Open recent/trial.csv — b").is_some());
    // Picking the second opens the second.
    let ctx = gui.harness.ctx.clone();
    let mut actions = Vec::new();
    let (_, fired) =
        gui.app_mut().read_menus(&ctx, Some("File/Open recent/trial.csv — b".to_owned()), &mut actions);
    assert!(fired);
    assert!(matches!(actions.as_slice(), [Action::OpenPaths(p)] if p == &paths[1..2]), "{}", actions.len());
}

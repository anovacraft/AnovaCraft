//! macOS: the application's menus in the system menu bar.
//!
//! With the menus drawn in the window (the default),
//! [`SystemMenu::show_app_menu_only`] puts only the application menu and the
//! Window menu there. Otherwise [`SystemMenu::show`] builds native menus (with Tauri's `muda`) from the
//! menus the app read ([`crate::menu_ui::MenuNode`]): the application menu
//! first (About, Settings…, Services, Hide, Quit, taken out of File and
//! Help as Mac applications place them), then the app's menus, with a
//! Window menu before Help. While the menus keep their shape, later reads
//! only update each item's text, enabled state and check mark; a menu of a
//! new shape is built afresh.
//!
//! Only shortcuts with ⌘ become key equivalents: a plain key (Delete for
//! Clear cells) stays with the window, where text fields need it. A pick is
//! recorded with whether the keyboard made it (AppKit's current event is a
//! key press), for [`take_picks`].

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use eframe::egui::{self, KeyboardShortcut};
use muda::accelerator::{Key, KeyAccelerator, Modifiers};
use muda::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use objc2_app_kit::{NSApplication, NSEventType};

use crate::menu_ui::{MenuEntry, MenuNode, MenuPick};

/// Items picked since the app last asked.
static PICKS: Mutex<Vec<MenuPick>> = Mutex::new(Vec::new());

/// The ids of the items that go in the application menu.
const APP_MENU_IDS: [&str; 3] = ["about", "settings", "quit"];

/// The items picked in the system menu bar since the last call.
pub fn take_picks() -> Vec<MenuPick> {
    std::mem::take(&mut *PICKS.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Whether AppKit is handling a key press now (a menu item reached by its
/// key equivalent) rather than a click.
fn key_press_now() -> bool {
    objc2::MainThreadMarker::new().is_some_and(|mtm| {
        NSApplication::sharedApplication(mtm).currentEvent().is_some_and(|e| e.r#type() == NSEventType::KeyDown)
    })
}

/// A native item kept to update in place.
enum Native {
    Item(MenuItem),
    Check(CheckMenuItem),
    Submenu(Submenu),
}

/// The menus in the system menu bar.
pub struct SystemMenu {
    /// The menu bar now shown (kept alive while it is).
    menu: Option<Menu>,
    /// What it shows.
    shown: Vec<MenuNode>,
    /// Its items by id.
    native: HashMap<String, Native>,
    /// Whether it holds only the application and Window menus.
    app_only: bool,
}

impl SystemMenu {
    /// Start listening for picks (repainting `ctx` on each); the menus are
    /// built by the first [`Self::show`].
    pub fn install(ctx: &egui::Context) -> Self {
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let pick = MenuPick { id: event.id().0.clone(), by_key: key_press_now() };
            PICKS.lock().unwrap_or_else(PoisonError::into_inner).push(pick);
            ctx.request_repaint();
        }));
        Self { menu: None, shown: Vec::new(), native: HashMap::new(), app_only: false }
    }

    /// Show `menus` (as read by the app) in the system menu bar.
    pub fn show(&mut self, menus: &[MenuNode]) {
        let menus = for_the_mac(menus);
        let same = self.menu.is_some()
            && !self.app_only
            && self.shown.len() == menus.len()
            && self.shown.iter().zip(&menus).all(|(a, b)| a.same_shape(b));
        if same {
            for (old, new) in self.shown.iter().zip(&menus) {
                self.update(old, new);
            }
        } else {
            self.build(&menus);
        }
        self.shown = menus;
    }

    /// Only the application menu and the Window menu in the system menu
    /// bar (the menus are drawn in the window); built once.
    pub fn show_app_menu_only(&mut self) {
        if self.menu.is_some() && self.app_only {
            return;
        }
        self.native.clear();
        let bar = Menu::new();
        let _ = bar.append(&self.app_menu());
        let _ = bar.append(&window_menu());
        bar.init_for_nsapp();
        self.menu = Some(bar);
        self.shown.clear();
        self.app_only = true;
    }

    /// Build the menu bar afresh.
    fn build(&mut self, menus: &[MenuNode]) {
        self.app_only = false;
        self.native.clear();
        let bar = Menu::new();
        let _ = bar.append(&self.app_menu());
        for top in menus {
            if top.id == "Help" {
                let _ = bar.append(&window_menu());
            }
            let submenu = self.submenu(top);
            if top.id == "Help" {
                submenu.set_as_help_menu_for_nsapp();
            }
            let _ = bar.append(&submenu);
        }
        bar.init_for_nsapp();
        self.menu = Some(bar);
    }

    /// The application menu, named after the app by macOS.
    fn app_menu(&mut self) -> Submenu {
        let menu = Submenu::new("AnovaCraft", true);
        let separator = PredefinedMenuItem::separator;
        let about = self.item("about", "About AnovaCraft", None);
        let settings = self.item("settings", "Settings…", Some(command(egui::Key::Comma)));
        let quit = self.item("quit", "Quit AnovaCraft", Some(command(egui::Key::Q)));
        let _ = menu.append_items(&[
            &about,
            &separator(),
            &settings,
            &separator(),
            &PredefinedMenuItem::services(None),
            &separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &separator(),
            &quit,
        ]);
        menu
    }

    /// An item of the application menu, kept by its id.
    fn item(&mut self, id: &str, text: &str, shortcut: Option<KeyboardShortcut>) -> MenuItem {
        let item = MenuItem::with_id(id, escaped(text), true, None);
        let _ = item.set_key_accelerator(shortcut.as_ref().and_then(accelerator));
        self.native.insert(id.to_owned(), Native::Item(item.clone()));
        item
    }

    /// A submenu and everything in it.
    fn submenu(&mut self, node: &MenuNode) -> Submenu {
        let submenu = Submenu::with_id(node.id.as_str(), escaped(&node.text), node.enabled);
        for child in node.children() {
            let id = child.id.as_str();
            let text = escaped(&child.text);
            match &child.entry {
                MenuEntry::Item { shortcut, checked: None } => {
                    let item = MenuItem::with_id(id, text, child.enabled, None);
                    let _ = item.set_key_accelerator(shortcut.as_ref().and_then(accelerator));
                    let _ = submenu.append(&item);
                    self.native.insert(child.id.clone(), Native::Item(item));
                }
                MenuEntry::Item { shortcut, checked: Some(on) } => {
                    let item = CheckMenuItem::with_id(id, text, child.enabled, *on, None);
                    let _ = item.set_key_accelerator(shortcut.as_ref().and_then(accelerator));
                    let _ = submenu.append(&item);
                    self.native.insert(child.id.clone(), Native::Check(item));
                }
                MenuEntry::Submenu(_) => {
                    let inner = self.submenu(child);
                    let _ = submenu.append(&inner);
                }
                MenuEntry::Separator => {
                    let _ = submenu.append(&PredefinedMenuItem::separator());
                }
                MenuEntry::Heading => {
                    let _ = submenu.append(&PredefinedMenuItem::section_header(&child.text));
                }
            }
        }
        self.native.insert(node.id.clone(), Native::Submenu(submenu.clone()));
        submenu
    }

    /// Bring the native items of `old` up to `new` (of the same shape).
    fn update(&self, old: &MenuNode, new: &MenuNode) {
        let checked = |n: &MenuNode| match n.entry {
            MenuEntry::Item { checked, .. } => checked,
            _ => None,
        };
        // A native check item ticks or unticks itself when clicked, so an
        // item clicked while already chosen (a radio choice) can show the
        // wrong mark although nothing changed here: compare with the
        // native state, not with the last tree.
        if let (Some(Native::Check(item)), Some(on)) = (self.native.get(&new.id), checked(new))
            && item.is_checked() != on
        {
            item.set_checked(on);
        }
        if old.text != new.text || old.enabled != new.enabled || checked(old) != checked(new) {
            match self.native.get(&new.id) {
                Some(Native::Item(item)) => {
                    item.set_text(escaped(&new.text));
                    item.set_enabled(new.enabled);
                }
                Some(Native::Check(item)) => {
                    item.set_text(escaped(&new.text));
                    item.set_enabled(new.enabled);
                    if let MenuEntry::Item { checked: Some(on), .. } = new.entry {
                        item.set_checked(on);
                    }
                }
                Some(Native::Submenu(submenu)) => {
                    submenu.set_text(escaped(&new.text));
                    submenu.set_enabled(new.enabled);
                }
                None => {}
            }
        }
        for (old, new) in old.children().iter().zip(new.children()) {
            self.update(old, new);
        }
    }
}

/// The menus as a Mac shows them: the application menu's items taken out
/// of File and Help (with the separators they leave doubled).
fn for_the_mac(menus: &[MenuNode]) -> Vec<MenuNode> {
    menus
        .iter()
        .map(|top| {
            let mut top = top.clone();
            if let MenuEntry::Submenu(children) = &mut top.entry {
                children.retain(|c| !APP_MENU_IDS.contains(&c.id.as_str()));
                let mut previous_separator = true;
                children.retain(|c| {
                    let separator = c.entry == MenuEntry::Separator;
                    let keep = !(separator && previous_separator);
                    previous_separator = separator;
                    keep
                });
                if children.last().is_some_and(|c| c.entry == MenuEntry::Separator) {
                    children.pop();
                }
            }
            top
        })
        .collect()
}

/// The Window menu macOS fills with the open windows.
fn window_menu() -> Submenu {
    let menu = Submenu::new("Window", true);
    let _ = menu.append_items(&[
        &PredefinedMenuItem::minimize(None),
        &PredefinedMenuItem::zoom(None),
        &PredefinedMenuItem::fullscreen(None),
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::bring_all_to_front(None),
    ]);
    menu.set_as_windows_menu_for_nsapp();
    menu
}

/// ⌘ and `key`.
fn command(key: egui::Key) -> KeyboardShortcut {
    KeyboardShortcut::new(egui::Modifiers::COMMAND, key)
}

/// The key equivalent of a shortcut with ⌘ (`None` for any other: plain
/// keys stay with the window).
fn accelerator(shortcut: &KeyboardShortcut) -> Option<KeyAccelerator> {
    let m = shortcut.modifiers;
    if !m.command {
        return None;
    }
    let mut modifiers = Modifiers::META;
    for (on, modifier) in [(m.shift, Modifiers::SHIFT), (m.alt, Modifiers::ALT), (m.ctrl, Modifiers::CONTROL)] {
        if on {
            modifiers |= modifier;
        }
    }
    let symbol = shortcut.logical_key.symbol_or_name();
    let mut chars = symbol.chars();
    let key = match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii() => Key::Character(c.to_lowercase().collect()),
        _ => return None,
    };
    Some(KeyAccelerator::new(modifiers, key))
}

/// `text` with its ampersands kept (muda reads a single `&` as a mnemonic).
fn escaped(text: &str) -> String {
    text.replace('&', "&&")
}

/// Make the app's floating windows (native dialog windows ask for the
/// floating level) panels that hide while another app is active, as macOS
/// utility panels do, rather than float over other apps' windows.
pub fn hide_panels_while_inactive() {
    let Some(mtm) = objc2::MainThreadMarker::new() else { return };
    for window in NSApplication::sharedApplication(mtm).windows().iter() {
        if window.level() == objc2_app_kit::NSFloatingWindowLevel && !window.hidesOnDeactivate() {
            window.setHidesOnDeactivate(true);
        }
    }
}

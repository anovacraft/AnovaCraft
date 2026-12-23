//! The system menu bar (macOS) and what picking one of its items does.
//!
//! By default the menus are drawn in the window, and the system menu bar
//! holds only the application menu (About, Settings…, Services, Hide,
//! Quit) and the Window menu. With Settings ▸ "Show the menus in the Mac
//! menu bar", the menus of `menu_items` are read into the system menu bar
//! instead ([`crate::menu_ui`]).
//!
//! An item clicked there runs as it does in the egui menu bar. An item
//! reached by its keyboard shortcut is not run: the shortcut goes on to the
//! window in front as the key press it was, so keys keep doing what they do
//! in each window and text field (⌘C copies the text being edited, ⌘W puts a
//! report's window back rather than closing its table); the menu shows them.
//!
//! The menus are read again at most every [`READ_EVERY`] (and right after a
//! pick), so the native items follow the state: enabled, checked, renamed.

use super::*;
use crate::menu_ui::{MenuEntry, MenuNode, MenuPick, MenuReader};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How often the menus are read again for the system menu bar.
const READ_EVERY: Duration = Duration::from_millis(250);

/// Key presses waiting for the window they go to, delivered as that
/// window's frame begins (egui gives each native window its own input).
#[derive(Clone, Default)]
struct MenuKeys(Arc<Mutex<Vec<(egui::ViewportId, egui::Event)>>>);

impl MenuKeys {
    /// Add the presses waiting for the window whose frame is beginning.
    fn deliver(&self, ctx: &egui::Context) {
        let viewport = ctx.viewport_id();
        let events: Vec<egui::Event> = {
            let mut queue = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut *queue).into_iter().partition(|(v, _)| *v == viewport);
            *queue = rest;
            mine.into_iter().map(|(_, e)| e).collect()
        };
        if !events.is_empty() {
            ctx.input_mut(|i| i.events.extend(events));
        }
    }
}

/// The system menu bar's state.
#[derive(Default)]
pub(super) struct SystemMenuState {
    /// The menus as last read.
    pub(super) tree: Vec<MenuNode>,
    /// When they were read.
    read_at: Option<Instant>,
    /// Key presses for other windows.
    keys: MenuKeys,
    /// Whether `keys` delivers at the start of every window's frame.
    keys_installed: bool,
    /// An item clicked, to run when the menus are read next.
    target: Option<String>,
    /// Picks waiting for the next frame (a test's; the native menu bar's
    /// arrive through `system_menu::take_picks`).
    queued: Vec<MenuPick>,
    /// The native menu bar (macOS, outside tests).
    #[cfg(all(target_os = "macos", not(test)))]
    pub(super) native: Option<crate::system_menu::SystemMenu>,
    /// A test's stand-in for the native menu bar being there.
    #[cfg(test)]
    pub(super) native_in_test: bool,
    /// Whether the menus go in the system menu bar (the setting), rather
    /// than in a bar drawn in the window.
    pub(super) in_system_bar: bool,
}

impl SystemMenuState {
    /// Whether there is a system menu bar (macOS).
    pub(super) fn has_system_bar(&self) -> bool {
        #[cfg(all(target_os = "macos", not(test)))]
        return self.native.is_some();
        #[cfg(test)]
        return self.native_in_test;
        #[cfg(not(any(target_os = "macos", test)))]
        false
    }

    /// Whether the menus are in the system menu bar rather than drawn.
    pub(super) fn is_native(&self) -> bool {
        self.in_system_bar && self.has_system_bar()
    }

    /// Items picked in the system menu bar since the last frame.
    pub(super) fn take_picks(&mut self) -> Vec<MenuPick> {
        #[allow(unused_mut)] // added to only on macOS
        let mut picks = std::mem::take(&mut self.queued);
        #[cfg(all(target_os = "macos", not(test)))]
        if self.native.is_some() {
            picks.extend(crate::system_menu::take_picks());
        }
        picks
    }

    /// Pick `id` as the system menu bar would, with the keyboard or not.
    #[cfg(test)]
    pub(super) fn pick(&mut self, id: &str, by_key: bool) {
        self.queued.push(MenuPick { id: id.to_owned(), by_key });
    }

    /// Show the menus as last read in the system menu bar.
    pub(super) fn show_native(&mut self) {
        #[cfg(all(target_os = "macos", not(test)))]
        if let Some(native) = &mut self.native {
            native.show(&self.tree);
        }
    }

    /// With the menus drawn in the window: only the application menu and
    /// the Window menu in the system menu bar.
    fn show_app_menu_only(&mut self) {
        #[cfg(all(target_os = "macos", not(test)))]
        if let Some(native) = &mut self.native {
            native.show_app_menu_only();
        }
    }
}

/// The input events a shortcut's key press gives, as egui-winit makes
/// them: copy, cut and paste (with the clipboard's text) for their keys,
/// a key press for the others.
pub(super) fn shortcut_events(shortcut: &KeyboardShortcut, clipboard: impl FnOnce() -> Option<String>) -> Vec<egui::Event> {
    let mut modifiers = shortcut.modifiers;
    if modifiers.command {
        if cfg!(target_os = "macos") {
            modifiers.mac_cmd = true;
        } else {
            modifiers.ctrl = true;
        }
    }
    let plain_command = modifiers.command && !modifiers.shift && !modifiers.alt;
    match shortcut.logical_key {
        Key::C if plain_command => vec![egui::Event::Copy],
        Key::X if plain_command => vec![egui::Event::Cut],
        Key::V if plain_command => {
            clipboard().map(|t| t.replace("\r\n", "\n")).filter(|t| !t.is_empty()).map(egui::Event::Paste).into_iter().collect()
        }
        key => vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }],
    }
}

/// The shortcut of the item `id`, if it has one.
fn shortcut_of(tree: &[MenuNode], id: &str) -> Option<KeyboardShortcut> {
    tree.iter().find_map(|top| top.find(id)).and_then(|node| match &node.entry {
        MenuEntry::Item { shortcut, .. } => *shortcut,
        _ => None,
    })
}

impl StatsApp {
    /// Read the menu bar's menus without drawing them, running the item
    /// `target` (as if clicked) when it is there and enabled.
    pub(super) fn read_menus(
        &mut self,
        ctx: &egui::Context,
        target: Option<String>,
        actions: &mut Vec<Action>,
    ) -> (Vec<MenuNode>, bool) {
        let mut reader = MenuReader::new(ctx, target);
        self.menu_items(&mut MenuUi::Read { reader: &mut reader, enabled: true }, actions);
        let fired = reader.fired();
        (reader.finish(), fired)
    }

    /// Picks from the system menu bar, before the frame's keys are handled:
    /// a shortcut becomes the key press in the window in front; a click
    /// waits for [`Self::system_menu_frame`] to run its item.
    pub(super) fn take_menu_picks(&mut self, ctx: &egui::Context, picks: Vec<MenuPick>) {
        if !picks.is_empty() && !self.menu.is_native() {
            // The menus are drawn, not kept read: read them for the shortcuts.
            self.menu.tree = self.read_menus(ctx, None, &mut Vec::new()).0;
        }
        for pick in picks {
            match shortcut_of(&self.menu.tree, &pick.id).filter(|_| pick.by_key) {
                Some(shortcut) => {
                    let events = shortcut_events(&shortcut, || arboard::Clipboard::new().ok()?.get_text().ok());
                    self.press_keys(ctx, events);
                }
                None => self.menu.target = Some(pick.id),
            }
        }
    }

    /// Give `events` to the window in front: this frame for the main
    /// window, at the start of its own frame for a window of its own.
    fn press_keys(&mut self, ctx: &egui::Context, events: Vec<egui::Event>) {
        let front = ctx
            .input(|i| {
                let windows = i.raw.viewports.iter();
                windows.filter(|(id, _)| **id != egui::ViewportId::ROOT).find(|(_, w)| w.focused == Some(true)).map(|(id, _)| *id)
            })
            .unwrap_or(egui::ViewportId::ROOT);
        if front == egui::ViewportId::ROOT {
            ctx.input_mut(|i| i.events.extend(events));
            return;
        }
        if !self.menu.keys_installed {
            let keys = self.menu.keys.clone();
            ctx.on_begin_pass("menu keys", Arc::new(move |ctx| keys.deliver(ctx)));
            self.menu.keys_installed = true;
        }
        let mut queue = self.menu.keys.0.lock().unwrap_or_else(PoisonError::into_inner);
        queue.extend(events.into_iter().map(|e| (front, e)));
        ctx.request_repaint_of(front);
    }

    /// With the menus drawn in the window: keep the system menu bar to the
    /// application and Window menus, and run an item clicked there.
    pub(super) fn app_menu_frame(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if self.menu.has_system_bar() {
            self.menu.show_app_menu_only();
        }
        if let Some(target) = self.menu.target.take() {
            self.read_menus(ctx, Some(target), actions);
        }
    }

    /// The system menu bar's part of the frame, in place of drawing the
    /// menu bar: run the item clicked, and read the menus again when due.
    /// Returns whether they were read.
    pub(super) fn system_menu_frame(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) -> bool {
        let target = self.menu.target.take();
        let since = self.menu.read_at.map(|t| t.elapsed());
        if target.is_none() && since.is_some_and(|s| s < READ_EVERY) {
            // Read again soon, so the menus show what this frame changed.
            ctx.request_repaint_after(READ_EVERY - since.unwrap_or_default());
            return false;
        }
        let (tree, _) = self.read_menus(ctx, target, actions);
        self.menu.tree = tree;
        self.menu.read_at = Some(Instant::now());
        true
    }
}

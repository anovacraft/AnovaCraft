//! Menus written once, drawn by egui or read into the native menu bar.
//!
//! The menu bar's code adds items as it would to an egui `Ui` (`button`,
//! `menu_button`, `separator`, `if item.clicked() { … }`), through a
//! [`MenuUi`]. Drawn ([`MenuUi::Egui`]), each call is egui's own. Read
//! ([`MenuUi::Read`]), nothing is drawn: every submenu's contents run, and
//! the calls build a tree of [`MenuNode`]s that the operating system's menu
//! bar is made from (macOS). When the user picks an item there, the same
//! code runs once more with that item's id as the target, and the item
//! answers `clicked()`, so its action is the one written beside it.
//!
//! An item's id is its text, after the ids of the submenus holding it
//! ("Model/Linear model…"), unless it was given one with [`Item::id`]: an
//! item whose text changes with the state (Undo's "Undo add column", a count
//! of selected rows) takes a fixed id, so the native item keeps its place
//! and only its text is updated.

use eframe::egui::{self, KeyboardShortcut, WidgetText};

/// A menu item before it is added: its text, keyboard shortcut and id.
pub struct Item {
    text: WidgetText,
    shortcut: Option<KeyboardShortcut>,
    id: Option<&'static str>,
}

impl Item {
    /// An item showing `text`.
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self { text: text.into(), shortcut: None, id: None }
    }

    /// Show `shortcut` beside the item (the native menu bar also answers it).
    #[must_use]
    pub fn shortcut(mut self, shortcut: &KeyboardShortcut) -> Self {
        self.shortcut = Some(*shortcut);
        self
    }

    /// A fixed id for an item whose text changes with the state.
    #[must_use]
    pub fn id(mut self, id: &'static str) -> Self {
        self.id = Some(id);
        self
    }
}

/// What a read menu entry is.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    /// An item to click, with its shortcut, and its check mark when it is
    /// an on/off choice (`Some(on)`).
    Item { shortcut: Option<KeyboardShortcut>, checked: Option<bool> },
    /// A submenu and its entries.
    Submenu(Vec<MenuNode>),
    /// A line between groups.
    Separator,
    /// Grey text: a group's heading or a note.
    Heading,
}

/// One entry of a read menu.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuNode {
    /// The id the item answers to (see the module notes).
    pub id: String,
    /// The text shown.
    pub text: String,
    /// Whether it can be chosen.
    pub enabled: bool,
    /// What it is.
    pub entry: MenuEntry,
}

impl MenuNode {
    /// The entries of a submenu (none for anything else).
    #[must_use]
    pub fn children(&self) -> &[MenuNode] {
        match &self.entry {
            MenuEntry::Submenu(children) => children,
            _ => &[],
        }
    }

    /// The entry with this id, here or in any submenu below.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&MenuNode> {
        if self.id == id {
            return Some(self);
        }
        self.children().iter().find_map(|c| c.find(id))
    }

    /// Whether `other` has the same entries in the same places, whatever
    /// their text, enabled state or check marks: then a native menu built
    /// for one can be updated in place to show the other.
    #[must_use]
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))] // used by the macOS menu bar
    pub fn same_shape(&self, other: &MenuNode) -> bool {
        self.id == other.id
            && match (&self.entry, &other.entry) {
                (MenuEntry::Item { shortcut: a, checked: x }, MenuEntry::Item { shortcut: b, checked: y }) => {
                    a == b && x.is_some() == y.is_some()
                }
                (MenuEntry::Submenu(a), MenuEntry::Submenu(b)) => {
                    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.same_shape(b))
                }
                (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
            }
    }
}

/// An item picked in the system menu bar.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuPick {
    /// The item's id.
    pub id: String,
    /// Reached by its keyboard shortcut rather than clicked.
    pub by_key: bool,
}

/// Reads menus without drawing them: collects their entries, and runs the
/// item whose id is `target`.
pub struct MenuReader {
    ctx: egui::Context,
    /// The entries of each open submenu, innermost last, with its id.
    stack: Vec<(String, Vec<MenuNode>)>,
    target: Option<String>,
    fired: bool,
}

impl MenuReader {
    /// A reader that runs the item `target` when it reaches it.
    #[must_use]
    pub fn new(ctx: &egui::Context, target: Option<String>) -> Self {
        Self { ctx: ctx.clone(), stack: vec![(String::new(), Vec::new())], target, fired: false }
    }

    /// The top-level menus read.
    #[must_use]
    pub fn finish(mut self) -> Vec<MenuNode> {
        let (_, mut top) = self.stack.pop().unwrap_or_default();
        tidy(&mut top);
        top
    }

    /// Whether the target item was found (enabled) and run.
    #[must_use]
    pub fn fired(&self) -> bool {
        self.fired
    }

    fn path(&self) -> &str {
        self.stack.last().map_or("", |(p, _)| p.as_str())
    }

    fn id_for(&self, text: &str, fixed: Option<&'static str>) -> String {
        match fixed {
            Some(id) => id.to_owned(),
            None if self.path().is_empty() => text.to_owned(),
            None => format!("{}/{text}", self.path()),
        }
    }

    fn push(&mut self, node: MenuNode) {
        if let Some((_, entries)) = self.stack.last_mut() {
            entries.push(node);
        }
    }

    /// Whether the item `id` is the target; marks it run.
    fn hit(&mut self, id: &str, enabled: bool) -> bool {
        let hit = enabled && !self.fired && self.target.as_deref() == Some(id);
        self.fired |= hit;
        hit
    }
}

/// Drop separators at either end of a menu and doubled ones (a group left
/// empty), recursively.
fn tidy(entries: &mut Vec<MenuNode>) {
    for node in entries.iter_mut() {
        if let MenuEntry::Submenu(children) = &mut node.entry {
            tidy(children);
        }
    }
    let mut previous_separator = true;
    entries.retain(|n| {
        let separator = n.entry == MenuEntry::Separator;
        let keep = !(separator && previous_separator);
        previous_separator = separator;
        keep
    });
    if entries.last().is_some_and(|n| n.entry == MenuEntry::Separator) {
        entries.pop();
    }
}

/// Set while [`MenuUi::grouped`] adds its menus, which then draw as submenus.
fn grouped_id() -> egui::Id {
    egui::Id::new("menu_ui_grouped")
}

/// Where menu items go: an egui menu being drawn, or a [`MenuReader`].
pub enum MenuUi<'a> {
    /// Drawn by egui.
    Egui(&'a mut egui::Ui),
    /// Read; `enabled` is false inside a disabled group.
    Read { reader: &'a mut MenuReader, enabled: bool },
}

/// What adding an item gave: egui's response, or whether a read item was
/// the one picked.
pub enum MenuItem {
    /// Drawn by egui.
    Egui(egui::Response),
    /// Read: whether this item was picked (and, for a check item, flipped).
    Read { clicked: bool },
}

impl MenuItem {
    /// egui's tooltip while the item can be used (native menus show none).
    pub fn on_hover_text(self, text: impl Into<WidgetText>) -> Self {
        match self {
            Self::Egui(r) => Self::Egui(r.on_hover_text(text)),
            read => read,
        }
    }

    /// egui's tooltip while the item is greyed out.
    pub fn on_disabled_hover_text(self, text: impl Into<WidgetText>) -> Self {
        match self {
            Self::Egui(r) => Self::Egui(r.on_disabled_hover_text(text)),
            read => read,
        }
    }

    /// Whether the item was picked this frame.
    #[must_use]
    pub fn clicked(&self) -> bool {
        match self {
            Self::Egui(r) => r.clicked(),
            Self::Read { clicked } => *clicked,
        }
    }

    /// Whether a check item's value changed this frame.
    #[must_use]
    pub fn changed(&self) -> bool {
        match self {
            Self::Egui(r) => r.changed(),
            Self::Read { clicked } => *clicked,
        }
    }
}

/// The result of a submenu or group: the item standing for it.
pub struct MenuInner {
    /// The submenu's button, or the group.
    pub response: MenuItem,
}

impl<'a> MenuUi<'a> {
    /// A menu drawn into `ui`.
    pub fn egui(ui: &'a mut egui::Ui) -> Self {
        Self::Egui(ui)
    }

    /// The egui context.
    #[must_use]
    pub fn ctx(&self) -> &egui::Context {
        match self {
            Self::Egui(ui) => ui.ctx(),
            Self::Read { reader, .. } => &reader.ctx,
        }
    }

    /// The style (for laying out an item's text).
    #[must_use]
    pub fn style(&self) -> std::sync::Arc<egui::Style> {
        match self {
            Self::Egui(ui) => ui.style().clone(),
            Self::Read { reader, .. } => reader.ctx.style(),
        }
    }

    /// Read or write egui's data store.
    pub fn data_mut<R>(&self, writer: impl FnOnce(&mut egui::util::IdTypeMap) -> R) -> R {
        self.ctx().data_mut(writer)
    }

    /// A clickable item.
    pub fn button(&mut self, text: impl Into<WidgetText>) -> MenuItem {
        self.add(Item::new(text))
    }

    /// A clickable item, with its shortcut or id.
    pub fn add(&mut self, item: Item) -> MenuItem {
        self.add_enabled(true, item)
    }

    /// A clickable item, greyed out unless `enabled`.
    pub fn add_enabled(&mut self, enabled: bool, item: Item) -> MenuItem {
        match self {
            Self::Egui(ui) => {
                let mut row = crate::menus::MenuRow::new(item.text);
                if let Some(shortcut) = &item.shortcut {
                    row = row.shortcut(ui.ctx().format_shortcut(shortcut));
                }
                MenuItem::Egui(ui.add_enabled(enabled, row))
            }
            Self::Read { reader, enabled: group } => {
                let text = item.text.text().to_owned();
                let id = reader.id_for(&text, item.id);
                let enabled = enabled && *group;
                let clicked = reader.hit(&id, enabled);
                reader.push(MenuNode {
                    id,
                    text,
                    enabled,
                    entry: MenuEntry::Item { shortcut: item.shortcut, checked: None },
                });
                MenuItem::Read { clicked }
            }
        }
    }

    /// An on/off item showing `value`, flipped when picked.
    pub fn checkbox(&mut self, value: &mut bool, text: impl Into<WidgetText>) -> MenuItem {
        match self {
            Self::Egui(ui) => {
                let mut response = ui.add(crate::menus::MenuRow::new(text).mark(crate::menus::Mark::Toggle(*value)));
                if response.clicked() {
                    *value = !*value;
                    response.mark_changed();
                }
                MenuItem::Egui(response)
            }
            Self::Read { reader, enabled } => {
                let text = text.into().text().to_owned();
                let id = reader.id_for(&text, None);
                let clicked = reader.hit(&id, *enabled);
                if clicked {
                    *value = !*value;
                }
                reader.push(MenuNode {
                    id,
                    text,
                    enabled: *enabled,
                    entry: MenuEntry::Item { shortcut: None, checked: Some(*value) },
                });
                MenuItem::Read { clicked }
            }
        }
    }

    /// One of a set of choices, marked when `selected`.
    pub fn radio(&mut self, selected: bool, text: impl Into<WidgetText>) -> MenuItem {
        match self {
            Self::Egui(ui) => MenuItem::Egui(ui.add(crate::menus::MenuRow::new(text).mark(crate::menus::Mark::Choice(selected)))),
            Self::Read { reader, enabled } => {
                let text = text.into().text().to_owned();
                let id = reader.id_for(&text, None);
                let clicked = reader.hit(&id, *enabled);
                reader.push(MenuNode {
                    id,
                    text,
                    enabled: *enabled,
                    entry: MenuEntry::Item { shortcut: None, checked: Some(selected) },
                });
                MenuItem::Read { clicked }
            }
        }
    }

    /// A submenu.
    pub fn menu_button<R>(
        &mut self,
        text: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> MenuInner {
        match self {
            Self::Egui(ui) => {
                let r = crate::menus::submenu(ui, text, |ui| add_contents(&mut MenuUi::Egui(ui)));
                MenuInner { response: MenuItem::Egui(r.response) }
            }
            Self::Read { .. } => self.read_submenu(text.into(), add_contents),
        }
    }

    /// A menu of the menu bar (a button that opens and closes it in egui;
    /// a submenu inside a [`Self::grouped`] menu).
    pub fn top_menu<R>(
        &mut self,
        text: impl Into<WidgetText>,
        add_contents: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> MenuInner {
        match self {
            Self::Egui(ui) if ui.ctx().data(|d| d.get_temp::<bool>(grouped_id())).unwrap_or(false) => {
                self.menu_button(text, add_contents)
            }
            Self::Egui(ui) => {
                let r = crate::menus::bar_menu(ui, text, |ui| add_contents(&mut MenuUi::Egui(ui)));
                MenuInner { response: MenuItem::Egui(r.response) }
            }
            Self::Read { .. } => self.read_submenu(text.into(), add_contents),
        }
    }

    /// The menus `add_contents` adds with [`Self::top_menu`]: on the menu bar
    /// as they are, or (with `group`, in an egui menu bar) as submenus of
    /// one menu named `group`, for a bar too long for the window (the touch
    /// layout folds the analysis menus under Analyze). Menus read for the
    /// system menu bar are never grouped.
    pub fn grouped<R>(&mut self, group: Option<&str>, add_contents: impl FnOnce(&mut MenuUi<'_>) -> R) {
        match (group, &mut *self) {
            (Some(group), Self::Egui(_)) => {
                self.top_menu(group, |ui| {
                    ui.ctx().data_mut(|d| d.insert_temp(grouped_id(), true));
                    add_contents(ui);
                    ui.ctx().data_mut(|d| d.insert_temp(grouped_id(), false));
                });
            }
            _ => {
                add_contents(self);
            }
        }
    }

    /// Whether this menu is drawn by egui (not read for the system menu bar).
    #[must_use]
    pub fn is_egui(&self) -> bool {
        matches!(self, Self::Egui(_))
    }

    fn read_submenu<R>(&mut self, text: WidgetText, add_contents: impl FnOnce(&mut MenuUi<'_>) -> R) -> MenuInner {
        let Self::Read { reader, enabled } = self else {
            unreachable!("only read menus are read")
        };
        let text = text.text().to_owned();
        let id = reader.id_for(&text, None);
        reader.stack.push((id, Vec::new()));
        add_contents(&mut MenuUi::Read { reader, enabled: *enabled });
        let (id, children) = reader.stack.pop().unwrap_or_default();
        reader.push(MenuNode { id, text, enabled: *enabled, entry: MenuEntry::Submenu(children) });
        MenuInner { response: MenuItem::Read { clicked: false } }
    }

    /// A group of items, greyed out unless `enabled`.
    pub fn add_enabled_ui<R>(&mut self, enabled: bool, add_contents: impl FnOnce(&mut MenuUi<'_>) -> R) -> MenuInner {
        match self {
            Self::Egui(ui) => {
                let r = ui.add_enabled_ui(enabled, |ui| add_contents(&mut MenuUi::Egui(ui)));
                MenuInner { response: MenuItem::Egui(r.response) }
            }
            Self::Read { reader, enabled: group } => {
                add_contents(&mut MenuUi::Read { reader, enabled: enabled && *group });
                MenuInner { response: MenuItem::Read { clicked: false } }
            }
        }
    }

    /// A line between groups of items.
    pub fn separator(&mut self) {
        match self {
            Self::Egui(ui) => {
                ui.separator();
            }
            Self::Read { reader, .. } => {
                let id = reader.id_for("—", None);
                reader.push(MenuNode { id, text: String::new(), enabled: false, entry: MenuEntry::Separator });
            }
        }
    }

    /// Grey text that cannot be clicked: a note, or a group's heading.
    pub fn label(&mut self, text: impl Into<WidgetText>) {
        match self {
            Self::Egui(ui) => {
                ui.label(text);
            }
            Self::Read { reader, .. } => {
                let text = text.into().text().to_owned();
                let id = reader.id_for(&format!("‹{text}›"), None);
                reader.push(MenuNode { id, text, enabled: false, entry: MenuEntry::Heading });
            }
        }
    }

    /// Close the open egui menu (read menus close themselves).
    pub fn close_menu(&mut self) {
        if let Self::Egui(ui) = self {
            ui.close_menu();
        }
    }

    /// The narrowest an egui menu may be.
    pub fn set_min_width(&mut self, width: f32) {
        if let Self::Egui(ui) = self {
            ui.set_min_width(width);
        }
    }

    /// Controls that only an egui menu can hold (a number field, a text
    /// box): drawn there, left out of the native menu (`None`).
    pub fn egui_only<R>(&mut self, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
        match self {
            Self::Egui(ui) => Some(add_contents(ui)),
            Self::Read { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(target: Option<&str>, menus: impl FnOnce(&mut MenuUi<'_>)) -> (Vec<MenuNode>, bool) {
        let ctx = egui::Context::default();
        let mut reader = MenuReader::new(&ctx, target.map(str::to_owned));
        menus(&mut MenuUi::Read { reader: &mut reader, enabled: true });
        let fired = reader.fired();
        (reader.finish(), fired)
    }

    fn sample(ui: &mut MenuUi<'_>, picked: &mut Vec<&'static str>, flag: &mut bool) {
        ui.top_menu("File", |ui| {
            if ui.add(Item::new("Open…").shortcut(&KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::O))).clicked() {
                picked.push("open");
            }
            ui.separator();
            ui.separator();
            ui.menu_button("Recent", |ui| {
                if ui.button("a.csv").clicked() {
                    picked.push("a");
                }
            });
            ui.add_enabled_ui(false, |ui| {
                if ui.button("Close").clicked() {
                    picked.push("close");
                }
            });
            if ui.add(Item::new("Undo add column").id("undo")).clicked() {
                picked.push("undo");
            }
            ui.checkbox(flag, "Write value labels");
            ui.separator();
        });
    }

    #[test]
    fn reading_collects_every_submenu_with_ids_from_the_path() {
        let (mut picked, mut flag) = (Vec::new(), false);
        let (top, fired) = read(None, |ui| sample(ui, &mut picked, &mut flag));
        assert!(!fired && picked.is_empty());
        assert_eq!(top.len(), 1);
        let file = &top[0];
        let ids: Vec<&str> = file.children().iter().map(|n| n.id.as_str()).collect();
        // Doubled and trailing separators are dropped.
        assert_eq!(ids, ["File/Open…", "File/—", "File/Recent", "File/Close", "undo", "File/Write value labels"]);
        assert_eq!(file.find("File/Recent/a.csv").map(|n| n.text.as_str()), Some("a.csv"));
        assert!(!file.find("File/Close").is_some_and(|n| n.enabled), "inside a disabled group");
        assert!(matches!(
            file.find("File/Open…").map(|n| &n.entry),
            Some(MenuEntry::Item { shortcut: Some(_), checked: None })
        ));
        assert!(matches!(
            file.find("File/Write value labels").map(|n| &n.entry),
            Some(MenuEntry::Item { checked: Some(false), .. })
        ));
    }

    #[test]
    fn the_target_item_runs_its_action_once_and_disabled_items_never() {
        let (mut picked, mut flag) = (Vec::new(), false);
        let (_, fired) = read(Some("File/Recent/a.csv"), |ui| sample(ui, &mut picked, &mut flag));
        assert!(fired);
        assert_eq!(picked, ["a"]);
        picked.clear();
        let (_, fired) = read(Some("undo"), |ui| sample(ui, &mut picked, &mut flag));
        assert!(fired && picked == ["undo"]);
        picked.clear();
        let (_, fired) = read(Some("File/Close"), |ui| sample(ui, &mut picked, &mut flag));
        assert!(!fired && picked.is_empty(), "a greyed-out item does nothing");
        let (top, _) = read(Some("File/Write value labels"), |ui| sample(ui, &mut picked, &mut flag));
        assert!(flag, "a check item flips its value");
        assert!(matches!(
            top[0].find("File/Write value labels").map(|n| &n.entry),
            Some(MenuEntry::Item { checked: Some(true), .. })
        ));
    }

    #[test]
    fn menus_of_the_same_shape_differ_only_in_text_or_state() {
        let (mut picked, mut flag) = (Vec::new(), false);
        let (a, _) = read(None, |ui| sample(ui, &mut picked, &mut flag));
        flag = true;
        let (b, _) = read(None, |ui| sample(ui, &mut picked, &mut flag));
        assert!(a[0].same_shape(&b[0]) && a != b);
        let (c, _) = read(None, |ui| {
            ui.top_menu("File", |ui| {
                ui.button("Open…");
            });
        });
        assert!(!a[0].same_shape(&c[0]));
    }
}

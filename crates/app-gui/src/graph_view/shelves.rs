//! The column shelves: one labelled drop box per visual channel, in two
//! rows. The first row holds the channels most graphs use (the two axes,
//! colour and the panel splits, gathered in one Facets box); the second,
//! which "More encodings" folds away, holds the rest. Assigned columns are
//! chips that can be dragged to another shelf, removed with ×, or (from
//! their context menu) given a column picker; each box's + chooses a column
//! from a list.

use eframe::egui::{self, RichText};
use stat_data::DataTable;
use stat_viz::{ColumnSwitcher, EncodingPlan, GraphSpec, Role};

use super::ColumnDrag;
use crate::icons::{self, Icon};
use crate::menus::ContextMenuExt as _;
use crate::theme;

/// Shelf label and tooltip of each role.
pub(super) fn shelf(role: Role) -> (&'static str, &'static str) {
    match role {
        Role::X => ("X axis", "Columns along the horizontal axis; several give side-by-side panels"),
        Role::Y => ("Y axis", "Columns up the vertical axis; several give stacked panels"),
        Role::GroupX => ("Split across", "One column of panels per level of this column"),
        Role::GroupY => ("Split down", "One row of panels per level of this column"),
        Role::Wrap => ("Wrap panels by", "One panel per level, wrapped into a grid (instead of the splits)"),
        Role::Page => ("Pages by", "One page per level, shown one at a time with a page chooser"),
        Role::Color => ("Color", "Marker color: a palette for categories, a ramp for continuous values"),
        Role::Size => ("Marker size", "Marker area grows with this numeric column"),
        Role::Shape => ("Marker shape", "One marker shape per level"),
        Role::Overlay => ("Subgroups", "Separate fit lines, smoothers and boxes for each level within a panel"),
        Role::Freq => ("Frequency", "How many observations each row stands for (numeric); used by every statistic"),
        Role::Weight => ("Weight", "Relative precision of each row (numeric) in fits and smoothers"),
        Role::Label => ("Point labels", "Text written beside each point (all rows, or only selected ones)"),
        Role::Y2 => {
            ("Right axis", "Numeric columns drawn against a second vertical axis on the right, with its own scale")
        }
    }
}

/// The icon beside each shelf's label.
fn shelf_icon(role: Role) -> Icon {
    match role {
        Role::X => Icon::MoveHorizontal,
        Role::Y => Icon::MoveVertical,
        Role::Y2 => Icon::PanelRight,
        Role::Color => Icon::Palette,
        Role::GroupX | Role::GroupY | Role::Wrap => Icon::LayoutGrid,
        Role::Size => Icon::Scaling,
        Role::Shape => Icon::Shapes,
        Role::Overlay => Icon::Group,
        Role::Weight => Icon::Weight,
        Role::Freq => Icon::Hash,
        Role::Label => Icon::Tag,
        Role::Page => Icon::BookCopy,
    }
}

/// The shelves of the second row, which "More encodings" shows and hides.
pub(super) const MORE: [Role; 8] =
    [Role::Y2, Role::Size, Role::Shape, Role::Overlay, Role::Weight, Role::Freq, Role::Label, Role::Page];

/// The panel splits, gathered in the Facets box.
pub(super) const FACETS: [Role; 3] = [Role::GroupX, Role::GroupY, Role::Wrap];

/// Name and tooltip of the Facets box.
pub(super) const FACETS_LABEL: &str = "Facets";
const FACETS_HINT: &str = "Small multiples: one panel per level of a column, wrapped into a grid, or split \
     across and down by two columns";

/// Label of the button that shows or hides the second row.
pub(super) const MORE_LABEL: &str = "More encodings";

/// Columns that can go on `role`'s shelf.
fn fits_role(table: &DataTable, column: &str, role: Role) -> bool {
    !role.needs_numeric() || table.find(column).and_then(|i| table.column(i)).is_some_and(|c| c.as_numeric().is_some())
}

/// What a shelf box is: one role, or the Facets box of the three splits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shelf {
    One(Role),
    Facets,
}

impl Shelf {
    fn label(self) -> &'static str {
        match self {
            Self::One(role) => shelf(role).0,
            Self::Facets => FACETS_LABEL,
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::One(role) => shelf(role).1,
            Self::Facets => FACETS_HINT,
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::One(role) => shelf_icon(role),
            Self::Facets => Icon::LayoutGrid,
        }
    }

    fn roles(self) -> Vec<Role> {
        match self {
            Self::One(role) => vec![role],
            Self::Facets => FACETS.to_vec(),
        }
    }

    /// Words in the empty box.
    fn placeholder(self, first_row: bool) -> &'static str {
        match self {
            Self::Facets => "Split / Wrap panels…",
            Self::One(_) if first_row => "Drag column here…",
            Self::One(_) => "Drop variable",
        }
    }
}

/// Gap between shelf boxes.
const GAP: f32 = 12.0;
/// Narrowest a second-row box gets before the row wraps.
const MIN_CELL: f32 = 118.0;
/// Height of a shelf's drop box (it grows when chips wrap).
const BOX_HEIGHT: f32 = 30.0;

/// The shelves, in two rows; `more` shows the second, `hide` (Hide
/// shelves, after More encodings) folds them all away. Returns the area they
/// cover (where a dragged column can land).
pub(super) fn shelves(
    ui: &mut egui::Ui,
    spec: &mut GraphSpec,
    table: &DataTable,
    id: u64,
    more: &mut bool,
    hide: &mut bool,
) -> egui::Rect {
    let dragging = egui::DragAndDrop::has_payload_of_type::<ColumnDrag>(ui.ctx());
    let width = ui.available_width();
    // Second-row boxes share the width; first-row boxes are half as wide
    // again, leaving two second-row places for the More encodings button.
    let per_row = (((width + GAP) / (MIN_CELL + GAP)).floor() as usize).clamp(2, MORE.len());
    let small = ((width - GAP * (per_row - 1) as f32) / per_row as f32).max(MIN_CELL.min(width));
    let large = if per_row == MORE.len() { (6.0 * small + 2.0 * GAP) / 4.0 } else { (small * 1.5).min(width) };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(GAP, 8.0);
        ui.horizontal_wrapped(|ui| {
            let first = [Shelf::One(Role::X), Shelf::One(Role::Y), Shelf::One(Role::Color), Shelf::Facets];
            for s in first {
                crate::dialog_kit::unbroken(ui, s.label(), |ui| cell(ui, spec, table, id, s, large, true, dragging));
            }
            crate::dialog_kit::unbroken(ui, "more_encodings", |ui| {
                let used = MORE.iter().filter(|r| !spec.encoding.get(**r).is_empty()).count();
                let text = if used > 0 && !*more {
                    format!("{MORE_LABEL} ({}) · {used} in use", MORE.len())
                } else {
                    format!("{MORE_LABEL} ({})", MORE.len())
                };
                let chrome = theme::Chrome::of(ui);
                let mut job = egui::text::LayoutJob::default();
                job.append(&text, 0.0, egui::TextFormat::simple(egui::FontId::proportional(13.0), chrome.secondary));
                job.append(if *more { "  ▴" } else { "  ▾" }, 0.0, egui::TextFormat::simple(egui::FontId::proportional(11.0), chrome.secondary));
                ui.add_space(4.0);
                let response = ui
                    .add(egui::Button::new(job).frame(false))
                    .on_hover_text(if *more { "Hide the other shelves" } else { "Show the other shelves" });
                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, *more, MORE_LABEL));
                if response.clicked() {
                    *more = !*more;
                }
                ui.add_space(8.0);
                ui.toggle_value(hide, "Hide shelves").on_hover_text("Fold the column shelves away");
            });
            if *more {
                ui.end_row();
                for role in MORE {
                    crate::dialog_kit::unbroken(ui, role.key(), |ui| {
                        cell(ui, spec, table, id, Shelf::One(role), small, false, dragging);
                    });
                }
            }
        });
    })
    .response
    .rect
}

/// One shelf: its icon and label above a drop box of `width`.
#[allow(clippy::too_many_arguments)]
fn cell(
    ui: &mut egui::Ui,
    spec: &mut GraphSpec,
    table: &DataTable,
    id: u64,
    s: Shelf,
    width: f32,
    first_row: bool,
    dragging: bool,
) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 4.0;
        heading(ui, s);
        drop_box(ui, spec, table, id, s, width, first_row, dragging);
    });
}

/// The shelf's icon and label, painted (the drop box below carries the
/// shelf's accessible name).
fn heading(ui: &mut egui::Ui, s: Shelf) {
    let chrome = theme::Chrome::of(ui);
    let font = egui::FontId::proportional(13.0);
    let galley = ui.painter().layout_no_wrap(s.label().to_owned(), font, chrome.text);
    let icon = 14.0;
    let size = egui::vec2(icon + 6.0 + galley.size().x, galley.size().y.max(icon));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let icon_rect = egui::Rect::from_center_size(egui::pos2(rect.left() + icon / 2.0, rect.center().y), egui::vec2(icon, icon));
        icons::paint(ui, s.icon(), icon_rect, chrome.secondary);
        let at = egui::pos2(rect.left() + icon + 6.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(at, galley, chrome.text);
    }
    response.on_hover_text(s.hint());
}

/// Paint a dashed rounded outline around `rect`.
pub(super) fn dashed_outline(painter: &egui::Painter, rect: egui::Rect, stroke: egui::Stroke) {
    let r = 5.0_f32.min(rect.height() / 2.0);
    let mut points = Vec::new();
    let corners = [
        (rect.right_top() + egui::vec2(-r, r), -90.0_f32),
        (rect.right_bottom() + egui::vec2(-r, -r), 0.0),
        (rect.left_bottom() + egui::vec2(r, -r), 90.0),
        (rect.left_top() + egui::vec2(r, r), 180.0),
    ];
    for (centre, start) in corners {
        for k in 0..=4 {
            let a = (start + 22.5 * k as f32).to_radians();
            points.push(centre + r * egui::vec2(a.cos(), a.sin()));
        }
    }
    points.push(points[0]);
    painter.extend(egui::Shape::dashed_line(&points, stroke, 4.0, 3.0));
}

/// The drop box of shelf `s`: chips for its columns (or words saying what
/// it takes), a + choosing a column, and the drop of a dragged column.
#[allow(clippy::too_many_arguments)]
fn drop_box(
    ui: &mut egui::Ui,
    spec: &mut GraphSpec,
    table: &DataTable,
    id: u64,
    s: Shelf,
    width: f32,
    first_row: bool,
    dragging: bool,
) {
    let chrome = theme::Chrome::of(ui);
    let roles = s.roles();
    // Columns in the box, with the role each sits on.
    let assigned: Vec<(Role, String)> = roles
        .iter()
        .flat_map(|r| spec.encoding.get(*r).into_iter().map(move |c| (*r, c.to_owned())))
        .collect();
    let mut remove: Option<(Role, String)> = None;
    let mut add: Option<(Role, String)> = None;
    let mut add_switcher: Option<(Role, usize)> = None;
    let mut move_to: Option<(Role, String, Role)> = None;
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 3));
    let (inner, dropped) = ui.dnd_drop_zone::<ColumnDrag, ()>(frame, |ui| {
        ui.set_width(width - 16.0);
        ui.set_min_height(BOX_HEIGHT - 6.0);
        let inner = egui::vec2(ui.available_width(), BOX_HEIGHT - 6.0);
        ui.allocate_ui_with_layout(inner, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            plus_menu(ui, spec, table, s, &assigned, &mut add);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(!assigned.is_empty()), |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
                if first_row || !assigned.is_empty() {
                    icons::show(ui, Icon::Ruler, 13.0, chrome.tertiary);
                }
                if assigned.is_empty() {
                    let words = if dragging { "Drop here" } else { s.placeholder(first_row) };
                    ui.add(egui::Label::new(RichText::new(words).color(chrome.tertiary)).truncate().selectable(false));
                }
                for (role, name) in &assigned {
                    let slot = spec.encoding.get(*role).iter().position(|c| c == name).unwrap_or(0);
                    let has_switcher = spec.switchers.iter().any(|w| w.role == *role && w.slot == slot);
                    chip(ui, id, s, *role, name, slot, has_switcher, &mut remove, &mut add_switcher, &mut move_to);
                }
            });
        });
    });
    let rect = inner.response.rect;
    // A dashed outline: solid accent while a column is dragged over it.
    let hovered = dragging && ui.ctx().pointer_latest_pos().is_some_and(|p| rect.contains(p));
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, 5.0, chrome.accent_tint.gamma_multiply(0.6));
    }
    let stroke_color = if dragging { chrome.accent } else { chrome.control_edge };
    dashed_outline(painter, rect.shrink(0.5), egui::Stroke::new(if hovered { 1.5_f32 } else { 1.0 }, stroke_color));
    inner.response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, s.label()));
    inner.response.on_hover_text(s.hint());

    if let Some((role, name)) = remove {
        remove_from_shelf(spec, role, &name);
    }
    if let Some((role, name)) = add {
        spec.encoding.assign(role, &name);
    }
    if let Some((role, name, to)) = move_to {
        // Through `remove_from_shelf`, so a column picker on the slot goes
        // with the column rather than stepping the next one.
        remove_from_shelf(spec, role, &name);
        spec.encoding.assign(to, &name);
    }
    if let Some((role, slot)) = add_switcher {
        // Every column that fits the role, starting from the one shown.
        let choices = table.columns().iter().map(|c| c.name.clone()).filter(|c| fits_role(table, c, role)).collect();
        spec.switchers.push(ColumnSwitcher { role, slot, choices });
    }
    if let Some(payload) = dropped {
        let from = payload.shelf_in(id);
        let target = match s {
            Shelf::One(role) => Some(role),
            Shelf::Facets if from.is_some_and(|f| FACETS.contains(&f)) => None,
            Shelf::Facets => Some(facet_role(&spec.encoding)),
        };
        if let Some(role) = target.filter(|r| from != Some(*r) && fits_role(table, &payload.name, *r)) {
            if let Some(from) = from {
                remove_from_shelf(spec, from, &payload.name);
            }
            if s == Shelf::Facets && role == Role::GroupY {
                // A second split: the wrap becomes the split across.
                if let Some(wrap) = spec.encoding.wrap.clone() {
                    spec.encoding.unassign(Role::Wrap, &wrap);
                    spec.encoding.assign(Role::GroupX, &wrap);
                }
            }
            spec.encoding.assign(role, &payload.name);
        }
    }
}

/// Where a column dropped on the Facets box goes: it wraps the panels when
/// none are split yet; a second column splits them down (the first then
/// splitting them across).
fn facet_role(plan: &EncodingPlan) -> Role {
    if plan.wrap.is_none() && plan.group_x.is_none() && plan.group_y.is_none() {
        Role::Wrap
    } else if plan.group_x.is_none() && plan.wrap.is_none() {
        Role::GroupX
    } else {
        Role::GroupY
    }
}

/// A column's chip in a shelf box.
#[allow(clippy::too_many_arguments)]
fn chip(
    ui: &mut egui::Ui,
    id: u64,
    s: Shelf,
    role: Role,
    name: &str,
    slot: usize,
    has_switcher: bool,
    remove: &mut Option<(Role, String)>,
    add_switcher: &mut Option<(Role, usize)>,
    move_to: &mut Option<(Role, String, Role)>,
) {
    let chrome = theme::Chrome::of(ui);
    let (label, _) = shelf(role);
    // In the Facets box each chip says which split it is.
    let text = match (s, role) {
        (Shelf::Facets, Role::GroupX) => format!("Across: {name}"),
        (Shelf::Facets, Role::GroupY) => format!("Down: {name}"),
        (Shelf::Facets, _) => format!("Wrap: {name}"),
        _ => name.to_owned(),
    };
    let drag_id = egui::Id::new(("graph_chip", id, role.key(), name));
    crate::dialog_kit::unbroken(ui, ("chip", role.key(), name), |ui| {
        egui::Frame::new()
            .fill(chrome.accent_tint)
            .corner_radius(4.0_f32)
            .inner_margin(egui::Margin { left: 6, right: 2, top: 1, bottom: 1 })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.dnd_drag_source(drag_id, ColumnDrag { name: name.to_owned(), from: Some(role), graph: id }, |ui| {
                    ui.label(RichText::new(&text).color(chrome.accent_ink));
                })
                .response
                .on_hover_text(
                    "Drag to another shelf to move this column, or off the graph to remove it; \
                     right-click for a column picker",
                )
                .styled_context_menu(|ui| {
                    if s == Shelf::Facets {
                        for to in FACETS.into_iter().filter(|r| *r != role) {
                            if ui.button(format!("Move to {}", shelf(to).0)).clicked() {
                                *move_to = Some((role, name.to_owned(), to));
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                    }
                    if ui
                        .add_enabled(!has_switcher, egui::Button::new("Add a column picker for this column"))
                        .on_hover_text("A chooser above the graph that swaps this column for another")
                        .clicked()
                    {
                        *add_switcher = Some((role, slot));
                        ui.close_menu();
                    }
                    if ui.button(format!("Remove from {label}")).clicked() {
                        *remove = Some((role, name.to_owned()));
                        ui.close_menu();
                    }
                });
                let x = ui.add(egui::Button::new(RichText::new("×").color(chrome.accent_ink)).frame(false).small());
                if x.on_hover_text(format!("Remove {name} from {label}")).clicked() {
                    *remove = Some((role, name.to_owned()));
                }
            });
    });
}

/// The box's + : a list of the columns that fit (for the Facets box, one
/// list per split).
fn plus_menu(
    ui: &mut egui::Ui,
    spec: &GraphSpec,
    table: &DataTable,
    s: Shelf,
    assigned: &[(Role, String)],
    add: &mut Option<(Role, String)>,
) {
    let columns = |ui: &mut egui::Ui, role: Role, add: &mut Option<(Role, String)>| {
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            for col in table.columns() {
                let taken = spec.encoding.get(role).contains(&col.name.as_str());
                let enabled = !taken && fits_role(table, &col.name, role);
                if ui.add_enabled(enabled, egui::Button::new(&col.name)).clicked() {
                    *add = Some((role, col.name.clone()));
                    ui.close_menu();
                }
            }
            crate::dialog_kit::overflow_cues(ui);
        });
    };
    match s {
        Shelf::One(role) => {
            if !(role.is_multi() || assigned.is_empty()) {
                return;
            }
            crate::menus::menu_button(ui, "+", |ui| columns(ui, role, add))
                .response
                .on_hover_text(format!("Choose a column for {}", s.label()));
        }
        Shelf::Facets => {
            crate::menus::menu_button(ui, "+", |ui| {
                for role in FACETS {
                    crate::menus::submenu(ui, shelf(role).0, |ui| columns(ui, role, add));
                }
            })
            .response
            .on_hover_text("Choose a column to split or wrap the panels by");
        }
    }
}

/// Take column `name` off the shelf of `role`; column pickers follow the
/// slots that remain.
pub(super) fn remove_from_shelf(spec: &mut GraphSpec, role: Role, name: &str) {
    let slot = spec.encoding.get(role).iter().position(|c| *c == name);
    spec.encoding.unassign(role, name);
    spec.switchers.retain(|w| !(w.role == role && Some(w.slot) == slot));
    for w in spec.switchers.iter_mut().filter(|w| w.role == role) {
        if slot.is_some_and(|s| w.slot > s) {
            w.slot -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Taking a column off a shelf drops the column picker on its slot and
    /// moves the pickers after it down a slot, so none steps another column.
    #[test]
    fn removing_a_column_keeps_pickers_on_their_columns() {
        let mut spec = GraphSpec::default();
        spec.encoding.assign(Role::X, "a");
        spec.encoding.assign(Role::X, "b");
        let picker = |slot| ColumnSwitcher { role: Role::X, slot, choices: vec!["a".into(), "b".into()] };
        spec.switchers = vec![picker(0), picker(1)];
        remove_from_shelf(&mut spec, Role::X, "a");
        assert_eq!(spec.encoding.get(Role::X), vec!["b"]);
        assert_eq!(spec.switchers.len(), 1);
        assert_eq!(spec.switchers[0].slot, 0, "b's picker follows it to slot 0");
    }

    #[test]
    fn facet_drops_wrap_first_then_split() {
        let mut plan = EncodingPlan::default();
        assert_eq!(facet_role(&plan), Role::Wrap);
        plan.wrap = Some("a".into());
        assert_eq!(facet_role(&plan), Role::GroupY);
        let plan = EncodingPlan { group_y: Some("b".into()), ..EncodingPlan::default() };
        assert_eq!(facet_role(&plan), Role::GroupX);
        let plan = EncodingPlan { group_x: Some("b".into()), ..EncodingPlan::default() };
        assert_eq!(facet_role(&plan), Role::GroupY);
    }

    #[test]
    fn every_shelf_has_a_place() {
        let mut all: Vec<Role> = vec![Role::X, Role::Y, Role::Color];
        all.extend(FACETS);
        all.extend(MORE);
        for role in Role::ALL {
            assert_eq!(all.iter().filter(|r| **r == role).count(), 1, "{role:?}");
        }
    }
}

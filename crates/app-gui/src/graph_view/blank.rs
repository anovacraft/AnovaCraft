//! The blank plot area of a new, empty graph: a canvas with a small
//! drawing of a graph, a line on how to start, a Choose variables… button
//! and three drop targets (X, Y, Color / Facets), with a drop strip for
//! the vertical axis on its left and one for the horizontal axis below it.
//! Dragging a column over the area lights the strips and targets; letting
//! go on a strip or target assigns the column there, anywhere else on the
//! canvas to the horizontal axis, and the graph is drawn at once.

use eframe::egui::{self, RichText};
use stat_data::DataTable;
use stat_viz::{GraphSpec, Role};

use super::{ColumnDrag, GraphView, drop_zones, shelves};
use crate::icons::{self, Icon};
use crate::theme;

/// Height of the blank plot area (as tall as a one-panel graph).
const BLANK_HEIGHT: f32 = 360.0;
/// Depth of the drop strips beside and below the canvas.
const STRIP: f32 = 28.0;
/// Gap between a strip and the canvas.
const GAP: f32 = 8.0;

/// Accessible name of the blank plot area (GUI tests find it by this).
pub(super) const BLANK_PLOT_LABEL: &str = "Empty plot: drop a column here";
/// The heading in the middle of the blank plot area.
pub(super) const HEADING: &str = "Drag and drop variables to start plotting";
/// Label of the button choosing the axes from lists.
pub(super) const CHOOSE_LABEL: &str = "Choose variables…";
/// Words on the vertical axis's strip.
pub(super) const Y_STRIP: &str = "Drag column here for the vertical axis (Y)";
/// Words on the horizontal axis's strip.
pub(super) const X_STRIP: &str = "Drag column here for the horizontal axis (X)";

/// The drop targets under the button: role and words.
const TARGETS: [(Role, &str); 3] =
    [(Role::X, "Drop for X"), (Role::Y, "Drop for Y"), (Role::Color, "Drop for Color / Facets")];

/// Where everything sits in the blank area.
struct Places {
    canvas: egui::Rect,
    left: egui::Rect,
    bottom: egui::Rect,
    drawing: egui::Rect,
    heading_y: f32,
    note_y: f32,
    button: egui::Rect,
    targets: Vec<(Role, egui::Rect)>,
}

/// Lay the blank area `rect` out.
fn places(ui: &egui::Ui, rect: egui::Rect) -> Places {
    let left = egui::Rect::from_min_max(rect.left_top(), egui::pos2(rect.left() + STRIP, rect.bottom() - STRIP - GAP));
    let canvas = egui::Rect::from_min_max(
        egui::pos2(left.right() + GAP, rect.top()),
        egui::pos2(rect.right(), rect.bottom() - STRIP - GAP),
    );
    let bottom = egui::Rect::from_min_max(egui::pos2(canvas.left(), rect.bottom() - STRIP), rect.right_bottom());
    // The content block, centred in the canvas: drawing, heading, note,
    // button, targets.
    let block = 120.0 + 14.0 + 22.0 + 6.0 + 18.0 + 16.0 + 30.0 + 14.0 + 22.0;
    let top = canvas.center().y - block / 2.0;
    let drawing = egui::Rect::from_center_size(egui::pos2(canvas.center().x, top + 60.0), egui::vec2(180.0, 120.0));
    let heading_y = drawing.bottom() + 14.0;
    let note_y = heading_y + 28.0;
    let button = egui::Rect::from_center_size(egui::pos2(canvas.center().x, note_y + 34.0 + 15.0), egui::vec2(150.0, 30.0));
    let font = egui::FontId::proportional(11.5);
    let widths: Vec<f32> =
        TARGETS.iter().map(|(_, t)| ui.painter().layout_no_wrap((*t).to_owned(), font.clone(), egui::Color32::WHITE).size().x + 14.0).collect();
    let total = widths.iter().sum::<f32>() + 8.0 * (TARGETS.len() - 1) as f32;
    let mut x = canvas.center().x - total / 2.0;
    let y = button.bottom() + 14.0;
    let targets = TARGETS
        .iter()
        .zip(widths)
        .map(|((role, _), w)| {
            let r = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, 22.0));
            x += w + 8.0;
            (*role, r)
        })
        .collect();
    Places { canvas, left, bottom, drawing, heading_y, note_y, button, targets }
}

/// The zone under `pos`: the strips, the targets, else the canvas (the
/// horizontal axis).
fn zone_at(p: &Places, pos: egui::Pos2) -> Option<Role> {
    if p.left.contains(pos) {
        return Some(Role::Y);
    }
    if p.bottom.contains(pos) {
        return Some(Role::X);
    }
    if let Some((role, _)) = p.targets.iter().find(|(_, r)| r.expand(3.0).contains(pos)) {
        return Some(*role);
    }
    p.canvas.contains(pos).then_some(Role::X)
}

/// Draw the blank plot area and apply a column dropped on it or chosen
/// from its lists.
pub(super) fn blank_plot(ui: &mut egui::Ui, spec: &mut GraphSpec, view: &mut GraphView, table: &DataTable, id: u64) {
    ui.add_space(6.0);
    let size = view.canvas.size.full(ui, BLANK_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    view.targets.push(rect);
    let p = places(ui, rect);
    let canvas_response = ui.interact(p.canvas, ui.id().with(("blank_canvas", id)), egui::Sense::hover());
    canvas_response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, BLANK_PLOT_LABEL));
    let _ = response;
    let drag = egui::DragAndDrop::payload::<ColumnDrag>(ui.ctx());
    let pos = ui.ctx().pointer_latest_pos().filter(|q| ui.clip_rect().contains(*q));
    let hovered = drag.as_ref().and(pos).and_then(|q| zone_at(&p, q));
    if ui.is_rect_visible(rect) {
        paint(ui, &p, drag.is_some(), hovered, pos);
    }
    // The button, over the canvas.
    let mut chosen: Option<Choice> = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(p.button), |ui| {
        ui.centered_and_justified(|ui| {
            chosen = choose_menu(ui, spec, table, id);
        });
    });
    if let Some(c) = chosen {
        for (role, name) in [(Role::X, c.x), (Role::Y, c.y), (Role::Color, c.color)] {
            if let Some(name) = name {
                spec.encoding.assign(role, &name);
            }
        }
    }
    if let (Some(drag), Some(role), Some(q)) = (drag, hovered, pos) {
        // Name what letting go does, beside the pointer's zone.
        let (label, _) = shelves::shelf(role);
        let text = format!("{label}: {}", drag.name);
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new(("graph_blank_tag", id))));
        let galley = painter.layout_no_wrap(text, egui::FontId::proportional(13.0), ui.visuals().strong_text_color());
        let at = q + egui::vec2(14.0, 12.0);
        let back = egui::Rect::from_min_size(at, galley.size()).expand2(egui::vec2(6.0, 3.0));
        painter.rect(back, 4.0, ui.visuals().panel_fill, egui::Stroke::new(1.5_f32, theme::DIVIDER_ACTIVE), egui::StrokeKind::Outside);
        painter.galley(at, galley, ui.visuals().strong_text_color());
        if ui.input(|i| i.pointer.any_released()) {
            if let Some(drag) = egui::DragAndDrop::take_payload::<ColumnDrag>(ui.ctx()) {
                drop_zones::apply_drop(&mut spec.encoding, role, &drag, id);
            }
        } else {
            ui.ctx().request_repaint();
        }
    }
}

/// The canvas, its drawing and words, the strips and the targets.
fn paint(ui: &egui::Ui, p: &Places, dragging: bool, hovered: Option<Role>, pos: Option<egui::Pos2>) {
    let pal = theme::plot_palette(ui);
    let chrome = theme::Chrome::of(ui);
    let painter = ui.painter();
    let on_canvas = hovered.is_some()
        && pos.is_some_and(|q| p.canvas.contains(q) && !p.targets.iter().any(|(_, r)| r.expand(3.0).contains(q)));
    let canvas_stroke = if on_canvas {
        egui::Stroke::new(2.0_f32, chrome.accent)
    } else {
        egui::Stroke::new(1.0_f32, pal.container_border)
    };
    painter.rect(p.canvas, theme::PLOT_RADIUS, pal.plot_bg, canvas_stroke, egui::StrokeKind::Inside);
    if on_canvas {
        painter.rect_filled(p.canvas.shrink(2.0), theme::PLOT_RADIUS, chrome.accent_tint.gamma_multiply(0.35));
    }
    drawing(painter, p.drawing, &pal);
    let scale = theme::text_scale(ui);
    let heading = painter.layout_no_wrap(HEADING.to_owned(), theme::strong_font(ui, 16.0 * scale), chrome.text);
    painter.galley(egui::pos2(p.canvas.center().x - heading.size().x / 2.0, p.heading_y), heading, chrome.text);
    let note = painter.layout(
        "Drop columns from your Variables list onto the axes, the plot area or the shelves above.".to_owned(),
        egui::FontId::proportional(12.5 * scale),
        chrome.secondary,
        (p.canvas.width() - 40.0).max(120.0),
    );
    painter.galley(egui::pos2(p.canvas.center().x - note.size().x / 2.0, p.note_y), note, chrome.secondary);
    for ((role, rect), (_, words)) in p.targets.iter().zip(TARGETS) {
        let on = hovered == Some(*role) && pos.is_some_and(|q| rect.expand(3.0).contains(q));
        let (fill, stroke) = if on {
            (chrome.accent_tint, egui::Stroke::new(1.5_f32, chrome.accent))
        } else if dragging {
            (chrome.control, egui::Stroke::new(1.0_f32, chrome.accent))
        } else {
            (chrome.control, egui::Stroke::new(1.0_f32, chrome.control_edge))
        };
        painter.rect(*rect, 4.0, fill, stroke, egui::StrokeKind::Inside);
        let galley = painter.layout_no_wrap(words.to_owned(), egui::FontId::proportional(11.5), chrome.secondary);
        painter.galley(rect.center() - galley.size() / 2.0, galley, chrome.secondary);
    }
    for (role, strip, words) in [(Role::Y, p.left, Y_STRIP), (Role::X, p.bottom, X_STRIP)] {
        let on = hovered == Some(role) && pos.is_some_and(|q| strip.contains(q));
        if on {
            painter.rect_filled(strip, 6.0, chrome.accent_tint);
        } else if dragging {
            painter.rect_filled(strip, 6.0, chrome.accent_tint.gamma_multiply(0.4));
        }
        let color = if dragging { chrome.accent } else { chrome.control_edge };
        super::shelves::dashed_outline(painter, strip.shrink(0.5), egui::Stroke::new(if on { 1.5_f32 } else { 1.0 }, color));
        let ink = if on { chrome.accent_ink } else { chrome.secondary };
        let galley = painter.layout_no_wrap(words.to_owned(), egui::FontId::proportional(12.0 * scale), ink);
        let (w, h) = (galley.size().x, galley.size().y);
        let icon = 13.0;
        if role == Role::X {
            let start = strip.center().x - (w + icon + 6.0) / 2.0;
            let icon_rect = egui::Rect::from_center_size(egui::pos2(start + icon / 2.0, strip.center().y), egui::vec2(icon, icon));
            icons::paint(ui, Icon::ArrowDown, icon_rect, ink);
            painter.galley(egui::pos2(start + icon + 6.0, strip.center().y - h / 2.0), galley, ink);
        } else {
            // Read from bottom to top, the arrow at its foot pointing in.
            let length = w + icon + 6.0;
            let foot = strip.center().y + length / 2.0;
            let icon_rect = egui::Rect::from_center_size(egui::pos2(strip.center().x, foot - icon / 2.0), egui::vec2(icon, icon));
            icons::paint(ui, Icon::ArrowLeft, icon_rect, ink);
            let at = egui::pos2(strip.center().x - h / 2.0, foot - icon - 6.0);
            painter.add(egui::epaint::TextShape::new(at, galley, ink).with_angle(-std::f32::consts::FRAC_PI_2));
        }
    }
}

/// A small drawing of a graph: rules, points with a curve through them on
/// the left, box plots on the right.
fn drawing(painter: &egui::Painter, r: egui::Rect, pal: &theme::PlotPalette) {
    let ink = pal.axis_spine;
    let soft = pal.grid_major;
    let at = |x: f32, y: f32| egui::pos2(r.left() + x * r.width(), r.top() + y * r.height());
    for y in [0.2, 0.45, 0.7] {
        painter.line_segment([at(0.0, y), at(1.0, y)], egui::Stroke::new(1.0_f32, soft));
    }
    painter.line_segment([at(0.0, 0.0), at(0.0, 1.0)], egui::Stroke::new(1.2_f32, ink));
    painter.line_segment([at(0.0, 1.0), at(1.0, 1.0)], egui::Stroke::new(1.2_f32, ink));
    for (x, y) in [(0.08, 0.6), (0.13, 0.85), (0.2, 0.55), (0.24, 0.72), (0.3, 0.4), (0.36, 0.5), (0.42, 0.2), (0.46, 0.38)] {
        painter.circle_filled(at(x, y), 3.0, pal.axis_label.gamma_multiply(0.55));
    }
    let curve: Vec<egui::Pos2> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let x = 0.06 + t * 0.44;
            let y = 0.9 - 0.65 * (1.0 / (1.0 + (-(t - 0.45) * 8.0).exp()));
            at(x, y)
        })
        .collect();
    painter.add(egui::Shape::line(curve, egui::Stroke::new(1.5_f32, pal.axis_label.gamma_multiply(0.7))));
    for (x, lo, q1, q3, hi) in [(0.62, 0.55, 0.62, 0.78, 0.9), (0.76, 0.4, 0.5, 0.68, 0.82), (0.9, 0.05, 0.18, 0.42, 0.55)] {
        let w = 0.04;
        let stroke = egui::Stroke::new(1.2_f32, pal.axis_label.gamma_multiply(0.7));
        painter.line_segment([at(x, lo), at(x, q1)], stroke);
        painter.line_segment([at(x, q3), at(x, hi)], stroke);
        painter.line_segment([at(x - w / 2.0, lo), at(x + w / 2.0, lo)], stroke);
        painter.line_segment([at(x - w / 2.0, hi), at(x + w / 2.0, hi)], stroke);
        let bx = egui::Rect::from_min_max(at(x - w, q1), at(x + w, q3));
        painter.rect(bx, 2.0, pal.plot_bg, stroke, egui::StrokeKind::Inside);
        let mid = (q1 + q3) / 2.0;
        painter.line_segment([at(x - w, mid), at(x + w, mid)], stroke);
    }
}

/// What the Choose variables… lists picked.
#[derive(Clone, Default)]
struct Choice {
    x: Option<String>,
    y: Option<String>,
    color: Option<String>,
}

/// The Choose variables… button: a list of columns for each axis and for
/// colour, and Draw. Returns the picks when Draw is pressed.
fn choose_menu(ui: &mut egui::Ui, _spec: &GraphSpec, table: &DataTable, id: u64) -> Option<Choice> {
    let key = egui::Id::new(("graph_blank_choice", id));
    let mut choice = ui.ctx().data(|d| d.get_temp::<Choice>(key)).unwrap_or_default();
    let mut done = None;
    let chrome = theme::Chrome::of(ui);
    let button = egui::Button::new(RichText::new(CHOOSE_LABEL).color(chrome.text))
        .fill(chrome.control)
        .stroke(egui::Stroke::new(1.0_f32, chrome.control_edge))
        .corner_radius(6.0);
    let menu = crate::menus::custom_menu_button(ui, button, |ui| {
        ui.horizontal_top(|ui| {
            for (role, slot) in [(Role::X, &mut choice.x), (Role::Y, &mut choice.y), (Role::Color, &mut choice.color)] {
                ui.vertical(|ui| {
                    ui.set_width(150.0);
                    ui.add(egui::Label::new(RichText::new(shelves::shelf(role).0).color(chrome.text).font(theme::strong_font(ui, 13.0))).selectable(false));
                    egui::ScrollArea::vertical().id_salt(("graph_blank_list", role.key())).max_height(240.0).show(ui, |ui| {
                        if role == Role::Color && ui.selectable_label(slot.is_none(), "None").clicked() {
                            *slot = None;
                        }
                        for col in table.columns() {
                            let numeric = col.as_numeric().is_some();
                            let enabled = !role.needs_numeric() || numeric;
                            let on = slot.as_deref() == Some(col.name.as_str());
                            let r = ui.add_enabled(enabled, egui::SelectableLabel::new(on, &col.name));
                            r.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::SelectableLabel,
                                    enabled,
                                    on,
                                    format!("{} for {}", col.name, shelves::shelf(role).0),
                                )
                            });
                            if r.clicked() {
                                *slot = if on { None } else { Some(col.name.clone()) };
                            }
                        }
                        crate::dialog_kit::overflow_cues(ui);
                    });
                });
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let ready = choice.x.is_some() || choice.y.is_some();
            if ui.add_enabled(ready, theme::primary_button(ui, "Draw")).clicked() {
                done = Some(choice.clone());
                choice = Choice::default();
                ui.close_menu();
            }
            ui.label(RichText::new("Pick a column for either axis or both.").weak().small());
        });
    });
    menu.response.on_hover_text("Pick the columns for the axes and colour from lists");
    ui.ctx().data_mut(|d| d.insert_temp(key, choice));
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_targets_and_canvas_take_drops() {
        let ctx = egui::Context::default();
        let mut zones = Vec::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 360.0));
                let p = places(ui, rect);
                zones.push(zone_at(&p, egui::pos2(10.0, 150.0)));
                zones.push(zone_at(&p, egui::pos2(400.0, 350.0)));
                zones.push(zone_at(&p, egui::pos2(100.0, 40.0)));
                for (role, r) in &p.targets {
                    assert_eq!(zone_at(&p, r.center()), Some(*role));
                }
                zones.push(zone_at(&p, egui::pos2(900.0, 40.0)));
            });
        });
        assert_eq!(zones, [Some(Role::Y), Some(Role::X), Some(Role::X), None]);
    }
}

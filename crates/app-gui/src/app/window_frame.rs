//! The main window's frame: where its title bar, window buttons and menus
//! go on each system.
//!
//! On every system the menus are in a row under the title bar, the
//! analyses gathered under Analyze (as on the iPad):
//!
//! - macOS ([`WindowFrame::Unified`]): the title bar is transparent and the
//!   app draws the window's title in it, to the right of the close,
//!   minimise and zoom buttons; it moves the window. With the setting that
//!   puts the menus in the system menu bar ([`super::menu_bar`]), the
//!   window's content runs up under the title bar instead, so the window
//!   buttons sit at the top of the sidebar and the toolbar beside them
//!   moves the window.
//! - Windows ([`WindowFrame::Drawn`]): the app draws the title bar itself,
//!   with its mark and the window's title at the left and minimise,
//!   maximise and close at the right; dragging its empty part moves the
//!   window, and the window's edges resize it.
//! - Elsewhere ([`WindowFrame::System`]): the system's title bar.
//!
//! Below the menu row the window is the same on every system.

use super::*;
use crate::icons::{self, Icon};

/// Height of the macOS title bar the window buttons sit in, kept clear at
/// the top of the sidebar.
pub(super) const MAC_TITLE_BAR: f32 = 32.0;

/// Room kept at the left of the macOS title bar for the close, minimise
/// and zoom buttons.
pub(super) const MAC_WINDOW_BUTTONS: f32 = 88.0;

/// Height of the title bar drawn on Windows.
pub(super) const TITLE_BAR_HEIGHT: f32 = 36.0;

/// Width of each of its window buttons.
const CAPTION_BUTTON_WIDTH: f32 = 46.0;

/// Width of the band along the window's edges that resizes it (Windows).
/// Thin, because the band lies over whatever is drawn at the window's edge:
/// a scroll bar at the right edge is 8 points wide and the Close button
/// reaches the top right corner, and a press in the band resizes the window
/// instead of reaching them.
const RESIZE_EDGE: f32 = 3.0;

/// How the main window's title bar and menus are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WindowFrame {
    /// The system's title bar, with the menus in a row under it.
    System,
    /// macOS: a transparent title bar, holding the menus drawn by the app
    /// (or, with the menus in the system menu bar, the content running up
    /// under it).
    Unified,
    /// Windows: a title bar drawn by the app, holding the menus and the
    /// window buttons.
    Drawn,
}

impl WindowFrame {
    /// The frame this system's windows have.
    pub(crate) fn for_this_system() -> Self {
        if cfg!(target_os = "macos") {
            Self::Unified
        } else if cfg!(target_os = "windows") {
            Self::Drawn
        } else {
            Self::System
        }
    }

    /// `viewport` with the system's title bar arranged for this frame.
    pub(crate) fn viewport(self, viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
        match self {
            Self::System => viewport,
            Self::Unified => viewport.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false),
            Self::Drawn => viewport.with_decorations(false),
        }
    }
}

/// A window button of the drawn title bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl Caption {
    fn label(self) -> &'static str {
        match self {
            Self::Minimize => "Minimize",
            Self::Maximize => "Maximize",
            Self::Restore => "Restore",
            Self::Close => "Close",
        }
    }
}

/// Register `rect` as a strip that moves the window. Call it before the
/// strip's controls are added, so they stay on top and keep their clicks.
pub(super) fn drag_strip(ui: &egui::Ui, rect: egui::Rect, id: impl std::hash::Hash) -> egui::Response {
    ui.interact(rect, egui::Id::new(("window_drag", id)), egui::Sense::click_and_drag())
}

/// After the strip's controls (at `controls`): a drag that began on the
/// strip's empty part moves the window, and a double click there zooms
/// (maximizes) it or puts it back.
pub(super) fn move_or_zoom(ctx: &egui::Context, strip: &egui::Response, controls: &[egui::Rect]) {
    let on_control = ctx.input(|i| i.pointer.press_origin()).is_some_and(|p| controls.iter().any(|r| r.contains(p)));
    if on_control {
        return;
    }
    if strip.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if strip.double_clicked() {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }
}

/// The window's title in a title bar the app draws: quiet, on one line,
/// cut short with … when the bar is too narrow. It takes no clicks, so a
/// drag on it moves the window.
fn window_title(ui: &mut egui::Ui, title: &str) {
    let ink = theme::Chrome::of(ui).secondary;
    let text = egui::RichText::new(title).color(ink).strong();
    ui.add(egui::Label::new(text).truncate().selectable(false));
}

/// A window button `TITLE_BAR_HEIGHT` tall: a quiet fill under the pointer
/// (red behind a white cross for Close), and its glyph drawn as lines.
fn caption_button(ui: &mut egui::Ui, caption: Caption) -> egui::Response {
    let size = egui::vec2(CAPTION_BUTTON_WIDTH, ui.available_height());
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, caption.label()));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let c = theme::Chrome::of(ui);
    let pressed = response.is_pointer_button_down_on();
    let (fill, ink) = match (caption, response.hovered() || pressed) {
        (Caption::Close, true) => (c.close_hover.gamma_multiply(if pressed { 0.85 } else { 1.0 }), egui::Color32::WHITE),
        (_, true) => (if pressed { c.control_pressed } else { c.control_hover }, c.text),
        (_, false) => (egui::Color32::TRANSPARENT, c.text),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, fill);
    let stroke = egui::Stroke::new(1.0_f32, ink);
    // Glyphs 10 points across, on whole pixels so the lines stay crisp.
    let center = egui::emath::GuiRounding::round_to_pixel_center(rect.center(), painter.pixels_per_point());
    let half = 5.0;
    let square = |at: egui::Pos2, side: f32| egui::Rect::from_min_size(at, egui::vec2(side, side));
    match caption {
        Caption::Minimize => {
            painter.line_segment([center - egui::vec2(half, 0.0), center + egui::vec2(half, 0.0)], stroke);
        }
        Caption::Maximize => {
            let r = egui::Rect::from_center_size(center, egui::vec2(2.0 * half, 2.0 * half));
            painter.rect_stroke(r, 1.0, stroke, egui::StrokeKind::Middle);
        }
        Caption::Restore => {
            // A window in front of another, up and to the right.
            let front = square(center + egui::vec2(-half, -half + 2.0), 2.0 * half - 2.0);
            painter.rect_stroke(front, 1.0, stroke, egui::StrokeKind::Middle);
            let behind = [
                egui::pos2(front.left() + 2.0, front.top() - 2.0),
                egui::pos2(front.right() + 2.0, front.top() - 2.0),
                egui::pos2(front.right() + 2.0, front.bottom() - 2.0),
            ];
            painter.add(egui::Shape::line(behind.to_vec(), stroke));
        }
        Caption::Close => {
            let d = egui::vec2(half, half);
            painter.line_segment([center - d, center + d], stroke);
            painter.line_segment([center + egui::vec2(-half, half), center + egui::vec2(half, -half)], stroke);
        }
    }
    response
}

/// The bands along the window's edges and corners that resize it, with
/// the direction each resizes in and its pointer.
fn resize_zones(window: egui::Rect) -> [(egui::ResizeDirection, egui::Rect, egui::CursorIcon); 8] {
    use egui::{CursorIcon as C, ResizeDirection as D};
    let (e, corner) = (RESIZE_EDGE, 2.0 * RESIZE_EDGE);
    let (l, r, t, b) = (window.left(), window.right(), window.top(), window.bottom());
    let rect = |x0, y0, x1, y1| egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1));
    [
        (D::NorthWest, rect(l, t, l + corner, t + corner), C::ResizeNorthWest),
        (D::NorthEast, rect(r - corner, t, r, t + corner), C::ResizeNorthEast),
        (D::SouthWest, rect(l, b - corner, l + corner, b), C::ResizeSouthWest),
        (D::SouthEast, rect(r - corner, b - corner, r, b), C::ResizeSouthEast),
        (D::North, rect(l + corner, t, r - corner, t + e), C::ResizeNorth),
        (D::South, rect(l + corner, b - e, r - corner, b), C::ResizeSouth),
        (D::West, rect(l, t + corner, l + e, b - corner), C::ResizeWest),
        (D::East, rect(r - e, t + corner, r, b - corner), C::ResizeEast),
    ]
}

impl StatsApp {
    /// Whether the window's content runs under a transparent macOS title
    /// bar now (not in full screen, where the title bar slides away).
    pub(super) fn under_title_bar(&self, ctx: &egui::Context) -> bool {
        self.window_frame == WindowFrame::Unified
            && self.menu.is_native()
            && !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
    }

    /// The top of the sidebar under a macOS title bar: clear space for the
    /// window buttons, which moves the window like the title bar would.
    pub(super) fn sidebar_title_strip(&self, ui: &egui::Ui, frame_margin: egui::Margin) {
        let inner = ui.max_rect();
        let top = inner.top() - f32::from(frame_margin.top);
        let strip = egui::Rect::from_min_max(
            egui::pos2(inner.left() - f32::from(frame_margin.left), top),
            egui::pos2(inner.right() + f32::from(frame_margin.right), top + MAC_TITLE_BAR),
        );
        let response = drag_strip(ui, strip, "sidebar");
        move_or_zoom(ui.ctx(), &response, &[]);
    }

    /// Under a macOS title bar with no toolbar to stand in for it (the start
    /// page, a dashboard): a quiet strip that moves the window.
    pub(super) fn title_strip(&self, ctx: &egui::Context) {
        let frame = egui::Frame::NONE.fill(ctx.style().visuals.panel_fill);
        egui::TopBottomPanel::top("title_strip")
            .frame(frame)
            .exact_height(MAC_TITLE_BAR)
            .show_separator_line(false)
            .resizable(false)
            .show(ctx, |ui| {
                let response = drag_strip(ui, ui.max_rect(), "strip");
                move_or_zoom(ctx, &response, &[]);
            });
    }

    /// The title bar drawn on Windows: the app's mark and the window's
    /// title at the left, the window buttons at the right, the rest moving
    /// the window; the menus in a row under it, as on every system.
    pub(super) fn title_bar(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let c = theme::Chrome::of_ctx(ctx);
        let margin = egui::Margin { left: 12, ..egui::Margin::ZERO };
        let frame = egui::Frame::NONE.fill(ctx.style().visuals.panel_fill).inner_margin(margin);
        egui::TopBottomPanel::top("title_bar")
            .frame(frame)
            .exact_height(TITLE_BAR_HEIGHT)
            .show_separator_line(false)
            .resizable(false)
            .show(ctx, |ui| {
                let bar = ui.max_rect() + margin;
                let strip = drag_strip(ui, bar, "title_bar");
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                let mut controls = Vec::new();
                let mut clicked = None;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let middle = if maximized { Caption::Restore } else { Caption::Maximize };
                    for caption in [Caption::Close, middle, Caption::Minimize] {
                        let response = caption_button(ui, caption);
                        controls.push(response.rect);
                        if response.clicked() {
                            clicked = Some(caption);
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        icons::show(ui, Icon::ChartLine, 16.0, c.accent);
                        ui.add_space(10.0);
                        window_title(ui, &self.title);
                    });
                });
                move_or_zoom(ctx, &strip, &controls);
                match clicked {
                    Some(Caption::Minimize) => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                    Some(Caption::Maximize) => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true)),
                    Some(Caption::Restore) => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false)),
                    // As the system's close button does: the app asks about
                    // unsaved work before it goes.
                    Some(Caption::Close) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    None => {}
                }
            });
        self.menu_bar(ctx, actions);
    }

    /// The macOS title bar, drawn by the app in the transparent one: room
    /// for the close, minimise and zoom buttons at the left, then the
    /// window's title; it moves the window, and a double click zooms it.
    /// The menus are in a row under it, as on every system. In full screen
    /// the title bar slides away with the window buttons, leaving the menus
    /// at the top.
    pub(super) fn mac_title_bar(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if !fullscreen {
            let margin = egui::Margin { left: MAC_WINDOW_BUTTONS as i8, ..egui::Margin::ZERO };
            let frame = egui::Frame::NONE.fill(ctx.style().visuals.panel_fill).inner_margin(margin);
            egui::TopBottomPanel::top("mac_title_bar")
                .frame(frame)
                .exact_height(MAC_TITLE_BAR)
                .show_separator_line(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let strip = drag_strip(ui, ui.max_rect() + margin, "mac_title_bar");
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| window_title(ui, &self.title));
                    move_or_zoom(ctx, &strip, &[]);
                });
        }
        self.menu_bar(ctx, actions);
    }

    /// Windows: the window's edges resize it (it has no system frame to
    /// grab), and a hairline marks its edge; neither while it is maximized.
    pub(super) fn window_edges(&self, ctx: &egui::Context) {
        let (maximized, fullscreen) =
            ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
        if maximized || fullscreen {
            return;
        }
        let window = ctx.screen_rect();
        let outline = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("window_outline"));
        let edge = theme::Chrome::of_ctx(ctx).control_edge;
        ctx.layer_painter(outline).rect_stroke(window, 0.0, egui::Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
        for (direction, zone, cursor) in resize_zones(window) {
            egui::Area::new(egui::Id::new(("resize_edge", format!("{direction:?}"))))
                .order(egui::Order::Foreground)
                .fixed_pos(zone.min)
                .constrain(false)
                .show(ctx, |ui| {
                    let (_, response) = ui.allocate_exact_size(zone.size(), egui::Sense::drag());
                    if response.hovered() || response.is_pointer_button_down_on() {
                        ctx.set_cursor_icon(cursor);
                    }
                    if response.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed()) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                    }
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resize_zones_ring_the_window_without_overlapping() {
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0));
        let zones = resize_zones(window);
        for (i, (_, a, _)) in zones.iter().enumerate() {
            assert!(window.contains_rect(*a), "{a:?} inside the window");
            for (_, b, _) in &zones[i + 1..] {
                assert!(!a.intersects(*b) || a.intersect(*b).area() == 0.0, "{a:?} and {b:?} overlap");
            }
        }
        // The bands leave most of a scroll bar at the right edge (8 points
        // wide) and of the Close button in the top right corner to them.
        let scroll_bar = egui::pos2(window.right() - 4.5, window.center().y);
        let close = egui::pos2(window.right() - 0.5 * CAPTION_BUTTON_WIDTH, window.top() + 0.5 * TITLE_BAR_HEIGHT);
        let close_corner = egui::pos2(window.right() - 7.0, window.top() + 7.0);
        for p in [scroll_bar, close, close_corner] {
            assert!(zones.iter().all(|(_, z, _)| !z.contains(p)), "{p:?} is not in a resize band");
        }
        // The middle of the window resizes nothing.
        assert!(zones.iter().all(|(_, z, _)| !z.contains(window.center())));
    }
}

//! Dialog windows. On desktop systems a dialog is a native window of its
//! own, with the system's title bar, so it can be moved anywhere on the
//! screen, outside the app's window too; where a system has no separate
//! windows (the web, the iPad) and in the GUI tests it is drawn inside the
//! window it was asked for from ([`crate::dialog_kit::WindowExt`]); in the
//! touch layout (the iPad) it opens in the middle as a sheet.
//!
//! A native dialog window
//!
//! - opens centred over the app's window, or where it was left when it was
//!   last open in this session;
//! - without a size of its own, fits its contents: its height follows them
//!   as they grow or shrink (the user can still drag its edges), and it
//!   widens for contents wider than it;
//! - stays in front of the app's other windows on macOS (a floating panel,
//!   hidden while another app is active);
//! - closes with its close button, or ⌘W (Ctrl+W) when it has one;
//! - takes columns dragged from the sidebar's variable list, which egui
//!   cannot carry between native windows itself ([`forward_drop`]).

use eframe::egui::{self, Id};

use crate::dialog_kit::WindowExt as _;
use crate::report_view::ColumnDrag;

/// A dialog's window, built like [`egui::Window`]: native where the system
/// has separate windows, drawn inside the app's window otherwise.
pub struct DialogWindow<'o> {
    spec: Spec,
    open: Option<&'o mut bool>,
}

/// What a dialog window is, apart from its open flag.
#[derive(Clone)]
struct Spec {
    title: String,
    id: Id,
    default_size: Option<egui::Vec2>,
    default_width: Option<f32>,
    min_width: Option<f32>,
    resizable: bool,
    collapsible: bool,
    centred: bool,
    /// The contents scroll themselves in a narrow window (see
    /// [`DialogWindow::scrolls_itself`]).
    scrolls_itself: bool,
}

/// A dialog window shown this frame.
pub struct Shown<R> {
    /// What the contents returned (`None` while folded, drawn inside).
    pub inner: Option<R>,
    /// The window's rectangle, in the coordinates of the window it is drawn
    /// in (its own when native).
    pub rect: egui::Rect,
    /// Whether it is a native window of its own.
    pub native: bool,
    /// Whether it is the window in front: the focused native window, or the
    /// top window drawn inside.
    pub in_front: bool,
}

impl<'o> DialogWindow<'o> {
    /// A window titled `title`; its place and size are remembered under the
    /// title (or [`DialogWindow::id`]).
    pub fn new(title: impl Into<String>) -> Self {
        let title = title.into();
        let spec = Spec {
            id: Id::new(title.as_str()),
            title,
            default_size: None,
            default_width: None,
            min_width: None,
            resizable: true,
            collapsible: false,
            centred: false,
            scrolls_itself: false,
        };
        Self { spec, open: None }
    }

    /// Remember the window under `id` instead of its title.
    #[must_use]
    pub fn id(mut self, id: Id) -> Self {
        self.spec.id = id;
        self
    }

    /// A close button, which sets `open` to false (as does ⌘W in a native
    /// window). Without one the window answers through its own buttons.
    #[must_use]
    pub fn open(mut self, open: &'o mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The size it first opens at; without one, a native window fits its
    /// contents.
    #[must_use]
    pub fn default_size(mut self, size: impl Into<egui::Vec2>) -> Self {
        self.spec.default_size = Some(size.into());
        self
    }

    /// The width it first opens at.
    #[must_use]
    pub fn default_width(mut self, width: f32) -> Self {
        self.spec.default_width = Some(width);
        self
    }

    /// The narrowest it can be made.
    #[must_use]
    pub fn min_width(mut self, width: f32) -> Self {
        self.spec.min_width = Some(width);
        self
    }

    /// Whether its edges can be dragged (drawn inside; native windows can
    /// always be resized).
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.spec.resizable = resizable;
        self
    }

    /// Whether it folds to its title bar (drawn inside only).
    #[must_use]
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.spec.collapsible = collapsible;
        self
    }

    /// Drawn inside: open centred in the window (native windows always open
    /// centred over the app's window).
    #[must_use]
    pub fn centred(mut self) -> Self {
        self.spec.centred = true;
        self
    }

    /// The contents keep to a narrow window themselves (the analysis dialogs
    /// scroll their options above a fixed row of buttons), so the window
    /// does not scroll them sideways as a whole.
    #[must_use]
    pub fn scrolls_itself(mut self) -> Self {
        self.spec.scrolls_itself = true;
        self
    }

    /// Show the window with `add_contents` in it, unless it was closed.
    ///
    /// `add_contents` can run more than once in a frame: egui repeats a
    /// window's pass when its layout changed (a discarded pass), and the
    /// repeat must draw the contents again, or the control being typed in
    /// loses the keyboard.
    pub fn show<R>(self, ctx: &egui::Context, add_contents: impl FnMut(&mut egui::Ui) -> R) -> Option<Shown<R>> {
        let Self { spec, open } = self;
        if open.as_deref() == Some(&false) {
            return None;
        }
        if native_windows(ctx) {
            show_native(&spec, open, ctx, add_contents)
        } else {
            show_drawn(&spec, open, ctx, add_contents)
        }
    }
}

/// Draw the window inside the window `ctx` is drawing, in the window look.
fn show_drawn<R>(
    spec: &Spec,
    open: Option<&mut bool>,
    ctx: &egui::Context,
    mut add_contents: impl FnMut(&mut egui::Ui) -> R,
) -> Option<Shown<R>> {
    let closable = open.is_some();
    // The touch layout (iPad) shows each dialog as a sheet: in the middle of
    // the window, kept inside it, and never folded to its title bar, which
    // it draws itself with a close button a finger can hit (egui's is the
    // size of a check box).
    let touch = crate::theme::is_touch(ctx);
    let (open, touch_open) = if touch { (None, open) } else { (open, None) };
    if touch_open.as_deref() == Some(&false) {
        return None;
    }
    let mut window = egui::Window::new(spec.title.as_str())
        .id(spec.id)
        .collapsible(spec.collapsible && !touch)
        .title_bar(!touch)
        .resizable(spec.resizable);
    if let Some(open) = open {
        window = window.open(open);
    }
    // Sheets grow with the touch layout's larger text, so their rows fit.
    let grow = if touch { crate::theme::TOUCH_TEXT_SCALE } else { 1.0 };
    if let Some(size) = spec.default_size {
        window = window.default_size(size * grow);
    }
    if let Some(width) = spec.default_width {
        window = window.default_width(width * grow);
    }
    if let Some(width) = spec.min_width {
        window = window.min_width(width * grow);
    }
    // Sheets have room around their rows, as the iPad's own sheets do, but
    // never run past the window's edges (an iPad app a third of the screen wide).
    if touch {
        let screen = ctx.screen_rect().width();
        let floor = crate::theme::TOUCH_SHEET_MIN_WIDTH.min(screen * 0.9);
        window = window
            .min_width(spec.min_width.map_or(floor, |w| (w * grow).max(floor)).min(screen - 16.0))
            .max_width(screen - 16.0);
    }
    if spec.centred || touch {
        window = window.pivot(egui::Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).constrain(true);
    }
    // In a window narrower than a sheet's rows (an iPad app a third of the
    // screen wide), the sheet keeps to the window and its rows scroll sideways.
    let narrow = touch && ctx.screen_rect().width() < crate::app::COMPACT_WIDTH && !spec.scrolls_itself;
    let mut close = false;
    let add_contents = |ui: &mut egui::Ui| {
        if touch {
            close = touch_title_bar(ui, &spec.title, closable);
        }
        if narrow {
            egui::ScrollArea::horizontal().id_salt("sheet_rows").show(ui, |ui| add_contents(ui)).inner
        } else {
            add_contents(ui)
        }
    };
    let shown = if closable { window.show_dialog(ctx, add_contents) } else { window.show_prompt(ctx, add_contents) };
    if close && let Some(open) = touch_open {
        *open = false;
    }
    let shown = shown?;
    let layer = shown.response.layer_id;
    let in_front = ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle)) == Some(layer);
    Some(Shown { inner: shown.inner, rect: shown.response.rect, native: false, in_front })
}

/// The title bar of a window in the touch layout, drawn as its first row:
/// the title, and (when `closable`) a close button
/// [`crate::theme::TOUCH_CONTROL_HEIGHT`] points square. The row takes no
/// drags, so dragging it moves the window. Returns whether close was pressed.
pub fn touch_title_bar(ui: &mut egui::Ui, title: &str, closable: bool) -> bool {
    let size = crate::theme::TOUCH_CONTROL_HEIGHT;
    let mut close = false;
    ui.horizontal(|ui| {
        ui.set_min_height(size);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if closable {
                close = close_button(ui, size).clicked();
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(egui::RichText::new(title).strong()).truncate());
            });
        });
    });
    ui.separator();
    close
}

/// A close button `size` points square: an × in the text colour, on the
/// control fill while pressed or hovered.
fn close_button(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Close window"));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        if response.hovered() || response.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, visuals.corner_radius, visuals.bg_fill);
        }
        let mark = egui::Rect::from_center_size(rect.center(), egui::vec2(size * 0.3, size * 0.3));
        let stroke = egui::Stroke::new(1.6_f32, visuals.fg_stroke.color);
        ui.painter().line_segment([mark.left_top(), mark.right_bottom()], stroke);
        ui.painter().line_segment([mark.right_top(), mark.left_bottom()], stroke);
    }
    response
}

/// The system window of a native dialog at `place`. A dialog that must be
/// answered with one of its own buttons (it has no open flag to clear) gets
/// no close button: the system's would be there and do nothing.
fn native_builder(spec: &Spec, place: egui::Rect, min_width: f32, closable: bool) -> egui::ViewportBuilder {
    #[allow(unused_mut)]
    let mut builder = egui::ViewportBuilder::default()
        .with_title(&spec.title)
        .with_position(place.min)
        .with_inner_size(place.size())
        .with_min_inner_size([min_width, MIN_HEIGHT])
        .with_resizable(true)
        .with_minimize_button(false)
        .with_maximize_button(false)
        .with_close_button(closable);
    #[cfg(target_os = "macos")]
    {
        // A floating panel: in front of the app's other windows (hidden
        // while another app is active, see `system_menu`).
        builder = builder.with_window_level(egui::WindowLevel::AlwaysOnTop);
    }
    builder
}

/// Show the window as a native window of its own.
fn show_native<R>(
    spec: &Spec,
    mut open: Option<&mut bool>,
    ctx: &egui::Context,
    mut add_contents: impl FnMut(&mut egui::Ui) -> R,
) -> Option<Shown<R>> {
    let viewport = viewport_id(spec.id);
    let state_id = spec.id.with("native_window");
    let mut state: NativeState = ctx.data(|d| d.get_temp(state_id)).unwrap_or_default();
    let pass = ctx.cumulative_pass_nr();
    let opened = state.last_pass.is_none_or(|last| last + 1 < pass);
    let fits = spec.default_size.is_none();
    if opened {
        state.place = first_place(ctx, spec, state.left_at);
        state.asked = None;
        state.tuned = 0;
    }
    state.last_pass = Some(pass);
    // The builder stays as the window opened: a changed builder would move it.
    let place = state.place;
    let min_width = spec.min_width.unwrap_or(MIN_WIDTH).min(place.width());
    let closable = open.is_some();
    let builder = native_builder(spec, place, min_width, closable);
    let mut close = false;
    let shown = ctx.show_viewport_immediate(viewport, builder, |ctx, class| {
        if class == egui::ViewportClass::Embedded {
            // The system gave no window after all: drawn inside.
            return show_drawn(spec, open.as_deref_mut(), ctx, &mut add_contents);
        }
        let (close_asked, focused, inner_rect, outer_rect, monitor) = ctx.input(|i| {
            let v = i.viewport();
            (v.close_requested(), v.focused.unwrap_or(false), v.inner_rect, v.outer_rect, v.monitor_size)
        });
        let close_key = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::W);
        if closable && (close_asked || ctx.input_mut(|i| i.consume_shortcut(&close_key))) {
            close = true;
        }
        if let Some(inner) = inner_rect {
            register_for_drops(ctx, viewport, inner, pass);
        }
        let style = ctx.style();
        let frame = egui::Frame::NONE.fill(style.visuals.window_fill).inner_margin(MARGIN);
        let panel = egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            // Drawn on every pass, repeated ones included (see `show`).
            let add = &mut add_contents;
            Some(if fits {
                // Room to scroll when the screen is too short for the contents.
                let out = egui::ScrollArea::vertical()
                    .id_salt("dialog_window_scroll")
                    .auto_shrink([false, true])
                    .show(ui, add);
                (out.inner, out.content_size)
            } else {
                let inner = add(ui);
                (inner, ui.min_rect().size())
            })
        });
        if let (true, Some((_, content))) = (fits, &panel.inner) {
            // Fit the contents: their height, and at least their width.
            let current = ctx.screen_rect().size();
            let most = monitor.filter(|m| m.x > 0.0 && m.y > 0.0).map_or(egui::Vec2::INFINITY, |m| m * 0.92);
            let want = egui::vec2(
                current.x.max(content.x + MARGIN.sum().x).min(most.x),
                (content.y + MARGIN.sum().y).min(most.y),
            )
            .round();
            if state.asked != Some(want) {
                state.asked = Some(want);
                if (want - current).abs().max_elem() > 0.5 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(want));
                }
            }
        }
        // A drop meant for a control that was not there is dropped.
        discard_drop(ctx, viewport);
        if let (Some(outer), Some(inner)) = (outer_rect, inner_rect) {
            state.left_at = Some(egui::Rect::from_min_size(outer.min, inner.size()));
        }
        let rect = panel.response.rect;
        panel.inner.map(|(inner, _)| Shown { inner: Some(inner), rect, native: true, in_front: focused })
    });
    #[cfg(all(target_os = "macos", not(test)))]
    if state.tuned < 3 {
        // The window exists once it has been shown: make it a panel.
        state.tuned += 1;
        crate::system_menu::hide_panels_while_inactive();
    }
    ctx.data_mut(|d| d.insert_temp(state_id, state));
    if let (true, Some(open)) = (close, open) {
        *open = false;
    }
    shown
}

/// Whether dialogs asked for in this window open as native windows of
/// their own: on systems with separate windows, when asked for from the
/// app's main window (dialogs asked for inside a window of a view's own are
/// drawn there).
pub fn native_windows(ctx: &egui::Context) -> bool {
    !ctx.embed_viewports() && ctx.viewport_id() == egui::ViewportId::ROOT
}

/// The native window of the dialog remembered under `id`.
pub fn viewport_id(id: Id) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(("dialog_window", id))
}

/// Space between a native dialog window's edge and its contents.
const MARGIN: egui::Margin = egui::Margin { left: 14, right: 14, top: 12, bottom: 12 };

/// The narrowest and shortest a native dialog window can be made.
const MIN_WIDTH: f32 = 260.0;
const MIN_HEIGHT: f32 = 120.0;

/// A native dialog window's state between frames.
#[derive(Clone, Copy)]
struct NativeState {
    /// The root window's pass in which it was last shown.
    last_pass: Option<u64>,
    /// Where it opened (screen points: outer top-left, inner size).
    place: egui::Rect,
    /// Its place when last seen, for reopening there.
    left_at: Option<egui::Rect>,
    /// The size last asked for to fit the contents.
    asked: Option<egui::Vec2>,
    /// Frames spent making it a panel (macOS).
    #[cfg_attr(any(not(target_os = "macos"), test), allow(dead_code))]
    tuned: u8,
}

impl Default for NativeState {
    fn default() -> Self {
        Self { last_pass: None, place: egui::Rect::NOTHING, left_at: None, asked: None, tuned: 0 }
    }
}

/// Where a native dialog window opens: where it was left, or centred over
/// the app's window at its default size (a fitted window starts at its
/// default width and fits its contents in the next frame).
fn first_place(ctx: &egui::Context, spec: &Spec, left_at: Option<egui::Rect>) -> egui::Rect {
    if let Some(rect) = left_at {
        return rect;
    }
    let size = spec.default_size.unwrap_or(egui::vec2(spec.default_width.unwrap_or(440.0), 360.0));
    let main = ctx.input(|i| i.viewport().inner_rect).unwrap_or_else(|| ctx.screen_rect());
    let min = main.center() - size / 2.0;
    // Its title bar below the top of the app's window.
    egui::Rect::from_min_size(egui::pos2(min.x, min.y.max(main.top() + 40.0)).round(), size)
}

/// Native dialog windows open now, with where their contents are on the
/// screen (points) and the root pass in which they were last shown.
type OpenWindows = Vec<(egui::ViewportId, egui::Rect, u64)>;

fn open_windows_id() -> Id {
    Id::new("native_dialog_windows")
}

fn register_for_drops(ctx: &egui::Context, viewport: egui::ViewportId, inner: egui::Rect, pass: u64) {
    ctx.data_mut(|d| {
        let open = d.get_temp_mut_or_default::<OpenWindows>(open_windows_id());
        open.retain(|(v, _, seen)| *v != viewport && *seen + 2 >= pass);
        open.push((viewport, inner, pass));
    });
}

/// A column dropped on a native dialog window, waiting for the control
/// under `pos` (in the window's own points).
#[derive(Clone)]
struct PendingDrop {
    viewport: egui::ViewportId,
    pos: egui::Pos2,
    name: String,
}

fn pending_drop_id() -> Id {
    Id::new("native_dialog_drop")
}

/// Carry a column dragged in this window and released over a native dialog
/// window to that window: egui keeps a drag inside the native window it
/// started in, which goes on receiving the pointer outside its edges. Call
/// before the dialogs are shown.
pub fn forward_drop(ctx: &egui::Context) {
    let Some(payload) = egui::DragAndDrop::payload::<ColumnDrag>(ctx) else { return };
    let released = ctx.input(|i| if i.pointer.any_released() { i.pointer.interact_pos() } else { None });
    let Some(pos) = released else { return };
    let origin = ctx.input(|i| i.viewport().inner_rect).map_or(egui::Pos2::ZERO, |r| r.min);
    let on_screen = origin + pos.to_vec2();
    let pass = ctx.cumulative_pass_nr_for(egui::ViewportId::ROOT);
    let open: OpenWindows = ctx.data(|d| d.get_temp(open_windows_id())).unwrap_or_default();
    let target =
        open.iter().find(|(v, rect, seen)| *v != ctx.viewport_id() && *seen + 2 >= pass && rect.contains(on_screen));
    if let Some((viewport, rect, _)) = target {
        let drop =
            PendingDrop { viewport: *viewport, pos: (on_screen - rect.min).to_pos2(), name: payload.name.clone() };
        ctx.data_mut(|d| d.insert_temp(pending_drop_id(), drop));
        // Nothing in this window, under the dialog's, takes it as well.
        egui::DragAndDrop::clear_payload(ctx);
        ctx.request_repaint_of(*viewport);
    }
}

/// The name of the column dropped on `response` from another native
/// window ([`forward_drop`]), taken so nothing else gets it.
pub fn take_forwarded_drop(response: &egui::Response) -> Option<String> {
    let ctx = &response.ctx;
    let drop = ctx.data(|d| d.get_temp::<PendingDrop>(pending_drop_id()))?;
    if drop.viewport != ctx.viewport_id() || !response.interact_rect.contains(drop.pos) {
        return None;
    }
    ctx.data_mut(|d| d.remove::<PendingDrop>(pending_drop_id()));
    Some(drop.name)
}

/// Forget a drop meant for `viewport` once its frame has passed.
fn discard_drop(ctx: &egui::Context, viewport: egui::ViewportId) {
    let mine = ctx.data(|d| d.get_temp::<PendingDrop>(pending_drop_id())).is_some_and(|p| p.viewport == viewport);
    if mine {
        ctx.data_mut(|d| d.remove::<PendingDrop>(pending_drop_id()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dialog that can only be answered with its own buttons has no
    /// system close button (it would do nothing); one with an open flag has.
    #[test]
    fn a_dialog_without_an_open_flag_has_no_close_button() {
        let window = DialogWindow::new("Save changes?");
        let place = egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(420.0, 200.0));
        assert_eq!(native_builder(&window.spec, place, 300.0, false).close_button, Some(false));
        assert_eq!(native_builder(&window.spec, place, 300.0, true).close_button, Some(true));
    }
}

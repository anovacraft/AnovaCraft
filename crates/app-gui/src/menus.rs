//! Drop-down menu buttons that toggle: clicking the button of an open menu
//! closes it, without the menu flashing back for a frame.
//!
//! egui's own menu button closes the menu when a press lands outside the
//! menu's area (the button is outside it) and then, seeing a click on the
//! button of a closed menu, reopens it on the release. This wrapper remembers
//! the open menu when a press on its button begins, and puts it back just before
//! the release is handled, so egui sees "button of the open menu clicked" and
//! closes it, never drawing it again.
//!
//! Every menu has the look of [`theme::menu_style`]. egui builds a menu's
//! panel from the context's style when the menu opens, so [`MenuLook`] sets
//! that style while a menu (with its submenus) is being built and puts the
//! page's style back after; the rows inside get their spacing in
//! [`contents`]. Open menus through this module's functions
//! ([`menu_button`], [`submenu`], [`ContextMenuExt::styled_context_menu`];
//! drop-down lists through `dialog_kit::ComboExt::show_list`), so they all
//! look alike.

use std::collections::HashSet;
use std::sync::Arc;

use eframe::egui::{self, Context, Id, InnerResponse, LayerId, Rect, Response, Style, Ui, WidgetText, menu::BarState};

use crate::theme;

/// While alive, menus opened from the context are drawn in the menu look;
/// dropping it puts back the style it found (also when a menu's contents
/// panic, so the page never keeps the menu look). Cheap: the menu style is
/// worked out once per page style and kept.
pub struct MenuLook {
    restore: Option<(Context, Arc<Style>)>,
}

impl MenuLook {
    /// Give menus opened from `ctx` the menu look until this is dropped.
    /// Inside a menu, where the look is already set, it does nothing.
    pub fn begin(ctx: &Context) -> Self {
        let before = ctx.style();
        let id = Id::new("menu_look");
        let cached = ctx.data(|d| d.get_temp::<(Arc<Style>, Arc<Style>)>(id));
        let menu = match cached {
            Some((_, menu)) if Arc::ptr_eq(&menu, &before) => return Self { restore: None },
            Some((page, menu)) if Arc::ptr_eq(&page, &before) => menu,
            _ => {
                let menu = Arc::new(theme::menu_style(&before));
                ctx.data_mut(|d| d.insert_temp(id, (before.clone(), menu.clone())));
                menu
            }
        };
        ctx.set_style(menu);
        Self { restore: Some((ctx.clone(), before)) }
    }

    /// The menu look for menus opened from `response` this frame: begun only
    /// when its right-click menu is open or a right click could open one,
    /// so the many responses that offer a menu cost nothing otherwise.
    fn for_context_menu(response: &Response) -> Self {
        let opening = response.ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Secondary));
        if opening || response.context_menu_opened() {
            Self::begin(&response.ctx)
        } else {
            Self { restore: None }
        }
    }
}

impl Drop for MenuLook {
    fn drop(&mut self) {
        if let Some((ctx, before)) = self.restore.take() {
            ctx.set_style(before);
        }
    }
}

/// Runs `add` with the panel of `ui`'s pop-ups (fill, edge, corners, shadow,
/// margin) in the menu look, and puts `ui`'s style back after. egui frames a
/// drop-down list (and other pop-ups under a widget) from the style of the
/// ui it opens from rather than the context's, so [`MenuLook`] alone styles
/// only its rows. The panel's fields do not touch the widget that opens it,
/// and nothing changes while no pop-up is open.
pub fn with_panel_look<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    if !ui.memory(|m| m.any_popup_open()) {
        return add(ui);
    }
    let saved = ui.style().clone();
    let menu = theme::menu_style(&saved);
    let style = ui.style_mut();
    style.visuals.window_fill = menu.visuals.window_fill;
    style.visuals.window_stroke = menu.visuals.window_stroke;
    style.visuals.menu_corner_radius = menu.visuals.menu_corner_radius;
    style.visuals.popup_shadow = menu.visuals.popup_shadow;
    style.spacing.menu_margin = menu.spacing.menu_margin;
    let result = add(ui);
    ui.set_style(saved);
    result
}

/// The menus' layers seen so far (a short list: menus are few).
fn menu_layers_id() -> Id {
    Id::new("menu_layers")
}

/// Ready a menu's rows: roomier than egui's (which sets the padding of the
/// buttons in a menu itself), on one line each, and the menu's layer noted,
/// so widgets that look different in a menu ([`in_menu`]) know where they
/// are.
pub fn contents(ui: &mut Ui) {
    ui.spacing_mut().button_padding = egui::vec2(10.0, 2.0);
    // Items do not wrap: the menu widens to its longest item, as desktop
    // menus do.
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    let layer = ui.layer_id();
    ui.ctx().data_mut(|d| {
        let layers = d.get_temp_mut_or_default::<Arc<HashSet<LayerId>>>(menu_layers_id());
        if !layers.contains(&layer) {
            let set = Arc::make_mut(layers);
            if set.len() > 512 {
                set.clear();
            }
            set.insert(layer);
        }
    });
}

/// Whether `ui` is inside a menu or drop-down list.
pub fn in_menu(ui: &Ui) -> bool {
    let layer = ui.layer_id();
    ui.ctx().data(|d| d.get_temp::<Arc<HashSet<LayerId>>>(menu_layers_id())).is_some_and(|l| l.contains(&layer))
}

/// A submenu inside another menu (or a menu button in a row), in the menu
/// look: egui's `menu_button` with this module's styling.
pub fn submenu<R>(
    ui: &mut Ui,
    title: impl Into<WidgetText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let _look = MenuLook::begin(ui.ctx());
    let title: WidgetText = title.into();
    if in_menu(ui) {
        // egui wraps a submenu's name at the menu's width, which a menu of
        // submenus would take from its narrowest name: widen the menu to
        // the name on one line, its padding and the › after it.
        let name = title.clone().into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button);
        let arrow = 3.0 * crate::dialog_kit::em(ui);
        let width = name.size().x + 2.0 * ui.spacing().button_padding.x + arrow;
        if width > ui.available_width() {
            let height = ui.spacing().interact_size.y;
            return ui
                .allocate_ui(egui::vec2(width, height), |ui| {
                    ui.set_min_width(width);
                    noted_menu_button(ui, title, add_contents)
                })
                .inner;
        }
    }
    noted_menu_button(ui, title, add_contents)
}

/// egui's `menu_button` in the menu look, its submenu noted
/// ([`note_submenu`]).
fn noted_menu_button<R>(
    ui: &mut Ui,
    title: WidgetText,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let shown = ui.menu_button(title, |ui| {
        contents(ui);
        fit_to_window(ui, Reach::WholeWindow, add_contents)
    });
    note_submenu(ui.ctx(), shown.response.id, shown.inner.is_some());
    shown
}

/// Note whether the submenu of button `button` is open. egui draws a
/// submenu's button as open before it sees that the pointer has moved on to
/// the next row, which it draws as hovered, so the pass that closes one
/// submenu and opens the next has two rows lit: it is discarded and drawn
/// again, with one.
fn note_submenu(ctx: &Context, button: Id, open: bool) {
    let key = button.with("submenu_open");
    if ctx.data(|d| d.get_temp::<bool>(key)).unwrap_or(false) != open {
        ctx.data_mut(|d| d.insert_temp(key, open));
        ctx.request_discard("a submenu opened or closed");
    }
}

/// Right-click menus in the menu look.
pub trait ContextMenuExt {
    /// egui's `context_menu`, in the menu look.
    fn styled_context_menu(&self, add_contents: impl FnOnce(&mut Ui)) -> Option<InnerResponse<()>>;
}

impl ContextMenuExt for Response {
    fn styled_context_menu(&self, add_contents: impl FnOnce(&mut Ui)) -> Option<InnerResponse<()>> {
        let _look = MenuLook::for_context_menu(self);
        self.context_menu(|ui| {
            contents(ui);
            fit_to_window(ui, Reach::WholeWindow, add_contents);
        })
    }
}

/// A top-level drop-down menu in a toolbar row or a report (it may cover
/// its button when it is long, as pop-up menus do). Use [`bar_menu`] for the
/// menu bar's menus and [`submenu`] for submenus inside another menu.
pub fn menu_button<R>(
    ui: &mut Ui,
    title: impl Into<WidgetText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    drop_down(ui, title, Reach::WholeWindow, add_contents)
}

/// A drop-down menu opened by a button of the caller's own making (an
/// icon, or an icon beside text), in the menu look.
pub fn custom_menu_button<R>(
    ui: &mut Ui,
    button: egui::Button<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let _look = MenuLook::begin(ui.ctx());
    egui::menu::menu_custom_button(ui, button, |ui| {
        contents(ui);
        fit_to_window(ui, Reach::WholeWindow, add_contents)
    })
}

/// A menu of the menu bar: like [`menu_button`], but it never covers the
/// bar, scrolling instead when it is taller than the window below it.
pub fn bar_menu<R>(
    ui: &mut Ui,
    title: impl Into<WidgetText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    // The menu opens under its button, which sits at the top of the row.
    let below = ui.cursor().top() + ui.spacing().interact_size.y;
    drop_down(ui, title, Reach::Below(below), add_contents)
}

fn drop_down<R>(
    ui: &mut Ui,
    title: impl Into<WidgetText>,
    reach: Reach,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let ctx = ui.ctx().clone();
    let title: WidgetText = title.into();
    // egui keeps the open menu of a row of menu buttons under the row's id.
    let bar_id = ui.id();
    let key = bar_id.with(("toggle_menu", title.text()));
    let before = BarState::load(&ctx, bar_id);

    // Releasing a press that began on the button while its menu was open:
    // restore that open state so egui treats the click as "close".
    let saved = ctx.data(|d| d.get_temp::<(Id, Rect, BarState)>(key));
    if let Some((_, rect, state)) = &saved {
        let released_on_button =
            ctx.input(|i| i.pointer.any_released() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)));
        if released_on_button {
            state.clone().store(&ctx, bar_id);
        }
    }

    let result = {
        let _look = MenuLook::begin(&ctx);
        ui.menu_button(title, |ui| {
            contents(ui);
            fit_to_window(ui, reach, add_contents)
        })
    };
    let button = &result.response;

    let (pressed_here, down) = ctx.input(|i| {
        let here =
            i.pointer.any_pressed() && i.pointer.press_origin().is_some_and(|p| button.interact_rect.contains(p));
        (here, i.pointer.any_down())
    });
    let open_before = (**before).as_ref().is_some_and(|m| m.id == button.id);
    if pressed_here && down && open_before {
        ctx.data_mut(|d| d.insert_temp(key, (button.id, button.interact_rect, before)));
    } else if !down {
        ctx.data_mut(|d| d.remove::<(Id, Rect, BarState)>(key));
        // Safety net: if the menu is somehow open again after closing it with
        // its own button, close it.
        if button.clicked() && saved.is_some_and(|s| s.0 == button.id) {
            let mut state = BarState::load(&ctx, bar_id);
            if (**state).as_ref().is_some_and(|m| m.id == button.id) {
                **state = None;
                state.store(&ctx, bar_id);
                ctx.request_repaint();
            }
        }
    }
    result
}

/// How much of the window a menu may cover.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reach {
    /// A menu of the menu bar: from the bar's bottom edge (this height) to
    /// the bottom of the window, so it never covers the bar.
    Below(f32),
    /// Any other menu: the window's whole height (egui moves a menu up when
    /// it would run off the bottom).
    WholeWindow,
}

/// The rows of a menu, fitted to the window: when they are taller than the
/// room the menu has ([`Reach`]), they scroll inside it, as desktop menus
/// do. There is no scroll bar: where rows are cut off, the edge fades with
/// a ▾ (▴) (the scrolling lists' cue), and resting the pointer on that edge
/// scrolls the menu steadily that way; the wheel and trackpad scroll it too.
/// A menu that fits is drawn as it would be without this.
pub fn fit_to_window<R>(ui: &mut Ui, reach: Reach, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let screen = ui.ctx().screen_rect();
    let margin = ui.spacing().menu_margin;
    // Room for the panel's frame and shadow below the rows, and a gap to
    // the window's edge.
    let edge = f32::from(margin.bottom) + 8.0;
    let room = match reach {
        // From the bar's edge rather than where the menu was drawn, which
        // egui moves up when a menu ran off the window the frame before.
        Reach::Below(top) => screen.bottom() - top - f32::from(margin.top) - edge,
        Reach::WholeWindow => screen.height() - f32::from(margin.top) - edge - 8.0,
    };
    let room = room.max(4.0 * ui.spacing().interact_size.y);
    egui::ScrollArea::vertical()
        .id_salt("menu_rows")
        .max_height(room)
        // As tall as the room even when the panel was sized smaller (egui
        // sizes a new menu's panel within a default height first).
        .min_scrolled_height(room)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            let inner = add_contents(ui);
            scroll_at_edges(ui);
            inner
        })
        .inner
}

/// Inside a menu's scrolled rows ([`fit_to_window`]): the ▾ (▴) cues where
/// rows are cut off, and steady scrolling while the pointer rests on one.
fn scroll_at_edges(ui: &mut Ui) {
    let content = ui.min_rect();
    let clip = ui.clip_rect();
    let more_below = content.bottom() > clip.bottom() + 1.0;
    let more_above = content.top() < clip.top() - 1.0;
    if !more_below && !more_above {
        return;
    }
    crate::dialog_kit::overflow_cues(ui);
    let band = (crate::dialog_kit::em(ui) * 1.6).min(clip.height() / 3.0);
    let across = ui.max_rect().x_range();
    let below = Rect::from_x_y_ranges(across, clip.bottom() - band..=clip.bottom());
    let above = Rect::from_x_y_ranges(across, clip.top()..=clip.top() + band);
    let step = ui.spacing().interact_size.y * 14.0 * ui.input(|i| i.stable_dt).min(0.1);
    // A positive delta moves the rows down, showing those above.
    let delta = if more_below && ui.rect_contains_pointer(below) {
        -step
    } else if more_above && ui.rect_contains_pointer(above) {
        step
    } else {
        return;
    };
    ui.scroll_with_delta(egui::vec2(0.0, delta));
    ui.ctx().request_repaint();
}

/// What a [`MenuRow`] shows in its check column, at the left.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    /// No check column: an ordinary item.
    None,
    /// An on/off item, ticked when on (screen readers see a checkbox).
    Toggle(bool),
    /// One of a set of choices, ticked when chosen (screen readers see a
    /// radio button).
    Choice(bool),
}

/// A menu item drawn as desktop menus draw them: a full-width row whose
/// highlight under the pointer is the accent colour with white text, an
/// optional tick in a column at the left (on/off items and choices) and an
/// optional keyboard shortcut at the right, in a fainter colour. Outside a
/// menu it is drawn the same way.
pub struct MenuRow {
    text: WidgetText,
    mark: Mark,
    shortcut: Option<String>,
    destructive: bool,
}

impl MenuRow {
    /// An ordinary item labelled `text`.
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self { text: text.into(), mark: Mark::None, shortcut: None, destructive: false }
    }

    /// An item that removes or destroys something: red text, and red
    /// under the pointer instead of the accent.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Show `mark` in the check column.
    #[must_use]
    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = mark;
        self
    }

    /// Show `shortcut` (already formatted for this system) at the right.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
}

/// The width of the check column of a [`MenuRow`].
fn check_column(ui: &Ui) -> f32 {
    16.0 * theme::text_scale(ui)
}

/// Paint a tick centred on `centre`, `size` across.
pub fn paint_tick(painter: &egui::Painter, centre: egui::Pos2, size: f32, color: egui::Color32) {
    let points = [
        centre + egui::vec2(-0.42, 0.02) * size,
        centre + egui::vec2(-0.12, 0.32) * size,
        centre + egui::vec2(0.42, -0.34) * size,
    ];
    painter.add(egui::Shape::line(points.to_vec(), egui::Stroke::new(1.7_f32 * size / 10.0, color)));
}

impl egui::Widget for MenuRow {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { text, mark, shortcut, destructive } = self;
        let pad = ui.spacing().button_padding;
        let indent = if mark == Mark::None { 0.0 } else { check_column(ui) };
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button);
        let shortcut = shortcut.map(|s| {
            WidgetText::from(s).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button)
        });
        let gap = 3.0 * ui.spacing().item_spacing.x.max(8.0);
        let width = pad.x * 2.0 + indent + galley.size().x + shortcut.as_ref().map_or(0.0, |s| gap + s.size().x);
        let height = (galley.size().y + 2.0 * pad.y).max(ui.spacing().interact_size.y);
        let (rect, mut response) = ui.allocate_at_least(egui::vec2(width, height), egui::Sense::click());
        if response.clicked() {
            response.mark_changed();
        }
        let enabled = ui.is_enabled();
        response.widget_info(|| match mark {
            Mark::None => egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, galley.text()),
            Mark::Toggle(on) => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, on, galley.text()),
            Mark::Choice(on) => egui::WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, on, galley.text()),
        });
        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact(&response);
            let lit = enabled && (response.hovered() || response.has_focus() || response.highlighted());
            let c = theme::Chrome::of(ui);
            let text_color = match (lit, destructive) {
                (true, false) => {
                    ui.painter().rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
                    visuals.text_color()
                }
                (true, true) => {
                    ui.painter().rect_filled(rect, visuals.corner_radius, c.close_hover);
                    egui::Color32::WHITE
                }
                (false, false) => ui.visuals().text_color(),
                (false, true) => c.destructive,
            };
            let left = rect.left() + pad.x;
            if let Mark::Toggle(true) | Mark::Choice(true) = mark {
                let size = 10.0 * theme::text_scale(ui);
                paint_tick(ui.painter(), egui::pos2(left + indent / 2.0 - 1.0, rect.center().y), size, text_color);
            }
            let text_pos = egui::pos2(left + indent, rect.center().y - galley.size().y / 2.0);
            ui.painter().galley(text_pos, galley, text_color);
            if let Some(shortcut) = shortcut {
                let faint = if lit { text_color.gamma_multiply(0.85) } else { ui.visuals().weak_text_color() };
                let pos = egui::pos2(rect.right() - pad.x - shortcut.size().x, rect.center().y - shortcut.size().y / 2.0);
                ui.painter().galley(pos, shortcut, faint);
            }
        }
        response
    }
}

/// A choice in a list whose entries carry an icon (a column's level badge in
/// a drop-down list of columns): a [`MenuRow`]-style row, highlighted as one
/// under the pointer, with the tick column, then the icon (drawn by `icon`
/// into a square `icon_side` across), then `text`. Screen readers (and
/// tests) see a selectable entry named `text`, selected when `selected`.
pub fn icon_choice(ui: &mut Ui, selected: bool, text: &str, icon_side: f32, icon: impl FnOnce(&mut Ui)) -> Response {
    let pad = ui.spacing().button_padding;
    let check = check_column(ui);
    let gap = 6.0 * theme::text_scale(ui);
    let galley = WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let width = pad.x * 2.0 + check + icon_side + gap + galley.size().x;
    let height = (galley.size().y.max(icon_side) + 2.0 * pad.y).max(ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_at_least(egui::vec2(width, height), egui::Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, text));
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let lit = enabled && (response.hovered() || response.has_focus());
        let text_color = if lit {
            ui.painter().rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
            visuals.text_color()
        } else {
            ui.visuals().text_color()
        };
        let left = rect.left() + pad.x;
        if selected {
            paint_tick(ui.painter(), egui::pos2(left + check / 2.0 - 1.0, rect.center().y), 10.0 * theme::text_scale(ui), text_color);
        }
        let icon_rect = Rect::from_min_size(
            egui::pos2(left + check, rect.center().y - icon_side / 2.0),
            egui::vec2(icon_side, icon_side),
        );
        let mut icon_ui = ui.new_child(egui::UiBuilder::new().max_rect(icon_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        icon(&mut icon_ui);
        let text_pos = egui::pos2(icon_rect.right() + gap, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, text_color);
    }
    response
}

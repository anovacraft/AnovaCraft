//! Parts every dialog shares, so they look and behave alike:
//!
//! - a window that opens centred, can be moved and resized, and reopens where
//!   it was left ([`Dialog`]);
//! - the action row at its foot: **Run** for analyses or **Create** for
//!   designs and tables (**Update** and **Run as new** when editing an
//!   existing report), **Cancel**, and **Reset**, with a one-line summary of
//!   what the action will do and the rows it will use, or a note saying what
//!   is missing while the action is unavailable;
//! - keys: Enter runs (⌘/Ctrl+Enter while typing in a field), Escape cancels;
//! - a collapsed "More options" section for settings most people leave alone
//!   ([`more_options`]);
//! - column pickers with a filter box, measurement-level badges, Select all /
//!   none, Shift-click ranges and drops from the sidebar's variable list
//!   ([`column_list`], [`column_choice`]);
//! - for analyses, a **Script** toggle that shows the Rhai call the dialog
//!   would run, built live from its settings, with a button to copy it.

use eframe::egui::{self, Id, NumExt as _, RichText};
use stat_data::{DataTable, MeasurementLevel};

use crate::report_view::{ColumnDrag, ReportRequest};
use crate::table_view;
use crate::theme;

/// The main action's verb: analyses run, designs and tables are created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Run,
    Create,
}

impl Verb {
    fn label(self) -> &'static str {
        match self {
            Self::Run => "Run",
            Self::Create => "Create",
        }
    }
}

/// Where a dialog's new report goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// A new report, above the others.
    New,
    /// In place of the report with this id (its display options kept).
    Replace(u64),
}

/// What happened in a dialog this frame.
#[derive(Debug)]
pub enum Outcome<T> {
    /// Still open.
    Open,
    /// Closed without running.
    Cancel,
    /// The user asked to clear every choice; the dialog starts again.
    Reset,
    /// The main action, with its result.
    Run(T, Placement),
}

impl<T> Outcome<T> {
    /// The same outcome with its result mapped.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Outcome<U> {
        match self {
            Self::Open => Outcome::Open,
            Self::Cancel => Outcome::Cancel,
            Self::Reset => Outcome::Reset,
            Self::Run(t, p) => Outcome::Run(f(t), p),
        }
    }
}

/// A dialog ready to run: what it would produce, and a short sentence
/// saying what that is ("Linear model of Yield on 3 effects").
pub struct Ready<T> {
    pub output: T,
    pub summary: String,
}

/// The dialog's state this frame: ready, or what is missing.
pub type Readiness<T> = Result<Ready<T>, String>;

/// Shorthand for a ready dialog.
pub fn ready<T>(output: T, summary: impl Into<String>) -> Readiness<T> {
    Ok(Ready { output, summary: summary.into() })
}

/// Rows of the active table, shown in each analysis dialog's summary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowCounts {
    pub total: usize,
    pub excluded: usize,
}

fn row_counts_id() -> Id {
    Id::new("dialog_kit_row_counts")
}

/// Where the app puts the active table's column names for this frame's
/// dialogs (the script preview names columns by name).
fn column_names_id() -> Id {
    Id::new("dialog_column_names")
}

/// Record the active table's column names for this frame's dialogs.
pub fn set_column_names(ctx: &egui::Context, names: std::sync::Arc<Vec<String>>) {
    ctx.data_mut(|d| d.insert_temp(column_names_id(), names));
}

/// `compute()`, done again only when `key` differs from the last call with
/// this `id`: for whole-table work (levels, counts) that views and dialogs
/// would otherwise repeat every frame. Kept in `ctx`'s temporary data.
pub fn cached<K, V>(ctx: &egui::Context, id: Id, key: K, compute: impl FnOnce() -> V) -> std::sync::Arc<V>
where
    K: PartialEq + Clone + Send + Sync + 'static,
    V: Send + Sync + 'static,
{
    let id = id.with("dialog_kit_cached");
    if let Some((k, v)) = ctx.data(|d| d.get_temp::<(K, std::sync::Arc<V>)>(id)) {
        if k == key {
            return v;
        }
    }
    let v = std::sync::Arc::new(compute());
    ctx.data_mut(|d| d.insert_temp(id, (key, std::sync::Arc::clone(&v))));
    v
}

/// Whether column `c` holds only whole numbers of zero or more (counts).
/// Remembered per table state: dialogs ask for every column every frame to
/// decide which to offer.
pub fn is_count(table: &DataTable, c: usize) -> bool {
    thread_local! {
        static COUNTS: std::cell::RefCell<Option<(u64, Vec<bool>)>> = const { std::cell::RefCell::new(None) };
    }
    COUNTS.with(|m| {
        let mut m = m.borrow_mut();
        if m.as_ref().is_none_or(|(rev, v)| *rev != table.revision() || v.len() != table.n_cols()) {
            let counts = (0..table.n_cols())
                .map(|j| {
                    table
                        .column(j)
                        .and_then(|c| c.as_numeric())
                        .is_some_and(|v| v.iter().filter(|x| x.is_finite()).all(|&x| x >= 0.0 && x.fract() == 0.0))
                })
                .collect();
            *m = Some((table.revision(), counts));
        }
        m.as_ref().and_then(|(_, v)| v.get(c).copied()).unwrap_or(false)
    })
}

/// Whether dialogs show the script preview (one setting for every dialog,
/// kept while the app runs).
fn script_preview_id() -> Id {
    Id::new("dialog_script_preview")
}

/// The Rhai lines that run `request` on the current table, as Copy as script
/// writes them; `None` without the table's column names.
fn script_preview(ctx: &egui::Context, request: &ReportRequest) -> Option<String> {
    let names = ctx.data(|d| d.get_temp::<std::sync::Arc<Vec<String>>>(column_names_id()))?;
    // Only names matter to the call: an empty table with the same columns.
    let columns = names.iter().map(|n| stat_data::Column::numeric(n.as_str(), Vec::new())).collect();
    let table = DataTable::new("current", columns).ok()?;
    let call = app_model::action::analysis_call("t", &request.clone().into(), &table);
    Some(format!("let t = current_table();\n{call}"))
}

/// Record the active table's row counts for this frame's dialogs.
pub fn set_row_counts(ctx: &egui::Context, counts: RowCounts) {
    ctx.data_mut(|d| d.insert_temp(row_counts_id(), counts));
}

/// Where the app puts the name of the active table's project for this
/// frame's dialogs.
fn project_name_id() -> Id {
    Id::new("dialog_kit_project_name")
}

/// Tell this frame's dialogs which project the active table belongs to.
pub fn set_project_name(ctx: &egui::Context, name: String) {
    ctx.data_mut(|d| d.insert_temp(project_name_id(), name));
}

/// The active table's project name, as the app set it this frame.
pub fn project_name(ctx: &egui::Context) -> String {
    ctx.data(|d| d.get_temp::<String>(project_name_id())).unwrap_or_default()
}

/// The "Keep in this project (name)" check box of dialogs that make a new
/// table: ticked, the table joins the project of the table it came from;
/// cleared, it opens as a separate document.
pub fn keep_in_project(ui: &mut egui::Ui, keep: &mut bool) -> egui::Response {
    let name = project_name(ui.ctx());
    let label =
        if name.is_empty() { "Keep in this project".to_owned() } else { format!("Keep in this project ({name})") };
    ui.add(crate::dialog_kit::CheckBox::new(keep, label)).on_hover_text(
        "Ticked, the new table is listed under this one in its project and saved with it; a table made by a Data \
         menu operation can then be updated when this table changes. Cleared, it opens as a separate dataset.",
    )
}

/// "48 rows" or "46 of 48 rows (2 excluded)".
pub fn rows_note(counts: RowCounts) -> String {
    let rows = |n: usize| if n == 1 { "1 row".to_owned() } else { format!("{n} rows") };
    if counts.excluded == 0 {
        rows(counts.total)
    } else {
        format!("{} of {} ({} excluded)", counts.total - counts.excluded, rows(counts.total), counts.excluded)
    }
}

/// The text height, for widths that grow with the text-size setting.
pub fn em(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body)
}

/// A number field for a random seed. Entry is capped at
/// [`app_model::seed::MAX_SEED`] (2⁵³ − 1): seeds are saved as JSON numbers,
/// which hold larger whole numbers only approximately.
pub fn seed_value<T: egui::emath::Numeric>(seed: &mut T) -> egui::DragValue<'_> {
    egui::DragValue::new(seed).range(0.0..=app_model::seed::MAX_SEED as f64)
}

/// Width of a drop-down list of column names.
pub fn combo_width(ui: &egui::Ui) -> f32 {
    let width = em(ui) * 15.0;
    // In a narrow touch window the list narrows to the room beside its label.
    let narrow = theme::is_touch(ui.ctx()) && ui.ctx().screen_rect().width() < crate::app::COMPACT_WIDTH;
    if narrow { width.min(ui.available_width().max(em(ui) * 8.0)) } else { width }
}

/// The keys a dialog acts on, read before its widgets see them: a text
/// field with focus, or an open drop-down list, keeps Enter and Escape for
/// itself.
#[derive(Clone, Copy, Default)]
struct DialogKeys {
    typing: bool,
    popup: bool,
    enter: bool,
    command_enter: bool,
    escape: bool,
}

impl DialogKeys {
    /// The keys of the window `ctx` is drawing. (The text field's state is
    /// read outside `memory`, which holds the context's lock that
    /// `load_state` needs too.)
    fn read(ctx: &egui::Context) -> Self {
        let (focused, popup) = ctx.memory(|m| (m.focused(), m.any_popup_open()));
        let typing = focused.is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some());
        let (enter, command_enter, escape) = ctx.input(|i| {
            let enter = i.key_pressed(egui::Key::Enter);
            (enter && !i.modifiers.command, enter && i.modifiers.command, i.key_pressed(egui::Key::Escape))
        });
        Self { typing, popup, enter, command_enter, escape }
    }
}

/// A dialog window with the shared action row.
pub struct Dialog {
    title: String,
    id: Id,
    verb: Verb,
    uses_rows: bool,
    edit: Option<u64>,
    reset: bool,
    default_width: Option<f32>,
    label: Option<String>,
}

impl Dialog {
    /// A dialog titled `title`, which also names the analysis. Its position
    /// and size are remembered under the title (or [`Dialog::id_salt`]).
    pub fn new(title: impl Into<String>) -> Self {
        let title = title.into();
        Self {
            id: Id::new(("dialog", title.clone())),
            title,
            verb: Verb::Run,
            uses_rows: true,
            edit: None,
            reset: true,
            default_width: None,
            label: None,
        }
    }

    /// Remember position and size under `salt` instead of the title (for
    /// dialogs whose title changes while open).
    pub fn id_salt(mut self, salt: impl std::hash::Hash) -> Self {
        self.id = Id::new(("dialog", salt));
        self
    }

    /// The main action creates a design or table: "Create", and no row count.
    pub fn creates(mut self) -> Self {
        self.verb = Verb::Create;
        self.uses_rows = false;
        self
    }

    /// The summary leaves out the active table's row count (dialogs that do
    /// not read its rows, such as sample-size calculators).
    pub fn without_rows(mut self) -> Self {
        self.uses_rows = false;
        self
    }

    /// Editing report `report` (if any): Update and Run as new in place of Run.
    pub fn editing(mut self, report: Option<u64>) -> Self {
        self.edit = report;
        self
    }

    /// No Reset button (dialogs with nothing worth clearing).
    pub fn without_reset(mut self) -> Self {
        self.reset = false;
        self
    }

    /// The width the window first opens at (dialogs whose contents fill
    /// the width they are given, such as side-by-side lists).
    pub fn default_width(mut self, width: f32) -> Self {
        self.default_width = Some(width);
        self
    }

    /// Label the main button `label` in place of Run or Create, for a
    /// dialog whose action has a verb of its own ("Sort", "Recode", "Apply").
    /// Editing a report still shows Update.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Show the dialog. `contents` draws the settings and says whether the
    /// dialog is ready (with its result and summary) or what is missing.
    pub fn show<T: 'static>(
        self,
        ctx: &egui::Context,
        mut contents: impl FnMut(&mut egui::Ui) -> Readiness<T>,
    ) -> Outcome<T> {
        let mut outcome = Outcome::Open;
        let mut open = true;
        let screen = ctx.screen_rect();
        let armed_id = self.id.with("armed");
        // A dialog that was not shown last pass has just opened: its keys
        // work until a click lands outside it, whatever happened the last
        // time it was open.
        let shown_id = self.id.with("shown_pass");
        let pass = ctx.cumulative_pass_nr();
        let opened = ctx.data(|d| d.get_temp::<u64>(shown_id)).is_none_or(|last| last + 1 < pass);
        ctx.data_mut(|d| {
            d.insert_temp(shown_id, pass);
            if opened {
                d.insert_temp(armed_id, true);
            }
        });
        // Drawn inside the app's window: dim the workspace behind the dialog
        // in front (the one on top last pass). Painted first in the dialog's
        // own layer, so it lies under the dialog and over everything behind
        // it; it takes no input. A dialog in a window of its own dims nothing.
        let window_layer = egui::LayerId::new(egui::Order::Middle, self.id);
        if !crate::dialog_window::native_windows(ctx)
            && ctx.memory(|m| m.areas().top_layer_id(egui::Order::Middle)) == Some(window_layer)
        {
            let scrim = crate::theme::dialog_scrim(ctx.style().visuals.dark_mode);
            ctx.layer_painter(window_layer).rect_filled(screen, 0.0, scrim);
        }
        let mut keys_before = DialogKeys::default();
        let mut window = crate::dialog_window::DialogWindow::new(self.title.as_str())
            .id(self.id)
            .open(&mut open)
            .centred()
            .scrolls_itself();
        // In a narrow window (an iPad app beside another) the options scroll
        // and the note and buttons stay in view under them.
        let narrow = theme::is_touch(ctx) && ctx.screen_rect().width() < crate::app::COMPACT_WIDTH;
        let options_height = ctx.screen_rect().height() * 0.55;
        if let Some(width) = self.default_width {
            window = window.default_width(width);
        }
        let response = window.show(ctx, |ui| {
            // The keys before this frame's widgets see them, in the
            // dialog's own window when it has one.
            keys_before = DialogKeys::read(ui.ctx());
            let readiness = if narrow {
                egui::ScrollArea::both()
                    .id_salt(self.id.with("options"))
                    .max_height(options_height)
                    .show(ui, |ui| contents(ui))
                    .inner
            } else {
                contents(ui)
            };
            ui.add_space(4.0);
            ui.separator();
            let note = match &readiness {
                Ok(r) => {
                    let rows = if self.uses_rows {
                        ctx.data(|d| d.get_temp::<RowCounts>(row_counts_id())).map(rows_note)
                    } else {
                        None
                    };
                    let text = match (r.summary.is_empty(), rows) {
                        (false, Some(rows)) => format!("{} · {rows}", r.summary),
                        (false, None) => r.summary.clone(),
                        (true, Some(rows)) => rows,
                        (true, None) => String::new(),
                    };
                    (!text.is_empty()).then(|| RichText::new(text).weak())
                }
                Err(why) => Some(RichText::new(format!("⚠ {why}")).strong()),
            };
            if let Some(note) = note {
                ui.add(egui::Label::new(note).wrap());
            }
            // Analyses can show the script call their settings make.
            let scriptable = ReportRequest::is_dialog_output(std::any::TypeId::of::<T>());
            let show_script = scriptable && ctx.data(|d| d.get_temp::<bool>(script_preview_id())).unwrap_or(false);
            if show_script {
                let request = readiness
                    .as_ref()
                    .ok()
                    .and_then(|r| ReportRequest::from_dialog_output(&r.output as &dyn std::any::Any));
                match request.and_then(|r| script_preview(ctx, &r)) {
                    Some(script) => {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt(self.id.with("script"))
                                .max_height(em(ui) * 9.0)
                                .show(ui, |ui| {
                                    ui.add(egui::Label::new(RichText::new(&script).monospace().small()).wrap());
                                    overflow_cues(ui);
                                });
                            if ui
                                .small_button("Copy script")
                                .on_hover_text("Paste it into the Script window to run this analysis from a script")
                                .clicked()
                            {
                                ctx.copy_text(format!("{script}\n"));
                            }
                        });
                    }
                    None => {
                        ui.label(
                            RichText::new("The script appears once the dialog is ready to run.").weak().small(),
                        );
                    }
                }
            }
            let why = readiness.as_ref().err().cloned();
            let mut chosen: Option<Placement> = None;
            // Reset and the script preview at the left; Cancel and the
            // main action at the right, the main action last (rightmost)
            // and in the accent, as desktop dialogs place them.
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let ok = readiness.is_ok();
                let main = match (self.edit, &self.label) {
                    (Some(_), _) => "Update",
                    (None, Some(label)) => label.as_str(),
                    (None, None) => self.verb.label(),
                };
                if self.reset
                    && ui
                        .button("Reset")
                        .on_hover_text("Clear every choice in this dialog and start again")
                        .clicked()
                {
                    outcome = Outcome::Reset;
                }
                if scriptable {
                    // A bordered button like its neighbours, shown pressed
                    // while the script is in view.
                    let on = show_script;
                    let button = egui::Button::new("Script").selected(on).stroke(ui.visuals().widgets.inactive.bg_stroke);
                    if ui
                        .add(button)
                        .on_hover_text("Show the script call these settings make (for the Script window)")
                        .clicked()
                    {
                        ctx.data_mut(|d| d.insert_temp(script_preview_id(), !on));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut button = ui.add_enabled(ok, theme::primary_button(ui, main));
                    if let Some(why) = &why {
                        button = button.on_disabled_hover_text(why.as_str());
                    } else if self.edit.is_some() {
                        button = button.on_hover_text("Replace the report with these settings (Enter)");
                    } else {
                        button = button.on_hover_text("Enter");
                    }
                    if button.clicked() {
                        chosen = Some(self.edit.map_or(Placement::New, Placement::Replace));
                    }
                    if self.edit.is_some() {
                        let again = ui.add_enabled(ok, egui::Button::new("Run as new"));
                        let again = match &why {
                            Some(why) => again.on_disabled_hover_text(why.as_str()),
                            None => again.on_hover_text("Keep the report and add another with these settings"),
                        };
                        if again.clicked() {
                            chosen = Some(Placement::New);
                        }
                    }
                    if ui.button("Cancel").on_hover_text("Escape").clicked() {
                        outcome = Outcome::Cancel;
                    }
                });
            });
            (readiness, chosen)
        });
        let Some(response) = response else {
            return if open { Outcome::Open } else { Outcome::Cancel };
        };
        let DialogKeys { typing, popup, enter, command_enter, escape } = keys_before;
        // Keys reach only the dialog in front: the focused window, or (drawn
        // inside the app's window) the top one, and only after the last
        // click was inside it (a click in the data grid hands the keys back
        // to it).
        let keys = if response.native {
            response.in_front
        } else {
            let rect = response.rect;
            if let Some(press) = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None }) {
                ctx.data_mut(|d| d.insert_temp(armed_id, rect.contains(press)));
            }
            ctx.data(|d| d.get_temp::<bool>(armed_id)).unwrap_or(true) && response.in_front
        };
        if let Some((Ok(ready), chosen)) = response.inner {
            // Enter on a focused button (Cancel, Reset) presses that button
            // instead of running the dialog.
            let pressed = !matches!(outcome, Outcome::Open);
            let by_key = keys && ((enter && !typing) || command_enter) && !popup && !pressed;
            if let Some(place) = chosen.or(by_key.then(|| self.edit.map_or(Placement::New, Placement::Replace))) {
                return Outcome::Run(ready.output, place);
            }
        }
        if !open || (keys && escape && !typing && !popup) {
            return Outcome::Cancel;
        }
        outcome
    }
}

/// Height of one row of the sidebar's lists (tables, reports, variables), in
/// points: roomier than a line of text, as in a desktop source list.
pub fn sidebar_row_height(ui: &egui::Ui) -> f32 {
    26.0 * theme::text_scale(ui)
}

/// One row of a sidebar list: the full width at [`sidebar_row_height`],
/// its contents laid out left to right and centred vertically.
pub fn sidebar_row<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    let size = egui::vec2(ui.available_width(), sidebar_row_height(ui));
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_height(size.y);
        add_contents(ui)
    })
}

/// Runs `add_contents` in a child of `ui` held to the width `ui` has left,
/// so that a row wider than that is cut off at the panel's edge instead of
/// widening the panel (a resizable panel takes the width of what it holds,
/// which would set a floor on how narrow it can be dragged and could widen
/// it frame after frame).
pub fn within_width<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let rect = ui.available_rect_before_wrap();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(*ui.layout()));
    let inner = add_contents(&mut child);
    let bottom = child.min_rect().bottom().max(rect.top());
    ui.advance_cursor_after_rect(egui::Rect::from_min_max(rect.min, egui::pos2(rect.right(), bottom)));
    inner
}

/// A fold control: a chevron pointing right when `open` is false and down
/// when it is true, in a square the height of a sidebar row. Screen readers
/// (and tests) see a button named `label`.
pub fn fold_toggle(ui: &mut egui::Ui, open: bool, label: &str) -> egui::Response {
    let side = 14.0 * theme::text_scale(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if ui.is_rect_visible(rect) {
        let color = if response.hovered() { theme::Chrome::of(ui).text } else { theme::Chrome::of(ui).tertiary };
        theme::paint_chevron(ui.painter(), rect, if open { 1.0 } else { 0.0 }, color);
    }
    response
}

/// An on/off option in a report's menus: its label at the left and a switch
/// at the right, a rounded track filled with the accent when on, whose knob
/// slides to the right end, so the state shows in where the knob sits and
/// not only in the colour. In a menu (a justified layout) the row fills the
/// menu's width, so the switches line up along its right edge. Clicking
/// anywhere on the row flips it. Screen readers (and tests) see a checkbox
/// named by the label.
pub struct Switch<'a> {
    on: &'a mut bool,
    text: egui::WidgetText,
}

impl<'a> Switch<'a> {
    /// A switch showing and flipping `on`, labelled `text`.
    pub fn new(on: &'a mut bool, text: impl Into<egui::WidgetText>) -> Self {
        Self { on, text: text.into() }
    }
}

impl egui::Widget for Switch<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self { on, text } = self;
        // The first switch of a menu that asked for a heading puts it above itself.
        let heading = ui.data(|d| d.get_temp::<(egui::LayerId, String)>(switch_heading_id()));
        if let Some((_, heading)) = heading.filter(|(layer, _)| *layer == ui.layer_id()) {
            ui.data_mut(|d| d.remove::<(egui::LayerId, String)>(switch_heading_id()));
            ui.add_space(2.0);
            ui.label(theme::kicker_text(ui, heading));
        }
        let scale = theme::text_scale(ui);
        let track = egui::vec2(26.0, 15.0) * scale;
        let pad = ui.spacing().button_padding;
        let gap = 18.0 * scale;
        let wrap_width = (ui.available_width() - track.x - gap - 2.0 * pad.x).max(40.0);
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Extend), wrap_width, egui::TextStyle::Button);
        let desired = egui::vec2(
            galley.size().x + gap + track.x + 2.0 * pad.x,
            (galley.size().y.max(track.y) + 2.0 * pad.y).max(ui.spacing().interact_size.y),
        );
        let (rect, mut response) = ui.allocate_at_least(desired, egui::Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        let (state, enabled) = (*on, ui.is_enabled());
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, state, galley.text()));
        if ui.is_rect_visible(rect) {
            let c = theme::Chrome::of(ui);
            let visuals = ui.style().interact(&response);
            let lit = enabled && (response.hovered() || response.has_focus());
            // In a menu the row under the pointer is filled with the accent,
            // so the switch turns white on it (its knob taking the accent).
            let on_accent = lit && crate::menus::in_menu(ui);
            let text_color = if lit {
                ui.painter().rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
                visuals.text_color()
            } else {
                c.text
            };
            let text_pos = egui::pos2(rect.left() + pad.x, rect.center().y - galley.size().y / 2.0);
            ui.painter().galley(text_pos, galley, text_color);
            let track_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - pad.x - track.x, rect.center().y - track.y / 2.0),
                track,
            );
            let how_on = ui.ctx().animate_bool_responsive(response.id, state);
            let radius = track.y / 2.0;
            let (off, on, knob) = if on_accent {
                (egui::Color32::from_white_alpha(80), egui::Color32::WHITE, c.accent)
            } else {
                (c.switch_off, c.accent, egui::Color32::WHITE)
            };
            let fill = off.lerp_to_gamma(on, how_on);
            let edge_color = if on_accent { egui::Color32::TRANSPARENT } else { c.separator };
            let edge = egui::Stroke::new(1.0_f32, edge_color.gamma_multiply(1.0 - how_on));
            ui.painter().rect(track_rect, radius, fill, edge, egui::StrokeKind::Inside);
            let knob_radius = radius - 1.5 * scale;
            let x = egui::lerp((track_rect.left() + radius)..=(track_rect.right() - radius), how_on);
            let centre = egui::pos2(x, track_rect.center().y);
            let shadow = egui::Color32::from_black_alpha(40);
            ui.painter().circle_filled(centre + egui::vec2(0.0, 0.6 * scale), knob_radius + 0.4, shadow);
            let knob = if on_accent { egui::Color32::WHITE.lerp_to_gamma(knob, how_on) } else { knob };
            ui.painter().circle_filled(centre, knob_radius, knob);
        }
        response
    }
}

/// Where a menu leaves the heading its first switch is to show.
fn switch_heading_id() -> Id {
    Id::new("menu_switch_heading")
}

/// Runs `add_contents` in a menu, putting the small heading `heading` above
/// the first [`Switch`] it adds, so a heading such as "Show in report" names
/// the menu's switches without standing alone in a menu that has none.
/// Switches in its submenus (other layers) do not take it.
pub fn with_switch_heading<R>(ui: &mut egui::Ui, heading: &str, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = switch_heading_id();
    let outer = ui.data(|d| d.get_temp::<(egui::LayerId, String)>(id));
    ui.data_mut(|d| d.insert_temp(id, (ui.layer_id(), heading.to_owned())));
    let result = add_contents(ui);
    ui.data_mut(|d| match outer {
        Some(outer) => d.insert_temp(id, outer),
        None => d.remove::<(egui::LayerId, String)>(id),
    });
    result
}

/// A dialog's footer row, as the analysis dialogs lay theirs out: secondary
/// actions at the left (`left`), and at the right the main action in the
/// accent with Cancel or Close beside it. `right` is laid out right to left,
/// so it adds the main action ([`theme::primary_button`]) first and Cancel
/// after it. A separator above sets the footer apart from the options.
pub fn footer<R>(
    ui: &mut egui::Ui,
    left: impl FnOnce(&mut egui::Ui),
    right: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        left(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right).inner
    })
    .inner
}

/// Adds a [`Switch`] showing and flipping `on`, labelled `text`.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    ui.add(Switch::new(on, text))
}

/// An on/off option: a [`Switch`] in a menu or drop-down list, a
/// [`CheckBox`] elsewhere (a dialog's options).
pub fn checkbox(ui: &mut egui::Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    if crate::menus::in_menu(ui) { ui.add(Switch::new(on, text)) } else { ui.add(CheckBox::new(on, text)) }
}

/// A check box with a square box (slightly rounded corners), so it never
/// reads as a radio button's circle beside one: egui's own draws its small
/// box with the controls' corner radius, which makes it nearly round. When
/// ticked the box fills with the accent and shows a white tick, so the state
/// shows in the mark and not only the colour. Screen readers (and tests) see
/// a checkbox named by the label, as with egui's.
pub struct CheckBox<'a> {
    on: &'a mut bool,
    text: egui::WidgetText,
}

impl<'a> CheckBox<'a> {
    /// A check box showing and flipping `on`, labelled `text`.
    pub fn new(on: &'a mut bool, text: impl Into<egui::WidgetText>) -> Self {
        Self { on, text: text.into() }
    }
}

impl egui::Widget for CheckBox<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self { on, text } = self;
        let spacing = ui.spacing();
        let icon_width = spacing.icon_width;
        let icon_spacing = spacing.icon_spacing;
        let interact = spacing.interact_size;
        let (galley, mut desired) = if text.is_empty() {
            (None, egui::vec2(icon_width, 0.0))
        } else {
            let extra = egui::vec2(icon_width + icon_spacing, 0.0);
            let wrap = ui.available_width() - extra.x;
            let galley = text.into_galley(ui, None, wrap, egui::TextStyle::Button);
            let desired = (extra + galley.size()).at_least(interact);
            (Some(galley), desired)
        };
        desired = desired.at_least(egui::Vec2::splat(interact.y));
        desired.y = desired.y.max(icon_width);
        let (rect, mut response) = ui.allocate_exact_size(desired, egui::Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::Checkbox,
                ui.is_enabled(),
                *on,
                galley.as_ref().map_or("", |g| g.text()),
            )
        });
        if ui.is_rect_visible(rect) {
            let c = theme::Chrome::of(ui);
            let (_, big) = ui.spacing().icon_rectangles(rect);
            let radius = (big.width() * 0.22).round().clamp(2.0, 4.0) as u8;
            let painter = ui.painter();
            if *on {
                painter.rect_filled(big, radius, c.accent);
                let s = big.shrink(big.width() * 0.22);
                painter.add(egui::Shape::line(
                    vec![
                        egui::pos2(s.left(), s.center().y),
                        egui::pos2(s.left() + s.width() * 0.38, s.bottom()),
                        egui::pos2(s.right(), s.top()),
                    ],
                    egui::Stroke::new(1.6 * theme::text_scale(ui), c.on_accent),
                ));
            } else {
                // The control colours themselves, not the widget style's:
                // in menus the style's hovered look is the accent row with
                // white ink and no outline, and its resting look no outline
                // at all, which left an empty box invisible there.
                let edge = if response.hovered() { c.accent } else { c.control_edge };
                painter.rect(big, radius, c.control, egui::Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
            }
            if let Some(galley) = galley {
                let pos = egui::pos2(rect.min.x + icon_width + icon_spacing, rect.center().y - 0.5 * galley.size().y);
                // Plain text colour whatever the pointer does (no row is
                // filled behind a check box, so a menu's white hovered ink
                // would vanish).
                painter.galley(pos, galley, ui.visuals().text_color());
            }
        }
        response
    }
}

/// An entry of a list to pick from, such as the columns a switcher offers:
/// a row ticked at the left when `on` in a menu ([`crate::menus::MenuRow`]),
/// a checkbox elsewhere. Clicking flips `on`.
pub fn tick(ui: &mut egui::Ui, on: &mut bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    if !crate::menus::in_menu(ui) {
        return ui.add(CheckBox::new(on, text));
    }
    let mut response = ui.add(crate::menus::MenuRow::new(text).mark(crate::menus::Mark::Toggle(*on)));
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response
}

/// One of a set of choices, marked when `selected`: a row ticked at the
/// left in a menu ([`crate::menus::MenuRow`]), a radio button elsewhere.
pub fn radio(ui: &mut egui::Ui, selected: bool, text: impl Into<egui::WidgetText>) -> egui::Response {
    if crate::menus::in_menu(ui) {
        ui.add(crate::menus::MenuRow::new(text).mark(crate::menus::Mark::Choice(selected)))
    } else {
        ui.radio(selected, text)
    }
}

/// [`radio`] for the choice `alternative` of `current`, which it sets when
/// clicked (as egui's `radio_value`).
pub fn radio_value<V: PartialEq>(
    ui: &mut egui::Ui,
    current: &mut V,
    alternative: V,
    text: impl Into<egui::WidgetText>,
) -> egui::Response {
    let mut response = radio(ui, *current == alternative, text);
    if response.clicked() && *current != alternative {
        *current = alternative;
        response.mark_changed();
    }
    response
}

/// An entry of the sidebar's list: a full-width row with rounded ends, filled
/// with the accent and drawn in white when `selected` (the table shown), and
/// lightly tinted under the pointer otherwise. A name too long for the row is
/// cut so that it stays told apart from `siblings`, the names listed beside
/// it ([`fit_distinct`]). Clicks and drags reach the returned response;
/// screen readers (and tests) see a selectable entry named `text`.
pub fn sidebar_item<'a>(
    ui: &mut egui::Ui,
    selected: bool,
    text: &str,
    siblings: impl IntoIterator<Item = &'a str>,
) -> egui::Response {
    let c = theme::Chrome::of(ui);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let pad = egui::vec2(8.0, 0.0);
    let height = sidebar_row_height(ui);
    let width = ui.available_width().max(40.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, text));
    if ui.is_rect_visible(rect) {
        let radius = f32::from(theme::CONTROL_RADIUS) + 1.0;
        let ink = if selected {
            ui.painter().rect_filled(rect, radius, c.accent);
            c.on_accent
        } else {
            if response.hovered() {
                ui.painter().rect_filled(rect, radius, c.control_pressed.gamma_multiply(0.7));
            }
            c.text
        };
        let room = (rect.width() - 2.0 * pad.x).max(0.0);
        let shown = fit_distinct(ui, text, siblings, &font, room);
        let galley = ui.fonts(|f| f.layout_no_wrap(shown, font, ink));
        ui.painter().galley(egui::pos2(rect.left() + pad.x, rect.center().y - galley.size().y / 2.0), galley, ink);
    }
    response
}

/// `text` with characters taken out of its middle (replaced by "…") until it
/// is at most `max_chars` long, keeping more of the start than the end:
/// "Catalyst experiment (simulated)" → "Catalyst ex…(simulated)".
#[must_use]
pub fn middle_truncated(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars || max_chars < 2 {
        return text.to_owned();
    }
    let keep = max_chars - 1;
    let tail = keep * 2 / 5;
    let head = keep - tail;
    let mut out: String = chars[..head].iter().collect();
    out.push('…');
    out.extend(&chars[chars.len() - tail..]);
    out
}

/// The first `keep` characters of `chars` followed by "…", backed off so
/// that the cut never splits a number ("Run 1…" for "Run 12") and never
/// leaves a space before the "…".
fn start_cut(chars: &[char], keep: usize) -> String {
    let mut k = keep.min(chars.len());
    let numeric = |c: char| c.is_ascii_digit() || c == '.' || c == ',';
    if k < chars.len() && k > 0 && chars[k].is_ascii_digit() && numeric(chars[k - 1]) {
        let mut j = k;
        while j > 0 && numeric(chars[j - 1]) {
            j -= 1;
        }
        // A name that is one long number keeps its cut where it was.
        if j > 0 {
            k = j;
        }
    }
    let mut out: String = chars[..k].iter().collect::<String>().trim_end().to_owned();
    out.push('…');
    out
}

/// The largest `k` in `lo..=hi` for which `ok(k)` holds, by bisection
/// (`ok` is taken to hold for small `k` and fail past some point); `None`
/// when it fails even at `lo`.
fn largest(lo: usize, hi: usize, ok: impl Fn(usize) -> bool) -> Option<usize> {
    if hi < lo || !ok(lo) {
        return None;
    }
    let (mut good, mut bad) = (lo, hi + 1);
    while good + 1 < bad {
        let mid = (good + bad) / 2;
        if ok(mid) { good = mid } else { bad = mid }
    }
    Some(good)
}

/// Characters `text` shares at its start with `other`.
fn shared_start(text: &str, other: &str) -> usize {
    text.chars().zip(other.chars()).take_while(|(a, b)| a == b).count()
}

/// `text` shortened until `fits` accepts it, keeping it told apart from
/// `siblings` (the other names in the same list):
///
/// * whole when it fits;
/// * cut at its end ("Catalyst experiment (sim…") when the part kept runs
///   past where it first differs from every sibling;
/// * otherwise its kind (the words before ": ", or its first word) followed
///   by "…" and the words where it differs, with as much context before
///   them as fits: "Linear model: …Time + Pressure" beside "Linear model:
///   …Time + Catalyst", where cutting either end alone would show two
///   identical names.
///
/// Cuts never split a number. A name with no sibling sharing its start is
/// simply cut at its end.
#[must_use]
pub fn distinct_cut<'a>(text: &str, siblings: impl IntoIterator<Item = &'a str>, fits: impl Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let parted = siblings.into_iter().filter(|s| *s != text).map(|s| shared_start(text, s)).max().unwrap_or(0);
    let end = largest(1, n, |k| fits(&start_cut(&chars, k)));
    // The end cut shows a few characters past the first difference: enough.
    let enough = (parted + 4).min(n);
    if let Some(k) = end {
        if k >= enough {
            return start_cut(&chars, k);
        }
    }
    // The kind: the words before ": " (when short), else the first word.
    let text_head = match text.find(": ") {
        Some(at) if text[..at].chars().count() <= 30 => text[..at + 2].chars().count(),
        _ => chars.iter().position(|c| *c == ' ').filter(|p| *p <= 14).map_or(0, |p| p + 1),
    };
    // Word starts at or before the first difference, nearest first; a
    // difference inside a number starts at the number.
    let is_start = |i: usize| {
        (i == 0 || matches!(chars[i - 1], ' ' | '(' | '[' | '/' | '-' | '_'))
            && (chars[i].is_alphanumeric() || matches!(chars[i], '(' | '[' | '"' | '“' | '\''))
    };
    let starts: Vec<usize> = (text_head.min(parted) + 1..=parted.min(n.saturating_sub(1))).rev().filter(|i| is_start(*i)).collect();
    let tail = |head: usize, from: usize, keep: usize| -> String {
        let mut out: String = chars[..head].iter().collect::<String>().trim_end().to_owned();
        if head > 0 {
            out.push(' ');
        }
        out.push('…');
        let rest = &chars[from..];
        if keep >= rest.len() {
            out.extend(rest);
        } else {
            out.push_str(&start_cut(rest, keep));
        }
        out
    };
    for head in [text_head, 0] {
        let Some(&nearest) = starts.first() else { break };
        // The whole rest from the nearest word start, widened word by word
        // to the left while it fits.
        let mut best: Option<String> = None;
        for &from in &starts {
            let candidate = tail(head, from, usize::MAX);
            if fits(&candidate) {
                best = Some(candidate);
            } else {
                break;
            }
        }
        if let Some(best) = best {
            return best;
        }
        // The rest is too long: keep its start, cut at its end, as long as
        // it still shows a few characters past the difference.
        let need = (parted - nearest + 4).min(n - nearest);
        if let Some(keep) = largest(need, n - nearest, |k| fits(&tail(head, nearest, k))) {
            return tail(head, nearest, keep);
        }
    }
    match end {
        Some(k) => start_cut(&chars, k),
        None => "…".to_owned(),
    }
}

/// `text` as it fits in `room` points of `font` on one line, told apart from
/// `siblings` ([`distinct_cut`]).
#[must_use]
pub fn fit_distinct<'a>(
    ui: &egui::Ui,
    text: &str,
    siblings: impl IntoIterator<Item = &'a str>,
    font: &egui::FontId,
    room: f32,
) -> String {
    let width = |t: &str| ui.fonts(|f| f.layout_no_wrap(t.to_owned(), font.clone(), egui::Color32::WHITE).size().x);
    distinct_cut(text, siblings, |t| width(t) <= room)
}

/// A one-line clickable label cut to the width left so that it stays told
/// apart from `siblings` ([`fit_distinct`]), as narrow as its text when that
/// fits. Screen readers and tests read the whole text.
pub fn distinct_label<'a>(ui: &mut egui::Ui, text: &str, siblings: impl IntoIterator<Item = &'a str>) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let ink = ui.visuals().text_color();
    let room = ui.available_width().max(20.0);
    let shown = fit_distinct(ui, text, siblings, &font, room);
    let galley = ui.fonts(|f| f.layout_no_wrap(shown, font, ink));
    let height = galley.size().y.max(ui.spacing().interact_size.y.min(galley.size().y + 4.0));
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(galley.size().x, height), egui::Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), text));
    if ui.is_rect_visible(rect) {
        ui.painter().galley(egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0), galley, ink);
    }
    response
}

/// A slider whose rail shows on a white page: egui paints the rail in the
/// resting control fill (white in the light look, like the page), so a
/// hairline in the control edge colour is drawn behind it. Use it for every
/// slider in place of `ui.add(slider)`.
pub fn slider(ui: &mut egui::Ui, slider: egui::Slider<'_>) -> egui::Response {
    let behind = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(slider);
    let (width, half) = (ui.spacing().slider_width, ui.spacing().slider_rail_height / 2.0);
    let (left, y) = (response.rect.left(), response.rect.center().y);
    let rail = egui::Rect::from_min_max(egui::pos2(left, y - half), egui::pos2(left + width, y + half)).expand(1.0);
    let radius = ui.visuals().widgets.inactive.corner_radius;
    ui.painter().set(behind, egui::Shape::rect_filled(rail, radius, theme::Chrome::of(ui).control_edge));
    response
}

/// Gap between a segmented control's track and its segments.
const SEGMENT_INSET: f32 = 2.0;

/// Each segment's width, the segments' height and the whole control's size
/// for `labels`. Widths follow the semibold text, so choosing a segment never
/// moves the others.
fn segment_layout<'a>(ui: &egui::Ui, labels: impl Iterator<Item = &'a str>) -> (Vec<f32>, f32, egui::Vec2) {
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    let strong = theme::strong_font(ui, size);
    let pad = egui::vec2(14.0, 3.0) * theme::text_scale(ui);
    let widths: Vec<f32> = labels
        .map(|label| ui.fonts(|f| f.layout_no_wrap(label.to_owned(), strong.clone(), egui::Color32::WHITE).size().x) + 2.0 * pad.x)
        .collect();
    let height = ui.fonts(|f| f.row_height(&strong)) + 2.0 * pad.y;
    let total = egui::vec2(widths.iter().sum::<f32>() + 2.0 * SEGMENT_INSET, height + 2.0 * SEGMENT_INSET);
    (widths, height, total)
}

/// The size a [`segmented`] control of these labels takes, for centring it.
pub fn segmented_size<'a>(ui: &egui::Ui, labels: impl Iterator<Item = &'a str>) -> egui::Vec2 {
    segment_layout(ui, labels).2
}

/// A segmented control: one rounded track holding a segment per choice,
/// the chosen one raised on a lighter fill with semibold text. For a few
/// views of one thing (Data, Results, Side by side), where a row of
/// separate buttons would hide that they exclude one another. Each segment
/// reports itself to screen readers (and tests) as a selectable entry named
/// by its label. Returns `true` when the choice changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut egui::Ui, value: &mut T, options: &[(T, String)]) -> bool {
    let c = theme::Chrome::of(ui);
    let size = egui::TextStyle::Button.resolve(ui.style()).size;
    let regular = egui::FontId::new(size, egui::FontFamily::Proportional);
    let strong = theme::strong_font(ui, size);
    let (widths, height, total) = segment_layout(ui, options.iter().map(|(_, l)| l.as_str()));
    let inset = SEGMENT_INSET;
    let (track, response) = ui.allocate_exact_size(total, egui::Sense::hover());
    let radius = f32::from(theme::CONTROL_RADIUS) + 1.0;
    ui.painter().rect_filled(track, radius, c.track);
    let mut changed = false;
    let mut x = track.left() + inset;
    for (i, ((option, label), width)) in options.iter().zip(&widths).enumerate() {
        let rect = egui::Rect::from_min_size(egui::pos2(x, track.top() + inset), egui::vec2(*width, height));
        x += width;
        let selected = *value == *option;
        let segment = ui.interact(rect, response.id.with(("segment", i)), egui::Sense::click());
        segment.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
        if segment.clicked() && !selected {
            *value = *option;
            changed = true;
        }
        let painter = ui.painter();
        if selected {
            painter.rect(
                rect,
                radius - 1.0,
                c.segment,
                egui::Stroke::new(0.5_f32, c.control_edge),
                egui::StrokeKind::Inside,
            );
        } else if segment.hovered() {
            painter.rect_filled(rect.shrink(1.0), radius - 1.0, c.control_hover.gamma_multiply(0.6));
        }
        let (font, color) = if selected { (strong.clone(), c.text) } else { (regular.clone(), c.secondary) };
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, font, color);
    }
    changed
}

/// Settings most people leave alone, in a section that starts closed.
pub fn more_options<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    egui::CollapsingHeader::new("More options")
        .id_salt(ui.id().with("more_options"))
        .default_open(false)
        .show(ui, add_contents)
        .body_returned
}

/// Cues that a scrolled list has more entries than it shows: call it last
/// inside a vertical scroll area's contents. Where entries lie below (or
/// above) the visible part, the edge fades into the background and a ▾ (▴)
/// marks it, so a list that happens to end on a whole row still reads as
/// one to scroll. Drawn on a window-coloured background (dialogs, pop-ups).
///
/// A vertical scroll area clips its contents only up and down; across, the
/// clip is whatever surrounds it (the whole screen for a drop-down list), so
/// the cues take their width from the list itself.
pub fn overflow_cues(ui: &egui::Ui) {
    let content = ui.min_rect();
    let mut clip = ui.clip_rect();
    clip.min.x = clip.min.x.max(ui.max_rect().min.x);
    clip.max.x = clip.max.x.min(ui.max_rect().max.x);
    if clip.width() <= 0.0 {
        return;
    }
    let bg = ui.visuals().window_fill();
    let band = (em(ui) * 1.6).min(clip.height() / 3.0);
    let cue = |edge_y: f32, inner_y: f32, glyph: &str| {
        let rect = egui::Rect::from_x_y_ranges(clip.x_range(), edge_y.min(inner_y)..=edge_y.max(inner_y));
        let mut mesh = egui::Mesh::default();
        let clear = bg.gamma_multiply(0.0);
        let (top, bottom) = if edge_y > inner_y { (clear, bg) } else { (bg, clear) };
        mesh.colored_vertex(rect.left_top(), top);
        mesh.colored_vertex(rect.right_top(), top);
        mesh.colored_vertex(rect.right_bottom(), bottom);
        mesh.colored_vertex(rect.left_bottom(), bottom);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        let painter = ui.painter_at(clip);
        painter.add(mesh);
        let anchor = if edge_y > inner_y { egui::Align2::CENTER_BOTTOM } else { egui::Align2::CENTER_TOP };
        painter.text(
            egui::pos2(clip.center().x, edge_y),
            anchor,
            glyph,
            egui::FontId::proportional(em(ui) * 1.4),
            ui.visuals().strong_text_color(),
        );
    };
    if content.bottom() > clip.bottom() + 1.0 {
        cue(clip.bottom(), clip.bottom() - band, "▾");
    }
    if content.top() < clip.top() - 1.0 {
        cue(clip.top(), clip.top() + band, "▴");
    }
}

/// [`overflow_cues`] across: called at the end of a horizontal scroll area's
/// contents (the menu bar in a narrow window), it fades the left or right
/// edge where entries are cut off and marks it with a ◂ (▸), on the panel
/// colour behind them.
pub fn horizontal_overflow_cues(ui: &egui::Ui) {
    let content = ui.min_rect();
    let mut clip = ui.clip_rect();
    clip.min.y = clip.min.y.max(ui.max_rect().min.y);
    clip.max.y = clip.max.y.min(ui.max_rect().max.y);
    if clip.height() <= 0.0 {
        return;
    }
    let bg = ui.visuals().panel_fill;
    let band = (em(ui) * 2.4).min(clip.width() / 4.0);
    let cue = |edge_x: f32, inner_x: f32, glyph: &str| {
        let rect = egui::Rect::from_x_y_ranges(edge_x.min(inner_x)..=edge_x.max(inner_x), clip.y_range());
        let clear = bg.gamma_multiply(0.0);
        let (left, right) = if edge_x > inner_x { (clear, bg) } else { (bg, clear) };
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.left_top(), left);
        mesh.colored_vertex(rect.right_top(), right);
        mesh.colored_vertex(rect.right_bottom(), right);
        mesh.colored_vertex(rect.left_bottom(), left);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        let painter = ui.painter_at(clip);
        painter.add(mesh);
        let anchor = if edge_x > inner_x { egui::Align2::RIGHT_CENTER } else { egui::Align2::LEFT_CENTER };
        painter.text(
            egui::pos2(edge_x, clip.center().y),
            anchor,
            glyph,
            egui::FontId::proportional(em(ui) * 1.2),
            ui.visuals().strong_text_color(),
        );
    };
    if content.right() > clip.right() + 1.0 {
        cue(clip.right(), clip.right() - band, "▸");
    }
    if content.left() < clip.left() - 1.0 {
        cue(clip.left(), clip.left() + band, "◂");
    }
}

/// [`egui::ComboBox::show_ui`] in the menu look ([`crate::menus`]) with
/// [`overflow_cues`] on its list, so a long drop-down list shows that it
/// scrolls. Every drop-down list in the app uses this.
pub trait ComboExt {
    /// Show the list built by `add`.
    fn show_list<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<Option<R>>;
}

impl ComboExt for egui::ComboBox {
    fn show_list<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<Option<R>> {
        let _look = crate::menus::MenuLook::begin(ui.ctx());
        crate::menus::with_panel_look(ui, |ui| {
            self.show_ui(ui, |ui| {
                crate::menus::contents(ui);
                let r = add(ui);
                overflow_cues(ui);
                r
            })
        })
    }
}

/// A toolbar button: an icon drawn by `paint_icon` (in a square of the text
/// height, given its colour) and `text` after a small gap, with no frame
/// until the pointer is over it, when a rounded fill appears (darker while
/// pressed). Screen readers (and tests) see a button named `text`.
pub fn toolbar_button(
    ui: &mut egui::Ui,
    text: &str,
    paint_icon: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32),
) -> egui::Response {
    let c = theme::Chrome::of(ui);
    let scale = theme::text_scale(ui);
    let icon = 14.0 * scale;
    let gap = 6.0 * scale;
    let pad = egui::vec2(8.0 * scale, 3.0 * scale);
    let galley = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let size = egui::vec2(
        pad.x * 2.0 + icon + gap + galley.size().x,
        (galley.size().y.max(icon) + pad.y * 2.0).max(ui.spacing().interact_size.y),
    );
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            Some(c.control_pressed)
        } else if response.hovered() || response.has_focus() {
            Some(c.control_hover)
        } else {
            None
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, theme::CONTROL_RADIUS, fill);
        }
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + pad.x, rect.center().y - icon / 2.0),
            egui::vec2(icon, icon),
        );
        paint_icon(ui.painter(), icon_rect, c.text);
        let text_pos = egui::pos2(icon_rect.right() + gap, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, c.text);
    }
    response
}

/// Add a group of widgets that belong together (a label and its drop-down
/// list, a slider) to a wrapping row (`ui.horizontal_wrapped`), starting a
/// new line first when the group would not fit on the current one. egui
/// wraps single widgets itself but not groups, which would otherwise run
/// past the row's right edge. The group's width is remembered from the
/// frame before under `id` (within the row's [`egui::Ui::id`]; give groups
/// whose widths differ different ids). Its height is remembered too, so a
/// group taller than a line (a framed shelf) lines up with its neighbours'
/// tops instead of being centred on the first line's height.
pub fn unbroken<R>(ui: &mut egui::Ui, id: impl std::hash::Hash, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let key = ui.id().with(("unbroken", id));
    let size = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(key));
    let at_line_start = ui.cursor().left() <= ui.max_rect().left() + 0.5;
    if size.is_some_and(|s| s.x > ui.available_size_before_wrap().x) && !at_line_start {
        ui.end_row();
    }
    // As `ui.horizontal`, but starting from the group's own height.
    let height = size.map_or(ui.spacing().interact_size.y, |s| s.y.max(ui.spacing().interact_size.y));
    let initial = egui::vec2(ui.available_size_before_wrap().x, height);
    let shown = ui.allocate_ui_with_layout(initial, egui::Layout::left_to_right(egui::Align::Center), add);
    let drawn = shown.response.rect.size();
    if size.is_none_or(|s| (s - drawn).abs().max_elem() > 0.5) {
        ui.ctx().data_mut(|d| d.insert_temp(key, drawn));
        // Measured for the first time: lay the row out again with it.
        if size.is_none() {
            ui.ctx().request_repaint();
        }
    }
    shown.inner
}

/// A round help button with a question mark, as the platforms' guidelines
/// draw help buttons, named `label` for screen readers and tests. Pointing
/// at it shows `text`; clicking it keeps `text` open on a panel under it
/// until the next click elsewhere.
pub fn help_button(ui: &mut egui::Ui, label: &str, text: &str) -> egui::Response {
    let c = theme::Chrome::of(ui);
    let scale = theme::text_scale(ui);
    let d = 18.0 * scale;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(d, d.max(ui.spacing().interact_size.y)), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            c.control_pressed
        } else if response.hovered() || response.has_focus() {
            c.control_hover
        } else {
            c.control
        };
        let centre = rect.center();
        ui.painter().circle(centre, d / 2.0 - 0.5, fill, egui::Stroke::new(1.0_f32, c.control_edge));
        let font = theme::strong_font(ui, 12.0 * scale);
        ui.painter().text(centre, egui::Align2::CENTER_CENTER, "?", font, c.secondary);
    }
    let id = response.id.with("help_panel");
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let open = ui.memory(|m| m.is_popup_open(id));
    {
        let _look = crate::menus::MenuLook::begin(ui.ctx());
        crate::menus::with_panel_look(ui, |ui| {
            egui::popup::popup_below_widget(ui, id, &response, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                ui.set_max_width(380.0 * scale);
                ui.add(egui::Label::new(text).wrap());
            })
        });
    }
    if open { response } else { response.on_hover_text(text) }
}

/// Floating windows (dialogs, the Settings and script windows, notes) in the
/// window look of [`theme::window_chrome_style`].
pub trait WindowExt {
    /// [`egui::Window::show`] for a window with a close button (`open` set),
    /// with the frame and title bar in the window look and the contents in
    /// the page's style; under the pointer the close cross sits on a round
    /// fill. egui builds a window's frame and title bar from the context's
    /// style, so that style is the window look while the window is shown,
    /// and the page's again inside the contents (menus and lists opened
    /// there read it) and after.
    fn show_dialog<R>(
        self,
        ctx: &egui::Context,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>>;

    /// [`WindowExt::show_dialog`] for a window without a close button (a
    /// question answered by its own buttons).
    fn show_prompt<R>(
        self,
        ctx: &egui::Context,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>>;
}

impl WindowExt for egui::Window<'_> {
    fn show_dialog<R>(
        self,
        ctx: &egui::Context,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>> {
        show_in_window_look(self, ctx, true, add_contents)
    }

    fn show_prompt<R>(
        self,
        ctx: &egui::Context,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> Option<egui::InnerResponse<Option<R>>> {
        show_in_window_look(self, ctx, false, add_contents)
    }
}

/// The window style worked out from the page's style `page` (kept until the
/// page's style changes).
fn window_chrome(ctx: &egui::Context, page: &std::sync::Arc<egui::Style>) -> std::sync::Arc<egui::Style> {
    let id = Id::new("window_chrome_look");
    match ctx.data(|d| d.get_temp::<(std::sync::Arc<egui::Style>, std::sync::Arc<egui::Style>)>(id)) {
        Some((from, chrome)) if std::sync::Arc::ptr_eq(&from, page) => chrome,
        _ => {
            let chrome = std::sync::Arc::new(theme::window_chrome_style(page));
            ctx.data_mut(|d| d.insert_temp(id, (page.clone(), chrome.clone())));
            chrome
        }
    }
}

fn show_in_window_look<R>(
    window: egui::Window<'_>,
    ctx: &egui::Context,
    closable: bool,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<egui::InnerResponse<Option<R>>> {
    /// Puts the page's style back however the window ends.
    struct Restore(egui::Context, std::sync::Arc<egui::Style>);
    impl Drop for Restore {
        fn drop(&mut self) {
            self.0.set_style(self.1.clone());
        }
    }
    let page = ctx.style();
    let chrome = window_chrome(ctx, &page);
    let _restore = Restore(ctx.clone(), page.clone());
    ctx.set_style(chrome.clone());
    window.show(ctx, |ui| {
        ui.ctx().set_style(page.clone());
        ui.set_style(page);
        if closable {
            close_button_backdrop(ui, &chrome);
        }
        add_contents(ui)
    })
}

/// Under the pointer, a round fill behind the window's close cross. egui
/// draws the cross after the contents, so a shape added here, at the start
/// of the contents, lies beneath it. The cross's place follows egui's title
/// bar: a square of the bar's height at its right end, the cross
/// `icon_width` across in the middle.
fn close_button_backdrop(ui: &egui::Ui, chrome: &egui::Style) {
    let layer = ui.layer_id();
    let Some(outer) = ui.ctx().memory(|m| m.area_rect(layer.id)) else { return };
    let heading = chrome.text_styles.get(&egui::TextStyle::Heading).cloned().unwrap_or_default();
    let title_height = ui.ctx().fonts(|f| f.row_height(&heading)).max(chrome.spacing.interact_size.y)
        + chrome.spacing.window_margin.sum().y;
    let inner = outer.shrink(chrome.visuals.window_stroke.width);
    let centre = egui::pos2(inner.right() - title_height / 2.0, inner.top() + title_height / 2.0);
    let button = egui::Rect::from_center_size(centre, egui::Vec2::splat(chrome.spacing.icon_width));
    let (hovered, down) = ui.ctx().input(|i| {
        let over = i.pointer.hover_pos().is_some_and(|p| button.expand(2.0).contains(p));
        (over, over && i.pointer.primary_down())
    });
    let on_top = ui.ctx().input(|i| i.pointer.hover_pos()).and_then(|p| ui.ctx().layer_id_at(p)) == Some(layer);
    if hovered && on_top {
        let c = theme::Chrome::of(ui);
        let fill = if down { c.control_pressed } else { c.control_hover };
        ui.ctx().layer_painter(layer).circle_filled(centre, chrome.spacing.icon_width * 0.95, fill);
    }
}

/// A faint explanatory line.
pub fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).weak().small()).wrap());
}

/// The level of column `i`, or continuous for a missing column.
pub fn level(table: &DataTable, i: usize) -> MeasurementLevel {
    table.column(i).map_or(MeasurementLevel::Continuous, |c| c.level)
}

/// Whether column `i` is numeric and continuous.
pub fn is_continuous(table: &DataTable, i: usize) -> bool {
    table.column(i).is_some_and(|c| c.as_numeric().is_some() && c.level == MeasurementLevel::Continuous)
}

/// Whether column `i` is numeric (any level).
pub fn is_numeric(table: &DataTable, i: usize) -> bool {
    table.column(i).is_some_and(|c| c.as_numeric().is_some())
}

/// Column `i`'s name ("" if there is none).
pub fn name(table: &DataTable, i: usize) -> &str {
    table.column(i).map_or("", |c| c.name.as_str())
}

/// The column dropped on `response` from the sidebar's variable list, if any.
fn dropped_column(response: &egui::Response, table: &DataTable) -> Option<usize> {
    match response.dnd_release_payload::<ColumnDrag>() {
        Some(payload) => table.find(&payload.name),
        // Dragged from the main window onto a dialog in a window of its own.
        None => table.find(&crate::dialog_window::take_forwarded_drop(response)?),
    }
}

/// Height of a column list (remembered per list, changed with its grip).
fn list_height_id(id: Id) -> Id {
    id.with("list_height")
}

#[derive(Clone, Default)]
struct ListState {
    filter: String,
    /// The column clicked last, where a Shift-click range starts.
    anchor: Option<usize>,
}

/// A list of check boxes, one per column `allow`ed, for choosing several
/// columns: a filter box (when the list is long), each column's level
/// badge, Select all / Select none, Shift-click to set a whole range like
/// the clicked box, and columns dragged from the sidebar's variable list
/// are added. `chosen` is indexed by column and grows with the table.
/// Returns whether the choice changed.
pub fn column_list(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    table: &DataTable,
    chosen: &mut Vec<bool>,
    allow: impl Fn(usize) -> bool,
) -> bool {
    let id = ui.id().with(("column_list", id_salt));
    if chosen.len() < table.n_cols() {
        chosen.resize(table.n_cols(), false);
    }
    let mut state: ListState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let allowed: Vec<usize> = (0..table.n_cols()).filter(|&i| allow(i)).collect();
    let mut changed = false;
    let filter = state.filter.to_lowercase();
    let shown: Vec<usize> = allowed
        .iter()
        .copied()
        .filter(|&i| filter.is_empty() || name(table, i).to_lowercase().contains(&filter))
        .collect();
    ui.horizontal(|ui| {
        if allowed.len() > 8 || !state.filter.is_empty() {
            ui.add(
                egui::TextEdit::singleline(&mut state.filter).hint_text("Filter columns").desired_width(em(ui) * 9.0),
            )
            .on_hover_text("Show only columns whose names contain this text");
        }
        let all = !shown.is_empty() && shown.iter().all(|&i| chosen[i]);
        if ui.add_enabled(!all, egui::Button::new("All").small()).on_hover_text("Select every column listed").clicked()
        {
            for &i in &shown {
                chosen[i] = true;
            }
            changed = true;
        }
        let none = shown.iter().all(|&i| !chosen[i]);
        if ui.add_enabled(!none, egui::Button::new("None").small()).on_hover_text("Clear the selection").clicked() {
            for &i in &shown {
                chosen[i] = false;
            }
            changed = true;
        }
        let n = allowed.iter().filter(|&&i| chosen[i]).count();
        ui.label(RichText::new(format!("{n} chosen")).weak().small());
    });
    let height_id = list_height_id(id);
    let default_height = em(ui) * 12.0;
    let height: f32 = ui.data(|d| d.get_temp(height_id)).unwrap_or(default_height);
    // A column dragged from the sidebar can be dropped on the list.
    let dragging = egui::DragAndDrop::has_payload_of_type::<ColumnDrag>(ui.ctx());
    let mut frame = egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(4));
    if dragging {
        frame = frame.stroke(ui.visuals().selection.stroke);
    }
    let shown_list = frame.show(ui, |ui| {
        ui.set_min_width(em(ui) * 14.0);
        egui::ScrollArea::vertical().id_salt(id.with("scroll")).max_height(height).auto_shrink([false, true]).show(
            ui,
            |ui| {
                if allowed.is_empty() {
                    ui.label(RichText::new("No suitable columns in this table").weak());
                } else if shown.is_empty() {
                    ui.label(RichText::new("No column names contain that text").weak());
                }
                for &i in &shown {
                    let mut on = chosen[i];
                    let response = ui
                        .horizontal(|ui| {
                            table_view::level_badge(ui, level(table, i));
                            ui.add(crate::dialog_kit::CheckBox::new(&mut on, name(table, i)))
                        })
                        .inner;
                    if response.changed() {
                        let shift = ui.input(|i| i.modifiers.shift);
                        match state.anchor.filter(|_| shift) {
                            Some(a) => {
                                let (lo, hi) = (a.min(i), a.max(i));
                                for &j in shown.iter().filter(|&&j| j >= lo && j <= hi) {
                                    chosen[j] = on;
                                }
                            }
                            None => chosen[i] = on,
                        }
                        state.anchor = Some(i);
                        changed = true;
                    }
                }
                overflow_cues(ui);
            },
        );
    });
    if let Some(i) = dropped_column(&shown_list.response, table).filter(|&i| allow(i)) {
        chosen[i] = true;
        changed = true;
    }
    // A grip under the list makes it taller or shorter.
    let (rect, grip) =
        ui.allocate_exact_size(egui::vec2(ui.available_width().min(em(ui) * 14.0), 6.0), egui::Sense::drag());
    let grip = grip.on_hover_cursor(egui::CursorIcon::ResizeVertical).on_hover_text("Drag to make the list taller");
    let stroke = if grip.hovered() || grip.dragged() {
        ui.visuals().widgets.active.fg_stroke
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    let c = rect.center();
    ui.painter().line_segment([egui::pos2(c.x - 12.0, c.y), egui::pos2(c.x + 12.0, c.y)], stroke);
    if grip.dragged() {
        let new = (height + grip.drag_delta().y).clamp(em(ui) * 4.0, em(ui) * 60.0);
        ui.data_mut(|d| d.insert_temp(height_id, new));
    }
    ui.data_mut(|d| d.insert_temp(id, state));
    changed
}

/// A drop-down list for choosing one column among those `allow`ed: each
/// entry shows the column's level badge, long lists get a filter box, and
/// a column dragged from the sidebar's variable list onto it is chosen.
/// With `none` (the label of "no column"), the choice can be cleared.
/// Returns whether the choice changed.
pub fn column_choice(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    table: &DataTable,
    slot: &mut Option<usize>,
    allow: impl Fn(usize) -> bool,
    none: Option<&str>,
) -> bool {
    let id = ui.id().with(("column_choice", id_salt));
    let before = *slot;
    if slot.is_some_and(|i| i >= table.n_cols()) {
        *slot = None;
    }
    let allowed: Vec<usize> = (0..table.n_cols()).filter(|&i| allow(i)).collect();
    let selected = match *slot {
        Some(i) => name(table, i).to_owned(),
        None => none.unwrap_or("Choose a column…").to_owned(),
    };
    let filter_id = id.with("filter");
    let response = egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(combo_width(ui))
        .height(em(ui) * 24.0)
        .show_list(ui, |ui| {
            let mut filter: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
            // A filter typed on a longer list stays in view, so it can be cleared.
            if allowed.len() > 12 || !filter.is_empty() {
                let edit = ui.add(egui::TextEdit::singleline(&mut filter).hint_text("Filter columns"));
                if !edit.has_focus() && filter.is_empty() {
                    edit.request_focus();
                }
            }
            if let Some(label) = none {
                let side = table_view::LEVEL_ICON_SIZE * theme::text_scale(ui);
                if crate::menus::icon_choice(ui, slot.is_none(), label, side, |_| {}).clicked() {
                    *slot = None;
                    ui.close_menu();
                }
            }
            let lower = filter.to_lowercase();
            for &i in &allowed {
                if !lower.is_empty() && !name(table, i).to_lowercase().contains(&lower) {
                    continue;
                }
                let side = table_view::LEVEL_ICON_SIZE * theme::text_scale(ui);
                let response = crate::menus::icon_choice(ui, *slot == Some(i), name(table, i), side, |ui| {
                    table_view::level_badge(ui, level(table, i));
                });
                if response.clicked() {
                    *slot = Some(i);
                    ui.close_menu();
                }
            }
            if allowed.is_empty() {
                ui.label(RichText::new("No suitable columns in this table").weak());
            }
            ui.data_mut(|d| d.insert_temp(filter_id, filter));
        })
        .response;
    if let Some(i) = dropped_column(&response, table).filter(|&i| allow(i)) {
        *slot = Some(i);
    }
    *slot != before
}

/// Whether `columns` are all different (ignoring unset roles).
pub fn all_different(columns: &[Option<usize>]) -> bool {
    let set: Vec<usize> = columns.iter().flatten().copied().collect();
    (0..set.len()).all(|a| (a + 1..set.len()).all(|b| set[a] != set[b]))
}

/// The message for the first column given two roles in `roles` (role name,
/// chosen column), naming the column and both roles; `None` when every set
/// role has its own column.
pub fn duplicate_role(table: &DataTable, roles: &[(&str, Option<usize>)]) -> Option<String> {
    roles.iter().enumerate().find_map(|(a, &(first, column))| {
        let column = column?;
        roles[a + 1..].iter().find(|&&(_, other)| other == Some(column)).map(|&(second, _)| {
            format!(
                "“{}” is chosen as both {first} and {second}; each role needs a different column",
                name(table, column)
            )
        })
    })
}

/// "1 column" / "3 columns".
pub fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// Columns `chosen` (by index), in table order.
pub fn chosen_columns(chosen: &[bool]) -> Vec<usize> {
    chosen.iter().enumerate().filter(|(_, c)| **c).map(|(i, _)| i).collect()
}

/// A `Vec<bool>` per column with `columns` set.
pub fn mask(n_cols: usize, columns: &[usize]) -> Vec<bool> {
    let mut m = vec![false; n_cols];
    for &c in columns {
        if c < n_cols {
            m[c] = true;
        }
    }
    m
}

/// A column index from a saved request, kept only if the table has it.
pub fn valid(table: &DataTable, column: usize) -> Option<usize> {
    (column < table.n_cols()).then_some(column)
}

/// Remembered dialog settings, per document and dialog, while the app runs
/// (B2). Kept with the column names they were made for: appending columns
/// keeps them, any other change to the columns forgets them.
#[derive(Default)]
pub struct Memory {
    entries: std::collections::HashMap<MemoryKey, (Vec<String>, Box<dyn std::any::Any>)>,
}

/// Document, dialog type and mode.
type MemoryKey = (u64, std::any::TypeId, String);

/// A dialog whose settings can be remembered, restored, reset, pre-filled
/// and pointed at a report to edit.
pub trait Remember: Clone + 'static {
    /// Distinguishes modes of one dialog type (its window title).
    fn memory_key(&self) -> String;
    /// Edit report `report` (`None`: run as new).
    fn set_edit(&mut self, report: Option<u64>);
    /// Fill the dialog's main column role with the columns selected in the
    /// data grid (called on a fresh dialog only).
    fn prefill(&mut self, _columns: &[usize], _table: &DataTable) {}
}

fn column_names(table: Option<&DataTable>) -> Vec<String> {
    table.map(|t| t.columns().iter().map(|c| format!("{}\u{1f}{:?}", c.name, c.kind())).collect()).unwrap_or_default()
}

impl Memory {
    /// Keep `dialog`'s settings for document `doc` (0 for dialogs that do not
    /// read a table).
    pub fn keep<D: Remember>(&mut self, doc: u64, dialog: &D, table: Option<&DataTable>) {
        let mut d = dialog.clone();
        d.set_edit(None);
        let key = (doc, std::any::TypeId::of::<D>(), d.memory_key());
        self.entries.insert(key, (column_names(table), Box::new(d)));
    }

    /// The settings kept for a dialog like `fresh`, if its columns are still
    /// there; otherwise `fresh`, pre-filled with the grid's `selected` columns.
    pub fn recall<D: Remember>(&self, doc: u64, fresh: D, table: Option<&DataTable>, selected: &[usize]) -> D {
        let key = (doc, std::any::TypeId::of::<D>(), fresh.memory_key());
        if let Some((names, kept)) = self.entries.get(&key) {
            let now = column_names(table);
            if now.len() >= names.len() && now[..names.len()] == names[..] {
                if let Some(d) = kept.downcast_ref::<D>() {
                    return d.clone();
                }
            }
        }
        let mut fresh = fresh;
        if let Some(table) = table {
            if !selected.is_empty() {
                fresh.prefill(selected, table);
            }
        }
        fresh
    }

    /// Forget document `doc`'s settings (its columns moved or it closed).
    pub fn forget(&mut self, doc: u64) {
        self.entries.retain(|k, _| k.0 != doc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Remembered column facts follow edits to the table.
    #[test]
    fn remembered_column_facts_follow_edits() {
        use stat_data::{CellValue, Column};
        let mut table =
            DataTable::new("t", vec![Column::numeric("n", vec![1.0, 2.0, 2.0]), Column::numeric("x", vec![0.5, 1.0, 2.0])])
                .unwrap();
        assert!(is_count(&table, 0));
        assert!(!is_count(&table, 1));
        assert_eq!(crate::phase2_dialogs::distinct_values(&table, 0, 3), ["1", "2"]);
        table.set_value(0, 0, CellValue::Number(1.5)).unwrap();
        assert!(!is_count(&table, 0), "a fraction is not a count");
        assert_eq!(crate::phase2_dialogs::distinct_values(&table, 0, 3), ["1.5", "2"]);
        let ctx = egui::Context::default();
        let id = Id::new("t");
        assert_eq!(*cached(&ctx, id, 1, || 10), 10);
        assert_eq!(*cached(&ctx, id, 1, || 20), 10, "same key, kept");
        assert_eq!(*cached(&ctx, id, 2, || 30), 30, "new key, made again");
    }

    /// `distinct_cut` with room for `max` characters.
    fn cut(text: &str, siblings: &[&str], max: usize) -> String {
        distinct_cut(text, siblings.iter().copied(), |t| t.chars().count() <= max)
    }

    #[test]
    fn distinct_cut_keeps_whole_names_that_fit() {
        assert_eq!(cut("Yield", &["Yield 2"], 20), "Yield");
    }

    #[test]
    fn distinct_cut_cuts_lone_names_at_the_end() {
        assert_eq!(cut("Catalyst experiment (simulated)", &["Bearings"], 20), "Catalyst experiment…");
        assert_eq!(cut("Catalyst experiment (simulated)", &[], 12), "Catalyst ex…");
    }

    #[test]
    fn distinct_cut_tells_siblings_apart() {
        let a = "Linear model: Yield ~ Temperature + Time + Pressure";
        let b = "Linear model: Yield ~ Temperature + Time + Catalyst";
        let (ca, cb) = (cut(a, &[a, b], 32), cut(b, &[a, b], 32));
        assert_ne!(ca, cb, "{ca} / {cb}");
        assert!(ca.starts_with("Linear model: …") && ca.ends_with("Pressure"), "{ca}");
        assert!(cb.ends_with("Catalyst"), "{cb}");
        assert!(ca.chars().count() <= 32);
    }

    #[test]
    fn distinct_cut_widens_context_to_the_left_while_it_fits() {
        let a = "Linear model: Yield ~ Temperature + Time + Pressure";
        let b = "Linear model: Yield ~ Temperature + Time + Catalyst";
        assert_eq!(cut(a, &[b], 33), "Linear model: …Time + Pressure");
    }

    #[test]
    fn distinct_cut_never_splits_numbers() {
        let a = "Control chart of Diameter for batch 1234567";
        let shown = cut(a, &[], 41);
        assert_eq!(shown, "Control chart of Diameter for batch…");
        let b = "Control chart of Diameter for batch 1234568";
        let (ca, cb) = (cut(a, &[b], 24), cut(b, &[a], 24));
        assert_ne!(ca, cb);
        assert!(ca.ends_with("1234567") && cb.ends_with("1234568"), "{ca} / {cb}");
    }

    #[test]
    fn distinct_cut_falls_back_to_an_end_cut_when_very_narrow() {
        let a = "Linear model: Yield ~ Temperature + Time + Pressure";
        let b = "Linear model: Yield ~ Temperature + Time + Catalyst";
        let shown = cut(a, &[b], 8);
        assert!(shown.chars().count() <= 8, "{shown}");
        assert!(shown.ends_with('…'));
    }

    #[test]
    fn rows_note_counts_excluded_rows() {
        assert_eq!(rows_note(RowCounts { total: 48, excluded: 0 }), "48 rows");
        assert_eq!(rows_note(RowCounts { total: 48, excluded: 2 }), "46 of 48 rows (2 excluded)");
        assert_eq!(rows_note(RowCounts { total: 1, excluded: 0 }), "1 row");
    }

    #[test]
    fn duplicate_role_names_the_column_and_both_roles() {
        let table = DataTable::new(
            "t",
            vec![
                stat_data::Column::numeric("Width", vec![1.0, 2.0]),
                stat_data::Column::numeric("Batch", vec![1.0, 1.0]),
            ],
        )
        .unwrap();
        let roles = [("Measurement", Some(0)), ("Subgroup ID", None), ("Phase", Some(1))];
        assert_eq!(duplicate_role(&table, &roles), None);
        let roles = [("Measurement", Some(0)), ("Subgroup ID", Some(1)), ("Phase", Some(0))];
        let message = duplicate_role(&table, &roles).expect("a duplicate");
        assert!(message.contains("“Width”") && message.contains("Measurement and Phase"), "{message}");
    }

    #[test]
    fn all_different_ignores_unset_roles() {
        assert!(all_different(&[Some(1), None, Some(2), None]));
        assert!(!all_different(&[Some(1), Some(1)]));
    }

    #[derive(Clone)]
    struct Fake {
        n: usize,
        edit: Option<u64>,
        pre: Vec<usize>,
    }

    impl Remember for Fake {
        fn memory_key(&self) -> String {
            "fake".into()
        }
        fn set_edit(&mut self, report: Option<u64>) {
            self.edit = report;
        }
        fn prefill(&mut self, columns: &[usize], _: &DataTable) {
            self.pre = columns.to_vec();
        }
    }

    #[test]
    fn memory_keeps_settings_while_columns_are_only_appended() {
        let mut table = DataTable::new("t", vec![stat_data::Column::numeric("a", vec![1.0])]).unwrap();
        let mut memory = Memory::default();
        let fresh = || Fake { n: 0, edit: None, pre: Vec::new() };
        memory.keep(1, &Fake { n: 5, edit: Some(9), pre: Vec::new() }, Some(&table));
        let back = memory.recall(1, fresh(), Some(&table), &[0]);
        assert_eq!((back.n, back.edit), (5, None), "kept, but not as an edit");
        assert!(back.pre.is_empty(), "kept settings are not pre-filled");
        assert_eq!(memory.recall(2, fresh(), Some(&table), &[]).n, 0, "per document");
        table.insert_column(1, stat_data::Column::numeric("b", vec![2.0])).unwrap();
        assert_eq!(memory.recall(1, fresh(), Some(&table), &[]).n, 5, "appended column");
        let other = DataTable::new("t", vec![stat_data::Column::numeric("z", vec![1.0])]).unwrap();
        let back = memory.recall(1, fresh(), Some(&other), &[0]);
        assert_eq!((back.n, back.pre), (0, vec![0]), "different columns: fresh and pre-filled");
        memory.forget(1);
        assert_eq!(memory.recall(1, fresh(), Some(&table), &[]).n, 0);
    }
}

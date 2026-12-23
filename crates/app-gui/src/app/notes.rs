//! Project notes: free text kept with each project and saved in its file.
//!
//! The sidebar shows the notes of the project the menus act on (the active
//! document's), below the row counts, so working in another project's table
//! switches to that project's notes. The notes can move into a window of
//! their own, which follows the active project in the same way; closing it
//! (or "Back to sidebar") puts them back in the sidebar.

use super::*;

/// Id of the notes window's viewport.
fn notes_viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("project_notes")
}

/// Hint shown in an empty notes box.
const NOTES_HINT: &str = "Notes about this project: what the data are, decisions, things to check. Saved with the \
                          project.";

/// Height of the sidebar's notes box, in points, until it is dragged.
pub(super) const NOTES_DEFAULT_HEIGHT: f32 = 240.0;
/// The shortest the sidebar's notes box can be dragged, in points.
pub(super) const NOTES_MIN_HEIGHT: f32 = 60.0;
/// Room (points) the sidebar keeps for its variable list and the lines
/// above the notes when the notes box is dragged taller.
const NOTES_SIDEBAR_RESERVE: f32 = 200.0;

/// Id of the grip above the sidebar's notes box.
fn notes_grip_id() -> egui::Id {
    egui::Id::new("sidebar_notes_grip")
}

/// The notes box: a multi-line editor of `notes` at least `height` points
/// tall, filling the width; longer notes scroll inside it.
fn notes_editor(ui: &mut egui::Ui, notes: &mut String, height: f32, salt: impl std::hash::Hash + Copy) -> egui::Response {
    egui::ScrollArea::vertical()
        .id_salt(("notes_scroll", salt))
        .max_height(height)
        // At least `height` even where the room left is less (the sidebar's
        // footer grows to fit it on the next frame).
        .min_scrolled_height(height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(notes)
                    .id_salt(salt)
                    .hint_text(NOTES_HINT)
                    .desired_rows(1)
                    .min_size(egui::vec2(0.0, height))
                    .desired_width(f32::INFINITY),
            )
            .on_hover_text("Saved with the project; the first line shows beside it in the start page's recent projects")
        })
        .inner
}

/// The grip at the top of the sidebar's notes box: dragging it up makes the
/// box taller, down shorter. Returns the drag's response.
fn notes_grip(ui: &mut egui::Ui) -> egui::Response {
    let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), 8.0));
    let grip = ui
        .interact(rect, notes_grip_id(), egui::Sense::drag())
        .on_hover_cursor(egui::CursorIcon::ResizeVertical)
        .on_hover_text("Drag to make the notes taller or shorter");
    let stroke = if grip.hovered() || grip.dragged() {
        egui::Stroke::new(2.0_f32, ui.visuals().widgets.active.fg_stroke.color)
    } else {
        egui::Stroke::new(2.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color)
    };
    let c = rect.center();
    ui.painter().line_segment([egui::pos2(c.x - 14.0, c.y), egui::pos2(c.x + 14.0, c.y)], stroke);
    grip.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Resize notes"));
    grip
}

impl StatsApp {
    /// The project whose notes the sidebar and the notes window show: the
    /// active document's.
    fn notes_project(&self) -> Option<u64> {
        self.documents.get(self.active).map(|d| d.project)
    }

    /// The sidebar's Notes section: a heading with a button that moves the
    /// notes into a window of their own, then the notes (or, while they are
    /// in their window, a line saying so and a button to bring them back).
    ///
    /// The notes box is as tall as last dragged (its grip sits at its top
    /// edge), at most `room` points less what the rest of the sidebar needs.
    pub(super) fn notes_section(&mut self, ui: &mut egui::Ui, room: f32) {
        let Some(project) = self.notes_project() else { return };
        let name = self.project_name(project);
        let has_notes = self.project(project).is_some_and(|p| !p.notes.trim().is_empty());
        // Folded until opened (or when the project has none), so empty notes
        // do not take the sidebar; the choice holds for every project.
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
            ui.ctx(),
            ui.make_persistent_id("sidebar_notes"),
            has_notes,
        );
        let open = state.is_open();
        ui.horizontal(|ui| {
            let tip = format!("Notes kept with the project “{name}”; click to show or fold them");
            let chevron = crate::dialog_kit::fold_toggle(ui, open, "Notes").on_hover_text(&tip);
            let heading = ui.add(egui::Label::new(theme::kicker_text(ui, "Notes")).sense(egui::Sense::click()));
            if chevron.clicked() || heading.on_hover_text(tip).clicked() {
                state.toggle(ui);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.notes_window && notes_window_button(ui).clicked() {
                    self.notes_window = true;
                }
            });
        });
        state.store(ui.ctx());
        if self.notes_window {
            ui.label(RichText::new("In a window of their own").weak().small());
            ui.horizontal(|ui| {
                if ui.small_button("Show window").clicked() {
                    ui.ctx().send_viewport_cmd_to(notes_viewport(), egui::ViewportCommand::Focus);
                }
                if ui.small_button("Back to sidebar").clicked() {
                    self.notes_window = false;
                }
            });
            return;
        }
        if !state.is_open() {
            return;
        }
        let most = (room - NOTES_SIDEBAR_RESERVE).max(NOTES_MIN_HEIGHT);
        let height = self.settings.notes_height.map_or(NOTES_DEFAULT_HEIGHT, f32::from).clamp(NOTES_MIN_HEIGHT, most);
        let grip = notes_grip(ui);
        if grip.dragged() {
            // Up is taller: the box is pinned to the sidebar's bottom edge.
            let new = (height - grip.drag_delta().y).clamp(NOTES_MIN_HEIGHT, most);
            self.settings.notes_height = Some(new.round().clamp(0.0, f32::from(u16::MAX)) as u16);
            self.notes_resizing = true;
        } else if std::mem::take(&mut self.notes_resizing) {
            // Remember the height for next time once the drag ends.
            if let Err(e) = save_settings(&self.settings) {
                self.error(format!("The notes' height could not be saved for next time: {e}"));
            }
        }
        if let Some(p) = self.project_mut(project) {
            notes_editor(ui, &mut p.notes, height, ("project_notes", project));
        }
    }

    /// The notes window, while the notes are in a window of their own: the
    /// active project's name and its notes filling the window.
    pub(super) fn show_notes_window(&mut self, ctx: &egui::Context) {
        if !self.notes_window {
            return;
        }
        let project = self.notes_project();
        let name = project.map(|p| self.project_name(p));
        let title = name.as_ref().map_or_else(|| "Notes".to_owned(), |n| format!("Notes — {n}"));
        let builder = egui::ViewportBuilder::default()
            .with_title(&title)
            .with_inner_size([420.0, 360.0])
            .with_min_inner_size([240.0, 160.0]);
        let (mut open, mut back) = (true, false);
        ctx.show_viewport_immediate(notes_viewport(), builder, |ctx, class| {
            let mut contents = |ui: &mut egui::Ui| {
                ui.horizontal(|ui| {
                    match &name {
                        Some(name) => ui.label(RichText::new(name).strong()),
                        None => ui.label(RichText::new("No project is open").weak()),
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button("Back to sidebar")
                            .on_hover_text("Close this window and show the notes in the sidebar again")
                            .clicked()
                        {
                            back = true;
                        }
                    });
                });
                ui.label(RichText::new("Shows the notes of the project you are working in.").weak().small());
                let Some(project) = project else { return };
                let height = (ui.available_height() - 8.0).max(NOTES_MIN_HEIGHT);
                if let Some(p) = self.project_mut(project) {
                    notes_editor(ui, &mut p.notes, height, ("project_notes_window", project));
                }
            };
            if class == egui::ViewportClass::Embedded {
                egui::Window::new(&title)
                    .id(egui::Id::new("project_notes_window"))
                    .open(&mut open)
                    .default_size([420.0, 360.0])
                    .collapsible(false)
                    .resizable(true)
                    .show_dialog(ctx, |ui| contents(ui));
            } else {
                egui::CentralPanel::default().show(ctx, |ui| contents(ui));
                if ctx.input(|i| i.viewport().close_requested()) {
                    open = false;
                }
            }
        });
        if !open || back {
            self.notes_window = false;
        }
    }
}

/// The small button beside the Notes heading that moves the notes into a
/// window of their own: the window glyph, named for screen readers and tests.
fn notes_window_button(ui: &mut egui::Ui) -> egui::Response {
    let response = ui.small_button("\u{2003}").on_hover_text("Show the notes in a window of their own");
    let size = 12.0 * theme::text_scale(ui);
    let glyph = egui::Rect::from_center_size(response.rect.center(), egui::vec2(size, size));
    let color = ui.style().interact(&response).text_color();
    theme::paint_window_glyph(ui.painter(), glyph, color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Notes in their own window"));
    response
}

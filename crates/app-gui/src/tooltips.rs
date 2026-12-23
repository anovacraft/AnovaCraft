//! Tooltips that never swallow a click.
//!
//! egui puts a control's tooltip just below it (or above it), over the
//! controls next to it, and a tooltip on screen takes the pointer: a press
//! that lands on one goes nowhere. egui hides the tooltip once the pointer
//! leaves its control, but it decides what a press hits from the frame
//! before, so moving onto the next menu item and clicking straight away
//! (both in one frame, as happens whenever a frame takes a moment) still hit
//! the tooltip and lost the click. Here a press that would land on a tooltip
//! still on screen is held back for one frame, in which the tooltip goes
//! (the pointer has left its control), and then reaches the control under it.

use eframe::egui;

/// Before each frame of the main window: holds back a press that would land
/// on a tooltip still on screen, with the events after it, keeping them in
/// `held`; the next call delivers them first, after the frame in between
/// has taken the tooltip away.
pub fn hold_press_on_tooltip(ctx: &egui::Context, raw: &mut egui::RawInput, held: &mut Vec<egui::Event>) {
    if !held.is_empty() {
        let mut events = std::mem::take(held);
        events.append(&mut raw.events);
        raw.events = events;
        return;
    }
    let on_tooltip = |pos: egui::Pos2| ctx.layer_id_at(pos).is_some_and(|layer| layer.order == egui::Order::Tooltip);
    let press = raw
        .events
        .iter()
        .position(|e| matches!(e, egui::Event::PointerButton { pressed: true, pos, .. } if on_tooltip(*pos)));
    if let Some(i) = press {
        *held = raw.events.split_off(i);
        ctx.request_repaint();
    }
}

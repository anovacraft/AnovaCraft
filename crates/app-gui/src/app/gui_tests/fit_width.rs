//! Reports fit the width of their window: the results scroll up and down
//! only. Long section titles and rows of controls wrap, Response Explorer
//! panels wrap onto more rows, and anything still wider than the pane
//! scrolls sideways inside its own section.

use super::*;
use crate::report_view::{OVERFLOWS, WidthOverflow};

/// Width of the window the samples are opened in: narrower than a
/// laptop's screen, so the reports' pane is under 600 points wide.
const NARROW: f32 = 900.0;

/// The left edge and width of the reports' pane, as the plots see it.
fn pane(gui: &Gui) -> (f32, f32) {
    gui.harness
        .ctx
        .data(|d| d.get_temp::<(f32, f32)>(crate::plot_size::report_frame_id()))
        .expect("the results are shown")
}

/// Scroll the results down by `steps` turns of the wheel.
fn scroll_down(gui: &mut Gui, steps: usize) {
    for _ in 0..steps {
        let events = &mut gui.harness.input_mut().events;
        events.push(egui::Event::PointerMoved(egui::pos2(NARROW * 0.6, 450.0)));
        events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -500.0),
            modifiers: egui::Modifiers::NONE,
        });
        gui.harness.run_steps(3);
    }
}

/// Scroll the narrow window's results until the section headed `label` is
/// near the top (reports far below the view are not drawn until reached).
fn scroll_to(gui: &mut Gui, label: &str) {
    let heading = |n: &Node<'_>| n.role() != Role::Label && n.label().as_deref() == Some(label);
    for _ in 0..60 {
        let step = match gui.harness.query_by(heading) {
            Some(n) => n.raw_bounds().expect("the heading has a position").y0 as f32 - 150.0,
            None => 300.0,
        };
        if step.abs() < 100.0 {
            return;
        }
        let events = &mut gui.harness.input_mut().events;
        events.push(egui::Event::PointerMoved(egui::pos2(NARROW * 0.6, 450.0)));
        events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -step.clamp(-300.0, 300.0)),
            modifiers: egui::Modifiers::NONE,
        });
        gui.harness.run_steps(8);
    }
    panic!("could not scroll {label} into view");
}

/// Sample `n` in a narrow window with every report and section open,
/// scrolled through from top to bottom: what ran past its box once the
/// layout had settled (the first frames measure groups and fit plots).
fn overflows_of_sample(n: usize) -> Vec<WidthOverflow> {
    let mut gui = Gui::start();
    gui.harness.set_size(egui::vec2(NARROW, 800.0));
    gui.perform(Action::OpenSample(n));
    gui.results();
    if gui.harness.query_by_label("Expand all").is_some() {
        gui.click("Expand all");
    }
    gui.run();
    let id = egui::Id::new(OVERFLOWS);
    gui.harness.ctx.data_mut(|d| d.remove::<Vec<WidthOverflow>>(id));
    let active = gui.app().active;
    let total: f32 = gui.app().documents[active].reports.iter().filter_map(|r| r.drawn_size()).map(|s| s.y).sum();
    scroll_down(&mut gui, ((total / 500.0) as usize + 2).min(300));
    gui.harness.ctx.data_mut(|d| d.remove_temp::<Vec<WidthOverflow>>(id)).unwrap_or_default()
}

/// Every `of`th sample from `part`: none of its reports, expanded, runs
/// wider than the pane or than the section it sits in.
fn samples_fit(part: usize, of: usize) {
    let mut found: Vec<String> = Vec::new();
    for (n, sample) in app_model::sample::catalog().iter().enumerate().filter(|(n, _)| n % of == part) {
        for (what, content, width) in overflows_of_sample(n) {
            let line = format!("{}: {what} is {content:.0} wide in {width:.0}", sample.name);
            if !found.contains(&line) {
                found.push(line);
            }
        }
    }
    assert!(found.is_empty(), "contents wider than their box:\n{}", found.join("\n"));
}

#[test]
fn sample_reports_fit_a_narrow_window_1() {
    samples_fit(0, 4);
}

#[test]
fn sample_reports_fit_a_narrow_window_2() {
    samples_fit(1, 4);
}

#[test]
fn sample_reports_fit_a_narrow_window_3() {
    samples_fit(2, 4);
}

#[test]
fn sample_reports_fit_a_narrow_window_4() {
    samples_fit(3, 4);
}

/// The screen rectangle of an accessibility node.
fn rect(node: &Node<'_>) -> egui::Rect {
    let b = node.raw_bounds().expect("the control has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

/// A Response Explorer with forty factors lays its panels out in rows
/// within the pane (they used to run off in one row seven thousand points
/// long), each row as full as the panels' smallest width allows.
#[test]
fn explorer_panels_wrap_into_rows_within_the_pane() {
    let mut gui = Gui::start();
    gui.harness.set_size(egui::vec2(NARROW, 800.0));
    let n = app_model::sample::catalog().iter().position(|s| s.name.starts_with("Fuel spectra")).expect("the sample");
    gui.perform(Action::OpenSample(n));
    gui.results();
    scroll_to(&mut gui, "Response Explorer");
    let panels: Vec<egui::Rect> =
        gui.harness.get_all_by(|n| n.label().is_some_and(|l| l.starts_with("Profile of "))).map(|n| rect(&n)).collect();
    assert_eq!(panels.len(), 40, "a panel per predictor");
    let (left, width) = pane(&gui);
    for p in &panels {
        assert!(p.right() <= left + width + 0.5, "panel {p:?} runs past the pane's right edge {}", left + width);
    }
    let mut tops: Vec<f32> = panels.iter().map(|p| p.top().round()).collect();
    tops.dedup();
    assert!(tops.len() >= 10, "the panels wrap onto rows: {tops:?}");
    let first_row = panels.iter().filter(|p| (p.top() - panels[0].top()).abs() < 0.5).count();
    assert!(first_row >= 2 && 40usize.div_ceil(first_row) == tops.len(), "{first_row} to a row in {} rows", tops.len());
    gui.shot("explorer-panels-wrap");
}

/// A section title longer than the pane is wide wraps onto a second line
/// instead of widening the report.
#[test]
fn long_section_titles_wrap() {
    let mut gui = Gui::start();
    gui.harness.set_size(egui::vec2(NARROW, 800.0));
    let n =
        app_model::sample::catalog().iter().position(|s| s.name.starts_with("Pump failure modes")).expect("the sample");
    gui.perform(Action::OpenSample(n));
    gui.results();
    let title = |n: &Node<'_>| {
        n.role() != Role::Label && n.label().is_some_and(|l| l.starts_with("Cumulative Incidence by Failure mode"))
    };
    let header = rect(&gui.harness.get_by(title));
    let (left, width) = pane(&gui);
    let line = gui.harness.ctx.style().text_styles[&egui::TextStyle::Body].size;
    assert!(header.right() <= left + width + 0.5, "the header {header:?} ends inside the pane");
    assert!(header.height() > 2.0 * line, "the title takes two lines or more: {header:?}");
}

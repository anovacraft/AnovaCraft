//! Model explanations in predictive model reports: the ⋯ Options menu turns
//! on partial dependence with ICE curves (optionally centred) and Shapley
//! values; "Explain the selected row" breaks down the first selected row,
//! "Save Shapley values" adds one column per predictor, and the options are
//! kept with the report. The "Home heating energy" sample opens with both.

use super::*;

fn first_report_saved(gui: &Gui) -> app_model::SavedReport {
    gui.app().documents[gui.app().active].reports[0].saved()
}

fn explain(gui: &Gui) -> app_model::ExplainOptions {
    first_report_saved(gui).predictive_profilers().expect("a predictive report").explain
}

fn wheel(gui: &mut Gui, dy: f32) {
    let events = &mut gui.harness.input_mut().events;
    events.push(egui::Event::PointerMoved(egui::pos2(900.0, 1000.0)));
    events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, dy),
        modifiers: egui::Modifiers::NONE,
    });
    gui.harness.run_steps(12);
}

/// Scroll the reports back to the first one.
fn to_top(gui: &mut Gui) {
    for _ in 0..40 {
        wheel(gui, 2000.0);
    }
    gui.harness.input_mut().events.push(egui::Event::PointerGone);
    gui.harness.run_steps(4);
}

/// Scroll the reports down from the top until text starting with `label`
/// is painted.
fn shows_after_scrolling(gui: &mut Gui, label: &str) -> bool {
    to_top(gui);
    for _ in 0..80 {
        if gui.painted_text().iter().any(|t| t.starts_with(label)) {
            return true;
        }
        wheel(gui, -500.0);
    }
    false
}

fn open_options(gui: &mut Gui) {
    to_top(gui);
    let options = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("⋯ Options");
    gui.harness.get_all_by(options).next().expect("a report").simulate_click();
    gui.run();
}

#[test]
fn options_menu_turns_on_partial_dependence_and_shapley_values() {
    let mut gui = Gui::with_sample("Loan applications");
    gui.harness.set_size(egui::vec2(1500.0, 1600.0));
    gui.results();
    assert!(matches!(first_report_saved(&gui), app_model::SavedReport::DecisionTree { .. }));
    assert!(!gui.shows("Shapley Value Summary"), "off by default");

    open_options(&mut gui);
    assert_eq!(gui.widget("Shapley values").role(), Role::CheckBox, "a switch");
    assert!(gui.widget("Centre the curves at the first value").is_disabled(), "only with partial dependence");
    gui.click("Shapley values");
    assert!(explain(&gui).shapley);
    // The row button waits for a selection.
    assert!(gui.widget("Explain the selected row").is_disabled());
    gui.click("Partial dependence with ICE curves");
    gui.click("Centre the curves at the first value");
    assert_eq!(
        explain(&gui),
        app_model::ExplainOptions { partial_dependence: true, centred: true, shapley: true, row: None }
    );
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    gui.results();
    gui.shot("report-model-explanation");
    for part in ["Partial Dependence: Credit history", "Shapley Value Summary", "Shapley Values by Row"] {
        assert!(shows_after_scrolling(&mut gui, part), "{part}: {:?}", gui.painted_text());
    }

    // Explain a selected training row.
    let doc = &gui.app().documents[gui.app().active];
    let roles = doc.table.find("Validation").unwrap();
    let row = (0..doc.table.n_rows()).find(|&r| doc.table.column(roles).unwrap().level_text(r) == "Training").unwrap();
    let active = gui.app().active;
    gui.app_mut().documents[active].rows.select([row, row + 1], stat_data::SelectionMode::Replace);
    gui.run();
    open_options(&mut gui);
    gui.click("Explain the selected row");
    assert_eq!(explain(&gui).row, Some(row));
    gui.results();
    let title = format!("Shapley Values for Row {}", row + 1);
    assert!(shows_after_scrolling(&mut gui, &title), "{:?}", gui.painted_text());

    // Save the values: one column per predictor.
    let before = gui.app().documents[active].table.n_cols();
    open_options(&mut gui);
    gui.click("Save Shapley values");
    gui.run();
    let table = &gui.app().documents[active].table;
    assert_eq!(table.n_cols(), before + 6);
    let c = table.find("Shapley Credit history").expect("saved");
    assert!(table.column(c).unwrap().as_numeric().unwrap()[row].is_finite());

    // The options are kept with the report in the project file.
    let doc = &gui.app().documents[active];
    let json = app_model::project::report_to_json(&doc.reports[0].saved(), &doc.table);
    assert!(json.get("explain").is_some());
}

#[test]
fn home_energy_sample_opens_with_explanations() {
    let mut gui = Gui::with_sample("Home heating energy");
    gui.harness.set_size(egui::vec2(1500.0, 2400.0));
    gui.results();
    gui.shot("report-home-energy-explained");
    for part in ["Partial Dependence: Outdoor temperature (°C)", "Shapley Value Summary"] {
        assert!(shows_after_scrolling(&mut gui, part), "{part}: {:?}", gui.painted_text());
    }
    assert!(gui.painted_text().iter().any(|t| t.contains("TreeSHAP")), "{:?}", gui.painted_text());
}

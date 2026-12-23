//! The data table's display features: value labels, colour and marker by
//! column, columns shown on hover, and the small charts under the grid's
//! headings.

use super::*;

/// Press and release the primary button at `at`.
fn click_at(gui: &mut Gui, at: egui::Pos2) {
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(at));
    gui.harness.step();
    gui.harness.input_mut().events.push(button(at, true));
    gui.harness.step();
    gui.harness.input_mut().events.push(button(at, false));
    gui.run();
}

fn clinical() -> Gui {
    Gui::with_sample("Clinical visits")
}

fn column(gui: &Gui, name: &str) -> usize {
    gui.app().documents[gui.app().active].table.find(name).expect("sample column")
}

/// The grid shows value labels in place of the stored values (Stored
/// values shows the codes); the Value labels dialog renames a level, the
/// model report follows, and Undo puts the old label back.
#[test]
fn value_labels_show_in_the_grid_and_rename_levels() {
    let mut gui = clinical();
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    assert!(gui.shows("Placebo") && gui.shows("Female"), "the grid shows labels");
    gui.shot("value-labels-grid");
    gui.click("Stored values");
    assert!(!gui.painted_text().iter().any(|t| t == "Placebo"), "the codes are shown instead");
    gui.click("Stored values");

    let arm = column(&gui, "Arm");
    gui.app_mut().documents[active].grid.place_cursor(0, arm);
    gui.menu(&["Data", "Value labels…"]);
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Value labels").is_some());
    let field = |n: &Node<'_>| n.role() == Role::TextInput && n.label().as_deref() == Some("Label for 1");
    gui.harness.get_by(field).click();
    gui.run();
    gui.harness.get_by(field).key_press(egui_kittest::kittest::Key::End);
    gui.harness.get_by(field).type_text(" drug");
    gui.run();
    gui.shot("dialog-value-labels");
    gui.click("Apply");
    let labels = &gui.app().documents[active].table.columns()[arm].value_labels;
    assert_eq!(labels.get("1").map(String::as_str), Some("Active drug"), "{labels:?}");
    let model = gui.app().documents[active].reports.iter().find(|r| r.title().starts_with("Linear Model")).expect("the model");
    let sections = format!("{:?}", model.for_export().sections);
    assert!(sections.contains("Active drug"), "the model names the new label");
    gui.grid(vec![GridRequest::Undo]);
    let labels = &gui.app().documents[active].table.columns()[arm].value_labels;
    assert_eq!(labels.get("1").map(String::as_str), Some("Active"));
}

/// Typing a label into a labelled column's cell stores the value it names.
#[test]
fn typing_a_label_stores_its_value() {
    let mut gui = clinical();
    let arm = column(&gui, "Arm");
    gui.grid(vec![GridRequest::SetCell { row: 0, column: arm, text: "Active".into() }]);
    let col = &gui.app().documents[gui.app().active].table.columns()[arm];
    assert_eq!(col.cell_text(0), "1");
    assert_eq!(col.level_text(0), "Active");
}

/// Data ▸ Row states ▸ Colour and marker by column… colours every row by a
/// column's level, report plots key the colours by level, and Clear row
/// colours and markers removes them.
#[test]
fn rows_take_colours_and_markers_from_a_column() {
    let mut gui = clinical();
    let active = gui.app().active;
    gui.menu(&["Data", "Row states", "Colour and marker by column…"]);
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Colour and marker by column").is_some());
    gui.choose("Colour and marker by column", 0, "Arm");
    assert!(gui.shows("Placebo") && gui.shows("Active"), "the dialog previews the levels");
    gui.shot("dialog-color-by-column");
    gui.click("Apply");
    let rows = &gui.app().documents[active].rows;
    assert_eq!(rows.style_column(), Some("Arm"));
    assert!((0..rows.len()).all(|r| rows.color(r).is_some() && rows.marker(r).is_some()));
    assert_ne!(rows.marker(0), rows.marker(1), "the two arms differ in marker as well as colour");
    // Tall enough for the sample's first plot and its key.
    gui.harness.set_size(egui::vec2(1360.0, 1600.0));
    gui.results();
    assert!(gui.painted_text().iter().any(|t| t == "Arm = Placebo"), "{:?}", gui.painted_text());
    gui.shot("row-colours-in-plot");
    gui.menu(&["Data", "Row states", "Clear row colours and markers"]);
    let rows = &gui.app().documents[active].rows;
    assert!(!rows.has_row_styles() && rows.style_column().is_none());
}

/// A column's right-click menu sets it to show on hover; point tooltips
/// then list its value.
#[test]
fn columns_shown_on_hover_join_point_tooltips() {
    let mut gui = clinical();
    let active = gui.app().active;
    let sex = column(&gui, "Sex");
    gui.grid(vec![GridRequest::SetHover(sex, true)]);
    let table = &gui.app().documents[active].table;
    assert!(table.columns()[sex].hover);
    let lines = crate::report_view::hover_lines(table, 0);
    assert!(lines.contains("Patient: P001"), "{lines}");
    assert!(lines.contains("Sex: Female") || lines.contains("Sex: Male"), "{lines}");
    gui.grid(vec![GridRequest::Undo]);
    assert!(!gui.app().documents[active].table.columns()[sex].hover);
}

/// Filled rectangles painted inside `area` in the last frame, with their fill.
fn filled_rects(gui: &Gui, area: egui::Rect) -> Vec<(egui::Rect, egui::Color32)> {
    fn collect(shape: &egui::Shape, out: &mut Vec<(egui::Rect, egui::Color32)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            egui::Shape::Rect(r) => out.push((r.rect, r.fill)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    gui.harness.output().shapes.iter().for_each(|s| collect(&s.shape, &mut out));
    out.retain(|(r, _)| area.expand(0.5).contains_rect(*r));
    out
}

/// Column charts show under each heading from the start (the toolbar's
/// Column charts turns them off and on again); the bar under the pointer
/// lights up, and clicking a bar selects that level's rows.
#[test]
fn heading_charts_select_the_rows_of_a_bar() {
    let mut gui = clinical();
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    assert!(gui.shows("Chart of Arm") && gui.shows("Chart of Baseline SBP"), "on by default");
    assert_eq!(gui.widget("Column charts").toggled(), Some(egui::accesskit::Toggled::True));
    gui.click("Column charts");
    assert!(!gui.shows("Chart of Arm"), "turned off");
    gui.click("Column charts");
    assert!(gui.shows("Chart of Arm"), "and on again");
    let chart = gui.harness.get_by_label("Chart of Arm");
    let b = chart.raw_bounds().expect("the chart has a position");
    let area = egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
    // Two bars (Active, Placebo): the left one is Active.
    let at = egui::pos2((b.x0 + (b.x1 - b.x0) * 0.25) as f32, ((b.y0 + b.y1) / 2.0) as f32);

    // The bar under the pointer is drawn in the full colour, on a tinted slot.
    let pal = if gui.harness.ctx.style().visuals.dark_mode { theme::PlotPalette::dark() } else { theme::PlotPalette::light() };
    assert!(!filled_rects(&gui, area).iter().any(|(_, c)| *c == pal.point), "no bar lit before pointing");
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(at));
    gui.run();
    gui.shot("heading-charts");
    let lit: Vec<egui::Rect> =
        filled_rects(&gui, area).into_iter().filter(|(_, c)| *c == pal.point).map(|(r, _)| r).collect();
    assert_eq!(lit.len(), 1, "one bar lit: {lit:?}");
    assert!(lit[0].right() <= area.center().x + 1.0, "the left bar, under the pointer: {lit:?}");
    assert!(filled_rects(&gui, area).iter().any(|(r, c)| *c == pal.point.gamma_multiply(0.12) && r.contains(at)));

    click_at(&mut gui, at);
    let doc = &gui.app().documents[active];
    let arm = doc.table.find("Arm").unwrap();
    let selected = doc.rows.selected_rows();
    assert!(!selected.is_empty(), "the bar's rows are selected");
    assert!(selected.iter().all(|&r| doc.table.columns()[arm].level_text(r) == "Active"));
    assert_eq!(
        selected.len(),
        (0..doc.table.n_rows()).filter(|&r| doc.table.columns()[arm].cell_text(r) == "1").count()
    );
    assert!(doc.grid.selected_columns().is_empty(), "the click selects rows, not the column");
}

/// The grid's toolbar ends in a round help button, "Editing tips": pointing
/// at it shows the tips, and clicking it keeps them open, with the pointer
/// elsewhere, until a click elsewhere. Report plots have one with their
/// gestures ("Plot tips").
#[test]
fn help_buttons_show_their_tips() {
    let mut gui = clinical();
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    let tip = "Right-click a heading or a row number for more.";
    let shown = |gui: &Gui| gui.painted_text().iter().any(|t| t.contains(tip));
    assert_eq!(gui.widget("Editing tips").role(), Role::Button);
    assert!(!shown(&gui));
    gui.click("Editing tips");
    let b = gui.widget("Editing tips").raw_bounds().expect("a position");
    let away = egui::pos2(b.x1 as f32 + 250.0, ((b.y0 + b.y1) / 2.0) as f32);
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(away));
    gui.run();
    gui.shot("editing-tips");
    assert!(shown(&gui), "the tips stay open after a click");
    click_at(&mut gui, away);
    assert!(!shown(&gui), "a click elsewhere closes them");

    gui.app_mut().documents[active].workspace = Workspace::Results;
    gui.run();
    let plots = gui.harness.query_all_by(|n| n.label().as_deref() == Some("Plot tips")).count();
    assert!(plots > 0, "report plots have a help button too");
}

/// A column with thousands of distinct values opens Value labels with only
/// the lines in view laid out, so it does not freeze the window.
#[test]
fn long_value_lists_draw_only_the_lines_in_view() {
    let mut gui = Gui::start();
    let ids = stat_data::Column::numeric("ID", (1..=3000).map(f64::from).collect());
    gui.app_mut().open_table(stat_data::DataTable::new("Many", vec![ids]).unwrap(), None);
    gui.run();
    let active = gui.app().active;
    gui.app_mut().documents[active].grid.place_cursor(0, 0);
    gui.menu(&["Data", "Value labels…"]);
    let fields = gui.harness.query_all_by(|n| n.role() == Role::TextInput).count();
    assert!(fields > 3 && fields < 100, "{fields} label fields laid out for 3000 values");
    assert!(gui.harness.query_by(|n| n.label().as_deref() == Some("Label for 1")).is_some());
}

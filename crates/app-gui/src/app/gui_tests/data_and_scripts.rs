//! The script editor's folding, completion and find/replace; script
//! notebooks; saved row subsets; the data grid's text pane; and Describe ▸
//! Multiple response….

use super::*;

/// Let a notebook's cell (run on a thread) finish and its result arrive.
pub(super) fn settle_notebooks(gui: &mut Gui) {
    for _ in 0..500 {
        gui.run();
        if !gui.app().notebook_windows.iter().any(crate::notebook_window::NotebookWindow::is_running) {
            gui.run();
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the notebook cell did not finish");
}

/// The Script window (its title names the script).
fn script_window(gui: &Gui) -> Node<'_> {
    gui.harness.get_by(|n| n.role() == Role::Window && n.label().is_some_and(|l| l.starts_with("Script — ")))
}

/// The script editor folds blocks from its Fold menu (the folded text runs
/// unchanged), offers script functions as you type, and finds and replaces
/// across the script.
#[test]
fn script_editor_folds_completes_and_replaces() {
    let mut gui = Gui::with_sample("Norris");
    gui.menu(&["Scripts", "Script window"]);
    let source = "fn twice(x) {\n    x * 2\n}\nlet t = current_table();\nprint(twice(2));\n";
    gui.app_mut().script.open_text(source.to_owned());
    gui.run();
    gui.menu(&["Fold", "Fold all blocks"]);
    let shown = script_window(&gui).get_by_role(Role::MultilineTextInput).value().unwrap_or_default();
    assert!(shown.starts_with("fn twice(x) {⋯}"), "{shown:?}");
    assert_eq!(gui.app().script.current_script().0, source, "folding changes only what is shown");
    gui.menu(&["Fold", "Unfold all"]);
    let shown = script_window(&gui).get_by_role(Role::MultilineTextInput).value().unwrap_or_default();
    assert_eq!(shown, source);

    // Completion: typing a function's start lists it; clicking inserts it.
    gui.app_mut().script.open_text(String::new());
    gui.run();
    let editor = script_window(&gui).get_by_role(Role::MultilineTextInput);
    editor.click();
    gui.run();
    script_window(&gui).get_by_role(Role::MultilineTextInput).type_text("current_ta");
    gui.run();
    assert!(gui.shows("current_table"), "the completion list offers it: {:?}", gui.painted_text());
    gui.shot("script-completion");
    gui.click("current_table");
    assert_eq!(gui.app().script.current_script().0, "current_table(");

    // Find and replace.
    gui.app_mut().script.open_text("let a = 1;\nlet ab = a + a;\n".to_owned());
    gui.run();
    gui.click("Find…");
    let window = script_window(&gui);
    let boxes: Vec<_> = window.get_all_by_role(Role::TextInput).collect();
    boxes[0].type_text("a");
    drop(boxes);
    gui.run();
    gui.harness.get_by(|n| n.role() == Role::CheckBox && n.label().as_deref() == Some("Whole names")).simulate_click();
    gui.run();
    assert!(gui.shows("3 matches"), "{:?}", gui.painted_text());
    let window = script_window(&gui);
    window.get_all_by_role(Role::TextInput).nth(1).expect("replace box").type_text("x");
    gui.run();
    gui.click("Replace all");
    assert_eq!(gui.app().script.current_script().0, "let x = 1;\nlet ab = x + x;\n");
    assert!(gui.shows("Replaced 3"));
}

/// Scripts ▸ New notebook adds a notebook to the table's project; running
/// its code cell shows the table as output, and the notebook is saved with
/// the project.
#[test]
fn notebooks_run_cells_and_are_saved_with_the_project() {
    let mut gui = Gui::with_sample("Norris");
    gui.menu(&["Scripts", "New notebook"]);
    let project = gui.app().documents[gui.app().active].project;
    assert_eq!(gui.app().project(project).unwrap().notebooks.len(), 1);
    assert!(gui.harness.query_all_by_role(Role::Window).any(|w| w.label().is_some_and(|l| l.starts_with("Notebook"))));
    gui.click("▶ Run");
    settle_notebooks(&mut gui);
    let notebook = &gui.app().project(project).unwrap().notebooks[0];
    let outputs = &notebook.cells[1].outputs;
    assert!(
        outputs.iter().any(|o| matches!(o, app_model::notebook::CellOutput::Table { .. })),
        "the table is shown: {outputs:?}"
    );
    assert_eq!(notebook.cells[1].run, Some(1));
    gui.shot("notebook");
    // A second cell sees the first cell's variable.
    gui.click("+ Code");
    let p = gui.app_mut().project_mut(project).unwrap();
    p.notebooks[0].cells[2].source = "t.rows()".to_owned();
    gui.run();
    gui.click("▶ Run all");
    settle_notebooks(&mut gui);
    settle_notebooks(&mut gui);
    let notebook = &gui.app().project(project).unwrap().notebooks[0];
    assert_eq!(
        notebook.cells[2].outputs,
        vec![app_model::notebook::CellOutput::Value("36".to_owned())],
        "{:?}",
        notebook.cells[2].outputs
    );
    let file = gui.app().project_file(project, false);
    assert_eq!(file.notebooks.len(), 1, "saved with the project");
}

/// Closing a project while one of its notebook cells runs stops the cell;
/// it used to stay "running" with no window, so no script, notebook cell or
/// agent call could start again.
#[test]
fn closing_a_project_stops_its_running_notebook_cell() {
    let mut gui = Gui::with_sample("Norris");
    gui.menu(&["Scripts", "New notebook"]);
    let project = gui.app().documents[gui.app().active].project;
    gui.app_mut().project_mut(project).unwrap().notebooks[0].cells[1].source = "let x = 0; loop { x += 1; }".to_owned();
    gui.run();
    gui.click("▶ Run");
    assert!(gui.app().any_script_running());
    gui.app_mut().close_project(project);
    settle_notebooks(&mut gui);
    assert!(!gui.app().any_script_running());
    assert!(gui.app().notebook_windows.is_empty(), "the window goes with its project");
}

/// Data ▸ Row subsets saves the selected rows under a name; making the
/// subset active leaves the other rows out of every report.
#[test]
fn row_subsets_are_saved_and_reports_follow_the_active_one() {
    let mut gui = Gui::with_sample("Norris");
    let active = gui.app().active;
    let n = gui.app().documents[active].rows.len();
    gui.app_mut().documents[active].rows.select(0..10, stat_data::SelectionMode::Replace);
    gui.run();
    gui.menu(&["Data", "Row subsets", "Save selection as subset…"]);
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Save selection as subset").is_some());
    assert_eq!(gui.app().subset_prompt.as_ref().unwrap().name, "Subset", "a name is suggested");
    gui.app_mut().subset_prompt.as_mut().unwrap().name = "Subset low".to_owned();
    gui.run();
    gui.click("Save");
    let rows = &gui.app().documents[active].rows;
    assert_eq!(rows.subset_names(), ["Subset low"]);
    assert_eq!(rows.subset_rows(0), (0..10).collect::<Vec<_>>());
    assert_eq!(rows.active_subset(), None, "saving does not switch to it");
    gui.menu(&["Data", "Row subsets", "Subset low (10 rows)"]);
    let rows = &gui.app().documents[active].rows;
    assert_eq!(rows.active_subset(), Some(0));
    assert_eq!(rows.counts().outside_subset, n - 10);
    assert!((10..n).all(|r| rows.is_excluded(r)) && (0..10).all(|r| !rows.is_excluded(r)));
    assert!(gui.shows("Subset: Subset low"), "the sidebar names it");
    gui.shot("row-subsets");
    gui.menu(&["Data", "Row subsets", "All rows"]);
    assert_eq!(gui.app().documents[active].rows.active_subset(), None);
    assert!((0..n).all(|r| !gui.app().documents[active].rows.is_excluded(r)));
}

/// The grid's text pane shows the cursor cell's whole text and stores an
/// edit as one undoable cell edit.
#[test]
fn text_pane_edits_long_text() {
    let mut gui = Gui::with_sample("Visitor survey");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    let table = &gui.app().documents[active].table;
    let comment = table.find("Comment").unwrap();
    let row = (0..table.n_rows())
        .find(|&r| table.column(comment).unwrap().cell_text(r).starts_with("The café"))
        .expect("a long comment");
    gui.app_mut().documents[active].grid.place_cursor(row, comment);
    gui.run();
    gui.click("Text pane");
    assert!(gui.shows("Revert"), "{:?}", gui.painted_text());
    let is_pane =
        |n: &Node<'_>| n.role() == Role::MultilineTextInput && n.value().is_some_and(|v| v.starts_with("The café"));
    gui.harness.get_by(is_pane).click();
    gui.run();
    gui.harness.get_by(is_pane).type_text(" Long note.");
    gui.run();
    gui.harness.get_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Save")).simulate_click();
    gui.run();
    let text = gui.app().documents[active].table.column(comment).unwrap().cell_text(row);
    assert!(text.ends_with("Long note."), "{text:?}");
    gui.shot("text-pane");
    gui.grid(vec![GridRequest::Undo]);
    let text = gui.app().documents[active].table.column(comment).unwrap().cell_text(row);
    assert!(!text.ends_with("Long note."), "undone");
}

/// Open the text pane on `row` of the survey's Comment column and add `text`
/// to it, without storing it. Returns the column.
fn type_in_text_pane(gui: &mut Gui, row: usize, text: &str) -> usize {
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    let comment = gui.app().documents[active].table.find("Comment").unwrap();
    gui.app_mut().documents[active].grid.place_cursor(row, comment);
    gui.run();
    if !gui.app().documents[active].grid.text_pane {
        gui.click("Text pane");
    }
    let pane = |n: &Node<'_>| n.role() == Role::MultilineTextInput;
    gui.harness.get_by(pane).click();
    gui.run();
    gui.harness.get_by(pane).type_text(text);
    gui.run();
    comment
}

/// Text typed in the pane goes into the record it was typed for when rows
/// are inserted, deleted, sorted or put back meanwhile.
#[test]
fn text_pane_edit_stays_with_its_row() {
    let mut gui = Gui::with_sample("Visitor survey");
    let active = gui.app().active;
    let comment = type_in_text_pane(&mut gui, 4, " Mine.");
    let cell = |gui: &Gui, r: usize| gui.app().documents[active].table.column(comment).unwrap().cell_text(r);
    let next = cell(&gui, 3);
    gui.grid(vec![GridRequest::InsertRows { at: 0, count: 1 }]);
    assert!(cell(&gui, 5).ends_with(" Mine."), "{:?}", cell(&gui, 5));
    assert_eq!(cell(&gui, 4), next, "the row that moved there is untouched");
    // Undo takes away the inserted row, not without storing what was typed since.
    gui.grid(vec![GridRequest::Undo]);
    assert!(cell(&gui, 4).ends_with(" Mine."));
    assert_eq!(cell(&gui, 3), next);
}

/// Saving a project stores what the text pane and the cell editor hold, and
/// closing one asks about it.
#[test]
fn typed_text_is_saved_and_asked_about() {
    let dir = std::env::temp_dir().join(format!("anovacraft-typed-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("survey.acraft");
    let mut gui = Gui::with_sample("Visitor survey");
    let active = gui.app().active;
    let id = gui.app().documents[active].project;
    let project = gui.app_mut().project_mut(id).unwrap();
    project.path = Some(path.clone());
    project.sample = false;
    let comment = type_in_text_pane(&mut gui, 4, " Mine.");
    gui.perform(Action::Save(active));
    let text = std::fs::read_to_string(&path).unwrap();
    let file = app_model::project::load_project_file(&text).unwrap();
    assert!(file.tables[0].table.column(comment).unwrap().cell_text(4).ends_with(" Mine."));
    assert!(!gui.app().project_modified(id));
    type_in_text_pane(&mut gui, 5, " Also mine.");
    gui.perform(Action::CloseProject(id));
    assert_eq!(gui.app().confirm_close, Some(id), "the typed text is an unsaved change");
    std::fs::remove_dir_all(&dir).ok();
}

/// A pane edit its column cannot take keeps the pane open with the reason
/// once, and one whose cell changed under it is not written over the change.
#[test]
fn text_pane_keeps_an_edit_it_cannot_store() {
    let mut gui = Gui::with_sample("Visitor survey");
    let active = gui.app().active;
    let comment = type_in_text_pane(&mut gui, 4, " Mine.");
    gui.grid(vec![GridRequest::SetCell { row: 4, column: comment, text: "Changed elsewhere".into() }]);
    gui.click("Save");
    let doc = &gui.app().documents[active];
    assert_eq!(doc.table.column(comment).unwrap().cell_text(4), "Changed elsewhere");
    assert!(doc.grid.error.as_ref().is_some_and(|e| e.contains("changed")), "{:?}", doc.grid.error);
    gui.click("Text pane");
    assert!(gui.app().documents[active].grid.text_pane, "closing it would lose the text");
    gui.click("Revert");
    gui.click("Text pane");
    let grid = &gui.app().documents[active].grid;
    assert!(!grid.text_pane && grid.error.is_none(), "{:?}", grid.error);
}

/// When one of two entries waiting cannot be stored, the other still is,
/// and quitting does not drop the one refused.
#[test]
fn a_refused_entry_does_not_take_another_with_it() {
    let mut gui = Gui::with_sample("Longley");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.app_mut().documents[active].grid.place_cursor(2, 1);
    gui.run();
    gui.click("Text pane");
    let pane = |n: &Node<'_>| n.role() == Role::MultilineTextInput;
    gui.harness.get_by(pane).click();
    gui.run();
    gui.harness.get_by(pane).type_text("abc");
    gui.run();
    gui.harness.input_mut().events.push(egui::Event::PointerGone);
    let doc = &mut gui.app_mut().documents[active];
    doc.grid.begin_edit(&doc.table, 4, 0, Some("5".into()));
    assert!(gui.app_mut().store_typed(active).is_err());
    let doc = &gui.app().documents[active];
    assert_eq!(doc.table.column(0).unwrap().cell_text(4), "5");
    assert!(gui.app_mut().store_typed(active).is_err(), "the other entry is still there");
}

/// A number stored from the pane can be edited on at once: the pane goes by
/// the cell's own text for it.
#[test]
fn a_number_stored_from_the_pane_can_be_edited_again() {
    let mut gui = Gui::with_sample("Longley");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.grid(vec![GridRequest::SetCell { row: 2, column: 1, text: "1".into() }]);
    gui.app_mut().documents[active].grid.place_cursor(2, 1);
    gui.run();
    gui.click("Text pane");
    let pane = |n: &Node<'_>| n.role() == Role::MultilineTextInput;
    let store = |gui: &mut Gui, text: &str| {
        gui.harness.get_by(pane).type_text(text);
        gui.run();
        gui.harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::Enter);
        gui.run();
        gui.app().documents[active].table.column(1).unwrap().cell_text(2)
    };
    gui.harness.get_by(pane).click();
    gui.run();
    assert_eq!(store(&mut gui, ".50"), "1.5");
    assert_eq!(store(&mut gui, "7"), "1.57", "{:?}", gui.app().documents[active].grid.error);
}

/// Describe ▸ Multiple response… counts a column of lists and cross-tabs
/// it by a group column.
#[test]
fn multiple_response_dialog_counts_items_by_group() {
    const TITLE: &str = "Multiple response";
    let mut gui = Gui::with_sample("Visitor survey");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.menu(&["Describe", "Multiple response…"]);
    assert!(gui.harness.query_by_role_and_label(Role::Window, TITLE).is_some(), "the dialog opens");
    assert!(gui.shows("⚠ Choose the answer column"), "{:?}", gui.painted_text());
    gui.choose(TITLE, 0, "Heard about it from");
    gui.choose(TITLE, 1, "Age group");
    gui.shot("multiple-response-dialog");
    gui.click("Run");
    let reports = &gui.app().documents[active].reports;
    assert_eq!(reports.len(), 1);
    let app_model::SavedReport::MultipleResponseItems { request } = reports[0].saved() else {
        panic!("not a multiple-response report")
    };
    assert!(request.group.is_some());
    gui.harness.set_size(egui::vec2(1500.0, 2400.0));
    gui.results();
    let painted = gui.painted_text();
    for start in ["Response Frequencies", "Cross-tabulation by Age group", "Tests of Marginal Independence"] {
        assert!(painted.iter().any(|t| t.starts_with(start)), "{start}: {painted:?}");
    }
    gui.shot("multiple-response-report");
}

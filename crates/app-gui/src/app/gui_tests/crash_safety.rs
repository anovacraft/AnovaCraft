//! Crash safety: plots with more points than the point budget drawn as a
//! density picture (still selectable), recovery copies written seconds
//! after a change, the offer to restore work saved for recovery after a run
//! that ended abnormally, and Help ▸ Show crash reports.

use super::*;
use app_model::recovery::{RecoveryInfo, RecoverySession, orphaned_sessions};

/// Rows in the dense table: above the 20,000-point budget.
const DENSE: usize = 30_000;

/// The app with one table of [`DENSE`] rows (x from 0 to 299 across, y
/// from 0 to 99.9 up) and its reports cleared, showing its results.
fn dense() -> Gui {
    let mut gui = Gui::start();
    let x: Vec<f64> = (0..DENSE).map(|i| (i % 300) as f64).collect();
    let y: Vec<f64> = (0..DENSE).map(|i| (i / 300) as f64 + ((i * 37) % 10) as f64 / 10.0).collect();
    let table =
        DataTable::new("Dense", vec![stat_data::Column::numeric("x", x), stat_data::Column::numeric("y", y)]).unwrap();
    let doc = Document::new(table, RowStateManager::new(DENSE), Vec::new(), Workspace::Data);
    gui.app_mut().push_document(doc);
    gui.harness.set_size(egui::vec2(1400.0, 1100.0));
    gui.run();
    gui
}

/// Circles painted in the last frame (each plot marker is one).
fn painted_circles(gui: &Gui) -> usize {
    fn count(shape: &egui::Shape) -> usize {
        match shape {
            egui::Shape::Circle(_) => 1,
            egui::Shape::Vec(v) => v.iter().map(count).sum(),
            _ => 0,
        }
    }
    gui.harness.output().shapes.iter().map(|c| count(&c.shape)).sum()
}

/// The note under a plot drawn as a picture.
fn dense_note(n: usize) -> String {
    let grouped = |n: usize| {
        let digits = n.to_string();
        let mut out = String::new();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        out
    };
    format!(
        "{} points, drawn as a density picture (more than {}): darker where points overlap",
        grouped(n),
        grouped(stat_viz::point_raster::POINT_BUDGET)
    )
}

/// A scatter plot of 30,000 rows is drawn as one picture instead of a
/// circle per row (a million rows overflowed the GPU's buffers), says so
/// under the plot, and a box dragged over its left part still selects
/// exactly those rows.
#[test]
fn dense_scatter_plot_is_a_picture_and_box_selection_still_works() {
    let mut gui = dense();
    gui.app_mut().add_report(ReportRequest::Bivariate(app_model::BivariateRequest::new(0, 1)));
    gui.results();
    assert!(gui.shows(&dense_note(DENSE)), "the plot says it is a picture");
    assert!(painted_circles(&gui) < 200, "no marker per row: {} circles", painted_circles(&gui));
    gui.shot("dense-scatter-picture");

    let b = gui.harness.get_all_by_label("Horizontal axis ruler").next().unwrap().raw_bounds().unwrap();
    let v = gui.harness.get_all_by_label("Vertical axis ruler").next().unwrap().raw_bounds().unwrap();
    let (left, right, top, bottom) = (b.x0 as f32, b.x1 as f32, v.y0 as f32, v.y1 as f32);
    gui.drag(egui::pos2(left + 2.0, top + 2.0), egui::pos2(left + 0.3 * (right - left), bottom - 2.0));
    let active = gui.app().active;
    let selected = gui.app().documents[active].rows.selected_rows();
    let x = gui.app().documents[active].table.column(0).unwrap().as_numeric().unwrap().to_vec();
    assert!(selected.len() > 1000, "the box covers many rows: {}", selected.len());
    let edge = selected.iter().map(|&r| x[r]).fold(f64::NEG_INFINITY, f64::max);
    assert!(edge < 150.0, "only rows of the left part (up to x = {edge})");
    // Every row left of the box's right edge is in it (the box spans the height).
    assert!((0..DENSE).filter(|&r| x[r] < edge).all(|r| selected.contains(&r)));
    // The selection is drawn into the picture too: still no markers.
    assert!(painted_circles(&gui) < 200);
    gui.shot("dense-scatter-selection");
}

/// A few hundred points keep their markers.
#[test]
fn ordinary_scatter_plots_keep_one_marker_per_row() {
    let mut gui = Gui::with_sample("Longley");
    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Bivariate(app_model::BivariateRequest::new(2, 0)));
    gui.results();
    assert!(!gui.painted_text().iter().any(|t| t.contains("density picture")));
    assert!(gui.harness.query_all_by(|n| n.label().is_some_and(|l| l.contains("density picture"))).next().is_none());
    assert!(painted_circles(&gui) >= 16, "Longley's 16 years each drawn as a marker");
}

/// The graph canvas's point layer and the box plot's ringed selection go
/// over to a picture the same way.
#[test]
fn dense_graph_canvas_and_box_plot_selection_are_pictures() {
    let mut gui = dense();
    let spec = stat_viz::GraphSpec {
        encoding: stat_viz::EncodingPlan { x: vec!["x".into()], y: vec!["y".into()], ..Default::default() },
        points: Some(stat_viz::PointsElement::default()),
        ..stat_viz::GraphSpec::default()
    };
    gui.app_mut().add_report(ReportRequest::Graph(Box::new(spec)));
    gui.results();
    assert!(painted_circles(&gui) < 200, "graph canvas: {} circles", painted_circles(&gui));
    gui.shot("dense-graph-picture");

    let active = gui.app().active;
    gui.app_mut().documents[active].reports.clear();
    gui.app_mut().add_report(ReportRequest::Distribution(app_model::DistributionRequest::new(1)));
    gui.run();
    gui.app_mut().documents[active].rows.select(0..DENSE, stat_data::SelectionMode::Replace);
    gui.run();
    assert!(gui.shows(&dense_note(DENSE)), "the box plot's selection rings became a picture");
    assert!(painted_circles(&gui) < 200, "distribution: {} circles", painted_circles(&gui));
}

/// A recovery folder under `root` left by a run that stopped: one copy of a
/// project named "Field trial" that came from `original`, and a crash report.
fn crashed_run(root: &std::path::Path, original: &std::path::Path) -> std::path::PathBuf {
    let mut session = RecoverySession::start(root, "run-crashed").unwrap();
    let table = DataTable::new("Plots", vec![stat_data::Column::numeric("yield", vec![4.1, 4.4, 5.0])]).unwrap();
    let mut file = app_model::project::ProjectFile::default();
    file.add_table(table, RowStateManager::new(3));
    let info = RecoveryInfo { name: "Field trial".to_owned(), original: Some(original.to_path_buf()) };
    assert!(session.save(1, &info, file).unwrap());
    app_model::recovery::note_crash(session.dir(), &root.join("crash-1.txt")).unwrap();
    let dir = session.dir().to_path_buf();
    std::fs::write(dir.join("heartbeat"), "0").unwrap();
    dir
}

/// Offer what is under `root` as the app would at launch.
fn offer(gui: &mut Gui, root: &std::path::Path) {
    let sessions = orphaned_sessions(root, "this-run", app_model::recovery::now_secs());
    assert_eq!(sessions.len(), 1);
    gui.app_mut().recovery_offer = Some(recovery::RecoveryOffer { sessions });
    gui.run();
}

/// After a crash the next launch lists the projects kept for recovery;
/// Restore opens them with unsaved changes (saving writes to the file they
/// came from) and deletes the copies.
#[test]
fn restore_offer_reopens_recovered_projects_as_unsaved() {
    let root = temp_dir("recovery-restore");
    let original = root.join("field trial.acraft");
    let session = crashed_run(&root, &original);
    let mut gui = Gui::start();
    offer(&mut gui, &root);
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Restore unsaved work").is_some());
    assert!(gui.shows("AnovaCraft stopped unexpectedly the last time it ran."));
    assert!(gui.shows("•  Field trial"));
    assert!(gui.shows("Show crash report"));
    gui.shot("recovery-offer");
    gui.click("Restore");
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Restore unsaved work").is_none());
    assert_eq!(gui.app().documents.len(), 1);
    let doc = &gui.app().documents[0];
    assert_eq!(doc.table.column(0).unwrap().as_numeric().unwrap(), &[4.1, 4.4, 5.0]);
    let project = gui.app().project(doc.project).unwrap();
    assert_eq!(project.path.as_deref(), Some(original.as_path()), "saving writes where it came from");
    assert!(gui.app().project_modified(doc.project), "the restored project has unsaved changes");
    assert!(!session.exists(), "the copies are deleted once restored");
}

/// Discard deletes the copies; Decide later keeps them for the next launch.
#[test]
fn restore_offer_can_discard_or_wait() {
    let root = temp_dir("recovery-discard");
    let session = crashed_run(&root, &root.join("a.acraft"));
    let mut gui = Gui::start();
    offer(&mut gui, &root);
    gui.click("Decide later");
    assert!(gui.app().recovery_offer.is_none() && gui.app().documents.is_empty());
    assert!(session.exists(), "kept for the next launch");
    offer(&mut gui, &root);
    gui.click("Discard");
    assert!(gui.app().documents.is_empty());
    assert!(!session.exists(), "deleted");
}

/// Wait (up to ten seconds) for the writer thread to make `test` true.
fn eventually(test: impl Fn() -> bool) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        if test() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    test()
}

/// The first column of recovery copy `copy`.
fn copied_values(copy: &std::path::Path) -> Vec<f64> {
    let file = app_model::project::load_project_file(&std::fs::read_to_string(copy).unwrap()).unwrap();
    file.tables[0].table.column(0).unwrap().as_numeric().unwrap().to_vec()
}

/// A change gets its recovery copy a couple of seconds after the editing
/// stops (not minutes later), an idle app writes nothing, and losing the
/// window's focus hands the latest change over at once.
#[test]
fn changes_get_a_recovery_copy_within_seconds() {
    let root = temp_dir("recovery-live");
    let mut gui = Gui::start();
    let table = DataTable::new("Plots", vec![stat_data::Column::numeric("yield", vec![4.1, 4.4, 5.0])]).unwrap();
    gui.app_mut().push_document(Document::new(table, RowStateManager::new(3), Vec::new(), Workspace::Data));
    gui.app_mut().recovery = Some(recovery::RecoveryWriter::start(&root).unwrap());
    let project = gui.app().documents[0].project;
    gui.app_mut().mark_project_saved(project);
    let dir = root.join(&gui.app().recovery.as_ref().unwrap().id);
    let copy = dir.join(format!("project-{project}.acraft"));
    gui.harness.run_steps(20); // five seconds with nothing changed
    assert!(!copy.exists(), "an unchanged project has no copy");

    gui.grid(vec![GridRequest::SetCell { row: 0, column: 0, text: "7".into() }]);
    assert!(!copy.exists(), "not while the editing may go on");
    gui.harness.run_steps(16); // four seconds later
    assert!(eventually(|| copy.exists()), "a copy within seconds of the change");
    assert_eq!(copied_values(&copy), vec![7.0, 4.4, 5.0]);

    // Switching to another app hands the change over without waiting.
    gui.grid(vec![GridRequest::SetCell { row: 1, column: 0, text: "8".into() }]);
    gui.harness.input_mut().events.push(egui::Event::WindowFocused(false));
    gui.harness.step();
    assert!(eventually(|| copy.exists() && copied_values(&copy) == vec![7.0, 8.0, 5.0]));

    // Saving makes the copy unneeded.
    gui.app_mut().mark_project_saved(project);
    assert!(eventually(|| !copy.exists()), "saving removes the copy");
    gui.app_mut().recovery = None;
    assert!(!dir.exists(), "a normal exit removes the run's folder");
}

/// The Script window's unsaved text is kept for recovery and comes back
/// in the window when the work is restored.
#[test]
fn script_window_text_is_kept_and_restored() {
    let root = temp_dir("recovery-script");
    let mut gui = Gui::start();
    gui.app_mut().recovery = Some(recovery::RecoveryWriter::start(&root).unwrap());
    let dir = root.join(&gui.app().recovery.as_ref().unwrap().id);
    gui.app_mut().script.open_text("let t = table();".to_owned());
    gui.harness.run_steps(8);
    assert!(eventually(|| dir.join("script-window.rhai").exists()));
    // The run ends without a normal exit: the writer and its lock go, the folder stays.
    gui.app_mut().recovery.take().unwrap().abandon();
    let sessions = orphaned_sessions(&root, "this-run", app_model::recovery::now_secs());
    assert_eq!(sessions.len(), 1);
    let mut gui = Gui::start();
    gui.app_mut().recovery_offer = Some(recovery::RecoveryOffer { sessions });
    gui.run();
    assert!(gui.shows("•  Script window"));
    gui.click("Restore");
    assert!(gui.app().script.open && gui.app().script.is_modified());
    assert_eq!(gui.app().script.recovery_draft().unwrap().text, "let t = table();");
    assert!(!dir.exists(), "the copies are deleted once restored");
}

/// Help ▸ Show crash reports opens the reports folder in the system's file
/// viewer; the restore offer's button opens the report itself.
#[test]
fn crash_reports_can_be_opened_from_help_and_the_offer() {
    let mut gui = Gui::start();
    super::super::manuals::LAUNCHED.with(|l| l.borrow_mut().clear());
    gui.menu(&["Help", "Show crash reports"]);
    let launched = super::super::manuals::LAUNCHED.with(|l| l.borrow().clone());
    assert_eq!(launched, vec![app_model::recovery::log_dir().unwrap()]);

    let root = temp_dir("recovery-report");
    crashed_run(&root, &root.join("a.acraft"));
    offer(&mut gui, &root);
    gui.click("Show crash report");
    let launched = super::super::manuals::LAUNCHED.with(|l| l.borrow().clone());
    assert_eq!(launched.last(), Some(&root.join("crash-1.txt")));
    assert!(gui.app().recovery_offer.is_some(), "the offer stays open");
}

/// Removing rows from a dialog while a report with plots is on screen: the
/// dialog runs after the frame's reports were brought up to date and before
/// they are drawn, so the old plots (whose points name rows of the longer
/// table) used to be drawn against the shortened row states and index past
/// their end. The stale result is hidden until the new one is ready.
#[test]
fn removing_rows_in_a_dialog_with_a_plot_report_open_does_not_crash() {
    let mut gui = Gui::with_sample("Plant growth");
    gui.results();
    let before = gui.app().documents[gui.app().active].table.n_rows();
    gui.menu(&["Data", "Rows", "Remove duplicates…"]);
    // Every column starts ticked: leave only Fertilizer, so rows repeat.
    let names: Vec<String> =
        gui.app().documents[gui.app().active].table.columns().iter().map(|c| c.name.clone()).collect();
    for name in names.iter().filter(|n| *n != "Fertilizer") {
        gui.harness
            .get_by(|n| n.role() == Role::CheckBox && n.label().as_deref() == Some(name.as_str()))
            .simulate_click();
        gui.run();
    }
    gui.click("Remove duplicates");
    gui.run();
    let doc = &gui.app().documents[gui.app().active];
    assert!(doc.table.n_rows() < before, "{} rows of {before} left", doc.table.n_rows());
    assert_eq!(doc.rows.len(), doc.table.n_rows());
    // The reports come back, computed on the rows that are left.
    for _ in 0..200 {
        if !gui.shows("Rows were added, removed or reordered; updating the report…") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        gui.run();
    }
    assert!(!gui.shows("Rows were added, removed or reordered; updating the report…"));
}

/// The same when a script removes the rows: its changes are merged into the
/// open table between the reports' update and their drawing.
#[test]
fn removing_rows_in_a_script_with_a_plot_report_open_does_not_crash() {
    let mut gui = Gui::with_sample("Plant growth");
    gui.results();
    let before = gui.app().documents[gui.app().active].table.n_rows();
    let ctx = gui.harness.ctx.clone();
    gui.app_mut().run_script(&ctx, "let t = current_table();\nt.remove_rows([0, 1, 2, 3, 4, 5, 6, 7]);\n".into(), None);
    for _ in 0..500 {
        gui.run();
        if !gui.app().script.is_running() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    gui.run();
    gui.run();
    let doc = &gui.app().documents[gui.app().active];
    assert_eq!(doc.table.n_rows(), before - 8);
    assert_eq!(doc.rows.len(), doc.table.n_rows());
}

/// An image plot of a grid with more cells down than a texture may have
/// (2,048 in the test renderer; 8,192 to 16,384 on real graphics cards) is
/// averaged down to fit instead of being uploaded as it is, which panicked.
#[test]
fn image_plot_taller_than_the_largest_texture_is_drawn() {
    let mut gui = Gui::start();
    let (across, down) = (3_usize, 5000_usize);
    let limit = gui.harness.ctx.input(|i| i.max_texture_side);
    assert!(down > limit, "the grid is taller than a texture may be ({limit})");
    let n = across * down;
    let x: Vec<f64> = (0..n).map(|i| (i % across) as f64).collect();
    let y: Vec<f64> = (0..n).map(|i| (i / across) as f64).collect();
    let v: Vec<f64> = (0..n).map(|i| ((i * 31) % 97) as f64).collect();
    let table = DataTable::new(
        "Tall grid",
        vec![
            stat_data::Column::numeric("x", x),
            stat_data::Column::numeric("y", y),
            stat_data::Column::numeric("value", v),
        ],
    )
    .unwrap();
    gui.app_mut().push_document(Document::new(table, RowStateManager::new(n), Vec::new(), Workspace::Data));
    gui.run();
    gui.app_mut().add_report(ReportRequest::Comparison(app_model::SavedReport::ImagePlot {
        request: app_model::image_plot::ImagePlotRequest::new(0, 1, 2),
    }));
    gui.results();
    // Selecting rows draws the selection layer, a second texture of the same shape.
    let active = gui.app().active;
    gui.app_mut().documents[active].rows.select(0..6, stat_data::SelectionMode::Replace);
    gui.run();
    let report = &gui.app().documents[active].reports[0];
    assert!(report.plot_view(app_model::SectionKind::ImagePlot).is_some(), "the picture is drawn");
}

/// The old copies stay until this run has written its own, so work whose
/// opening ends the program is not lost.
#[test]
fn old_copies_go_only_once_the_restored_work_is_safe() {
    let (old, new) = (temp_dir("recovery-old"), temp_dir("recovery-new"));
    let session = crashed_run(&old, &old.join("field trial.acraft"));
    let mut gui = Gui::start();
    gui.app_mut().recovery = Some(recovery::RecoveryWriter::start(&new).unwrap());
    let sessions = orphaned_sessions(&old, "this-run", app_model::recovery::now_secs());
    gui.app_mut().restore_recovered(&recovery::RecoveryOffer { sessions });
    assert_eq!(gui.app().documents.len(), 1);
    let writer = gui.app().recovery.as_ref().unwrap().id.clone();
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(session.exists(), "nothing else holds the work yet");
    let started = std::time::Instant::now();
    while session.exists() && started.elapsed().as_secs() < 30 {
        gui.harness.input_mut().events.push(egui::Event::WindowFocused(false));
        gui.harness.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!session.exists(), "the copies are deleted once restored");
    let copies = std::fs::read_dir(new.join(writer)).unwrap().flatten().map(|e| e.path());
    assert_eq!(copies.filter(|p| p.extension().is_some_and(|x| x == "acraft")).count(), 1);
}

/// What cannot be read in a copy is said, and the copy kept; of several
/// script drafts the newest opens and the others stay on offer.
#[test]
fn unreadable_items_and_other_drafts_are_kept() {
    let root = temp_dir("recovery-partly");
    let session = crashed_run(&root, &root.join("a.acraft"));
    let copy = session.join("project-1.acraft");
    let mut file: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&copy).unwrap()).unwrap();
    file["reports"] = serde_json::json!([{ "kind": "from a later version" }]);
    std::fs::write(&copy, file.to_string()).unwrap();
    for (name, text) in [("run-a", "let a = 1;"), ("run-b", "let b = 2;")] {
        let mut run = RecoverySession::start(&root, name).unwrap();
        run.save_script(Some(&app_model::recovery::ScriptDraft { text: text.to_owned(), path: None })).unwrap();
    }
    let mut gui = Gui::start();
    let sessions = orphaned_sessions(&root, "this-run", app_model::recovery::now_secs());
    assert_eq!(sessions.len(), 3);
    gui.app_mut().restore_recovered(&recovery::RecoveryOffer { sessions });
    let message = format!("{:?}", gui.app().message);
    assert!(message.contains("could not be read") && message.contains("1 other script is kept"), "{message}");
    let left = orphaned_sessions(&root, "this-run", app_model::recovery::now_secs());
    assert_eq!(left.iter().map(|s| s.projects.len()).sum::<usize>(), 1);
    let draft = gui.app().script.recovery_draft().unwrap().text;
    let kept: Vec<String> = left.iter().filter_map(|s| s.script.as_ref()).map(|d| d.text.clone()).collect();
    assert_eq!(kept.len(), 1);
    assert_ne!(kept[0], draft);
}

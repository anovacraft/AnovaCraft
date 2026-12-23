//! Dashboards: tiles added from reports, moved and resized with undo,
//! filters shared across tables, brushing within a table, saving and
//! reopening, HTML export and a window of its own.

use super::*;
use app_model::dashboard::{GridArea, TileContent, TileId};
use app_model::project::TableId;

/// Where `node` is on screen.
fn rect(node: &Node<'_>) -> egui::Rect {
    let b = node.raw_bounds().expect("the node has a position");
    egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))
}

/// The greenhouse sample project (two tables and a dashboard, which it
/// shows), in a window tall enough for all six tiles.
fn greenhouse() -> Gui {
    let mut gui = Gui::start();
    apply_color_scheme(&gui.harness.ctx.clone(), ColorScheme::Light);
    gui.harness.set_size(egui::vec2(1360.0, 1400.0));
    gui.perform(Action::OpenProjectSample(0));
    gui
}

/// The colour and place of the last painting of `text` (menus are painted
/// over the page).
fn last_painted(gui: &Gui, text: &str) -> (egui::Color32, egui::Rect) {
    fn find(shape: &egui::Shape, text: &str, out: &mut Option<(egui::Color32, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                let color = t.galley.job.sections.first().map_or(t.fallback_color, |s| {
                    if s.format.color == egui::Color32::PLACEHOLDER { t.fallback_color } else { s.format.color }
                });
                *out = Some((color, t.galley.mesh_bounds.translate(t.pos.to_vec2())));
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, text, out)),
            _ => {}
        }
    }
    let mut out = None;
    gui.harness.output().shapes.iter().for_each(|s| find(&s.shape, text, &mut out));
    out.unwrap_or_else(|| panic!("{text} is painted"))
}

/// Outlined rectangles painted in the last frame, with their outline colour.
fn boxes(gui: &Gui) -> Vec<(egui::Rect, egui::Color32)> {
    fn find(shape: &egui::Shape, out: &mut Vec<(egui::Rect, egui::Color32)>) {
        match shape {
            egui::Shape::Rect(r) if r.stroke.width > 0.0 => out.push((r.rect, r.stroke.color)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    gui.harness.output().shapes.iter().for_each(|s| find(&s.shape, &mut out));
    out
}

/// The dashboard the main window shows.
fn shown_dashboard(gui: &Gui) -> u64 {
    gui.app().shown_dashboard().expect("a dashboard is shown")
}

fn open(gui: &Gui, id: u64) -> &crate::app::dashboards::OpenDashboard {
    gui.app().dashboard(id).expect("the dashboard exists")
}

fn area(gui: &Gui, id: u64, tile: u32) -> GridArea {
    open(gui, id).dashboard.tile(TileId(tile)).expect("the tile exists").area
}

/// The title of report tile `tile`.
fn tile_title(gui: &Gui, id: u64, tile: u32) -> String {
    open(gui, id).tile_report(TileId(tile)).expect("a report tile, drawn").title()
}

/// The document of the sample project's table `table` (`table-1`: plants, `table-2`: climate).
fn table_index(gui: &Gui, table: &str) -> usize {
    let project = gui.app().documents[gui.app().shown].project;
    gui.app()
        .documents
        .iter()
        .position(|d| d.project == project && d.table_id == TableId::from(table))
        .expect("the table is open")
}

/// Drag from `from` to `to` in steps, saving a shot named `shot` halfway.
fn drag_with_shot(gui: &mut Gui, from: egui::Pos2, to: egui::Pos2, shot: &str) {
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    gui.harness.input_mut().events.push(egui::Event::PointerMoved(from));
    gui.harness.step();
    gui.harness.input_mut().events.push(button(from, true));
    gui.harness.step();
    for i in 1..=6 {
        let at = from.lerp(to, i as f32 / 6.0);
        gui.harness.input_mut().events.push(egui::Event::PointerMoved(at));
        gui.harness.step();
        if i == 6 {
            gui.shot(shot);
        }
    }
    gui.harness.input_mut().events.push(button(to, false));
    gui.run();
}

/// The sample opens on its dashboard: a heading, a note and four report
/// tiles from two tables, with a tab after the project's tables.
#[test]
fn sample_project_opens_on_its_dashboard() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let d = &open(&gui, id).dashboard;
    assert_eq!(d.name, "Greenhouse overview");
    assert_eq!(d.tiles.len(), 6);
    assert!(gui.shows("Move tile Greenhouse trial: plants and climate"));
    for tile in 3..=6 {
        let title = tile_title(&gui, id, tile);
        assert!(gui.shows(&format!("Move tile {title}")), "{title}");
    }
    assert!(gui.harness.query_all_by_label("Greenhouse overview").next().is_some(), "its tab");
    gui.shot("dashboard-sample");
    // Dark theme, for review.
    apply_color_scheme(&gui.harness.ctx.clone(), ColorScheme::Dark);
    gui.run();
    gui.shot("dashboard-sample-dark");
}

/// "Add to dashboard" in a report's ⋯ Options menu adds a copy of the
/// report to a dashboard of its project, or makes a new one.
#[test]
fn add_to_dashboard_from_a_report() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let plants = table_index(&gui, "table-1");
    gui.perform(Action::Activate(plants));
    gui.results();
    assert!(gui.app().shown_dashboard().is_none(), "the table is shown");
    let before = open(&gui, id).dashboard.tiles.len();
    let report = gui.app().documents[plants].reports[0].saved();
    let options = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("⋯ Options");
    gui.harness.get_all_by(options).next().expect("a report").simulate_click();
    gui.run();
    gui.widget("Add to dashboard").hover();
    gui.run();
    gui.shot("dashboard-add-from-report");
    // The submenu's entry, drawn after the sidebar's entry of the same name.
    let entry = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("Greenhouse overview");
    gui.harness.get_all_by(entry).last().expect("the submenu entry").simulate_click();
    gui.run();
    let d = &open(&gui, id).dashboard;
    assert_eq!(d.tiles.len(), before + 1);
    let added = d.tiles.last().unwrap();
    assert_eq!(added.content, TileContent::Report { table: TableId::from("table-1"), report: Box::new(report) });
    assert!(gui.app().shown_dashboard().is_none(), "adding to an existing dashboard keeps the table shown");
    // Undo in the dashboard takes it off again.
    gui.perform(Action::DashboardUndo(id));
    assert_eq!(open(&gui, id).dashboard.tiles.len(), before);

    // "New dashboard" makes one in the project, starting with the report, and shows it.
    gui.harness.get_all_by(options).next().expect("a report").simulate_click();
    gui.run();
    gui.widget("Add to dashboard").hover();
    gui.run();
    gui.click("New dashboard");
    let project = gui.app().documents[plants].project;
    assert_eq!(gui.app().project(project).unwrap().dashboards.len(), 2);
    let new = shown_dashboard(&gui);
    assert_ne!(new, id);
    assert_eq!(open(&gui, new).dashboard.name, "Dashboard");
    assert_eq!(open(&gui, new).dashboard.tiles.len(), 1);
    gui.shot("dashboard-new-from-report");
}

/// A tile is resized by dragging its corner and moved by dragging its
/// strip, on whole grid cells; Undo (button and ⌘Z) puts it back.
#[test]
fn tiles_move_and_resize_with_undo() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let title = tile_title(&gui, id, 3);
    assert_eq!(area(&gui, id, 3), GridArea::new(0, 2, 6, 6));
    let strip = rect(&gui.widget(&format!("Move tile {title}")));
    let grip = rect(&gui.widget(&format!("Resize tile {title}")));
    // Six columns span the strip, with gaps of 10 points between them.
    let step = (strip.width() + 10.0) / 6.0;
    drag_with_shot(&mut gui, grip.center(), grip.center() - egui::vec2(2.0 * step, 0.0), "dashboard-resizing");
    assert_eq!(area(&gui, id, 3), GridArea::new(0, 2, 4, 6), "two columns narrower");

    let strip = rect(&gui.widget(&format!("Move tile {title}")));
    let from = egui::pos2(strip.left() + 8.0, strip.center().y);
    drag_with_shot(&mut gui, from, from + egui::vec2(2.0 * step, 0.0), "dashboard-moving");
    assert_eq!(area(&gui, id, 3), GridArea::new(2, 2, 4, 6), "two columns to the right");

    // Onto another tile: refused, the tile stays.
    let strip = rect(&gui.widget(&format!("Move tile {title}")));
    let from = egui::pos2(strip.left() + 8.0, strip.center().y);
    gui.drag(from, from + egui::vec2(4.0 * step, 0.0));
    assert_eq!(area(&gui, id, 3), GridArea::new(2, 2, 4, 6), "overlapping moves are refused");

    gui.click("Undo");
    assert_eq!(area(&gui, id, 3), GridArea::new(0, 2, 4, 6), "the move undone");
    gui.harness.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    gui.run();
    assert_eq!(area(&gui, id, 3), GridArea::new(0, 2, 6, 6), "⌘Z undoes the resize");
    gui.click("Redo");
    assert_eq!(area(&gui, id, 3), GridArea::new(0, 2, 4, 6));
    // Removing a tile is undoable too.
    gui.click(&format!("Remove tile {title}"));
    assert!(open(&gui, id).dashboard.tile(TileId(3)).is_none());
    gui.click("Undo");
    assert!(open(&gui, id).dashboard.tile(TileId(3)).is_some());
}

/// A filter on a column applies to every tile whose table has it; a tile
/// whose table lacks it says so. Rows a filter leaves out are "filtered
/// out", and the tables' own row states never change.
#[test]
fn filters_apply_across_tables_and_leave_the_tables_alone() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let (plants, climate) = (table_index(&gui, "table-1"), table_index(&gui, "table-2"));
    // Greenhouse ∈ {1, 2, 3} applies to both tables; Fertilizer only to the plants.
    let painted = gui.painted_text().join("\n");
    assert!(painted.contains("15 of 60 rows filtered out"), "plants: {painted}");
    assert!(painted.contains("12 of 48 rows filtered out"), "climate");
    assert!(painted.contains("not filtered by Fertilizer"), "the climate tiles say the filter skips them");
    assert!(!painted.contains("rows excluded"), "filtered rows are not called excluded");
    for doc in [plants, climate] {
        let c = gui.app().documents[doc].rows.counts();
        assert_eq!((c.excluded, c.hidden), (0, 0), "the tables' own rows are untouched");
    }
    gui.shot("dashboard-filtered");

    // Add greenhouse 4 back through the filter's chip. Its menu is headed
    // by the column's name in the plain text colour (a menu's strong ink is
    // white), and the unticked level shows its empty box.
    gui.click("Filter Greenhouse");
    let chrome = crate::theme::Chrome::light();
    let (ink, _) = last_painted(&gui, "Greenhouse");
    assert_eq!(ink, chrome.text, "the column's name reads on the menu");
    let (_, level) = last_painted(&gui, "4");
    assert!(
        boxes(&gui).iter().any(|(b, stroke)| *stroke == chrome.control_edge
            && b.right() < level.left()
            && level.left() - b.right() < 16.0
            && b.y_range().contains(level.center().y)),
        "an empty box beside the unticked level"
    );
    gui.click("4");
    gui.shot("dashboard-filter-menu");
    gui.harness.press_key(egui::Key::Escape);
    gui.run();
    let filter = open(&gui, id).dashboard.filter("Greenhouse").cloned().expect("still filtered");
    assert!(matches!(filter, stat_viz::FilterCondition::Levels { ref levels, .. } if levels.len() == 4));
    let painted = gui.painted_text().join("\n");
    assert!(!painted.contains("rows filtered out"), "every row passes now");
    assert_eq!(open(&gui, id).history.next_undo(), Some("Filter Greenhouse"));

    // A filter on a column only the climate table has narrows only its tiles.
    gui.click("+ Add filter");
    gui.click("Humidity");
    assert!(open(&gui, id).dashboard.filter("Humidity").is_some());
    gui.perform(Action::DashboardUndo(id));
    gui.perform(Action::DashboardUndo(id));
    let painted = gui.painted_text().join("\n");
    assert!(painted.contains("15 of 60 rows filtered out"), "undo brings the filter back");
    for doc in [plants, climate] {
        assert_eq!(gui.app().documents[doc].rows.counts().excluded, 0);
    }
}

/// Selecting points in a tile selects those rows in its own table only.
#[test]
fn brushing_in_a_tile_stays_within_its_table() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let (plants, climate) = (table_index(&gui, "table-1"), table_index(&gui, "table-2"));
    // Tile 5: humidity against temperature, from the climate table, made tall enough to show its plot.
    let resize = app_model::dashboard::DashboardEdit::ResizeTile { tile: TileId(5), width: 6, height: 14 };
    assert!(gui.app_mut().edit_dashboard(id, resize));
    gui.harness.set_size(egui::vec2(1360.0, 1800.0));
    gui.run();
    let title = tile_title(&gui, id, 5);
    let strip = rect(&gui.widget(&format!("Move tile {title}")));
    let tile = egui::Rect::from_min_max(strip.min, strip.max + egui::vec2(0.0, 14.0 * 74.0));
    let screen = gui.harness.ctx.screen_rect();
    let in_tile = |r: &egui::Rect| tile.contains(r.center()) && screen.contains(r.center());
    let rulers = |label: &'static str| {
        gui.harness
            .get_all_by_label(label)
            .map(|n| rect(&n))
            // The last one: plots of the tile above, clipped by it, can reach down here.
            .rfind(|r| in_tile(r))
            .unwrap_or_else(|| panic!("{label} in the tile"))
    };
    let (x, y) = (rulers("Horizontal axis ruler"), rulers("Vertical axis ruler"));
    let from = egui::pos2(y.right() + 4.0, y.top() + 4.0);
    let to = egui::pos2(x.right() - 4.0, x.top() - 4.0);
    gui.drag(from, to);
    let selected = gui.app().documents[climate].rows.counts().selected;
    assert!(selected > 0, "the box selected climate rows");
    assert_eq!(gui.app().documents[plants].rows.counts().selected, 0, "no plant rows");
    assert_eq!(gui.app().active, climate, "the tile's table is the command target");
    // Filtered-out rows cannot be selected: greenhouse 4 is not drawn.
    let greenhouse = gui.app().documents[climate].table.find("Greenhouse").unwrap();
    let col = gui.app().documents[climate].table.column(greenhouse).unwrap().as_numeric().unwrap().to_vec();
    let rows = &gui.app().documents[climate].rows;
    assert!((0..rows.len()).filter(|&r| rows.is_selected(r)).all(|r| col[r] != 4.0));
    gui.shot("dashboard-brushing");
    // The selection shows in the climate table's grid.
    gui.perform(Action::Activate(climate));
    assert_eq!(gui.app().documents[climate].rows.counts().selected, selected);
}

/// Dashboards, their tiles, filters and windows are saved in the project
/// and come back when it is reopened.
#[test]
fn dashboards_save_and_reopen_with_their_window() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let edit = open(&gui, id).dashboard.add_tile_edit(
        TileContent::Text { text: "Notes for the review".into(), style: app_model::dashboard::TextStyle::Body },
        6,
        2,
    );
    assert!(gui.app_mut().edit_dashboard(id, edit));
    gui.perform(Action::DashboardWindow(id));
    assert!(gui.app().in_window_dashboard(id));
    let saved = open(&gui, id).dashboard.clone();
    let project = gui.app().dashboard_project(id).unwrap();
    assert!(gui.app().project_modified(project), "the edit is unsaved");

    let dir = temp_dir("dashboard-project");
    let path = dir.join("greenhouse.acraft");
    let file = gui.app().project_file(project, true);
    assert_eq!(file.dashboards, vec![saved.clone()]);
    assert_eq!(file.layout.dashboard_windows.len(), 1);
    file_io::write_project_file(&file, &path).expect("project written");
    gui.app_mut().close_project(project);
    gui.run();
    assert!(gui.app().windows.is_empty(), "its window closed with it");

    gui.perform(Action::OpenPaths(vec![path.clone()]));
    let reopened = gui.app().documents[gui.app().shown].project;
    let p = gui.app().project(reopened).unwrap();
    assert_eq!(p.dashboards.len(), 1);
    assert_eq!(p.dashboards[0].dashboard, saved, "tiles, filters and name");
    let back = p.dashboards[0].id;
    assert!(gui.app().in_window_dashboard(back), "in its window again");
    assert!(!gui.app().project_modified(reopened), "just opened");
    gui.shot("dashboard-reopened");
    let _ = std::fs::remove_dir_all(dir);
}

/// "Export as HTML…" writes one page: the tiles on the same grid, each
/// report's sections in its tile, plots as SVG.
#[test]
fn dashboard_exports_as_one_html_page() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let dir = temp_dir("dashboard-html");
    let path = dir.join("overview.html");
    file_io::test_save_answer::set(Some(path.clone()));
    gui.click("Export as HTML…");
    assert!(!file_io::test_save_answer::pending(), "the save dialog was asked");
    let html = std::fs::read_to_string(&path).expect("the page was written");
    assert!(html.contains("<h1>Greenhouse overview</h1>"));
    assert!(html.contains("grid-template-columns: repeat(12, minmax(0, 1fr))"));
    assert!(html.contains("grid-column: 1 / span 6; grid-row: 3 / span 6;"), "tile 3's place");
    assert!(html.contains("<svg"), "plots as SVG");
    assert!(html.contains("Greenhouse ∈ {1, 2, 3}"), "the filters");
    for tile in 3..=6 {
        let title = tile_title(&gui, id, tile);
        assert!(html.contains(&app_model::html_export::escape(&title)), "{title}");
    }
    assert!(html.contains("not filtered by Fertilizer"));
    assert!(!html.contains("<script"), "nothing to load");
    assert!(gui.painted_text().iter().any(|t| t.contains("Saved dashboard “Greenhouse overview” (6 tiles)")));
    let _ = std::fs::remove_dir_all(dir);
}

/// A dashboard pops out into a window of its own and comes back; the main
/// window shows its table meanwhile, and the window's Undo acts on it.
#[test]
fn dashboard_pops_out_into_its_own_window() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    gui.harness.set_size(egui::vec2(1500.0, 1400.0));
    gui.click("Open in window");
    assert!(gui.app().in_window_dashboard(id));
    assert!(gui.app().shown_dashboard().is_none(), "the main window shows the project's table");
    let title = "Greenhouse overview · Dashboard · AnovaCraft";
    let _ = gui.window(title);
    gui.shot("dashboard-window");
    // Removing a tile in the window, then Undo there.
    let tile = tile_title(&gui, id, 4);
    let remove = format!("Remove tile {tile}");
    gui.window(title).get_by_label(&remove).simulate_click();
    gui.run();
    assert!(open(&gui, id).dashboard.tile(TileId(4)).is_none());
    gui.window(title).get_by_label("Undo").simulate_click();
    gui.run();
    assert!(open(&gui, id).dashboard.tile(TileId(4)).is_some());
    // Showing it again brings the window forward rather than moving it.
    gui.perform(Action::ShowDashboard(id));
    assert!(gui.app().in_window_dashboard(id));
    gui.window(title).get_by_label("Back to main window").simulate_click();
    gui.run();
    assert!(!gui.app().in_window_dashboard(id));
    assert_eq!(gui.app().shown_dashboard(), Some(id), "back in the main window");
}

/// A project of several tables is a framed group in the tab bar, headed by
/// its name: clicking the header folds its tabs away (the shown one stays)
/// and shows them again.
#[test]
fn project_tabs_fold_behind_their_header() {
    let mut gui = greenhouse();
    let tabs = |gui: &Gui, name: &str| gui.harness.query_all_by_label(name).count();
    let plants = tabs(&gui, "Plant growth (simulated)");
    // The header: the project's name after a fold triangle.
    let header = |n: &Node<'_>| {
        n.role() == Role::Button
            && n.label().is_some_and(|l| {
                l.ends_with(" Greenhouse trial (simulated)") || l.contains("Greenhouse trial (simulated) (")
            })
    };
    assert_eq!(gui.harness.get_all_by(header).count(), 1);
    gui.shot("project-tabs");
    gui.harness.get_by(header).simulate_click();
    gui.run();
    assert!(gui.app().projects.iter().any(|p| p.tabs_folded));
    assert_eq!(tabs(&gui, "Plant growth (simulated)"), plants - 1, "its tab is folded away");
    assert!(gui.shows("Greenhouse overview"), "the shown dashboard keeps its tab");
    gui.shot("project-tabs-folded");
    gui.harness.get_by(header).simulate_click();
    gui.run();
    assert_eq!(tabs(&gui, "Plant growth (simulated)"), plants);
}

/// A shared column picker shows another column in every tile that reads
/// its column; tiles it cannot switch say so, the tiles' own requests never
/// change, and Undo steps back.
#[test]
fn a_shared_switcher_changes_every_tile_that_reads_its_column() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let tiles = open(&gui, id).dashboard.tiles.clone();
    let switcher = |gui: &Gui| open(gui, id).dashboard.switcher("Humidity").cloned().expect("the sample's picker");
    assert_eq!(switcher(&gui).choices, ["Humidity", "Temperature", "Week"]);
    let (scatter, humidity) = (tile_title(&gui, id, 5), tile_title(&gui, id, 6));
    let plant_titles = (tile_title(&gui, id, 3), tile_title(&gui, id, 4));
    assert!(humidity.contains("Humidity"), "{humidity}");

    // Temperature: the distribution switches; the scatter plot already uses Temperature.
    gui.click("Next Humidity");
    assert_eq!(switcher(&gui).current, "Temperature");
    let shown = tile_title(&gui, id, 6);
    assert!(shown.contains("Temperature") && !shown.contains("Humidity"), "{shown}");
    assert_eq!(tile_title(&gui, id, 5), scatter, "left as it is");
    let painted = gui.painted_text().join("\n");
    assert!(painted.contains("Humidity → Temperature"), "the switched tile says so: {painted}");
    assert!(painted.contains("not switched: Humidity"), "and so does the one left alone");
    gui.shot("dashboard-switcher");

    // Week: both climate tiles switch; the plant tiles do not read Humidity.
    gui.click("Next Humidity");
    assert_eq!(switcher(&gui).current, "Week");
    assert!(tile_title(&gui, id, 5).contains("Week"), "{}", tile_title(&gui, id, 5));
    assert!(tile_title(&gui, id, 6).contains("Week"));
    assert_eq!((tile_title(&gui, id, 3), tile_title(&gui, id, 4)), plant_titles);
    assert_eq!(open(&gui, id).dashboard.tiles, tiles, "the tiles keep their own requests");
    assert_eq!(open(&gui, id).history.next_undo(), Some("Switch Humidity"));

    // The export names the switched column.
    let dir = temp_dir("dashboard-switcher-html");
    let path = dir.join("overview.html");
    file_io::test_save_answer::set(Some(path.clone()));
    gui.click("Export as HTML…");
    let html = std::fs::read_to_string(&path).expect("the page was written");
    assert!(html.contains("columns switched: Humidity → Week"));
    let _ = std::fs::remove_dir_all(dir);

    // Undo steps back; choosing Humidity again shows the tiles as they were.
    gui.click("Undo");
    assert_eq!(switcher(&gui).current, "Temperature");
    gui.click("Previous Humidity");
    assert_eq!(switcher(&gui).current, "Humidity");
    assert_eq!((tile_title(&gui, id, 5), tile_title(&gui, id, 6)), (scatter, humidity));

    // Adding a switcher offers the project's other columns of the same type; × removes it.
    gui.click("+ Add picker");
    gui.click("Add picker on Height");
    let height = open(&gui, id).dashboard.switcher("Height").cloned().expect("added");
    assert_eq!(height.current, "Height");
    assert!(height.choices.contains(&"Light hours".to_owned()) && height.choices.contains(&"Temperature".to_owned()));
    assert!(!height.choices.contains(&"Fertilizer".to_owned()), "a text column is not offered for a numeric one");
    gui.click("Remove picker Height");
    assert!(open(&gui, id).dashboard.switcher("Height").is_none());
}

/// A report tile has one ×, the tile's own (removing the tile): the report
/// inside it shows no second × of its own, and keeps Remove report in its
/// Options menu. A long note scrolls inside its tile instead of being cut.
#[test]
fn report_tiles_have_one_remove_button_and_notes_scroll() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let tiles = &open(&gui, id).dashboard.tiles;
    let reports = tiles.iter().filter(|t| matches!(t.content, TileContent::Report { .. })).count();
    let note = tiles
        .iter()
        .find(|t| matches!(t.content, TileContent::Text { style: app_model::dashboard::TextStyle::Body, .. }))
        .expect("a note tile")
        .id;
    assert!(reports >= 4);
    let crosses = gui.harness.query_all_by_label("×").count();
    assert!(crosses < reports, "{crosses} × buttons for {reports} report tiles");
    gui.harness.query_all_by_label("⋯ Options").next().expect("a report's Options menu").click();
    gui.run();
    assert!(gui.shows("Remove report"), "Remove report stays in the Options menu");
    gui.harness.press_key(egui::Key::Escape);
    gui.run();

    // A note far longer than its tile: its text scrolls, with a cue below.
    let long = "A sentence about the trial that runs on. ".repeat(40);
    let edit = app_model::dashboard::DashboardEdit::SetTileContent {
        tile: note,
        content: TileContent::Text { text: long, style: app_model::dashboard::TextStyle::Body },
    };
    assert!(gui.app_mut().edit_dashboard(id, edit));
    gui.run();
    assert!(gui.painted_text().iter().any(|t| t == "▾"), "a cue that the note runs on below");
}

/// Text typed in a note is kept when the box loses focus (no Done needed),
/// and an open draft is kept before the project is saved or closed.
#[test]
fn note_drafts_are_kept_without_done() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let note = |gui: &Gui| {
        open(gui, id)
            .dashboard
            .tiles
            .iter()
            .find_map(|t| match &t.content {
                TileContent::Text { text, style: app_model::dashboard::TextStyle::Body } => Some((t.id, text.clone())),
                _ => None,
            })
            .expect("a note tile")
    };
    let (tile, before) = note(&gui);
    // The note's own Edit button (the menu bar's Edit comes first).
    gui.harness.query_all_by(|n| n.label().as_deref() == Some("Edit") && n.role() == Role::Button).last().unwrap().click();
    gui.run();
    let input = gui
        .harness
        .query_all_by_role(Role::MultilineTextInput)
        .find(|n| n.value().as_deref() == Some(before.as_str()))
        .expect("the note's text box");
    input.focus();
    input.type_text(" More.");
    gui.run();
    let typed = format!("{before} More.");
    assert!(
        gui.harness.query_all_by_role(Role::MultilineTextInput).any(|n| n.value().as_deref() == Some(typed.as_str())),
        "the text was typed"
    );
    // Tab moves the focus on: the box loses it.
    gui.harness.press_key(egui::Key::Tab);
    gui.run();
    gui.run();
    let (same, after) = note(&gui);
    assert_eq!(same, tile);
    assert_eq!(after, format!("{before} More."), "the typed text is kept");
}

/// A dashboard made after another was removed has an id of its own, so the
/// project with both (the first one brought back) saves and opens again.
#[test]
fn a_dashboard_brought_back_beside_a_new_one_saves_and_opens() {
    let dir = temp_dir("dashboard-ids");
    let path = dir.join("greenhouse.acraft");
    let mut gui = greenhouse();
    let first = shown_dashboard(&gui);
    let (p, _) = gui.app().find_dashboard(first).unwrap();
    let project = gui.app().projects[p].id;
    let id = open(&gui, first).dashboard.id.clone();
    gui.app_mut().remove_dashboard(first);
    let second = gui.app_mut().new_dashboard(project).unwrap();
    assert_ne!(open(&gui, second).dashboard.id, id);
    assert!(gui.app_mut().restore_removed_dashboard());
    assert_eq!(open(&gui, first).dashboard.id, id);
    let file = gui.app().project_file(project, true);
    crate::file_io::write_project_file(&file, &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(app_model::project::load_project_file(&text).unwrap().dashboards.len(), 2);

    // A file already written with one id twice opens too.
    let mut twice = file;
    twice.dashboards[1].id = twice.dashboards[0].id.clone();
    let text = app_model::project::save_project_file(&twice);
    let (back, notes) = app_model::project::load_project_file_noting(&text).unwrap();
    assert_eq!(back.dashboards.len(), 2);
    assert_ne!(back.dashboards[0].id, back.dashboards[1].id);
    assert!(notes.is_empty(), "nothing was lost: {notes:?}");
}

/// Undo on a dashboard brings a tile back on its own columns after columns
/// were inserted, renamed or removed in its table, or not at all when its
/// column is gone.
#[test]
fn a_tile_brought_back_by_undo_keeps_its_columns() {
    let mut gui = greenhouse();
    let id = shown_dashboard(&gui);
    let report_of = |gui: &Gui, tile: TileId| {
        open(gui, id).dashboard.tiles.iter().find(|t| t.id == tile).and_then(|t| match &t.content {
            TileContent::Report { table, report } => Some((table.clone(), report.clone())),
            _ => None,
        })
    };
    let tiles: Vec<TileId> = open(&gui, id).dashboard.tiles.iter().map(|t| t.id).collect();
    let (tile, table, report) = tiles
        .into_iter()
        .find_map(|t| report_of(&gui, t).map(|(table, r)| (t, table, r)))
        .filter(|(_, _, r)| !r.columns().is_empty())
        .expect("a report tile on columns");
    let index = gui.app().documents.iter().position(|d| d.table_id == table).unwrap();
    let names = |gui: &Gui, r: &app_model::SavedReport| -> Vec<String> {
        r.columns().iter().map(|&c| gui.app().documents[index].table.column(c).unwrap().name.clone()).collect()
    };
    let before = names(&gui, &report);
    assert!(gui.app_mut().edit_dashboard(id, app_model::DashboardEdit::RemoveTile { tile }));
    let edit = app_model::editing::Edit::new_columns(
        &gui.app().documents[index].table,
        0,
        stat_data::ColumnKind::Numeric,
        1,
        "First",
    );
    gui.app_mut().edit_document(index, edit).unwrap();
    gui.app_mut().dashboard_undo_redo(id, true);
    let (_, back) = report_of(&gui, tile).expect("the tile is back");
    assert_eq!(names(&gui, &back), before);

    // With its column deleted, Undo has nothing to bring back.
    assert!(gui.app_mut().edit_dashboard(id, app_model::DashboardEdit::RemoveTile { tile }));
    let users = |gui: &Gui, c: usize| gui.app().tile_column_use(index, c).is_none();
    if let Some(&column) = back.columns().iter().find(|&&c| users(&gui, c)) {
        gui.app_mut().documents[index].reports.clear();
        gui.app_mut().edit_document(index, app_model::editing::Edit::RemoveColumn { index: column }).unwrap();
        gui.app_mut().dashboard_undo_redo(id, true);
        assert!(report_of(&gui, tile).is_none());
    }
}

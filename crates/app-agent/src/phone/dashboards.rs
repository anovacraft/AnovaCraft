//! Dashboards on the iPhone: a project's pages of report tiles and notes
//! with filters every tile follows (see [`app_model::dashboard`]). The
//! phone shows the tiles in reading order, each report computed on its
//! table's filtered rows; changes go through [`DashboardEdit`]s, as on the
//! desktop, so the dashboard saves into the project unchanged in form.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `dashboard_new` | `project`, `name`, `tiles` (optional `add_report` and `add_text` edits, in order) | the dashboard |
//! | `dashboard` | `project`, `dashboard` | `id`, `name`, `tiles`, `filters`, `switchers`, `columns`, `tables` |
//! | `dashboard_plot` | `project`, `dashboard`, `tile`, `section` (empty for a graph tile), `width` | `png` |
//! | `dashboard_edit` | `project`, `dashboard`, `edit` | the dashboard |
//! | `dashboard_remove` | `project`, `dashboard` | the project |
//! | `dashboard_export` | `project`, `dashboard`, `path` | `path` (an HTML page) |
//! | `dashboard_tile` | `project`, `dashboard`, `tile` | `table`, `report`: a working table holding the report tile live (filtered rows, switchers applied), for the report commands |
//!
//! Edits (`edit.op`): `rename` (`name`), `add_report` (`table`, `report`:
//! a copy of that report of an open table of the project), `add_text`
//! (`text`, `heading`), `set_text` (`tile`, `text`, `heading`),
//! `remove_tile` (`tile`), `width` (`tile`, `columns` of the grid's
//! width), `move` (`tile`, `up`), `filter` (`column`, `levels` or `min` and
//! `max`), `remove_filter` (`column`), `switcher` (`column`, `choices`,
//! `current`), `remove_switcher` (`column`), `add_graph` (`table`: an empty
//! graph canvas tile).
//!
//! `dashboard_undo` and `dashboard_redo` (`project`, `dashboard`) step
//! through the dashboard's changes; `dashboard_publish` and
//! `dashboard_tile_store` are described in [`super::extras::dashboards`].

use app_model::dashboard::{
    Dashboard, DashboardEdit, DashboardId, FilteredTable, GridArea, SharedSwitcher, TextStyle, TileContent, TileId, TileOutput,
    compute_dashboard, compute_tile, filtered_table,
};
use app_model::project::{ProjectFile, ProjectTable, TableId};
use app_model::SavedReport;
use serde_json::{Value, json};
use stat_data::{ColumnData, MeasurementLevel};
use stat_viz::FilterCondition;
use stat_viz::export::VectorFormat;

use super::project::{key, parts, parts_mut, project_file, project_json};
use super::{bad, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 11] = [
    "dashboard_new",
    "dashboard",
    "dashboard_plot",
    "dashboard_edit",
    "dashboard_remove",
    "dashboard_export",
    "dashboard_tile",
    "dashboard_undo",
    "dashboard_redo",
    "dashboard_publish",
    "dashboard_tile_store",
];

/// Tile height of a new report tile, in grid rows (as on the desktop).
const REPORT_HEIGHT: u32 = 6;
/// Tile height of a new text tile.
const TEXT_HEIGHT: u32 = 2;

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

pub(super) fn dashboard_id(args: &Value) -> AgentResult<DashboardId> {
    Ok(DashboardId(text(args, "dashboard")?.to_owned()))
}

pub(super) fn tile_id(edit: &Value) -> AgentResult<TileId> {
    let n = edit.get("tile").and_then(Value::as_u64).ok_or_else(|| bad("`tile` is missing"))?;
    Ok(TileId(u32::try_from(n).map_err(|_| bad("no such tile"))?))
}

/// The open table of `id` in project `key`.
fn open_table(session: &Session, key: &str, id: &TableId) -> Option<String> {
    parts(session, key).ok()?.members.iter().find(|m| &m.id == id).map(|m| m.table.clone())
}

/// Run a dashboard command (see the module's table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    let k = key(args)?;
    match command {
        "dashboard_new" => {
            let name = args.get("name").and_then(Value::as_str).map(str::trim).filter(|n| !n.is_empty());
            let p = parts_mut(session, &k)?;
            let name = name.map_or_else(|| format!("Dashboard {}", p.shell.dashboards.len() + 1), str::to_owned);
            let id = p.shell.add_dashboard(name);
            let changed = std::mem::replace(&mut p.changed, true);
            // The tiles picked on the setup page, in order; none is added
            // when one of them fails.
            let tiles = args.get("tiles").and_then(Value::as_array).cloned().unwrap_or_default();
            for tile in &tiles {
                let op = tile.get("op").and_then(Value::as_str).unwrap_or_default();
                let added = if matches!(op, "add_report" | "add_text") {
                    edit_dashboard(session, &k, &id, tile)
                } else {
                    Err(bad(format!("a new dashboard's tiles are reports and texts, not {op:?}")))
                };
                if let Err(e) = added {
                    let p = parts_mut(session, &k)?;
                    p.shell.remove_dashboard(&id);
                    p.changed = changed;
                    return Err(e);
                }
            }
            show(session, &k, &id)
        }
        "dashboard" => show(session, &k, &dashboard_id(args)?),
        "dashboard_plot" => plot(session, &k, args),
        "dashboard_edit" => {
            let id = dashboard_id(args)?;
            let edit = args.get("edit").ok_or_else(|| bad("`edit` is missing"))?;
            let before = parts(session, &k)?.shell.dashboard(&id).cloned();
            edit_dashboard(session, &k, &id, edit)?;
            super::extras::dashboards::remember(session, &k, &id, before, text(edit, "op")?);
            show(session, &k, &id)
        }
        "dashboard_remove" => {
            let id = dashboard_id(args)?;
            let p = parts_mut(session, &k)?;
            p.shell.remove_dashboard(&id).ok_or_else(|| bad("no such dashboard"))?;
            p.changed = true;
            let prefix = format!("{k}/{}/", id.0);
            let gone: Vec<String> = session.phone_tiles.iter().filter(|(t, _)| t.starts_with(&prefix)).map(|(_, v)| v.clone()).collect();
            session.phone_tiles.retain(|t, _| !t.starts_with(&prefix));
            session.close(&gone);
            project_json(session, &k)
        }
        "dashboard_export" => export(session, &k, &dashboard_id(args)?, text(args, "path")?),
        "dashboard_tile" => open_tile(session, &k, args),
        c @ ("dashboard_undo" | "dashboard_redo" | "dashboard_publish" | "dashboard_tile_store") => {
            super::extras::dashboards::call(session, &k, c, args)
        }
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

pub(super) fn find<'a>(file: &'a ProjectFile, id: &DashboardId) -> AgentResult<&'a Dashboard> {
    file.dashboard(id).ok_or_else(|| bad(format!("no dashboard {:?}", id.0)))
}

/// The project with only the tables dashboard `id` reads (or its tile
/// `tile` alone).
fn dashboard_file(session: &Session, k: &str, id: &DashboardId, tile: Option<TileId>) -> AgentResult<ProjectFile> {
    let p = parts(session, k)?;
    let mut file = p.shell.clone();
    file.tables.clear();
    let d = find(&p.shell, id)?;
    let read: Vec<&TableId> = match tile {
        Some(t) => d.tile(t).and_then(|t| t.content.table()).into_iter().collect(),
        None => d.tables(),
    };
    for m in p.members.iter().filter(|m| read.contains(&&m.id)) {
        let doc = session.document(&m.table).ok_or_else(|| bad(format!("table {} was closed", m.table)))?;
        file.tables.push(ProjectTable {
            id: m.id.clone(),
            table: doc.project.table.clone(),
            rows: doc.project.rows.clone(),
            reports: Vec::new(),
            external: None,
            lineage: None,
        });
    }
    Ok(file)
}

/// `Plants · 45 of 60 rows`, under a report tile's title.
fn meta(file: &ProjectFile, filtered: Option<&FilteredTable>, table: &TableId) -> String {
    let Some(t) = file.table(table) else { return String::new() };
    let n = t.table.n_rows();
    match filtered {
        Some(f) if f.filter.is_active() => format!("{} · {} of {n} rows", t.table.name(), f.filter.rows_kept()),
        _ => format!("{} · {n} rows", t.table.name()),
    }
}

/// The dashboard as the phone shows it.
pub(super) fn show(session: &Session, k: &str, id: &DashboardId) -> AgentResult<Value> {
    let file = dashboard_file(session, k, id, None)?;
    let d = find(&file, id)?;
    // The reports are kept, and the tiles' own screens show them without
    // computing them again (`dashboard_tile`).
    let filtered: Vec<FilteredTable> = d.tables().into_iter().filter_map(|t| filtered_table(&file, d, t)).collect();
    // Reading order: top to bottom, then left to right.
    let mut order: Vec<usize> = (0..d.tiles.len()).collect();
    order.sort_by_key(|&i| (d.tiles[i].area.row, d.tiles[i].area.column));
    let tiles: Vec<Value> = order
        .iter()
        .map(|&i| {
            let tile = &d.tiles[i];
            let area = tile.area;
            let place = json!({ "column": area.column, "row": area.row, "width": area.width, "height": area.height });
            match &tile.content {
                TileContent::Text { text, style } => json!({
                    "id": tile.id.0, "area": place, "kind": "text", "text": text, "heading": *style == TextStyle::Heading,
                }),
                TileContent::Report { table, report } => {
                    let graph = matches!(report.as_ref(), SavedReport::Graph { .. });
                    let rows = filtered.iter().find(|f| f.table == *table);
                    let (title, error, switched) = match (file.table(table), rows) {
                        (Some(t), Some(f)) => {
                            let s = d.switched_report(report, &t.table);
                            match app_model::report_cache::computed(&s.report, &t.table, &f.rows) {
                                Ok(r) => (r.title.clone(), Value::Null, s.applied),
                                Err(e) => (String::new(), json!(e.to_string()), s.applied),
                            }
                        }
                        _ => (String::new(), json!("The tile's table is gone."), Vec::new()),
                    };
                    let switched: Vec<String> = switched.iter().map(|(a, b)| format!("{a} → {b}")).collect();
                    json!({
                        "id": tile.id.0, "area": place, "kind": "report", "title": title, "graph": graph,
                        "table": open_table(session, k, table), "meta": meta(&file, rows, table),
                        "error": error, "switched": switched,
                    })
                }
            }
        })
        .collect();
    // Columns a filter or picker can use: every column of the tables the
    // tiles read, once.
    let mut columns: Vec<Value> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for t in d.tables() {
        let Some(pt) = file.table(t) else { continue };
        for c in pt.table.columns() {
            if seen.insert(c.name.clone()) {
                let continuous = matches!(c.data, ColumnData::Numeric(_)) && c.level == MeasurementLevel::Continuous;
                columns.push(json!({ "name": c.name, "continuous": continuous }));
            }
        }
    }
    let filters: Vec<Value> = d
        .filters
        .iter()
        .map(|c| match c {
            FilterCondition::Levels { column, levels } => json!({
                "column": column, "kind": "levels", "levels": levels, "all": levels_of(&file, d, column),
                "text": c.describe(),
            }),
            FilterCondition::Range { column, min, max } => {
                let (lo, hi) = range_of(&file, d, column);
                json!({ "column": column, "kind": "range", "min": min, "max": max, "lo": lo, "hi": hi, "text": c.describe() })
            }
        })
        .collect();
    let switchers: Vec<Value> = d
        .switchers
        .iter()
        .map(|s| json!({ "column": s.column, "choices": s.choices, "current": s.current }))
        .collect();
    let members = &parts(session, k)?.members;
    let tables: Vec<Value> = members
        .iter()
        .filter_map(|m| {
            let doc = session.document(&m.table)?;
            let table = &doc.project.table;
            let reports: Vec<Value> = doc
                .project
                .reports
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let title = app_model::report_cache::title(r, table, &doc.project.rows);
                    json!({ "index": i, "title": title })
                })
                .collect();
            Some(json!({ "table": m.table, "name": table.name(), "reports": reports }))
        })
        .collect();
    let (undo, redo) = super::extras::dashboards::history(session, k, id);
    Ok(json!({
        "id": d.id.0, "name": d.name, "grid_columns": d.grid_columns, "tiles": tiles,
        "filters": filters, "switchers": switchers, "columns": columns, "tables": tables,
        "undo": undo, "redo": redo,
    }))
}

/// Distinct values of `column` across the dashboard's tables (first 500).
fn levels_of(file: &ProjectFile, d: &Dashboard, column: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for t in d.tables() {
        let Some(pt) = file.table(t) else { continue };
        let Some(c) = pt.table.columns().iter().find(|c| c.name == column) else { continue };
        for r in 0..pt.table.n_rows() {
            let v = c.cell_text(r);
            if !v.is_empty() && seen.insert(v.clone()) {
                out.push(v);
                if out.len() == 500 {
                    return out;
                }
            }
        }
    }
    out
}

fn range_of(file: &ProjectFile, d: &Dashboard, column: &str) -> (f64, f64) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for t in d.tables() {
        let Some(values) = file.table(t).and_then(|pt| pt.table.columns().iter().find(|c| c.name == column)).and_then(|c| c.as_numeric()) else {
            continue;
        };
        for &v in values.iter().filter(|v| v.is_finite()) {
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    if lo.is_finite() { (lo, hi) } else { (0.0, 1.0) }
}

/// A report tile as a working table the phone's report screen can show
/// live (plots with their gestures, the Response Explorer, the 3-D
/// surface): its table's data with the dashboard's filtered rows and the
/// tile's report (column switchers applied) as report 0. Opening the tile
/// again (after a filter or switcher changed) refreshes the same table.
fn open_tile(session: &mut Session, k: &str, args: &Value) -> AgentResult<Value> {
    let tid = tile_id(args)?;
    let file = dashboard_file(session, k, &dashboard_id(args)?, Some(tid))?;
    let d = find(&file, &dashboard_id(args)?)?;
    let tile = d.tile(tid).ok_or_else(|| bad("no such tile"))?;
    let TileContent::Report { table, report } = &tile.content else { return Err(bad("a text tile has no report")) };
    let filtered = filtered_table(&file, d, table).ok_or_else(|| bad("the tile's table is gone"))?;
    let data = file.table(table).ok_or_else(|| bad("the tile's table is gone"))?.table.clone();
    let switched = d.switched_report(report, &data).report;
    let project = app_model::Project {
        table: data,
        rows: filtered.rows,
        reports: vec![switched],
        origin: None,
        external: None,
        scripts: Vec::new(),
    };
    let key = format!("{k}/{}/{}", d.id.0, tid.0);
    let open = session.phone_tiles.get(&key).cloned().filter(|id| session.document(id).is_some());
    let id = match open {
        Some(id) => {
            let doc = session.document_mut(&id).ok_or_else(|| bad("no such tile"))?;
            doc.project = project;
            id
        }
        None => {
            let id = session.add_working_copy(project);
            session.phone_tiles.insert(key, id.clone());
            id
        }
    };
    Ok(json!({ "table": id, "report": 0 }))
}

/// One plot of a report tile (or a graph tile's graph) as a PNG for the
/// phone, drawn on the filtered rows.
fn plot(session: &Session, k: &str, args: &Value) -> AgentResult<Value> {
    let file = project_file(session, k)?;
    let d = find(&file, &dashboard_id(args)?)?;
    let tid = tile_id(args)?;
    let tile = d.tile(tid).ok_or_else(|| bad("no such tile"))?;
    let TileContent::Report { table, report } = &tile.content else { return Err(bad("a text tile has no plot")) };
    let filtered = filtered_table(&file, d, table).ok_or_else(|| bad("the tile's table is gone"))?;
    let data = &file.table(table).ok_or_else(|| bad("the tile's table is gone"))?.table;
    let width = args.get("width").and_then(Value::as_f64).filter(|w| w.is_finite()).unwrap_or(340.0).clamp(280.0, 600.0);
    let height = (width * 0.75).round();
    let section = args.get("section").and_then(Value::as_str).unwrap_or("");
    let bytes = if section.is_empty() {
        let switched = d.switched_report(report, data);
        let SavedReport::Graph { spec } = &switched.report else { return Err(bad("name the plot's section")) };
        super::graph::screen_picture(spec, data, &filtered.rows, width, height, args.get("dark").and_then(Value::as_bool).unwrap_or(false))?
    } else {
        let computed = compute_tile(&file, d, tid).ok_or_else(|| bad("no such tile"))?;
        let TileOutput::Report { report: Ok(r), .. } = computed.output else {
            return Err(bad("the tile's report could not be computed"));
        };
        let s = r.sections.iter().find(|s| s.title == section).ok_or_else(|| bad("no such section"))?;
        let layout = app_model::report_figure::FigureLayout { width, height, ..Default::default() };
        let untitled = app_model::ReportSection { title: String::new(), ..s.clone() };
        let rows = r.saved.plot_rows(data, &filtered.rows);
        app_model::report_figure::section_figure_with(&untitled, Some(&rows), VectorFormat::Png, layout)
            .ok_or_else(|| bad("this section cannot be drawn as a picture"))?
    };
    Ok(json!({ "png": crate::base64(&bytes) }))
}

pub(super) fn edit_dashboard(session: &mut Session, k: &str, id: &DashboardId, edit: &Value) -> AgentResult<()> {
    let op = text(edit, "op")?;
    // Copies of reports and the tables' ids are read before borrowing the
    // dashboard to change it.
    // A new graph canvas tile: an empty graph of the chosen table.
    let graph_table = if op == "add_graph" {
        let table = text(edit, "table")?;
        let tid = parts(session, k)?
            .members
            .iter()
            .find(|m| m.table == table)
            .map(|m| m.id.clone())
            .ok_or_else(|| bad("that table is not in this project"))?;
        Some(tid)
    } else {
        None
    };
    let report_copy = if op == "add_report" {
        let table = text(edit, "table")?;
        let doc = session.document(table).ok_or_else(|| bad("no such open table"))?;
        let i = super::index(edit, "report");
        let saved = doc.project.reports.get(i).cloned().ok_or_else(|| bad("no such report"))?;
        let tid = parts(session, k)?
            .members
            .iter()
            .find(|m| m.table == table)
            .map(|m| m.id.clone())
            .ok_or_else(|| bad("that table is not in this project"))?;
        Some((tid, saved))
    } else {
        None
    };
    let p = parts_mut(session, k)?;
    let d = p.shell.dashboard(id).ok_or_else(|| bad("no such dashboard"))?.clone();
    let heading = |e: &Value| if e.get("heading").and_then(Value::as_bool).unwrap_or(false) { TextStyle::Heading } else { TextStyle::Body };
    let mut edits: Vec<DashboardEdit> = Vec::new();
    match op {
        "rename" => {
            let name = text(edit, "name")?.trim();
            if name.is_empty() {
                return Err(bad("a dashboard needs a name"));
            }
            let d = p.shell.dashboard_mut(id).ok_or_else(|| bad("no such dashboard"))?;
            name.clone_into(&mut d.name);
            p.changed = true;
            return Ok(());
        }
        "add_report" => {
            let (table, report) = report_copy.ok_or_else(|| bad("no report"))?;
            let content = TileContent::Report { table, report: Box::new(report) };
            edits.push(d.add_tile_edit(content, d.grid_columns, REPORT_HEIGHT));
        }
        "add_graph" => {
            let table = graph_table.ok_or_else(|| bad("no table"))?;
            let content = TileContent::Report { table, report: Box::new(SavedReport::Graph { spec: Box::default() }) };
            edits.push(d.add_tile_edit(content, d.grid_columns, REPORT_HEIGHT));
        }
        "add_text" => {
            let content = TileContent::Text { text: text(edit, "text")?.to_owned(), style: heading(edit) };
            edits.push(d.add_tile_edit(content, d.grid_columns, TEXT_HEIGHT));
        }
        "set_text" => {
            let tile = tile_id(edit)?;
            let content = TileContent::Text { text: text(edit, "text")?.to_owned(), style: heading(edit) };
            edits.push(DashboardEdit::SetTileContent { tile, content });
        }
        "remove_tile" => edits.push(DashboardEdit::RemoveTile { tile: tile_id(edit)? }),
        "width" => {
            let tile = tile_id(edit)?;
            let t = d.tile(tile).ok_or_else(|| bad("no such tile"))?;
            let columns = edit.get("columns").and_then(Value::as_u64).and_then(|c| u32::try_from(c).ok()).unwrap_or(d.grid_columns);
            let width = columns.clamp(1, d.grid_columns);
            // Start the tile where it fits at its new width: its own place
            // if free, else the first free place.
            let mut trial = d.clone();
            DashboardEdit::RemoveTile { tile }.apply(&mut trial).map_err(failed)?;
            let here = GridArea::new(t.area.column.min(d.grid_columns - width), t.area.row, width, t.area.height);
            let area = if trial.check_area(here, None).is_ok() { here } else { trial.free_area(width, t.area.height) };
            // Apply in an order that never overlaps: out of the way first.
            let mut work = d.clone();
            let far = work.tiles.iter().map(|t| t.area.bottom()).max().unwrap_or(0);
            let far = u32::try_from(far).unwrap_or(0);
            let steps = [
                DashboardEdit::MoveTile { tile, column: 0, row: far },
                DashboardEdit::ResizeTile { tile, width: area.width, height: area.height },
                DashboardEdit::MoveTile { tile, column: area.column, row: area.row },
            ];
            for s in steps {
                s.apply(&mut work).map_err(failed)?;
            }
            *p.shell.dashboard_mut(id).ok_or_else(|| bad("no such dashboard"))? = work;
            p.changed = true;
            return Ok(());
        }
        "move" => {
            let tile = tile_id(edit)?;
            let up = edit.get("up").and_then(Value::as_bool).unwrap_or(true);
            let moved = reorder(&d, tile, up)?;
            *p.shell.dashboard_mut(id).ok_or_else(|| bad("no such dashboard"))? = moved;
            p.changed = true;
            return Ok(());
        }
        "filter" => {
            let column = text(edit, "column")?.to_owned();
            let condition = if let Some(levels) = edit.get("levels").and_then(Value::as_array) {
                FilterCondition::Levels { column, levels: levels.iter().filter_map(Value::as_str).map(str::to_owned).collect() }
            } else {
                let min = edit.get("min").and_then(Value::as_f64).ok_or_else(|| bad("`min` is missing"))?;
                let max = edit.get("max").and_then(Value::as_f64).ok_or_else(|| bad("`max` is missing"))?;
                FilterCondition::Range { column, min: min.min(max), max: max.max(min) }
            };
            edits.push(DashboardEdit::SetFilter { condition });
        }
        "remove_filter" => edits.push(DashboardEdit::RemoveFilter { column: text(edit, "column")?.to_owned() }),
        "switcher" => {
            let column = text(edit, "column")?;
            let choices: Vec<String> = edit
                .get("choices")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default();
            let mut s = SharedSwitcher::new(column, choices);
            if let Some(cur) = edit.get("current").and_then(Value::as_str).filter(|c| s.choices.iter().any(|x| x == c)) {
                s = s.showing(cur);
            }
            edits.push(DashboardEdit::SetSwitcher { switcher: s });
        }
        "remove_switcher" => edits.push(DashboardEdit::RemoveSwitcher { column: text(edit, "column")?.to_owned() }),
        other => return Err(bad(format!("unknown dashboard edit {other:?}"))),
    }
    // Edits check tiles against the project's tables, so they run on the
    // whole project and the dashboards are kept.
    let mut file = project_file(session, k)?;
    for e in edits {
        file.edit_dashboard(id, e).map_err(failed)?;
    }
    let p = parts_mut(session, k)?;
    p.shell.dashboards = file.dashboards;
    p.changed = true;
    Ok(())
}

/// `d` with tile `tile` one place earlier (`up`) or later in reading order:
/// the tiles are laid out again in the new order, each at its own size, at
/// the first free place.
fn reorder(d: &Dashboard, tile: TileId, up: bool) -> AgentResult<Dashboard> {
    let mut order: Vec<usize> = (0..d.tiles.len()).collect();
    order.sort_by_key(|&i| (d.tiles[i].area.row, d.tiles[i].area.column));
    let at = order.iter().position(|&i| d.tiles[i].id == tile).ok_or_else(|| bad("no such tile"))?;
    let to = if up { at.checked_sub(1) } else { (at + 1 < order.len()).then_some(at + 1) };
    let Some(to) = to else { return Ok(d.clone()) };
    order.swap(at, to);
    let mut out = d.clone();
    out.tiles.clear();
    for i in order {
        let t = &d.tiles[i];
        let area = out.free_area(t.area.width, t.area.height);
        let mut copy = t.clone();
        copy.area = area;
        out.tiles.push(copy);
    }
    Ok(out)
}

fn export(session: &Session, k: &str, id: &DashboardId, path: &str) -> AgentResult<Value> {
    let file = project_file(session, k)?;
    let d = find(&file, id)?;
    let results = compute_dashboard(&file, d);
    let date = app_model::html_export::export_date();
    let project_name = project_json(session, k)?.get("name").and_then(Value::as_str).unwrap_or("Project").to_owned();
    // Everything the tiles borrow, made first.
    struct Prepared {
        title: String,
        saved: SavedReport,
        sections: Result<Vec<app_model::ReportSection>, String>,
        closed: Vec<usize>,
        meta: String,
        table: TableId,
    }
    let prepared: Vec<Option<Prepared>> = d
        .tiles
        .iter()
        .map(|tile| {
            let TileContent::Report { table, report } = &tile.content else { return None };
            let computed = results.tile(tile.id)?;
            let TileOutput::Report { report: result, .. } = &computed.output else { return None };
            let data = &file.table(table)?.table;
            let saved = d.switched_report(report, data).report;
            let (title, sections, closed) = match result {
                Ok(r) => (
                    r.title.clone(),
                    Ok(r.sections.clone()),
                    r.sections.iter().enumerate().filter(|(_, s)| s.kind.starts_closed()).map(|(i, _)| i).collect(),
                ),
                Err(e) => (app_model::analysis_key(&saved, data), Err(e.to_string()), Vec::new()),
            };
            Some(Prepared { title, saved, sections, closed, meta: meta(&file, results.tables.iter().find(|f| f.table == *table), table), table: table.clone() })
        })
        .collect();
    let mut tiles = Vec::new();
    for (tile, prep) in d.tiles.iter().zip(&prepared) {
        let content = match (&tile.content, prep) {
            (TileContent::Text { text, style }, _) => {
                app_model::html_export::HtmlTileContent::Text { text, heading: *style == TextStyle::Heading }
            }
            (TileContent::Report { .. }, Some(p)) => {
                let Some(t) = file.table(&p.table) else { continue };
                let Some(filtered) = results.table(&p.table) else { continue };
                app_model::html_export::HtmlTileContent::Report {
                    report: app_model::html_export::HtmlReport {
                        title: &p.title,
                        saved: &p.saved,
                        sections: p.sections.as_deref().map_err(String::as_str),
                        closed: &p.closed,
                    },
                    source: app_model::html_export::HtmlSource {
                        table_name: t.table.name(),
                        rows: &filtered.rows,
                        data: Some(&t.table),
                        date: &date,
                    },
                    meta: &p.meta,
                }
            }
            (TileContent::Report { .. }, None) => continue,
        };
        tiles.push(app_model::html_export::HtmlTile { area: tile.area, content });
    }
    let filters: Vec<String> = d.filters.iter().map(FilterCondition::describe).collect();
    let switchers: Vec<String> = d.switchers.iter().filter(|s| s.is_switched()).map(SharedSwitcher::describe).collect();
    let html = app_model::html_export::dashboard_html(
        app_model::html_export::HtmlDashboard {
            title: &d.name,
            project: &project_name,
            filters: &filters,
            switchers: &switchers,
            grid_columns: d.grid_columns,
            date: &date,
        },
        &tiles,
    );
    app_model::safe_write::write_file(path, html).map_err(|e| AgentError::Failed(format!("could not write {path}: {e}")))?;
    Ok(json!({ "path": path }))
}

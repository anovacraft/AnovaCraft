//! Dashboard extras on the iPhone: undo and redo of a dashboard's changes,
//! publishing a dashboard as a web app ([`app_model::web_publish`]), and
//! keeping a graph canvas tile's graph after it was edited in the graph
//! builder.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `dashboard_undo`, `dashboard_redo` | `project`, `dashboard` | the dashboard |
//! | `dashboard_publish` | `project`, `dashboard`, `folder`, `viewer` (the folder holding the web viewer), `notices` (the licence notices file) | `folder` |
//! | `dashboard_tile_store` | `project`, `dashboard`, `tile` | the dashboard (the tile's working table's graph becomes the tile's) |

use std::path::Path;

use app_model::SavedReport;
use app_model::dashboard::{Dashboard, DashboardEdit, DashboardId, TileContent};
use app_model::web_publish::{NOTICES_FILE, PROJECT_FILE, VIEWER_FILES, index_html, published_project};
use serde_json::{Value, json};

use super::super::dashboards::{dashboard_id, find, show, tile_id};
use super::super::project::{parts, parts_mut, project_file, project_json};
use super::super::{bad, text};
use crate::{AgentError, AgentResult, Session};

/// Most changes kept for undo, per dashboard.
const UNDO_LIMIT: usize = 100;

/// One dashboard's undo and redo steps: the dashboard before each change.
#[derive(Debug, Clone, Default)]
pub(crate) struct History {
    undo: Vec<Dashboard>,
    redo: Vec<Dashboard>,
}

fn history_key(k: &str, id: &DashboardId) -> String {
    format!("{k}/{}", id.0)
}

/// Whether dashboard `id` of project `k` has a change to undo, and one to redo.
pub(crate) fn history(session: &Session, k: &str, id: &DashboardId) -> (bool, bool) {
    session.phone_dashboard_history.get(&history_key(k, id)).map_or((false, false), |h| (!h.undo.is_empty(), !h.redo.is_empty()))
}

/// Keep `before` (the dashboard before a change) for undo, when the change
/// changed it.
pub(crate) fn remember(session: &mut Session, k: &str, id: &DashboardId, before: Option<Dashboard>, _op: &str) {
    let Some(before) = before else { return };
    let now = parts(session, k).ok().and_then(|p| p.shell.dashboard(id).cloned());
    if now.as_ref() == Some(&before) {
        return;
    }
    let h = session.phone_dashboard_history.entry(history_key(k, id)).or_default();
    h.undo.push(before);
    if h.undo.len() > UNDO_LIMIT {
        h.undo.remove(0);
    }
    h.redo.clear();
}

fn step(session: &mut Session, k: &str, id: &DashboardId, undo: bool) -> AgentResult<Value> {
    let current = parts(session, k)?.shell.dashboard(id).cloned().ok_or_else(|| bad("no such dashboard"))?;
    let target = {
        let h = session.phone_dashboard_history.entry(history_key(k, id)).or_default();
        let (from, to) = if undo { (&mut h.undo, &mut h.redo) } else { (&mut h.redo, &mut h.undo) };
        let target = from.pop().ok_or_else(|| bad(if undo { "nothing to undo" } else { "nothing to redo" }))?;
        to.push(current);
        target
    };
    let p = parts_mut(session, k)?;
    *p.shell.dashboard_mut(id).ok_or_else(|| bad("no such dashboard"))? = target;
    p.changed = true;
    show(session, k, id)
}

/// Write the published folder for dashboard `id` (see
/// [`app_model::web_publish`]): the project, the licence notices, the
/// viewer and the page. Refuses a folder whose `index.html` AnovaCraft did
/// not write.
fn publish(session: &Session, k: &str, id: &DashboardId, args: &Value) -> AgentResult<Value> {
    let folder = Path::new(text(args, "folder")?);
    let viewer = args.get("viewer").and_then(Value::as_str).map(Path::new);
    let viewer = viewer
        .filter(|v| VIEWER_FILES.iter().all(|f| v.join(f).is_file()))
        .ok_or_else(|| AgentError::Failed("This copy of AnovaCraft has no web viewer to publish with.".into()))?;
    let notices = Path::new(text(args, "notices")?);
    let file = project_file(session, k)?;
    let d = find(&file, id)?;
    let project_name = project_json(session, k)?.get("name").and_then(Value::as_str).unwrap_or("Project").to_owned();
    let title = format!("{} · {project_name}", d.name);
    let published = published_project(file.clone(), id);
    let index = folder.join("index.html");
    let ours = br#"<meta name="generator" content="AnovaCraft">"#;
    match std::fs::read(&index) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Ok(existing) if existing.windows(ours.len()).any(|w| w == ours) => {}
        _ => {
            return Err(AgentError::Failed(
                "The folder already has an index.html that AnovaCraft did not write. Choose an empty folder.".into(),
            ));
        }
    }
    let failed = |name: &str, e: std::io::Error| AgentError::Failed(format!("could not write {name}: {e}"));
    app_model::safe_write::write_file(folder.join(PROJECT_FILE), app_model::project::save_project_file(&published))
        .map_err(|e| failed(PROJECT_FILE, e))?;
    std::fs::copy(notices, folder.join(NOTICES_FILE)).map_err(|e| failed(NOTICES_FILE, e))?;
    for name in VIEWER_FILES {
        std::fs::copy(viewer.join(name), folder.join(name)).map_err(|e| failed(name, e))?;
    }
    // The page last, so a folder with a page always has what it loads.
    app_model::safe_write::write_file(&index, index_html(&title)).map_err(|e| failed("index.html", e))?;
    Ok(json!({ "folder": folder.display().to_string() }))
}

/// Keep the graph of a graph canvas tile's working table (edited in the
/// graph builder) as the tile's graph.
fn store_tile(session: &mut Session, k: &str, id: &DashboardId, args: &Value) -> AgentResult<Value> {
    let tid = tile_id(args)?;
    let file = project_file(session, k)?;
    let d = find(&file, id)?;
    let tile = d.tile(tid).ok_or_else(|| bad("no such tile"))?;
    let TileContent::Report { table, report } = &tile.content else { return Err(bad("a text tile has no graph")) };
    let working = session
        .phone_tiles
        .get(&format!("{k}/{}/{}", id.0, tid.0))
        .and_then(|w| session.document(w))
        .and_then(|doc| doc.project.reports.first().cloned())
        .ok_or_else(|| bad("the tile was not opened"))?;
    let data = &file.table(table).ok_or_else(|| bad("the tile's table is gone"))?.table;
    // Unchanged (as the tile shows it now): nothing to keep.
    if !matches!(working, SavedReport::Graph { .. }) || d.switched_report(report, data).report == working {
        return show(session, k, id);
    }
    let before = d.clone();
    let content = TileContent::Report { table: table.clone(), report: Box::new(working) };
    let mut file = file;
    file.edit_dashboard(id, DashboardEdit::SetTileContent { tile: tid, content })
        .map_err(|e| AgentError::Failed(e.to_string()))?;
    let p = parts_mut(session, k)?;
    p.shell.dashboards = file.dashboards;
    p.changed = true;
    remember(session, k, id, Some(before), "graph");
    show(session, k, id)
}

/// Run one of this module's commands.
pub(crate) fn call(session: &mut Session, k: &str, command: &str, args: &Value) -> AgentResult<Value> {
    let id = dashboard_id(args)?;
    match command {
        "dashboard_undo" => step(session, k, &id, true),
        "dashboard_redo" => step(session, k, &id, false),
        "dashboard_publish" => publish(session, k, &id, args),
        "dashboard_tile_store" => store_tile(session, k, &id, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

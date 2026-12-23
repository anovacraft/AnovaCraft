//! A project as the iPhone app holds it: its tables are open tables of the
//! session, and everything else the project file carries (dashboards,
//! notes, notebooks, folders, its name and window layout, each table's id
//! and how it was made) is kept here, under a project key, so File ▸ Save
//! writes the whole project back as the desktop app does.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `project_attach` | `tables`, `path` (optional; a `.acraft` file the tables were opened from) | `project` (key) and the project (as `project`) |
//! | `project` | `project` | `key`, `name`, `notes`, `path`, `tables`, `dashboards` (`id`, `name`, `tiles`), `changed` |
//! | `set_notes` | `project`, `text` | the project |
//! | `rename_project` | `project`, `name` (empty: the file's name) | the project |
//! | `add_tables` | `project`, `tables` | the project |
//! | `remove_table` | `project`, `table` | the project |
//! | `save_project` | `project`, `path` (optional; a new place, Save as) | `path`, `left_out` (a note for each report or dashboard tile the file could not hold) |
//! | `save_template` | `project`, `path` | `path`, `notes` |
//! | `detach_project` | `project` | |
//! | `autosave_project` | `project`, `path` | `path`, `changed` (written to `path` as a copy; the project keeps its own file and stays unsaved) |
//! | `project_copy` | `project`, `path` | `path`, `left_out` (written to `path` for the person to place, Save as; nothing counts as saved yet) |
//! | `project_placed` | `project`, `path` | the project (the last `project_copy` was placed at `path`, now the project's file; what it held is saved) |
//! | `project_relink` | `project`, `path` (the file it belongs to, or null), `changed` | the project |

use std::path::{Path, PathBuf};

use app_model::project::{
    ProjectFile, ProjectTable, TableId, TableLineage, load_project_file_noting, save_project_file, save_project_file_noting,
};
use serde_json::{Value, json};

use super::{bad, ids, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 13] = [
    "project_attach",
    "project",
    "set_notes",
    "rename_project",
    "add_tables",
    "remove_table",
    "save_project",
    "save_template",
    "detach_project",
    "autosave_project",
    "project_copy",
    "project_placed",
    "project_relink",
];

/// One table of a project: the open table's id, its id in the file, and
/// how it was made (as the file recorded it).
#[derive(Debug, Clone)]
pub struct Member {
    /// The open table ([`crate::table_id`]).
    pub table: String,
    /// Its id in the project file.
    pub id: TableId,
    /// Its lineage as read from the file (`None`: made on the phone, or a
    /// source table).
    pub lineage: Option<TableLineage>,
}

/// A project's parts beyond its tables' data, reports and row states.
#[derive(Debug, Clone, Default)]
pub struct ProjectParts {
    /// The project file it was opened from or last saved to.
    pub path: Option<PathBuf>,
    /// The tables, in tab order.
    pub members: Vec<Member>,
    /// Dashboards, notes, notebooks, folders, name and layout (its
    /// `tables` stay empty; [`project_file`] fills them in).
    pub shell: ProjectFile,
    /// Notes, name or dashboards changed since the last save.
    pub changed: bool,
    /// The ids of each table's reports when the folders' report positions
    /// were last matched to them ([`super::extras::folders::shifted`]).
    pub report_ids: std::collections::BTreeMap<String, Vec<u64>>,
    /// What the last autosave copy held, and where it is.
    autosaved: Option<(PathBuf, Contents)>,
    /// What the copy made for Save as holds, until it is placed.
    copied: Option<Copied>,
}

/// What a project file written now would hold, cheaply compared: every
/// table's state, the parts beyond the tables, and when the project's own
/// file (which keeps the scripts and notebooks) was written.
#[derive(Debug, Clone, PartialEq)]
struct Contents {
    tables: Vec<(String, Option<super::editing::Mark>)>,
    shell: String,
    own: Option<(std::time::SystemTime, u64)>,
}

/// The state a copy was made in: each table's, and how many of its reports
/// were not saved yet.
#[derive(Debug, Clone)]
struct Copied {
    tables: Vec<(String, super::editing::Mark, usize)>,
    lineages: Vec<(String, Option<TableLineage>)>,
}

/// The project key of the request.
pub(crate) fn key(args: &Value) -> AgentResult<String> {
    text(args, "project").map(str::to_owned)
}

/// The parts of project `key`.
pub(crate) fn parts<'a>(session: &'a Session, key: &str) -> AgentResult<&'a ProjectParts> {
    session.phone_projects.get(key).ok_or_else(|| bad(format!("no open project is {key:?}")))
}

pub(crate) fn parts_mut<'a>(session: &'a mut Session, key: &str) -> AgentResult<&'a mut ProjectParts> {
    session.phone_projects.get_mut(key).ok_or_else(|| bad(format!("no open project is {key:?}")))
}

/// The whole project as a file holds it: the shell with every table as it
/// is open now. A table made by a table operation on the phone gets a
/// lineage that links its sources, by name, to the project's tables.
pub(crate) fn project_file(session: &Session, key: &str) -> AgentResult<ProjectFile> {
    let p = parts(session, key)?;
    let mut file = p.shell.clone();
    file.tables.clear();
    let now = super::extras::folders::report_ids(session, &p.members);
    file.folders = super::extras::folders::shifted(&p.shell.folders, &p.members, &p.report_ids, &now);
    for (i, m) in p.members.iter().enumerate() {
        let doc = session.document(&m.table).ok_or_else(|| bad(format!("table {} was closed", m.table)))?;
        if i == 0 {
            file.scripts.clone_from(&doc.project.scripts);
        }
        file.tables.push(ProjectTable {
            id: m.id.clone(),
            table: doc.project.table.clone(),
            rows: doc.project.rows.clone(),
            reports: doc.project.reports.clone(),
            external: doc.project.external.clone(),
            lineage: m.lineage.clone(),
        });
    }
    // How the phone's Data menu made each table, with its sources named by
    // their ids in this file (phone::data keeps it, updated by Update).
    let file_ids: std::collections::BTreeMap<String, TableId> =
        p.members.iter().map(|m| (m.table.clone(), m.id.clone())).collect();
    for (i, m) in p.members.iter().enumerate() {
        if let Some(lineage) = super::data::lineage_for_file(session, &m.table, &file_ids) {
            file.tables[i].lineage = Some(lineage);
        }
    }
    // Otherwise, tables whose origin names their sources.
    for (i, m) in p.members.iter().enumerate() {
        if file.tables[i].lineage.is_some() {
            continue;
        }
        let Some(origin) = session.document(&m.table).and_then(|d| d.project.origin.clone()) else { continue };
        let sources: Vec<Option<(&TableId, app_model::table_ops::Source<'_>)>> = origin
            .sources
            .iter()
            .map(|name| {
                file.tables
                    .iter()
                    .enumerate()
                    .find(|(j, t)| *j != i && t.table.name() == name.as_str())
                    .map(|(_, t)| (&t.id, t.source()))
            })
            .collect();
        let lineage = TableLineage::record(origin.clone(), &sources).unwrap_or_else(|_| TableLineage::unlinked(origin));
        file.tables[i].lineage = Some(lineage);
    }
    Ok(file)
}

/// The project as the phone shows it.
pub(crate) fn project_json(session: &Session, key: &str) -> AgentResult<Value> {
    let p = parts(session, key)?;
    let added: usize = p.members.iter().map(|m| session.phone_added.get(&m.table).copied().unwrap_or(0)).sum();
    let dashboards: Vec<Value> = p
        .shell
        .dashboards
        .iter()
        .map(|d| json!({ "id": d.id.0, "name": d.name, "tiles": d.tiles.len() }))
        .collect();
    let file_name = p.path.as_ref().and_then(|f| f.file_stem()).map(|s| s.to_string_lossy().into_owned());
    Ok(json!({
        "key": key,
        "name": p.shell.name.clone().or(file_name),
        "path": p.path.as_ref().map(|f| f.display().to_string()),
        "notes": p.shell.notes,
        "tables": p.members.iter().map(|m| m.table.clone()).collect::<Vec<_>>(),
        "dashboards": dashboards,
        "changed": p.changed || added > 0 || p.members.iter().any(|m| super::editing::changed(session, &m.table)),
    }))
}

/// Run a project command (see the module's table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "project_attach" => attach(session, &ids(args), args.get("path").and_then(Value::as_str).map(Path::new)),
        "project" => project_json(session, &key(args)?),
        "set_notes" => {
            let k = key(args)?;
            let notes = text(args, "text")?.to_owned();
            let p = parts_mut(session, &k)?;
            if p.shell.notes != notes {
                p.shell.notes = notes;
                p.changed = true;
            }
            project_json(session, &k)
        }
        "rename_project" => {
            let k = key(args)?;
            let name = text(args, "name")?.trim().to_owned();
            let p = parts_mut(session, &k)?;
            p.shell.name = (!name.is_empty()).then_some(name);
            p.changed = true;
            project_json(session, &k)
        }
        "add_tables" => {
            let k = key(args)?;
            let new = ids(args);
            for t in &new {
                if session.document(t).is_none() {
                    return Err(bad(format!("no open table is {t:?}")));
                }
            }
            let p = parts_mut(session, &k)?;
            for t in new {
                if p.members.iter().any(|m| m.table == t) {
                    continue;
                }
                let id = unused_id(&p.members);
                p.members.push(Member { table: t, id, lineage: None });
            }
            p.changed = true;
            project_json(session, &k)
        }
        "remove_table" => remove_table(session, &key(args)?, text(args, "table")?),
        "save_project" => {
            let k = key(args)?;
            let path = match args.get("path").and_then(Value::as_str) {
                Some(p) => PathBuf::from(p),
                None => parts(session, &k)?
                    .path
                    .clone()
                    .ok_or_else(|| bad("this project has no file yet; choose where to save it"))?,
            };
            save(session, &k, &path)
        }
        "autosave_project" => {
            let k = key(args)?;
            let path = PathBuf::from(text(args, "path")?);
            autosave(session, &k, &path)
        }
        "project_relink" => {
            let k = key(args)?;
            let path = args.get("path").and_then(Value::as_str).map(PathBuf::from);
            let changed = args.get("changed").and_then(Value::as_bool).unwrap_or(true);
            let p = parts_mut(session, &k)?;
            p.path = path;
            p.changed = changed;
            project_json(session, &k)
        }
        "project_copy" => {
            let k = key(args)?;
            let path = PathBuf::from(text(args, "path")?);
            copy(session, &k, &path)
        }
        "project_placed" => {
            let k = key(args)?;
            let path = PathBuf::from(text(args, "path")?);
            placed(session, &k, &path)
        }
        "save_template" => {
            let k = key(args)?;
            let path = PathBuf::from(text(args, "path")?);
            let file = file_to_write(session, &k)?;
            let (template, notes) =
                app_model::project_template::template_text(&file).map_err(|e| AgentError::Failed(e.to_string()))?;
            app_model::safe_write::write_file(&path, template)
                .map_err(|e| AgentError::Failed(format!("could not write {}: {e}", path.display())))?;
            Ok(json!({ "path": path.display().to_string(), "notes": notes }))
        }
        "detach_project" => {
            session.phone_projects.remove(&key(args)?);
            Ok(json!({}))
        }
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

/// An id no member uses: `table-1`, `table-2`, ….
pub(crate) fn unused_id(members: &[Member]) -> TableId {
    (1..).map(|i| TableId(format!("table-{i}"))).find(|id| !members.iter().any(|m| &m.id == id)).expect("unbounded")
}

/// Make open tables `tables` one project; with `path`, the project file
/// they were opened from (in its table order), whose other parts are read
/// from it.
fn attach(session: &mut Session, tables: &[String], path: Option<&Path>) -> AgentResult<Value> {
    if tables.is_empty() {
        return Err(bad("name the project's tables"));
    }
    for t in tables {
        if session.document(t).is_none() {
            return Err(bad(format!("no open table is {t:?}")));
        }
    }
    let key = format!("project-{}", tables[0]);
    // Its tables, closed by Undo and opened again by Redo, find their
    // project as it was.
    if path.is_none() {
        if let Some(p) = session.phone_projects.get(&key) {
            if p.members.iter().map(|m| &m.table).eq(tables) {
                return Ok(json!({ "project": key.clone(), "info": project_json(session, &key)? }));
            }
        }
    }
    let is_project = path.is_some_and(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("acraft")));
    let mut parts = ProjectParts::default();
    if let (true, Some(path)) = (is_project, path) {
        let text = std::fs::read_to_string(path)
            .map_err(|e| AgentError::Failed(format!("could not read {}: {e}", path.display())))?;
        let (mut file, _) = load_project_file_noting(&text).map_err(|e| AgentError::Failed(e.to_string()))?;
        if file.tables.len() == tables.len() {
            parts.members = file
                .tables
                .drain(..)
                .zip(tables)
                .map(|(t, open)| Member { table: open.clone(), id: t.id, lineage: t.lineage })
                .collect();
        }
        file.tables.clear();
        parts.shell = file;
        parts.path = Some(path.to_owned());
    }
    if parts.members.is_empty() {
        for t in tables {
            let id = unused_id(&parts.members);
            parts.members.push(Member { table: t.clone(), id, lineage: None });
        }
    }
    parts.report_ids = super::extras::folders::report_ids(session, &parts.members);
    session.phone_projects.insert(key.clone(), parts);
    Ok(json!({ "project": key.clone(), "info": project_json(session, &key)? }))
}

/// Take table `table` out of the project (and close it); refused while a
/// dashboard tile shows it.
fn remove_table(session: &mut Session, key: &str, table: &str) -> AgentResult<Value> {
    let p = parts(session, key)?;
    let member = p.members.iter().find(|m| m.table == table).ok_or_else(|| bad("the table is not in this project"))?;
    if p.members.len() == 1 {
        return Err(bad("a project keeps at least one table; close the project instead"));
    }
    if !p.shell.tiles_using_table(&member.id).is_empty() {
        return Err(AgentError::Failed("A dashboard shows this table. Remove its tiles first.".into()));
    }
    let p = parts_mut(session, key)?;
    p.members.retain(|m| m.table != table);
    p.changed = true;
    session.phone_added.remove(table);
    super::editing::forget(session, &[table.to_owned()]);
    session.close(&[table.to_owned()]);
    project_json(session, key)
}

/// The whole project as Save writes it: [`project_file`] with the scripts
/// and notebooks of its own file, where the phone's Scripts tab keeps them
/// ([`super::scripts`]), so the file on disk holds the newest.
fn file_to_write(session: &Session, key: &str) -> AgentResult<ProjectFile> {
    let mut file = project_file(session, key)?;
    if let Some(own) = &parts(session, key)?.path {
        if let Some((disk, _)) = std::fs::read_to_string(own).ok().and_then(|t| load_project_file_noting(&t).ok()) {
            file.scripts = disk.scripts;
            file.notebooks = disk.notebooks;
        }
    }
    Ok(file)
}

/// Write `file` to `path` through a file beside it, so a failed write
/// leaves what was there. Returns a note for each report or dashboard tile
/// the file could not hold and left out.
fn write_beside(path: &Path, file: &ProjectFile) -> AgentResult<Vec<String>> {
    let (text, left_out) = save_project_file_noting(file);
    app_model::safe_write::write_file(path, text)
        .map_err(|e| AgentError::Failed(format!("could not write {}: {e}", path.display())))?;
    Ok(left_out)
}

/// What a copy of project `key` written now would hold.
fn contents(session: &Session, key: &str) -> AgentResult<Contents> {
    let p = parts(session, key)?;
    let own = p.path.as_ref().and_then(|f| std::fs::metadata(f).ok()).and_then(|m| Some((m.modified().ok()?, m.len())));
    Ok(Contents {
        tables: p.members.iter().map(|m| (m.table.clone(), super::editing::mark(session, &m.table))).collect(),
        shell: save_project_file(&p.shell),
        own,
    })
}

/// Write a copy of project `key` to `path` (the phone's autosave), leaving
/// its own file, and what is unsaved, as they are. A copy already there
/// that holds the same is left alone.
fn autosave(session: &mut Session, key: &str, path: &Path) -> AgentResult<Value> {
    let now = contents(session, key)?;
    let current = parts(session, key)?.autosaved.as_ref().is_some_and(|(at, held)| at == path && *held == now);
    if !(current && path.exists()) {
        write_beside(path, &file_to_write(session, key)?)?;
        parts_mut(session, key)?.autosaved = Some((path.to_owned(), now));
    }
    let changed = project_json(session, key)?.get("changed").and_then(Value::as_bool).unwrap_or(true);
    Ok(json!({ "path": path.display().to_string(), "changed": changed }))
}

/// Write project `key` to `path` for the person to place (Save as). Its own
/// file and what is unsaved stay as they are until [`placed`].
fn copy(session: &mut Session, key: &str, path: &Path) -> AgentResult<Value> {
    let file = file_to_write(session, key)?;
    let left_out = write_beside(path, &file)?;
    let members: Vec<String> = parts(session, key)?.members.iter().map(|m| m.table.clone()).collect();
    let tables = members
        .iter()
        .filter_map(|t| {
            let added = session.phone_added.get(t).copied().unwrap_or(0);
            super::editing::mark(session, t).map(|m| (t.clone(), m, added))
        })
        .collect();
    let lineages = members.into_iter().zip(file.tables.into_iter().map(|t| t.lineage)).collect();
    parts_mut(session, key)?.copied = Some(Copied { tables, lineages });
    Ok(json!({ "path": path.display().to_string(), "left_out": left_out }))
}

/// The copy of project `key` was placed at `path`: that is its file now,
/// and what the copy held is saved.
fn placed(session: &mut Session, key: &str, path: &Path) -> AgentResult<Value> {
    let p = parts_mut(session, key)?;
    let Some(copied) = p.copied.take() else { return Err(bad("no copy of this project was made")) };
    p.path = Some(path.to_owned());
    p.changed = false;
    record_lineages(p, copied.lineages);
    for (table, mark, added) in copied.tables {
        let left = session.phone_added.get(&table).copied().unwrap_or(0).saturating_sub(added);
        if left == 0 {
            session.phone_added.remove(&table);
        } else {
            session.phone_added.insert(table.clone(), left);
        }
        super::editing::mark_saved_as(session, &table, mark);
    }
    project_json(session, key)
}

/// The lineages just written are the file's now.
fn record_lineages(p: &mut ProjectParts, lineages: Vec<(String, Option<TableLineage>)>) {
    for (table, lineage) in lineages {
        if let Some(m) = p.members.iter_mut().find(|m| m.table == table) {
            m.lineage = lineage;
        }
    }
}

/// Write project `key` to `path` and make that its file.
fn save(session: &mut Session, key: &str, path: &Path) -> AgentResult<Value> {
    let file = file_to_write(session, key)?;
    let left_out = write_beside(path, &file)?;
    let members: Vec<String> = parts(session, key)?.members.iter().map(|m| m.table.clone()).collect();
    for t in &members {
        session.phone_added.remove(t);
    }
    super::editing::mark_saved(session, &members);
    let p = parts_mut(session, key)?;
    p.shell.scripts = file.scripts;
    p.shell.notebooks = file.notebooks;
    record_lineages(p, members.into_iter().zip(file.tables.into_iter().map(|t| t.lineage)).collect());
    p.path = Some(path.to_owned());
    p.changed = false;
    Ok(json!({ "path": path.display().to_string(), "left_out": left_out }))
}

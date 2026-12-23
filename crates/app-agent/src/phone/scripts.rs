//! Scripts and notebooks on the iPhone: Rhai scripts run on the open tables
//! as the Script window runs them, notebook cells that share variables until
//! restarted, the scripts and notebooks a project file keeps, and the
//! function list the editor completes from.
//!
//! Runs happen on one background thread, which also keeps each notebook's
//! variables (Rhai values cannot leave the thread that made them). A run
//! starts with a copy of the open tables; the phone polls it for printed
//! lines and, once it has finished, its changes are merged as the desktop
//! merges a Script window run: a table edited or closed meanwhile is left
//! alone and the script's version opens as a new table. Changes made before
//! an error are kept, as on the desktop.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `script_start` | `source`, `table` (current table, optional), `args`, `base_dir` (for relative paths) | `run` |
//! | `cell_start` | `notebook` (a name the phone keeps per notebook), `source`, `table` | `run` |
//! | `script_poll` | `run` | `lines` (new printed lines), `done`; when done: `error` (`message`, `line`, `column`, `stopped`), `notes`, `seconds`, `changed`, `new_tables` (as `table`), for a cell `outputs` (as a notebook's saved outputs) and `variables` |
//! | `script_stop` | `run` | |
//! | `notebook_restart` | `notebook` | |
//! | `script_functions` | | `functions` (`name`, `signatures`) |
//! | `project_scripts` | `path` | `scripts` (`name`, `source`, `run_on_open`), `notebooks` (saved form) |
//! | `keep_script` | `path`, `name`, `source`, `run_on_open` | |
//! | `remove_script` | `path`, `name` | |
//! | `save_notebook` | `path`, `notebook` (saved form), `old_name` (when renamed) | |
//! | `remove_notebook` | `path`, `name` | |
//! | `notebook_as_script` | `notebook` (saved form) | `script` |

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Instant;

use app_model::notebook::{CellKind, CellOutput, Notebook, NotebookCell};
use app_model::project::{FolderItem, ProjectFolder, ProjectScript, load_project_file_noting, save_project_file};
use serde_json::{Value, json};
use stat_script::{
    DocumentChange, NotebookSession, OpenDocument, RunOptions, ScriptError, Workspace, run_in_workspace,
};

use super::{bad, table_json, text};
use crate::{AgentError, AgentResult, Outcome, Session, table_id};

/// What the background thread is asked to do.
enum Job {
    Script { source: String, args: Vec<String>, base_dir: std::path::PathBuf },
    Cell { notebook: String, source: String },
    Restart { notebook: String },
}

/// What a finished run hands back.
struct Finished {
    result: Result<(), ScriptError>,
    changes: Vec<DocumentChange>,
    /// A cell's value as outputs.
    value: Vec<CellOutput>,
    /// A notebook's variables after the cell.
    variables: Vec<String>,
}

struct Request {
    job: Job,
    workspace: Workspace,
    cancel: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    done: Arc<Mutex<Option<Finished>>>,
}

/// A run the phone polls.
struct Run {
    source: String,
    cell: bool,
    started: Instant,
    cancel: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    read: usize,
    done: Arc<Mutex<Option<Finished>>>,
    /// The open tables when it started, to tell which were edited meanwhile.
    before: Vec<OpenDocument>,
}

static RUNS: Mutex<BTreeMap<u64, Run>> = Mutex::new(BTreeMap::new());
static NEXT_RUN: AtomicU64 = AtomicU64::new(1);
static WORKER: OnceLock<Mutex<Sender<Request>>> = OnceLock::new();

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Run one job, catching a panic (in an analysis a script called) so that
/// the run ends with an error instead of leaving the Scripts tab waiting for
/// good, and the worker thread lives on for later scripts. `None` after a
/// panic.
fn guarded(job: impl FnOnce() -> Finished) -> Option<Finished> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).ok()
}

/// The outcome of a job that panicked.
fn panicked() -> Finished {
    Finished {
        result: Err(ScriptError {
            message: "the script stopped because of an internal error; any notebook variables were cleared".to_owned(),
            line: None,
            column: None,
            cancelled: false,
        }),
        changes: Vec::new(),
        value: Vec::new(),
        variables: Vec::new(),
    }
}

/// The background thread, started on first use.
fn worker() -> &'static Mutex<Sender<Request>> {
    WORKER.get_or_init(|| {
        let (tx, rx) = channel::<Request>();
        std::thread::Builder::new()
            .name("anovacraft-phone-scripts".into())
            .spawn(move || {
                let mut notebooks: BTreeMap<String, NotebookSession> = BTreeMap::new();
                for request in rx {
                    let options = RunOptions { cancel: Some(Arc::clone(&request.cancel)), ..RunOptions::default() };
                    let sink = Arc::clone(&request.lines);
                    let output = move |line: &str| lock(&sink).push(line.to_owned());
                    let cell_of = match &request.job {
                        Job::Cell { notebook, .. } => Some(notebook.clone()),
                        _ => None,
                    };
                    let finished = guarded(|| match request.job {
                        Job::Script { source, args, base_dir } => {
                            let options = RunOptions { args, base_dir, ..options };
                            let run = run_in_workspace(&source, &options, request.workspace, output);
                            Finished {
                                result: run.result,
                                changes: run.changes,
                                value: Vec::new(),
                                variables: Vec::new(),
                            }
                        }
                        Job::Cell { notebook, source } => {
                            let session = notebooks.entry(notebook).or_insert_with(|| NotebookSession::new(&[]));
                            let cell = session.run_cell(&source, &options, request.workspace, output);
                            Finished {
                                result: cell.run.result,
                                changes: cell.run.changes,
                                value: cell.value,
                                variables: session.variables(),
                            }
                        }
                        Job::Restart { notebook } => {
                            notebooks.remove(&notebook);
                            Finished { result: Ok(()), changes: Vec::new(), value: Vec::new(), variables: Vec::new() }
                        }
                    });
                    if finished.is_none()
                        && let Some(name) = cell_of
                    {
                        // The notebook's variables may be half updated.
                        notebooks.remove(&name);
                    }
                    *lock(&request.done) = Some(finished.unwrap_or_else(panicked));
                }
            })
            .expect("a thread for scripts");
        Mutex::new(tx)
    })
}

/// The open tables, with `table` (or the last opened) current.
fn workspace(session: &Session, args: &Value) -> AgentResult<Workspace> {
    let documents = session.documents().to_vec();
    let active = match args.get("table").and_then(Value::as_str) {
        Some(id) => Some(
            documents
                .iter()
                .position(|d| table_id(d.key) == id)
                .ok_or_else(|| bad(format!("no open table is {id:?}")))?,
        ),
        None => documents.len().checked_sub(1),
    };
    Ok(Workspace { documents, active })
}

/// Hand `job` to the background thread.
fn send(job: Job, workspace: Workspace) -> AgentResult<Request> {
    let request = Request {
        job,
        workspace,
        cancel: Arc::new(AtomicBool::new(false)),
        lines: Arc::new(Mutex::new(Vec::new())),
        done: Arc::new(Mutex::new(None)),
    };
    let mine = Request {
        job: Job::Restart { notebook: String::new() },
        workspace: Workspace::default(),
        cancel: Arc::clone(&request.cancel),
        lines: Arc::clone(&request.lines),
        done: Arc::clone(&request.done),
    };
    lock(worker()).send(request).map_err(|_| AgentError::Failed("scripts cannot run now".into()))?;
    Ok(mine)
}

/// Start `job` on the open tables (`table` current); returns the run's number.
fn start(session: &Session, args: &Value, job: Job, source: String, cell: bool) -> AgentResult<Value> {
    let workspace = workspace(session, args)?;
    let before = workspace.documents.clone();
    let sent = send(job, workspace)?;
    let id = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
    let run = Run {
        source,
        cell,
        started: Instant::now(),
        cancel: sent.cancel,
        lines: sent.lines,
        read: 0,
        done: sent.done,
        before,
    };
    lock(&RUNS).insert(id, run);
    Ok(json!({ "run": id }))
}

/// `script_start`.
pub(super) fn script_start(session: &Session, args: &Value) -> AgentResult<Value> {
    let source = text(args, "source")?.to_owned();
    let script_args: Vec<String> = args
        .get("args")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned)).collect())
        .unwrap_or_default();
    let base_dir = args.get("base_dir").and_then(Value::as_str).map(std::path::PathBuf::from).unwrap_or_default();
    start(session, args, Job::Script { source: source.clone(), args: script_args, base_dir }, source, false)
}

/// `cell_start`.
pub(super) fn cell_start(session: &Session, args: &Value) -> AgentResult<Value> {
    let source = text(args, "source")?.to_owned();
    let notebook = text(args, "notebook")?.to_owned();
    start(session, args, Job::Cell { notebook, source: source.clone() }, source, true)
}

/// `notebook_restart`: forget a notebook's variables and functions (after
/// any run already waiting).
pub(super) fn notebook_restart(args: &Value) -> AgentResult<Value> {
    let notebook = text(args, "notebook")?.to_owned();
    send(Job::Restart { notebook }, Workspace::default())?;
    Ok(json!({}))
}

/// `script_stop`.
pub(super) fn script_stop(args: &Value) -> AgentResult<Value> {
    let id = args.get("run").and_then(Value::as_u64).ok_or_else(|| bad("`run` is missing"))?;
    if let Some(run) = lock(&RUNS).get(&id) {
        run.cancel.store(true, Ordering::Relaxed);
    }
    Ok(json!({}))
}

/// `script_poll`: printed lines since the last poll and, once finished, the
/// outcome merged into the open tables.
pub(super) fn script_poll(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = args.get("run").and_then(Value::as_u64).ok_or_else(|| bad("`run` is missing"))?;
    let mut runs = lock(&RUNS);
    let run = runs.get_mut(&id).ok_or_else(|| bad(format!("there is no run {id}")))?;
    let finished = lock(&run.done).take();
    let lines: Vec<String> = lock(&run.lines)[run.read..].to_vec();
    run.read += lines.len();
    let Some(finished) = finished else {
        return Ok(json!({ "lines": lines, "done": false }));
    };
    let run = runs.remove(&id).ok_or_else(|| bad("the run ended"))?;
    drop(runs);
    let seconds = run.started.elapsed().as_secs_f64();
    let reports_before: BTreeMap<u64, usize> =
        session.documents().iter().map(|d| (d.key, d.project.reports.len())).collect();
    let (changes, mut notes) = reconcile(session, &run.before, finished.changes);
    let outcome = Outcome {
        text: String::new(),
        data: Value::Null,
        images: Vec::new(),
        changes,
        script: if run.cell { String::new() } else { run.source.clone() },
    };
    let before_docs: Vec<OpenDocument> = session.documents().to_vec();
    let before_keys: Vec<u64> = before_docs.iter().map(|d| d.key).collect();
    let label = if run.cell { "notebook cell" } else { "script" };
    session.apply(label, outcome);
    super::editing::record_change(session, &before_docs, label);

    let mut changed = Vec::new();
    let mut new_tables = Vec::new();
    let mut report_outputs = Vec::new();
    for doc in session.documents() {
        let id = table_id(doc.key);
        if !before_keys.contains(&doc.key) {
            notes.push(format!("Opened “{}” as a new table.", doc.project.table.name()));
            new_tables.push(table_json(session, doc));
            continue;
        }
        let was = reports_before.get(&doc.key).copied().unwrap_or(0);
        let now = doc.project.reports.len();
        if now > was {
            for r in &doc.project.reports[..now - was] {
                let title = app_model::report_cache::title(r, &doc.project.table, &doc.project.rows);
                report_outputs.push(CellOutput::Report { table: doc.project.table.name().to_owned(), title });
            }
        }
        if run.before.iter().find(|b| b.key == doc.key).is_some_and(|b| !same(b, doc)) {
            changed.push(id);
        }
    }
    let added: Vec<(String, usize)> = session
        .documents()
        .iter()
        .filter(|d| before_keys.contains(&d.key))
        .filter_map(|d| {
            let was = reports_before.get(&d.key).copied().unwrap_or(0);
            d.project.reports.len().checked_sub(was).filter(|&n| n > 0).map(|n| (table_id(d.key), n))
        })
        .collect();
    for (id, n) in added {
        *session.phone_added.entry(id).or_insert(0) += n;
    }
    for id in &changed {
        if let Some(doc) = session.document(id) {
            let edits = summary(run.before.iter().find(|b| b.key == doc.key), doc);
            if !edits.is_empty() {
                notes.push(format!("“{}”: {edits}.", doc.project.table.name()));
            }
        }
    }
    let changed: Vec<Value> =
        changed.iter().filter_map(|id| session.document(id)).map(|d| table_json(session, d)).collect();

    let error = finished
        .result
        .as_ref()
        .err()
        .map(|e| json!({ "message": e.message, "line": e.line, "column": e.column, "stopped": e.cancelled }));
    let mut reply = json!({
        "lines": lines,
        "done": true,
        "error": error,
        "notes": notes,
        "seconds": seconds,
        "changed": changed,
        "new_tables": new_tables,
    });
    if run.cell {
        // Everything printed, then the error, the value, the reports added and the notes.
        let printed = lock(&run.lines).clone();
        let mut outputs: Vec<CellOutput> = printed.into_iter().map(CellOutput::Printed).collect();
        match &finished.result {
            Err(e) if e.cancelled => outputs.push(CellOutput::Note("Stopped.".into())),
            Err(e) => outputs.push(CellOutput::Error { message: e.message.clone(), line: e.line }),
            Ok(()) => {}
        }
        outputs.extend(finished.value);
        outputs.extend(report_outputs);
        let notes: Vec<String> = reply["notes"]
            .as_array()
            .map(|n| n.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default();
        outputs.extend(notes.into_iter().map(CellOutput::Note));
        reply["outputs"] = outputs_json(outputs);
        reply["variables"] = json!(finished.variables);
    }
    Ok(reply)
}

/// Whether a table still holds what it held when a run started (its data,
/// row states and reports).
fn same(a: &OpenDocument, b: &OpenDocument) -> bool {
    a.project.table == b.project.table
        && a.project.reports == b.project.reports
        && (0..a.project.rows.len()).all(|r| a.project.rows.state(r) == b.project.rows.state(r))
        && a.project.rows.len() == b.project.rows.len()
}

/// Keep the changes to tables untouched since the run started; a table
/// edited or closed meanwhile gets the script's version as a new table.
fn reconcile(
    session: &Session,
    before: &[OpenDocument],
    changes: Vec<DocumentChange>,
) -> (Vec<DocumentChange>, Vec<String>) {
    let mut notes = Vec::new();
    let mut kept = Vec::new();
    for change in changes {
        let replaced = match &change {
            DocumentChange::Changed { key, project, .. } => {
                let now = session.documents().iter().find(|d| d.key == *key);
                let then = before.iter().find(|d| d.key == *key);
                let why = match (now, then) {
                    (None, _) => Some("was closed while the script ran"),
                    (Some(n), Some(t)) if !same(n, t) => Some("was edited while the script ran"),
                    _ => None,
                };
                why.map(|why| (why, project.clone()))
            }
            DocumentChange::New { .. } => None,
        };
        match replaced {
            Some((why, project)) => {
                notes.push(format!("“{}” {why}, so the script's version opened as a new table.", project.table.name()));
                kept.push(DocumentChange::New { project });
            }
            None => kept.push(change),
        }
    }
    (kept, notes)
}

/// What changed in a table, in the words of the Script window's notes.
fn summary(before: Option<&OpenDocument>, after: &OpenDocument) -> String {
    let Some(before) = before else { return String::new() };
    let mut parts = Vec::new();
    let (a, b) = (&before.project.table, &after.project.table);
    if a != b {
        let columns = b.columns().len() as i64 - a.columns().len() as i64;
        let rows = b.n_rows() as i64 - a.n_rows() as i64;
        let mut data = vec!["data changed".to_owned()];
        if columns != 0 {
            data.push(format!("{columns:+} column(s)"));
        }
        if rows != 0 {
            data.push(format!("{rows:+} row(s)"));
        }
        parts.push(data.join(", "));
    }
    let count = |d: &OpenDocument, f: fn(&stat_data::RowState) -> bool| {
        (0..d.project.rows.len()).filter(|&r| f(&d.project.rows.state(r))).count()
    };
    let excluded = count(after, |s| s.excluded);
    if excluded != count(before, |s| s.excluded) {
        parts.push(format!("{excluded} row(s) now excluded"));
    }
    let hidden = count(after, |s| s.hidden);
    if hidden != count(before, |s| s.hidden) {
        parts.push(format!("{hidden} row(s) now hidden"));
    }
    let selected = count(after, |s| s.selected);
    if selected != count(before, |s| s.selected) {
        parts.push(format!("{selected} row(s) selected"));
    }
    if before.project.reports != after.project.reports {
        parts.push(format!("{} report(s)", after.project.reports.len()));
    }
    parts.join("; ")
}

/// Outputs in a notebook's saved form.
fn outputs_json(outputs: Vec<CellOutput>) -> Value {
    let mut cell = NotebookCell::new(CellKind::Code, String::new());
    cell.outputs = outputs;
    let notebook = Notebook { name: String::new(), cells: vec![cell] };
    let saved = to_serde(&notebook.to_json());
    saved["cells"][0].get("outputs").cloned().unwrap_or_else(|| json!([]))
}

fn to_serde(v: &stat_data::JsonValue) -> Value {
    serde_json::from_str(&v.to_compact()).unwrap_or(Value::Null)
}

fn from_serde(v: &Value) -> AgentResult<stat_data::JsonValue> {
    stat_data::json::parse_json(&v.to_string()).map_err(|e| bad(e.to_string()))
}

/// `script_functions`: the API's functions with their signatures.
pub(super) fn functions() -> Value {
    static LIST: OnceLock<Value> = OnceLock::new();
    LIST.get_or_init(|| {
        let list: Vec<Value> = stat_script::api_functions()
            .into_iter()
            .map(|f| json!({ "name": f.name, "signatures": f.signatures }))
            .collect();
        json!({ "functions": list })
    })
    .clone()
}

// ------------------------------------------------- kept in project files

fn read_file(path: &Path) -> AgentResult<app_model::project::ProjectFile> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| AgentError::Failed(format!("could not read {}: {e}", path.display())))?;
    let (file, _) = load_project_file_noting(&text).map_err(|e| AgentError::Failed(e.to_string()))?;
    Ok(file)
}

fn write_file(path: &Path, file: &app_model::project::ProjectFile) -> AgentResult<Value> {
    app_model::safe_write::write_file(path, save_project_file(file))
        .map_err(|e| AgentError::Failed(format!("could not write {}: {e}", path.display())))?;
    Ok(json!({}))
}

/// `project_scripts`: the scripts and notebooks a project file keeps.
pub(super) fn project_scripts(args: &Value) -> AgentResult<Value> {
    let file = read_file(Path::new(text(args, "path")?))?;
    let scripts: Vec<Value> = file
        .scripts
        .iter()
        .map(|s| json!({ "name": s.name, "source": s.source, "run_on_open": s.run_on_open }))
        .collect();
    let notebooks: Vec<Value> = file.notebooks.iter().map(|n| to_serde(&n.to_json())).collect();
    Ok(json!({ "scripts": scripts, "notebooks": notebooks }))
}

/// Give notebook `old` its new name in the project's folders, or take it
/// out of them (`new` is `None`: it was removed).
fn rename_in_folders(folders: &mut [ProjectFolder], old: &str, new: Option<&str>) {
    for folder in folders {
        for item in &mut folder.items {
            if let (FolderItem::Notebook(n), Some(new)) = (item, new) {
                if n == old {
                    new.clone_into(n);
                }
            }
        }
        if new.is_none() {
            folder.items.retain(|i| !matches!(i, FolderItem::Notebook(n) if n == old));
        }
        rename_in_folders(&mut folder.folders, old, new);
    }
}

/// Give the open projects saved at `path` the scripts and notebooks just
/// written to it (`renamed`: a notebook's old and new names), so that their
/// folders list what the file holds.
fn keep_open(
    session: &mut Session,
    path: &Path,
    file: &app_model::project::ProjectFile,
    renamed: Option<(&str, Option<&str>)>,
) {
    for p in session.phone_projects.values_mut().filter(|p| p.path.as_deref() == Some(path)) {
        p.shell.scripts.clone_from(&file.scripts);
        p.shell.notebooks.clone_from(&file.notebooks);
        if let Some((old, new)) = renamed {
            rename_in_folders(&mut p.shell.folders, old, new);
        }
    }
}

/// `keep_script`: add or replace a script (by name) in a project file,
/// leaving the rest of the file as it is on disk.
pub(super) fn keep_script(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let name = text(args, "name")?.trim();
    if name.is_empty() {
        return Err(bad("the script needs a name"));
    }
    let script = ProjectScript {
        name: name.to_owned(),
        source: text(args, "source")?.to_owned(),
        run_on_open: args.get("run_on_open").and_then(Value::as_bool).unwrap_or(false),
    };
    let mut file = read_file(path)?;
    match file.scripts.iter_mut().find(|s| s.name == script.name) {
        Some(s) => *s = script,
        None => file.scripts.push(script),
    }
    let written = write_file(path, &file)?;
    keep_open(session, path, &file, None);
    Ok(written)
}

/// `remove_script`.
pub(super) fn remove_script(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let name = text(args, "name")?;
    let mut file = read_file(path)?;
    file.scripts.retain(|s| s.name != name);
    let written = write_file(path, &file)?;
    keep_open(session, path, &file, None);
    Ok(written)
}

/// `save_notebook`: add or replace a notebook (by name, or by `old_name`
/// when it was renamed) in a project file.
pub(super) fn save_notebook(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let notebook = Notebook::from_json(&from_serde(args.get("notebook").ok_or_else(|| bad("`notebook` is missing"))?)?)
        .map_err(|e| bad(e.to_string()))?;
    let old = args.get("old_name").and_then(Value::as_str).unwrap_or(&notebook.name).to_owned();
    let name = notebook.name.clone();
    let mut file = read_file(path)?;
    if old != notebook.name && file.notebooks.iter().any(|n| n.name == notebook.name) {
        return Err(bad(format!("the project already has a notebook called {:?}", notebook.name)));
    }
    match file.notebooks.iter_mut().find(|n| n.name == old) {
        Some(n) => *n = notebook,
        None => file.notebooks.push(notebook),
    }
    rename_in_folders(&mut file.folders, &old, Some(&name));
    let written = write_file(path, &file)?;
    keep_open(session, path, &file, Some((&old, Some(&name))));
    Ok(written)
}

/// `remove_notebook`.
pub(super) fn remove_notebook(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let name = text(args, "name")?;
    let mut file = read_file(path)?;
    file.notebooks.retain(|n| n.name != name);
    rename_in_folders(&mut file.folders, name, None);
    let written = write_file(path, &file)?;
    keep_open(session, path, &file, Some((name, None)));
    Ok(written)
}

/// `notebook_as_script`: the notebook as one script (text cells as comments).
pub(super) fn notebook_as_script(args: &Value) -> AgentResult<Value> {
    let notebook = Notebook::from_json(&from_serde(args.get("notebook").ok_or_else(|| bad("`notebook` is missing"))?)?)
        .map_err(|e| bad(e.to_string()))?;
    Ok(json!({ "script": notebook.to_script() }))
}

#[cfg(test)]
pub(super) mod tests;

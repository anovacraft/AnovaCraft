//! Scripts ▸ Run script over a folder on the iPhone: one script run once per
//! data file in a folder ([`stat_script::run_batch`]) on a thread of its
//! own, its printed lines polled as they come, and what the runs returned
//! opened as a new table, as the desktop's batch window does.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde_json::{Value, json};
use stat_script::{BatchOptions, BatchRun, RunOptions, ScriptError, batch_files, run_batch};

use super::super::{bad, table_json, text};
use crate::{AgentError, AgentResult, Session};

/// Printed lines kept between two polls; older ones are dropped.
const MAX_LINES: usize = 2000;

struct Batch {
    cancel: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    done: Arc<Mutex<Option<Result<BatchRun, ScriptError>>>>,
    started: Instant,
}

static BATCHES: Mutex<BTreeMap<u64, Batch>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn pattern(args: &Value) -> Option<String> {
    args.get("pattern").and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned)
}

/// `batch_start`: start the batch; answers its number and how many files
/// it will run.
pub(super) fn start(args: &Value) -> AgentResult<Value> {
    let source = text(args, "source")?.to_owned();
    if source.trim().is_empty() {
        return Err(bad("the script is empty"));
    }
    let folder = PathBuf::from(text(args, "folder")?);
    let pattern = pattern(args);
    let files = batch_files(&folder, pattern.as_deref()).map_err(AgentError::Failed)?;
    if files.is_empty() {
        return Err(AgentError::Failed("No files in the folder match.".into()));
    }
    stat_script::check_syntax(&source).map_err(|e| AgentError::Failed(e.to_string()))?;
    let cancel = Arc::new(AtomicBool::new(false));
    let lines = Arc::new(Mutex::new(Vec::new()));
    let done = Arc::new(Mutex::new(None));
    let options = BatchOptions {
        pattern,
        run: RunOptions { base_dir: folder.clone(), cancel: Some(Arc::clone(&cancel)), ..RunOptions::default() },
    };
    let (sink, slot) = (Arc::clone(&lines), Arc::clone(&done));
    std::thread::Builder::new()
        .name("anovacraft-phone-batch".into())
        .spawn(move || {
            // A panic in an analysis ends the batch with an error rather than
            // leaving it running for good.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_batch(&source, &folder, &options, move |file, line| {
                let name = file.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let mut out = lock(&sink);
                out.push(format!("{name}: {line}"));
                if out.len() > MAX_LINES {
                    let extra = out.len() - MAX_LINES;
                    out.drain(..extra);
                }
            })))
            .unwrap_or_else(|_| {
                Err(ScriptError {
                    message: "the batch stopped because of an internal error".to_owned(),
                    line: None,
                    column: None,
                    cancelled: false,
                })
            });
            *lock(&slot) = Some(result);
        })
        .map_err(|e| AgentError::Failed(format!("the batch could not start: {e}")))?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    lock(&BATCHES).insert(id, Batch { cancel, lines, done, started: Instant::now() });
    Ok(json!({ "run": id, "files": files.len() }))
}

fn run_id(args: &Value) -> AgentResult<u64> {
    args.get("run").and_then(Value::as_u64).ok_or_else(|| bad("`run` is missing"))
}

/// `batch_poll`: lines printed since the last poll; once finished, how it
/// went and the results table (opened as a new table).
pub(super) fn poll(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = run_id(args)?;
    let mut batches = lock(&BATCHES);
    let batch = batches.get_mut(&id).ok_or_else(|| bad(format!("there is no batch {id}")))?;
    let finished = lock(&batch.done).take();
    let lines: Vec<String> = std::mem::take(&mut *lock(&batch.lines));
    let Some(finished) = finished else {
        return Ok(json!({ "lines": lines, "done": false }));
    };
    let batch = batches.remove(&id).ok_or_else(|| bad("the batch ended"))?;
    drop(batches);
    let seconds = batch.started.elapsed().as_secs_f64();
    let run = match finished {
        Ok(run) => run,
        Err(e) => {
            return Ok(json!({
                "lines": lines, "done": true, "seconds": seconds,
                "error": { "message": e.message, "line": e.line, "column": e.column, "stopped": e.cancelled },
            }));
        }
    };
    let table = if run.items.is_empty() {
        Value::Null
    } else {
        let table = run.table("Batch results");
        let id = session.add_project(app_model::Project {
            rows: stat_data::RowStateManager::new(table.n_rows()),
            table,
            reports: Vec::new(),
            origin: None,
            external: None,
            scripts: Vec::new(),
        });
        session.document(&id).map_or(Value::Null, |d| table_json(session, d))
    };
    Ok(json!({
        "lines": lines,
        "done": true,
        "seconds": seconds,
        "files": run.items.len(),
        "failed": run.failures(),
        "skipped": run.skipped,
        "table": table,
    }))
}

/// `batch_stop`: stop after the file being run.
pub(super) fn stop(args: &Value) -> AgentResult<Value> {
    let id = run_id(args)?;
    if let Some(b) = lock(&BATCHES).get(&id) {
        b.cancel.store(true, Ordering::Relaxed);
    }
    Ok(json!({}))
}

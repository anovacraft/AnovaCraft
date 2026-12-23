//! Recording on the iPhone: while a recording runs, every command that
//! changes the open tables is followed by the desktop's recorder
//! ([`app_model::recording::Recorder`]), which writes the Rhai lines that
//! reach the same data, row states and reports. Stopping gives the script,
//! which the phone opens in its script editor to run or save.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `record_start` | | |
//! | `record_stop` | | `script` |
//! | `record_status` | | `recording`, `lines` |

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use app_model::SavedReport;
use app_model::recording::{OpenedFrom, Recorder};
use serde_json::{Value, json};
use stat_script::OpenDocument;

use crate::{AgentResult, Session, table_id};

/// The recorder, and an id for each report of each followed table (the
/// recorder tells reports apart by id; the phone's reports have none).
struct Recording {
    /// The session recorded (by address: the phone has one).
    session: usize,
    recorder: Recorder,
    ids: BTreeMap<u64, Vec<u64>>,
    next: u64,
}

static RECORDING: Mutex<Option<Recording>> = Mutex::new(None);
/// Set while a followed command runs, so its own nested calls pass through.
static INSIDE: AtomicBool = AtomicBool::new(false);

fn lock() -> std::sync::MutexGuard<'static, Option<Recording>> {
    RECORDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether `command` should be followed: a recording runs, the command is
/// not one of the recording's own, and no followed command is running.
pub(super) fn follows(session: &Session, command: &str) -> bool {
    !command.starts_with("record_")
        && !INSIDE.load(Ordering::Relaxed)
        && lock().as_ref().is_some_and(|r| r.session == address(session))
}

fn address(session: &Session) -> usize {
    std::ptr::from_ref(session) as usize
}

impl Recording {
    /// Ids for `reports` of table `key`: the same ids while the list keeps
    /// its length (a changed report stays the same report), fresh ids for
    /// reports added at the top, and ids matched by content after a close.
    fn ids_for(&mut self, key: u64, reports: &[SavedReport], before: &[SavedReport]) -> Vec<(u64, SavedReport)> {
        let old = self.ids.get(&key).cloned().unwrap_or_default();
        let next = &mut self.next;
        let mut fresh = || {
            *next += 1;
            *next
        };
        let ids: Vec<u64> = if old.len() == reports.len() {
            old
        } else if reports.len() > old.len() && before.len() == old.len() && reports.ends_with(before) {
            let added = reports.len() - old.len();
            let mut ids: Vec<u64> = (0..added).map(|_| fresh()).collect();
            ids.extend(old);
            ids
        } else {
            let mut free: Vec<Option<(u64, &SavedReport)>> = old.iter().copied().zip(before.iter()).map(Some).collect();
            reports
                .iter()
                .map(|r| {
                    let found = free.iter_mut().find(|f| f.is_some_and(|(_, b)| b == r)).and_then(Option::take);
                    found.map_or_else(&mut fresh, |(id, _)| id)
                })
                .collect()
        };
        self.ids.insert(key, ids.clone());
        ids.into_iter().zip(reports.iter().cloned()).collect()
    }
}

/// `record_start`: follow every open table from here.
pub(super) fn start(session: &Session) -> AgentResult<Value> {
    let mut recording =
        Recording { session: address(session), recorder: Recorder::new(), ids: BTreeMap::new(), next: 0 };
    let docs = session.documents();
    for (position, doc) in docs.iter().enumerate() {
        let name = doc.project.table.name();
        let unique = docs.iter().filter(|d| d.project.table.name() == name).count() == 1;
        let reports = recording.ids_for(doc.key, &doc.project.reports, &[]);
        recording.recorder.existing(doc.key, position, false, unique, &doc.project.table, &doc.project.rows, &reports);
    }
    *lock() = Some(recording);
    Ok(json!({}))
}

/// `record_stop`: the script recorded.
pub(super) fn stop() -> AgentResult<Value> {
    let script = lock().take().map(|r| r.recorder.script()).unwrap_or_default();
    Ok(json!({ "script": script }))
}

/// The file `command` just saved a project to, with the project's tables.
fn saved_to(session: &Session, command: &str, args: &Value) -> Option<(String, Vec<String>)> {
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    if !matches!(command, "save_project" | "project_placed") {
        return None;
    }
    let p = session.phone_projects.get(text("project")?)?;
    Some((p.path.as_ref()?.display().to_string(), p.members.iter().map(|m| m.table.clone()).collect()))
}

/// Run `command` and write what it changed.
pub(super) fn follow(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    let before: Vec<OpenDocument> = session.documents().to_vec();
    let result = {
        /// Clears [`INSIDE`] even when the command panics.
        struct Leave;
        impl Drop for Leave {
            fn drop(&mut self) {
                INSIDE.store(false, Ordering::Relaxed);
            }
        }
        INSIDE.store(true, Ordering::Relaxed);
        let _leave = Leave;
        super::call(session, command, args)
    };
    let mut guard = lock();
    let Some(recording) = guard.as_mut() else { return result };
    let Ok(_) = &result else { return result };
    // Closed tables.
    for doc in &before {
        if session.documents().iter().all(|d| d.key != doc.key) {
            recording.recorder.closed(doc.key);
        }
    }
    // Opened or made tables.
    for doc in session.documents() {
        if before.iter().any(|d| d.key == doc.key) {
            continue;
        }
        let from = match command {
            "open" => {
                let path = args.get("path").and_then(Value::as_str).unwrap_or_default().to_owned();
                if path.to_ascii_lowercase().ends_with(".acraft") {
                    OpenedFrom::Project(path)
                } else {
                    OpenedFrom::File { path, sheet: None, options: None }
                }
            }
            "open_sample" => {
                OpenedFrom::Sample(args.get("name").and_then(Value::as_str).unwrap_or_default().to_owned())
            }
            _ => match &doc.project.origin {
                Some(origin) => {
                    let sources: Vec<u64> = origin
                        .sources
                        .iter()
                        .filter_map(|n| session.documents().iter().find(|d| d.project.table.name() == n).map(|d| d.key))
                        .collect();
                    if sources.len() == origin.sources.len() {
                        OpenedFrom::Derived { origin: origin.clone(), sources }
                    } else {
                        OpenedFrom::Data
                    }
                }
                None => OpenedFrom::Data,
            },
        };
        let reports = recording.ids_for(doc.key, &doc.project.reports, &[]);
        recording.recorder.opened(doc.key, from, &doc.project.table, &doc.project.rows, &reports);
    }
    // Everything else, by difference.
    for doc in session.documents() {
        if !recording.recorder.follows(doc.key) {
            continue;
        }
        let old: &[SavedReport] = before.iter().find(|d| d.key == doc.key).map_or(&[], |d| &d.project.reports);
        let reports = recording.ids_for(doc.key, &doc.project.reports, old);
        recording.recorder.sync(doc.key, &doc.project.table, &doc.project.rows, &reports);
    }
    // A script saves one table at a time.
    if let Some((path, tables)) = saved_to(session, command, args) {
        if let [id] = tables.as_slice() {
            if let Some(doc) = session.documents().iter().find(|d| table_id(d.key) == *id) {
                recording.recorder.saved(doc.key, &path);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::call;
    use crate::{Policy, Session};

    const RESISTIVITY: &str = "Silicon resistivity (NIST) — one-way ANOVA";

    /// The recording is one per process, so tests that record take turns.
    static RECORDING_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
        RECORDING_TESTS.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A recording of opening a sample and running an analysis replays to the
    /// same table and reports.
    #[test]
    fn recording_replays_opening_and_analysis() {
        let _turn = one_at_a_time();
        let mut session = Session::new(Policy::default());
        call(&mut session, "record_start", &json!({})).unwrap();
        let opened = call(&mut session, "open_sample", &json!({ "name": RESISTIVITY })).unwrap();
        let id = opened["tables"][0]["id"].as_str().unwrap().to_owned();
        call(
            &mut session,
            "run_form",
            &json!({ "table": id, "analysis": "compare-groups", "values": { "response": "Resistivity", "group": "Instrument" } }),
        )
        .unwrap();
        let script = call(&mut session, "record_stop", &json!({})).unwrap()["script"].as_str().unwrap().to_owned();
        assert!(script.contains("open_sample("), "{script}");
        assert!(script.contains(".analyze(") || script.contains("add_report"), "{script}");

        // Replay in a fresh session.
        let mut replay = Session::new(Policy::default());
        let run = call(&mut replay, "script_start", &json!({ "source": script })).unwrap()["run"].as_u64().unwrap();
        let done = super::super::scripts::tests::wait(&mut replay, run);
        assert!(done["error"].is_null(), "{done}");
        let a = &session.documents()[0].project;
        let b = &replay.documents()[0].project;
        assert_eq!(a.table, b.table);
        assert_eq!(a.reports.len(), b.reports.len());
        assert_eq!(a.reports, b.reports);
    }

    /// Every report keeps an id of its own through additions and closes.
    #[test]
    fn report_ids_are_never_shared() {
        let mut session = Session::new(Policy::default());
        let opened = call(&mut session, "open_sample", &json!({ "name": RESISTIVITY })).unwrap();
        let report = {
            let id = opened["tables"][0]["id"].as_str().unwrap();
            session.document(id).unwrap().project.reports[0].clone()
        };
        let other = report.clone().with_scope(app_model::ReportScope { switcher: Some(vec!["Instrument".into()]), ..Default::default() });
        let mut r = super::Recording {
            session: 0,
            recorder: super::Recorder::new(),
            ids: std::collections::BTreeMap::new(),
            next: 0,
        };
        let one = [report.clone()];
        let two = [other.clone(), report.clone()];
        r.ids_for(1, &one, &[]);
        r.ids_for(1, &two, &one);
        r.ids_for(1, &one, &two);
        let last = r.ids_for(1, &two, &one);
        let more = r.ids_for(2, &two, &[]);
        let ids: std::collections::BTreeSet<u64> = last.iter().chain(&more).map(|(id, _)| *id).collect();
        assert_eq!(ids.len(), 4, "{ids:?}");
    }

    /// Saving a project of one table writes the script's save line.
    #[test]
    fn saving_the_project_is_recorded() {
        let _turn = one_at_a_time();
        let mut session = Session::new(Policy::default());
        let opened = call(&mut session, "open_sample", &json!({ "name": RESISTIVITY })).unwrap();
        let id = opened["tables"][0]["id"].as_str().unwrap().to_owned();
        let project = call(&mut session, "project_attach", &json!({ "tables": [id] })).unwrap()["project"].clone();
        let path = std::env::temp_dir().join(format!("anovacraft-recorded-{}.acraft", std::process::id()));
        let args = json!({ "project": project, "path": path.display().to_string() });
        call(&mut session, "record_start", &json!({})).unwrap();
        call(&mut session, "save_project", &args).unwrap();
        let script = call(&mut session, "record_stop", &json!({})).unwrap()["script"].as_str().unwrap().to_owned();
        let _ = std::fs::remove_file(&path);
        assert!(script.contains("anovacraft-recorded-"), "{script}");
    }
}

//! Recovery saves while the program runs, and the offer to restore them
//! after a run that ended abnormally (see [`app_model::recovery`]).
//!
//! About once a second, while frames are being drawn anyway, the app checks
//! each open project for changes with the same cheap test that marks unsaved
//! projects (data and row-state revisions plus a hash of everything but the
//! rows). A project that changed is handed to a writer thread a couple of
//! seconds after it stops changing ([`SaveSchedule`]), and every project
//! waiting is handed over at once when the main window loses focus (on the
//! iPad: when the app leaves the screen) or the program is closing. The
//! hand-over shares the tables (`Arc`) rather than copying them, so the
//! drawing thread does no more than copy row states; the writer thread
//! copies, serializes and writes. An idle app does no recovery work at all.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

use app_model::project::ProjectFile;
use app_model::recovery::{OrphanedSession, RecoveredProject, RecoveryInfo, RecoverySession, SaveSchedule, ScriptDraft};

use super::projects::SavedState;
use super::*;

/// Seconds between checks for changes (only while frames are drawn).
const CHECK_SECS: f64 = 1.0;

/// Seconds between heartbeats of the writer thread.
const HEARTBEAT_SECS: u64 = 30;

/// A project as handed to the writer: its file with each table's values
/// left out, and the tables, shared, to put back in on the writer thread.
pub(super) struct Snapshot {
    file: ProjectFile,
    tables: Vec<Arc<DataTable>>,
}

impl Snapshot {
    pub(super) fn new(file: ProjectFile, tables: Vec<Arc<DataTable>>) -> Self {
        Self { file, tables }
    }

    /// The whole project file (copies the tables: run on the writer thread).
    fn into_file(self) -> ProjectFile {
        let Self { mut file, tables } = self;
        for (t, data) in file.tables.iter_mut().zip(tables) {
            t.table = Arc::unwrap_or_clone(data);
        }
        file
    }
}

/// Work of earlier runs that was opened again. Its old copies go once this
/// run has its own ([`Job::Restored`]).
#[derive(Debug, Default)]
struct Restored {
    /// The projects it became, not yet safe.
    projects: std::collections::HashSet<u64>,
    /// Its script draft is not safe yet.
    script: bool,
    /// What to delete then: of each session, these projects, and the script.
    old: Vec<(OrphanedSession, Vec<RecoveredProject>, bool)>,
}

impl Restored {
    /// Delete the old copies if everything is safe. Returns whether it did.
    fn finish(&self) -> bool {
        let safe = self.projects.is_empty() && !self.script;
        if safe {
            self.discard();
        }
        safe
    }

    fn discard(&self) {
        for (session, projects, script) in &self.old {
            let _ = session.discard_restored(projects, *script);
        }
    }
}

/// How the writer's last tries went, for the app to act on.
#[derive(Debug, Default)]
struct Failures {
    /// Projects whose copy could not be written, to try again.
    projects: Vec<u64>,
    /// The script draft could not be written.
    script: bool,
    /// What to tell the user, once until a copy is written again.
    message: Option<String>,
    told: bool,
    /// Drawn again after a failure, so that it is seen and tried again.
    ctx: Option<egui::Context>,
}

impl Failures {
    fn tell(&mut self, message: String) {
        if !std::mem::replace(&mut self.told, true) {
            self.message = Some(message);
        }
        if let Some(ctx) = &self.ctx {
            ctx.request_repaint();
        }
    }
}

/// Seconds until a copy that could not be written is tried again.
const RETRY_SECS: f64 = 30.0;

/// Work for the writer thread.
enum Job {
    /// Earlier runs' work was opened: delete its old copies once safe.
    Restored(Restored),
    /// The project was just opened or saved as this.
    Baseline(u64, Box<Snapshot>),
    /// Save a recovery copy if the project changed.
    Save(u64, RecoveryInfo, Box<Snapshot>),
    /// Keep (or drop) the Script window's unsaved text.
    Script(Option<ScriptDraft>),
    /// The project closed.
    Forget(u64),
    /// The program is ending normally.
    Finish,
}

/// The app's end of the recovery writer thread, and when saves are due.
pub(super) struct RecoveryWriter {
    jobs: mpsc::Sender<Job>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// This run's session name (its folder under the recovery root).
    pub id: String,
    /// When (in egui time) projects were last checked for changes.
    last_check: f64,
    /// Each project's state as last handed over (or opened or saved).
    handed: HashMap<u64, SavedState>,
    /// The Script window's draft as last handed over.
    script: Option<ScriptDraft>,
    /// The main window had the focus at the last check.
    was_focused: bool,
    schedule: SaveSchedule,
    /// How long the writer's last copy took, in microseconds.
    write_micros: Arc<AtomicU64>,
    failures: Arc<Mutex<Failures>>,
    /// Copies to try again, and when (in egui time); `None`: the script.
    retries: Vec<(Option<u64>, f64)>,
}

impl RecoveryWriter {
    /// Start this run's session under `root` and its writer thread.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn start(root: &std::path::Path) -> std::io::Result<Self> {
        let id = format!("run-{}-{}", app_model::recovery::now_secs(), std::process::id());
        let mut session = RecoverySession::start(root, &id)?;
        #[cfg(not(target_arch = "wasm32"))]
        crash::set_session_dir(session.dir().to_path_buf());
        let (jobs, inbox) = mpsc::channel::<Job>();
        let write_micros = Arc::new(AtomicU64::new(0));
        let took = Arc::clone(&write_micros);
        let failures = Arc::new(Mutex::new(Failures::default()));
        let failed = Arc::clone(&failures);
        let mut restored: Vec<Restored> = Vec::new();
        let thread = std::thread::Builder::new().name("recovery saves".to_owned()).spawn(move || {
            let timeout = std::time::Duration::from_secs(HEARTBEAT_SECS);
            loop {
                let job = match inbox.recv_timeout(timeout) {
                    Ok(job) => job,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        let _ = session.heartbeat();
                        continue;
                    }
                    // The app is gone without saying so (a panic): keep the copies.
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                };
                // Of several saves of one project waiting, only the last matters.
                let mut batch = vec![job];
                batch.extend(inbox.try_iter());
                let later_save =
                    |i: usize, p: u64| batch[i + 1..].iter().any(|j| matches!(j, Job::Save(q, ..) if *q == p));
                let keep: Vec<bool> =
                    (0..batch.len()).map(|i| !matches!(&batch[i], Job::Save(p, ..) if later_save(i, *p))).collect();
                for (job, keep) in batch.into_iter().zip(keep) {
                    // Locked only to note a result: the app reads it while drawing.
                    let failed = || failed.lock().unwrap_or_else(PoisonError::into_inner);
                    match job {
                        _ if !keep => {}
                        Job::Restored(work) => restored.push(work),
                        Job::Baseline(p, snapshot) => {
                            session.set_baseline(p, snapshot.into_file());
                            restored.iter_mut().for_each(|r| _ = r.projects.remove(&p));
                        }
                        Job::Save(p, info, snapshot) => {
                            let started = std::time::Instant::now();
                            match session.save(p, &info, snapshot.into_file()) {
                                Ok(true) => {
                                    failed().told = false;
                                    restored.iter_mut().for_each(|r| _ = r.projects.remove(&p));
                                    let micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
                                    took.store(micros, Ordering::Relaxed);
                                }
                                Ok(false) => {}
                                Err(e) => {
                                    let mut failed = failed();
                                    failed.projects.push(p);
                                    failed.tell(format!("Could not write a recovery copy of “{}”: {e}", info.name));
                                }
                            }
                        }
                        Job::Script(draft) => {
                            match session.save_script(draft.as_ref()) {
                                Ok(_) => restored.iter_mut().for_each(|r| r.script = false),
                                Err(e) => {
                                    let mut failed = failed();
                                    failed.script = true;
                                    failed.tell(format!("Could not keep the Script window's text for recovery: {e}"));
                                }
                            }
                        }
                        Job::Forget(p) => {
                            session.forget(p);
                            restored.iter_mut().for_each(|r| _ = r.projects.remove(&p));
                        }
                        Job::Finish => {
                            // Everything open was saved, or closed without saving.
                            restored.iter().for_each(Restored::discard);
                            let _ = session.finish();
                            return;
                        }
                    }
                    restored.retain(|r| !r.finish());
                }
            }
        })?;
        Ok(Self {
            jobs,
            thread: Some(thread),
            id,
            last_check: f64::NEG_INFINITY,
            handed: HashMap::new(),
            script: None,
            was_focused: true,
            schedule: SaveSchedule::default(),
            write_micros,
            failures,
            retries: Vec::new(),
        })
    }

    /// Take up what the writer could not write: hand it over again once
    /// [`RETRY_SECS`] have passed. Returns what to tell the user, if anything.
    fn follow_failures(&mut self, ctx: &egui::Context, now: f64) -> Option<String> {
        let mut failed = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        failed.ctx.get_or_insert_with(|| ctx.clone());
        self.retries.extend(failed.projects.drain(..).map(|p| (Some(p), now + RETRY_SECS)));
        if std::mem::take(&mut failed.script) {
            self.retries.push((None, now + RETRY_SECS));
        }
        let message = failed.message.take();
        drop(failed);
        let (due, later): (Vec<_>, Vec<_>) = self.retries.drain(..).partition(|(_, at)| *at <= now);
        self.retries = later;
        for (what, _) in due {
            match what {
                Some(p) => _ = self.handed.remove(&p),
                None => self.script = None,
            }
        }
        message
    }

    fn send(&self, job: Job) {
        let _ = self.jobs.send(job);
    }

    /// End as a crash would: the writer finishes what it was given and
    /// stops, releasing the lock, but the folder stays (tests).
    #[cfg(test)]
    pub fn abandon(mut self) {
        drop(std::mem::replace(&mut self.jobs, mpsc::channel().0));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for RecoveryWriter {
    /// A normal exit removes this run's recovery folder; a panic keeps it
    /// for the next launch.
    fn drop(&mut self) {
        if crash::crashed() {
            return;
        }
        self.send(Job::Finish);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The offer, at launch, to restore what runs that ended abnormally saved.
#[derive(Debug, Clone)]
pub(super) struct RecoveryOffer {
    pub sessions: Vec<OrphanedSession>,
}

impl RecoveryOffer {
    /// The crash report of the most recent session that left one.
    fn crash_report(&self) -> Option<&PathBuf> {
        self.sessions.iter().rev().find_map(|s| s.crash_report.as_ref())
    }

    /// The Script window's texts kept, the most recent first. The window
    /// holds one: Restore opens the first and leaves the others on offer.
    fn scripts(&self) -> impl Iterator<Item = &ScriptDraft> {
        self.sessions.iter().rev().filter_map(|s| s.script.as_ref())
    }
}

/// When a recovery copy was written, as local date and time.
fn local_time(secs: u64) -> String {
    use chrono::TimeZone;
    i64::try_from(secs)
        .ok()
        .and_then(|s| chrono::Local.timestamp_opt(s, 0).single())
        .map_or_else(String::new, |t| t.format("%Y-%m-%d %H:%M").to_string())
}

impl StatsApp {
    /// Start recovery saves for this run and look for work left by runs
    /// that ended abnormally.
    #[cfg(not(any(test, target_arch = "wasm32")))]
    pub(super) fn start_recovery(&mut self) {
        let Some(root) = app_model::recovery::recovery_root() else { return };
        match RecoveryWriter::start(&root) {
            Ok(writer) => {
                let sessions =
                    app_model::recovery::orphaned_sessions(&root, &writer.id, app_model::recovery::now_secs());
                self.recovery = Some(writer);
                // On iPad a run usually ends with iPadOS closing the app in
                // the background, so its work comes back without asking.
                // Work whose opening ended the app before is asked about.
                if !sessions.is_empty() && cfg!(target_os = "ios") && !sessions.iter().any(|s| s.tried) {
                    self.restore_recovered(&RecoveryOffer { sessions });
                } else if !sessions.is_empty() {
                    self.recovery_offer = Some(RecoveryOffer { sessions });
                }
            }
            Err(e) => eprintln!("Recovery saves are off: could not write to {}: {e}", root.display()),
        }
    }

    /// Project `id` as the writer takes it: the tables shared, not copied.
    fn recovery_snapshot(&self, id: u64) -> Snapshot {
        let (file, tables) = self.project_file_shared(id);
        Snapshot::new(file, tables)
    }

    /// Project `id` was opened or saved as it is now (its state `state`).
    pub(super) fn recovery_baseline(&mut self, id: u64, state: SavedState) {
        if self.recovery.is_none() {
            return;
        }
        let snapshot = self.recovery_snapshot(id);
        if let Some(w) = &mut self.recovery {
            w.handed.insert(id, state);
            w.schedule.clear(id);
            w.send(Job::Baseline(id, Box::new(snapshot)));
        }
    }

    /// Project `id` closed.
    pub(super) fn recovery_forget(&mut self, id: u64) {
        if let Some(w) = &mut self.recovery {
            w.handed.remove(&id);
            w.schedule.clear(id);
            w.send(Job::Forget(id));
        }
    }

    /// Look for changes about once a second and hand projects to the
    /// writer when their copy is due; hand over everything waiting at once
    /// when the main window loses focus or the program is closing.
    pub(super) fn recovery_tick(&mut self, ctx: &egui::Context) {
        let Some(w) = &self.recovery else { return };
        let now = ctx.input(|i| i.time);
        // Losing focus comes as an event (on the iPad, when the app leaves
        // the screen) and as the window's state.
        let (focused, lost_focus) = ctx.input(|i| {
            let lost = i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(false)));
            (i.viewport().focused.unwrap_or(true) && !lost, lost)
        });
        let closing = self.quitting || ctx.input(|i| i.viewport().close_requested());
        let flush = lost_focus || (w.was_focused && !focused) || closing;
        let since = now - w.last_check;
        if !flush && since < CHECK_SECS {
            // Look again shortly, in case this frame's change is the last.
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(CHECK_SECS - since));
            return;
        }
        let trouble = self.recovery.as_mut().and_then(|w| w.follow_failures(ctx, now));
        if let Some(message) = trouble {
            self.error(message);
        }
        let states: Vec<(u64, SavedState)> = self.projects.iter().map(|p| (p.id, self.saved_state(p.id))).collect();
        let draft = self.script.recovery_draft();
        let Some(w) = &mut self.recovery else { return };
        w.last_check = now;
        w.was_focused = focused;
        w.schedule.wrote_in(w.write_micros.load(Ordering::Relaxed) as f64 / 1e6);
        for (id, state) in states {
            if w.handed.get(&id) != Some(&state) {
                w.handed.insert(id, state);
                w.schedule.changed(id, now);
            }
        }
        if draft != w.script {
            w.script.clone_from(&draft);
            w.send(Job::Script(draft));
        }
        let due = w.schedule.due(now, flush);
        let retry = w.retries.iter().map(|(_, at)| at - now).reduce(f64::min);
        let wait = w.schedule.next_due(now).into_iter().chain(retry).reduce(f64::min);
        for id in due {
            let Some(p) = self.project(id) else { continue };
            let info = RecoveryInfo { name: self.project_name(id), original: p.path.clone() };
            let snapshot = self.recovery_snapshot(id);
            if let Some(w) = &self.recovery {
                w.send(Job::Save(id, info, Box::new(snapshot)));
            }
        }
        if let Some(wait) = wait {
            // Wake up for the next save even when nothing moves on screen.
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
    }

    /// Open every project of the offer as an unsaved project (saving writes
    /// to the file it came from) and the most recent Script window text. The
    /// old copies are deleted once this run has written its own; those that
    /// could not be read whole are kept and offered again.
    pub(super) fn restore_recovered(&mut self, offer: &RecoveryOffer) {
        // iPad: saving writes back to the original file, which may need its bookmark.
        #[cfg(target_os = "ios")]
        {
            let originals: Vec<PathBuf> =
                offer.sessions.iter().flat_map(|s| &s.projects).filter_map(|p| p.original.clone()).collect();
            crate::ios_documents::restore_access(&originals);
        }
        offer.sessions.iter().for_each(OrphanedSession::note_attempt);
        let mut work = Restored::default();
        let (mut restored, mut errors, mut unread) = (0, Vec::new(), Vec::new());
        let newest_script = offer.sessions.iter().rposition(|s| s.script.is_some());
        for (i, session) in offer.sessions.iter().enumerate() {
            let mut done = Vec::new();
            for p in &session.projects {
                match p.load() {
                    Ok((file, notes)) => {
                        let title = if p.original.is_some() { None } else { Some(p.name.clone()) };
                        let new =
                            NewProject { path: p.original.clone(), title, unsaved: true, ..NewProject::default() };
                        self.open_project_file(file, new);
                        work.projects.insert(self.documents[self.active].project);
                        restored += 1;
                        // The iPad restores without asking, so a kept copy would come back at every launch.
                        if notes.is_empty() || cfg!(target_os = "ios") {
                            done.push(p.clone());
                        }
                        unread.extend(notes.into_iter().map(|n| format!("“{}”: {n}", p.name)));
                    }
                    Err(e) => errors.push(format!("“{}”: {e}", p.name)),
                }
            }
            work.old.push((session.clone(), done, newest_script == Some(i)));
        }
        let script = offer.scripts().next();
        if let Some(draft) = script {
            self.script.restore_draft(draft.clone());
            work.script = self.script.recovery_draft().is_some();
        }
        match &mut self.recovery {
            Some(w) => {
                // The draft goes to the writer again even if it held the same before.
                w.script = None;
                w.send(Job::Restored(work));
            }
            None => work.discard(),
        }
        let mut what = Vec::new();
        if restored > 0 {
            what.push(count(restored, "project", "projects"));
        }
        if script.is_some() {
            what.push("the Script window's text".to_owned());
        }
        let mut message = Vec::new();
        if !what.is_empty() {
            message.push(format!("Restored {}. Save to keep the changes.", what.join(" and ")));
        }
        if !unread.is_empty() {
            message.push(format!("Some of it could not be read: {}.", unread.join("; ")));
        }
        if !errors.is_empty() {
            message.push(format!("Could not restore {}.", errors.join("; ")));
        }
        let other_scripts = offer.scripts().count().saturating_sub(1);
        if other_scripts > 0 {
            message.push(format!("{} kept for the next launch.", count(other_scripts, "other script is", "other scripts are")));
        }
        let message = message.join(" ");
        if errors.is_empty() && unread.is_empty() { self.info(message) } else { self.error(message) }
    }

    /// The restore offer, shown once at launch.
    pub(super) fn recovery_window(&mut self, ctx: &egui::Context) {
        let Some(offer) = self.recovery_offer.clone() else { return };
        let projects: Vec<&app_model::recovery::RecoveredProject> =
            offer.sessions.iter().flat_map(|s| &s.projects).collect();
        let mut choice = None;
        egui::Window::new("Restore unsaved work")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show_prompt(ctx, |ui| {
                ui.set_max_width(460.0);
                let crash = offer.crash_report().is_some();
                ui.label(if crash {
                    "AnovaCraft stopped unexpectedly the last time it ran."
                } else {
                    "AnovaCraft did not close normally the last time it ran."
                });
                let scripts: Vec<&ScriptDraft> = offer.scripts().collect();
                if projects.is_empty() && scripts.is_empty() {
                    ui.label("No unsaved work was lost.");
                } else {
                    ui.label("This work had changes that were not saved; a copy was kept:");
                    ui.add_space(4.0);
                    for p in &projects {
                        let place =
                            p.original.as_ref().map_or_else(|| "never saved".to_owned(), |o| o.display().to_string());
                        ui.label(RichText::new(format!("•  {}", p.name)).strong())
                            .on_hover_text(p.file.display().to_string());
                        ui.label(
                            RichText::new(format!("    {place} · copy from {}", local_time(p.saved_at))).weak().small(),
                        );
                    }
                    for draft in &scripts {
                        ui.label(RichText::new("•  Script window").strong());
                        let place =
                            draft.path.as_ref().map_or_else(|| "never saved".to_owned(), |p| p.display().to_string());
                        ui.label(RichText::new(format!("    {place}")).weak().small());
                    }
                }
                if let Some(report) = offer.crash_report() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("A crash report was written.").small());
                        if ui.small_button("Show crash report").on_hover_text(report.display().to_string()).clicked() {
                            choice = Some(Choice::ShowReport(report.clone()));
                        }
                    });
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if projects.is_empty() && scripts.is_empty() {
                        if ui.button("OK").clicked() {
                            choice = Some(Choice::Discard);
                        }
                        return;
                    }
                    if ui.button("Restore").on_hover_text("Open the copies with their unsaved changes").clicked() {
                        choice = Some(Choice::Restore);
                    }
                    if ui.button("Discard").on_hover_text("Delete the copies").clicked() {
                        choice = Some(Choice::Discard);
                    }
                    if ui
                        .button("Decide later")
                        .on_hover_text("Keep the copies and ask again at the next launch")
                        .clicked()
                    {
                        choice = Some(Choice::Later);
                    }
                });
            });
        match choice {
            Some(Choice::Restore) => {
                self.recovery_offer = None;
                self.restore_recovered(&offer);
            }
            Some(Choice::Discard) => {
                self.recovery_offer = None;
                for s in &offer.sessions {
                    let _ = s.discard();
                }
            }
            Some(Choice::Later) => self.recovery_offer = None,
            Some(Choice::ShowReport(path)) => self.show_crash_report(Some(&path)),
            None => {}
        }
    }

    /// Open crash report `path` (or the crash-reports folder) in the
    /// system's viewer.
    pub(super) fn show_crash_report(&mut self, path: Option<&std::path::Path>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(target) = path.map(std::path::Path::to_path_buf).or_else(app_model::recovery::log_dir) else {
                self.error("No folder for crash reports is set on this computer");
                return;
            };
            if path.is_none() && !cfg!(test) {
                let _ = std::fs::create_dir_all(&target);
            }
            if let Err(e) = manuals::launch(&target) {
                self.error(format!("Could not open {}: {e}", target.display()));
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = path;
            self.error("Crash reports are kept by the desktop app");
        }
    }
}

/// What the restore offer's buttons ask for.
enum Choice {
    Restore,
    Discard,
    Later,
    ShowReport(PathBuf),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The writer thread writes changed projects to the session's folder,
    /// and a normal exit (dropping the writer) removes the folder.
    #[test]
    fn writer_saves_changed_projects_and_cleans_up_on_exit() {
        let root = std::env::temp_dir().join(format!("anovacraft-recovery-writer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let writer = RecoveryWriter::start(&root).unwrap();
        let dir = root.join(&writer.id);
        assert!(dir.join("heartbeat").exists());
        let table = DataTable::new("t", vec![stat_data::Column::numeric("y", vec![1.0, 2.0])]).unwrap();
        let mut file = ProjectFile::default();
        file.add_table(table, RowStateManager::new(2));
        let shared =
            |file: &ProjectFile| Box::new(Snapshot::new(file.clone(), vec![Arc::new(file.tables[0].table.clone())]));
        writer.send(Job::Baseline(3, shared(&file)));
        writer.send(Job::Save(3, RecoveryInfo::default(), shared(&file)));
        file.tables[0].table.set_value(0, 0, stat_data::CellValue::Number(5.0)).unwrap();
        writer.send(Job::Save(4, RecoveryInfo::default(), shared(&file)));
        let copy = dir.join("project-4.acraft");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !copy.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(copy.exists(), "the never-saved project got a copy");
        assert!(!dir.join("project-3.acraft").exists(), "the unchanged one did not");
        drop(writer);
        assert!(!dir.exists(), "a normal exit removes the session");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// iPad: the open projects kept for the next run ([`super::session`]).
#[cfg(target_os = "ios")]
impl StatsApp {
    /// The files of the projects open now (saved projects; built-in samples
    /// have no file of their own).
    fn ios_open_files(&self) -> Vec<PathBuf> {
        self.projects.iter().filter(|p| !p.sample).filter_map(|p| p.path.clone()).collect()
    }

    /// Write the list of open projects when it has changed.
    pub(super) fn ios_session_tick(&mut self) {
        let open = self.ios_open_files();
        if open == self.session_written {
            return;
        }
        let Some(file) = super::session::open_projects_file() else { return };
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if app_model::safe_write::write_file(&file, super::session::format_paths(&open)).is_ok() {
            self.session_written = open;
        }
    }

    /// The projects listed by the last run, not already open (restored from
    /// recovery) and still there.
    pub(super) fn ios_session_paths(&self) -> Vec<PathBuf> {
        let Some(file) = super::session::open_projects_file() else { return Vec::new() };
        let listed = std::fs::read_to_string(file).map(|t| super::session::parse_paths(&t)).unwrap_or_default();
        crate::ios_documents::restore_access(&listed);
        let open = self.ios_open_files();
        listed.into_iter().filter(|p| !open.contains(p) && p.exists()).collect()
    }
}

//! Crash reports and recovery saves for the desktop application.
//!
//! **Crash reports.** When the program panics, the panic hook writes the
//! message, where it happened and a backtrace to a text file in the log
//! folder ([`log_dir`]):
//!
//! | System | Folder |
//! |---|---|
//! | macOS | `~/Library/Logs/AnovaCraft` |
//! | iPadOS | the same path inside the app's sandbox |
//! | Windows | `%LOCALAPPDATA%\AnovaCraft\Logs` |
//! | Linux and others | `$XDG_STATE_HOME/anovacraft/logs` (default `~/.local/state/…`) |
//!
//! Only the newest [`MAX_REPORTS`] reports are kept.
//!
//! **Recovery saves.** Each run of the application is a *session* with a
//! folder of its own under [`recovery_root`] (the `Recovery` folder next to
//! the settings file), which the run keeps locked. While it runs, a project
//! with changes since it was opened or saved is written there as an
//! ordinary project file a couple of seconds after it stops changing (see
//! [`SaveSchedule`]), and at once when the app loses focus, goes to the
//! background or is closing; the Script window's unsaved text is kept the
//! same way. Saving a project removes its recovery copy, and a normal exit
//! removes the whole folder. A folder that no running program holds locked
//! therefore belongs to a run that ended abnormally (a crash, a forced quit,
//! a power cut), and the next launch offers to restore its projects
//! ([`orphaned_sessions`]), even when it starts a moment later.
//!
//! Recovery copies leave out row selections, which are not counted as
//! unsaved changes either; the window layout is kept beside the copy.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use stat_data::{JsonValue, parse_json};

use crate::project::{ProjectFile, ProjectLayout, load_project_file_noting, save_project_file};
use crate::safe_write::write_file;

/// Crash reports kept in the log folder; older ones are deleted.
pub const MAX_REPORTS: usize = 20;

/// Seconds without a heartbeat after which a session is taken to have ended
/// abnormally.
pub const STALE_AFTER_SECS: u64 = 120;

/// File in a session folder holding the last heartbeat (seconds since 1970).
const HEARTBEAT: &str = "heartbeat";

/// File in a session folder naming the crash report written when it ended.
const CRASH_NOTE: &str = "crash-report";

/// File in a session folder that the running program keeps locked.
const LOCK: &str = "lock";

/// File in a session folder left when restoring its work began.
const ATTEMPT: &str = "restoring";

/// Files in a session folder holding the Script window's unsaved text and
/// where it came from.
const SCRIPT_TEXT: &str = "script-window.rhai";
const SCRIPT_INFO: &str = "script-window.json";

/// The folder crash reports are written to on this computer.
#[must_use]
pub fn log_dir() -> Option<PathBuf> {
    log_dir_for(std::env::consts::OS, |k| std::env::var_os(k).map(PathBuf::from))
}

/// The crash-report folder for operating system `os` (as in
/// `std::env::consts::OS`) with environment lookup `env`.
pub fn log_dir_for(os: &str, env: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let nonempty = |k: &str| env(k).filter(|p| !p.as_os_str().is_empty());
    Some(match os {
        "macos" | "ios" => nonempty("HOME")?.join("Library").join("Logs").join("AnovaCraft"),
        "windows" => nonempty("LOCALAPPDATA").or_else(|| nonempty("APPDATA"))?.join("AnovaCraft").join("Logs"),
        _ => nonempty("XDG_STATE_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| nonempty("HOME").map(|h| h.join(".local").join("state")))?
            .join("anovacraft")
            .join("logs"),
    })
}

/// The folder holding recovery sessions on this computer.
#[must_use]
pub fn recovery_root() -> Option<PathBuf> {
    recovery_root_for(std::env::consts::OS, |k| std::env::var_os(k).map(PathBuf::from))
}

/// The recovery folder for operating system `os` with environment lookup
/// `env`: `Recovery` beside the settings file.
pub fn recovery_root_for(os: &str, env: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    crate::settings::settings_path_for(os, env).and_then(|p| p.parent().map(|d| d.join("Recovery")))
}

/// Seconds since 1970 now.
#[must_use]
pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// What a crash report says.
#[derive(Debug, Clone, Default)]
pub struct CrashReport {
    /// The panic message.
    pub message: String,
    /// Source file, line and column of the panic, when known.
    pub location: Option<String>,
    /// Name of the thread that panicked, when it has one.
    pub thread: Option<String>,
    /// The backtrace, as the standard library prints it.
    pub backtrace: String,
    /// The program version.
    pub version: String,
    /// Local date and time, for reading.
    pub when: String,
    /// The panic was caught (an analysis failed and showed an error in its
    /// report) rather than ending the program.
    pub caught: bool,
}

impl CrashReport {
    /// The report as text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        out.push_str(if self.caught {
            "AnovaCraft: an analysis stopped with an internal error (the program kept running)\n"
        } else {
            "AnovaCraft stopped unexpectedly\n"
        });
        out.push_str(&format!("Time: {}\n", self.when));
        out.push_str(&format!("Version: {}\n", self.version));
        out.push_str(&format!("System: {} {}\n", std::env::consts::OS, std::env::consts::ARCH));
        if let Some(t) = &self.thread {
            out.push_str(&format!("Thread: {t}\n"));
        }
        if let Some(l) = &self.location {
            out.push_str(&format!("Location: {l}\n"));
        }
        out.push_str(&format!("\nMessage:\n{}\n\nBacktrace:\n{}\n", self.message, self.backtrace));
        out
    }
}

/// Write `report` to a new file in `dir` (created if needed), named from
/// `stamp` (a file-name-safe time such as `2026-10-21-041502`), and delete
/// all but the newest [`MAX_REPORTS`] reports there.
///
/// # Errors
/// The folder could not be created or the file not written.
pub fn write_crash_report(dir: &Path, stamp: &str, report: &CrashReport) -> io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let kind = if report.caught { "analysis-error" } else { "crash" };
    let mut path = dir.join(format!("{kind}-{stamp}.txt"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{kind}-{stamp}-{n}.txt"));
        n += 1;
    }
    std::fs::write(&path, report.text())?;
    prune_reports(dir);
    Ok(path)
}

/// Delete the oldest reports in `dir` beyond [`MAX_REPORTS`].
fn prune_reports(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut reports: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            (name.starts_with("crash-") || name.starts_with("analysis-error-")) && name.ends_with(".txt")
        })
        .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    if reports.len() <= MAX_REPORTS {
        return;
    }
    reports.sort();
    for (_, p) in &reports[..reports.len() - MAX_REPORTS] {
        let _ = std::fs::remove_file(p);
    }
}

/// How a recovered project is described when it is offered back.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecoveryInfo {
    /// The project's name as the sidebar shows it.
    pub name: String,
    /// The file it was opened from or last saved to.
    pub original: Option<PathBuf>,
}

/// The project as recovery copies hold it, and its layout apart: row
/// selections and the layout do not count as changes, so they stay out of
/// the copy that is compared with the baseline.
fn recovery_form(mut file: ProjectFile) -> (String, ProjectLayout) {
    // Windows follow reports to where the copy puts them, past any the
    // copy cannot hold.
    let layout = std::mem::take(&mut file.layout).without_reports(&file.unsaveable_reports());
    for t in &mut file.tables {
        t.rows.clear_selection();
    }
    (save_project_file(&file), layout)
}

fn fingerprint(text: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// The Script window's text when it differs from its file (or it has none).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScriptDraft {
    /// The script's text.
    pub text: String,
    /// The file it was opened from or last saved to.
    pub path: Option<PathBuf>,
}

/// This run's recovery folder and what it holds. Used from one thread (the
/// app's recovery writer), so writing never holds up drawing.
///
/// While the session lives it holds an exclusive lock on the `lock` file in
/// its folder. The operating system releases the lock when the program
/// ends in any way, so a later launch can tell a folder left by a crash or a
/// forced quit from one of a program still running, however soon it starts.
#[derive(Debug)]
pub struct RecoverySession {
    dir: PathBuf,
    /// The locked file, kept open while the program runs (`None` where the
    /// file system has no locks; the heartbeat then tells instead).
    lock: Option<std::fs::File>,
    /// Fingerprint of each project as last opened or saved.
    baselines: HashMap<u64, u64>,
    /// Fingerprint of each project's recovery copy.
    written: HashMap<u64, u64>,
    /// The Script window draft last written.
    script: Option<ScriptDraft>,
}

/// Whether a program still holds the lock of session folder `dir`:
/// `None` when the folder has no lock file or locks are not supported.
fn locked_by_running_program(dir: &Path) -> Option<bool> {
    let file = std::fs::OpenOptions::new().read(true).write(true).open(dir.join(LOCK)).ok()?;
    match file.try_lock() {
        Ok(()) => Some(false), // released when `file` closes
        Err(std::fs::TryLockError::WouldBlock) => Some(true),
        Err(std::fs::TryLockError::Error(_)) => None,
    }
}

impl RecoverySession {
    /// Start session `id` (unique per run) under `root`, creating its folder,
    /// its lock and first heartbeat.
    ///
    /// # Errors
    /// The folder could not be created or written.
    pub fn start(root: &Path, id: &str) -> io::Result<Self> {
        let dir = root.join(id);
        std::fs::create_dir_all(&dir)?;
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join(LOCK))
            .ok()
            .filter(|f| f.try_lock().is_ok());
        let session = Self { dir, lock, baselines: HashMap::new(), written: HashMap::new(), script: None };
        session.heartbeat()?;
        Ok(session)
    }

    /// The session's folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Record that the session is still running.
    ///
    /// # Errors
    /// The heartbeat file could not be written.
    pub fn heartbeat(&self) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        std::fs::write(self.dir.join(HEARTBEAT), now_secs().to_string())
    }

    fn project_path(&self, project: u64) -> PathBuf {
        self.dir.join(format!("project-{project}.acraft"))
    }

    fn info_path(&self, project: u64) -> PathBuf {
        self.dir.join(format!("project-{project}.json"))
    }

    fn layout_path(&self, project: u64) -> PathBuf {
        self.dir.join(format!("project-{project}.layout"))
    }

    /// Project `project` was just opened or saved as `file`: until it
    /// differs from this, it needs no recovery copy (any old one is removed).
    pub fn set_baseline(&mut self, project: u64, file: ProjectFile) {
        self.baselines.insert(project, fingerprint(&recovery_form(file).0));
        self.remove_copy(project);
    }

    /// Write a recovery copy of `file` (project `project`) if it differs
    /// both from its baseline and from the copy already written; a project
    /// back at its baseline loses its copy. Returns whether a copy was
    /// written. A project with no baseline (never saved) always counts as
    /// changed. The layout is kept beside the copy and does not count as a
    /// change by itself.
    ///
    /// # Errors
    /// The copy could not be written.
    pub fn save(&mut self, project: u64, info: &RecoveryInfo, file: ProjectFile) -> io::Result<bool> {
        let (text, layout) = recovery_form(file);
        let print = fingerprint(&text);
        if self.baselines.get(&project) == Some(&print) {
            self.remove_copy(project);
            return Ok(false);
        }
        if self.written.get(&project) == Some(&print) {
            return Ok(false);
        }
        std::fs::create_dir_all(&self.dir)?;
        write_file(self.project_path(project), &text)?;
        if layout.is_empty() {
            let _ = std::fs::remove_file(self.layout_path(project));
        } else {
            write_file(self.layout_path(project), layout.to_json().to_pretty())?;
        }
        let mut members = vec![
            ("name".to_owned(), JsonValue::String(info.name.clone())),
            ("saved_at".to_owned(), JsonValue::number(now_secs() as f64)),
        ];
        if let Some(original) = &info.original {
            members.push(("original".to_owned(), JsonValue::String(original.to_string_lossy().into_owned())));
        }
        write_file(self.info_path(project), JsonValue::Object(members).to_pretty())?;
        self.written.insert(project, print);
        Ok(true)
    }

    /// Keep the Script window's unsaved text (`None`: it has none, and any
    /// kept draft is removed). Returns whether anything was written.
    ///
    /// # Errors
    /// The draft could not be written.
    pub fn save_script(&mut self, draft: Option<&ScriptDraft>) -> io::Result<bool> {
        if self.script.as_ref() == draft {
            return Ok(false);
        }
        let text_path = self.dir.join(SCRIPT_TEXT);
        let info_path = self.dir.join(SCRIPT_INFO);
        match draft {
            None => {
                let _ = std::fs::remove_file(&text_path);
                let _ = std::fs::remove_file(&info_path);
            }
            Some(d) => {
                std::fs::create_dir_all(&self.dir)?;
                let mut members = vec![("saved_at".to_owned(), JsonValue::number(now_secs() as f64))];
                if let Some(path) = &d.path {
                    members.push(("path".to_owned(), JsonValue::String(path.to_string_lossy().into_owned())));
                }
                write_file(&info_path, JsonValue::Object(members).to_pretty())?;
                write_file(&text_path, &d.text)?;
            }
        }
        self.script = draft.cloned();
        Ok(draft.is_some())
    }

    /// Project `project` was closed: drop its recovery copy.
    pub fn forget(&mut self, project: u64) {
        self.baselines.remove(&project);
        self.remove_copy(project);
    }

    fn remove_copy(&mut self, project: u64) {
        self.written.remove(&project);
        let _ = std::fs::remove_file(self.project_path(project));
        let _ = std::fs::remove_file(self.info_path(project));
        let _ = std::fs::remove_file(self.layout_path(project));
    }

    /// The program is ending normally: remove the session's folder.
    ///
    /// # Errors
    /// The folder could not be removed.
    pub fn finish(mut self) -> io::Result<()> {
        // Windows will not remove a folder while a file in it is open.
        drop(self.lock.take());
        match std::fs::remove_dir_all(&self.dir) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// Note in session folder `dir` that it ended with the crash report at
/// `report` (called from the panic hook).
///
/// # Errors
/// The note could not be written.
pub fn note_crash(dir: &Path, report: &Path) -> io::Result<()> {
    std::fs::write(dir.join(CRASH_NOTE), report.to_string_lossy().as_bytes())
}

/// A project saved for recovery by a run that ended abnormally.
#[derive(Debug, Clone, PartialEq)]
pub struct RecoveredProject {
    /// The recovery copy (an ordinary project file).
    pub file: PathBuf,
    /// The project's name when it was saved.
    pub name: String,
    /// The file it had been opened from or saved to.
    pub original: Option<PathBuf>,
    /// When the copy was written (seconds since 1970).
    pub saved_at: u64,
}

impl RecoveredProject {
    /// Read the copy, with the window layout it had, and notes on what in it
    /// could not be read ([`load_project_file_noting`]).
    ///
    /// # Errors
    /// The copy could not be read or is not a project file (a layout that
    /// cannot be read is left out).
    pub fn load(&self) -> Result<(ProjectFile, Vec<String>), String> {
        let text = std::fs::read_to_string(&self.file).map_err(|e| e.to_string())?;
        let (mut file, notes) = load_project_file_noting(&text).map_err(|e| e.to_string())?;
        let layout = std::fs::read_to_string(self.file.with_extension("layout"))
            .ok()
            .and_then(|t| parse_json(&t).ok())
            .and_then(|v| ProjectLayout::read_for(&v, &file).ok());
        if let Some(layout) = layout {
            file.layout = layout;
        }
        Ok((file, notes))
    }

    /// Delete the copy.
    fn discard(&self) {
        for file in [self.file.clone(), self.file.with_extension("json"), self.file.with_extension("layout")] {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// A run that ended abnormally: its recovered projects and crash report.
#[derive(Debug, Clone, PartialEq)]
pub struct OrphanedSession {
    /// The session's folder.
    pub dir: PathBuf,
    /// Projects it had saved for recovery, oldest first.
    pub projects: Vec<RecoveredProject>,
    /// The Script window's unsaved text, when it had some.
    pub script: Option<ScriptDraft>,
    /// The crash report it left, when it ended in a panic.
    pub crash_report: Option<PathBuf>,
    /// Its last heartbeat (seconds since 1970).
    pub last_seen: u64,
    /// Restoring it was begun by an earlier run that then ended abnormally
    /// too ([`OrphanedSession::note_attempt`]).
    pub tried: bool,
}

impl OrphanedSession {
    /// Note that its work is about to be opened: if that ends the program,
    /// the next launch can ask first instead of opening it again.
    pub fn note_attempt(&self) {
        let _ = std::fs::write(self.dir.join(ATTEMPT), "");
    }

    /// Delete the copies of `projects` (and the script, with `script`),
    /// whose work is safe elsewhere now, and the session's folder once it
    /// holds no other work.
    ///
    /// # Errors
    /// The folder could not be removed.
    pub fn discard_restored(&self, projects: &[RecoveredProject], script: bool) -> io::Result<()> {
        let rest = self.projects.iter().any(|p| !projects.contains(p));
        if !rest && (script || self.script.is_none()) {
            return self.discard();
        }
        projects.iter().for_each(RecoveredProject::discard);
        if script {
            let _ = std::fs::remove_file(self.dir.join(SCRIPT_TEXT));
            let _ = std::fs::remove_file(self.dir.join(SCRIPT_INFO));
        }
        let _ = std::fs::remove_file(self.dir.join(CRASH_NOTE));
        Ok(())
    }

    /// Delete the session's folder and its recovery copies.
    ///
    /// # Errors
    /// The folder could not be removed.
    pub fn discard(&self) -> io::Result<()> {
        match std::fs::remove_dir_all(&self.dir) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

/// Whether folder `dir` changed within the last [`STALE_AFTER_SECS`].
fn made_recently(dir: &Path) -> bool {
    let changed = std::fs::metadata(dir).and_then(|m| m.modified()).ok();
    changed.and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() < STALE_AFTER_SECS)
}

/// Sessions under `root` other than `own` that ended abnormally, oldest
/// first. A session counts as ended when no program holds its lock, or,
/// where the file system has no locks, when its heartbeat stopped more than
/// [`STALE_AFTER_SECS`] before `now`. Ended sessions that left nothing to
/// restore and no crash report are removed on the way.
#[must_use]
pub fn orphaned_sessions(root: &Path, own: &str, now: u64) -> Vec<OrphanedSession> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut found = Vec::new();
    for dir in entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        if dir.file_name().is_some_and(|n| n == own) {
            continue;
        }
        // Just made by another window that is starting: it takes its lock next.
        if !dir.join(HEARTBEAT).exists() && made_recently(&dir) {
            continue;
        }
        let last_seen =
            std::fs::read_to_string(dir.join(HEARTBEAT)).ok().and_then(|t| t.trim().parse::<u64>().ok()).unwrap_or(0);
        let running = locked_by_running_program(&dir).unwrap_or(now.saturating_sub(last_seen) <= STALE_AFTER_SECS);
        if running {
            continue; // another window of the program
        }
        let crash_report = std::fs::read_to_string(dir.join(CRASH_NOTE)).ok().map(|t| PathBuf::from(t.trim()));
        let mut projects: Vec<RecoveredProject> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "acraft"))
            .map(|file| {
                let info = std::fs::read_to_string(file.with_extension("json")).ok().and_then(|t| parse_json(&t).ok());
                let get = |k: &str| info.as_ref().and_then(|v| v.get(k));
                let name = get("name").and_then(JsonValue::as_str).map_or_else(
                    || file.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                    str::to_owned,
                );
                let original = get("original").and_then(JsonValue::as_str).map(PathBuf::from);
                let saved_at = get("saved_at").and_then(JsonValue::as_f64).map_or(last_seen, |s| s as u64);
                RecoveredProject { file, name, original, saved_at }
            })
            .collect();
        let script = std::fs::read_to_string(dir.join(SCRIPT_TEXT)).ok().map(|text| {
            let info = std::fs::read_to_string(dir.join(SCRIPT_INFO)).ok().and_then(|t| parse_json(&t).ok());
            let path = info.as_ref().and_then(|v| v.get("path")).and_then(JsonValue::as_str).map(PathBuf::from);
            ScriptDraft { text, path }
        });
        if projects.is_empty() && script.is_none() && crash_report.is_none() {
            let _ = std::fs::remove_dir_all(&dir);
            continue;
        }
        projects.sort_by(|a, b| (a.saved_at, &a.name).cmp(&(b.saved_at, &b.name)));
        let tried = dir.join(ATTEMPT).exists();
        found.push(OrphanedSession { dir, projects, script, crash_report, last_seen, tried });
    }
    found.sort_by_key(|s| s.last_seen);
    found
}

/// When recovery copies are due: a project is saved once it has gone
/// [`quiet`](Self::quiet) seconds without a further change, or
/// [`MAX_WAIT_SECS`] after its first unsaved change while changes keep
/// coming, whichever is sooner, and at once when the app asks for a flush
/// (it lost focus, went to the background or is closing).
///
/// Times are seconds on any steady clock (the app uses egui's).
#[derive(Debug, Clone, Default)]
pub struct SaveSchedule {
    /// Projects with changes not yet handed over: (first change, last change).
    pending: HashMap<u64, (f64, f64)>,
    /// How long the last write took (seconds), which lengthens the quiet
    /// period for large projects so writing stays a small share of the time.
    last_write: f64,
}

/// Seconds without changes before a recovery copy is written.
pub const QUIET_SECS: f64 = 2.0;

/// Longest a change waits for its recovery copy while changes keep coming.
pub const MAX_WAIT_SECS: f64 = 30.0;

impl SaveSchedule {
    /// The quiet period: [`QUIET_SECS`], or ten times the last write's
    /// duration when that is longer (so a project that takes 0.5 s to write
    /// waits 5 s), at most [`MAX_WAIT_SECS`].
    #[must_use]
    pub fn quiet(&self) -> f64 {
        (10.0 * self.last_write).clamp(QUIET_SECS, MAX_WAIT_SECS)
    }

    /// Record how long the last write took, in seconds.
    pub fn wrote_in(&mut self, secs: f64) {
        self.last_write = secs.max(0.0);
    }

    /// Project `project` changed at time `now`.
    pub fn changed(&mut self, project: u64, now: f64) {
        self.pending.entry(project).and_modify(|p| p.1 = now).or_insert((now, now));
    }

    /// Project `project` needs no copy now (saved, closed or handed over).
    pub fn clear(&mut self, project: u64) {
        self.pending.remove(&project);
    }

    /// Whether any project waits for a copy.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.pending.is_empty()
    }

    /// Projects whose copy is due at `now` (all waiting ones when `flush`),
    /// in id order; they stop waiting.
    pub fn due(&mut self, now: f64, flush: bool) -> Vec<u64> {
        let quiet = self.quiet();
        let mut due: Vec<u64> = self
            .pending
            .iter()
            .filter(|(_, (first, last))| flush || now - last >= quiet || now - first >= MAX_WAIT_SECS)
            .map(|(id, _)| *id)
            .collect();
        due.sort_unstable();
        for id in &due {
            self.pending.remove(id);
        }
        due
    }

    /// Seconds from `now` until the next copy falls due, if any waits.
    #[must_use]
    pub fn next_due(&self, now: f64) -> Option<f64> {
        let quiet = self.quiet();
        self.pending
            .values()
            .map(|(first, last)| ((last + quiet).min(first + MAX_WAIT_SECS) - now).max(0.0))
            .min_by(f64::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::load_project_file;
    use crate::project::TableId;
    use stat_data::{Column, DataTable, RowStateManager};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("anovacraft-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn project(values: Vec<f64>) -> ProjectFile {
        let n = values.len();
        let table = DataTable::new("Runs", vec![Column::numeric("y", values)]).unwrap();
        let mut file = ProjectFile::default();
        file.add_table(table, RowStateManager::new(n));
        file
    }

    #[test]
    fn per_platform_log_folders() {
        let env = |vars: &'static [(&'static str, &'static str)]| {
            move |k: &str| vars.iter().find(|v| v.0 == k).map(|v| PathBuf::from(v.1))
        };
        assert_eq!(
            log_dir_for("macos", env(&[("HOME", "/Users/a")])),
            Some(PathBuf::from("/Users/a/Library/Logs/AnovaCraft"))
        );
        assert_eq!(
            log_dir_for("windows", env(&[("LOCALAPPDATA", "C:/Users/a/AppData/Local")])),
            Some(PathBuf::from("C:/Users/a/AppData/Local/AnovaCraft/Logs"))
        );
        assert_eq!(
            log_dir_for("linux", env(&[("HOME", "/home/a")])),
            Some(PathBuf::from("/home/a/.local/state/anovacraft/logs"))
        );
        // XDG_STATE_HOME counts only when absolute, which "/s" is not on Windows.
        const STATE: &str = if cfg!(windows) { "C:/s" } else { "/s" };
        assert_eq!(
            log_dir_for("linux", env(&[("HOME", "/home/a"), ("XDG_STATE_HOME", STATE)])),
            Some(PathBuf::from(STATE).join("anovacraft").join("logs"))
        );
        // On iPadOS `$HOME` is the app's container, whose top level is not
        // writable; its Library folder is.
        assert_eq!(
            log_dir_for("ios", env(&[("HOME", "/var/mobile/Containers/Data/Application/X")])),
            Some(PathBuf::from("/var/mobile/Containers/Data/Application/X/Library/Logs/AnovaCraft"))
        );
        assert_eq!(
            recovery_root_for("ios", env(&[("HOME", "/c")])),
            Some(PathBuf::from("/c/Library/Application Support/Statistical Engine/Recovery"))
        );
        assert_eq!(log_dir_for("linux", env(&[])), None);
        assert_eq!(
            recovery_root_for("macos", env(&[("HOME", "/Users/a")])),
            Some(PathBuf::from("/Users/a/Library/Application Support/Statistical Engine/Recovery"))
        );
    }

    #[test]
    fn crash_reports_carry_the_message_and_are_pruned() {
        let dir = temp_dir("logs");
        let report = CrashReport {
            message: "index out of bounds".to_owned(),
            location: Some("src/lib.rs:10:5".to_owned()),
            thread: Some("main".to_owned()),
            backtrace: "0: main".to_owned(),
            version: "0.1.0".to_owned(),
            when: "2026-10-21 04:15:02".to_owned(),
            caught: false,
        };
        let path = write_crash_report(&dir, "2026-10-21-041502", &report).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("AnovaCraft stopped unexpectedly"));
        assert!(text.contains("index out of bounds") && text.contains("src/lib.rs:10:5") && text.contains("0: main"));
        // The same second twice gets a second file.
        let again = write_crash_report(&dir, "2026-10-21-041502", &report).unwrap();
        assert_ne!(path, again);
        let caught = CrashReport { caught: true, ..report.clone() };
        let caught_path = write_crash_report(&dir, "x", &caught).unwrap();
        assert!(caught_path.file_name().unwrap().to_string_lossy().starts_with("analysis-error-"));
        for i in 0..30 {
            write_crash_report(&dir, &format!("t{i:02}"), &report).unwrap();
        }
        let count = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(count, MAX_REPORTS);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn copies_follow_changes_from_the_baseline() {
        let root = temp_dir("session");
        let mut session = RecoverySession::start(&root, "run-1").unwrap();
        let info = RecoveryInfo { name: "Runs".to_owned(), original: Some(PathBuf::from("/data/runs.acraft")) };
        let saved = project(vec![1.0, 2.0, 3.0]);
        session.set_baseline(7, saved.clone());
        // Unchanged: nothing to write.
        assert!(!session.save(7, &info, saved.clone()).unwrap());
        assert!(!session.project_path(7).exists());
        // A selection alone is not a change.
        let mut selected = saved.clone();
        selected.tables[0].rows.select([0], stat_data::SelectionMode::Replace);
        assert!(!session.save(7, &info, selected.clone()).unwrap());
        // An edit is written once, and read back as the edited project.
        let edited = project(vec![1.0, 2.0, 30.0]);
        assert!(session.save(7, &info, edited.clone()).unwrap());
        assert!(!session.save(7, &info, edited.clone()).unwrap());
        let back = load_project_file(&std::fs::read_to_string(session.project_path(7)).unwrap()).unwrap();
        assert_eq!(back.tables[0].table.column(0).unwrap().as_numeric().unwrap(), &[1.0, 2.0, 30.0]);
        // Undoing the edit removes the copy; saving does too.
        assert!(!session.save(7, &info, saved.clone()).unwrap());
        assert!(!session.project_path(7).exists());
        assert!(session.save(7, &info, edited.clone()).unwrap());
        session.set_baseline(7, edited.clone());
        assert!(!session.project_path(7).exists());
        // A never-saved project always has a copy.
        assert!(session.save(8, &RecoveryInfo::default(), saved.clone()).unwrap());
        session.forget(8);
        assert!(!session.project_path(8).exists());
        let dir = session.dir().to_path_buf();
        session.finish().unwrap();
        assert!(!dir.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sessions_whose_heartbeat_stopped_are_offered_back() {
        let root = temp_dir("orphans");
        let mut crashed = RecoverySession::start(&root, "crashed").unwrap();
        let info = RecoveryInfo { name: "Greenhouse".to_owned(), original: Some(PathBuf::from("/g.acraft")) };
        crashed.save(1, &info, project(vec![4.0, 5.0])).unwrap();
        note_crash(crashed.dir(), Path::new("/logs/crash-1.txt")).unwrap();
        let empty = RecoverySession::start(&root, "empty").unwrap();
        let alive = RecoverySession::start(&root, "alive").unwrap();
        let mine = RecoverySession::start(&root, "mine").unwrap();
        let now = now_secs();
        // `alive` keeps its lock even with an old heartbeat; the other two
        // end (their locks go with them) and look old.
        let (crashed_dir, empty_dir) = (crashed.dir().to_path_buf(), empty.dir().to_path_buf());
        drop((crashed, empty));
        for d in [&crashed_dir, &empty_dir, alive.dir()] {
            std::fs::write(d.join(HEARTBEAT), (now - 600).to_string()).unwrap();
        }
        std::fs::write(mine.dir().join(HEARTBEAT), "0").unwrap();
        let found = orphaned_sessions(&root, "mine", now);
        assert_eq!(found.len(), 1, "{found:#?}");
        let s = &found[0];
        assert_eq!(s.crash_report, Some(PathBuf::from("/logs/crash-1.txt")));
        assert_eq!(s.projects.len(), 1);
        assert_eq!(s.projects[0].name, "Greenhouse");
        assert_eq!(s.projects[0].original, Some(PathBuf::from("/g.acraft")));
        assert!(load_project_file(&std::fs::read_to_string(&s.projects[0].file).unwrap()).is_ok());
        // The ended session with nothing in it was cleared away.
        assert!(!empty_dir.exists());
        assert!(alive.dir().exists() && mine.dir().exists());
        s.discard().unwrap();
        assert!(orphaned_sessions(&root, "mine", now).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A folder another window has just made, before it has its lock and
    /// heartbeat, is left alone.
    #[test]
    fn a_session_that_is_starting_is_left_alone() {
        let root = temp_dir("starting");
        std::fs::create_dir_all(root.join("starting")).unwrap();
        assert!(orphaned_sessions(&root, "mine", now_secs()).is_empty());
        assert!(root.join("starting").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Work that is safe goes; what could not be restored stays on offer,
    /// without the crash report again.
    #[test]
    fn only_restored_work_is_discarded() {
        let root = temp_dir("restored");
        let mut run = RecoverySession::start(&root, "run").unwrap();
        for p in [1, 2] {
            let info = RecoveryInfo { name: format!("P{p}"), original: None };
            run.save(p, &info, project(vec![p as f64])).unwrap();
        }
        run.save_script(Some(&ScriptDraft { text: "let x = 1;".to_owned(), path: None })).unwrap();
        note_crash(run.dir(), Path::new("/logs/crash-1.txt")).unwrap();
        drop(run);
        let found = |n: usize| {
            let s = orphaned_sessions(&root, "mine", now_secs());
            assert_eq!(s.len(), n, "{s:#?}");
            s
        };
        let first = found(1).remove(0);
        assert!(!first.tried);
        first.note_attempt();
        first.discard_restored(&first.projects[..1], false).unwrap();
        let left = found(1).remove(0);
        assert_eq!(left.projects, first.projects[1..]);
        assert!(left.tried && left.script.is_some() && left.crash_report.is_none());
        left.discard_restored(&left.projects, true).unwrap();
        found(0);
        assert!(!left.dir.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A run that ended a moment ago (its heartbeat still fresh) is offered
    /// back as soon as its lock is gone: relaunching straight after a crash
    /// finds the work.
    #[test]
    fn a_run_that_just_ended_is_offered_back_at_once() {
        let root = temp_dir("just-ended");
        let mut ended = RecoverySession::start(&root, "ended").unwrap();
        ended.save(1, &RecoveryInfo::default(), project(vec![1.0])).unwrap();
        let running = RecoverySession::start(&root, "running").unwrap();
        let dir = ended.dir().to_path_buf();
        let now = now_secs();
        // Still running: the lock is held, so nothing is offered.
        assert!(orphaned_sessions(&root, "mine", now).is_empty());
        drop(ended);
        let found = orphaned_sessions(&root, "mine", now);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert_eq!(found[0].dir, dir);
        drop(running);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The layout is kept beside the copy, comes back with it, and does not
    /// count as a change by itself.
    #[test]
    fn copies_keep_the_layout_apart() {
        let root = temp_dir("layout");
        let mut session = RecoverySession::start(&root, "run").unwrap();
        let mut file = project(vec![1.0, 2.0]);
        let saved = file.clone();
        session.set_baseline(1, saved);
        file.layout = ProjectLayout { active_table: Some(TableId::from("table-1")), ..ProjectLayout::default() };
        assert!(!session.save(1, &RecoveryInfo::default(), file.clone()).unwrap(), "a layout alone is no change");
        file.tables[0].table.set_value(0, 0, stat_data::CellValue::Number(9.0)).unwrap();
        assert!(session.save(1, &RecoveryInfo::default(), file.clone()).unwrap());
        let copy = RecoveredProject { file: session.project_path(1), name: String::new(), original: None, saved_at: 0 };
        let (back, notes) = copy.load().unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(back.layout, file.layout);
        assert_eq!(back.tables[0].table.column(0).unwrap().as_numeric().unwrap(), &[9.0, 2.0]);
        session.forget(1);
        assert!(!session.layout_path(1).exists());
        drop(session);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The Script window's unsaved text is kept, offered back with where it
    /// came from, and removed once it is saved.
    #[test]
    fn script_window_drafts_are_kept() {
        let root = temp_dir("script");
        let mut session = RecoverySession::start(&root, "run").unwrap();
        let draft = ScriptDraft { text: "let t = table();".to_owned(), path: Some(PathBuf::from("/s/clean.rhai")) };
        assert!(session.save_script(Some(&draft)).unwrap());
        assert!(!session.save_script(Some(&draft)).unwrap(), "unchanged: not written again");
        drop(session);
        let found = orphaned_sessions(&root, "mine", now_secs());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].script.as_ref(), Some(&draft));
        assert!(found[0].projects.is_empty());
        found[0].discard().unwrap();
        let mut session = RecoverySession::start(&root, "run-2").unwrap();
        session.save_script(Some(&draft)).unwrap();
        assert!(!session.save_script(None).unwrap());
        assert!(!session.dir().join(SCRIPT_TEXT).exists());
        session.finish().unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn saves_wait_for_a_pause_but_not_for_ever() {
        let mut s = SaveSchedule::default();
        assert!(s.is_idle() && s.next_due(0.0).is_none());
        s.changed(1, 10.0);
        assert!(s.due(11.0, false).is_empty());
        assert_eq!(s.next_due(11.0), Some(1.0));
        // Changes keep coming: each pushes the save back ...
        for t in 1..20 {
            s.changed(1, 10.0 + 1.5 * f64::from(t));
            assert!(s.due(10.0 + 1.5 * f64::from(t), false).is_empty());
        }
        // ... but never more than MAX_WAIT_SECS after the first.
        s.changed(1, 39.0);
        assert_eq!(s.due(40.0, false), vec![1]);
        assert!(s.is_idle());
        // A pause of QUIET_SECS saves; a flush saves at once.
        s.changed(2, 50.0);
        s.changed(3, 51.0);
        assert_eq!(s.due(52.0, false), vec![2]);
        assert_eq!(s.due(52.0, true), vec![3]);
        // Slow writes stretch the pause, within MAX_WAIT_SECS.
        s.wrote_in(0.5);
        assert!((s.quiet() - 5.0).abs() < 1e-12);
        s.wrote_in(60.0);
        assert!((s.quiet() - MAX_WAIT_SECS).abs() < 1e-12);
        s.wrote_in(0.01);
        assert!((s.quiet() - QUIET_SECS).abs() < 1e-12);
        s.changed(4, 0.0);
        s.clear(4);
        assert!(s.is_idle());
    }
}

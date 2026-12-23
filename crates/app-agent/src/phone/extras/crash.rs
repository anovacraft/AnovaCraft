//! Crash reports on the iPhone: a panic inside an engine command is caught
//! (the command fails with an error and the app keeps running) and written
//! as a report to the app's log folder ([`app_model::recovery::log_dir`]),
//! as the desktop writes them; Help lists, shares and deletes them.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use app_model::recovery::{CrashReport, MAX_REPORTS, log_dir, write_crash_report};
use serde_json::{Value, json};

use crate::{AgentError, AgentResult};

thread_local! {
    /// Depth of [`guarded`] calls on this thread: panics inside them are caught.
    static GUARDED: Cell<usize> = const { Cell::new(0) };
}

static HOOK: Once = Once::new();

/// Civil date and time (UTC) of `secs` seconds since 1970:
/// `(year, month, day, hour, minute, second)` (Hinnant's days-to-civil).
fn civil(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let year = yoe + era * 400 + i64::from(month <= 2);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    (year, month, day, u32::try_from(h).unwrap_or(0), u32::try_from(m).unwrap_or(0), u32::try_from(s).unwrap_or(0))
}

fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown error".to_owned())
}

/// Install the hook that writes a report for every panic (once).
fn install() {
    // Tests leave the process's hook (and the log folder) alone.
    if cfg!(test) {
        return;
    }
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let caught = GUARDED.with(|g| g.get() > 0);
            let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let (y, mo, d, h, mi, s) = civil(secs);
            let report = CrashReport {
                message: panic_text(info.payload()),
                location: info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())),
                thread: std::thread::current().name().map(str::to_owned),
                backtrace: std::backtrace::Backtrace::force_capture().to_string(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                when: format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC"),
                caught,
            };
            if let Some(dir) = log_dir() {
                let _ = write_crash_report(&dir, &format!("{y:04}-{mo:02}-{d:02}-{h:02}{mi:02}{s:02}"), &report);
            }
            previous(info);
        }));
    });
}

/// Run `f`, turning a panic into a failed command (and a crash report).
///
/// # Errors
/// As `f`, or a panic inside it.
pub(crate) fn guarded<T>(f: impl FnOnce() -> AgentResult<T>) -> AgentResult<T> {
    install();
    GUARDED.with(|g| g.set(g.get() + 1));
    let result = catch_unwind(AssertUnwindSafe(f));
    GUARDED.with(|g| g.set(g.get().saturating_sub(1)));
    result.unwrap_or_else(|payload| {
        Err(AgentError::Failed(format!(
            "AnovaCraft stopped this step with an internal error ({}). A crash report was saved (Manual ▸ Crash reports).",
            panic_text(payload.as_ref())
        )))
    })
}

/// The report files, newest first.
fn files() -> Vec<std::path::PathBuf> {
    let Some(dir) = log_dir() else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut out: Vec<std::path::PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .collect();
    // Names start with the kind, then the time: sort by the time part.
    let stamp = |p: &std::path::PathBuf| {
        let n = p.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        n.trim_start_matches("analysis-error-").trim_start_matches("crash-").to_owned()
    };
    out.sort_by_key(|p| std::cmp::Reverse(stamp(p)));
    out.truncate(MAX_REPORTS);
    out
}

/// `crash_reports`: each report's file name, path and text.
pub(super) fn list() -> AgentResult<Value> {
    let reports: Vec<Value> = files()
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).unwrap_or_default();
            json!({
                "name": p.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                "path": p.display().to_string(),
                "text": text,
            })
        })
        .collect();
    Ok(json!({ "reports": reports }))
}

/// `remove_crash_reports`: delete the report `name`, or all of them.
pub(super) fn remove(args: &Value) -> AgentResult<Value> {
    let name = args.get("name").and_then(Value::as_str);
    for p in files() {
        let this = p.file_name().is_some_and(|n| Some(n.to_string_lossy().as_ref()) == name);
        if name.is_none() || this {
            std::fs::remove_file(&p)
                .map_err(|e| AgentError::Failed(format!("could not delete {}: {e}", p.display())))?;
        }
    }
    Ok(json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil(0), (1970, 1, 1, 0, 0, 0));
        // 2026-12-21 16:13:52 UTC.
        assert_eq!(civil(1_797_869_632), (2026, 12, 21, 16, 13, 52));
        assert_eq!(civil(951_782_400), (2000, 2, 29, 0, 0, 0));
    }

    #[test]
    fn a_panic_becomes_an_error() {
        let e = guarded(|| -> AgentResult<Value> {
            let v: Vec<usize> = Vec::new();
            Ok(json!(v[3]))
        })
        .unwrap_err();
        assert!(e.to_string().contains("index out of bounds"), "{e}");
        assert_eq!(GUARDED.with(Cell::get), 0);
        assert_eq!(guarded(|| Ok(json!(1))).unwrap(), json!(1));
    }
}

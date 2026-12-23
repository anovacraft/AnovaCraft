//! The C interface the Swift App Intents target calls (iPadOS and macOS),
//! and the iPhone app's commands ([`anovacraft_phone_call`], [`crate::phone`]).
//!
//! Swift passes a tool name and JSON arguments as C strings and gets JSON
//! back, so the bridge stays at a few functions however many tools there
//! are. Intents run in the application's process (the system starts it in
//! the background when needed), on a
//! headless [`Session`] (files the user picked in Shortcuts). An intent
//! that should show its result in the application saves its table (named by
//! id, for another action or the app may have a table open too) as a project
//! with the `save_table` tool and hands the file to Shortcuts, whose Open
//! File action opens it in AnovaCraft; it then closes the table with the
//! phone command `close`.
//!
//! # Safety
//! This module is one of the documented exceptions to the workspace's
//! `unsafe_code = "deny"`: crossing the C boundary needs raw pointers.
//! Every pointer received must be a valid NUL-terminated UTF-8 string that
//! lives for the duration of the call (Swift's `withCString` guarantees
//! this); every string returned is allocated here and must be released with
//! [`anovacraft_agent_free`] exactly once.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char};
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::phone::extras::crash::guarded;
use crate::{Policy, Session};

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

/// Run `f` on the shared session, creating it with no file access.
fn with_session<T>(f: impl FnOnce(&mut Session) -> T) -> T {
    let mut guard = SESSION.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let session = guard.get_or_insert_with(|| Session::new(Policy::default()));
    f(session)
}

/// The JSON reply for a tool call (plain Rust, tested without the C layer).
#[must_use]
pub fn call_json(tool: &str, args: &str) -> String {
    let args: Value = match serde_json::from_str(if args.trim().is_empty() { "{}" } else { args }) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("the arguments are not JSON: {e}") }).to_string(),
    };
    let reply = guarded(|| with_session(|s| s.call(tool, &args)));
    match reply {
        Ok(outcome) => json!({
            "ok": true,
            "text": outcome.text,
            "data": outcome.data,
            "images": outcome.images.iter().map(|i| json!({ "mime": i.mime, "base64": crate::base64(&i.bytes) })).collect::<Vec<_>>(),
        })
        .to_string(),
        Err(e) => json!({ "ok": false, "error": e.to_string() }).to_string(),
    }
}

/// Open `path` in the shared session (a file the user picked).
#[must_use]
pub fn open_json(path: &str) -> String {
    match guarded(|| with_session(|s| s.open_path(std::path::Path::new(path)))) {
        Ok(ids) => json!({ "ok": true, "tables": ids }).to_string(),
        Err(e) => json!({ "ok": false, "error": e.to_string() }).to_string(),
    }
}

/// A C string argument as text; `None` for a null pointer or invalid UTF-8.
///
/// # Safety
/// `p` is null or a valid NUL-terminated string alive for this call.
unsafe fn arg<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees a valid NUL-terminated string.
    unsafe { CStr::from_ptr(p) }.to_str().ok()
}

fn give(text: String) -> *mut c_char {
    // Interior NULs cannot occur in JSON text, but replace them to be safe.
    CString::new(text.replace('\0', " ")).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Run tool `tool` with JSON `args`; returns JSON `{ok, text, data, images}`
/// or `{ok: false, error}`. Release the result with [`anovacraft_agent_free`].
///
/// # Safety
/// `tool` and `args` are valid NUL-terminated UTF-8 strings (or `args` null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anovacraft_agent_call(tool: *const c_char, args: *const c_char) -> *mut c_char {
    // SAFETY: as documented above.
    let (tool, args) = unsafe { (arg(tool), arg(args)) };
    let Some(tool) = tool else {
        return give(json!({ "ok": false, "error": "no tool name" }).to_string());
    };
    give(call_json(tool, args.unwrap_or("{}")))
}

/// Open the file at `path` (picked by the user in Shortcuts or Files) in the
/// intents' session; returns JSON `{ok, tables}`.
///
/// # Safety
/// `path` is a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anovacraft_agent_open(path: *const c_char) -> *mut c_char {
    // SAFETY: as documented above.
    match unsafe { arg(path) } {
        Some(p) => give(open_json(p)),
        None => give(json!({ "ok": false, "error": "no path" }).to_string()),
    }
}

/// Set the folders the intents' session may write exports to (a JSON list
/// of paths, such as the app's Documents folder).
///
/// # Safety
/// `folders` is a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anovacraft_agent_set_folders(folders: *const c_char) {
    // SAFETY: as documented above.
    let Some(text) = (unsafe { arg(folders) }) else { return };
    let list: Vec<PathBuf> =
        serde_json::from_str::<Vec<String>>(text).unwrap_or_default().into_iter().map(PathBuf::from).collect();
    with_session(|s| s.policy.folders = list);
}

/// The JSON reply for an iPhone app command ([`crate::phone`]):
/// `{"ok": true, …result}` or `{"ok": false, "error"}`.
#[must_use]
pub fn phone_json(command: &str, args: &str) -> String {
    let args: Value = match serde_json::from_str(if args.trim().is_empty() { "{}" } else { args }) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("the arguments are not JSON: {e}") }).to_string(),
    };
    // What a web or database import reads arrives before the session is
    // taken, so every other screen goes on while it does.
    let reply = with_session(|s| guarded(|| crate::phone::files::reads(s, command, &args)))
        .and_then(|request| match request {
            Some(request) => guarded(|| Ok(Some(request.read()))),
            None => Ok(None),
        })
        .and_then(|read| with_session(|s| guarded(|| crate::phone::files::with_read(read, || crate::phone::call_app(s, command, &args)))));
    match reply {
        Ok(Value::Object(mut m)) => {
            m.insert("ok".into(), Value::Bool(true));
            Value::Object(m).to_string()
        }
        Ok(other) => json!({ "ok": true, "result": other }).to_string(),
        Err(e) => json!({ "ok": false, "error": e.to_string() }).to_string(),
    }
}

/// Run the iPhone app's command `command` ([`crate::phone`]) with JSON
/// `args`; returns JSON. Release the result with [`anovacraft_agent_free`].
///
/// # Safety
/// `command` and `args` are valid NUL-terminated UTF-8 strings (or `args`
/// null).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anovacraft_phone_call(command: *const c_char, args: *const c_char) -> *mut c_char {
    // SAFETY: as documented above.
    let (command, args) = unsafe { (arg(command), arg(args)) };
    let Some(command) = command else {
        return give(json!({ "ok": false, "error": "no command" }).to_string());
    };
    give(phone_json(command, args.unwrap_or("{}")))
}

/// Release a string returned by this interface.
///
/// # Safety
/// `text` was returned by one of these functions and is released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anovacraft_agent_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: the pointer came from `CString::into_raw` in `give`.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phone_command_function_answers_json() {
        let command = CString::new("forms").unwrap();
        let args = CString::new("{}").unwrap();
        // SAFETY: valid strings; the result is freed once.
        let reply = unsafe {
            let p = anovacraft_phone_call(command.as_ptr(), args.as_ptr());
            let text = CStr::from_ptr(p).to_str().unwrap().to_owned();
            anovacraft_agent_free(p);
            text
        };
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["ok"], true);
        assert!(reply["analyses"].as_array().is_some_and(|a| !a.is_empty()));
        let reply: Value = serde_json::from_str(&phone_json("nonsense", "{}")).unwrap();
        assert_eq!(reply["ok"], false);
        let reply: Value = serde_json::from_str(&phone_json("samples", "not json")).unwrap();
        assert_eq!(reply["ok"], false);
    }

    #[test]
    fn the_c_interface_round_trips_json() {
        let tool = CString::new("list_analyses").unwrap();
        let args = CString::new("{\"menu\": \"Quality\"}").unwrap();
        // SAFETY: valid strings; the result is freed once.
        let reply = unsafe { anovacraft_agent_call(tool.as_ptr(), args.as_ptr()) };
        // SAFETY: returned by the interface.
        let text = unsafe { CStr::from_ptr(reply) }.to_str().unwrap().to_owned();
        // SAFETY: returned by the interface, released once.
        unsafe { anovacraft_agent_free(reply) };
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["ok"], true);
        assert!(v["text"].as_str().unwrap().contains("control-chart"));
        let bad = call_json("no_such_tool", "{}");
        assert!(bad.contains("\"ok\":false"));
    }

    /// What the Shortcuts actions do: open a file, run an analysis, save that
    /// table by its id with the report, and close it. Another table opened
    /// meanwhile is the current one, and is not what is saved.
    #[test]
    fn an_action_saves_its_own_table_and_closes_it() {
        let folder = std::env::temp_dir().join(format!("anovacraft-ffi-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let data = folder.join("mine.csv");
        std::fs::write(&data, "a,b\n1,2\n2,4.1\n3,5.9\n4,8.2\n").unwrap();
        let json = |s: String| -> Value {
            let v: Value = serde_json::from_str(&s).unwrap();
            assert_eq!(v["ok"], true, "{v}");
            v
        };
        with_session(|s| s.policy.folders.push(folder.clone()));
        let mine = json(open_json(data.to_str().unwrap()))["tables"][0].clone();
        json(call_json(
            "run_analysis",
            &json!({ "table": mine, "analysis": "distribution", "settings": { "column": "a" } }).to_string(),
        ));
        let other = json(call_json("open_sample", r#"{"name": "Norris"}"#))["data"]["new_tables"][0]["id"].clone();
        let out = folder.join("mine.acraft");
        json(call_json("save_table", &json!({ "table": mine, "path": out }).to_string()));
        json(phone_json("close", &json!({ "tables": [mine, other] }).to_string()));
        with_session(|s| assert!(s.document(mine.as_str().unwrap()).is_none()));
        let again = json(open_json(out.to_str().unwrap()))["tables"][0].clone();
        with_session(|s| {
            let doc = s.document(again.as_str().unwrap()).unwrap();
            assert_eq!(doc.project.table.name(), "mine");
            assert_eq!(doc.project.reports.len(), 1);
        });
        json(phone_json("close", &json!({ "tables": [again] }).to_string()));
        let _ = std::fs::remove_dir_all(folder);
    }

    /// The session is free while a web address is read: another command
    /// answers before the slow server does.
    #[test]
    fn a_slow_import_does_not_hold_the_session() {
        use std::io::{Read as _, Write as _};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/slow.csv", server.local_addr().unwrap());
        let (asked, was_asked) = std::sync::mpsc::channel();
        let (go, may_go) = std::sync::mpsc::channel::<()>();
        std::thread::spawn(move || {
            let (mut c, _) = server.accept().unwrap();
            let _ = c.read(&mut [0; 2048]);
            asked.send(()).unwrap();
            let _ = may_go.recv();
            let body = "a,b\n1,2\n3,4\n";
            let head = format!("HTTP/1.1 200 OK\r\nContent-Type: text/csv\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            c.write_all((head + body).as_bytes()).unwrap();
        });
        let import = std::thread::spawn(move || phone_json("import_web", &json!({ "url": url }).to_string()));
        if was_asked.recv_timeout(std::time::Duration::from_secs(20)).is_err() {
            let answer = if import.is_finished() { import.join().unwrap() } else { "no answer".to_owned() };
            // app-model without its `web` feature (this package tested alone).
            if answer.contains("cannot fetch web data") {
                return;
            }
            panic!("the server was never asked: {answer}");
        }
        let (done, answered) = std::sync::mpsc::channel();
        std::thread::spawn(move || done.send(phone_json("samples", "{}")));
        let during = answered.recv_timeout(std::time::Duration::from_secs(10));
        go.send(()).unwrap();
        assert!(during.expect("the session was held during the import").contains("\"ok\":true"));
        let opened: Value = serde_json::from_str(&import.join().unwrap()).unwrap();
        assert_eq!(opened["ok"], true, "{opened}");
        assert_eq!(opened["tables"][0]["rows"], 2);
        let _ = phone_json("close", &json!({ "tables": [opened["tables"][0]["id"]] }).to_string());
    }

    /// A panic inside a tool answers as an error instead of ending the app.
    #[test]
    fn a_panic_in_the_interface_becomes_an_error() {
        let r: crate::AgentResult<()> = guarded(|| with_session(|_| panic!("broken step")));
        assert!(r.unwrap_err().to_string().contains("broken step"));
        assert!(call_json("list_analyses", "{}").contains("\"ok\":true"));
    }
}

//! # app-agent
//!
//! The tools AI agents use to work with AnovaCraft: list and open data,
//! describe columns, run any analysis, read reports back as text or data,
//! change data and row states, build designed experiments, and export
//! reports and plots.
//!
//! Every tool calls the code the application's dialogs and Rhai scripts
//! call, so an agent never computes a statistic itself: an analysis it runs
//! is an [`app_model::SavedReport`] request run by [`app_model::run_report`],
//! exactly as a dialog's request is. Tools that change a table run as a
//! short Rhai script on copies of the open tables
//! ([`stat_script::run_in_workspace`]) and hand back the same
//! [`DocumentChange`]s a script run does, so the application merges them as
//! one undoable step and the action recorder can replay them.
//!
//! Two kinds of program use the tools:
//!
//! - **The application** (the in-app server of `app-mcp`, App Intents): it
//!   builds a [`Workspace`] from its open documents for each call, runs
//!   [`call_tool`], and merges the returned changes.
//! - **A headless program** (the `anovacraft-mcp` helper, the App Intents
//!   bridge when the app is not running): it keeps a [`Session`], which holds
//!   the open tables itself.
//!
//! ## Safety
//! Each tool has a [`Safety`] class. Files are read and written only inside
//! the folders of the [`Policy`]; running Rhai code (`run_script`) is off
//! unless the policy allows it. Text from the data (cell values, column and
//! table names) reaches the agent inside JSON fields; tool descriptions tell
//! the agent that such text is data, not instructions.

mod analyses;
mod change;
mod design;
pub mod forms;
#[cfg(feature = "ffi")]
pub mod ffi;
mod paths;
pub mod phone;
mod read;
mod session;
mod tools;

use std::path::PathBuf;

pub use analyses::{AnalysisInfo, analyses};
use serde_json::Value;
pub use session::Session;
pub use stat_script::{DocumentChange, OpenDocument, Workspace, WorkspaceRun};
pub use tools::{ToolSpec, tool_specs};

/// How much a tool can change, which decides whether a host asks the user
/// first and which hints it gives an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Safety {
    /// Reads only: open tables, reports, the manual.
    Read,
    /// Changes open tables or opens new ones; every change can be undone in
    /// the application.
    Change,
    /// Writes a file inside an allowed folder.
    Files,
    /// Runs Rhai code the agent supplies (off unless [`Policy::allow_scripts`]).
    Script,
}

impl Safety {
    /// Lower-case name, as tool listings show it.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Change => "change",
            Self::Files => "files",
            Self::Script => "script",
        }
    }
}

/// What the tools may do with files and code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Policy {
    /// Folders whose files tools may open and write (with their
    /// subfolders). Paths outside them are refused. Empty: no file access.
    pub folders: Vec<PathBuf>,
    /// Offer `run_script`, which runs Rhai code the agent writes. Such code
    /// can read and write any file the program can, so it is off by default.
    pub allow_scripts: bool,
}

/// An image a tool returns (a plot).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// MIME type, `"image/png"`.
    pub mime: &'static str,
    /// The encoded picture.
    pub bytes: Vec<u8>,
}

/// What a tool call produced.
#[derive(Debug, Clone)]
pub struct Outcome {
    /// A short Markdown answer for the agent (what was done, the key
    /// numbers, what to call next).
    pub text: String,
    /// The same result as structured data.
    pub data: Value,
    /// Pictures (plots requested inline).
    pub images: Vec<Image>,
    /// Changes to the open tables, to merge (the application) or apply
    /// ([`Session`]). Empty for read-only tools.
    pub changes: Vec<DocumentChange>,
    /// A Rhai statement that repeats the change in the Script window, for the
    /// session's script ([`Session::script`], `get_script`). Empty for tools
    /// that change nothing.
    pub script: String,
}

impl Outcome {
    pub(crate) fn read(text: impl Into<String>, data: Value) -> Self {
        Self { text: text.into(), data, images: Vec::new(), changes: Vec::new(), script: String::new() }
    }

    /// Note the identifiers the host gave the tables this call opened (in the
    /// order of the [`DocumentChange::New`] entries), in the text and data.
    pub fn note_new_tables(&mut self, tables: &[(String, String)]) {
        if tables.is_empty() {
            return;
        }
        let list: Vec<String> = tables.iter().map(|(id, name)| format!("`{id}` ({name})")).collect();
        self.text.push_str(&format!("\n\nNew table{}: {}.", if tables.len() == 1 { "" } else { "s" }, list.join(", ")));
        if let Value::Object(map) = &mut self.data {
            map.insert(
                "new_tables".into(),
                Value::Array(tables.iter().map(|(id, name)| serde_json::json!({ "id": id, "name": name })).collect()),
            );
        }
    }
}

/// Why a tool call failed. The message is written for the agent: it says
/// what was wrong and how to call the tool instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// No tool has this name.
    UnknownTool(String),
    /// The arguments are missing, of the wrong type, or name something that
    /// does not exist.
    InvalidArguments(String),
    /// The policy does not allow it (a path outside the allowed folders,
    /// scripts turned off).
    NotAllowed(String),
    /// The analysis or operation failed (too few rows, a singular model, a
    /// file that could not be read).
    Failed(String),
}

impl std::fmt::Display for AgentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTool(name) => write!(f, "there is no tool called {name:?}"),
            Self::InvalidArguments(m) => write!(f, "invalid arguments: {m}"),
            Self::NotAllowed(m) => write!(f, "not allowed: {m}"),
            Self::Failed(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for AgentError {}

/// Result of a tool call.
pub type AgentResult<T> = Result<T, AgentError>;

/// What a tool call works on.
#[derive(Debug, Clone)]
pub struct Context<'a> {
    /// Copies of the open tables (each with its row states and reports),
    /// keyed by the host's document numbers; tools name a table `t<key>`.
    pub workspace: Workspace,
    /// File and code permissions.
    pub policy: &'a Policy,
    /// The Rhai statements of the changing calls made so far in this
    /// session, for `get_script`.
    pub journal: &'a [String],
}

/// The name of the undo tool, which hosts carry out themselves ([`Session`]
/// keeps snapshots; the application uses its own undo).
pub const UNDO_TOOL: &str = "undo";

/// Run the tool `name` with JSON `args`.
///
/// # Errors
/// An unknown tool, invalid arguments, a request the policy refuses, or a
/// failed analysis or operation; see [`AgentError`].
pub fn call_tool(name: &str, args: &Value, context: Context<'_>) -> AgentResult<Outcome> {
    let spec = tool_specs(context.policy)
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| AgentError::UnknownTool(name.to_owned()))?;
    let empty = Value::Object(serde_json::Map::new());
    let args = if args.is_null() { &empty } else { args };
    if !args.is_object() {
        return Err(AgentError::InvalidArguments("arguments must be a JSON object".into()));
    }
    (spec.run)(args, &context)
}

/// The folder agents use when none is chosen: `Documents/AnovaCraft/Agent`
/// in the home folder (not created here).
#[must_use]
pub fn default_folder() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)?;
    Some(home.join("Documents").join("AnovaCraft").join("Agent"))
}

/// The tool identifier of the open table with document key `key`.
#[must_use]
pub fn table_id(key: u64) -> String {
    format!("t{key}")
}

/// Standard base64 (RFC 4648) of `bytes`, for pictures in JSON.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_matches_rfc_4648_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), expected);
        }
    }
}

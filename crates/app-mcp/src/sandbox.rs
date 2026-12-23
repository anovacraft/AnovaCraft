//! The tools for AI agents inside the Mac App Store build, where an
//! assistant starts the application itself as `AnovaCraft mcp` (the build
//! carries no separate `anovacraft-mcp` program).
//!
//! Every program in a Mac App Store app runs in Apple's App Sandbox, and a
//! sandboxed program may only open folders
//! the person picked in the system's file picker. A path typed in an
//! assistant's configuration (`--folder`) does not count. So the sandboxed
//! helper does not serve tools itself; it hands the work to the application:
//!
//! 1. It writes a [`FolderRequest`] (the folders it was given, if any, and
//!    whether `--allow-scripts` was given) into
//!    the folder the helper and the application share (the App Group
//!    container, [`group_dir`]).
//! 2. If the application's server is not answering, it starts the
//!    application in the background ([`launch_app`]). The application reads
//!    the request, starts its server for this run, and asks the person once
//!    for each folder it has not been allowed yet (the picker opens on that
//!    folder; the choice is remembered from then on).
//! 3. It relays standard input and output to the application's server
//!    ([`crate::run_bridge`]), found through the discovery file the
//!    application writes into the shared folder.
//!
//! Outside the sandbox (the direct-download Mac app, Windows, Linux) none of
//! this applies: the helper serves the tools itself on the folders given.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::Discovery;

/// The application's bundle identifier (iPad and Mac App Store builds).
pub const APP_BUNDLE_ID: &str = "com.anovacraft.ipad";

/// The App Group (after the team prefix) the application and its helper
/// share in the Mac App Store build.
pub const APP_GROUP_SUFFIX: &str = "com.anovacraft.agents";

/// The request file in the shared folder.
const REQUEST_FILE: &str = "agent-folder-request.json";

/// How long the helper waits for the application's server to answer after
/// starting it.
const LAUNCH_WAIT: Duration = Duration::from_secs(45);

/// `true` when this process runs in the App Sandbox (macOS sets
/// `APP_SANDBOX_CONTAINER_ID` for sandboxed processes).
#[must_use]
pub fn sandboxed() -> bool {
    std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some()
}

/// The person's real home folder: inside the sandbox `HOME` points into the
/// program's container (`~/Library/Containers/<id>/Data`).
fn real_home() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let text = home.to_string_lossy().into_owned();
    match text.find("/Library/Containers/") {
        Some(at) => Some(PathBuf::from(&text[..at])),
        None => Some(home),
    }
}

/// The folder the application and its helper share: the App Group
/// container `~/Library/Group Containers/<TEAM>.com.anovacraft.agents`.
///
/// The team-prefixed group name is built into the Mac App Store build
/// (`ANOVACRAFT_APP_GROUP` at compile time, set by
/// `scripts/archive-macos-app.sh`), so it is never written in the sources.
/// Other builds have none, and look for the folder instead
/// ([`find_group_dirs`]). `ANOVACRAFT_AGENT_GROUP_DIR` overrides it (tests).
#[must_use]
pub fn group_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("ANOVACRAFT_AGENT_GROUP_DIR") {
        return Some(PathBuf::from(dir));
    }
    let group = option_env!("ANOVACRAFT_APP_GROUP")?;
    if !cfg!(target_os = "macos") || group.is_empty() {
        return None;
    }
    Some(real_home()?.join("Library/Group Containers").join(group))
}

/// Shared folders of App Store builds on this computer, for programs
/// outside the sandbox (which may list the Group Containers folder).
#[must_use]
pub fn find_group_dirs() -> Vec<PathBuf> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let Some(root) = real_home().map(|h| h.join("Library/Group Containers")) else { return Vec::new() };
    let suffix = format!(".{APP_GROUP_SUFFIX}");
    std::fs::read_dir(root)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(&suffix)))
                .collect()
        })
        .unwrap_or_default()
}

/// What the sandboxed helper asks of the application.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderRequest {
    /// Folders the assistant's configuration names (`--folder`).
    pub folders: Vec<PathBuf>,
    /// The configuration asks for `run_script` (`--allow-scripts`); the
    /// application asks the person once.
    pub allow_scripts: bool,
    /// The helper's process id.
    pub pid: u32,
}

impl FolderRequest {
    /// The request file in `dir`.
    #[must_use]
    pub fn path_in(dir: &Path) -> PathBuf {
        dir.join(REQUEST_FILE)
    }

    /// Write the request into `dir`.
    ///
    /// # Errors
    /// The folder or file cannot be written.
    pub fn write_to(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let folders: Vec<String> = self.folders.iter().map(|f| f.display().to_string()).collect();
        std::fs::write(Self::path_in(dir), json!({ "folders": folders, "allow_scripts": self.allow_scripts, "pid": self.pid }).to_string())
    }

    /// Read and remove the request in `dir`, if there is one.
    #[must_use]
    pub fn take_from(dir: &Path) -> Option<Self> {
        let path = Self::path_in(dir);
        let text = std::fs::read_to_string(&path).ok()?;
        let _ = std::fs::remove_file(&path);
        let v: Value = serde_json::from_str(&text).ok()?;
        Some(Self {
            folders: v["folders"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_str).map(PathBuf::from).collect())
                .unwrap_or_default(),
            allow_scripts: v["allow_scripts"].as_bool().unwrap_or(false),
            pid: v["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).unwrap_or(0),
        })
    }
}

/// The folders of `requested` the application has not been allowed to use
/// yet (`allowed`), each once, in order. A folder inside an allowed one
/// counts as allowed.
#[must_use]
pub fn folders_to_ask(requested: &[PathBuf], allowed: &[PathBuf]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for folder in requested {
        if folder.as_os_str().is_empty() || allowed.iter().any(|a| folder.starts_with(a)) || out.contains(folder) {
            continue;
        }
        out.push(folder.clone());
    }
    out
}

/// Start the application in the background (behind other windows, not
/// activated), through Launch Services.
///
/// # Errors
/// `open` could not be run or failed.
pub fn launch_app() -> std::io::Result<()> {
    let status = std::process::Command::new("/usr/bin/open").args(["-g", "-b", APP_BUNDLE_ID]).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("open -b {APP_BUNDLE_ID} failed ({status})")))
    }
}

/// The port of a `http://127.0.0.1:<port>/…` URL.
fn port_of(url: &str) -> Option<u16> {
    let rest = url.split_once("://")?.1;
    let host = rest.split('/').next()?;
    host.rsplit_once(':')?.1.parse().ok()
}

/// The application's server, if its discovery file names one that accepts
/// connections.
async fn answering() -> Option<Discovery> {
    let found = Discovery::read()?;
    let port = port_of(&found.url)?;
    tokio::time::timeout(Duration::from_secs(2), tokio::net::TcpStream::connect(("127.0.0.1", port)))
        .await
        .ok()?
        .ok()?;
    Some(found)
}

/// The sandboxed helper: ask the application for `folders` (and for
/// scripts, with `allow_scripts`), start it when
/// its server is not answering, then relay standard input and output to it.
///
/// # Errors
/// The shared folder is missing (a build without the App Group), the
/// application could not be started, or it did not answer in time.
pub async fn relay_to_app(folders: Vec<PathBuf>, allow_scripts: bool) -> Result<(), crate::ServeError> {
    let dir = group_dir().ok_or("this build has no folder shared with AnovaCraft; use `anovacraft-mcp connect`")?;
    FolderRequest { folders, allow_scripts, pid: std::process::id() }.write_to(&dir)?;
    let found = match answering().await {
        Some(found) => found,
        None => {
            launch_app()?;
            let start = Instant::now();
            loop {
                if let Some(found) = answering().await {
                    break found;
                }
                if start.elapsed() > LAUNCH_WAIT {
                    return Err("AnovaCraft did not start its server for AI agents in time".into());
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
        }
    };
    crate::run_bridge(&found.url, &found.token).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_round_trip_and_are_taken_once() {
        let dir = std::env::temp_dir().join(format!("anovacraft-group-{}", std::process::id()));
        let request = FolderRequest { folders: vec!["/Users/a/Data".into(), "/Volumes/X".into()], allow_scripts: true, pid: 42 };
        request.write_to(&dir).unwrap();
        assert_eq!(FolderRequest::take_from(&dir), Some(request));
        assert_eq!(FolderRequest::take_from(&dir), None, "the request is removed once read");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_folders_not_yet_allowed_are_asked_for() {
        let allowed = vec![PathBuf::from("/Users/a/Data")];
        let requested: Vec<PathBuf> = ["/Users/a/Data", "/Users/a/Data/2024", "/Users/a/Other", "/Users/a/Other", ""]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(folders_to_ask(&requested, &allowed), [PathBuf::from("/Users/a/Other")]);
    }

    #[test]
    fn ports_and_homes_are_read() {
        assert_eq!(port_of("http://127.0.0.1:47821/mcp"), Some(47821));
        assert_eq!(port_of("nonsense"), None);
    }
}

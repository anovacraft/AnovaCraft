//! The discovery file: while the application's server runs, it writes its
//! URL and token next to the settings file (readable by the user only), so
//! `anovacraft-mcp connect` can find it without being configured. The Mac
//! App Store build writes it into the folder it shares with its sandboxed
//! helper instead ([`crate::sandbox::group_dir`]).

use std::path::PathBuf;

use serde_json::{Value, json};

/// Where the application's server can be reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    /// The endpoint URL.
    pub url: String,
    /// The bearer token.
    pub token: String,
    /// The application's process id.
    pub pid: u32,
}

const FILE: &str = "agent-server.json";

/// The discovery file of this computer's application: in the shared folder
/// for a sandboxed Mac App Store build, else beside the settings.
#[must_use]
pub fn discovery_path() -> Option<PathBuf> {
    if crate::sandbox::sandboxed() {
        if let Some(dir) = crate::sandbox::group_dir() {
            return Some(dir.join(FILE));
        }
    }
    app_model::settings::settings_path().map(|p| p.with_file_name(FILE))
}

/// Where a sandboxed (App Store) build of the application writes it, seen
/// from outside the sandbox.
fn sandboxed_path() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let settings = app_model::settings::settings_path_for("macos", |k| {
        (k == "HOME").then(|| home.join("Library/Containers/com.anovacraft.ipad/Data"))
    })?;
    Some(settings.with_file_name(FILE))
}

impl Discovery {
    /// Write the file (owner-only on Unix).
    ///
    /// # Errors
    /// The folder or file cannot be written.
    pub fn write(&self) -> std::io::Result<()> {
        let path = discovery_path()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no configuration folder"))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = json!({ "url": self.url, "token": self.token, "pid": self.pid }).to_string();
        #[cfg(unix)]
        {
            use std::io::Write as _;
            use std::os::unix::fs::OpenOptionsExt as _;
            let mut file =
                std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path)?;
            file.write_all(text.as_bytes())
        }
        #[cfg(not(unix))]
        {
            std::fs::write(&path, text)
        }
    }

    /// Remove the file (the server stopped).
    pub fn remove() {
        if let Some(path) = discovery_path() {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Read the file, from the direct-download build's folder or the App
    /// Store build's container.
    #[must_use]
    pub fn read() -> Option<Self> {
        let shared = crate::sandbox::group_dir()
            .into_iter()
            .chain(crate::sandbox::find_group_dirs())
            .map(|d| d.join(FILE));
        [discovery_path(), sandboxed_path()].into_iter().flatten().chain(shared).find_map(|p| {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
            Some(Self {
                url: v["url"].as_str()?.to_owned(),
                token: v["token"].as_str()?.to_owned(),
                pid: v["pid"].as_u64().and_then(|p| u32::try_from(p).ok()).unwrap_or(0),
            })
        })
    }
}

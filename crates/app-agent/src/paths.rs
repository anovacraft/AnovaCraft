//! Keeping file access inside the folders the user allowed.

use std::path::{Component, Path, PathBuf};

use crate::{AgentError, AgentResult, Policy};

/// `path` with `.` and `..` resolved lexically (no file system access), so a
/// path to a file that does not exist yet can be checked too.
fn normalized(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The real location of `path`: symbolic links in its existing part
/// followed, the rest (a file to be written) appended.
fn resolved(path: &Path) -> PathBuf {
    let path = normalized(path);
    let mut existing = path.clone();
    let mut rest = Vec::new();
    while !existing.exists() {
        match (existing.file_name().map(std::ffi::OsStr::to_os_string), existing.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                existing = parent.to_path_buf();
            }
            _ => return path,
        }
    }
    let mut real = std::fs::canonicalize(&existing).unwrap_or(existing);
    for name in rest.into_iter().rev() {
        real.push(name);
    }
    real
}

/// The real location of an allowed folder. A relative one is taken from the
/// working directory; an empty path is no folder at all (as an empty prefix
/// it would allow every file).
fn root(folder: &Path) -> Option<PathBuf> {
    if folder.as_os_str().is_empty() {
        return None;
    }
    Some(resolved(&std::path::absolute(folder).ok()?)).filter(|r| r.is_absolute())
}

/// The list of allowed folders, for messages.
pub(crate) fn folder_list(policy: &Policy) -> String {
    if policy.folders.is_empty() {
        return "no folders are allowed (the user can add folders in AnovaCraft ▸ Settings ▸ AI agents, or start the \
                helper with --folder)"
            .to_owned();
    }
    let list: Vec<String> = policy.folders.iter().map(|f| format!("{:?}", f.display().to_string())).collect();
    format!("the allowed folders are {}", list.join(", "))
}

/// `path` (absolute, or relative to the first allowed folder) as an
/// absolute path inside an allowed folder.
///
/// # Errors
/// The path is outside every allowed folder, or no folder is allowed.
pub(crate) fn allowed(policy: &Policy, path: &str) -> AgentResult<PathBuf> {
    let path = path.trim();
    if path.is_empty() {
        return Err(AgentError::InvalidArguments("`path` is empty".into()));
    }
    let given = Path::new(path);
    let full = if given.is_absolute() {
        given.to_path_buf()
    } else {
        match policy.folders.iter().find_map(|f| root(f)) {
            Some(first) => first.join(given),
            None => return Err(AgentError::NotAllowed(folder_list(policy))),
        }
    };
    let real = resolved(&full);
    let inside = policy.folders.iter().filter_map(|f| root(f)).any(|folder| real.starts_with(folder));
    if inside {
        Ok(real)
    } else {
        Err(AgentError::NotAllowed(format!(
            "{path:?} is outside the folders the user allowed; {}",
            folder_list(policy)
        )))
    }
}

/// A fresh file name in the system's temporary folder with extension `ext`.
pub(crate) fn temporary(ext: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("anovacraft-agent-{}-{n}.{ext}", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_must_stay_inside_the_allowed_folders() {
        let dir = std::env::temp_dir().join(format!("anovacraft-agent-paths-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("inner")).unwrap();
        let policy = Policy { folders: vec![dir.clone()], allow_scripts: false };
        assert!(allowed(&policy, dir.join("inner/new.csv").to_str().unwrap()).is_ok());
        assert!(allowed(&policy, "relative.csv").unwrap().starts_with(resolved(&dir)));
        let escape = dir.join("inner/../../escape.csv");
        assert!(matches!(allowed(&policy, escape.to_str().unwrap()), Err(AgentError::NotAllowed(_))));
        assert!(matches!(allowed(&policy, "/etc/passwd"), Err(AgentError::NotAllowed(_))));
        // A link inside the folder that points out of it does not lead out.
        #[cfg(unix)]
        {
            let outside = std::env::temp_dir().join(format!("anovacraft-agent-outside-{}", std::process::id()));
            std::fs::create_dir_all(&outside).unwrap();
            std::os::unix::fs::symlink(&outside, dir.join("link")).unwrap();
            let through = dir.join("link/escape.csv");
            assert!(matches!(allowed(&policy, through.to_str().unwrap()), Err(AgentError::NotAllowed(_))));
            std::fs::remove_dir_all(&outside).unwrap();
        }
        // A folder given relative to the working directory allows that folder
        // only, and an empty one allows nothing.
        for (folder, inside) in [(".", true), ("./", true), ("src", false), ("..", true), ("", false)] {
            let policy = Policy { folders: vec![folder.into()], allow_scripts: false };
            assert!(matches!(allowed(&policy, "/etc/passwd"), Err(AgentError::NotAllowed(_))), "{folder:?}");
            let here = std::env::current_dir().unwrap().join("Cargo.toml");
            assert_eq!(allowed(&policy, here.to_str().unwrap()).is_ok(), inside, "{folder:?}");
        }
        let none = Policy::default();
        assert!(matches!(allowed(&none, "x.csv"), Err(AgentError::NotAllowed(_))));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

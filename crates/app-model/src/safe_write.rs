//! Writing files so that a failure part way (a full disk, a crash, a power
//! cut) leaves what the file held before.

use std::fs::{File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Write `bytes` to `path`, replacing what it held only once they are all
/// on the disk: they go to a new file beside it, which then takes its name.
/// The file keeps its permissions, and a link keeps pointing to it.
///
/// Where a file beside it cannot be made (an app allowed only the file the
/// user picked, a folder without write access) or cannot take its name, the
/// file is written in place.
///
/// # Errors
/// The bytes could not be written. Unless the file had to be written in
/// place, it is as it was.
pub fn write_file(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    write(path.as_ref(), bytes.as_ref(), false)
}

/// [`write_file`] for a file only its owner may read (mode 0600 on Unix).
///
/// # Errors
/// As [`write_file`].
pub fn write_private_file(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    write(path.as_ref(), bytes.as_ref(), true)
}

fn write(path: &Path, bytes: &[u8], private: bool) -> io::Result<()> {
    // The file a link leads to is replaced, not the link.
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let old = std::fs::metadata(&target).ok();
    let in_place = || -> io::Result<()> {
        let mut file = options(private).create(true).truncate(true).open(&target)?;
        restrict(&file, private)?;
        file.write_all(bytes)?;
        file.sync_all()
    };
    let Some(old) = old else { return write_new(&target, bytes, private, in_place) };
    // A device or pipe has nothing to keep; a file with several names keeps them.
    if !old.is_file() || several_names(&old) {
        return in_place();
    }
    // Only a file that may be written to is replaced.
    OpenOptions::new().write(true).open(&target)?;
    let (beside, file) = match create_beside(&target, true) {
        Ok(made) => made,
        Err(e) if not_allowed(&e) => return in_place(),
        Err(e) => return Err(e),
    };
    if !keep_owner(&file, &old) {
        drop(file);
        std::fs::remove_file(&beside).ok();
        return in_place();
    }
    let permissions = (!private).then(|| old.permissions());
    finish(&beside, file, &target, bytes, permissions, in_place)
}

/// Write a file that does not exist yet.
fn write_new(target: &Path, bytes: &[u8], private: bool, in_place: impl Fn() -> io::Result<()>) -> io::Result<()> {
    match create_beside(target, private) {
        Ok((beside, file)) => finish(&beside, file, target, bytes, None, in_place),
        Err(e) if not_allowed(&e) => in_place(),
        Err(e) => Err(e),
    }
}

/// Fill `file` at `beside`, then give it the name `target`.
fn finish(
    beside: &Path,
    file: File,
    target: &Path,
    bytes: &[u8],
    permissions: Option<std::fs::Permissions>,
    in_place: impl Fn() -> io::Result<()>,
) -> io::Result<()> {
    if let Err(e) = fill(file, bytes, permissions) {
        std::fs::remove_file(beside).ok();
        return Err(e);
    }
    if std::fs::rename(beside, target).is_err() {
        // The whole copy goes only once the file itself is whole.
        in_place()?;
        std::fs::remove_file(beside).ok();
    }
    Ok(())
}

/// Whether `e` means that no file may be made there, rather than that
/// writing failed (a full disk).
fn not_allowed(e: &io::Error) -> bool {
    use io::ErrorKind::{InvalidInput, NotFound, PermissionDenied, ReadOnlyFilesystem, Unsupported};
    matches!(e.kind(), PermissionDenied | ReadOnlyFilesystem | NotFound | Unsupported | InvalidInput)
}

/// Whether other names (hard links) lead to the file too.
fn several_names(old: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        old.nlink() > 1
    }
    #[cfg(not(unix))]
    {
        let _ = old;
        false
    }
}

/// Give `file` the owner and group of `old`. Returns whether it has them.
fn keep_owner(file: &File, old: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt as _, fchown};
        let Ok(new) = file.metadata() else { return false };
        (new.uid() == old.uid() || fchown(file, Some(old.uid()), None).is_ok())
            && (new.gid() == old.gid() || fchown(file, None, Some(old.gid())).is_ok())
    }
    #[cfg(not(unix))]
    {
        let _ = (file, old);
        true
    }
}

fn fill(mut file: File, bytes: &[u8], permissions: Option<std::fs::Permissions>) -> io::Result<()> {
    file.write_all(bytes)?;
    if let Some(p) = permissions {
        // Some shared folders keep no permissions; the contents matter more.
        file.set_permissions(p).ok();
    }
    file.sync_all()
}

fn options(private: bool) -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    options
}

/// Take reading by others away from a file that already existed.
fn restrict(file: &File, private: bool) -> io::Result<()> {
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::PermissionsExt as _;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    let _ = (file, private);
    Ok(())
}

/// Make a file in `target`'s folder under a name that nothing uses.
fn create_beside(target: &Path, private: bool) -> io::Result<(PathBuf, File)> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let n = WRITES.fetch_add(1, Ordering::Relaxed);
    let beside = target.with_file_name(format!(".anovacraft-{}-{n}.partial", std::process::id()));
    let file = options(private).create_new(true).open(&beside)?;
    Ok((beside, file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("anovacraft-safe-write-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_file_is_made_and_replaced_leaving_nothing_else() {
        let dir = folder("replace");
        let path = dir.join("a.csv");
        write_file(&path, "one").unwrap();
        write_file(&path, "two").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        assert!(write_file(dir.join("missing").join("a.csv"), "x").is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The bytes land in another file first: a reader holding the old one
    /// open still sees all of it.
    #[cfg(unix)]
    #[test]
    fn the_old_contents_are_never_cut_short() {
        use std::io::Read as _;
        use std::os::unix::fs::PermissionsExt as _;
        let dir = folder("whole");
        let path = dir.join("a.acraft");
        std::fs::write(&path, "the old project").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
        let link = dir.join("link.acraft");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        let mut open = File::open(&path).unwrap();
        write_file(&link, "new").unwrap();
        let mut old = String::new();
        open.read_to_string(&mut old).unwrap();
        assert_eq!(old, "the old project");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn private_files_are_for_their_owner_only() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = folder("private");
        let path = dir.join("settings.json");
        std::fs::write(&path, "{}").unwrap();
        write_private_file(&path, "{\"a\":1}").unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Every name of a file with several leads to the new contents, and one
    /// that may not be written to is left as it was.
    #[cfg(unix)]
    #[test]
    fn links_are_kept_and_protected_files_refused() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = folder("links");
        let (a, b) = (dir.join("a.csv"), dir.join("b.csv"));
        std::fs::write(&a, "old").unwrap();
        std::fs::hard_link(&a, &b).unwrap();
        write_file(&a, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "new");
        let shut = dir.join("shut.csv");
        std::fs::write(&shut, "old").unwrap();
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o444)).unwrap();
        // The administrator may write to it all the same.
        if OpenOptions::new().write(true).open(&shut).is_err() {
            assert!(write_file(&shut, "new").is_err());
            assert_eq!(std::fs::read_to_string(&shut).unwrap(), "old");
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}

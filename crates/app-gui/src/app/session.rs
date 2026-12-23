//! What the iPad version keeps between runs so it comes back as it was:
//! iPadOS ends an app in the background whenever it needs the memory, and
//! the person expects to find their projects open again.
//!
//! - **Open projects** (`open-projects.txt` beside the settings): the files
//!   of the projects open now, one path per line, reopened at launch.
//!   Unsaved changes come back from the recovery copies instead
//!   ([`super::recovery`]), which the iPad version restores without asking.
//! - **Bookmarks** (`bookmarks.tsv`): the system's bookmark for each file
//!   opened outside the app's own folder (iCloud Drive, another app's
//!   folder), which is what lets a later run open it again; one line per
//!   file, the bookmark in hexadecimal, a tab, then the path.

use std::path::{Path, PathBuf};

/// The file listing the open projects.
pub(crate) fn open_projects_file() -> Option<PathBuf> {
    Some(app_model::settings::settings_path()?.parent()?.join("open-projects.txt"))
}

/// The file keeping bookmarks of files outside the app's folder.
pub(crate) fn bookmarks_file() -> Option<PathBuf> {
    Some(app_model::settings::settings_path()?.parent()?.join("bookmarks.tsv"))
}

/// The paths listed in `text`, one per line (blank lines skipped).
pub(crate) fn parse_paths(text: &str) -> Vec<PathBuf> {
    text.lines().map(str::trim_end).filter(|l| !l.is_empty()).map(PathBuf::from).collect()
}

/// `paths`, one per line.
pub(crate) fn format_paths(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| format!("{}\n", p.display())).collect()
}

/// The bookmarks listed in `text` (lines that do not parse are skipped).
pub(crate) fn parse_bookmarks(text: &str) -> Vec<(PathBuf, Vec<u8>)> {
    text.lines()
        .filter_map(|line| {
            let (hex, path) = line.split_once('\t')?;
            let bytes = (0..hex.len())
                .step_by(2)
                .map(|i| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()))
                .collect::<Option<Vec<u8>>>()?;
            (!bytes.is_empty() && !path.is_empty()).then(|| (PathBuf::from(path), bytes))
        })
        .collect()
}

/// `bookmarks`, one per line.
pub(crate) fn format_bookmarks(bookmarks: &[(PathBuf, Vec<u8>)]) -> String {
    bookmarks
        .iter()
        .map(|(path, bytes)| {
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            format!("{hex}\t{}\n", path.display())
        })
        .collect()
}

/// `bookmarks` with `path`'s bookmark set to `bytes` (replacing any older
/// one), newest last, keeping at most `limit`.
pub(crate) fn with_bookmark(
    mut bookmarks: Vec<(PathBuf, Vec<u8>)>,
    path: &Path,
    bytes: Vec<u8>,
    limit: usize,
) -> Vec<(PathBuf, Vec<u8>)> {
    bookmarks.retain(|(p, _)| p != path);
    bookmarks.push((path.to_path_buf(), bytes));
    let excess = bookmarks.len().saturating_sub(limit);
    bookmarks.drain(..excess);
    bookmarks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_round_trip() {
        let paths = vec![PathBuf::from("/a/Trial one.acraft"), PathBuf::from("/b/c.acraft")];
        assert_eq!(parse_paths(&format_paths(&paths)), paths);
        assert_eq!(parse_paths("\n/x.acraft\n\n"), vec![PathBuf::from("/x.acraft")]);
    }

    #[test]
    fn bookmarks_round_trip_and_skip_damage() {
        let marks = vec![(PathBuf::from("/a b/c.csv"), vec![0, 1, 254, 255]), (PathBuf::from("/d.acraft"), vec![7])];
        assert_eq!(parse_bookmarks(&format_bookmarks(&marks)), marks);
        // Odd or non-hex digits, no tab, or nothing on a side: skipped.
        assert!(parse_bookmarks("0g\t/x\nabc\t/y\n00/z\n\t/w\n00\t\n").is_empty());
    }

    #[test]
    fn a_new_bookmark_replaces_the_old_and_the_oldest_go() {
        let marks = vec![(PathBuf::from("/a"), vec![1]), (PathBuf::from("/b"), vec![2])];
        let marks = with_bookmark(marks, Path::new("/a"), vec![3], 2);
        assert_eq!(marks, vec![(PathBuf::from("/b"), vec![2]), (PathBuf::from("/a"), vec![3])]);
        let marks = with_bookmark(marks, Path::new("/c"), vec![4], 2);
        assert_eq!(marks, vec![(PathBuf::from("/a"), vec![3]), (PathBuf::from("/c"), vec![4])]);
    }
}

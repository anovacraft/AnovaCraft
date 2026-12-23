//! Stand-ins for the native file dialogs and system clipboard on iPadOS,
//! where `rfd` and `arboard` do not build.
//!
//! Saving writes to the app's Documents folder, which the Files app shows
//! as On My iPad ▸ AnovaCraft, under the suggested name (with a number added
//! rather than replacing an existing file); exports then offer a copy
//! elsewhere ([`crate::ios_documents`]). A folder pick is the Documents
//! folder itself. Opening goes through the system's document picker
//! ([`crate::ios_documents::pick_files_to_open`]), so the dialog's own picks
//! answer "cancelled".

use std::path::PathBuf;

/// The app's Documents folder (`$HOME/Documents` inside its sandbox).
pub fn documents_folder() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(|h| PathBuf::from(h).join("Documents"))
}

/// `name` in `folder`, or `name 2`, `name 3`, … when that file exists.
pub fn unused_path(folder: &std::path::Path, name: &str) -> PathBuf {
    let first = folder.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, Some(extension)),
        _ => (name, None),
    };
    (2..)
        .map(|n| {
            folder.join(match extension {
                Some(e) => format!("{stem} {n}.{e}"),
                None => format!("{stem} {n}"),
            })
        })
        .find(|p| !p.exists())
        .expect("some numbered name is free")
}

/// The file-dialog subset of `rfd` the app uses.
pub mod rfd {
    use std::path::{Path, PathBuf};

    /// A file dialog answered without showing anything (see the module notes).
    #[derive(Default)]
    pub struct FileDialog {
        file_name: Option<String>,
    }

    impl FileDialog {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn set_title(self, _: &str) -> Self {
            self
        }
        pub fn add_filter(self, _: &str, _: &[&str]) -> Self {
            self
        }
        pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
            self.file_name = Some(name.into());
            self
        }
        pub fn set_directory(self, _: impl AsRef<Path>) -> Self {
            self
        }
        /// A single file of a given kind (a script, a template) is picked
        /// with the document picker instead (`ios_documents::pick_one`):
        /// cancelled.
        pub fn pick_file(self) -> Option<PathBuf> {
            None
        }
        /// Opening goes through the document picker instead: cancelled.
        pub fn pick_files(self) -> Option<Vec<PathBuf>> {
            None
        }
        /// The Documents folder.
        pub fn pick_folder(self) -> Option<PathBuf> {
            super::documents_folder()
        }
        /// The suggested name in the Documents folder, numbered if taken.
        pub fn save_file(self) -> Option<PathBuf> {
            let folder = super::documents_folder()?;
            std::fs::create_dir_all(&folder).ok()?;
            Some(super::unused_path(&folder, self.file_name.as_deref().unwrap_or("Untitled")))
        }
    }
}

/// The clipboard-reading subset of `arboard`. egui's own copy and paste
/// work within the app; reading other apps' text is not wired up yet.
pub mod arboard {
    /// Why the clipboard could not be read.
    #[derive(Debug)]
    pub struct Error;

    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("the iPad version cannot read the system clipboard yet")
        }
    }

    /// A clipboard that cannot be opened.
    pub struct Clipboard;

    impl Clipboard {
        pub fn new() -> Result<Self, Error> {
            Err(Error)
        }
        pub fn get_text(&mut self) -> Result<String, Error> {
            Err(Error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::unused_path;

    #[test]
    fn numbers_a_name_that_is_taken() {
        let dir = std::env::temp_dir().join(format!("anovacraft-ios-shims-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(unused_path(&dir, "Data.csv"), dir.join("Data.csv"));
        std::fs::write(dir.join("Data.csv"), "").unwrap();
        assert_eq!(unused_path(&dir, "Data.csv"), dir.join("Data 2.csv"));
        std::fs::write(dir.join("Data 2.csv"), "").unwrap();
        assert_eq!(unused_path(&dir, "Data.csv"), dir.join("Data 3.csv"));
        std::fs::write(dir.join("Notes"), "").unwrap();
        assert_eq!(unused_path(&dir, "Notes"), dir.join("Notes 2"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

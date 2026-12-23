//! Embeds the two user manuals' Markdown sources for Help ▸ Ask the manual
//! (`manual_search`): writes `manual_sources.rs` to `OUT_DIR`, a table of
//! every `.md` file under `docs/guide/src` and `docs/manual/src` (and the
//! iPhone app's books, `docs/iphone-guide/src` and `docs/iphone-manual/src`,
//! plus
//! `docs/formulas.md` and `docs/scripting.md`, which the manual includes),
//! each with its contents by `include_str!`. Pictures are left out. The
//! passages are split and indexed when the search is first used, so this
//! script only lists files.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn collect(root: &Path, rel: &str, out: &mut Vec<String>) {
    let full = root.join(rel);
    if full.is_dir() {
        let Ok(entries) = std::fs::read_dir(&full) else { return };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                collect(root, &format!("{rel}/{name}"), out);
            }
        }
    } else if rel.ends_with(".md") && full.is_file() {
        out.push(rel.to_owned());
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let sources = [
        "docs/guide/src",
        "docs/manual/src",
        "docs/iphone-guide/src",
        "docs/iphone-manual/src",
        "docs/formulas.md",
        "docs/scripting.md",
    ];
    let mut files = Vec::new();
    for source in sources {
        println!("cargo:rerun-if-changed=../../{source}");
        collect(&root, source, &mut files);
    }
    files.sort();
    let mut code = String::from(
        "/// The manuals' Markdown files: path from the repository root, and contents.\n\
         pub(crate) static SOURCES: &[(&str, &str)] = &[\n",
    );
    for rel in &files {
        let abs = root.join(rel).canonicalize().expect("manual source path");
        let _ = writeln!(code, "    ({rel:?}, include_str!({:?})),", abs.to_string_lossy());
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("manual_sources.rs");
    std::fs::write(out, code).expect("write manual_sources.rs");
}

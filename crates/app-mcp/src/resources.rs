//! Reference resources: the scripting and formula references and the list
//! of analyses, so an agent can look up settings and syntax.

use std::fmt::Write as _;

use rmcp::model::{ReadResourceResult, Resource, ResourceContents};

const SCRIPTING: &str = include_str!("../../../docs/scripting.md");
const FORMULAS: &str = include_str!("../../../docs/formulas.md");

const ANALYSES_URI: &str = "anovacraft://reference/analyses";
const SCRIPTING_URI: &str = "anovacraft://reference/scripting";
const FORMULAS_URI: &str = "anovacraft://reference/formulas";

/// Every resource.
pub(crate) fn list() -> Vec<Resource> {
    let entry = |uri: &str, name: &str, title: &str, description: &str| {
        let mut r = Resource::new(uri, name).with_title(title).with_description(description);
        r.mime_type = Some("text/markdown".to_owned());
        r
    };
    vec![
        entry(
            ANALYSES_URI,
            "analyses",
            "Analyses",
            "Every analysis run_analysis accepts, by menu, with a one-line summary.",
        ),
        entry(
            SCRIPTING_URI,
            "scripting",
            "Scripting reference",
            "The Rhai scripting reference, including the settings of every analysis kind (run_script, get_script).",
        ),
        entry(
            FORMULAS_URI,
            "formulas",
            "Formula reference",
            "Functions and syntax of formula columns (edit_data's formula operation).",
        ),
    ]
}

/// The resource at `uri`, if there is one.
pub(crate) fn read(uri: &str) -> Option<ReadResourceResult> {
    let text = match uri {
        ANALYSES_URI => analyses_markdown(),
        SCRIPTING_URI => SCRIPTING.to_owned(),
        FORMULAS_URI => FORMULAS.to_owned(),
        _ => return None,
    };
    Some(ReadResourceResult::new(vec![ResourceContents::text(text, uri).with_mime_type("text/markdown")]))
}

fn analyses_markdown() -> String {
    let mut out =
        String::from("# Analyses\n\nPass the kind to `run_analysis`; `describe_analysis` gives its settings.\n");
    let mut menu = "";
    for a in app_agent::analyses() {
        if a.menu != menu {
            menu = a.menu;
            let _ = write!(out, "\n## {menu}\n\n| Kind | What it does |\n|---|---|\n");
        }
        let _ = writeln!(out, "| `{}` | {} |", a.kind, a.summary);
    }
    out
}

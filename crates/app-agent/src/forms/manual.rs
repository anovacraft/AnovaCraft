//! The iPhone Reference Manual's pages that list every form: one page per
//! analysis menu, the designs New design makes and the Data menu's
//! operations, written from the same descriptions the phone draws its forms
//! from, so the manual names every field the phone shows. The test below
//! compares them with `docs/iphone-manual/src`; run it with
//! `ANOVACRAFT_WRITE_DOCS=1` to write them after a form changes (then run
//! `scripts/build-manual-pdfs.sh`).

use std::fmt::Write as _;

use super::{Field, Form, Kind, Levels, forms, menu, parse};

/// The analysis menus, in the order the phone lists them: the page's file
/// name, the menu's name and the page's opening paragraph.
const MENUS: &[(&str, &str, &str)] = &[
    (
        "describe",
        "Describe",
        "Summaries of one column or a few: distributions, relationships between two columns, correlations, \
         tables of counts, areas under curves and a distribution calculator.",
    ),
    (
        "compare",
        "Compare",
        "Tests and intervals for differences: one sample against a value, two or more groups, paired and repeated \
         measures, proportions, rates and counts, equivalence, permutation tests, p-value adjustment, and power and \
         sample size.",
    ),
    (
        "model",
        "Model",
        "Models that explain or predict one column from others: linear, generalized, nonlinear and mixed models, \
         predictive models with validation, model comparison and search, and Bayesian models.",
    ),
    (
        "multivariate",
        "Multivariate",
        "Many columns at once: outlier distances, scales, principal components and other maps, clusters, groups, \
         curves, text and imputation of missing values.",
    ),
    (
        "design",
        "Design",
        "Analyses of designed experiments. The designs themselves are made from **New design** on the Projects tab \
         (see [Designing experiments](designs.md)).",
    ),
    (
        "quality",
        "Quality",
        "Control charts, process capability, measurement systems, acceptance sampling and problem-solving tools.",
    ),
    (
        "reliability",
        "Reliability",
        "Life data with censoring, life data with predictors, field and repair data, and reliability test plans.",
    ),
    (
        "series-and-signals",
        "Series and Signals",
        "Equally spaced series and their forecasts, signals and spectra, and images.",
    ),
    (
        "visualize",
        "Visualize",
        "The graph builder and plots of three columns. The graph builder has a page of its own: [Graph \
         builder](../more/graph-builder.md).",
    ),
];

/// The text a page starts with, under its title, saying where it comes from.
const ABOUT_FIELDS: &str = "Each entry gives what the analysis does, samples that come with a report of it \
    (in **Sample data**), and its form's fields in the order the form shows them. Fields under a heading such as \
    *Options* sit in a group of their own further down the form; a field shown only for some choices says when \
    it appears. Anything the form leaves out takes the same default as the desktop app's dialog.";

/// Every page: (path under `docs/iphone-manual/src`, contents).
pub(crate) fn pages() -> Vec<(String, String)> {
    let all = forms();
    let mut out = Vec::new();
    for (file, name, intro) in MENUS {
        let mine: Vec<&Form> = all.iter().copied().filter(|f| menu(f.analysis) == *name).collect();
        let mut page = format!("# {name}\n\n{intro}\n\n{ABOUT_FIELDS}\n");
        write_forms(&mut page, &mine, true);
        out.push((format!("analyses/{file}.md"), page));
    }
    let designs: Vec<&Form> = crate::phone::design::forms().map(|(f, _)| f).collect();
    let mut page = String::from(
        "# Designs\n\nEvery design **New design** makes, and the two that work on a design in an open table \
         (**Augment design** and **Simulate responses**, listed on the table's page under *Design*). See \
         [Designing experiments](designs.md) for how the design screen works.\n\nEach entry gives the design's \
         fields in the order its screen shows them; fields under *More* sit in a group of their own. A list of \
         factors takes a row per factor.\n",
    );
    write_forms(&mut page, &designs, true);
    out.push(("analyses/design-list.md".to_owned(), page));
    let data: Vec<&Form> = crate::phone::data::forms().iter().collect();
    let mut page = String::from(
        "# Data operations\n\nThe Data menu's operations that open a form, in the menu's order (see [The Data \
         menu](data-menu.md) for the rest of the menu). Each shows a **Preview** of its result's first rows \
         before it is made.\n",
    );
    write_forms(&mut page, &data, false);
    out.push(("data/operations.md".to_owned(), page));
    out
}

/// The forms under their sections (in order of first appearance).
fn write_forms(page: &mut String, forms: &[&Form], examples: bool) {
    let mut sections: Vec<&str> = Vec::new();
    for f in forms {
        if !sections.contains(&f.section) {
            sections.push(f.section);
        }
    }
    for section in sections {
        let level = if section.is_empty() {
            "##"
        } else {
            let _ = write!(page, "\n## {}\n", escape(section));
            "###"
        };
        for f in forms.iter().filter(|f| f.section == section) {
            write_form(page, f, level, examples);
        }
    }
}

fn write_form(page: &mut String, f: &Form, level: &str, examples: bool) {
    let _ = write!(page, "\n{level} {}\n\n", escape(f.title));
    let summary = crate::analyses::find(f.analysis).map_or(f.summary, |a| a.summary);
    let _ = writeln!(page, "{}.", escape(summary.trim_end_matches('.')));
    if examples {
        let mut names: Vec<&str> = crate::analyses::examples(f.analysis)
            .into_iter()
            .map(|(name, _)| name.split(" — ").next().unwrap_or(name))
            .collect();
        names.dedup();
        if !names.is_empty() {
            let _ = writeln!(
                page,
                "\n*In the samples:* {}.",
                names.iter().map(|n| escape(n)).collect::<Vec<_>>().join(", ")
            );
        }
    }
    if f.fields.is_empty() {
        let _ = writeln!(page, "\nIts screen is described in [The Data menu](data-menu.md).");
        return;
    }
    let mut groups: Vec<&str> = Vec::new();
    for field in f.fields {
        if !groups.contains(&field.group) {
            groups.push(field.group);
        }
    }
    for group in groups {
        page.push('\n');
        if !group.is_empty() {
            let _ = write!(page, "*{}:*\n\n", escape(group));
        }
        for field in f.fields.iter().filter(|x| x.group == group) {
            let _ = writeln!(page, "- {}", describe(field, f.fields));
        }
    }
}

/// One field as a list entry: its label, what it holds, and when it shows.
fn describe(field: &Field, all: &[Field]) -> String {
    let mut text = format!("**{}**: {}", escape(field.label), holds(field.kind, all));
    if field.required && matches!(field.kind, Kind::Column(_) | Kind::Columns(..)) {
        text.push_str(", required");
    }
    if let Some(when) = field.when {
        let other = all.iter().find(|f| f.key == when.key);
        let label = other.map_or(when.key, |f| f.label);
        let values: Vec<String> = when.is.iter().map(|v| value_label(v, other)).collect();
        let _ = write!(text, "; shown when **{}** {}", escape(label), values.join(" or "));
    }
    text.push('.');
    text
}

/// What a value of the field `of` is called on the form, after "is".
fn value_label(value: &str, of: Option<&Field>) -> String {
    match value {
        "set" => return "is filled in".to_owned(),
        "unset" => return "is left empty".to_owned(),
        "other" => return "is typed".to_owned(),
        "true" => return "is on".to_owned(),
        "false" => return "is off".to_owned(),
        _ => {}
    }
    let parsed = parse(value);
    let choices = match of.map(|f| f.kind) {
        Some(Kind::Choice(c) | Kind::Choices { choices: c, .. } | Kind::ChoiceOr { choices: c, .. }) => c,
        _ => &[][..],
    };
    let name = choices
        .iter()
        .find(|(v, _)| parse(v) == parsed)
        .map_or_else(|| parsed.as_str().map_or_else(|| parsed.to_string(), str::to_owned), |(_, l)| (*l).to_owned());
    format!("is *{}*", escape(&name))
}

/// The label of the field keyed `key` (its key when there is none).
fn label_of<'a>(key: &'a str, all: &'a [Field]) -> String {
    format!("**{}**", escape(all.iter().find(|f| f.key == key).map_or(key, |f| f.label)))
}

fn levels(levels: Levels) -> String {
    if levels.is_empty() {
        return "any".to_owned();
    }
    let names: Vec<&str> = levels.to_vec();
    match names.as_slice() {
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} or {last}", first.join(", ")),
        [] => "any".to_owned(),
    }
}

fn choice_list(choices: &[(&str, &str)]) -> String {
    choices
        .iter()
        .enumerate()
        .map(|(i, (_, l))| if i == 0 { format!("{} (the default)", escape(l)) } else { escape(l) })
        .collect::<Vec<_>>()
        .join(", ")
}

fn number(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 { format!("{x:.0}") } else { format!("{x}") }
}

/// What a field of this kind holds, in words.
fn holds(kind: Kind, all: &[Field]) -> String {
    match kind {
        Kind::Column(l) => format!("a column ({})", levels(l)),
        Kind::Columns(l, min) => {
            if min > 1 {
                format!("{min} or more columns ({})", levels(l))
            } else {
                format!("one or more columns ({})", levels(l))
            }
        }
        Kind::Number { start, whole, min, max } => {
            let mut s = String::from(if whole { "a whole number" } else { "a number" });
            match (min, max) {
                (Some(a), Some(b)) => {
                    let _ = write!(s, " from {} to {}", number(a), number(b));
                }
                (Some(a), None) => {
                    let _ = write!(s, " of at least {}", number(a));
                }
                (None, Some(b)) => {
                    let _ = write!(s, " of at most {}", number(b));
                }
                (None, None) => {}
            }
            match start {
                Some(x) => {
                    let _ = write!(s, ", starting at {}", number(x));
                }
                None => s.push_str(", left empty at the start"),
            }
            s
        }
        Kind::Numbers => "numbers, separated by commas or spaces".to_owned(),
        Kind::Choice(c) => format!("one of {}", choice_list(c)),
        Kind::Choices { choices, start } => {
            let chosen: Vec<String> =
                start.iter().filter_map(|v| choices.iter().find(|(c, _)| c == v).map(|(_, l)| escape(l))).collect();
            let all: Vec<String> = choices.iter().map(|(_, l)| escape(l)).collect();
            if chosen.is_empty() {
                format!("any of {}", all.join(", "))
            } else {
                format!("any of {} ({} at the start)", all.join(", "), chosen.join(", "))
            }
        }
        Kind::ChoiceOr { choices, other, value } => {
            format!("one of {}, or *{}* with {} typed", choice_list(choices), escape(other), holds(*value, all))
        }
        Kind::Pairs(a, b) => format!("pairs of numbers ({}, {})", escape(a), escape(b)),
        Kind::Words => "words, separated by commas".to_owned(),
        Kind::WordValues => "entries such as `name = 2`, separated by commas".to_owned(),
        Kind::NumberTable(labels) => {
            format!("rows of numbers, each with {}", labels.iter().map(|l| escape(l)).collect::<Vec<_>>().join(", "))
        }
        Kind::NumberGrid { of, rows } => {
            format!(
                "a grid of numbers: as many rows as {}, a cell for each column of {}",
                label_of(rows, all),
                label_of(of, all)
            )
        }
        Kind::PerColumn { of, choices } => format!(
            "for each column of {}, one of {}",
            label_of(of, all),
            choices.iter().map(|(_, l)| escape(l)).collect::<Vec<_>>().join(", ")
        ),
        Kind::ColumnMatrix { of } => format!("on or off for each pair of the columns of {}", label_of(of, all)),
        Kind::Order { of } => format!("the order of the columns of {}", label_of(of, all)),
        Kind::LevelWeights { of } => format!("a number for each level of {}", label_of(of, all)),
        Kind::ValuePerColumn { of } => {
            format!("a value for each column of {} (a number, or a level of a categorical column)", label_of(of, all))
        }
        Kind::Section(on) | Kind::Switch(on) => {
            format!("a switch, {} at the start, that shows the settings below it", if on { "on" } else { "off" })
        }
        Kind::TextGrid { of } => format!("rows of text, a cell for each column of {}", label_of(of, all)),
        Kind::Toggle(on) => format!("a switch, {} at the start", if on { "on" } else { "off" }),
        Kind::Text(start) => {
            if start.is_empty() {
                "text".to_owned()
            } else {
                format!("text, starting as “{}”", escape(start))
            }
        }
        Kind::Levels { of, many } => {
            if many {
                format!("levels of {}", label_of(of, all))
            } else {
                format!("a level of {}", label_of(of, all))
            }
        }
        Kind::Terms { of } => format!(
            "the model's effects, built from {} (their main effects when left alone; see [Effects](forms.md#effects))",
            label_of(of, all)
        ),
        Kind::Rows { fields, min } => {
            let names: Vec<String> = fields.iter().map(|f| escape(f.label)).collect();
            let count = if min > 1 { format!("at least {min} rows") } else { "rows".to_owned() };
            format!("a list of {count}, each with {}", names.join(", "))
        }
    }
}

/// Text with Markdown's emphasis and link characters escaped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '*' | '_' | '[' | ']' | '<' | '>' | '`') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    /// The manual's form pages are the forms as they are now. Run with
    /// `ANOVACRAFT_WRITE_DOCS=1` to write them.
    #[test]
    fn iphone_manual_lists_every_form() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/iphone-manual/src");
        let write = std::env::var_os("ANOVACRAFT_WRITE_DOCS").is_some();
        let mut stale = Vec::new();
        let pages = super::pages();
        assert_eq!(pages.len(), super::MENUS.len() + 2);
        for (path, text) in pages {
            let file = root.join(&path);
            if write {
                std::fs::write(&file, &text).unwrap();
            } else if std::fs::read_to_string(&file).map(|t| t.replace("\r\n", "\n")).ok().as_deref()
                != Some(text.as_str())
            {
                stale.push(path);
            }
        }
        assert!(
            stale.is_empty(),
            "the iPhone manual's form pages are out of date: {stale:?}; run \
             ANOVACRAFT_WRITE_DOCS=1 cargo test -p app-agent iphone_manual_lists_every_form, then \
             scripts/build-manual-pdfs.sh"
        );
        // Every analysis is on a menu page.
        let listed: usize = super::MENUS
            .iter()
            .map(|(_, name, _)| super::forms().iter().filter(|f| super::menu(f.analysis) == *name).count())
            .sum();
        assert_eq!(listed, super::forms().len(), "an analysis's menu is not one of the manual's pages");
    }
}

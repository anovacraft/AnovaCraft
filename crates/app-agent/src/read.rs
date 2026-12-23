//! Tools that read: tables, rows, reports, the manual, the session script,
//! and exports (which write files but change no table).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use app_model::report_export::PaperSize;
use serde_json::{Value, json};
use stat_data::{ColumnData, MeasurementLevel};
use stat_script::{OpenDocument, Report};
use stat_viz::export::VectorFormat;

use crate::analyses::{self, COMMON_SETTINGS};
use crate::{AgentError, AgentResult, Context, Image, Outcome, paths, table_id};

/// Arguments: a string member.
pub(crate) fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// Arguments: a required string member.
pub(crate) fn required<'a>(args: &'a Value, key: &str) -> AgentResult<&'a str> {
    text(args, key)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AgentError::InvalidArguments(format!("`{key}` (text) is required")))
}

/// Arguments: a list of strings.
pub(crate) fn strings(args: &Value, key: &str) -> AgentResult<Option<Vec<String>>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| AgentError::InvalidArguments(format!("`{key}` must be a list of texts")))
            })
            .collect::<AgentResult<Vec<_>>>()
            .map(Some),
        Some(Value::String(s)) => Ok(Some(vec![s.clone()])),
        Some(_) => Err(AgentError::InvalidArguments(format!("`{key}` must be a list of texts"))),
    }
}

/// Arguments: a non-negative whole number.
pub(crate) fn count(args: &Value, key: &str) -> AgentResult<Option<usize>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .or_else(|| v.as_f64().filter(|x| *x >= 0.0 && x.fract() == 0.0).map(|x| x as u64))
            .and_then(|n| usize::try_from(n).ok())
            .map(Some)
            .ok_or_else(|| AgentError::InvalidArguments(format!("`{key}` must be a whole number 0 or more"))),
    }
}

/// The table an argument names (`"t3"` or a name), or the current one.
pub(crate) fn resolve<'a>(context: &'a Context<'_>, args: &Value) -> AgentResult<(usize, &'a OpenDocument)> {
    let docs = &context.workspace.documents;
    if docs.is_empty() {
        return Err(AgentError::InvalidArguments(
            "no table is open; open one with open_file, open_sample or import_text".into(),
        ));
    }
    let list = || {
        docs.iter()
            .map(|d| format!("{} ({:?})", table_id(d.key), d.project.table.name()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let Some(name) = text(args, "table").map(str::trim).filter(|s| !s.is_empty()) else {
        if docs.len() == 1 {
            return Ok((0, &docs[0]));
        }
        return match context.workspace.active.and_then(|i| docs.get(i).map(|d| (i, d))) {
            Some(found) => Ok(found),
            None => Err(AgentError::InvalidArguments(format!("several tables are open; name one: {}", list()))),
        };
    };
    if let Some(found) = docs.iter().enumerate().find(|(_, d)| table_id(d.key) == name) {
        return Ok(found);
    }
    let named: Vec<(usize, &OpenDocument)> =
        docs.iter().enumerate().filter(|(_, d)| d.project.table.name() == name).collect();
    match named.as_slice() {
        [one] => Ok(*one),
        [] => Err(AgentError::InvalidArguments(format!("no open table is {name:?}; the open tables are {}", list()))),
        _ => {
            Err(AgentError::InvalidArguments(format!("several open tables are called {name:?}; use an id: {}", list())))
        }
    }
}

/// The report an argument names (default 0, the newest), computed.
fn report(doc: &OpenDocument, args: &Value) -> AgentResult<(usize, Report)> {
    let n = doc.project.reports.len();
    if n == 0 {
        return Err(AgentError::InvalidArguments(format!(
            "{:?} has no reports; run one with run_analysis",
            doc.project.table.name()
        )));
    }
    let i = count(args, "report")?.unwrap_or(0);
    let saved = doc.project.reports.get(i).ok_or_else(|| {
        AgentError::InvalidArguments(format!("reports are numbered 0 (newest) to {}; got {i}", n - 1))
    })?;
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let computed = app_model::run_report(saved, table, rows)
        .map_err(|e| AgentError::Failed(format!("the report could not be computed: {e}")))?;
    Ok((i, Report::detached(computed, table, rows)))
}

/// A stat-data JSON value as a serde one.
pub(crate) fn to_value(json: &stat_data::JsonValue) -> Value {
    serde_json::from_str(&json.to_compact()).unwrap_or(Value::Null)
}

/// One-line descriptions of a table's reports, newest first.
fn report_titles(doc: &OpenDocument) -> Vec<Value> {
    doc.project
        .reports
        .iter()
        .enumerate()
        .map(|(i, saved)| {
            let kind = app_model::analysis_key(saved, &doc.project.table);
            json!({ "report": i, "analysis": kind })
        })
        .collect()
}

pub(crate) fn list_tables(_args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let docs = &context.workspace.documents;
    let mut text = String::new();
    let mut tables = Vec::new();
    for (i, d) in docs.iter().enumerate() {
        let t = &d.project.table;
        let rows = &d.project.rows;
        let n = t.n_rows();
        let excluded = (0..n).filter(|&r| rows.is_excluded(r)).count();
        let selected = rows.selected_rows().len();
        let active = context.workspace.active == Some(i);
        let reports = report_titles(d);
        let _ = writeln!(
            text,
            "- `{}` {:?}: {n} rows × {} columns, {excluded} excluded, {selected} selected, {} report(s){}",
            table_id(d.key),
            t.name(),
            t.n_cols(),
            reports.len(),
            if active { " (current)" } else { "" }
        );
        tables.push(json!({
            "id": table_id(d.key),
            "name": t.name(),
            "rows": n,
            "columns": t.columns().iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
            "excluded": excluded,
            "selected": selected,
            "current": active,
            "reports": reports,
        }));
    }
    if docs.is_empty() {
        text.push_str("No tables are open. Open one with open_file, open_sample or import_text.");
    }
    Ok(Outcome::read(text, json!({ "tables": tables })))
}

pub(crate) fn list_samples(args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    let filter = text(args, "topic").map(str::to_lowercase);
    let mut text = String::new();
    let mut samples = Vec::new();
    for info in app_model::sample::catalog() {
        let topic = info.topic.label();
        if filter.as_ref().is_some_and(|f| !topic.to_lowercase().contains(f)) {
            continue;
        }
        let _ = writeln!(text, "- **{}** ({topic}): {}", info.name, info.description);
        samples.push(json!({ "name": info.name, "topic": topic, "description": info.description }));
    }
    Ok(Outcome::read(text, json!({ "samples": samples })))
}

pub(crate) fn describe_table(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let t = &doc.project.table;
    let rows = &doc.project.rows;
    let n = t.n_rows();
    let included: Vec<usize> = (0..n).filter(|&r| !rows.is_excluded(r)).collect();
    let mut text = format!(
        "Table `{}` {:?}: {n} rows ({} included in analyses), {} columns.\n\n| Column | Type | Level | Missing | Values |\n|---|---|---|---|---|\n",
        table_id(doc.key),
        t.name(),
        included.len(),
        t.n_cols()
    );
    let mut columns = Vec::new();
    for c in t.columns() {
        let kind = match &c.data {
            ColumnData::Numeric(_) => "numeric",
            ColumnData::Text(_) => "text",
            ColumnData::DateTime { display, .. } => display.format.key(),
        };
        let level = app_model::project::level_name(c.level);
        let missing = (0..n).filter(|&r| c.cell_text(r).is_empty()).count();
        let mut entry = json!({ "name": c.name, "type": kind, "level": level, "missing": missing });
        let values = if c.level == MeasurementLevel::Continuous && c.as_numeric().is_some() {
            let x: Vec<f64> = c.as_numeric().unwrap_or(&[]).iter().copied().filter(|v| v.is_finite()).collect();
            let min = x.iter().copied().fold(f64::INFINITY, f64::min);
            let max = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if x.is_empty() {
                "all missing".to_owned()
            } else {
                entry["min"] = json!(min);
                entry["max"] = json!(max);
                format!("{} to {}", c.value_text(min), c.value_text(max))
            }
        } else {
            let mut counts: BTreeMap<String, usize> = BTreeMap::new();
            for r in 0..n {
                let v = c.level_text(r);
                if !v.is_empty() {
                    *counts.entry(v).or_default() += 1;
                }
            }
            let total = counts.len();
            let shown: Vec<(String, usize)> = counts.into_iter().take(20).collect();
            entry["levels"] = Value::Array(shown.iter().map(|(l, k)| json!({ "level": l, "count": k })).collect());
            entry["n_levels"] = json!(total);
            let mut s = shown.iter().map(|(l, k)| format!("{l} ({k})")).collect::<Vec<_>>().join(", ");
            if total > shown.len() {
                let _ = write!(s, ", … {total} levels in all");
            }
            s
        };
        if let Some(f) = &c.formula {
            entry["formula"] = json!(f);
        }
        let _ = writeln!(
            text,
            "| {} | {kind} | {level} | {missing} | {} |",
            c.name.replace('|', "\\|"),
            values.replace('|', "\\|")
        );
        columns.push(entry);
    }
    Ok(Outcome::read(
        text,
        json!({ "id": table_id(doc.key), "name": t.name(), "rows": n, "included": included.len(), "columns": columns }),
    ))
}

pub(crate) fn read_rows(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let t = &doc.project.table;
    let states = &doc.project.rows;
    let n = t.n_rows();
    let start = count(args, "start")?.unwrap_or(0).min(n);
    let take = count(args, "count")?.unwrap_or(50).clamp(1, 500);
    let end = (start + take).min(n);
    let names = strings(args, "columns")?;
    let indices: Vec<usize> = match &names {
        None => (0..t.n_cols()).collect(),
        Some(names) => names
            .iter()
            .map(|name| {
                t.find(name)
                    .ok_or_else(|| AgentError::InvalidArguments(format!("{:?} has no column {name:?}", t.name())))
            })
            .collect::<AgentResult<_>>()?,
    };
    let headers: Vec<&str> = indices.iter().map(|&j| t.columns()[j].name.as_str()).collect();
    let mut text = format!(
        "Rows {start} to {} of {n} in {:?}.\n\n| Row | {} |\n|---|{}\n",
        end.saturating_sub(1),
        t.name(),
        headers.join(" | "),
        "---|".repeat(headers.len())
    );
    let mut out = Vec::new();
    for r in start..end {
        let cells: Vec<String> = indices.iter().map(|&j| t.columns()[j].cell_text(r)).collect();
        let mut flags = Vec::new();
        if states.is_excluded(r) {
            flags.push("excluded");
        }
        if states.is_selected(r) {
            flags.push("selected");
        }
        let mark = if flags.is_empty() { String::new() } else { format!(" ({})", flags.join(", ")) };
        let _ = writeln!(
            text,
            "| {r}{mark} | {} |",
            cells.iter().map(|c| c.replace('|', "\\|")).collect::<Vec<_>>().join(" | ")
        );
        let mut row = serde_json::Map::new();
        row.insert("row".into(), json!(r));
        for (&j, cell) in indices.iter().zip(&cells) {
            let c = &t.columns()[j];
            let value = match &c.data {
                ColumnData::Numeric(v) if v[r].is_finite() => json!(v[r]),
                ColumnData::Numeric(_) => Value::Null,
                _ if cell.is_empty() => Value::Null,
                _ => json!(cell),
            };
            row.insert(c.name.clone(), value);
        }
        row.insert("excluded".into(), json!(states.is_excluded(r)));
        row.insert("selected".into(), json!(states.is_selected(r)));
        out.push(Value::Object(row));
    }
    if end < n {
        let _ = write!(text, "\n{} more rows: call again with start = {end}.", n - end);
    }
    Ok(Outcome::read(text, json!({ "start": start, "rows": out, "total_rows": n })))
}

pub(crate) fn list_analyses(args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    let menu = text(args, "menu").map(str::to_lowercase);
    let mut text = String::new();
    let mut list = Vec::new();
    let mut last = "";
    for info in analyses::analyses() {
        if menu.as_ref().is_some_and(|m| !info.menu.to_lowercase().contains(m.as_str())) {
            continue;
        }
        if info.menu != last {
            let _ = writeln!(text, "\n**{}**", info.menu);
            last = info.menu;
        }
        let _ = writeln!(text, "- `{}`: {}", info.kind, info.summary);
        list.push(json!({ "analysis": info.kind, "menu": info.menu, "summary": info.summary }));
    }
    Ok(Outcome::read(text.trim_start().to_owned(), json!({ "analyses": list })))
}

pub(crate) fn describe_analysis(args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    let kind = required(args, "analysis")?;
    let info = analyses::find(kind).ok_or_else(|| {
        AgentError::InvalidArguments(format!("there is no analysis {kind:?}; list_analyses lists them"))
    })?;
    let mut text = format!("**`{}`** ({} menu): {}.\n\n", info.kind, info.menu, info.summary);
    let reference = analyses::settings_reference(info.kind);
    match reference {
        Some(r) => {
            let _ = writeln!(text, "Settings: {r}\n");
        }
        None => text.push_str(
            "The scripting reference has no row for this analysis; start from an example below, or from the `settings` of a report the user made in the app (get_report).\n\n",
        ),
    }
    let _ = writeln!(text, "{COMMON_SETTINGS}\n");
    let examples = analyses::examples(info.kind);
    if !examples.is_empty() {
        text.push_str("Examples from the sample datasets (open the sample to try one):\n\n");
        for (sample, settings) in &examples {
            let _ = writeln!(text, "- {sample}:\n  `{}`", settings);
        }
    }
    Ok(Outcome::read(
        text,
        json!({
            "analysis": info.kind,
            "menu": info.menu,
            "summary": info.summary,
            "settings_reference": reference,
            "common_settings": COMMON_SETTINGS,
            "examples": examples.into_iter().map(|(s, v)| json!({ "sample": s, "settings": v })).collect::<Vec<_>>(),
        }),
    ))
}

/// Markdown cut to about `max` bytes at a section boundary.
pub(crate) fn markdown_cut(full: &str, max: usize) -> (String, bool) {
    if full.len() <= max {
        return (full.to_owned(), false);
    }
    let mut cut = 0;
    for (i, _) in full.match_indices("\n## ") {
        if i > max {
            break;
        }
        cut = i;
    }
    if cut == 0 {
        cut = full.char_indices().map(|(i, _)| i).take_while(|&i| i <= max).last().unwrap_or(0);
    }
    (
        format!("{}\n\n…(cut; read the remaining sections one at a time with get_report and `section`)", &full[..cut]),
        true,
    )
}

/// A report's identity, settings and section list, as data.
pub(crate) fn report_data(doc: &OpenDocument, index: usize, report: &Report) -> Value {
    json!({
        "table": table_id(doc.key),
        "report": index,
        "title": report.computed().title,
        "analysis": report.analysis(),
        "settings": to_value(report.request_json()),
        "sections": report.computed().sections.iter().map(|s| s.title.clone()).collect::<Vec<_>>(),
    })
}

pub(crate) fn get_report(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    if doc.project.reports.is_empty() {
        return Ok(Outcome::read(
            format!("{:?} has no reports. Run one with run_analysis.", doc.project.table.name()),
            json!({ "reports": [] }),
        ));
    }
    let (i, report) = report(doc, args)?;
    let mut data = report_data(doc, i, &report);
    if let Some(title) = text(args, "section") {
        let section = report.section_json(title).map_err(AgentError::InvalidArguments)?;
        let value = to_value(&section);
        let shown = serde_json::to_string(&value).unwrap_or_default();
        let shown = if shown.len() > 20_000 {
            format!(
                "{}… (cut; the full data is in the structured result)",
                &shown[..shown.char_indices().map(|(i, _)| i).take_while(|&i| i <= 20_000).last().unwrap_or(0)]
            )
        } else {
            shown
        };
        data["section"] = json!(title);
        data["data"] = value;
        return Ok(Outcome::read(format!("Section {title:?} of {:?}:\n\n{shown}", report.computed().title), data));
    }
    let max = count(args, "max_chars")?.unwrap_or(20_000).max(1000);
    let (text, cut) = markdown_cut(&report.text(), max);
    data["markdown_cut"] = json!(cut);
    Ok(Outcome::read(text, data))
}

pub(crate) fn search_manual(args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    let query = required(args, "query")?;
    let limit = count(args, "limit")?.unwrap_or(3).clamp(1, 10);
    let index = match args.get("books").and_then(Value::as_str) {
        Some("iphone") => app_model::manual_search::phone_manual_index(),
        None | Some("desktop") => app_model::manual_search::manual_index(),
        Some(other) => {
            return Err(AgentError::InvalidArguments(format!(
                "`books` must be \"desktop\" or \"iphone\", not {other:?}"
            )));
        }
    };
    let results = index.search(query, limit);
    let mut text = String::new();
    let mut hits = Vec::new();
    for hit in &results.hits {
        let p = &index.passages[hit.passage];
        let body: String = p.markdown.chars().take(2500).collect();
        let _ = writeln!(text, "### {} — {} ({})\n\n{body}\n", p.page, p.heading, p.book.title());
        hits.push(
            json!({ "book": p.book.title(), "page": p.page, "heading": p.heading, "path": p.path, "text": p.markdown }),
        );
    }
    if hits.is_empty() {
        text = format!("Nothing in the manuals matches {query:?}.");
    }
    Ok(Outcome::read(text, json!({ "query": query, "hits": hits })))
}

pub(crate) fn get_script(_args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let mut script = String::from("// Steps an AI agent took in AnovaCraft, as a script for the Script window.\n");
    if context.journal.is_empty() {
        script.push_str("// (No changes yet.)\n");
    }
    for step in context.journal {
        script.push_str(step);
        if !step.ends_with('\n') {
            script.push('\n');
        }
    }
    Ok(Outcome::read(format!("```rhai\n{script}```"), json!({ "script": script })))
}

fn paper(args: &Value) -> AgentResult<PaperSize> {
    match text(args, "paper") {
        None => Ok(PaperSize::default()),
        Some(p) => PaperSize::from_key(p)
            .ok_or_else(|| AgentError::InvalidArguments(format!("unknown paper {p:?}: use \"letter\" or \"a4\""))),
    }
}

pub(crate) fn export_report(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let path = paths::allowed(context.policy, required(args, "path")?)?;
    let paper = paper(args)?;
    if args.get("report").is_none_or(Value::is_null) && doc.project.reports.len() != 1 {
        // Every report, as one document: the script function does exactly this.
        let request = json!({ "path": path.display().to_string(), "paper": text(args, "paper").unwrap_or("letter") });
        let body = format!(
            "let t = open_tables()[{}];\nt.save_reports(a.path, #{{ paper: a.paper }});",
            context.workspace.documents.iter().position(|d| d.key == doc.key).unwrap_or(0)
        );
        crate::change::run(context, &body, &request)?;
        let n = doc.project.reports.len();
        return Ok(Outcome::read(
            format!("Wrote the {n} report(s) of {:?} to {}.", doc.project.table.name(), path.display()),
            json!({ "path": path.display().to_string(), "reports": n }),
        ));
    }
    let (i, report) = report(doc, args)?;
    report.save_to(&path, paper).map_err(AgentError::Failed)?;
    Ok(Outcome::read(
        format!("Wrote {:?} to {}.", report.computed().title, path.display()),
        json!({ "path": path.display().to_string(), "report": i }),
    ))
}

pub(crate) fn export_plot(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let (i, report) = report(doc, args)?;
    let section = required(args, "section")?;
    if let Some(path) = text(args, "path") {
        let path = paths::allowed(context.policy, path)?;
        report.save_section_to(section, &path).map_err(AgentError::Failed)?;
        return Ok(Outcome::read(
            format!("Wrote {section:?} of {:?} to {}.", report.computed().title, path.display()),
            json!({ "path": path.display().to_string(), "report": i, "section": section }),
        ));
    }
    let bytes =
        report.section_figure(section, VectorFormat::Png).map_err(AgentError::InvalidArguments)?.ok_or_else(|| {
            AgentError::InvalidArguments(format!("{section:?} is a table, not a plot; read it with get_report"))
        })?;
    let mut outcome = Outcome::read(
        format!("Plot {section:?} of {:?}.", report.computed().title),
        json!({ "report": i, "section": section, "bytes": bytes.len() }),
    );
    outcome.images.push(Image { mime: "image/png", bytes });
    Ok(outcome)
}

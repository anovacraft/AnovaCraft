//! Bootstrap from a report table on the iPhone, as the desktop starts it
//! from a table's right-click: the report runs again on resamples of its
//! rows and the chosen cells get bias, standard error and percentile and
//! BCa intervals, in a new report.

use app_model::resampling::{can_bootstrap, numeric_cells};
use app_model::{BootstrapRequest, ReportSection, SavedReport, SectionContent, TextTable};
use serde_json::{Value, json};

use crate::{AgentError, AgentResult, Session};

/// Largest number of replicates the phone asks for (the desktop's limit).
const MAX_REPLICATES: u64 = 100_000;

fn section_table(sections: &[ReportSection], i: usize) -> AgentResult<(&str, &TextTable)> {
    match sections.get(i) {
        Some(ReportSection { title, content: SectionContent::Table(t), .. }) => Ok((title.as_str(), t)),
        _ => Err(AgentError::InvalidArguments(format!("section {i} is not a table"))),
    }
}

/// `bootstrap_choices`: `table`, `report`, `section` (index of a table
/// section). Answers the section's title, the `columns` and `rows` with
/// numeric cells (in table order) and the defaults (`replicates`, `level`,
/// `seed`), or `bootstrap: false` when the report cannot be bootstrapped.
pub(super) fn choices(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let computed = super::report(doc, super::index(args, "report"))?;
    if !can_bootstrap(&computed.saved) {
        return Ok(json!({ "bootstrap": false }));
    }
    let (title, table) = section_table(&computed.sections, super::index(args, "section"))?;
    let mut columns: Vec<String> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    for (row, column) in numeric_cells(table) {
        if !columns.contains(&column) {
            columns.push(column);
        }
        if !rows.contains(&row) {
            rows.push(row);
        }
    }
    columns.sort_by_key(|c| table.columns.iter().position(|h| h == c));
    let d = BootstrapRequest::new(computed.saved.clone(), "", Vec::new());
    Ok(json!({
        "bootstrap": !columns.is_empty(),
        "section": title,
        "columns": columns,
        "rows": rows,
        "replicates": d.replicates,
        "level": d.level,
        "seed": d.seed,
    }))
}

fn strings(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// `run_bootstrap`: `table`, `report`, `section`, `columns` (headings),
/// optional `rows` (row labels; all when missing or every one), and
/// `replicates`, `level`, `seed`. Adds the bootstrap as report 0.
pub(super) fn run(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = super::text(args, "table")?.to_owned();
    let request = {
        let doc = super::document(session, args)?;
        let computed = super::report(doc, super::index(args, "report"))?;
        if !can_bootstrap(&computed.saved) {
            return Err(AgentError::InvalidArguments("this report cannot be bootstrapped".into()));
        }
        let (title, table) = section_table(&computed.sections, super::index(args, "section"))?;
        let cells = numeric_cells(table);
        let columns: Vec<String> =
            strings(args, "columns").into_iter().filter(|c| cells.iter().any(|(_, h)| h == c)).collect();
        if columns.is_empty() {
            return Err(AgentError::InvalidArguments("choose at least one column".into()));
        }
        let all: Vec<&String> = cells.iter().map(|(r, _)| r).fold(Vec::new(), |mut v, r| {
            if !v.contains(&r) {
                v.push(r);
            }
            v
        });
        let rows: Vec<String> = strings(args, "rows").into_iter().filter(|r| all.contains(&r)).collect();
        if args.get("rows").is_some() && rows.is_empty() {
            return Err(AgentError::InvalidArguments("choose at least one row".into()));
        }
        let d = BootstrapRequest::new(computed.saved.clone(), title, columns);
        BootstrapRequest {
            rows: if rows.len() == all.len() { Vec::new() } else { rows },
            replicates: args
                .get("replicates")
                .and_then(Value::as_u64)
                .map_or(d.replicates, |n| usize::try_from(n.clamp(100, MAX_REPLICATES)).unwrap_or(d.replicates)),
            level: args.get("level").and_then(Value::as_f64).map_or(d.level, |l| l.clamp(0.5, 0.999)),
            seed: args.get("seed").and_then(Value::as_u64).unwrap_or(d.seed),
            ..d
        }
    };
    let doc = super::document(session, args)?;
    let saved = SavedReport::Bootstrap { request };
    let mut settings = crate::read::to_value(&app_model::project::report_to_json(&saved, &doc.project.table));
    if let Value::Object(m) = &mut settings {
        m.remove("analysis");
    }
    let before = doc.project.reports.len();
    session.call("run_analysis", &json!({ "table": id, "analysis": "bootstrap", "settings": settings }))?;
    let now = session.document(&id).map_or(0, |d| d.project.reports.len());
    if now > before {
        *session.phone_added.entry(id.clone()).or_insert(0) += 1;
    }
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let computed = super::report(doc, 0)?;
    Ok(json!({ "report": 0, "title": computed.title }))
}

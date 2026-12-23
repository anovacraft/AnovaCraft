//! A report's own row filter, column switcher and (for capability studies)
//! specification limits, as the desktop's filter strip, switcher bar and
//! limits editor change them ([`app_model::report_scope`]). The table's row
//! states and the other reports are left alone.

use app_model::SavedReport;
use app_model::report_scope::ReportScope;
use serde_json::{Value, json};
use stat_data::{ColumnData, MeasurementLevel};
use stat_viz::FilterCondition;

use super::super::{bad, document, index, text};
use crate::{AgentError, AgentResult, Session};

fn saved<'a>(session: &'a Session, args: &Value) -> AgentResult<&'a SavedReport> {
    let doc = document(session, args)?;
    let i = index(args, "report");
    doc.project.reports.get(i).ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))
}

/// `report_scope`: the filter's conditions (with each column's values or
/// range), the switcher's columns, the columns it could offer, and a
/// capability study's limits.
pub(super) fn show(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let table = &doc.project.table;
    let report = saved(session, args)?;
    let scope = report.scope().cloned().unwrap_or_default();
    let filter: Vec<Value> = scope
        .filter
        .iter()
        .map(|c| match c {
            FilterCondition::Levels { column, levels } => json!({
                "column": column, "kind": "levels", "levels": levels, "text": c.describe(),
            }),
            FilterCondition::Range { column, min, max } => json!({
                "column": column, "kind": "range", "min": min, "max": max, "text": c.describe(),
            }),
        })
        .collect();
    let columns: Vec<Value> = table
        .columns()
        .iter()
        .map(|c| {
            let continuous = matches!(c.data, ColumnData::Numeric(_)) && c.level == MeasurementLevel::Continuous;
            json!({ "name": c.name, "continuous": continuous })
        })
        .collect();
    let name = |j: usize| table.column(j).map(|c| c.name.clone()).unwrap_or_default();
    let slot = report.switch_slot();
    let candidates: Vec<String> = report.switch_candidates(table).into_iter().map(name).collect();
    let limits = match report.unscoped() {
        SavedReport::Capability { request } => {
            json!({ "lower": request.limits.lower, "upper": request.limits.upper, "target": request.limits.target })
        }
        _ => Value::Null,
    };
    // The rows the report uses of those the table includes.
    let included = (0..table.n_rows()).filter(|&r| !doc.project.rows.is_excluded(r)).count();
    let kept = if scope.is_filtered() {
        let m = scope.filter_matches(table);
        (0..table.n_rows()).filter(|&r| m[r] && !doc.project.rows.is_excluded(r)).count()
    } else {
        included
    };
    Ok(json!({
        "filter": filter,
        "switcher": scope.switcher,
        "role": slot.map(|s| s.role),
        "current": slot.map(|s| name(s.column)),
        "candidates": candidates,
        "columns": columns,
        "limits": limits,
        "rows": kept,
        "of": included,
    }))
}

fn condition(v: &Value) -> AgentResult<FilterCondition> {
    let column = text(v, "column")?.to_owned();
    if let Some(levels) = v.get("levels").and_then(Value::as_array) {
        let levels: Vec<String> = levels.iter().filter_map(Value::as_str).map(str::to_owned).collect();
        if levels.is_empty() {
            return Err(bad(format!("tick at least one value of {column}")));
        }
        return Ok(FilterCondition::Levels { column, levels });
    }
    let min = v.get("min").and_then(Value::as_f64).ok_or_else(|| bad("`min` is missing"))?;
    let max = v.get("max").and_then(Value::as_f64).ok_or_else(|| bad("`max` is missing"))?;
    Ok(FilterCondition::Range { column, min: min.min(max), max: max.max(min) })
}

fn limit(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// Put `report` in place of report `i` of the request's table.
fn replace(session: &mut Session, args: &Value, report: SavedReport, label: &str) -> AgentResult<()> {
    let i = index(args, "report");
    let id = text(args, "table")?.to_owned();
    let before = vec![document(session, args)?.clone()];
    let doc = session.document_mut(&id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let table = &doc.project.table;
    // A filter that leaves no rows, or limits the study refuses, fail here.
    app_model::report_cache::computed(&report, table, &doc.project.rows).map_err(|e| AgentError::Failed(e.to_string()))?;
    *doc.project.reports.get_mut(i).ok_or_else(|| bad(format!("there is no report {i}")))? = report;
    super::super::editing::record_change(session, &before, label);
    mark_project_changed(session, &id);
    Ok(())
}

/// Mark the project holding table `id` (if any) as changed since saved.
pub(super) fn mark_project_changed(session: &mut Session, id: &str) {
    for p in session.phone_projects.values_mut() {
        if p.members.iter().any(|m| m.table == id) {
            p.changed = true;
        }
    }
}

/// `set_report_scope`: change the filter (`filter`: the whole list of
/// conditions), the switcher (`switcher`: its columns, or null to remove
/// it) or a capability study's `limits`, and run the report again.
pub(super) fn set(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let table = &doc.project.table;
    let (mut inner, mut scope): (SavedReport, ReportScope) = saved(session, args)?.clone().split_scope();
    if let Some(list) = args.get("filter") {
        let list = list.as_array().ok_or_else(|| bad("`filter` is a list of conditions"))?;
        let mut filter: Vec<FilterCondition> = Vec::new();
        for c in list {
            let c = condition(c)?;
            if table.find(c.column()).is_none() {
                return Err(bad(format!("the table has no column {:?}", c.column())));
            }
            filter.retain(|f| f.column() != c.column());
            filter.push(c);
        }
        scope.filter = filter;
    }
    if let Some(list) = args.get("switcher") {
        scope.switcher = match list {
            Value::Null => None,
            Value::Array(names) => {
                let mut out: Vec<String> = Vec::new();
                for n in names.iter().filter_map(Value::as_str) {
                    if table.find(n).is_none() {
                        return Err(bad(format!("the table has no column {n:?}")));
                    }
                    if !out.iter().any(|o| o == n) {
                        out.push(n.to_owned());
                    }
                }
                // The report's own column is always one of the choices.
                if let Some(current) = inner.switch_slot().and_then(|s| table.column(s.column)) {
                    if !out.contains(&current.name) {
                        out.insert(0, current.name.clone());
                    }
                }
                (out.len() > 1).then_some(out)
            }
            _ => return Err(bad("`switcher` is a list of column names, or null")),
        };
    }
    if let Some(l) = args.get("limits") {
        let SavedReport::Capability { request } = &mut inner else {
            return Err(bad("only a capability study has specification limits"));
        };
        request.limits.lower = limit(l, "lower");
        request.limits.upper = limit(l, "upper");
        request.limits.target = limit(l, "target");
    }
    replace(session, args, inner.with_scope(scope), "Change report filter")?;
    show(session, args)
}

/// `switch_report_column`: show the report on another of its switcher's
/// columns.
pub(super) fn switch(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let table = &doc.project.table;
    let name = text(args, "column")?;
    let column = table.find(name).ok_or_else(|| bad(format!("the table has no column {name:?}")))?;
    let report = saved(session, args)?;
    if !report.switch_candidates(table).contains(&column) {
        return Err(bad(format!("the report cannot switch to {name}")));
    }
    let switched =
        report.switched_to(column, table).ok_or_else(|| bad(format!("the report cannot switch to {name}")))?;
    replace(session, args, switched, "Switch report column")?;
    show(session, args)
}

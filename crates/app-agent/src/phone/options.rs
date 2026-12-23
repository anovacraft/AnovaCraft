//! Each report's options menu on the iPhone: the report's on/off display
//! settings (the desktop's "Show in report" switches: extra tables, plots,
//! tests and the Response Explorer) read from its saved settings, and the
//! change of one, which runs the report again through `update_report`.
//!
//! A switch is any on/off setting inside the report's `options` or named
//! `show_…`, except plot styling. Labels are the desktop menu's; a setting without
//! one is named from its key.

use std::sync::{Mutex, PoisonError};

use app_model::report_cache::Kept;
use serde_json::{Value, json};

use crate::{AgentError, AgentResult, Session};

/// The profiler switches, in the order the menu lists them (before the rest).
const PROFILER_KEYS: &[&str] = &["show_profiler", "show_surface_profiler", "show_surface_observed", "show_observed"];

/// Settings that style plots rather than choose what the report shows.
const LEFT_OUT: &[&str] = &["show_title"];
const STYLE_KEYS: &[&str] = &["style", "axes", "plot_style", "filter", "scope", "explain"];

/// The desktop menu's label for `key` in a report of `analysis`.
pub(super) fn label(analysis: &str, key: &str, settings: &Value, doc: &stat_script::OpenDocument) -> String {
    let fixed = match key {
        "show_anova" => "Analysis of variance",
        "show_band" => "Confidence bands",
        "show_surface_profiler" => "3-D surface profiler",
        "show_surface_observed" | "show_observed" => "Observed data in the 3-D surface",
        "show_box_cox" => "Box–Cox transformation (positive data)",
        "show_box_plot" => "Box plot",
        "show_cells" => "Cell summary table",
        "show_coefficients" => "Coefficient table",
        "show_confidence_band" => "Confidence band",
        "show_confidence_limits" => "Confidence limits for parameters",
        "show_diagnostics" => "Influence diagnostics (leverage, Cook's distance)",
        "show_dispersion_chart" => "Dispersion chart",
        "show_drift" => "Drift chart",
        "show_effect_sizes" => "Effect sizes (η², partial η², ω², Cohen's f)",
        "show_equal_variances" => "Tests of equal variances (Levene, Brown–Forsythe, Bartlett)",
        "show_fit_plot" => "Fit plot",
        "show_lognormal" => "Lognormal fit (dotted)",
        "show_normal_fit" => "Normal fit and normality tests",
        "show_operator_plot" => "Measurements by operator",
        "show_part_plot" => "Measurements by part",
        "show_quantile_plot" => "Normal quantile plot",
        "show_quantiles" => "Quantiles",
        "show_ranges" => "Ranges view (range within each cell, with limits)",
        "show_residual_plot" => "Residual plot",
        "show_residual_tests" => "Residual tests (Durbin–Watson, Breusch–Pagan)",
        "show_ridge" => "Ridge tables (maximum and minimum response)",
        "show_robust" => "Robust estimates",
        "show_stem_leaf" => "Stem and leaf",
        "show_table" => "Product-limit table",
        "show_values" => "Individual values",
        "show_violation_table" => "Table of flagged points",
        "show_weibull" => "Weibull fit (dashed)",
        "show_zones" => "1σ and 2σ zone lines",
        "linear_trend" => "Linear trend across ordered levels",
        "percent_scale" => "Bar heights as percentages of the total",
        "risk_censored" => "Also count censored rows",
        "risk_table" => "Number at risk under the curves",
        "trend" => "Log-rank test for trend (groups in order)",
        "summary" => "Summary page layout",
        "show_profiler" => {
            return match analysis {
                "functional-data" => "Curve Explorer".into(),
                "stepwise" => "Response Explorer for the selected model".into(),
                "mixed-model" => "Response Explorer (population level)".into(),
                _ => "Response Explorer".into(),
            };
        }
        "show_run_chart" => {
            return if analysis.starts_with("gauge") { "Gauge run chart" } else { "Run chart of every value" }.into();
        }
        "show_chart" => {
            let censored = settings.get("censor").is_some_and(|c| !c.is_null());
            let column = settings.get("column").and_then(Value::as_str).unwrap_or_default();
            let continuous = doc
                .project
                .table
                .columns()
                .iter()
                .find(|c| c.name == column)
                .is_some_and(|c| c.level == stat_data::MeasurementLevel::Continuous);
            return if censored {
                "Distribution function plot"
            } else if continuous {
                "Histogram"
            } else {
                "Frequency chart"
            }
            .into();
        }
        _ => "",
    };
    if !fixed.is_empty() {
        return fixed.into();
    }
    let words = key.trim_start_matches("show_").replace('_', " ");
    let mut c = words.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// Every switch in `settings`: (path, value), the path's parts joined by
/// dots.
pub(super) fn switches(settings: &Value, path: &str, in_options: bool, out: &mut Vec<(String, bool)>) {
    let Value::Object(members) = settings else { return };
    for (k, v) in members {
        let here = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        match v {
            Value::Bool(on) if (in_options || k.starts_with("show_")) && !LEFT_OUT.contains(&k.as_str()) => {
                out.push((here, *on));
            }
            Value::Object(_) if !STYLE_KEYS.contains(&k.as_str()) => {
                switches(v, &here, in_options || k == "options", out);
            }
            _ => {}
        }
    }
}

fn settings_of(session: &Session, args: &Value) -> AgentResult<(Value, usize)> {
    let doc = super::document(session, args)?;
    let i = super::index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| AgentError::InvalidArguments(format!("{:?} has no report {i}", doc.project.table.name())))?;
    Ok((crate::read::to_value(&app_model::project::report_to_json(saved, &doc.project.table)), i))
}

/// `report_options`: the report's switches as `key` (a dotted path into
/// its settings), `label` and `on`, in the settings' order.
pub(crate) fn report_options(session: &Session, args: &Value) -> AgentResult<Value> {
    let (settings, _) = settings_of(session, args)?;
    let doc = super::document(session, args)?;
    let analysis = settings.get("analysis").and_then(Value::as_str).unwrap_or_default();
    // A scoped report's own settings sit under `report`.
    let own = settings.get("report").filter(|r| r.is_object()).unwrap_or(&settings);
    let mut found = Vec::new();
    switches(&settings, "", false, &mut found);
    // The profilers come first, so a long menu does not hide them.
    let rank = |key: &str| {
        let last = key.rsplit('.').next().unwrap_or(key);
        PROFILER_KEYS.iter().position(|k| *k == last).unwrap_or(PROFILER_KEYS.len())
    };
    found.sort_by_key(|(key, _)| rank(key));
    let list: Vec<Value> = found
        .into_iter()
        .map(|(key, on)| {
            let last = key.rsplit('.').next().unwrap_or(&key).to_owned();
            json!({ "key": key, "label": label(analysis, &last, own, doc), "on": on })
        })
        .collect();
    Ok(json!({ "switches": list }))
}

/// `set_report_option`: turn the switch at `key` to `on` and run the report
/// again with its new settings.
pub(crate) fn set_report_option(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (mut settings, i) = settings_of(session, args)?;
    let key = super::text(args, "key")?;
    let on = args.get("on").and_then(Value::as_bool).ok_or_else(|| AgentError::InvalidArguments("`on` is missing".into()))?;
    let mut at = &mut settings;
    let parts: Vec<&str> = key.split('.').collect();
    for part in &parts[..parts.len() - 1] {
        at = at.get_mut(*part).ok_or_else(|| AgentError::InvalidArguments(format!("the report has no setting {key:?}")))?;
    }
    let last = parts[parts.len() - 1];
    match at.get_mut(last) {
        Some(v @ Value::Bool(_)) => *v = json!(on),
        _ => return Err(AgentError::InvalidArguments(format!("the report has no switch {key:?}"))),
    }
    let table = super::text(args, "table")?.to_owned();
    session.call("update_report", &json!({ "table": table, "report": i, "settings": settings }))?;
    Ok(json!({ "report": i }))
}

/// `report_columns`: the columns the report offers to add to its table
/// (the desktop's "Save …" items: predicted values, residuals, prediction
/// formulas, scores, …) as `key`, `label` and `name`.
pub(crate) fn report_columns(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let i = super::index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| AgentError::InvalidArguments(format!("{:?} has no report {i}", doc.project.table.name())))?;
    static KEPT: Mutex<Kept<Vec<app_model::ReportColumn>>> = Mutex::new(Kept::new());
    let kept = || KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let known = kept().get(saved, table, rows);
    let offered = known.unwrap_or_else(|| {
        // A report that no longer runs offers nothing rather than failing the menu.
        let offered = std::sync::Arc::new(app_model::report_columns(saved, table, rows).unwrap_or_default());
        kept().put(saved, table, rows, std::sync::Arc::clone(&offered));
        offered
    });
    let list: Vec<Value> =
        offered.iter().map(|c| json!({ "key": c.key, "label": c.label, "name": c.name })).collect();
    Ok(json!({ "columns": list }))
}

/// `save_report_columns`: add the report's columns with the given `keys` to
/// its table, as one step on the phone's undo list.
pub(crate) fn save_report_columns(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let table = super::text(args, "table")?.to_owned();
    let i = super::index(args, "report");
    let keys = args.get("keys").cloned().unwrap_or_else(|| json!([]));
    if keys.as_array().is_none_or(Vec::is_empty) {
        return Err(AgentError::InvalidArguments("`keys` names no columns".into()));
    }
    let label = if keys.as_array().is_some_and(|k| k.len() == 1) { "Save column" } else { "Save columns" };
    let outcome = super::editing::call_tool(
        session,
        "save_report_columns",
        &json!({ "table": table, "report": i, "columns": keys }),
        label,
    )?;
    Ok(json!({ "added": outcome.data["added"] }))
}

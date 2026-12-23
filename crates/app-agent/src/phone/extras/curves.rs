//! Assay curve templates on the iPhone: the templates by kind of experiment
//! with everything a form needs to ask (columns, constants, parameters with
//! default bounds and sharing, the standard-curve acceptance limits), and
//! running one as the desktop's Curve templates dialog does
//! ([`app_model::curve_templates`]): a nonlinear regression with the
//! template's formula and starting values from the data.
//!
//! `run_curve_template` takes `table`, `template` (key), `response`, `x`
//! (column names), optional `second`, `group` (data sets), `dilution`,
//! `standard` (relative potency), `constants` (numbers or null, in the
//! template's order), `parameters` (`[{name, start, lower, upper, shared}]`,
//! null values for the automatic start or no bound), `weighting`
//! (`equal`, `inverse_y2`, `inverse_y` or `column` with `weight_column`),
//! `cv_limit`, `tolerance`, `end_tolerance`, `min_percent`, `min_levels`,
//! `level` and `profile`.

use app_model::SavedReport;
use app_model::curve_templates::{CurveTemplate, DataSets, Extra, SecondKind, TemplateGroup, TemplateSettings};
use app_model::nonlinear_analysis::Weighting;
use serde_json::{Value, json};
use stat_data::DataTable;

use super::super::{bad, report, text};
use crate::{AgentError, AgentResult, Session};

fn bound(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

fn template_json(t: CurveTemplate) -> Value {
    let second = t.second().map(|s| json!({ "label": s.label, "indicator": s.kind == SecondKind::Indicator }));
    let data_sets = match t.data_sets() {
        DataSets::Optional => json!({ "required": false, "label": "Data sets" }),
        DataSets::Required(label) => json!({ "required": true, "label": label }),
    };
    let constants: Vec<Value> = t
        .all_constants()
        .iter()
        .map(|c| json!({ "key": c.key, "label": c.label, "default": bound(c.default), "required": c.required }))
        .collect();
    let parameters: Vec<Value> = t
        .parameters()
        .iter()
        .map(|p| {
            json!({ "name": p.name, "meaning": p.meaning, "lower": bound(p.lower), "upper": bound(p.upper), "shared": p.shared })
        })
        .collect();
    let weighting = match t.default_weighting() {
        Weighting::InverseResponseSquared => "inverse_y2",
        Weighting::InverseResponse => "inverse_y",
        Weighting::Equal | Weighting::Column(_) => "equal",
    };
    let extra = match t.extra() {
        Extra::None => "none",
        Extra::StandardCurve => "standard_curve",
        Extra::Mechanism => "mechanism",
        Extra::Schild => "schild",
        Extra::Potency => "potency",
    };
    json!({
        "key": t.key(),
        "label": t.label(),
        "equation": t.equation(),
        "description": t.description(),
        "x": t.x_label(),
        "y": t.y_label(),
        "second": second,
        "data_sets": data_sets,
        "constants": constants,
        "parameters": parameters,
        "weighting": weighting,
        "extra": extra,
    })
}

/// `curve_templates`: every template, by kind of experiment, with the
/// acceptance limits' defaults.
pub(super) fn list() -> Value {
    let groups: Vec<Value> = TemplateGroup::ALL
        .iter()
        .map(|&g| json!({ "label": g.label(), "templates": CurveTemplate::of_group(g).map(template_json).collect::<Vec<_>>() }))
        .collect();
    let d = TemplateSettings::new(CurveTemplate::of_group(TemplateGroup::ALL[0]).next().expect("a template"), 0);
    json!({
        "groups": groups,
        "defaults": {
            "cv_limit": d.cv_limit,
            "tolerance": d.acceptance.tolerance_percent,
            "end_tolerance": d.acceptance.end_tolerance_percent,
            "min_percent": 100.0 * d.acceptance.min_fraction,
            "min_levels": d.acceptance.min_levels,
        },
    })
}

fn column(table: &DataTable, args: &Value, key: &str) -> AgentResult<Option<usize>> {
    match args.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(name) => table.find(name).map(Some).ok_or_else(|| bad(format!("the table has no column {name:?}"))),
    }
}

fn number(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(Value::as_f64).filter(|v| v.is_finite())
}

/// The nonlinear regression the request describes, as the desktop dialog
/// builds it.
fn request(table: &DataTable, args: &Value) -> AgentResult<app_model::NonlinearRequest> {
    let key = text(args, "template")?;
    let t = CurveTemplate::from_key(key).ok_or_else(|| bad(format!("there is no curve template {key:?}")))?;
    let response = column(table, args, "response")?.ok_or_else(|| bad("choose the response"))?;
    let x =
        column(table, args, "x")?.ok_or_else(|| bad(format!("choose the {} column", t.x_label().to_lowercase())))?;
    if x == response {
        return Err(bad("the response and x must be different columns"));
    }
    let group = column(table, args, "group")?;
    if let DataSets::Required(label) = t.data_sets() {
        if group.is_none() {
            return Err(bad(format!("choose the {} column", label.to_lowercase())));
        }
    }
    if group.is_some_and(|g| g == response || g == x) {
        return Err(bad("the data-set column must differ from the response and x"));
    }
    let mut settings = TemplateSettings::new(t, x);
    if let Some(role) = t.second() {
        let s = column(table, args, "second")?
            .ok_or_else(|| bad(format!("choose the {} column", role.label.to_lowercase())))?;
        if s == x || s == response {
            return Err(bad(format!("the {} column must differ from the response and x", role.label.to_lowercase())));
        }
        settings.second = Some(s);
    }
    if t.extra() == Extra::StandardCurve {
        settings.dilution = column(table, args, "dilution")?;
    }
    if t.extra() == Extra::Potency {
        settings.standard = args.get("standard").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
    }
    let given = args.get("constants").and_then(Value::as_array).cloned().unwrap_or_default();
    for (i, (spec, slot)) in t.all_constants().iter().zip(settings.constants.iter_mut()).enumerate() {
        match given.get(i) {
            Some(v) if v.is_number() => *slot = v.as_f64().unwrap_or(f64::NAN),
            Some(_) if spec.required => return Err(bad(format!("enter the {}", spec.label.to_lowercase()))),
            Some(_) => *slot = f64::NAN,
            None => {}
        }
    }
    if let Some(v) = number(args, "cv_limit") {
        settings.cv_limit = v;
    }
    if let Some(v) = number(args, "tolerance") {
        settings.acceptance.tolerance_percent = v;
    }
    if let Some(v) = number(args, "end_tolerance") {
        settings.acceptance.end_tolerance_percent = v;
    }
    if let Some(v) = number(args, "min_percent") {
        settings.acceptance.min_fraction = v / 100.0;
    }
    if let Some(v) = args.get("min_levels").and_then(Value::as_u64) {
        settings.acceptance.min_levels = usize::try_from(v).unwrap_or(usize::MAX);
    }
    let mut request = settings.request(table, response, group).map_err(|e| AgentError::Failed(e.to_string()))?;
    for p in args.get("parameters").and_then(Value::as_array).into_iter().flatten() {
        let name = text(p, "name")?;
        let Some(setting) = request.parameters.iter_mut().find(|s| s.name == name) else { continue };
        let (lower, upper) = (number(p, "lower"), number(p, "upper"));
        if let (Some(l), Some(u)) = (lower, upper) {
            if l > u {
                return Err(bad(format!("give {name} a lower bound below its upper bound")));
            }
        }
        if let Some(s) = number(p, "start") {
            setting.start = Some(s);
        }
        setting.lower = lower;
        setting.upper = upper;
        if let Some(shared) = p.get("shared").and_then(Value::as_bool) {
            setting.shared = shared;
        }
        // An automatic start outside the bounds typed here moves inside.
        if let Some(s) = setting.start {
            let s = lower.map_or(s, |l| s.max(l));
            setting.start = Some(upper.map_or(s, |u| s.min(u)));
        }
    }
    request.weighting = match args.get("weighting").and_then(Value::as_str) {
        None => request.weighting,
        Some("equal") => Weighting::Equal,
        Some("inverse_y2") => Weighting::InverseResponseSquared,
        Some("inverse_y") => Weighting::InverseResponse,
        Some("column") => {
            Weighting::Column(column(table, args, "weight_column")?.ok_or_else(|| bad("choose the weight column"))?)
        }
        Some(other) => return Err(bad(format!("unknown weighting {other:?}"))),
    };
    if let Some(level) = number(args, "level") {
        request.confidence_level = level;
    }
    if let Some(profile) = args.get("profile").and_then(Value::as_bool) {
        request.profile_intervals = profile;
    }
    Ok(request)
}

/// `run_curve_template`: fit the template as a new report of the table.
pub(super) fn run(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let doc = session.document(&id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let table = &doc.project.table;
    let request = request(table, args)?;
    let saved = SavedReport::Nonlinear { request, profilers: Default::default() };
    // Run through the analysis tool, so the step is recorded as script.
    let mut settings = crate::read::to_value(&app_model::project::report_to_json(&saved, table));
    let analysis = settings.get("analysis").and_then(Value::as_str).unwrap_or("nonlinear-regression").to_owned();
    if let Value::Object(m) = &mut settings {
        m.remove("analysis");
    }
    let before = doc.project.reports.len();
    session.call("run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }))?;
    let now = session.document(&id).map_or(0, |d| d.project.reports.len());
    if now > before {
        *session.phone_added.entry(id.clone()).or_insert(0) += 1;
    }
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let computed = report(doc, 0)?;
    Ok(json!({ "report": 0, "title": computed.title }))
}

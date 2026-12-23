//! The Response Explorer on the iPhone: the explored model's factors, the
//! current settings and one chart panel per factor showing the predicted
//! response (with its band) as that factor varies and the others stay at
//! their settings. The phone moves a factor's setting line or slider and
//! asks again with the new settings; a mixture rescales the other
//! components, so the engine applies each change
//! ([`app_model::SurfaceModel::with_setting`]) and answers the settings
//! that result.

use app_model::explorer_model::explorer_model;
use app_model::surface_profiler::{ProfileFactorKind, profile, settings_fit};
use app_model::{SurfaceModel, TermValue};
use serde_json::{Value, json};

use super::chart::panel_json;
use crate::{AgentError, AgentResult, Session};

/// Settings as numbers: a continuous factor's value, or a categorical
/// factor's level index.
pub(super) fn settings_json(settings: &[TermValue]) -> Value {
    Value::Array(
        settings
            .iter()
            .map(|v| match v {
                TermValue::Number(x) => json!(x),
                TermValue::Level(l) => json!(l),
            })
            .collect(),
    )
}

/// Settings read from numbers by the model's factors (`None` when they do
/// not fit, such as after the model changed).
pub(super) fn read_settings(model: &dyn SurfaceModel, given: &Value) -> Option<Vec<TermValue>> {
    let list = given.as_array()?;
    let factors = model.profile_factors();
    if list.len() != factors.len() {
        return None;
    }
    let settings: Option<Vec<TermValue>> = factors
        .iter()
        .zip(list)
        .map(|(f, v)| {
            let x = v.as_f64()?;
            Some(match f.kind {
                ProfileFactorKind::Continuous { .. } => TermValue::Number(x),
                ProfileFactorKind::Categorical { .. } => TermValue::Level(x.max(0.0).round() as usize),
            })
        })
        .collect();
    settings.filter(|s| settings_fit(model, s))
}

/// `explorer`: `table`, `report`, optional `settings` (from an earlier
/// answer) and `set` (`factor` index and `value`) to change one factor.
/// Answers `title`, `response`, `factors`, `settings`, `defaults` (the
/// starting settings Reset returns to), `predicted`,
/// `interval` and `level` (the confidence interval at the settings, when
/// the model gives one), `note` and `panels` (chart panels, one per
/// factor). `explorer: null` when the report shows no explorer.
pub(crate) fn explorer(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let i = super::index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| AgentError::InvalidArguments(format!("{:?} has no report {i}", doc.project.table.name())))?;
    let Some(e) = explorer_model(saved, &doc.project.table, &doc.project.rows)
        .map_err(|err| AgentError::Failed(format!("the model could not be fitted: {err}")))?
    else {
        return Ok(json!({ "explorer": null }));
    };
    let model = e.model.as_ref();
    let mut settings = args
        .get("settings")
        .and_then(|s| read_settings(model, s))
        .unwrap_or_else(|| model.default_profile_settings());
    let factors = model.profile_factors();
    if let Some(set) = args.get("set") {
        let j = set.get("factor").and_then(Value::as_u64).and_then(|j| usize::try_from(j).ok());
        let x = set.get("value").and_then(Value::as_f64);
        if let (Some(j), Some(x)) = (j, x) {
            if let Some(f) = factors.get(j) {
                let value = match &f.kind {
                    ProfileFactorKind::Continuous { range: (lo, hi) } => TermValue::Number(x.clamp(*lo, *hi)),
                    ProfileFactorKind::Categorical { levels } => {
                        TermValue::Level((x.max(0.0).round() as usize).min(levels.len().saturating_sub(1)))
                    }
                };
                let next = model.with_setting(&settings, j, value);
                if settings_fit(model, &next) {
                    settings = next;
                }
            }
        }
    }
    let p = profile(model, &settings).map_err(|err| AgentError::Failed(err.to_string()))?;
    let factors_json: Vec<Value> = factors
        .iter()
        .map(|f| match &f.kind {
            ProfileFactorKind::Continuous { range } => {
                json!({ "name": f.name, "kind": "continuous", "range": [range.0, range.1] })
            }
            ProfileFactorKind::Categorical { levels } => json!({ "name": f.name, "kind": "categorical", "levels": levels }),
        })
        .collect();
    let panels: Vec<Value> =
        app_model::report_figure::profile_chart_panels(&p).into_iter().map(panel_json).collect();
    let finite = |x: f64| if x.is_finite() { json!(x) } else { Value::Null };
    Ok(json!({
        "explorer": {
            "title": e.title,
            "response": p.response,
            "factors": factors_json,
            "settings": settings_json(&settings),
            "defaults": settings_json(&model.default_profile_settings()),
            "predicted": finite(p.predicted),
            "interval": p.confidence_interval.map(|(lo, hi)| json!([finite(lo), finite(hi)])),
            "level": p.confidence_level,
            "note": p.note,
            "panels": panels,
        }
    }))
}

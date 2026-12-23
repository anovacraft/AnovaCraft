//! The several-responses panel on the iPhone: the linked Response Explorer
//! (one row of panels per response, then the overall desirability), the
//! goals, the constraints on the factors, the best-settings and
//! robust-settings searches and the simulation setup, as the desktop's
//! report shows them between its sections.
//!
//! The analysis is [`app_model::MultipleResponsesAnalysis`]; the goals,
//! constraints, settings and simulation are part of the report's request,
//! so a change runs the report again (`update_report`) and is saved with it.
//! Moving a factor without committing (`several` with `settings`) only
//! answers the panel at those settings.
//!
//! As on the desktop (CLAUDE.md rule 5), the best settings are found by the
//! search, the constraints are only typed in their own box, and nothing
//! here draws or lists them beside the suggested settings.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `several` | `table`, `report`, `settings`? | `several` (below) |
//! | `several_set` | `table`, `report`, any of `settings`, `goals`, `constraints`, `simulation` (null turns it off) | `several` |
//! | `several_best` | `table`, `report`, `settings`? | `solutions`: `settings`, `overall` |
//! | `several_robust` | `table`, `report`, `settings`? | `several` at the robust settings (saved) |
//! | `several_save_runs` | `table`, `report`, `settings`? | `tables` (the simulated runs, opened) |
//! | `several_figure` | `table`, `report`, `settings`?, `path` | `path` |
//!
//! `several` answers `responses`, `factors` (as the explorer's), `settings`,
//! `defaults`, `predicted`, `desirability` (null without a goal), `overall`,
//! `has_goal`, `goals` (`goal`: maximize, minimize, target or none, `low`,
//! `high`, `target`, `importance`, `shape`, `shape_above`), `rmse`,
//! `constraints` (the text), `simulation` (`runs`, `seed`, `factors`:
//! `variation` and `spread`, `noise`, `limits` as `[low, high]` with nulls,
//! `region`: `[low, high]` per factor or null; null when off), `rows` (one
//! per profile: `response`, `predicted`, `interval`, `panels`) and `level`.

use app_model::multiple_responses::MAX_RUNS;
use app_model::report_figure::{FigureLayout, linked_profile_figure};
use app_model::surface_profiler::ProfileFactorKind;
use app_model::{
    Desirability, FactorVariation, Goal, MultipleResponsesAnalysis, MultipleResponsesRequest, SavedReport,
    SimulationSetup, TermValue,
};
use serde_json::{Value, json};

use super::super::chart::panel_json;
use super::super::explorer::settings_json;
use super::{bad, format_of, saved, write};
use crate::{AgentError, AgentResult, Session};

pub(super) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "several" => {
            let (_, analysis) = fitted(session, args)?;
            panel(&analysis)
        }
        "several_set" => set(session, args),
        "several_best" => {
            let (_, analysis) = fitted(session, args)?;
            let best = analysis.best_settings().map_err(|e| AgentError::Failed(e.to_string()))?;
            let list: Vec<Value> = best
                .iter()
                .map(|s| json!({ "settings": settings_json(&s.settings), "overall": finite(s.overall) }))
                .collect();
            Ok(json!({ "solutions": list }))
        }
        "several_robust" => {
            let (_, analysis) = fitted(session, args)?;
            let robust = analysis.robust_settings().map_err(|e| AgentError::Failed(e.to_string()))?;
            let mut request = analysis.request().clone();
            request.settings = analysis.to_request_settings(&robust);
            save(session, args, request)
        }
        "several_save_runs" => {
            let (_, analysis) = fitted(session, args)?;
            let sim = analysis.simulate(analysis.settings()).map_err(|e| AgentError::Failed(e.to_string()))?;
            let table = analysis.simulation_table(&sim).map_err(|e| AgentError::Failed(e.to_string()))?;
            let id = session.add_project(app_model::Project {
                rows: stat_data::RowStateManager::new(table.n_rows()),
                table,
                reports: Vec::new(),
                origin: None,
                external: None,
                scripts: Vec::new(),
            });
            let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the table did not open".into()))?;
            Ok(json!({ "tables": [super::super::table_json(session, doc)] }))
        }
        "several_figure" => {
            let path = super::super::text(args, "path")?;
            let format = format_of(path)?;
            let (_, analysis) = fitted(session, args)?;
            let profiles =
                analysis.profiles(analysis.settings()).map_err(|e| AgentError::Failed(e.to_string()))?;
            let across = profiles.first().map_or(1, |p| p.panels.len()).max(1) as f64;
            let down = profiles.len().max(1) as f64;
            let k = FigureLayout::POINTS_PER_PIXEL;
            let layout = FigureLayout::matching_screen(190.0 * across / k, 130.0 * down / k, None);
            write(path, &linked_profile_figure(&profiles, "Linked Response Explorer", format, layout))
        }
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn finite(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

/// The report's request.
fn request_of(session: &Session, args: &Value) -> AgentResult<MultipleResponsesRequest> {
    let doc = super::super::document(session, args)?;
    let (_, saved) = saved(doc, args)?;
    match saved {
        SavedReport::MultipleResponses { request } => Ok((**request).clone()),
        _ => Err(bad("this report is not a several-responses report")),
    }
}

/// Settings read from numbers by the analysis's factors (`None` when they
/// do not fit).
fn read_settings(analysis: &MultipleResponsesAnalysis, given: &Value) -> Option<Vec<TermValue>> {
    let list = given.as_array()?;
    let factors = analysis.factors();
    if list.len() != factors.len() {
        return None;
    }
    let settings: Option<Vec<TermValue>> = factors
        .iter()
        .zip(list)
        .map(|(f, v)| {
            let x = v.as_f64()?;
            Some(match &f.kind {
                ProfileFactorKind::Continuous { range: (lo, hi) } => TermValue::Number(x.clamp(*lo, *hi)),
                ProfileFactorKind::Categorical { levels } => {
                    TermValue::Level((x.max(0.0).round() as usize).min(levels.len().saturating_sub(1)))
                }
            })
        })
        .collect();
    settings.filter(|s| analysis.settings_fit(s))
}

/// The report's analysis, at `settings` when given and they fit.
fn fitted(session: &Session, args: &Value) -> AgentResult<(MultipleResponsesRequest, MultipleResponsesAnalysis)> {
    let request = request_of(session, args)?;
    let doc = super::super::document(session, args)?;
    let mut analysis = MultipleResponsesAnalysis::run(&doc.project.table, &doc.project.rows, &request)
        .map_err(|e| AgentError::Failed(format!("the models could not be fitted: {e}")))?;
    if let Some(s) = args.get("settings").and_then(|s| read_settings(&analysis, s)) {
        analysis.set_settings(&s);
    }
    Ok((request, analysis))
}

fn goal_json(d: &Desirability) -> Value {
    let (goal, target) = match d.goal {
        Goal::Maximize => ("maximize", None),
        Goal::Minimize => ("minimize", None),
        Goal::Target(t) => ("target", Some(t)),
        Goal::None => ("none", None),
    };
    json!({
        "goal": goal,
        "low": finite(d.low),
        "high": finite(d.high),
        "target": target.map(finite),
        "importance": d.importance,
        "shape": d.shape,
        "shape_above": d.shape_above,
    })
}

fn simulation_json(s: &SimulationSetup) -> Value {
    let limit = |l: Option<f64>| l.map_or(Value::Null, finite);
    json!({
        "runs": s.runs,
        "seed": s.seed,
        "factors": s.factors.iter().map(|v| json!({ "variation": v.key(), "spread": v.spread() })).collect::<Vec<_>>(),
        "noise": s.noise,
        "limits": s.limits.iter().map(|(lo, hi)| json!([limit(*lo), limit(*hi)])).collect::<Vec<_>>(),
        "region": s.region.as_ref().map(|r| r.iter().map(|(lo, hi)| json!([lo, hi])).collect::<Vec<_>>()),
    })
}

/// The panel at the analysis's current settings.
fn panel(analysis: &MultipleResponsesAnalysis) -> AgentResult<Value> {
    let settings = analysis.settings();
    let predicted = analysis.predict(settings);
    let (d, overall) = analysis.desirability(&predicted);
    let profiles = analysis.profiles(settings).map_err(|e| AgentError::Failed(e.to_string()))?;
    let factors: Vec<Value> = analysis
        .factors()
        .iter()
        .map(|f| match &f.kind {
            ProfileFactorKind::Continuous { range } => {
                json!({ "name": f.name, "kind": "continuous", "range": [range.0, range.1] })
            }
            ProfileFactorKind::Categorical { levels } => json!({ "name": f.name, "kind": "categorical", "levels": levels }),
        })
        .collect();
    let rows: Vec<Value> = profiles
        .iter()
        .map(|p| {
            json!({
                "response": p.response,
                "predicted": finite(p.predicted),
                "interval": p.confidence_interval.map(|(lo, hi)| json!([finite(lo), finite(hi)])),
                "panels": app_model::report_figure::profile_chart_panels(p).into_iter().map(panel_json).collect::<Vec<_>>(),
            })
        })
        .collect();
    let request = analysis.request();
    Ok(json!({
        "several": {
            "responses": analysis.response_names(),
            "factors": factors,
            "settings": settings_json(settings),
            "defaults": settings_json(analysis.default_settings()),
            "predicted": predicted.iter().map(|y| finite(*y)).collect::<Vec<_>>(),
            "desirability": d.iter().map(|y| finite(*y)).collect::<Vec<_>>(),
            "overall": finite(overall),
            "has_goal": analysis.has_goal(),
            "goals": analysis.goals().iter().map(goal_json).collect::<Vec<_>>(),
            "rmse": analysis.models().iter().map(|m| finite(m.root_mean_square_error())).collect::<Vec<_>>(),
            "constraints": request.constraints,
            "simulation": request.simulation.as_ref().map(simulation_json),
            "rows": rows,
            "level": profiles.iter().find_map(|p| p.confidence_level),
        }
    }))
}

fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// A goal read from [`goal_json`]'s form, starting from `now`.
fn read_goal(v: &Value, now: Desirability) -> AgentResult<Desirability> {
    let mut d = now;
    d.low = number(v, "low").unwrap_or(d.low);
    d.high = number(v, "high").unwrap_or(d.high);
    d.importance = number(v, "importance").unwrap_or(d.importance);
    d.shape = number(v, "shape").unwrap_or(d.shape);
    d.shape_above = number(v, "shape_above").unwrap_or(d.shape_above);
    if let Some(goal) = v.get("goal").and_then(Value::as_str) {
        d.goal = match goal {
            "maximize" => Goal::Maximize,
            "minimize" => Goal::Minimize,
            "target" => {
                let middle = 0.5 * (d.low + d.high);
                let kept = match now.goal {
                    Goal::Target(t) => t,
                    _ => middle,
                };
                Goal::Target(number(v, "target").unwrap_or(kept))
            }
            "none" => Goal::None,
            other => return Err(bad(format!("unknown goal {other:?}"))),
        };
    }
    Ok(d)
}

fn read_simulation(v: &Value, request: &MultipleResponsesRequest) -> AgentResult<SimulationSetup> {
    let mut s = request
        .simulation
        .clone()
        .unwrap_or_else(|| SimulationSetup::new(request.predictors.len(), request.responses.len()));
    if let Some(runs) = v.get("runs").and_then(Value::as_u64) {
        s.runs = usize::try_from(runs).unwrap_or(MAX_RUNS).clamp(100, MAX_RUNS);
    }
    if let Some(seed) = v.get("seed").and_then(Value::as_u64) {
        s.seed = seed;
    }
    if let Some(list) = v.get("factors").and_then(Value::as_array) {
        if list.len() != s.factors.len() {
            return Err(bad("give one variation per factor"));
        }
        for (slot, f) in s.factors.iter_mut().zip(list) {
            let key = f.get("variation").and_then(Value::as_str).unwrap_or("fixed");
            let spread = number(f, "spread").unwrap_or(0.0).max(0.0);
            *slot = FactorVariation::from_key(key, spread).ok_or_else(|| bad(format!("unknown variation {key:?}")))?;
        }
    }
    if let Some(list) = v.get("noise").and_then(Value::as_array) {
        if list.len() != s.noise.len() {
            return Err(bad("give one noise SD per response"));
        }
        for (slot, x) in s.noise.iter_mut().zip(list) {
            *slot = x.as_f64().filter(|x| x.is_finite()).unwrap_or(0.0).max(0.0);
        }
    }
    if let Some(list) = v.get("limits").and_then(Value::as_array) {
        if list.len() != s.limits.len() {
            return Err(bad("give limits for every response"));
        }
        for (slot, l) in s.limits.iter_mut().zip(list) {
            let at = |k: usize| l.get(k).and_then(Value::as_f64).filter(|x| x.is_finite());
            let (lo, hi) = (at(0), at(1));
            if let (Some(lo), Some(hi)) = (lo, hi) {
                if lo >= hi {
                    return Err(bad("each lower specification limit must be below its upper limit"));
                }
            }
            *slot = (lo, hi);
        }
    }
    match v.get("region") {
        Some(Value::Null) => s.region = None,
        Some(Value::Array(list)) => {
            if list.len() != s.factors.len() {
                return Err(bad("give the region's low and high for every factor"));
            }
            let mut region = Vec::with_capacity(list.len());
            for r in list {
                let at = |k: usize| r.get(k).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(0.0);
                let (lo, hi) = (at(0), at(1));
                region.push(if hi < lo { (hi, lo) } else { (lo, hi) });
            }
            s.region = Some(region);
        }
        _ => {}
    }
    Ok(s)
}

/// `several_set`: change any of the settings, goals, constraints and
/// simulation, then run the report again.
fn set(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (mut request, analysis) = fitted(session, args)?;
    if args.get("settings").is_some() {
        request.settings = analysis.request().settings.clone();
    }
    if let Some(list) = args.get("goals").and_then(Value::as_array) {
        let names = analysis.response_names();
        let now = analysis.goals();
        if list.len() != now.len() {
            return Err(bad("give one goal per response"));
        }
        let mut goals = Vec::with_capacity(list.len());
        for ((v, d), name) in list.iter().zip(now).zip(&names) {
            let g = read_goal(v, *d)?;
            g.validate().map_err(|e| bad(format!("{name}: {e}")))?;
            goals.push(Some(g));
        }
        request.goals = goals;
    }
    if let Some(text) = args.get("constraints").and_then(Value::as_str) {
        if !text.trim().is_empty() {
            let continuous: Vec<stat_doe::Factor> = analysis
                .factors()
                .iter()
                .filter_map(|f| match f.kind {
                    ProfileFactorKind::Continuous { range: (lo, hi) } => {
                        Some(stat_doe::Factor::new(f.name.clone(), lo, hi))
                    }
                    ProfileFactorKind::Categorical { .. } => None,
                })
                .collect();
            if continuous.is_empty() {
                return Err(bad("constraints need continuous factors"));
            }
            stat_doe::Region::parse(text, &continuous).map_err(|e| bad(e.to_string()))?;
        }
        text.clone_into(&mut request.constraints);
    }
    match args.get("simulation") {
        Some(Value::Null) => request.simulation = None,
        Some(v @ Value::Object(_)) => request.simulation = Some(read_simulation(v, &request)?),
        _ => {}
    }
    save(session, args, request)
}

/// Save `request` as the report's and run it again; answer the panel.
fn save(session: &mut Session, args: &Value, request: MultipleResponsesRequest) -> AgentResult<Value> {
    let doc = super::super::document(session, args)?;
    let (i, _) = saved(doc, args)?;
    let report = SavedReport::MultipleResponses { request: Box::new(request) };
    let settings = crate::read::to_value(&app_model::project::report_to_json(&report, &doc.project.table));
    let table = super::super::text(args, "table")?.to_owned();
    session.call("update_report", &json!({ "table": table, "report": i, "settings": settings }))?;
    let without = json!({ "table": table, "report": i });
    let (_, analysis) = fitted(session, &without)?;
    panel(&analysis)
}

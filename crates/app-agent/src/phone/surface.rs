//! The 3-D surface profiler on the iPhone: a fitted model's predicted
//! response over a grid of two continuous factors (the others held at the
//! Response Explorer's settings), with its contour levels, the contour
//! segments inside each grid cell (drawn on the surface), the floor map's
//! contour lines, the current setting and, when the report asks, the
//! observed rows. The phone projects and shades the mesh itself, so
//! turning the view needs no engine call.

use app_model::explorer_model::{surface_model, surface_shows_observed};
use app_model::surface_profiler::{ProfileFactorKind, add_observations, surface_mesh};
use serde_json::{Value, json};

use super::explorer::{read_settings, settings_json};
use crate::{AgentError, AgentResult, Session};

fn num(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

/// `surface`: `table`, `report`, optional `settings` (as the explorer
/// answers them), `x` and `y` (factor indices; the first two continuous
/// factors by default), `resolution` (grid divisions, 4–40, default 24) and
/// `levels` (about this many contour levels, 0–20, default 8). Also answers
/// `all_factors` (every factor, as the explorer's) and `defaults` (the
/// starting settings). Answers
/// `surface: null` when the report shows no 3-D profiler.
pub(crate) fn surface(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let i = super::index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| AgentError::InvalidArguments(format!("{:?} has no report {i}", doc.project.table.name())))?;
    let Some(e) = surface_model(saved, &doc.project.table, &doc.project.rows)
        .map_err(|err| AgentError::Failed(format!("the model could not be fitted: {err}")))?
    else {
        return Ok(json!({ "surface": null }));
    };
    let model = e.model.as_ref();
    let factors = model.profile_factors();
    let continuous: Vec<usize> =
        factors.iter().enumerate().filter(|(_, f)| f.is_continuous()).map(|(j, _)| j).collect();
    let pick = |key: &str, fallback: usize| {
        args.get(key)
            .and_then(Value::as_u64)
            .and_then(|j| usize::try_from(j).ok())
            .filter(|j| continuous.contains(j))
            .unwrap_or(fallback)
    };
    let x = pick("x", continuous[0]);
    let mut y = pick("y", continuous[1]);
    if y == x {
        y = *continuous.iter().find(|&&j| j != x).unwrap_or(&continuous[1]);
    }
    let settings =
        args.get("settings").and_then(|s| read_settings(model, s)).unwrap_or_else(|| model.default_profile_settings());
    let count = |key: &str, default: u64, lo: u64, hi: u64| {
        usize::try_from(args.get(key).and_then(Value::as_u64).unwrap_or(default).clamp(lo, hi)).unwrap_or(1)
    };
    let mut mesh = surface_mesh(model, &settings, x, y, count("resolution", 24, 4, 40), count("levels", 8, 0, 20))
        .map_err(|err| AgentError::Failed(err.to_string()))?;
    if surface_shows_observed(saved) {
        add_observations(&mut mesh, model, &settings, x, y).map_err(|err| AgentError::Failed(err.to_string()))?;
        mesh.points.retain(|p| !doc.project.rows.is_hidden(p.row));
    }
    let ramp: Vec<Value> = (0..=32)
        .map(|k| {
            let c = stat_viz::palette::ColorScale::Sequential.color(f64::from(k) / 32.0, false).0;
            json!([c[0], c[1], c[2]])
        })
        .collect();
    let p3 = |p: [f64; 3]| json!([num(p[0]), num(p[1]), num(p[2])]);
    let cells: Vec<Value> = mesh
        .cell_contours
        .iter()
        .map(|segments| Value::Array(segments.iter().map(|(level, a, b)| json!([level, p3(*a), p3(*b)])).collect()))
        .collect();
    let floor: Vec<Value> = mesh
        .floor_contours
        .iter()
        .map(|(level, line)| json!([level, line.iter().map(|p| json!([num(p[0]), num(p[1])])).collect::<Vec<_>>()]))
        .collect();
    let names: Vec<Value> = factors
        .iter()
        .enumerate()
        .filter(|(_, f)| matches!(f.kind, ProfileFactorKind::Continuous { .. }))
        .map(|(j, f)| json!({ "index": j, "name": f.name }))
        .collect();
    // Every factor (as the explorer describes them), so the others' values
    // can be typed.
    let all_factors: Vec<Value> = factors
        .iter()
        .map(|f| match &f.kind {
            ProfileFactorKind::Continuous { range } => {
                json!({ "name": f.name, "kind": "continuous", "range": [range.0, range.1] })
            }
            ProfileFactorKind::Categorical { levels } => json!({ "name": f.name, "kind": "categorical", "levels": levels }),
        })
        .collect();
    Ok(json!({
        "surface": {
            "title": "3-D Response Surface",
            "response": mesh.response,
            "x": x,
            "y": y,
            "x_name": mesh.x_name,
            "y_name": mesh.y_name,
            "factors": names,
            "settings": settings_json(&settings),
            "defaults": settings_json(&model.default_profile_settings()),
            "all_factors": all_factors,
            "xs": mesh.xs,
            "ys": mesh.ys,
            "z": mesh.z.iter().map(|row| row.iter().map(|v| num(*v)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "z_range": [num(mesh.z_range.0), num(mesh.z_range.1)],
            "levels": mesh.levels,
            "cells": cells,
            "floor": floor,
            "current": p3(mesh.current),
            "points": mesh.points.iter().map(|p| json!({
                "row": p.row, "x": num(p.x), "y": num(p.y), "observed": num(p.observed), "surface": num(p.surface),
            })).collect::<Vec<_>>(),
            "ramp": ramp,
            "selected": super::chart::colour(stat_viz::palette::SELECTED),
        }
    }))
}

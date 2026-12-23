//! 3-D views and the contour look on the iPhone: the rotatable 3-D scatter
//! plot (Visualize ▸ 3-D scatter plot), the 3-D surface of a contour and
//! surface plot of data, and how a report's contour maps are drawn (filled
//! or lines, colours, levels, range, centre, opacity), as on the desktop.
//!
//! The phone projects and draws the points and the surface itself, so
//! turning the view needs no engine call; the angle it is left at is saved
//! with the report (`set_view3d`), as the desktop saves it.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `scatter3d` | `table`, `report` | `scatter`: names, ranges, points (row, position, colour, radius, shape), key, `drop_lines`, `camera` |
//! | `set_view3d` | `table`, `report`, `turn`, `tilt` (degrees) | `report` |
//! | `contour_style` | `table`, `report` | `style` (the saved form), `scales`, `levels` (automatic number), `data` (value range) |
//! | `set_contour_style` | `table`, `report`, `style` (null: the default) | `report` |
//!
//! The `surface` command answers a contour and surface plot's surface in
//! the 3-D profiler's form ([`data_surface`]).

use app_model::SavedReport;
use app_model::report_scope::{contour_style_from_json, contour_style_to_json};
use app_model::{ColorChannel, ColorValue};
use serde_json::{Value, json};
use stat_viz::palette::{ColorScale, level_style, ramp};
use stat_viz::{ContourStyle, MarkShape};

use super::chart::colour;
use super::{bad, document, index};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 4] = ["scatter3d", "set_view3d", "contour_style", "set_contour_style"];

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

fn num(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

fn shape(s: MarkShape) -> &'static str {
    match s {
        MarkShape::Circle => "circle",
        MarkShape::Square => "square",
        MarkShape::Diamond => "diamond",
        MarkShape::Up => "up",
        MarkShape::Down => "down",
        MarkShape::Plus => "plus",
        MarkShape::Cross => "cross",
        MarkShape::Asterisk => "asterisk",
    }
}

/// Smallest and largest marker radius in points (as the desktop's).
const SMALL: f32 = 3.5;
const LARGE: f32 = 10.0;

pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "scatter3d" => scatter3d(session, args),
        "set_view3d" => set_view(session, args),
        "contour_style" => contour_style(session, args),
        "set_contour_style" => set_contour_style(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn saved<'a>(session: &'a Session, args: &Value) -> AgentResult<(&'a SavedReport, usize)> {
    let doc = document(session, args)?;
    let i = index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))?;
    Ok((saved, i))
}

/// Run the report again with `saved` as its settings.
fn update(session: &mut Session, args: &Value, i: usize, saved: &SavedReport) -> AgentResult<Value> {
    let table = super::text(args, "table")?.to_owned();
    let settings = {
        let doc = document(session, args)?;
        crate::read::to_value(&app_model::project::report_to_json(saved, &doc.project.table))
    };
    session.call("update_report", &json!({ "table": table, "report": i, "settings": settings }))?;
    Ok(json!({ "report": i }))
}

// ---------------------------------------------------------------- what the report view shows

/// Members of a report's answer for its 3-D view: `scatter3d` (it shows a
/// rotatable 3-D scatter plot), `surface` and `surface_title` (a contour
/// and surface plot's 3-D surface) and `view_switches` (the 3-D view's
/// on/off settings, as `report_options` lists switches).
pub(super) fn report_members(saved: &SavedReport) -> Vec<(&'static str, Value)> {
    let prefix = if saved.scope().is_some() { "report." } else { "" };
    match saved.unscoped() {
        SavedReport::Scatter3d { options, .. } => vec![
            ("scatter3d", json!(true)),
            (
                "view_switches",
                json!([{ "key": format!("{prefix}drop_lines"), "label": "Drop lines", "on": options.drop_lines }]),
            ),
        ],
        SavedReport::DataSurface { options, .. } => {
            let switch = |key: &str, label: &str, on: bool| json!({ "key": format!("{prefix}{key}"), "label": label, "on": on });
            vec![
                ("surface", json!(options.surface)),
                ("surface_title", json!("3-D Surface")),
                (
                    "view_switches",
                    json!([
                        switch("contour_plot", "Contour plot", options.contour_plot),
                        switch("surface", "3-D surface", options.surface),
                        switch("filled", "Filled surface", options.filled),
                        switch("surface_contours", "Contour lines on the surface", options.surface_contours),
                        switch("floor_map", "Contour map on the floor", options.floor_map),
                        switch("points", "Observations", options.points),
                    ]),
                ),
            ]
        }
        _ => Vec::new(),
    }
}

/// Whether report `report` of `table` is a contour and surface plot of data
/// (its `surface` answer comes from [`data_surface`]).
pub(crate) fn is_data_surface(session: &Session, args: &Value) -> bool {
    saved(session, args).is_ok_and(|(s, _)| matches!(s.unscoped(), SavedReport::DataSurface { .. }))
}

// ---------------------------------------------------------------- 3-D scatter plot

fn scatter3d(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let (saved, _) = saved(session, args)?;
    let SavedReport::Scatter3d { request, options } = saved.unscoped() else {
        return Ok(json!({ "scatter": null }));
    };
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let a = app_model::Scatter3dAnalysis::run(table, rows, request).map_err(failed)?;
    let points: Vec<Value> = a
        .points
        .iter()
        .filter(|p| !rows.is_hidden(p.row))
        .map(|p| {
            let (color, color_shape) = match (&a.color, p.color) {
                (ColorChannel::Levels { .. }, ColorValue::Level(l)) => {
                    let (c, s) = level_style(l);
                    (c, Some(s))
                }
                (ColorChannel::Ramp { range: (lo, hi), .. }, ColorValue::Value(v)) => {
                    (ramp(if hi > lo { (v - lo) / (hi - lo) } else { 0.5 }), None)
                }
                _ => (stat_viz::palette::DEFAULT_POINT, None),
            };
            let mark = match p.shape {
                Some(l) => level_style(l).1,
                None => color_shape.unwrap_or(MarkShape::Circle),
            };
            json!({
                "row": p.row,
                "at": [num(p.at[0]), num(p.at[1]), num(p.at[2])],
                "c": colour(color),
                "r": a.radius(p.size, SMALL, LARGE),
                "shape": shape(mark),
            })
        })
        .collect();
    let shape_led = a.shape.is_some();
    let color_key = match &a.color {
        ColorChannel::None => Value::Null,
        ColorChannel::Levels { name, levels } => json!({
            "title": name,
            "levels": levels.iter().enumerate().map(|(i, l)| {
                let (c, s) = level_style(i);
                // With a shape column the colours are named with circles.
                json!({ "label": l, "c": colour(c), "shape": if shape_led { "circle" } else { shape(s) } })
            }).collect::<Vec<_>>(),
        }),
        ColorChannel::Ramp { name, range } => json!({
            "title": name,
            "min": num(range.0),
            "max": num(range.1),
            "ramp": (0..=8).map(|k| colour(ramp(f64::from(k) / 8.0))).collect::<Vec<_>>(),
        }),
    };
    let size_key = a.size.as_ref().map(|(name, (lo, hi))| json!({ "title": name, "min": num(*lo), "max": num(*hi) }));
    let shape_key = a.shape.as_ref().map(|(name, levels)| {
        json!({
            "title": name,
            "levels": levels.iter().enumerate().map(|(i, l)| json!({ "label": l, "shape": shape(level_style(i).1) })).collect::<Vec<_>>(),
        })
    });
    Ok(json!({
        "scatter": {
            "title": a.title(),
            "names": a.names,
            "ranges": a.ranges.iter().map(|(lo, hi)| json!([num(*lo), num(*hi)])).collect::<Vec<_>>(),
            "points": points,
            "color": color_key,
            "size": size_key,
            "shape": shape_key,
            "drop_lines": options.drop_lines,
            "camera": { "turn": options.camera.azimuth, "tilt": options.camera.elevation },
            "default_point": colour(stat_viz::palette::DEFAULT_POINT),
            "excluded": colour(stat_viz::palette::EXCLUDED),
            "selected": colour(stat_viz::palette::SELECTED),
        }
    }))
}

/// Keep the angle a 3-D view was turned to with its report.
fn set_view(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (saved, i) = saved(session, args)?;
    let angle = |key: &str| args.get(key).and_then(Value::as_f64).filter(|a| a.is_finite());
    let (turn, tilt) = (angle("turn").ok_or_else(|| bad("`turn` is missing"))?, angle("tilt").ok_or_else(|| bad("`tilt` is missing"))?);
    let camera = |c: &mut app_model::surface_profiler::Camera| {
        *c = app_model::surface_profiler::Camera { azimuth: 0.0, elevation: 0.0 };
        c.rotate(turn, tilt);
    };
    let (mut inner, scope) = saved.clone().split_scope();
    match &mut inner {
        SavedReport::Scatter3d { options, .. } => camera(&mut options.camera),
        SavedReport::DataSurface { options, .. } => camera(&mut options.camera),
        _ => return Err(bad("that report has no 3-D view")),
    }
    if inner == *saved.unscoped() {
        return Ok(json!({ "report": i }));
    }
    update(session, args, i, &inner.with_scope(scope))
}

// ---------------------------------------------------------------- the 3-D surface of a data surface

/// The `surface` answer for a contour and surface plot: its grid with the
/// observations, contour levels on the surface and the floor map (each only
/// when the report shows them), shaded in the report's contour colours,
/// and `wireframe` when the surface is drawn as a wireframe.
pub(crate) fn data_surface(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = document(session, args)?;
    let (saved, _) = saved(session, args)?;
    let SavedReport::DataSurface { request, options } = saved.unscoped() else {
        return Ok(json!({ "surface": null }));
    };
    if !options.surface {
        return Ok(json!({ "surface": null }));
    }
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let a = app_model::DataSurfaceAnalysis::run(table, rows, request).map_err(failed)?;
    let style = saved.scope().and_then(|s| s.contour).unwrap_or_default();
    let levels = style.levels.unwrap_or(options.levels);
    let mut mesh = a.mesh(levels).map_err(failed)?;
    mesh.points.retain(|p| !rows.is_hidden(p.row));
    let (lo, hi) = style.range.filter(|r| r.1 > r.0).unwrap_or(mesh.z_range);
    let ramp: Vec<Value> = (0..=32)
        .map(|k| {
            let v = mesh.z_range.0 + (mesh.z_range.1 - mesh.z_range.0) * f64::from(k) / 32.0;
            let c = style.scale.color(style.scale_position(v, lo, hi), false).0;
            json!([c[0], c[1], c[2]])
        })
        .collect();
    let p3 = |p: [f64; 3]| json!([num(p[0]), num(p[1]), num(p[2])]);
    let cells: Vec<Value> = if options.surface_contours {
        mesh.cell_contours
            .iter()
            .map(|segments| Value::Array(segments.iter().map(|(level, a, b)| json!([level, p3(*a), p3(*b)])).collect()))
            .collect()
    } else {
        Vec::new()
    };
    let floor: Vec<Value> = if options.floor_map {
        mesh.floor_contours
            .iter()
            .map(|(level, line)| json!([level, line.iter().map(|p| json!([num(p[0]), num(p[1])])).collect::<Vec<_>>()]))
            .collect()
    } else {
        Vec::new()
    };
    let points: Vec<Value> = if options.points {
        mesh.points
            .iter()
            .map(|p| json!({ "row": p.row, "x": num(p.x), "y": num(p.y), "observed": num(p.observed), "surface": num(p.surface) }))
            .collect()
    } else {
        Vec::new()
    };
    Ok(json!({
        "surface": {
            "title": a.title(),
            "response": mesh.response,
            "x": 0,
            "y": 1,
            "x_name": mesh.x_name,
            "y_name": mesh.y_name,
            "factors": [],
            "xs": mesh.xs,
            "ys": mesh.ys,
            "z": mesh.z.iter().map(|row| row.iter().map(|v| num(*v)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "z_range": [num(mesh.z_range.0), num(mesh.z_range.1)],
            "levels": mesh.levels,
            "cells": cells,
            "floor": floor,
            "current": [Value::Null, Value::Null, Value::Null],
            "points": points,
            "ramp": ramp,
            "selected": colour(stat_viz::palette::SELECTED),
            "wireframe": !options.filled,
            "camera": { "turn": options.camera.azimuth, "tilt": options.camera.elevation },
        }
    }))
}

// ---------------------------------------------------------------- contour look

fn scales() -> Value {
    Value::Array(ColorScale::ALL.iter().map(|s| json!({ "value": s.key(), "label": s.label() })).collect())
}

/// The first contour map among the report's sections: its automatic
/// number of levels and the surface's value range.
fn first_map(saved: &SavedReport, session: &Session, args: &Value) -> AgentResult<(usize, Option<(f64, f64)>)> {
    let doc = document(session, args)?;
    let computed = app_model::report_cache::computed(saved, &doc.project.table, &doc.project.rows)
        .map_err(|e| AgentError::Failed(format!("the report could not be computed: {e}")))?;
    computed
        .sections
        .iter()
        .find_map(|s| match &s.content {
            app_model::SectionContent::Plot(p) => p.contour.as_ref().map(|m| (m.levels, m.field.value_range())),
            _ => None,
        })
        .ok_or_else(|| bad("the report has no contour plot"))
}

fn contour_style(session: &Session, args: &Value) -> AgentResult<Value> {
    let (saved, _) = saved(session, args)?;
    let (levels, data) = first_map(saved, session, args)?;
    let style = saved.scope().and_then(|s| s.contour).unwrap_or_default();
    Ok(json!({
        "style": crate::read::to_value(&contour_style_to_json(&style)),
        "default": style == ContourStyle::default(),
        "scales": scales(),
        "levels": levels,
        "data": data.map(|(lo, hi)| json!([num(lo), num(hi)])),
    }))
}

fn set_contour_style(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (saved, i) = saved(session, args)?;
    let style = match args.get("style") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let read = contour_style_from_json(&super::files::engine_json(v)?).map_err(|e| bad(e.to_string()))?;
            (read != ContourStyle::default()).then_some(read)
        }
    };
    let (inner, mut scope) = saved.clone().split_scope();
    if scope.contour == style {
        return Ok(json!({ "report": i }));
    }
    scope.contour = style;
    update(session, args, i, &inner.with_scope(scope))
}


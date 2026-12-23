//! Interactive model views on the iPhone, beyond the Response Explorer and
//! the 3-D surface profiler themselves ([`super::explorer`],
//! [`super::surface`]):
//!
//! * model explanations of predictive model reports (partial dependence
//!   with ICE curves and Shapley values, as the desktop's ⋯ Options menu
//!   sets them), saved with the report;
//! * the explorer saved as a figure file, and any drawing the phone made
//!   itself (the 3-D surface) saved as a figure from its shapes;
//! * the several-responses panel ([`several`]): linked explorer, goals,
//!   constraints, best and robust settings, simulation.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `explain_options` | `table`, `report` | `explain`: `partial_dependence`, `centred`, `shapley`, `row` (from 0), or null when the report cannot explain |
//! | `set_explain` | `table`, `report`, any of `partial_dependence`, `centred`, `shapley`, `row` | `explain` |
//! | `explorer_figure` | `table`, `report`, `settings`?, `path` (`.png`, `.svg`, `.pdf`, `.eps`) | `path` |
//! | `scene_figure` | `shapes`, `width`, `height` (points), `title`, `path` | `path` |
//! | `several` … | see [`several`] | |

use app_model::ExplainOptions;
use app_model::explorer_model::explorer_model;
use app_model::report_figure::{FigureLayout, profile_figure};
use app_model::surface_profiler::profile;
use serde_json::{Value, json};
use stat_viz::export::{ChartPanel, Figure, Label, VectorFormat, export_chart};
use stat_viz::layer::{LinePattern, Mark, Rgba};

use super::explorer::read_settings;
use crate::{AgentError, AgentResult, Session};

mod several;

/// The commands this module answers.
pub(crate) const COMMANDS: &[&str] = &[
    "explain_options",
    "set_explain",
    "explorer_figure",
    "scene_figure",
    "several",
    "several_set",
    "several_best",
    "several_robust",
    "several_save_runs",
    "several_figure",
];

/// Run one of [`COMMANDS`].
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "explain_options" => explain_options(session, args),
        "set_explain" => set_explain(session, args),
        "explorer_figure" => explorer_figure(session, args),
        "scene_figure" => scene_figure(args),
        other => several::call(session, other, args),
    }
}

fn bad(message: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(message.into())
}

pub(super) fn saved<'a>(
    doc: &'a stat_script::OpenDocument,
    args: &Value,
) -> AgentResult<(usize, &'a app_model::SavedReport)> {
    let i = super::index(args, "report");
    let saved = doc
        .project
        .reports
        .get(i)
        .ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))?;
    Ok((i, saved))
}

/// The figure format named by `path`'s extension.
pub(super) fn format_of(path: &str) -> AgentResult<VectorFormat> {
    let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    Ok(match ext.as_str() {
        "png" => VectorFormat::Png,
        "svg" => VectorFormat::Svg,
        "pdf" => VectorFormat::Pdf,
        "eps" => VectorFormat::Eps,
        _ => return Err(bad("name the file with .png, .svg, .pdf or .eps")),
    })
}

pub(super) fn write(path: &str, bytes: &[u8]) -> AgentResult<Value> {
    app_model::safe_write::write_file(path, bytes).map_err(|e| AgentError::Failed(format!("could not write {path}: {e}")))?;
    Ok(json!({ "path": path }))
}

// ---------------------------------------------------------------- explanations

fn explain_json(e: &ExplainOptions) -> Value {
    json!({
        "partial_dependence": e.partial_dependence,
        "centred": e.centred,
        "shapley": e.shapley,
        "row": e.row,
    })
}

/// `explain_options`: the report's explanation settings (`explain: null`
/// for a report that is not a predictive model).
fn explain_options(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let (_, saved) = saved(doc, args)?;
    Ok(json!({ "explain": saved.predictive_profilers().map(|p| explain_json(&p.explain)) }))
}

/// `set_explain`: change any of the explanation settings (`row` from 0, or
/// null for the first explained row) and run the report again.
fn set_explain(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let (i, saved) = saved(doc, args)?;
    let mut e = saved
        .predictive_profilers()
        .ok_or_else(|| bad("this report has no model explanations"))?
        .explain;
    let flag = |key: &str, now: bool| args.get(key).and_then(Value::as_bool).unwrap_or(now);
    e.partial_dependence = flag("partial_dependence", e.partial_dependence);
    e.centred = flag("centred", e.centred);
    e.shapley = flag("shapley", e.shapley);
    if let Some(row) = args.get("row") {
        e.row = row.as_u64().and_then(|r| usize::try_from(r).ok());
        if e.row.is_some_and(|r| r >= doc.project.table.n_rows()) {
            return Err(bad("there is no such row"));
        }
    }
    let mut settings = crate::read::to_value(&app_model::project::report_to_json(saved, &doc.project.table));
    if let Value::Object(members) = &mut settings {
        match e.to_json() {
            Some(v) => {
                members.insert("explain".into(), crate::read::to_value(&v));
            }
            None => {
                members.remove("explain");
            }
        }
    }
    let table = super::text(args, "table")?.to_owned();
    session.call("update_report", &json!({ "table": table, "report": i, "settings": settings }))?;
    Ok(json!({ "explain": explain_json(&e) }))
}

// ---------------------------------------------------------------- figures

/// Panels across in a saved explorer figure, and each panel's size in points.
const FIGURE_COLUMNS: usize = 3;
const PANEL_POINTS: (f64, f64) = (190.0, 150.0);

/// `explorer_figure`: the Response Explorer at `settings` (the model's
/// starting settings when absent), every panel, as a figure file.
fn explorer_figure(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let (_, saved) = saved(doc, args)?;
    let path = super::text(args, "path")?;
    let format = format_of(path)?;
    let e = explorer_model(saved, &doc.project.table, &doc.project.rows)
        .map_err(|err| AgentError::Failed(format!("the model could not be fitted: {err}")))?
        .ok_or_else(|| bad("the report shows no Response Explorer"))?;
    let model = e.model.as_ref();
    let settings = args
        .get("settings")
        .and_then(|s| read_settings(model, s))
        .unwrap_or_else(|| model.default_profile_settings());
    let p = profile(model, &settings).map_err(|err| AgentError::Failed(err.to_string()))?;
    let n = p.panels.len().max(1);
    let columns = n.min(FIGURE_COLUMNS);
    let rows = n.div_ceil(columns);
    let layout = FigureLayout::matching_screen(
        PANEL_POINTS.0 * columns as f64 / FigureLayout::POINTS_PER_PIXEL,
        PANEL_POINTS.1 * rows as f64 / FigureLayout::POINTS_PER_PIXEL,
        None,
    );
    write(path, &profile_figure(&p, e.title, columns, format, layout))
}

fn rgba(v: Option<&Value>) -> Rgba {
    let c: Vec<u8> = v
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0).clamp(0.0, 255.0).round() as u8).collect())
        .unwrap_or_default();
    Rgba([
        c.first().copied().unwrap_or(0),
        c.get(1).copied().unwrap_or(0),
        c.get(2).copied().unwrap_or(0),
        c.get(3).copied().unwrap_or(255),
    ])
}

fn points(v: Option<&Value>) -> Vec<[f64; 2]> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?]))
                .filter(|p| p[0].is_finite() && p[1].is_finite())
                .collect()
        })
        .unwrap_or_default()
}

/// Points per screen point in figure files, as for the desktop's drawn
/// views.
const SCENE_POINTS_PER_PIXEL: f64 = 0.75;

/// `scene_figure`: a drawing the phone made, sent as its shapes in screen
/// points (y down, origin top left) on a `width` × `height` canvas, as a
/// figure file. Each shape is `{fill: [[x, y], …], color}`, `{line: [[x,
/// y], …], color, width, dashed}` or `{text, at: [x, y], anchor: [ax, ay]
/// (0–1, as SwiftUI's), size, color}`; colours are `[r, g, b, a]` (0–255).
fn scene_figure(args: &Value) -> AgentResult<Value> {
    let path = super::text(args, "path")?;
    let format = format_of(path)?;
    let title = args.get("title").and_then(Value::as_str).unwrap_or_default();
    let size = |key: &str| args.get(key).and_then(Value::as_f64).filter(|v| v.is_finite() && *v > 0.0);
    let (Some(width), Some(height)) = (size("width"), size("height")) else {
        return Err(bad("`width` and `height` must be positive"));
    };
    let shapes = args.get("shapes").and_then(Value::as_array).ok_or_else(|| bad("`shapes` is missing"))?;
    let k = SCENE_POINTS_PER_PIXEL;
    let (w, h) = (width * k, height * k);
    let at = |p: [f64; 2]| [p[0] * k, h - p[1] * k];
    let mut panel = ChartPanel { bare: true, x_range: (0.0, w), y_range: (0.0, h), ..ChartPanel::default() };
    for s in shapes {
        let color = rgba(s.get("color"));
        if s.get("fill").is_some() {
            let pts: Vec<[f64; 2]> = points(s.get("fill")).into_iter().map(at).collect();
            if pts.len() >= 3 {
                // Outlined in their own colour, so neighbouring tiles meet
                // without hairline seams.
                panel.marks.push(Mark::Polygon { points: pts, fill: color, stroke: color, name: String::new() });
            }
        } else if s.get("line").is_some() {
            let pts: Vec<[f64; 2]> = points(s.get("line")).into_iter().map(at).collect();
            if pts.len() >= 2 {
                let width = s.get("width").and_then(Value::as_f64).unwrap_or(1.0).max(0.1);
                let dashed = s.get("dashed").and_then(Value::as_bool).unwrap_or(false);
                panel.marks.push(Mark::Line {
                    points: pts,
                    color,
                    // Files draw line marks at 0.8 of their width.
                    width: (width * k / 0.8) as f32,
                    pattern: if dashed { LinePattern::Dashed } else { LinePattern::Solid },
                    name: String::new(),
                });
            }
        } else if let Some(text) = s.get("text").and_then(Value::as_str) {
            let Some(p) = points(Some(&json!([s.get("at").cloned().unwrap_or(Value::Null)]))).first().copied() else {
                continue;
            };
            let anchor = points(Some(&json!([s.get("anchor").cloned().unwrap_or(json!([0.5, 0.5]))])))
                .first()
                .copied()
                .unwrap_or([0.5, 0.5]);
            panel.labels.push(Label {
                at: at(p),
                text: text.to_owned(),
                size: s.get("size").and_then(Value::as_f64).unwrap_or(10.0) * k,
                color,
                align: anchor[0].clamp(0.0, 1.0),
                valign: anchor[1].clamp(0.0, 1.0),
                bold: s.get("bold").and_then(Value::as_bool).unwrap_or(false),
            });
        }
    }
    // The page adds a margin, the title and the bare panel's inset.
    let figure = Figure { title, format, width: w + 44.0, height: h + 66.0 };
    write(path, &export_chart(&[panel], figure))
}

#[cfg(test)]
mod tests;

//! The graph canvas's extras on the iPhone, as on the desktop canvas:
//! reference lines and bands, annotations, the key editor, column pickers
//! (switchers), stepping a filter condition through its levels, axis
//! settings, selection on the picture and graph pipeline files.
//!
//! The phone shows the graph as a picture, so selection and annotations
//! arrive as points on that picture; [`plot_areas`] finds where each panel's
//! data area was drawn (the drawing clips each one) and its view, so a point
//! on the picture maps to the panel's plot coordinates.
//!
//! Builder members added here: `reference` (lines and bands in the saved
//! form, see `app_model::plot_style::reference_to_json`), `statistics`,
//! `patterns`, `colors`, `annotations`, `key`, `switchers` and `axes`.
//!
//! Edits (`edit.op`): `reference` (`lines`, `bands`), `annotate` (`shape`,
//! `at`, `to` on the picture, `width`, `height`, `text`), `annotation_text`
//! (`index`, `text`), `annotation_remove` (`index`), `key_rename` (`id`,
//! `text`), `key_hide` (`id`, `hidden`), `key_move` (`id`, `earlier`),
//! `key_reset`, `switcher_add` (`role`, `slot`), `switcher_step` (`index`,
//! `steps`), `switcher_pick` (`index`, `column`), `switcher_choices`
//! (`index`, `choices`), `switcher_remove` (`index`), `filter_step`
//! (`index`, `steps`), `axis` (`axis` x or y, `key`: range, major, minor,
//! grid, tick_labels or break; `value`).
//!
//! Commands: `graph_hit` (`table`, `spec`, `width`, `height` as asked of
//! `graph_picture`, `points` on the picture, `mode`: tap, box or lasso) →
//! `rows`; `graph_pipeline_save` (`spec`, `path`); `graph_pipeline_open`
//! (`table`, `path`) → the builder.

use app_model::plot_style::{StyleTitles, plot_style_from_json, reference_to_json};
use serde_json::{Value, json};
use stat_data::{DataTable, RowStateManager};
use stat_viz::axis_settings::{GridLines, MajorTicks, MinorTicks};
use stat_viz::encoding::ColumnSwitcher;
use stat_viz::export::{PanelView, VectorFormat, equal_aspect_view};
use stat_viz::figure_page::Drawing;
use stat_viz::filter::column_levels;
use stat_viz::plot_style::{KeyLook, reorder_slots};
use stat_viz::view::{region_rows, rows_in_box, rows_in_polygon};
use stat_viz::{Annotation, AnnotationShape, AxisBreaks, FilterCondition, GraphSpec, LinePattern, Role};

use super::super::files::engine_json;
use super::super::{bad, document, index, text};
use super::{SHELVES, builder, column_range, failed, role};
use crate::{AgentError, AgentResult, Session};

// ---------------------------------------------------------------- where the panels are

/// One panel's data area on the picture.
pub(super) struct Area {
    /// The panel's index in the frame.
    pub panel: usize,
    /// `[x0, y0, x1, y1]` on the picture, in points (y down).
    pub rect: [f64; 4],
    /// The panel's view in plot coordinates.
    pub view: PanelView,
}

impl Area {
    /// Plot coordinates of picture point `p`.
    fn to_plot(&self, p: [f64; 2]) -> [f64; 2] {
        let [r0, r1, r2, r3] = self.rect;
        let ([x0, x1], [y0, y1]) = self.view;
        [x0 + (p[0] - r0) / (r2 - r0) * (x1 - x0), y0 + (r3 - p[1]) / (r3 - r1) * (y1 - y0)]
    }

    /// Picture point of plot coordinates `q`.
    fn to_picture(&self, q: [f64; 2]) -> [f64; 2] {
        let [r0, r1, r2, r3] = self.rect;
        let ([x0, x1], [y0, y1]) = self.view;
        [r0 + (q[0] - x0) / (x1 - x0) * (r2 - r0), r3 - (q[1] - y0) / (y1 - y0) * (r3 - r1)]
    }

    fn contains(&self, p: [f64; 2]) -> bool {
        p[0] >= self.rect[0] && p[0] <= self.rect[2] && p[1] >= self.rect[1] && p[1] <= self.rect[3]
    }
}

/// Where each panel's data area is drawn on the picture asked for at
/// `width` × `height` (drawn as [`super::draw`] draws it): the drawing clips each
/// panel with a drawable view once, in panel order.
pub(super) fn plot_areas(
    spec: &GraphSpec,
    table: &DataTable,
    rows: &RowStateManager,
    width: f64,
    height: f64,
) -> AgentResult<Vec<Area>> {
    let picture = super::drawn(spec, table, rows, VectorFormat::Drawing, width, height, super::PictureSize::Fitted, false)?;
    let drawing = Drawing::from_bytes(&picture.bytes).ok_or_else(|| AgentError::Failed("the graph could not be laid out".into()))?;
    let drawn = picture.views.iter().enumerate().filter(|(_, ([x0, x1], [y0, y1]))| x1 > x0 && y1 > y0).map(|(i, v)| (i, *v));
    Ok(drawn
        .zip(drawing.clip_rects())
        .filter(|(_, r)| r[2] > r[0] && r[3] > r[1])
        .map(|((panel, view), rect)| {
            let view = if spec.form.equal_aspect() { equal_aspect_view(view, rect[2] - rect[0], rect[3] - rect[1]) } else { view };
            Area { panel, rect, view }
        })
        .collect())
}

fn picture_point(v: &Value) -> Option<[f64; 2]> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
}

fn size_of(args: &Value) -> (f64, f64) {
    super::size(args)
}

// ---------------------------------------------------------------- commands

/// The commands of this file.
pub(super) const COMMANDS: [&str; 3] = ["graph_hit", "graph_pipeline_save", "graph_pipeline_open"];

pub(super) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "graph_hit" => {
            let doc = document(session, args)?;
            let spec = super::spec_of(args)?;
            let points: Vec<[f64; 2]> =
                args.get("points").and_then(Value::as_array).map(|a| a.iter().filter_map(picture_point).collect()).unwrap_or_default();
            let (w, h) = size_of(args);
            let mode = args.get("mode").and_then(Value::as_str).unwrap_or("tap");
            let rows = hit(&spec, &doc.project.table, &doc.project.rows, w, h, &points, mode)?;
            Ok(json!({ "rows": rows }))
        }
        "graph_pipeline_save" => {
            let spec = super::spec_of(args)?;
            let path = text(args, "path")?;
            std::fs::write(path, app_model::graph_json::pipeline_text(&spec))
                .map_err(|e| AgentError::Failed(format!("could not write {path}: {e}")))?;
            Ok(json!({ "path": path }))
        }
        "graph_pipeline_open" => {
            let doc = document(session, args)?;
            let path = text(args, "path")?;
            let content =
                std::fs::read_to_string(path).map_err(|e| AgentError::Failed(format!("could not read {path}: {e}")))?;
            let spec = app_model::graph_json::pipeline_from_text(&content).map_err(failed)?;
            let missing = app_model::graph_json::missing_columns(&spec, &doc.project.table);
            if !missing.is_empty() {
                return Err(AgentError::Failed(format!(
                    "This table has no column {}.",
                    missing.iter().map(|c| format!("“{c}”")).collect::<Vec<_>>().join(", ")
                )));
            }
            builder(&doc.project.table, &spec)
        }
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

/// Rows under `points` on the picture: a tap takes the nearest drawn row
/// within 14 points (or, on forms that select by region, every row of the
/// bar, cell or tile under it); a box takes the rows inside the rectangle
/// between its two points; a lasso those inside its outline. Points
/// count in the panel where the gesture starts.
fn hit(
    spec: &GraphSpec,
    table: &DataTable,
    rows: &RowStateManager,
    width: f64,
    height: f64,
    points: &[[f64; 2]],
    mode: &str,
) -> AgentResult<Vec<usize>> {
    let Some(&first) = points.first() else { return Ok(Vec::new()) };
    let areas = plot_areas(spec, table, rows, width, height)?;
    let Some(area) = areas.iter().find(|a| a.contains(first)) else { return Ok(Vec::new()) };
    let frame = spec.frame(table, rows).map_err(failed)?;
    let Some(panel) = frame.panels.get(area.panel) else { return Ok(Vec::new()) };
    let positions = spec.row_positions(panel);
    let found = match mode {
        "box" if points.len() >= 2 => rows_in_box(&positions, area.to_plot(first), area.to_plot(points[points.len() - 1])),
        "lasso" => rows_in_polygon(&positions, &points.iter().map(|p| area.to_plot(*p)).collect::<Vec<_>>()),
        _ => {
            let nearest = positions
                .iter()
                .map(|(row, q)| {
                    let s = area.to_picture(*q);
                    (*row, (s[0] - first[0]).hypot(s[1] - first[1]))
                })
                .filter(|(_, d)| d.is_finite() && *d <= 14.0)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            match nearest {
                Some((row, _)) => vec![row],
                None if spec.form.selects_by_region() => {
                    let layers = spec.layers(&frame, rows);
                    layers.get(area.panel).and_then(|l| region_rows(l, area.to_plot(first))).unwrap_or_default()
                }
                None => Vec::new(),
            }
        }
    };
    Ok(found)
}

// ---------------------------------------------------------------- what the builder shows

/// The colours offered for reference lines and bands (`null`: automatic).
fn colors() -> Value {
    let named = [("Purple", "#6d28d9"), ("Blue", "#0369a1"), ("Green", "#2e8c60"), ("Orange", "#c2410c"), ("Red", "#be123c"), ("Grey", "#475569"), ("Black", "#1e293b")];
    Value::Array(named.iter().map(|(label, hex)| json!({ "value": hex, "label": label })).collect())
}

fn statistics() -> Value {
    Value::Array(
        stat_viz::element::reference::ReferenceStat::CHOICES
            .iter()
            .map(|s| json!({ "value": s.key(), "label": s.kind_label(), "parameter": s.parameter() }))
            .collect(),
    )
}

fn patterns() -> Value {
    Value::Array(LinePattern::ALL.iter().map(|p| json!({ "value": p.key(), "label": p.label() })).collect())
}

/// The key's entries as the key editor lists them: `id`, `generated` text,
/// shown `text`, `shown`.
fn key_entries(spec: &GraphSpec, table: &DataTable, rows: &RowStateManager) -> Vec<Value> {
    let Ok(frame) = spec.frame(table, rows) else { return Vec::new() };
    let layers = spec.layers(&frame, rows);
    let right = spec.right_axis(table, rows).ok().flatten();
    let look = spec.key_look();
    let items = spec.key_items(&frame, &layers, right.as_ref());
    reorder_slots(items, |e| look.order.iter().position(|o| *o == e.0))
        .into_iter()
        .map(|(id, generated, ..)| {
            let text = look.renamed(&id).unwrap_or(&generated).to_owned();
            json!({ "id": id, "generated": generated, "text": text, "shown": !look.is_hidden(&id) })
        })
        .collect()
}

fn shelf_label(role: Role) -> &'static str {
    SHELVES.iter().find(|(r, ..)| *r == role).map_or("", |(_, l, _)| l)
}

fn fits(table: &DataTable, column: &str, role: Role) -> bool {
    !role.needs_numeric() || table.find(column).and_then(|i| table.column(i)).is_some_and(|c| c.as_numeric().is_some())
}

fn switchers(spec: &GraphSpec, table: &DataTable) -> Vec<Value> {
    spec.switchers
        .iter()
        .map(|w| {
            let label = if w.role.is_multi() && spec.encoding.get(w.role).len() > 1 {
                format!("{} ({})", shelf_label(w.role), w.slot + 1)
            } else {
                shelf_label(w.role).to_owned()
            };
            let all: Vec<&str> =
                table.columns().iter().map(|c| c.name.as_str()).filter(|c| fits(table, c, w.role)).collect();
            json!({ "role": w.role.key(), "slot": w.slot, "label": label, "current": w.current(&spec.encoding),
                    "choices": w.choices, "all": all })
        })
        .collect()
}

fn axis_json(spec: &GraphSpec, x: bool) -> Value {
    let style = spec.axes.style.clone().unwrap_or_default();
    let a = if x { &style.axes.x } else { &style.axes.y };
    let breaks = if x { &spec.axes.x_breaks } else { &spec.axes.y_breaks };
    let major = match a.major {
        MajorTicks::Auto => Value::Null,
        MajorTicks::Every(v) => json!(v),
    };
    let minor = match a.minor {
        MinorTicks::None => json!("none"),
        MinorTicks::Auto => json!("auto"),
        MinorTicks::Subdivisions(n) => json!(n.to_string()),
        MinorTicks::Every(v) => json!(format!("every {v}")),
    };
    let grid = match a.grid {
        GridLines::MajorAndMinor => "major-and-minor",
        GridLines::MajorOnly => "major",
        GridLines::None => "none",
    };
    json!({
        "range": a.range,
        "major": major,
        "minor": minor,
        "grid": grid,
        "tick_labels": a.tick_labels,
        "break": breaks.breaks.first().map(|b| [b.from, b.to]),
    })
}

/// The extras' members of the builder's answer.
pub(super) fn builder_members(spec: &GraphSpec, table: &DataTable, rows: &RowStateManager) -> Vec<(&'static str, Value)> {
    let style = spec.axes.style.clone().unwrap_or_default();
    let reference = crate::read::to_value(&reference_to_json(&style.reference));
    let annotations: Vec<Value> = spec
        .annotations()
        .iter()
        .map(|a| json!({ "shape": a.shape.key(), "label": a.shape.label(), "text": a.text, "panel": a.panel }))
        .collect();
    vec![
        ("reference", reference),
        ("statistics", statistics()),
        ("patterns", patterns()),
        ("colors", colors()),
        ("annotations", Value::Array(annotations)),
        ("key", Value::Array(key_entries(spec, table, rows))),
        ("switchers", Value::Array(switchers(spec, table))),
        ("axes", json!({ "x": axis_json(spec, true), "y": axis_json(spec, false) })),
    ]
}

/// Where a filter condition's stepping stands: `[i, n]` when it shows one
/// level (or window) of `n`.
pub(super) fn step_position(table: &DataTable, c: &FilterCondition) -> Value {
    let levels = column_levels(table, c.column());
    let range = column_range(table, c.column());
    c.step_position(&levels, range).map_or(Value::Null, |(i, n)| json!([i, n]))
}

// ---------------------------------------------------------------- edits

/// Apply an extras edit; `None` when `op` is not one of them.
pub(super) fn apply(
    spec: &mut GraphSpec,
    op: &str,
    edit: &Value,
    table: &DataTable,
    rows: &RowStateManager,
) -> Option<AgentResult<()>> {
    let done = match op {
        "reference" => reference(spec, edit),
        "annotate" => annotate(spec, edit, table, rows),
        "annotation_text" | "annotation_remove" => {
            let i = index(edit, "index");
            let mut style = spec.axes.style.clone().unwrap_or_default();
            if i >= style.annotations.items.len() {
                return Some(Err(bad("no such annotation")));
            }
            if op == "annotation_remove" {
                style.annotations.items.remove(i);
            } else {
                style.annotations.items[i].text = edit.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
            }
            spec.edit_style(|s| s.annotations = style.annotations);
            Ok(())
        }
        "key_rename" | "key_hide" | "key_move" => key_edit(spec, op, edit, table, rows),
        "key_reset" => {
            spec.edit_style(|s| s.key = KeyLook::default());
            Ok(())
        }
        "switcher_add" | "switcher_step" | "switcher_pick" | "switcher_choices" | "switcher_remove" => {
            switcher_edit(spec, op, edit, table)
        }
        "filter_step" => {
            let i = index(edit, "index");
            let steps = edit.get("steps").and_then(Value::as_i64).unwrap_or(1);
            match spec.options.filter.conditions.get_mut(i) {
                Some(c) => {
                    let column = c.column().to_owned();
                    let levels = column_levels(table, &column);
                    let range = column_range(table, &column);
                    *c = c.stepped(&levels, range, isize::try_from(steps).unwrap_or(1));
                    Ok(())
                }
                None => Err(bad("no such filter condition")),
            }
        }
        "axis" => axis_edit(spec, edit),
        _ => return None,
    };
    Some(done)
}

fn reference(spec: &mut GraphSpec, edit: &Value) -> AgentResult<()> {
    let lines = edit.get("lines").cloned().unwrap_or_else(|| json!([]));
    let bands = edit.get("bands").cloned().unwrap_or_else(|| json!([]));
    let v = engine_json(&json!({ "reference_lines": { "lines": lines, "bands": bands } }))?;
    let mut read = app_model::plot_style::PlotStyle::default();
    plot_style_from_json(&v, &mut read, StyleTitles::Without).map_err(failed)?;
    spec.edit_style(|s| s.reference = read.reference);
    Ok(())
}

fn annotate(spec: &mut GraphSpec, edit: &Value, table: &DataTable, rows: &RowStateManager) -> AgentResult<()> {
    let shape = edit
        .get("shape")
        .and_then(Value::as_str)
        .and_then(AnnotationShape::from_key)
        .ok_or_else(|| bad("the shape must be text, arrow, line or rectangle"))?;
    let at = edit.get("at").and_then(picture_point).ok_or_else(|| bad("`at` is missing"))?;
    let to = edit.get("to").and_then(picture_point).unwrap_or(at);
    let (w, h) = size_of(edit);
    let areas = plot_areas(spec, table, rows, w, h)?;
    let area = areas.iter().find(|a| a.contains(at)).ok_or_else(|| bad("place it inside a plot"))?;
    let frame = spec.frame(table, rows).map_err(failed)?;
    let panel = frame.panels.get(area.panel).ok_or_else(|| bad("place it inside a plot"))?;
    let place = spec.panel_place(panel, area.view);
    let mut note = Annotation::new(shape, area.panel, area.to_plot(at), area.to_plot(to), &place);
    note.text = edit.get("text").and_then(Value::as_str).unwrap_or_default().to_owned();
    spec.edit_style(|s| s.annotations.items.push(note));
    Ok(())
}

fn key_edit(spec: &mut GraphSpec, op: &str, edit: &Value, table: &DataTable, rows: &RowStateManager) -> AgentResult<()> {
    let id = text(edit, "id")?;
    let entries = key_entries(spec, table, rows);
    let entry = entries
        .iter()
        .find(|e| e["id"].as_str() == Some(id))
        .ok_or_else(|| bad("the key has no such entry"))?;
    let mut look = spec.key_look();
    match op {
        "key_rename" => {
            let generated = entry["generated"].as_str().unwrap_or_default();
            let new = edit.get("text").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).unwrap_or(generated);
            look.rename(id, new, generated);
        }
        "key_hide" => look.set_hidden(id, edit.get("hidden").and_then(Value::as_bool).unwrap_or(true)),
        _ => {
            let ids: Vec<String> = entries.iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect();
            look.move_entry(&ids, id, edit.get("earlier").and_then(Value::as_bool).unwrap_or(true));
        }
    }
    spec.edit_style(|s| s.key = look);
    Ok(())
}

fn switcher_edit(spec: &mut GraphSpec, op: &str, edit: &Value, table: &DataTable) -> AgentResult<()> {
    if op == "switcher_add" {
        let role = role(edit, "role")?;
        let slot = index(edit, "slot");
        if spec.encoding.get(role).get(slot).is_none() {
            return Err(bad("that shelf has no column there"));
        }
        if !spec.switchers.iter().any(|w| w.role == role && w.slot == slot) {
            let choices = table.columns().iter().map(|c| c.name.clone()).filter(|c| fits(table, c, role)).collect();
            spec.switchers.push(ColumnSwitcher { role, slot, choices });
        }
        return Ok(());
    }
    let i = index(edit, "index");
    if i >= spec.switchers.len() {
        return Err(bad("no such column picker"));
    }
    match op {
        "switcher_step" => {
            let steps = edit.get("steps").and_then(Value::as_i64).unwrap_or(1);
            let w = spec.switchers[i].clone();
            w.step(&mut spec.encoding, isize::try_from(steps).unwrap_or(1));
        }
        "switcher_pick" => {
            let column = text(edit, "column")?;
            if table.find(column).is_none() {
                return Err(bad(format!("no column {column:?}")));
            }
            let (role, slot) = (spec.switchers[i].role, spec.switchers[i].slot);
            spec.encoding.replace(role, slot, column);
        }
        "switcher_choices" => {
            let role = spec.switchers[i].role;
            spec.switchers[i].choices = edit
                .get("choices")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).filter(|c| fits(table, c, role)).map(str::to_owned).collect())
                .unwrap_or_default();
        }
        _ => {
            spec.switchers.remove(i);
        }
    }
    // A picker left with no choices, or whose column is gone, goes (as on
    // the desktop).
    let encoding = spec.encoding.clone();
    spec.switchers.retain(|w| !w.choices.is_empty() && w.current(&encoding).is_some());
    Ok(())
}

fn number_pair(v: &Value) -> Option<[f64; 2]> {
    let [a, b] = picture_point(v)?;
    (a.is_finite() && b.is_finite() && a != b).then(|| [a.min(b), a.max(b)])
}

fn axis_edit(spec: &mut GraphSpec, edit: &Value) -> AgentResult<()> {
    let x = text(edit, "axis")? == "x";
    let key = text(edit, "key")?;
    let value = edit.get("value").cloned().unwrap_or(Value::Null);
    if key == "break" {
        let breaks = match number_pair(&value) {
            Some([from, to]) => AxisBreaks::single(from, to),
            None => AxisBreaks::default(),
        };
        if x {
            spec.axes.x_breaks = breaks;
        } else {
            spec.axes.y_breaks = breaks;
        }
        return Ok(());
    }
    let mut style = spec.axes.style.clone().unwrap_or_default();
    let a = if x { &mut style.axes.x } else { &mut style.axes.y };
    match key {
        "range" => a.range = number_pair(&value),
        "major" => {
            a.major = value.as_f64().filter(|v| v.is_finite() && *v > 0.0).map_or(MajorTicks::Auto, MajorTicks::Every);
        }
        "minor" => {
            a.minor = match value.as_str() {
                Some("none") => MinorTicks::None,
                Some("auto") | None => MinorTicks::Auto,
                Some(n) => n.parse::<u32>().ok().filter(|n| (2..=100).contains(n)).map_or(MinorTicks::Auto, MinorTicks::Subdivisions),
            };
        }
        "grid" => {
            a.grid = match value.as_str() {
                Some("none") => GridLines::None,
                Some("major-and-minor") => GridLines::MajorAndMinor,
                _ => GridLines::MajorOnly,
            };
        }
        "tick_labels" => a.tick_labels = value.as_bool().unwrap_or(true),
        other => return Err(bad(format!("unknown axis setting {other:?}"))),
    }
    spec.edit_style(|s| s.axes = style.axes);
    Ok(())
}

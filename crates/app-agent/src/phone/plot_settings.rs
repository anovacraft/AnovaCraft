//! Report plots on the iPhone beyond drawing them: each plot's settings
//! (titles, axis ranges, ticks, grid lines, number format, key, reference
//! lines and bands), its saved and copied figures (PNG, SVG, PDF, EPS at a
//! chosen size, resolution, font and text size, on a clear or white
//! background), copying and pasting its style onto other plots, and the
//! values shown when a point is tapped.
//!
//! Settings are kept exactly where the desktop keeps them: in the report's
//! plot styles ([`app_model::ReportScope::plot_styles`], under
//! [`app_model::plot_style_key`]), so a plot styled on the phone looks the
//! same on a Mac or iPad and the other way round. A plot whose settings are
//! back at its defaults keeps no style. Each change is one step on the
//! phone's undo list.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `plot_settings` | `table`, `report`, `section` (index) | the settings (below) |
//! | `set_plot_settings` | `table`, `report`, `section`, `settings` (members to change) | the settings |
//! | `reset_plot_settings` | `table`, `report`, `section` | the settings |
//! | `export_plot` | `table`, `report`, `section`, `format` (`png`, `svg`, `pdf`, `eps`) or `formats`, `view` (`[x0, x1, y0, y1]`, optional), `look` (optional; the plot's own when left out), `keep` (store `look` with the plot), `path` (optional), `preview` | with `path`: `path`; else each format as base64 |
//! | `copy_plot_style` | `table`, `report`, `section` | `style` (the plot style's JSON), `from` |
//! | `paste_plot_style` | `table`, `report`, `section`, `style`, `parts`, `onto` (`plot`, `report`, `tables`), `tables` | `plots` (how many changed) |
//! | `point_info` | `table`, `row` | `row`, `excluded`, `values` (`[name, value]` of the columns shown on tap) |
//! | `hover_columns` | `table` | `columns` (`name`, `on`) |
//! | `set_hover_column` | `table`, `column` (name), `on` | `columns` |
//!
//! Settings: `title` (typed plot title or null), `show_title`,
//! `default_title`, `show_key`, `equal_scale`, `reference` (lines and bands
//! as in [`app_model::plot_style`]), `xy` (whether the plot can carry
//! reference lines), `changed`, `stats` (reference statistics offered:
//! `key`, `label`, `parameter`), `export` (`font`, `text_size`,
//! `transparent`, `ppi`, `size`: `{width, height, unit}` or null) and `x`,
//! `y`: `title`, `default_title`, `show_title`, `min`, `max`, `step` (null:
//! automatic), `minor` (`none`, `auto`, `custom`), `grid` (`major`,
//! `major-and-minor`, `none`), `tick_labels`, `tick_marks`, `direction`,
//! `format` (`auto`, `decimals`, `percent`, `scientific`) and `digits`.
//! `parts` of a paste: `ranges`, `axes`, `text`, `reference`, `key`.

use app_model::plot_style::{
    ExportLook, FigureSize, PlotFont, PlotStyle, StyleTitles, plot_style_from_json, plot_style_to_json,
};
use app_model::plot_view::ViewBounds;
use app_model::report_figure::{FigureLayout, chart_kind, reference_layers, section_figure_styled, section_panels};
use app_model::style_paste::{StyleParts, paste_style};
use app_model::{ReportScope, ReportSection, SavedReport, SectionContent, plot_style_key};
use serde_json::{Value, json};
use stat_script::OpenDocument;
use stat_viz::axis_settings::{AxisSettings, GridLines, MajorTicks, MinorTicks, PlotAxes, TickDirection, TickFormat};
use stat_viz::element::reference::{ReferenceStat, widen_range};
use stat_viz::export::{ChartPanel, VectorFormat};
use stat_viz::figure_page::{Drawing, LengthUnit, look_figure};

use super::{bad, document, index, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 9] = [
    "plot_settings",
    "set_plot_settings",
    "reset_plot_settings",
    "export_plot",
    "copy_plot_style",
    "paste_plot_style",
    "point_info",
    "hover_columns",
    "set_hover_column",
];

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// Run a command of this module (see its table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "plot_settings" => {
            let plot = Plot::find(document(session, args)?, args)?;
            Ok(plot.settings_json(document(session, args)?))
        }
        "set_plot_settings" => set_settings(session, args, false),
        "reset_plot_settings" => set_settings(session, args, true),
        "export_plot" => export_plot(session, args),
        "copy_plot_style" => {
            let plot = Plot::find(document(session, args)?, args)?;
            Ok(json!({
                "style": crate::read::to_value(&plot_style_to_json(&plot.style, StyleTitles::With)),
                "from": plot.section.title,
            }))
        }
        "paste_plot_style" => paste(session, args),
        "point_info" => point_info(document(session, args)?, index(args, "row")),
        "hover_columns" => Ok(hover_columns(document(session, args)?)),
        "set_hover_column" => set_hover(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

// ---------------------------------------------------------------- one plot

/// The axes a report plot starts with before any settings (as the
/// desktop's plots start).
fn default_axes(section: &ReportSection) -> PlotAxes {
    app_model::report_figure::default_plot_axes(section)
}

/// The key under which the plot of `sections[k]` keeps its style: its
/// kind and its place among the report's sections of that kind.
fn style_key(sections: &[ReportSection], k: usize) -> String {
    let kind = sections[k].kind;
    let nth = sections[..k].iter().filter(|s| s.kind == kind).count();
    plot_style_key(kind, nth)
}

/// A report plot with its style.
struct Plot {
    report: usize,
    section: ReportSection,
    key: String,
    /// The style it starts with.
    default: PlotStyle,
    /// Its style now (the default when it keeps none).
    style: PlotStyle,
}

impl Plot {
    fn of(saved: &SavedReport, report: usize, sections: &[ReportSection], k: usize) -> Self {
        let section = sections[k].clone();
        let key = style_key(sections, k);
        let default = PlotStyle::of(&default_axes(&section));
        let style = saved.scope().and_then(|s| s.plot_style(&key)).cloned().unwrap_or_else(|| default.clone());
        Self { report, section, key, default, style }
    }

    /// The plot named by `report` and `section` (its index, or its title).
    fn find(doc: &OpenDocument, args: &Value) -> AgentResult<Self> {
        let i = index(args, "report");
        let saved = doc.project.reports.get(i).ok_or_else(|| bad(format!("there is no report {i}")))?;
        let computed = app_model::report_cache::computed(saved, &doc.project.table, &doc.project.rows).map_err(failed)?;
        let k = match args.get("section") {
            Some(Value::String(title)) => computed.sections.iter().position(|s| &s.title == title),
            Some(v) => v.as_u64().and_then(|n| usize::try_from(n).ok()),
            None => None,
        }
        .filter(|&k| k < computed.sections.len())
        .ok_or_else(|| bad("there is no such section"))?;
        if !app_model::report_figure::is_plot(&computed.sections[k].content) {
            return Err(bad("the section is not a plot"));
        }
        Ok(Self::of(saved, i, &computed.sections, k))
    }

    /// The plot's axes with its settings applied.
    fn axes(&self) -> PlotAxes {
        let mut axes = default_axes(&self.section);
        self.style.apply_to(&mut axes);
        axes
    }

    /// Its one panel as drawn without settings (`None` for diagrams and
    /// plots of several panels).
    fn panel(&self, doc: &OpenDocument) -> Option<ChartPanel> {
        let rows = plot_rows(doc, self.report);
        let mut panels = section_panels(&self.section, Some(&rows), &|_| false)?;
        (panels.len() == 1 && !panels[0].bare).then(|| panels.remove(0))
    }

    fn settings_json(&self, doc: &OpenDocument) -> Value {
        let axes = self.axes();
        let panel = self.panel(doc);
        let (x_title, y_title) =
            panel.as_ref().map_or((String::new(), String::new()), |p| (p.x_title.clone(), p.y_title.clone()));
        let default_title = stat_viz::axis_settings::split_title(&self.section.title).0;
        let stats: Vec<Value> = ReferenceStat::CHOICES
            .iter()
            .map(|s| {
                let parameter = match s {
                    ReferenceStat::Quantile(p) => json!(p),
                    ReferenceStat::MeanSd(k) => json!(k),
                    _ => Value::Null,
                };
                json!({ "key": s.key(), "label": s.label(), "parameter": parameter })
            })
            .collect();
        json!({
            "title": axes.title,
            "default_title": default_title,
            "show_title": axes.show_title,
            "show_key": axes.show_key,
            "equal_scale": axes.equal_scale,
            "x": axis_json(&axes.x, &x_title),
            "y": axis_json(&axes.y, &y_title),
            "reference": crate::read::to_value(&app_model::plot_style::reference_to_json(&self.style.reference)),
            "xy": matches!(chart_kind(&self.section.content), Some(true)),
            "export": look_json(&self.style.export),
            "changed": self.style != self.default,
            "stats": stats,
        })
    }
}

fn axis_json(a: &AxisSettings, default_title: &str) -> Value {
    let (format, digits) = match a.format {
        TickFormat::Auto => ("auto", Value::Null),
        TickFormat::Decimals(n) => ("decimals", json!(n)),
        TickFormat::Percent(n) => ("percent", json!(n)),
        TickFormat::Scientific(n) => ("scientific", json!(n)),
    };
    json!({
        "title": a.title,
        "default_title": default_title,
        "show_title": a.show_title,
        "min": a.range.map(|r| r[0]),
        "max": a.range.map(|r| r[1]),
        "step": match a.major { MajorTicks::Auto => Value::Null, MajorTicks::Every(v) => json!(v) },
        "minor": match a.minor { MinorTicks::None => "none", MinorTicks::Auto => "auto", _ => "custom" },
        "grid": match a.grid { GridLines::MajorOnly => "major", GridLines::MajorAndMinor => "major-and-minor", GridLines::None => "none" },
        "tick_labels": a.tick_labels,
        "tick_marks": a.tick_marks,
        "direction": match a.tick_direction { TickDirection::Inside => "inside", TickDirection::Outside => "outside", TickDirection::Both => "both" },
        "format": format,
        "digits": digits,
    })
}

fn look_json(look: &ExportLook) -> Value {
    json!({
        "font": if look.font == PlotFont::Serif { "serif" } else { "sans" },
        "text_size": look.text_scale(),
        "transparent": look.transparent,
        "ppi": look.pixels_per_inch(),
        "size": look.size.map(|s| json!({
            "width": s.width, "height": s.height,
            "unit": if s.unit == LengthUnit::Inches { "in" } else { "mm" },
        })),
    })
}

/// A finite number at `key`, `Some(None)` for null, `None` when absent.
fn opt_number(v: &Value, key: &str) -> AgentResult<Option<Option<f64>>> {
    match v.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(n) => n
            .as_f64()
            .filter(|x| x.is_finite())
            .map(|x| Some(Some(x)))
            .ok_or_else(|| bad(format!("`{key}` must be a number"))),
    }
}

fn flag(v: &Value, key: &str, slot: &mut bool) {
    if let Some(b) = v.get(key).and_then(Value::as_bool) {
        *slot = b;
    }
}

/// A typed title: text, or null / empty for the default.
fn title(v: &Value, key: &str, slot: &mut Option<String>) {
    match v.get(key) {
        Some(Value::String(t)) if !t.trim().is_empty() => *slot = Some(t.clone()),
        Some(Value::String(_) | Value::Null) => *slot = None,
        _ => {}
    }
}

/// `auto` is the axis's automatic range, which fills an end left open.
fn read_axis(v: &Value, a: &mut AxisSettings, auto: Option<(f64, f64)>) -> AgentResult<()> {
    title(v, "title", &mut a.title);
    flag(v, "show_title", &mut a.show_title);
    flag(v, "tick_labels", &mut a.tick_labels);
    flag(v, "tick_marks", &mut a.tick_marks);
    let (old_min, old_max) = (a.range.map(|r| r[0]), a.range.map(|r| r[1]));
    let min = opt_number(v, "min")?.unwrap_or(old_min);
    let max = opt_number(v, "max")?.unwrap_or(old_max);
    let (min, max) = match (min, max, auto) {
        (Some(lo), None, Some((_, hi))) => (Some(lo), Some(if hi > lo { hi } else { lo + (hi - lo).abs().max(1.0) })),
        (None, Some(hi), Some((lo, _))) => (Some(if lo < hi { lo } else { hi - (hi - lo).abs().max(1.0) }), Some(hi)),
        other => (other.0, other.1),
    };
    a.range = match (min, max) {
        (Some(lo), Some(hi)) if hi > lo => Some([lo, hi]),
        (None, None) => None,
        (Some(_), Some(_)) => return Err(bad("the axis maximum must be above its minimum")),
        _ => return Err(bad("give the axis both a minimum and a maximum")),
    };
    if let Some(step) = opt_number(v, "step")? {
        a.major = match step {
            Some(s) if s > 0.0 => MajorTicks::Every(s),
            Some(_) => return Err(bad("the tick spacing must be above zero")),
            None => MajorTicks::Auto,
        };
    }
    match v.get("minor").and_then(Value::as_str) {
        Some("none") => a.minor = MinorTicks::None,
        Some("auto") => a.minor = MinorTicks::Auto,
        _ => {}
    }
    match v.get("grid").and_then(Value::as_str) {
        Some("major") => a.grid = GridLines::MajorOnly,
        Some("major-and-minor") => a.grid = GridLines::MajorAndMinor,
        Some("none") => a.grid = GridLines::None,
        _ => {}
    }
    match v.get("direction").and_then(Value::as_str) {
        Some("inside") => a.tick_direction = TickDirection::Inside,
        Some("outside") => a.tick_direction = TickDirection::Outside,
        Some("both") => a.tick_direction = TickDirection::Both,
        _ => {}
    }
    if let Some(format) = v.get("format").and_then(Value::as_str) {
        let digits = v.get("digits").and_then(Value::as_u64).map_or(1, |d| u32::try_from(d.min(10)).unwrap_or(1));
        a.format = match format {
            "decimals" => TickFormat::Decimals(digits),
            "percent" => TickFormat::Percent(digits),
            "scientific" => TickFormat::Scientific(digits),
            _ => TickFormat::Auto,
        };
    }
    Ok(())
}

/// `look` with the members of `v` changed.
fn read_look(v: &Value, look: &mut ExportLook) -> AgentResult<()> {
    match v.get("font").and_then(Value::as_str) {
        Some("serif") => look.font = PlotFont::Serif,
        Some("sans") => look.font = PlotFont::Sans,
        _ => {}
    }
    if let Some(Some(t)) = opt_number(v, "text_size")? {
        look.text_size = t.clamp(0.5, 3.0);
    }
    flag(v, "transparent", &mut look.transparent);
    if let Some(Some(p)) = opt_number(v, "ppi")? {
        look.ppi = p.clamp(36.0, 1200.0);
    }
    match v.get("size") {
        Some(Value::Null) => look.size = None,
        Some(s @ Value::Object(_)) => {
            let unit = if s.get("unit").and_then(Value::as_str) == Some("in") {
                LengthUnit::Inches
            } else {
                LengthUnit::Millimetres
            };
            let side = |k: &str| s.get(k).and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0);
            let (Some(width), Some(height)) = (side("width"), side("height")) else {
                return Err(bad("the figure needs a width and a height above zero"));
            };
            look.size = Some(FigureSize { width, height, unit });
        }
        _ => {}
    }
    Ok(())
}

/// `style` with the settings in `v` changed.
/// `auto` holds the automatic x and y ranges, for an axis given one end only.
fn read_settings(v: &Value, style: &mut PlotStyle, auto: [Option<(f64, f64)>; 2]) -> AgentResult<()> {
    let a = &mut style.axes;
    title(v, "title", &mut a.title);
    flag(v, "show_title", &mut a.show_title);
    flag(v, "show_key", &mut a.show_key);
    flag(v, "equal_scale", &mut a.equal_scale);
    if let Some(x) = v.get("x") {
        read_axis(x, &mut a.x, auto[0])?;
    }
    if let Some(y) = v.get("y") {
        read_axis(y, &mut a.y, auto[1])?;
    }
    if let Some(r) = v.get("reference") {
        style.reference = app_model::plot_style::reference_from_json(&super::files::engine_json(r)?).map_err(failed)?;
    }
    if let Some(e) = v.get("export") {
        read_look(e, &mut style.export)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- keeping styles

/// Mark the projects holding table `id` as changed.
fn mark_changed(session: &mut Session, id: &str) {
    for p in session.phone_projects.values_mut() {
        if p.members.iter().any(|m| m.table == id) {
            p.changed = true;
        }
    }
}

/// Keep `style` for plot `key` of report `report` of table `id` (no style
/// when it is the plot's default).
fn keep(
    session: &mut Session,
    id: &str,
    report: usize,
    key: &str,
    style: PlotStyle,
    default: &PlotStyle,
) -> AgentResult<bool> {
    let doc = session.document_mut(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let slot = doc.project.reports.get_mut(report).ok_or_else(|| bad("there is no such report"))?;
    let (inner, mut scope): (SavedReport, ReportScope) = slot.clone().split_scope();
    let changed = scope.set_plot_style(key, (style != *default).then_some(style));
    if changed {
        *slot = inner.with_scope(scope);
        mark_changed(session, id);
    }
    Ok(changed)
}

fn set_settings(session: &mut Session, args: &Value, reset: bool) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let plot = Plot::find(document(session, args)?, args)?;
    let mut style = plot.style.clone();
    if reset {
        // Settings go back to the defaults; the figure look stays.
        style = PlotStyle { export: style.export, ..plot.default.clone() };
    } else {
        let auto = automatic_ranges(&plot.section, &document(session, args)?.project.rows);
        read_settings(args.get("settings").unwrap_or(&Value::Null), &mut style, auto)?;
    }
    let before = session.documents().to_vec();
    keep(session, &id, plot.report, &plot.key, style, &plot.default)?;
    super::editing::record_change(session, &before, "Plot settings");
    let plot = Plot::find(document(session, args)?, args)?;
    Ok(plot.settings_json(document(session, args)?))
}

/// The x and y ranges the plot's first panel takes with no settings.
fn automatic_ranges(section: &ReportSection, rows: &stat_data::RowStateManager) -> [Option<(f64, f64)>; 2] {
    let Some(chart) = super::chart::section_chart(section, rows, &[]) else { return [None, None] };
    let range = |key: &str| {
        let r = chart["panels"].get(0)?.get(key)?;
        Some((r.get(0)?.as_f64()?, r.get(1)?.as_f64()?))
    };
    [range("x_range"), range("y_range")]
}

// ---------------------------------------------------------------- the chart on screen

/// The rows report `report`'s plots are drawn from: the document's, with
/// the report's own row filter applied.
fn plot_rows(doc: &OpenDocument, report: usize) -> stat_data::RowStateManager {
    match doc.project.reports.get(report) {
        Some(saved) => saved.plot_rows(&doc.project.table, &doc.project.rows).into_owned(),
        None => doc.project.rows.clone(),
    }
}

/// The chart of plot section `k` of report `report` with its settings
/// applied (as [`super::chart::section_chart`] draws it, plus `axes`, how
/// its ticks, grid lines and labels are drawn, when it has settings).
pub(super) fn styled_chart(
    doc: &OpenDocument,
    report: usize,
    sections: &[ReportSection],
    k: usize,
    collapsed: &[usize],
) -> Option<Value> {
    let saved = doc.project.reports.get(report)?;
    let key = style_key(sections, k);
    if saved.scope().and_then(|s| s.plot_style(&key)).is_none() {
        return super::chart::section_chart(&sections[k], &plot_rows(doc, report), collapsed);
    }
    let mut plot = Plot::of(saved, report, sections, k);
    let axes = plot.axes();
    // Broken axes: the plot is drawn in broken units, as the desktop draws it.
    let (breaks, times) = match &plot.section.content {
        SectionContent::Plot(p) => (app_model::plot_breaks::plot_breaks(p, &axes), [p.x_time, p.y_time]),
        _ => ([None, None], [None, None]),
    };
    if let SectionContent::Plot(p) = &plot.section.content
        && (breaks[0].is_some() || breaks[1].is_some())
    {
        let (broken, _) = app_model::plot_breaks::broken_plot(p, &breaks);
        plot.section.content = SectionContent::Plot(Box::new(broken));
    }
    let section = &plot.section;
    let mut chart = super::chart::section_chart(section, &plot_rows(doc, report), collapsed)?;
    for (i, b) in breaks.iter().enumerate() {
        let Some(b) = b else { continue };
        // Tapped points read their data values, not their broken positions.
        let (from, to) = if i == 0 { ("x", "vx") } else { ("y", "vy") };
        if let Some(points) = chart["targets"]["points"].as_array_mut() {
            for t in points {
                if let Some(u) = t[from].as_f64() {
                    t[to] = json!(b.value_at(u));
                }
            }
        }
    }
    // A typed range in data units, drawn through the axis's break.
    let drawn = |i: usize, [lo, hi]: [f64; 2]| match &breaks[i] {
        Some(b) => (b.clamp(lo), b.clamp(hi)),
        None => (lo, hi),
    };
    if let Some(mut panel) = plot.panel(doc) {
        if matches!(chart_kind(&section.content), Some(true)) && !plot.style.reference.is_empty() {
            let refs = reference_layers(&section.content, Some(&doc.project.rows), &plot.style.reference);
            let [ex, ey] = refs.extent();
            panel.x_range = widen_range(panel.x_range, ex);
            panel.y_range = widen_range(panel.y_range, ey);
            let front = refs.front.marks;
            panel.marks.splice(0..0, refs.back.marks);
            panel.marks.extend(front);
            panel.key.extend(refs.back.key.into_iter().chain(refs.front.key));
        }
        if let Some(r) = axes.x.range {
            panel.x_range = drawn(0, r);
        }
        if let Some(r) = axes.y.range {
            let (lo, hi) = drawn(1, r);
            panel.y_range = if panel.flip_y { (-hi, -lo) } else { (lo, hi) };
        }
        let axis_title = |a: &AxisSettings, drawn: &str| {
            if a.show_title { a.title.clone().unwrap_or_else(|| drawn.to_owned()) } else { String::new() }
        };
        panel.x_title = axis_title(&axes.x, &panel.x_title);
        panel.y_title = axis_title(&axes.y, &panel.y_title);
        // The card shows the section's heading; a typed title replaces it.
        panel.title = match (&axes.title, axes.show_title) {
            (Some(t), true) => t.clone(),
            _ => String::new(),
        };
        if !axes.show_key {
            panel.key.clear();
        }
        broken_axes(&mut panel, &breaks, times);
        chart["panels"] = json!([super::chart::panel_json(panel)]);
    }
    let axis = |a: &AxisSettings| {
        let (format, digits) = match a.format {
            TickFormat::Auto => ("auto", 0),
            TickFormat::Decimals(n) => ("decimals", n),
            TickFormat::Percent(n) => ("percent", n),
            TickFormat::Scientific(n) => ("scientific", n),
        };
        let custom: Vec<Value> = a
            .custom_ticks
            .iter()
            .map(|c| json!([c.value, stat_viz::MathText::parse(&c.label).plain_text()]))
            .collect();
        json!({
            "custom": custom,
            "step": match a.major { MajorTicks::Auto => Value::Null, MajorTicks::Every(v) => json!(v) },
            "grid": match a.grid { GridLines::MajorOnly => "major", GridLines::MajorAndMinor => "major-and-minor", GridLines::None => "none" },
            "tick_labels": a.tick_labels,
            "format": format,
            "digits": digits,
        })
    };
    chart["axes"] = json!({ "x": axis(&axes.x), "y": axis(&axes.y) });
    Some(chart)
}

/// Label the broken axes of `panel` (drawn in broken units) with their
/// data values, over its range and well beyond it so dragged rulers keep
/// their ticks, and mark each cut with a pair of slashes across the frame
/// edge.
fn broken_axes(
    panel: &mut ChartPanel,
    breaks: &[Option<stat_viz::BrokenAxis>; 2],
    times: [Option<stat_data::TemporalDisplay>; 2],
) {
    let ink = stat_viz::Rgba::rgb(100, 116, 139);
    let (x0, x1) = panel.x_range;
    let (y0, y1) = panel.y_range;
    for (i, b) in breaks.iter().enumerate() {
        let Some(b) = b else { continue };
        let axis = stat_viz::frame::AxisSpec {
            name: String::new(),
            kind: stat_viz::frame::AxisKind::Continuous,
            scale: stat_viz::AxisScale::Linear,
            time: times[i],
        };
        let (lo, hi) = if i == 0 { (x0, x1) } else { (y0, y1) };
        let span = hi - lo;
        let ticks = b.ticks(&axis, lo - 2.0 * span, hi + 2.0 * span, 30);
        // Two slashes a little across the edge, in each axis's own units.
        let (dx, dy) = ((x1 - x0) * 0.012, (y1 - y0) * 0.03);
        let mut slashes = Vec::new();
        for c in b.cuts() {
            for shift in [-1.0, 1.0] {
                if i == 0 {
                    let at = c + shift * dx;
                    slashes.push([[at - dx, y0 - dy], [at + dx, y0 + dy]]);
                } else {
                    let at = c + shift * dy;
                    slashes.push([[x0 - dx, at - dy], [x0 + dx, at + dy]]);
                }
            }
        }
        if i == 0 {
            panel.x_ticks = Some(ticks);
        } else {
            panel.y_ticks = Some(ticks);
        }
        panel.marks.push(stat_viz::Mark::Segments { segments: slashes, color: ink, width: 1.5, name: String::new() });
    }
}

// ---------------------------------------------------------------- figures

fn format_of(name: &str) -> AgentResult<VectorFormat> {
    match name.to_ascii_lowercase().as_str() {
        "png" => Ok(VectorFormat::Png),
        "svg" => Ok(VectorFormat::Svg),
        "pdf" => Ok(VectorFormat::Pdf),
        "eps" => Ok(VectorFormat::Eps),
        other => Err(bad(format!("{other:?} is not PNG, SVG, PDF or EPS"))),
    }
}

/// The plot as a figure in `format`, drawn as `look` says, showing `view`
/// (the plot's typed ranges, else its fitted ones, when `None`).
fn figure(
    doc: &OpenDocument,
    plot: &Plot,
    view: Option<ViewBounds>,
    look: &ExportLook,
    format: VectorFormat,
) -> AgentResult<Vec<u8>> {
    let axes = plot.axes();
    let mut layout = FigureLayout::default().with_axes(axes.clone());
    layout.category_labels = axes.category_labels;
    layout.view = view.or_else(|| {
        let panel = plot.panel(doc)?;
        let (x, y) = (axes.x.range, axes.y.range);
        if x.is_none() && y.is_none() {
            return None;
        }
        let [x_min, x_max] = x.unwrap_or([panel.x_range.0, panel.x_range.1]);
        let [y_min, y_max] = y.unwrap_or([panel.y_range.0, panel.y_range.1]);
        Some(ViewBounds { x_min, x_max, y_min, y_max })
    });
    let rows = plot_rows(doc, plot.report);
    let draw = |format: VectorFormat, layout: FigureLayout| {
        section_figure_styled(&plot.section, Some(&rows), format, layout, &plot.style.reference)
    };
    let missing = || bad(format!("{:?} cannot be drawn as a picture", plot.section.title));
    if look.draws_as_plain() {
        return draw(format, layout).ok_or_else(missing);
    }
    let natural =
        draw(VectorFormat::Drawing, layout.clone()).as_deref().and_then(Drawing::from_bytes).ok_or_else(missing)?;
    let sized = !matches!(plot.section.content, SectionContent::Tree(_) | SectionContent::CauseEffect(_));
    let redraw = |width: f64, height: f64| {
        draw(VectorFormat::Drawing, FigureLayout { width, height, ..layout.clone() })
            .as_deref()
            .and_then(Drawing::from_bytes)
    };
    let redraw: Option<&dyn Fn(f64, f64) -> Option<Drawing>> = if sized { Some(&redraw) } else { None };
    Ok(look_figure(look, format, &natural, redraw))
}

fn export_plot(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let plot = Plot::find(document(session, args)?, args)?;
    let mut look = plot.style.export.clone();
    if let Some(l) = args.get("look") {
        read_look(l, &mut look)?;
    }
    if args.get("keep").and_then(Value::as_bool).unwrap_or(false) && look != plot.style.export {
        let style = PlotStyle { export: look.clone(), ..plot.style.clone() };
        let before = session.documents().to_vec();
        keep(session, &id, plot.report, &plot.key, style, &plot.default)?;
        super::editing::record_change(session, &before, "Figure settings");
    }
    let view = args.get("view").and_then(Value::as_array).and_then(|v| {
        let n: Vec<f64> = v.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect();
        (n.len() == 4 && n[1] > n[0] && n[3] > n[2]).then(|| ViewBounds {
            x_min: n[0],
            x_max: n[1],
            y_min: n[2],
            y_max: n[3],
        })
    });
    if args.get("preview").and_then(Value::as_bool).unwrap_or(false) {
        // A light preview: the same page at screen resolution.
        look.ppi = 110.0;
    }
    let doc = document(session, args)?;
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or_default().to_owned();
        let format = format_of(args.get("format").and_then(Value::as_str).unwrap_or(&ext))?;
        let bytes = figure(doc, &plot, view, &look, format)?;
        app_model::safe_write::write_file(path, bytes).map_err(|e| AgentError::Failed(format!("could not write {path}: {e}")))?;
        return Ok(json!({ "path": path }));
    }
    let names: Vec<String> =
        match (args.get("formats").and_then(Value::as_array), args.get("format").and_then(Value::as_str)) {
            (Some(list), _) => list.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
            (None, Some(f)) => vec![f.to_owned()],
            (None, None) => vec!["png".to_owned()],
        };
    let mut out = serde_json::Map::new();
    for name in names {
        let bytes = figure(doc, &plot, view, &look, format_of(&name)?)?;
        out.insert(name.to_ascii_lowercase(), json!(crate::base64(&bytes)));
    }
    Ok(Value::Object(out))
}

// ---------------------------------------------------------------- copy and paste

fn parts(v: Option<&Value>) -> StyleParts {
    let mut p = StyleParts::default();
    if let Some(v) = v {
        flag(v, "ranges", &mut p.ranges);
        flag(v, "axes", &mut p.axes);
        flag(v, "text", &mut p.text);
        flag(v, "reference", &mut p.reference);
        flag(v, "key", &mut p.key);
    }
    p
}

/// Every plot of report `i` of `doc`: its key, default and current style.
fn plots_of(doc: &OpenDocument, i: usize) -> Vec<Plot> {
    let Some(saved) = doc.project.reports.get(i) else { return Vec::new() };
    if matches!(saved.unscoped(), SavedReport::Graph { .. }) {
        return Vec::new();
    }
    let Ok(computed) = app_model::report_cache::computed(saved, &doc.project.table, &doc.project.rows) else { return Vec::new() };
    (0..computed.sections.len())
        .filter(|&k| app_model::report_figure::is_plot(&computed.sections[k].content))
        .map(|k| Plot::of(saved, i, &computed.sections, k))
        .collect()
}

fn paste(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let from_json = super::files::engine_json(args.get("style").ok_or_else(|| bad("`style` is missing"))?)?;
    let mut from = PlotStyle::default();
    plot_style_from_json(&from_json, &mut from, StyleTitles::With).map_err(failed)?;
    let parts = parts(args.get("parts"));
    if parts.is_empty() {
        return Err(bad("choose what to paste"));
    }
    let id = text(args, "table")?.to_owned();
    // (table, plot) pairs to paste onto.
    let mut targets: Vec<(String, Plot)> = Vec::new();
    match args.get("onto").and_then(Value::as_str).unwrap_or("plot") {
        "plot" => targets.push((id.clone(), Plot::find(document(session, args)?, args)?)),
        "report" => {
            let doc = document(session, args)?;
            targets.extend(plots_of(doc, index(args, "report")).into_iter().map(|p| (id.clone(), p)));
        }
        "tables" => {
            let mut tables = super::ids(args);
            if tables.is_empty() {
                tables.push(id.clone());
            }
            for t in tables {
                let doc = session.document(&t).ok_or_else(|| bad(format!("no open table is {t:?}")))?;
                for i in 0..doc.project.reports.len() {
                    targets.extend(plots_of(doc, i).into_iter().map(|p| (t.clone(), p)));
                }
            }
        }
        other => return Err(bad(format!("cannot paste onto {other:?}"))),
    }
    let before = session.documents().to_vec();
    let mut changed = 0;
    for (t, plot) in targets {
        let mut style = plot.style.clone();
        paste_style(parts, &from, &mut style);
        if keep(session, &t, plot.report, &plot.key, style, &plot.default)? {
            changed += 1;
        }
    }
    super::editing::record_change(session, &before, "Paste plot style");
    Ok(json!({ "plots": changed }))
}

// ---------------------------------------------------------------- tapped points

/// The columns shown with a tapped point (the desktop's "Show on hover in
/// plots") and their values in `row`.
fn point_info(doc: &OpenDocument, row: usize) -> AgentResult<Value> {
    let table = &doc.project.table;
    if row >= table.n_rows() {
        return Err(bad(format!("there is no row {}", row + 1)));
    }
    let values: Vec<Value> = table
        .columns()
        .iter()
        .filter(|c| c.hover)
        .map(|c| {
            let v = c.level_text(row);
            json!([c.name, if v.is_empty() { "missing".to_owned() } else { v }])
        })
        .collect();
    Ok(json!({ "row": row, "excluded": doc.project.rows.is_excluded(row), "values": values }))
}

fn hover_columns(doc: &OpenDocument) -> Value {
    let list: Vec<Value> =
        doc.project.table.columns().iter().map(|c| json!({ "name": c.name, "on": c.hover })).collect();
    json!({ "columns": list })
}

fn set_hover(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let name = text(args, "column")?;
    let on = args.get("on").and_then(Value::as_bool).ok_or_else(|| bad("`on` is missing"))?;
    let doc = document(session, args)?;
    let j = doc
        .project
        .table
        .columns()
        .iter()
        .position(|c| c.name == name)
        .ok_or_else(|| bad(format!("no column {name:?}")))?;
    if doc.project.table.columns()[j].hover != on {
        super::editing::apply_edit(session, &id, app_model::editing::Edit::SetHover { index: j, hover: on })?;
    }
    Ok(hover_columns(document(session, args)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(session: &mut Session, sample: &str) -> String {
        let out = super::super::call(session, "open_sample", &json!({ "name": sample })).expect("sample opens");
        out["tables"][0]["id"].as_str().expect("id").to_owned()
    }

    /// The first report section of the table's reports that draws an x–y
    /// plot: (report, section).
    fn xy_plot(session: &Session, id: &str) -> (usize, usize) {
        let doc = session.document(id).expect("doc");
        for i in 0..doc.project.reports.len() {
            let Ok(c) = app_model::run_report(&doc.project.reports[i], &doc.project.table, &doc.project.rows) else {
                continue;
            };
            if let Some(k) = c.sections.iter().position(|s| matches!(s.content, SectionContent::Plot(_))) {
                return (i, k);
            }
        }
        panic!("no x–y plot");
    }

    fn first_sample_with_plot(session: &mut Session) -> (String, usize, usize) {
        for s in app_model::sample::catalog() {
            let id = open(session, s.name);
            let doc = session.document(&id).expect("doc");
            for i in 0..doc.project.reports.len() {
                let Ok(c) = app_model::run_report(&doc.project.reports[i], &doc.project.table, &doc.project.rows)
                else {
                    continue;
                };
                if let Some(k) = c.sections.iter().position(|s| matches!(s.content, SectionContent::Plot(_))) {
                    return (id, i, k);
                }
            }
        }
        panic!("no sample has an x–y plot");
    }

    #[test]
    fn settings_round_trip_show_on_screen_and_undo() {
        let mut session = Session::default();
        let (id, report, section) = first_sample_with_plot(&mut session);
        let args = json!({ "table": id, "report": report, "section": section });
        let s = call(&mut session, "plot_settings", &args).expect("settings");
        assert_eq!(s["changed"], json!(false));
        assert_eq!(s["xy"], json!(true));
        let change = json!({
            "table": id, "report": report, "section": section,
            "settings": {
                "title": "Custom", "show_key": false,
                "x": { "title": "Across", "min": 0.0, "max": 100.0, "step": 25.0, "grid": "none", "format": "decimals", "digits": 2 },
                "reference": { "lines": [{ "orientation": "horizontal", "value": { "stat": "mean" }, "label": "Mean" }], "bands": [] },
            }
        });
        let s = call(&mut session, "set_plot_settings", &change).expect("set");
        assert_eq!(s["changed"], json!(true));
        assert_eq!(s["title"], json!("Custom"));
        assert_eq!(s["x"]["min"], json!(0.0));
        assert_eq!(s["x"]["step"], json!(25.0));
        assert_eq!(s["x"]["digits"], json!(2));
        assert_eq!(s["reference"]["lines"].as_array().map(Vec::len), Some(1));
        // Kept in the report's plot styles, as the desktop keeps them.
        let doc = session.document(&id).expect("doc");
        assert_eq!(doc.project.reports[report].scope().map(|s| s.plot_styles.len()), Some(1));
        // The report's chart shows them.
        let view =
            super::super::call(&mut session, "report", &json!({ "table": id, "report": report })).expect("report");
        let chart = &view["sections"][section]["chart"];
        assert_eq!(chart["axes"]["x"]["step"], json!(25.0));
        assert_eq!(chart["panels"][0]["x_range"], json!([0.0, 100.0]));
        assert_eq!(chart["panels"][0]["x_title"], json!("Across"));
        assert_eq!(chart["panels"][0]["title"], json!("Custom"));
        let rules = chart["panels"][0]["marks"].as_array().expect("marks").iter().filter(|m| m["t"] == "rule").count();
        assert!(rules >= 1, "the reference line is drawn");
        // One step on the undo list.
        super::super::call(&mut session, "undo", &json!({ "table": id })).expect("undo");
        let s = call(&mut session, "plot_settings", &args).expect("settings");
        assert_eq!(s["changed"], json!(false));
        // Reset goes back to the defaults.
        call(&mut session, "set_plot_settings", &change).expect("set");
        let s = call(&mut session, "reset_plot_settings", &args).expect("reset");
        assert_eq!(s["changed"], json!(false));
        assert!(session.document(&id).expect("doc").project.reports[report].scope().is_none());
    }

    #[test]
    fn an_axis_given_one_end_keeps_the_automatic_other_end() {
        let mut session = Session::default();
        let (id, report, section) = first_sample_with_plot(&mut session);
        let set = |session: &mut Session, axis: Value| {
            call(session, "set_plot_settings", &json!({ "table": id, "report": report, "section": section, "settings": { "x": axis } }))
        };
        let lo = set(&mut session, json!({ "min": -1.0e9 })).expect("minimum only");
        let (min, max) = (lo["x"]["min"].as_f64().expect("min"), lo["x"]["max"].as_f64().expect("max"));
        assert_eq!(min, -1.0e9);
        assert!(max > min);
        let hi = set(&mut session, json!({ "min": null, "max": 1.0e9 })).expect("maximum only");
        assert_eq!(hi["x"]["max"].as_f64(), Some(1.0e9));
        assert!(hi["x"]["min"].as_f64().is_some_and(|m| m < 1.0e9));
    }

    #[test]
    fn plots_export_in_every_format_with_a_look() {
        let mut session = Session::default();
        let (id, report, section) = first_sample_with_plot(&mut session);
        let args =
            json!({ "table": id, "report": report, "section": section, "formats": ["png", "svg", "pdf", "eps"] });
        let out = call(&mut session, "export_plot", &args).expect("export");
        for f in ["png", "svg", "pdf", "eps"] {
            assert!(out[f].as_str().is_some_and(|s| !s.is_empty()), "{f} written");
        }
        let dir = std::env::temp_dir().join(format!("acraft-plot-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("plot.png");
        let look = json!({ "size": { "width": 89.0, "height": 60.0, "unit": "mm" }, "ppi": 150.0, "font": "serif", "transparent": true });
        call(
            &mut session,
            "export_plot",
            &json!({ "table": id, "report": report, "section": section, "path": path.to_str(), "look": look, "keep": true }),
        )
        .expect("save");
        let png = std::fs::read(&path).expect("file");
        // 89 mm at 150 ppi is 526 pixels wide.
        let width = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
        assert!((520..=530).contains(&width), "width {width}");
        let s = call(&mut session, "plot_settings", &json!({ "table": id, "report": report, "section": section }))
            .expect("settings");
        assert_eq!(s["export"]["font"], json!("serif"));
        assert_eq!(s["export"]["size"]["width"], json!(89.0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn styles_paste_onto_a_report_and_tapped_points_show_chosen_columns() {
        let mut session = Session::default();
        let (id, report, section) = first_sample_with_plot(&mut session);
        let args = json!({ "table": id, "report": report, "section": section });
        call(
            &mut session,
            "set_plot_settings",
            &json!({ "table": id, "report": report, "section": section, "settings": { "y": { "grid": "major-and-minor" }, "show_key": false } }),
        )
        .expect("set");
        let copied = call(&mut session, "copy_plot_style", &args).expect("copy");
        let pasted = call(
            &mut session,
            "paste_plot_style",
            &json!({ "table": id, "report": report, "section": section, "style": copied["style"], "onto": "tables", "tables": [id] }),
        )
        .expect("paste");
        assert!(pasted["plots"].as_u64().is_some());
        let (r2, k2) = xy_plot(&session, &id);
        let s = call(&mut session, "plot_settings", &json!({ "table": id, "report": r2, "section": k2 }))
            .expect("settings");
        assert_eq!(s["y"]["grid"], json!("major-and-minor"));

        let cols = call(&mut session, "hover_columns", &json!({ "table": id })).expect("columns");
        let name = cols["columns"][0]["name"].as_str().expect("name").to_owned();
        call(&mut session, "set_hover_column", &json!({ "table": id, "column": name, "on": true })).expect("hover");
        let info = call(&mut session, "point_info", &json!({ "table": id, "row": 0 })).expect("info");
        assert_eq!(info["values"][0][0], json!(name));
        assert_eq!(info["excluded"], json!(false));
    }

    #[test]
    fn broken_axes_and_custom_tick_labels_show_on_screen() {
        let mut session = Session::default();
        let (id, report, section) = first_sample_with_plot(&mut session);
        let view = super::super::call(&mut session, "report", &json!({ "table": id, "report": report })).expect("report");
        let range = view["sections"][section]["chart"]["panels"][0]["x_range"].clone();
        let (lo, hi) = (range[0].as_f64().expect("lo"), range[1].as_f64().expect("hi"));
        let (from, to) = (lo + 0.4 * (hi - lo), lo + 0.5 * (hi - lo));
        {
            let doc = session.document(&id).expect("doc");
            let computed =
                app_model::run_report(&doc.project.reports[report], &doc.project.table, &doc.project.rows).expect("runs");
            let key = style_key(&computed.sections, section);
            let mut style = PlotStyle::of(&default_axes(&computed.sections[section]));
            style.axes.x.breaks = stat_viz::AxisBreaks::single(from, to);
            style.axes.y.custom_ticks = vec![stat_viz::axis_settings::CustomTick { value: 0.0, label: "\\alpha".into() }];
            let doc = session.document_mut(&id).expect("doc");
            let (inner, mut scope) = doc.project.reports[report].clone().split_scope();
            scope.set_plot_style(&key, Some(style));
            doc.project.reports[report] = inner.with_scope(scope);
        }
        let view = super::super::call(&mut session, "report", &json!({ "table": id, "report": report })).expect("report");
        let chart = &view["sections"][section]["chart"];
        assert!(chart["panels"][0]["x_ticks"].as_array().is_some_and(|t| !t.is_empty()), "broken axis ticks");
        let slashes = chart["panels"][0]["marks"].as_array().expect("marks").iter().any(|m| m["t"] == "segments");
        assert!(slashes, "break marks drawn");
        let points = chart["targets"]["points"].as_array().expect("points");
        assert!(points.iter().all(|p| p["vx"].is_number() || p["x"].is_null()), "tapped points read data values");
        assert!(points.iter().filter_map(|p| p["vx"].as_f64()).all(|v| !(v > from && v < to)));
        assert_eq!(chart["axes"]["y"]["custom"][0][1], json!("α"));
    }
}

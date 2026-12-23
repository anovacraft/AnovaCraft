//! Plot sections as chart data the iPhone app draws natively: the panels of
//! [`app_model::report_figure::section_panels`] (marks in data units, axes,
//! key, colour bar) and, for linked selection, the places each row is
//! drawn ("targets"), so the phone can hit-test taps and boxes and ring the
//! selected rows without asking the engine again.
//!
//! Colours are `rrggbbaa` hex for the light canvas with a dark-canvas
//! counterpart ([`stat_viz::palette::for_dark`]). Coordinates that are not
//! finite are `null`, which breaks a line.

use app_model::report::{ReportSection, SectionContent, TreeDiagram};
use app_model::report_figure::{section_panels, tree_node_boxes};
use serde_json::{Value, json};
use stat_data::RowStateManager;
use stat_viz::export::ChartPanel;
use stat_viz::{KeyGlyph, LinePattern, Mark, MarkShape, Rgba, TextAnchor};

fn hex(c: Rgba) -> String {
    let [r, g, b, a] = c.0;
    format!("{r:02x}{g:02x}{b:02x}{a:02x}")
}

/// A colour as `[light, dark]` hex.
pub(super) fn colour(c: Rgba) -> Value {
    let opaque = Rgba([c.0[0], c.0[1], c.0[2], 255]);
    let dark = stat_viz::palette::for_dark(opaque);
    json!([hex(c), hex(Rgba([dark.0[0], dark.0[1], dark.0[2], c.0[3]]))])
}

fn num(x: f64) -> Value {
    if x.is_finite() { json!(x) } else { Value::Null }
}

fn point(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}

fn path(points: &[[f64; 2]]) -> Value {
    Value::Array(points.iter().copied().map(point).collect())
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

fn pattern(p: LinePattern) -> &'static str {
    match p {
        LinePattern::Solid => "solid",
        LinePattern::Dashed => "dashed",
        LinePattern::Dotted => "dotted",
        LinePattern::DashDot => "dashdot",
    }
}

fn anchor(a: TextAnchor) -> &'static str {
    match a {
        TextAnchor::RightOfText => "end",
        TextAnchor::LeftOfText => "start",
        TextAnchor::Centre => "centre",
        TextAnchor::Above => "above",
    }
}

fn mark(m: &Mark) -> Value {
    match m {
        Mark::Points { points, color, shape: s, radius, filled, name } => json!({
            "t": "points", "p": path(points), "c": colour(*color), "shape": shape(*s),
            "r": radius, "filled": filled, "name": name,
        }),
        Mark::Line { points, color, width, pattern: p, name } => json!({
            "t": "line", "p": path(points), "c": colour(*color), "w": width, "dash": pattern(*p), "name": name,
        }),
        Mark::Band { lower, upper, color, name } => json!({
            "t": "band", "lower": path(lower), "upper": path(upper), "c": colour(*color), "name": name,
        }),
        Mark::Polygon { points, fill, stroke, name } => json!({
            "t": "polygon", "p": path(points), "fill": colour(*fill), "stroke": colour(*stroke), "name": name,
        }),
        Mark::Area { rings, color, name, .. } => json!({
            "t": "area", "rings": rings.iter().map(|r| path(r)).collect::<Vec<_>>(), "c": colour(*color), "name": name,
        }),
        Mark::Segments { segments, color, width, name } => json!({
            "t": "segments",
            "s": segments.iter().map(|[a, b]| json!([point(*a), point(*b)])).collect::<Vec<_>>(),
            "c": colour(*color), "w": width, "name": name,
        }),
        Mark::Arrow { from, to, color, width } => json!({
            "t": "arrow", "from": point(*from), "to": point(*to), "c": colour(*color), "w": width,
        }),
        Mark::Rule { at, vertical, color, width, pattern: p, label, name } => json!({
            "t": "rule", "at": num(*at), "vertical": vertical, "c": colour(*color), "w": width,
            "dash": pattern(*p), "label": label, "name": name,
        }),
        Mark::Span { from, to, vertical, color, name } => json!({
            "t": "span", "from": num(*from), "to": num(*to), "vertical": vertical, "c": colour(*color), "name": name,
        }),
        Mark::Text { at, text, color, anchor: a, .. } => json!({
            "t": "text", "at": point(*at), "text": text, "c": colour(*color), "anchor": anchor(*a),
        }),
    }
}

fn glyph(g: KeyGlyph) -> Value {
    match g {
        KeyGlyph::Line(p) => json!({ "t": "line", "dash": pattern(p) }),
        KeyGlyph::Area(fill) => json!({ "t": "area", "fill": colour(fill) }),
        KeyGlyph::Marker(s, filled) => json!({ "t": "marker", "shape": shape(s), "filled": filled }),
    }
}

fn ticks(t: Option<&Vec<(f64, String)>>) -> Value {
    t.map_or(Value::Null, |t| Value::Array(t.iter().map(|(v, l)| json!([num(*v), l])).collect()))
}

fn time(t: Option<stat_data::TemporalDisplay>) -> Value {
    use stat_data::TemporalFormat;
    t.map_or(Value::Null, |t| {
        let format = match t.format {
            TemporalFormat::Date => "date",
            TemporalFormat::DateTime => "datetime",
            TemporalFormat::TimeOfDay => "time",
            TemporalFormat::Duration => "duration",
        };
        json!({ "format": format, "offset": t.offset_minutes })
    })
}

/// A valid range: as given, or fitted to the marks when empty.
fn ranges(panel: &mut ChartPanel) {
    let bad = |r: (f64, f64)| !(r.0.is_finite() && r.1.is_finite() && r.1 > r.0);
    if bad(panel.x_range) || bad(panel.y_range) {
        let (x, y) = (panel.x_range, panel.y_range);
        panel.fit_ranges();
        if !bad(x) {
            panel.x_range = x;
        }
        if !bad(y) {
            panel.y_range = y;
        }
    }
    for r in [&mut panel.x_range, &mut panel.y_range] {
        if bad(*r) {
            let mid = if r.0.is_finite() { r.0 } else { 0.0 };
            *r = (mid - 1.0, mid + 1.0);
        }
    }
}

/// One panel as JSON.
pub(crate) fn panel_json(mut panel: ChartPanel) -> Value {
    ranges(&mut panel);
    let image = panel.image.as_ref().filter(|i| i.bitmap.is_valid()).map_or(Value::Null, |i| {
        json!({
            "png": crate::base64(&i.bitmap.to_png()),
            "x": [num(i.x.0), num(i.x.1)],
            "y": [num(i.y.0), num(i.y.1)],
        })
    });
    let color_bar = panel.color_bar.as_ref().map_or(Value::Null, |b| {
        json!({
            "title": b.title,
            "colors": b.colors.iter().map(|c| colour(*c)).collect::<Vec<_>>(),
            "labels": b.labels,
        })
    });
    json!({
        "title": panel.title,
        "x_title": panel.x_title,
        "y_title": panel.y_title,
        "x_range": [panel.x_range.0, panel.x_range.1],
        "y_range": [panel.y_range.0, panel.y_range.1],
        "x_ticks": ticks(panel.x_ticks.as_ref()),
        "y_ticks": ticks(panel.y_ticks.as_ref()),
        "x_time": time(panel.x_time),
        "y_time": time(panel.y_time),
        "bare": panel.bare,
        "flip_y": panel.flip_y,
        "marks": panel.marks.iter().map(mark).collect::<Vec<_>>(),
        "labels": panel.labels.iter().map(|l| json!({
            "at": point(l.at), "text": l.text, "size": l.size, "c": colour(l.color),
            "align": l.align, "valign": l.valign, "bold": l.bold,
        })).collect::<Vec<_>>(),
        "key": panel.key.iter().map(|k| json!({
            "label": k.label, "c": colour(k.color), "glyph": glyph(k.glyph),
        })).collect::<Vec<_>>(),
        "color_bar": color_bar,
        "image": image,
    })
}

/// Where rows are drawn in a section's panel, for tapping and box
/// selection: points (`x`, `y`, `rows`) and boxes (`x0`, `y0`, `x1`, `y1`,
/// `rows`; bars, Pareto bars and tree nodes).
fn targets(content: &SectionContent, collapsed: &dyn Fn(usize) -> bool) -> Value {
    let pt = |x: f64, y: f64, rows: &[usize]| json!({ "x": num(x), "y": num(y), "rows": rows });
    let bx = |x0: f64, y0: f64, x1: f64, y1: f64, rows: &[usize]| {
        json!({ "x0": num(x0.min(x1)), "y0": num(y0.min(y1)), "x1": num(x0.max(x1)), "y1": num(y0.max(y1)), "rows": rows })
    };
    let (points, boxes): (Vec<Value>, Vec<Value>) = match content {
        SectionContent::Plot(p) => (p.points.iter().map(|r| pt(r.x, r.y, &[r.row])).collect(), Vec::new()),
        SectionContent::Survival(s) => (s.points.iter().map(|r| pt(r.x, r.y, &[r.row])).collect(), Vec::new()),
        SectionContent::BoxPlot(b) => (b.points.iter().map(|r| pt(r.x, 0.0, &[r.row])).collect(), Vec::new()),
        SectionContent::ControlChart(c) => {
            (c.points.iter().filter(|p| !p.rows.is_empty()).map(|p| pt(p.sample as f64, p.value, &p.rows)).collect(), Vec::new())
        }
        SectionContent::Bars(b) => (
            Vec::new(),
            b.bars
                .iter()
                .filter(|bar| !bar.rows.is_empty())
                .map(|bar| bx(bar.center - bar.width / 2.0, 0.0, bar.center + bar.width / 2.0, bar.count() as f64, &bar.rows))
                .collect(),
        ),
        SectionContent::Pareto(p) => {
            let half = app_model::pareto_chart::PARETO_BAR_WIDTH / 2.0;
            let mut boxes = Vec::new();
            for (panel, xs) in p.panels.iter().zip(p.bar_x()) {
                for (bar, x) in panel.bars.iter().zip(xs) {
                    if !bar.rows.is_empty() {
                        boxes.push(bx(x - half, 0.0, x + half, p.height(bar), &bar.rows));
                    }
                }
            }
            (Vec::new(), boxes)
        }
        SectionContent::Tree(d) => (Vec::new(), tree_targets(d, collapsed)),
        _ => (Vec::new(), Vec::new()),
    };
    json!({ "points": points, "boxes": boxes })
}

fn tree_targets(d: &TreeDiagram, collapsed: &dyn Fn(usize) -> bool) -> Vec<Value> {
    tree_node_boxes(d, collapsed)
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let [x0, y0, x1, y1] = (*b)?;
            let node = &d.nodes[i];
            Some(json!({
                "x0": x0, "y0": y0, "x1": x1, "y1": y1, "rows": node.rows,
                "node": i, "branches": !node.children.is_empty(),
            }))
        })
        .collect()
}

/// A plot section as chart data (`None` for tables, notes and formulas).
/// `collapsed` lists the decision-tree nodes whose branches are hidden.
#[must_use]
pub(crate) fn section_chart(section: &ReportSection, rows: &RowStateManager, collapsed: &[usize]) -> Option<Value> {
    let hidden = |i: usize| collapsed.contains(&i);
    let panels = section_panels(section, Some(rows), &hidden)?;
    let kind = match &section.content {
        SectionContent::Tree(_) => "tree",
        SectionContent::CauseEffect(_) => "diagram",
        SectionContent::WordCloud(_) => "words",
        SectionContent::HeatMap(_) | SectionContent::IntensityMap(_) | SectionContent::Raster(_) => "map",
        _ => "plot",
    };
    Some(json!({
        "form": kind,
        "panels": panels.into_iter().map(panel_json).collect::<Vec<_>>(),
        "targets": targets(&section.content, &hidden),
        "selected": colour(stat_viz::palette::SELECTED),
    }))
}

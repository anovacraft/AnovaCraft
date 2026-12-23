//! Figure pages on the iPhone (Visualize ▸ Figure page): several plots on
//! one page in a grid with panel letters, written as one PNG, SVG, PDF or
//! EPS file by [`stat_viz::figure_page`]. The phone keeps the list of
//! panels; each is redrawn at its cell's size, so its text keeps its point
//! size, as on the desktop.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `figure_page` | `panels`, `page`, `output`, `path` (optional) | with `path`: `path`; without: `png` (a preview) |
//!
//! A panel is `{ "table", "report", "section" }` (a report's plot) or
//! `{ "table", "spec" }` (a graph), with `span` (columns, 1 by default).
//! `page`: `width_mm`, `height_mm`, `columns`, `gap_mm`, `title`, `letters`
//! (`upper`, `lower`, `upper_paren`, `lower_paren`, `none`), `letter_size`,
//! `own_titles`. `output`: `format` (`png`, `svg`, `pdf`, `eps`; by the
//! path's extension when left out), `dpi`, `cmyk`, `transparent`, `font`
//! (`sans`, `serif`).

use serde_json::{Value, json};
use stat_viz::export::VectorFormat;
use stat_viz::figure_page::{Drawing, LengthUnit, PageLayout, PageOutput, PanelLetters, export_page};
use stat_viz::plot_style::PlotFont;

use super::{bad, text};
use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 1] = ["figure_page"];

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

fn number(v: &Value, key: &str, default: f64) -> f64 {
    v.get(key).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(default)
}

fn layout(page: &Value) -> (PageLayout, bool) {
    let mm = |x: f64| LengthUnit::Millimetres.to_points(x);
    let d = PageLayout::default();
    let letters = match page.get("letters").and_then(Value::as_str) {
        Some("lower") => PanelLetters::Lower,
        Some("upper_paren") => PanelLetters::UpperParenthesized,
        Some("lower_paren") => PanelLetters::LowerParenthesized,
        Some("none") => PanelLetters::None,
        _ => PanelLetters::Upper,
    };
    let l = PageLayout {
        width: mm(number(page, "width_mm", 183.0)),
        height: mm(number(page, "height_mm", 120.0)),
        columns: page.get("columns").and_then(Value::as_u64).map_or(d.columns, |c| usize::try_from(c).unwrap_or(1).clamp(1, 6)),
        gap: mm(number(page, "gap_mm", 2.0)).max(0.0),
        title: page.get("title").and_then(Value::as_str).unwrap_or("").to_owned(),
        letters,
        letter_size: number(page, "letter_size", 12.0).clamp(6.0, 36.0),
    };
    (l, page.get("own_titles").and_then(Value::as_bool).unwrap_or(false))
}

/// One panel drawn at `width` × `height` points, kept as a drawing.
fn panel(session: &Session, p: &Value, width: f64, height: f64, own_title: bool) -> AgentResult<Drawing> {
    let doc = super::document(session, p)?;
    let (table, rows) = (&doc.project.table, &doc.project.rows);
    let bytes = if let Some(spec) = p.get("spec") {
        let mut spec =
            app_model::graph_json::graph_from_json(&super::files::engine_json(spec)?).map_err(failed)?;
        if !own_title {
            spec.axes.title = Some(" ".to_owned());
        }
        super::graph::draw(&spec, table, rows, VectorFormat::Drawing, width, height)?
    } else {
        let i = super::index(p, "report");
        let saved = doc.project.reports.get(i).ok_or_else(|| bad("no such report"))?;
        let computed = app_model::report_cache::computed(saved, table, rows).map_err(failed)?;
        let title = text(p, "section")?;
        let section = computed.sections.iter().find(|s| s.title == title).ok_or_else(|| bad(format!("no section {title:?}")))?;
        let section = if own_title { section.clone() } else { app_model::ReportSection { title: String::new(), ..section.clone() } };
        let layout = app_model::report_figure::FigureLayout { width, height, ..Default::default() };
        let rows = saved.plot_rows(table, rows);
        app_model::report_figure::section_figure_with(&section, Some(&rows), VectorFormat::Drawing, layout)
            .ok_or_else(|| bad(format!("{title:?} cannot be drawn as a picture")))?
    };
    Drawing::from_bytes(&bytes).ok_or_else(|| AgentError::Failed("the plot could not be drawn".into()))
}

/// Run a figure page command (see the module's table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    if command != "figure_page" {
        return Err(bad(format!("unknown command {command:?}")));
    }
    let panels = args.get("panels").and_then(Value::as_array).ok_or_else(|| bad("`panels` is missing"))?;
    if panels.is_empty() {
        return Err(bad("add a plot to the page first"));
    }
    let (page, own_titles) = layout(args.get("page").unwrap_or(&Value::Null));
    let spans: Vec<usize> = panels
        .iter()
        .map(|p| p.get("span").and_then(Value::as_u64).map_or(1, |s| usize::try_from(s).unwrap_or(1)))
        .collect();
    let cells = page.cells(&spans);
    let drawings: Vec<Option<Drawing>> = panels
        .iter()
        .zip(&cells)
        .map(|(p, c)| panel(session, p, c[2] - c[0], c[3] - c[1], own_titles).ok())
        .collect();
    let refs: Vec<Option<&Drawing>> = drawings.iter().map(Option::as_ref).collect();
    let missing = drawings.iter().filter(|d| d.is_none()).count();
    let output = args.get("output").unwrap_or(&Value::Null);
    let Some(path) = args.get("path").and_then(Value::as_str) else {
        let dpi = number(output, "preview_dpi", 72.0).clamp(36.0, 220.0);
        let png = export_page(&page, &spans, &refs, PageOutput { format: VectorFormat::Png, dpi, ..PageOutput::default() });
        return Ok(json!({ "png": crate::base64(&png), "missing": missing }));
    };
    let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let format = match output.get("format").and_then(Value::as_str).unwrap_or(ext.as_str()) {
        "png" => VectorFormat::Png,
        "svg" => VectorFormat::Svg,
        "pdf" => VectorFormat::Pdf,
        "eps" => VectorFormat::Eps,
        _ => return Err(bad("name the file with .png, .svg, .pdf or .eps")),
    };
    let out = PageOutput {
        format,
        dpi: number(output, "dpi", 300.0).clamp(36.0, 1200.0),
        cmyk: output.get("cmyk").and_then(Value::as_bool).unwrap_or(false),
        transparent: output.get("transparent").and_then(Value::as_bool).unwrap_or(false),
        font: if output.get("font").and_then(Value::as_str) == Some("serif") { PlotFont::Serif } else { PlotFont::Sans },
    };
    let bytes = export_page(&page, &spans, &refs, out);
    app_model::safe_write::write_file(path, bytes).map_err(|e| AgentError::Failed(format!("could not write {path}: {e}")))?;
    Ok(json!({ "path": path, "missing": missing }))
}

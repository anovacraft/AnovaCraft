//! The graph builder on the iPhone (Visualize ▸ Graph canvas): the phone
//! holds a graph as its project-file JSON ([`app_model::graph_json`]) and
//! changes it only through these commands, which answer with everything
//! the builder draws: the shelves with their columns, the layers, the chart
//! forms, scales, titles, the key, the row filter and each layer's settings
//! as fields (switches, choices, numbers, lists). The picture is drawn by
//! the same figure code that exports graphs on the desktop.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `graph_new` | `table` | the builder |
//! | `graph_open` | `table`, `report` | the builder (of a saved graph) |
//! | `graph_edit` | `table`, `spec`, `edit` | the builder |
//! | `graph_picture` | `table`, `spec`, `width`, `height` (points), `dark` (drawn for a dark screen) | `png` (base64), or `empty` |
//! | `graph_save` | `table`, `spec`, `report` (optional: replace that report) | `report` |
//! | `graph_export` | `table`, `spec`, `path` (`.png`, `.svg`, `.pdf` or `.eps`), `width`, `height` | `path` |
//!
//! Edits (`edit.op`): `assign` (`role`, `column`), `unassign` (`role`,
//! `column`), `move` (`from`, `to`, `column`), `layer` (`layer`, `on`),
//! `order` (`layer`, `forward`), `set` (`layer` or `form`, `key`, `value`),
//! `form` (`form`), `scale` (`axis` x or y, `value`), `legend` (`value`),
//! `title` (`which`: title, x_title, y_title, y2_title; `value`),
//! `filter_add` (`column`), `filter_set` (`index`, `levels` or `min` and
//! `max`), `filter_remove` (`index`), `filter_option` (`key`: show_only,
//! include_only or select; `value`), `clear`.

use app_model::graph_json::{graph_from_json, graph_to_json};
use app_model::{SavedReport, graph_title};
use serde_json::{Map, Value, json};
use stat_data::{ColumnData, DataTable, MeasurementLevel, RowStateManager, SelectionMode};
use stat_viz::export::{Figure, GridRules, RightView, VectorFormat, export_graph_dark, export_graph_full, panel_views};
use stat_viz::summary::{ErrorBars, SummaryStat, ValueLabel};
use stat_viz::{
    AngleUnit, AxisScale, BarLayout, BracketLabel, BracketTest, ElementKind, FilterCondition, GraphForm, GraphSpec,
    JitterKind, LegendPlacement, LineConnect, LineFill, Role, SharedRanges, SmoothMethod,
};

use super::files::engine_json;
use super::{bad, document, text};
use crate::{AgentError, AgentResult, Session};

mod extras;

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 9] = [
    "graph_new",
    "graph_open",
    "graph_edit",
    "graph_picture",
    "graph_save",
    "graph_export",
    "graph_hit",
    "graph_pipeline_save",
    "graph_pipeline_open",
];

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// Run a graph command (see the module's table).
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    if extras::COMMANDS.contains(&command) {
        return extras::call(session, command, args);
    }
    match command {
        "graph_new" => {
            let doc = document(session, args)?;
            builder_with(&doc.project.table, &doc.project.rows, &GraphSpec::default())
        }
        "graph_open" => {
            let doc = document(session, args)?;
            let i = super::index(args, "report");
            match doc.project.reports.get(i) {
                Some(SavedReport::Graph { spec }) => builder_with(&doc.project.table, &doc.project.rows, spec),
                _ => Err(bad("that report is not a graph")),
            }
        }
        "graph_edit" => {
            let doc = document(session, args)?;
            let mut spec = spec_of(args)?;
            let edit = args.get("edit").ok_or_else(|| bad("`edit` is missing"))?;
            let table = &doc.project.table;
            let mut rows = doc.project.rows.clone();
            apply(&mut spec, edit, table, &mut rows)?;
            let out = builder_with(table, &rows, &spec);
            if rows.selected_rows() != doc.project.rows.selected_rows() {
                if let Some(d) = session.document_mut(text(args, "table")?) {
                    d.project.rows = rows;
                }
            }
            out
        }
        "graph_picture" => {
            let doc = document(session, args)?;
            let spec = spec_of(args)?;
            if spec.encoding.is_empty() {
                return Ok(json!({ "empty": true }));
            }
            let (w, h) = size(args);
            let (table, rows) = (&doc.project.table, &doc.project.rows);
            let picture = drawn(&spec, table, rows, VectorFormat::Png, w, h, PictureSize::Fitted, args.get("dark").and_then(Value::as_bool).unwrap_or(false))?;
            let (width, height) = picture.size;
            Ok(json!({ "png": crate::base64(&picture.bytes), "width": width, "height": height }))
        }
        "graph_save" => {
            let id = text(args, "table")?.to_owned();
            let spec = spec_of(args)?;
            let replace = args.get("report").and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok());
            let before = session.documents().to_vec();
            let doc = session.document_mut(&id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
            let saved = SavedReport::Graph { spec: Box::new(spec) };
            let index = match replace {
                Some(i) => match doc.project.reports.get_mut(i) {
                    Some(report @ SavedReport::Graph { .. }) => {
                        *report = saved;
                        i
                    }
                    _ => return Err(AgentError::Failed("This graph was removed.".into())),
                },
                None => {
                    doc.project.reports.insert(0, saved);
                    *session.phone_added.entry(id.clone()).or_insert(0) += 1;
                    0
                }
            };
            // A dashboard tile's working table has its dashboard's Undo.
            if !session.phone_tiles.values().any(|t| *t == id) {
                super::editing::record_change(session, &before, super::editing::SAVE_GRAPH);
            }
            Ok(json!({ "report": index }))
        }
        "graph_export" => {
            let doc = document(session, args)?;
            let spec = spec_of(args)?;
            let path = std::path::PathBuf::from(text(args, "path")?);
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let format = match ext.as_str() {
                "png" => VectorFormat::Png,
                "svg" => VectorFormat::Svg,
                "pdf" => VectorFormat::Pdf,
                "eps" => VectorFormat::Eps,
                _ => return Err(bad("name the file with .png, .svg, .pdf or .eps")),
            };
            let (natural_w, natural_h) = (540.0, 360.0);
            let w = args.get("width").and_then(Value::as_f64).unwrap_or(natural_w);
            let h = args.get("height").and_then(Value::as_f64).unwrap_or(natural_h);
            let bytes = draw(&spec, &doc.project.table, &doc.project.rows, format, w, h)?;
            app_model::safe_write::write_file(&path, bytes)
                .map_err(|e| AgentError::Failed(format!("could not write {}: {e}", path.display())))?;
            Ok(json!({ "path": path.display().to_string() }))
        }
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn spec_of(args: &Value) -> AgentResult<GraphSpec> {
    let v = args.get("spec").ok_or_else(|| bad("`spec` is missing"))?;
    graph_from_json(&engine_json(v)?).map_err(failed)
}

fn spec_json(spec: &GraphSpec) -> Value {
    serde_json::from_str(&graph_to_json(spec).to_compact()).unwrap_or(Value::Null)
}

/// The picture's size: `width` points (300 to 1200; 360 by default) and
/// `height` (three quarters of the width by default).
fn size(args: &Value) -> (f64, f64) {
    let w = args.get("width").and_then(Value::as_f64).filter(|w| w.is_finite()).unwrap_or(360.0).clamp(300.0, 1200.0);
    let h = args.get("height").and_then(Value::as_f64).filter(|h| h.is_finite()).unwrap_or(w * 0.75).clamp(200.0, 1600.0);
    (w, h)
}

/// The graph drawn as `format` at `width` × `height` points, at its default
/// view (or the ranges typed in its axis settings), titled as the desktop
/// titles it. A graph of several panels is drawn at least as large as the
/// desktop's exported page, in its proportions ([`sized`]).
pub(crate) fn draw(
    spec: &GraphSpec,
    table: &DataTable,
    rows: &RowStateManager,
    format: VectorFormat,
    width: f64,
    height: f64,
) -> AgentResult<Vec<u8>> {
    // A figure page's cell (a drawing) keeps the cell's size.
    let size = if format == VectorFormat::Drawing { PictureSize::Exact } else { PictureSize::Fitted };
    drawn(spec, table, rows, format, width, height, size, false).map(|d| d.bytes)
}

/// A graph as a PNG to show in place, for a light or a `dark` screen.
pub(crate) fn screen_picture(
    spec: &GraphSpec,
    table: &DataTable,
    rows: &RowStateManager,
    width: f64,
    height: f64,
    dark: bool,
) -> AgentResult<Vec<u8>> {
    drawn(spec, table, rows, VectorFormat::Png, width, height, PictureSize::Fitted, dark).map(|d| d.bytes)
}

/// Whether a graph of several panels is drawn larger than asked ([`sized`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum PictureSize {
    Exact,
    Fitted,
}

/// A drawn graph, its size and each panel's ranges.
struct Drawn {
    bytes: Vec<u8>,
    size: (f64, f64),
    views: Vec<([f64; 2], [f64; 2])>,
}

/// [`draw`], with where things are on the picture.
#[allow(clippy::too_many_arguments)]
fn drawn(
    spec: &GraphSpec,
    table: &DataTable,
    rows: &RowStateManager,
    format: VectorFormat,
    width: f64,
    height: f64,
    size: PictureSize,
    dark: bool,
) -> AgentResult<Drawn> {
    let frame = spec.frame(table, rows).map_err(failed)?;
    let layers = spec.layers(&frame, rows);
    let views = views_of(spec, &frame, &layers);
    let title = graph_title(spec);
    let right = spec.right_axis(table, rows).map_err(failed)?;
    let right = right.as_ref().map(|axis| RightView { axis, range: axis.range });
    let (width, height) = match size {
        PictureSize::Exact => (width, height),
        PictureSize::Fitted => sized(spec, &frame, &layers, &title, right, width, height),
    };
    let figure = Figure { title: &title, format, width, height };
    let export = if dark { export_graph_dark } else { export_graph_full };
    let bytes = export(spec, &frame, &layers, &views, figure, GridRules::default(), right);
    Ok(Drawn { bytes, size: (width, height), views })
}

/// Each panel's view: the shared default ranges, or the ranges typed in the
/// graph's axis settings (which apply to every panel, as on the desktop).
fn views_of(spec: &GraphSpec, frame: &stat_viz::frame::Frame, layers: &[Vec<stat_viz::Layer>]) -> Vec<stat_viz::export::PanelView> {
    let ranges = SharedRanges::of(frame, layers);
    let look = spec.axes.style.as_ref().map(|s| &s.axes);
    let x = look.and_then(|a| a.x.range).map(|[lo, hi]| (lo, hi)).filter(|(lo, hi)| hi > lo);
    let y = look.and_then(|a| a.y.range).map(|[lo, hi]| (lo, hi)).filter(|(lo, hi)| hi > lo);
    panel_views(frame, &ranges, &|_| x, &|_| y)
}

/// The size a picture asked for at `width` × `height` is drawn at: several
/// panels (a matrix, or panels split across and down) need the desktop's
/// page, 540 points wide, taller per row of panels, and for a matrix the
/// height that makes its plots square across the full width. At the
/// phone's own size the panels get no room.
fn sized(
    spec: &GraphSpec,
    frame: &stat_viz::frame::Frame,
    layers: &[Vec<stat_viz::Layer>],
    title: &str,
    right: Option<RightView<'_>>,
    width: f64,
    height: f64,
) -> (f64, f64) {
    if frame.n_rows > 1 || frame.n_cols > 1 {
        let (pw, ph) = app_model::report_run::graph_page_size(frame.n_rows);
        let w = width.max(pw);
        let h = stat_viz::export::matrix_figure_height(spec, frame, layers, title, w, right).unwrap_or(w * ph / pw);
        (w, h)
    } else {
        (width, height)
    }
}

// ---------------------------------------------------------------- what the builder shows

/// Shelves in the order the desktop canvas shows them; `true` for the
/// second row ("More encodings").
const SHELVES: [(Role, &str, bool); 14] = [
    (Role::X, "X axis", false),
    (Role::Y, "Y axis", false),
    (Role::Color, "Color", false),
    (Role::Wrap, "Wrap panels by", false),
    (Role::GroupX, "Split across", false),
    (Role::GroupY, "Split down", false),
    (Role::Y2, "Right axis", true),
    (Role::Size, "Marker size", true),
    (Role::Shape, "Marker shape", true),
    (Role::Overlay, "Subgroups", true),
    (Role::Weight, "Weight", true),
    (Role::Freq, "Frequency", true),
    (Role::Label, "Point labels", true),
    (Role::Page, "Pages by", true),
];

/// Layers by group, as the desktop's Add layer menu lists them.
const LAYERS: [(ElementKind, &str); 19] = [
    (ElementKind::Points, "Points and lines"),
    (ElementKind::Line, "Points and lines"),
    (ElementKind::Smoother, "Fits"),
    (ElementKind::FitLine, "Fits"),
    (ElementKind::Function, "Fits"),
    (ElementKind::BoxPlot, "Distributions"),
    (ElementKind::Violin, "Distributions"),
    (ElementKind::Histogram, "Distributions"),
    (ElementKind::DotPlot, "Distributions"),
    (ElementKind::Ecdf, "Distributions"),
    (ElementKind::ProbabilityPlot, "Distributions"),
    (ElementKind::Summary, "Statistics"),
    (ElementKind::Bars, "Statistics"),
    (ElementKind::Brackets, "Statistics"),
    (ElementKind::Heatmap, "Statistics"),
    (ElementKind::Ellipse, "Density"),
    (ElementKind::Contour, "Density"),
    (ElementKind::Bins, "Density"),
    (ElementKind::Hull, "Density"),
];

fn layer_key(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::FitLine => "fit",
        ElementKind::BoxPlot => "box_plot",
        ElementKind::DotPlot => "dot_plot",
        ElementKind::ProbabilityPlot => "probability_plot",
        ElementKind::Points => "points",
        ElementKind::Smoother => "smoother",
        ElementKind::Violin => "violin",
        ElementKind::Summary => "summary",
        ElementKind::Ellipse => "ellipse",
        ElementKind::Contour => "contour",
        ElementKind::Bins => "bins",
        ElementKind::Function => "function",
        ElementKind::Bars => "bars",
        ElementKind::Line => "line",
        ElementKind::Heatmap => "heatmap",
        ElementKind::Histogram => "histogram",
        ElementKind::Ecdf => "ecdf",
        ElementKind::Hull => "hull",
        ElementKind::Brackets => "brackets",
        _ => "",
    }
}

fn layer_of(key: &str) -> Option<ElementKind> {
    LAYERS.iter().map(|(k, _)| *k).find(|k| layer_key(*k) == key)
}

/// Every chart form with default settings, in the desktop chooser's order.
fn forms() -> Vec<GraphForm> {
    let mut list = vec![
        GraphForm::Panels,
        GraphForm::Treemap(stat_viz::TreemapSettings { size_by_sum: false, labels: true }),
        GraphForm::Parallel,
        GraphForm::MultiVari,
        GraphForm::ScatterMatrix,
        GraphForm::Margins,
        GraphForm::Pie(stat_viz::PieSettings::default()),
        GraphForm::Radar(stat_viz::RadarSettings::default()),
        GraphForm::Polar(stat_viz::PolarSettings::default()),
        GraphForm::WindRose(stat_viz::WindRoseSettings::default()),
        GraphForm::Ternary,
        GraphForm::Waterfall(stat_viz::WaterfallSettings::default()),
        GraphForm::Ridgeline(stat_viz::RidgelineSettings::default()),
        GraphForm::VectorField(stat_viz::VectorSettings::default()),
        GraphForm::ClusterMap(stat_viz::ClusterMapSettings::default()),
        GraphForm::Estimation,
        GraphForm::Sankey(stat_viz::FlowSettings::default()),
        GraphForm::Chord(stat_viz::FlowSettings::default()),
        GraphForm::Network(stat_viz::NetworkSettings::default()),
    ];
    list.dedup_by_key(|f| f.key());
    list
}

/// Which axis scales a chart form draws with (as the desktop view bar).
fn scales_used(form: GraphForm) -> (bool, bool) {
    match form {
        GraphForm::Panels | GraphForm::Margins | GraphForm::VectorField(_) => (true, true),
        GraphForm::Ridgeline(_) | GraphForm::ScatterMatrix => (true, false),
        _ => (false, false),
    }
}

fn level_name(level: MeasurementLevel) -> &'static str {
    super::level(level)
}

/// A choice list as `[{value, label}]`.
fn choices<T: Copy>(all: &[T], key: impl Fn(T) -> String, label: impl Fn(T) -> String) -> Value {
    Value::Array(all.iter().map(|&t| json!({ "value": key(t), "label": label(t) })).collect())
}

/// What a field holds.
#[derive(Clone, Copy)]
enum Kind {
    Switch,
    /// A choice among texts.
    Choice(fn() -> Value),
    /// A number in a range, with a step.
    Number(f64, f64, f64),
    /// A whole number in a range.
    Whole(f64, f64),
    /// Several of a fixed list of numbers.
    Numbers(&'static [f64]),
    /// Several of a list of texts.
    Several(fn() -> Value),
    /// A list of texts the person types.
    Texts,
    /// A number that may be left out (null).
    Optional(f64, f64),
}

/// One setting: where it sits in the layer's (or form's) JSON, its label
/// and kind; `when` names a sibling member and the values it must have for
/// the field to show.
struct Field {
    key: &'static str,
    label: &'static str,
    kind: Kind,
    when: Option<(&'static str, &'static [&'static str])>,
}

const fn f(key: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { key, label, kind, when: None }
}

const fn fw(key: &'static str, label: &'static str, kind: Kind, when: (&'static str, &'static [&'static str])) -> Field {
    Field { key, label, kind, when: Some(when) }
}

fn jitter() -> Value {
    choices(&JitterKind::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn smooth() -> Value {
    choices(&[SmoothMethod::Spline, SmoothMethod::Loess], |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn stat() -> Value {
    choices(&SummaryStat::CHOICES, SummaryStat::key, SummaryStat::label)
}
fn error_bars() -> Value {
    choices(&ErrorBars::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn bar_layout() -> Value {
    choices(&BarLayout::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn connect() -> Value {
    choices(&LineConnect::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn fill() -> Value {
    choices(&LineFill::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn bracket_test() -> Value {
    choices(&BracketTest::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn bracket_label() -> Value {
    choices(&BracketLabel::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn value_labels() -> Value {
    choices(&ValueLabel::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn family() -> Value {
    choices(&stat_core::distribution_fit::FitFamily::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn angle() -> Value {
    choices(&AngleUnit::ALL, |k| k.key().to_owned(), |k| k.label().to_owned())
}
fn sectors() -> Value {
    json!([{ "value": "8", "label": "8" }, { "value": "16", "label": "16" }, { "value": "36", "label": "36" }])
}
fn bins_mode() -> Value {
    json!([
        { "value": "auto", "label": "Automatic" },
        { "value": "count", "label": "About this many bins" },
        { "value": "width", "label": "This width" }
    ])
}
fn hex() -> Value {
    json!([{ "value": "true", "label": "Hexagons" }, { "value": "false", "label": "Squares" }])
}
fn local_degree() -> Value {
    json!([{ "value": "1", "label": "Line" }, { "value": "2", "label": "Quadratic" }])
}

const LEVEL: Kind = Kind::Number(0.5, 0.999, 0.01);
const STATS_SHOWN: (&str, &[&str]) = ("error_bars", &["se", "ci", "sd"]);

/// The settings of each layer, as on the desktop's layer settings.
fn layer_fields(kind: ElementKind) -> Vec<Field> {
    match kind {
        ElementKind::Points => vec![
            f("jitter", "Jitter on category axes", Kind::Choice(jitter)),
            f("jitter_width", "Jitter width", Kind::Number(0.0, 1.0, 0.05)),
            f("fade_unselected", "Fade unselected rows while some are selected", Kind::Switch),
            f("label_selected_only", "Label only selected rows", Kind::Switch),
        ],
        ElementKind::Smoother => vec![
            f("method", "Method", Kind::Choice(smooth)),
            fw("lambda", "λ (larger is smoother)", Kind::Number(1e-6, 10.0, 0.0), ("method", &["spline"])),
            fw("span", "Span", Kind::Number(0.1, 1.5, 0.05), ("method", &["loess"])),
            fw("local_degree", "Local polynomial", Kind::Choice(local_degree), ("method", &["loess"])),
            f("band", "Confidence band", Kind::Switch),
            fw("level", "Level", LEVEL, ("band", &["true"])),
        ],
        ElementKind::FitLine => vec![
            f("degree", "Degree", Kind::Whole(1.0, 5.0)),
            f("band", "Confidence band for the mean", Kind::Switch),
            f("prediction", "Prediction limits for a new row", Kind::Switch),
            f("level", "Level", LEVEL),
            f("show_equation", "Write the equation", Kind::Switch),
            f("show_r_squared", "Write R²", Kind::Switch),
            f("show_p_value", "Write the p-value", Kind::Switch),
        ],
        ElementKind::BoxPlot => vec![
            f("outliers", "Mark rows beyond the whiskers", Kind::Switch),
            f("notches", "Notches (≈95% interval for the median)", Kind::Switch),
        ],
        ElementKind::Violin => vec![
            f("bandwidth_scale", "Bandwidth ×", Kind::Number(0.2, 5.0, 0.1)),
            f("quartiles", "Quartile and median lines", Kind::Switch),
        ],
        ElementKind::Summary => vec![
            f("stat", "Statistic", Kind::Choice(stat)),
            f("error_bars", "Error bars", Kind::Choice(error_bars)),
            fw("level", "Level", LEVEL, ("error_bars", &["ci"])),
            f("value_labels.show", "Write beside each point", Kind::Several(value_labels)),
            f("value_labels.decimals", "Decimal places", Kind::Optional(0.0, 6.0)),
            fw("error_look.cap", "Cap width", Kind::Number(0.0, 4.0, 0.25), STATS_SHOWN),
        ],
        ElementKind::Bars => vec![
            f("stat", "Statistic", Kind::Choice(stat)),
            f("layout", "Subgroups", Kind::Choice(bar_layout)),
            f("error_bars", "Error bars", Kind::Choice(error_bars)),
            fw("level", "Level", LEVEL, ("error_bars", &["ci"])),
            f("labels", "Write values on the bars", Kind::Switch),
            f("value_labels.show", "Write above each bar", Kind::Several(value_labels)),
            f("value_labels.decimals", "Decimal places", Kind::Optional(0.0, 6.0)),
        ],
        ElementKind::Line => vec![
            f("connect", "Join", Kind::Choice(connect)),
            fw("stat", "Statistic", Kind::Choice(stat), ("connect", &["summary"])),
            f("fill", "Shading", Kind::Choice(fill)),
        ],
        ElementKind::Heatmap => vec![
            f("stat", "With a continuous color column, shade by", Kind::Choice(stat)),
            f("labels", "Write values in the cells", Kind::Switch),
        ],
        ElementKind::Ellipse => vec![
            f("levels", "Probability inside", Kind::Numbers(&[0.5, 0.9, 0.95, 0.99])),
            f("correlation", "Write the correlation", Kind::Switch),
        ],
        ElementKind::Hull => vec![f("fill", "Shade inside each hull", Kind::Switch)],
        ElementKind::Contour => vec![
            f("fractions", "Fractions of rows enclosed", Kind::Numbers(&[0.1, 0.25, 0.5, 0.75, 0.9, 0.95])),
            f("bandwidth_scale", "Bandwidth ×", Kind::Number(0.2, 5.0, 0.1)),
            f("filled", "Shade the regions", Kind::Switch),
        ],
        ElementKind::Bins => {
            vec![f("hexagonal", "Cells", Kind::Choice(hex)), f("bins", "Cells across", Kind::Whole(4.0, 80.0))]
        }
        ElementKind::Function => vec![f("formulas", "y = f(x)", Kind::Texts)],
        ElementKind::Histogram => vec![
            f("bins_mode", "Bins", Kind::Choice(bins_mode)),
            fw("bins", "Number of bins", Kind::Whole(1.0, 200.0), ("bins_mode", &["count"])),
            fw("bin_width", "Bin width", Kind::Number(1e-9, 1e12, 0.0), ("bins_mode", &["width"])),
            f("density", "Density (each subgroup's area is 1)", Kind::Switch),
            f("stacked", "Stack subgroups", Kind::Switch),
        ],
        ElementKind::Ecdf => vec![
            f("band", "Simultaneous confidence band", Kind::Switch),
            fw("level", "Level", LEVEL, ("band", &["true"])),
        ],
        ElementKind::DotPlot => vec![f("width", "Stack width", Kind::Optional(1e-9, 1e12))],
        ElementKind::ProbabilityPlot => vec![
            f("distribution", "Distribution", Kind::Choice(family)),
            f("band", "Band for each ordered value", Kind::Switch),
            fw("level", "Level", LEVEL, ("band", &["true"])),
        ],
        ElementKind::Brackets => vec![
            f("test", "Comparisons", Kind::Choice(bracket_test)),
            f("label", "Write on each bracket", Kind::Choice(bracket_label)),
            f("only_significant", "Only pairs with p below α", Kind::Switch),
            fw("alpha", "α", Kind::Number(0.0001, 0.5, 0.005), ("only_significant", &["true"])),
            f("ns_label", "Write ns on pairs that are not significant", Kind::Switch),
        ],
        _ => Vec::new(),
    }
}

/// The settings of each chart form.
fn form_fields(form: &str) -> Vec<Field> {
    match form {
        "treemap" => vec![
            f("size_by_sum", "Size by the Y column's sum", Kind::Switch),
            f("labels", "Labels", Kind::Switch),
        ],
        "pie" => vec![
            f("donut", "Donut", Kind::Switch),
            f("size_by_sum", "Size by the Y column's sum", Kind::Switch),
            f("labels", "Labels", Kind::Switch),
        ],
        "radar" => vec![f("group_means", "Group means", Kind::Switch), f("fill", "Fill", Kind::Switch)],
        "polar" => vec![f("angle", "Angle", Kind::Choice(angle)), f("connect", "Join in row order", Kind::Switch)],
        "wind-rose" => vec![f("sectors", "Sectors", Kind::Choice(sectors)), f("percent", "Rings in %", Kind::Switch)],
        "waterfall" => vec![f("total", "Total bar", Kind::Switch), f("labels", "Labels", Kind::Switch)],
        "ridgeline" => vec![f("height", "Height %", Kind::Whole(50.0, 300.0)), f("rug", "Rug", Kind::Switch)],
        "vector-field" => vec![f("scale", "Arrow length %", Kind::Whole(10.0, 500.0))],
        "cluster-map" => vec![
            f("standardize", "Standardize columns", Kind::Switch),
            f("cluster_rows", "Cluster rows", Kind::Switch),
            f("cluster_columns", "Cluster columns", Kind::Switch),
            f("values", "Write values", Kind::Switch),
        ],
        "sankey" | "chord" => vec![
            f("size_by_sum", "Size by the Y column's sum", Kind::Switch),
            f("labels", "Labels", Kind::Switch),
        ],
        "network" => vec![
            f("iterations", "Layout iterations", Kind::Whole(50.0, 5000.0)),
            f("seed", "Seed", Kind::Whole(0.0, 1e9)),
            f("labels", "Labels", Kind::Switch),
        ],
        _ => Vec::new(),
    }
}

/// The value at dotted `path` of `obj`.
fn at<'a>(obj: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(obj, |v, k| v.get(k))
}

/// Text form of a choice value (numbers and booleans as text).
fn as_choice(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

/// A layer's (or form's) object with the histogram's bins as `bins_mode`.
fn presented(kind: Option<ElementKind>, obj: &Value) -> Value {
    let mut o = obj.clone();
    if kind == Some(ElementKind::Histogram) {
        let mode = match obj.get("bins") {
            Some(Value::String(_)) | None if obj.get("bin_width").is_none() => "auto",
            Some(Value::Number(_)) => "count",
            _ => "width",
        };
        o["bins_mode"] = json!(mode);
        if mode != "count" {
            o["bins"] = json!(10);
        }
        if mode != "width" {
            o["bin_width"] = json!(1.0);
        }
    }
    o
}

fn fields_json(fields: &[Field], obj: &Value) -> Vec<Value> {
    fields
        .iter()
        .filter(|fd| {
            fd.when.is_none_or(|(key, values)| at(obj, key).is_some_and(|v| values.contains(&as_choice(v).as_str())))
        })
        .map(|fd| {
            let value = at(obj, fd.key).cloned().unwrap_or(Value::Null);
            let mut out = json!({ "key": fd.key, "label": fd.label });
            match fd.kind {
                Kind::Switch => {
                    out["kind"] = json!("switch");
                    out["value"] = json!(value.as_bool().unwrap_or(false));
                }
                Kind::Choice(list) => {
                    out["kind"] = json!("choice");
                    out["choices"] = list();
                    out["value"] = json!(as_choice(&value));
                }
                Kind::Number(min, max, step) => {
                    out["kind"] = json!("number");
                    out["min"] = json!(min);
                    out["max"] = json!(max);
                    out["step"] = json!(step);
                    out["value"] = value;
                }
                Kind::Whole(min, max) => {
                    out["kind"] = json!("whole");
                    out["min"] = json!(min);
                    out["max"] = json!(max);
                    out["value"] = value;
                }
                Kind::Optional(min, max) => {
                    out["kind"] = json!("optional");
                    out["min"] = json!(min);
                    out["max"] = json!(max);
                    out["value"] = value;
                }
                Kind::Numbers(list) => {
                    out["kind"] = json!("several");
                    out["choices"] = Value::Array(
                        list.iter().map(|x| json!({ "value": x.to_string(), "label": format!("{}%", x * 100.0) })).collect(),
                    );
                    out["value"] = json!(value.as_array().map(|a| a.iter().map(as_choice).collect::<Vec<_>>()).unwrap_or_default());
                }
                Kind::Several(list) => {
                    out["kind"] = json!("several");
                    out["choices"] = list();
                    out["value"] = json!(value.as_array().map(|a| a.iter().map(as_choice).collect::<Vec<_>>()).unwrap_or_default());
                }
                Kind::Texts => {
                    out["kind"] = json!("texts");
                    out["value"] = json!(value.as_array().map(|a| a.iter().map(as_choice).collect::<Vec<_>>()).unwrap_or_default());
                }
            }
            out
        })
        .collect()
}

/// Everything the builder draws for `spec` on `table`, with no rows in any
/// state (a pipeline opened from a file).
fn builder(table: &DataTable, spec: &GraphSpec) -> AgentResult<Value> {
    builder_with(table, &RowStateManager::new(table.n_rows()), spec)
}

/// Everything the builder draws for `spec` on `table` with row states `rows`.
fn builder_with(table: &DataTable, rows: &RowStateManager, spec: &GraphSpec) -> AgentResult<Value> {
    let json_spec = spec_json(spec);
    let columns: Vec<Value> = table
        .columns()
        .iter()
        .map(|c| json!({ "name": c.name, "level": level_name(c.level), "numeric": !matches!(c.data, ColumnData::Text(_)) }))
        .collect();
    let shelves: Vec<Value> = SHELVES
        .iter()
        .map(|(role, label, more)| {
            json!({ "role": role.key(), "label": label, "multi": role.is_multi(), "more": more,
                    "columns": spec.encoding.get(*role) })
        })
        .collect();
    let panels = matches!(spec.form, GraphForm::Panels | GraphForm::Margins | GraphForm::ScatterMatrix);
    let layers: Vec<Value> = if panels {
        LAYERS
            .iter()
            .map(|(k, group)| {
                let on = json_spec.get(layer_key(*k)).is_some_and(|v| !v.is_null());
                json!({ "key": layer_key(*k), "label": k.label(), "group": group, "on": on })
            })
            .collect()
    } else {
        Vec::new()
    };
    let settings: Vec<Value> = if panels {
        spec.layer_kinds()
            .into_iter()
            .filter(|k| !layer_key(*k).is_empty())
            .filter_map(|k| {
                let obj = presented(Some(k), json_spec.get(layer_key(k))?);
                let fields = fields_json(&layer_fields(k), &obj);
                (!fields.is_empty()).then(|| json!({ "layer": layer_key(k), "label": k.label(), "fields": fields }))
            })
            .collect()
    } else {
        Vec::new()
    };
    let form_obj = json_spec.get("form").cloned().unwrap_or(Value::Null);
    let form_key = spec.form.key();
    let (x_scale, y_scale) = scales_used(spec.form);
    let scale_choices = choices(&AxisScale::ALL, |s| s.key().to_owned(), |s| s.label().to_owned());
    let filter = &spec.options.filter;
    let conditions: Vec<Value> = filter
        .conditions
        .iter()
        .map(|c| match c {
            FilterCondition::Levels { column, levels } => {
                json!({ "column": column, "kind": "levels", "levels": levels, "all": column_levels(table, column),
                        "step": extras::step_position(table, c) })
            }
            FilterCondition::Range { column, min, max } => {
                let (lo, hi) = column_range(table, column);
                json!({ "column": column, "kind": "range", "min": min, "max": max, "lo": lo, "hi": hi,
                        "step": extras::step_position(table, c) })
            }
        })
        .collect();
    let mut out = json!({
        "spec": json_spec,
        "title": graph_title(spec),
        "empty": spec.encoding.is_empty(),
        "columns": columns,
        "shelves": shelves,
        "layers": layers,
        "settings": settings,
        "forms": forms().iter().map(|f| json!({ "value": f.key(), "label": f.label() })).collect::<Vec<_>>(),
        "form": form_key,
        "form_fields": fields_json(&form_fields(form_key), &form_obj),
        "scales": { "x": x_scale, "y": y_scale, "choices": scale_choices,
                    "x_value": spec.options.x_scale.key(), "y_value": spec.options.y_scale.key() },
        "legend": { "value": spec.legend.key(),
                    "choices": choices(&LegendPlacement::ALL, |l| l.key().to_owned(), |l| l.label().to_owned()) },
        "titles": { "title": spec.axes.title, "x_title": spec.axes.x_title, "y_title": spec.axes.y_title,
                    "y2_title": spec.axes.y2_title },
        "filter": { "conditions": conditions, "show_only": filter.show_only, "include_only": filter.include_only,
                    "select": filter.select,
                    "matching": filter.is_active().then(|| filter.matching_rows(table).len()),
                    "rows": table.n_rows() },
    });
    for (key, value) in extras::builder_members(spec, table, rows) {
        out[key] = value;
    }
    Ok(out)
}

fn column_levels(table: &DataTable, name: &str) -> Vec<String> {
    let Some(c) = table.columns().iter().find(|c| c.name == name) else { return Vec::new() };
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for r in 0..table.n_rows() {
        let t = c.cell_text(r);
        if !t.is_empty() && seen.insert(t.clone()) {
            out.push(t);
            if out.len() == 500 {
                break;
            }
        }
    }
    out
}

fn column_range(table: &DataTable, name: &str) -> (f64, f64) {
    let values = table.columns().iter().find(|c| c.name == name).and_then(|c| c.as_numeric()).unwrap_or(&[]);
    let (lo, hi) = values
        .iter()
        .filter(|v| v.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    if lo.is_finite() { (lo, hi) } else { (0.0, 1.0) }
}

// ---------------------------------------------------------------- edits

fn role(edit: &Value, key: &str) -> AgentResult<Role> {
    let k = text(edit, key)?;
    Role::from_key(k).ok_or_else(|| bad(format!("unknown shelf {k:?}")))
}

/// Set dotted `path` of `obj` to `value`, making objects on the way.
fn set_at(obj: &mut Value, path: &str, value: Value) {
    let mut cur = obj;
    let parts: Vec<&str> = path.split('.').collect();
    for (i, p) in parts.iter().enumerate() {
        if !cur.is_object() {
            *cur = Value::Object(Map::new());
        }
        let map = cur.as_object_mut().expect("an object");
        if i + 1 == parts.len() {
            map.insert((*p).to_owned(), value);
            return;
        }
        cur = map.entry((*p).to_owned()).or_insert_with(|| Value::Object(Map::new()));
    }
}

/// A field's value from the phone, as the JSON member holds it.
fn member_value(kind: Kind, value: &Value) -> Value {
    match kind {
        Kind::Choice(_) => match value.as_str() {
            Some("true") => json!(true),
            Some("false") => json!(false),
            Some(s) => s.parse::<u64>().map_or_else(|_| json!(s), |n| json!(n)),
            None => value.clone(),
        },
        Kind::Numbers(_) => Value::Array(
            value
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| v.as_f64())).map(|x| json!(x)).collect())
                .unwrap_or_default(),
        ),
        _ => value.clone(),
    }
}

/// Apply one edit (see the module's documentation).
fn apply(spec: &mut GraphSpec, edit: &Value, table: &DataTable, rows: &mut RowStateManager) -> AgentResult<()> {
    match text(edit, "op")? {
        "assign" => {
            let column = text(edit, "column")?;
            if table.find(column).is_none() {
                return Err(bad(format!("no column {column:?}")));
            }
            spec.encoding.assign(role(edit, "role")?, column);
        }
        "unassign" => spec.encoding.unassign(role(edit, "role")?, text(edit, "column")?),
        "move" => {
            let column = text(edit, "column")?;
            spec.encoding.unassign(role(edit, "from")?, column);
            spec.encoding.assign(role(edit, "to")?, column);
        }
        "clear" => *spec = GraphSpec::default(),
        "layer" => {
            let kind = layer_of(text(edit, "layer")?).ok_or_else(|| bad("unknown layer"))?;
            let on = edit.get("on").and_then(Value::as_bool).unwrap_or(true);
            set_layer(spec, kind, on)?;
        }
        "order" => {
            let kind = layer_of(text(edit, "layer")?).ok_or_else(|| bad("unknown layer"))?;
            spec.move_layer(kind, edit.get("forward").and_then(Value::as_bool).unwrap_or(true));
        }
        "set" => set_field(spec, edit)?,
        "form" => {
            let key = text(edit, "form")?;
            let form = forms().into_iter().find(|f| f.key() == key).ok_or_else(|| bad(format!("unknown chart {key:?}")))?;
            if std::mem::discriminant(&form) != std::mem::discriminant(&spec.form) {
                spec.form = form;
                if form == GraphForm::ScatterMatrix && spec.ellipse.is_none() {
                    spec.ellipse = Some(stat_viz::EllipseElement::default());
                }
            }
        }
        "scale" => {
            let value = text(edit, "value")?;
            let scale = AxisScale::from_key(value).ok_or_else(|| bad(format!("unknown scale {value:?}")))?;
            match text(edit, "axis")? {
                "x" => spec.options.x_scale = scale,
                _ => spec.options.y_scale = scale,
            }
        }
        "legend" => {
            let value = text(edit, "value")?;
            spec.legend = LegendPlacement::ALL
                .into_iter()
                .find(|l| l.key() == value)
                .ok_or_else(|| bad(format!("unknown key placement {value:?}")))?;
        }
        "title" => {
            let value = edit.get("value").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned);
            match text(edit, "which")? {
                "title" => spec.axes.title = value,
                "x_title" => spec.axes.x_title = value,
                "y_title" => spec.axes.y_title = value,
                "y2_title" => spec.axes.y2_title = value,
                other => return Err(bad(format!("unknown title {other:?}"))),
            }
        }
        "filter_add" => {
            let column = text(edit, "column")?;
            let c = table.columns().iter().find(|c| c.name == column).ok_or_else(|| bad("no such column"))?;
            if spec.options.filter.conditions.iter().any(|k| k.column() == column) {
                return Ok(());
            }
            let condition = if matches!(c.data, ColumnData::Numeric(_)) && c.level == MeasurementLevel::Continuous {
                let (min, max) = column_range(table, column);
                FilterCondition::Range { column: column.to_owned(), min, max }
            } else {
                FilterCondition::Levels { column: column.to_owned(), levels: column_levels(table, column) }
            };
            spec.options.filter.conditions.push(condition);
        }
        "filter_set" => {
            let i = super::index(edit, "index");
            let c = spec.options.filter.conditions.get_mut(i).ok_or_else(|| bad("no such filter condition"))?;
            match c {
                FilterCondition::Levels { levels, .. } => {
                    *levels = edit
                        .get("levels")
                        .and_then(Value::as_array)
                        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                        .unwrap_or_default();
                }
                FilterCondition::Range { min, max, .. } => {
                    if let Some(v) = edit.get("min").and_then(Value::as_f64) {
                        *min = v;
                    }
                    if let Some(v) = edit.get("max").and_then(Value::as_f64) {
                        *max = v;
                    }
                    if *min > *max {
                        std::mem::swap(min, max);
                    }
                }
            }
        }
        "filter_remove" => {
            let i = super::index(edit, "index");
            if i < spec.options.filter.conditions.len() {
                spec.options.filter.conditions.remove(i);
            }
        }
        "filter_option" => {
            let on = edit.get("value").and_then(Value::as_bool).unwrap_or(false);
            let f = &mut spec.options.filter;
            match text(edit, "key")? {
                "show_only" => f.show_only = on,
                "include_only" => f.include_only = on,
                "select" => f.select = on,
                other => return Err(bad(format!("unknown filter option {other:?}"))),
            }
        }
        other => match extras::apply(spec, other, edit, table, &*rows) {
            Some(done) => done?,
            None => return Err(bad(format!("unknown graph edit {other:?}"))),
        },
    }
    let f = &spec.options.filter;
    if f.select && f.is_active() {
        rows.select(f.matching_rows(table), SelectionMode::Replace);
    }
    Ok(())
}

/// Turn a layer on with its default settings, or off. The ECDF, dot and
/// probability plots use the vertical axis for their own scale, so turning
/// one on turns the points off (as on the desktop).
fn set_layer(spec: &mut GraphSpec, kind: ElementKind, on: bool) -> AgentResult<()> {
    let mut v = spec_json(spec);
    let key = layer_key(kind);
    let is_on = v.get(key).is_some_and(|l| !l.is_null());
    if is_on == on {
        return Ok(());
    }
    if on && matches!(kind, ElementKind::Ecdf | ElementKind::DotPlot | ElementKind::ProbabilityPlot) {
        v["points"] = Value::Null;
    }
    // An empty object reads as the layer with its default settings; the
    // formula layer starts with one empty formula.
    v[key] = if on {
        if kind == ElementKind::Function { json!({ "formulas": [""] }) } else { json!({}) }
    } else {
        Value::Null
    };
    *spec = graph_from_json(&engine_json(&v)?).map_err(failed)?;
    Ok(())
}

fn set_field(spec: &mut GraphSpec, edit: &Value) -> AgentResult<()> {
    let key = text(edit, "key")?;
    let value = edit.get("value").cloned().unwrap_or(Value::Null);
    let mut v = spec_json(spec);
    if let Some(form) = edit.get("form").and_then(Value::as_str) {
        let fd = form_fields(form).into_iter().find(|fd| fd.key == key).ok_or_else(|| bad("unknown chart setting"))?;
        set_at(&mut v["form"], key, member_value(fd.kind, &value));
    } else {
        let layer = text(edit, "layer")?;
        let kind = layer_of(layer).ok_or_else(|| bad("unknown layer"))?;
        let fd = layer_fields(kind).into_iter().find(|fd| fd.key == key).ok_or_else(|| bad("unknown layer setting"))?;
        let obj = &mut v[layer];
        if obj.is_null() {
            return Err(bad("that layer is off"));
        }
        let new = member_value(fd.kind, &value);
        if kind == ElementKind::Histogram && matches!(key, "bins_mode" | "bins" | "bin_width") {
            let mode = if key == "bins_mode" {
                new.as_str().unwrap_or("auto").to_owned()
            } else if key == "bins" {
                "count".to_owned()
            } else {
                "width".to_owned()
            };
            let map = obj.as_object_mut().ok_or_else(|| bad("that layer is off"))?;
            let count = if key == "bins" { new.clone() } else { map.get("bins").filter(|b| b.is_number()).cloned().unwrap_or(json!(10)) };
            let width = if key == "bin_width" { new.clone() } else { map.get("bin_width").cloned().unwrap_or(json!(1.0)) };
            map.remove("bins");
            map.remove("bin_width");
            match mode.as_str() {
                "count" => {
                    map.insert("bins".into(), count);
                }
                "width" => {
                    map.insert("bin_width".into(), width);
                }
                _ => {
                    map.insert("bins".into(), json!("auto"));
                }
            }
        } else {
            set_at(obj, key, new);
        }
    }
    *spec = graph_from_json(&engine_json(&v)?).map_err(failed)?;
    Ok(())
}

/// Each panel's data area `[x0, y0, x1, y1]` on the picture of `spec` (as
/// the phone sends it) asked for at `width` × `height` (for tests).
#[cfg(test)]
pub(super) fn extras_areas(session: &Session, table: &str, spec: &Value, width: f64, height: f64) -> Vec<[f64; 4]> {
    let doc = session.document(table).expect("an open table");
    let spec = graph_from_json(&engine_json(spec).expect("a spec")).expect("a graph");
    extras::plot_areas(&spec, &doc.project.table, &doc.project.rows, width, height)
        .expect("laid out")
        .into_iter()
        .map(|a| a.rect)
        .collect()
}

//! The layer bar: a chip per layer that is on (its ⚙ opens the layer's
//! settings), an Add layer menu, one-click buttons for the common layers and
//! a More… menu for the rest.

use crate::menus::ContextMenuExt as _;
use crate::dialog_kit::ComboExt as _;
use eframe::egui::{self, RichText};
use stat_viz::expr::Expr;
use stat_viz::summary::{ErrorBarDirection, ErrorBarLook, ErrorBars, SummaryStat, ValueLabel, ValueLabels};
use stat_viz::{
    BarElement, BarLayout, BinElement, BoxPlotElement, ContourElement, DotPlotElement, EcdfElement, EllipseElement, FitLineElement,
    FunctionElement, GraphForm, GraphSpec, HeatmapElement, HistogramBins, HistogramElement, JitterKind, LineConnect,
    LineElement, LineFill, PointsElement, ProbabilityPlotElement, SmoothMethod, SmootherElement, SummaryElement, ViolinElement,
};
use stat_viz::element::{STAR_THRESHOLDS, star_key};
use stat_viz::{BracketElement, BracketLabel, BracketTest, ElementKind, HullElement};

use crate::icons::Icon;

/// Where a request to move a layer in the drawing order waits for the end
/// of the layer bar (the toggles borrow the graph).
fn order_request_id() -> egui::Id {
    egui::Id::new("graph_layer_order_request")
}

fn request_move(ui: &egui::Ui, kind: ElementKind, forward: bool) {
    ui.ctx().data_mut(|d| d.insert_temp(order_request_id(), (kind, forward)));
}

/// The active layers front to back, each with buttons moving it one place
/// nearer the front or the back.
fn drawing_order(ui: &mut egui::Ui, spec: &GraphSpec) {
    let kinds = spec.layer_kinds();
    if kinds.len() < 2 {
        return;
    }
    crate::menus::menu_button(ui, "Drawing order", |ui| {
        ui.label(RichText::new("Front").weak().small());
        for (i, kind) in kinds.iter().enumerate().rev() {
            ui.horizontal(|ui| {
                let front = ui.add_enabled(i + 1 < kinds.len(), egui::Button::new("▲").small());
                front.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Bring {} forward", kind.label()))
                });
                if front.on_hover_text("Bring forward").clicked() {
                    request_move(ui, *kind, true);
                }
                let back = ui.add_enabled(i > 0, egui::Button::new("▼").small());
                back.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Send {} backward", kind.label()))
                });
                if back.on_hover_text("Send backward").clicked() {
                    request_move(ui, *kind, false);
                }
                ui.label(kind.label());
            });
        }
        ui.label(RichText::new("Back").weak().small());
    })
    .response
    .on_hover_text("Which layers are drawn on top of which");
}

/// A confidence level as a percentage field.
fn level_field(ui: &mut egui::Ui, level: &mut f64, label: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        let mut pct = *level * 100.0;
        if ui.add(egui::DragValue::new(&mut pct).range(50.0..=99.9).speed(0.5).suffix("%")).changed() {
            *level = pct / 100.0;
        }
    });
}

/// Checkboxes choosing a set of probabilities from `choices`.
fn probability_set(ui: &mut egui::Ui, values: &mut Vec<f64>, choices: &[f64]) {
    ui.horizontal_wrapped(|ui| {
        for &c in choices {
            let mut on = values.iter().any(|v| (v - c).abs() < 1e-9);
            if ui.add(crate::dialog_kit::CheckBox::new(&mut on, format!("{}%", c * 100.0))).changed() {
                if on {
                    values.push(c);
                    values.sort_by(f64::total_cmp);
                } else {
                    values.retain(|v| (v - c).abs() >= 1e-9);
                }
            }
        }
    });
}

/// How error bars are drawn: colour, width, caps and direction.
fn error_look_settings(ui: &mut egui::Ui, look: &mut ErrorBarLook) {
    ui.horizontal(|ui| {
        let mut own = look.color.is_some();
        if ui.add(crate::dialog_kit::CheckBox::new(&mut own, "Own colour")).on_hover_text("Otherwise each subgroup's colour").changed() {
            look.color = own.then_some(stat_viz::palette::LABEL);
        }
        if let Some(c) = look.color.as_mut() {
            let [r, g, b, a] = c.0;
            let mut c32 = egui::Color32::from_rgba_unmultiplied(r, g, b, a);
            if ui.color_edit_button_srgba(&mut c32).changed() {
                *c = stat_viz::Rgba(c32.to_srgba_unmultiplied());
            }
        }
        ui.add(egui::DragValue::new(&mut look.width).range(0.25..=12.0).speed(0.1).prefix("width "));
        ui.add(egui::DragValue::new(&mut look.cap).range(0.0..=5.0).speed(0.05).prefix("caps ×"))
            .on_hover_text("Cap width as a multiple of the usual (0: no caps)");
    });
    ui.horizontal(|ui| {
        for d in ErrorBarDirection::ALL {
            ui.radio_value(&mut look.direction, d, d.label());
        }
    });
}

/// Bracket settings beyond the procedure and label: which pairs, star
/// thresholds, "ns" and the gap above the data. `levels` are the categories
/// across.
fn bracket_settings(ui: &mut egui::Ui, k: &mut BracketElement, levels: &[String]) {
    ui.separator();
    ui.label("Pairs to draw:");
    // "Only the pairs ticked" with none ticked yet is remembered for the
    // menu's life, so the pair list stays open while the first is ticked.
    let picking_id = ui.id().with("bracket_picking");
    let picking = ui.data(|d| d.get_temp::<bool>(picking_id)).unwrap_or(false);
    let mut every = k.pairs.is_empty() && !picking;
    ui.horizontal(|ui| {
        if ui.radio_value(&mut every, true, "Every pair compared").clicked() {
            k.pairs.clear();
        }
        ui.radio_value(&mut every, false, "Only the pairs ticked");
    });
    ui.data_mut(|d| d.insert_temp(picking_id, !every));
    if !every {
        egui::ScrollArea::vertical().id_salt("bracket_pairs").max_height(180.0).show(ui, |ui| {
            for (i, a) in levels.iter().enumerate() {
                for b in &levels[i + 1..] {
                    let at = k.pairs.iter().position(|(p, q)| (p == a && q == b) || (p == b && q == a));
                    let mut on = at.is_some();
                    if ui.add(crate::dialog_kit::CheckBox::new(&mut on, format!("{a} – {b}"))).changed() {
                        match at {
                            Some(i) => {
                                k.pairs.remove(i);
                            }
                            None => k.pairs.push((a.clone(), b.clone())),
                        }
                    }
                }
            }
            crate::dialog_kit::overflow_cues(ui);
        });
        if levels.len() < 2 {
            ui.label(RichText::new("Put categories on the horizontal axis to pick pairs.").weak().small());
        }
    }
    ui.separator();
    ui.add(crate::dialog_kit::CheckBox::new(&mut k.ns_label, "Write \"ns\" on pairs that are not significant"));
    ui.horizontal(|ui| {
        ui.label("Stars below p =");
        let mut t = k.thresholds;
        for (i, v) in t.iter_mut().enumerate() {
            ui.add(egui::DragValue::new(v).range(1e-6..=0.5).speed(0.0005).max_decimals(5))
                .on_hover_text(format!("{} below this p-value", "*".repeat(i + 1)));
        }
        // Each threshold below the one before.
        if t.windows(2).all(|w| w[1] < w[0]) {
            k.thresholds = t;
        }
        if ui.small_button("Usual").on_hover_text("0.05, 0.01, 0.001, 0.0001").clicked() {
            k.thresholds = STAR_THRESHOLDS;
        }
    });
    crate::dialog_kit::slider(ui, egui::Slider::new(&mut k.gap, 0.0..=0.3).text("gap above the data"))
        .on_hover_text("Space between the tallest point under a bracket and the bracket, as a share of the panel's spread");
}

/// The layers offered as one-click buttons in the layer bar, in order.
pub(super) const QUICK: [ElementKind; 8] = [
    ElementKind::Points,
    ElementKind::Smoother,
    ElementKind::FitLine,
    ElementKind::BoxPlot,
    ElementKind::Violin,
    ElementKind::Bars,
    ElementKind::Histogram,
    ElementKind::Contour,
];

/// The other layers, under "More…".
pub(super) const MORE: [ElementKind; 11] = [
    ElementKind::Summary,
    ElementKind::Brackets,
    ElementKind::Line,
    ElementKind::Heatmap,
    ElementKind::Ecdf,
    ElementKind::DotPlot,
    ElementKind::ProbabilityPlot,
    ElementKind::Ellipse,
    ElementKind::Hull,
    ElementKind::Bins,
    ElementKind::Function,
];

/// Label of the menu of the layers not among the quick buttons.
pub(super) const MORE_LABEL: &str = "More…";
/// Accessible name of the layer bar's ⋯ menu (markers, drawing order,
/// key).
pub(super) const OPTIONS_LABEL: &str = "Layer and key options";
/// Label of the menu of every layer.
pub(super) const ADD_LABEL: &str = "Add layer";

/// The layers of "Add layer", in groups.
const GROUPS: [(&str, &[ElementKind]); 5] = [
    ("Rows", &[ElementKind::Points, ElementKind::Line, ElementKind::Function]),
    ("Fits", &[ElementKind::Smoother, ElementKind::FitLine, ElementKind::Ellipse]),
    (
        "Distributions",
        &[ElementKind::Histogram, ElementKind::Ecdf, ElementKind::DotPlot, ElementKind::ProbabilityPlot],
    ),
    (
        "Categories",
        &[
            ElementKind::BoxPlot,
            ElementKind::Violin,
            ElementKind::Bars,
            ElementKind::Summary,
            ElementKind::Brackets,
            ElementKind::Heatmap,
        ],
    ),
    ("Density", &[ElementKind::Contour, ElementKind::Bins, ElementKind::Hull]),
];

/// What each layer draws (its tooltip).
fn hint(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Points => "One marker per row",
        ElementKind::Smoother => "A smooth curve through each subgroup (dashed): smoothing spline or LOESS",
        ElementKind::FitLine => "Least-squares polynomial per subgroup with bands and fit statistics",
        ElementKind::BoxPlot => "Median, quartiles and 1.5 × IQR whiskers per category (Tukey)",
        ElementKind::Violin => "Density of values per category, mirrored",
        ElementKind::Summary => "A statistic per category or x (mean, median, …) with error bars",
        ElementKind::Brackets => {
            "Brackets above the data between compared categories, with adjusted p-values or stars \
             (Tukey–Kramer, Games–Howell, Holm-adjusted t or Dunnett)"
        }
        ElementKind::Bars => {
            "Bars of a statistic per category (counts with no vertical column), side by side or stacked"
        }
        ElementKind::Line => {
            "Join rows in table order (a run chart), in horizontal order, or a statistic per position"
        }
        ElementKind::Heatmap => {
            "Cells for each pair of categories across and up, shaded by count (or by a continuous color column)"
        }
        ElementKind::Ellipse => "Bivariate normal density ellipse per subgroup",
        ElementKind::Hull => "Convex hull around each subgroup's points, outlined in its color and line pattern",
        ElementKind::Contour => "Kernel density contours holding given fractions of the rows",
        ElementKind::Bins => "Counts of rows in hexagonal or square cells, shaded light to dark",
        ElementKind::Function => "Curves y = f(x) typed as formulas, drawn in data units",
        ElementKind::Histogram => {
            "Counts (or density) of the horizontal column in equal-width bins; needs no vertical column"
        }
        ElementKind::Ecdf => {
            "Empirical cumulative distribution of the horizontal column: the share of rows at or below each value"
        }
        ElementKind::DotPlot => "One dot per row of the horizontal column, stacked where values are close (Wilkinson)",
        ElementKind::ProbabilityPlot => {
            "Ordered values of the horizontal column against a distribution fitted to them; straight means a good fit"
        }
        _ => "",
    }
}

/// The icon of a quick layer button.
fn icon(kind: ElementKind) -> Icon {
    match kind {
        ElementKind::Points => Icon::ChartScatter,
        ElementKind::Smoother => Icon::Spline,
        ElementKind::FitLine => Icon::TrendingUp,
        ElementKind::BoxPlot => Icon::ChartCandlestick,
        ElementKind::Violin => Icon::AudioWaveform,
        ElementKind::Bars => Icon::ChartColumn,
        ElementKind::Histogram => Icon::ChartNoAxesColumn,
        ElementKind::Contour => Icon::Waves,
        _ => Icon::Layers,
    }
}

/// Whether layer `kind` is on.
pub(super) fn is_on(spec: &GraphSpec, kind: ElementKind) -> bool {
    match kind {
        ElementKind::Points => spec.points.is_some(),
        ElementKind::Smoother => spec.smoother.is_some(),
        ElementKind::FitLine => spec.fit.is_some(),
        ElementKind::BoxPlot => spec.box_plot.is_some(),
        ElementKind::Violin => spec.violin.is_some(),
        ElementKind::Summary => spec.summary.is_some(),
        ElementKind::Brackets => spec.brackets.is_some(),
        ElementKind::Bars => spec.bars.is_some(),
        ElementKind::Line => spec.line.is_some(),
        ElementKind::Heatmap => spec.heatmap.is_some(),
        ElementKind::Ellipse => spec.ellipse.is_some(),
        ElementKind::Hull => spec.hull.is_some(),
        ElementKind::Contour => spec.contour.is_some(),
        ElementKind::Bins => spec.bins.is_some(),
        ElementKind::Function => spec.function.is_some(),
        ElementKind::Histogram => spec.histogram.is_some(),
        ElementKind::Ecdf => spec.ecdf.is_some(),
        ElementKind::DotPlot => spec.dot_plot.is_some(),
        ElementKind::ProbabilityPlot => spec.probability_plot.is_some(),
        _ => false,
    }
}

/// Turn layer `kind` on (with its default settings) or off. The ECDF, dot
/// and probability plots use the vertical axis for their own scale, so
/// turning one on turns the points layer off.
pub(super) fn set_on(spec: &mut GraphSpec, kind: ElementKind, on: bool) {
    if is_on(spec, kind) == on {
        return;
    }
    fn put<T>(slot: &mut Option<T>, on: bool, make: impl FnOnce() -> T) {
        *slot = if on { Some(make()) } else { None };
    }
    if on && matches!(kind, ElementKind::Ecdf | ElementKind::DotPlot | ElementKind::ProbabilityPlot) {
        spec.points = None;
    }
    match kind {
        ElementKind::Points => put(&mut spec.points, on, PointsElement::default),
        ElementKind::Smoother => put(&mut spec.smoother, on, SmootherElement::default),
        ElementKind::FitLine => put(&mut spec.fit, on, FitLineElement::default),
        ElementKind::BoxPlot => put(&mut spec.box_plot, on, BoxPlotElement::default),
        ElementKind::Violin => put(&mut spec.violin, on, ViolinElement::default),
        ElementKind::Summary => put(&mut spec.summary, on, SummaryElement::default),
        ElementKind::Brackets => put(&mut spec.brackets, on, BracketElement::default),
        ElementKind::Bars => put(&mut spec.bars, on, BarElement::default),
        ElementKind::Line => put(&mut spec.line, on, LineElement::default),
        ElementKind::Heatmap => put(&mut spec.heatmap, on, HeatmapElement::default),
        ElementKind::Ellipse => put(&mut spec.ellipse, on, EllipseElement::default),
        ElementKind::Hull => put(&mut spec.hull, on, HullElement::default),
        ElementKind::Contour => put(&mut spec.contour, on, ContourElement::default),
        ElementKind::Bins => put(&mut spec.bins, on, BinElement::default),
        ElementKind::Function => put(&mut spec.function, on, || FunctionElement { formulas: vec![String::new()] }),
        ElementKind::Histogram => put(&mut spec.histogram, on, HistogramElement::default),
        ElementKind::Ecdf => put(&mut spec.ecdf, on, EcdfElement::default),
        ElementKind::DotPlot => put(&mut spec.dot_plot, on, DotPlotElement::default),
        ElementKind::ProbabilityPlot => put(&mut spec.probability_plot, on, ProbabilityPlotElement::default),
        _ => {}
    }
}

/// The accessible name of a layer chip's settings button.
pub(super) fn settings_label(kind: ElementKind) -> String {
    format!("Settings for {}", kind.label().to_lowercase())
}

/// `true` when the chart form draws the panel layers (other forms draw
/// only points).
fn layers_apply(form: &GraphForm) -> bool {
    matches!(form, GraphForm::Panels | GraphForm::Margins)
}

/// The layer bar: a chip for each layer that is on (its ⚙ opens the
/// layer's settings; right-click moves it in the drawing order or removes
/// it), "Add layer" with every layer by group, one-click buttons for the
/// common layers and "More…" for the rest. `levels` are the categories
/// across (for picking bracket pairs).
pub(super) fn layer_bar(
    ui: &mut egui::Ui,
    spec: &mut GraphSpec,
    legend: Option<&stat_viz::Legend>,
    levels: &[String],
    key_editor: &mut bool,
) {
    let chrome = crate::theme::Chrome::of(ui);
    let all = layers_apply(&spec.form);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Layers:").color(chrome.secondary));
        // A chip per layer that is on, back to front.
        let mut on: Vec<ElementKind> = if spec.form == GraphForm::Panels {
            spec.layer_kinds()
        } else {
            ElementKind::PANEL_ORDER.into_iter().filter(|k| is_on(spec, *k)).collect()
        };
        if !all {
            on.retain(|k| *k == ElementKind::Points);
        }
        for kind in on {
            crate::dialog_kit::unbroken(ui, ("layer_chip", kind.key()), |ui| layer_chip(ui, spec, kind, levels));
        }
        // Every layer, by group.
        let add = egui::Button::image_and_text(
            crate::icons::image(ui.ctx(), Icon::Plus, 13.0, chrome.text).unwrap_or_else(|| egui::Image::new("")),
            ADD_LABEL,
        );
        crate::dialog_kit::unbroken(ui, "add_layer", |ui| {
            crate::menus::custom_menu_button(ui, add, |ui| {
                for (i, (group, kinds)) in GROUPS.iter().enumerate() {
                    if i > 0 {
                        ui.separator();
                    }
                    ui.label(RichText::new(*group).weak().small());
                    for &kind in *kinds {
                        let enabled = all || kind == ElementKind::Points;
                        let shown = is_on(spec, kind);
                        let r = ui
                            .add_enabled(enabled, egui::SelectableLabel::new(shown, kind.label()))
                            .on_hover_text(hint(kind));
                        if r.clicked() {
                            set_on(spec, kind, !shown);
                            ui.close_menu();
                        }
                    }
                }
            })
            .response
            .on_hover_text("Add a layer, or take one off")
        });
        ui.add_space(4.0);
        for kind in QUICK.into_iter().filter(|k| all || *k == ElementKind::Points) {
            crate::dialog_kit::unbroken(ui, ("quick_layer", kind.key()), |ui| quick_button(ui, spec, kind));
        }
        if all {
            let more = egui::Button::image_and_text(
                crate::icons::image(ui.ctx(), Icon::Plus, 13.0, chrome.text).unwrap_or_else(|| egui::Image::new("")),
                MORE_LABEL,
            )
            .frame(false);
            crate::dialog_kit::unbroken(ui, "more_layers", |ui| {
                crate::menus::custom_menu_button(ui, more, |ui| {
                    for kind in MORE {
                        let shown = is_on(spec, kind);
                        if ui.add(egui::SelectableLabel::new(shown, kind.label())).on_hover_text(hint(kind)).clicked() {
                            set_on(spec, kind, !shown);
                            ui.close_menu();
                        }
                    }
                })
                .response
                .on_hover_text("The other layers")
            });
        }
        // Markers, drawing order and the key, behind one button.
        let options = egui::Button::new(RichText::new("⋯").color(chrome.text)).frame(false);
        let menu = crate::menus::custom_menu_button(ui, options, |ui| {
            super::markers::markers_menu(ui, spec, legend);
            if all {
                drawing_order(ui, spec);
            }
            if ui.button("Edit key…").on_hover_text("Rename, hide or reorder the key's entries").clicked() {
                *key_editor = true;
                ui.close_menu();
            }
        });
        menu.response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, OPTIONS_LABEL));
        menu.response.on_hover_text("Markers, drawing order and the key");
        if !all {
            ui.label(
                RichText::new(format!(
                    "The other layers draw on panels with axes, not on a {}.",
                    spec.form.label().to_lowercase()
                ))
                .weak(),
            );
        }
    });
    let request = ui.ctx().data_mut(|d| {
        let r = d.get_temp::<(ElementKind, bool)>(order_request_id());
        d.remove::<(ElementKind, bool)>(order_request_id());
        r
    });
    if let Some((kind, forward)) = request {
        spec.move_layer(kind, forward);
    }
}

/// A one-click layer button: its icon and name, with a ✓ after the name
/// while the layer is on (the layer's chip to the left says the rest, so
/// the button does not light up as a second chip). A click turns the layer
/// on or off.
fn quick_button(ui: &mut egui::Ui, spec: &mut GraphSpec, kind: ElementKind) {
    let chrome = crate::theme::Chrome::of(ui);
    let shown = is_on(spec, kind);
    let text = if shown { format!("{} ✓", kind.label()) } else { kind.label().to_owned() };
    let text = RichText::new(text).color(chrome.text);
    let button = match crate::icons::image(ui.ctx(), icon(kind), 14.0, chrome.secondary) {
        Some(image) => egui::Button::image_and_text(image, text),
        None => egui::Button::new(text),
    }
    .frame(false)
    .corner_radius(6.0);
    let tip = if shown { format!("{} (on: click to remove it)", hint(kind)) } else { hint(kind).to_owned() };
    let response = ui.add(button).on_hover_text(tip);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, shown, kind.label()));
    if response.clicked() {
        set_on(spec, kind, !shown);
    }
}

/// The chip of a layer that is on: a dot, its name and a ⚙ opening its
/// settings. Right-click: drawing order and removal.
fn layer_chip(ui: &mut egui::Ui, spec: &mut GraphSpec, kind: ElementKind, levels: &[String]) {
    let chrome = crate::theme::Chrome::of(ui);
    let frame = egui::Frame::new()
        .fill(chrome.accent_tint.gamma_multiply(0.5))
        .stroke(egui::Stroke::new(1.0_f32, chrome.accent_tint))
        .corner_radius(6.0_f32)
        .inner_margin(egui::Margin { left: 8, right: 2, top: 1, bottom: 1 });
    let shown = frame.show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        // Painted, so the chip's name is not a second "Points" control.
        let font = egui::TextStyle::Button.resolve(ui.style());
        let galley = ui.painter().layout_no_wrap(format!("● {}", kind.label()), font, chrome.accent_ink);
        let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
        ui.painter().galley(rect.min, galley, chrome.accent_ink);
        let gear = crate::icons::image(ui.ctx(), Icon::Settings, 14.0, chrome.accent_ink);
        let button = match gear {
            Some(g) => egui::Button::image(g),
            None => egui::Button::new("⚙"),
        }
        .frame(false);
        let menu = crate::menus::custom_menu_button(ui, button, |ui| {
            layer_settings(ui, spec, kind, levels);
            ui.separator();
            if ui.button(format!("Remove {}", kind.label().to_lowercase())).clicked() {
                set_on(spec, kind, false);
                ui.close_menu();
            }
        });
        let label = settings_label(kind);
        menu.response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label.clone()));
        menu.response.on_hover_text(format!("Settings for {}", kind.label().to_lowercase()));
    });
    let response = ui.interact(shown.response.rect, ui.id().with(("layer_chip", kind.key())), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, format!("{} layer", kind.label())));
    let movable = spec.form == GraphForm::Panels;
    response.on_hover_text(hint(kind)).styled_context_menu(|ui| {
        if movable {
            for (forward, text) in [(true, "Bring forward"), (false, "Send backward")] {
                if ui.button(text).clicked() {
                    request_move(ui, kind, forward);
                    ui.close_menu();
                }
            }
            ui.separator();
        }
        if ui.button(format!("Remove {}", kind.label().to_lowercase())).clicked() {
            set_on(spec, kind, false);
            ui.close_menu();
        }
    });
}

/// The settings of layer `kind`, in its chip's menu.
fn layer_settings(ui: &mut egui::Ui, spec: &mut GraphSpec, kind: ElementKind, levels: &[String]) {
    ui.label(RichText::new(kind.label()).strong());
    match kind {
        ElementKind::Points => {
            let Some(p) = spec.points.as_mut() else { return };
            ui.label("Jitter on category axes:");
            for k in JitterKind::ALL {
                ui.radio_value(&mut p.jitter, k, k.label());
            }
            crate::dialog_kit::slider(ui, egui::Slider::new(&mut p.jitter_width, 0.0..=1.0).text("jitter width"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut p.fade_unselected, "Fade unselected rows while some are selected"));
        }
        ElementKind::Smoother => {
            let Some(s) = spec.smoother.as_mut() else { return };
            ui.horizontal(|ui| {
                ui.radio_value(&mut s.method, SmoothMethod::Spline, SmoothMethod::Spline.label());
                ui.radio_value(&mut s.method, SmoothMethod::Loess, SmoothMethod::Loess.label());
            });
            match s.method {
                SmoothMethod::Spline => {
                    crate::dialog_kit::slider(
                        ui,
                        egui::Slider::new(&mut s.lambda, 1e-6..=10.0)
                            .logarithmic(true)
                            .text("λ")
                            .custom_formatter(|v, _| format!("{v:.1e}")),
                    )
                    .on_hover_text("Small values follow the data closely; large ones approach a straight line");
                }
                SmoothMethod::Loess => {
                    crate::dialog_kit::slider(ui, egui::Slider::new(&mut s.span, 0.1..=1.5).text("span"))
                        .on_hover_text("Fraction of the rows used in each local fit; larger is smoother");
                    ui.horizontal(|ui| {
                        ui.label("Local polynomial:");
                        ui.radio_value(&mut s.local_degree, 1, "line");
                        ui.radio_value(&mut s.local_degree, 2, "quadratic");
                    });
                }
            }
            ui.add(crate::dialog_kit::CheckBox::new(&mut s.band, "Confidence band"));
            if s.band {
                level_field(ui, &mut s.level, "Level");
            }
        }
        ElementKind::FitLine => {
            let Some(f) = spec.fit.as_mut() else { return };
            ui.add(egui::DragValue::new(&mut f.degree).range(1..=5).prefix("degree "));
            ui.add(crate::dialog_kit::CheckBox::new(&mut f.band, "Confidence band for the mean (shaded)"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut f.prediction, "Prediction limits for a new row (dashed)"));
            level_field(ui, &mut f.level, "Level");
            ui.separator();
            ui.label("Write on the graph:");
            ui.add(crate::dialog_kit::CheckBox::new(&mut f.labels.equation, "Equation"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut f.labels.r_squared, "R²"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut f.labels.p_value, "p-value (F test of the slope terms)"));
        }
        ElementKind::BoxPlot => {
            let Some(b) = spec.box_plot.as_mut() else { return };
            ui.add(crate::dialog_kit::CheckBox::new(&mut b.outliers, "Mark rows beyond the whiskers"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut b.notches, "Notches (≈95% interval for the median)"));
        }
        ElementKind::Violin => {
            let Some(v) = spec.violin.as_mut() else { return };
            crate::dialog_kit::slider(ui, egui::Slider::new(&mut v.bandwidth_scale, 0.2..=5.0).logarithmic(true).text("bandwidth ×"))
                .on_hover_text("Multiplier of the default bandwidth; larger is smoother");
            ui.add(crate::dialog_kit::CheckBox::new(&mut v.quartiles, "Quartile and median lines"));
        }
        ElementKind::Summary => {
            let Some(s) = spec.summary.as_mut() else { return };
            summary_settings(ui, s);
        }
        ElementKind::Brackets => {
            let Some(k) = spec.brackets.as_mut() else { return };
            ui.label("Comparisons:");
            for t in BracketTest::ALL {
                ui.radio_value(&mut k.test, t, t.label());
            }
            ui.separator();
            ui.label("Write on each bracket:");
            for b in BracketLabel::ALL {
                ui.radio_value(&mut k.label, b, b.label());
            }
            ui.horizontal(|ui| {
                ui.add(crate::dialog_kit::CheckBox::new(&mut k.only_significant, "Only pairs with p below"));
                ui.add(egui::DragValue::new(&mut k.alpha).range(0.0001..=0.5).speed(0.001));
            });
            ui.label(RichText::new(star_key(k.thresholds)).weak().small());
            bracket_settings(ui, k, levels);
        }
        ElementKind::Bars => {
            let Some(b) = spec.bars.as_mut() else { return };
            stat_choice(ui, "graph_bar_stat", &mut b.stat);
            ui.label("Subgroups:");
            for l in BarLayout::ALL {
                ui.radio_value(&mut b.layout, l, l.label());
            }
            ui.separator();
            ui.label("Error bars (side-by-side means):");
            for e in ErrorBars::ALL {
                ui.radio_value(&mut b.error_bars, e, e.label());
            }
            if b.error_bars == ErrorBars::Confidence {
                level_field(ui, &mut b.level, "Level");
            }
            if b.error_bars != ErrorBars::None {
                error_look_settings(ui, &mut b.error_look);
            }
            ui.add(crate::dialog_kit::CheckBox::new(&mut b.labels, "Write values on the bars"));
            ui.separator();
            value_label_settings(ui, &mut b.value_labels, b.stat, "Write above each bar (side by side):");
            if b.error_bars != ErrorBars::Confidence && b.value_labels.shows(ValueLabel::Confidence) {
                level_field(ui, &mut b.level, "Interval level");
            }
        }
        ElementKind::Line => {
            let Some(l) = spec.line.as_mut() else { return };
            for c in LineConnect::ALL {
                ui.radio_value(&mut l.connect, c, c.label());
            }
            if l.connect == LineConnect::Summary {
                stat_choice(ui, "graph_line_stat", &mut l.stat);
            }
            ui.separator();
            ui.label("Shading:");
            for f in LineFill::ALL {
                ui.radio_value(&mut l.fill, f, f.label());
            }
        }
        ElementKind::Heatmap => {
            let Some(h) = spec.heatmap.as_mut() else { return };
            ui.label("With a continuous color column, shade by:");
            stat_choice(ui, "graph_heat_stat", &mut h.stat);
            ui.add(crate::dialog_kit::CheckBox::new(&mut h.labels, "Write values in the cells"));
        }
        ElementKind::Ellipse => {
            let Some(e) = spec.ellipse.as_mut() else { return };
            ui.label("Probability inside:");
            probability_set(ui, &mut e.levels, &[0.5, 0.9, 0.95, 0.99]);
            ui.add(crate::dialog_kit::CheckBox::new(&mut e.correlation, "Write the correlation"));
        }
        ElementKind::Hull => {
            let Some(h) = spec.hull.as_mut() else { return };
            ui.add(crate::dialog_kit::CheckBox::new(&mut h.fill, "Shade inside each hull"));
        }
        ElementKind::Contour => {
            let Some(c) = spec.contour.as_mut() else { return };
            ui.label("Fractions of rows enclosed:");
            probability_set(ui, &mut c.fractions, &[0.1, 0.25, 0.5, 0.75, 0.9, 0.95]);
            crate::dialog_kit::slider(ui, egui::Slider::new(&mut c.bandwidth_scale, 0.2..=5.0).logarithmic(true).text("bandwidth ×"));
            ui.add(crate::dialog_kit::CheckBox::new(&mut c.filled, "Shade the regions"))
                .on_hover_text("A translucent wash inside each contour; the densest region is darkest");
        }
        ElementKind::Bins => {
            let Some(b) = spec.bins.as_mut() else { return };
            ui.horizontal(|ui| {
                ui.radio_value(&mut b.hexagonal, true, "hexagons");
                ui.radio_value(&mut b.hexagonal, false, "squares");
            });
            crate::dialog_kit::slider(ui, egui::Slider::new(&mut b.bins, 4..=80).text("cells across"));
        }
        ElementKind::Function => {
            let Some(f) = spec.function.as_mut() else { return };
            formula_settings(ui, f);
        }
        ElementKind::Histogram => {
            let Some(h) = spec.histogram.as_mut() else { return };
            histogram_settings(ui, h);
        }
        ElementKind::Ecdf => {
            let Some(e) = spec.ecdf.as_mut() else { return };
            ui.add(crate::dialog_kit::CheckBox::new(&mut e.band, "Simultaneous confidence band (Dvoretzky–Kiefer–Wolfowitz)"));
            if e.band {
                level_field(ui, &mut e.level, "Level");
            }
        }
        ElementKind::DotPlot => {
            let Some(d) = spec.dot_plot.as_mut() else { return };
            let mut fixed = d.width.is_some();
            if ui.add(crate::dialog_kit::CheckBox::new(&mut fixed, "Fixed stack width")).on_hover_text("Otherwise 1/30 of the range").changed() {
                d.width = fixed.then_some(1.0);
            }
            if let Some(w) = d.width.as_mut() {
                ui.add(egui::DragValue::new(w).range(1e-9..=1e12).speed(0.05).prefix("width "));
            }
        }
        ElementKind::ProbabilityPlot => {
            let Some(p) = spec.probability_plot.as_mut() else { return };
            ui.horizontal(|ui| {
                ui.label("Distribution:");
                egui::ComboBox::from_id_salt("graph_probability_family").selected_text(p.family.label()).show_list(
                    ui,
                    |ui| {
                        for f in stat_core::distribution_fit::FitFamily::ALL {
                            ui.selectable_value(&mut p.family, f, f.label());
                        }
                    },
                );
            });
            ui.add(crate::dialog_kit::CheckBox::new(&mut p.band, "Band for each ordered value under the fit"));
            if p.band {
                level_field(ui, &mut p.level, "Level");
            }
        }
        _ => {}
    }
}

/// The histogram's bins, density and stacking.
fn histogram_settings(ui: &mut egui::Ui, h: &mut HistogramElement) {
    ui.label("Bins:");
    let auto = matches!(h.bins, HistogramBins::Auto);
    if ui.radio(auto, "Automatic (Sturges' rule, round width)").clicked() {
        h.bins = HistogramBins::Auto;
    }
    let mut count = if let HistogramBins::Count(k) = h.bins { Some(k) } else { None };
    ui.horizontal(|ui| {
        if ui.radio(count.is_some(), "About").clicked() && count.is_none() {
            count = Some(10);
        }
        let mut k = count.unwrap_or(10);
        if ui.add(egui::DragValue::new(&mut k).range(1..=200)).changed() {
            count = Some(k);
        }
        ui.label("bins");
    });
    if let Some(k) = count {
        h.bins = HistogramBins::Count(k);
    }
    let mut width = if let HistogramBins::Width(w) = h.bins { Some(w) } else { None };
    ui.horizontal(|ui| {
        if ui.radio(width.is_some(), "Width").clicked() && width.is_none() {
            width = Some(1.0);
        }
        let mut w = width.unwrap_or(1.0);
        if ui.add(egui::DragValue::new(&mut w).range(1e-9..=1e12).speed(0.05)).changed() {
            width = Some(w);
        }
    });
    if let Some(w) = width {
        h.bins = HistogramBins::Width(w);
    }
    ui.separator();
    ui.add(crate::dialog_kit::CheckBox::new(&mut h.density, "Density (each subgroup's area is 1)"));
    ui.add(crate::dialog_kit::CheckBox::new(&mut h.stacked, "Stack subgroups (otherwise overlaid)"));
}


/// A statistic chooser (percentiles with a slider for p).
fn stat_choice(ui: &mut egui::Ui, id: &str, stat: &mut SummaryStat) {
    egui::ComboBox::from_id_salt(id).selected_text(stat.label()).show_list(ui, |ui| {
        for choice in SummaryStat::CHOICES {
            let chosen = stat.same_kind(choice);
            let label = if let SummaryStat::Percentile(_) = choice { "Percentile".to_owned() } else { choice.label() };
            if ui.selectable_label(chosen, label).clicked() && !chosen {
                *stat = choice;
            }
        }
    });
    if let SummaryStat::Percentile(p) = stat {
        let mut pct = *p * 100.0;
        if crate::dialog_kit::slider(ui, egui::Slider::new(&mut pct, 0.0..=100.0).text("percentile")).changed() {
            *p = pct / 100.0;
        }
    }
}

fn summary_settings(ui: &mut egui::Ui, s: &mut SummaryElement) {
    stat_choice(ui, "graph_summary_stat", &mut s.stat);
    ui.separator();
    ui.label("Error bars (around means):");
    for e in ErrorBars::ALL {
        ui.radio_value(&mut s.error_bars, e, e.label());
    }
    if s.error_bars == ErrorBars::Confidence {
        level_field(ui, &mut s.level, "Level");
    }
    if s.error_bars != ErrorBars::None {
        error_look_settings(ui, &mut s.error_look);
    }
    ui.separator();
    value_label_settings(ui, &mut s.value_labels, s.stat, "Write beside each point:");
    if s.error_bars != ErrorBars::Confidence && s.value_labels.shows(ValueLabel::Confidence) {
        level_field(ui, &mut s.level, "Interval level");
    }
}

/// Checkboxes choosing the summary numbers written beside each mark, and
/// their rounding.
fn value_label_settings(ui: &mut egui::Ui, labels: &mut ValueLabels, plotted: SummaryStat, heading: &str) {
    ui.label(heading);
    ui.horizontal_wrapped(|ui| {
        for item in ValueLabel::ALL {
            // The plotted statistic is offered only when no other box writes it.
            let plain = matches!(
                plotted,
                SummaryStat::Mean
                    | SummaryStat::Median
                    | SummaryStat::StdDev
                    | SummaryStat::Min
                    | SummaryStat::Max
                    | SummaryStat::Count
            );
            if item == ValueLabel::Plotted && plain {
                continue;
            }
            let text = if item == ValueLabel::Plotted { plotted.label() } else { item.label().to_owned() };
            let mut on = labels.shows(item);
            if ui.add(crate::dialog_kit::CheckBox::new(&mut on, text)).changed() {
                labels.set(item, on);
            }
        }
    });
    if !labels.is_empty() {
        ui.horizontal(|ui| {
            let mut fixed = labels.decimals.is_some();
            if ui
                .add(crate::dialog_kit::CheckBox::new(&mut fixed, "Fixed decimals"))
                .on_hover_text("Otherwise about four significant digits")
                .changed()
            {
                labels.decimals = fixed.then_some(2);
            }
            if let Some(d) = labels.decimals.as_mut() {
                ui.add(egui::DragValue::new(d).range(0..=6).suffix(" places"));
            }
        });
        ui.label(RichText::new("Drag a label to move it.").weak().small());
    }
}

fn formula_settings(ui: &mut egui::Ui, f: &mut FunctionElement) {
    ui.label("y = f(x), e.g. 2 + 0.5*x^2 or 100*exp(-x/4)");
    let mut remove = None;
    for (i, text) in f.formulas.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.label("y =");
            ui.add(egui::TextEdit::singleline(text).desired_width(220.0).font(egui::TextStyle::Monospace));
            if ui.small_button("×").on_hover_text("Remove this formula").clicked() {
                remove = Some(i);
            }
        });
        if !text.trim().is_empty() {
            if let Err(e) = Expr::parse(text) {
                ui.colored_label(crate::theme::ERROR, e.to_string());
            }
        }
    }
    if let Some(i) = remove {
        f.formulas.remove(i);
    }
    if ui.button("+ Add a formula").clicked() {
        f.formulas.push(String::new());
    }
    ui.label(
        RichText::new("Functions: sqrt abs exp ln log10 log(v, base) sin cos tan min max pow; constants pi, e")
            .weak()
            .small(),
    );
}

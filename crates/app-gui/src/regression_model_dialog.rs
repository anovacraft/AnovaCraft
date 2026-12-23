//! The dialog of the further regression models: counts with overdispersion or
//! extra zeros, beta, Tweedie, Firth logistic, quantile and robust regression.
//! One dialog serves them all; each menu item opens it on its family, whose
//! models are offered in the "Model" choice.

use crate::dialog_kit::ComboExt as _;
use crate::dialog_kit::{self as kit, Readiness};
use crate::report_view::ReportRequest;
use app_model::{Link, RegressionModel, RegressionModelRequest};
use eframe::egui;
use stat_data::DataTable;

/// Links offered for the mean of a beta regression.
const BETA_LINKS: [Link; 3] = [Link::Logit, Link::Probit, Link::ComplementaryLogLog];

/// The menu item a dialog was opened from: the models it offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelFamily {
    Count,
    Beta,
    Tweedie,
    Firth,
    Quantile,
    Robust,
}

impl ModelFamily {
    fn of(model: RegressionModel) -> Self {
        match model {
            RegressionModel::Beta => Self::Beta,
            RegressionModel::Tweedie => Self::Tweedie,
            RegressionModel::FirthLogistic => Self::Firth,
            RegressionModel::Quantile => Self::Quantile,
            RegressionModel::RobustHuber | RegressionModel::RobustBisquare => Self::Robust,
            _ => Self::Count,
        }
    }

    fn models(self) -> Vec<RegressionModel> {
        RegressionModel::ALL.into_iter().filter(|&m| Self::of(m) == self).collect()
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Count => "Count regression",
            Self::Beta => "Beta regression",
            Self::Tweedie => "Tweedie regression",
            Self::Firth => "Firth logistic regression",
            Self::Quantile => "Quantile regression",
            Self::Robust => "Robust regression",
        }
    }

    fn default_model(self) -> RegressionModel {
        match self {
            Self::Count => RegressionModel::NegativeBinomial,
            Self::Beta => RegressionModel::Beta,
            Self::Tweedie => RegressionModel::Tweedie,
            Self::Firth => RegressionModel::FirthLogistic,
            Self::Quantile => RegressionModel::Quantile,
            Self::Robust => RegressionModel::RobustHuber,
        }
    }
}

/// The settings of a regression model dialog.
#[derive(Clone)]
pub struct ModelDialog {
    pub family: ModelFamily,
    model: RegressionModel,
    response: Option<usize>,
    chosen: Vec<bool>,
    interactions: Vec<(usize, usize)>,
    /// Other effects of a saved request (squares, three-factor terms), by
    /// column; the dialog lists them and keeps them.
    other_effects: Vec<Vec<(usize, u8)>>,
    /// Zero part predictors (columns); `None`: every predictor.
    zero_columns: Option<Vec<usize>>,
    /// Precision predictors (columns).
    precision_columns: Vec<usize>,
    event: Option<String>,
    link: Link,
    estimate_power: bool,
    power: f64,
    /// Quantiles, comma separated.
    quantiles: String,
    custom_tuning: bool,
    tuning: f64,
    level: f64,
}

impl ModelDialog {
    pub fn new(family: ModelFamily) -> Self {
        Self {
            family,
            model: family.default_model(),
            response: None,
            chosen: Vec::new(),
            interactions: Vec::new(),
            other_effects: Vec::new(),
            zero_columns: None,
            precision_columns: Vec::new(),
            event: None,
            link: Link::Logit,
            estimate_power: false,
            power: 1.5,
            quantiles: "0.5".to_owned(),
            custom_tuning: false,
            tuning: 1.345,
            level: 0.95,
        }
    }

    /// The dialog filled from a saved report's request.
    pub fn from_request(r: &RegressionModelRequest, table: &DataTable) -> Self {
        let family = ModelFamily::of(r.model);
        let mut chosen = vec![false; table.n_cols()];
        for &p in &r.predictors {
            if let Some(c) = chosen.get_mut(p) {
                *c = true;
            }
        }
        let column = |position: &usize| r.predictors.get(*position).copied();
        let interactions = r
            .effects
            .iter()
            .filter_map(|e| match e.as_slice() {
                [(a, 1), (b, 1)] => Some((column(a)?, column(b)?)),
                _ => None,
            })
            .collect();
        Self {
            family,
            model: r.model,
            response: kit::valid(table, r.response),
            chosen,
            interactions,
            other_effects: crate::model_terms_ui::other_effects(&r.effects, &r.predictors),
            zero_columns: r.zero_predictors.as_ref().map(|z| z.iter().filter_map(column).collect()),
            precision_columns: r.precision_predictors.iter().filter_map(column).collect(),
            event: r.event.clone(),
            link: r.link.unwrap_or(Link::Logit),
            estimate_power: r.power.is_none(),
            power: r.power.unwrap_or(1.5),
            quantiles: r.effective_quantiles().iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
            custom_tuning: r.tuning.is_some(),
            tuning: r.tuning.unwrap_or(if r.model == RegressionModel::RobustBisquare { 4.685 } else { 1.345 }),
            level: r.confidence_level,
        }
    }

    pub fn prefill(&mut self, columns: &[usize], table: &DataTable) {
        let Some((&last, rest)) = columns.split_last() else { return };
        self.response = Some(last);
        self.chosen = vec![false; table.n_cols()];
        for &c in rest {
            if let Some(slot) = self.chosen.get_mut(c) {
                *slot = true;
            }
        }
    }

    fn quantile_values(&self) -> Option<Vec<f64>> {
        let v: Option<Vec<f64>> = self
            .quantiles
            .split([',', ' ', ';'])
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().parse::<f64>().ok().filter(|q| *q > 0.0 && *q < 1.0))
            .collect();
        v.filter(|v| !v.is_empty() && v.len() <= 9)
    }

    /// A checkbox per predictor, for the zero or precision part.
    fn part_choice(ui: &mut egui::Ui, table: &DataTable, predictors: &[usize], chosen: &mut Vec<usize>) {
        ui.horizontal_wrapped(|ui| {
            for &p in predictors {
                let mut on = chosen.contains(&p);
                if ui.add(crate::dialog_kit::CheckBox::new(&mut on, kit::name(table, p))).changed() {
                    if on {
                        chosen.push(p);
                    } else {
                        chosen.retain(|&c| c != p);
                    }
                }
            }
        });
    }

    pub fn contents(&mut self, ui: &mut egui::Ui, table: &DataTable) -> Readiness<ReportRequest> {
        let models = self.family.models();
        if models.len() > 1 {
            ui.horizontal(|ui| {
                ui.label("Model:");
                egui::ComboBox::from_id_salt("regression_model_kind").selected_text(self.model.label()).show_list(
                    ui,
                    |ui| {
                        for &m in &models {
                            ui.selectable_value(&mut self.model, m, m.label()).on_hover_text(m.hint());
                        }
                    },
                );
            });
            if self.family == ModelFamily::Robust {
                let default = if self.model == RegressionModel::RobustBisquare { 4.685 } else { 1.345 };
                if !self.custom_tuning {
                    self.tuning = default;
                }
            }
        }
        kit::note(ui, self.model.hint());
        let binary = self.model.binary_response();
        let allow_response = |i: usize| binary || kit::is_numeric(table, i);
        if self.response.is_some_and(|r| !allow_response(r)) {
            self.response = None;
        }
        ui.horizontal(|ui| {
            ui.label("Response:");
            kit::column_choice(ui, "regression_model_response", table, &mut self.response, allow_response, None);
        });
        let values =
            if binary { self.response.map(|r| crate::phase2_dialogs::distinct_values(table, r, 3)) } else { None };
        if let Some(values) = values.as_ref().filter(|v| v.len() == 2) {
            if self.event.as_ref().is_some_and(|e| !values.contains(e)) {
                self.event = None;
            }
            let modelled = self.event.clone().unwrap_or_else(|| values[1].clone());
            ui.horizontal(|ui| {
                ui.label("Event:");
                egui::ComboBox::from_id_salt("regression_model_event").selected_text(&modelled).show_list(ui, |ui| {
                    for v in values {
                        if ui.selectable_label(*v == modelled, v).clicked() {
                            self.event = (*v != values[1]).then(|| v.clone());
                        }
                    }
                });
                let other = if modelled == values[0] { &values[1] } else { &values[0] };
                ui.label(egui::RichText::new(format!("models P(= {modelled}) against {other}")).weak());
            });
        }
        ui.label("Predictors:");
        let response = self.response;
        kit::column_list(ui, "regression_model_predictors", table, &mut self.chosen, |i| Some(i) != response);
        let predictors: Vec<usize> = kit::chosen_columns(&self.chosen)
            .into_iter()
            .filter(|&i| i < table.n_cols() && Some(i) != self.response)
            .collect();
        self.interactions.retain(|(a, b)| predictors.contains(a) && predictors.contains(b));
        crate::model_terms_ui::other_effects_ui(ui, table, &predictors, &mut self.other_effects);
        self.precision_columns.retain(|c| predictors.contains(c));
        if let Some(z) = &mut self.zero_columns {
            z.retain(|c| predictors.contains(c));
        }
        if self.model.has_zero_part() && !predictors.is_empty() {
            ui.label(if self.model.label().starts_with("Hurdle") {
                "Predictors of zero or not:"
            } else {
                "Predictors of an excess zero:"
            });
            let mut zero = self.zero_columns.clone().unwrap_or_else(|| predictors.clone());
            Self::part_choice(ui, table, &predictors, &mut zero);
            self.zero_columns = (zero.len() != predictors.len()).then_some(zero);
        }
        match self.model {
            RegressionModel::Beta => {
                ui.horizontal(|ui| {
                    ui.label("Link:");
                    for link in BETA_LINKS {
                        ui.radio_value(&mut self.link, link, link.label());
                    }
                });
                if !predictors.is_empty() {
                    ui.label("Predictors of the precision (none: constant):");
                    Self::part_choice(ui, table, &predictors, &mut self.precision_columns);
                }
            }
            RegressionModel::Tweedie => {
                ui.horizontal(|ui| {
                    ui.label("Variance power:");
                    ui.radio_value(&mut self.estimate_power, true, "Estimate");
                    ui.radio_value(&mut self.estimate_power, false, "Fixed at");
                    ui.add_enabled(
                        !self.estimate_power,
                        egui::DragValue::new(&mut self.power).range(1.01..=1.99).speed(0.01).max_decimals(2),
                    );
                });
            }
            RegressionModel::Quantile => {
                ui.horizontal(|ui| {
                    let label = ui.label("Quantiles:");
                    ui.text_edit_singleline(&mut self.quantiles)
                        .labelled_by(label.id)
                        .on_hover_text("Between 0 and 1, comma separated (up to nine); 0.5 is the median");
                });
            }
            _ => {}
        }
        kit::more_options(ui, |ui| {
            if predictors.len() >= 2 {
                ui.label("Two-factor interactions:");
                egui::ScrollArea::vertical()
                    .id_salt("regression_model_interactions")
                    .max_height(kit::em(ui) * 6.0)
                    .show(ui, |ui| {
                        for (i, &a) in predictors.iter().enumerate() {
                            for &b in &predictors[i + 1..] {
                                let mut on = self.interactions.contains(&(a, b));
                                let label = format!("{} × {}", kit::name(table, a), kit::name(table, b));
                                if ui.add(crate::dialog_kit::CheckBox::new(&mut on, label)).changed() {
                                    if on {
                                        self.interactions.push((a, b));
                                    } else {
                                        self.interactions.retain(|p| *p != (a, b));
                                    }
                                }
                            }
                        }
                    });
            }
            if self.family == ModelFamily::Robust {
                ui.horizontal(|ui| {
                    ui.add(crate::dialog_kit::CheckBox::new(&mut self.custom_tuning, "Tuning constant:"));
                    ui.add_enabled(
                        self.custom_tuning,
                        egui::DragValue::new(&mut self.tuning).range(0.5..=10.0).speed(0.01).max_decimals(3),
                    )
                    .on_hover_text("Smaller values down-weight more points; the defaults give 95% efficiency");
                });
            }
            ui.horizontal(|ui| {
                ui.label("Confidence level:");
                ui.add(egui::DragValue::new(&mut self.level).range(0.5..=0.999).speed(0.005).max_decimals(3));
            });
        });
        let Some(response) = self.response else { return Err("Choose a response".into()) };
        if let Some(values) = &values
            && values.len() != 2
        {
            return Err(format!("{} needs a response with exactly two values", self.model.label()));
        }
        if predictors.is_empty() {
            return Err("Choose at least one predictor".into());
        }
        let position = |c: usize| predictors.iter().position(|&p| p == c).unwrap_or(0);
        let mut request = RegressionModelRequest::new(self.model, response, predictors.clone());
        let mut summary = format!(
            "{} of {} on {}",
            self.model.label(),
            kit::name(table, response),
            kit::count(predictors.len(), "predictor", "predictors")
        );
        request.effects =
            crate::model_terms_ui::effects_by_position(&predictors, &self.interactions, &self.other_effects);
        if !self.interactions.is_empty() {
            summary += &format!(", {}", kit::count(self.interactions.len(), "interaction", "interactions"));
        }
        if !self.other_effects.is_empty() {
            summary += &format!(", {}", kit::count(self.other_effects.len(), "other term", "other terms"));
        }
        if self.model.has_zero_part() {
            if let Some(z) = &self.zero_columns {
                if z.is_empty() {
                    summary += ", constant zero part";
                }
                request.zero_predictors =
                    Some(predictors.iter().filter(|p| z.contains(p)).map(|&p| position(p)).collect());
            }
        }
        match self.model {
            RegressionModel::Beta => {
                request.link = (self.link != Link::Logit).then_some(self.link);
                request.precision_predictors =
                    predictors.iter().filter(|p| self.precision_columns.contains(p)).map(|&p| position(p)).collect();
                if let Some(link) = request.link {
                    summary += &format!(", {} link", link.label());
                }
            }
            RegressionModel::Tweedie => {
                request.power = (!self.estimate_power).then_some(self.power);
                summary += &if self.estimate_power {
                    ", power estimated".to_owned()
                } else {
                    format!(", power {}", self.power)
                };
            }
            RegressionModel::FirthLogistic => request.event = self.event.clone(),
            RegressionModel::Quantile => {
                let Some(q) = self.quantile_values() else {
                    return Err("Give up to nine quantiles between 0 and 1".into());
                };
                request.quantiles = q;
            }
            RegressionModel::RobustHuber | RegressionModel::RobustBisquare => {
                request.tuning = self.custom_tuning.then_some(self.tuning);
            }
            _ => {}
        }
        request.confidence_level = self.level;
        kit::ready(ReportRequest::RegressionModel(request), summary)
    }
}

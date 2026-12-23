//! Model explanation sections for predictive model reports: partial
//! dependence with individual conditional expectation (ICE) curves, and
//! Shapley values (a summary of their sizes, their spread over the rows,
//! and one row's breakdown), with saved Shapley value columns.
//!
//! Every predictive model report can show them (the ⋯ Options menu), for any
//! model that implements [`SurfaceModel`]: the explained prediction is the
//! one the Response Explorer shows (the predicted value, or the probability
//! of the class it shows). The computations are those of
//! [`stat_predictive::explain`]:
//!
//! * partial dependence averages the prediction over the training rows (at
//!   most [`PD_ROWS`], spread evenly) with one predictor moved over a grid
//!   of [`GRID_POINTS`] values across its training range (or its levels);
//!   [`ICE_CURVES`] of the rows' own curves are drawn;
//! * Shapley values of tree models (decision trees, random forests, boosted
//!   trees) are exact path-dependent TreeSHAP values for every training row
//!   (up to [`TREE_ROWS`]); for every other model they are interventional
//!   values against [`BACKGROUND_ROWS`] background rows, for up to
//!   [`SHAPLEY_ROWS`] training rows: exact (all `2ᵖ` coalitions) with at
//!   most [`EXACT_PREDICTORS`] predictors, otherwise estimated from
//!   [`ORDERING_PAIRS`] antithetic pairs of random predictor orderings with
//!   Monte Carlo standard errors.

use stat_core::Result;
use stat_linear::TermValue;
use stat_predictive::explain::{
    ShapleyValues, even_sample, exact_shapley, numeric_grid, partial_dependence, sampled_shapley,
};

use crate::format::format_number;
use crate::report::{PlotSpec, PointGroups, Polyline, ReportSection, RowPoint, SectionContent, SectionKind, TextTable};
use crate::report_columns::ReportColumn;
use crate::surface_profiler::{Observation, ProfileFactorKind, SurfaceModel};

/// Grid points of a continuous predictor's partial dependence.
pub const GRID_POINTS: usize = 25;
/// Training rows averaged for partial dependence (spread evenly).
pub const PD_ROWS: usize = 500;
/// ICE curves drawn per predictor.
pub const ICE_CURVES: usize = 60;
/// Rows explained by tree Shapley values (TreeSHAP).
pub const TREE_ROWS: usize = 5000;
/// Rows explained by model-agnostic Shapley values.
pub const SHAPLEY_ROWS: usize = 200;
/// Background rows of model-agnostic Shapley values.
pub const BACKGROUND_ROWS: usize = 25;
/// Most predictors for exact model-agnostic Shapley values.
pub const EXACT_PREDICTORS: usize = 8;
/// Antithetic pairs of orderings for sampled Shapley values.
pub const ORDERING_PAIRS: usize = 8;

/// Which explanation sections a predictive model report shows (saved with
/// the report's display options).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExplainOptions {
    /// Partial dependence plots with ICE curves, one per predictor.
    pub partial_dependence: bool,
    /// ICE curves centred at the predictor's first grid value.
    pub centred: bool,
    /// Shapley value summary, spread and the explained row.
    pub shapley: bool,
    /// The row whose Shapley values are broken down (`None`: the first
    /// explained row).
    pub row: Option<usize>,
}

impl ExplainOptions {
    /// `true` when any explanation section is shown.
    #[must_use]
    pub fn any(&self) -> bool {
        self.partial_dependence || self.shapley
    }

    /// JSON object of the options (`None` when all are off).
    #[must_use]
    pub fn to_json(&self) -> Option<stat_data::JsonValue> {
        use stat_data::JsonValue as J;
        if *self == Self::default() {
            return None;
        }
        Some(J::Object(vec![
            ("partial_dependence".to_owned(), J::Bool(self.partial_dependence)),
            ("centred".to_owned(), J::Bool(self.centred)),
            ("shapley".to_owned(), J::Bool(self.shapley)),
            ("row".to_owned(), self.row.map_or(J::Null, |r| J::Number((r + 1) as f64))),
        ]))
    }

    /// Read [`Self::to_json`]'s object (rows are numbered from 1); absent
    /// members are off.
    #[must_use]
    pub fn from_json(v: Option<&stat_data::JsonValue>) -> Self {
        let Some(v) = v else { return Self::default() };
        let flag = |k: &str| v.get(k).and_then(stat_data::JsonValue::as_bool).unwrap_or(false);
        Self {
            partial_dependence: flag("partial_dependence"),
            centred: flag("centred"),
            shapley: flag("shapley"),
            row: v.get("row").and_then(stat_data::JsonValue::as_usize).filter(|&r| r >= 1).map(|r| r - 1),
        }
    }
}

/// Exact Shapley values from a model's trees (TreeSHAP).
#[derive(Debug, Clone, PartialEq)]
pub struct TreeShapley {
    /// Values per explained point, one per predictor.
    pub values: Vec<Vec<f64>>,
    /// The expected output the values start from.
    pub expected: f64,
    /// What the values are in, when not the profilers' prediction (e.g.
    /// "log-odds of Yes" for a boosted classifier).
    pub scale: Option<String>,
}

/// Shapley values of a model's training rows, however computed.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapleyTable {
    /// Explained dataset rows.
    pub rows: Vec<usize>,
    /// Their predictor settings.
    pub settings: Vec<Vec<TermValue>>,
    /// Values per row, one per predictor.
    pub values: Vec<Vec<f64>>,
    /// Mean output the values start from, per row.
    pub baselines: Vec<f64>,
    /// Largest Monte Carlo standard error per predictor (sampled values).
    pub max_errors: Option<Vec<f64>>,
    /// How the values were computed, for notes.
    pub method: String,
    /// What the values are in (the prediction's name, or a score scale).
    pub scale: String,
}

fn observations(model: &dyn SurfaceModel) -> Vec<Observation> {
    model.observations()
}

fn sample(obs: &[Observation], k: usize) -> Vec<Observation> {
    let idx: Vec<usize> = (0..obs.len()).collect();
    even_sample(&idx, k).into_iter().map(|i| obs[i].clone()).collect()
}

/// The grid of factor `j`: its levels, or [`GRID_POINTS`] values over the
/// rows' range.
fn grid(model: &dyn SurfaceModel, obs: &[Observation], j: usize) -> Vec<TermValue> {
    match &model.profile_factors()[j].kind {
        ProfileFactorKind::Categorical { levels } => (0..levels.len()).map(TermValue::Level).collect(),
        ProfileFactorKind::Continuous { .. } => {
            let v: Vec<f64> = obs
                .iter()
                .filter_map(|o| match o.settings[j] {
                    TermValue::Number(x) => Some(x),
                    TermValue::Level(_) => None,
                })
                .collect();
            numeric_grid(&v, GRID_POINTS).into_iter().map(TermValue::Number).collect()
        }
    }
}

fn number(v: &TermValue) -> f64 {
    match v {
        TermValue::Number(x) => *x,
        TermValue::Level(l) => *l as f64,
    }
}

fn setting_text(model: &dyn SurfaceModel, j: usize, v: &TermValue) -> String {
    match (&model.profile_factors()[j].kind, v) {
        (ProfileFactorKind::Categorical { levels }, TermValue::Level(l)) => levels.get(*l).cloned().unwrap_or_default(),
        (_, v) => format_number(number(v), 5),
    }
}

/// The partial dependence section of factor `j`.
fn partial_dependence_section(
    model: &dyn SurfaceModel,
    obs: &[Observation],
    j: usize,
    centred: bool,
) -> Result<ReportSection> {
    let factor = &model.profile_factors()[j];
    let g = grid(model, obs, j);
    let rows: Vec<Vec<TermValue>> = obs.iter().map(|o| o.settings.clone()).collect();
    let mut predict = |pts: &[Vec<TermValue>]| model.predict_settings(pts);
    let raw = partial_dependence(&rows, j, &g, &mut predict)?;
    let own = model.predict_settings(&rows)?;
    let pd = if centred { raw.centred(0) } else { raw.clone() };
    let xs: Vec<f64> = g.iter().map(number).collect();
    let curve =
        |c: &[f64]| -> Polyline { xs.iter().zip(c).filter(|(_, v)| v.is_finite()).map(|(&x, &v)| [x, v]).collect() };
    let shown: Vec<usize> = even_sample(&(0..obs.len()).collect::<Vec<_>>(), ICE_CURVES);
    let segments: Vec<Polyline> = shown.iter().map(|&i| curve(&pd.ice[i])).collect();
    // Each row at its own value, at its own prediction (less its curve's
    // start when centred).
    let points: Vec<RowPoint> = obs
        .iter()
        .enumerate()
        .filter(|(i, _)| own[*i].is_finite())
        .map(|(i, o)| RowPoint {
            row: o.row,
            x: number(&o.settings[j]),
            y: own[i] - if centred { raw.ice[i][0] } else { 0.0 },
        })
        .collect();
    let x_ticks = match &factor.kind {
        ProfileFactorKind::Categorical { levels } => {
            Some(levels.iter().enumerate().map(|(k, l)| (k as f64, l.clone())).collect())
        }
        ProfileFactorKind::Continuous { .. } => None,
    };
    let response = model.response_name();
    let y_label = if centred {
        format!("Change in {response} from {} = {}", factor.name, setting_text(model, j, &g[0]))
    } else {
        response.to_owned()
    };
    let spec = PlotSpec {
        x_label: factor.name.clone(),
        y_label,
        points,
        point_name: Some("Rows at their own value".to_owned()),
        line: Some(curve(&pd.average)),
        line_name: Some("Partial dependence (mean of the curves)".to_owned()),
        segments,
        x_ticks,
        ..PlotSpec::default()
    };
    Ok(ReportSection {
        kind: SectionKind::PartialDependence(j),
        title: format!(
            "Partial Dependence: {} ({}{} of {} rows' curves shown)",
            factor.name,
            if centred { "centred; " } else { "" },
            shown.len(),
            obs.len()
        ),
        content: SectionContent::Plot(Box::new(spec)),
    })
}

/// Shapley values of the training rows of `model`: TreeSHAP when the model
/// has trees, otherwise exact or sampled interventional values.
///
/// # Errors
/// No training rows with every predictor, or a prediction error.
pub fn shapley_table(model: &dyn SurfaceModel) -> Result<ShapleyTable> {
    let obs = observations(model);
    if obs.is_empty() {
        return Err(stat_core::StatError::InvalidArgument { message: "no training rows have every predictor".into() });
    }
    let response = model.response_name().to_owned();
    let tree_rows = sample(&obs, TREE_ROWS);
    let tree_settings: Vec<Vec<TermValue>> = tree_rows.iter().map(|o| o.settings.clone()).collect();
    if let Some(t) = model.tree_shapley(&tree_settings) {
        let n = tree_rows.len();
        return Ok(ShapleyTable {
            rows: tree_rows.iter().map(|o| o.row).collect(),
            settings: tree_settings,
            values: t.values,
            baselines: vec![t.expected; n],
            max_errors: None,
            method: "exact path-dependent TreeSHAP over the trees' training rows".to_owned(),
            scale: t.scale.unwrap_or(response),
        });
    }
    let explained = sample(&obs, SHAPLEY_ROWS);
    let background: Vec<Vec<TermValue>> = sample(&obs, BACKGROUND_ROWS).into_iter().map(|o| o.settings).collect();
    let p = model.profile_factors().len();
    let exact = p <= EXACT_PREDICTORS;
    let mut values = Vec::with_capacity(explained.len());
    let mut baselines = Vec::with_capacity(explained.len());
    let mut max_errors = vec![0.0_f64; p];
    let mut predict = |pts: &[Vec<TermValue>]| model.predict_settings(pts);
    for (k, o) in explained.iter().enumerate() {
        let s: ShapleyValues = if exact {
            exact_shapley(&o.settings, &background, &mut predict)?
        } else {
            sampled_shapley(&o.settings, &background, ORDERING_PAIRS, 1 + k as u64, &mut predict)?
        };
        if let Some(se) = &s.standard_errors {
            for (m, e) in max_errors.iter_mut().zip(se) {
                if e.is_finite() {
                    *m = m.max(*e);
                }
            }
        }
        values.push(s.values);
        baselines.push(s.baseline);
    }
    let method = if exact {
        format!(
            "exact interventional values over all {} coalitions, against {} background rows",
            1usize << p,
            background.len()
        )
    } else {
        format!(
            "interventional values estimated from {ORDERING_PAIRS} antithetic pairs of random orderings, against {} background rows",
            background.len()
        )
    };
    Ok(ShapleyTable {
        rows: explained.iter().map(|o| o.row).collect(),
        settings: explained.into_iter().map(|o| o.settings).collect(),
        values,
        baselines,
        max_errors: (!exact).then_some(max_errors),
        method,
        scale: response,
    })
}

impl ShapleyTable {
    /// Mean absolute value of each predictor's Shapley values.
    #[must_use]
    pub fn mean_abs(&self) -> Vec<f64> {
        let p = self.values.first().map_or(0, Vec::len);
        let n = self.values.len().max(1) as f64;
        (0..p).map(|j| self.values.iter().map(|v| v[j].abs()).sum::<f64>() / n).collect()
    }

    /// Predictors from the largest mean absolute value to the smallest.
    #[must_use]
    pub fn order(&self) -> Vec<usize> {
        let m = self.mean_abs();
        let mut order: Vec<usize> = (0..m.len()).collect();
        order.sort_by(|&a, &b| m[b].total_cmp(&m[a]));
        order
    }
}

fn summary_section(model: &dyn SurfaceModel, t: &ShapleyTable) -> ReportSection {
    let names: Vec<String> = model.profile_factors().into_iter().map(|f| f.name).collect();
    let m = t.mean_abs();
    let n = t.values.len().max(1) as f64;
    let total: f64 = m.iter().sum();
    let mut headers = vec![
        "Predictor".to_owned(),
        "Mean |Shapley value|".to_owned(),
        "Share".to_owned(),
        "Mean Shapley value".to_owned(),
    ];
    if t.max_errors.is_some() {
        headers.push("Largest standard error".to_owned());
    }
    let mut table = TextTable::new(headers);
    for j in t.order() {
        let mean = t.values.iter().map(|v| v[j]).sum::<f64>() / n;
        let share = if total > 0.0 { 100.0 * m[j] / total } else { 0.0 };
        let mut cells = vec![
            names[j].clone(),
            format_number(m[j], 5),
            format!("{}%", format_number(share, 3)),
            format_number(mean, 4),
        ];
        if let Some(e) = &t.max_errors {
            cells.push(format_number(e[j], 3));
        }
        table.push(cells);
    }
    ReportSection {
        kind: SectionKind::ShapleySummary,
        title: format!("Shapley Value Summary ({} rows; {}; in units of {})", t.values.len(), t.method, t.scale),
        content: SectionContent::Table(table),
    }
}

/// The spread of every predictor's Shapley values over the rows: one row
/// of points per predictor (most important at the top), stacked where
/// they crowd, marked by the predictor's value (thirds of a continuous
/// one).
fn spread_section(model: &dyn SurfaceModel, t: &ShapleyTable) -> ReportSection {
    let factors = model.profile_factors();
    let order = t.order();
    let p = order.len();
    let mut points = Vec::new();
    let mut membership = Vec::new();
    let mut y_ticks = Vec::new();
    let (lo, hi) = t
        .values
        .iter()
        .flatten()
        .filter(|v| v.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
    let width = if hi > lo { (hi - lo) / 60.0 } else { 1.0 };
    for (rank, &j) in order.iter().enumerate() {
        let y0 = (p - 1 - rank) as f64;
        y_ticks.push((y0, factors[j].name.clone()));
        // Thirds of the predictor's values.
        let mut vals: Vec<f64> = t.settings.iter().map(|s| number(&s[j])).collect();
        vals.sort_by(f64::total_cmp);
        let cut = |q: f64| vals[((vals.len() - 1) as f64 * q).round() as usize];
        let (c1, c2) = (cut(1.0 / 3.0), cut(2.0 / 3.0));
        let categorical = !factors[j].is_continuous();
        // Stack points that fall in the same bin.
        let mut bins: std::collections::HashMap<i64, usize> = std::collections::HashMap::new();
        let mut placed: Vec<(usize, f64, usize)> = Vec::new();
        for (i, v) in t.values.iter().enumerate() {
            let phi = v[j];
            if !phi.is_finite() {
                continue;
            }
            let bin = ((phi - lo) / width).floor() as i64;
            let k = bins.entry(bin).or_insert(0);
            placed.push((i, phi, *k));
            *k += 1;
        }
        let crowd = bins.values().copied().max().unwrap_or(1).max(1) as f64;
        let step = 0.38 / crowd.max(1.0) * 2.0;
        for (i, phi, k) in placed {
            let offset =
                if k == 0 { 0.0 } else { k.div_ceil(2) as f64 * step.min(0.08) * if k % 2 == 1 { 1.0 } else { -1.0 } };
            points.push(RowPoint { row: t.rows[i], x: phi, y: y0 + offset.clamp(-0.4, 0.4) });
            let x = number(&t.settings[i][j]);
            membership.push(if categorical {
                3
            } else if x <= c1 {
                0
            } else if x <= c2 {
                1
            } else {
                2
            });
        }
    }
    let spec = PlotSpec {
        x_label: format!("Shapley value ({})", t.scale),
        y_label: String::new(),
        points,
        groups: Some(PointGroups {
            title: "Predictor value".to_owned(),
            labels: vec![
                "Lowest third of its values".to_owned(),
                "Middle third".to_owned(),
                "Highest third".to_owned(),
                "Categorical predictor".to_owned(),
            ],
            membership,
            lines: vec![Vec::new(); 4],
        }),
        y_ticks: Some(y_ticks),
        segments: vec![vec![[0.0, -0.5], [0.0, p as f64 - 0.5]]],
        ..PlotSpec::default()
    };
    ReportSection {
        kind: SectionKind::ShapleySpread,
        title: "Shapley Values by Row (most influential predictor at the top)".to_owned(),
        content: SectionContent::Plot(Box::new(spec)),
    }
}

/// One row's Shapley values: the predictors by size of effect, with the
/// running prediction from the baseline.
fn row_section(model: &dyn SurfaceModel, t: &ShapleyTable, row: Option<usize>) -> ReportSection {
    let factors = model.profile_factors();
    let k = row.and_then(|r| t.rows.iter().position(|&x| x == r));
    let note = match (row, k) {
        (Some(r), None) => format!(" Row {} is not among the explained training rows; showing the first.", r + 1),
        _ => String::new(),
    };
    let k = k.unwrap_or(0);
    let v = &t.values[k];
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].abs().total_cmp(&v[a].abs()));
    let mut table = TextTable::new(["Predictor", "Value", "Shapley value", "Running total"]);
    let mut running = t.baselines[k];
    table.push(["Baseline (mean output)".to_owned(), String::new(), String::new(), format_number(running, 6)]);
    for j in order {
        running += v[j];
        table.push([
            factors[j].name.clone(),
            setting_text(model, j, &t.settings[k][j]),
            format_number(v[j], 5),
            format_number(running, 6),
        ]);
    }
    ReportSection {
        kind: SectionKind::ShapleyRow,
        title: format!(
            "Shapley Values for Row {} ({} = {} = baseline + the values).{note}",
            t.rows[k] + 1,
            t.scale,
            format_number(running, 6)
        ),
        content: SectionContent::Table(table),
    }
}

/// The explanation sections `options` asks for (none when all are off).
/// A computation that fails becomes a note.
#[must_use]
pub fn explanation_sections(model: &dyn SurfaceModel, options: &ExplainOptions) -> Vec<ReportSection> {
    let mut out = Vec::new();
    if options.partial_dependence {
        let obs = sample(&observations(model), PD_ROWS);
        if obs.is_empty() {
            out.push(note(
                SectionKind::PartialDependence(0),
                "Partial Dependence",
                "no training rows have every predictor",
            ));
        }
        for j in 0..if obs.is_empty() { 0 } else { model.profile_factors().len() } {
            match partial_dependence_section(model, &obs, j, options.centred) {
                Ok(s) => out.push(s),
                Err(e) => out.push(note(SectionKind::PartialDependence(j), "Partial Dependence", &e.to_string())),
            }
        }
    }
    if options.shapley {
        match shapley_table(model) {
            Ok(t) if !t.values.is_empty() => {
                out.push(summary_section(model, &t));
                out.push(spread_section(model, &t));
                out.push(row_section(model, &t, options.row));
            }
            Ok(_) => out.push(note(SectionKind::ShapleySummary, "Shapley Values", "no rows to explain")),
            Err(e) => out.push(note(SectionKind::ShapleySummary, "Shapley Values", &e.to_string())),
        }
    }
    out
}

fn note(kind: SectionKind, title: &str, message: &str) -> ReportSection {
    ReportSection {
        kind,
        title: title.to_owned(),
        content: SectionContent::Note(format!("Could not be computed: {message}.")),
    }
}

/// `sections` followed by the explanation sections `options` asks for.
#[must_use]
pub fn with_explanation(
    model: &dyn SurfaceModel,
    mut sections: Vec<ReportSection>,
    options: &ExplainOptions,
) -> Vec<ReportSection> {
    sections.extend(explanation_sections(model, options));
    sections
}

/// Columns of Shapley values (one per predictor, `shapley_1`, `shapley_2`,
/// …), for a table of `n_rows` rows: empty for rows not explained. None
/// unless `options.shapley`.
#[must_use]
pub fn shapley_columns(model: &dyn SurfaceModel, options: &ExplainOptions, n_rows: usize) -> Vec<ReportColumn> {
    if !options.shapley {
        return Vec::new();
    }
    let Ok(t) = shapley_table(model) else { return Vec::new() };
    model
        .profile_factors()
        .iter()
        .enumerate()
        .map(|(j, f)| {
            let mut values = vec![f64::NAN; n_rows];
            for (k, &r) in t.rows.iter().enumerate() {
                if r < n_rows {
                    values[r] = t.values[k][j];
                }
            }
            ReportColumn::continuous(
                &format!("shapley_{}", j + 1),
                &format!("Save Shapley values of {}", f.name),
                format!("Shapley {}", f.name),
                values,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{SavedReport, report_from_json, report_to_json};
    use crate::{ForestRequest, ProfilerOptions, RegularizedRequest, SurfaceModel, run_report};
    use stat_data::{Column, DataTable, RowStateManager};

    /// y = 3 x1 − 2 x2 + 1.5 [g = b], with a little noise; x3 unrelated.
    fn table() -> DataTable {
        let n = 80;
        let x1: Vec<f64> = (0..n).map(|i| ((i * 37) % 41) as f64 / 10.0).collect();
        let x2: Vec<f64> = (0..n).map(|i| ((i * 53) % 29) as f64 / 7.0).collect();
        let x3: Vec<f64> = (0..n).map(|i| ((i * 11) % 13) as f64).collect();
        let g: Vec<String> = (0..n).map(|i| if i % 3 == 0 { "b" } else { "a" }.to_owned()).collect();
        let y: Vec<f64> = (0..n)
            .map(|i| 3.0 * x1[i] - 2.0 * x2[i] + if i % 3 == 0 { 1.5 } else { 0.0 } + ((i * 7) % 5) as f64 * 0.01)
            .collect();
        DataTable::new(
            "t",
            vec![
                Column::numeric("y", y),
                Column::numeric("x1", x1),
                Column::numeric("x2", x2),
                Column::numeric("x3", x3),
                Column::text("g", g),
            ],
        )
        .unwrap()
    }

    fn ridge(predictors: Vec<usize>) -> RegularizedRequest {
        RegularizedRequest { response: 0, predictors, alpha: 0.0, folds: 5, seed: 1 }
    }

    fn explain_all() -> ExplainOptions {
        ExplainOptions { partial_dependence: true, centred: false, shapley: true, row: Some(4) }
    }

    #[test]
    fn options_round_trip_through_project_json() {
        let t = table();
        let profilers = ProfilerOptions { explain: explain_all(), ..ProfilerOptions::default() };
        let saved = SavedReport::RandomForest { request: ForestRequest::new(0, vec![1, 2, 3, 4]), profilers };
        let back = report_from_json(&report_to_json(&saved, &t), &t).unwrap();
        assert_eq!(back, saved);
        // Off by default, and not written.
        let plain = SavedReport::RandomForest {
            request: ForestRequest::new(0, vec![1, 2, 3, 4]),
            profilers: ProfilerOptions::default(),
        };
        assert!(report_to_json(&plain, &t).get("explain").is_none());
    }

    #[test]
    fn linear_model_explanations_recover_the_coefficients() {
        let t = table();
        let rows = RowStateManager::new(t.n_rows());
        let request = ridge(vec![1, 2, 3, 4]);
        let saved = SavedReport::Regularized {
            request,
            profilers: ProfilerOptions { explain: explain_all(), ..ProfilerOptions::default() },
        };
        let report = run_report(&saved, &t, &rows).unwrap();
        let kinds: Vec<SectionKind> = report.sections.iter().map(|s| s.kind).collect();
        for j in 0..4 {
            assert!(kinds.contains(&SectionKind::PartialDependence(j)), "{kinds:?}");
        }
        assert!(kinds.ends_with(&[SectionKind::ShapleySummary, SectionKind::ShapleySpread, SectionKind::ShapleyRow]));
        // Partial dependence of x1 rises with slope near 3.
        let pd = report.sections.iter().find(|s| s.kind == SectionKind::PartialDependence(0)).unwrap();
        let SectionContent::Plot(spec) = &pd.content else { panic!() };
        let line = spec.line.as_ref().unwrap();
        let slope = (line[line.len() - 1][1] - line[0][1]) / (line[line.len() - 1][0] - line[0][0]);
        // A linear model's partial dependence has the model's own slope.
        let a = crate::RegularizedAnalysis::run(&t, &rows, &ridge(vec![1, 2, 3, 4])).unwrap();
        let mut at = a.default_profile_settings();
        at[0] = TermValue::Number(0.0);
        let mut at1 = at.clone();
        at1[0] = TermValue::Number(1.0);
        let p = a.predict_settings(&[at, at1]).unwrap();
        assert!(slope > 1.5 && (slope - (p[1] - p[0])).abs() < 1e-9, "{slope} vs {}", p[1] - p[0]);
        assert_eq!(spec.segments.len(), ICE_CURVES.min(80));
        // The categorical predictor's grid is its levels.
        let pd = report.sections.iter().find(|s| s.kind == SectionKind::PartialDependence(3)).unwrap();
        let SectionContent::Plot(spec) = &pd.content else { panic!() };
        assert_eq!(spec.x_ticks.as_ref().unwrap().len(), 2);
        // Shapley values: x1 most important, x3 least; four predictors are
        // exact.
        let summary = report.sections.iter().find(|s| s.kind == SectionKind::ShapleySummary).unwrap();
        assert!(summary.title.contains("exact interventional"), "{}", summary.title);
        let SectionContent::Table(st) = &summary.content else { panic!() };
        assert_eq!(st.rows[0][0], "x1");
        assert_eq!(st.rows[3][0], "x3");
        // The row breakdown ends at the row's prediction.
        let row = report.sections.iter().find(|s| s.kind == SectionKind::ShapleyRow).unwrap();
        assert!(row.title.starts_with("Shapley Values for Row 5 "), "{}", row.title);
        // Saved Shapley columns sum with the baseline to the predictions.
        let cols = crate::report_columns::report_columns(&saved, &t, &rows).unwrap();
        let predicted = cols.iter().find(|c| c.key == "predicted").unwrap();
        let shap: Vec<&ReportColumn> = cols.iter().filter(|c| c.key.starts_with("shapley_")).collect();
        assert_eq!(shap.len(), 4);
        let explained: Vec<usize> = (0..80).filter(|&r| shap[0].values[r].is_finite()).collect();
        assert!(!explained.is_empty());
        let sums: Vec<f64> = explained.iter().map(|&r| shap.iter().map(|c| c.values[r]).sum::<f64>()).collect();
        let baseline: Vec<f64> = explained.iter().zip(&sums).map(|(&r, s)| predicted.values[r] - s).collect();
        assert!(baseline.iter().all(|b| (b - baseline[0]).abs() < 1e-9), "one baseline: {baseline:?}");
    }

    #[test]
    fn tree_models_use_tree_shap_and_sum_to_their_predictions() {
        let t = table();
        let rows = RowStateManager::new(t.n_rows());
        let mut request = ForestRequest::new(0, vec![1, 2, 3, 4]);
        request.trees = 30;
        let saved = SavedReport::RandomForest {
            request,
            profilers: ProfilerOptions {
                explain: ExplainOptions { shapley: true, ..ExplainOptions::default() },
                ..ProfilerOptions::default()
            },
        };
        let report = run_report(&saved, &t, &rows).unwrap();
        let summary = report.sections.iter().find(|s| s.kind == SectionKind::ShapleySummary).unwrap();
        assert!(summary.title.contains("TreeSHAP"), "{}", summary.title);
        assert!(!report.sections.iter().any(|s| matches!(s.kind, SectionKind::PartialDependence(_))));
        let cols = crate::report_columns::report_columns(&saved, &t, &rows).unwrap();
        let predicted = cols.iter().find(|c| c.key == "predicted").unwrap();
        let shap: Vec<&ReportColumn> = cols.iter().filter(|c| c.key.starts_with("shapley_")).collect();
        let base: Vec<f64> =
            (0..80).map(|r| predicted.values[r] - shap.iter().map(|c| c.values[r]).sum::<f64>()).collect();
        assert!(base.iter().all(|b| (b - base[0]).abs() < 1e-9));
    }

    #[test]
    fn centred_curves_start_at_zero() {
        let t = table();
        let rows = RowStateManager::new(t.n_rows());
        let saved = SavedReport::Regularized {
            request: ridge(vec![1, 2]),
            profilers: ProfilerOptions {
                explain: ExplainOptions { partial_dependence: true, centred: true, ..ExplainOptions::default() },
                ..ProfilerOptions::default()
            },
        };
        let report = run_report(&saved, &t, &rows).unwrap();
        let pd = report.sections.iter().find(|s| s.kind == SectionKind::PartialDependence(1)).unwrap();
        let SectionContent::Plot(spec) = &pd.content else { panic!() };
        assert!(spec.segments.iter().all(|c| c[0][1].abs() < 1e-12));
        assert!(spec.y_label.starts_with("Change in"), "{}", spec.y_label);
    }

    #[test]
    fn home_energy_sample_shows_fanning_ice_curves() {
        let sample = crate::sample::catalog().into_iter().find(|i| i.name.starts_with("Home heating energy")).unwrap();
        let s = (sample.build)();
        let rows = RowStateManager::new(s.table.n_rows());
        let boosted = run_report(&s.reports[0], &s.table, &rows).unwrap();
        // Temperature has the largest Shapley values, and its partial
        // dependence falls as it warms towards 20 °C.
        let summary = boosted.sections.iter().find(|x| x.kind == SectionKind::ShapleySummary).unwrap();
        let SectionContent::Table(st) = &summary.content else { panic!() };
        assert_eq!(st.rows[0][0], "Outdoor temperature (°C)", "{st:?}");
        let pd = boosted.sections.iter().find(|x| x.kind == SectionKind::PartialDependence(0)).unwrap();
        let SectionContent::Plot(spec) = &pd.content else { panic!() };
        let line = spec.line.as_ref().unwrap();
        assert!(line[0][1] > line[line.len() / 2][1] + 10.0, "{line:?}");
        let neural = run_report(&s.reports[1], &s.table, &rows).unwrap();
        let summary = neural.sections.iter().find(|x| x.kind == SectionKind::ShapleySummary).unwrap();
        assert!(summary.title.contains("exact interventional"), "{}", summary.title);
    }
}

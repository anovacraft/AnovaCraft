//! Regression models for responses an ordinary linear or generalized linear
//! model describes poorly, bound to a dataset:
//!
//! * counts with more variation than Poisson — negative binomial regression
//!   ([`stat_discrete::negative_binomial`]);
//! * counts with extra zeros — zero-inflated and hurdle Poisson or negative
//!   binomial models ([`stat_discrete::zero_inflated`]);
//! * rates and proportions strictly between 0 and 1 — beta regression
//!   ([`stat_discrete::beta_regression`]);
//! * non-negative amounts with exact zeros — Tweedie regression
//!   ([`stat_discrete::tweedie`]);
//! * two-valued responses with few events or separation — Firth's
//!   bias-reduced logistic regression ([`stat_discrete::firth`]);
//! * conditional quantiles — linear quantile regression
//!   ([`stat_linear::quantile`]);
//! * responses with outliers — robust M-estimation with Huber or bisquare
//!   weights ([`stat_linear::robust`]).
//!
//! Predictors and effects are coded as in the linear model. Each effect is
//! tested by refitting without it (likelihood ratio; penalized likelihood
//! ratio for Firth's model; `F` from the deviance for Tweedie), or by a Wald
//! test from the coefficients' covariance for quantile and robust fits,
//! which have no likelihood.

use crate::ProfilerOptions;
use crate::format::{format_number, format_p_value};
use crate::model_data::ModelData;
use crate::project::{SavedReport, invalid, s};
use crate::report::{PlotSpec, ReportSection, RowPoint, SectionContent, SectionKind, TextTable};
use crate::report_columns::{ReportColumn, prediction_formula_column};
use stat_core::distributions::{ChiSquared, ContinuousDistribution, FisherSnedecor};
use stat_core::special::ln_gamma;
use stat_core::{Matrix, Result};
use stat_data::{DataTable, JsonValue, RowStateManager};
use stat_discrete::{
    BetaRegressionFit, BetaRegressionOptions, CountDistribution, Family, FirthFit, FirthOptions, GlmOptions, Link,
    ModelCoefficient, NegativeBinomialFit, NegativeBinomialOptions, TweedieFit, TweedieOptions, ZeroCountFit,
    ZeroCountOptions, ZeroModel, compress_unit_interval, firth_lr_test, fit_beta_regression, fit_firth_logistic,
    fit_glm, fit_negative_binomial, fit_tweedie, fit_zero_count_model,
};
use stat_linear::{
    ModelDesign, QuantileFit, QuantileRegressionOptions, RegressionCoefficient, RobustFit, RobustLoss,
    RobustRegressionOptions, TermValue, fit_quantile_regression, fit_robust_regression,
};

const DIGITS: usize = 6;
const CURVE_POINTS: usize = 80;

/// The regression model a request fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegressionModel {
    /// Negative binomial regression (log link).
    NegativeBinomial,
    /// Zero-inflated Poisson.
    ZeroInflatedPoisson,
    /// Zero-inflated negative binomial.
    ZeroInflatedNegativeBinomial,
    /// Hurdle Poisson.
    HurdlePoisson,
    /// Hurdle negative binomial.
    HurdleNegativeBinomial,
    /// Beta regression.
    Beta,
    /// Tweedie (compound Poisson–gamma) regression.
    Tweedie,
    /// Firth's bias-reduced logistic regression.
    FirthLogistic,
    /// Linear quantile regression.
    Quantile,
    /// Robust regression with Huber's ψ.
    RobustHuber,
    /// Robust regression with Tukey's bisquare ψ.
    RobustBisquare,
}

impl RegressionModel {
    /// Every model, in menu order.
    pub const ALL: [Self; 11] = [
        Self::NegativeBinomial,
        Self::ZeroInflatedPoisson,
        Self::ZeroInflatedNegativeBinomial,
        Self::HurdlePoisson,
        Self::HurdleNegativeBinomial,
        Self::Beta,
        Self::Tweedie,
        Self::FirthLogistic,
        Self::Quantile,
        Self::RobustHuber,
        Self::RobustBisquare,
    ];

    /// The `model` name in project files and scripts.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::NegativeBinomial => "negative-binomial",
            Self::ZeroInflatedPoisson => "zero-inflated-poisson",
            Self::ZeroInflatedNegativeBinomial => "zero-inflated-negative-binomial",
            Self::HurdlePoisson => "hurdle-poisson",
            Self::HurdleNegativeBinomial => "hurdle-negative-binomial",
            Self::Beta => "beta",
            Self::Tweedie => "tweedie",
            Self::FirthLogistic => "firth-logistic",
            Self::Quantile => "quantile",
            Self::RobustHuber => "robust-huber",
            Self::RobustBisquare => "robust-bisquare",
        }
    }

    /// The model named `key`.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.key() == key)
    }

    /// Display name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::NegativeBinomial => "Negative binomial regression",
            Self::ZeroInflatedPoisson => "Zero-inflated Poisson regression",
            Self::ZeroInflatedNegativeBinomial => "Zero-inflated negative binomial regression",
            Self::HurdlePoisson => "Hurdle Poisson regression",
            Self::HurdleNegativeBinomial => "Hurdle negative binomial regression",
            Self::Beta => "Beta regression",
            Self::Tweedie => "Tweedie regression",
            Self::FirthLogistic => "Firth logistic regression",
            Self::Quantile => "Quantile regression",
            Self::RobustHuber => "Robust regression (Huber)",
            Self::RobustBisquare => "Robust regression (bisquare)",
        }
    }

    /// One line on when to use the model.
    #[must_use]
    pub fn hint(self) -> &'static str {
        match self {
            Self::NegativeBinomial => "Counts whose variance exceeds their mean (overdispersion)",
            Self::ZeroInflatedPoisson | Self::ZeroInflatedNegativeBinomial => {
                "Counts with extra zeros from a separate source (some units can never have an event)"
            }
            Self::HurdlePoisson | Self::HurdleNegativeBinomial => {
                "Counts where one process decides zero or not and another how many beyond zero"
            }
            Self::Beta => "Rates and proportions between 0 and 1 (not counts out of a total)",
            Self::Tweedie => "Non-negative amounts with exact zeros, such as claim costs or rainfall",
            Self::FirthLogistic => "Yes/no responses with few events or perfect separation",
            Self::Quantile => "How predictors shift the median or other quantiles, not only the mean",
            Self::RobustHuber | Self::RobustBisquare => "A linear model that resists outlying responses",
        }
    }

    /// `true` for the zero-inflated and hurdle models.
    #[must_use]
    pub fn has_zero_part(self) -> bool {
        self.zero_parts().is_some()
    }

    fn zero_parts(self) -> Option<(ZeroModel, CountDistribution)> {
        match self {
            Self::ZeroInflatedPoisson => Some((ZeroModel::Inflated, CountDistribution::Poisson)),
            Self::ZeroInflatedNegativeBinomial => Some((ZeroModel::Inflated, CountDistribution::NegativeBinomial)),
            Self::HurdlePoisson => Some((ZeroModel::Hurdle, CountDistribution::Poisson)),
            Self::HurdleNegativeBinomial => Some((ZeroModel::Hurdle, CountDistribution::NegativeBinomial)),
            _ => None,
        }
    }

    /// `true` for models of counts.
    #[must_use]
    pub fn is_count(self) -> bool {
        self == Self::NegativeBinomial || self.has_zero_part()
    }

    /// `true` when the response is any two-valued column.
    #[must_use]
    pub fn binary_response(self) -> bool {
        self == Self::FirthLogistic
    }
}

/// Columns, effects and settings of a [`RegressionModelAnalysis`].
#[derive(Debug, Clone, PartialEq)]
pub struct RegressionModelRequest {
    /// The model.
    pub model: RegressionModel,
    /// Response column.
    pub response: usize,
    /// Predictor columns (at least one).
    pub predictors: Vec<usize>,
    /// Effects as `(position in predictors, power)` products; empty means
    /// main effects.
    pub effects: Vec<Vec<(usize, u8)>>,
    /// Zero-inflated and hurdle models: the zero part's predictors (positions
    /// in `predictors`, main effects); `None` uses every predictor.
    pub zero_predictors: Option<Vec<usize>>,
    /// Beta regression: predictors of the precision (positions in
    /// `predictors`, main effects); empty for a constant precision.
    pub precision_predictors: Vec<usize>,
    /// Firth logistic: the response value modelled as the event (`None`: the
    /// second of its two values in natural order).
    pub event: Option<String>,
    /// Beta regression: link for the mean (`None`: logit).
    pub link: Option<Link>,
    /// Tweedie: variance power in (1, 2) (`None`: estimated).
    pub power: Option<f64>,
    /// Quantile regression: the quantiles fitted (empty: the median).
    pub quantiles: Vec<f64>,
    /// Robust regression: the tuning constant (`None`: 1.345 for Huber,
    /// 4.685 for bisquare).
    pub tuning: Option<f64>,
    /// Confidence level of the intervals.
    pub confidence_level: f64,
}

impl RegressionModelRequest {
    /// A main-effects `model` of `response` on `predictors` with default settings.
    #[must_use]
    pub fn new(model: RegressionModel, response: usize, predictors: Vec<usize>) -> Self {
        Self {
            model,
            response,
            predictors,
            effects: Vec::new(),
            zero_predictors: None,
            precision_predictors: Vec::new(),
            event: None,
            link: None,
            power: Some(1.5),
            quantiles: vec![0.5],
            tuning: None,
            confidence_level: 0.95,
        }
    }

    /// Every column the model uses.
    #[must_use]
    pub fn columns(&self) -> Vec<usize> {
        std::iter::once(self.response).chain(self.predictors.iter().copied()).collect()
    }

    /// Pass every column index through `f`.
    pub fn map_columns(&mut self, f: &impl Fn(usize) -> usize) {
        self.response = f(self.response);
        self.predictors.iter_mut().for_each(|c| *c = f(*c));
    }

    /// The effects to fit: the listed ones, or every main effect.
    #[must_use]
    pub fn effective_effects(&self) -> Vec<Vec<(usize, u8)>> {
        if self.effects.is_empty() { stat_linear::main_effects(self.predictors.len()) } else { self.effects.clone() }
    }

    /// The quantiles fitted.
    #[must_use]
    pub fn effective_quantiles(&self) -> Vec<f64> {
        if self.quantiles.is_empty() { vec![0.5] } else { self.quantiles.clone() }
    }

    fn loss(&self) -> RobustLoss {
        match (self.model, self.tuning) {
            (RegressionModel::RobustBisquare, Some(c)) => RobustLoss::Bisquare(c),
            (RegressionModel::RobustBisquare, None) => RobustLoss::BISQUARE,
            (_, Some(k)) => RobustLoss::Huber(k),
            (_, None) => RobustLoss::HUBER,
        }
    }
}

#[derive(Debug, Clone)]
enum Fit {
    NegativeBinomial(NegativeBinomialFit),
    Zero(ZeroCountFit),
    Beta(BetaRegressionFit),
    Tweedie(TweedieFit),
    Firth(FirthFit),
    Quantile(Vec<QuantileFit>),
    Robust(RobustFit),
}

impl Fit {
    fn log_likelihood(&self) -> Option<f64> {
        match self {
            Self::NegativeBinomial(f) => Some(f.log_likelihood),
            Self::Zero(f) => Some(f.log_likelihood),
            Self::Beta(f) => Some(f.log_likelihood),
            Self::Tweedie(f) => Some(f.log_likelihood),
            Self::Firth(f) => Some(f.penalized_log_likelihood),
            Self::Quantile(_) | Self::Robust(_) => None,
        }
    }

    fn fitted(&self) -> &[f64] {
        match self {
            Self::NegativeBinomial(f) => &f.fitted,
            Self::Zero(f) => &f.fitted,
            Self::Beta(f) => &f.fitted,
            Self::Tweedie(f) => &f.fitted,
            Self::Firth(f) => &f.fitted,
            Self::Quantile(f) => &f[0].fitted,
            Self::Robust(f) => &f.fitted,
        }
    }
}

/// One row of an estimates table.
struct Row {
    name: String,
    estimate: f64,
    std_error: f64,
    statistic: f64,
    p_value: f64,
    interval: (f64, f64),
}

impl From<&ModelCoefficient> for Row {
    fn from(c: &ModelCoefficient) -> Self {
        Self {
            name: c.name.clone(),
            estimate: c.estimate,
            std_error: c.std_error,
            statistic: c.statistic,
            p_value: c.p_value,
            interval: c.interval,
        }
    }
}

impl From<&RegressionCoefficient> for Row {
    fn from(c: &RegressionCoefficient) -> Self {
        Self {
            name: c.name.clone(),
            estimate: c.estimate,
            std_error: c.std_error,
            statistic: c.t,
            p_value: c.p_value,
            interval: c.interval,
        }
    }
}

/// A test of one effect.
#[derive(Debug, Clone)]
struct TermTest {
    name: String,
    df: usize,
    statistic: f64,
    p_value: f64,
}

/// A fitted regression model and what its report needs.
#[derive(Debug, Clone)]
pub struct RegressionModelAnalysis {
    request: RegressionModelRequest,
    data: ModelData,
    design: ModelDesign,
    /// Design of the zero or precision part (`None`: intercept only).
    second: Option<ModelDesign>,
    x: Matrix,
    z: Matrix,
    y: Vec<f64>,
    fit: Fit,
    term_tests: Vec<TermTest>,
    /// The kind of test behind `term_tests`.
    test_label: &'static str,
    /// Simpler models for comparison: (name, ℓ, parameters).
    comparisons: Vec<(String, f64, usize)>,
    /// Beta regression responses compressed into (0, 1).
    compressed: bool,
    profile_name: String,
}

fn keep_columns(x: &Matrix, drop: &[usize]) -> Result<Matrix> {
    let cols: Vec<&[f64]> = (0..x.ncols()).filter(|j| !drop.contains(j)).map(|j| x.col(j)).collect();
    if cols.is_empty() { Ok(Matrix::zeros(x.nrows(), 0)) } else { Matrix::from_columns(&cols) }
}

fn chi_square_p(chi: f64, df: usize) -> f64 {
    ChiSquared::new(df as f64).and_then(|c| c.sf(chi.max(0.0))).unwrap_or(f64::NAN)
}

/// Wald test that the coefficients at `columns` (0 = intercept) are zero:
/// `F = bᵀV⁻¹b / q` on `(q, df)`.
fn wald_f(beta: &[f64], cov: &[Vec<f64>], columns: &[usize], df: usize) -> (f64, f64) {
    let q = columns.len();
    let b: Vec<f64> = columns.iter().map(|&j| beta[j]).collect();
    let v: Vec<Vec<f64>> = columns.iter().map(|&a| columns.iter().map(|&c| cov[a][c]).collect()).collect();
    let Some(inv) = invert_small(&v) else { return (f64::NAN, f64::NAN) };
    let chi: f64 = (0..q).map(|a| (0..q).map(|c| b[a] * inv[a][c] * b[c]).sum::<f64>()).sum();
    let f = chi / q as f64;
    let p = FisherSnedecor::new(q as f64, df as f64).and_then(|d| d.sf(f.max(0.0))).unwrap_or(f64::NAN);
    (f, p)
}

fn invert_small(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let p = a.len();
    let mut m: Vec<Vec<f64>> = a
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut row = r.clone();
            row.extend((0..p).map(|j| if i == j { 1.0 } else { 0.0 }));
            row
        })
        .collect();
    for c in 0..p {
        let piv = (c..p).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[piv][c].abs() < 1e-300 {
            return None;
        }
        m.swap(c, piv);
        let d = m[c][c];
        for v in &mut m[c] {
            *v /= d;
        }
        for r in 0..p {
            if r != c {
                let f = m[r][c];
                for k in 0..2 * p {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    Some(m.into_iter().map(|r| r[p..].to_vec()).collect())
}

fn ln_negative_binomial(y: f64, mu: f64, theta: f64) -> f64 {
    ln_gamma(theta + y) - ln_gamma(theta) - ln_gamma(y + 1.0)
        + theta * (theta / (theta + mu)).ln()
        + y * (mu / (theta + mu)).ln()
}

impl RegressionModelAnalysis {
    /// Fit the model to the complete, included rows.
    ///
    /// # Errors
    /// No predictors, a response unsuited to the model (negative or
    /// fractional counts, values outside (0, 1) for beta regression, not two
    /// values for Firth's model), invalid effects or part predictors, or
    /// errors from the fit.
    pub fn run(table: &DataTable, states: &RowStateManager, request: &RegressionModelRequest) -> Result<Self> {
        let model = request.model;
        if request.predictors.is_empty() {
            return Err(invalid("choose at least one predictor"));
        }
        let data = if model.binary_response() {
            ModelData::gather_binary(table, states, request.response, &request.predictors, request.event.as_deref())?
        } else {
            ModelData::gather(table, states, request.response, &request.predictors, false)?
        };
        let (design, x, mut y) = data.design_with(&request.effective_effects(), &[])?;
        // The second part's design: zero part or precision.
        let second_positions: Vec<usize> = if model.has_zero_part() {
            request.zero_predictors.clone().unwrap_or_else(|| (0..request.predictors.len()).collect())
        } else if model == RegressionModel::Beta {
            request.precision_predictors.clone()
        } else {
            Vec::new()
        };
        if second_positions.iter().any(|&p| p >= request.predictors.len()) {
            return Err(invalid("a zero-part or precision predictor is not among the model's predictors"));
        }
        let (second, z) = if second_positions.is_empty() {
            (None, Matrix::zeros(y.len(), 0))
        } else {
            let effects: Vec<Vec<(usize, u8)>> = second_positions.iter().map(|&p| vec![(p, 1)]).collect();
            let (d, z, _) = data.design_with(&effects, &[])?;
            (Some(d), z)
        };
        let mut compressed = false;
        if model == RegressionModel::Beta && y.iter().any(|&v| v == 0.0 || v == 1.0) {
            if y.iter().any(|&v| !(0.0..=1.0).contains(&v)) {
                return Err(invalid("a beta regression response must lie between 0 and 1"));
            }
            y = compress_unit_interval(&y);
            compressed = true;
        }
        let x_names = design.column_names().to_vec();
        let z_names = second.as_ref().map(|d| d.column_names().to_vec()).unwrap_or_default();
        let fit = fit_model(request, &x, &z, &y, &x_names, &z_names)?;
        let mut out = Self {
            request: request.clone(),
            data,
            design,
            second,
            x,
            z,
            y,
            fit,
            term_tests: Vec::new(),
            test_label: "",
            comparisons: Vec::new(),
            compressed,
            profile_name: String::new(),
        };
        out.test_terms(&x_names, &z_names)?;
        out.compare_simpler()?;
        out.profile_name = out.mean_name();
        Ok(out)
    }

    fn test_terms(&mut self, x_names: &[String], z_names: &[String]) -> Result<()> {
        let request = &self.request;
        let model = request.model;
        let effects: Vec<(String, Vec<usize>)> =
            self.design.effects().iter().map(|e| (e.name.clone(), e.columns.clone().collect())).collect();
        let mut tests = Vec::new();
        match &self.fit {
            Fit::Quantile(fits) => {
                self.test_label = "Wald F tests";
                for f in fits {
                    let beta: Vec<f64> = f.coefficients.iter().map(|c| c.estimate).collect();
                    for (name, cols) in &effects {
                        let shifted: Vec<usize> = cols.iter().map(|c| c + 1).collect();
                        let (stat, p) = wald_f(&beta, &f.covariance, &shifted, f.df_residual);
                        let name = if fits.len() > 1 {
                            format!("{name} (τ = {})", format_number(f.tau, 4))
                        } else {
                            name.clone()
                        };
                        tests.push(TermTest { name, df: cols.len(), statistic: stat, p_value: p });
                    }
                }
            }
            Fit::Robust(f) => {
                self.test_label = "Wald F tests";
                let beta: Vec<f64> = f.coefficients.iter().map(|c| c.estimate).collect();
                for (name, cols) in &effects {
                    let shifted: Vec<usize> = cols.iter().map(|c| c + 1).collect();
                    let (stat, p) = wald_f(&beta, &f.covariance, &shifted, f.df_residual);
                    tests.push(TermTest { name: name.clone(), df: cols.len(), statistic: stat, p_value: p });
                }
            }
            Fit::Firth(_) => {
                self.test_label = "penalized likelihood-ratio tests";
                for (name, cols) in &effects {
                    let shifted: Vec<usize> = cols.iter().map(|c| c + 1).collect();
                    let (chi, df, p) = firth_lr_test(&self.x, &self.y, &shifted)?;
                    tests.push(TermTest { name: name.clone(), df, statistic: chi, p_value: p });
                }
            }
            Fit::Tweedie(f) => {
                self.test_label = "F tests from the deviance";
                for (name, cols) in &effects {
                    let reduced = keep_columns(&self.x, cols)?;
                    let opts = TweedieOptions { power: Some(f.power), ..Default::default() };
                    let r = fit_tweedie(&reduced, &self.y, &opts)?;
                    let fstat = ((r.deviance - f.deviance) / cols.len() as f64 / f.dispersion).max(0.0);
                    let p = FisherSnedecor::new(cols.len() as f64, f.df_residual as f64)
                        .and_then(|d| d.sf(fstat))
                        .unwrap_or(f64::NAN);
                    tests.push(TermTest { name: name.clone(), df: cols.len(), statistic: fstat, p_value: p });
                }
            }
            fit => {
                self.test_label = "likelihood-ratio tests";
                let ll = fit.log_likelihood().unwrap_or(f64::NAN);
                let prefix = |part: &str| if model.has_zero_part() { format!("{part}: ") } else { String::new() };
                for (name, cols) in &effects {
                    let reduced = keep_columns(&self.x, cols)?;
                    let names: Vec<String> =
                        x_names.iter().enumerate().filter(|(j, _)| !cols.contains(j)).map(|(_, s)| s.clone()).collect();
                    let r = fit_model(request, &reduced, &self.z, &self.y, &names, z_names)?;
                    let chi = (2.0 * (ll - r.log_likelihood().unwrap_or(f64::NAN))).max(0.0);
                    tests.push(TermTest {
                        name: format!("{}{name}", prefix("Count")),
                        df: cols.len(),
                        statistic: chi,
                        p_value: chi_square_p(chi, cols.len()),
                    });
                }
                if let Some(second) = &self.second {
                    let part = if model.has_zero_part() { "Zero" } else { "Precision" };
                    for e in second.effects() {
                        let cols: Vec<usize> = e.columns.clone().collect();
                        let reduced = keep_columns(&self.z, &cols)?;
                        let names: Vec<String> = z_names
                            .iter()
                            .enumerate()
                            .filter(|(j, _)| !cols.contains(j))
                            .map(|(_, s)| s.clone())
                            .collect();
                        let r = fit_model(request, &self.x, &reduced, &self.y, x_names, &names)?;
                        let chi = (2.0 * (ll - r.log_likelihood().unwrap_or(f64::NAN))).max(0.0);
                        tests.push(TermTest {
                            name: format!("{part}: {}", e.name),
                            df: cols.len(),
                            statistic: chi,
                            p_value: chi_square_p(chi, cols.len()),
                        });
                    }
                }
            }
        }
        self.term_tests = tests;
        Ok(())
    }

    /// For count models: Poisson and negative binomial fits of the same
    /// count part, compared by AIC and BIC.
    fn compare_simpler(&mut self) -> Result<()> {
        if !self.request.model.is_count() {
            return Ok(());
        }
        let x_names = self.design.column_names().to_vec();
        let p = self.x.ncols() + 1;
        let mut out = Vec::new();
        if let Ok(pois) =
            fit_glm(&self.x, &self.y, &GlmOptions { names: x_names.clone(), ..GlmOptions::new(Family::Poisson) })
        {
            let ll: f64 = self.y.iter().zip(&pois.fitted).map(|(&y, &m)| y * m.ln() - m - ln_gamma(y + 1.0)).sum();
            out.push(("Poisson regression".to_owned(), ll, p));
        }
        if self.request.model != RegressionModel::NegativeBinomial
            && let Ok(nb) = fit_negative_binomial(
                &self.x,
                &self.y,
                &NegativeBinomialOptions {
                    names: x_names,
                    confidence_level: self.request.confidence_level,
                    ..Default::default()
                },
            )
        {
            out.push(("Negative binomial regression".to_owned(), nb.log_likelihood, p + 1));
        }
        self.comparisons = out;
        Ok(())
    }

    /// Name of the predicted quantity.
    #[must_use]
    pub fn mean_name(&self) -> String {
        match (&self.data.binary, self.request.model) {
            (Some(b), _) => format!("P({} = {})", self.data.response_name, b.event),
            (None, RegressionModel::Quantile) => {
                let q = self.request.effective_quantiles()[0];
                format!("Quantile {} of {}", format_number(q, 4), self.data.response_name)
            }
            (None, _) => self.data.response_name.clone(),
        }
    }

    /// Report title.
    #[must_use]
    pub fn title(&self) -> String {
        let effects: Vec<&str> = self.design.effects().iter().map(|e| e.name.as_str()).collect();
        let response = match &self.data.binary {
            Some(b) => format!("P({} = {})", self.data.response_name, b.event),
            None => self.data.response_name.clone(),
        };
        let mut title = format!("{}: {response} ~ {}", self.request.model.label(), effects.join(" + "));
        if let Some(second) = &self.second {
            let names: Vec<&str> = second.effects().iter().map(|e| e.name.as_str()).collect();
            title += &format!(" | {}", names.join(" + "));
        } else if self.request.model.has_zero_part() {
            title += " | 1";
        }
        title
    }

    /// Report sections.
    #[must_use]
    pub fn sections(&self) -> Vec<ReportSection> {
        let mut out = vec![self.summary()];
        out.extend(
            crate::report::EffectPareto::new(
                self.term_tests.iter().map(|t| (t.name.clone(), t.p_value)),
                self.test_label,
            )
            .section(),
        );
        if !self.request.effects.is_empty() {
            out.extend(crate::report::hierarchy_note(&self.data.predictor_names, &self.request.effects));
        }
        out.extend(self.estimates());
        out.push(self.term_table());
        out.extend(self.extras());
        out.push(self.fitted_plot());
        out.extend(self.residual_plot());
        out.push(crate::report::prediction_formula_section(self.prediction_formula()));
        out
    }

    fn reference_note(&self, design: &ModelDesign) -> String {
        crate::linear_analysis::coding_note(design)
    }

    fn summary(&self) -> ReportSection {
        let request = &self.request;
        let mut t = TextTable::new(["Statistic", "Value"]);
        let mut row = |a: &str, b: String| t.push([a.to_owned(), b]);
        row("Model", request.model.label().to_owned());
        if let Some(b) = &self.data.binary {
            row("Event modelled", format!("{} = {} (versus {})", self.data.response_name, b.event, b.other));
        }
        row("Observations used", self.y.len().to_string());
        if self.data.n_excluded > 0 {
            row("Rows excluded", self.data.n_excluded.to_string());
        }
        if self.data.n_missing > 0 {
            row("Rows with missing values", self.data.n_missing.to_string());
        }
        let n = self.y.len() as f64;
        let info = |ll: f64, k: usize| (-2.0 * ll + 2.0 * k as f64, -2.0 * ll + n.ln() * k as f64);
        match &self.fit {
            Fit::NegativeBinomial(f) => {
                row("Log-likelihood", format_number(f.log_likelihood, DIGITS));
                let k = f.coefficients.len() + 1;
                let (aic, bic) = info(f.log_likelihood, k);
                row("AIC", format_number(aic, DIGITS));
                row("BIC", format_number(bic, DIGITS));
                row("Residual deviance", format!("{} on {} df", format_number(f.deviance, DIGITS), f.df_residual));
                row(
                    "Shape θ (Var = μ + μ²/θ)",
                    format!("{} (SE {})", format_number(f.theta, DIGITS), format_number(f.theta_std_error, 4)),
                );
                if let Some((_, ll_p, _)) = self.comparisons.iter().find(|c| c.0 == "Poisson regression") {
                    // θ = ∞ is on the boundary: half the χ²₁ tail.
                    let chi = (2.0 * (f.log_likelihood - ll_p)).max(0.0);
                    row(
                        "Overdispersion test (against Poisson)",
                        format!(
                            "χ² = {}, p = {}",
                            format_number(chi, DIGITS),
                            format_p_value(0.5 * chi_square_p(chi, 1))
                        ),
                    );
                }
                for w in &f.warnings {
                    row("Note", w.clone());
                }
            }
            Fit::Zero(f) => {
                row("Log-likelihood", format_number(f.log_likelihood, DIGITS));
                row("AIC", format_number(f.aic, DIGITS));
                row("BIC", format_number(f.bic, DIGITS));
                if let Some((theta, se, _)) = f.theta {
                    row(
                        "Shape θ (Var = μ + μ²/θ)",
                        format!("{} (SE {})", format_number(theta, DIGITS), format_number(se, 4)),
                    );
                    if theta > 1e5 {
                        row(
                            "Note",
                            "θ is very large: the counts show no overdispersion; the Poisson form fits as well".into(),
                        );
                    }
                }
                row("Zeros observed / expected", format!("{} / {}", f.zeros.0, format_number(f.zeros.1, 5)));
                row(
                    "Zero part models",
                    match f.zero_model {
                        ZeroModel::Inflated => "log-odds of a structural (always) zero".to_owned(),
                        ZeroModel::Hurdle => "log-odds of a count above zero".to_owned(),
                    },
                );
            }
            Fit::Beta(f) => {
                row("Mean link", f.link.label().to_owned());
                row("Log-likelihood", format_number(f.log_likelihood, DIGITS));
                row("AIC", format_number(f.aic, DIGITS));
                row("BIC", format_number(f.bic, DIGITS));
                row("Pseudo-R² (squared correlation of η and g(y))", format_number(f.pseudo_r2, 4));
                if f.constant_precision {
                    row("Precision φ (Var = μ(1 − μ)/(1 + φ))", format_number(f.precision[0].estimate, DIGITS));
                }
                if self.compressed {
                    row(
                        "Note",
                        "Responses of 0 or 1 were moved inside (0, 1) by (y(n − 1) + ½)/n (Smithson & Verkuilen 2006)"
                            .to_owned(),
                    );
                }
            }
            Fit::Tweedie(f) => {
                row(
                    "Variance power p (Var = φμᵖ)",
                    if f.power_estimated {
                        format!("{} (estimated by profile likelihood)", format_number(f.power, 5))
                    } else {
                        format_number(f.power, 5)
                    },
                );
                row("Dispersion φ (Pearson)", format_number(f.dispersion, DIGITS));
                row("Dispersion φ (maximum likelihood)", format_number(f.dispersion_ml, DIGITS));
                row("Residual deviance", format!("{} on {} df", format_number(f.deviance, DIGITS), f.df_residual));
                row("Null deviance", format!("{} on {} df", format_number(f.null_deviance, DIGITS), self.y.len() - 1));
                row("Log-likelihood", format_number(f.log_likelihood, DIGITS));
                row("AIC", format_number(f.aic, DIGITS));
                row("BIC", format_number(f.bic, DIGITS));
            }
            Fit::Firth(f) => {
                row("Penalized log-likelihood", format_number(f.penalized_log_likelihood, DIGITS));
                row("Log-likelihood (unpenalized)", format_number(f.log_likelihood, DIGITS));
                let (chi, df, p) = f.whole_model;
                row(
                    "Whole-model test (penalized likelihood ratio)",
                    format!("χ² = {} on {df} df, p = {}", format_number(chi, DIGITS), format_p_value(p)),
                );
                row("Intervals", if f.profile_intervals { "profile penalized likelihood" } else { "Wald" }.to_owned());
            }
            Fit::Quantile(fits) => {
                for f in fits {
                    row(
                        &format!("τ = {}", format_number(f.tau, 4)),
                        format!("Σρ = {}, R¹ = {}", format_number(f.objective, DIGITS), format_number(f.pseudo_r1, 4)),
                    );
                    for w in &f.warnings {
                        row("Note", w.clone());
                    }
                }
                row("Standard errors", "Hendricks–Koenker sandwich, Hall–Sheather bandwidth".to_owned());
            }
            Fit::Robust(f) => {
                row("ψ function", f.loss.label());
                row("Residual scale s (MAD)", format_number(f.scale, DIGITS));
                let down = f.weights.iter().filter(|&&w| w < 1.0).count();
                let zero = f.weights.iter().filter(|&&w| w == 0.0).count();
                row("Rows down-weighted (weight < 1)", down.to_string());
                if matches!(f.loss, RobustLoss::Bisquare(_)) {
                    row("Rows rejected (weight 0)", zero.to_string());
                }
                row("Iterations", f.iterations.to_string());
            }
        }
        ReportSection {
            kind: SectionKind::ModelSummary,
            title: "Model Summary".to_owned(),
            content: SectionContent::Table(t),
        }
    }

    fn coefficient_table(
        &self,
        title: String,
        rows: &[Row],
        stat: &str,
        ratio: Option<&str>,
        index: usize,
    ) -> ReportSection {
        let level = format_number(100.0 * self.request.confidence_level, 4);
        let mut heads: Vec<String> =
            vec!["Term".into(), "Estimate".into(), "Std Error".into(), stat.into(), "p-value".into()];
        heads.push(format!("Lower {level}%"));
        heads.push(format!("Upper {level}%"));
        if let Some(r) = ratio {
            heads.push(r.to_owned());
            heads.push(format!("{r} lower {level}%"));
            heads.push(format!("{r} upper {level}%"));
        }
        let mut t = TextTable::new(heads);
        for r in rows {
            let mut cells = vec![
                self.design.column_label(&r.name).to_owned(),
                format_number(r.estimate, DIGITS),
                format_number(r.std_error, DIGITS),
                format_number(r.statistic, 4),
                format_p_value(r.p_value),
                format_number(r.interval.0, DIGITS),
                format_number(r.interval.1, DIGITS),
            ];
            if ratio.is_some() {
                if r.name == "Intercept" || r.name.starts_with('(') {
                    cells.extend([String::new(), String::new(), String::new()]);
                } else {
                    cells.push(format_number(r.estimate.exp(), DIGITS));
                    cells.push(format_number(r.interval.0.exp(), DIGITS));
                    cells.push(format_number(r.interval.1.exp(), DIGITS));
                }
            }
            t.push(cells);
        }
        ReportSection { kind: SectionKind::ModelPartEstimates(index), title, content: SectionContent::Table(t) }
    }

    fn estimates(&self) -> Vec<ReportSection> {
        let main_note = self.reference_note(&self.design);
        let second_note = self.second.as_ref().map(|d| self.reference_note(d)).unwrap_or_default();
        match &self.fit {
            Fit::NegativeBinomial(f) => {
                let rows: Vec<Row> = f
                    .coefficients
                    .iter()
                    .map(|c| Row {
                        name: c.name.clone(),
                        estimate: c.estimate,
                        std_error: c.std_error,
                        statistic: c.z,
                        p_value: c.p_value,
                        interval: c.interval,
                    })
                    .collect();
                vec![self.coefficient_table(
                    format!("Parameter Estimates (log link, Wald tests){main_note}"),
                    &rows,
                    "z",
                    Some("Rate ratio"),
                    0,
                )]
            }
            Fit::Zero(f) => {
                let count: Vec<Row> = f.count.iter().map(Row::from).collect();
                let zero: Vec<Row> = f.zero.iter().map(Row::from).collect();
                let zero_title = match f.zero_model {
                    ZeroModel::Inflated => "Zero Part: Structural Zeros (logit link)",
                    ZeroModel::Hurdle => "Zero Part: Count Above Zero (logit link)",
                };
                vec![
                    self.coefficient_table(
                        format!("Count Part ({}, log link){main_note}", f.distribution.label()),
                        &count,
                        "z",
                        Some("Rate ratio"),
                        0,
                    ),
                    self.coefficient_table(format!("{zero_title}{second_note}"), &zero, "z", Some("Odds ratio"), 1),
                ]
            }
            Fit::Beta(f) => {
                let mean: Vec<Row> = f.mean.iter().map(Row::from).collect();
                let precision: Vec<Row> = f.precision.iter().map(Row::from).collect();
                let ratio = (f.link == Link::Logit).then_some("Odds ratio");
                vec![
                    self.coefficient_table(
                        format!("Mean Model ({} link){main_note}", f.link.label()),
                        &mean,
                        "z",
                        ratio,
                        0,
                    ),
                    self.coefficient_table(
                        if f.constant_precision {
                            "Precision φ".to_owned()
                        } else {
                            format!("Precision Model (log link){second_note}")
                        },
                        &precision,
                        "z",
                        None,
                        1,
                    ),
                ]
            }
            Fit::Tweedie(f) => {
                let rows: Vec<Row> = f.coefficients.iter().map(Row::from).collect();
                vec![self.coefficient_table(
                    format!("Parameter Estimates (log link){main_note}"),
                    &rows,
                    "t",
                    Some("Mean ratio"),
                    0,
                )]
            }
            Fit::Firth(f) => {
                let rows: Vec<Row> = f.coefficients.iter().map(Row::from).collect();
                vec![self.coefficient_table(
                    format!("Parameter Estimates (penalized likelihood-ratio tests){main_note}"),
                    &rows,
                    "χ²",
                    Some("Odds ratio"),
                    0,
                )]
            }
            Fit::Quantile(fits) => fits
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let rows: Vec<Row> = f.coefficients.iter().map(Row::from).collect();
                    self.coefficient_table(
                        format!("Parameter Estimates, τ = {}{main_note}", format_number(f.tau, 4)),
                        &rows,
                        "t",
                        None,
                        i,
                    )
                })
                .collect(),
            Fit::Robust(f) => {
                let rows: Vec<Row> = f.coefficients.iter().map(Row::from).collect();
                vec![self.coefficient_table(format!("Parameter Estimates{main_note}"), &rows, "t", None, 0)]
            }
        }
    }

    fn term_table(&self) -> ReportSection {
        let stat = match &self.fit {
            Fit::Quantile(_) | Fit::Robust(_) | Fit::Tweedie(_) => "F",
            _ => "χ²",
        };
        let mut t = TextTable::new(["Term", "DF", stat, "p-value"]);
        for test in &self.term_tests {
            t.push([
                test.name.clone(),
                test.df.to_string(),
                format_number(test.statistic, DIGITS),
                format_p_value(test.p_value),
            ]);
        }
        let title = match &self.fit {
            Fit::Quantile(_) | Fit::Robust(_) => "Effect Tests (Wald F)",
            Fit::Tweedie(_) => "Effect Tests (F from the deviance, each term removed)",
            Fit::Firth(_) => "Effect Tests (penalized likelihood ratio, each term removed)",
            _ => "Likelihood-Ratio Tests (each term removed)",
        };
        ReportSection {
            kind: SectionKind::LikelihoodRatioTests,
            title: title.to_owned(),
            content: SectionContent::Table(t),
        }
    }

    fn extras(&self) -> Vec<ReportSection> {
        let mut out = Vec::new();
        match &self.fit {
            Fit::NegativeBinomial(_) | Fit::Zero(_) => {
                out.push(self.count_frequencies());
                if !self.comparisons.is_empty() {
                    out.push(self.comparison_table());
                }
            }
            Fit::Tweedie(f) if !f.profile.is_empty() => {
                out.push(ReportSection {
                    kind: SectionKind::TweedieProfile,
                    title: "Profile Likelihood of the Variance Power".to_owned(),
                    content: SectionContent::Plot(Box::new(PlotSpec {
                        x_label: "Variance power p".to_owned(),
                        y_label: "Profile log-likelihood".to_owned(),
                        line: Some(f.profile.iter().map(|&(p, l)| [p, l]).collect()),
                        line_name: Some("Profile log-likelihood".to_owned()),
                        ..PlotSpec::default()
                    })),
                });
            }
            Fit::Quantile(fits) if fits.len() > 1 => {
                let level = format_number(100.0 * self.request.confidence_level, 4);
                let names: Vec<String> = fits[0].coefficients.iter().map(|c| c.name.clone()).collect();
                for (j, name) in names.iter().enumerate().skip(1) {
                    let line: Vec<[f64; 2]> = fits.iter().map(|f| [f.tau, f.coefficients[j].estimate]).collect();
                    let lo: Vec<[f64; 2]> = fits.iter().map(|f| [f.tau, f.coefficients[j].interval.0]).collect();
                    let hi: Vec<[f64; 2]> = fits.iter().map(|f| [f.tau, f.coefficients[j].interval.1]).collect();
                    out.push(ReportSection {
                        kind: SectionKind::QuantileProcess(j),
                        title: format!("Coefficient of {name} across Quantiles"),
                        content: SectionContent::Plot(Box::new(PlotSpec {
                            x_label: "Quantile τ".to_owned(),
                            y_label: format!("Coefficient of {name}"),
                            line: Some(line),
                            line_name: Some("Estimate".to_owned()),
                            band: Some((lo, hi)),
                            band_name: Some(format!("{level}% confidence band")),
                            ..PlotSpec::default()
                        })),
                    });
                }
            }
            Fit::Robust(f) => {
                let mut t = TextTable::new(["Term", "Least squares", "Robust", "Difference"]);
                for (c, &ls) in f.coefficients.iter().zip(&f.least_squares) {
                    t.push([
                        self.design.column_label(&c.name).to_owned(),
                        format_number(ls, DIGITS),
                        format_number(c.estimate, DIGITS),
                        format_number(c.estimate - ls, 4),
                    ]);
                }
                out.push(ReportSection {
                    kind: SectionKind::RobustComparison,
                    title: "Least-Squares and Robust Estimates".to_owned(),
                    content: SectionContent::Table(t),
                });
                let points: Vec<RowPoint> = self
                    .data
                    .rows_used
                    .iter()
                    .zip(&f.weights)
                    .map(|(&row, &w)| RowPoint { row, x: (row + 1) as f64, y: w })
                    .collect();
                out.push(ReportSection {
                    kind: SectionKind::RobustWeights,
                    title: "Robust Weights by Row".to_owned(),
                    content: SectionContent::Plot(Box::new(PlotSpec {
                        x_label: "Row".to_owned(),
                        y_label: "Weight ψ(u)/u".to_owned(),
                        points,
                        point_name: Some("Rows".to_owned()),
                        ..PlotSpec::default()
                    })),
                });
            }
            _ => {}
        }
        out
    }

    /// Observed and expected frequencies of each count (up to the largest
    /// observed or 20), under the fitted model. The last row pools that
    /// count and every larger one, so it is labelled "k or more".
    fn count_frequencies(&self) -> ReportSection {
        let max_obs = self.y.iter().fold(0.0_f64, |m, &v| m.max(v)) as usize;
        let top = max_obs.min(20);
        let mut expected = vec![0.0; top + 1];
        let mut observed = vec![0usize; top + 1];
        for &v in &self.y {
            observed[(v as usize).min(top)] += 1;
        }
        let prob = |i: usize, k: f64| -> f64 {
            match &self.fit {
                Fit::NegativeBinomial(f) => ln_negative_binomial(k, f.fitted[i], f.theta).exp(),
                Fit::Zero(f) => f.probability(k, f.count_mean[i], f.zero_probability[i]),
                _ => f64::NAN,
            }
        };
        for i in 0..self.y.len() {
            let mut below = 0.0;
            for k in 0..top {
                let p = prob(i, k as f64);
                expected[k] += p;
                below += p;
            }
            expected[top] += (1.0 - below).max(0.0);
        }
        let mut t = TextTable::new(["Count", "Observed", "Expected"]);
        for k in 0..=top {
            let label = if k == top { format!("{k} or more") } else { k.to_string() };
            t.push([label, observed[k].to_string(), format_number(expected[k], 5)]);
        }
        ReportSection {
            kind: SectionKind::CountFrequencies,
            title: "Observed and Expected Count Frequencies".to_owned(),
            content: SectionContent::Table(t),
        }
    }

    fn comparison_table(&self) -> ReportSection {
        let n = self.y.len() as f64;
        let mut t = TextTable::new(["Model", "Log-likelihood", "Parameters", "AIC", "BIC"]);
        let mut push = |name: &str, ll: f64, k: usize| {
            t.push([
                name.to_owned(),
                format_number(ll, DIGITS),
                k.to_string(),
                format_number(-2.0 * ll + 2.0 * k as f64, DIGITS),
                format_number(-2.0 * ll + n.ln() * k as f64, DIGITS),
            ]);
        };
        for (name, ll, k) in &self.comparisons {
            push(name, *ll, *k);
        }
        let (ll, k) = match &self.fit {
            Fit::NegativeBinomial(f) => (f.log_likelihood, f.coefficients.len() + 1),
            Fit::Zero(f) => (f.log_likelihood, f.n_parameters),
            _ => (f64::NAN, 0),
        };
        push(&format!("{} (this model)", self.request.model.label()), ll, k);
        ReportSection {
            kind: SectionKind::ModelComparison,
            title: "Comparison with Simpler Count Models (smaller AIC is better)".to_owned(),
            content: SectionContent::Table(t),
        }
    }

    fn response_label(&self) -> String {
        match &self.data.binary {
            Some(b) => format!("{} = {} (1) or {} (0)", self.data.response_name, b.event, b.other),
            None => self.data.response_name.clone(),
        }
    }

    fn fitted_plot(&self) -> ReportSection {
        let rows = &self.data.rows_used;
        if let Some(xs) = self.data.single_continuous()
            && self.second.is_none()
        {
            let (lo, hi) = xs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
            let grid: Vec<f64> =
                (0..CURVE_POINTS).map(|i| lo + (hi - lo) * i as f64 / (CURVE_POINTS - 1) as f64).collect();
            let points: Vec<Vec<TermValue>> = grid.iter().map(|&g| vec![TermValue::Number(g)]).collect();
            let curves: Vec<Vec<[f64; 2]>> = match &self.fit {
                Fit::Quantile(fits) => fits
                    .iter()
                    .map(|f| {
                        self.encoded(&points)
                            .and_then(|m| f.predict(&m))
                            .map(|p| grid.iter().zip(p).map(|(&x, y)| [x, y]).collect())
                            .unwrap_or_default()
                    })
                    .collect(),
                _ => vec![
                    self.predict_points(&points)
                        .map(|p| grid.iter().zip(p).map(|(&x, y)| [x, y]).collect())
                        .unwrap_or_default(),
                ],
            };
            let line_name = match &self.fit {
                Fit::Quantile(fits) => {
                    let taus: Vec<String> = fits.iter().map(|f| format_number(f.tau, 3)).collect();
                    format!("Fitted quantiles (τ = {})", taus.join(", "))
                }
                Fit::Robust(_) => "Robust fit".to_owned(),
                _ => "Fitted mean".to_owned(),
            };
            let mut curves = curves.into_iter();
            let spec = PlotSpec {
                x_label: self.data.predictor_names[0].clone(),
                y_label: self.response_label(),
                points: rows
                    .iter()
                    .zip(xs.iter().zip(&self.y))
                    .map(|(&row, (&x, &y))| RowPoint { row, x, y })
                    .collect(),
                line: curves.next(),
                line_name: Some(line_name),
                segments: curves.collect(),
                ..PlotSpec::default()
            };
            return ReportSection {
                kind: SectionKind::FittedValues,
                title: "Fitted Curve".to_owned(),
                content: SectionContent::Plot(Box::new(spec)),
            };
        }
        let fitted = self.fit.fitted();
        let (lo, hi) =
            fitted.iter().chain(&self.y).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
        let x_label = match &self.fit {
            Fit::Quantile(f) => format!("Fitted quantile (τ = {})", format_number(f[0].tau, 4)),
            Fit::Robust(_) => "Fitted value".to_owned(),
            _ => "Fitted mean".to_owned(),
        };
        let spec = PlotSpec {
            x_label,
            y_label: self.response_label(),
            points: rows
                .iter()
                .zip(fitted.iter().zip(&self.y))
                .map(|(&row, (&x, &y))| RowPoint { row, x, y })
                .collect(),
            line: (lo < hi).then(|| vec![[lo, lo], [hi, hi]]),
            line_name: Some("Reference line y = x".to_owned()),
            ..PlotSpec::default()
        };
        ReportSection {
            kind: SectionKind::FittedValues,
            title: "Observed vs Fitted".to_owned(),
            content: SectionContent::Plot(Box::new(spec)),
        }
    }

    fn residual_plot(&self) -> Option<ReportSection> {
        let fitted = self.fit.fitted();
        let (resid, label): (Vec<f64>, &str) = match &self.fit {
            Fit::NegativeBinomial(f) => (
                self.y.iter().zip(&f.fitted).map(|(&y, &m)| (y - m) / (m + m * m / f.theta).sqrt()).collect(),
                "Pearson residual",
            ),
            Fit::Zero(f) => (f.pearson_residuals.clone(), "Pearson residual"),
            Fit::Beta(f) => (f.pearson_residuals.clone(), "Standardized residual"),
            Fit::Tweedie(f) => (
                self.y
                    .iter()
                    .zip(&f.fitted)
                    .map(|(&y, &m)| (y - m) / (f.dispersion * m.powf(f.power)).sqrt())
                    .collect(),
                "Pearson residual",
            ),
            Fit::Firth(_) => return None,
            Fit::Quantile(f) => (f[0].residuals.clone(), "Residual"),
            Fit::Robust(f) => (f.residuals.iter().map(|r| r / f.scale).collect(), "Residual / scale"),
        };
        let points: Vec<RowPoint> = self
            .data
            .rows_used
            .iter()
            .zip(fitted.iter().zip(&resid))
            .map(|(&row, (&x, &y))| RowPoint { row, x, y })
            .collect();
        let (lo, hi) = fitted.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
        Some(ReportSection {
            kind: SectionKind::ResidualsVsPredicted,
            title: format!("{label}s vs Fitted"),
            content: SectionContent::Plot(Box::new(PlotSpec {
                x_label: "Fitted".to_owned(),
                y_label: label.to_owned(),
                points,
                line: (lo < hi).then(|| vec![[lo, 0.0], [hi, 0.0]]),
                line_name: Some("Zero".to_owned()),
                ..PlotSpec::default()
            })),
        })
    }

    fn encoded(&self, points: &[Vec<TermValue>]) -> Result<Matrix> {
        let rows: Vec<Vec<f64>> = points.iter().map(|s| self.design.encode(s)).collect::<Result<_>>()?;
        if rows.first().is_some_and(Vec::is_empty) {
            return Ok(Matrix::zeros(rows.len(), 0));
        }
        Matrix::from_rows(&rows)
    }

    fn encoded_second(&self, points: &[Vec<TermValue>]) -> Result<Matrix> {
        match &self.second {
            None => Ok(Matrix::zeros(points.len(), 0)),
            Some(d) => {
                let rows: Vec<Vec<f64>> = points.iter().map(|s| d.encode(s)).collect::<Result<_>>()?;
                Matrix::from_rows(&rows)
            }
        }
    }

    /// Predicted mean (first quantile, robust fit) at predictor settings.
    fn predict_points(&self, points: &[Vec<TermValue>]) -> Result<Vec<f64>> {
        let x = self.encoded(points)?;
        self.predict_matrix(&x, &self.encoded_second(points)?)
    }

    fn predict_matrix(&self, x: &Matrix, z: &Matrix) -> Result<Vec<f64>> {
        match &self.fit {
            Fit::NegativeBinomial(f) => Ok((0..x.nrows())
                .map(|i| {
                    (f.coefficients[0].estimate
                        + (0..x.ncols()).map(|j| x[(i, j)] * f.coefficients[j + 1].estimate).sum::<f64>())
                    .exp()
                })
                .collect()),
            Fit::Zero(f) => f.predict(x, z),
            Fit::Beta(f) => f.predict(x),
            Fit::Tweedie(f) => f.predict(x),
            Fit::Firth(f) => f.predict(x),
            Fit::Quantile(f) => f[0].predict(x),
            Fit::Robust(f) => f.predict(x),
        }
    }

    /// The fitted value as a formula column (see
    /// [`crate::prediction_formula`]).
    ///
    /// # Errors
    /// If the formula cannot be written (e.g. a date-time column used as a category).
    pub fn prediction_formula(&self) -> Result<String> {
        use crate::prediction_formula::{Link as FormulaLink, prediction_formula};
        let linear = |design: &ModelDesign, b: &[f64], link: FormulaLink| -> Result<String> {
            match b.split_first() {
                Some((&b0, slopes)) => prediction_formula(design, &self.data.factors, b0, slopes, link),
                None => Err(invalid("the model has no coefficients")),
            }
        };
        let est = |c: &[ModelCoefficient]| c.iter().map(|c| c.estimate).collect::<Vec<_>>();
        let est_r = |c: &[RegressionCoefficient]| c.iter().map(|c| c.estimate).collect::<Vec<_>>();
        match &self.fit {
            Fit::NegativeBinomial(f) => {
                let b: Vec<f64> = f.coefficients.iter().map(|c| c.estimate).collect();
                linear(&self.design, &b, FormulaLink::Log)
            }
            Fit::Tweedie(f) => linear(&self.design, &est(&f.coefficients), FormulaLink::Log),
            Fit::Firth(f) => linear(&self.design, &est(&f.coefficients), FormulaLink::Logit),
            Fit::Beta(f) => {
                let link = match f.link {
                    Link::Probit => FormulaLink::Probit,
                    Link::ComplementaryLogLog => FormulaLink::ComplementaryLogLog,
                    _ => FormulaLink::Logit,
                };
                linear(&self.design, &est(&f.mean), link)
            }
            Fit::Quantile(f) => linear(&self.design, &est_r(&f[0].coefficients), FormulaLink::Identity),
            Fit::Robust(f) => linear(&self.design, &est_r(&f.coefficients), FormulaLink::Identity),
            Fit::Zero(f) => {
                let count = linear(&self.design, &est(&f.count), FormulaLink::Log)?;
                let gamma = est(&f.zero);
                let zero = match &self.second {
                    Some(d) => linear(d, &gamma, FormulaLink::Logit)?,
                    None => format!("{:?}", 1.0 / (1.0 + (-gamma[0]).exp())),
                };
                Ok(match (f.zero_model, f.theta) {
                    (ZeroModel::Inflated, _) => format!("(1.0 - ({zero})) * ({count})"),
                    (ZeroModel::Hurdle, None) => format!("({zero}) * ({count}) / (1.0 - exp(-({count})))"),
                    (ZeroModel::Hurdle, Some((t, _, _))) => {
                        format!("({zero}) * ({count}) / (1.0 - ({t:?} / ({t:?} + ({count}))) ** {t:?})")
                    }
                })
            }
        }
    }

    /// Columns the report can add: the fitted value of every row with its
    /// predictors present (`predicted`), the same as a formula column
    /// (`prediction_formula`), each further quantile's fit
    /// (`predicted_2`, …) and, for robust fits, each row's weight
    /// (`robust_weight`).
    #[must_use]
    pub fn saveable_columns(&self) -> Vec<ReportColumn> {
        let preds = self.data.borrowed();
        let predict_all = |f: &dyn Fn(&Matrix, &Matrix) -> Result<Vec<f64>>| -> Vec<f64> {
            let n = self.data.y_all.len();
            let rows: Vec<Option<(Vec<f64>, Vec<f64>)>> = (0..n)
                .map(|r| {
                    let x = self.design.row(&preds, r).filter(|v| v.iter().all(|a| a.is_finite()))?;
                    let z = match &self.second {
                        Some(d) => d.row(&preds, r).filter(|v| v.iter().all(|a| a.is_finite()))?,
                        None => Vec::new(),
                    };
                    Some((x, z))
                })
                .collect();
            let known: Vec<&(Vec<f64>, Vec<f64>)> = rows.iter().flatten().collect();
            if known.is_empty() {
                return vec![f64::NAN; n];
            }
            let xm = if known[0].0.is_empty() {
                Matrix::zeros(known.len(), 0)
            } else {
                Matrix::from_rows(&known.iter().map(|k| k.0.clone()).collect::<Vec<_>>()).unwrap_or(Matrix::zeros(0, 0))
            };
            let zm = if known[0].1.is_empty() {
                Matrix::zeros(known.len(), 0)
            } else {
                Matrix::from_rows(&known.iter().map(|k| k.1.clone()).collect::<Vec<_>>()).unwrap_or(Matrix::zeros(0, 0))
            };
            let Ok(values) = f(&xm, &zm) else { return vec![f64::NAN; n] };
            let mut it = values.into_iter();
            rows.iter().map(|r| if r.is_some() { it.next().unwrap_or(f64::NAN) } else { f64::NAN }).collect()
        };
        let predicted = predict_all(&|x, z| self.predict_matrix(x, z));
        let name = format!("Predicted {}", self.mean_name());
        let mut out =
            vec![ReportColumn::continuous("predicted", "Save predicted values", name.clone(), predicted.clone())];
        out.extend(prediction_formula_column(self.prediction_formula(), &name, predicted));
        if let Fit::Quantile(fits) = &self.fit {
            for (i, f) in fits.iter().enumerate().skip(1) {
                let values = predict_all(&|x, _| f.predict(x));
                out.push(ReportColumn::continuous(
                    &format!("predicted_{}", i + 1),
                    &format!("Save predicted quantile τ = {}", format_number(f.tau, 4)),
                    format!("Quantile {} of {}", format_number(f.tau, 4), self.data.response_name),
                    values,
                ));
            }
        }
        if let Fit::Robust(f) = &self.fit {
            let mut weights = vec![f64::NAN; self.data.y_all.len()];
            for (&r, &w) in self.data.rows_used.iter().zip(&f.weights) {
                weights[r] = w;
            }
            out.push(ReportColumn::continuous(
                "robust_weight",
                "Save robust weights",
                format!("Robust weight {}", self.data.response_name),
                weights,
            ));
        }
        out
    }
}

/// Fit `request`'s model to the given design matrices (without intercepts).
fn fit_model(
    request: &RegressionModelRequest,
    x: &Matrix,
    z: &Matrix,
    y: &[f64],
    x_names: &[String],
    z_names: &[String],
) -> Result<Fit> {
    let level = request.confidence_level;
    Ok(match request.model {
        RegressionModel::NegativeBinomial => Fit::NegativeBinomial(fit_negative_binomial(
            x,
            y,
            &NegativeBinomialOptions { names: x_names.to_vec(), confidence_level: level, ..Default::default() },
        )?),
        m if m.has_zero_part() => {
            let (zero_model, distribution) =
                m.zero_parts().unwrap_or((ZeroModel::Inflated, CountDistribution::Poisson));
            Fit::Zero(fit_zero_count_model(
                x,
                z,
                y,
                &ZeroCountOptions {
                    count_names: x_names.to_vec(),
                    zero_names: z_names.to_vec(),
                    confidence_level: level,
                    ..ZeroCountOptions::new(zero_model, distribution)
                },
            )?)
        }
        RegressionModel::Beta => Fit::Beta(fit_beta_regression(
            x,
            z,
            y,
            &BetaRegressionOptions {
                link: request.link.unwrap_or(Link::Logit),
                names: x_names.to_vec(),
                precision_names: z_names.to_vec(),
                confidence_level: level,
            },
        )?),
        RegressionModel::Tweedie => Fit::Tweedie(fit_tweedie(
            x,
            y,
            &TweedieOptions { power: request.power, names: x_names.to_vec(), confidence_level: level },
        )?),
        RegressionModel::FirthLogistic => Fit::Firth(fit_firth_logistic(
            x,
            y,
            &FirthOptions { names: x_names.to_vec(), confidence_level: level, profile_intervals: true },
        )?),
        RegressionModel::Quantile => Fit::Quantile(
            request
                .effective_quantiles()
                .iter()
                .map(|&tau| {
                    fit_quantile_regression(
                        x,
                        y,
                        tau,
                        &QuantileRegressionOptions { names: x_names.to_vec(), confidence_level: level },
                    )
                })
                .collect::<Result<_>>()?,
        ),
        _ => Fit::Robust(fit_robust_regression(
            x,
            y,
            &RobustRegressionOptions {
                loss: request.loss(),
                names: x_names.to_vec(),
                confidence_level: level,
                ..Default::default()
            },
        )?),
    })
}

impl crate::surface_profiler::SurfaceModel for RegressionModelAnalysis {
    fn response_name(&self) -> &str {
        &self.profile_name
    }

    fn profile_factors(&self) -> Vec<crate::surface_profiler::ProfileFactor> {
        self.data.profile_factors(&self.design)
    }

    fn observations(&self) -> Vec<crate::surface_profiler::Observation> {
        self.data.observations(&self.design)
    }

    fn default_profile_settings(&self) -> Vec<TermValue> {
        self.data.default_settings(&self.design)
    }

    fn predict_settings(&self, points: &[Vec<TermValue>]) -> Result<Vec<f64>> {
        if points.is_empty() {
            return Ok(Vec::new());
        }
        self.predict_points(points)
    }

    fn profile_note(&self) -> Option<String> {
        Some(match self.request.model {
            RegressionModel::Quantile => {
                let q = self.request.effective_quantiles()[0];
                format!("Predicted quantile {} of {}.", format_number(q, 4), self.data.response_name)
            }
            RegressionModel::FirthLogistic => "Predicted probability.".to_owned(),
            RegressionModel::RobustHuber | RegressionModel::RobustBisquare => {
                "Predicted value (robust fit).".to_owned()
            }
            _ => "Predicted mean.".to_owned(),
        })
    }
}

/// The project-file (JSON) form of a request:
///
/// ```text
/// {"analysis": "regression-model", "model": "zero-inflated-poisson", "response": "Fish",
///  "predictors": ["Campers", "Child"], "zero_predictors": ["Child"]}
/// {"analysis": "regression-model", "model": "quantile", "response": "Spend",
///  "predictors": ["Income"], "quantiles": [0.1, 0.5, 0.9]}
/// ```
///
/// Optional members: `effects` (absent: main effects), `zero_predictors`
/// (zero-inflated and hurdle; absent: every predictor), `precision_predictors`
/// (beta), `event` (Firth), `link` (beta: `logit`, `probit`, `cloglog`),
/// `power` (Tweedie; `null` estimates it), `quantiles`, `tuning` (robust),
/// `level`, and the profiler switches.
pub(crate) fn to_json(request: &RegressionModelRequest, profilers: ProfilerOptions, table: &DataTable) -> JsonValue {
    let col = |i: usize| s(table.column(i).map_or("", |c| c.name.as_str()));
    let cols = |positions: &[usize]| {
        JsonValue::Array(positions.iter().filter_map(|&p| request.predictors.get(p)).map(|&c| col(c)).collect())
    };
    let num = JsonValue::number;
    let mut members = vec![
        ("analysis", s("regression-model")),
        ("model", s(request.model.key())),
        ("response", col(request.response)),
        ("predictors", JsonValue::Array(request.predictors.iter().map(|&c| col(c)).collect())),
        ("show_profiler", JsonValue::Bool(profilers.show_profiler)),
        ("show_surface_profiler", JsonValue::Bool(profilers.show_surface_profiler)),
        ("show_observed", JsonValue::Bool(profilers.show_observed)),
        ("level", num(request.confidence_level)),
    ];
    if !request.effects.is_empty() {
        members.push(("effects", crate::project::effects_json(&request.effects)));
    }
    if request.model.has_zero_part()
        && let Some(z) = &request.zero_predictors
    {
        members.push(("zero_predictors", cols(z)));
    }
    if request.model == RegressionModel::Beta {
        if !request.precision_predictors.is_empty() {
            members.push(("precision_predictors", cols(&request.precision_predictors)));
        }
        if let Some(l) = request.link {
            members.push(("link", s(l.key())));
        }
    }
    if request.model == RegressionModel::FirthLogistic
        && let Some(e) = &request.event
    {
        members.push(("event", s(e)));
    }
    if request.model == RegressionModel::Tweedie {
        members.push(("power", request.power.map_or(JsonValue::Null, num)));
    }
    if request.model == RegressionModel::Quantile {
        members.push(("quantiles", JsonValue::Array(request.effective_quantiles().into_iter().map(num).collect())));
    }
    if let Some(t) = request.tuning {
        members.push(("tuning", num(t)));
    }
    JsonValue::Object(members.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

/// Read a request written by [`to_json`].
pub(crate) fn from_json(v: &JsonValue, table: &DataTable) -> Result<SavedReport> {
    let find = |item: &JsonValue| -> Result<usize> {
        let name = item.as_str().ok_or_else(|| invalid("expected a column name"))?;
        table.find(name).ok_or_else(|| invalid(format!("report refers to a missing column {name:?}")))
    };
    let key = v.get("model").and_then(JsonValue::as_str).unwrap_or_default();
    let model = RegressionModel::from_key(key).ok_or_else(|| invalid(format!("unknown regression model {key:?}")))?;
    let response = find(v.get("response").ok_or_else(|| invalid("the report has no response"))?)?;
    let predictors: Vec<usize> = match v.get("predictors") {
        Some(JsonValue::Array(items)) => items.iter().map(find).collect::<Result<_>>()?,
        _ => return Err(invalid("predictors must be a list of column names")),
    };
    let positions = |key: &str| -> Result<Option<Vec<usize>>> {
        match v.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(JsonValue::Array(items)) => items
                .iter()
                .map(|item| {
                    let c = find(item)?;
                    predictors
                        .iter()
                        .position(|&p| p == c)
                        .ok_or_else(|| invalid(format!("{key}: a column that is not a predictor")))
                })
                .collect::<Result<Vec<_>>>()
                .map(Some),
            Some(_) => Err(invalid(format!("{key} must be a list of column names"))),
        }
    };
    let number = |key: &str| v.get(key).and_then(JsonValue::as_f64);
    let mut request = RegressionModelRequest::new(model, response, predictors.clone());
    request.effects = crate::project::linear_effects(v)?;
    request.zero_predictors = positions("zero_predictors")?;
    request.precision_predictors = positions("precision_predictors")?.unwrap_or_default();
    request.event = v.get("event").and_then(JsonValue::as_str).map(str::to_owned);
    request.link = match v.get("link").and_then(JsonValue::as_str) {
        None => None,
        Some(k) => Some(Link::from_key(k).ok_or_else(|| invalid(format!("unknown link {k:?}")))?),
    };
    request.power = match v.get("power") {
        None => request.power,
        Some(JsonValue::Null) => None,
        Some(p) => Some(p.as_f64().ok_or_else(|| invalid("power must be a number or null"))?),
    };
    if let Some(JsonValue::Array(items)) = v.get("quantiles") {
        request.quantiles = items
            .iter()
            .map(|q| q.as_f64().ok_or_else(|| invalid("quantiles must be numbers")))
            .collect::<Result<_>>()?;
    }
    request.tuning = number("tuning");
    if let Some(l) = number("level") {
        request.confidence_level = l;
    }
    Ok(SavedReport::RegressionModel { request, profilers: crate::project::read_profilers(v) })
}

#[cfg(test)]
mod tests;

//! The analysis kinds `run_analysis` accepts, with their settings
//! (from the scripting reference) and worked examples (from the sample
//! datasets' starting reports).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::Value;

/// One analysis kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalysisInfo {
    /// The identifier `run_analysis` takes (the project-file name).
    pub kind: &'static str,
    /// The menu that opens its dialog.
    pub menu: &'static str,
    /// What it does, in one line.
    pub summary: &'static str,
}

const fn a(kind: &'static str, menu: &'static str, summary: &'static str) -> AnalysisInfo {
    AnalysisInfo { kind, menu, summary }
}

const D: &str = "Describe";
const C: &str = "Compare";
const M: &str = "Model";
const V: &str = "Multivariate";
const E: &str = "Design";
const Q: &str = "Quality";
const R: &str = "Reliability";
const S: &str = "Series and Signals";
const G: &str = "Visualize";

static ANALYSES: &[AnalysisInfo] = &[
    a(
        "distribution",
        D,
        "One column: summary statistics, quantiles, histogram, normal fit, normality tests, tolerance intervals, outlier tests",
    ),
    a(
        "distribution-identification",
        D,
        "Fit up to fourteen distributions (with thresholds) and rank them by Anderson–Darling and AICc",
    ),
    a(
        "bivariate",
        D,
        "Two columns: scatter with fit, one-way comparison, contingency table or logistic fit, by the columns' levels",
    ),
    a("correlations", D, "Pearson, Spearman and partial correlation matrices with tests and a scatterplot matrix"),
    a("multiway-table", D, "Counts, percentages and statistics of continuous columns by classification columns"),
    a("multiple-response", D, "Check-all-that-apply items: frequencies, cross-tab by a group, tests"),
    a("pharmacokinetics", D, "Non-compartmental pharmacokinetics: Cmax, Tmax, AUC, half-life, clearance"),
    a("area-under-curve", D, "Area under x–y curves with baselines and peaks"),
    a("distribution-calculator", D, "Probabilities and quantiles of a chosen distribution"),
    a("goodness-of-fit", D, "Chi-square goodness of fit to given proportions or a Poisson distribution"),
    a("one-sample", C, "One-sample t, sign and signed-rank tests, intervals, equivalence"),
    a(
        "compare-groups",
        C,
        "Two or more groups: t tests, ANOVA, Welch, rank tests, equal variances, multiple comparisons",
    ),
    a("paired", C, "Paired t, signed-rank and sign tests, equivalence"),
    a("proportions", C, "One or more proportions: exact and score intervals, tests, comparisons"),
    a("rates", C, "Poisson rates: intervals and comparisons"),
    a("power", C, "Power, sample size or detectable effect for tests and designs"),
    a("stratified-tables", C, "Two-way tables by strata: Cochran–Mantel–Haenszel, common odds ratio, exact tests"),
    a("crossover", C, "Two-period crossover (bioequivalence) analysis"),
    a("nested-comparison", C, "Groups with subjects nested within them"),
    a("factorial-repeated-measures", C, "Repeated-measures ANOVA with within- and between-subject factors"),
    a("many-tests", C, "The same two-group test on many columns with false discovery rate control"),
    a("adjust-p-values", C, "Adjust a column of p-values (Bonferroni, Holm, Benjamini–Hochberg, q-values)"),
    a("permutation-test", C, "Permutation tests of a statistic"),
    a("bootstrap", C, "Bootstrap intervals for statistics"),
    a(
        "linear-model",
        M,
        "Least-squares regression, ANOVA and ANCOVA with effect tests, diagnostics and the response explorer",
    ),
    a("stepwise", M, "Stepwise selection of model terms (p-value, AIC or BIC) with heredity"),
    a("best-subsets", M, "Best models of each size by R², adjusted R², Cp, AICc or BIC"),
    a("generalized-linear-model", M, "Logistic, Poisson, gamma and other generalized linear models"),
    a("regression-model", M, "Negative binomial, zero-inflated, hurdle, beta, Tweedie, Firth, quantile and robust regression"),
    a("ordinal-logistic", M, "Proportional-odds model for an ordered response"),
    a("nominal-logistic", M, "Multinomial logistic model for an unordered response"),
    a("dose-response", M, "Probit or logit dose–response with effective doses and fiducial limits"),
    a("nonlinear-regression", M, "Nonlinear least squares: built-in curves or formulas, robust fits, curve comparison"),
    a("mixed-model", M, "Linear and generalized linear mixed models with random effects"),
    a("penalized-regression", M, "Lasso, ridge and elastic net with cross-validated penalty"),
    a("decision-tree", M, "Classification and regression trees with pruning"),
    a("random-forest", M, "Random forests with out-of-bag error and variable importance"),
    a("boosted-trees", M, "Gradient-boosted trees"),
    a("partial-least-squares", M, "Partial least squares regression and PLS-DA"),
    a("support-vector-machine", M, "Support vector machines with tuned kernels"),
    a("adaptive-splines", M, "Multivariate adaptive regression splines"),
    a("neural-network", M, "Neural networks with one or two hidden layers"),
    a("gaussian-process", M, "Gaussian-process regression"),
    a("model-search", M, "Fit every suitable predictive model on the same validation and compare them"),
    a("model-comparison", M, "Compare saved prediction columns of several models"),
    a("treatment-effects", M, "Propensity-score weighting, matching and doubly robust treatment effects"),
    a("method-comparison", M, "Deming and Passing–Bablok regression for method comparison"),
    a("shelf-life", M, "Stability shelf life by ICH Q1E pooling of batches"),
    a("several-responses", M, "Several responses together: desirability and best settings"),
    a("bayesian-estimation", M, "Bayesian estimation of means, proportions and rates"),
    a("bayes-factor", M, "Default Bayes factors for t tests, correlation and tables"),
    a("bayesian-linear-model", M, "Bayesian linear models with model averaging"),
    a("bayesian-model", M, "Bayesian generalized linear models with group effects (NUTS sampler)"),
    a("principal-components", V, "Principal component analysis with scores, loadings and biplot"),
    a("factor-analysis", V, "Exploratory factor analysis with rotation"),
    a("clustering", V, "K-means or hierarchical clustering"),
    a("gaussian-mixture", V, "Gaussian mixture clustering"),
    a("latent-class", V, "Latent class analysis of categorical items"),
    a("discriminant-analysis", V, "Linear and quadratic discriminant analysis"),
    a("correspondence", V, "Correspondence analysis of a two-way table"),
    a("principal-coordinates", V, "Principal coordinates (classical multidimensional scaling)"),
    a("embedding", V, "t-SNE and UMAP embeddings"),
    a("outlier-distances", V, "Mahalanobis, jackknifed and T² outlier distances"),
    a("item-analysis", V, "Scale reliability: Cronbach's alpha and item statistics"),
    a("manova", V, "Multivariate analysis of variance"),
    a("imputation", V, "Missing-value imputation, single or multiple"),
    a("functional-data", V, "Functional data: smoothing, registration, functional PCA"),
    a("text-exploration", V, "Words and phrases of a text column, document–term matrix, latent semantic analysis"),
    a("topic-model", V, "LDA topic model of a text column"),
    a("sentiment", V, "Lexicon sentiment scores of a text column"),
    a("factorial-analysis", E, "Analyze a two-level factorial or screening design: effects, half-normal plot"),
    a("response-surface", E, "Second-order response surface with canonical analysis and stationary point"),
    a("mixture-model", E, "Scheffé mixture models with trace and ternary plots"),
    a("declared-design", E, "Declare a table as a designed experiment (factors, responses, plots)"),
    a("design-evaluation", E, "Evaluate a design: power, prediction variance, aliasing, correlations"),
    a("screening", E, "Screen many responses against factors with false discovery rate control"),
    a("signal-to-noise", E, "Orthogonal-array signal-to-noise ratios"),
    a("sequential-optimization", E, "Propose next runs from a Gaussian-process model toward a goal"),
    a("control-chart", Q, "Shewhart charts for variables (individuals, X̄–R, X̄–S) with run rules"),
    a("attribute-chart", Q, "p, np, c, u, Laney and rare-event charts"),
    a("ewma-chart", Q, "Exponentially weighted moving-average chart"),
    a("cusum-chart", Q, "Cumulative sum chart"),
    a("multivariate-chart", Q, "Hotelling T², generalized variance and MEWMA charts"),
    a("pca-chart", Q, "Principal-component monitoring chart"),
    a("monitoring-limits", Q, "Control limits from a reference period for monitoring"),
    a("process-capability", Q, "Capability indices (normal and non-normal) with intervals"),
    a("attribute-capability", Q, "Capability of defectives or defects"),
    a("between-within-capability", Q, "Capability of batches or streams with between and within variation"),
    a("gauge-study", Q, "Gauge repeatability and reproducibility (ANOVA)"),
    a("gauge-linearity", Q, "Gauge bias and linearity"),
    a("gauge-repeatability", Q, "Gauge repeatability (Cg, Cgk)"),
    a("intraclass-correlation", Q, "Intraclass correlation coefficients"),
    a("attribute-agreement", Q, "Agreement of appraisers on categorical ratings (kappa)"),
    a("attribute-gauge", Q, "Attribute gauge study"),
    a("acceptance-sampling", Q, "Acceptance sampling plans with OC, AOQ, ATI and ASN"),
    a("analysis-of-means", Q, "Analysis of means for means, proportions and rates"),
    a("pareto-chart", Q, "Pareto chart of causes with an Other pool"),
    a("cause-and-effect", Q, "Cause-and-effect (fishbone) diagram"),
    a("multi-vari", Q, "Multi-vari chart of nested or crossed factors"),
    a("survival", R, "Kaplan–Meier survival curves with log-rank tests"),
    a("fatigue", R, "Stress–life (S–N) fatigue curves"),
    a("life-distributions", R, "Life distribution fits with censoring, probability plots and comparisons"),
    a("survival-regression", R, "Parametric survival regression (accelerated failure time)"),
    a("proportional-hazards", R, "Cox proportional hazards regression"),
    a("competing-risks", R, "Cumulative incidence with competing risks"),
    a("reliability-growth", R, "Reliability growth (Crow–AMSAA)"),
    a("repairable-systems", R, "Repairable systems: mean cumulative function and trend tests"),
    a("reliability-test-plan", R, "Reliability demonstration test plans"),
    a("warranty-returns", R, "Warranty returns: failures by age from shipment and return counts"),
    a("life-stress", R, "Accelerated life tests: life against stress"),
    a("degradation", R, "Degradation analysis: time to a failure threshold"),
    a("series-description", S, "Time series plot, autocorrelation, Ljung–Box, unit-root tests"),
    a("decomposition", S, "Classical and STL decomposition"),
    a("trend-models", S, "Trend models with forecasts and accuracy measures"),
    a("cross-correlation", S, "Cross-correlation of two series with prewhitening"),
    a("exponential-smoothing", S, "Exponential smoothing (ETS) with forecasts"),
    a("arima", S, "Seasonal ARIMA with forecasts and automatic order search"),
    a("fourier-spectrum", S, "FFT spectrum, periodogram, Welch, spectrogram"),
    a("signal-smoothing", S, "Savitzky–Golay and other smoothing of x–y curves"),
    a("curve-calculus", S, "Derivatives, integrals and interpolation of x–y curves"),
    a("spectrum-peaks", S, "Baselines, peak finding and multi-peak fits of spectra"),
    a("digital-filter", S, "IIR and FIR filters, smoothing"),
    a("signal-correlation", S, "Convolution, cross- and autocorrelation of signals"),
    a("wavelet-analysis", S, "Discrete and continuous wavelet transforms, denoising"),
    a("image-spectrum", S, "2-D spectrum of an image"),
    a("image-filter", S, "Image filters"),
    a("image-restoration", S, "Image deconvolution and restoration"),
    a("graph", G, "Graph canvas: points, fits, bars, boxes, histograms by column roles"),
    a("scatter-3d", G, "3-D scatter plot"),
    a("data-surface", G, "Contour and surface plot of data"),
    a("image-plot", G, "Image plot of a pixel table"),
];

/// Every analysis kind, by menu.
#[must_use]
pub fn analyses() -> &'static [AnalysisInfo] {
    ANALYSES
}

/// Find an analysis by kind, ignoring case and `_`/`-` differences, with
/// the aliases the project format accepts.
pub(crate) fn find(kind: &str) -> Option<&'static AnalysisInfo> {
    let k = canonical(kind);
    let k = if k == "mars" { "adaptive-splines".to_owned() } else { k };
    analyses().iter().find(|a| a.kind == k)
}

/// `kind` lower-cased with underscores as hyphens.
pub(crate) fn canonical(kind: &str) -> String {
    kind.trim().to_lowercase().replace('_', "-")
}

/// The settings rows of the scripting reference's analysis table, by kind.
fn reference_rows() -> &'static BTreeMap<String, String> {
    static ROWS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let text = include_str!("../../../docs/scripting.md");
        let mut rows = BTreeMap::new();
        let mut in_table = false;
        for line in text.lines() {
            if line.starts_with("| Kind | Main settings |") {
                in_table = true;
                continue;
            }
            if !in_table {
                continue;
            }
            if !line.starts_with('|') {
                if !rows.is_empty() {
                    break;
                }
                continue;
            }
            let Some((kinds, settings)) = line.trim_start_matches('|').split_once(" | ") else { continue };
            let settings = settings.trim_end().trim_end_matches('|').trim().to_owned();
            for part in kinds.split(',') {
                let kind = part.split('(').next().unwrap_or("").trim().trim_matches('`').trim();
                if !kind.is_empty() && !kind.starts_with('-') {
                    rows.insert(kind.to_owned(), settings.clone());
                }
            }
        }
        rows
    })
}

/// The settings description of `kind` from the scripting reference.
pub(crate) fn settings_reference(kind: &str) -> Option<&'static str> {
    reference_rows().get(kind).map(String::as_str)
}

/// Example settings of `kind` from the sample datasets' starting reports:
/// (sample name, settings), at most three.
pub(crate) fn examples(kind: &str) -> Vec<(&'static str, Value)> {
    static ALL: OnceLock<Vec<(&'static str, String, Value)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut out = Vec::new();
        for info in app_model::sample::catalog() {
            let sample = (info.build)();
            for saved in &sample.reports {
                let json = app_model::project::report_to_json(saved, &sample.table);
                let Ok(value) = serde_json::from_str::<Value>(&json.to_compact()) else { continue };
                let key = value.get("analysis").and_then(Value::as_str).unwrap_or_default().to_owned();
                out.push((info.name, key, value));
            }
        }
        out
    });
    all.iter().filter(|(_, k, _)| k == kind).take(3).map(|(name, _, v)| (*name, v.clone())).collect()
}

/// Settings every analysis takes.
pub(crate) const COMMON_SETTINGS: &str = "Every analysis also takes `row_filter` (a list of conditions, each {\"column\", \"levels\": […]} or {\"column\", \"min\", \"max\"}; only rows meeting all of them enter the report, other reports keep every row) and `options` (the report's display switches, such as which plots and tests to show; left-out options keep the dialog's defaults). Columns are named exactly as in describe_table.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_unique_and_found_by_alias() {
        let mut kinds: Vec<&str> = analyses().iter().map(|a| a.kind).collect();
        kinds.sort_unstable();
        let n = kinds.len();
        kinds.dedup();
        assert_eq!(kinds.len(), n, "duplicate analysis kinds");
        assert_eq!(find("Linear_Model").map(|a| a.kind), Some("linear-model"));
        assert_eq!(find("mars").map(|a| a.kind), Some("adaptive-splines"));
        assert!(find("no-such-thing").is_none());
    }

    #[test]
    fn the_reference_describes_common_analyses() {
        for kind in ["linear-model", "decision-tree", "power", "compare-groups", "several-responses"] {
            assert!(settings_reference(kind).is_some(), "{kind} has no row in docs/scripting.md");
        }
        assert!(settings_reference("linear-model").unwrap().contains("response"));
    }

    #[test]
    fn every_kind_is_one_the_project_format_reads() {
        // An unknown kind fails with "unknown analysis"; a known one fails on
        // its missing settings instead.
        let table = stat_data::DataTable::new("t", vec![stat_data::Column::numeric("x", vec![1.0, 2.0])]).unwrap();
        for info in analyses() {
            let request = stat_data::parse_json(&format!("{{\"analysis\": \"{}\"}}", info.kind)).unwrap();
            if let Err(e) = app_model::report_from_json(&request, &table) {
                assert!(!e.to_string().contains("unknown analysis"), "{}: {e}", info.kind);
            }
        }
    }
}

//! Forms of the Describe menu.

use super::compare::{NUM, bounded, level};
use super::{
    ANY, CONT, Field, Form, Kind, choice, choices, column, columns, field, form, number, optional_column,
    optional_number, toggle, whole,
};

/// Quantile definitions (Hyndman & Fan 1996), the default first.
const QUANTILES: &[(&str, &str)] = &[
    ("8", "Type 8, median-unbiased"),
    ("9", "Type 9, unbiased for normal data"),
    ("7", "Type 7, linear"),
    ("6", "Type 6, p(n + 1)"),
    ("5", "Type 5, midpoint knots"),
    ("4", "Type 4, linear empirical CDF"),
    ("3", "Type 3, nearest even order statistic"),
    ("2", "Type 2, inverse CDF averaged"),
    ("1", "Type 1, inverse empirical CDF"),
];

/// The families distribution identification fits.
const FIT_FAMILIES: &[(&str, &str)] = &[
    ("\"normal\"", "Normal"),
    ("\"lognormal\"", "Lognormal"),
    ("\"lognormal-threshold\"", "Lognormal with threshold"),
    ("\"exponential\"", "Exponential"),
    ("\"exponential-threshold\"", "Exponential with threshold"),
    ("\"weibull\"", "Weibull"),
    ("\"weibull-threshold\"", "Weibull with threshold"),
    ("\"gamma\"", "Gamma"),
    ("\"gamma-threshold\"", "Gamma with threshold"),
    ("\"logistic\"", "Logistic"),
    ("\"log-logistic\"", "Log-logistic"),
    ("\"log-logistic-threshold\"", "Log-logistic with threshold"),
    ("\"smallest-extreme-value\"", "Smallest extreme value"),
    ("\"largest-extreme-value\"", "Largest extreme value"),
];

const ALL_FIT_FAMILIES: &[&str] = &[
    "\"normal\"",
    "\"lognormal\"",
    "\"lognormal-threshold\"",
    "\"exponential\"",
    "\"exponential-threshold\"",
    "\"weibull\"",
    "\"weibull-threshold\"",
    "\"gamma\"",
    "\"gamma-threshold\"",
    "\"logistic\"",
    "\"log-logistic\"",
    "\"log-logistic-threshold\"",
    "\"smallest-extreme-value\"",
    "\"largest-extreme-value\"",
];

/// The distribution calculator's families.
const FAMILIES: &[(&str, &str)] = &[
    ("\"normal\"", "Normal"),
    ("\"lognormal\"", "Lognormal"),
    ("\"exponential\"", "Exponential"),
    ("\"gamma\"", "Gamma"),
    ("\"weibull\"", "Weibull"),
    ("\"logistic\"", "Logistic"),
    ("\"log-logistic\"", "Log-logistic"),
    ("\"smallest-extreme-value\"", "Smallest extreme value"),
    ("\"largest-extreme-value\"", "Largest extreme value"),
    ("\"uniform\"", "Uniform"),
    ("\"triangular\"", "Triangular"),
    ("\"beta\"", "Beta"),
    ("\"t\"", "Student's t"),
    ("\"chi-square\"", "Chi-square"),
    ("\"f\"", "F"),
    ("\"noncentral-t\"", "Noncentral t"),
    ("\"noncentral-chi-square\"", "Noncentral chi-square"),
    ("\"noncentral-f\"", "Noncentral F"),
    ("\"studentized-range\"", "Studentized range"),
    ("\"binomial\"", "Binomial"),
    ("\"poisson\"", "Poisson"),
    ("\"hypergeometric\"", "Hypergeometric"),
];

/// A parameter of the calculator's families `of`.
const fn param(key: &'static str, label: &'static str, start: f64, of: &'static [&'static str]) -> Field {
    number(key, label, start).when("family", of)
}

/// A whole-number parameter of the calculator's families `of`.
const fn whole_param(key: &'static str, label: &'static str, start: f64, of: &'static [&'static str]) -> Field {
    whole(key, label, start, 0.0).when("family", of)
}

const LOG_SCALE: &[&str] = &["\"lognormal\"", "\"log-logistic\""];
const LOCATION_SCALE: &[&str] = &["\"logistic\"", "\"smallest-extreme-value\"", "\"largest-extreme-value\""];
const THRESHOLD: &[&str] = &["\"lognormal\"", "\"exponential\"", "\"gamma\"", "\"weibull\"", "\"log-logistic\""];
const ONE_DF: &[&str] = &["\"t\"", "\"chi-square\""];
const TWO_DF: &[&str] = &["\"f\"", "\"noncentral-f\""];
const LIMITS: &[&str] = &["\"uniform\"", "\"triangular\""];

const CALCULATOR: &[Field] = &[
    choice("family", "Distribution", FAMILIES),
    param("parameters.mean", "Mean μ", 0.0, &["\"normal\""]),
    param("parameters.std_dev", "Standard deviation σ", 1.0, &["\"normal\""]),
    param("parameters.location", "Location μ (log scale)", 0.0, LOG_SCALE),
    param("parameters.location", "Location μ", 0.0, LOCATION_SCALE),
    param("parameters.scale", "Scale σ (log scale)", 1.0, &["\"lognormal\""]),
    param("parameters.scale", "Scale σ (log scale)", 0.5, &["\"log-logistic\""]),
    param("parameters.scale", "Scale σ", 1.0, LOCATION_SCALE),
    param("parameters.mean", "Mean θ", 1.0, &["\"exponential\""]),
    param("parameters.shape", "Shape k", 2.0, &["\"gamma\""]),
    param("parameters.scale", "Scale θ", 1.0, &["\"gamma\""]),
    param("parameters.shape", "Shape β", 2.0, &["\"weibull\""]),
    param("parameters.scale", "Scale α", 1.0, &["\"weibull\""]),
    param("parameters.threshold", "Threshold γ", 0.0, THRESHOLD),
    param("parameters.low", "Lower a", 0.0, LIMITS),
    param("parameters.mode", "Mode c", 0.5, &["\"triangular\""]),
    param("parameters.high", "Upper b", 1.0, LIMITS),
    param("parameters.a", "Shape a", 2.0, &["\"beta\""]),
    param("parameters.b", "Shape b", 3.0, &["\"beta\""]),
    param("parameters.df", "Degrees of freedom ν", 5.0, ONE_DF),
    param("parameters.df", "Degrees of freedom ν", 10.0, &["\"noncentral-t\""]),
    param("parameters.df", "Degrees of freedom ν", 4.0, &["\"noncentral-chi-square\""]),
    param("parameters.df1", "Numerator DF ν₁", 3.0, TWO_DF),
    param("parameters.df2", "Denominator DF ν₂", 20.0, TWO_DF),
    param("parameters.noncentrality", "Noncentrality δ", 1.0, &["\"noncentral-t\""]),
    param("parameters.noncentrality", "Noncentrality λ", 2.0, &["\"noncentral-chi-square\"", "\"noncentral-f\""]),
    whole_param("parameters.means", "Number of means k", 3.0, &["\"studentized-range\""]),
    param("parameters.df", "Degrees of freedom ν", 20.0, &["\"studentized-range\""]),
    whole_param("parameters.trials", "Trials n", 10.0, &["\"binomial\""]),
    param("parameters.probability", "Probability p", 0.5, &["\"binomial\""]),
    param("parameters.mean", "Mean m", 3.0, &["\"poisson\""]),
    whole_param("parameters.population", "Population N", 50.0, &["\"hypergeometric\""]),
    whole_param("parameters.successes", "Successes in population K", 10.0, &["\"hypergeometric\""]),
    whole_param("parameters.draws", "Draws n", 8.0, &["\"hypergeometric\""]),
    choice(
        "region",
        "Probability of",
        &[
            ("\"below\"", "X ≤ a"),
            ("\"above\"", "X ≥ a"),
            ("\"between\"", "a ≤ X ≤ b"),
            ("\"outside\"", "X < a or X > b"),
        ],
    ),
    optional_number("a", "a"),
    optional_number("b", "b").when("region", &["\"between\"", "\"outside\""]),
    bounded("probability", "Quantile at probability p", 0.05, 0.0001, 0.9999),
];

pub(super) static FORMS: &[Form] = &[
    form(
        "distribution",
        "Distribution",
        "",
        "Summary statistics, quantiles, histogram and normal fit",
        &[
            column("column", "Column", ANY),
            optional_column("censor", "Censored when nonzero", NUM).in_group("Censored values"),
            choice(
                "censor_direction",
                "A flagged value is",
                &[("\"left\"", "Below the value (non-detect)"), ("\"right\"", "Above the value")],
            )
            .in_group("Censored values")
            .when("censor", &["set"]),
            optional_column("upper", "Upper end", NUM).in_group("Censored values").when("censor", &["unset"]),
            choice("quantile_type", "Quantile definition", QUANTILES).in_group("Options"),
        ],
    ),
    form(
        "distribution-identification",
        "Identify distribution",
        "",
        "Fits distributions by maximum likelihood and ranks them by AIC",
        &[
            column("column", "Column", CONT),
            choices("distributions", "Distributions", FIT_FAMILIES, ALL_FIT_FAMILIES),
            toggle("transformations", "Johnson and Box–Cox transformations", true).in_group("Options"),
            field(
                "plots",
                "Quantile plots of the best fits",
                Kind::Number { start: Some(4.0), whole: true, min: Some(0.0), max: Some(14.0) },
            )
            .in_group("Options"),
        ],
    ),
    form(
        "bivariate",
        "Bivariate",
        "",
        "Scatter with fit, group comparison or contingency table, by the columns' levels",
        &[
            column("x", "X", ANY),
            column("y", "Y", ANY),
            field("pairwise", "All-pairs comparisons", Kind::Choice(PAIRWISE_OR_NONE)).in_group("Options"),
        ],
    ),
    form(
        "correlations",
        "Correlations",
        "",
        "Correlation matrix with tests and a heat map",
        &[
            columns("columns", "Columns", NUM, 2),
            choice(
                "missing",
                "Rows with a missing value",
                &[("\"pairwise\"", "Pairwise"), ("\"listwise\"", "Listwise")],
            ),
            level("level", "Confidence level").in_group("Options"),
            toggle("spearman", "Spearman's rank correlations", false).in_group("Options"),
            toggle("partial", "Partial correlations", true).in_group("Options"),
            toggle("covariance", "Covariance matrix", false).in_group("Options"),
        ],
    ),
    form(
        "multiway-table",
        "Multi-way table",
        "",
        "Counts, percentages and statistics by classification columns",
        &[
            columns("rows", "Rows", ANY, 0),
            columns("columns", "Columns", ANY, 0),
            choices(
                "frequencies",
                "In each cell",
                &[
                    ("\"count\"", "Count"),
                    ("\"row-percent\"", "Row %"),
                    ("\"column-percent\"", "Column %"),
                    ("\"total-percent\"", "Total %"),
                ],
                &["\"count\""],
            ),
            columns("measures", "Continuous columns", NUM, 0),
            choices(
                "statistics",
                "Of each continuous column",
                &[
                    ("\"n\"", "N"),
                    ("\"mean\"", "Mean"),
                    ("\"sd\"", "SD"),
                    ("\"median\"", "Median"),
                    ("\"min\"", "Min"),
                    ("\"max\"", "Max"),
                    ("\"sum\"", "Sum"),
                ],
                &["\"mean\""],
            ),
            toggle("margins", "Totals", true),
            toggle("subtotals", "Subtotals of outer levels", false),
            optional_column("frequency", "Frequency column", NUM).in_group("Options"),
        ],
    ),
    form(
        "multiple-response",
        "Multiple response",
        "",
        "Check-all-that-apply answers: frequencies, cross-tab by a group, tests",
        &[
            optional_column("column", "Answer column (lists)", ANY),
            field("delimiter", "Items separated by", Kind::Text(";")).when("column", &["set"]),
            columns("indicators", "Item columns", ANY, 0).when("column", &["unset"]),
            optional_column("group", "Cross-tab by", ANY),
            choice("order", "Order items", &[("\"frequency\"", "Most picked first"), ("\"as-found\"", "As found")]),
        ],
    ),
    form(
        "area-under-curve",
        "Area under a curve",
        "",
        "Area between a curve and a baseline, with peaks",
        &[
            column("x", "X (time, dose)", NUM),
            column("y", "Response", NUM),
            optional_column("group", "One curve per", ANY),
            field(
                "baseline_points",
                "Baseline: mean of the first points",
                Kind::Number { start: None, whole: true, min: Some(1.0), max: Some(1000.0) },
            ),
            number("baseline", "Baseline value", 0.0).when("baseline_points", &["unset"]),
            level("level", "Confidence level").in_group("Options"),
            bounded("min_peak_share", "Smallest peak listed (share of tallest)", 0.0, 0.0, 1.0).in_group("Options"),
        ],
    ),
    form(
        "pharmacokinetics",
        "Pharmacokinetic parameters",
        "",
        "Non-compartmental Cmax, Tmax, AUC, half-life and clearance",
        &[
            column("subject", "Subject", ANY),
            column("time", "Time", NUM),
            column("concentration", "Concentration", NUM),
            optional_column("treatment", "Treatment or period", ANY),
            optional_number("dose", "Dose (same for all)"),
            optional_column("dose_column", "Dose column", NUM).when("dose", &["unset"]),
            choice(
                "administration",
                "Administration",
                &[
                    ("\"extravascular\"", "Extravascular"),
                    ("\"iv-bolus\"", "IV bolus"),
                    ("\"iv-infusion\"", "IV infusion"),
                ],
            ),
            bounded("infusion_duration", "Infusion duration", 1.0, 0.0, f64::MAX)
                .when("administration", &["\"iv-infusion\""]),
            choice(
                "auc_method",
                "Area rule",
                &[("\"linear-up-log-down\"", "Linear up, log down"), ("\"linear\"", "Linear trapezoid")],
            )
            .in_group("Options"),
            choice(
                "terminal",
                "Terminal phase",
                &[("\"best-fit\"", "Best fit"), ("\"last-points\"", "Last points"), ("\"time-range\"", "Time range")],
            )
            .in_group("Options"),
            field(
                "terminal_points",
                "Points",
                Kind::Number { start: Some(3.0), whole: true, min: Some(3.0), max: Some(50.0) },
            )
            .in_group("Options")
            .when("terminal", &["\"last-points\""]),
            field("terminal_range", "From and to times", Kind::Numbers)
                .required()
                .in_group("Options")
                .when("terminal", &["\"time-range\""]),
        ],
    ),
    form(
        "distribution-calculator",
        "Distribution calculator",
        "",
        "Probabilities and quantiles of a distribution",
        CALCULATOR,
    ),
];

const PAIRWISE_OR_NONE: &[(&str, &str)] = &[
    ("\"tukey-kramer\"", "Tukey–Kramer"),
    ("\"games-howell\"", "Games–Howell"),
    ("\"holm-t\"", "Holm-adjusted t"),
    ("\"bonferroni\"", "Bonferroni t"),
    ("\"sidak\"", "Šidák t"),
    ("\"holm-sidak\"", "Holm–Šidák t"),
    ("\"fisher-lsd\"", "Fisher LSD (unadjusted)"),
    ("\"newman-keuls\"", "Newman–Keuls"),
    ("\"tamhane-t2\"", "Tamhane T2"),
    ("\"dunnett-t3\"", "Dunnett T3"),
    ("\"none\"", "None"),
];

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::compare::tests::{choice_values, run};

    #[test]
    fn every_calculator_distribution_runs_from_its_defaults() {
        for family in choice_values("distribution-calculator", "family") {
            for region in ["below", "between"] {
                let values = json!({ "family": family, "region": region });
                if let Err(e) = run("Sleep drug", "distribution-calculator", &values) {
                    panic!("{values}: {e}");
                }
            }
        }
    }

    #[test]
    fn other_settings_run() {
        let cases = [
            ("Michelson", "distribution", json!({ "column": "Speed (1000 km/s)", "quantile_type": 7 })),
            (
                "Seal strength",
                "distribution-identification",
                json!({ "column": "Peel strength (N)", "distributions": ["normal", "weibull"], "plots": 1 }),
            ),
            ("Plant growth", "bivariate", json!({ "x": "Fertilizer", "y": "Height", "pairwise": "none" })),
            (
                "Flower",
                "correlations",
                json!({ "columns": ["Sepal length", "Sepal width"], "missing": "listwise", "covariance": true }),
            ),
            (
                "Multi-centre",
                "multiway-table",
                json!({ "rows": ["Centre"], "frequencies": ["count", "total-percent"] }),
            ),
            ("Visitor survey", "multiple-response", json!({ "column": "Heard about it from", "order": "as-found" })),
            (
                "Plasma",
                "area-under-curve",
                json!({ "x": "Time (h)", "y": "Concentration (mg/L)", "baseline_points": 1 }),
            ),
            (
                "PK profiles",
                "pharmacokinetics",
                json!({ "subject": "Subject", "time": "Time (h)", "concentration": "Concentration (mg/L)", "treatment": "Formulation", "dose": 100, "terminal": "last-points" }),
            ),
            (
                "PK profiles",
                "pharmacokinetics",
                json!({ "subject": "Subject", "time": "Time (h)", "concentration": "Concentration (mg/L)", "treatment": "Formulation", "administration": "iv-infusion", "terminal": "time-range", "terminal_range": "4, 24" }),
            ),
            (
                "Horse-kick",
                "goodness-of-fit",
                json!({ "model": "poisson", "column": "Deaths", "frequency": "Corps-years", "min_expected": 1 }),
            ),
            ("Customer survey", "goodness-of-fit", json!({ "column": "Satisfaction" })),
        ];
        for (sample, analysis, values) in cases {
            if let Err(e) = run(sample, analysis, &values) {
                panic!("{analysis} {values}: {e}");
            }
        }
    }
}

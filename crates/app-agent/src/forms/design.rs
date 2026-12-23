//! Forms of the Design menu: analyses of designed experiments run on the
//! table's own runs.

use super::{
    ANY, CONT, Field, Form, Kind, choice, choice_or, column, columns, field, form, optional_column, optional_number,
    whole,
};

/// A number between `min` and `max`, starting at `start`.
const fn between(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// A whole number between `min` and `max`, starting at `start`.
const fn whole_between(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: true, min: Some(min), max: Some(max) })
}

/// Free text, empty at first.
const fn text(key: &'static str, label: &'static str) -> Field {
    field(key, label, Kind::Text(""))
}

/// A typed formula, for a choice-or field.
static FORMULA: Kind = Kind::Text("");

/// One factor of a declared design: its column and, optionally, the
/// settings coded −1 and +1 (empty: the data's smallest and largest).
static FACTOR: &[Field] =
    &[column("column", "Column", ANY), optional_number("low", "Low (−1)"), optional_number("high", "High (+1)")];

/// The factors of a declared design, at least one.
const fn factors(label: &'static str) -> Field {
    field("factors", label, Kind::Rows { fields: FACTOR, min: 1 }).required()
}

/// One response's goal in Propose next runs.
static GOAL: &[Field] = &[
    choice("goal", "Goal", &[("\"maximize\"", "Maximize"), ("\"minimize\"", "Minimize"), ("\"target\"", "Target")]),
    optional_number("target", "Target").required().when("goal", &["\"target\""]),
    optional_number("low", "Desirability low"),
    optional_number("high", "Desirability high"),
    between("importance", "Importance", 1.0, 0.01, 10.0),
];

pub(super) static FORMS: &[Form] = &[
    form(
        "factorial-analysis",
        "Factorial analysis",
        "",
        "Effects of a two-level experiment: normal plots, Lenth's method, main-effect, interaction and cube plots",
        &[
            column("response", "Response", ANY),
            choice(
                "response-type",
                "Response type",
                &[("\"continuous\"", "Continuous"), ("\"binary\"", "Binary"), ("\"count\"", "Count")],
            ),
            factors("Factors"),
            choice_or(
                "terms",
                "Model terms",
                &[
                    ("\"all\"", "Every estimable interaction"),
                    ("2", "Up to two-factor interactions"),
                    ("3", "Up to three-factor interactions"),
                    ("1", "Main effects"),
                ],
                "Formula",
                &FORMULA,
            ),
            between("alpha", "Significance level α", 0.05, 0.001, 0.4).in_group("More"),
            choice("means", "Plots show", &[("\"data\"", "Data means"), ("\"model\"", "Model predictions")])
                .in_group("More"),
            field("cube", "Cube plot factors", Kind::Columns(ANY, 0)).in_group("More"),
        ],
    ),
    form(
        "response-surface",
        "Response surface",
        "",
        "Second-order model with canonical analysis, stationary point, ridge paths and contours",
        &[column("response", "Response", CONT), columns("factors", "Factors", CONT, 1)],
    ),
    form(
        "mixture-model",
        "Mixture model",
        "",
        "Scheffé models for blends whose components sum to one, with a ternary plot",
        &[
            column("response", "Response", CONT),
            columns("components", "Components", CONT, 2),
            choice(
                "model",
                "Scheffé model",
                &[("\"quadratic\"", "Quadratic"), ("\"linear\"", "Linear"), ("\"special-cubic\"", "Special cubic")],
            ),
        ],
    ),
    form(
        "declared-design",
        "Declare table as design",
        "",
        "Treat columns as factors and responses; check balance, correlation and estimability",
        &[
            factors("Factors"),
            columns("responses", "Responses", CONT, 0),
            optional_column("whole_plot", "Whole plots", ANY).in_group("Split plot"),
            optional_column("subplot", "Subplots", ANY).in_group("Split plot").when("whole_plot", &["set"]),
            text("model", "Model").in_group("Split plot").when("whole_plot", &["set"]),
        ],
    ),
    form(
        "design-evaluation",
        "Evaluate design",
        "",
        "Power of each term, prediction variance, aliasing and efficiencies; compare two designs",
        &[
            factors("Factors"),
            choice_or(
                "model",
                "Model",
                &[
                    ("\"interactions\"", "Two-factor interactions"),
                    ("\"main effects\"", "Main effects"),
                    ("\"quadratic\"", "Quadratic"),
                ],
                "Formula",
                &FORMULA,
            ),
            optional_column("compare", "Compare designs by", ANY),
            field("coefficient", "Anticipated coefficients (σ)", Kind::Numbers),
            between("alpha", "Significance level α", 0.05, 0.001, 0.5),
            text("constraints", "Region constraints").in_group("More"),
            text("alias", "Alias terms").in_group("More"),
        ],
    ),
    form(
        "screening",
        "Screen many responses",
        "",
        "The same model fitted to many responses, with false-discovery-rate adjusted p-values",
        &[
            columns("responses", "Responses", CONT, 1),
            columns("factors", "Factors", ANY, 1),
            optional_column("subgroup", "Screen each level of", ANY),
            choice(
                "model",
                "Model",
                &[
                    ("\"linear\"", "Linear model"),
                    ("\"poisson\"", "Poisson regression"),
                    ("\"negative-binomial\"", "Negative binomial regression"),
                    ("\"kruskal-wallis\"", "Kruskal–Wallis"),
                ],
            ),
            choice(
                "fdr",
                "False discovery rate",
                &[
                    ("\"bh\"", "Benjamini–Hochberg"),
                    ("\"by\"", "Benjamini–Yekutieli"),
                    ("\"storey\"", "Storey q-values"),
                ],
            ),
            between("alpha", "Significance level α", 0.05, 0.0001, 0.5),
            choice(
                "order",
                "Order tables by",
                &[
                    ("\"p-value\"", "Smallest p-value"),
                    ("\"effect\"", "Largest effect"),
                    ("\"columns\"", "Column order"),
                ],
            ),
        ],
    ),
    form(
        "signal-to-noise",
        "Signal-to-noise analysis",
        "",
        "Signal-to-noise ratios and response tables of an inner and outer array experiment",
        &[
            columns("factors", "Control factors", ANY, 1),
            columns("responses", "Responses", CONT, 1),
            choice(
                "ratio",
                "Ratio",
                &[
                    ("\"smaller\"", "Smaller the better"),
                    ("\"larger\"", "Larger the better"),
                    ("\"nominal\"", "Nominal the best (mean²/variance)"),
                    ("\"nominal-variance\"", "Nominal the best (variance only)"),
                ],
            ),
        ],
    ),
    form(
        "sequential-optimization",
        "Propose next runs",
        "",
        "Fit Gaussian processes to the runs so far and choose the next batch toward the goals",
        &[
            columns("responses", "Responses", CONT, 1),
            columns("factors", "Factors", ANY, 1),
            field("goals", "Goals", Kind::Rows { fields: GOAL, min: 0 }),
            optional_column("round", "Round", CONT),
            text("constraints", "Constraints"),
            whole_between("batch", "Runs to propose", 4.0, 1.0, 24.0).in_group("Next runs"),
            choice(
                "criterion",
                "Criterion",
                &[
                    ("\"expected-improvement\"", "Expected improvement"),
                    ("\"upper-confidence-bound\"", "Upper confidence bound"),
                ],
            )
            .in_group("Next runs"),
            between("kappa", "Standard errors", 2.0, 0.0, 10.0)
                .in_group("Next runs")
                .when("criterion", &["\"upper-confidence-bound\""]),
            optional_number("stop_value", "Stop when the best reaches").in_group("Stop rule"),
            between("stop_improvement", "Stop when improvement is below (fraction)", 0.01, 0.0, 0.5)
                .in_group("Stop rule"),
            field("bounds", "Search ranges", Kind::Pairs("Low", "High")).in_group("More"),
            choice(
                "kernel",
                "Kernel",
                &[("\"matern52\"", "Matérn 5/2"), ("\"squared-exponential\"", "Squared exponential")],
            )
            .in_group("More"),
            field("nugget", "Nugget", Kind::Number { start: None, whole: false, min: Some(0.0), max: Some(10.0) })
                .in_group("More"),
            whole_between("starts", "Starts", 5.0, 1.0, 50.0).in_group("More"),
            whole_between("candidates", "Candidates", 2000.0, 100.0, 100_000.0).in_group("More"),
            whole("seed", "Seed", 1.0, 0.0).in_group("More"),
        ],
    ),
];

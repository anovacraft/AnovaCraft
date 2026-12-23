//! Forms of the Model menu.

use super::{
    ANY, CAT, CONT, Field, Form, Kind, LEVELS, Rule, When, choice, choice_or, choices, column, columns, field, form,
    number, optional_column, optional_number, toggle, whole,
};

// ---------------------------------------------------------------- shared parts

/// A whole number of at least `min`, starting at `start`, for a choice's
/// typed entry.
const fn whole_kind(start: f64, min: f64) -> Kind {
    Kind::Number { start: Some(start), whole: true, min: Some(min), max: None }
}

/// A number starting at `start`, for a choice's typed entry.
const fn number_kind(start: f64, min: Option<f64>, max: Option<f64>) -> Kind {
    Kind::Number { start: Some(start), whole: false, min, max }
}

/// A number between `min` and `max`, starting at `start`.
const fn bounded(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, number_kind(start, Some(min), Some(max)))
}

/// The seed of a random draw.
const fn seed(key: &'static str) -> Field {
    whole(key, "Seed", 1.0, 0.0)
}

/// Comparisons within slices of interactions and of slopes by group.
const ADJUST: &[(&str, &str)] = &[
    ("null", "Off"),
    ("\"tukey\"", "Tukey"),
    ("\"holm\"", "Holm"),
    ("\"bonferroni\"", "Bonferroni"),
    ("\"none\"", "Tests only"),
];

/// Spline choices per predictor.
const SPLINES: &[(&str, &str)] = &[
    ("null", "Straight line"),
    ("{\"kind\":\"natural\",\"knots\":3}", "Natural spline, 3 knots"),
    ("{\"kind\":\"natural\",\"knots\":4}", "Natural spline, 4 knots"),
    ("{\"kind\":\"natural\",\"knots\":5}", "Natural spline, 5 knots"),
    ("{\"kind\":\"b-spline\",\"degree\":1,\"knots\":3}", "Linear B-spline, 3 knots"),
    ("{\"kind\":\"b-spline\",\"degree\":2,\"knots\":3}", "Quadratic B-spline, 3 knots"),
    ("{\"kind\":\"b-spline\",\"degree\":3,\"knots\":3}", "Cubic B-spline, 3 knots"),
];

const HEREDITY: &[(&str, &str)] = &[("\"strong\"", "Strong"), ("\"weak\"", "Weak"), ("\"none\"", "None")];

const DIRECTIONS: &[(&str, &str)] = &[("\"mixed\"", "Mixed"), ("\"forward\"", "Forward"), ("\"backward\"", "Backward")];

const STEP_CRITERIA: &[(&str, &str)] = &[("\"p-value\"", "p-value"), ("\"aic\"", "AIC"), ("\"bic\"", "BIC")];

const CRITERIA: &[(&str, &str)] = &[("\"gini\"", "Gini"), ("\"entropy\"", "Entropy")];

const HOLDOUT_FIRST: &[(&str, &str)] = &[
    ("\"holdout\"", "Hold back random rows"),
    ("\"k-fold\"", "K-fold cross-validation"),
    ("\"column\"", "Roles from a column"),
    ("\"none\"", "None (all rows train)"),
];

const NONE_FIRST: &[(&str, &str)] = &[
    ("\"none\"", "None (all rows train)"),
    ("\"holdout\"", "Hold back random rows"),
    ("\"k-fold\"", "K-fold cross-validation"),
    ("\"column\"", "Roles from a column"),
];

/// A predictive model's fields: `lead`, the validation fields with the
/// methods `methods` (the first is the default), then `tail`.
macro_rules! with_validation {
    ($methods:expr; [$($lead:expr),* $(,)?]; [$($tail:expr),* $(,)?]) => {
        &[
            $($lead,)*
            choice("validation.method", "Validation", $methods),
            bounded("validation.validation", "Validation share", 0.25, 0.0, 0.8)
                .when("validation.method", &["\"holdout\""]),
            bounded("validation.test", "Test share", 0.0, 0.0, 0.8).when("validation.method", &["\"holdout\""]),
            field("validation.folds", "Folds", Kind::Number { start: Some(10.0), whole: true, min: Some(2.0), max: Some(50.0) })
                .when("validation.method", &["\"k-fold\""]),
            column("validation.column", "Role column", ANY).when("validation.method", &["\"column\""]),
            seed("validation.seed").in_group("Validation rows").when("validation.method", &["\"holdout\"", "\"k-fold\""]),
            toggle("validation.stratify", "Stratify by the response", true)
                .in_group("Validation rows")
                .when("validation.method", &["\"holdout\""]),
            optional_column("validation.group", "Keep groups together", ANY)
                .in_group("Validation rows")
                .when("validation.method", &["\"holdout\""]),
            $($tail,)*
        ]
    };
}

const RESPONSE: Field = column("response", "Response", ANY);
const PREDICTORS: Field = columns("predictors", "Predictors", ANY, 1);
const EFFECTS: Field = field("effects", "Effects", Kind::Terms { of: "predictors" });
const MORE: &str = "More options";

// ---------------------------------------------------------------- the forms

pub(super) static FORMS: &[Form] = &[
    // Linear models
    form(
        "linear-model",
        "Linear model",
        "Linear models",
        "Regression, ANOVA or ANCOVA with effect tests and diagnostics",
        &[
            column("response", "Response", CONT),
            PREDICTORS,
            EFFECTS,
            field("splines", "Shape", Kind::PerColumn { of: "predictors", choices: SPLINES }).in_group(MORE),
        ],
    ),
    form(
        "stepwise",
        "Stepwise selection",
        "Linear models",
        "Choose the effects to keep by a stepwise search",
        &[
            column("response", "Response", CONT),
            PREDICTORS,
            field("effects", "Candidate effects", Kind::Terms { of: "predictors" }),
            choice("direction", "Direction", DIRECTIONS),
            choice("criterion", "Criterion", STEP_CRITERIA),
            bounded("enter", "p to enter", 0.15, 0.0, 1.0).when("criterion", &["\"p-value\""]),
            bounded("remove", "p to remove", 0.15, 0.0, 1.0).when("criterion", &["\"p-value\""]),
            choice("heredity", "Heredity", HEREDITY).in_group(MORE),
        ],
    ),
    form(
        "best-subsets",
        "Best subsets",
        "Linear models",
        "Fit every combination of the candidate effects and rank them",
        &[
            column("response", "Response", CONT),
            PREDICTORS,
            field("effects", "Candidate effects", Kind::Terms { of: "predictors" }),
            choice(
                "criterion",
                "Best model by",
                &[
                    ("\"bic\"", "BIC"),
                    ("\"aicc\"", "AICc"),
                    ("\"cp\"", "Mallows' Cp"),
                    ("\"adjusted-r-squared\"", "Adjusted R²"),
                    ("\"r-squared\"", "R²"),
                ],
            ),
            field("forced", "Effects in every model", Kind::Terms { of: "predictors" }).in_group(MORE),
            choice("heredity", "Heredity", HEREDITY).in_group(MORE),
            whole("models_per_size", "Models kept per size", 3.0, 1.0).in_group(MORE),
            field("max_size", "Largest model", Kind::Number { start: None, whole: true, min: Some(1.0), max: None })
                .in_group(MORE),
        ],
    ),
    form(
        "regression-model",
        "Regression model",
        "Linear models",
        "Count, beta, Tweedie, Firth, quantile and robust regression",
        &[
            choice(
                "model",
                "Model",
                &[
                    ("\"negative-binomial\"", "Negative binomial"),
                    ("\"zero-inflated-poisson\"", "Zero-inflated Poisson"),
                    ("\"zero-inflated-negative-binomial\"", "Zero-inflated negative binomial"),
                    ("\"hurdle-poisson\"", "Hurdle Poisson"),
                    ("\"hurdle-negative-binomial\"", "Hurdle negative binomial"),
                    ("\"beta\"", "Beta"),
                    ("\"tweedie\"", "Tweedie"),
                    ("\"firth-logistic\"", "Firth logistic"),
                    ("\"quantile\"", "Quantile"),
                    ("\"robust-huber\"", "Robust (Huber)"),
                    ("\"robust-bisquare\"", "Robust (bisquare)"),
                ],
            )
            .required(),
            RESPONSE,
            field("event", "Event", Kind::Levels { of: "response", many: false })
                .when("model", &["\"firth-logistic\""]),
            PREDICTORS,
            EFFECTS,
            columns("zero_predictors", "Predictors of the zeros", ANY, 0).when(
                "model",
                &[
                    "\"zero-inflated-poisson\"",
                    "\"zero-inflated-negative-binomial\"",
                    "\"hurdle-poisson\"",
                    "\"hurdle-negative-binomial\"",
                ],
            ),
            choice(
                "link",
                "Link",
                &[("null", "Logit"), ("\"probit\"", "Probit"), ("\"cloglog\"", "Complementary log-log")],
            )
            .when("model", &["\"beta\""]),
            columns("precision_predictors", "Predictors of the precision", ANY, 0).when("model", &["\"beta\""]),
            choice_or(
                "power",
                "Variance power",
                &[("1.5", "1.5"), ("null", "Estimate")],
                "Fixed at",
                &number_kind(1.5, Some(1.01), Some(1.99)),
            )
            .when("model", &["\"tweedie\""]),
            field("quantiles", "Quantiles", Kind::Numbers).when("model", &["\"quantile\""]),
            choice_or(
                "tuning",
                "Tuning constant",
                &[("null", "Default")],
                "Custom",
                &number_kind(1.345, Some(0.5), Some(10.0)),
            )
            .when("model", &["\"robust-huber\"", "\"robust-bisquare\""]),
            choice("level", "Confidence", LEVELS).in_group(MORE),
        ],
    ),
    // Generalized, nonlinear and mixed
    form(
        "generalized-linear-model",
        "Generalized linear model",
        "Generalized, nonlinear and mixed",
        "Logistic, Poisson, Gamma and other regressions with a link",
        &[
            choice(
                "family",
                "Response distribution",
                &[
                    ("\"binomial\"", "Binomial (yes/no)"),
                    ("\"poisson\"", "Poisson (counts)"),
                    ("\"normal\"", "Normal"),
                    ("\"gamma\"", "Gamma (positive, skewed)"),
                ],
            ),
            RESPONSE,
            field("event", "Event", Kind::Levels { of: "response", many: false }).when("family", &["\"binomial\""]),
            PREDICTORS,
            EFFECTS,
            choice(
                "link",
                "Link",
                &[("null", "Logit"), ("\"probit\"", "Probit"), ("\"cloglog\"", "Complementary log-log")],
            )
            .in_group(MORE)
            .when("family", &["\"binomial\""]),
            choice("link", "Link", &[("null", "Log"), ("\"identity\"", "Identity")])
                .in_group(MORE)
                .when("family", &["\"poisson\""]),
            choice("link", "Link", &[("null", "Identity"), ("\"log\"", "Log"), ("\"inverse\"", "Inverse")])
                .in_group(MORE)
                .when("family", &["\"normal\""]),
            choice("link", "Link", &[("null", "Inverse"), ("\"log\"", "Log"), ("\"identity\"", "Identity")])
                .in_group(MORE)
                .when("family", &["\"gamma\""]),
            field("splines", "Shape", Kind::PerColumn { of: "predictors", choices: SPLINES }).in_group(MORE),
            choice("compare_slices", "Compare within slices", ADJUST).in_group(MORE),
            choice("compare_slopes", "Compare slopes", ADJUST).in_group(MORE),
        ],
    ),
    form(
        "ordinal-logistic",
        "Ordinal logistic regression",
        "Generalized, nonlinear and mixed",
        "Predict an ordered category",
        &[
            column("response", "Response", CAT),
            field("order", "Categories, lowest first", Kind::Levels { of: "response", many: true }),
            PREDICTORS,
            EFFECTS,
        ],
    ),
    form(
        "nominal-logistic",
        "Nominal logistic regression",
        "Generalized, nonlinear and mixed",
        "Predict an unordered category",
        &[
            column("response", "Response", CAT),
            field("reference", "Reference category", Kind::Levels { of: "response", many: false }),
            PREDICTORS,
            EFFECTS,
        ],
    ),
    form(
        "nonlinear-regression",
        "Nonlinear regression",
        "Generalized, nonlinear and mixed",
        "Fit a curve of a chosen shape or your own formula",
        &[
            column("response", "Response", CONT),
            choice("form", "Curve", CURVES),
            column("predictor", "X", CONT).when("form", CURVE_KEYS),
            field("formula", "Formula", Kind::Text("")).required().when("form", &["null"]),
            optional_column("group", "Data sets", ANY),
            field("parameters", "Parameters", Kind::Rows { fields: PARAMETER, min: 0 }).in_group(MORE),
            choice(
                "weighting",
                "Weighting",
                &[("\"equal\"", "Equal"), ("\"inverse_y2\"", "1 / Y²"), ("\"inverse_y\"", "1 / Y")],
            )
            .in_group(MORE),
            choice(
                "method",
                "Fit",
                &[
                    ("\"least_squares\"", "Least squares"),
                    ("\"robust\"", "Robust"),
                    ("\"outliers\"", "Remove outliers"),
                ],
            )
            .in_group(MORE),
            bounded("q", "Outlier Q", 0.01, 0.0001, 0.5).in_group(MORE).when("method", &["\"outliers\""]),
            choice("compare", "Compare with", &COMPARE).in_group(MORE).when("form", CURVE_KEYS),
            toggle("profile", "Profile likelihood intervals", true).in_group(MORE),
            whole("max_iterations", "Maximum iterations", 200.0, 1.0).in_group(MORE),
            choice("level", "Confidence", LEVELS).in_group(MORE),
        ],
    ),
    form(
        "dose-response",
        "Dose–response (probit)",
        "Generalized, nonlinear and mixed",
        "Effective doses with fiducial limits",
        &[
            column("dose", "Dose", CONT),
            column("response", "Number responding", CONT),
            optional_column("trials", "Number of subjects", CONT),
            choice(
                "link",
                "Link",
                &[("\"probit\"", "Probit"), ("\"logit\"", "Logit"), ("\"cloglog\"", "Complementary log-log")],
            ),
            choice("scale", "Dose scale", &[("\"log10\"", "log₁₀"), ("\"ln\"", "ln"), ("\"linear\"", "Linear")]),
            field("probabilities", "Effective dose probabilities", Kind::Numbers),
            choice("level", "Fiducial level", LEVELS).in_group(MORE),
            bounded("heterogeneity_alpha", "Heterogeneity test level", 0.05, 0.001, 0.5).in_group(MORE),
        ],
    ),
    form(
        "mixed-model",
        "Mixed model",
        "Generalized, nonlinear and mixed",
        "Fixed and random effects for grouped data",
        &[
            choice(
                "family",
                "Response distribution",
                &[
                    ("\"normal\"", "Normal"),
                    ("\"binomial\"", "Binomial"),
                    ("\"poisson\"", "Poisson"),
                    ("\"gamma\"", "Gamma"),
                    ("\"negative_binomial\"", "Negative binomial"),
                    ("\"ordinal\"", "Ordinal"),
                ],
            ),
            RESPONSE,
            optional_column("trials", "Trials", CONT).when("family", &["\"binomial\""]),
            field("order", "Categories, lowest first", Kind::Levels { of: "response", many: true })
                .when("family", &["\"ordinal\""]),
            columns("predictors", "Fixed effects", ANY, 0),
            EFFECTS,
            field("random", "Random effects", Kind::Rows { fields: RANDOM_MIXED, min: 1 }).required(),
            toggle("reml", "REML", true).in_group(MORE).when("family", &["\"normal\""]),
            choice_or(
                "quadrature_points",
                "Estimation",
                &[("1", "Laplace")],
                "Quadrature points",
                &whole_kind(7.0, 2.0),
            )
            .in_group(MORE)
            .when("family", &["\"binomial\"", "\"poisson\"", "\"gamma\"", "\"negative_binomial\"", "\"ordinal\""]),
            optional_column("offset", "Offset", CONT)
                .in_group(MORE)
                .when("family", &["\"binomial\"", "\"poisson\"", "\"gamma\"", "\"negative_binomial\""]),
            optional_column("frequency", "Frequency", CONT).in_group(MORE),
            optional_column("weight", "Weight", CONT)
                .in_group(MORE)
                .when("family", &["\"normal\"", "\"poisson\"", "\"gamma\"", "\"negative_binomial\"", "\"ordinal\""]),
            optional_column("residual_groups", "Residual variance differs by", CAT)
                .in_group(MORE)
                .when("family", &["\"normal\""]),
            choice(
                "df_method",
                "Denominator df",
                &[("\"satterthwaite\"", "Satterthwaite"), ("\"between-within\"", "Between–within")],
            )
            .in_group(MORE)
            .when("family", &["\"normal\""]),
            toggle("robust", "Robust standard errors", false).in_group(MORE).when("family", &["\"normal\""]),
            choice("compare_slices", "Compare within slices", ADJUST).in_group(MORE),
            choice("compare_slopes", "Compare slopes", ADJUST).in_group(MORE),
        ],
    ),
    form(
        "treatment-effects",
        "Treatment effects",
        "Generalized, nonlinear and mixed",
        "Effects of a treatment from observational data, by propensity scores",
        &[
            column("treatment", "Treatment", ANY),
            field("treated_level", "Treated value", Kind::Levels { of: "treatment", many: false }),
            column("outcome", "Outcome", ANY),
            choice(
                "outcome_kind",
                "Outcome kind",
                &[("\"continuous\"", "Continuous"), ("\"binary\"", "Binary (0/1)"), ("\"count\"", "Count")],
            ),
            columns("covariates", "Covariates", ANY, 1),
            choice(
                "method",
                "Method",
                &[("\"weighting\"", "Weighting"), ("\"doubly-robust\"", "Doubly robust"), ("\"matching\"", "Matching")],
            ),
            choice(
                "estimand",
                "Effect",
                &[("\"ate\"", "Average effect (ATE)"), ("\"att\"", "Effect on the treated (ATT)")],
            ),
            whole("ratio", "Matches per row", 1.0, 1.0).in_group(MORE).when("method", &["\"matching\""]),
            toggle("replace", "Match with replacement", false).in_group(MORE).when("method", &["\"matching\""]),
            choice_or(
                "caliper",
                "Caliper (SD)",
                &[("0.2", "0.2"), ("null", "None")],
                "Other",
                &number_kind(0.2, Some(0.0), None),
            )
            .in_group(MORE)
            .when("method", &["\"matching\""]),
            toggle("stabilized", "Stabilized weights", true)
                .in_group(MORE)
                .when("method", &["\"weighting\"", "\"doubly-robust\""]),
            bounded("trim", "Trim scores below", 0.0, 0.0, 0.49).in_group(MORE),
            choice("intervals", "Intervals", &[("\"sandwich\"", "Sandwich"), ("\"bootstrap\"", "Bootstrap")])
                .in_group(MORE),
            whole("replicates", "Bootstrap samples", 500.0, 10.0).in_group(MORE).when("intervals", &["\"bootstrap\""]),
            seed("seed").in_group(MORE).when("intervals", &["\"bootstrap\""]),
            choice("level", "Confidence", LEVELS).in_group(MORE),
            columns("subgroups", "Subgroups", ANY, 0).in_group(MORE),
        ],
    ),
    // Method comparison and stability
    form(
        "method-comparison",
        "Method comparison",
        "Method comparison and stability",
        "Deming and Passing–Bablok regression of two methods",
        &[
            column("reference", "Comparison method (X)", CONT),
            column("test", "Test method (Y)", CONT),
            toggle("deming", "Deming", true),
            toggle("passing_bablok", "Passing–Bablok", true),
            field("variance_ratio", "Error-variance ratio Y : X", number_kind(1.0, Some(0.0), None))
                .when("deming", &["true"]),
            choice("level", "Confidence", LEVELS),
        ],
    ),
    form(
        "shelf-life",
        "Shelf life",
        "Method comparison and stability",
        "How long a product stays within its limits (ICH Q1E)",
        &[
            column("time", "Time", CONT),
            column("response", "Response", CONT),
            optional_column("batch", "Batch", ANY),
            choice(
                "batches",
                "Batches are",
                &[("\"fixed\"", "Fixed (ICH Q1E pooling)"), ("\"random\"", "A random sample of batches")],
            )
            .when("batch", &["set"]),
            choice(
                "bound",
                "Bound for",
                &[("\"future-batch\"", "A future batch"), ("\"mean\"", "The mean of all batches")],
            )
            .when("batches", &["\"random\""]),
            choice(
                "time_unit",
                "Time unit",
                &[
                    ("\"months\"", "Months"),
                    ("\"weeks\"", "Weeks"),
                    ("\"days\"", "Days"),
                    ("\"years\"", "Years"),
                    ("\"none\"", "Not stated"),
                ],
            ),
            optional_number("lower", "Lower limit"),
            optional_number("upper", "Upper limit"),
            optional_number("horizon", "Longest time searched").in_group(MORE),
            bounded("pooling_alpha", "Poolability test level", 0.25, 0.01, 0.5).in_group(MORE),
            choice("level", "Confidence", LEVELS).in_group(MORE),
        ],
    ),
    // Predictive models
    form(
        "penalized-regression",
        "Penalized regression",
        "Predictive models",
        "Lasso, ridge and elastic net with a cross-validated penalty",
        &[
            RESPONSE,
            PREDICTORS,
            choice_or(
                "alpha",
                "Penalty",
                &[("1", "Lasso"), ("0", "Ridge")],
                "Elastic net α",
                &number_kind(0.5, Some(0.0), Some(1.0)),
            ),
            field("folds", "Folds", Kind::Number { start: Some(10.0), whole: true, min: Some(2.0), max: None })
                .in_group(MORE),
            seed("seed").in_group(MORE),
        ],
    ),
    form(
        "decision-tree",
        "Decision tree",
        "Predictive models",
        "Classification and regression trees with pruning",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, PREDICTORS]; [
            choice("criterion", "Split criterion", CRITERIA).in_group(MORE),
            whole("min_split", "Smallest node to split", 20.0, 2.0).in_group(MORE),
            whole("min_leaf", "Smallest leaf", 7.0, 1.0).in_group(MORE),
            whole("max_depth", "Maximum depth", 10.0, 1.0).in_group(MORE),
            choice(
                "pruning",
                "Pruning",
                &[("\"one-se\"", "One standard error"), ("\"minimum\"", "Minimum error"), ("\"none\"", "None")],
            )
            .in_group(MORE),
        ]),
    ),
    form(
        "random-forest",
        "Random forest",
        "Predictive models",
        "Many trees on bootstrap samples, with importance",
        with_validation!(NONE_FIRST; [RESPONSE, PREDICTORS]; [
            whole("trees", "Trees", 100.0, 1.0),
            choice_or("features_per_split", "Predictors per split", &[("0", "Automatic")], "Fixed", &whole_kind(2.0, 1.0))
                .in_group(MORE),
            field("sample_fraction", "Sample fraction", number_kind(1.0, Some(0.01), Some(1.0))).in_group(MORE),
            choice("criterion", "Split criterion", CRITERIA).in_group(MORE),
            whole("min_split", "Smallest node to split", 5.0, 2.0).in_group(MORE),
            whole("min_leaf", "Smallest leaf", 2.0, 1.0).in_group(MORE),
            whole("max_depth", "Maximum depth", 30.0, 1.0).in_group(MORE),
            seed("seed").in_group(MORE),
        ]),
    ),
    form(
        "boosted-trees",
        "Boosted trees",
        "Predictive models",
        "Gradient-boosted trees with early stopping",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, PREDICTORS]; [
            whole("rounds", "Rounds", 300.0, 1.0),
            field("learning_rate", "Learning rate", number_kind(0.1, Some(0.001), Some(1.0))),
            whole("max_depth", "Tree depth", 3.0, 1.0).in_group(MORE),
            whole("min_leaf", "Smallest leaf", 5.0, 1.0).in_group(MORE),
            field("lambda", "L2 penalty", number_kind(1.0, Some(0.0), None)).in_group(MORE),
            field("subsample", "Row share per round", number_kind(0.8, Some(0.01), Some(1.0))).in_group(MORE),
            whole("early_stopping", "Stop after rounds without gain", 20.0, 0.0).in_group(MORE),
            choice("loss", "Loss (continuous response)", &[("\"squared\"", "Squared"), ("\"absolute\"", "Absolute")])
                .in_group(MORE),
            seed("seed").in_group(MORE),
        ]),
    ),
    form(
        "partial-least-squares",
        "Partial least squares",
        "Predictive models",
        "PLS regression and PLS-DA with the number of factors chosen",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, columns("predictors", "Predictors", CONT, 1)]; [
            choice_or("factors", "Factors", &[("null", "Chosen by validation")], "Fixed", &whole_kind(2.0, 1.0)),
            whole("max_factors", "Most factors", 10.0, 1.0).in_group(MORE),
            choice("algorithm", "Algorithm", &[("\"simpls\"", "SIMPLS"), ("\"nipals\"", "NIPALS")]).in_group(MORE),
            toggle("scale", "Standardize predictors", true).in_group(MORE),
        ]),
    ),
    form(
        "support-vector-machine",
        "Support vector machine",
        "Predictive models",
        "Classes or a measurement by support vectors, with tuning",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, PREDICTORS]; [
            choice("kernel", "Kernel", &[("\"radial\"", "Radial"), ("\"polynomial\"", "Polynomial"), ("\"linear\"", "Linear")]),
            field("degree", "Degree", Kind::Number { start: Some(3.0), whole: true, min: Some(1.0), max: Some(10.0) })
                .when("kernel", &["\"polynomial\""]),
            choice_or("cost", "Cost C", &[("null", "Tuned")], "Fixed", &number_kind(1.0, Some(0.0), None)).in_group(MORE),
            choice_or("gamma", "γ", &[("null", "Tuned")], "Fixed", &number_kind(0.1, Some(0.0), None))
                .in_group(MORE)
                .when("kernel", &["\"radial\"", "\"polynomial\""]),
            field("epsilon", "ε (regression)", number_kind(0.1, Some(0.0), None)).in_group(MORE),
            seed("seed").in_group(MORE),
        ]),
    ),
    form(
        "adaptive-splines",
        "Adaptive regression splines",
        "Predictive models",
        "A model of hinge functions and their interactions",
        with_validation!(NONE_FIRST; [column("response", "Response", CONT), PREDICTORS]; [
            field("degree", "Interaction degree", Kind::Number { start: Some(2.0), whole: true, min: Some(1.0), max: Some(5.0) }),
            columns("linear", "Linear only", CONT, 0).in_group(MORE),
            choice_or("max_terms", "Most terms", &[("0", "Automatic")], "Fixed", &whole_kind(21.0, 2.0)).in_group(MORE),
            choice_or("penalty", "Penalty per knot", &[("null", "Automatic")], "Fixed", &number_kind(3.0, Some(0.0), None))
                .in_group(MORE),
            field("threshold", "Smallest R² gain", number_kind(0.001, Some(0.0), Some(0.999))).in_group(MORE),
            choice_or("min_span", "Rows between knots", &[("0", "Automatic")], "Fixed", &whole_kind(1.0, 1.0)).in_group(MORE),
            choice_or("end_span", "Rows beyond end knots", &[("0", "Automatic")], "Fixed", &whole_kind(1.0, 1.0)).in_group(MORE),
        ]),
    ),
    form(
        "neural-network",
        "Neural network",
        "Predictive models",
        "One or two hidden layers, with a tuned penalty",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, PREDICTORS]; [
            field("hidden", "Hidden nodes per layer", Kind::Numbers),
            choice(
                "activation",
                "Activation",
                &[("\"tanh\"", "tanh"), ("\"logistic\"", "Logistic"), ("\"relu\"", "ReLU"), ("\"identity\"", "Identity")],
            ),
            choice_or("penalty", "Penalty", &[("null", "Tuned")], "Fixed", &number_kind(0.01, Some(0.0), None)).in_group(MORE),
            choice("solver", "Solver", &[("null", "Automatic"), ("\"lbfgs\"", "L-BFGS"), ("\"adam\"", "Adam")]).in_group(MORE),
            whole("starts", "Random starts", 3.0, 1.0).in_group(MORE),
            whole("max_iter", "Maximum iterations", 2000.0, 1.0).in_group(MORE),
            seed("seed").in_group(MORE),
        ]),
    ),
    form(
        "gaussian-process",
        "Gaussian process",
        "Predictive models",
        "A smooth surface through the data, with its uncertainty",
        with_validation!(NONE_FIRST; [column("response", "Response", CONT), PREDICTORS]; [
            choice("kernel", "Kernel", &[("\"matern52\"", "Matérn 5/2"), ("\"squared-exponential\"", "Squared exponential")]),
            choice_or("nugget", "Nugget", &[("null", "Estimated")], "Fixed", &number_kind(1e-6, Some(0.0), None)).in_group(MORE),
            whole("starts", "Likelihood starts", 10.0, 1.0).in_group(MORE),
            seed("seed").in_group(MORE),
        ]),
    ),
    // Compare and optimize
    form(
        "model-comparison",
        "Compare models",
        "Compare and optimize",
        "Fit measures of saved prediction columns side by side",
        &[
            RESPONSE,
            columns("models", "Prediction columns", CONT, 1),
            field("event", "Event", Kind::Levels { of: "response", many: false }),
            optional_column("validation", "Role column", ANY),
        ],
    ),
    form(
        "model-search",
        "Model search",
        "Compare and optimize",
        "Fit every suitable predictive model and rank them",
        with_validation!(HOLDOUT_FIRST; [RESPONSE, PREDICTORS]; [
            choices(
                "models",
                "Models",
                MODEL_KINDS,
                &[
                    "\"decision-tree\"",
                    "\"random-forest\"",
                    "\"boosted-trees\"",
                    "\"neural-network\"",
                    "\"support-vector-machine\"",
                    "\"adaptive-splines\"",
                    "\"partial-least-squares\"",
                    "\"discriminant\"",
                ],
            ),
            seed("seed").in_group(MORE),
            field("repeats", "Repeats", Kind::Number { start: Some(1.0), whole: true, min: Some(1.0), max: Some(50.0) })
                .in_group(MORE),
            toggle("nested", "Nested tuning", false).in_group(MORE),
        ]),
    ),
    Form {
        analysis: "several-responses",
        title: "Several responses",
        section: "Compare and optimize",
        summary: "Models of several responses, desirability, best settings and simulation",
        fields: &[
            columns("responses", "Responses", CONT, 1),
            columns("predictors", "Factors", ANY, 1),
            choice(
                "model",
                "Model",
                &[
                    ("\"quadratic\"", "Full quadratic"),
                    ("\"interactions\"", "Main effects and interactions"),
                    ("\"main-effects\"", "Main effects"),
                ],
            ),
            field("goals", "Goals", Kind::Rows { fields: GOAL, min: 0 }),
            field("settings", "Settings", Kind::ValuePerColumn { of: "predictors" }).in_group(MORE),
            field("constraints", "Constraints", Kind::Text("")).in_group(MORE),
            choice(
                "selection.direction",
                "Select terms",
                &[
                    ("null", "Off"),
                    ("\"mixed\"", "Mixed stepwise"),
                    ("\"forward\"", "Forward"),
                    ("\"backward\"", "Backward"),
                ],
            )
            .in_group("Term selection"),
            choice("selection.criterion", "Criterion", STEP_CRITERIA)
                .in_group("Term selection")
                .when("selection.direction", STEPPING),
            bounded("selection.enter", "p to enter", 0.15, 0.0, 1.0)
                .in_group("Term selection")
                .when("selection.criterion", &["\"p-value\""]),
            bounded("selection.remove", "p to remove", 0.15, 0.0, 1.0)
                .in_group("Term selection")
                .when("selection.criterion", &["\"p-value\""]),
            choice("selection.heredity", "Heredity", HEREDITY)
                .in_group("Term selection")
                .when("selection.direction", STEPPING),
            field("simulation.runs", "Runs", Kind::Number { start: None, whole: true, min: Some(1.0), max: None })
                .in_group("Simulation"),
            seed("simulation.seed").in_group("Simulation").when("simulation.runs", &["set"]),
            field("simulation.factors", "Factor variation", Kind::Rows { fields: VARIATION, min: 0 })
                .in_group("Simulation")
                .when("simulation.runs", &["set"]),
            field("simulation.noise", "Response noise SD", Kind::Numbers)
                .in_group("Simulation")
                .when("simulation.runs", &["set"]),
            field("simulation.lower_spec", "Lower specs", Kind::Numbers)
                .in_group("Simulation")
                .when("simulation.runs", &["set"]),
            field("simulation.upper_spec", "Upper specs", Kind::Numbers)
                .in_group("Simulation")
                .when("simulation.runs", &["set"]),
            field("simulation.region", "Region (low, high per factor)", Kind::Pairs("Low", "High"))
                .in_group("Simulation")
                .when("simulation.runs", &["set"]),
        ],
        fixed: &[],
        rules: &[Rule { when: When { key: "selection.direction", is: &["null"] }, key: "selection", to: "null" }],
    },
    // Bayesian
    form(
        "bayesian-estimation",
        "Bayesian estimation",
        "Bayesian",
        "Posterior of a mean, proportion or rate, one group or two",
        &[
            choice(
                "parameter",
                "Estimate",
                &[("\"mean\"", "Mean"), ("\"proportion\"", "Proportion"), ("\"rate\"", "Rate")],
            ),
            RESPONSE,
            field("event", "Event", Kind::Levels { of: "response", many: false })
                .when("parameter", &["\"proportion\""]),
            optional_column("denominator", "Trials", CONT).when("parameter", &["\"proportion\""]),
            optional_column("denominator", "Exposure", CONT).when("parameter", &["\"rate\""]),
            optional_column("group", "Groups (two)", CAT),
            optional_column("second", "Paired with", CONT).when("parameter", &["\"mean\""]),
            optional_column("frequency", "Frequency", CONT).in_group(MORE),
            toggle("equal_variances", "Equal variances", false).in_group(MORE).when("parameter", &["\"mean\""]),
            choice(
                "contrast",
                "Contrast",
                &[("\"difference\"", "Difference"), ("\"ratio\"", "Ratio"), ("\"odds-ratio\"", "Odds ratio")],
            )
            .in_group(MORE)
            .when("parameter", &["\"proportion\""]),
            choice("contrast", "Contrast", &[("\"difference\"", "Difference"), ("\"ratio\"", "Ratio")])
                .in_group(MORE)
                .when("parameter", &["\"rate\""]),
            choice(
                "prior",
                "Prior",
                &[("\"default\"", "Default"), ("\"flat\"", "Flat"), ("\"informative\"", "Informative")],
            )
            .in_group(MORE),
            optional_number("prior_mean", "Prior mean").required().in_group(MORE).when("prior", &["\"informative\""]),
            optional_number("prior_spread", "Prior spread")
                .required()
                .in_group(MORE)
                .when("prior", &["\"informative\""]),
            optional_number("reference", "Reference value").in_group(MORE),
            field("rope", "Equivalence range", Kind::Numbers).in_group(MORE),
            choice("level", "Credible level", LEVELS).in_group(MORE),
        ],
    ),
    form(
        "bayes-factor",
        "Bayes factor tests",
        "Bayesian",
        "Evidence for or against no effect",
        &[
            choice(
                "test",
                "Test",
                &[
                    ("\"one-sample\"", "One-sample"),
                    ("\"paired\"", "Paired"),
                    ("\"two-sample\"", "Two groups"),
                    ("\"correlation\"", "Correlation"),
                    ("\"contingency\"", "Contingency table"),
                ],
            ),
            column("first", "Column", CONT).when("test", &["\"one-sample\""]),
            number("null", "Hypothesized mean", 0.0).when("test", &["\"one-sample\""]),
            column("first", "First", CONT).when("test", &["\"paired\""]),
            column("second", "Second", CONT).when("test", &["\"paired\""]),
            column("first", "Response", CONT).when("test", &["\"two-sample\""]),
            column("second", "Groups", CAT).when("test", &["\"two-sample\""]),
            column("first", "X", CONT).when("test", &["\"correlation\""]),
            column("second", "Y", CONT).when("test", &["\"correlation\""]),
            column("first", "Rows", CAT).when("test", &["\"contingency\""]),
            column("second", "Columns", CAT).when("test", &["\"contingency\""]),
            optional_column("frequency", "Frequency", CONT).when("test", &["\"contingency\""]),
            choice(
                "sampling",
                "Sampling",
                &[
                    ("\"joint-multinomial\"", "Joint multinomial"),
                    ("\"poisson\"", "Poisson"),
                    ("\"fixed-rows\"", "Fixed row totals"),
                    ("\"fixed-columns\"", "Fixed column totals"),
                ],
            )
            .in_group(MORE)
            .when("test", &["\"contingency\""]),
            choice(
                "direction",
                "Alternative",
                &[("\"two-sided\"", "Two-sided"), ("\"greater\"", "Greater"), ("\"less\"", "Less")],
            )
            .when("test", &["\"one-sample\"", "\"paired\"", "\"two-sample\"", "\"correlation\""]),
            optional_number("scale", "Prior scale").in_group(MORE),
            choice("level", "Credible level", LEVELS).in_group(MORE),
        ],
    ),
    form(
        "bayesian-linear-model",
        "Bayesian linear model or ANOVA",
        "Bayesian",
        "Every combination of effects compared, with model averaging",
        &[
            column("response", "Response", CONT),
            PREDICTORS,
            EFFECTS,
            choice(
                "continuous_prior",
                "Coefficient prior",
                &[("\"zellner-siow\"", "Zellner–Siow"), ("\"hyper-g\"", "Hyper-g")],
            )
            .in_group(MORE),
            optional_number("continuous_scale", "Prior scale").in_group(MORE),
            field("categorical_scale", "Prior scale (categorical)", number_kind(0.5, Some(0.0), None)).in_group(MORE),
            choice("model_prior", "Model prior", &[("\"uniform\"", "Uniform"), ("\"beta-binomial\"", "Beta-binomial")])
                .in_group(MORE),
            toggle("full_model_only", "Full model only", false).in_group(MORE),
            whole("draws", "Draws", 10_000.0, 100.0).in_group(MORE),
            seed("seed").in_group(MORE),
            choice("level", "Credible level", LEVELS).in_group(MORE),
        ],
    ),
    form(
        "bayesian-model",
        "Bayesian regression or hierarchical model",
        "Bayesian",
        "Regression with group effects, fitted by simulation",
        &[
            choice(
                "family",
                "Response distribution",
                &[
                    ("\"normal\"", "Normal"),
                    ("\"binomial\"", "Binomial"),
                    ("\"poisson\"", "Poisson"),
                    ("\"negative-binomial\"", "Negative binomial"),
                ],
            ),
            RESPONSE,
            optional_column("trials", "Trials", CONT).when("family", &["\"binomial\""]),
            optional_column("known_sd", "Known SD", CONT).when("family", &["\"normal\""]),
            columns("predictors", "Predictors", ANY, 0),
            EFFECTS,
            field("random", "Group effects", Kind::Rows { fields: RANDOM_BAYES, min: 0 }),
            optional_column("offset", "Offset", CONT)
                .in_group(MORE)
                .when("family", &["\"binomial\"", "\"poisson\"", "\"negative-binomial\""]),
            choice(
                "coefficient_prior",
                "Coefficient prior",
                &[("\"normal\"", "Normal"), ("\"student-t\"", "Student t"), ("\"cauchy\"", "Cauchy")],
            )
            .in_group("Priors"),
            field("coefficient_df", "Degrees of freedom", number_kind(3.0, Some(0.1), None))
                .in_group("Priors")
                .when("coefficient_prior", &["\"student-t\""]),
            field("coefficient_scale", "Coefficient scale", number_kind(2.5, Some(0.0), None)).in_group("Priors"),
            optional_number("intercept_location", "Intercept location").in_group("Priors"),
            field("intercept_scale", "Intercept scale", number_kind(2.5, Some(0.0), None)).in_group("Priors"),
            choice(
                "sd_prior",
                "SD prior",
                &[
                    ("\"exponential\"", "Exponential"),
                    ("\"half-normal\"", "Half-normal"),
                    ("\"half-t3\"", "Half-t (3 df)"),
                    ("\"half-cauchy\"", "Half-Cauchy"),
                ],
            )
            .in_group("Priors"),
            field("sd_scale", "SD scale", number_kind(1.0, Some(0.0), None)).in_group("Priors"),
            toggle("autoscale", "Scale priors to the data", true).in_group("Priors"),
            whole("chains", "Chains", 4.0, 1.0).in_group("Sampling"),
            whole("warmup", "Warm-up draws", 1000.0, 20.0).in_group("Sampling"),
            whole("draws", "Draws per chain", 1000.0, 20.0).in_group("Sampling"),
            field("target_accept", "Target acceptance", number_kind(0.8, Some(0.5), Some(0.999))).in_group("Sampling"),
            seed("seed").in_group("Sampling"),
            field("plot_parameter", "Parameter plotted", Kind::Text("")).in_group(MORE),
            choice("level", "Credible level", LEVELS).in_group(MORE),
        ],
    ),
];

/// The step directions of a term selection (not off).
const STEPPING: &[&str] = &["\"mixed\"", "\"forward\"", "\"backward\""];

/// One response's goal in a several-responses report.
const GOAL: &[Field] = &[
    choice(
        "goal",
        "Goal",
        &[
            ("\"maximize\"", "Maximize"),
            ("\"minimize\"", "Minimize"),
            ("\"target\"", "Hit a target"),
            ("\"none\"", "None"),
        ],
    ),
    optional_number("low", "Low"),
    optional_number("target", "Target").required().when("goal", &["\"target\""]),
    optional_number("high", "High"),
    number("shape", "Shape", 1.0),
    number("shape_above", "Shape above target", 1.0).when("goal", &["\"target\""]),
    number("importance", "Importance", 1.0),
];

/// One factor's variation in a simulation.
const VARIATION: &[Field] = &[
    choice(
        "distribution",
        "Variation",
        &[
            ("\"fixed\"", "Fixed"),
            ("\"normal\"", "Normal"),
            ("\"uniform\"", "Uniform"),
            ("\"triangular\"", "Triangular"),
        ],
    ),
    number("spread", "Spread", 0.0),
];

/// A random effect of a mixed model.
const RANDOM_MIXED: &[Field] = &[
    column("group", "Grouping", ANY),
    columns("within", "Nested in", ANY, 0),
    toggle("intercept", "Intercept", true),
    columns("slopes", "Slopes", ANY, 0),
    toggle("correlated", "Correlated", true),
];

/// A group effect of a Bayesian model.
const RANDOM_BAYES: &[Field] = &[
    column("group", "Grouping", ANY),
    columns("within", "Nested in", ANY, 0),
    toggle("intercept", "Intercept", true),
    columns("slopes", "Slopes", ANY, 0),
];

/// A parameter of a nonlinear curve.
const PARAMETER: &[Field] = &[
    field("name", "Name", Kind::Text("")).required(),
    optional_number("start", "Start"),
    optional_number("lower", "Lower bound"),
    optional_number("upper", "Upper bound"),
    toggle("shared", "Shared across data sets", true),
];

/// The built-in curves, then an own formula.
const CURVES: &[(&str, &str)] = &[
    ("\"logistic3\"", "Logistic (3 parameters)"),
    ("\"logistic4\"", "Logistic (4 parameters)"),
    ("\"logistic5\"", "Logistic (5 parameters)"),
    ("\"dose_response_log\"", "Dose–response, log dose"),
    ("\"dose_response\"", "Dose–response"),
    ("\"exponential\"", "Exponential"),
    ("\"exponential_asymptote\"", "Exponential to an asymptote"),
    ("\"two_exponentials\"", "Two exponentials"),
    ("\"gompertz\"", "Gompertz"),
    ("\"weibull_growth\"", "Weibull growth"),
    ("\"beta_growth\"", "Beta growth"),
    ("\"michaelis_menten\"", "Michaelis–Menten"),
    ("\"power\"", "Power"),
    ("\"rational\"", "Rational"),
    ("\"line\"", "Straight line"),
    ("\"segmented\"", "Segmented line"),
    ("\"gaussian_peak\"", "Gaussian peak"),
    ("\"lorentzian_peak\"", "Lorentzian peak"),
    ("null", "Formula"),
];

/// The built-in curves' values.
const CURVE_KEYS: &[&str] = &[
    "\"logistic3\"",
    "\"logistic4\"",
    "\"logistic5\"",
    "\"dose_response_log\"",
    "\"dose_response\"",
    "\"exponential\"",
    "\"exponential_asymptote\"",
    "\"two_exponentials\"",
    "\"gompertz\"",
    "\"weibull_growth\"",
    "\"beta_growth\"",
    "\"michaelis_menten\"",
    "\"power\"",
    "\"rational\"",
    "\"line\"",
    "\"segmented\"",
    "\"gaussian_peak\"",
    "\"lorentzian_peak\"",
];

/// A second curve to compare with: none, or a built-in curve.
const COMPARE: [(&str, &str); 19] = {
    let mut out = [("null", "None"); 19];
    let mut i = 0;
    while i < 18 {
        out[i + 1] = CURVES[i];
        i += 1;
    }
    out
};

/// The models a model search can fit.
const MODEL_KINDS: &[(&str, &str)] = &[
    ("\"decision-tree\"", "Decision tree"),
    ("\"random-forest\"", "Random forest"),
    ("\"boosted-trees\"", "Boosted trees"),
    ("\"neural-network\"", "Neural network"),
    ("\"support-vector-machine\"", "Support vector machine"),
    ("\"adaptive-splines\"", "Adaptive regression splines"),
    ("\"partial-least-squares\"", "Partial least squares"),
    ("\"discriminant\"", "Discriminant analysis"),
];

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{find, settings_from_values};

    fn table(name: &str) -> stat_data::DataTable {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with(name)).expect("sample");
        (info.build)().table
    }

    #[test]
    fn link_choices_follow_the_family() {
        let t = table("Customer churn");
        let f = find("generalized-linear-model").unwrap();
        let s = settings_from_values(
            f,
            &t,
            &json!({ "response": "Support calls", "predictors": ["Tenure (months)"],
            "family": "poisson", "link": "identity" }),
        )
        .unwrap();
        assert_eq!(s["link"], "identity");
        let e = settings_from_values(
            f,
            &t,
            &json!({ "response": "Churned", "predictors": ["Tenure (months)"],
            "family": "binomial", "link": "identity" }),
        )
        .unwrap_err();
        assert!(e.0.contains("Link"), "{e}");
        let s =
            settings_from_values(f, &t, &json!({ "response": "Churned", "predictors": ["Tenure (months)"] })).unwrap();
        assert_eq!(s["family"], "binomial");
        assert!(s["link"].is_null(), "the family's own link by default: {s}");
    }

    #[test]
    fn a_formula_replaces_the_curve() {
        let t = table("Seedling growth");
        let f = find("nonlinear-regression").unwrap();
        let s = settings_from_values(f, &t, &json!({ "response": "Height (cm)", "predictor": "Day" })).unwrap();
        assert_eq!(s["form"], "logistic3");
        assert_eq!(s["predictor"], "Day");
        let values = json!({ "response": "Height (cm)", "form": null, "formula": "a * (1 - exp(-b * Day))",
            "parameters": [{ "name": "a", "start": 30 }, { "name": "b", "start": 0.1 }] });
        let s = settings_from_values(f, &t, &values).unwrap();
        assert_eq!(s["formula"], "a * (1 - exp(-b * Day))");
        assert!(s.get("predictor").is_none(), "{s}");
        let e = settings_from_values(f, &t, &json!({ "response": "Height (cm)", "form": null })).unwrap_err();
        assert!(e.0.contains("formula"), "{e}");
    }

    #[test]
    fn term_selection_and_simulation_are_off_until_chosen() {
        let t = table("Coating formulation");
        let f = find("several-responses").unwrap();
        let base = json!({ "responses": ["Hardness", "Gloss"], "predictors": ["Temperature (°C)", "Time (min)"] });
        let s = settings_from_values(f, &t, &base).unwrap();
        assert!(s["selection"].is_null(), "{s}");
        assert!(s.get("simulation").is_none(), "{s}");
        let mut on = base.clone();
        on["selection"] = json!({ "direction": "forward", "criterion": "aic" });
        on["simulation"] = json!({ "runs": 500 });
        let s = settings_from_values(f, &t, &on).unwrap();
        assert_eq!(s["selection"]["direction"], "forward");
        assert_eq!(s["selection"]["heredity"], "strong");
        assert!(s["selection"].get("enter").is_none(), "no p-values with AIC: {s}");
        assert_eq!(s["simulation"]["runs"], 500.0);
        assert_eq!(s["simulation"]["seed"], 1.0);
    }

    #[test]
    fn predictive_models_start_with_the_dialogs_validation() {
        let t = table("Loan applications");
        let values = json!({ "response": "Outcome", "predictors": ["Age"] });
        let tree = settings_from_values(find("decision-tree").unwrap(), &t, &values).unwrap();
        assert_eq!(
            tree["validation"],
            json!({ "method": "holdout", "validation": 0.25, "test": 0.0, "seed": 1.0, "stratify": true })
        );
        let forest = settings_from_values(find("random-forest").unwrap(), &t, &values).unwrap();
        assert_eq!(forest["validation"], json!({ "method": "none" }));
    }
}

//! Forms of the Quality menu.
//!
//! Each mirrors its desktop dialog: the same settings, defaults and
//! conditions. A setting that takes a column or a number (units inspected,
//! samples taken) has a choice between the two (`size_from`, `samples_from`)
//! and two fields sharing the key, one shown for each answer; the choice
//! itself is not a setting the analysis reads.

use super::{
    ANY, CONT, Field, Form, Kind, Rule, When, choice, choice_or, choices, column, columns, field, form, number,
    optional_column, optional_number, toggle, whole,
};

// ---------------------------------------------------------------- shared pieces

const CONTROL: &str = "Control charts";
const CAPABILITY: &str = "Process capability";
const MEASUREMENT: &str = "Measurement systems";
const TOOLS: &str = "Problem-solving tools";

/// A number between `min` and `max`, starting at `start`.
const fn bounded(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// A confidence level typed as a fraction, as the dialogs take it.
const fn confidence(key: &'static str) -> Field {
    bounded(key, "Confidence", 0.95, 0.5, 0.999)
}

/// A whole number left empty unless the person types one, at least `min`.
const fn optional_whole(key: &'static str, label: &'static str, min: f64) -> Field {
    field(key, label, Kind::Number { start: None, whole: true, min: Some(min), max: None })
}

/// Where a column-or-number setting comes from.
const FROM: &[(&str, &str)] = &[("\"column\"", "From a column"), ("\"number\"", "Same for every row")];
const FROM_COLUMN: &[&str] = &["\"column\""];
const FROM_NUMBER: &[&str] = &["\"number\""];

// ---------------------------------------------------------------- control charts

const CHARTS: &[(&str, &str)] = &[
    ("\"individuals-moving-range\"", "Individuals and moving range"),
    ("\"mean-range\"", "X̄ and R"),
    ("\"mean-std-dev\"", "X̄ and S"),
    ("\"moving-average\"", "Moving average"),
    ("\"three-way-range\"", "Three-way (R)"),
    ("\"three-way-std-dev\"", "Three-way (S)"),
    ("\"zone\"", "Zone"),
    ("\"short-run\"", "Short-run Z and moving range"),
];
/// Charts of one value per point.
const INDIVIDUALS: &[&str] = &["\"individuals-moving-range\"", "\"short-run\""];
/// Charts that need subgroups.
const SUBGROUPED: &[&str] = &["\"mean-range\"", "\"mean-std-dev\"", "\"three-way-range\"", "\"three-way-std-dev\""];
/// Charts that take subgroups or single values.
const EITHER: &[&str] = &["\"moving-average\"", "\"zone\""];
/// Charts that take other σ multiples and standard values.
const BASIC: &[&str] = &["\"individuals-moving-range\"", "\"mean-range\"", "\"mean-std-dev\""];

const CONTROL_CHART: Form = form(
    "control-chart",
    "Control chart",
    CONTROL,
    "Shewhart charts with run rules",
    &[
        column("column", "Measurement", CONT),
        choice("chart", "Chart", CHARTS),
        optional_column("subgroup", "Subgroup ID", ANY).when(
            "chart",
            &[
                "\"mean-range\"",
                "\"mean-std-dev\"",
                "\"three-way-range\"",
                "\"three-way-std-dev\"",
                "\"moving-average\"",
                "\"zone\"",
            ],
        ),
        whole("subgroup_size", "Subgroup size", 5.0, 2.0).when("chart", SUBGROUPED),
        whole("subgroup_size", "Subgroup size", 5.0, 1.0).when("chart", EITHER),
        column("part", "Part number", ANY).when("chart", &["\"short-run\""]),
        optional_column("phase", "Phase", ANY),
        optional_column("label", "Point label", ANY),
        whole("span", "Moving-average span", 5.0, 2.0).in_group("Limits").when("chart", &["\"moving-average\""]),
        bounded("sigma_multiple", "Limits at σ", 3.0, 0.5, 6.0).in_group("Limits").when("chart", BASIC),
        whole("range_span", "Values per moving range", 2.0, 2.0)
            .in_group("Limits")
            .when("chart", &["\"individuals-moving-range\""]),
        optional_number("standard.center", "Standard center").in_group("Limits").when("chart", BASIC),
        optional_number("standard.sigma", "Standard σ").in_group("Limits").when("chart", BASIC),
        optional_whole("last.count", "Show last subgroups", 2.0).in_group("Limits"),
        choice("last.limits_from", "Limits from", &[("\"all\"", "All subgroups"), ("\"last\"", "Subgroups shown")])
            .in_group("Limits")
            .when("last.count", &["set"]),
    ],
)
.rules(&[Rule { when: When { key: "chart", is: INDIVIDUALS }, key: "subgroup_size", to: "1" }]);

const ATTRIBUTE_CHARTS: &[(&str, &str)] = &[
    ("\"p\"", "p (fraction nonconforming)"),
    ("\"np\"", "np (number nonconforming)"),
    ("\"c\"", "c (nonconformities)"),
    ("\"u\"", "u (nonconformities per unit)"),
    ("\"laney-p\"", "Laney p′"),
    ("\"laney-u\"", "Laney u′"),
    ("\"g\"", "g (units between events)"),
    ("\"t\"", "t (time between events)"),
];
const SIZED: &[&str] = &["\"p\"", "\"np\"", "\"u\"", "\"laney-p\"", "\"laney-u\""];

const ATTRIBUTE_CHART: Form = form(
    "attribute-chart",
    "Count and rare-event chart",
    CONTROL,
    "p, np, c, u, Laney p′ and u′, g and t charts",
    &[
        choice("chart", "Chart", ATTRIBUTE_CHARTS),
        column("count", "Count", CONT),
        choice("size_from", "Units inspected", FROM).when("chart", SIZED),
        column("size", "Units column", CONT).when("size_from", FROM_COLUMN),
        bounded("size", "Units per subgroup", 50.0, 1.0, 1e9).when("size_from", FROM_NUMBER),
        optional_column("phase", "Phase", ANY),
        choice("rules", "Run rules", &[("[1]", "Outside the limits only"), ("[1,2,3,4,5,6,7,8]", "All rules")]),
    ],
);

const EWMA_CHART: Form = form(
    "ewma-chart",
    "EWMA chart",
    CONTROL,
    "Exponentially weighted moving average",
    &[
        column("column", "Measurement", CONT),
        bounded("lambda", "Weight λ", 0.2, 0.01, 1.0),
        bounded("width", "Limit width L", 3.0, 0.5, 5.0),
        optional_number("target_mean", "Target mean").in_group("Known target"),
        field("target_sigma", "Target σ", Kind::Number { start: None, whole: false, min: Some(1e-9), max: None })
            .in_group("Known target"),
    ],
);

const CUSUM_CHART: Form = form(
    "cusum-chart",
    "CUSUM chart",
    CONTROL,
    "Cumulative sums of deviations from target",
    &[
        column("column", "Measurement", CONT),
        bounded("k", "Reference k (σ)", 0.5, 0.0, 3.0),
        bounded("h", "Decision h (σ)", 5.0, 0.5, 20.0),
        optional_number("target_mean", "Target mean").in_group("Known target"),
        field("target_sigma", "Target σ", Kind::Number { start: None, whole: false, min: Some(1e-9), max: None })
            .in_group("Known target"),
    ],
);

const MULTIVARIATE_CHART: Form = form(
    "multivariate-chart",
    "Multivariate control chart",
    CONTROL,
    "Hotelling T², generalized variance and MEWMA charts",
    &[
        choice(
            "chart",
            "Chart",
            &[
                ("\"hotelling-t2\"", "Hotelling T²"),
                ("\"generalized-variance\"", "Generalized variance |S|"),
                ("\"mewma\"", "MEWMA"),
            ],
        ),
        columns("columns", "Measurements", CONT, 2),
        optional_column("subgroup", "Subgroup ID", ANY)
            .when("chart", &["\"hotelling-t2\"", "\"generalized-variance\""]),
        whole("subgroup_size", "Subgroup size", 1.0, 1.0).when("subgroup", &["unset"]),
        optional_column("label", "Point label", ANY),
        optional_whole("reference", "Reference points", 3.0).in_group("Limits"),
        bounded("alpha", "False-alarm α", 0.0027, 1e-6, 0.2).in_group("Limits").when("chart", &["\"hotelling-t2\""]),
        bounded("lambda", "Weight λ", 0.1, 0.01, 1.0).in_group("Limits").when("chart", &["\"mewma\""]),
        choice("mewma_from", "Limit from", &[("\"arl\"", "Run length"), ("\"value\"", "Value H")])
            .in_group("Limits")
            .when("chart", &["\"mewma\""]),
        bounded("mewma_arl", "In-control run length", 200.0, 10.0, 2000.0)
            .in_group("Limits")
            .when("mewma_from", &["\"arl\""]),
        bounded("mewma_limit", "Upper limit H", 10.0, 0.01, 1e6).in_group("Limits").when("mewma_from", &["\"value\""]),
    ],
)
.rules(&[Rule { when: When { key: "chart", is: &["\"mewma\""] }, key: "subgroup_size", to: "1" }]);

const PCA_CHART: Form = form(
    "pca-chart",
    "Principal-components control chart",
    CONTROL,
    "T² and squared prediction error from a principal-components model",
    &[
        columns("columns", "Measurements", CONT, 2),
        optional_column("label", "Point label", ANY),
        optional_whole("reference", "Reference rows", 3.0),
        toggle("standardize", "Standardize", true).in_group("Model"),
        choice_or(
            "components",
            "Components",
            &[("null", "By cross-validation")],
            "Number",
            &Kind::Number { start: Some(2.0), whole: true, min: Some(1.0), max: None },
        )
        .in_group("Model"),
        whole("folds", "Folds", 7.0, 2.0).in_group("Model"),
        bounded("alpha", "False-alarm α", 0.0027, 1e-6, 0.2).in_group("Model"),
        choice(
            "spe_limit",
            "SPE limit",
            &[("\"jackson-mudholkar\"", "Jackson–Mudholkar"), ("\"scaled-chi-square\"", "Scaled χ² (Box)")],
        )
        .in_group("Model"),
    ],
);

const READINGS: &[(&str, &str)] =
    &[("\"counts\"", "Counts"), ("\"positives\"", "Positives out of samples"), ("\"continuous\"", "Continuous")];
const COUNT_FAMILIES: &[(&str, &str)] = &[
    ("null", "Best by AIC"),
    ("\"poisson\"", "Poisson"),
    ("\"negative-binomial\"", "Negative binomial"),
    ("\"zero-inflated-poisson\"", "Zero-inflated Poisson"),
    ("\"zero-inflated-negative-binomial\"", "Zero-inflated negative binomial"),
];
const POSITIVE_FAMILIES: &[(&str, &str)] =
    &[("null", "Best by AIC"), ("\"binomial\"", "Binomial"), ("\"beta-binomial\"", "Beta-binomial")];
const CONTINUOUS_FAMILIES: &[(&str, &str)] = &[
    ("null", "Best by AIC"),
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
const QUANTILES: &[&str] = &["\"quantiles\""];
const SIGMA: &[&str] = &["\"sigma\""];

const MONITORING_LIMITS: Form = form(
    "monitoring-limits",
    "Monitoring alert and action limits",
    CONTROL,
    "Alert and action levels for monitoring readings, with early-warning rules",
    &[
        choice("readings", "Readings", READINGS),
        column("value", "Reading", CONT),
        choice("samples_from", "Samples taken", FROM).when("readings", &["\"positives\""]),
        column("samples", "Samples column", CONT).when("samples_from", FROM_COLUMN),
        bounded("samples", "Samples per reading", 5.0, 1.0, 1e6).when("samples_from", FROM_NUMBER),
        optional_column("location", "Location", ANY),
        optional_column("order", "Time order", CONT),
        choice_or(
            "limits_by",
            "Levels for",
            &[("\"all\"", "All locations"), ("\"location\"", "Each location")],
            "Each level of",
            &Kind::Column(ANY),
        ),
        choice(
            "levels",
            "Levels from",
            &[
                ("\"quantiles\"", "Fitted quantiles"),
                ("\"sigma\"", "Mean + k SD"),
                ("\"typed\"", "Typed in"),
                ("\"columns\"", "Columns"),
            ],
        )
        .in_group("Levels"),
        bounded("alert", "Alert probability", 0.975, 0.5, 0.9999).in_group("Levels").when("levels", QUANTILES),
        bounded("action", "Action probability", 0.9985, 0.5, 0.99999).in_group("Levels").when("levels", QUANTILES),
        bounded("alert", "Alert k", 2.0, 0.5, 10.0).in_group("Levels").when("levels", SIGMA),
        bounded("action", "Action k", 3.0, 0.5, 10.0).in_group("Levels").when("levels", SIGMA),
        column("alert", "Alert column", CONT).in_group("Levels").when("levels", &["\"columns\""]),
        column("action", "Action column", CONT).in_group("Levels").when("levels", &["\"columns\""]),
        field(
            "typed",
            "Levels by group",
            Kind::Rows {
                fields: &[
                    field("group", "Group", Kind::Text("")),
                    number("alert", "Alert", 1.0).required(),
                    number("action", "Action", 5.0).required(),
                ],
                min: 1,
            },
        )
        .required()
        .in_group("Levels")
        .when("levels", &["\"typed\""]),
        choice("family", "Distribution", COUNT_FAMILIES).in_group("Levels").when("readings", &["\"counts\""]),
        choice("family", "Distribution", POSITIVE_FAMILIES).in_group("Levels").when("readings", &["\"positives\""]),
        choice("family", "Distribution", CONTINUOUS_FAMILIES).in_group("Levels").when("readings", &["\"continuous\""]),
        choice_or(
            "alerts_in_window",
            "Alerts in window",
            &[("[2,5]", "2 in 5 readings"), ("false", "Off")],
            "n, m",
            &Kind::Numbers,
        )
        .in_group("Warnings"),
        choice_or(
            "rising_run",
            "Rising run",
            &[("3", "3 increases"), ("false", "Off")],
            "Increases",
            &Kind::Number { start: Some(3.0), whole: true, min: Some(2.0), max: Some(20.0) },
        )
        .in_group("Warnings"),
        toggle("signals_only", "Only locations with a signal", false).in_group("Warnings"),
    ],
);

// ---------------------------------------------------------------- capability

/// The process models other than normal.
const NON_NORMAL: &[&str] = &[
    "\"best-fit\"",
    "\"johnson\"",
    "\"nonparametric\"",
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
    "\"folded-normal\"",
];

const PROCESS_CAPABILITY: Form = form(
    "process-capability",
    "Process capability",
    CAPABILITY,
    "Capability indices against specification limits, normal or not",
    &[
        column("column", "Measurement", CONT),
        optional_column("by", "By group", ANY),
        optional_number("lower", "Lower limit"),
        optional_number("target", "Target"),
        optional_number("upper", "Upper limit"),
        choice(
            "within",
            "Within σ from",
            &[
                ("\"moving-range\"", "Moving ranges"),
                ("\"average-range\"", "Average range"),
                ("\"pooled-sd\"", "Pooled SD"),
            ],
        ),
        whole("subgroup_size", "Subgroup size", 5.0, 2.0).when("within", &["\"average-range\"", "\"pooled-sd\""]),
        choice(
            "distribution",
            "Distribution",
            &[
                ("\"normal\"", "Normal"),
                ("\"best-fit\"", "Best fit by AIC"),
                ("\"johnson\"", "Johnson transformation"),
                ("\"nonparametric\"", "Nonparametric"),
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
                ("\"folded-normal\"", "Folded normal"),
            ],
        ),
        field("box_cox", "Box–Cox λ", Kind::Number { start: None, whole: false, min: Some(-5.0), max: Some(5.0) })
            .when("distribution", &["\"normal\""]),
        choice("layout", "Layout", &[("\"standard\"", "Standard"), ("\"summary\"", "Summary page")]),
        toggle("probability_plot", "Probability plot", false).in_group("More").when("layout", &["\"standard\""]),
        choice(
            "group_order",
            "Ppk chart order",
            &[
                ("\"labels\"", "By group label"),
                ("\"ascending\"", "Smallest Ppk first"),
                ("\"descending\"", "Largest Ppk first"),
            ],
        )
        .in_group("More")
        .when("by", &["set"]),
        optional_whole("bootstrap.resamples", "Bootstrap resamples", 20.0)
            .in_group("More")
            .when("distribution", NON_NORMAL),
        whole("bootstrap.seed", "Bootstrap seed", 1.0, 0.0).in_group("More").when("bootstrap.resamples", &["set"]),
    ],
);

const LIMITS: [Field; 3] = [
    optional_number("lower", "Lower limit"),
    optional_number("target", "Target"),
    optional_number("upper", "Upper limit"),
];

const BETWEEN_WITHIN: Form = form(
    "between-within-capability",
    "Between/within capability",
    CAPABILITY,
    "Capability of batches or streams, between and within variation apart",
    &[
        column("column", "Measurement", CONT),
        optional_column("subgroup", "Subgroup", ANY),
        whole("subgroup_size", "Subgroup size", 5.0, 2.0).when("subgroup", &["unset"]),
        LIMITS[0],
        LIMITS[1],
        LIMITS[2],
        choice(
            "between",
            "Between σ from",
            &[("\"moving-range\"", "Moving range of means"), ("\"variance-components\"", "Variance components")],
        ),
        choice("within", "Within σ from", &[("\"pooled-sd\"", "Pooled SD"), ("\"average-range\"", "Average range")])
            .when("between", &["\"moving-range\""]),
    ],
);

const ATTRIBUTE_CAPABILITY: Form = form(
    "attribute-capability",
    "Attribute capability",
    CAPABILITY,
    "Percent defective or defects per unit, with exact intervals",
    &[
        choice("model", "Model", &[("\"binomial\"", "Defectives (binomial)"), ("\"poisson\"", "Defects (Poisson)")]),
        column("count", "Count", CONT),
        choice("size_from", "Units inspected", FROM),
        column("size", "Units column", CONT).when("size_from", FROM_COLUMN),
        bounded("size", "Units per sample", 100.0, 1.0, 1e9).when("size_from", FROM_NUMBER),
        confidence("level"),
    ],
);

// ---------------------------------------------------------------- measurement systems

const GAUGE_STUDY: Form = form(
    "gauge-study",
    "Gauge R&R",
    MEASUREMENT,
    "Repeatability and reproducibility by ANOVA or REML",
    &[
        choice(
            "design",
            "Study",
            &[("\"crossed\"", "Crossed"), ("\"nested\"", "Nested (destructive)"), ("\"expanded\"", "Expanded")],
        ),
        column("part", "Part", ANY),
        column("operator", "Operator", ANY),
        column("measurement", "Measurement", CONT),
        optional_column("run_order", "Run order", CONT),
        toggle("parts_within_operators", "Parts within operators", false).when("design", &["\"expanded\""]),
        toggle("interactions", "Two-factor interactions", true).when("design", &["\"expanded\""]),
        field(
            "factors",
            "Extra factors",
            Kind::Rows {
                fields: &[
                    column("column", "Column", ANY),
                    toggle("random", "Random", true),
                    choice(
                        "nesting",
                        "Nesting",
                        &[
                            ("\"crossed\"", "Crossed"),
                            ("\"within-part\"", "Within part"),
                            ("\"within-operator\"", "Within operator"),
                        ],
                    ),
                ],
                min: 0,
            },
        )
        .when("design", &["\"expanded\""]),
        field("tolerance", "Tolerance", Kind::Number { start: None, whole: false, min: Some(1e-12), max: None })
            .in_group("More"),
        bounded("study_multiplier", "Study variation (× σ)", 6.0, 1.0, 10.0).in_group("More"),
        toggle("pool_interaction", "Pool interaction", false).in_group("More").when("design", &["\"crossed\""]),
    ],
)
.rules(&[Rule {
    when: When { key: "design", is: &["\"nested\"", "\"expanded\""] },
    key: "pool_interaction",
    to: "false",
}]);

const GAUGE_LINEARITY: Form = form(
    "gauge-linearity",
    "Bias and linearity",
    MEASUREMENT,
    "Gauge bias across reference values",
    &[
        column("reference", "Reference value", CONT),
        column("measurement", "Measurement", CONT),
        confidence("confidence"),
        field(
            "process_variation",
            "Process variation (6σ)",
            Kind::Number { start: None, whole: false, min: Some(1e-12), max: None },
        ),
    ],
);

const GAUGE_REPEATABILITY: Form = form(
    "gauge-repeatability",
    "Gauge repeatability (Cg, Cgk)",
    MEASUREMENT,
    "Repeated measurements of one reference part",
    &[
        column("measurement", "Measurement", CONT),
        number("reference", "Reference value", 0.0).required(),
        field("tolerance", "Tolerance", Kind::Number { start: Some(1.0), whole: false, min: Some(1e-12), max: None })
            .required(),
        optional_column("direction", "Direction", ANY),
        optional_column("order", "Time or order", CONT),
        bounded("percent_of_tolerance", "Share of tolerance K (%)", 20.0, 1.0, 100.0).in_group("More"),
        bounded("spread", "Spread L (σ)", 6.0, 1.0, 12.0).in_group("More"),
        confidence("confidence").in_group("More"),
        toggle("show_drift", "Drift", true).in_group("More"),
        choices(
            "summary_statistics",
            "Summary statistics",
            &[
                ("\"n\"", "N"),
                ("\"mean\"", "Mean"),
                ("\"sd\"", "Standard deviation"),
                ("\"se\"", "Standard error"),
                ("\"min\"", "Minimum"),
                ("\"median\"", "Median"),
                ("\"max\"", "Maximum"),
                ("\"range\"", "Range"),
                ("\"six_sd\"", "6 × SD"),
                ("\"cv\"", "CV (%)"),
            ],
            &["\"n\"", "\"mean\"", "\"sd\"", "\"min\"", "\"max\"", "\"range\""],
        )
        .in_group("More"),
    ],
);

const INTRACLASS: Form = form(
    "intraclass-correlation",
    "Intraclass correlation",
    MEASUREMENT,
    "Agreement of operators measuring the same parts",
    &[
        column("part", "Part", ANY),
        column("operator", "Operator", ANY),
        column("measurement", "Measurement", CONT),
        confidence("confidence"),
        field("increment", "Increment", Kind::Number { start: None, whole: false, min: Some(1e-12), max: None }),
    ],
);

const ATTRIBUTE_AGREEMENT: Form = form(
    "attribute-agreement",
    "Attribute agreement",
    MEASUREMENT,
    "Agreement of appraisers on categorical ratings, with kappa",
    &[
        column("part", "Part", ANY),
        column("appraiser", "Appraiser", ANY),
        column("rating", "Rating", ANY),
        optional_column("trial", "Trial", ANY),
        optional_column("standard", "Standard", ANY),
        choice("ordinal", "Categories", &[("null", "By column type"), ("true", "Ordered"), ("false", "Unordered")]),
        field("order", "Order (lowest first)", Kind::Levels { of: "rating", many: true })
            .when("ordinal", &["null", "true"]),
        confidence("confidence"),
    ],
);

const ATTRIBUTE_GAUGE: Form = form(
    "attribute-gauge",
    "Attribute gauge bias and repeatability",
    MEASUREMENT,
    "Go/no-go gauge checked against reference parts",
    &[
        choice("layout", "Rows", &[("\"counts\"", "Counts per part"), ("\"checks\"", "One per check")]),
        column("reference", "Reference value", CONT),
        column("acceptance", "Times accepted", CONT).when("layout", &["\"counts\""]),
        column("checks", "Times checked", CONT).when("layout", &["\"counts\""]),
        column("acceptance", "Result", ANY).when("layout", &["\"checks\""]),
        field("accept_label", "Accepted result", Kind::Levels { of: "acceptance", many: false })
            .required()
            .when("layout", &["\"checks\""]),
        number("limit", "Specification limit", 0.0).required(),
    ],
);

// ---------------------------------------------------------------- acceptance sampling

const ACCEPTANCE: Form = form(
    "acceptance-sampling",
    "Acceptance sampling plan",
    "",
    "Sampling plans from risk points, with OC, AOQ, ATI and ASN curves",
    &[
        choice(
            "design",
            "Design",
            &[
                ("\"single\"", "Single (n, c)"),
                ("\"double\"", "Double (n₁, c₁, n₂, c₂)"),
                ("\"variables\"", "Variables (k-method)"),
                ("\"none\"", "None: compare plans"),
            ],
        ),
        choice("sigma", "σ", &[("\"known\"", "Known"), ("\"unknown\"", "Unknown")]).when("design", &["\"variables\""]),
        field(
            "second_ratio",
            "Second ÷ first sample",
            Kind::Number { start: Some(2.0), whole: true, min: Some(1.0), max: Some(5.0) },
        )
        .when("design", &["\"double\""]),
        bounded("aql", "AQL p₁", 0.01, 0.0001, 0.9),
        bounded("alpha", "Producer's risk α", 0.05, 0.001, 0.49),
        bounded("ltpd", "LTPD p₂", 0.06, 0.0002, 0.95),
        bounded("beta", "Consumer's risk β", 0.1, 0.001, 0.49),
        whole("lot_size", "Lot size", 2000.0, 2.0),
        choice(
            "model",
            "Model",
            &[("\"binomial\"", "Binomial"), ("\"hypergeometric\"", "Hypergeometric"), ("\"poisson\"", "Poisson")],
        ),
        field(
            "plans",
            "Plans to compare",
            Kind::Rows {
                fields: &[
                    choice(
                        "type",
                        "Type",
                        &[("\"single\"", "Single"), ("\"double\"", "Double"), ("\"variables\"", "Variables")],
                    ),
                    whole("n", "n", 50.0, 1.0).when("type", &["\"single\"", "\"variables\""]),
                    whole("c", "c", 1.0, 0.0).when("type", &["\"single\""]),
                    whole("n1", "n₁", 50.0, 0.0).when("type", &["\"double\""]),
                    whole("c1", "c₁", 1.0, 0.0).when("type", &["\"double\""]),
                    whole("n2", "n₂", 100.0, 0.0).when("type", &["\"double\""]),
                    whole("c2", "c₂", 3.0, 0.0).when("type", &["\"double\""]),
                    bounded("k", "k", 1.9, -10.0, 10.0).when("type", &["\"variables\""]),
                    choice("sigma", "σ", &[("\"known\"", "Known"), ("\"unknown\"", "Unknown")])
                        .when("type", &["\"variables\""]),
                ],
                min: 0,
            },
        ),
    ],
);

// ---------------------------------------------------------------- problem-solving tools

const ANOM: Form = form(
    "analysis-of-means",
    "Analysis of means",
    TOOLS,
    "Each group's mean, proportion or rate against the overall one",
    &[
        choice("data", "Data", &[("\"means\"", "Means"), ("\"proportions\"", "Proportions"), ("\"rates\"", "Rates")]),
        column("response", "Response", CONT),
        choice("size_from", "Trials or exposure", FROM).when("data", &["\"proportions\"", "\"rates\""]),
        column("size", "Size column", CONT).when("size_from", FROM_COLUMN),
        bounded("size", "Size per row", 50.0, 1e-9, 1e9).when("size_from", FROM_NUMBER),
        column("group", "Groups", ANY).when("data", &["\"means\""]),
        optional_column("group", "Groups", ANY).when("data", &["\"proportions\"", "\"rates\""]),
        optional_column("second_group", "Second factor", ANY).when("data", &["\"means\""]),
        bounded("alpha", "Significance α", 0.05, 1e-4, 0.5),
    ],
);

const PARETO: Form = form(
    "pareto-chart",
    "Pareto chart",
    TOOLS,
    "Causes ranked by frequency",
    &[
        column("category", "Category", ANY),
        optional_column("frequency", "Frequency", CONT),
        optional_column("group", "Chart by", ANY),
    ],
);

const CAUSE_AND_EFFECT: Form = form(
    "cause-and-effect",
    "Cause-and-effect diagram",
    TOOLS,
    "Fishbone diagram of causes",
    &[
        field("effect", "Effect", Kind::Text("")),
        field("causes", "Branches, causes, sub-causes", Kind::Columns(ANY, 1)).required(),
    ],
);

const MULTI_VARI: Form = form(
    "multi-vari",
    "Multi-vari chart",
    TOOLS,
    "Where variation comes from: within, between and over time",
    &[column("response", "Response", CONT), columns("factors", "Factors (outermost first)", ANY, 1)],
);

pub(super) static FORMS: &[Form] = &[
    CONTROL_CHART,
    ATTRIBUTE_CHART,
    EWMA_CHART,
    CUSUM_CHART,
    MULTIVARIATE_CHART,
    PCA_CHART,
    MONITORING_LIMITS,
    PROCESS_CAPABILITY,
    BETWEEN_WITHIN,
    ATTRIBUTE_CAPABILITY,
    GAUGE_STUDY,
    GAUGE_LINEARITY,
    GAUGE_REPEATABILITY,
    INTRACLASS,
    ATTRIBUTE_AGREEMENT,
    ATTRIBUTE_GAUGE,
    ACCEPTANCE,
    ANOM,
    PARETO,
    CAUSE_AND_EFFECT,
    MULTI_VARI,
];

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::{Policy, Session};

    fn sample(name: &str) -> stat_data::DataTable {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with(name)).expect("sample");
        (info.build)().table
    }

    fn settings(kind: &str, table: &stat_data::DataTable, values: Value) -> Value {
        super::super::settings_from_values(super::super::find(kind).unwrap(), table, &values).unwrap()
    }

    /// The report `settings` make on the sample, or why it failed.
    fn run(sample_name: &str, kind: &str, settings: &Value) -> Result<String, String> {
        let name = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with(sample_name)).unwrap().name;
        let mut session = Session::new(Policy::default());
        let opened =
            crate::phone::call(&mut session, "open_sample", &json!({ "name": name })).map_err(|e| e.to_string())?;
        let id = opened["tables"][0]["id"].as_str().unwrap_or_default().to_owned();
        session
            .call("run_analysis", &json!({ "table": id, "analysis": kind, "settings": settings }))
            .map(|r| r.text)
            .map_err(|e| e.to_string())
    }

    #[test]
    fn column_or_number_settings_follow_the_choice() {
        let t = sample("Daily inspection");
        let s = settings(
            "attribute-chart",
            &t,
            json!({ "chart": "np", "count": "Defective units", "size_from": "number", "size": 120 }),
        );
        assert_eq!(s["size"], 120.0);
        run("Daily inspection", "attribute-chart", &s).unwrap();
        let s = settings("attribute-chart", &t, json!({ "chart": "c", "count": "Audit panel flaws", "size": "x" }));
        assert!(s.get("size").is_none(), "a c chart takes no size: {s}");
    }

    #[test]
    fn control_chart_options_make_nested_settings() {
        let t = sample("Fill weights");
        let s = settings(
            "control-chart",
            &t,
            json!({ "column": "Weight (g)", "chart": "mean-range", "subgroup": "Subgroup",
                    "standard": { "center": 500, "sigma": 1.5 }, "last": { "count": 10, "limits_from": "last" } }),
        );
        assert_eq!(s["standard"], json!({ "center": 500.0, "sigma": 1.5 }));
        assert_eq!(s["last"], json!({ "count": 10.0, "limits_from": "last" }));
        run("Fill weights", "control-chart", &s).unwrap();
        let s = settings("control-chart", &t, json!({ "column": "Weight (g)", "chart": "zone" }));
        assert!(s.get("standard").is_none() && s.get("sigma_multiple").is_none(), "{s}");
        run("Fill weights", "control-chart", &s).unwrap();
    }

    #[test]
    fn capability_bootstrap_and_layout() {
        let t = sample("Seal strength");
        let base = json!({ "column": "Peel strength (N)", "lower": 21, "distribution": "weibull-threshold",
                           "bootstrap": { "resamples": 50, "seed": 3 } });
        let s = settings("process-capability", &t, base);
        assert_eq!(s["bootstrap"], json!({ "resamples": 50.0, "seed": 3.0 }));
        let s = settings("process-capability", &t, json!({ "column": "Peel strength (N)", "lower": 21 }));
        assert_eq!(s["within"], "moving-range");
        assert!(s.get("bootstrap").is_none() && s.get("subgroup_size").is_none(), "{s}");
        run("Seal strength", "process-capability", &s).unwrap();
    }

    #[test]
    fn monitoring_levels_typed_in_and_by_column() {
        let t = sample("Clean-room");
        let s = settings(
            "monitoring-limits",
            &t,
            json!({ "value": "Air colonies (CFU)", "location": "Location", "limits_by": "Room grade",
                    "levels": "typed", "typed": [{ "group": "", "alert": 2, "action": 5 }],
                    "alerts_in_window": false, "rising_run": false }),
        );
        assert_eq!(s["limits_by"], "Room grade");
        assert_eq!(s["typed"], json!([{ "alert": 2.0, "action": 5.0 }]));
        assert!(s.get("alert").is_none(), "{s}");
        run("Clean-room", "monitoring-limits", &s).unwrap();
        let e = super::super::settings_from_values(
            super::super::find("monitoring-limits").unwrap(),
            &t,
            &json!({ "value": "Air colonies (CFU)", "limits_by": "No such column" }),
        )
        .unwrap_err();
        assert!(e.0.contains("No such column"), "{e}");
    }

    #[test]
    fn gauge_and_sampling_rows() {
        let t = sample("Gauge study");
        let s = settings(
            "gauge-study",
            &t,
            json!({ "design": "nested", "part": "Part", "operator": "Operator", "measurement": "Measurement",
                    "pool_interaction": true }),
        );
        assert_eq!(s["pool_interaction"], false, "only a crossed study pools the interaction");
        assert!(s.get("factors").is_none(), "{s}");
        let s = settings(
            "acceptance-sampling",
            &t,
            json!({ "design": "variables", "plans": [{ "type": "variables", "n": 15, "k": 1.9, "c": 4 }] }),
        );
        assert_eq!(s["sigma"], "known");
        assert_eq!(s["plans"], json!([{ "type": "variables", "n": 15.0, "k": 1.9, "sigma": "known" }]));
        run("Gauge study", "acceptance-sampling", &s).unwrap();
    }
}

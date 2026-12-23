//! Forms of the Compare menu.

use super::{
    ANY, Field, Form, Kind, Rule, When, choice, column, columns, field, form, number, optional_column, optional_number,
    toggle, whole,
};

/// Numeric columns: continuous or ordinal (the desktop takes any numeric
/// column; the form goes by measurement level).
pub(super) const NUM: super::Levels = &["continuous", "ordinal"];

/// A number with bounds.
pub(super) const fn bounded(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// A confidence level, 0.95 by default.
pub(super) const fn level(key: &'static str, label: &'static str) -> Field {
    bounded(key, label, 0.95, 0.5, 0.999)
}

/// A significance level α, 0.05 by default.
const fn alpha(key: &'static str, label: &'static str) -> Field {
    bounded(key, label, 0.05, 0.0001, 0.5)
}

/// A seed, 1 by default.
const fn seed() -> Field {
    whole("seed", "Seed", 1.0, 0.0)
}

/// An optional list of numbers.
const fn numbers(key: &'static str, label: &'static str) -> Field {
    field(key, label, Kind::Numbers)
}

/// The levels of the column field `of`.
const fn level_of(key: &'static str, label: &'static str, of: &'static str) -> Field {
    field(key, label, Kind::Levels { of, many: false })
}

/// Alternatives of a test.
const ALTERNATIVE: &[(&str, &str)] =
    &[("\"two-sided\"", "≠ two-sided"), ("\"less\"", "< less"), ("\"greater\"", "> greater")];

/// All-pairs methods of a group comparison.
const ALL_PAIRS: &[(&str, &str)] = &[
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
    ("\"dunn\"", "Dunn (rank-based)"),
];

/// p-value adjustments, the default first.
const ADJUST: &[(&str, &str)] = &[
    ("\"bh\"", "Benjamini–Hochberg"),
    ("\"by\"", "Benjamini–Yekutieli"),
    ("\"bonferroni\"", "Bonferroni"),
    ("\"sidak\"", "Šidák"),
    ("\"holm\"", "Holm"),
    ("\"hochberg\"", "Hochberg"),
];

const STACKED: &[&str] = &["\"stacked\""];
const WIDE: &[&str] = &["\"columns\""];

const GROUPS: &[Field] = &[
    choice(
        "layout",
        "Data",
        &[("\"stacked\"", "One column, groups in another"), ("\"columns\"", "One column per group")],
    ),
    column("response", "Response", NUM).when("layout", STACKED),
    column("group", "Groups", ANY).when("layout", STACKED),
    columns("columns", "Columns", NUM, 2).when("layout", WIDE),
    number("null_difference", "Hypothesized difference (two groups)", 0.0),
    choice("alternative", "Alternative", ALTERNATIVE),
    numbers("equivalence", "Equivalence bounds (two groups)").in_group("Options"),
    choice("method", "All-pairs method", ALL_PAIRS).in_group("Options"),
    toggle("linear_trend", "Linear trend across the groups", false).in_group("Options"),
    toggle("ratio_of_means", "Ratio of the two means (Fieller)", false).in_group("Options"),
    level_of("control", "Control (Dunnett)", "group").in_group("Options").when("layout", STACKED),
    field("control", "Control column (Dunnett)", Kind::Text("")).in_group("Options").when("layout", WIDE),
    choice(
        "best",
        "Comparisons with the best (Hsu)",
        &[("null", "Off"), ("\"largest\"", "Larger is better"), ("\"smallest\"", "Smaller is better")],
    )
    .in_group("Options"),
    choice(
        "median_ties",
        "Median test: values at the median count as",
        &[("\"below\"", "Not above"), ("\"above\"", "Above"), ("\"ignore\"", "Left out")],
    )
    .in_group("Options"),
    level("level", "Confidence level").in_group("Options"),
];

const PAIRED: &[Field] = &[
    choice(
        "layout",
        "Data",
        &[("\"stacked\"", "One column, with condition and subject"), ("\"columns\"", "One column per condition")],
    ),
    column("response", "Response", NUM).when("layout", STACKED),
    column("condition", "Condition", ANY).when("layout", STACKED),
    column("subject", "Subject", ANY).when("layout", STACKED),
    columns("columns", "Columns", NUM, 2).when("layout", WIDE),
    number("null_difference", "Hypothesized difference (first − second)", 0.0),
    choice("alternative", "Alternative", ALTERNATIVE),
    numbers("equivalence", "Equivalence bounds").in_group("Options"),
    toggle("ratio_equivalence", "Bounds are ratios of geometric means", false)
        .in_group("Options")
        .when("equivalence", &["set"]),
    level("level", "Confidence level").in_group("Options"),
];

// ------------------------------------------------------------ power

const DESIGNS: &[(&str, &str)] = &[
    ("\"two-sample-t\"", "Two-sample t"),
    ("\"one-sample-t\"", "One-sample or paired t"),
    ("\"one-way-anova\"", "One-way ANOVA"),
    ("\"one-proportion\"", "One proportion"),
    ("\"two-proportions\"", "Two proportions"),
    ("\"one-std-dev\"", "One standard deviation"),
    ("\"two-variances\"", "Two variances"),
    ("\"equivalence-one-sample\"", "Equivalence, one sample or paired"),
    ("\"equivalence-two-sample\"", "Equivalence, two samples"),
    ("\"one-sample-z\"", "One-sample z"),
    ("\"paired-t\"", "Paired t"),
    ("\"one-rate\"", "One Poisson rate"),
    ("\"two-rates\"", "Two Poisson rates"),
    ("\"margin-mean\"", "Margin of error: mean"),
    ("\"margin-proportion\"", "Margin of error: proportion"),
    ("\"margin-std-dev\"", "Margin of error: standard deviation"),
    ("\"margin-rate\"", "Margin of error: rate"),
    ("\"tolerance-interval\"", "Tolerance interval"),
    ("\"tolerance-distribution-free\"", "Tolerance interval, distribution-free"),
    ("\"two-level-factorial\"", "Two-level factorial"),
    ("\"screening\"", "Screening design"),
    ("\"general-factorial\"", "General full factorial"),
];

/// A design parameter shown for the designs `of`.
const fn p(key: &'static str, label: &'static str, start: f64, of: &'static [&'static str]) -> Field {
    number(key, label, start).when("design", of)
}

/// A design parameter with bounds.
const fn pb(
    key: &'static str,
    label: &'static str,
    start: f64,
    min: f64,
    max: f64,
    of: &'static [&'static str],
) -> Field {
    bounded(key, label, start, min, max).when("design", of)
}

/// A whole-number design parameter.
const fn pw(key: &'static str, label: &'static str, start: f64, min: f64, of: &'static [&'static str]) -> Field {
    whole(key, label, start, min).when("design", of)
}

const BIG: f64 = f64::MAX;
const TINY: f64 = 1e-9;
const SIDES: &[(&str, &str)] = &[("1", "Two-sided"), ("0", "One-sided")];
const SD_PLAIN: &[&str] = &[
    "\"two-sample-t\"",
    "\"one-way-anova\"",
    "\"equivalence-one-sample\"",
    "\"equivalence-two-sample\"",
    "\"margin-std-dev\"",
    "\"two-level-factorial\"",
    "\"screening\"",
    "\"general-factorial\"",
];
const ALLOCATION: &[&str] =
    &["\"two-sample-t\"", "\"two-proportions\"", "\"two-variances\"", "\"equivalence-two-sample\"", "\"two-rates\""];
const EQUIVALENCE: &[&str] = &["\"equivalence-one-sample\"", "\"equivalence-two-sample\""];
const EXPOSURE: &[&str] = &["\"one-rate\"", "\"two-rates\"", "\"margin-rate\""];
const TOLERANCE: &[&str] = &["\"tolerance-interval\"", "\"tolerance-distribution-free\""];
const MARGINS: &[&str] = &["\"margin-mean\"", "\"margin-proportion\"", "\"margin-std-dev\"", "\"margin-rate\""];
const TESTS: &[&str] = &[
    "\"two-sample-t\"",
    "\"one-sample-t\"",
    "\"one-way-anova\"",
    "\"one-proportion\"",
    "\"two-proportions\"",
    "\"one-std-dev\"",
    "\"two-variances\"",
    "\"equivalence-one-sample\"",
    "\"equivalence-two-sample\"",
    "\"one-sample-z\"",
    "\"paired-t\"",
    "\"one-rate\"",
    "\"two-rates\"",
    "\"two-level-factorial\"",
    "\"screening\"",
    "\"general-factorial\"",
];
const ONE_SIDED_TESTS: &[&str] = &[
    "\"two-sample-t\"",
    "\"one-sample-t\"",
    "\"one-proportion\"",
    "\"two-proportions\"",
    "\"one-std-dev\"",
    "\"two-variances\"",
    "\"one-sample-z\"",
    "\"paired-t\"",
    "\"one-rate\"",
    "\"two-rates\"",
];

const POWER: &[Field] = &[
    choice("design", "Test or interval", DESIGNS),
    p("parameters.difference", "Difference to detect", 0.5, &["\"one-sample-t\"", "\"one-sample-z\""]),
    p("parameters.difference", "Difference between means", 0.5, &["\"two-sample-t\""]),
    p("parameters.difference", "Mean difference to detect", 0.5, &["\"paired-t\""]),
    p("parameters.lower", "Lower bound", -0.5, EQUIVALENCE),
    p("parameters.upper", "Upper bound", 0.5, EQUIVALENCE),
    p("parameters.difference", "True difference", 0.0, EQUIVALENCE),
    pw("parameters.groups", "Number of groups", 3.0, 2.0, &["\"one-way-anova\""]),
    pb("parameters.max_difference", "Largest difference between means", 1.0, 0.0, BIG, &["\"one-way-anova\""]),
    pb("parameters.null", "Hypothesized proportion p₀", 0.5, 0.001, 0.999, &["\"one-proportion\""]),
    pb("parameters.actual", "True proportion p₁", 0.6, 0.001, 0.999, &["\"one-proportion\""]),
    pb("parameters.first", "First proportion p₁", 0.6, 0.001, 0.999, &["\"two-proportions\""]),
    pb("parameters.second", "Second proportion p₂", 0.5, 0.001, 0.999, &["\"two-proportions\""]),
    pb("parameters.null", "Hypothesized σ₀", 1.0, TINY, BIG, &["\"one-std-dev\""]),
    pb("parameters.actual", "True σ₁", 1.5, TINY, BIG, &["\"one-std-dev\""]),
    pb("parameters.variance_ratio", "Variance ratio σ₁²/σ₂²", 2.0, 1e-6, 1e6, &["\"two-variances\""]),
    pb("parameters.null", "Hypothesized rate λ₀", 2.0, TINY, BIG, &["\"one-rate\""]),
    pb("parameters.actual", "True rate λ₁", 2.5, TINY, BIG, &["\"one-rate\""]),
    pb("parameters.first", "First rate λ₁", 3.0, TINY, BIG, &["\"two-rates\""]),
    pb("parameters.second", "Second rate λ₂", 2.0, TINY, BIG, &["\"two-rates\""]),
    pb("parameters.margin", "Margin of error E", 0.5, TINY, BIG, &["\"margin-mean\"", "\"margin-rate\""]),
    pb("parameters.margin", "Margin of error E", 0.05, 1e-4, 0.5, &["\"margin-proportion\""]),
    pb("parameters.margin", "Margin of error E (upper limit − s)", 0.2, TINY, BIG, &["\"margin-std-dev\""]),
    pb("parameters.proportion", "Expected proportion", 0.5, 0.001, 0.999, &["\"margin-proportion\""]),
    pb("parameters.rate", "Expected rate", 4.0, TINY, BIG, &["\"margin-rate\""]),
    pb("parameters.proportion", "Proportion covered P", 0.9, 0.5, 0.9999, &["\"tolerance-interval\""]),
    pb("parameters.proportion", "Proportion covered P", 0.95, 0.5, 0.9999, &["\"tolerance-distribution-free\""]),
    pb("parameters.confidence", "Confidence", 0.95, 0.5, 0.9999, &["\"tolerance-interval\""]),
    pb("parameters.max_proportion", "Content limit P′ (> P)", 0.97, 0.5, 0.99999, &["\"tolerance-interval\""]),
    field("parameters.two_sided", "Interval", Kind::Choice(SIDES)).when("design", TOLERANCE),
    pw("parameters.removed", "Order statistics outside the interval", 2.0, 1.0, &["\"tolerance-distribution-free\""]),
    pw("parameters.factors", "Factors", 4.0, 2.0, &["\"two-level-factorial\""]),
    pw("parameters.fraction", "Fraction 1/2^q, q", 0.0, 0.0, &["\"two-level-factorial\""]),
    pw("parameters.runs", "Runs per replicate (multiple of 4)", 12.0, 4.0, &["\"screening\""]),
    pw("parameters.factors", "Factors", 7.0, 1.0, &["\"screening\""]),
    pw("parameters.center_points", "Center points", 0.0, 0.0, &["\"two-level-factorial\"", "\"screening\""]),
    field("parameters.interactions", "Model", Kind::Choice(&[("0", "Main effects"), ("1", "Two-factor interactions")]))
        .when("design", &["\"two-level-factorial\""]),
    pb(
        "parameters.effect",
        "Effect to detect (high − low)",
        1.0,
        0.0,
        BIG,
        &["\"two-level-factorial\"", "\"screening\""],
    ),
    pw("parameters.levels", "Levels of the factor tested", 3.0, 2.0, &["\"general-factorial\""]),
    pw("parameters.other_cells", "Cells of the other factors", 2.0, 1.0, &["\"general-factorial\""]),
    pb(
        "parameters.max_difference",
        "Largest difference between level means",
        1.0,
        0.0,
        BIG,
        &["\"general-factorial\""],
    ),
    pb("parameters.std_dev", "Standard deviation (of differences if paired)", 1.0, TINY, BIG, &["\"one-sample-t\""]),
    pb("parameters.std_dev", "Standard deviation", 1.0, TINY, BIG, SD_PLAIN),
    pb("parameters.std_dev", "Standard deviation", 2.0, TINY, BIG, &["\"margin-mean\""]),
    pb("parameters.std_dev", "Known standard deviation", 1.0, TINY, BIG, &["\"one-sample-z\""]),
    pb("parameters.std_dev", "Standard deviation (each condition)", 1.0, TINY, BIG, &["\"paired-t\""]),
    pb("parameters.correlation", "Correlation between the pairs", 0.5, -0.99, 0.99, &["\"paired-t\""]),
    pb("parameters.exposure", "Exposure per unit", 1.0, TINY, BIG, EXPOSURE),
    pb("parameters.ratio", "Allocation n₂/n₁", 1.0, 0.05, 20.0, ALLOCATION),
    bounded("alpha", "Significance level α", 0.05, 0.001, 0.2).when("design", TESTS),
    bounded("alpha", "α (1 − confidence level)", 0.05, 0.001, 0.5).when("design", MARGINS),
    choice("alternative", "Alternative", ALTERNATIVE).when("design", ONE_SIDED_TESTS),
    choice(
        "solve",
        "Solve for",
        &[("\"sample-size\"", "Sample size"), ("\"power\"", "Power"), ("\"effect\"", "Detectable effect")],
    ),
    whole("n", "Sample size per group (replicates for factorials)", 30.0, 1.0)
        .when("solve", &["\"power\"", "\"effect\""]),
    bounded("target", "Target power (or probability)", 0.8, 0.06, 0.999)
        .when("solve", &["\"sample-size\"", "\"effect\""]),
];

// ------------------------------------------------------------ the forms

pub(super) static FORMS: &[Form] = &[
    form(
        "one-sample",
        "One sample vs a value",
        "",
        "t, sign, signed-rank and standard deviation tests against a value",
        &[
            column("column", "Column", NUM),
            optional_column("group", "Separately by", ANY),
            number("null_mean", "Hypothesized mean (and median)", 0.0),
            choice("alternative", "Alternative", ALTERNATIVE),
            optional_number("known_std_dev", "Known standard deviation (z test)").in_group("Options"),
            optional_number("null_std_dev", "Test the standard deviation against").in_group("Options"),
            numbers("equivalence", "Equivalence bounds of the mean").in_group("Options"),
            level("level", "Confidence level").in_group("Options"),
        ],
    ),
    form(
        "compare-groups",
        "Two or more groups",
        "",
        "t tests, ANOVA, Welch and rank tests, all-pairs comparisons",
        GROUPS,
    ),
    form(
        "many-tests",
        "Two groups, many variables",
        "",
        "The same two-group test on many columns, with false discovery rate control",
        &[
            columns("columns", "Variables", NUM, 1),
            column("group", "Groups (two levels)", ANY),
            choice(
                "test",
                "Test",
                &[("\"welch\"", "Welch t"), ("\"pooled\"", "Pooled t"), ("\"rank-sum\"", "Rank-sum")],
            ),
            choice("adjust", "Adjust p-values by", ADJUST),
            alpha("alpha", "Significance level α"),
            choice(
                "order",
                "Order the table by",
                &[
                    ("\"columns\"", "Column order"),
                    ("\"p-value\"", "Smallest p-value first"),
                    ("\"difference\"", "Largest difference first"),
                ],
            ),
        ],
    ),
    form(
        "paired",
        "Paired or repeated measures",
        "",
        "Paired t, signed-rank and sign tests, or repeated measures",
        PAIRED,
    ),
    form(
        "factorial-repeated-measures",
        "Factorial repeated measures",
        "",
        "Repeated-measures ANOVA with within- and between-subject factors",
        &[
            column("response", "Response", NUM),
            column("subject", "Subject", ANY),
            columns("within", "Within-subject factors", ANY, 1),
            columns("between", "Between-subject factors", ANY, 0),
            optional_column("simple_effects.factor", "Simple effects of", ANY).in_group("Options"),
            optional_column("simple_effects.by", "At each level of", ANY)
                .in_group("Options")
                .when("simple_effects.factor", &["set"]),
        ],
    ),
    form(
        "nested-comparison",
        "Nested comparison",
        "",
        "Groups with several measurements per subject",
        &[
            column("response", "Response", NUM),
            column("group", "Groups", ANY),
            column("subject", "Subject (nested in groups)", ANY),
            level("level", "Confidence level").in_group("Options"),
        ],
    ),
    form(
        "proportions",
        "Proportions",
        "",
        "Proportions of an outcome: intervals, tests and comparisons",
        &[
            column("outcome", "Outcome", ANY),
            level_of("event", "Event (counted value)", "outcome"),
            choice(
                "comparison",
                "Compare",
                &[
                    ("\"groups\"", "By group column"),
                    ("\"one-sample\"", "One sample vs a value"),
                    ("\"paired\"", "Paired"),
                ],
            ),
            column("group", "Groups", ANY).when("comparison", &["\"groups\""]),
            bounded("null", "Hypothesized proportion", 0.5, 0.001, 0.999).when("comparison", &["\"one-sample\""]),
            column("second", "Second outcome", ANY).when("comparison", &["\"paired\""]),
            choice("alternative", "Alternative", ALTERNATIVE).when("comparison", &["\"groups\"", "\"one-sample\""]),
            level("level", "Confidence level").in_group("Options"),
        ],
    ),
    form(
        "rates",
        "Event rates",
        "",
        "Exact Poisson tests of rates and rate ratios",
        &[
            column("count", "Event count", NUM),
            optional_column("exposure", "Exposure", NUM),
            optional_column("group", "Groups", ANY),
            bounded("null_rate", "Hypothesized rate", 1.0, TINY, BIG).when("group", &["unset"]),
            choice("alternative", "Alternative", ALTERNATIVE),
            level("level", "Confidence level").in_group("Options"),
        ],
    ),
    form(
        "goodness-of-fit",
        "Goodness of fit for counts",
        "",
        "Chi-square tests of given proportions or a Poisson distribution",
        &[
            choice(
                "model",
                "Test",
                &[("\"proportions\"", "Categories in given proportions"), ("\"poisson\"", "Counts from a Poisson")],
            ),
            column("column", "Categories", ANY).when("model", &["\"proportions\""]),
            column("column", "Counts", NUM).when("model", &["\"poisson\""]),
            optional_column("frequency", "Frequency column", NUM),
            field(
                "proportions",
                "Proportions (equal when empty)",
                Kind::Rows {
                    fields: &[
                        field("level", "Level", Kind::Text("")).required(),
                        number("proportion", "Proportion", 1.0),
                    ],
                    min: 0,
                },
            )
            .when("model", &["\"proportions\""]),
            bounded("min_expected", "Pool cells until each expects at least", 5.0, 0.0, 50.0)
                .in_group("Options")
                .when("model", &["\"poisson\""]),
        ],
    ),
    form(
        "crossover",
        "Crossover trial and equivalence",
        "",
        "Two-period crossover with average equivalence",
        &[
            column("response", "Response", NUM),
            column("subject", "Subject", ANY),
            column("period", "Period (two values)", ANY),
            column("treatment", "Treatment (two values)", ANY),
            choice(
                "scale",
                "Compare",
                &[("\"ratio\"", "Ratio of geometric means"), ("\"difference\"", "Difference of means")],
            ),
            numbers("bounds", "Equivalence bounds (0.8, 1.25 when empty)").when("scale", &["\"ratio\""]),
            numbers("bounds", "Equivalence bounds").required().when("scale", &["\"difference\""]),
            level_of("reference", "Reference treatment", "treatment").in_group("Options"),
            bounded("alpha", "α of each one-sided test", 0.05, 0.001, 0.25).in_group("Options"),
        ],
    ),
    form(
        "stratified-tables",
        "Stratified tables and exact tests",
        "",
        "Two-way tables by strata: Cochran–Mantel–Haenszel and exact tests",
        &[
            column("row", "Rows", ANY),
            column("column", "Columns", ANY),
            columns("strata", "Strata", ANY, 0),
            toggle("exact", "Fisher's exact test of each table", true),
            optional_column("frequency", "Frequency column", NUM).in_group("Options"),
            choice(
                "fdr",
                "Adjust each stratum's p-values",
                &[
                    ("null", "Off"),
                    ("\"bh\"", "Benjamini–Hochberg"),
                    ("\"by\"", "Benjamini–Yekutieli"),
                    ("\"storey\"", "Storey q-values"),
                ],
            )
            .in_group("Options"),
            level("confidence", "Confidence level of the common odds ratio").in_group("Options"),
            whole("monte_carlo_tables", "Monte Carlo tables when too large", 10000.0, 100.0)
                .in_group("Options")
                .when("exact", &["true"]),
            seed().in_group("Options").when("exact", &["true"]),
        ],
    ),
    form(
        "permutation-test",
        "Permutation test",
        "",
        "Exact or random permutation tests of a statistic",
        &[
            choice(
                "design",
                "Design",
                &[
                    ("\"two-groups\"", "Two groups"),
                    ("\"paired\"", "Paired columns"),
                    ("\"correlation\"", "Correlation"),
                ],
            ),
            column("response", "Response", NUM).when("design", &["\"two-groups\""]),
            column("group", "Groups (two levels)", ANY).when("design", &["\"two-groups\""]),
            column("first", "First", NUM).when("design", &["\"paired\""]),
            column("second", "Second", NUM).when("design", &["\"paired\""]),
            column("x", "X", NUM).when("design", &["\"correlation\""]),
            column("y", "Y", NUM).when("design", &["\"correlation\""]),
            choice("statistic", "Statistic", &[("\"mean\"", "Mean difference"), ("\"median\"", "Median difference")])
                .when("design", &["\"two-groups\""]),
            choice("statistic", "Statistic", &[("\"pearson\"", "Pearson"), ("\"spearman\"", "Spearman")])
                .when("design", &["\"correlation\""]),
            choice(
                "alternative",
                "Alternative",
                &[("\"two-sided\"", "Two-sided"), ("\"less\"", "Statistic lower"), ("\"greater\"", "Statistic higher")],
            ),
            whole("exact_limit", "Exact when arrangements are at most", 100_000.0, 1.0).in_group("Options"),
            whole("resamples", "Otherwise, random arrangements", 9999.0, 99.0).in_group("Options"),
            seed().in_group("Options"),
        ],
    )
    .rules(&[Rule { when: When { key: "design", is: &["\"paired\""] }, key: "statistic", to: "\"mean\"" }]),
    form(
        "adjust-p-values",
        "Adjust and combine p-values",
        "",
        "Adjusted p-values, q-values and combined tests",
        &[
            column("p_values", "p-values", NUM),
            optional_column("label", "Test names", ANY),
            alpha("alpha", "Significance level α"),
            bounded("lambda", "Storey's λ", 0.5, 0.0, 0.95),
            optional_column("weight", "Weights for Stouffer's test", NUM).in_group("Options"),
        ],
    ),
    form("power", "Power and sample size", "", "Power, sample size or detectable effect", POWER),
];

#[cfg(test)]
pub(super) mod tests {
    use serde_json::{Value, json};

    use crate::{Policy, Session};

    /// Run `analysis` on the sample whose name starts with `sample`, from
    /// form values; the report's text, or why it failed.
    pub(in crate::forms) fn run(sample: &str, analysis: &str, values: &Value) -> Result<String, String> {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with(sample)).expect("sample");
        let table = (info.build)().table;
        let form = super::super::find(analysis).expect("form");
        let settings = super::super::settings_from_values(form, &table, values).map_err(|e| e.0)?;
        let mut session = Session::new(Policy::default());
        let opened = crate::phone::call(&mut session, "open_sample", &json!({ "name": info.name }))
            .map_err(|e| e.to_string())?;
        let id = opened["tables"][0]["id"].as_str().unwrap_or_default().to_owned();
        session
            .call("run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }))
            .map(|r| r.text)
            .map_err(|e| format!("{e} (settings {settings})"))
    }

    /// The values of a choice field `key` of `analysis` (every field with
    /// that key).
    pub(in crate::forms) fn choice_values(analysis: &str, key: &str) -> Vec<Value> {
        let form = super::super::find(analysis).expect("form");
        form.fields
            .iter()
            .filter(|f| f.key == key)
            .flat_map(|f| match f.kind {
                super::Kind::Choice(c) => c.iter().map(|(v, _)| super::super::parse(v)).collect(),
                _ => Vec::new(),
            })
            .collect()
    }

    #[test]
    fn every_power_question_runs_from_its_defaults() {
        for design in choice_values("power", "design") {
            for solve in ["sample-size", "power", "effect"] {
                let equivalence = design.as_str().is_some_and(|d| d.starts_with("equivalence"));
                if equivalence && solve == "effect" {
                    continue;
                }
                let values = json!({ "design": design, "solve": solve });
                if let Err(e) = run("Sleep drug", "power", &values) {
                    panic!("{values}: {e}");
                }
            }
        }
    }

    #[test]
    fn other_layouts_and_designs_run() {
        let cases = [
            (
                "Repair times",
                "compare-groups",
                json!({ "layout": "columns", "columns": ["Parts replaced", "Repair time (h)"] }),
            ),
            (
                "Repair times",
                "paired",
                json!({ "layout": "columns", "columns": ["Parts replaced", "Repair time (h)"], "equivalence": "-1, 1" }),
            ),
            (
                "Repair times",
                "permutation-test",
                json!({ "design": "paired", "first": "Parts replaced", "second": "Repair time (h)" }),
            ),
            (
                "Repair times",
                "permutation-test",
                json!({ "design": "two-groups", "response": "Repair time (h)", "group": "Crew" }),
            ),
            (
                "Plant growth",
                "compare-groups",
                json!({ "response": "Height", "group": "Fertilizer", "best": "largest", "linear_trend": true }),
            ),
            ("Customer churn", "proportions", json!({ "outcome": "Churned", "comparison": "one-sample", "null": 0.3 })),
            ("Customer churn", "rates", json!({ "count": "Support calls" })),
            (
                "Bioequivalence",
                "crossover",
                json!({ "response": "AUC", "subject": "Subject", "period": "Period", "treatment": "Formulation", "scale": "difference", "bounds": "-20, 20" }),
            ),
            (
                "Bioequivalence",
                "crossover",
                json!({ "response": "AUC", "subject": "Subject", "period": "Period", "treatment": "Formulation" }),
            ),
            (
                "Multi-centre",
                "stratified-tables",
                json!({ "row": "Treatment", "column": "Outcome", "fdr": "bh", "exact": false }),
            ),
            (
                "Michelson",
                "one-sample",
                json!({ "column": "Speed (1000 km/s)", "null_mean": 299.8, "known_std_dev": 0.08, "null_std_dev": 0.1, "equivalence": [299.7, 299.9] }),
            ),
            (
                "Gene screen",
                "many-tests",
                json!({ "columns": ["G01", "G02"], "group": "Treatment", "test": "rank-sum", "adjust": "holm" }),
            ),
            ("Trial endpoints", "adjust-p-values", json!({ "p_values": "p-value" })),
            (
                "Reaction times",
                "factorial-repeated-measures",
                json!({ "response": "Reaction time", "subject": "Person", "within": ["Task"] }),
            ),
        ];
        for (sample, analysis, values) in cases {
            if let Err(e) = run(sample, analysis, &values) {
                panic!("{analysis} {values}: {e}");
            }
        }
    }
}

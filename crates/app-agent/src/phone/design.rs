//! Making designs on the iPhone: every Design menu dialog that creates a
//! table (factorial, screening, response-surface, optimal, split-plot,
//! space-filling and mixture designs, robust-design arrays and gauge study
//! worksheets), and the two that work on the design already in a table
//! (augment and simulate responses).
//!
//! Each is a form described like the analysis forms ([`crate::forms`]), so
//! the phone draws it with the same field views; its values become the same
//! request the desktop dialog builds and go through the same `app_model`
//! code, so the table is the one the desktop makes with the same choices.
//! Optimal designs are chosen by the search only, and their constraints are
//! kept in the design's notes and evaluation, as on the desktop.
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `designs` | | `designs`: forms (see [`crate::forms::form_json`]) with `needs_table` and starting rows |
//! | `preview_design` | `design`, `values`, `table` (augment and simulate) | `summary`, `runs`, `notes`, `comparison` (definitive screening) |
//! | `create_design` | `design`, `values`, `table` (augment and simulate) | `tables` (new tables), `changed` (the table simulate added columns to) |

use app_model::DeclaredFactor;
use app_model::design_augment::{AugmentMethod, AugmentRequest, augment_table};
use app_model::design_simulation::{SimulateOutcome, SimulateRequest, simulate_design_responses};
use app_model::doe::{
    DesignKind, DesignRequest, DsdOptions, MixtureDesignRequest, MixtureKind, create_design, create_mixture_design,
    design_project, dsd_comparison_table, mixture_model_support,
};
use app_model::gauge_studies::{GaugeWorksheetRequest, create_gauge_worksheet};
use app_model::robust_design::{ArrayFactor, RobustDesignRequest, create_robust_design};
use serde_json::{Value, json};
use stat_data::{DataTable, RowStateManager};
use stat_doe::categorical_screening::{self, ScreeningFactor};
use stat_doe::{AxialDistance, ChangeLevel, Factor, ModelFormula, SpaceFillingKind, StandardArray, Units};
use stat_doe::{default_factor_names, space_filling};
use stat_quality::{GaugeLayout, RunOrder};

use crate::forms::{
    ANY, CONT, Field, Form, Kind, choice, choice_or, field, form, form_json, number, optional_column, optional_number,
    settings_from_values, toggle, whole,
};
use crate::{AgentError, AgentResult, Session};

use super::{bad, table_json};

// ---------------------------------------------------------------- fields

/// Free text starting at `start`.
const fn text(key: &'static str, label: &'static str, start: &'static str) -> Field {
    field(key, label, Kind::Text(start))
}

/// A whole number from `min` to `max`, starting at `start`.
const fn whole_in(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: true, min: Some(min), max: Some(max) })
}

/// A number from `min` to `max`, starting at `start`.
const fn number_in(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// A list of rows, at least one.
const fn rows(key: &'static str, label: &'static str, fields: &'static [Field]) -> Field {
    field(key, label, Kind::Rows { fields, min: 1 }).required()
}

const NAME: Field = text("name", "Name", "").required();
const LOW: Field = number("low", "Low (−1)", -1.0);
const HIGH: Field = number("high", "High (+1)", 1.0);

/// A factor with its low and high settings.
static FACTOR: &[Field] = &[NAME, LOW, HIGH];

/// A factor of a mixed-level factorial: its range and number of levels.
static MIXED_FACTOR: &[Field] = &[
    NAME,
    number("low", "Lowest", -1.0),
    number("high", "Highest", 1.0),
    whole_in("levels", "Levels", 2.0, 2.0, 12.0),
];

/// How hard a factor is to change, for split-plot designs.
static CHANGES: &[(&str, &str)] = &[("\"easy\"", "Easy"), ("\"hard\"", "Hard"), ("\"very-hard\"", "Very hard")];

/// A factor of a split-plot design.
static PLOT_FACTOR: &[Field] = &[NAME, LOW, HIGH, choice("changes", "Changes", CHANGES)];

/// A factor of a screening design with categorical factors.
static SCREEN_FACTOR: &[Field] = &[
    NAME,
    choice("type", "Type", &[("\"continuous\"", "Continuous"), ("\"categorical\"", "Categorical")]),
    whole_in("levels", "Levels", 3.0, 2.0, categorical_screening::MAX_LEVELS as f64).when("type", &["\"categorical\""]),
    LOW.when("type", &["\"continuous\""]),
    HIGH.when("type", &["\"continuous\""]),
];

/// A mixture component.
static COMPONENT: &[Field] = &[NAME];

/// A mixture component with bounds, in the units of the total.
static BOUNDED_COMPONENT: &[Field] = &[NAME, number("low", "Lower bound", 0.0), optional_number("high", "Upper bound (empty: the total)")];

/// A factor of an orthogonal array: its name and level labels (empty: the
/// array's level numbers).
static ARRAY_FACTOR: &[Field] = &[NAME, text("levels", "Levels", "")];

/// A factor column of the design in the table, with optional settings coded
/// −1 and +1 (empty: the data's smallest and largest).
static TABLE_FACTOR: &[Field] = &[
    field("column", "Column", Kind::Column(ANY)).required(),
    optional_number("low", "Low (−1)"),
    optional_number("high", "High (+1)"),
];

const RANDOMIZE: Field = toggle("randomize", "Randomize run order", true).in_group("More");
const RUN_SEED: Field = whole("random_seed", "Run order seed", 1.0, 0.0).in_group("More").when("randomize", &["true"]);
const UNITS: Field =
    choice("units", "Factor columns in", &[("\"actual\"", "Actual units"), ("\"coded\"", "Coded units (−1 … +1)")])
        .in_group("More");
const RESPONSE: Field = text("response", "Response column", "Y").in_group("More");
const STARTS: Field = whole_in("starts", "Random starts", 20.0, 1.0, 500.0).in_group("More");
const SEARCH_SEED: Field = whole("seed", "Search seed", 1.0, 0.0).in_group("More");
const CENTERS: Field = whole_in("center_points", "Center points", 0.0, 0.0, 50.0);

/// A center point count, or the design's own default.
static CENTER_COUNT: Kind = Kind::Number { start: Some(0.0), whole: true, min: Some(0.0), max: Some(50.0) };
const DEFAULT_CENTERS: Field =
    choice_or("center_points", "Center points", &[("null", "Default")], "Number", &CENTER_COUNT);

/// A model typed as a formula.
static FORMULA: Kind = Kind::Text("");
const MODEL: Field = choice_or(
    "model",
    "Model",
    &[
        ("\"interactions\"", "Main effects and interactions"),
        ("\"main effects\"", "Main effects"),
        ("\"quadratic\"", "Quadratic"),
    ],
    "Formula",
    &FORMULA,
);
const CONSTRAINTS: Field = field("constraints", "Constraints (one per line)", Kind::Words);

/// The axial distance of a central composite design, or a typed one.
static ALPHA: Kind = Kind::Number { start: Some(1.5), whole: false, min: Some(0.1), max: Some(10.0) };

/// What the mixture components add up to.
static TOTALS: &[(&str, &str)] =
    &[("1", "Proportions (sum 1)"), ("100", "Percentages (sum 100)"), ("\"amount\"", "Amounts")];
const TOTAL: Field = choice("total", "Components in", TOTALS);
const AMOUNT: Field = number_in("amount", "Amounts sum to", 1000.0, 1e-9, 1e12).when("total", &["\"amount\""]);
const AXIAL_BLENDS: Field = toggle("axial", "Axial check blends", false);
const REPLICATES: Field = whole_in("replicates", "Replicates", 1.0, 1.0, 10.0);

/// The standard orthogonal arrays.
static ARRAYS: &[(&str, &str)] = &[
    ("\"L8\"", "L8 (2⁷), 8 runs"),
    ("\"L4\"", "L4 (2³), 4 runs"),
    ("\"L9\"", "L9 (3⁴), 9 runs"),
    ("\"L12\"", "L12 (2¹¹), 12 runs"),
    ("\"L16\"", "L16 (2¹⁵), 16 runs"),
    ("\"L18\"", "L18 (2¹ × 3⁷), 18 runs"),
    ("\"L27\"", "L27 (3¹³), 27 runs"),
];
static OUTER_ARRAYS: &[(&str, &str)] = &[
    ("\"L4\"", "L4 (2³), 4 runs"),
    ("\"L8\"", "L8 (2⁷), 8 runs"),
    ("\"L9\"", "L9 (3⁴), 9 runs"),
    ("\"L12\"", "L12 (2¹¹), 12 runs"),
    ("\"L16\"", "L16 (2¹⁵), 16 runs"),
    ("\"L18\"", "L18 (2¹ × 3⁷), 18 runs"),
    ("\"L27\"", "L27 (3¹³), 27 runs"),
];

static AUGMENT_METHODS: &[(&str, &str)] = &[
    ("\"fold-over\"", "Fold over"),
    ("\"center\"", "Center runs"),
    ("\"axial\"", "Axial runs"),
    ("\"optimal\"", "D-optimal runs"),
    ("\"whole-plots\"", "New whole plots"),
];

// ---------------------------------------------------------------- the forms

const fn factors(fields: &'static [Field]) -> Field {
    rows("factors", "Factors", fields)
}

const FULL: &[Field] = &[factors(FACTOR), CENTERS, RANDOMIZE, RUN_SEED, UNITS, RESPONSE];
const PLAIN: &[Field] = &[factors(FACTOR), RANDOMIZE, RUN_SEED, UNITS, RESPONSE];
const OPTIMAL: &[Field] = &[
    factors(FACTOR),
    MODEL,
    whole_in("runs", "Runs", 12.0, 1.0, 500.0),
    CONSTRAINTS,
    STARTS,
    SEARCH_SEED,
    RANDOMIZE,
    RUN_SEED,
    UNITS,
    RESPONSE,
];
const SPACE_FILLING: &[Field] = &[
    factors(FACTOR),
    whole_in("runs", "Runs", 30.0, 2.0, space_filling::MAX_RUNS as f64),
    whole("seed", "Search seed", 1.0, 0.0),
    RANDOMIZE,
    RUN_SEED,
    UNITS,
    RESPONSE,
];
const MIXTURE_MORE: [Field; 3] = [
    toggle("randomize", "Randomize run order", true).in_group("More"),
    whole("random_seed", "Run order seed", 1.0, 0.0).in_group("More").when("randomize", &["true"]),
    text("response", "Response column", "Y").in_group("More"),
];

/// Every design form, in menu order, and whether it works on an open table.
#[cfg(test)]
pub(crate) fn forms() -> impl Iterator<Item = (&'static Form, bool)> {
    DESIGNS.iter().map(|(f, t)| (f, *t))
}

/// Every design form, in menu order, and whether it works on an open table.
static DESIGNS: &[(Form, bool)] = &[
    (
        form(
            "full-factorial",
            "Full factorial (2 levels)",
            "Factorial",
            "Every combination of low and high settings",
            FULL,
        ),
        false,
    ),
    (
        form(
            "three-level-factorial",
            "Full factorial (3 levels)",
            "Factorial",
            "Every combination of three levels",
            PLAIN,
        ),
        false,
    ),
    (
        form(
            "fractional-factorial",
            "Fractional factorial",
            "Factorial",
            "A fraction of the two-level factorial, with its resolution",
            &[
                factors(FACTOR),
                choice(
                    "fraction",
                    "Fraction",
                    &[("1", "1/2"), ("2", "1/4"), ("3", "1/8"), ("4", "1/16"), ("5", "1/32"), ("6", "1/64")],
                ),
                CENTERS,
                RANDOMIZE,
                RUN_SEED,
                UNITS,
                RESPONSE,
            ],
        ),
        false,
    ),
    (
        form(
            "mixed-level-factorial",
            "Full factorial (mixed levels)",
            "Factorial",
            "Every combination of each factor's levels",
            &[factors(MIXED_FACTOR), RANDOMIZE, RUN_SEED, UNITS, RESPONSE],
        ),
        false,
    ),
    (
        form("plackett-burman", "Plackett–Burman", "Screening", "Two-level screening in a multiple of 4 runs", FULL),
        false,
    ),
    (
        form(
            "definitive-screening",
            "Definitive screening",
            "Screening",
            "Three-level screening with main effects clear of interactions and curvature",
            &[
                factors(FACTOR),
                whole_in("extra_runs", "Extra runs", 0.0, 0.0, 40.0),
                whole_in("center_runs", "Center runs", 1.0, 0.0, stat_doe::screening::MAX_DSD_CENTER_RUNS as f64),
                RANDOMIZE,
                RUN_SEED,
                UNITS,
                RESPONSE,
            ],
        ),
        false,
    ),
    (
        form(
            "categorical-screening",
            "Screening with categorical factors",
            "Screening",
            "Two-level continuous and categorical factors, chosen by coordinate exchange",
            &[
                factors(SCREEN_FACTOR),
                choice(
                    "interactions",
                    "Model",
                    &[("false", "Main effects"), ("true", "Main effects and two-factor interactions")],
                ),
                choice_or("runs", "Runs", &[("null", "Default")], "Number", &RUN_COUNT),
                STARTS,
                SEARCH_SEED,
                RANDOMIZE,
                RUN_SEED,
                UNITS,
                RESPONSE,
            ],
        ),
        false,
    ),
    (
        form(
            "central-composite",
            "Central composite",
            "Response surface",
            "Factorial, axial and center points for a quadratic surface",
            &[
                factors(FACTOR),
                choice_or(
                    "alpha",
                    "Axial distance α",
                    &[
                        ("\"rotatable\"", "Rotatable"),
                        ("\"spherical\"", "Spherical (√k)"),
                        ("\"face-centered\"", "Face-centered (1)"),
                    ],
                    "Custom",
                    &ALPHA,
                ),
                toggle("inscribed", "Inscribed (axial points within the limits)", false)
                    .when("alpha", &["\"rotatable\"", "\"spherical\"", "other"]),
                DEFAULT_CENTERS,
                RANDOMIZE,
                RUN_SEED,
                UNITS,
                RESPONSE,
            ],
        ),
        false,
    ),
    (
        form(
            "box-behnken",
            "Box–Behnken",
            "Response surface",
            "Three-level response surface that avoids the corners",
            &[factors(FACTOR), DEFAULT_CENTERS, RANDOMIZE, RUN_SEED, UNITS, RESPONSE],
        ),
        false,
    ),
    (
        form(
            "d-optimal",
            "D-optimal (coordinate exchange)",
            "Optimal",
            "Most precise coefficients for your model",
            OPTIMAL,
        ),
        false,
    ),
    (
        form(
            "i-optimal",
            "I-optimal (coordinate exchange)",
            "Optimal",
            "Most precise predictions for your model",
            OPTIMAL,
        ),
        false,
    ),
    (
        form(
            "split-plot",
            "Split-plot (hard-to-change factors)",
            "Optimal",
            "D-optimal design with hard-to-change factors fixed within whole plots",
            &[
                factors(PLOT_FACTOR),
                MODEL,
                whole_in("runs", "Runs", 16.0, 1.0, 500.0),
                whole_in("whole_plots", "Whole plots", 4.0, 1.0, 500.0),
                whole_in("subplots", "Subplots (with very hard factors)", 8.0, 1.0, 500.0),
                number_in("ratio", "Variance ratio η (whole plot ÷ run)", 1.0, 0.0, 100.0),
                number_in("subplot_ratio", "Variance ratio (subplot ÷ run)", 1.0, 0.0, 100.0),
                STARTS,
                SEARCH_SEED,
                RANDOMIZE,
                RUN_SEED,
                UNITS,
                RESPONSE,
            ],
        ),
        false,
    ),
    (
        form(
            "latin-hypercube",
            "Latin hypercube (maximin)",
            "Space filling",
            "Each factor once in each slice of its range, spread apart",
            SPACE_FILLING,
        ),
        false,
    ),
    (
        form("maximin-distance", "Maximin distance", "Space filling", "Runs as far apart as possible", SPACE_FILLING),
        false,
    ),
    (
        form(
            "minimax-distance",
            "Minimax distance",
            "Space filling",
            "No part of the region far from a run",
            SPACE_FILLING,
        ),
        false,
    ),
    (
        form(
            "uniform",
            "Uniform (centered L2 discrepancy)",
            "Space filling",
            "A lattice spread as evenly as possible",
            SPACE_FILLING,
        ),
        false,
    ),
    (
        form(
            "simplex-lattice",
            "Simplex lattice",
            "Mixture",
            "Blends in steps of 1/m, for the Scheffé model of degree m",
            &[
                rows("components", "Components", COMPONENT),
                whole_in("degree", "Lattice degree m", 2.0, 1.0, 6.0),
                toggle("centroid", "Add the overall centroid", false),
                AXIAL_BLENDS,
                REPLICATES,
                TOTAL,
                AMOUNT,
                MIXTURE_MORE[0],
                MIXTURE_MORE[1],
                MIXTURE_MORE[2],
            ],
        ),
        false,
    ),
    (
        form(
            "simplex-centroid",
            "Simplex centroid",
            "Mixture",
            "Equal parts of every subset of components",
            &[
                rows("components", "Components", COMPONENT),
                AXIAL_BLENDS,
                REPLICATES,
                TOTAL,
                AMOUNT,
                MIXTURE_MORE[0],
                MIXTURE_MORE[1],
                MIXTURE_MORE[2],
            ],
        ),
        false,
    ),
    (
        form(
            "extreme-vertices",
            "Extreme vertices",
            "Mixture",
            "Corners of a region with lower and upper bounds per component",
            &[
                rows("components", "Components", BOUNDED_COMPONENT),
                choice("centroids", "Add centroids of", &[("1", "Edges"), ("0", "None"), ("2", "Edges and faces")]),
                toggle("overall", "Add the overall centroid", true),
                AXIAL_BLENDS,
                REPLICATES,
                TOTAL,
                AMOUNT,
                MIXTURE_MORE[0],
                MIXTURE_MORE[1],
                MIXTURE_MORE[2],
            ],
        ),
        false,
    ),
    (
        form(
            "robust-design",
            "Robust design (orthogonal arrays)",
            "",
            "Control factors in an inner array crossed with noise factors in an outer array",
            &[
                choice("inner", "Inner array", ARRAYS),
                rows("control", "Control factors", ARRAY_FACTOR),
                toggle("use_outer", "Outer array of noise factors", true),
                choice("outer", "Outer array", OUTER_ARRAYS).when("use_outer", &["true"]),
                rows("noise", "Noise factors", ARRAY_FACTOR).when("use_outer", &["true"]),
                whole_in("replicates", "Response columns", 3.0, 1.0, 50.0).when("use_outer", &["false"]),
                text("response", "Response name", "Y").in_group("More"),
                toggle("randomize", "Randomize run order", false).in_group("More"),
                whole("random_seed", "Run order seed", 1.0, 0.0).in_group("More").when("randomize", &["true"]),
            ],
        ),
        false,
    ),
    (
        form(
            "gauge-worksheet",
            "Gauge study worksheet",
            "",
            "Randomized runs for a crossed or nested gauge study",
            &[
                choice(
                    "layout",
                    "Layout",
                    &[("\"crossed\"", "Crossed (every operator, every part)"), ("\"nested\"", "Nested (own parts)")],
                ),
                whole_in("parts", "Parts", 10.0, 2.0, 500.0),
                field("operators", "Operators", Kind::Words).required(),
                whole_in("replicates", "Measurements per part and operator", 3.0, 1.0, 20.0),
                text("measurement", "Measurement column", "Measurement"),
                choice(
                    "order",
                    "Run order",
                    &[
                        ("\"within-replicate\"", "Random within each replicate"),
                        ("\"random\"", "Completely random"),
                        ("\"standard\"", "Standard order"),
                    ],
                )
                .in_group("More"),
                whole("seed", "Seed", 1.0, 0.0).in_group("More").when("order", &["\"within-replicate\"", "\"random\""]),
            ],
        ),
        false,
    ),
    (
        form(
            "augment-design",
            "Augment design",
            "This table",
            "Add fold-over, center, axial, D-optimal runs or whole plots, as a new table",
            &[
                factors(TABLE_FACTOR),
                field("responses", "Responses", Kind::Columns(CONT, 0)),
                choice("method", "Add", AUGMENT_METHODS),
                optional_column("fold", "Fold on (empty: every factor)", ANY).when("method", &["\"fold-over\""]),
                whole_in("centers", "Center runs", 3.0, 1.0, 50.0).when("method", &["\"center\""]),
                number_in("alpha", "Axial distance α", 1.0, 0.1, 10.0).when("method", &["\"axial\""]),
                whole_in("axial_centers", "Center runs", 2.0, 0.0, 50.0).when("method", &["\"axial\""]),
                MODEL.when("method", &["\"optimal\"", "\"whole-plots\""]),
                whole_in("runs", "Runs to add", 4.0, 1.0, 500.0).when("method", &["\"optimal\""]),
                CONSTRAINTS.when("method", &["\"optimal\""]),
                field("whole_plot", "Whole plot column", Kind::Column(ANY))
                    .required()
                    .when("method", &["\"whole-plots\""]),
                whole_in("count", "Whole plots to add", 2.0, 1.0, 100.0).when("method", &["\"whole-plots\""]),
                whole_in("per_plot", "Runs in each", 4.0, 1.0, 100.0).when("method", &["\"whole-plots\""]),
                number_in("ratio", "Variance ratio η", 1.0, 0.0, 100.0).when("method", &["\"whole-plots\""]),
                STARTS.when("method", &["\"optimal\"", "\"whole-plots\""]),
                SEARCH_SEED.when("method", &["\"optimal\"", "\"whole-plots\""]),
                RANDOMIZE,
                RUN_SEED,
            ],
        ),
        true,
    ),
    (
        form(
            "simulate-responses",
            "Simulate responses",
            "This table",
            "Made-up responses from random coefficients, to try the analysis first",
            &[
                factors(TABLE_FACTOR),
                MODEL,
                whole_in("count", "Responses", 1.0, 1.0, stat_doe::simulate::MAX_SIMULATIONS as f64),
                text("name", "Column name", "Simulated Y"),
                choice(
                    "heredity",
                    "Interactions active",
                    &[
                        ("\"weak\"", "More often with active parents"),
                        ("\"strong\"", "Only when every parent is active"),
                        ("\"none\"", "Whatever the parents"),
                    ],
                ),
                whole("seed", "Seed", 1.0, 0.0).in_group("More"),
                number_in("main", "Main effect active (probability)", 0.25, 0.0, 1.0).in_group("More"),
                number_in("effect_sd", "SD of an active coefficient", 2.0, 0.0, 1e6).in_group("More"),
                number_in("inactive_sd", "SD of an inactive coefficient", 0.0, 0.0, 1e6).in_group("More"),
                number_in("noise_sd", "Noise SD", 1.0, 0.0, 1e6).in_group("More"),
                number("intercept", "Intercept", 0.0).in_group("More"),
            ],
        ),
        true,
    ),
];

/// A typed run count.
static RUN_COUNT: Kind = Kind::Number { start: Some(12.0), whole: true, min: Some(1.0), max: Some(500.0) };

fn find(key: &str) -> Option<&'static (Form, bool)> {
    DESIGNS.iter().find(|(f, _)| f.analysis == key)
}

/// Rows of factors named `A, B, …` (`k` of them) from −1 to +1, as the form
/// holds them (numbers as text), each with `extra` added.
fn factor_rows(k: usize, extra: &[(&str, &str)]) -> Value {
    let list: Vec<Value> = default_factor_names(k)
        .into_iter()
        .map(|name| {
            let mut row = json!({ "name": name, "low": "-1", "high": "1" });
            for (key, value) in extra {
                row[*key] = json!(value);
            }
            row
        })
        .collect();
    Value::Array(list)
}

/// The rows a design's list fields start with (the desktop dialog's
/// starting factors), by field key.
fn starting_rows(key: &str) -> Vec<(&'static str, Value)> {
    let names = |k: usize| -> Value { default_factor_names(k).into_iter().map(|n| json!({ "name": n })).collect() };
    let array = |names: &[&str]| -> Value { names.iter().map(|n| json!({ "name": n, "levels": "1, 2" })).collect() };
    match key {
        "plackett-burman" => vec![("factors", factor_rows(7, &[]))],
        "definitive-screening" => vec![("factors", factor_rows(6, &[]))],
        "mixed-level-factorial" => vec![("factors", factor_rows(3, &[("levels", "2")]))],
        "categorical-screening" => {
            let mut rows = factor_rows(4, &[("type", "continuous")]);
            rows[1]["type"] = json!("categorical");
            rows[1]["levels"] = json!("3");
            vec![("factors", rows)]
        }
        "split-plot" => {
            let mut rows = factor_rows(3, &[("changes", "easy")]);
            rows[0]["changes"] = json!("hard");
            vec![("factors", rows)]
        }
        "simplex-lattice" | "simplex-centroid" => vec![("components", names(3))],
        "extreme-vertices" => vec![(
            "components",
            json!([
                { "name": "A", "low": "0" },
                { "name": "B", "low": "0" },
                { "name": "C", "low": "0" },
            ]),
        )],
        "robust-design" => vec![("control", array(&["A", "B", "C"])), ("noise", array(&["N1", "N2"]))],
        "gauge-worksheet" => vec![("operators", json!("A, B, C"))],
        "augment-design" | "simulate-responses" => Vec::new(),
        _ => vec![("factors", factor_rows(3, &[]))],
    }
}

/// Every design form as JSON for the phone.
fn designs_json() -> Value {
    let list: Vec<Value> = DESIGNS
        .iter()
        .map(|(f, needs_table)| {
            let mut v = form_json(f);
            v["menu"] = json!("Design");
            v["needs_table"] = json!(needs_table);
            let starts = starting_rows(f.analysis);
            if let Some(fields) = v["fields"].as_array_mut() {
                for field in fields {
                    if let Some((_, rows)) = starts.iter().find(|(k, _)| field["key"] == *k) {
                        field["default"] = rows.clone();
                    }
                }
            }
            v
        })
        .collect();
    json!({ "designs": list })
}

// ---------------------------------------------------------------- commands

/// Run a design command (`designs`, `preview_design`, `create_design`).
pub(super) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    if command == "designs" {
        return Ok(designs_json());
    }
    let key = args.get("design").and_then(Value::as_str).ok_or_else(|| bad("`design` is missing"))?;
    let (form, needs_table) = find(key).ok_or_else(|| bad(format!("there is no design {key:?}")))?;
    let table_id = args.get("table").and_then(Value::as_str);
    let empty = DataTable::new("", Vec::new()).map_err(|e| AgentError::Failed(e.to_string()))?;
    let no_rows = RowStateManager::new(0);
    let (table, rows) = match (needs_table, table_id) {
        (true, Some(id)) => {
            let p = &session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?.project;
            (&p.table, &p.rows)
        }
        (true, None) => return Err(bad("this needs an open table")),
        (false, _) => (&empty, &no_rows),
    };
    let values = args.get("values").unwrap_or(&Value::Null);
    let settings = settings_from_values(form, table, values).map_err(|e| bad(e.0))?;
    let request = request(key, &settings, table)?;
    match command {
        "preview_design" => preview(&request, table, rows),
        _ => create(session, request, table_id),
    }
}

/// What a design form asks for.
enum Request {
    Design(DesignRequest),
    Mixture(MixtureDesignRequest),
    Robust(RobustDesignRequest),
    Gauge(GaugeWorksheetRequest),
    Augment(AugmentRequest),
    Simulate(SimulateRequest),
}

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// What `create_design` would make, without opening it.
fn preview(request: &Request, table: &DataTable, rows: &RowStateManager) -> AgentResult<Value> {
    match request {
        Request::Design(r) => {
            let (_, d) = create_design(r).map_err(failed)?;
            let n = d.n_runs();
            let summary = if d.description.contains(&format!("{n} runs")) {
                d.description.clone()
            } else {
                format!("{}, {n} runs", d.description)
            };
            let mut out = json!({ "summary": summary, "runs": n, "notes": d.notes });
            if let DesignKind::DefinitiveScreening { extra_runs } = r.kind {
                let options = DsdOptions { extra_runs, center_runs: r.center_points.unwrap_or(1) };
                if let Ok(t) = dsd_comparison_table(r.factors.len(), options) {
                    out["comparison"] = comparison_json(&t, options);
                }
            }
            Ok(out)
        }
        Request::Mixture(r) => {
            let (_, d) = create_mixture_design(r).map_err(failed)?;
            let notes: Vec<String> = mixture_model_support(&d)
                .into_iter()
                .map(|s| {
                    let name = s.model.label();
                    if !s.estimable {
                        format!("{name} model: {} terms, not estimable from these blends", s.terms)
                    } else if s.error_df == 0 {
                        format!(
                            "{name} model: {} terms, 0 error df (add replicates or check blends to test it)",
                            s.terms
                        )
                    } else {
                        format!("{name} model: {} terms, {} error df", s.terms, s.error_df)
                    }
                })
                .collect();
            Ok(json!({ "summary": d.description, "runs": d.n_runs(), "notes": notes }))
        }
        Request::Robust(r) => {
            let (t, description) = create_robust_design(r).map_err(failed)?;
            let n = t.n_rows();
            Ok(json!({ "summary": format!("{description}, {n} table rows"), "runs": n, "notes": [] }))
        }
        Request::Gauge(r) => {
            let t = create_gauge_worksheet(r).map_err(failed)?;
            Ok(json!({ "summary": gauge_summary(r, t.n_rows()), "runs": t.n_rows(), "notes": [] }))
        }
        Request::Augment(r) => {
            let out = augment_table(table, rows, r).map_err(failed)?;
            let s = if out.added == 1 { "" } else { "s" };
            Ok(
                json!({ "summary": format!("{} run{s} added", out.added), "runs": out.table.n_rows(), "notes": out.notes }),
            )
        }
        Request::Simulate(r) => {
            let out = simulate_design_responses(table, r).map_err(failed)?;
            let mut notes = out.notes.clone();
            notes.extend(active_terms(&out));
            let s = if out.columns.len() == 1 { "" } else { "s" };
            Ok(
                json!({ "summary": format!("{} simulated response{s}", out.columns.len()), "runs": table.n_rows(), "notes": notes }),
            )
        }
    }
}

/// Each simulated response's active terms, one line each.
fn active_terms(out: &SimulateOutcome) -> Vec<String> {
    let c = &out.coefficients;
    (0..c.n_rows())
        .map(|r| {
            let name = c.column(0).map(|n| n.cell_text(r)).unwrap_or_default();
            let active = c.column(2).map(|a| a.cell_text(r)).unwrap_or_default();
            format!("{name}: {active}")
        })
        .collect()
}

fn gauge_summary(r: &GaugeWorksheetRequest, n: usize) -> String {
    let layout = if r.layout == GaugeLayout::Crossed { "crossed" } else { "nested" };
    format!("Gauge study worksheet ({layout}, {} operators), {n} runs", r.operators.len())
}

/// The definitive screening comparison as a table of text, the chosen row
/// marked.
fn comparison_json(t: &DataTable, chosen: DsdOptions) -> Value {
    let value = |j: usize, r: usize| t.column(j).and_then(|c| c.as_numeric()).map_or(f64::NAN, |v| v[r]);
    let rows: Vec<Vec<String>> = (0..t.n_rows())
        .map(|r| {
            (0..t.n_cols())
                .map(|j| {
                    let v = value(j, r);
                    match j {
                        0..=4 => format!("{v:.0}"),
                        5 => format!("{v:.1}"),
                        _ => format!("{v:.3}"),
                    }
                })
                .collect()
        })
        .collect();
    let chosen_row = (0..t.n_rows())
        .position(|r| value(0, r) as usize == chosen.extra_runs && value(1, r) as usize == chosen.center_runs);
    json!({
        "columns": t.columns().iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "rows": rows,
        "chosen": chosen_row,
    })
}

/// Make the design: open its table (and, for simulated responses, add the
/// columns to the table and open their coefficients).
fn create(session: &mut Session, request: Request, table_id: Option<&str>) -> AgentResult<Value> {
    let new_project = |table: DataTable| app_model::Project {
        rows: RowStateManager::new(table.n_rows()),
        table,
        reports: Vec::new(),
        origin: None,
        external: None,
        scripts: Vec::new(),
    };
    let project = match request {
        Request::Design(r) => design_project(&r).map_err(failed)?.0,
        Request::Mixture(r) => new_project(create_mixture_design(&r).map_err(failed)?.0),
        Request::Robust(r) => new_project(create_robust_design(&r).map_err(failed)?.0),
        Request::Gauge(r) => new_project(create_gauge_worksheet(&r).map_err(failed)?),
        Request::Augment(r) => {
            let id = table_id.ok_or_else(|| bad("this needs an open table"))?;
            let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
            let out = augment_table(&doc.project.table, &doc.project.rows, &r).map_err(failed)?;
            let mut project = new_project(out.table);
            project.rows.set_excluded(out.excluded.iter().copied(), true);
            project
        }
        Request::Simulate(r) => {
            let id = table_id.ok_or_else(|| bad("this needs an open table"))?;
            let doc = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
            let out = simulate_design_responses(&doc.project.table, &r).map_err(failed)?;
            let edits: Vec<Value> = out
                .columns
                .iter()
                .map(|c| {
                    let values: Vec<Value> = c
                        .as_numeric()
                        .unwrap_or(&[])
                        .iter()
                        .map(|x| if x.is_finite() { json!(x) } else { Value::Null })
                        .collect();
                    json!({ "op": "add_column", "name": c.name, "values": values })
                })
                .collect();
            let before = session.documents().to_vec();
            session.call("edit_data", &json!({ "table": id, "edits": edits }))?;
            let coefficients = session.add_project(new_project(out.coefficients));
            super::editing::record_change(session, &before, "Simulate responses");
            let changed = session.document(id).map(|d| table_json(session, d));
            let tables: Vec<Value> =
                session.document(&coefficients).map(|d| table_json(session, d)).into_iter().collect();
            return Ok(json!({ "tables": tables, "changed": changed }));
        }
    };
    let id = session.add_project(project);
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the design did not open".into()))?;
    Ok(json!({ "tables": [table_json(session, doc)], "changed": null }))
}

// ---------------------------------------------------------------- settings → requests

fn num(s: &Value, key: &str) -> Option<f64> {
    s.get(key).and_then(Value::as_f64)
}

fn count(s: &Value, key: &str, default: usize) -> usize {
    num(s, key).filter(|x| *x >= 0.0).map_or(default, |x| x as usize)
}

fn flag(s: &Value, key: &str, default: bool) -> bool {
    s.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn string<'a>(s: &'a Value, key: &str, default: &'a str) -> &'a str {
    s.get(key).and_then(Value::as_str).unwrap_or(default)
}

fn list<'a>(s: &'a Value, key: &str) -> &'a [Value] {
    s.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The run order seed, when the order is randomized.
fn randomize(s: &Value, default: bool) -> Option<u64> {
    flag(s, "randomize", default).then(|| count(s, "random_seed", 1) as u64)
}

/// The model formula over `names`: a preset or the typed formula.
fn model(s: &Value, names: &[String]) -> String {
    let k = names.len();
    match string(s, "model", "interactions") {
        "main effects" => ModelFormula::main_effects(k).describe(names),
        "interactions" => ModelFormula::interactions(k).describe(names),
        "quadratic" => ModelFormula::quadratic(k).describe(names),
        typed => typed.to_owned(),
    }
}

/// The constraints, one per line.
fn constraints(s: &Value) -> String {
    list(s, "constraints").iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n")
}

fn row_name(row: &Value) -> String {
    string(row, "name", "").trim().to_owned()
}

fn design_factors(s: &Value) -> Vec<Factor> {
    list(s, "factors")
        .iter()
        .map(|row| Factor::new(row_name(row), num(row, "low").unwrap_or(-1.0), num(row, "high").unwrap_or(1.0)))
        .collect()
}

/// The factor columns of the design in `table`, by name.
fn table_factors(s: &Value, table: &DataTable) -> AgentResult<Vec<DeclaredFactor>> {
    list(s, "factors")
        .iter()
        .map(|row| {
            let name = string(row, "column", "");
            let column = table.find(name).ok_or_else(|| bad(format!("no column {name:?}")))?;
            Ok(DeclaredFactor { column, low: num(row, "low"), high: num(row, "high") })
        })
        .collect()
}

fn request(key: &str, s: &Value, table: &DataTable) -> AgentResult<Request> {
    let starts = count(s, "starts", 20);
    let seed = count(s, "seed", 1) as u64;
    let mixture = |kind: MixtureKind, bounded: bool| -> Request {
        let comps = list(s, "components");
        let total = match s.get("total") {
            Some(Value::String(t)) if t == "amount" => num(s, "amount").unwrap_or(1000.0),
            Some(v) => v.as_f64().unwrap_or(1.0),
            None => 1.0,
        };
        let mut r = MixtureDesignRequest::new(kind, comps.len());
        r.components = comps.iter().map(row_name).collect();
        r.axial = flag(s, "axial", false);
        r.replicates = count(s, "replicates", 1);
        r.total = total;
        r.randomize = randomize(s, true);
        r.response = string(s, "response", "Y").to_owned();
        if bounded {
            r.lower = comps.iter().map(|c| num(c, "low").unwrap_or(0.0)).collect();
            r.upper = comps.iter().map(|c| num(c, "high").unwrap_or(total)).collect();
        }
        Request::Mixture(r)
    };
    match key {
        "simplex-lattice" => {
            return Ok(mixture(
                MixtureKind::Lattice { degree: count(s, "degree", 2), centroid: flag(s, "centroid", false) },
                false,
            ));
        }
        "simplex-centroid" => return Ok(mixture(MixtureKind::Centroid, false)),
        "extreme-vertices" => {
            let kind =
                MixtureKind::ExtremeVertices { centroids: count(s, "centroids", 1), overall: flag(s, "overall", true) };
            return Ok(mixture(kind, true));
        }
        "robust-design" => return robust(s).map(Request::Robust),
        "gauge-worksheet" => return Ok(Request::Gauge(gauge(s))),
        "augment-design" => return augment(s, table).map(Request::Augment),
        "simulate-responses" => return simulate(s, table).map(Request::Simulate),
        _ => {}
    }
    let factors = design_factors(s);
    let names: Vec<String> = factors.iter().map(|f| f.name.clone()).collect();
    let k = factors.len();
    let runs = count(s, "runs", 12);
    let space = |criterion| DesignKind::SpaceFilling { criterion, runs, seed };
    let kind = match key {
        "full-factorial" => DesignKind::TwoLevelFactorial,
        "three-level-factorial" => DesignKind::ThreeLevelFactorial,
        "mixed-level-factorial" => {
            DesignKind::GeneralFactorial { levels: list(s, "factors").iter().map(|r| count(r, "levels", 2)).collect() }
        }
        "fractional-factorial" => DesignKind::FractionalFactorial { p: count(s, "fraction", 1) },
        "plackett-burman" => DesignKind::PlackettBurman,
        "definitive-screening" => DesignKind::DefinitiveScreening { extra_runs: count(s, "extra_runs", 0) },
        "categorical-screening" => {
            let levels: Vec<Option<usize>> = list(s, "factors")
                .iter()
                .map(|r| (string(r, "type", "continuous") == "categorical").then(|| count(r, "levels", 3).max(2)))
                .collect();
            let interactions = flag(s, "interactions", false);
            let runs = match num(s, "runs") {
                Some(n) => n as usize,
                None => {
                    let kinds: Vec<ScreeningFactor> = levels
                        .iter()
                        .map(|l| {
                            l.map_or(ScreeningFactor::Continuous, |levels| ScreeningFactor::Categorical { levels })
                        })
                        .collect();
                    categorical_screening::default_runs(&kinds, interactions)
                }
            };
            DesignKind::CategoricalScreening { levels, runs, interactions, starts, seed }
        }
        "central-composite" => {
            let alpha = match s.get("alpha") {
                Some(Value::String(a)) if a == "spherical" => AxialDistance::Spherical,
                Some(Value::String(a)) if a == "face-centered" => AxialDistance::FaceCentered,
                Some(Value::Number(n)) => AxialDistance::Custom(n.as_f64().unwrap_or(1.5)),
                _ => AxialDistance::Rotatable,
            };
            let inscribed = flag(s, "inscribed", false) && alpha != AxialDistance::FaceCentered;
            DesignKind::CentralComposite { alpha, inscribed }
        }
        "box-behnken" => DesignKind::BoxBehnken,
        "d-optimal" => {
            DesignKind::DOptimal { formula: model(s, &names), runs, starts, seed, constraints: constraints(s) }
        }
        "i-optimal" => {
            DesignKind::IOptimal { formula: model(s, &names), runs, starts, seed, constraints: constraints(s) }
        }
        "split-plot" => {
            let changes: Vec<ChangeLevel> = list(s, "factors")
                .iter()
                .map(|r| match string(r, "changes", "easy") {
                    "hard" => ChangeLevel::Hard,
                    "very-hard" => ChangeLevel::VeryHard,
                    _ => ChangeLevel::Easy,
                })
                .collect();
            if changes.iter().all(|c| *c == ChangeLevel::Easy) {
                return Err(bad("mark at least one factor hard or very hard to change"));
            }
            DesignKind::SplitPlot {
                formula: model(s, &names),
                runs: count(s, "runs", 16),
                whole_plots: count(s, "whole_plots", 4),
                subplots: count(s, "subplots", 8),
                changes,
                whole_plot_ratio: num(s, "ratio").unwrap_or(1.0),
                subplot_ratio: num(s, "subplot_ratio").unwrap_or(1.0),
                starts,
                seed,
            }
        }
        "latin-hypercube" => space(SpaceFillingKind::MaximinLatinHypercube),
        "maximin-distance" => space(SpaceFillingKind::MaximinDistance),
        "minimax-distance" => space(SpaceFillingKind::MinimaxDistance),
        "uniform" => space(SpaceFillingKind::Uniform),
        other => return Err(bad(format!("there is no design {other:?}"))),
    };
    let center_points = match &kind {
        DesignKind::DefinitiveScreening { .. } => Some(count(s, "center_runs", 1)),
        k if !k.accepts_center_points() => None,
        _ => num(s, "center_points").map(|n| n as usize),
    };
    let mut r = DesignRequest::new(kind, k);
    r.factors = factors;
    r.center_points = center_points;
    r.randomize = randomize(s, true);
    r.units = if string(s, "units", "actual") == "coded" { Units::Coded } else { Units::Actual };
    r.response = string(s, "response", "Y").to_owned();
    Ok(Request::Design(r))
}

fn array(s: &Value, key: &str, default: StandardArray) -> StandardArray {
    let name = string(s, key, "");
    StandardArray::ALL.into_iter().find(|a| a.label().split_whitespace().next() == Some(name)).unwrap_or(default)
}

/// Factors of an orthogonal array: a factor with no levels typed takes the
/// level numbers of its array column.
fn array_factors(rows: &[Value], array: StandardArray) -> Vec<ArrayFactor> {
    let levels = array.levels();
    rows.iter()
        .enumerate()
        .map(|(j, r)| {
            let typed: Vec<String> =
                string(r, "levels", "").split(',').map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect();
            let levels = if typed.is_empty() {
                (1..=levels.get(j).copied().unwrap_or(2)).map(|i| i.to_string()).collect()
            } else {
                typed
            };
            ArrayFactor { name: row_name(r), levels }
        })
        .collect()
}

fn robust(s: &Value) -> AgentResult<RobustDesignRequest> {
    let inner = array(s, "inner", StandardArray::L8);
    let outer = flag(s, "use_outer", true).then(|| array(s, "outer", StandardArray::L4));
    Ok(RobustDesignRequest {
        inner,
        control: array_factors(list(s, "control"), inner),
        outer,
        noise: outer.map(|o| array_factors(list(s, "noise"), o)).unwrap_or_default(),
        replicates: count(s, "replicates", 3),
        response: string(s, "response", "Y").to_owned(),
        randomize: randomize(s, false),
    })
}

fn gauge(s: &Value) -> GaugeWorksheetRequest {
    GaugeWorksheetRequest {
        parts: count(s, "parts", 10),
        operators: list(s, "operators").iter().filter_map(Value::as_str).map(|o| o.trim().to_owned()).collect(),
        replicates: count(s, "replicates", 3),
        layout: if string(s, "layout", "crossed") == "nested" { GaugeLayout::Nested } else { GaugeLayout::Crossed },
        order: match string(s, "order", "within-replicate") {
            "random" => RunOrder::Random,
            "standard" => RunOrder::Standard,
            _ => RunOrder::RandomWithinReplicate,
        },
        seed: count(s, "seed", 1) as u64,
        measurement: string(s, "measurement", "Measurement").to_owned(),
    }
}

fn augment(s: &Value, table: &DataTable) -> AgentResult<AugmentRequest> {
    let factors = table_factors(s, table)?;
    let names: Vec<String> = factors.iter().filter_map(|f| table.column(f.column)).map(|c| c.name.clone()).collect();
    let responses = list(s, "responses")
        .iter()
        .filter_map(Value::as_str)
        .map(|n| table.find(n).ok_or_else(|| bad(format!("no column {n:?}"))))
        .collect::<AgentResult<Vec<usize>>>()?;
    let starts = count(s, "starts", 20);
    let seed = count(s, "seed", 1) as u64;
    let method = match string(s, "method", "fold-over") {
        "center" => AugmentMethod::CenterRuns { count: count(s, "centers", 3) },
        "axial" => {
            AugmentMethod::Axial { alpha: num(s, "alpha").unwrap_or(1.0), centers: count(s, "axial_centers", 2) }
        }
        "optimal" => AugmentMethod::Optimal {
            formula: model(s, &names),
            runs: count(s, "runs", 4),
            starts,
            seed,
            constraints: constraints(s),
        },
        "whole-plots" => {
            let name = string(s, "whole_plot", "");
            AugmentMethod::WholePlots {
                whole_plot: table.find(name).ok_or_else(|| bad("choose the whole plot column"))?,
                formula: model(s, &names),
                count: count(s, "count", 2),
                runs: count(s, "per_plot", 4),
                ratio: num(s, "ratio").unwrap_or(1.0),
                starts,
                seed,
            }
        }
        _ => {
            let fold = match s.get("fold").and_then(Value::as_str) {
                None => None,
                Some(name) => {
                    let column = table.find(name).ok_or_else(|| bad(format!("no column {name:?}")))?;
                    Some(
                        factors
                            .iter()
                            .position(|f| f.column == column)
                            .ok_or_else(|| bad(format!("{name:?} is not one of the factors")))?,
                    )
                }
            };
            AugmentMethod::FoldOver { factor: fold }
        }
    };
    Ok(AugmentRequest { factors, responses, method, randomize: randomize(s, true) })
}

fn simulate(s: &Value, table: &DataTable) -> AgentResult<SimulateRequest> {
    let factors = table_factors(s, table)?;
    let names: Vec<String> = factors.iter().filter_map(|f| table.column(f.column)).map(|c| c.name.clone()).collect();
    let mut r = SimulateRequest::new(factors);
    r.formula = model(s, &names);
    r.count = count(s, "count", 1);
    r.seed = count(s, "seed", 1) as u64;
    string(s, "name", "Simulated Y").clone_into(&mut r.name);
    let p = &mut r.prior;
    p.main = num(s, "main").unwrap_or(p.main);
    (p.all_parents, p.some_parents, p.no_parents) = match string(s, "heredity", "weak") {
        "strong" => (0.25, 0.0, 0.0),
        "none" => (p.main, p.main, p.main),
        _ => (0.25, 0.10, 0.01),
    };
    p.effect_sd = num(s, "effect_sd").unwrap_or(p.effect_sd);
    p.inactive_sd = num(s, "inactive_sd").unwrap_or(p.inactive_sd);
    p.noise_sd = num(s, "noise_sd").unwrap_or(p.noise_sd);
    p.intercept = num(s, "intercept").unwrap_or(p.intercept);
    Ok(r)
}

#[cfg(test)]
mod tests;

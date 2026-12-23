//! Forms of the Multivariate menu.

use super::{
    ANY, CAT, CONT, Field, Form, Kind, LEVELS, Rule, When, choice, choice_or, choices, column, columns, field, form,
    number, optional_column, optional_number, optional_whole, toggle, whole,
};

const MORE: &str = "More options";

/// A whole number typed in place of a fixed choice.
const WHOLE: Kind = Kind::Number { start: None, whole: true, min: Some(1.0), max: None };
/// A number typed in place of a fixed choice.
const NUMBER: Kind = Kind::Number { start: None, whole: false, min: None, max: None };

/// Distances between rows measured from columns (the `distance-matrix`
/// table operation's metrics).
const METRICS: &[(&str, &str)] = &[
    ("\"gower\"", "Gower (mixed types)"),
    ("\"euclidean\"", "Euclidean"),
    ("\"manhattan\"", "Manhattan (city block)"),
    ("\"jaccard\"", "Jaccard (presence/absence)"),
    ("\"bray-curtis\"", "Bray–Curtis"),
    ("\"hamming\"", "Hamming (count of differences)"),
    ("\"simple-matching\"", "Simple matching (share of differences)"),
];

/// How rows are split into training, validation and test rows.
const VALIDATION: &[Field] = &[
    choice(
        "validation.method",
        "Validation",
        &[
            ("\"none\"", "None (all rows train)"),
            ("\"holdout\"", "Hold back random rows"),
            ("\"k-fold\"", "K-fold cross-validation"),
            ("\"column\"", "Roles from a column"),
        ],
    ),
    column("validation.column", "Role column", ANY).when("validation.method", &["\"column\""]),
    number("validation.validation", "Validation share", 0.25).when("validation.method", &["\"holdout\""]),
    number("validation.test", "Test share", 0.0).when("validation.method", &["\"holdout\""]),
    whole("validation.folds", "Folds", 10.0, 2.0).when("validation.method", &["\"k-fold\""]),
    whole("validation.seed", "Seed", 1.0, 0.0).in_group(MORE).when("validation.method", &["\"holdout\"", "\"k-fold\""]),
    toggle("validation.stratify", "Stratify by the response", false)
        .in_group(MORE)
        .when("validation.method", &["\"holdout\""]),
    optional_column("validation.group", "Keep groups together", ANY)
        .in_group(MORE)
        .when("validation.method", &["\"holdout\""]),
];

const DISCRIMINANT: &[Field] = &[
    column("response", "Response", CAT),
    columns("predictors", "Predictors", CONT, 1),
    choice("rule", "Rule", &[("\"linear\"", "Linear"), ("\"quadratic\"", "Quadratic")]),
    choice("priors", "Prior probabilities", &[("\"proportional\"", "Proportional"), ("\"equal\"", "Equal")]),
    VALIDATION[0],
    VALIDATION[1],
    VALIDATION[2],
    VALIDATION[3],
    VALIDATION[4],
    VALIDATION[5],
    VALIDATION[6],
    VALIDATION[7],
];

/// The word settings shared by text exploration and topic models.
macro_rules! text_fields {
    ($($rest:expr),* $(,)?) => {
        &[
            column("column", "Text column", ANY),
            toggle("remove_stop_words", "Leave out common words", true),
            toggle("stem", "Combine word forms (stems)", false),
            whole("min_document_frequency", "Keep terms in at least (documents)", 2.0, 1.0),
            field("extra_stop_words", "More words to leave out", Kind::Words).in_group(MORE),
            toggle("case_fold", "Lower-case every word", true).in_group(MORE),
            toggle("keep_numbers", "Keep numbers as terms", false).in_group(MORE),
            whole("min_length", "Shortest term (characters)", 2.0, 1.0).in_group(MORE),
            whole("max_terms", "Most terms kept (0 for all)", 0.0, 0.0).in_group(MORE),
            $($rest),*
        ]
    };
}

pub(super) static FORMS: &[Form] = &[
    form(
        "outlier-distances",
        "Outlier distances",
        "Relationships",
        "Mahalanobis, jackknifed and T² distances with limits",
        &[
            columns("columns", "Columns", CONT, 2),
            choice(
                "distance",
                "Plot",
                &[
                    ("\"mahalanobis\"", "Mahalanobis distance"),
                    ("\"jackknife\"", "Jackknifed distance"),
                    ("\"t2\"", "Hotelling T²"),
                ],
            ),
            number("alpha", "Upper-tail probability α", 0.05),
        ],
    ),
    form(
        "item-analysis",
        "Item analysis",
        "Relationships",
        "Cronbach's alpha and item statistics of a scale",
        &[
            columns("items", "Item columns", ANY, 2),
            columns("reversed", "Reverse-scored items", ANY, 0),
            choice_or("scale", "Answers run", &[("null", "Smallest to largest answer")], "From–to", &Kind::Numbers)
                .when("reversed", &["set"]),
            choice("level", "Confidence", LEVELS).in_group(MORE),
        ],
    ),
    form(
        "principal-components",
        "Principal components",
        "Reduce dimensions",
        "Components, loadings, scree and score plots",
        &[columns("columns", "Columns", CONT, 2), toggle("standardize", "Standardize (correlations)", true)],
    ),
    form(
        "factor-analysis",
        "Factor analysis",
        "Reduce dimensions",
        "Exploratory factor analysis with rotation",
        &[
            columns("columns", "Columns", CONT, 3),
            choice(
                "extraction",
                "Extraction",
                &[("\"maximum-likelihood\"", "Maximum likelihood"), ("\"principal-axis\"", "Principal axis")],
            ),
            choice_or("factors", "Factors", &[("null", "Eigenvalues above 1")], "Exactly", &WHOLE),
            choice(
                "rotation",
                "Rotation",
                &[("\"varimax\"", "Varimax"), ("\"promax\"", "Promax"), ("\"none\"", "None")],
            ),
            choice("matrix", "Matrix", &[("\"correlation\"", "Correlations"), ("\"covariance\"", "Covariances")])
                .in_group(MORE),
            choice("scores", "Saved scores", &[("\"regression\"", "Regression"), ("\"bartlett\"", "Bartlett")])
                .in_group(MORE),
            number("promax_power", "Promax power", 4.0).in_group(MORE).when("rotation", &["\"promax\""]),
        ],
    ),
    form(
        "correspondence",
        "Correspondence analysis",
        "Reduce dimensions",
        "Map of the rows and columns of a two-way table",
        &[column("rows", "Rows", CAT), column("columns", "Columns", CAT)],
    ),
    form(
        "embedding",
        "Dimension reduction (MDS, t-SNE, UMAP)",
        "Reduce dimensions",
        "t-SNE, UMAP and multidimensional scaling maps",
        &[
            choice(
                "method",
                "Method",
                &[
                    ("\"t-sne\"", "t-SNE"),
                    ("\"umap\"", "UMAP"),
                    ("\"classical-mds\"", "Classical scaling"),
                    ("\"metric-mds\"", "Metric scaling (SMACOF)"),
                ],
            ),
            choice("distances", "The columns hold", &[("false", "Variables"), ("true", "A distance matrix")]),
            columns("columns", "Columns", CONT, 1).when("distances", &["false"]),
            columns("columns", "Distance matrix columns", CONT, 2).when("distances", &["true"]),
            number("perplexity", "Perplexity", 30.0).when("method", &["\"t-sne\""]),
            whole("neighbours", "Neighbours", 15.0, 2.0).when("method", &["\"umap\""]),
            number("min_dist", "Minimum distance", 0.1).when("method", &["\"umap\""]),
            optional_column("color", "Colour and marker by", ANY),
            toggle("standardize", "Standardize columns", true).in_group(MORE).when("distances", &["false"]),
            choice("dimensions", "Dimensions", &[("2", "2"), ("1", "1"), ("3", "3")]).in_group(MORE),
            choice_or("iterations", "Iterations", &[("null", "Default")], "Set", &WHOLE)
                .in_group(MORE)
                .when("method", &["\"t-sne\"", "\"umap\"", "\"metric-mds\""]),
            whole("seed", "Random seed", 1.0, 0.0)
                .in_group(MORE)
                .when("method", &["\"t-sne\"", "\"umap\"", "\"metric-mds\""]),
        ],
    ),
    form(
        "principal-coordinates",
        "Principal coordinates",
        "Reduce dimensions",
        "Map of rows from their distances",
        &[
            choice(
                "distances",
                "Distances",
                &[("false", "Measured from columns"), ("true", "The columns are a distance matrix")],
            ),
            choice("metric", "Distance", METRICS).when("distances", &["false"]),
            columns("columns", "Columns", ANY, 1).when("distances", &["false"]),
            columns("columns", "Distance matrix columns", CONT, 2).when("distances", &["true"]),
            toggle("standardize", "Standardize columns first", false).when("distances", &["false"]),
            choice(
                "correction",
                "Negative eigenvalues",
                &[
                    ("\"none\"", "None"),
                    ("\"lingoes\"", "Lingoes (add to squared distances)"),
                    ("\"cailliez\"", "Cailliez (add to distances)"),
                ],
            ),
            optional_column("color", "Colour points by", ANY),
        ],
    ),
    form(
        "clustering",
        "Clustering",
        "Clusters",
        "K-means or hierarchical clustering",
        &[
            choice("method", "Method", &[("\"k-means\"", "k-means"), ("\"hierarchical\"", "Hierarchical")]),
            choice(
                "distance",
                "Distance",
                &[
                    ("\"euclidean\"", "Euclidean"),
                    ("\"manhattan\"", "Manhattan (city block)"),
                    ("\"gower\"", "Gower (mixed types)"),
                    ("\"jaccard\"", "Jaccard (presence/absence)"),
                    ("\"bray-curtis\"", "Bray–Curtis"),
                    ("\"hamming\"", "Hamming (count of differences)"),
                    ("\"simple-matching\"", "Simple matching (share of differences)"),
                    ("\"matrix\"", "The columns are a distance matrix"),
                ],
            )
            .when("method", &["\"hierarchical\""]),
            columns("columns", "Columns", CONT, 1).when("method", &["\"k-means\""]),
            columns("columns", "Columns", CONT, 1).when("distance", &["\"euclidean\"", "\"matrix\""]),
            columns("columns", "Columns", ANY, 1).when(
                "distance",
                &["\"manhattan\"", "\"gower\"", "\"jaccard\"", "\"bray-curtis\"", "\"hamming\"", "\"simple-matching\""],
            ),
            whole("k", "Clusters", 3.0, 1.0),
            choice(
                "linkage",
                "Linkage",
                &[
                    ("\"ward\"", "Ward"),
                    ("\"average\"", "Average"),
                    ("\"complete\"", "Complete"),
                    ("\"single\"", "Single"),
                ],
            )
            .when("method", &["\"hierarchical\""]),
            toggle("standardize", "Standardize columns", true).when("method", &["\"k-means\""]),
            toggle("standardize", "Standardize columns", true).when(
                "distance",
                &[
                    "\"euclidean\"",
                    "\"manhattan\"",
                    "\"gower\"",
                    "\"jaccard\"",
                    "\"bray-curtis\"",
                    "\"hamming\"",
                    "\"simple-matching\"",
                ],
            ),
            whole("seed", "Random seed", 1.0, 0.0).in_group(MORE).when("method", &["\"k-means\""]),
            field("centers", "Starting centers", Kind::NumberGrid { of: "columns", rows: "k" })
                .in_group(MORE)
                .when("method", &["\"k-means\""]),
            toggle("centers_also_seeded", "Seeded starts too", false).in_group(MORE).when("centers", &["set"]),
            optional_whole("choose_k.max_k", "Compare clusters up to k", 2.0)
                .in_group(MORE)
                .when("method", &["\"k-means\""]),
            whole("choose_k.references", "Reference data sets", 50.0, 5.0)
                .in_group(MORE)
                .when("choose_k.max_k", &["set"]),
            choice(
                "choose_k.reference",
                "Reference data over",
                &[("\"data-range\"", "The data range"), ("\"principal-components\"", "Principal components")],
            )
            .in_group(MORE)
            .when("choose_k.max_k", &["set"]),
        ],
    )
    .rules(&[Rule { when: When { key: "choose_k.max_k", is: &["unset"] }, key: "choose_k", to: "null" }]),
    form(
        "gaussian-mixture",
        "Gaussian mixture clustering",
        "Clusters",
        "Clusters as normal mixtures, the number and shape chosen by BIC",
        &[
            columns("columns", "Columns", CONT, 1),
            whole("min_components", "Components from", 1.0, 1.0),
            whole("max_components", "Components to", 6.0, 1.0),
            choices(
                "structures",
                "Covariance structures",
                &[
                    ("\"EII\"", "EII — spherical, equal"),
                    ("\"VII\"", "VII — spherical, varying"),
                    ("\"EEI\"", "EEI — diagonal, equal"),
                    ("\"VVI\"", "VVI — diagonal, varying"),
                    ("\"EEE\"", "EEE — full, equal"),
                    ("\"VVV\"", "VVV — full, varying"),
                ],
                &["\"EII\"", "\"VII\"", "\"EEI\"", "\"VVI\"", "\"EEE\"", "\"VVV\""],
            ),
            toggle("standardize", "Standardize columns", false),
            choice(
                "start",
                "First start from",
                &[("\"k-means\"", "k-means"), ("\"hierarchical\"", "Ward hierarchical clustering")],
            )
            .in_group(MORE),
            whole("starts", "Starts per model", 5.0, 1.0).in_group(MORE),
            whole("seed", "Random seed", 1.0, 0.0).in_group(MORE),
        ],
    ),
    form(
        "latent-class",
        "Latent class analysis",
        "Clusters",
        "Classes of rows from categorical items, the number chosen by BIC",
        &[
            columns("items", "Items", CAT, 2),
            whole("min_classes", "Classes from", 1.0, 1.0),
            whole("max_classes", "Classes to", 5.0, 1.0),
            whole("starts", "Random starts", 10.0, 1.0).in_group(MORE),
            number("smoothing", "Smoothing", 0.0).in_group(MORE),
            whole("seed", "Random seed", 1.0, 0.0).in_group(MORE),
        ],
    ),
    form(
        "manova",
        "Multivariate analysis of variance",
        "Groups",
        "Multivariate analysis of variance of several responses",
        &[
            columns("responses", "Responses", CONT, 2),
            columns("predictors", "Factors", ANY, 1),
            field("effects", "Model effects", Kind::Terms { of: "predictors" }),
            choice(
                "statistic",
                "Statistic",
                &[
                    ("\"pillai\"", "Pillai's trace"),
                    ("\"wilks\"", "Wilks' Λ"),
                    ("\"hotelling-lawley\"", "Hotelling–Lawley trace"),
                    ("\"roy\"", "Roy's largest root"),
                ],
            ),
            field("contrasts", "Contrasts", Kind::Rows { fields: CONTRAST, min: 0 }).in_group(MORE),
            optional_column("plot_factor", "Canonical plot factor", CAT).in_group(MORE),
        ],
    ),
    form(
        "discriminant-analysis",
        "Discriminant analysis",
        "Groups",
        "Classify rows into groups; canonical functions that separate them",
        DISCRIMINANT,
    ),
    form(
        "functional-data",
        "Functional data",
        "Curves",
        "Smooth, register and decompose curves; model their scores",
        &[
            column("curve", "Curve identifier", ANY),
            column("time", "Time", CONT),
            column("value", "Value", CONT),
            columns("factors", "Factors for the scores", ANY, 0),
            choice("basis", "Basis", &[("\"b-spline\"", "B-splines"), ("\"fourier\"", "Fourier series")]),
            choice_or("functions", "Basis functions", &[("null", "Automatic")], "Fixed", &WHOLE),
            choice(
                "smoothing",
                "Smoothing",
                &[("\"gcv\"", "Smooth by GCV"), ("\"fixed\"", "Fixed smoothing"), ("\"none\"", "No smoothing")],
            ),
            number("lambda", "λ", 1.0).when("smoothing", &["\"fixed\""]),
            field("landmarks", "Landmarks", Kind::Rows { fields: LANDMARK, min: 0 }),
            toggle("continuous_registration", "Continuous registration", false),
            choice_or("components", "Components", &[("null", "Automatic")], "Fixed", &WHOLE),
            toggle("interactions", "Two-factor interactions", false),
            whole("order", "B-spline order", 4.0, 2.0).in_group(MORE).when("basis", &["\"b-spline\""]),
            choice_or("period", "Period", &[("null", "Length of the time range")], "Fixed", &NUMBER)
                .in_group(MORE)
                .when("basis", &["\"fourier\""]),
            whole("warp_functions", "Warping basis functions", 6.0, 2.0)
                .in_group(MORE)
                .when("continuous_registration", &["true"]),
            number("warp_penalty", "Warping roughness penalty", 0.0001)
                .in_group(MORE)
                .when("continuous_registration", &["true"]),
            number("confidence", "Confidence level", 0.95).in_group(MORE),
        ],
    ),
    form(
        "text-exploration",
        "Text exploration",
        "Text",
        "Words, phrases, word cloud and semantic dimensions of a text column",
        text_fields![
            whole("cloud_words", "Words in the cloud", 80.0, 5.0),
            whole("chart_terms", "Bars in the chart", 20.0, 5.0),
            whole("phrase_length", "Phrases of up to (words; 0 for none)", 3.0, 0.0),
            whole("min_phrase_count", "Phrases seen at least (times)", 2.0, 1.0),
            whole("dimensions", "Semantic dimensions (0 for none)", 2.0, 0.0),
            whole("clusters", "Document clusters (0 for none)", 0.0, 0.0),
            choice(
                "weighting",
                "Term weighting",
                &[
                    ("\"tf-idf\"", "TF-IDF"),
                    ("\"log-tf-idf\"", "Log TF-IDF"),
                    ("\"count\"", "Count"),
                    ("\"log-count\"", "Log count"),
                    ("\"binary\"", "Binary"),
                ],
            )
            .in_group(MORE),
            whole("table_terms", "Terms in the table", 100.0, 1.0).in_group(MORE),
            whole("seed", "Random seed", 1.0, 0.0).in_group(MORE),
        ],
    ),
    form(
        "topic-model",
        "Topic model",
        "Text",
        "LDA topics of a text column",
        text_fields![
            whole("topics", "Topics", 5.0, 2.0),
            whole("top_terms", "Terms per topic", 8.0, 1.0),
            choice_or("alpha", "Document–topic prior α", &[("null", "50 ÷ topics")], "Fixed", &NUMBER).in_group(MORE),
            number("beta", "Topic–term prior β", 0.1).in_group(MORE),
            whole("iterations", "Sweeps", 1000.0, 50.0).in_group(MORE),
            whole("burn_in", "Discarding the first", 200.0, 0.0).in_group(MORE),
            whole("seed", "Random seed", 1.0, 0.0).in_group(MORE),
        ],
    ),
    form(
        "sentiment",
        "Sentiment scores",
        "Text",
        "Lexicon sentiment scores of a text column",
        &[
            column("column", "Text column", ANY),
            toggle("negation", "Reverse words after a negation", true),
            whole("negation_window", "Negation reaches (words)", 3.0, 1.0).when("negation", &["true"]),
            number("threshold", "Neutral band ±", 0.05),
            field("lexicon", "Words of your own (word = valence)", Kind::WordValues),
        ],
    ),
    form(
        "imputation",
        "Impute missing values",
        "",
        "Fill in missing values, once or several times",
        &[
            choice(
                "method",
                "Method",
                &[
                    ("\"normal-em\"", "Multivariate normal (EM)"),
                    ("\"low-rank-svd\"", "Low-rank SVD"),
                    ("\"mean\"", "Column mean"),
                    ("\"median\"", "Column median"),
                    ("\"multiple-chained-equations\"", "Multiple imputation: chained equations"),
                    ("\"multiple-normal-model\"", "Multiple imputation: multivariate normal"),
                ],
            ),
            columns("columns", "Columns", CONT, 1).when(
                "method",
                &["\"normal-em\"", "\"low-rank-svd\"", "\"mean\"", "\"median\"", "\"multiple-normal-model\""],
            ),
            columns("columns", "Columns", ANY, 1).when("method", &["\"multiple-chained-equations\""]),
            choice_or("rank", "Rank", &[("null", "Choose on held-out values")], "Fixed", &WHOLE)
                .when("method", &["\"low-rank-svd\""]),
            whole("imputations", "Imputations", 20.0, 2.0)
                .when("method", &["\"multiple-chained-equations\"", "\"multiple-normal-model\""]),
            whole("iterations", "Iterations", 10.0, 1.0).when("method", &["\"multiple-chained-equations\""]),
            whole("iterations", "Iterations", 50.0, 1.0).when("method", &["\"multiple-normal-model\""]),
            toggle("regularize", "Regularize the fit", true).in_group(MORE).when("method", &["\"low-rank-svd\""]),
            number("shrinkage", "Shrinkage λ", 0.0).in_group(MORE).when("method", &["\"low-rank-svd\""]),
            toggle("standardize", "Standardize the columns first", true)
                .in_group(MORE)
                .when("method", &["\"low-rank-svd\""]),
            whole("seed", "Seed", 1.0, 0.0)
                .in_group(MORE)
                .when("method", &["\"low-rank-svd\"", "\"multiple-chained-equations\"", "\"multiple-normal-model\""]),
            whole("max_iterations", "Most iterations", 1000.0, 1.0)
                .in_group(MORE)
                .when("method", &["\"normal-em\"", "\"low-rank-svd\""]),
            number("tolerance", "Convergence tolerance", 1e-8)
                .in_group(MORE)
                .when("method", &["\"normal-em\"", "\"low-rank-svd\""]),
            whole("donors", "Donors for predictive mean matching", 5.0, 1.0)
                .in_group(MORE)
                .when("method", &["\"multiple-chained-equations\""]),
            field(
                "column_methods",
                "Model of each column",
                Kind::PerColumn {
                    of: "columns",
                    choices: &[
                        ("\"pmm\"", "Predictive mean matching"),
                        ("\"bayesian-regression\"", "Bayesian linear regression"),
                        ("\"logistic\"", "Logistic regression"),
                        ("\"multinomial\"", "Multinomial logit"),
                        ("\"none\"", "Not imputed"),
                    ],
                },
            )
            .in_group(MORE)
            .when("method", &["\"multiple-chained-equations\""]),
            field("predictors", "Predictors of each column", Kind::ColumnMatrix { of: "columns" })
                .in_group(MORE)
                .when("method", &["\"multiple-chained-equations\""]),
            field("visit_order", "Visit order", Kind::Order { of: "columns" })
                .in_group(MORE)
                .when("method", &["\"multiple-chained-equations\""]),
        ],
    ),
];

/// A MANOVA contrast: a weight per level of one factor.
const CONTRAST: &[Field] = &[
    field("name", "Name", Kind::Text("Contrast")),
    column("factor", "Factor", CAT),
    field("weights", "Weights", Kind::LevelWeights { of: "factor" }).required(),
];

/// A landmark of functional data registration.
const LANDMARK: &[Field] = &[
    choice("feature", "Feature", &[("\"maximum\"", "Maximum"), ("\"minimum\"", "Minimum")]),
    optional_number("from", "Between"),
    optional_number("to", "And"),
];

#[cfg(test)]
pub(super) mod tests {
    use serde_json::{Value, json};

    use crate::{Policy, Session};

    /// Run `analysis` on the sample whose name starts with `sample`, with
    /// the settings the form makes of `values`; the report's text.
    pub(in crate::forms) fn run(sample: &str, analysis: &str, values: &Value) -> String {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with(sample)).expect("sample");
        let table = (info.build)().table;
        let form = super::super::find(analysis).expect("form");
        let settings =
            super::super::settings_from_values(form, &table, values).unwrap_or_else(|e| panic!("{analysis}: {e}"));
        let mut session = Session::new(Policy::default());
        let opened = crate::phone::call(&mut session, "open_sample", &json!({ "name": info.name })).expect("open");
        let id = opened["tables"][0]["id"].as_str().unwrap_or_default().to_owned();
        session
            .call("run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }))
            .unwrap_or_else(|e| panic!("{analysis} with {settings}: {e}"))
            .text
    }

    const FLOWERS: &[&str] = &["Sepal length", "Sepal width", "Petal length", "Petal width"];

    #[test]
    fn settings_beyond_the_samples_run() {
        run(
            "Ability tests",
            "factor-analysis",
            &json!({ "columns": [
            "Vocabulary", "Reading comprehension", "Sentence completion", "Arithmetic",
            "Number series", "Word problems"], "factors": 2, "rotation": "promax", "promax_power": 3 }),
        );
        let centers = json!([[5.0, 3.4, 1.5, 0.2], [5.9, 2.8, 4.3, 1.3], [6.6, 3.0, 5.6, 2.0]]);
        run(
            "Flower measurements",
            "clustering",
            &json!({ "method": "k-means", "columns": FLOWERS, "k": 3,
            "centers": centers, "centers_also_seeded": true }),
        );
        run(
            "Flower measurements",
            "clustering",
            &json!({ "method": "hierarchical", "distance": "gower",
            "columns": FLOWERS, "k": 4, "linkage": "average" }),
        );
        run(
            "Cell populations",
            "gaussian-mixture",
            &json!({ "columns": ["CD4 marker", "CD8 marker"],
            "structures": ["VVV", "EEE"], "max_components": 4 }),
        );
        run(
            "Flower measurements",
            "outlier-distances",
            &json!({ "columns": FLOWERS, "distance": "t2", "alpha": 0.01 }),
        );
        run(
            "Flower measurements",
            "manova",
            &json!({ "responses": FLOWERS, "predictors": ["Variety"],
            "contrasts": [{ "name": "B vs C", "factor": "Variety", "weights": { "B": 1, "C": -1 } }] }),
        );
        run(
            "Course evaluation",
            "item-analysis",
            &json!({ "items": ["Clear explanations", "Well organized",
            "Hard to follow"], "reversed": ["Hard to follow"], "scale": "1, 5" }),
        );
        run(
            "Expression profiles",
            "embedding",
            &json!({ "method": "metric-mds",
            "columns": ["Gene 01", "Gene 02", "Gene 03", "Gene 04"], "iterations": 50, "dimensions": 3 }),
        );
        run(
            "Espresso machine reviews",
            "text-exploration",
            &json!({ "column": "Review text",
            "extra_stop_words": "coffee, machine", "stem": true, "dimensions": 0 }),
        );
        run(
            "Espresso machine reviews",
            "topic-model",
            &json!({ "column": "Review text", "topics": 3,
            "alpha": 0.5, "iterations": 100, "burn_in": 20 }),
        );
        let text = run(
            "Espresso machine reviews",
            "sentiment",
            &json!({ "column": "Review text",
            "lexicon": "crema = 3, gritty = -2" }),
        );
        assert!(!text.is_empty());
    }

    #[test]
    fn imputation_settings_run() {
        let columns = json!(["Temperature (°C)", "Humidity (%)", "NO₂ (µg/m³)", "Ozone (µg/m³)", "PM2.5 (µg/m³)"]);
        run("Air quality", "imputation", &json!({ "columns": columns, "method": "low-rank-svd", "rank": 2 }));
        let off = |i: usize| (0..5).map(|j| j != i).collect::<Vec<bool>>();
        run(
            "Air quality",
            "imputation",
            &json!({ "columns": columns, "method": "multiple-chained-equations",
            "imputations": 3, "iterations": 3,
            "column_methods": [null, "bayesian-regression", null, "pmm", null],
            "predictors": (0..5).map(off).collect::<Vec<_>>(), "visit_order": [4, 3, 2, 1, 0] }),
        );
    }

    #[test]
    fn hidden_settings_stay_out() {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with("Flower")).unwrap();
        let table = (info.build)().table;
        let form = super::super::find("clustering").unwrap();
        let s = super::super::settings_from_values(
            form,
            &table,
            &json!({ "columns": FLOWERS, "linkage": "single",
            "choose_k": { "references": 20 } }),
        )
        .unwrap();
        assert_eq!(s["method"], "k-means");
        assert!(s.get("linkage").is_none(), "linkage is for hierarchical clustering: {s}");
        assert!(s["choose_k"].is_null(), "no comparison of k without its upper end: {s}");
        assert!(s.get("centers").is_none());
    }
}

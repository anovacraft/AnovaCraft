//! Forms of the Visualize menu.

use super::{
    ANY, CONT, Field, Form, Kind, LEVELS, choice, column, columns, field, form, number, optional_column,
    optional_number, switch, toggle,
};

/// A number between `min` and `max`, starting at `start`.
const fn between(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// Free text, empty at first.
const fn text(key: &'static str, label: &'static str) -> Field {
    field(key, label, Kind::Text(""))
}

/// Statistics a bar, line or heat map shows.
const STATS: &[(&str, &str)] = &[
    ("\"mean\"", "Mean"),
    ("\"median\"", "Median"),
    ("\"sum\"", "Sum"),
    ("\"count\"", "Count"),
    ("\"min\"", "Minimum"),
    ("\"max\"", "Maximum"),
    ("\"sd\"", "Standard deviation"),
];

/// Error bars of summaries and bars.
const ERROR_BARS: &[(&str, &str)] = &[
    ("\"none\"", "None"),
    ("\"se\"", "± standard error"),
    ("\"ci\"", "Confidence interval"),
    ("\"sd\"", "± standard deviation"),
];

/// Axis scales.
const SCALES: &[(&str, &str)] = &[
    ("\"linear\"", "Linear"),
    ("\"log10\"", "Log (base 10)"),
    ("\"ln\"", "Log (natural)"),
    ("\"sqrt\"", "Square root"),
    ("\"logit\"", "Logit"),
    ("\"reciprocal\"", "Reciprocal"),
];

/// Distributions of a probability plot.
const FAMILIES: &[(&str, &str)] = &[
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
    ("\"folded-normal\"", "Folded normal"),
];

/// Chart forms with settings of their own.
const PIE: &[&str] = &["\"pie\""];
const LABELLED: &[&str] = &["\"treemap\"", "\"sankey\"", "\"chord\"", "\"network\"", "\"pie\"", "\"waterfall\""];
const SIZED: &[&str] = &["\"treemap\"", "\"sankey\"", "\"chord\"", "\"pie\""];
const CLUSTER_MAP: &[&str] = &["\"cluster-map\""];
const NETWORK: &[&str] = &["\"network\""];
const RADAR: &[&str] = &["\"radar\""];
const POLAR: &[&str] = &["\"polar\""];
const WIND_ROSE: &[&str] = &["\"wind-rose\""];
const WATERFALL: &[&str] = &["\"waterfall\""];
const RIDGELINE: &[&str] = &["\"ridgeline\""];
const VECTOR: &[&str] = &["\"vector-field\""];
const ESTIMATION: &[&str] = &["\"estimation\""];
const SET: &[&str] = &["set"];

/// The graph canvas: columns in roles, the chart form, its layers and
/// axes.
static GRAPH: &[Field] = &[
    columns("encoding.x", "X", ANY, 1),
    columns("encoding.y", "Y", ANY, 0),
    optional_column("encoding.color", "Colour", ANY),
    columns("encoding.y2", "Right Y", CONT, 0).in_group("More roles"),
    optional_column("encoding.size", "Size", CONT).in_group("More roles"),
    optional_column("encoding.shape", "Shape", ANY).in_group("More roles"),
    optional_column("encoding.overlay", "Overlay", ANY).in_group("More roles"),
    optional_column("encoding.label", "Label", ANY).in_group("More roles"),
    optional_column("encoding.wrap", "Wrap panels by", ANY).in_group("More roles"),
    optional_column("encoding.group_x", "Panel columns by", ANY).in_group("More roles"),
    optional_column("encoding.group_y", "Panel rows by", ANY).in_group("More roles"),
    optional_column("encoding.page", "Pages by", ANY).in_group("More roles"),
    optional_column("encoding.freq", "Frequency", CONT).in_group("More roles"),
    optional_column("encoding.weight", "Weight", CONT).in_group("More roles"),
    choice(
        "form.kind",
        "Chart",
        &[
            ("\"panels\"", "Panels with layers"),
            ("\"scatter-matrix\"", "Scatterplot matrix"),
            ("\"margins\"", "Scatter with margin histograms"),
            ("\"multi-vari\"", "Multi-vari chart"),
            ("\"estimation\"", "Estimation plot"),
            ("\"parallel\"", "Parallel coordinates"),
            ("\"cluster-map\"", "Clustered heat map"),
            ("\"treemap\"", "Treemap"),
            ("\"pie\"", "Pie chart"),
            ("\"radar\"", "Radar chart"),
            ("\"polar\"", "Polar chart"),
            ("\"wind-rose\"", "Wind rose"),
            ("\"ternary\"", "Ternary plot"),
            ("\"waterfall\"", "Waterfall chart"),
            ("\"ridgeline\"", "Ridgeline plot"),
            ("\"vector-field\"", "Vector field"),
            ("\"sankey\"", "Sankey diagram"),
            ("\"chord\"", "Chord diagram"),
            ("\"network\"", "Network"),
        ],
    )
    .in_group("Chart"),
    toggle("form.donut", "Donut", false).in_group("Chart").when("form.kind", PIE),
    toggle("form.size_by_sum", "Size by sum", false).in_group("Chart").when("form.kind", SIZED),
    toggle("form.labels", "Labels", true).in_group("Chart").when("form.kind", LABELLED),
    toggle("form.standardize", "Standardize columns", true).in_group("Chart").when("form.kind", CLUSTER_MAP),
    toggle("form.cluster_rows", "Cluster rows", true).in_group("Chart").when("form.kind", CLUSTER_MAP),
    toggle("form.cluster_columns", "Cluster columns", true).in_group("Chart").when("form.kind", CLUSTER_MAP),
    choice(
        "form.linkage",
        "Linkage",
        &[("\"average\"", "Average"), ("\"complete\"", "Complete"), ("\"single\"", "Single"), ("\"ward\"", "Ward")],
    )
    .in_group("Chart")
    .when("form.kind", CLUSTER_MAP),
    toggle("form.values", "Show values", false).in_group("Chart").when("form.kind", CLUSTER_MAP),
    whole_between("form.iterations", "Layout iterations", 500.0, 1.0, 5000.0)
        .in_group("Chart")
        .when("form.kind", NETWORK),
    whole_between("form.seed", "Seed", 1.0, 0.0, 1e15).in_group("Chart").when("form.kind", NETWORK),
    toggle("form.group_means", "Group means", false).in_group("Chart").when("form.kind", RADAR),
    toggle("form.fill", "Fill", false).in_group("Chart").when("form.kind", RADAR),
    choice(
        "form.angle",
        "Angles",
        &[
            ("\"compass\"", "Degrees clockwise from north"),
            ("\"degrees\"", "Degrees anticlockwise from east"),
            ("\"radians\"", "Radians anticlockwise from east"),
        ],
    )
    .in_group("Chart")
    .when("form.kind", POLAR),
    toggle("form.connect", "Connect points", false).in_group("Chart").when("form.kind", POLAR),
    whole_between("form.sectors", "Sectors", 16.0, 4.0, 72.0).in_group("Chart").when("form.kind", WIND_ROSE),
    toggle("form.percent", "Percentages", true).in_group("Chart").when("form.kind", WIND_ROSE),
    toggle("form.total", "Total bar", true).in_group("Chart").when("form.kind", WATERFALL),
    whole_between("form.height", "Ridge height (%)", 150.0, 20.0, 400.0).in_group("Chart").when("form.kind", RIDGELINE),
    toggle("form.rug", "Rug", true).in_group("Chart").when("form.kind", RIDGELINE),
    whole_between("form.scale", "Arrow length (%)", 100.0, 10.0, 1000.0).in_group("Chart").when("form.kind", VECTOR),
    choice("estimation.interval", "Interval", &[("\"bca\"", "BCa bootstrap"), ("\"welch\"", "Welch t")])
        .in_group("Chart")
        .when("form.kind", ESTIMATION),
    choice("estimation.level", "Confidence", LEVELS).in_group("Chart").when("form.kind", ESTIMATION),
    whole_between("estimation.resamples", "Resamples", 5000.0, 200.0, 100_000.0)
        .in_group("Chart")
        .when("form.kind", ESTIMATION),
    whole_between("estimation.seed", "Seed", 1.0, 0.0, 1e15).in_group("Chart").when("form.kind", ESTIMATION),
    text("estimation.reference", "Reference group").in_group("Chart").when("form.kind", ESTIMATION),
    switch("points", "Points", true).in_group("Layers"),
    choice(
        "points.jitter",
        "Jitter",
        &[("\"uniform\"", "Uniform"), ("\"none\"", "None"), ("\"normal\"", "Normal"), ("\"swarm\"", "Swarm")],
    )
    .in_group("Layers")
    .when("points", SET),
    between("points.jitter_width", "Jitter width", 0.25, 0.0, 1.0).in_group("Layers").when("points", SET),
    switch("fit", "Fit line", false).in_group("Layers"),
    whole_between("fit.degree", "Degree", 1.0, 1.0, 5.0).in_group("Layers").when("fit", SET),
    toggle("fit.band", "Confidence band", true).in_group("Layers").when("fit", SET),
    toggle("fit.prediction", "Prediction band", false).in_group("Layers").when("fit", SET),
    choice("fit.level", "Confidence", LEVELS).in_group("Layers").when("fit", SET),
    toggle("fit.show_equation", "Equation", false).in_group("Layers").when("fit", SET),
    toggle("fit.show_r_squared", "R²", true).in_group("Layers").when("fit", SET),
    toggle("fit.show_p_value", "p-value", false).in_group("Layers").when("fit", SET),
    switch("smoother", "Smoother", false).in_group("Layers"),
    choice("smoother.method", "Method", &[("\"spline\"", "Smoothing spline"), ("\"loess\"", "LOESS")])
        .in_group("Layers")
        .when("smoother", SET),
    field("smoother.lambda", "Spline λ", Kind::Number { start: Some(1e-3), whole: false, min: Some(0.0), max: None })
        .in_group("Layers")
        .when("smoother", SET),
    between("smoother.span", "LOESS span", 0.75, 0.05, 4.0).in_group("Layers").when("smoother", SET),
    whole_between("smoother.local_degree", "LOESS degree", 2.0, 1.0, 2.0).in_group("Layers").when("smoother", SET),
    toggle("smoother.band", "Confidence band", false).in_group("Layers").when("smoother", SET),
    switch("box_plot", "Box plot", false).in_group("Layers"),
    toggle("box_plot.outliers", "Outliers", true).in_group("Layers").when("box_plot", SET),
    toggle("box_plot.notches", "Notches", false).in_group("Layers").when("box_plot", SET),
    switch("violin", "Violin", false).in_group("Layers"),
    between("violin.bandwidth_scale", "Bandwidth scale", 1.0, 0.05, 20.0).in_group("Layers").when("violin", SET),
    toggle("violin.quartiles", "Quartiles", true).in_group("Layers").when("violin", SET),
    switch("summary", "Summary", false).in_group("Layers"),
    choice("summary.stat", "Statistic", STATS).in_group("Layers").when("summary", SET),
    choice("summary.error_bars", "Error bars", ERROR_BARS).in_group("Layers").when("summary", SET),
    choice("summary.level", "Confidence", LEVELS).in_group("Layers").when("summary", SET),
    switch("bars", "Bars", false).in_group("Layers"),
    choice("bars.stat", "Statistic", STATS).in_group("Layers").when("bars", SET),
    choice(
        "bars.layout",
        "Layout",
        &[
            ("\"side_by_side\"", "Side by side"),
            ("\"stacked\"", "Stacked"),
            ("\"percent\"", "Stacked to 100%"),
            ("\"lollipop\"", "Lollipops"),
        ],
    )
    .in_group("Layers")
    .when("bars", SET),
    choice("bars.error_bars", "Error bars", ERROR_BARS).in_group("Layers").when("bars", SET),
    choice("bars.level", "Confidence", LEVELS).in_group("Layers").when("bars", SET),
    toggle("bars.labels", "Value labels", false).in_group("Layers").when("bars", SET),
    switch("line", "Line", false).in_group("Layers"),
    choice(
        "line.connect",
        "Connect",
        &[
            ("\"rows\"", "Rows in table order"),
            ("\"x\"", "Rows in horizontal order"),
            ("\"summary\"", "A statistic at each position"),
        ],
    )
    .in_group("Layers")
    .when("line", SET),
    choice("line.stat", "Statistic", STATS).in_group("Layers").when("line", SET),
    choice(
        "line.fill",
        "Fill",
        &[("\"none\"", "Lines only"), ("\"area\"", "Area under each line"), ("\"stacked\"", "Stacked areas")],
    )
    .in_group("Layers")
    .when("line", SET),
    switch("heatmap", "Heat map", false).in_group("Layers"),
    choice("heatmap.stat", "Statistic", STATS).in_group("Layers").when("heatmap", SET),
    toggle("heatmap.labels", "Value labels", true).in_group("Layers").when("heatmap", SET),
    switch("histogram", "Histogram", false).in_group("Layers"),
    field("histogram.bins", "Bins", Kind::Number { start: None, whole: true, min: Some(1.0), max: Some(1000.0) })
        .in_group("Layers")
        .when("histogram", SET),
    field("histogram.bin_width", "Bin width", Kind::Number { start: None, whole: false, min: Some(0.0), max: None })
        .in_group("Layers")
        .when("histogram", SET),
    toggle("histogram.stacked", "Stacked", false).in_group("Layers").when("histogram", SET),
    toggle("histogram.density", "Density scale", false).in_group("Layers").when("histogram", SET),
    switch("dot_plot", "Dot plot", false).in_group("Layers"),
    optional_number("dot_plot.width", "Dot width").in_group("Layers").when("dot_plot", SET),
    switch("probability_plot", "Probability plot", false).in_group("Layers"),
    choice("probability_plot.distribution", "Distribution", FAMILIES).in_group("Layers").when("probability_plot", SET),
    toggle("probability_plot.band", "Confidence band", true).in_group("Layers").when("probability_plot", SET),
    choice("probability_plot.level", "Confidence", LEVELS).in_group("Layers").when("probability_plot", SET),
    switch("ecdf", "ECDF", false).in_group("Layers"),
    toggle("ecdf.band", "Confidence band", false).in_group("Layers").when("ecdf", SET),
    choice("ecdf.level", "Confidence", LEVELS).in_group("Layers").when("ecdf", SET),
    switch("ellipse", "Ellipse", false).in_group("Layers"),
    field("ellipse.levels", "Coverage", Kind::Numbers).in_group("Layers").when("ellipse", SET),
    toggle("ellipse.correlation", "Correlation", true).in_group("Layers").when("ellipse", SET),
    switch("contour", "Contours", false).in_group("Layers"),
    field("contour.fractions", "Fractions", Kind::Numbers).in_group("Layers").when("contour", SET),
    between("contour.bandwidth_scale", "Bandwidth scale", 1.0, 0.05, 20.0).in_group("Layers").when("contour", SET),
    toggle("contour.filled", "Filled", false).in_group("Layers").when("contour", SET),
    switch("bins", "Bins", false).in_group("Layers"),
    toggle("bins.hexagonal", "Hexagons", true).in_group("Layers").when("bins", SET),
    whole_between("bins.bins", "Bins", 20.0, 2.0, 200.0).in_group("Layers").when("bins", SET),
    switch("hull", "Hulls", false).in_group("Layers"),
    toggle("hull.fill", "Fill", true).in_group("Layers").when("hull", SET),
    switch("function", "Formula", false).in_group("Layers"),
    field("function.formulas", "Formulas", Kind::Words).in_group("Layers").when("function", SET),
    switch("brackets", "Brackets", false).in_group("Layers"),
    choice(
        "brackets.test",
        "Test",
        &[
            ("\"tukey-kramer\"", "Tukey–Kramer"),
            ("\"games-howell\"", "Games–Howell"),
            ("\"holm-t\"", "Holm-adjusted t"),
            ("\"dunnett\"", "Dunnett"),
        ],
    )
    .in_group("Layers")
    .when("brackets", SET),
    choice(
        "brackets.label",
        "Label",
        &[("\"both\"", "p-value and stars"), ("\"p-value\"", "p-value"), ("\"stars\"", "Stars")],
    )
    .in_group("Layers")
    .when("brackets", SET),
    toggle("brackets.only_significant", "Significant pairs only", false).in_group("Layers").when("brackets", SET),
    between("brackets.alpha", "Significance level α", 0.05, 1e-6, 0.5).in_group("Layers").when("brackets", SET),
    choice("x_scale", "X scale", SCALES).in_group("Axes"),
    choice("y_scale", "Y scale", SCALES).in_group("Axes"),
];

/// A whole number between `min` and `max`, starting at `start`.
const fn whole_between(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: true, min: Some(min), max: Some(max) })
}

pub(super) static FORMS: &[Form] = &[
    form(
        "graph",
        "Graph canvas",
        "",
        "Columns in roles, a chart form and layers: points, fits, bars, boxes and more",
        GRAPH,
    ),
    form(
        "scatter-3d",
        "3-D scatter plot",
        "",
        "Rows placed by three columns in a box you can turn, with colour, size and shape",
        &[
            column("x", "Across (x)", CONT),
            column("y", "Depth (y)", CONT),
            column("z", "Up (z)", CONT),
            optional_column("color", "Colour", ANY),
            optional_column("size", "Size", CONT),
            optional_column("shape", "Shape", ANY),
            toggle("drop_lines", "Drop lines", false).in_group("View"),
            number("camera.turn", "Turn (°)", -35.0).in_group("View"),
            number("camera.tilt", "Tilt (°)", 30.0).in_group("View"),
        ],
    ),
    form(
        "data-surface",
        "Contour and surface plot",
        "",
        "A response over two columns as a contour plot and a surface you can turn",
        &[
            column("x", "Across (x)", CONT),
            column("y", "Depth (y)", CONT),
            column("z", "Response", CONT),
            choice(
                "method",
                "Surface",
                &[
                    ("\"triangulation\"", "Triangulation (linear)"),
                    ("\"spline\"", "Thin-plate spline (through the data)"),
                    ("\"smoothing-spline\"", "Smoothing thin-plate spline"),
                ],
            ),
            whole_between("grid", "Grid divisions", 40.0, 8.0, 120.0).in_group("More"),
            whole_between("levels", "Contour levels", 10.0, 1.0, 40.0).in_group("View"),
            toggle("contour_plot", "Contour plot", true).in_group("View"),
            toggle("filled", "Filled contours", true).in_group("View"),
            toggle("surface", "Surface", true).in_group("View"),
            toggle("surface_contours", "Contours on the surface", true).in_group("View"),
            toggle("floor_map", "Contour map on the floor", true).in_group("View"),
            toggle("points", "Observations", true).in_group("View"),
            number("camera.turn", "Turn (°)", -35.0).in_group("View"),
            number("camera.tilt", "Tilt (°)", 30.0).in_group("View"),
        ],
    ),
    form(
        "image-plot",
        "Image plot",
        "",
        "A column drawn as a picture over an evenly spaced x–y grid, with a colour bar",
        &[
            column("x", "Across (x)", CONT),
            column("y", "Down (y)", CONT),
            column("value", "Value", CONT),
            choice(
                "scale",
                "Colours",
                &[
                    ("\"grey\"", "Grey"),
                    ("\"sequential\"", "Sequential (blue to yellow)"),
                    ("\"heat\"", "Heat (yellow to red)"),
                    ("\"spectrum\"", "Spectrum (blue to red)"),
                    ("\"diverging\"", "Diverging (blue, neutral, red)"),
                ],
            ),
            toggle("reverse", "Reverse the colours", true),
            field("limits", "Colour range", Kind::Numbers),
            choice("y_down", "Vertical axis", &[("true", "Downwards"), ("false", "Upwards")]),
            toggle("equal_aspect", "Equal scale", true),
        ],
    ),
];

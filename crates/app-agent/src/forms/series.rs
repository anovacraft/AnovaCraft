//! Forms of the Series and Signals menu.
//!
//! Each mirrors its desktop dialog (`series_explore_dialog`,
//! `forecast_dialog`, `signal_dialog`, `signal_processing_dialog`,
//! `image_analysis_dialog`): one report per series, with the dialog's
//! defaults and the settings it shows only for some choices.

use super::{
    ANY, CONT, Field, Form, Kind, Rule, When, choice, choice_or, column, field, form, optional_column, optional_number,
    section, toggle, whole,
};

// ---------------------------------------------------------------- helpers

/// A number starting at `start`, between `min` and `max`.
const fn ranged(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: Some(min), max: Some(max) })
}

/// A whole number starting at `start`, between `min` and `max`.
const fn whole_in(key: &'static str, label: &'static str, start: f64, min: f64, max: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: true, min: Some(min), max: Some(max) })
}

/// A whole number of at least 1, typed after choosing "other".
const COUNT: Kind = Kind::Number { start: None, whole: true, min: Some(1.0), max: None };
/// A Box–Cox λ, typed after choosing "other".
const LAMBDA: Kind = Kind::Number { start: Some(0.0), whole: false, min: Some(-3.0), max: Some(3.0) };

/// Observations per seasonal cycle; empty: from the time column.
const PERIOD: Field =
    field("period", "Observations per cycle", Kind::Number { start: None, whole: true, min: Some(1.0), max: None });
/// The time column labelling the axis.
const TIME: Field = optional_column("time", "Time", CONT);
/// The confidence level of limits or intervals.
const CONFIDENCE: Field = ranged("confidence", "Confidence level", 0.95, 0.5, 0.999).in_group("Options");
/// Box–Cox transformation.
const BOX_COX: Field = choice_or(
    "box_cox",
    "Box–Cox transformation",
    &[("\"none\"", "None"), ("\"guerrero\"", "λ by Guerrero's method")],
    "λ",
    &LAMBDA,
);
/// Forecast horizon.
const HORIZON: Field = whole_in("horizon", "Periods to forecast", 12.0, 1.0, 1000.0);
/// Prediction interval levels (fractions).
const INTERVALS: Field = field("levels", "Interval levels", Kind::Numbers).in_group("Options");

/// Signal analyses: the optional x, group and sampling rate.
const SIGNAL_X: Field = optional_column("x", "Time or position", CONT);
const SIGNAL_GROUP: Field = optional_column("group", "One signal per", ANY);
const SAMPLING_RATE: Field = optional_number("sampling_rate", "Samples per unit of time").when("x", &["unset"]);

/// Image analyses: the pixel positions and an optional group.
const IMAGE_X: Field = column("x", "x (across)", CONT);
const IMAGE_Y: Field = column("y", "y (down)", CONT);
const IMAGE_GROUP: Field = optional_column("group", "One image per", ANY);

/// Spectral windows; Hann first.
const WINDOWS: &[(&str, &str)] = &[
    ("\"hann\"", "Hann"),
    ("\"rectangular\"", "Rectangular (none)"),
    ("\"hamming\"", "Hamming"),
    ("\"blackman\"", "Blackman"),
    ("\"flat-top\"", "Flat-top"),
    ("\"kaiser\"", "Kaiser"),
    ("\"tukey\"", "Tukey"),
];
/// FIR windows; Hamming first.
const FIR_WINDOWS: &[(&str, &str)] = &[
    ("\"hamming\"", "Hamming"),
    ("\"rectangular\"", "Rectangular (none)"),
    ("\"hann\"", "Hann"),
    ("\"blackman\"", "Blackman"),
    ("\"flat-top\"", "Flat-top"),
    ("\"kaiser\"", "Kaiser"),
    ("\"tukey\"", "Tukey"),
];

const IIR: &[&str] = &["\"butterworth\"", "\"chebyshev1\"", "\"chebyshev2\"", "\"elliptic\""];
const NOT_NOTCH: &[&str] =
    &["\"butterworth\"", "\"chebyshev1\"", "\"chebyshev2\"", "\"elliptic\"", "\"fir\"", "\"fft\""];
const ONE_EDGE: &[&str] = &["\"lowpass\"", "\"highpass\""];
const TWO_EDGES: &[&str] = &["\"bandpass\"", "\"bandstop\""];
const NOT_AUTOMATIC: &[&str] = &[
    "\"simple\"",
    "\"holt-linear\"",
    "\"damped-trend\"",
    "\"holt-winters-additive\"",
    "\"holt-winters-multiplicative\"",
    "\"custom\"",
];
const RESAMPLED: &[&str] = &["\"pchip\"", "\"linear\"", "\"spline\"", "\"natural-spline\""];
const IMAGE_BANDS: &[&str] = &["\"lowpass\"", "\"highpass\"", "\"bandpass\"", "\"bandreject\""];

// ---------------------------------------------------------------- forms

pub(super) static FORMS: &[Form] = &[
    form(
        "series-description",
        "Series description",
        "Explore",
        "Time series plot, autocorrelation, white-noise and unit-root tests",
        &[
            column("column", "Series", CONT),
            TIME,
            PERIOD,
            BOX_COX,
            whole_in("differences", "Differences", 0.0, 0.0, 3.0),
            whole_in("seasonal_differences", "Seasonal differences", 0.0, 0.0, 2.0),
            choice_or("max_lag", "Lags", &[("null", "Automatic")], "Up to", &COUNT),
            toggle("bartlett", "Bartlett limits", false),
            toggle("unit_root", "Unit-root tests (ADF, KPSS)", true),
            choice(
                "adf",
                "Dickey–Fuller terms",
                &[("\"constant\"", "Constant"), ("\"none\"", "None"), ("\"trend\"", "Constant and trend")],
            )
            .when("unit_root", &["true"]),
            toggle("spectrum", "Spectral density", false),
            choice(
                "spans",
                "Spectrum smoothing",
                &[
                    ("[3,3]", "Moderate (3, 3)"),
                    ("[]", "None"),
                    ("[3]", "Light (3)"),
                    ("[5,5]", "Strong (5, 5)"),
                    ("[7,7]", "Very strong (7, 7)"),
                ],
            )
            .when("spectrum", &["true"]),
            choice("spectrum_axis", "Spectrum against", &[("\"frequency\"", "Frequency"), ("\"period\"", "Period")])
                .when("spectrum", &["true"]),
            CONFIDENCE,
        ],
    ),
    form(
        "decomposition",
        "Decomposition",
        "Explore",
        "Trend, seasonal and remainder by classical or STL decomposition",
        &[
            column("column", "Series", CONT),
            TIME,
            PERIOD,
            choice(
                "method",
                "Method",
                &[
                    ("\"classical-multiplicative\"", "Classical, multiplicative"),
                    ("\"classical-additive\"", "Classical, additive"),
                    ("\"stl\"", "STL (LOESS)"),
                ],
            ),
            choice_or(
                "seasonal_window",
                "Seasonal pattern",
                &[("\"periodic\"", "The same every cycle")],
                "Span",
                &Kind::Number { start: Some(13.0), whole: true, min: Some(7.0), max: None },
            )
            .when("method", &["\"stl\""]),
            toggle("robust", "Robust to outliers", false).when("method", &["\"stl\""]),
        ],
    ),
    form(
        "trend-models",
        "Trend models",
        "Explore",
        "Linear, quadratic, exponential or logistic trend, or a moving average, with forecasts",
        &[
            column("column", "Series", CONT),
            TIME,
            PERIOD,
            choice(
                "model",
                "Model",
                &[
                    ("\"linear\"", "Linear"),
                    ("\"quadratic\"", "Quadratic"),
                    ("\"exponential\"", "Exponential growth"),
                    ("\"logistic\"", "Logistic S-curve"),
                    ("\"moving-average\"", "Moving average"),
                ],
            ),
            whole_in("span", "Observations averaged", 3.0, 1.0, 500.0).when("model", &["\"moving-average\""]),
            HORIZON,
            ranged("confidence", "Prediction interval level", 0.95, 0.5, 0.999).in_group("Options"),
        ],
    ),
    form(
        "cross-correlation",
        "Cross-correlation",
        "Explore",
        "Correlation of an input and an output series at leads and lags",
        &[
            column("input", "Input series", CONT),
            column("column", "Output series", CONT),
            TIME,
            PERIOD,
            choice_or("max_lag", "Lags either way", &[("null", "Automatic")], "Up to", &COUNT),
            choice_or(
                "prewhiten",
                "Prewhitening",
                &[("\"none\"", "None"), ("\"aic\"", "Autoregression, order by AIC")],
                "Autoregression of order",
                &Kind::Number { start: Some(1.0), whole: true, min: Some(0.0), max: Some(50.0) },
            ),
            CONFIDENCE,
        ],
    ),
    form(
        "exponential-smoothing",
        "Exponential smoothing",
        "Forecasting models",
        "Level, trend and seasonal smoothing with forecasts and prediction limits",
        &[
            column("column", "Series", CONT),
            TIME,
            PERIOD,
            HORIZON,
            choice(
                "model",
                "Model",
                &[
                    ("\"automatic\"", "Automatic (smallest AICc)"),
                    ("\"simple\"", "Simple exponential smoothing"),
                    ("\"holt-linear\"", "Holt linear trend"),
                    ("\"damped-trend\"", "Damped trend"),
                    ("\"holt-winters-additive\"", "Holt–Winters, additive seasonality"),
                    ("\"holt-winters-multiplicative\"", "Holt–Winters, multiplicative seasonality"),
                    ("\"custom\"", "Custom combination"),
                ],
            ),
            choice("error", "Errors", &[("\"additive\"", "Additive"), ("\"multiplicative\"", "Multiplicative")])
                .when("model", &["\"custom\""]),
            choice("trend", "Trend", &[("\"additive\"", "Additive"), ("\"none\"", "None"), ("\"damped\"", "Damped")])
                .when("model", &["\"custom\""]),
            choice(
                "seasonal",
                "Seasonality",
                &[("\"none\"", "None"), ("\"additive\"", "Additive"), ("\"multiplicative\"", "Multiplicative")],
            )
            .when("model", &["\"custom\""]),
            toggle("allow_multiplicative", "Consider multiplicative errors and seasonality", true)
                .when("model", &["\"automatic\""]),
            toggle("allow_damped", "Consider damped trends", true).when("model", &["\"automatic\""]),
            optional_number("alpha", "α (level)").in_group("Fixed parameters").when("model", NOT_AUTOMATIC),
            optional_number("beta", "β (slope)").in_group("Fixed parameters").when("model", NOT_AUTOMATIC),
            optional_number("gamma", "γ (seasonal)").in_group("Fixed parameters").when("model", NOT_AUTOMATIC),
            optional_number("phi", "φ (damping)").in_group("Fixed parameters").when("model", NOT_AUTOMATIC),
            INTERVALS,
        ],
    ),
    form(
        "arima",
        "ARIMA",
        "Forecasting models",
        "Seasonal ARIMA, orders chosen or searched, with forecasts and prediction limits",
        &[
            column("column", "Series", CONT),
            TIME,
            PERIOD,
            HORIZON,
            choice_or("orders", "Orders", &[("\"automatic\"", "Automatic search")], "p, d, q", &Kind::Numbers),
            toggle("stepwise", "Stepwise search", true).when("orders", &["\"automatic\""]),
            toggle("allow_constant", "Consider a mean or drift", true).when("orders", &["\"automatic\""]),
            field("seasonal_orders", "Seasonal P, D, Q", Kind::Numbers).when("orders", &["other"]),
            toggle("constant", "Include a mean or drift", false).when("orders", &["other"]),
            field(
                "inputs",
                "Inputs",
                Kind::Rows {
                    fields: &[
                        column("column", "Input", CONT),
                        choice_or(
                            "delay",
                            "Delay",
                            &[("\"automatic\"", "From the data")],
                            "Observations",
                            &Kind::Number { start: Some(0.0), whole: true, min: Some(0.0), max: Some(100.0) },
                        ),
                        whole_in("numerator", "Numerator order", 0.0, 0.0, 6.0),
                        whole_in("denominator", "Denominator order", 0.0, 0.0, 3.0),
                    ],
                    min: 0,
                },
            )
            .in_group("Input series"),
            BOX_COX.in_group("Options"),
            INTERVALS,
        ],
    ),
    form(
        "signal-smoothing",
        "Smoothing",
        "Signals and spectra",
        "Savitzky–Golay, moving-average, exponential, running median or percentile, or Gaussian smoothing",
        &[
            column("y", "Signal", CONT),
            optional_column("x", "Order by", CONT),
            optional_column("group", "One signal per", ANY),
            choice(
                "method",
                "Method",
                &[
                    ("\"savitzky-golay\"", "Savitzky–Golay"),
                    ("\"moving-average\"", "Moving average (centred)"),
                    ("\"trailing-average\"", "Moving average (trailing)"),
                    ("\"exponential\"", "Exponential"),
                    ("\"running-median\"", "Running median"),
                    ("\"running-percentile\"", "Running percentile"),
                    ("\"gaussian\"", "Gaussian kernel"),
                ],
            ),
            whole_in("window", "Window (points)", 11.0, 3.0, 1001.0).when(
                "method",
                &["\"savitzky-golay\"", "\"moving-average\"", "\"running-median\"", "\"running-percentile\""],
            ),
            whole_in("window", "Window (points)", 11.0, 1.0, 1001.0).when("method", &["\"trailing-average\""]),
            whole_in("order", "Degree", 3.0, 0.0, 10.0).when("method", &["\"savitzky-golay\""]),
            whole_in("derivative", "Derivative", 0.0, 0.0, 4.0).when("method", &["\"savitzky-golay\""]),
            ranged("alpha", "Weight α", 0.3, 0.01, 1.0).when("method", &["\"exponential\""]),
            ranged("percentile", "Percentile", 50.0, 0.0, 100.0).when("method", &["\"running-percentile\""]),
            ranged("sigma", "Standard deviation (points)", 2.0, 0.1, 200.0).when("method", &["\"gaussian\""]),
        ],
    ),
    form(
        "curve-calculus",
        "Derivatives and integrals",
        "Signals and spectra",
        "Derivative, running integral and even resampling of y against x",
        &[
            column("y", "y", CONT),
            column("x", "x", CONT),
            optional_column("group", "One curve per", ANY),
            choice(
                "derivative",
                "Derivative",
                &[("\"central\"", "Central differences"), ("\"savitzky-golay\"", "Savitzky–Golay")],
            ),
            whole("window", "Window", 11.0, 3.0).when("derivative", &["\"savitzky-golay\""]),
            whole_in("order", "Degree", 3.0, 1.0, 10.0).when("derivative", &["\"savitzky-golay\""]),
            choice("integral", "Integral", &[("\"trapezoid\"", "Trapezoid rule"), ("\"simpson\"", "Simpson's rule")]),
            choice(
                "resample",
                "Resample onto even x",
                &[
                    ("null", "No"),
                    ("\"pchip\"", "Shape-preserving cubic (PCHIP)"),
                    ("\"linear\"", "Linear"),
                    ("\"spline\"", "Cubic spline"),
                    ("\"natural-spline\"", "Natural cubic spline"),
                ],
            ),
            whole_in("points", "Points", 101.0, 2.0, 100_000.0).when("resample", RESAMPLED),
        ],
    ),
    form(
        "spectrum-peaks",
        "Peak finding and fitting",
        "Signals and spectra",
        "Baseline removal, peaks above the noise, and fits of overlapping peaks",
        &[
            column("y", "y (intensity)", CONT),
            column("x", "x (position)", CONT),
            optional_column("curve", "One spectrum per", ANY),
            choice(
                "baseline",
                "Baseline",
                &[
                    ("\"arpls\"", "arPLS"),
                    ("\"asls\"", "Asymmetric least squares"),
                    ("\"snip\"", "SNIP"),
                    ("\"column\"", "Known (a column)"),
                    ("\"none\"", "None"),
                ],
            )
            .in_group("Baseline"),
            field("lambda", "Smoothness λ", Kind::Number { start: Some(1e5), whole: false, min: Some(1.0), max: None })
                .in_group("Baseline")
                .when("baseline", &["\"arpls\"", "\"asls\""]),
            ranged("p", "Asymmetry p", 0.01, 0.0001, 0.5).in_group("Baseline").when("baseline", &["\"asls\""]),
            whole_in("half_window", "Half-window (points)", 20.0, 1.0, 1000.0)
                .in_group("Baseline")
                .when("baseline", &["\"snip\""]),
            toggle("decreasing", "Decreasing windows", true).in_group("Baseline").when("baseline", &["\"snip\""]),
            toggle("lls", "Log–log–square-root scale", false).in_group("Baseline").when("baseline", &["\"snip\""]),
            column("baseline_column", "Baseline column", CONT).in_group("Baseline").when("baseline", &["\"column\""]),
            ranged("min_height", "Height at least (× noise)", 3.0, 0.0, 1000.0).in_group("Peak finding"),
            ranged("min_prominence", "Prominence at least (× noise)", 5.0, 0.0, 1000.0).in_group("Peak finding"),
            field(
                "min_separation",
                "Peaks at least this far apart",
                Kind::Number { start: Some(0.0), whole: false, min: Some(0.0), max: None },
            )
            .in_group("Peak finding"),
            toggle("smooth", "Smooth before searching", true).in_group("Peak finding"),
            whole("smooth_window", "Smoothing window", 11.0, 3.0).in_group("Peak finding").when("smooth", &["true"]),
            whole_in("smooth_order", "Smoothing degree", 3.0, 0.0, 10.0)
                .in_group("Peak finding")
                .when("smooth", &["true"]),
            section("fit", "Fit a peak model", false).in_group("Peak fit"),
            choice(
                "fit.shape",
                "Peak shape",
                &[
                    ("\"gaussian\"", "Gaussian"),
                    ("\"lorentzian\"", "Lorentzian"),
                    ("\"pseudo-voigt\"", "Pseudo-Voigt"),
                    ("\"voigt\"", "Voigt"),
                    ("\"split-gaussian\"", "Split Gaussian (asymmetric)"),
                    ("\"split-lorentzian\"", "Split Lorentzian (asymmetric)"),
                ],
            )
            .in_group("Peak fit")
            .when("fit", &["true"]),
            choice(
                "fit.baseline",
                "Baseline under the peaks",
                &[("\"constant\"", "Constant"), ("\"none\"", "None"), ("\"linear\"", "Straight line")],
            )
            .in_group("Peak fit")
            .when("fit", &["true"]),
            choice_or(
                "fit.peaks",
                "Number of peaks",
                &[("null", "The peaks found")],
                "The most prominent",
                &Kind::Number { start: Some(2.0), whole: true, min: Some(1.0), max: Some(12.0) },
            )
            .in_group("Peak fit")
            .when("fit", &["true"]),
            field("fit.centres", "Or start at centres", Kind::Numbers).in_group("Peak fit").when("fit", &["true"]),
            toggle("fit.compare", "Compare fits with 1, 2, … peaks", true).in_group("Peak fit").when("fit", &["true"]),
            toggle("fit.common_width", "One width for every peak", false).in_group("Peak fit").when("fit", &["true"]),
            choice_or(
                "fit.spacing",
                "Centres",
                &[("\"free\"", "Free"), ("\"equal\"", "Equally spaced")],
                "Spaced by",
                &Kind::Number { start: Some(10.0), whole: false, min: None, max: None },
            )
            .in_group("Peak fit")
            .when("fit", &["true"]),
        ],
    )
    .rules(&[Rule { when: When { key: "smooth", is: &["false"] }, key: "smooth_window", to: "null" }]),
    form(
        "fourier-spectrum",
        "Fourier spectrum",
        "Signals and spectra",
        "Amplitude, power and phase spectra, Welch's average and a spectrogram",
        &[
            column("column", "Signal", CONT),
            SIGNAL_X,
            SAMPLING_RATE,
            SIGNAL_GROUP,
            choice("window", "Window", WINDOWS),
            choice(
                "detrend",
                "Remove first",
                &[("\"mean\"", "The mean"), ("\"none\"", "Nothing"), ("\"linear\"", "A straight-line trend")],
            ),
            choice("padding", "Zero padding", &[("1", "None"), ("2", "2×"), ("4", "4×"), ("8", "8×")]),
            toggle("power_of_two", "Round up to a power of two", false),
            toggle("decibels", "Power in decibels", true),
            toggle("phase", "Phase spectrum", false),
            whole_in("peaks", "Dominant frequencies listed", 5.0, 0.0, 50.0),
            toggle("welch", "Welch's averaged spectrum", false).in_group("Segments"),
            toggle("spectrogram", "Spectrogram", false).in_group("Segments"),
            whole_in("segment_length", "Segment length", 256.0, 8.0, 1_048_576.0).in_group("Segments"),
            ranged("overlap_percent", "Overlap (%)", 50.0, 0.0, 95.0).in_group("Segments"),
            choice("sides", "Spectrum", &[("\"one\"", "One-sided"), ("\"two\"", "Two-sided")]).in_group("Options"),
            choice("scaling", "Power as", &[("\"density\"", "Density"), ("\"spectrum\"", "Power at each frequency")])
                .in_group("Options"),
        ],
    ),
    form(
        "digital-filter",
        "Digital filter",
        "Signals and spectra",
        "Low-, high-, band-pass and band-stop filters, and a notch",
        &[
            column("column", "Signal", CONT),
            SIGNAL_X,
            SAMPLING_RATE,
            SIGNAL_GROUP,
            choice(
                "design",
                "Filter",
                &[
                    ("\"butterworth\"", "Butterworth"),
                    ("\"chebyshev1\"", "Chebyshev type I"),
                    ("\"chebyshev2\"", "Chebyshev type II"),
                    ("\"elliptic\"", "Elliptic"),
                    ("\"fir\"", "FIR, windowed sinc"),
                    ("\"fft\"", "FFT"),
                    ("\"notch\"", "Notch"),
                ],
            ),
            choice("cutoff_shape", "Cut-off", &[("\"ideal\"", "Ideal"), ("\"smooth\"", "Smooth")])
                .when("design", &["\"fft\""]),
            choice(
                "band",
                "Band",
                &[
                    ("\"lowpass\"", "Low pass"),
                    ("\"highpass\"", "High pass"),
                    ("\"bandpass\"", "Band pass"),
                    ("\"bandstop\"", "Band stop"),
                ],
            )
            .when("design", NOT_NOTCH),
            optional_number("low", "Frequency to remove").required().when("design", &["\"notch\""]),
            optional_number("low", "Cut-off frequency").required().when("band", ONE_EDGE),
            optional_number("low", "From").required().when("band", TWO_EDGES),
            optional_number("high", "To").required().when("band", TWO_EDGES),
            whole_in("order", "Order", 4.0, 1.0, 30.0).when("design", IIR),
            whole_in("order", "Order", 4.0, 1.0, 30.0).when("cutoff_shape", &["\"smooth\""]),
            ranged("ripple_db", "Pass-band ripple (dB)", 1.0, 0.01, 20.0)
                .when("design", &["\"chebyshev1\"", "\"elliptic\""]),
            ranged("attenuation_db", "Stop-band attenuation (dB)", 40.0, 1.0, 200.0)
                .when("design", &["\"chebyshev2\"", "\"elliptic\""]),
            whole_in("taps", "Taps", 61.0, 3.0, 4001.0).when("design", &["\"fir\""]),
            choice("window", "Window", FIR_WINDOWS).when("design", &["\"fir\""]),
            ranged("quality", "Quality factor", 30.0, 0.5, 1000.0).when("design", &["\"notch\""]),
            toggle("zero_phase", "Zero phase", true).when(
                "design",
                &["\"butterworth\"", "\"chebyshev1\"", "\"chebyshev2\"", "\"elliptic\"", "\"fir\"", "\"notch\""],
            ),
        ],
    ),
    form(
        "signal-correlation",
        "Convolution and correlation",
        "Signals and spectra",
        "Cross- and autocorrelation, convolution, deconvolution and the envelope",
        &[
            column("column", "Signal", CONT),
            SIGNAL_X,
            SAMPLING_RATE,
            SIGNAL_GROUP,
            choice(
                "operation",
                "Operation",
                &[
                    ("\"cross-correlation\"", "Cross-correlation"),
                    ("\"autocorrelation\"", "Autocorrelation"),
                    ("\"convolution\"", "Convolution with a kernel"),
                    ("\"deconvolution\"", "Deconvolution by a kernel"),
                    ("\"envelope\"", "Envelope and phase"),
                ],
            ),
            column("other", "Second signal", CONT).when("operation", &["\"cross-correlation\""]),
            column("kernel", "Kernel", CONT).when("operation", &["\"convolution\"", "\"deconvolution\""]),
            choice(
                "scaling",
                "Normalisation",
                &[
                    ("\"coefficient\"", "Correlation coefficient"),
                    ("\"biased\"", "Divided by n"),
                    ("\"unbiased\"", "Divided by overlap"),
                    ("\"none\"", "Raw sums"),
                ],
            )
            .when("operation", &["\"cross-correlation\"", "\"autocorrelation\""]),
            choice_or("max_lag", "Lags", &[("null", "A quarter of the length")], "Up to", &COUNT)
                .when("operation", &["\"cross-correlation\"", "\"autocorrelation\""]),
            toggle("normalize", "Divide the kernel by its sum", true).when("operation", &["\"convolution\""]),
            choice("method", "Method", &[("\"wiener\"", "Wiener"), ("\"richardson-lucy\"", "Richardson–Lucy")])
                .when("operation", &["\"deconvolution\""]),
            ranged("noise_ratio", "Noise-to-signal ratio", 0.01, 0.0, 100.0).when("method", &["\"wiener\""]),
            whole_in("iterations", "Iterations", 30.0, 1.0, 10_000.0).when("method", &["\"richardson-lucy\""]),
        ],
    ),
    form(
        "wavelet-analysis",
        "Wavelets",
        "Signals and spectra",
        "Multilevel wavelet decomposition, denoising and a scalogram",
        &[
            column("column", "Signal", CONT),
            SIGNAL_X,
            SAMPLING_RATE,
            SIGNAL_GROUP,
            choice(
                "wavelet",
                "Wavelet",
                &[
                    ("\"db4\"", "db4"),
                    ("\"haar\"", "haar"),
                    ("\"db1\"", "db1"),
                    ("\"db2\"", "db2"),
                    ("\"db3\"", "db3"),
                    ("\"db5\"", "db5"),
                    ("\"db6\"", "db6"),
                    ("\"db7\"", "db7"),
                    ("\"db8\"", "db8"),
                    ("\"db9\"", "db9"),
                    ("\"db10\"", "db10"),
                    ("\"sym2\"", "sym2"),
                    ("\"sym3\"", "sym3"),
                    ("\"sym4\"", "sym4"),
                    ("\"sym5\"", "sym5"),
                    ("\"sym6\"", "sym6"),
                    ("\"sym7\"", "sym7"),
                    ("\"sym8\"", "sym8"),
                    ("\"sym9\"", "sym9"),
                    ("\"sym10\"", "sym10"),
                    ("\"coif1\"", "coif1"),
                    ("\"coif2\"", "coif2"),
                    ("\"coif3\"", "coif3"),
                    ("\"coif4\"", "coif4"),
                    ("\"coif5\"", "coif5"),
                ],
            ),
            choice(
                "extension",
                "At the ends",
                &[("\"symmetric\"", "Symmetric (mirror)"), ("\"periodic\"", "Periodic"), ("\"zero\"", "Zeros")],
            ),
            choice_or(
                "levels",
                "Levels",
                &[("null", "As many as the length allows")],
                "Set",
                &Kind::Number { start: Some(4.0), whole: true, min: Some(1.0), max: Some(20.0) },
            ),
            toggle("denoise", "Denoise", true),
            choice(
                "threshold_rule",
                "Threshold",
                &[("\"universal\"", "Universal"), ("\"sure\"", "SURE"), ("\"fixed\"", "Fixed")],
            )
            .when("denoise", &["true"]),
            field(
                "threshold",
                "Threshold value",
                Kind::Number { start: Some(1.0), whole: false, min: Some(0.0), max: None },
            )
            .when("threshold_rule", &["\"fixed\""]),
            choice("shrinkage", "Shrinkage", &[("\"soft\"", "Soft"), ("\"hard\"", "Hard")]).when("denoise", &["true"]),
            choice(
                "noise",
                "Noise level from",
                &[("\"finest\"", "The finest level"), ("\"each-level\"", "Each level")],
            )
            .when("denoise", &["true"]),
            toggle("scalogram", "Scalogram", false),
            choice(
                "continuous_wavelet",
                "Mother wavelet",
                &[("\"morlet\"", "Morlet"), ("\"mexican-hat\"", "Mexican hat")],
            )
            .when("scalogram", &["true"]),
            whole_in("scales", "Scales", 48.0, 4.0, 200.0).when("scalogram", &["true"]),
        ],
    ),
    form(
        "image-spectrum",
        "Image spectrum",
        "Images",
        "2-D power spectrum: radial, angular and directional profiles and dominant patterns",
        &[
            column("column", "Value", CONT),
            IMAGE_X,
            IMAGE_Y,
            IMAGE_GROUP,
            choice(
                "window",
                "Window",
                &[
                    ("\"separable-hann\"", "Hann across and down"),
                    ("\"radial-hann\"", "Radial Hann"),
                    ("\"none\"", "None"),
                ],
            ),
            choice(
                "padding",
                "Padding",
                &[("\"none\"", "None (periodic)"), ("\"zero\"", "Zeros to a fast size"), ("\"mirror\"", "Mirror")],
            ),
            toggle("remove_mean", "Remove the mean first", true),
            toggle("phase", "Phase spectrum", false),
            toggle("radial", "Radial spectrum and power law", true),
            toggle("angular", "Angular spectrum", true),
            whole_in("sectors", "Sectors", 36.0, 2.0, 720.0).when("angular", &["true"]),
            toggle("profiles", "Radial profiles", true),
            field("profile_directions", "Directions (degrees)", Kind::Numbers).when("profiles", &["true"]),
            ranged("profile_half_width", "Wedge half-width (degrees)", 0.0, 0.0, 90.0).when("profiles", &["true"]),
            toggle("profile_peaks", "Also along each dominant frequency", false).when("profiles", &["true"]),
            whole_in("peaks", "Dominant frequencies listed", 6.0, 0.0, 50.0),
            ranged("min_frequency_fraction", "Ignore below (fraction of Nyquist)", 0.02, 0.0, 0.5),
        ],
    ),
    form(
        "image-filter",
        "Image frequency filter",
        "Images",
        "Low-, high- and band-pass filters and notches on the 2-D Fourier transform",
        &[
            column("column", "Value", CONT),
            IMAGE_X,
            IMAGE_Y,
            IMAGE_GROUP,
            choice(
                "band",
                "Band filter",
                &[
                    ("\"lowpass\"", "Low-pass"),
                    ("\"highpass\"", "High-pass"),
                    ("\"bandpass\"", "Band-pass"),
                    ("\"bandreject\"", "Band-reject"),
                    ("\"none\"", "None (notches only)"),
                ],
            ),
            optional_number("low", "Cut-off").when("band", &["\"lowpass\"", "\"highpass\""]),
            optional_number("low", "From").when("band", &["\"bandpass\"", "\"bandreject\""]),
            optional_number("high", "To").when("band", &["\"bandpass\"", "\"bandreject\""]),
            choice(
                "shape",
                "Shape",
                &[("\"butterworth\"", "Butterworth"), ("\"ideal\"", "Ideal (sharp)"), ("\"gaussian\"", "Gaussian")],
            )
            .when("band", IMAGE_BANDS),
            ranged("order", "Order", 2.0, 0.5, 20.0).when("shape", &["\"butterworth\""]),
            whole_in("auto_notches", "Notch the strongest", 0.0, 0.0, 20.0).in_group("Notches"),
            field("notches", "Notches at", Kind::Pairs("Across", "Down")).in_group("Notches"),
            optional_number("notch_radius", "Notch radius").in_group("Notches"),
            choice(
                "notch_shape",
                "Notch shape",
                &[("\"gaussian\"", "Gaussian"), ("\"butterworth\"", "Butterworth"), ("\"ideal\"", "Ideal (sharp)")],
            )
            .in_group("Notches"),
            toggle("notch_pass", "Keep only the notched frequencies", false).in_group("Notches"),
            choice(
                "padding",
                "Padding",
                &[("\"mirror\"", "Mirror"), ("\"none\"", "None (periodic)"), ("\"zero\"", "Zeros to a fast size")],
            )
            .in_group("Options"),
        ],
    ),
    form(
        "image-restoration",
        "Image registration and deblurring",
        "Images",
        "Deblur a Gaussian blur, align a second image, or the 2-D autocorrelation",
        &[
            column("column", "Value", CONT),
            IMAGE_X,
            IMAGE_Y,
            IMAGE_GROUP,
            choice(
                "operation",
                "Operation",
                &[
                    ("\"deblur\"", "Deblur"),
                    ("\"register\"", "Align a second image"),
                    ("\"autocorrelation\"", "2-D autocorrelation"),
                ],
            ),
            ranged("sigma_x", "Blur across (pixels)", 2.0, 0.1, 50.0).when("operation", &["\"deblur\""]),
            ranged("sigma_y", "Blur down (pixels)", 2.0, 0.1, 50.0).when("operation", &["\"deblur\""]),
            choice(
                "method",
                "Method",
                &[
                    ("\"wiener\"", "Wiener filter"),
                    ("\"least-squares\"", "Constrained least squares"),
                    ("\"richardson-lucy\"", "Richardson–Lucy"),
                ],
            )
            .when("operation", &["\"deblur\""]),
            ranged("lambda", "Noise allowance λ", 0.01, 0.0, 10.0).when("method", &["\"wiener\"", "\"least-squares\""]),
            whole_in("iterations", "Iterations", 30.0, 1.0, 10_000.0).when("method", &["\"richardson-lucy\""]),
            column("other", "Image to align", CONT).when("operation", &["\"register\""]),
            whole_in("upsample", "Precision (1/n pixel)", 20.0, 1.0, 1000.0).when("operation", &["\"register\""]),
            toggle("remove_mean", "Remove the mean first", true).when("operation", &["\"autocorrelation\""]),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{find, settings_from_values};
    use crate::{Policy, Session};

    const DEMAND: &str = "Monthly electricity demand (simulated) — series description, decomposition";
    const ADVERTISING: &str = "Advertising and sales (simulated) — cross-correlation";
    const HOTEL: &str = "Hotel occupancy (simulated) — exponential smoothing";
    const REACTOR: &str = "Reactor temperature (simulated) — ARIMA";
    const BENCH: &str = "Test bench signals (simulated) — spectrum, filter, correlation, wavelets";
    const VIBRATION: &str = "Machine vibration (simulated) — smoothing, derivatives and integrals";
    const RAMAN: &str = "Raman bands (invented) — baseline, peak finding, peak fitting";
    const SURFACE: &str = "Machined surface scan (simulated) — image spectrum and notch filter";
    const SCENE: &str = "Blurred and shifted scene (simulated) — deblurring and registration";

    fn table(sample: &str) -> stat_data::DataTable {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name == sample).expect("sample");
        (info.build)().table
    }

    /// The settings the form makes from `values` on `sample`.
    fn settings(sample: &str, analysis: &str, values: &Value) -> Value {
        settings_from_values(find(analysis).expect("form"), &table(sample), values).expect("settings")
    }

    /// The settings the form makes from `values` on `sample`, and the
    /// report they run to.
    fn run(sample: &str, analysis: &str, values: &Value) -> (Value, String) {
        let settings = settings(sample, analysis, values);
        let mut session = Session::new(Policy::default());
        let opened = crate::phone::call(&mut session, "open_sample", &json!({ "name": sample })).expect("open");
        let id = opened["tables"][0]["id"].as_str().unwrap_or_default().to_owned();
        let report = session
            .call("run_analysis", &json!({ "table": id, "analysis": analysis, "settings": settings }))
            .unwrap_or_else(|e| panic!("{analysis} with {settings}: {e}"));
        (settings, report.text)
    }

    #[test]
    fn series_choices_or_typed_values_run() {
        let (s, _) = run(
            DEMAND,
            "series-description",
            &json!({ "column": "Demand (GWh)", "time": "Month", "box_cox": 0.5, "max_lag": 24,
                     "spectrum": true, "spans": [5, 5] }),
        );
        assert_eq!(
            (s["box_cox"].clone(), s["max_lag"].clone(), s["spans"].clone()),
            (json!(0.5), json!(24.0), json!([5, 5]))
        );
        let (s, _) = run(DEMAND, "series-description", &json!({ "column": "Demand (GWh)", "unit_root": false }));
        assert!(s.get("adf").is_none(), "Dickey–Fuller terms only go with the unit-root tests: {s}");
        assert_eq!(s["max_lag"], Value::Null);

        let values = json!({ "column": "Demand (GWh)", "time": "Month", "method": "stl", "seasonal_window": 13,
                             "robust": true });
        let (s, _) = run(DEMAND, "decomposition", &values);
        assert_eq!(s["seasonal_window"], 13.0);
        let (s, _) =
            run(DEMAND, "decomposition", &json!({ "column": "Demand (GWh)", "time": "Month", "seasonal_window": 13 }));
        assert!(s.get("seasonal_window").is_none(), "a classical decomposition has no seasonal span: {s}");

        let values = json!({ "column": "Sales (k$)", "input": "Advertising (k$)", "time": "Week", "prewhiten": 2 });
        let (s, _) = run(ADVERTISING, "cross-correlation", &values);
        assert_eq!(s["prewhiten"], 2.0);
    }

    #[test]
    fn forecasting_models_follow_their_choices() {
        let values = json!({ "column": "Occupied rooms", "time": "Month", "model": "custom", "trend": "damped",
                             "seasonal": "additive", "alpha": 0.3, "allow_damped": false });
        let (s, _) = run(HOTEL, "exponential-smoothing", &values);
        assert_eq!((s["model"].clone(), s["alpha"].clone()), (json!("custom"), json!(0.3)));
        assert!(s.get("allow_damped").is_none(), "only the automatic choice considers damped trends: {s}");
        let (s, _) = run(HOTEL, "exponential-smoothing", &json!({ "column": "Occupied rooms", "alpha": 0.3 }));
        assert!(s.get("alpha").is_none(), "the automatic choice estimates every parameter: {s}");

        let values = json!({ "column": "Temperature (°C)", "time": "Hour", "orders": [1, 0, 1], "constant": true,
                             "box_cox": "none", "levels": "0.9" });
        let (s, _) = run(REACTOR, "arima", &values);
        assert_eq!((s["orders"].clone(), s["constant"].clone()), (json!([1.0, 0.0, 1.0]), json!(true)));
        assert!(s.get("stepwise").is_none(), "{s}");
        assert_eq!(s["levels"], json!([0.9]));
        let (s, _) = run(REACTOR, "arima", &json!({ "column": "Temperature (°C)", "seasonal_orders": [1, 0, 0] }));
        assert_eq!((s["orders"].clone(), s["stepwise"].clone()), (json!("automatic"), json!(true)));
        assert!(s.get("seasonal_orders").is_none(), "seasonal orders go with chosen orders only: {s}");
    }

    #[test]
    fn signal_forms_follow_their_choices() {
        let base = || json!({ "column": "Microphone", "x": "Time (s)", "group": "Run" });
        let mut v = base();
        v["design"] = json!("notch");
        v["low"] = json!(50);
        let (s, _) = run(BENCH, "digital-filter", &v);
        assert!(s.get("band").is_none() && s.get("high").is_none() && s.get("order").is_none(), "{s}");
        let mut v = base();
        v["band"] = json!("bandpass");
        v["low"] = json!(20);
        v["high"] = json!(80);
        v["design"] = json!("fft");
        v["cutoff_shape"] = json!("smooth");
        let (s, _) = run(BENCH, "digital-filter", &v);
        assert_eq!((s["high"].clone(), s["order"].clone()), (json!(80.0), json!(4.0)));
        let mut v = base();
        v["band"] = json!("bandpass");
        let e = settings_from_values(find("digital-filter").unwrap(), &table(BENCH), &v).unwrap_err();
        assert!(e.0.contains("from"), "{e}");

        let mut v = base();
        v["operation"] = json!("deconvolution");
        v["kernel"] = json!("Accelerometer");
        v["noise_ratio"] = json!(0.1);
        v["iterations"] = json!(10);
        let s = settings(BENCH, "signal-correlation", &v);
        assert_eq!(s["noise_ratio"], 0.1);
        assert!(s.get("iterations").is_none() && s.get("scaling").is_none(), "{s}");
        let mut v = base();
        v["operation"] = json!("autocorrelation");
        let (s, _) = run(BENCH, "signal-correlation", &v);
        assert!(s.get("method").is_none() && s.get("noise_ratio").is_none(), "{s}");

        let mut v = base();
        v["threshold_rule"] = json!("fixed");
        v["threshold"] = json!(0.5);
        v["levels"] = json!(3);
        let (s, _) = run(BENCH, "wavelet-analysis", &v);
        assert_eq!((s["threshold"].clone(), s["levels"].clone()), (json!(0.5), json!(3.0)));

        let (s, _) = run(BENCH, "fourier-spectrum", &json!({ "column": "Microphone", "sampling_rate": 1000 }));
        assert_eq!(s["sampling_rate"], 1000.0);
    }

    #[test]
    fn curve_forms_follow_their_choices() {
        let v = json!({ "y": "Acceleration (m/s²)", "x": "Time (s)", "method": "gaussian", "sigma": 3 });
        let (s, _) = run(VIBRATION, "signal-smoothing", &v);
        assert!(s.get("window").is_none(), "{s}");
        let v = json!({ "y": "Acceleration (m/s²)", "x": "Time (s)", "resample": "pchip", "points": 51 });
        let (s, _) = run(VIBRATION, "curve-calculus", &v);
        assert_eq!(s["points"], 51.0);
        let (s, _) = run(VIBRATION, "curve-calculus", &json!({ "y": "Acceleration (m/s²)", "x": "Time (s)" }));
        assert_eq!(s["resample"], Value::Null);

        let base = json!({ "y": "Intensity (counts)", "x": "Raman shift (1/cm)", "curve": "Sample" });
        let mut v = base.clone();
        v["smooth"] = json!(false);
        let (s, found) = run(RAMAN, "spectrum-peaks", &v);
        assert_eq!(s["smooth_window"], Value::Null);
        assert!(s.get("fit").is_none(), "peaks only unless the fit is switched on: {s}");
        let mut v = base;
        v["fit"] = json!({ "shape": "lorentzian", "peaks": 3 });
        let (s, fitted) = run(RAMAN, "spectrum-peaks", &v);
        assert_eq!((s["fit"]["shape"].clone(), s["fit"]["peaks"].clone()), (json!("lorentzian"), json!(3.0)));
        assert_ne!(found, fitted);
    }

    #[test]
    fn image_forms_follow_their_choices() {
        let v = json!({ "column": "Height (µm)", "x": "x (µm)", "y": "y (µm)", "band": "none",
                        "notches": [[0.1, 0]], "order": 4 });
        let (s, _) = run(SURFACE, "image-filter", &v);
        assert_eq!(s["notches"], json!([[0.1, 0.0]]));
        assert!(s.get("order").is_none() && s.get("shape").is_none(), "{s}");

        let v = json!({ "column": "Blurred", "x": "x", "y": "y", "method": "richardson-lucy", "iterations": 5 });
        let (s, _) = run(SCENE, "image-restoration", &v);
        assert!(s.get("lambda").is_none(), "{s}");
        let v = json!({ "column": "Sharp", "x": "x", "y": "y", "operation": "register", "other": "Shifted" });
        let (s, _) = run(SCENE, "image-restoration", &v);
        assert!(s.get("method").is_none() && s.get("lambda").is_none() && s.get("sigma_x").is_none(), "{s}");
    }
}

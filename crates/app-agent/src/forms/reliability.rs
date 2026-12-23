//! Forms of the Reliability menu.

use super::{
    ANY, CAT, CONT, Field, Form, Kind, Rule, When, choice, choice_or, choices, column, columns, field, form, number,
    optional_column, toggle, whole,
};

const MORE: &str = "More options";

/// A number typed in place of a fixed choice.
const NUMBER: Kind = Kind::Number { start: None, whole: false, min: None, max: None };

/// A list of numbers (empty keeps the analysis's defaults).
const fn numbers(key: &'static str, label: &'static str) -> Field {
    field(key, label, Kind::Numbers)
}

/// The confidence level of intervals.
const CONFIDENCE: Field = number("confidence", "Confidence level", 0.95);

/// Censor codings of a time-and-censor layout.
const CODING: &[(&str, &str)] =
    &[("\"nonzero-censored\"", "Non-zero = still running"), ("\"nonzero-event\"", "Non-zero = failed")];

/// Every fitted life distribution (keys of the distribution fits).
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
];

/// The families on positive times without a threshold.
const POSITIVE: &[(&str, &str)] = &[
    ("\"lognormal\"", "Lognormal"),
    ("\"exponential\"", "Exponential"),
    ("\"weibull\"", "Weibull"),
    ("\"gamma\"", "Gamma"),
    ("\"log-logistic\"", "Log-logistic"),
];

/// A life distribution fitted to each failure mode, or none.
const MODE_FAMILIES: &[(&str, &str)] =
    &[("null", "None"), POSITIVE[0], POSITIVE[1], POSITIVE[2], POSITIVE[3], POSITIVE[4]];

/// Life distributions of the regression models.
const LIFE: &[(&str, &str)] = &[
    ("\"weibull\"", "Weibull"),
    ("\"lognormal\"", "Lognormal"),
    ("\"log-logistic\"", "Log-logistic"),
    ("\"exponential\"", "Exponential"),
];

/// Stress relationships of accelerated models.
const RELATIONSHIPS: &[(&str, &str)] = &[
    ("\"arrhenius\"", "Arrhenius (temperature)"),
    ("\"eyring\"", "Eyring (temperature)"),
    ("\"inverse-power\"", "Inverse power (log stress)"),
    ("\"exponential\"", "Exponential (linear stress)"),
];

/// Temperature scales of a temperature relationship.
const UNITS: &[(&str, &str)] = &[("\"celsius\"", "°C"), ("\"kelvin\"", "K")];

/// One accelerating stress of a life–stress model.
const STRESS: &[Field] = &[
    column("column", "Stress", CONT),
    choice("relationship", "Relationship", RELATIONSHIPS),
    choice("unit", "Temperature in", UNITS).when("relationship", &["\"arrhenius\"", "\"eyring\""]),
];

pub(super) static FORMS: &[Form] = &[
    form(
        "survival",
        "Survival curves",
        "Life data",
        "Kaplan–Meier curves with censoring, compared across groups",
        &[
            column("time", "Time", CONT),
            optional_column("status", "Censored flag", ANY),
            choice(
                "status_coding",
                "Flag means",
                &[("\"nonzero-censored\"", "Non-zero = censored"), ("\"nonzero-event\"", "Non-zero = event")],
            )
            .when("status", &["set"]),
            optional_column("group", "Groups", CAT),
        ],
    )
    .rules(&[Rule { when: When { key: "status", is: &["unset"] }, key: "status_coding", to: "null" }]),
    form(
        "life-distributions",
        "Life distributions",
        "Life data",
        "Fit and compare life distributions to censored or interval data",
        &[
            choice(
                "layout",
                "Data",
                &[("\"times\"", "Time and censor columns"), ("\"intervals\"", "Failure intervals")],
            ),
            column("time", "Time", CONT).when("layout", &["\"times\""]),
            optional_column("censor", "Censor", ANY).when("layout", &["\"times\""]),
            choice("censor_coding", "Censor means", CODING).when("censor", &["set"]),
            column("start", "Start", CONT).when("layout", &["\"intervals\""]),
            column("end", "End", CONT).when("layout", &["\"intervals\""]),
            optional_column("frequency", "Frequency", CONT),
            optional_column("group", "Group", ANY),
            choices(
                "families",
                "Distributions",
                FAMILIES,
                &[
                    "\"exponential\"",
                    "\"weibull\"",
                    "\"lognormal\"",
                    "\"log-logistic\"",
                    "\"gamma\"",
                    "\"weibull-threshold\"",
                ],
            ),
            field("detail", "Show in detail", Kind::Choice(DETAIL)).in_group(MORE),
            numbers("probabilities", "Percentiles (fraction failing)").in_group(MORE),
            numbers("times", "Failure probability at times").in_group(MORE),
            choice_or("known_shape", "Weibull shape", &[("null", "Estimated")], "Known β", &NUMBER).in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "competing-risks",
        "Competing risks",
        "Life data",
        "Cumulative incidence of each failure mode; subdistribution hazards",
        &[
            column("time", "Time", CONT),
            column("cause", "Cause or failure mode", ANY),
            field("censor_value", "Censored value", Kind::Levels { of: "cause", many: false }),
            optional_column("group", "Group", ANY),
            optional_column("frequency", "Frequency", CONT),
            toggle("stacked", "Stack the incidence curves", false),
            choice("mode_family", "Distribution per failure mode", MODE_FAMILIES),
            columns("covariates", "Covariates", ANY, 0).in_group(MORE),
            field("regression_cause", "Cause modelled", Kind::Levels { of: "cause", many: false })
                .in_group(MORE)
                .when("covariates", &["set"]),
            field("profiles", "Predict at", Kind::TextGrid { of: "covariates" })
                .in_group(MORE)
                .when("covariates", &["set"]),
            numbers("times", "System probability at times").in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "proportional-hazards",
        "Proportional hazards",
        "Life data with predictors",
        "Cox regression of censored times on predictors",
        &[
            column("time", "Time", CONT),
            optional_column("censor", "Censor", ANY),
            choice(
                "censor_coding",
                "Censor means",
                &[("\"nonzero-censored\"", "Non-zero = censored"), ("\"nonzero-event\"", "Non-zero = failure")],
            )
            .when("censor", &["set"]),
            columns("predictors", "Predictors", ANY, 1),
            field("effects", "Model effects", Kind::Terms { of: "predictors" }),
            optional_column("strata", "Strata", ANY),
            optional_column("curve_by", "Survival curves for", ANY),
            choice("ties", "Tied failure times", &[("\"efron\"", "Efron"), ("\"breslow\"", "Breslow")]).in_group(MORE),
            choice(
                "ph_transform",
                "Proportional-hazards test time scale",
                &[
                    ("\"km\"", "1 − Kaplan–Meier"),
                    ("\"rank\"", "Rank of time"),
                    ("\"identity\"", "Time"),
                    ("\"log\"", "Log time"),
                ],
            )
            .in_group(MORE),
            numbers("times", "Survival at times").in_group(MORE),
            choice(
                "profile",
                "Response Explorer shows",
                &[("\"hazard-ratio\"", "Hazard ratio"), ("\"survival\"", "Survival probability")],
            )
            .in_group(MORE),
            choice_or("profile_time", "Survival at", &[("null", "The median time")], "Time", &NUMBER)
                .in_group(MORE)
                .when("profile", &["\"survival\""]),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "survival-regression",
        "Parametric survival regression",
        "Life data with predictors",
        "Accelerated failure time models of censored times on predictors",
        &[
            choice(
                "layout",
                "Data",
                &[("\"times\"", "Time and censor columns"), ("\"intervals\"", "Failure intervals")],
            ),
            column("time", "Time", CONT).when("layout", &["\"times\""]),
            optional_column("censor", "Censor", ANY).when("layout", &["\"times\""]),
            choice("censor_coding", "Censor means", CODING).when("censor", &["set"]),
            column("start", "Start", CONT).when("layout", &["\"intervals\""]),
            column("end", "End", CONT).when("layout", &["\"intervals\""]),
            optional_column("frequency", "Frequency", CONT),
            columns("predictors", "Predictors", ANY, 1),
            field("effects", "Model effects", Kind::Terms { of: "predictors" }),
            choice(
                "distribution",
                "Distribution",
                &[
                    ("\"weibull\"", "Weibull"),
                    ("\"lognormal\"", "Lognormal"),
                    ("\"loglogistic\"", "Log-logistic"),
                    ("\"exponential\"", "Exponential"),
                ],
            ),
            optional_column("curve_by", "Curves and predictions for", ANY),
            numbers("probabilities", "Percentiles (fraction failing)").in_group(MORE),
            numbers("times", "Failure probability at times").in_group(MORE),
            number("profile_probability", "Response Explorer: fraction failing", 0.5).in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "life-stress",
        "Life–stress models",
        "Life data with predictors",
        "Life at use conditions from tests at raised stress",
        &[
            choice(
                "layout",
                "Data",
                &[("\"times\"", "Time and censor columns"), ("\"intervals\"", "Failure intervals")],
            ),
            column("time", "Time", CONT).when("layout", &["\"times\""]),
            optional_column("censor", "Censor", ANY).when("layout", &["\"times\""]),
            choice("censor_coding", "Censor means", CODING).when("censor", &["set"]),
            column("start", "Start", CONT).when("layout", &["\"intervals\""]),
            column("end", "End", CONT).when("layout", &["\"intervals\""]),
            optional_column("frequency", "Frequency", CONT),
            field("stresses", "Stresses", Kind::Rows { fields: STRESS, min: 1 }).required(),
            field("use", "Use conditions", Kind::Numbers).required(),
            toggle("interaction", "Interaction of the two stresses", false),
            choice("distribution", "Life distribution", LIFE),
            toggle("stress_dependent_scale", "Scale depends on stress", false).in_group(MORE),
            numbers("probabilities", "Percentiles at use (fraction failing)").in_group(MORE),
            numbers("times", "Failure probability at use, at times").in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "fatigue",
        "Fatigue (stress–life) curves",
        "Life data with predictors",
        "S–N curves with run-outs, quantile curves and fatigue strength",
        &[
            column("cycles", "Cycles", CONT),
            optional_column("runout", "Run-out", ANY),
            column("stress", "Stress", CONT),
            optional_column("frequency", "Frequency", CONT),
            choice(
                "form",
                "Curve",
                &[
                    ("\"basquin\"", "Basquin (log–log line)"),
                    ("\"semi-log\"", "Semi-log (log life, linear stress)"),
                    ("\"quadratic-log\"", "Quadratic log–log"),
                    ("\"endurance-limit\"", "Endurance limit (Stromeyer)"),
                ],
            ),
            choice(
                "distribution",
                "Life distribution",
                &[("\"lognormal\"", "Lognormal"), ("\"weibull\"", "Weibull"), ("\"log-logistic\"", "Log-logistic")],
            ),
            toggle("stress_dependent_scale", "Scatter depends on stress", false).in_group(MORE),
            numbers("probabilities", "Quantile curves (fraction failing)").in_group(MORE),
            numbers("lives", "Fatigue strength at lives (cycles)").in_group(MORE),
            numbers("stresses", "Life quantiles at stresses").in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "degradation",
        "Degradation",
        "Life data with predictors",
        "Failure times from measurements that drift toward a threshold",
        &[
            choice(
                "layout",
                "Data",
                &[
                    ("\"repeated\"", "Repeated measurements of each unit"),
                    ("\"destructive\"", "One measurement per unit"),
                ],
            ),
            column("unit", "Unit", ANY).when("layout", &["\"repeated\""]),
            column("time", "Time", CONT),
            column("response", "Response", CONT),
            number("threshold", "Failure threshold", 0.0).required(),
            choice(
                "direction",
                "Failure when the response",
                &[("\"rising\"", "Rises to the threshold"), ("\"falling\"", "Falls to the threshold")],
            ),
            choice(
                "path",
                "Path model",
                &[
                    ("\"linear\"", "Linear (on transformed scales)"),
                    ("\"asymptotic\"", "Asymptotic D∞(1 − e^(−kt))"),
                    ("\"power\"", "Power a·t^b"),
                ],
            ),
            choice("response_transform", "Response scale", SCALES).when("path", &["\"linear\""]),
            choice("time_transform", "Time scale", SCALES).when("path", &["\"linear\""]),
            choice(
                "method",
                "Method",
                &[("\"pseudo-failure-times\"", "Pseudo failure times"), ("\"random-effects\"", "Random-effects paths")],
            )
            .when("layout", &["\"repeated\""]),
            choice("distribution", "Life distribution", LIFE).when("method", &["\"pseudo-failure-times\""]),
            choice(
                "response_distribution",
                "Response distribution",
                &[
                    ("\"normal\"", "Normal"),
                    ("\"logistic\"", "Logistic"),
                    ("\"smallest-extreme-value\"", "Smallest extreme value"),
                    ("\"largest-extreme-value\"", "Largest extreme value"),
                ],
            )
            .when("layout", &["\"destructive\""]),
            optional_column("stress.column", "Accelerating stress", CONT),
            choice("stress.relationship", "Relationship", RELATIONSHIPS).when("stress.column", &["set"]),
            choice("stress.unit", "Temperature in", UNITS)
                .when("stress.relationship", &["\"arrhenius\"", "\"eyring\""]),
            optional_number_field("use", "Use condition").when("stress.column", &["set"]),
            numbers("probabilities", "Percentiles (fraction failing)").in_group(MORE),
            numbers("times", "Failure probability at times").in_group(MORE),
            whole("bootstrap", "Bootstrap replicates", 200.0, 0.0).in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "warranty-returns",
        "Warranty returns",
        "Field and repair data",
        "Fit return times from shipments and returns; forecast future returns",
        &[
            choice(
                "layout",
                "Data",
                &[("\"triangular\"", "One row per shipment period"), ("\"long\"", "One row per count")],
            ),
            column("shipped", "Units shipped", CONT),
            columns("returns", "Returns in each period", CONT, 1).when("layout", &["\"triangular\""]),
            optional_column("label", "Period label", ANY).when("layout", &["\"triangular\""]),
            column("ship_period", "Shipment period", ANY).when("layout", &["\"long\""]),
            column("return_period", "Return period", ANY).when("layout", &["\"long\""]),
            column("returns", "Units returned", CONT).when("layout", &["\"long\""]),
            choices(
                "families",
                "Distributions",
                POSITIVE,
                &["\"weibull\"", "\"lognormal\"", "\"exponential\"", "\"log-logistic\""],
            ),
            field(
                "detail",
                "Forecast with",
                Kind::Choice(&[
                    ("\"weibull\"", "Weibull"),
                    ("null", "The best by AIC"),
                    ("\"lognormal\"", "Lognormal"),
                    ("\"exponential\"", "Exponential"),
                    ("\"gamma\"", "Gamma"),
                    ("\"log-logistic\"", "Log-logistic"),
                ]),
            ),
            whole("horizon", "Periods to forecast", 12.0, 1.0),
            numbers("planned", "Planned shipments"),
            choice_or("warranty", "Warranty length", &[("null", "None")], "Periods", &NUMBER).in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "repairable-systems",
        "Repairable systems",
        "Field and repair data",
        "Mean cumulative function of repairs and trend tests",
        &[
            column("system", "System", ANY),
            column("time", "Age", CONT),
            optional_column("event", "Event", ANY),
            optional_column("group", "Populations", ANY),
            choice("variance", "Variance", &[("\"robust\"", "Robust"), ("\"poisson\"", "Poisson process")])
                .in_group(MORE),
            choice("limits", "Limits", &[("\"log\"", "Log (never negative)"), ("\"normal\"", "Normal")]).in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "reliability-growth",
        "Reliability growth",
        "Field and repair data",
        "Crow–AMSAA growth of failure intensity over test time",
        &[
            column("time", "Cumulative time", CONT),
            optional_column("event", "Event", ANY),
            optional_column("phase", "Phase", ANY),
            choice_or("end_time", "Test ended", &[("null", "At the last failure")], "At time", &NUMBER),
            choice(
                "beta",
                "Shape estimate",
                &[("\"unbiased\"", "Unbiased"), ("\"maximum-likelihood\"", "Maximum likelihood")],
            )
            .in_group(MORE),
            CONFIDENCE.in_group(MORE),
        ],
    ),
    form(
        "reliability-test-plan",
        "Test plans",
        "Planning",
        "Units and test time to demonstrate or estimate reliability",
        &[
            choice(
                "plan",
                "Plan",
                &[
                    ("\"demonstration\"", "Demonstration"),
                    ("\"estimation\"", "Estimation"),
                    ("\"accelerated\"", "Accelerated"),
                ],
            ),
            // Demonstration.
            number("reliability", "Reliability to demonstrate", 0.9).when("plan", &["\"demonstration\""]),
            number("time", "At time", 1000.0).when("plan", &["\"demonstration\""]),
            number("confidence", "Confidence", 0.9).when("plan", &["\"demonstration\""]),
            number("shape", "Assumed Weibull shape β", 1.5).when("plan", &["\"demonstration\""]),
            whole("failures", "Failures allowed", 0.0, 0.0).when("plan", &["\"demonstration\""]),
            choice("find", "Find", &[("\"units\"", "Units"), ("\"test-time\"", "Test time")])
                .when("plan", &["\"demonstration\""]),
            number("test_time", "Testing each for", 1000.0).when("find", &["\"units\""]),
            whole("units", "With units", 10.0, 1.0).when("find", &["\"test-time\""]),
            // Estimation and accelerated.
            choice("distribution", "Life distribution", &[("\"weibull\"", "Weibull"), ("\"lognormal\"", "Lognormal")])
                .when("plan", &["\"estimation\"", "\"accelerated\""]),
            number("spread", "Weibull shape β (planning value)", 2.0).when("distribution", &["\"weibull\""]),
            number("spread", "Lognormal σ (planning value)", 2.0).when("distribution", &["\"lognormal\""]),
            number("fraction_failing", "Fraction failing by the end", 0.3).when("plan", &["\"estimation\""]),
            choice(
                "relationship",
                "Stress relationship",
                &[
                    ("\"arrhenius\"", "Arrhenius (temperature, °C)"),
                    ("\"inverse-power\"", "Inverse power (e.g. voltage)"),
                    ("\"linear\"", "Linear"),
                ],
            )
            .when("plan", &["\"accelerated\""]),
            number("use_stress", "Use stress", 50.0).when("plan", &["\"accelerated\""]),
            number("high_stress", "Highest test stress", 120.0).when("plan", &["\"accelerated\""]),
            number("p_use", "P(fail by test end) at use", 0.001).when("plan", &["\"accelerated\""]),
            number("p_high", "P(fail by test end) at highest stress", 0.9).when("plan", &["\"accelerated\""]),
            number("percentile", "Percentile to estimate", 0.1).when("plan", &["\"estimation\"", "\"accelerated\""]),
            number("confidence", "Confidence", 0.95).when("plan", &["\"estimation\"", "\"accelerated\""]),
            number("precision", "Precision factor R", 1.5).when("plan", &["\"estimation\""]),
            number("precision", "Precision factor R", 2.0).when("plan", &["\"accelerated\""]),
            field("levels", "My own plan (stress, share)", Kind::Pairs("Stress", "Share"))
                .when("plan", &["\"accelerated\""]),
        ],
    ),
];

/// Distributions shown in detail: the best by AIC or one of the fits.
const DETAIL: &[(&str, &str)] = &[
    ("null", "The best by AIC"),
    FAMILIES[0],
    FAMILIES[1],
    FAMILIES[2],
    FAMILIES[3],
    FAMILIES[4],
    FAMILIES[5],
    FAMILIES[6],
    FAMILIES[7],
    FAMILIES[8],
    FAMILIES[9],
    FAMILIES[10],
    FAMILIES[11],
    FAMILIES[12],
    FAMILIES[13],
];

/// Transforms of a linear degradation path.
const SCALES: &[(&str, &str)] = &[("\"none\"", "None"), ("\"log\"", "Log"), ("\"sqrt\"", "Square root")];

/// A number left empty unless typed.
const fn optional_number_field(key: &'static str, label: &'static str) -> Field {
    field(key, label, NUMBER)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::multivariate::tests::run;

    #[test]
    fn test_plans_run() {
        // No sample has a test plan; any table will do, the plan reads none.
        let sample = "Prototype failures";
        let demo = run(sample, "reliability-test-plan", &json!({ "plan": "demonstration", "failures": 1 }));
        assert!(demo.contains("nits"), "{demo}");
        run(sample, "reliability-test-plan", &json!({ "plan": "demonstration", "find": "test-time", "units": 12 }));
        run(
            sample,
            "reliability-test-plan",
            &json!({ "plan": "estimation", "distribution": "lognormal", "spread": 0.8 }),
        );
        run(sample, "reliability-test-plan", &json!({ "plan": "accelerated", "levels": "80, 0.6; 120, 0.4" }));
    }

    #[test]
    fn hidden_plan_settings_stay_out() {
        let info = app_model::sample::catalog().into_iter().find(|s| s.name.starts_with("Prototype")).unwrap();
        let table = (info.build)().table;
        let form = super::super::find("reliability-test-plan").unwrap();
        let s = super::super::settings_from_values(form, &table, &json!({ "plan": "estimation" })).unwrap();
        assert!(s.get("test_time").is_none() && s.get("units").is_none(), "{s}");
        assert_eq!(s["confidence"], 0.95);
        assert_eq!(s["precision"], 1.5);
        let s = super::super::settings_from_values(form, &table, &json!({ "plan": "demonstration" })).unwrap();
        assert_eq!(s["confidence"], 0.9);
        assert!(s.get("spread").is_none(), "{s}");
    }

    #[test]
    fn settings_beyond_the_samples_run() {
        run(
            "Pump failure modes",
            "competing-risks",
            &json!({ "time": "Hours", "cause": "Failure mode",
            "censor_value": "Running", "covariates": ["Load (kN)", "Site"], "regression_cause": "Seal leak",
            "profiles": "10, North\n20, South", "mode_family": "lognormal", "stacked": true }),
        );
        run(
            "Prototype failures",
            "reliability-growth",
            &json!({ "time": "Test hours", "event": "Failure",
            "end_time": 5000, "beta": "maximum-likelihood" }),
        );
        run(
            "Steel fatigue",
            "fatigue",
            &json!({ "cycles": "Cycles", "stress": "Stress (MPa)", "runout": "Run-out",
            "form": "semi-log", "distribution": "weibull", "probabilities": "0.05, 0.5", "stresses": "300" }),
        );
        run(
            "Monthly warranty returns",
            "warranty-returns",
            &json!({ "shipped": "Shipped",
            "returns": ["Returned Jan", "Returned Feb", "Returned Mar", "Returned Apr", "Returned May", "Returned Jun",
                "Returned Jul", "Returned Aug", "Returned Sep", "Returned Oct", "Returned Nov", "Returned Dec"],
            "detail": null, "warranty": 12, "horizon": 6 }),
        );
    }
}

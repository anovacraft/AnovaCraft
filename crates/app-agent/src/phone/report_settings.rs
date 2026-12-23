//! A report's settings on the iPhone, beyond its on/off switches
//! ([`super::options`]): the choices, numbers and lists the desktop edits in
//! place from a report's options menu (pairwise comparison method, control
//! chart type and run rules, tolerance intervals, the live settings of
//! comparison and series reports, …), and "Edit analysis…", which reopens a
//! report's form filled from its saved settings to update it in place or run
//! it as a new report.
//!
//! Settings are described as form fields (the shapes of
//! [`crate::forms::form_json`]: `choice`, `choices`, `number`, `numbers`,
//! `choice-or`, `toggle`, `section`), keyed by their dotted path in the
//! report's saved settings, so the phone draws them with the same controls
//! as its analysis forms. A change is checked against its field and the
//! report runs again through `update_report`, as one step on the phone's
//! undo list.
//!
//! Commands (see [`super`] for the calling convention):
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `report_settings_kinds` | | `settings` (analysis kinds with settings), `editable` (kinds Edit analysis reopens) |
//! | `report_settings` | `table`, `report` | `analysis`, `fields`, `values` (field key → value as the form holds it) |
//! | `set_report_settings` | `table`, `report`, `values` (field key → value) | `report` |
//! | `edit_analysis` | `table`, `report` | `form` (as `forms`), `values` (field key → value) |
//! | `rerun_analysis` | `table`, `report`, `values` (as `run_form`), `replace` | `report` (index), `title` |

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};
use stat_data::MeasurementLevel;
use stat_script::OpenDocument;

use crate::{AgentError, AgentResult, Session};

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 5] =
    ["report_settings_kinds", "report_settings", "set_report_settings", "edit_analysis", "rerun_analysis"];

/// Run one of [`COMMANDS`].
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "report_settings_kinds" => Ok(kinds()),
        "report_settings" => report_settings(session, args),
        "set_report_settings" => set_report_settings(session, args),
        "edit_analysis" => edit_analysis(session, args),
        "rerun_analysis" => rerun_analysis(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn bad(message: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(message.into())
}

// ---------------------------------------------------------------- the saved report

/// The report's saved settings, and its analysis kind.
fn saved_settings(session: &Session, args: &Value) -> AgentResult<(Value, String)> {
    let doc = super::document(session, args)?;
    let i = super::index(args, "report");
    let saved =
        doc.project.reports.get(i).ok_or_else(|| bad(format!("{:?} has no report {i}", doc.project.table.name())))?;
    let settings = crate::read::to_value(&app_model::project::report_to_json(saved, &doc.project.table));
    let analysis = settings.get("analysis").and_then(Value::as_str).unwrap_or_default().to_owned();
    Ok((settings, analysis))
}

/// The value at the dotted `key`, nulls included.
fn at<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    key.split('.').try_fold(v, |v, part| v.get(part))
}

/// Put `value` at the dotted `key`, making objects on the way.
fn put(v: &mut Value, key: &str, value: Value) {
    let mut here = v;
    let parts: Vec<&str> = key.split('.').collect();
    for part in &parts[..parts.len() - 1] {
        if !here.get(*part).is_some_and(Value::is_object) {
            here[*part] = json!({});
        }
        here = &mut here[*part];
    }
    here[parts[parts.len() - 1]] = value;
}

// ---------------------------------------------------------------- field descriptions

/// A field description (the `forms` JSON shape).
fn field(key: &str, label: &str, kind: &str) -> Value {
    json!({ "key": key, "label": label, "type": kind, "required": true, "group": "", "when": null })
}

/// `f`, which may be left empty.
fn optional(mut f: Value) -> Value {
    f["required"] = json!(false);
    f
}

fn choice(key: &str, label: &str, choices: &[(Value, &str)]) -> Value {
    let mut f = field(key, label, "choice");
    f["choices"] = json!(choices.iter().map(|(v, l)| json!({ "value": v, "label": l })).collect::<Vec<_>>());
    f["default"] = choices.first().map_or(Value::Null, |c| c.0.clone());
    f
}

fn many(key: &str, label: &str, choices: &[(Value, String)]) -> Value {
    let mut f = field(key, label, "choices");
    f["choices"] = json!(choices.iter().map(|(v, l)| json!({ "value": v, "label": l })).collect::<Vec<_>>());
    f["default"] = json!([]);
    f
}

fn number(key: &str, label: &str, min: Option<f64>, max: Option<f64>, whole: bool) -> Value {
    let mut f = field(key, label, "number");
    f["min"] = json!(min);
    f["max"] = json!(max);
    f["whole"] = json!(whole);
    f["default"] = Value::Null;
    f
}

fn toggle(key: &str, label: &str) -> Value {
    let mut f = field(key, label, "toggle");
    f["default"] = json!(false);
    f
}

fn section(key: &str, label: &str) -> Value {
    let mut f = field(key, label, "section");
    f["default"] = json!(false);
    f
}

/// `f` under the heading `group`.
fn grouped(mut f: Value, group: &str) -> Value {
    f["group"] = json!(group);
    f
}

/// `f`, shown only when `key` has one of `is`.
fn when(mut f: Value, key: &str, is: &[Value]) -> Value {
    f["when"] = json!({ "key": key, "is": is });
    f
}

fn s(text: &str) -> Value {
    json!(text)
}

// ---------------------------------------------------------------- which reports

/// Menus whose reports take their dialog's settings in place (the desktop's
/// "Settings" block of comparison reports and the series, signal and image
/// options menus), and other such kinds.
const LIVE_MENUS: &[&str] = &["Compare", "Series and Signals"];
const LIVE_KINDS: &[&str] = &["area-under-curve", "multiple-response", "distribution-calculator", "goodness-of-fit"];
/// Kinds that are not edited through a form.
const NOT_EDITABLE: &[&str] = &["graph", "bootstrap"];

/// Kinds with their own settings below.
const OWN: &[&str] = &[
    "linear-model",
    "bivariate",
    "control-chart",
    "attribute-chart",
    "process-capability",
    "distribution",
    "pareto-chart",
    "multi-vari",
    "survival",
    "gauge-study",
    "response-surface",
    "data-surface",
    "scatter-3d",
];

fn live(analysis: &str) -> bool {
    analysis != "bootstrap"
        && (LIVE_KINDS.contains(&analysis)
            || crate::analyses::find(analysis).is_some_and(|a| LIVE_MENUS.contains(&a.menu)))
}

fn kinds() -> Value {
    let settings: Vec<&str> =
        crate::analyses::analyses().iter().map(|a| a.kind).filter(|k| OWN.contains(k) || live(k)).collect();
    let editable: Vec<&str> =
        crate::forms::forms().iter().map(|f| f.analysis).filter(|k| !NOT_EDITABLE.contains(k)).collect();
    json!({ "settings": settings, "editable": editable })
}

// ---------------------------------------------------------------- the fields of a report

/// Field types a report's settings sheet draws from a form.
const SIMPLE: &[&str] = &["number", "numbers", "choice", "choice-or", "choices", "toggle", "section"];

/// The simple fields of `analysis`'s form, leaving out those that decide
/// which columns the form asks for.
fn form_fields(analysis: &str) -> Vec<Value> {
    let Some(form) = crate::forms::find(analysis) else { return Vec::new() };
    let all = crate::forms::form_json(form)["fields"].as_array().cloned().unwrap_or_default();
    let kind = |f: &Value| f["type"].as_str().unwrap_or_default().to_owned();
    let deciding: BTreeSet<String> = all
        .iter()
        .filter(|f| !SIMPLE.contains(&kind(f).as_str()))
        .filter_map(|f| f["when"]["key"].as_str().map(str::to_owned))
        .collect();
    let structural: BTreeSet<String> = all
        .iter()
        .filter(|f| !SIMPLE.contains(&kind(f).as_str()))
        .filter_map(|f| f["key"].as_str().map(str::to_owned))
        .collect();
    all.into_iter()
        .filter(|f| SIMPLE.contains(&kind(f).as_str()))
        .filter(|f| {
            let key = f["key"].as_str().unwrap_or_default();
            !deciding.contains(key) && !structural.contains(key)
        })
        .collect()
}

/// The form field of `analysis` keyed `key` (the first, if several).
fn form_field(analysis: &str, key: &str) -> Option<Value> {
    let form = crate::forms::find(analysis)?;
    crate::forms::form_json(form)["fields"].as_array()?.iter().find(|f| f["key"] == key).cloned()
}

fn level_of(doc: &OpenDocument, column: Option<&str>) -> Option<MeasurementLevel> {
    let name = column?;
    doc.project.table.columns().iter().find(|c| c.name == name).map(|c| c.level)
}

/// Pairwise comparison methods, `none` last.
fn pairwise_choices() -> Vec<(Value, &'static str)> {
    [
        ("tukey-kramer", "Tukey–Kramer"),
        ("games-howell", "Games–Howell"),
        ("holm-t", "Holm-adjusted t"),
        ("bonferroni", "Bonferroni t"),
        ("sidak", "Šidák t"),
        ("holm-sidak", "Holm–Šidák t"),
        ("fisher-lsd", "Fisher LSD (unadjusted)"),
        ("newman-keuls", "Newman–Keuls"),
        ("tamhane-t2", "Tamhane T2"),
        ("dunnett-t3", "Dunnett T3"),
        ("none", "None"),
    ]
    .into_iter()
    .map(|(v, l)| (s(v), l))
    .collect()
}

/// The run rules as choices of their numbers.
fn rules() -> Vec<(Value, String)> {
    stat_quality::rules::RunRule::ALL
        .iter()
        .map(|r| (json!(r.number()), format!("{}. {}", r.number(), r.description())))
        .collect()
}

/// Adjustments of slice and slope comparisons.
fn adjust_choices() -> Vec<(Value, &'static str)> {
    vec![
        (Value::Null, "Off"),
        (s("tukey"), "Tukey"),
        (s("holm"), "Holm"),
        (s("bonferroni"), "Bonferroni"),
        (s("none"), "Tests only (no pairwise comparisons)"),
    ]
}

/// The settings fields of the report `settings` (of kind `analysis`) on `doc`.
fn fields_of(analysis: &str, settings: &Value, doc: &OpenDocument) -> Vec<Value> {
    let mut out = Vec::new();
    match analysis {
        "linear-model" => {
            let predictors: Vec<&str> = settings["predictors"]
                .as_array()
                .map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
            let levels = (predictors.len() == 1).then(|| one_way_levels(settings, doc)).flatten();
            if let Some(levels) = levels {
                out.push(choice("options.pairwise", "Pairwise comparisons", &pairwise_choices()));
                let mut control = vec![(Value::Null, "Off")];
                control.extend(levels.iter().enumerate().map(|(i, l)| (json!(i), l.as_str())));
                out.push(choice("options.control_level", "Comparisons with a control (Dunnett)", &control));
                out.push(choice(
                    "options.best",
                    "Comparisons with the best (Hsu)",
                    &[(Value::Null, "Off"), (s("largest"), "Larger is better"), (s("smallest"), "Smaller is better")],
                ));
            }
            out.push(choice("options.compare_slices", "Comparisons within slices", &adjust_choices()));
            out.push(choice("options.compare_slopes", "Slopes by group", &adjust_choices()));
        }
        "bivariate" => {
            let x = level_of(doc, settings["x"].as_str());
            let y = level_of(doc, settings["y"].as_str());
            let continuous = |l: Option<MeasurementLevel>| l == Some(MeasurementLevel::Continuous);
            let categorical = |l: Option<MeasurementLevel>| l.is_some() && !continuous(l);
            if (continuous(x) && categorical(y)) || (categorical(x) && continuous(y)) {
                out.push(choice("pairwise", "Pairwise comparisons", &pairwise_choices()));
            }
        }
        "control-chart" => {
            let has_part = settings["part"].is_string();
            if let Some(mut f) = form_field(analysis, "chart") {
                if !has_part {
                    if let Some(c) = f["choices"].as_array_mut() {
                        c.retain(|c| c["value"] != "short-run");
                    }
                }
                f["when"] = Value::Null;
                out.push(f);
            }
            if settings["subgroup"].is_null() {
                let chart = |is: &[&str]| is.iter().map(|k| s(k)).collect::<Vec<_>>();
                out.push(when(
                    number("subgroup_size", "Subgroup size", Some(2.0), Some(100.0), true),
                    "chart",
                    &chart(&["mean-range", "mean-std-dev", "three-way-range", "three-way-std-dev"]),
                ));
                out.push(when(
                    number("subgroup_size", "Subgroup size", Some(1.0), Some(100.0), true),
                    "chart",
                    &chart(&["moving-average", "zone"]),
                ));
            }
            out.push(when(
                number("span", "Moving-average span", Some(2.0), Some(50.0), true),
                "chart",
                &[s("moving-average")],
            ));
            out.push(when(
                choice(
                    "options.run_center",
                    "Run chart joins and centres on",
                    &[(s("median"), "Medians"), (s("mean"), "Means")],
                ),
                "options.show_run_chart",
                &[json!(true)],
            ));
            let patterns: Vec<Value> = [
                "individuals-moving-range",
                "mean-range",
                "mean-std-dev",
                "three-way-range",
                "three-way-std-dev",
                "short-run",
            ]
            .iter()
            .map(|k| s(k))
            .collect();
            out.push(grouped(
                when(many("options.location_rules", "Location chart", &rules()), "chart", &patterns),
                "Run rules",
            ));
            out.push(grouped(many("options.dispersion_rules", "Dispersion chart", &rules()), "Run rules"));
            out.push(grouped(
                when(
                    many("options.within_rules", "Within-subgroup chart", &rules()),
                    "chart",
                    &[s("three-way-range"), s("three-way-std-dev")],
                ),
                "Run rules",
            ));
        }
        "attribute-chart" => {
            let sized = !settings["size"].is_null();
            if let Some(mut f) = form_field(analysis, "chart") {
                if !sized {
                    if let Some(c) = f["choices"].as_array_mut() {
                        c.retain(|c| matches!(c["value"].as_str(), Some("c" | "g" | "t")));
                    }
                }
                out.push(f);
            }
            out.push(grouped(many("rules", "Run rules", &rules()), "Run rules"));
        }
        "process-capability" => {
            out.push(choice("layout", "Layout", &[(Value::Null, "Standard"), (s("summary"), "Summary page")]));
            out.push(when(toggle("probability_plot", "Probability plot with the limits"), "layout", &[Value::Null]));
            if !settings["by"].is_null() {
                out.push(choice(
                    "group_order",
                    "Order the Ppk chart",
                    &[
                        (s("labels"), "By group label"),
                        (s("ascending"), "Smallest Ppk first"),
                        (s("descending"), "Largest Ppk first"),
                    ],
                ));
            }
            if settings["distribution"].is_string() {
                out.push(grouped(section("bootstrap", "Bootstrap intervals for percentile indices"), "Bootstrap"));
                let on = [json!(true)];
                out.push(grouped(
                    when(
                        number("bootstrap.resamples", "Resamples", Some(20.0), Some(100_000.0), true),
                        "bootstrap",
                        &on,
                    ),
                    "Bootstrap",
                ));
                out.push(grouped(
                    when(number("bootstrap.seed", "Seed", Some(0.0), None, true), "bootstrap", &on),
                    "Bootstrap",
                ));
            }
        }
        "distribution" => {
            let continuous = level_of(doc, settings["column"].as_str()) == Some(MeasurementLevel::Continuous);
            let censored = settings.get("censor").is_some_and(|c| !c.is_null());
            if continuous && !censored {
                distribution_fields(&mut out);
            }
        }
        "pareto-chart" => {
            out.push(number(
                "options.other_percent",
                "Pool categories below (%) into Other",
                Some(0.0),
                Some(50.0),
                false,
            ));
        }
        "multi-vari" => {
            out.push(when(
                choice(
                    "options.replicates",
                    "Replicates",
                    &[(s("in-order"), "In order (side by side)"), (s("stacked"), "Stacked")],
                ),
                "options.show_values",
                &[json!(true)],
            ));
        }
        "survival" => {
            out.push(choice(
                "options.band",
                "Band scale",
                &[(s("log-log"), "log–log"), (s("log"), "log"), (s("plain"), "plain")],
            ));
        }
        "gauge-study" => match settings["design"].as_str() {
            Some("crossed") => out.push(toggle("pool_interaction", "Pool interaction into error when p > 0.25")),
            Some("expanded") => out.push(toggle("interactions", "Two-factor interactions")),
            _ => {}
        },
        "response-surface" => {
            let names: Vec<&str> =
                settings["factors"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Value::as_str).collect());
            if names.len() >= 2 {
                let axes: Vec<(Value, &str)> = names.iter().enumerate().map(|(i, n)| (json!(i), *n)).collect();
                out.push(grouped(choice("options.contour_x", "Horizontal", &axes), "Contour plot axes"));
                out.push(grouped(choice("options.contour_y", "Vertical", &axes), "Contour plot axes"));
            }
        }
        "data-surface" => {
            out.push(toggle("contour_plot", "Contour plot"));
            out.push(toggle("surface", "3-D surface"));
            out.push(choice(
                "method",
                "Surface through the data",
                &[
                    (s("triangulation"), "Triangulation (linear)"),
                    (s("spline"), "Thin-plate spline (through the data)"),
                    (s("smoothing-spline"), "Smoothing thin-plate spline (cross-validated)"),
                ],
            ));
        }
        "scatter-3d" => out.push(toggle("drop_lines", "Drop lines")),
        _ => {}
    }
    if live(analysis) {
        out.extend(form_fields(analysis));
    }
    out
}

/// The tolerance interval, outlier test and runs test of a continuous
/// distribution report, each switched on with its settings under it.
fn distribution_fields(out: &mut Vec<Value>) {
    let on = [json!(true)];
    let g = "Tolerance interval";
    out.push(grouped(section("options.tolerance", "Tolerance interval"), g));
    out.push(grouped(
        when(
            number("options.tolerance.proportion", "Proportion contained", Some(0.5), Some(0.9999), false),
            "options.tolerance",
            &on,
        ),
        g,
    ));
    out.push(grouped(
        when(
            number("options.tolerance.confidence", "Confidence", Some(0.5), Some(0.9999), false),
            "options.tolerance",
            &on,
        ),
        g,
    ));
    out.push(grouped(
        when(
            choice(
                "options.tolerance.sides",
                "Limits",
                &[(s("two-sided"), "Two-sided"), (s("lower"), "Lower only"), (s("upper"), "Upper only")],
            ),
            "options.tolerance",
            &on,
        ),
        g,
    ));
    out.push(grouped(
        when(
            choice(
                "options.tolerance.method",
                "Method",
                &[(s("normal"), "Normal"), (s("distribution-free"), "Distribution-free")],
            ),
            "options.tolerance",
            &on,
        ),
        g,
    ));
    let g = "Outlier tests";
    out.push(grouped(section("options.outliers", "Outlier tests"), g));
    out.push(grouped(
        when(
            choice(
                "options.outliers.method",
                "Test",
                &[(s("grubbs"), "Grubbs"), (s("dixon"), "Dixon"), (s("generalized-esd"), "Generalized ESD")],
            ),
            "options.outliers",
            &on,
        ),
        g,
    ));
    out.push(grouped(
        when(
            choice(
                "options.outliers.side",
                "End tested",
                &[(s("two-sided"), "Either"), (s("greater"), "Largest"), (s("less"), "Smallest")],
            ),
            "options.outliers.method",
            &[s("grubbs"), s("dixon")],
        ),
        g,
    ));
    out.push(grouped(
        when(
            number("options.outliers.alpha", "Significance level", Some(0.001), Some(0.5), false),
            "options.outliers",
            &on,
        ),
        g,
    ));
    let mut ratios = vec![(Value::Null, "By sample size")];
    ratios.extend(DIXON.iter().map(|r| (s(r), *r)));
    out.push(grouped(
        when(choice("options.outliers.dixon_ratio", "Ratio", &ratios), "options.outliers.method", &[s("dixon")]),
        g,
    ));
    out.push(grouped(
        when(
            optional(number("options.outliers.max_outliers", "Most outliers", Some(1.0), Some(100.0), true)),
            "options.outliers.method",
            &[s("generalized-esd")],
        ),
        g,
    ));
    let g = "Runs test";
    out.push(grouped(section("options.runs", "Runs test"), g));
    out.push(grouped(
        when(optional(number("options.runs.reference", "Runs around", None, None, false)), "options.runs", &on),
        g,
    ));
    out.push(grouped(
        when(
            choice(
                "options.runs.alternative",
                "Alternative",
                &[
                    (s("two-sided"), "Too few or too many runs"),
                    (s("less"), "Too few runs"),
                    (s("greater"), "Too many runs"),
                ],
            ),
            "options.runs",
            &on,
        ),
        g,
    ));
}

/// Dixon's ratios as the project file names them.
const DIXON: &[&str] = &["r10", "r11", "r21", "r22"];

/// The levels of a one-way model's factor in report order, or none when
/// the model is not one-way.
fn one_way_levels(settings: &Value, doc: &OpenDocument) -> Option<Vec<String>> {
    let saved =
        app_model::project::report_from_json(&stat_data::parse_json(&settings.to_string()).ok()?, &doc.project.table)
            .ok()?;
    let app_model::SavedReport::Linear { spec, .. } = saved else { return None };
    let analysis = app_model::LinearModelAnalysis::run(&doc.project.table, &doc.project.rows, &spec).ok()?;
    analysis.one_way_levels().map(<[String]>::to_vec)
}

// ---------------------------------------------------------------- values as the form holds them

fn number_text(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e12 { format!("{x:.0}") } else { format!("{x}") }
}

fn cell_text(v: &Value) -> String {
    match v {
        Value::Number(n) => n.as_f64().map(number_text).unwrap_or_default(),
        Value::String(t) => t.clone(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// Rows of cells as text: cells joined by `cell`, rows by `row`.
fn rows_text(v: &Value, cell: &str, row: &str) -> Option<Value> {
    let rows = v.as_array()?;
    let lines: Vec<String> = rows
        .iter()
        .map(|r| r.as_array().map_or_else(|| cell_text(r), |c| c.iter().map(cell_text).collect::<Vec<_>>().join(cell)))
        .collect();
    Some(json!(lines.join(row)))
}

/// `raw` (the saved value of `field`) as the phone's form holds it: numbers
/// as text, sections and switches as on/off, lists typed as text.
fn form_value(field: &Value, raw: Option<&Value>) -> Option<Value> {
    let kind = field["type"].as_str().unwrap_or_default();
    match kind {
        "section" => return Some(json!(matches!(raw, Some(Value::Object(_) | Value::Bool(true))))),
        "switch" => return Some(json!(raw.is_some_and(|v| !v.is_null() && *v != json!(false)))),
        _ => {}
    }
    let raw = raw?;
    Some(match kind {
        "number" | "text" => match raw {
            Value::Null => return None,
            v => json!(cell_text(v)),
        },
        "numbers" => match raw {
            // A last gap needs its own comma: a trailing one only ends the list.
            Value::Array(a) => {
                let mut text = a.iter().map(cell_text).collect::<Vec<_>>().join(", ");
                if a.last().is_some_and(Value::is_null) {
                    text.push(',');
                }
                json!(text)
            }
            Value::Null => return None,
            v => json!(cell_text(v)),
        },
        "choice-or" => {
            let listed = field["choices"].as_array().is_some_and(|c| c.iter().any(|c| c["value"] == *raw));
            match raw {
                _ if listed => raw.clone(),
                Value::Array(a) => json!(a.iter().map(cell_text).collect::<Vec<_>>().join(", ")),
                Value::Number(_) => json!(cell_text(raw)),
                _ => raw.clone(),
            }
        }
        "words" => match raw {
            Value::Array(a) => json!(a.iter().map(cell_text).collect::<Vec<_>>().join(", ")),
            v => v.clone(),
        },
        "word-values" => match raw {
            Value::Object(m) => {
                json!(m.iter().map(|(k, v)| format!("{k} = {}", cell_text(v))).collect::<Vec<_>>().join(", "))
            }
            v => v.clone(),
        },
        "pairs" | "number-table" | "number-grid" => rows_text(raw, " ", "; ").unwrap_or_else(|| raw.clone()),
        "text-grid" => rows_text(raw, ", ", "\n").unwrap_or_else(|| raw.clone()),
        "rows" => {
            let subs = field["fields"].as_array().cloned().unwrap_or_default();
            let rows: Vec<Value> = raw
                .as_array()
                .map(|rows| rows.iter().map(|row| Value::Object(form_values(&subs, row))).collect())
                .unwrap_or_default();
            Value::Array(rows)
        }
        _ => raw.clone(),
    })
}

/// The values of `fields` read from `settings`, keyed by field key.
fn form_values(fields: &[Value], settings: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for f in fields {
        let Some(key) = f["key"].as_str() else { continue };
        if out.contains_key(key) {
            continue;
        }
        let null_choice = matches!(f["type"].as_str(), Some("choice" | "choice-or"))
            && f["choices"].as_array().is_some_and(|c| c.iter().any(|c| c["value"].is_null()));
        // A choice of null (such as a formula in place of a built-in curve)
        // is left out of the saved settings.
        let raw = at(settings, key).or(if null_choice { Some(&Value::Null) } else { None });
        if let Some(v) = form_value(f, raw) {
            out.insert(key.to_owned(), v);
        }
    }
    out
}

// ---------------------------------------------------------------- report_settings

fn report_settings(session: &Session, args: &Value) -> AgentResult<Value> {
    let (settings, analysis) = saved_settings(session, args)?;
    let doc = super::document(session, args)?;
    let fields = fields_of(&analysis, &settings, doc);
    let mut values = form_values(&fields, &settings);
    // The settings the fields' conditions look at, for those not among them.
    for f in &fields {
        if let Some(key) = f["when"]["key"].as_str()
            && !values.contains_key(key)
            && let Some(v) = at(&settings, key)
        {
            values.insert(key.to_owned(), v.clone());
        }
    }
    Ok(json!({ "analysis": analysis, "fields": fields, "values": values }))
}

/// Whether two JSON values are the same, numbers compared as numbers (the
/// phone may send 1 as 1.0).
fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

/// The choice of `field` that `v` names, as the field lists it.
fn listed(field: &Value, v: &Value) -> Option<Value> {
    field["choices"].as_array()?.iter().map(|c| &c["value"]).find(|c| same(c, v)).cloned()
}

/// `value` checked against `field` and made the setting it stands for;
/// `current` is the setting now (kept when a section stays on).
fn setting_value(field: &Value, value: &Value, current: Option<&Value>) -> Result<Value, String> {
    let label = field["label"].as_str().unwrap_or_default();
    let number_of = |v: &Value| v.as_f64().or_else(|| v.as_str().and_then(|t| t.trim().parse().ok()));
    let empty = |v: &Value| v.is_null() || v.as_str().is_some_and(|t| t.trim().is_empty());
    match field["type"].as_str().unwrap_or_default() {
        "section" => {
            let on = value.as_bool().ok_or_else(|| format!("{label} is on or off"))?;
            Ok(match (on, current) {
                (true, Some(v @ Value::Object(_))) => v.clone(),
                (true, _) => json!({}),
                (false, _) => Value::Null,
            })
        }
        "toggle" => value.as_bool().map(Value::Bool).ok_or_else(|| format!("{label} is on or off")),
        "number" => {
            if empty(value) {
                let optional = field["required"] != true && field["default"].is_null();
                return if optional { Ok(Value::Null) } else { Err(format!("type a number for {label}")) };
            }
            let x = number_of(value).ok_or_else(|| format!("{label} must be a number"))?;
            if field["whole"] == true && x.fract() != 0.0 {
                return Err(format!("{label} must be a whole number"));
            }
            if let Some(lo) = field["min"].as_f64()
                && x < lo
            {
                return Err(format!("{label} must be at least {}", number_text(lo)));
            }
            if let Some(hi) = field["max"].as_f64()
                && x > hi
            {
                return Err(format!("{label} must be at most {}", number_text(hi)));
            }
            Ok(json!(x))
        }
        "numbers" => match value {
            Value::Array(_) => Ok(value.clone()),
            v if empty(v) => Ok(Value::Null),
            Value::String(t) => t
                .split([',', ' '])
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .map(|p| p.parse::<f64>().map(|x| json!(x)).map_err(|_| format!("{label} must be numbers")))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array),
            v => number_of(v).map(|x| json!([x])).ok_or_else(|| format!("{label} must be numbers")),
        },
        "choice" => {
            // A number may come as its text.
            let v = match value {
                Value::String(t) => {
                    serde_json::from_str::<Value>(t).ok().filter(Value::is_number).unwrap_or_else(|| value.clone())
                }
                v => v.clone(),
            };
            listed(field, &v).ok_or_else(|| format!("{v} is not a choice of {label}"))
        }
        "choices" => {
            let list = value.as_array().ok_or_else(|| format!("{label} must be a list"))?;
            let choices = field["choices"].as_array().cloned().unwrap_or_default();
            // In the choices' order.
            let chosen: Vec<Value> =
                choices.iter().map(|c| c["value"].clone()).filter(|c| list.iter().any(|v| same(c, v))).collect();
            if chosen.len() == list.len() {
                Ok(Value::Array(chosen))
            } else {
                Err(format!("{label} lists a value it does not offer"))
            }
        }
        "choice-or" => {
            if let Some(v) = listed(field, value) {
                return Ok(v);
            }
            let mut typed = field["value"].clone();
            typed["label"] = json!(label);
            setting_value(&typed, value, current)
        }
        other => Err(format!("{label} ({other}) is not set here")),
    }
}

/// Fix-ups a change of chart type takes, as the desktop menu makes them.
fn after_change(analysis: &str, changed: &BTreeSet<String>, settings: &mut Value) {
    if analysis != "control-chart" || !changed.contains("chart") {
        return;
    }
    let chart = settings["chart"].as_str().unwrap_or_default().to_owned();
    let size = settings["subgroup_size"].as_f64().unwrap_or(1.0);
    match chart.as_str() {
        "mean-range" | "mean-std-dev" | "three-way-range" | "three-way-std-dev" if size < 2.0 => {
            settings["subgroup_size"] = json!(5);
        }
        "individuals-moving-range" | "short-run" => settings["subgroup_size"] = json!(1),
        _ => {}
    }
    if !matches!(chart.as_str(), "individuals-moving-range" | "mean-range" | "mean-std-dev") {
        settings["sigma_multiple"] = json!(3);
        settings["standard"] = Value::Null;
    }
    if chart != "individuals-moving-range" {
        settings["range_span"] = json!(2);
    }
}

fn set_report_settings(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (mut settings, analysis) = saved_settings(session, args)?;
    let doc = super::document(session, args)?;
    let fields = fields_of(&analysis, &settings, doc);
    let Some(Value::Object(values)) = args.get("values") else { return Err(bad("`values` (an object) is missing")) };
    let mut changed = BTreeSet::new();
    // Outer settings first, so a section switched on takes its settings.
    let mut order: Vec<(&String, &Value)> = values.iter().collect();
    order.sort_by_key(|(k, _)| k.matches('.').count());
    for (key, value) in order {
        // The settings of a section that is off stay unset.
        if let Some((parent, _)) = key.rsplit_once('.')
            && !at(&settings, parent).is_some_and(Value::is_object)
            && fields.iter().any(|f| f["key"] == parent)
        {
            continue;
        }
        let candidates: Vec<&Value> = fields.iter().filter(|f| f["key"] == *key).collect();
        if candidates.is_empty() {
            return Err(bad(format!("the report has no setting {key:?}")));
        }
        let current = at(&settings, key).cloned();
        let mut last = String::new();
        let made = candidates.iter().find_map(|f| match setting_value(f, value, current.as_ref()) {
            Ok(v) => Some(v),
            Err(e) => {
                last = e;
                None
            }
        });
        let made = made.ok_or_else(|| bad(last))?;
        if !current.as_ref().is_some_and(|c| same(c, &made)) {
            put(&mut settings, key, made);
            changed.insert(key.clone());
        }
    }
    let i = super::index(args, "report");
    if changed.is_empty() {
        return Ok(json!({ "report": i }));
    }
    after_change(&analysis, &changed, &mut settings);
    let table = super::text(args, "table")?.to_owned();
    super::editing::call_tool(
        session,
        "update_report",
        &json!({ "table": table, "report": i, "settings": settings }),
        "Change report settings",
    )?;
    Ok(json!({ "report": i }))
}

// ---------------------------------------------------------------- edit analysis

fn form_of(analysis: &str) -> AgentResult<&'static crate::forms::Form> {
    if NOT_EDITABLE.contains(&analysis) {
        return Err(bad(format!("a {analysis} report is changed from its own page")));
    }
    crate::forms::find(analysis).ok_or_else(|| bad(format!("no form for {analysis:?}")))
}

fn edit_analysis(session: &Session, args: &Value) -> AgentResult<Value> {
    let (settings, analysis) = saved_settings(session, args)?;
    // The form has no differential-equation fields yet.
    if analysis == "nonlinear-regression" && settings.get("rate").is_some_and(|r| !r.is_null()) {
        return Err(bad("differential-equation fits are changed on a Mac or iPad"));
    }
    let form = crate::forms::form_json(form_of(&analysis)?);
    let fields = form["fields"].as_array().cloned().unwrap_or_default();
    let values = form_values(&fields, &settings);
    Ok(json!({ "form": form, "values": values }))
}

/// The settings paths `form` fills from its fields and rules. (Its fixed
/// settings, such as a 3-D plot's starting view, keep the report's own.)
fn owned(form: &crate::forms::Form) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    fn add(fields: &[crate::forms::Field], keys: &mut BTreeSet<String>) {
        for f in fields {
            keys.insert(f.key.to_owned());
        }
    }
    add(form.fields, &mut keys);
    keys.extend(form.rules.iter().map(|r| r.key.to_owned()));
    keys
}

/// Keep in `new` what the old settings hold that the form does not set:
/// display switches and choices, the row filter and scope, plot looks.
fn keep_unowned(old: &Map<String, Value>, new: &mut Map<String, Value>, prefix: &str, owned: &BTreeSet<String>) {
    for (k, ov) in old {
        let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
        if owned.contains(&path) || path == "analysis" {
            continue;
        }
        match new.get_mut(k) {
            Some(Value::Object(nv)) => {
                if let Value::Object(ov) = ov {
                    keep_unowned(ov, nv, &path, owned);
                }
            }
            Some(_) => {}
            None => {
                new.insert(k.clone(), ov.clone());
            }
        }
    }
}

/// Whether `field` shows when the settings are `settings` (the forms'
/// conditions, read on the settings the form made).
fn shown(field: &Value, fields: &[Value], settings: &Value, depth: usize) -> bool {
    let Some(key) = field["when"]["key"].as_str() else { return true };
    if depth > 8 {
        return false;
    }
    let is = field["when"]["is"].as_array().cloned().unwrap_or_default();
    let same: Vec<&Value> = fields.iter().filter(|f| f["key"] == key).collect();
    let other = same.iter().find(|f| shown(f, fields, settings, depth + 1));
    if other.is_none() && !same.is_empty() {
        return false;
    }
    let kind = other.and_then(|f| f["type"].as_str()).unwrap_or_default();
    let current = at(settings, key);
    if kind == "section" || kind == "switch" {
        let on = matches!(current, Some(Value::Object(_) | Value::Bool(true)));
        let words: &[&str] = if on { &["set", "true"] } else { &["unset", "false"] };
        return is.iter().any(|w| w.as_str().is_some_and(|w| words.contains(&w)) || *w == json!(on));
    }
    let null_choice =
        other.is_some_and(|f| f["choices"].as_array().is_some_and(|c| c.iter().any(|c| c["value"].is_null())));
    match current {
        Some(Value::Null) if null_choice => is.contains(&Value::Null),
        None | Some(Value::Null) => is.contains(&json!("unset")),
        Some(v) => {
            let typed = kind == "choice-or"
                && !other.and_then(|f| f["choices"].as_array()).is_some_and(|c| c.iter().any(|c| c["value"] == *v));
            is.iter().any(|w| (*w == "set") || (*w == "other" && typed) || w == v)
        }
    }
}

/// Settings of fields the form hides for these choices keep the report's
/// values (as the desktop dialog keeps them), so an update changes only
/// what the form shows.
fn keep_hidden(form: &crate::forms::Form, old: &Value, mut new: Value) -> Value {
    let fields = crate::forms::form_json(form)["fields"].as_array().cloned().unwrap_or_default();
    for f in &fields {
        let Some(key) = f["key"].as_str() else { continue };
        if at(&new, key).is_some() || shown(f, &fields, &new, 0) {
            continue;
        }
        let parent_there =
            key.rsplit_once('.').is_none_or(|(parent, _)| at(&new, parent).is_some_and(Value::is_object));
        if let (true, Some(v)) = (parent_there, at(old, key)) {
            put(&mut new, key, v.clone());
        }
    }
    new
}

fn rerun_analysis(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let (old, analysis) = saved_settings(session, args)?;
    let form = form_of(&analysis)?;
    let table = super::text(args, "table")?.to_owned();
    let i = super::index(args, "report");
    let doc = super::document(session, args)?;
    let made = crate::forms::settings_from_values(form, &doc.project.table, args.get("values").unwrap_or(&Value::Null))
        .map_err(|e| bad(e.0))?;
    let (Value::Object(old), Value::Object(mut settings)) = (old, made) else {
        return Err(AgentError::Failed("the settings are not an object".into()));
    };
    for (key, _) in form.fixed {
        if let Some(v) = at(&Value::Object(old.clone()), key) {
            let mut whole = Value::Object(settings);
            put(&mut whole, key, v.clone());
            let Value::Object(m) = whole else { unreachable!() };
            settings = m;
        }
    }
    keep_unowned(&old, &mut settings, "", &owned(form));
    let settings = keep_hidden(form, &Value::Object(old), Value::Object(settings));
    let Value::Object(mut settings) = settings else { unreachable!() };
    settings.insert("analysis".into(), json!(form.analysis));
    let settings = Value::Object(settings);
    let replace = args.get("replace").and_then(Value::as_bool).unwrap_or(true);
    let report = if replace {
        super::editing::call_tool(
            session,
            "update_report",
            &json!({ "table": table, "report": i, "settings": settings }),
            "Edit analysis",
        )?;
        i
    } else {
        let before = doc.project.reports.len();
        session.call("run_analysis", &json!({ "table": table, "analysis": form.analysis, "settings": settings }))?;
        if session.document(&table).map_or(0, |d| d.project.reports.len()) > before {
            *session.phone_added.entry(table.clone()).or_insert(0) += 1;
        }
        0
    };
    let doc = session.document(&table).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let computed = super::report(doc, report)?;
    Ok(json!({ "report": report, "title": computed.title }))
}

#[cfg(test)]
#[path = "report_settings_tests.rs"]
mod tests;

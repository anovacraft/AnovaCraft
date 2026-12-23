//! The Data menu on the iPhone app: the table operations (sort, remove
//! duplicates, subset and sample, stack, unstack, transpose, distance
//! matrix, combine rows, join, summarize by group), recoding values, new
//! rank and random columns, using a row as column names, the row-state
//! commands the desktop's Row states menu has beyond the ones every plot
//! offers ([`super::rows`]), colours and markers by column, named row
//! subsets, and derived tables with Update.
//!
//! The operations' settings are forms of [`crate::forms`], so the phone
//! draws them like the analysis forms. A form's values become the settings
//! of the agent tools the desktop's dialogs match (`make_table`,
//! `edit_data`), run through [`Session::call`], so the new tables and edits
//! are the ones the desktop makes, and the session's undo covers them.
//!
//! A table made here, or opened from a project as a derived table, keeps its
//! lineage in the session ([`Session::phone_lineage`]): the operation, and
//! for each source the open table's id and a fingerprint of its data then,
//! so the phone can say that a source changed and make the table again.
//!
//! Commands (`args` and results are JSON objects):
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `data_forms` | | `operations` (forms, as `forms`, with `menu` "Data") |
//! | `run_data` | `table`, `operation`, `values`, `others` (join, combine rows) | `table` (the changed or new table, as `table`), `created`, `message` |
//! | `preview_data` | as `run_data` | `columns`, `rows` (first 20), `total_rows`, `message` |
//! | `distinct_values` | `table`, `column` | `values`: `text`, `count` (as Recode lists them) |
//! | `recode` | `table`, `column`, `map` (old → new text), `to` (a new column's name, or none for in place) | `table`, `message` |
//! | `use_row_as_names` | `table`, `row` | `table`, `message` |
//! | `row_action` | `table`, `action`, `column` (color_by), `conditions` or `formula` and `mode` (select_where) | the row states, `reports_changed` |
//! | `row_styles` | `table` | `column`, `colors` (`#rrggbb` or null per row), `markers` (name or null per row), `key` |
//! | `subsets` | `table` | `subsets` (`name`, `rows`), `active` |
//! | `subset_action` | `table`, `action` (save, use, select, replace, rename, delete), `name`, `subset` | `subsets`, `active`, the row states, `reports_changed` |
//! | `lineage` | `table` | `derived`, `description`, `sources` (`name`, `open`), `stale` (source names changed since) |
//! | `update_table` | `table` | `table`, `message` |
//! | `prefill_form` | `table`, `form` (analysis or operation), `columns` (selected, in order), `rows` (count selected) | `values` (field key → starting value) |

use std::collections::BTreeMap;
use std::sync::OnceLock;

use app_model::project::{DataFingerprint, SourceSnapshot, TableId, TableLineage};
use app_model::table_ops::{Source, TableOrigin};
use serde_json::{Map, Value, json};
use stat_core::catalog::Family;
use stat_core::ranking::TieRule;
use stat_data::{DataTable, RowStateManager, SelectionMode};
use stat_multivariate::distance::DistanceMetric;

use crate::forms::{
    ANY, CAT, CONT, Field, Form, Kind, choice, choices, column, columns, field, form, optional_column, optional_number,
    section, toggle, whole,
};
use crate::{AgentError, AgentResult, Session, table_id};

use super::{bad, text};

use super::editing;

/// The commands this module answers.
pub(crate) const COMMANDS: &[&str] = &[
    "data_forms",
    "run_data",
    "preview_data",
    "distinct_values",
    "recode",
    "use_row_as_names",
    "row_action",
    "row_styles",
    "subsets",
    "subset_action",
    "lineage",
    "update_table",
    "prefill_form",
];

/// Run one of [`COMMANDS`].
///
/// # Errors
/// Missing or invalid arguments, or the step failed.
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "data_forms" => Ok(json!({ "operations": forms().iter().map(form_json).collect::<Vec<_>>() })),
        "run_data" => run_data(session, args),
        "preview_data" => preview(session, args),
        "distinct_values" => distinct_values(session, args),
        "recode" => recode(session, args),
        "use_row_as_names" => use_row_as_names(session, args),
        "row_action" => row_action(session, args),
        "row_styles" => row_styles(session, args),
        "subsets" => Ok(subsets_json(&doc(session, args)?.project.rows)),
        "subset_action" => subset_action(session, args),
        "lineage" => lineage(session, args),
        "update_table" => update_table(session, args),
        "prefill_form" => prefill::prefill_form(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

fn doc<'a>(session: &'a Session, args: &Value) -> AgentResult<&'a stat_script::OpenDocument> {
    let id = text(args, "table")?;
    session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))
}

fn column_index(table: &DataTable, name: &str) -> AgentResult<usize> {
    table.find(name).ok_or_else(|| bad(format!("{:?} has no column {name:?}", table.name())))
}

// ---------------------------------------------------------------- forms

const ROWS_CHOICES: &[(&str, &str)] = &[
    ("\"all\"", "All rows"),
    ("\"selected\"", "Selected rows"),
    ("\"included\"", "Rows not excluded"),
    ("\"matching\"", "Rows meeting conditions"),
];

const MATCH: &[(&str, &str)] = &[("\"levels\"", "One of these values"), ("\"range\"", "Between two numbers")];

/// One condition on a column, as the desktop's Subset and sample dialog
/// sets them: levels of a column, or a range of a numeric one (an empty
/// end takes the column's smallest or largest value).
const CONDITION: &[Field] = &[
    column("column", "Column", ANY),
    choice("match", "Keep rows with", MATCH),
    field("levels", "Values", Kind::Levels { of: "column", many: true }).required().when("match", &["\"levels\""]),
    optional_number("min", "From").when("match", &["\"range\""]),
    optional_number("max", "To").when("match", &["\"range\""]),
];

const SAMPLE_BY: &[(&str, &str)] = &[("\"percent\"", "Percent of the rows"), ("\"count\"", "Number of rows")];

const STATISTICS: &[(&str, &str)] = &[
    ("\"n\"", "N (values)"),
    ("\"missing\"", "Missing"),
    ("\"mean\"", "Mean"),
    ("\"sd\"", "Standard deviation"),
    ("\"min\"", "Minimum"),
    ("\"max\"", "Maximum"),
    ("\"median\"", "Median"),
    ("\"sum\"", "Sum"),
];

const QUANTILE_TYPES: &[(&str, &str)] = &[
    ("8", "Type 8 — median-unbiased (recommended)"),
    ("9", "Type 9 — unbiased for normal data"),
    ("7", "Type 7 — linear, 1 + p(n − 1)"),
    ("6", "Type 6 — p(n + 1)"),
    ("5", "Type 5 — midpoint knots"),
    ("4", "Type 4 — linear empirical CDF"),
    ("3", "Type 3 — nearest even order statistic"),
    ("2", "Type 2 — inverse CDF, averaged"),
    ("1", "Type 1 — inverse empirical CDF"),
];

const NEW_TABLE: Field = toggle("new_table", "Put the result in a new table", false);
const SORT_KEY: &[Field] = &[column("column", "Column", ANY), toggle("descending", "Descending", false)];

const SORT: &[Field] = &[field("keys", "Sort by", Kind::Rows { fields: SORT_KEY, min: 1 }).required(), NEW_TABLE];
const DUPLICATES: &[Field] = &[columns("columns", "Compare columns (all when none)", ANY, 0), NEW_TABLE];
const SUBSET: &[Field] = &[
    choice("rows", "Rows", ROWS_CHOICES),
    field("conditions", "Conditions", Kind::Rows { fields: CONDITION, min: 1 })
        .required()
        .when("rows", &["\"matching\""]),
    columns("columns", "Columns to keep (all when none)", ANY, 0),
    section("sample", "Take a random sample of these rows", false),
    choice("sample.by", "Sample size", SAMPLE_BY).when("sample", &["true"]),
    field(
        "sample.percent",
        "Percent",
        Kind::Number { start: Some(10.0), whole: false, min: Some(0.0), max: Some(100.0) },
    )
    .when("sample.by", &["\"percent\""]),
    whole("sample.count", "Rows", 10.0, 1.0).when("sample.by", &["\"count\""]),
    columns("sample.strata", "Stratify by", CAT, 0).when("sample", &["true"]),
    whole("sample.seed", "Seed", 1.0, 0.0).when("sample", &["true"]),
];
const STACK: &[Field] = &[
    columns("columns", "Columns to stack", ANY, 2),
    field("label", "Label column name", Kind::Text("Label")),
    field("value", "Value column name", Kind::Text("Value")),
];
const UNSTACK: &[Field] = &[
    column("label", "Label column (its levels become columns)", ANY),
    columns("values", "Value columns", ANY, 1),
    columns("ids", "ID columns (one result row each)", ANY, 0),
];
const TRANSPOSE: &[Field] =
    &[columns("columns", "Columns to transpose", ANY, 1), optional_column("label", "Name the new columns by", ANY)];
const SUMMARIZE: &[Field] = &[
    columns("columns", "Summarize", CONT, 1),
    columns("groups", "Group by", CAT, 0),
    choices("statistics", "Statistics", STATISTICS, &["\"n\"", "\"mean\"", "\"sd\""]),
    field("quantiles", "Quantiles (%)", Kind::Numbers),
    choice("quantile_type", "Quantile definition", QUANTILE_TYPES).in_group("Options"),
    toggle("include_excluded", "Include excluded rows", false).in_group("Options"),
];
const COMBINE: &[Field] = &[
    toggle("record", "Record each row's table in a column", false),
    field("source_column", "Column name", Kind::Text("Source table")).when("record", &["true"]),
];
const TIE_KEYS: &[(&str, &str)] = &[
    ("\"average\"", "Average (ties share the mean rank)"),
    ("\"min\"", "Minimum (1, 2, 2, 4)"),
    ("\"max\"", "Maximum (1, 3, 3, 4)"),
    ("\"dense\"", "Dense (1, 2, 2, 3)"),
    ("\"first\"", "First (ties in row order)"),
];
const RANK: &[Field] = &[
    column("column", "Column to rank", CONT),
    optional_column("by", "Within groups of", CAT),
    choice("ties", "Tied values", TIE_KEYS),
    field("name", "New column name", Kind::Text("")),
];

/// The distance matrix form: the metrics come from the engine's list.
fn distance_fields() -> &'static [Field] {
    static FIELDS: OnceLock<Vec<Field>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        let metrics: Vec<(&'static str, &'static str)> =
            DistanceMetric::ALL.iter().map(|m| (leak(format!("\"{}\"", m.key())), m.label())).collect();
        vec![
            choice("metric", "Distance", leak_slice(metrics)),
            columns("columns", "Columns to compare", ANY, 1),
            toggle("standardize", "Standardize columns first (recommended when units differ)", true)
                .when("metric", &["\"euclidean\"", "\"manhattan\""]),
            optional_column("label", "Name the rows and columns by", ANY),
        ]
    })
}

/// The New random column form: every family of the engine's catalog with
/// its parameters, keyed `parameters.<family>.<parameter>` so each family
/// keeps its own starting values.
fn random_fields() -> &'static [Field] {
    static FIELDS: OnceLock<Vec<Field>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        let families: Vec<(&'static str, &'static str)> =
            Family::ALL.iter().map(|f| (leak(format!("\"{}\"", f.key())), f.label())).collect();
        let mut out = vec![choice("family", "Distribution", leak_slice(families))];
        for f in Family::ALL {
            let is: &'static [&'static str] = leak_slice(vec![leak(format!("\"{}\"", f.key()))]);
            for p in f.parameters() {
                let key = leak(format!("parameters.{}.{}", f.key(), p.key));
                let kind = Kind::Number { start: Some(p.default), whole: p.integer, min: None, max: None };
                out.push(field(key, p.name, kind).when("family", is));
            }
        }
        out.push(field("name", "Column name", Kind::Text("Random")));
        out.push(whole("seed", "Seed", 1.0, 0.0).in_group("Options"));
        out
    })
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn leak_slice<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

/// Every Data-menu form, in the desktop menu's order. `analysis` holds the
/// operation's key, `section` its submenu.
pub(crate) fn forms() -> &'static [Form] {
    static FORMS: OnceLock<Vec<Form>> = OnceLock::new();
    FORMS.get_or_init(|| {
        vec![
            form("sort", "Sort", "Rows", "Order rows by one or more columns", SORT),
            form(
                "remove-duplicates",
                "Remove duplicates",
                "Rows",
                "Keep the first of each set of repeated rows",
                DUPLICATES,
            ),
            form(
                "subset",
                "Subset and sample",
                "Rows",
                "Chosen rows and columns, or a random sample, as a new table",
                SUBSET,
            ),
            form("stack", "Stack columns", "Reshape", "Wide to long: columns become a label and a value column", STACK),
            form(
                "unstack",
                "Unstack by label",
                "Reshape",
                "Long to wide: one column per level of a label column",
                UNSTACK,
            ),
            form("transpose", "Transpose", "Reshape", "Rows become columns", TRANSPOSE),
            form(
                "distance-matrix",
                "Distance matrix",
                "Reshape",
                "The distance between every pair of rows as a new table",
                distance_fields(),
            ),
            form(
                "combine-rows",
                "Combine rows",
                "Merge",
                "Append other tables' rows, matching columns by name",
                COMBINE,
            ),
            form("join", "Join", "Merge", "Match rows of another table by key columns", &[]),
            form(
                "summarize",
                "Summarize by group",
                "",
                "Statistics of columns for each group, as a new table",
                SUMMARIZE,
            ),
            form("rank-column", "New rank column", "", "A formula column of the ranks of a numeric column", RANK),
            form(
                "random-column",
                "New random column",
                "",
                "A seeded column of random draws from any distribution",
                random_fields(),
            ),
        ]
    })
}

fn find_form(key: &str) -> AgentResult<&'static Form> {
    forms().iter().find(|f| f.analysis == key).ok_or_else(|| bad(format!("no Data operation {key:?}")))
}

fn form_json(f: &Form) -> Value {
    let mut v = crate::forms::form_json(f);
    v["menu"] = json!("Data");
    v
}

// ---------------------------------------------------------------- running operations

/// What an operation does to the session.
enum Step {
    /// A new table from `make_table`.
    New { operation: String, settings: Value, others: Vec<String> },
    /// Edits of the table through `edit_data`.
    Edit { edits: Vec<Value>, message: String },
}

/// The step `operation` takes with `values` (a form's values) on the table
/// `id` of `session`.
fn step(session: &Session, id: &str, operation: &str, values: &Value, others: &[String]) -> AgentResult<Step> {
    let d = session.document(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    let table = &d.project.table;
    if operation == "join" {
        // Join's keys pair columns of two tables, so the phone builds its
        // settings itself: `keys` as [[this, other]], `kind`, `relationship`.
        if others.len() != 1 {
            return Err(bad("choose the table to join with"));
        }
        let keys = values.get("keys").and_then(Value::as_array).filter(|k| !k.is_empty());
        let Some(keys) = keys else { return Err(bad("choose a pair of key columns")) };
        let mut settings = Map::new();
        settings.insert("keys".into(), json!(keys));
        for (key, default) in [("kind", "inner"), ("relationship", "any")] {
            settings.insert(key.into(), values.get(key).cloned().unwrap_or_else(|| json!(default)));
        }
        return Ok(Step::New { operation: "join".into(), settings: Value::Object(settings), others: others.to_vec() });
    }
    let form = find_form(operation)?;
    let settings = crate::forms::settings_from_values(form, table, values).map_err(|e| bad(e.0))?;
    let get = |k: &str| settings.get(k).cloned().unwrap_or(Value::Null);
    let in_place = !get("new_table").as_bool().unwrap_or(false);
    Ok(match operation {
        "sort" => {
            let keys = get("keys");
            if in_place {
                let by = names_of(&keys, "column").join(", ");
                Step::Edit { edits: vec![json!({ "op": "sort", "keys": keys })], message: format!("Sorted by {by}.") }
            } else {
                Step::New { operation: "sort".into(), settings: json!({ "keys": keys }), others: Vec::new() }
            }
        }
        "remove-duplicates" => {
            let columns = get("columns");
            if in_place {
                let names: Vec<String> = string_list(&columns);
                let edit = app_model::table_ops::remove_duplicates_edit(table, &names).map_err(failed)?;
                match edit {
                    Some(app_model::editing::Edit::RemoveRows { rows }) => Step::Edit {
                        message: format!("Removed {}.", count(rows.len(), "duplicate row", "duplicate rows")),
                        edits: vec![json!({ "op": "remove_rows", "rows": rows })],
                    },
                    _ => return Err(bad("no duplicate rows were found; nothing changed")),
                }
            } else {
                Step::New {
                    operation: "remove-duplicates".into(),
                    settings: json!({ "columns": columns }),
                    others: Vec::new(),
                }
            }
        }
        "subset" => {
            Step::New { operation: "subset".into(), settings: subset_settings(table, &settings)?, others: Vec::new() }
        }
        "stack" | "unstack" | "transpose" | "distance-matrix" => {
            let mut s = settings.clone();
            if let Some(m) = s.as_object_mut() {
                m.retain(|_, v| !v.is_null());
            }
            Step::New { operation: operation.into(), settings: s, others: Vec::new() }
        }
        "summarize" => {
            let mut statistics: Vec<Value> = get("statistics").as_array().cloned().unwrap_or_default();
            for p in get("quantiles").as_array().into_iter().flatten().filter_map(Value::as_f64) {
                if !(0.0..=100.0).contains(&p) {
                    return Err(bad(format!("quantiles are percentages from 0 to 100 (got {p})")));
                }
                statistics.push(json!({ "quantile": p / 100.0 }));
            }
            if statistics.is_empty() {
                return Err(bad("choose at least one statistic"));
            }
            Step::New {
                operation: "summarize".into(),
                settings: json!({
                    "columns": get("columns"),
                    "groups": get("groups"),
                    "statistics": statistics,
                    "quantile_type": get("quantile_type"),
                    "include_excluded": get("include_excluded"),
                }),
                others: Vec::new(),
            }
        }
        "combine-rows" => {
            if others.is_empty() {
                return Err(bad("choose at least one other open table"));
            }
            let source = if get("record").as_bool().unwrap_or(false) {
                let name = get("source_column").as_str().map(str::trim).unwrap_or_default().to_owned();
                if name.is_empty() {
                    return Err(bad("name the column that records each row's table"));
                }
                json!(name)
            } else {
                Value::Null
            };
            Step::New {
                operation: "combine-rows".into(),
                settings: json!({ "source_column": source }),
                others: others.to_vec(),
            }
        }
        "rank-column" => {
            let column = get("column").as_str().unwrap_or_default().to_owned();
            let by = get("by").as_str().map(str::to_owned);
            let rule = TieRule::from_key(get("ties").as_str().unwrap_or("average")).unwrap_or(TieRule::Average);
            let name = new_column_name(table, get("name").as_str(), &format!("Rank of {column}"))?;
            let formula = rank_formula(&column, rule, by.as_deref());
            Step::Edit {
                message: format!("Added rank column “{name}” ({formula})."),
                edits: vec![json!({ "op": "formula", "column": name, "formula": formula })],
            }
        }
        "random-column" => {
            let key = get("family").as_str().unwrap_or_default().to_owned();
            let family =
                Family::ALL.into_iter().find(|f| f.key() == key).ok_or_else(|| bad("choose a distribution"))?;
            let given = settings.get("parameters").and_then(|p| p.get(&key));
            let params: Vec<f64> = family
                .parameters()
                .iter()
                .map(|p| given.and_then(|g| g.get(p.key)).and_then(Value::as_f64).unwrap_or(p.default))
                .collect();
            let name = new_column_name(table, get("name").as_str(), &table.unused_column_name("Random"))?;
            let seed = get("seed").as_f64().map_or(1, |s| s.max(0.0) as u64);
            let column = app_model::random_column(&name, family, &params, table.n_rows(), seed).map_err(failed)?;
            let values: Vec<Value> = column
                .as_numeric()
                .unwrap_or(&[])
                .iter()
                .map(|&x| if x.is_finite() { json!(x) } else { Value::Null })
                .collect();
            Step::Edit {
                message: format!(
                    "Added column “{name}” of {} from the {} distribution.",
                    count(table.n_rows(), "draw", "draws"),
                    family.label()
                ),
                edits: vec![json!({ "op": "add_column", "name": name, "values": values, "level": "continuous" })],
            }
        }
        other => return Err(bad(format!("no Data operation {other:?}"))),
    })
}

/// The `subset` settings `make_table` takes, from the form's.
fn subset_settings(table: &DataTable, s: &Value) -> AgentResult<Value> {
    let rows = match s.get("rows").and_then(Value::as_str).unwrap_or("all") {
        "matching" => {
            let mut matching = Vec::new();
            for c in s.get("conditions").and_then(Value::as_array).into_iter().flatten() {
                matching.push(condition(table, c)?);
            }
            json!({ "matching": matching })
        }
        other => json!(other),
    };
    let mut columns = s.get("columns").cloned().unwrap_or(Value::Null);
    if columns.as_array().is_none_or(Vec::is_empty) {
        columns = json!(table.columns().iter().map(|c| c.name.clone()).collect::<Vec<_>>());
    }
    let sample = match s.get("sample") {
        Some(Value::Object(m)) => {
            let size = if m.get("by").and_then(Value::as_str) == Some("count") {
                json!({ "count": m.get("count").and_then(Value::as_f64).unwrap_or(10.0).max(1.0) as u64 })
            } else {
                let pct = m.get("percent").and_then(Value::as_f64).unwrap_or(10.0);
                if !(pct > 0.0 && pct <= 100.0) {
                    return Err(bad("the sample percent is above 0 and at most 100"));
                }
                json!({ "fraction": pct / 100.0 })
            };
            let seed = m.get("seed").and_then(Value::as_f64).unwrap_or(1.0).max(0.0) as u64;
            json!({ "size": size, "strata": m.get("strata").cloned().unwrap_or_else(|| json!([])), "seed": seed })
        }
        _ => Value::Null,
    };
    Ok(json!({ "rows": rows, "columns": columns, "sample": sample }))
}

/// A condition `{column, levels}` or `{column, min, max}` from a form row;
/// an empty end of a range is the column's smallest or largest value.
fn condition(table: &DataTable, c: &Value) -> AgentResult<Value> {
    let name = c.get("column").and_then(Value::as_str).ok_or_else(|| bad("choose each condition's column"))?;
    if c.get("match").and_then(Value::as_str) == Some("range") {
        let j = column_index(table, name)?;
        let col = table.column(j).ok_or_else(|| bad("no such column"))?;
        if col.as_numeric().is_none() {
            return Err(bad(format!("{name:?} holds text; keep rows with one of its values instead")));
        }
        let values: Vec<f64> = col.as_numeric().unwrap_or(&[]).iter().copied().filter(|x| x.is_finite()).collect();
        let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let min = c.get("min").and_then(Value::as_f64).unwrap_or(lo);
        let max = c.get("max").and_then(Value::as_f64).unwrap_or(hi);
        if !(min.is_finite() && max.is_finite()) {
            return Err(bad(format!("{name:?} has no numbers")));
        }
        return Ok(json!({ "column": name, "min": min, "max": max }));
    }
    let levels = c.get("levels").cloned().unwrap_or_else(|| json!([]));
    if levels.as_array().is_none_or(Vec::is_empty) {
        return Err(bad(format!("choose the values of {name:?} to keep")));
    }
    Ok(json!({ "column": name, "levels": levels }))
}

fn names_of(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|k| k.get(key).or(Some(k)).and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn string_list(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

fn failed(e: impl std::fmt::Display) -> AgentError {
    AgentError::Failed(e.to_string())
}

/// `typed` trimmed, or `suggested` when empty; an error when the table
/// already has a column of that name.
fn new_column_name(table: &DataTable, typed: Option<&str>, suggested: &str) -> AgentResult<String> {
    let name = typed.map(str::trim).filter(|t| !t.is_empty()).unwrap_or(suggested).to_owned();
    if table.find(&name).is_some() {
        return Err(bad(format!("there is already a column named “{name}”")));
    }
    Ok(name)
}

/// The formula of the desktop's New rank column dialog.
fn rank_formula(column: &str, rule: TieRule, by: Option<&str>) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    match by {
        Some(by) => format!("rank_ties({}, {}, {})", quote(column), quote(rule.key()), quote(by)),
        None => format!("rank_ties({}, {})", quote(column), quote(rule.key())),
    }
}

/// Take `step` on `session`: returns the id of the changed or new table,
/// whether it is new, and what to tell the person.
fn take(session: &mut Session, id: &str, label: &str, step: Step) -> AgentResult<(String, bool, String)> {
    let label = label.to_lowercase();
    match step {
        Step::Edit { edits, message } => {
            editing::call_tool(session, "edit_data", &json!({ "table": id, "edits": edits }), &label)?;
            Ok((id.to_owned(), false, message))
        }
        Step::New { operation, settings, others } => {
            let before: Vec<String> = session.documents().iter().map(|d| table_id(d.key)).collect();
            let args = json!({ "table": id, "operation": operation, "settings": settings, "others": others });
            editing::call_tool(session, "make_table", &args, &label)?;
            let new = session
                .documents()
                .iter()
                .map(|d| table_id(d.key))
                .find(|k| !before.contains(k))
                .ok_or_else(|| AgentError::Failed("the operation made no table".into()))?;
            let sources: Vec<String> = std::iter::once(id.to_owned()).chain(others).collect();
            remember_lineage(session, &new, Some(&sources));
            let d = session.document(&new).ok_or_else(|| AgentError::Failed("the new table closed".into()))?;
            let message = format!(
                "New table “{}”: {} × {}.",
                d.project.table.name(),
                count(d.project.table.n_rows(), "row", "rows"),
                count(d.project.table.n_cols(), "column", "columns")
            );
            Ok((new, true, message))
        }
    }
}

fn others(args: &Value) -> Vec<String> {
    string_list(args.get("others").unwrap_or(&Value::Null))
}

fn run_data(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let operation = text(args, "operation")?;
    let step = step(session, &id, operation, args.get("values").unwrap_or(&Value::Null), &others(args))?;
    let (changed, created, message) = take(session, &id, find_form(operation)?.title, step)?;
    let d = session.document(&changed).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    Ok(json!({ "table": super::table_json(session, d), "created": created, "message": message }))
}

/// The result of `run_data` without keeping it: the first rows of the new
/// or changed table, as the desktop dialogs' Preview shows them.
fn preview(session: &Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    // Only the tables the operation reads, without the undo histories.
    let mut copy = session.scratch(std::iter::once(&id).chain(&others(args)));
    let operation = text(args, "operation")?;
    let step = step(&copy, &id, operation, args.get("values").unwrap_or(&Value::Null), &others(args))?;
    let (changed, _, message) = take(&mut copy, &id, find_form(operation)?.title, step)?;
    let d = copy.document(&changed).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let t = &d.project.table;
    let shown = t.n_rows().min(20);
    let rows: Vec<Vec<String>> = (0..shown).map(|r| t.columns().iter().map(|c| c.cell_text(r)).collect()).collect();
    Ok(json!({
        "columns": t.columns().iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
        "rows": rows,
        "total_rows": t.n_rows(),
        "message": message,
    }))
}

// ---------------------------------------------------------------- recode and names

fn distinct_values(session: &Session, args: &Value) -> AgentResult<Value> {
    let d = doc(session, args)?;
    let j = column_index(&d.project.table, text(args, "column")?)?;
    let values = app_model::recode::distinct_values(&d.project.table, j).map_err(failed)?;
    Ok(json!({ "values": values.iter().map(|v| json!({ "text": v.text, "count": v.count })).collect::<Vec<_>>() }))
}

/// Recode a column as the desktop's Recode dialog does: each listed old
/// value (cell text) takes its new text; values given the same text merge,
/// blank makes them missing. In place, or into a new column `to`.
fn recode(session: &mut Session, args: &Value) -> AgentResult<Value> {
    use app_model::recode::{RecodeTarget, recode_edit};
    let id = text(args, "table")?.to_owned();
    let d = doc(session, args)?;
    let table = &d.project.table;
    let j = column_index(table, text(args, "column")?)?;
    let map: std::collections::HashMap<String, String> = args
        .get("map")
        .and_then(Value::as_object)
        .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))).collect())
        .unwrap_or_default();
    let target = match args.get("to").and_then(Value::as_str).map(str::trim) {
        Some(name) if !name.is_empty() => RecodeTarget::NewColumn(name.to_owned()),
        _ => RecodeTarget::InPlace,
    };
    let (edit, changed) = recode_edit(table, j, &map, &target).map_err(failed)?;
    let name = table.column(j).map(|c| c.name.clone()).unwrap_or_default();
    editing::apply_edit(session, &id, edit)?;
    let message = match target {
        RecodeTarget::InPlace => format!("Recoded {} of “{name}”.", count(changed, "value", "values")),
        RecodeTarget::NewColumn(to) => {
            format!("Added “{to}”, “{name}” recoded ({} changed).", count(changed, "value", "values"))
        }
    };
    let d = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    Ok(json!({ "table": super::table_json(session, d), "message": message }))
}

fn use_row_as_names(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let row = args.get("row").and_then(Value::as_u64).ok_or_else(|| bad("`row` is missing"))?;
    let row = usize::try_from(row).map_err(|_| bad("no such row"))?;
    let edit = app_model::open_data::use_row_as_names_edit(&doc(session, args)?.project.table, row).map_err(failed)?;
    editing::apply_edit(session, &id, edit)?;
    let d = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    Ok(json!({ "table": super::table_json(session, d), "message": format!("Row {} now names the columns.", row + 1) }))
}

// ---------------------------------------------------------------- row states

fn rows_mut<'a>(session: &'a mut Session, args: &Value) -> AgentResult<(&'a DataTable, &'a mut RowStateManager)> {
    let id = text(args, "table")?;
    let d = session.document_mut(id).ok_or_else(|| bad(format!("no open table is {id:?}")))?;
    Ok((&d.project.table, &mut d.project.rows))
}

fn selection_mode(args: &Value) -> AgentResult<SelectionMode> {
    Ok(match args.get("mode").and_then(Value::as_str).unwrap_or("replace") {
        "replace" => SelectionMode::Replace,
        "extend" => SelectionMode::Extend,
        "subtract" => SelectionMode::Subtract,
        "toggle" => SelectionMode::Toggle,
        other => return Err(bad(format!("unknown selection mode {other:?}"))),
    })
}

/// The rows meeting every condition (`conditions`, as Subset and sample
/// takes them) or where `formula` is true.
fn matching_rows(table: &DataTable, args: &Value) -> AgentResult<Vec<usize>> {
    if let Some(formula) = args.get("formula").and_then(Value::as_str).map(str::trim).filter(|f| !f.is_empty()) {
        let eval = app_model::formula::evaluate(table, None, formula, 0..table.n_rows())
            .map_err(|e| bad(format!("the formula does not work: {e}")))?;
        return Ok(eval
            .values
            .iter()
            .enumerate()
            .filter(|(_, v)| matches!(v, app_model::formula::FormulaValue::Number(x) if *x != 0.0 && !x.is_nan()))
            .map(|(i, _)| i)
            .collect());
    }
    let mut keep: Vec<bool> = vec![true; table.n_rows()];
    let conditions = args.get("conditions").and_then(Value::as_array).filter(|c| !c.is_empty());
    let Some(conditions) = conditions else { return Err(bad("add a condition")) };
    for c in conditions {
        let c = condition(table, c)?;
        let col = table
            .column(column_index(table, c["column"].as_str().unwrap_or_default())?)
            .ok_or_else(|| bad("no such column"))?;
        if let Some(levels) = c.get("levels").and_then(Value::as_array) {
            let levels: Vec<&str> = levels.iter().filter_map(Value::as_str).collect();
            for (r, k) in keep.iter_mut().enumerate() {
                *k &= levels.contains(&col.cell_text(r).as_str());
            }
        } else {
            let (lo, hi) = (c["min"].as_f64().unwrap_or(f64::NAN), c["max"].as_f64().unwrap_or(f64::NAN));
            let numbers = col.as_numeric().unwrap_or(&[]);
            for (r, k) in keep.iter_mut().enumerate() {
                *k &= numbers.get(r).is_some_and(|&x| x >= lo && x <= hi);
            }
        }
    }
    Ok(keep.iter().enumerate().filter(|(_, k)| **k).map(|(r, _)| r).collect())
}

/// The Row states menu's commands that plots' menus leave out:
/// `select_all`, `include_selected`, `select_excluded`, `show_selected`,
/// `color_by` (`column`), `clear_styles`, and `select_where`
/// (`conditions` or `formula`, by `mode`).
fn row_action(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let action = text(args, "action")?.to_owned();
    let mode = selection_mode(args)?;
    let (table, rows) = rows_mut(session, args)?;
    let n = rows.len();
    let mut reports_changed = false;
    match action.as_str() {
        "select_all" => {
            rows.select(0..n, SelectionMode::Replace);
        }
        "include_selected" => reports_changed = rows.set_excluded(rows.selected_rows(), false),
        "select_excluded" => {
            let excluded: Vec<usize> = (0..n).filter(|&r| rows.is_excluded(r)).collect();
            rows.select(excluded, SelectionMode::Replace);
        }
        "show_selected" => {
            rows.set_hidden(rows.selected_rows(), false);
        }
        "color_by" => {
            app_model::action::color_by_column(table, rows, text(args, "column")?).map_err(failed)?;
        }
        "clear_styles" => {
            rows.clear_row_styles();
        }
        "select_where" => {
            let picked = matching_rows(table, args)?;
            rows.select(picked, mode);
        }
        other => return Err(bad(format!("unknown row action {other:?}"))),
    }
    let mut out = super::rows::states_json(rows);
    out["reports_changed"] = json!(reports_changed);
    Ok(out)
}

/// Each row's colour and marker, the column they came from, and the key
/// (each level's colour and marker, or a ramp's ends).
fn row_styles(session: &Session, args: &Value) -> AgentResult<Value> {
    let d = doc(session, args)?;
    let rows = &d.project.rows;
    let hex = |c: stat_data::RowColor| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b);
    let colors: Vec<Value> = (0..rows.len()).map(|r| rows.color(r).map_or(Value::Null, |c| json!(hex(c)))).collect();
    let markers: Vec<Value> = (0..rows.len()).map(|r| rows.marker(r).map_or(Value::Null, |m| json!(m.key()))).collect();
    let key = rows.style_column().and_then(|c| stat_viz::RowStyleScheme::of(&d.project.table, c)).map(|s| match s {
        stat_viz::RowStyleScheme::Levels { levels, .. } => json!({
            "levels": levels.iter().map(|(name, c, m)| json!({ "name": name, "color": hex(*c), "marker": m.key() })).collect::<Vec<_>>()
        }),
        stat_viz::RowStyleScheme::Ramp { min, max, .. } => {
            let ends: Vec<String> =
                [0.0, 0.5, 1.0].iter().map(|&t| hex(stat_viz::row_styles::row_color(stat_viz::palette::ramp(t)))).collect();
            json!({ "min": min, "max": max, "colors": ends })
        }
    });
    Ok(json!({ "column": rows.style_column(), "colors": colors, "markers": markers, "key": key }))
}

// ---------------------------------------------------------------- subsets

fn subsets_json(rows: &RowStateManager) -> Value {
    let list: Vec<Value> = rows
        .subset_names()
        .iter()
        .enumerate()
        .map(|(i, name)| json!({ "name": name, "rows": rows.subset_rows(i).len() }))
        .collect();
    json!({ "subsets": list, "active": rows.active_subset() })
}

/// Row subsets as the Row subsets menu keeps them: `save` the selection as
/// `name`, `use` subset `subset` (null: all rows), `select` the active
/// subset's rows, `replace` its rows with the selection, `rename` it to
/// `name`, or `delete` it.
fn subset_action(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let action = text(args, "action")?.to_owned();
    let name = args.get("name").and_then(Value::as_str).map(str::trim).unwrap_or_default().to_owned();
    let subset = args.get("subset").and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok());
    let (_, rows) = rows_mut(session, args)?;
    let before = rows.exclusion_revision();
    let active = rows.active_subset();
    let need_active = || active.ok_or_else(|| bad("choose a subset first"));
    let check_name = |rows: &RowStateManager, except: Option<usize>| -> AgentResult<()> {
        if name.is_empty() {
            return Err(bad("give the subset a name"));
        }
        if rows.subset_names().iter().enumerate().any(|(i, n)| Some(i) != except && *n == name) {
            return Err(bad(format!("a subset is already called “{name}”")));
        }
        Ok(())
    };
    match action.as_str() {
        "save" => {
            check_name(rows, None)?;
            if rows.selected_rows().is_empty() {
                return Err(bad("select the rows to save first"));
            }
            rows.save_subset(&name, rows.selected_rows())
                .ok_or_else(|| bad(format!("a table can keep at most {} subsets", stat_data::MAX_SUBSETS)))?;
        }
        "use" => {
            rows.set_active_subset(subset);
        }
        "select" => {
            let i = need_active()?;
            rows.select(rows.subset_rows(i), SelectionMode::Replace);
        }
        "replace" => {
            let i = need_active()?;
            if rows.selected_rows().is_empty() {
                return Err(bad("select the rows first"));
            }
            let current = rows.subset_names()[i].clone();
            rows.save_subset(&current, rows.selected_rows());
        }
        "rename" => {
            let i = need_active()?;
            check_name(rows, Some(i))?;
            rows.rename_subset(i, &name);
        }
        "delete" => {
            let i = need_active()?;
            rows.remove_subset(i);
        }
        other => return Err(bad(format!("unknown subset action {other:?}"))),
    }
    let mut out = subsets_json(rows);
    let states = super::rows::states_json(rows);
    if let (Some(o), Value::Object(s)) = (out.as_object_mut(), states) {
        o.extend(s);
    }
    out["reports_changed"] = json!(rows.exclusion_revision() != before);
    Ok(out)
}

// ---------------------------------------------------------------- derived tables

/// The sources of a derived table among the open tables: for each name in
/// its origin, the open table of that name (the primary source first).
fn source_ids(session: &Session, origin: &TableOrigin, except: &str) -> Vec<Option<String>> {
    origin
        .sources
        .iter()
        .map(|name| {
            session
                .documents()
                .iter()
                .map(|d| (table_id(d.key), d))
                .find(|(k, d)| k != except && d.project.table.name() == name)
                .map(|(k, _)| k)
        })
        .collect()
}

fn fingerprint(session: &Session, origin: &TableOrigin, id: &str, primary: bool) -> Option<DataFingerprint> {
    let d = session.document(id)?;
    let source = Source { table: &d.project.table, rows: &d.project.rows };
    Some(DataFingerprint::of_source(&origin.operation, source, primary))
}

/// Note how table `id` was made, with its sources' fingerprints now (for a
/// table just made, or a derived table just opened whose sources' data the
/// file does not hold as they were).
///
/// `sources` names the open tables the operation read (primary first);
/// without it they are found by name.
pub(crate) fn remember_lineage(session: &mut Session, id: &str, sources: Option<&[String]>) {
    let Some(origin) = session.document(id).and_then(|d| d.project.origin.clone()) else { return };
    let ids = match sources {
        Some(s) => s.iter().cloned().map(Some).collect(),
        None => source_ids(session, &origin, id),
    };
    let sources: Vec<Option<SourceSnapshot>> = ids
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let s = s?;
            Some(SourceSnapshot { fingerprint: fingerprint(session, &origin, &s, i == 0)?, table: TableId(s) })
        })
        .collect();
    session.phone_lineage.insert(id.to_owned(), TableLineage { origin, sources });
}

/// Keep the lineage of the tables of a project just opened: `opened[i]` is
/// the session id of `file.tables[i]`. Sources link to the open tables, and
/// the fingerprints the file recorded are kept, so a source changed on a
/// desktop since is noticed.
pub(crate) fn opened_project(session: &mut Session, file: &app_model::project::ProjectFile, opened: &[String]) {
    let by_file: BTreeMap<&str, &str> =
        file.tables.iter().zip(opened).map(|(t, id)| (t.id.0.as_str(), id.as_str())).collect();
    for (t, id) in file.tables.iter().zip(opened) {
        let Some(lineage) = &t.lineage else { continue };
        let sources = lineage
            .sources
            .iter()
            .map(|s| {
                let s = s.as_ref()?;
                Some(SourceSnapshot {
                    table: TableId((*by_file.get(s.table.0.as_str())?).to_owned()),
                    fingerprint: s.fingerprint,
                })
            })
            .collect();
        session.phone_lineage.insert(id.clone(), TableLineage { origin: lineage.origin.clone(), sources });
    }
}

/// The lineage of table `id` for a project file: its sources named by the
/// ids `file_ids` gives the session's tables (a source not being saved is
/// left unlinked).
#[must_use]
#[allow(dead_code, reason = "for saving projects (File ▸ Save on the phone)")]
pub(crate) fn lineage_for_file(
    session: &Session,
    id: &str,
    file_ids: &BTreeMap<String, TableId>,
) -> Option<TableLineage> {
    let l = session.phone_lineage.get(id)?;
    let sources = l
        .sources
        .iter()
        .map(|s| {
            let s = s.as_ref()?;
            Some(SourceSnapshot { table: file_ids.get(&s.table.0)?.clone(), fingerprint: s.fingerprint })
        })
        .collect();
    Some(TableLineage { origin: l.origin.clone(), sources })
}

/// The names of the sources of `id` whose data changed since it was made.
fn stale_sources(session: &Session, id: &str) -> Vec<String> {
    let Some(l) = session.phone_lineage.get(id) else { return Vec::new() };
    l.sources
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let s = s.as_ref()?;
            let now = fingerprint(session, &l.origin, &s.table.0, i == 0)?;
            (now != s.fingerprint).then(|| session.document(&s.table.0).map(|d| d.project.table.name().to_owned()))?
        })
        .collect()
}

fn lineage(session: &Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?;
    let d = doc(session, args)?;
    let Some(origin) = &d.project.origin else { return Ok(json!({ "derived": false })) };
    let linked = session.phone_lineage.get(id);
    let sources: Vec<Value> = origin
        .sources
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let open = linked
                .and_then(|l| l.sources.get(i).cloned().flatten())
                .is_some_and(|s| session.document(&s.table.0).is_some());
            json!({ "name": name, "open": open })
        })
        .collect();
    Ok(json!({
        "derived": true,
        "description": origin.describe(),
        "sources": sources,
        "stale": stale_sources(session, id),
    }))
}

/// Make derived table `table` again from its sources' current data, into
/// the same table as one undoable edit (as the desktop's Update): rows are
/// replaced, columns refilled, and rows from one source row keep its
/// exclusion, hiding and colour.
fn update_table(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let id = text(args, "table")?.to_owned();
    let lineage =
        session.phone_lineage.get(&id).cloned().ok_or_else(|| bad("this table was not made by a Data operation"))?;
    let ids: Vec<String> = lineage
        .sources
        .iter()
        .zip(&lineage.origin.sources)
        .map(|(s, name)| {
            s.as_ref()
                .map(|s| s.table.0.clone())
                .filter(|k| session.document(k).is_some())
                .ok_or_else(|| bad(format!("the source table “{name}” is not open")))
        })
        .collect::<AgentResult<_>>()?;
    let (fresh, in_use) = {
        let sources: Vec<Source<'_>> = ids
            .iter()
            .filter_map(|k| session.document(k))
            .map(|d| Source { table: &d.project.table, rows: &d.project.rows })
            .collect();
        let (primary, rest) = sources.split_first().ok_or_else(|| bad("the operation records no source table"))?;
        let d = doc(session, args)?;
        let fresh = lineage.origin.operation.run(*primary, rest, d.project.table.name()).map_err(failed)?;
        let table = &d.project.table;
        let in_use: Vec<usize> = (0..table.n_cols())
            .filter(|&j| {
                d.project.reports.iter().any(|r| {
                    r.columns().contains(&j)
                        || table.column(j).is_some_and(|c| r.column_names().contains(&c.name.as_str()))
                })
            })
            .collect();
        (fresh, in_use)
    };
    let edit =
        app_model::table_ops::update_edit(&doc(session, args)?.project.table, &fresh.table, &in_use).map_err(failed)?;
    editing::apply_edit(session, &id, edit)?;
    if let Some(d) = session.document_mut(&id) {
        let rows = &mut d.project.rows;
        if fresh.rows.len() == rows.len() {
            for r in 0..rows.len() {
                let state = fresh.rows.state(r);
                rows.set_excluded([r], state.excluded);
                rows.set_hidden([r], state.hidden);
                rows.set_color([r], state.color);
            }
        }
    }
    remember_lineage(session, &id, Some(&ids));
    let d = session.document(&id).ok_or_else(|| AgentError::Failed("the table closed".into()))?;
    let message = format!("Updated “{}”.", d.project.table.name());
    Ok(json!({ "table": super::table_json(session, d), "message": message }))
}

mod prefill;

#[cfg(test)]
mod tests;

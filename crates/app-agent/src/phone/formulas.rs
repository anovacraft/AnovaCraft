//! Formula columns on the iPhone: the function library the editor browses,
//! and a live check and preview of a formula with its typeset form. Setting
//! a formula is the editing command `set_formula` ([`super::editing`]).
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `formula_functions` | | `functions` (`category`, `template`, `help`) |
//! | `formula_preview` | `table`, `formula`, `column` (the column given the formula; absent for a new one), `rows` (default 10) | `error` (`message`, `line`, `column`) or `columns` (the columns it reads, first four), `rows` (`row`, `cells`, `value`, `failure`); `math` (the typeset form as a tree, or null) |

use app_model::formula::{self, FormulaValue};
use serde_json::{Value, json};
use stat_viz::math_text::{MathNode, MathText};

use super::{bad, text};
use crate::{AgentResult, Session};

/// `formula_functions`.
pub(super) fn functions() -> Value {
    let list: Vec<Value> = formula::FUNCTIONS
        .iter()
        .map(|f| json!({ "category": f.category, "template": f.template, "help": f.help }))
        .collect();
    json!({ "functions": list })
}

/// `formula_preview`.
pub(super) fn preview(session: &Session, args: &Value) -> AgentResult<Value> {
    let doc = super::document(session, args)?;
    let table = &doc.project.table;
    let source = text(args, "formula")?;
    let target = match args.get("column").and_then(Value::as_str) {
        Some(name) => Some(table.find(name).ok_or_else(|| bad(format!("there is no column {name:?}")))?),
        None => None,
    };
    let count = args.get("rows").and_then(Value::as_u64).map_or(10, |n| usize::try_from(n).unwrap_or(10)).clamp(1, 50);
    let math = formula_typeset(source);
    if source.trim().is_empty() {
        return Ok(json!({ "error": null, "columns": [], "rows": [], "math": null }));
    }
    let checked = formula::check(table, target, source)
        .and_then(|()| formula::evaluate(table, target, source, 0..count.min(table.n_rows())));
    let eval = match checked {
        Ok(e) => e,
        Err(e) => {
            let (line, column) = e.position.map_or((None, None), |(l, c)| (Some(l), Some(c)));
            return Ok(json!({ "error": { "message": e.message, "line": line, "column": column }, "math": math }));
        }
    };
    let used: Vec<usize> = formula::references(table, source).into_iter().take(4).collect();
    let rows: Vec<Value> = eval
        .values
        .iter()
        .enumerate()
        .map(|(r, v)| {
            let failure = eval.failures.iter().find(|(k, _)| *k == r).map(|(_, m)| m.clone());
            let value = match v {
                FormulaValue::Number(x) if x.is_finite() => app_model::format::format_number(*x, 7),
                other => other.text(),
            };
            json!({
                "row": r + 1,
                "cells": used.iter().map(|&j| table.columns()[j].cell_text(r)).collect::<Vec<_>>(),
                "value": value,
                "failure": failure,
            })
        })
        .collect();
    let columns: Vec<&str> = used.iter().map(|&j| table.columns()[j].name.as_str()).collect();
    Ok(json!({ "error": null, "columns": columns, "rows": rows, "math": math }))
}

/// The typeset form: a list of pieces, each `{"text"}`, `{"sub": [...]}`,
/// `{"sup": [...]}`, `{"frac": [[...], [...]]}` or `{"root": [...]}`.
fn formula_typeset(source: &str) -> Value {
    let Some(markup) = app_model::formula_typeset::typeset(source) else { return Value::Null };
    nodes(&MathText::parse(&markup).nodes)
}

fn nodes(list: &[MathNode]) -> Value {
    Value::Array(
        list.iter()
            .map(|n| match n {
                MathNode::Text(t) => json!({ "text": t }),
                MathNode::Sub(c) => json!({ "sub": nodes(c) }),
                MathNode::Sup(c) => json!({ "sup": nodes(c) }),
                MathNode::Frac(a, b) => json!({ "frac": [nodes(a), nodes(b)] }),
                MathNode::Root(c) => json!({ "root": nodes(c) }),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::call;
    use crate::{Policy, Session};

    const LONGLEY: &str = "Longley economy (NIST) — multiple regression, PCA, lasso";

    fn open(session: &mut Session) -> String {
        let opened = call(session, "open_sample", &json!({ "name": LONGLEY })).unwrap();
        opened["tables"][0]["id"].as_str().unwrap().to_owned()
    }

    #[test]
    fn functions_are_listed_by_category() {
        let list = call(&mut Session::new(Policy::default()), "formula_functions", &json!({})).unwrap();
        let functions = list["functions"].as_array().unwrap();
        assert!(functions.len() > 50);
        assert!(functions.iter().any(|f| f["template"] == "sqrt(x)" && f["category"] == "Mathematics"));
    }

    #[test]
    fn preview_shows_values_errors_and_math() {
        let mut session = Session::new(Policy::default());
        let t = open(&mut session);
        let columns = call(&mut session, "table", &json!({ "table": t })).unwrap()["columns"].clone();
        let first = columns[0]["name"].as_str().unwrap().to_owned();
        let quoted = app_model::formula::column_reference(&first);
        let p =
            call(&mut session, "formula_preview", &json!({ "table": t, "formula": format!("{quoted} / 2") })).unwrap();
        assert!(p["error"].is_null(), "{p}");
        assert_eq!(p["rows"].as_array().unwrap().len(), 10);
        assert_eq!(p["columns"][0], first.as_str());
        assert!(p["math"][0].get("frac").is_some() || p["math"].to_string().contains("frac"), "{p}");

        let bad = call(&mut session, "formula_preview", &json!({ "table": t, "formula": "sqrt(" })).unwrap();
        assert!(bad["error"]["message"].as_str().is_some(), "{bad}");

        let set = call(
            &mut session,
            "set_formula",
            &json!({ "table": t, "name": "Half", "formula": format!("{quoted} / 2") }),
        )
        .unwrap();
        assert!(set["column"].is_u64(), "{set}");
        let doc = &session.documents()[0].project.table;
        let j = doc.find("Half").unwrap();
        assert!(doc.columns()[j].formula.is_some());
    }
}

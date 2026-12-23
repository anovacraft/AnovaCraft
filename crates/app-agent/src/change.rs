//! Tools that change tables or open new ones. Each runs a short Rhai script
//! on copies of the open tables, so its changes come back as the
//! [`DocumentChange`]s a Script window run produces, and are merged and
//! undone the same way.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;

use app_model::script_text::{compact, string};
use serde_json::{Value, json};
use stat_script::{DocumentChange, RunOptions, run_in_workspace};

use crate::read::{count, markdown_cut, required, resolve, strings, text, to_value};
use crate::{AgentError, AgentResult, Context, Outcome, analyses, paths, table_id};

/// Marks the line a tool script prints its result on.
const RESULT: &str = "@@ANOVACRAFT-AGENT-RESULT@@";

/// What a tool script did.
#[derive(Debug)]
pub(crate) struct ScriptRun {
    /// The value it passed to `out(…)`, or null.
    pub value: Value,
    /// Its changes to the open tables.
    pub changes: Vec<DocumentChange>,
}

/// Run `body` with the open tables, `a` bound to `args`. The body reports
/// its result with `out(value)`.
///
/// # Errors
/// The script failed (the message is the script's error, which names what
/// was wrong, such as a missing column).
pub(crate) fn run(context: &Context<'_>, body: &str, args: &Value) -> AgentResult<ScriptRun> {
    let source = format!(
        "fn out(v) {{ print({} + to_json(v)); }}\nfn meets(row, conds) {{\n    for c in conds {{\n        let v = row[c.column];\n        if c.levels != () {{\n            if !c.levels.some(|l| l == v || l.to_string() == v.to_string()) {{ return false; }}\n        }}\n        if c.min != () && (v == () || v < c.min) {{ return false; }}\n        if c.max != () && (v == () || v > c.max) {{ return false; }}\n    }}\n    true\n}}\nlet a = parse_json(args[0]);\n{body}\n",
        string(RESULT)
    );
    let lines = Rc::new(RefCell::new(Vec::<String>::new()));
    let sink = Rc::clone(&lines);
    let options = RunOptions { args: vec![args.to_string()], ..RunOptions::default() };
    let workspace = context.workspace.clone();
    let run = run_in_workspace(&source, &options, workspace, move |line| sink.borrow_mut().push(line.to_owned()));
    if let Err(e) = run.result {
        return Err(AgentError::Failed(clean(&e.message)));
    }
    let value = lines
        .take()
        .iter()
        .rev()
        .find_map(|line| line.strip_prefix(RESULT))
        .and_then(|json| serde_json::from_str(json).ok())
        .unwrap_or(Value::Null);
    Ok(ScriptRun { value, changes: run.changes })
}

/// A script error message without the engine's wrapping.
fn clean(message: &str) -> String {
    let m = message.trim();
    let m = m.strip_prefix("Runtime error: ").unwrap_or(m);
    m.split(" (line ").next().unwrap_or(m).trim().to_owned()
}

/// A JSON value as a Rhai literal, for recorded scripts.
pub(crate) fn literal(v: &Value) -> String {
    stat_data::parse_json(&v.to_string()).map_or_else(|_| "()".to_owned(), |j| compact(&j))
}

/// The Rhai expression for an open table in recorded scripts.
fn table_expr(name: &str) -> String {
    format!("table({})", string(name))
}

/// The position of the resolved table among the open tables.
fn position(context: &Context<'_>, key: u64) -> usize {
    context.workspace.documents.iter().position(|d| d.key == key).unwrap_or(0)
}

fn changed(text: String, data: Value, run: ScriptRun, script: String) -> Outcome {
    Outcome { text, data, images: Vec::new(), changes: run.changes, script }
}

pub(crate) fn open_sample(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let name = required(args, "name")?;
    let run = run(
        context,
        "let t = open_sample(a.name);\nt.show();\nout(#{ name: t.name, rows: t.rows(), reports: t.reports().len() });",
        args,
    )?;
    let script = format!("open_sample({}).show();", string(name));
    let text = format!(
        "Opened the sample {:?} ({} rows, {} starting report(s)).",
        run.value["name"].as_str().unwrap_or(name),
        run.value["rows"],
        run.value["reports"]
    );
    let data = run.value.clone();
    Ok(changed(text, data, run, script))
}

pub(crate) fn open_file(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let path = paths::allowed(context.policy, required(args, "path")?)?;
    if !path.is_file() {
        return Err(AgentError::InvalidArguments(format!("there is no file {}", path.display())));
    }
    let request = json!({ "path": path.display().to_string(), "sheet": args.get("sheet") });
    let run = run(
        context,
        "let t = if a.sheet != () { open_table(a.path, a.sheet) } else { open_table(a.path) };\nt.show();\nout(#{ name: t.name, rows: t.rows(), columns: t.columns() });",
        &request,
    )?;
    let script = match text(args, "sheet") {
        Some(sheet) => format!("open_table({}, {}).show();", string(&path.display().to_string()), string(sheet)),
        None => format!("open_table({}).show();", string(&path.display().to_string())),
    };
    let text = format!(
        "Opened {} as {:?}: {} rows, columns {}.",
        path.display(),
        run.value["name"].as_str().unwrap_or_default(),
        run.value["rows"],
        run.value["columns"]
    );
    let data = run.value.clone();
    Ok(changed(text, data, run, script))
}

pub(crate) fn import_text(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let name = required(args, "name")?;
    let body = required(args, "text")?;
    let first = body.lines().next().unwrap_or_default();
    let ext = if first.contains('\t') { "tsv" } else { "csv" };
    let file = paths::temporary(ext);
    std::fs::write(&file, body).map_err(|e| AgentError::Failed(format!("could not stage the text: {e}")))?;
    let request = json!({ "path": file.display().to_string(), "name": name });
    let result = run(
        context,
        "let t = open_table(a.path);\nt.rename_table(a.name);\nt.show();\nout(#{ name: t.name, rows: t.rows(), columns: t.columns() });",
        &request,
    );
    let _ = std::fs::remove_file(&file);
    let run = result?;
    let script = format!("// {} was made from text the agent supplied.", string(name));
    let text = format!("Made the table {name:?}: {} rows, columns {}.", run.value["rows"], run.value["columns"]);
    let data = run.value.clone();
    Ok(changed(text, data, run, script))
}

pub(crate) fn summarize_columns(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let columns = strings(args, "columns")?.unwrap_or_default();
    if columns.is_empty() {
        return Err(AgentError::InvalidArguments("`columns` must name at least one column".into()));
    }
    let by = strings(args, "by")?.unwrap_or_default();
    let request = json!({ "columns": columns, "by": by });
    let body = format!(
        "let t = open_tables()[{}];\nlet s = t.summarize(#{{ groups: a.by, columns: a.columns, statistics: [\"n\", \"missing\", \"mean\", \"sd\", \"min\", #{{ quantile: 0.25 }}, \"median\", #{{ quantile: 0.75 }}, \"max\"] }});\nlet rows = [];\nfor i in 0..s.rows() {{ rows.push(s.row(i)); }}\nout(#{{ columns: s.columns(), rows: rows }});",
        position(context, doc.key)
    );
    let run = run(context, &body, &request)?;
    let headers: Vec<String> = run.value["columns"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let mut text = format!(
        "Summary of {:?} (excluded rows left out).\n\n| {} |\n|{}\n",
        doc.project.table.name(),
        headers.join(" | "),
        "---|".repeat(headers.len())
    );
    if let Some(rows) = run.value["rows"].as_array() {
        for row in rows {
            let cells: Vec<String> = headers
                .iter()
                .map(|h| match &row[h] {
                    Value::Null => String::new(),
                    Value::String(s) => s.clone(),
                    Value::Number(x) => x.as_f64().map_or_else(String::new, |x| sig(x).to_string()),
                    other => other.to_string(),
                })
                .collect();
            let _ = writeln!(text, "| {} |", cells.join(" | "));
        }
    }
    Ok(Outcome::read(text, run.value))
}

/// `x` to about 6 significant digits for display.
fn sig(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return format!("{x}");
    }
    let digits = 6 - 1 - x.abs().log10().floor() as i32;
    if (0..=12).contains(&digits) {
        let s = format!("{x:.*}", digits as usize);
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s }
    } else {
        format!("{x:.5e}")
    }
}

pub(crate) fn run_analysis(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let kind = required(args, "analysis")?;
    let info = analyses::find(kind).ok_or_else(|| {
        AgentError::InvalidArguments(format!("there is no analysis {kind:?}; list_analyses lists them"))
    })?;
    let mut settings = match args.get("settings") {
        Some(Value::Object(m)) => m.clone(),
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(_) => return Err(AgentError::InvalidArguments("`settings` must be an object".into())),
    };
    settings.remove("analysis");
    let request = json!({ "analysis": info.kind, "settings": settings });
    let body = format!(
        "let t = open_tables()[{}];\nlet r = t.analyze(a.analysis, a.settings);\nout(#{{ title: r.title, sections: r.sections(), text: r.text(), settings: r.request() }});",
        position(context, doc.key)
    );
    let run = run(context, &body, &request).map_err(|e| match e {
        AgentError::Failed(m) => AgentError::Failed(format!(
            "{m}. Check the settings with describe_analysis(\"{}\") and the columns with describe_table.",
            info.kind
        )),
        other => other,
    })?;
    let mut full = run.value.get("settings").cloned().unwrap_or_default();
    if let Value::Object(m) = &mut full {
        m.insert("analysis".into(), json!(info.kind));
    }
    let script = format!("{}.analyze({});", table_expr(doc.project.table.name()), literal(&full));
    let report_md = run.value["text"].as_str().unwrap_or_default();
    let (md, cut) = markdown_cut(report_md, 20_000);
    let text = format!(
        "Ran {} on {:?}; it is now report 0 of table `{}`.\n\n{md}",
        info.kind,
        doc.project.table.name(),
        table_id(doc.key)
    );
    let data = json!({
        "table": table_id(doc.key),
        "report": 0,
        "title": run.value["title"],
        "analysis": info.kind,
        "settings": run.value["settings"],
        "sections": run.value["sections"],
        "markdown_cut": cut,
    });
    Ok(changed(text, data, run, script))
}

/// The settings of report `i` of the resolved table, as JSON with its
/// analysis kind.
fn report_settings(doc: &stat_script::OpenDocument, i: usize) -> AgentResult<Value> {
    let n = doc.project.reports.len();
    let saved = doc.project.reports.get(i).ok_or_else(|| {
        if n == 0 {
            AgentError::InvalidArguments(format!("{:?} has no reports", doc.project.table.name()))
        } else {
            AgentError::InvalidArguments(format!("reports are numbered 0 (newest) to {}; got {i}", n - 1))
        }
    })?;
    Ok(to_value(&app_model::project::report_to_json(saved, &doc.project.table)))
}

pub(crate) fn update_report(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let i = count(args, "report")?.unwrap_or(0);
    let old = report_settings(doc, i)?;
    let Some(Value::Object(mut settings)) = args.get("settings").cloned() else {
        return Err(AgentError::InvalidArguments("`settings` (an object) is required".into()));
    };
    if !settings.contains_key("analysis") {
        settings.insert("analysis".into(), old["analysis"].clone());
    }
    let request = json!({ "settings": settings });
    let body = format!(
        "let t = open_tables()[{}];\nlet r = t.update_report({i}, a.settings);\nout(#{{ title: r.title, sections: r.sections(), text: r.text(), settings: r.request() }});",
        position(context, doc.key)
    );
    let run = run(context, &body, &request)?;
    let script =
        format!("{}.update_report({i}, {});", table_expr(doc.project.table.name()), literal(&Value::Object(settings)));
    let (md, _) = markdown_cut(run.value["text"].as_str().unwrap_or_default(), 20_000);
    let text = format!("Updated report {i} of {:?}.\n\n{md}", doc.project.table.name());
    let data = json!({ "table": table_id(doc.key), "report": i, "title": run.value["title"], "settings": run.value["settings"], "sections": run.value["sections"] });
    Ok(changed(text, data, run, script))
}

pub(crate) fn close_report(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let i = count(args, "report")?.unwrap_or(0);
    report_settings(doc, i)?;
    let body = format!("let t = open_tables()[{}];\nt.close_report({i});", position(context, doc.key));
    let run = run(context, &body, &json!({}))?;
    let script = format!("{}.close_report({i});", table_expr(doc.project.table.name()));
    Ok(changed(
        format!("Closed report {i} of {:?}; later reports moved up one place.", doc.project.table.name()),
        json!({ "table": table_id(doc.key), "closed": i }),
        run,
        script,
    ))
}

pub(crate) fn save_report_columns(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let i = count(args, "report")?.unwrap_or(0);
    let settings = report_settings(doc, i)?;
    let keys = strings(args, "columns")?;
    let at = position(context, doc.key);
    let (body, request) = match &keys {
        None => (
            format!(
                "let t = open_tables()[{at}];\nlet r = t.update_report({i}, a.settings);\nout(#{{ offered: r.saveable_columns() }});"
            ),
            json!({ "settings": settings }),
        ),
        Some(k) if k.iter().any(|k| k == "all") => (
            format!(
                "let t = open_tables()[{at}];\nlet r = t.update_report({i}, a.settings);\nout(#{{ added: r.save_columns() }});"
            ),
            json!({ "settings": settings }),
        ),
        Some(k) => (
            format!(
                "let t = open_tables()[{at}];\nlet r = t.update_report({i}, a.settings);\nout(#{{ added: r.save_columns(a.keys) }});"
            ),
            json!({ "settings": settings, "keys": k }),
        ),
    };
    let run = run(context, &body, &request)?;
    if keys.is_none() {
        let offered = run.value["offered"].clone();
        let list: Vec<String> = offered
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| format!("`{}` ({})", c["key"].as_str().unwrap_or(""), c["name"].as_str().unwrap_or("")))
                    .collect()
            })
            .unwrap_or_default();
        let text = if list.is_empty() {
            "This report offers no columns to save.".to_owned()
        } else {
            format!("Report {i} offers: {}. Call again with `columns`.", list.join(", "))
        };
        return Ok(Outcome::read(text, json!({ "offered": offered })));
    }
    let added = run.value["added"].clone();
    let script = match &keys {
        Some(k) if !k.iter().any(|k| k == "all") => {
            format!("{}.reports()[{i}].save_columns({});", table_expr(doc.project.table.name()), literal(&json!(k)))
        }
        _ => format!("{}.reports()[{i}].save_columns();", table_expr(doc.project.table.name())),
    };
    let text = format!("Added the columns {added} to {:?}.", doc.project.table.name());
    Ok(changed(text, json!({ "table": table_id(doc.key), "added": added }), run, script))
}

/// The Rhai statement for one data edit (`e` bound to it) and its recorded
/// form.
fn edit_statement(e: &Value, t: &str) -> AgentResult<(String, String)> {
    let op = e.get("op").and_then(Value::as_str).unwrap_or_default();
    let field = |k: &str| -> AgentResult<String> {
        e.get(k)
            .filter(|v| !v.is_null())
            .map(literal)
            .ok_or_else(|| AgentError::InvalidArguments(format!("edit {op:?} needs `{k}`")))
    };
    let (run, record) = match op {
        "set_cell" => (
            "t.set_cell(e.row, e.column, e.value);",
            format!("{t}.set_cell({}, {}, {});", field("row")?, field("column")?, field("value")?),
        ),
        "add_column" => {
            if e.get("level").is_some_and(|v| !v.is_null()) {
                (
                    "t.add_column(e.name, e.values, e.level);",
                    format!("{t}.add_column({}, {}, {});", field("name")?, field("values")?, field("level")?),
                )
            } else {
                (
                    "t.add_column(e.name, e.values);",
                    format!("{t}.add_column({}, {});", field("name")?, field("values")?),
                )
            }
        }
        "formula" => (
            "t.set_formula(e.column, e.formula);",
            format!("{t}.set_formula({}, {});", field("column")?, field("formula")?),
        ),
        "rename_column" => {
            ("t.rename_column(e.column, e.to);", format!("{t}.rename_column({}, {});", field("column")?, field("to")?))
        }
        "remove_column" => ("t.remove_column(e.column);", format!("{t}.remove_column({});", field("column")?)),
        "set_level" => {
            ("t.set_level(e.column, e.level);", format!("{t}.set_level({}, {});", field("column")?, field("level")?))
        }
        "set_type" => {
            let mut options = Vec::new();
            for key in ["numbers_are", "offset_minutes", "fraction_digits"] {
                if e.get(key).is_some_and(|v| !v.is_null()) {
                    options.push(format!("{key}: {}", field(key)?));
                }
            }
            (
                "t.set_type(e.column, e[\"type\"], #{ numbers_are: e.numbers_are, offset_minutes: e.offset_minutes, fraction_digits: e.fraction_digits });",
                if options.is_empty() {
                    format!("{t}.set_type({}, {});", field("column")?, field("type")?)
                } else {
                    format!("{t}.set_type({}, {}, #{{ {} }});", field("column")?, field("type")?, options.join(", "))
                },
            )
        }
        "swap_day_month" => ("t.swap_day_month(e.column);", format!("{t}.swap_day_month({});", field("column")?)),
        "clear_formula" => ("t.clear_formula(e.column);", format!("{t}.clear_formula({});", field("column")?)),
        "value_labels" => {
            let labels = e.get("labels").and_then(Value::as_object).ok_or_else(|| {
                AgentError::InvalidArguments("edit \"value_labels\" needs `labels`, an object of value → label".into())
            })?;
            if labels.is_empty() {
                ("t.clear_value_labels(e.column);", format!("{t}.clear_value_labels({});", field("column")?))
            } else {
                (
                    "t.set_value_labels(e.column, e.labels);",
                    format!("{t}.set_value_labels({}, {});", field("column")?, field("labels")?),
                )
            }
        }
        "recode" => {
            field("column")?;
            field("map")?;
            (
                "let vals = t.column(e.column);\nlet outv = [];\nfor v in vals {\n    let k = if v == () { \"\" } else if type_of(v) == \"f64\" && v.fract() == 0.0 { v.to_int().to_string() } else { v.to_string() };\n    outv.push(if e.map.contains(k) { e.map[k] } else { v });\n}\nif e.to == () { t.set_column(e.column, outv); } else { t.add_column(e.to, outv); }",
                format!(
                    "// recode {} with {}{}",
                    field("column")?,
                    field("map")?,
                    e.get("to").and_then(Value::as_str).map(|to| format!(" into {}", string(to))).unwrap_or_default()
                ),
            )
        }
        "add_rows" => ("t.add_rows(e.count);", format!("{t}.add_rows({});", field("count")?)),
        "remove_rows" => ("t.remove_rows(e.rows);", format!("{t}.remove_rows({});", field("rows")?)),
        "sort" => ("t.sort(e.keys);", format!("{t}.sort({});", field("keys")?)),
        "rename_table" => ("t.rename_table(e.to);", format!("{t}.rename_table({});", field("to")?)),
        other => {
            return Err(AgentError::InvalidArguments(format!(
                "unknown edit {other:?}; use set_cell, add_column, formula, clear_formula, rename_column, remove_column, set_level, set_type, swap_day_month, value_labels, recode, add_rows, remove_rows, sort or rename_table"
            )));
        }
    };
    Ok((run.to_owned(), record))
}

pub(crate) fn edit_data(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let edits = args
        .get("edits")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| AgentError::InvalidArguments("`edits` must be a non-empty list".into()))?;
    let t = table_expr(doc.project.table.name());
    let mut body = format!("let t = open_tables()[{}];\n", position(context, doc.key));
    let mut script = String::new();
    for (i, e) in edits.iter().enumerate() {
        let (statement, record) = edit_statement(e, &t)?;
        let _ = writeln!(body, "{{\nlet e = a.edits[{i}];\n{statement}\n}}");
        let _ = writeln!(script, "{record}");
    }
    body.push_str("out(#{ name: t.name, rows: t.rows(), columns: t.columns() });");
    let run = run(context, &body, &json!({ "edits": edits }))?;
    let text = format!(
        "Made {} edit(s) to {:?} (one undoable step). It now has {} rows and the columns {}.",
        edits.len(),
        run.value["name"].as_str().unwrap_or_default(),
        run.value["rows"],
        run.value["columns"]
    );
    let data = run.value.clone();
    Ok(changed(text, data, run, script.trim_end().to_owned()))
}

pub(crate) fn set_row_states(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let action = required(args, "action")?;
    let at = position(context, doc.key);
    let t = table_expr(doc.project.table.name());
    let needs_rows = matches!(action, "select" | "exclude" | "hide" | "color" | "marker" | "save_subset");
    // A condition written as a formula picks the rows where it is true (non-zero).
    let mut picked = args.get("rows").cloned();
    if let Some(formula) = text(args, "formula").map(str::trim).filter(|f| !f.is_empty()) {
        let table = &doc.project.table;
        let eval = app_model::formula::evaluate(table, None, formula, 0..table.n_rows())
            .map_err(|e| AgentError::InvalidArguments(format!("the formula {formula:?} does not work: {e}")))?;
        let rows: Vec<usize> = eval
            .values
            .iter()
            .enumerate()
            .filter(|(_, v)| matches!(v, app_model::formula::FormulaValue::Number(x) if *x != 0.0 && !x.is_nan()))
            .map(|(i, _)| i)
            .collect();
        picked = Some(json!(rows));
    }
    let has_rows = picked.as_ref().is_some_and(|v| !v.is_null());
    let has_where = args.get("where").is_some_and(|v| !v.is_null());
    if needs_rows && !has_rows && !has_where {
        return Err(AgentError::InvalidArguments(format!("{action:?} needs `rows`, `where` or `formula`")));
    }
    let pick = "let rs = if a.rows != () { a.rows } else { let m = []; for i in 0..t.rows() { if meets(t.row(i), a.where) { m.push(i); } } m };\n";
    let statement = match action {
        "select" => format!("{pick}t.select_rows(rs);"),
        "exclude" => format!("{pick}t.exclude_rows(rs);"),
        "hide" => format!("{pick}t.hide_rows(rs);"),
        "color" => {
            required(args, "color")?;
            format!("{pick}t.color_rows(rs, a.color);")
        }
        "marker" => {
            required(args, "marker")?;
            format!("{pick}t.mark_rows(rs, a.marker);")
        }
        "save_subset" => {
            required(args, "name")?;
            format!("{pick}t.save_subset(a.name, rs);")
        }
        "use_subset" => {
            required(args, "name")?;
            "let rs = []; t.use_subset(a.name);".to_owned()
        }
        "use_all_rows" => "let rs = []; t.use_all_rows();".to_owned(),
        "remove_subset" => {
            required(args, "name")?;
            "let rs = []; t.remove_subset(a.name);".to_owned()
        }
        "color_by_column" => {
            required(args, "column")?;
            "let rs = []; t.color_by_column(a.column);".to_owned()
        }
        "clear_colors" => "let rs = []; t.clear_row_colors();".to_owned(),
        "include_all" => "let rs = []; t.include_all();".to_owned(),
        "unhide_all" => "let rs = []; t.unhide_all();".to_owned(),
        "clear_selection" => "let rs = []; t.clear_selection();".to_owned(),
        other => return Err(AgentError::InvalidArguments(format!("unknown action {other:?}"))),
    };
    let body = format!(
        "let t = open_tables()[{at}];\n{statement}\nout(#{{ rows: rs, excluded: t.excluded_rows().len(), selected: t.selected_rows().len() }});"
    );
    let request = json!({
        "rows": picked,
        "where": args.get("where"),
        "color": args.get("color"),
        "marker": args.get("marker"),
        "name": args.get("name"),
        "column": args.get("column"),
    });
    let run = run(context, &body, &request)?;
    let rows = run.value["rows"].clone();
    let n = rows.as_array().map_or(0, Vec::len);
    let script = match action {
        "select" => format!("{t}.select_rows({});", literal(&rows)),
        "exclude" => format!("{t}.exclude_rows({});", literal(&rows)),
        "hide" => format!("{t}.hide_rows({});", literal(&rows)),
        "color" => format!("{t}.color_rows({}, {});", literal(&rows), string(text(args, "color").unwrap_or_default())),
        "marker" => format!("{t}.mark_rows({}, {});", literal(&rows), string(text(args, "marker").unwrap_or_default())),
        "save_subset" => format!("{t}.save_subset({}, {});", string(text(args, "name").unwrap_or_default()), literal(&rows)),
        "use_subset" => format!("{t}.use_subset({});", string(text(args, "name").unwrap_or_default())),
        "use_all_rows" => format!("{t}.use_all_rows();"),
        "remove_subset" => format!("{t}.remove_subset({});", string(text(args, "name").unwrap_or_default())),
        "color_by_column" => format!("{t}.color_by_column({});", string(text(args, "column").unwrap_or_default())),
        "clear_colors" => format!("{t}.clear_row_colors();"),
        "include_all" => format!("{t}.include_all();"),
        "unhide_all" => format!("{t}.unhide_all();"),
        _ => format!("{t}.clear_selection();"),
    };
    let what = if needs_rows { format!("{action}: {n} row(s)") } else { action.replace('_', " ") };
    let text = format!(
        "{what} in {:?}. Now {} row(s) excluded and {} selected; its reports re-run on the included rows.",
        doc.project.table.name(),
        run.value["excluded"],
        run.value["selected"]
    );
    let data = json!({ "table": table_id(doc.key), "action": action, "rows": rows, "excluded": run.value["excluded"], "selected": run.value["selected"] });
    Ok(changed(text, data, run, script))
}

/// Data ▸ Rows, Reshape, Merge and Summarize: a new table made from this one
/// (and others, for joins and combined rows), listed under its source with
/// Update, as the dialogs make it.
pub(crate) fn make_table(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let operation = required(args, "operation")?.trim().to_lowercase().replace(['_', ' '], "-");
    const OPERATIONS: [&str; 11] = [
        "subset",
        "sort",
        "remove-duplicates",
        "stack",
        "unstack",
        "transpose",
        "summarize",
        "join",
        "combine-rows",
        "distance-matrix",
        "multiple-imputation",
    ];
    if !OPERATIONS.contains(&operation.as_str()) {
        return Err(AgentError::InvalidArguments(format!(
            "unknown operation {operation:?}; use one of {}",
            OPERATIONS.join(", ")
        )));
    }
    let mut settings = match args.get("settings") {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(m)) => m.clone(),
        Some(_) => return Err(AgentError::InvalidArguments("`settings` must be an object".into())),
    };
    settings.insert("operation".into(), json!(operation));
    let mut others = Vec::new();
    for other in args.get("others").and_then(Value::as_array).into_iter().flatten() {
        let (_, d) = resolve(context, &json!({ "table": other }))?;
        others.push(position(context, d.key));
    }
    if matches!(operation.as_str(), "join" | "combine-rows") && others.is_empty() {
        return Err(AgentError::InvalidArguments(format!("{operation:?} needs `others`: the table(s) to {}", if operation == "join" { "join" } else { "add" })));
    }
    let at = position(context, doc.key);
    let body = format!(
        "let t = open_tables()[{at}];\nlet all = open_tables();\nlet others = [];\nfor i in a.others {{ others.push(all[i]); }}\nlet n = t.derive(a.settings, others);\nn.show();\nout(#{{ name: n.name, rows: n.rows(), columns: n.columns() }});"
    );
    let run = run(context, &body, &json!({ "settings": settings, "others": others }))?;
    let t = table_expr(doc.project.table.name());
    let script = if others.is_empty() {
        format!("{t}.derive({}).show();", literal(&Value::Object(settings.clone())))
    } else {
        let names: Vec<String> = others
            .iter()
            .map(|&i| table_expr(context.workspace.documents[i].project.table.name()))
            .collect();
        format!("{t}.derive({}, [{}]).show();", literal(&Value::Object(settings.clone())), names.join(", "))
    };
    let text = format!(
        "Made the table {:?} ({} rows; columns {}) from {:?} by {operation}. It is listed under its source and updates from it.",
        run.value["name"].as_str().unwrap_or_default(),
        run.value["rows"],
        run.value["columns"],
        doc.project.table.name()
    );
    let data = run.value.clone();
    Ok(changed(text, data, run, script))
}

/// The undo tool reached outside a host that keeps history.
pub(crate) fn undo_outside_host(_args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    Err(AgentError::Failed("this host keeps no history to undo".into()))
}

pub(crate) fn save_table(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let (_, doc) = resolve(context, args)?;
    let path = paths::allowed(context.policy, required(args, "path")?)?;
    let body = format!("let t = open_tables()[{}];\nt.save(a.path);", position(context, doc.key));
    run(context, &body, &json!({ "path": path.display().to_string() }))?;
    Ok(Outcome::read(
        format!("Saved {:?} to {}.", doc.project.table.name(), path.display()),
        json!({ "table": table_id(doc.key), "path": path.display().to_string() }),
    ))
}

pub(crate) fn run_script(args: &Value, context: &Context<'_>) -> AgentResult<Outcome> {
    let source = required(args, "source")?;
    let lines = Rc::new(RefCell::new(Vec::<String>::new()));
    let sink = Rc::clone(&lines);
    let options = RunOptions::default();
    let run = run_in_workspace(source, &options, context.workspace.clone(), move |line| {
        sink.borrow_mut().push(line.to_owned())
    });
    if let Err(e) = &run.result {
        return Err(AgentError::Failed(format!("the script stopped: {e}")));
    }
    let printed = lines.take();
    let text = if printed.is_empty() {
        "The script ran; it printed nothing.".to_owned()
    } else {
        format!("The script printed:\n\n```\n{}\n```", printed.join("\n"))
    };
    Ok(Outcome {
        text,
        data: json!({ "printed": printed }),
        images: Vec::new(),
        changes: run.changes,
        script: source.to_owned(),
    })
}

//! Analysis forms as data: for each analysis kind, the settings a person
//! chooses (which columns fill which role, numbers, choices and switches),
//! with their labels, defaults and the rules between them.
//!
//! The iPhone app draws its New analysis forms from these descriptions
//! (`phone` command `forms`), so every analysis the engine runs has a form
//! on the phone. A form's values become the analysis's settings through
//! [`settings_from_values`], checked against the table's columns, and run
//! through `run_analysis` like any other request, so the report is the one
//! the desktop dialog makes with the same choices.
//!
//! The descriptions are kept one file per menu (`describe.rs`,
//! `compare.rs`, …). The tests check that every analysis has a form and that
//! every setting the sample datasets' reports use can be reached from its
//! form, and run each sample report through its form.

use serde_json::{Map, Value, json};
use stat_data::{DataTable, MeasurementLevel};

mod compare;
mod describe;
mod design;
mod model;
mod multivariate;
mod quality;
mod reliability;
mod series;
mod visualize;

#[cfg(test)]
mod manual;
#[cfg(test)]
mod tests;

/// Measurement levels a column field accepts (empty: any column).
pub type Levels = &'static [&'static str];

/// Continuous columns only.
pub const CONT: Levels = &["continuous"];
/// Nominal or ordinal columns.
pub const CAT: Levels = &["nominal", "ordinal"];
/// Any column.
pub const ANY: Levels = &[];

/// The form of one analysis kind.
#[derive(Debug, Clone, Copy)]
pub struct Form {
    /// The analysis kind `run_analysis` takes.
    pub analysis: &'static str,
    /// The form's title, as the menu item names it.
    pub title: &'static str,
    /// The submenu (section) of its menu; empty when it has none.
    pub section: &'static str,
    /// What it does, in one line.
    pub summary: &'static str,
    /// The fields, in the order the form shows them.
    pub fields: &'static [Field],
    /// Settings every run takes whatever the form says: (key, JSON value).
    pub fixed: &'static [(&'static str, &'static str)],
    /// Settings that follow from other fields.
    pub rules: &'static [Rule],
}

/// One field of a form.
#[derive(Debug, Clone, Copy)]
pub struct Field {
    /// Where the value goes in the settings (`a.b` for a nested member).
    pub key: &'static str,
    /// The label the form shows.
    pub label: &'static str,
    /// What it holds.
    pub kind: Kind,
    /// The analysis cannot run without it.
    pub required: bool,
    /// The heading of the group of fields it sits in; empty for the first
    /// group (the columns and main choices).
    pub group: &'static str,
    /// Shown and used only when another field has one of some values.
    pub when: Option<When>,
}

/// What a field holds.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// One column of the given levels.
    Column(Levels),
    /// Several columns of the given levels, at least `min`.
    Columns(Levels, usize),
    /// A number: its starting value (none: left empty), whether it must be
    /// whole, and its bounds.
    Number {
        /// The starting value; none leaves it empty.
        start: Option<f64>,
        /// It must be a whole number.
        whole: bool,
        /// The smallest value allowed.
        min: Option<f64>,
        /// The largest value allowed.
        max: Option<f64>,
    },
    /// A list of numbers, typed separated by commas or spaces; a gap (null,
    /// or nothing between two commas) stays null.
    Numbers,
    /// One of several values: (JSON value, label); the first is the default.
    Choice(&'static [(&'static str, &'static str)]),
    /// Any number of several values: the choices as (JSON value, label),
    /// and the values chosen at the start (JSON).
    Choices {
        /// The values and their labels.
        choices: &'static [(&'static str, &'static str)],
        /// The values chosen at the start.
        start: &'static [&'static str],
    },
    /// One of the choices (JSON value, label; the first is the default), or
    /// an entry labelled `other` whose value is typed as `value` (a number
    /// or numbers).
    ChoiceOr {
        /// The fixed values and their labels.
        choices: &'static [(&'static str, &'static str)],
        /// The label of the typed entry.
        other: &'static str,
        /// What the typed entry holds.
        value: &'static Kind,
    },
    /// A list of number pairs `[a, b]`; the labels name the two numbers.
    Pairs(&'static str, &'static str),
    /// Words typed separated by commas, semicolons or lines: a list of text.
    Words,
    /// `word = number` entries separated by commas, semicolons or lines: an
    /// object from word to number.
    WordValues,
    /// Rows of numbers, one per label in each row: a list of number lists.
    NumberTable(&'static [&'static str]),
    /// A grid of numbers: one row per count in the number field `rows`, one
    /// cell per column chosen in the columns field `of`.
    NumberGrid {
        /// The columns field naming the cells of a row.
        of: &'static str,
        /// The number field giving how many rows.
        rows: &'static str,
    },
    /// One choice per column chosen in the columns field `of` (null keeps
    /// the default): a list in that field's order.
    PerColumn {
        /// The columns field.
        of: &'static str,
        /// The values and their labels.
        choices: &'static [(&'static str, &'static str)],
    },
    /// An on/off grid over the columns chosen in `of` (a row per column,
    /// the diagonal off): a matrix of true/false.
    ColumnMatrix {
        /// The columns field.
        of: &'static str,
    },
    /// The columns chosen in `of`, reordered: a list of their positions.
    Order {
        /// The columns field.
        of: &'static str,
    },
    /// A number per level of the column named by the field `of` (a sibling
    /// in the same row): an object from level to number.
    LevelWeights {
        /// The column field.
        of: &'static str,
    },
    /// One value per column chosen in the columns field `of`: a number for
    /// a continuous column, a level otherwise, null to leave it unset.
    ValuePerColumn {
        /// The columns field.
        of: &'static str,
    },
    /// A switch for a group of settings nested under this key (the fields
    /// keyed `key.…`): on puts the object, off leaves it out. Its fields
    /// show with `.when(key, &["true"])`.
    Section(bool),
    /// Rows of text, one cell per column chosen in the columns field `of`
    /// (typed one row per line, cells separated by commas): a list of
    /// text lists.
    TextGrid {
        /// The columns field.
        of: &'static str,
    },
    /// A switch for an optional object setting (a graph layer): on puts
    /// an object at its key (a given object is kept as it is, and fields
    /// keyed `key.…` add to it), off puts null. Its fields show with
    /// `.when(key, &["set"])`.
    Switch(bool),
    /// On or off, with its default.
    Toggle(bool),
    /// Free text, with its starting value.
    Text(&'static str),
    /// One or several levels of the column named by another field (`of`);
    /// `many` allows several.
    Levels {
        /// The key of the column field whose levels are offered.
        of: &'static str,
        /// Several levels may be chosen.
        many: bool,
    },
    /// Model effects built from the columns of another field (`of`): each
    /// effect a list of `[position, power]` pairs, the main effects when
    /// left empty.
    Terms {
        /// The key of the columns field the effects are built from.
        of: &'static str,
    },
    /// A list of rows, each with the given sub-fields (factors of a design,
    /// limits per column, …), at least `min`.
    Rows {
        /// The fields of each row.
        fields: &'static [Field],
        /// The fewest rows allowed.
        min: usize,
    },
}

/// A condition on another field's value.
#[derive(Debug, Clone, Copy)]
pub struct When {
    /// The other field's key.
    pub key: &'static str,
    /// The values (JSON) that make the condition hold; `"set"` means any
    /// value (the field is filled in), `"unset"` that it is left empty,
    /// `"other"` a typed value of a choice-or field. A condition on a hidden
    /// field never holds.
    pub is: &'static [&'static str],
}

/// A setting that follows from other fields: when `when` holds, `key` is
/// set to `to` (JSON).
#[derive(Debug, Clone, Copy)]
pub struct Rule {
    /// When it applies.
    pub when: When,
    /// The setting it fills.
    pub key: &'static str,
    /// The value (JSON).
    pub to: &'static str,
}

// ---------------------------------------------------------------- builders

/// A field in the first group, always shown.
#[must_use]
pub const fn field(key: &'static str, label: &'static str, kind: Kind) -> Field {
    Field { key, label, kind, required: false, group: "", when: None }
}

/// A required column.
#[must_use]
pub const fn column(key: &'static str, label: &'static str, levels: Levels) -> Field {
    field(key, label, Kind::Column(levels)).required()
}

/// An optional column.
#[must_use]
pub const fn optional_column(key: &'static str, label: &'static str, levels: Levels) -> Field {
    field(key, label, Kind::Column(levels))
}

/// Several columns, at least `min` (required when `min` > 0).
#[must_use]
pub const fn columns(key: &'static str, label: &'static str, levels: Levels, min: usize) -> Field {
    let f = field(key, label, Kind::Columns(levels, min));
    if min > 0 { f.required() } else { f }
}

/// A number starting at `start`.
#[must_use]
pub const fn number(key: &'static str, label: &'static str, start: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: false, min: None, max: None })
}

/// A whole number starting at `start`, at least `min`.
#[must_use]
pub const fn whole(key: &'static str, label: &'static str, start: f64, min: f64) -> Field {
    field(key, label, Kind::Number { start: Some(start), whole: true, min: Some(min), max: None })
}

/// A number left empty unless the person types one.
#[must_use]
pub const fn optional_number(key: &'static str, label: &'static str) -> Field {
    field(key, label, Kind::Number { start: None, whole: false, min: None, max: None })
}

/// A whole number left empty unless the person types one, at least `min`.
#[must_use]
pub const fn optional_whole(key: &'static str, label: &'static str, min: f64) -> Field {
    field(key, label, Kind::Number { start: None, whole: true, min: Some(min), max: None })
}

/// A choice; the first is the default.
#[must_use]
pub const fn choice(key: &'static str, label: &'static str, choices: &'static [(&'static str, &'static str)]) -> Field {
    field(key, label, Kind::Choice(choices))
}

/// Several choices, `start` chosen at first.
#[must_use]
pub const fn choices(
    key: &'static str,
    label: &'static str,
    choices: &'static [(&'static str, &'static str)],
    start: &'static [&'static str],
) -> Field {
    field(key, label, Kind::Choices { choices, start })
}

/// A choice, or a typed value of `value`'s kind labelled `other`.
#[must_use]
pub const fn choice_or(
    key: &'static str,
    label: &'static str,
    choices: &'static [(&'static str, &'static str)],
    other: &'static str,
    value: &'static Kind,
) -> Field {
    field(key, label, Kind::ChoiceOr { choices, other, value })
}

/// A switch for the settings nested under `key`.
#[must_use]
pub const fn section(key: &'static str, label: &'static str, on: bool) -> Field {
    field(key, label, Kind::Section(on))
}

/// A switch for an optional object setting at `key`.
#[must_use]
pub const fn switch(key: &'static str, label: &'static str, on: bool) -> Field {
    field(key, label, Kind::Switch(on))
}

/// A switch.
#[must_use]
pub const fn toggle(key: &'static str, label: &'static str, on: bool) -> Field {
    field(key, label, Kind::Toggle(on))
}

impl Field {
    /// The same field, required.
    #[must_use]
    pub const fn required(self) -> Self {
        Self { required: true, ..self }
    }

    /// The same field under the heading `group`.
    #[must_use]
    pub const fn in_group(self, group: &'static str) -> Self {
        Self { group, ..self }
    }

    /// The same field, shown only when `key` has one of `is`.
    #[must_use]
    pub const fn when(self, key: &'static str, is: &'static [&'static str]) -> Self {
        Self { when: Some(When { key, is }), ..self }
    }
}

/// A form with no fixed settings or rules.
#[must_use]
pub const fn form(
    analysis: &'static str,
    title: &'static str,
    section: &'static str,
    summary: &'static str,
    fields: &'static [Field],
) -> Form {
    Form { analysis, title, section, summary, fields, fixed: &[], rules: &[] }
}

impl Form {
    /// The same form with settings every run takes.
    #[must_use]
    pub const fn fixed(self, fixed: &'static [(&'static str, &'static str)]) -> Self {
        Self { fixed, ..self }
    }

    /// The same form with settings that follow from other fields.
    #[must_use]
    pub const fn rules(self, rules: &'static [Rule]) -> Self {
        Self { rules, ..self }
    }
}

/// Confidence levels.
pub const LEVELS: &[(&str, &str)] = &[("0.95", "95%"), ("0.9", "90%"), ("0.99", "99%")];
/// Alternatives of a test.
pub const ALTERNATIVES: &[(&str, &str)] =
    &[("\"two-sided\"", "Not equal (two-sided)"), ("\"greater\"", "Greater than"), ("\"less\"", "Less than")];

// ---------------------------------------------------------------- the list

/// Every form, in menu order.
#[must_use]
pub fn forms() -> Vec<&'static Form> {
    [
        describe::FORMS,
        compare::FORMS,
        model::FORMS,
        multivariate::FORMS,
        design::FORMS,
        quality::FORMS,
        reliability::FORMS,
        series::FORMS,
        visualize::FORMS,
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The form of `analysis`.
#[must_use]
pub fn find(analysis: &str) -> Option<&'static Form> {
    let kind = crate::analyses::canonical(analysis);
    forms().into_iter().find(|f| f.analysis == kind)
}

/// The menu an analysis's dialog sits in.
fn menu(analysis: &str) -> &'static str {
    crate::analyses::find(analysis).map_or("", |a| a.menu)
}

/// A JSON text of the descriptions as written here (values parsed).
fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| json!(text))
}

/// Every form as JSON, for the phone to draw.
#[must_use]
pub fn forms_json() -> Vec<Value> {
    forms().into_iter().map(form_json).collect()
}

/// One form as JSON.
#[must_use]
pub fn form_json(f: &Form) -> Value {
    json!({
        "analysis": f.analysis,
        "title": f.title,
        "menu": menu(f.analysis),
        "section": f.section,
        "summary": f.summary,
        "fields": f.fields.iter().map(field_json).collect::<Vec<_>>(),
    })
}

fn when_json(w: Option<When>) -> Value {
    w.map_or(Value::Null, |w| json!({ "key": w.key, "is": w.is.iter().map(|v| parse(v)).collect::<Vec<_>>() }))
}

fn field_json(f: &Field) -> Value {
    let mut v = kind_json(f.kind);
    v["key"] = json!(f.key);
    v["label"] = json!(f.label);
    v["required"] = json!(f.required);
    v["group"] = json!(f.group);
    v["when"] = when_json(f.when);
    v
}

fn kind_json(kind: Kind) -> Value {
    match kind {
        Kind::Column(levels) => json!({ "type": "column", "levels": levels }),
        Kind::Columns(levels, min) => json!({ "type": "columns", "levels": levels, "min": min }),
        Kind::Number { start, whole, min, max } => {
            json!({ "type": "number", "default": start, "whole": whole, "min": min, "max": max })
        }
        Kind::Numbers => json!({ "type": "numbers" }),
        Kind::Choice(choices) => json!({
            "type": "choice",
            "choices": choices.iter().map(|(v, l)| json!({ "value": parse(v), "label": l })).collect::<Vec<_>>(),
            "default": choices.first().map(|c| parse(c.0)),
        }),
        Kind::Choices { choices, start } => json!({
            "type": "choices",
            "choices": choices.iter().map(|(v, l)| json!({ "value": parse(v), "label": l })).collect::<Vec<_>>(),
            "default": start.iter().map(|v| parse(v)).collect::<Vec<_>>(),
        }),
        Kind::ChoiceOr { choices, other, value } => json!({
            "type": "choice-or",
            "choices": choices.iter().map(|(v, l)| json!({ "value": parse(v), "label": l })).collect::<Vec<_>>(),
            "default": choices.first().map(|c| parse(c.0)),
            "other": other,
            "value": kind_json(*value),
        }),
        Kind::Pairs(a, b) => json!({ "type": "pairs", "labels": [a, b] }),
        Kind::Words => json!({ "type": "words" }),
        Kind::WordValues => json!({ "type": "word-values" }),
        Kind::NumberTable(labels) => json!({ "type": "number-table", "labels": labels }),
        Kind::NumberGrid { of, rows } => json!({ "type": "number-grid", "of": of, "rows": rows }),
        Kind::PerColumn { of, choices } => json!({
            "type": "per-column",
            "of": of,
            "choices": choices.iter().map(|(v, l)| json!({ "value": parse(v), "label": l })).collect::<Vec<_>>(),
        }),
        Kind::ColumnMatrix { of } => json!({ "type": "column-matrix", "of": of }),
        Kind::Order { of } => json!({ "type": "order", "of": of }),
        Kind::ValuePerColumn { of } => json!({ "type": "value-per-column", "of": of }),
        Kind::LevelWeights { of } => json!({ "type": "level-weights", "of": of }),
        Kind::Section(on) => json!({ "type": "section", "default": on }),
        Kind::Switch(on) => json!({ "type": "switch", "default": on }),
        Kind::TextGrid { of } => json!({ "type": "text-grid", "of": of }),
        Kind::Toggle(on) => json!({ "type": "toggle", "default": on }),
        Kind::Text(start) => json!({ "type": "text", "default": start }),
        Kind::Levels { of, many } => json!({ "type": "levels", "of": of, "many": many }),
        Kind::Terms { of } => json!({ "type": "terms", "of": of }),
        Kind::Rows { fields, min } => {
            json!({ "type": "rows", "min": min, "fields": fields.iter().map(field_json).collect::<Vec<_>>() })
        }
    }
}

// ---------------------------------------------------------------- values → settings

/// A form's values could not make settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError(pub String);

impl std::fmt::Display for FormError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn err<T>(message: impl Into<String>) -> Result<T, FormError> {
    Err(FormError(message.into()))
}

fn level_name(level: MeasurementLevel) -> &'static str {
    match level {
        MeasurementLevel::Continuous => "continuous",
        MeasurementLevel::Nominal => "nominal",
        MeasurementLevel::Ordinal => "ordinal",
    }
}

/// The value at `key` (`a.b` for nested members).
fn get<'a>(values: &'a Value, key: &str) -> Option<&'a Value> {
    match key.split_once('.') {
        Some((head, rest)) => values.get(head).and_then(|v| get(v, rest)),
        None => values.get(key),
    }
    .filter(|v| !v.is_null())
}

/// The value at `key`, nulls included.
fn raw<'a>(values: &'a Value, key: &str) -> Option<&'a Value> {
    match key.split_once('.') {
        Some((head, rest)) => values.get(head).and_then(|v| raw(v, rest)),
        None => values.get(key),
    }
}

/// Put `value` at `key` (`a.b` for a nested member) in `settings`.
fn put(settings: &mut Map<String, Value>, key: &str, value: Value) {
    match key.split_once('.') {
        Some((head, rest)) => {
            let entry = settings.entry(head.to_owned()).or_insert_with(|| json!({}));
            if !entry.is_object() {
                *entry = json!({});
            }
            if let Value::Object(inner) = entry {
                put(inner, rest, value);
            }
        }
        None => {
            settings.insert(key.to_owned(), value);
        }
    }
}

/// Whether a section switch is on: an object or true given, else its start.
fn section_on(given: Option<&Value>, start: bool) -> bool {
    match given {
        Some(Value::Object(_) | Value::Bool(true)) => true,
        Some(Value::Bool(false) | Value::Null) => false,
        _ => start,
    }
}

fn holds(when: &When, values: &Value, fields: &[Field]) -> bool {
    holds_at(when, values, fields, 0)
}

/// [`holds`], following conditions on conditions (a field whose condition
/// field is hidden is hidden too) at most `depth` 8 deep.
fn holds_at(when: &When, values: &Value, fields: &[Field], depth: usize) -> bool {
    // The shown field with this key (several may share it under exclusive conditions).
    let field = fields
        .iter()
        .filter(|f| f.key == when.key)
        .find(|f| f.when.is_none_or(|w| depth < 8 && holds_at(&w, values, fields, depth + 1)));
    if field.is_none() && fields.iter().any(|f| f.key == when.key) {
        return false;
    }
    if let Some(Kind::Section(start)) = field.map(|f| f.kind) {
        let on = json!(section_on(raw(values, when.key), start));
        return when.is.iter().any(|w| parse(w) == on);
    }
    if let Some(Kind::Switch(start)) = field.map(|f| f.kind) {
        let on = section_on(raw(values, when.key), start);
        return when.is.iter().any(|w| if on { *w == "set" || *w == "true" } else { *w == "unset" || *w == "false" });
    }
    let offers_null = field.is_some_and(|f| match f.kind {
        Kind::Choice(c) | Kind::ChoiceOr { choices: c, .. } => c.iter().any(|(v, _)| parse(v).is_null()),
        _ => false,
    });
    // An explicit null is a value when it is one of the field's choices.
    let current = if offers_null && raw(values, when.key).is_some_and(Value::is_null) {
        Some(Value::Null)
    } else {
        get(values, when.key).cloned().or_else(|| {
            field.and_then(|f| match f.kind {
                Kind::Choice(c) | Kind::ChoiceOr { choices: c, .. } => c.first().map(|c| parse(c.0)),
                Kind::Toggle(on) => Some(json!(on)),
                _ => None,
            })
        })
    };
    // "other": a typed value rather than one of a ChoiceOr's choices.
    let typed = |v: &Value| match field.map(|f| f.kind) {
        Some(Kind::ChoiceOr { choices, .. }) => !v.is_null() && !choices.iter().any(|(c, _)| parse(c) == *v),
        _ => false,
    };
    match current {
        None => when.is.contains(&"unset"),
        Some(v) => {
            when.is.iter().any(|w| (*w == "set" && !v.is_null()) || (*w == "other" && typed(&v)) || parse(w) == v)
        }
    }
}

/// The settings `form`'s `values` make for `table`, with each column
/// checked against the levels its field accepts.
///
/// # Errors
///
/// A required field left empty, a value of the wrong kind, a column the
/// table lacks or of a level the field does not take.
pub fn settings_from_values(form: &Form, table: &DataTable, values: &Value) -> Result<Value, FormError> {
    let mut settings = Map::new();
    fill(form.fields, table, values, &mut settings)?;
    for (key, value) in form.fixed {
        put(&mut settings, key, parse(value));
    }
    let snapshot = Value::Object(settings.clone());
    for rule in form.rules {
        if holds(&rule.when, &snapshot, form.fields) {
            put(&mut settings, rule.key, parse(rule.to));
        }
    }
    Ok(Value::Object(settings))
}

fn fill(
    fields: &[Field],
    table: &DataTable,
    values: &Value,
    settings: &mut Map<String, Value>,
) -> Result<(), FormError> {
    for f in fields {
        if let Some(w) = &f.when
            && !holds(w, values, fields)
        {
            continue;
        }
        // A section switch: on puts the nested object (its fields fill it),
        // off leaves it out.
        if let Kind::Section(start) = f.kind {
            if section_on(raw(values, f.key), start) {
                let has = matches!(get(&Value::Object(settings.clone()), f.key), Some(Value::Object(_)));
                if !has {
                    put(settings, f.key, json!({}));
                }
            }
            continue;
        }
        if let Kind::Switch(start) = f.kind {
            let given = raw(values, f.key);
            if section_on(given, start) {
                let mut object = match get(&Value::Object(settings.clone()), f.key) {
                    Some(Value::Object(m)) => m.clone(),
                    _ => Map::new(),
                };
                if let Some(Value::Object(g)) = given {
                    for (k, v) in g {
                        object.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                }
                put(settings, f.key, Value::Object(object));
            } else {
                put(settings, f.key, Value::Null);
            }
            continue;
        }
        // A choice of null (such as "Estimate") counts as chosen when given.
        if let Kind::Choice(c) | Kind::ChoiceOr { choices: c, .. } = f.kind
            && raw(values, f.key).is_some_and(Value::is_null)
            && c.iter().any(|(v, _)| parse(v).is_null())
        {
            put(settings, f.key, Value::Null);
            continue;
        }
        let given = get(values, f.key).filter(|v| !matches!(v, Value::String(s) if s.trim().is_empty()));
        let Some(given) = given else {
            if f.required {
                return err(format!("choose {}", f.label.to_lowercase()));
            }
            match f.kind {
                Kind::Number { start: Some(x), .. } => put(settings, f.key, json!(x)),
                Kind::Choice(c) | Kind::ChoiceOr { choices: c, .. } => put(settings, f.key, parse(c[0].0)),
                Kind::Choices { start, .. } => {
                    put(settings, f.key, Value::Array(start.iter().map(|v| parse(v)).collect()));
                }
                Kind::Toggle(on) => put(settings, f.key, json!(on)),
                Kind::Text(s) if !s.is_empty() => put(settings, f.key, json!(s)),
                _ => {}
            }
            continue;
        };
        let value = value_of(f, table, given, values)?;
        put(settings, f.key, value);
    }
    Ok(())
}

fn check_column(table: &DataTable, name: &str, levels: Levels, label: &str) -> Result<(), FormError> {
    let Some(column) = table.columns().iter().find(|c| c.name == name) else {
        return err(format!("{:?} has no column {name:?}", table.name()));
    };
    let level = level_name(column.level);
    if !levels.is_empty() && !levels.contains(&level) {
        return err(format!("{label} needs a {} column; {name:?} is {level}", levels.join(" or ")));
    }
    Ok(())
}

/// Entries of text split on commas, semicolons and lines, trimmed.
fn split_entries(t: &str) -> impl Iterator<Item = &str> {
    t.split([',', ';', '\n']).map(str::trim).filter(|x| !x.is_empty())
}

/// Rows of numbers (each `width` long when given), from a list of lists or
/// text with rows separated by semicolons or lines.
fn number_rows(v: &Value, width: Option<usize>, label: &str) -> Result<Value, FormError> {
    let row = |r: &Value| -> Option<Vec<f64>> {
        match r {
            Value::Array(a) => a.iter().map(number_of).collect(),
            Value::String(t) => t
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|x| !x.is_empty())
                .map(|x| x.parse().ok())
                .collect(),
            _ => None,
        }
    };
    let rows: Vec<Value> = match v {
        Value::Array(a) => a.clone(),
        Value::String(t) => t.split([';', '\n']).filter(|x| !x.trim().is_empty()).map(|x| json!(x)).collect(),
        _ => return err(format!("{label} must be rows of numbers")),
    };
    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        let Some(nums) = row(r) else { return err(format!("{label} must be rows of numbers")) };
        if let Some(w) = width
            && nums.len() != w
        {
            return err(format!("each row of {label} needs {w} numbers"));
        }
        out.push(json!(nums));
    }
    Ok(Value::Array(out))
}

fn number_of(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

fn value_of(f: &Field, table: &DataTable, v: &Value, all: &Value) -> Result<Value, FormError> {
    match f.kind {
        Kind::Column(levels) => {
            let Some(name) = v.as_str() else { return err(format!("{} must be a column name", f.label)) };
            check_column(table, name, levels, f.label)?;
            Ok(json!(name))
        }
        Kind::Columns(levels, min) => {
            let names: Vec<&str> = match v {
                Value::String(s) => vec![s.as_str()],
                Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
                _ => return err(format!("{} must be a list of columns", f.label)),
            };
            if names.len() < min {
                return err(format!(
                    "choose at least {min} column{} for {}",
                    if min == 1 { "" } else { "s" },
                    f.label.to_lowercase()
                ));
            }
            for n in &names {
                check_column(table, n, levels, f.label)?;
            }
            Ok(json!(names))
        }
        Kind::Number { whole, min, max, .. } => {
            let Some(x) = number_of(v) else { return err(format!("{} must be a number", f.label)) };
            if whole && x.fract() != 0.0 {
                return err(format!("{} must be a whole number", f.label));
            }
            if let Some(lo) = min
                && x < lo
            {
                return err(format!("{} must be at least {lo}", f.label));
            }
            if let Some(hi) = max
                && x > hi
            {
                return err(format!("{} must be at most {hi}", f.label));
            }
            Ok(json!(x))
        }
        Kind::Numbers => {
            // A gap (null, or an empty piece between commas) stays null.
            let item = |p: &Value| -> Option<Value> {
                if p.is_null() { Some(Value::Null) } else { number_of(p).map(|x| json!(x)) }
            };
            let list: Option<Vec<Value>> = match v {
                Value::Array(a) => a.iter().map(item).collect(),
                Value::String(s) if s.contains(',') => s
                    .split(',')
                    .map(str::trim)
                    .map(|p| if p.is_empty() { Some(Value::Null) } else { p.parse::<f64>().ok().map(|x| json!(x)) })
                    .collect::<Option<Vec<_>>>()
                    .map(|mut l| {
                        // A trailing comma ends the list rather than adding a gap.
                        if s.trim_end().ends_with(',') {
                            l.pop();
                        }
                        l
                    }),
                Value::String(s) => s.split_whitespace().map(|p| p.parse::<f64>().ok().map(|x| json!(x))).collect(),
                Value::Number(_) => number_of(v).map(|x| vec![json!(x)]),
                _ => None,
            };
            list.map(Value::Array).ok_or_else(|| FormError(format!("{} must be numbers", f.label)))
        }
        Kind::ValuePerColumn { of } => {
            let names: Vec<&str> = get(all, of)
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            let Value::Array(list) = v else { return err(format!("{} must be a list", f.label)) };
            // An empty list leaves every column at its default.
            if list.is_empty() {
                return Ok(json!([]));
            }
            if list.len() != names.len() {
                return err(format!("{} needs one entry per column", f.label));
            }
            let mut out = Vec::with_capacity(list.len());
            for (item, name) in list.iter().zip(&names) {
                let continuous = table
                    .columns()
                    .iter()
                    .find(|c| c.name == *name)
                    .is_some_and(|c| c.level == MeasurementLevel::Continuous);
                out.push(match item {
                    Value::String(t) if t.trim().is_empty() => Value::Null,
                    Value::String(t) if continuous => match t.trim().parse::<f64>() {
                        Ok(x) => json!(x),
                        Err(_) => return err(format!("{name:?} needs a number in {}", f.label)),
                    },
                    Value::String(t) => json!(t.trim()),
                    other => other.clone(),
                });
            }
            Ok(Value::Array(out))
        }
        Kind::Choice(choices) => {
            // A number may come as its text ("0.99" for 0.99).
            let v = match v {
                Value::String(s) => {
                    serde_json::from_str::<Value>(s).ok().filter(Value::is_number).unwrap_or_else(|| v.clone())
                }
                _ => v.clone(),
            };
            if choices.iter().any(|(c, _)| parse(c) == v) {
                Ok(v)
            } else {
                err(format!("{v} is not a choice of {}", f.label))
            }
        }
        Kind::ChoiceOr { choices, value, .. } => {
            if choices.iter().any(|(c, _)| parse(c) == *v) {
                Ok(v.clone())
            } else {
                value_of(&Field { kind: *value, ..*f }, table, v, all)
            }
        }
        Kind::Words => {
            let list: Vec<Value> = match v {
                Value::Array(a) => a.clone(),
                Value::String(t) => split_entries(t).map(|w| json!(w)).collect(),
                _ => return err(format!("{} must be words", f.label)),
            };
            Ok(Value::Array(list))
        }
        Kind::WordValues => {
            if v.is_object() {
                return Ok(v.clone());
            }
            let Some(t) = v.as_str() else { return err(format!("{} must be word = number entries", f.label)) };
            let mut m = Map::new();
            for entry in split_entries(t) {
                let Some((w, x)) = entry.split_once('=') else {
                    return err(format!("{entry:?} in {} needs a word = number", f.label));
                };
                let Ok(x) = x.trim().parse::<f64>() else {
                    return err(format!("{entry:?} in {} needs a number after =", f.label));
                };
                m.insert(w.trim().to_owned(), json!(x));
            }
            Ok(Value::Object(m))
        }
        Kind::NumberTable(labels) => number_rows(v, Some(labels.len()), f.label),
        Kind::NumberGrid { of, .. } => {
            let width = get(all, of).and_then(Value::as_array).map(Vec::len);
            number_rows(v, width, f.label)
        }
        Kind::PerColumn { choices, of } => {
            let Value::Array(list) = v else { return err(format!("{} must be a list", f.label)) };
            let n = get(all, of).and_then(Value::as_array).map_or(list.len(), Vec::len);
            if list.len() != n {
                return err(format!("{} needs one entry per column", f.label));
            }
            for item in list {
                if !item.is_null() && !choices.iter().any(|(c, _)| parse(c) == *item) {
                    return err(format!("{item} is not a choice of {}", f.label));
                }
            }
            Ok(v.clone())
        }
        Kind::ColumnMatrix { .. } => {
            let ok = v
                .as_array()
                .is_some_and(|rows| rows.iter().all(|r| r.as_array().is_some_and(|c| c.iter().all(Value::is_boolean))));
            if ok { Ok(v.clone()) } else { err(format!("{} must be a grid of on/off", f.label)) }
        }
        Kind::Order { of } => {
            let n = get(all, of).and_then(Value::as_array).map_or(0, Vec::len);
            let positions: Option<Vec<usize>> = v
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_u64().and_then(|x| usize::try_from(x).ok())).collect());
            match positions {
                Some(p) if p.len() == n && (0..n).all(|i| p.contains(&i)) => Ok(json!(p)),
                _ => err(format!("{} must list every column once", f.label)),
            }
        }
        Kind::LevelWeights { .. } => {
            let ok = v.as_object().is_some_and(|m| m.values().all(|x| number_of(x).is_some()));
            if ok {
                let m: Map<String, Value> =
                    v.as_object().into_iter().flatten().map(|(k, x)| (k.clone(), json!(number_of(x)))).collect();
                Ok(Value::Object(m))
            } else {
                err(format!("{} must give a number per level", f.label))
            }
        }
        Kind::Pairs(..) => {
            let pair = |p: &Value| -> Option<Value> {
                match p {
                    Value::Array(ab) if ab.len() == 2 => Some(json!([number_of(&ab[0])?, number_of(&ab[1])?])),
                    Value::String(t) => {
                        let n: Vec<f64> = t
                            .split(|c: char| c == ',' || c.is_whitespace())
                            .filter(|x| !x.is_empty())
                            .map(|x| x.parse().ok())
                            .collect::<Option<_>>()?;
                        (n.len() == 2).then(|| json!(n))
                    }
                    _ => None,
                }
            };
            let items: Vec<Value> = match v {
                Value::Array(a) => a.clone(),
                Value::String(t) => t.split(';').filter(|x| !x.trim().is_empty()).map(|x| json!(x)).collect(),
                _ => return err(format!("{} must be pairs of numbers", f.label)),
            };
            items
                .iter()
                .map(pair)
                .collect::<Option<Vec<_>>>()
                .map(Value::Array)
                .ok_or_else(|| FormError(format!("{} must be pairs of numbers", f.label)))
        }
        Kind::Choices { choices, .. } => {
            let list = match v {
                Value::Array(a) => a.clone(),
                other => vec![other.clone()],
            };
            for item in &list {
                if !choices.iter().any(|(c, _)| parse(c) == *item) {
                    return err(format!("{item} is not a choice of {}", f.label));
                }
            }
            Ok(Value::Array(list))
        }
        Kind::Section(_) | Kind::Switch(_) => Ok(v.clone()),
        Kind::TextGrid { of } => {
            let width = get(all, of).and_then(Value::as_array).map(Vec::len);
            let rows: Vec<Vec<String>> = match v {
                Value::Array(a) => a
                    .iter()
                    .map(|r| match r {
                        Value::Array(c) => {
                            c.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned)).collect()
                        }
                        Value::String(t) => t.split(',').map(|x| x.trim().to_owned()).collect(),
                        _ => Vec::new(),
                    })
                    .collect(),
                Value::String(t) => t
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| l.split(',').map(|x| x.trim().to_owned()).collect())
                    .collect(),
                _ => return err(format!("{} must be rows of values", f.label)),
            };
            if let Some(w) = width
                && rows.iter().any(|r| r.len() != w)
            {
                return err(format!("each row of {} needs {w} values", f.label));
            }
            Ok(json!(rows))
        }
        Kind::Toggle(_) => {
            v.as_bool().map(Value::Bool).ok_or_else(|| FormError(format!("{} must be on or off", f.label)))
        }
        Kind::Text(_) => Ok(v.clone()),
        Kind::Levels { of, many } => {
            let column = get(all, of).and_then(Value::as_str);
            let list: Vec<Value> = match v {
                Value::Array(a) => a.clone(),
                other => vec![other.clone()],
            };
            if !many && list.len() > 1 {
                return err(format!("choose one level for {}", f.label));
            }
            if let Some(name) = column
                && let Some(c) = table.columns().iter().find(|c| c.name == name)
            {
                let known: std::collections::HashSet<String> = (0..table.n_rows()).map(|r| c.cell_text(r)).collect();
                for l in &list {
                    let text = l.as_str().map_or_else(|| l.to_string(), str::to_owned);
                    if !known.contains(&text) {
                        return err(format!("{name:?} has no level {text:?}"));
                    }
                }
            }
            Ok(if many { Value::Array(list) } else { list.into_iter().next().unwrap_or(Value::Null) })
        }
        Kind::Terms { .. } => match v {
            Value::Array(_) => Ok(v.clone()),
            _ => err(format!("{} must be a list of effects", f.label)),
        },
        Kind::Rows { fields, min } => {
            let Value::Array(rows) = v else { return err(format!("{} must be a list", f.label)) };
            if rows.len() < min {
                return err(format!("{} needs at least {min}", f.label));
            }
            let mut out = Vec::with_capacity(rows.len());
            for row in rows {
                let mut m = Map::new();
                fill(fields, table, row, &mut m)?;
                out.push(Value::Object(m));
            }
            Ok(Value::Array(out))
        }
    }
}

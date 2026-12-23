//! Lasting ids for the reports of the open tables.
//!
//! A table keeps its reports in a list, newest first, so a report's position
//! changes when another is run, removed or put back. A screen that stays
//! open meanwhile must not act on whichever report moved there. Every report
//! therefore has an id for as long as the session lasts, and the app is
//! given ids where the engine's commands work with positions: [`outside`]
//! turns the ids in a command's arguments into positions, and the positions
//! in its answer into ids. Both are whole numbers; ids start at [`FIRST`],
//! far above any position.

use std::collections::BTreeMap;

use app_model::SavedReport;
use serde_json::{Value, json};

use crate::{AgentError, AgentResult, Session, table_id};

/// The lowest id. Smaller numbers are positions.
const FIRST: u64 = 1_000_000_000;

/// Removed reports remembered per table, so one put back by Undo keeps its id.
const REMEMBERED: usize = 50;

/// How deep answers are searched for reports.
const DEPTH: usize = 64;

/// The ids of each open table's reports.
#[derive(Debug, Clone, Default)]
pub(crate) struct ReportIds {
    tables: BTreeMap<u64, Known>,
    given: u64,
}

/// One table's reports as last seen, each with its id, and those removed.
#[derive(Debug, Clone, Default)]
struct Known {
    reports: Vec<(u64, SavedReport)>,
    removed: Vec<(u64, SavedReport)>,
}

impl ReportIds {
    fn next(&mut self) -> u64 {
        self.given += 1;
        FIRST + self.given
    }

    /// Match `now`, the reports of table `key`, to those seen before. The
    /// reports the list still ends and starts with keep their ids (new ones
    /// go first, so the end is matched first); between them, equal reports
    /// keep their ids, and one that changed keeps its id by its place from
    /// the end; the rest are new, or removed ones put back.
    fn follow(&mut self, key: u64, now: &[SavedReport]) {
        let known = self.tables.get(&key);
        if known.is_some_and(|k| k.reports.iter().map(|(_, r)| r).eq(now)) {
            return;
        }
        let Known { reports: old, mut removed } = self.tables.remove(&key).unwrap_or_default();
        let mut old: Vec<Option<(u64, SavedReport)>> = old.into_iter().map(Some).collect();
        let mut ids: Vec<Option<u64>> = vec![None; now.len()];
        let same = |o: &Option<(u64, SavedReport)>, r: &SavedReport| o.as_ref().is_some_and(|(_, was)| was == r);
        let end = old.iter().rev().zip(now.iter().rev()).take_while(|(o, r)| same(o, r)).count();
        let shorter = old.len().min(now.len());
        let start = old.iter().zip(now).take(shorter - end).take_while(|(o, r)| same(o, r)).count();
        let (old_len, now_len) = (old.len(), now.len());
        for i in 0..end {
            ids[now_len - 1 - i] = old[old_len - 1 - i].take().map(|(id, _)| id);
        }
        for i in 0..start {
            ids[i] = old[i].take().map(|(id, _)| id);
        }
        for (id, report) in ids.iter_mut().zip(now).rev().filter(|(id, _)| id.is_none()) {
            if let Some(found) = old.iter_mut().rev().find(|o| o.as_ref().is_some_and(|(_, r)| r == report)) {
                *id = found.take().map(|(i, _)| i);
            }
        }
        for (id, was) in ids.iter_mut().rev().zip(old.iter_mut().rev()) {
            if id.is_none() {
                *id = was.take().map(|(i, _)| i);
            }
        }
        let reports = ids
            .into_iter()
            .zip(now)
            .map(|(id, report)| {
                let id = id.unwrap_or_else(|| match removed.iter().rposition(|(_, r)| r == report) {
                    Some(at) => removed.remove(at).0,
                    None => self.next(),
                });
                (id, report.clone())
            })
            .collect();
        removed.extend(old.into_iter().flatten());
        let extra = removed.len().saturating_sub(REMEMBERED);
        removed.drain(..extra);
        self.tables.insert(key, Known { reports, removed });
    }

    /// The ids of table `table`'s reports, in order.
    pub(crate) fn of(&self, table: &str) -> Vec<u64> {
        self.known(table).map_or_else(Vec::new, |k| k.reports.iter().map(|(id, _)| *id).collect())
    }

    fn known(&self, table: &str) -> Option<&Known> {
        self.tables.iter().find(|(key, _)| table_id(**key) == table).map(|(_, k)| k)
    }

    /// Where report `id` is now.
    fn position(&self, id: u64) -> Option<usize> {
        self.tables.values().find_map(|k| k.reports.iter().position(|(i, _)| *i == id))
    }
}

/// Follow what changed in the open tables' reports since the last call.
pub(super) fn sync(session: &mut Session) {
    let mut ids = std::mem::take(&mut session.phone_report_ids);
    ids.tables.retain(|key, _| session.documents().iter().any(|d| d.key == *key));
    for doc in session.documents() {
        ids.follow(doc.key, &doc.project.reports);
    }
    session.phone_report_ids = ids;
}

/// Run `command` for the app, which names reports by their ids.
///
/// # Errors
/// As [`super::call`], and when a report named was removed meanwhile.
pub(super) fn outside(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    sync(session);
    let mut args = args.clone();
    to_positions(&session.phone_report_ids, &mut args)?;
    let mut answer = super::call(session, command, &args)?;
    let table = args.get("table").and_then(Value::as_str);
    to_ids(&session.phone_report_ids, &mut answer, table, DEPTH);
    Ok(answer)
}

fn to_positions(ids: &ReportIds, args: &mut Value) -> AgentResult<()> {
    let place = |v: &mut Value| -> AgentResult<()> {
        let Some(id) = v.as_u64().filter(|n| *n >= FIRST) else { return Ok(()) };
        let at = ids.position(id).ok_or_else(|| AgentError::Failed("This report was removed.".into()))?;
        *v = json!(at);
        Ok(())
    };
    match args {
        Value::Object(map) => {
            for (key, v) in map {
                match (key.as_str(), v) {
                    ("report", v) if v.is_number() => place(v)?,
                    ("reports", Value::Array(list)) if list.iter().any(Value::is_number) => {
                        list.iter_mut().try_for_each(place)?;
                    }
                    (_, v) => to_positions(ids, v)?,
                }
            }
        }
        Value::Array(list) if list.first().is_some_and(|v| v.is_object() || v.is_array()) => {
            for v in list {
                to_positions(ids, v)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Replace the report positions in `answer`: the `index` of each entry of a
/// table's `reports`, and a `report`, which is one of the table its object
/// names, or else of `table`.
fn to_ids(ids: &ReportIds, answer: &mut Value, table: Option<&str>, depth: usize) {
    if depth == 0 {
        return;
    }
    let give = |v: &mut Value, table: Option<&str>| {
        let Some(at) = v.as_u64().and_then(|n| usize::try_from(n).ok()) else { return };
        if let Some((id, _)) = table.and_then(|t| ids.known(t)).and_then(|k| k.reports.get(at)) {
            *v = json!(id);
        }
    };
    match answer {
        Value::Object(map) => {
            let named = |key: &str| map.get(key).and_then(Value::as_str).filter(|t| ids.known(t).is_some());
            let own = named("table").or_else(|| named("id")).map(str::to_owned);
            for (key, v) in map.iter_mut() {
                match (key.as_str(), v) {
                    ("report", v) if v.is_number() => give(v, own.as_deref().or(table)),
                    ("reports", Value::Array(list)) if own.is_some() => {
                        for index in list.iter_mut().filter_map(|r| r.get_mut("index")) {
                            give(index, own.as_deref());
                        }
                    }
                    (_, v) => to_ids(ids, v, None, depth - 1),
                }
            }
        }
        Value::Array(list) if list.first().is_some_and(Value::is_object) => {
            for v in list {
                to_ids(ids, v, None, depth - 1);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANTS: &str = "Plant growth (simulated) — ANCOVA, outliers";

    fn ok(s: &mut Session, command: &str, args: Value) -> Value {
        outside(s, command, &args).unwrap_or_else(|e| panic!("{command} {args}: {e}"))
    }

    fn ids(s: &mut Session, table: &str) -> Vec<u64> {
        ok(s, "table", json!({ "table": table }))["reports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["index"].as_u64().unwrap())
            .collect()
    }

    /// A report keeps its id while others are run, removed and put back and
    /// while its own settings change, and commands that name it reach it.
    #[test]
    fn a_report_is_found_wherever_it_moved() {
        let mut s = Session::default();
        let opened = ok(&mut s, "open_sample", json!({ "name": PLANTS }));
        let t = opened["tables"][0]["id"].as_str().unwrap().to_owned();
        let first = ids(&mut s, &t);
        assert!(first.len() >= 2 && first.iter().all(|i| *i >= FIRST), "{first:?}");
        let title = |s: &mut Session, id: u64| {
            ok(s, "report", json!({ "table": t, "report": id }))["title"].as_str().unwrap().to_owned()
        };
        let (a, b) = (title(&mut s, first[0]), title(&mut s, first[1]));
        let run = json!({ "table": t, "analysis": "distribution", "values": { "column": "Height" } });
        let new = ok(&mut s, "run_form", run)["report"].as_u64().unwrap();
        assert_eq!(ids(&mut s, &t)[0], new);
        assert_eq!((title(&mut s, first[0]), title(&mut s, first[1])), (a.clone(), b.clone()));

        // A changed option leaves it the same report.
        let switch = ok(&mut s, "report_options", json!({ "table": t, "report": first[0] }))["switches"][0].clone();
        let set = json!({ "table": t, "report": first[0], "key": switch["key"], "on": switch["on"] == false });
        assert_eq!(ok(&mut s, "set_report_option", set)["report"], first[0]);
        assert_eq!(ids(&mut s, &t)[1..3], first[..2]);

        // Removed, it is gone, not replaced by the next one; Undo brings it back.
        ok(&mut s, "close_report", json!({ "table": t, "report": first[0] }));
        assert_eq!(ids(&mut s, &t)[..2], [new, first[1]]);
        let gone = outside(&mut s, "close_report", &json!({ "table": t, "report": first[0] })).unwrap_err();
        assert_eq!(gone.to_string(), "This report was removed.");
        assert_eq!(title(&mut s, first[1]), b);
        ok(&mut s, "undo", json!({ "table": t }));
        assert_eq!(ids(&mut s, &t)[..3], [new, first[0], first[1]]);

        // Lists and nested edits name reports the same way.
        let key = ok(&mut s, "project_attach", json!({ "tables": [t] }))["project"].clone();
        let tile = json!({ "op": "add_report", "table": t, "report": first[1] });
        let board = ok(&mut s, "dashboard_new", json!({ "project": key, "name": "All", "tiles": [tile] }));
        assert_eq!(board["tiles"][0]["title"].as_str(), Some(b.as_str()), "{board}");
    }

    /// Of two equal reports, the one that changes keeps its own id, and one
    /// that comes to equal another does too.
    #[test]
    fn equal_reports_are_told_apart_by_place() {
        let mut s = Session::default();
        let t = ok(&mut s, "open_sample", json!({ "name": PLANTS }))["tables"][0]["id"].as_str().unwrap().to_owned();
        let run = json!({ "table": t, "analysis": "distribution", "values": { "column": "Height" } });
        ok(&mut s, "run_form", run.clone());
        ok(&mut s, "run_form", run);
        let before = ids(&mut s, &t);
        for report in [before[1], before[0]] {
            let switch = ok(&mut s, "report_options", json!({ "table": t, "report": report }))["switches"][0].clone();
            let set = json!({ "table": t, "report": report, "key": switch["key"], "on": switch["on"] == false });
            assert_eq!(ok(&mut s, "set_report_option", set)["report"], report);
            assert_eq!(ids(&mut s, &t), before);
        }
    }
}

//! The project tree's folders on the iPhone ([`app_model::project::ProjectFolder`]):
//! folders and the tables, reports, dashboards and notebooks in them, made,
//! renamed, nested, removed and filled as on the desktop.
//!
//! A folder is named by its path: the positions of the folders leading to
//! it, from the top (`[0, 2]` is the third folder in the first). An item is
//! named by a key: `table:<table id in the file>`, `report:<lasting id>`,
//! `dashboard:<id>` or `notebook:<name>`.
//!
//! `folder_edit` takes `op`: `new` (`parent` path, empty for the top;
//! `name`), `rename` (`path`, `name`), `remove` (`path`; what it held moves
//! up a level), `move_item` (`item`, `to`: a path, or null for no folder)
//! and `move_folder` (`path`, `to`: the new parent's path, empty for the top).
//!
//! A folder names a report by its position in its table's list, as project
//! files do. Reports run, removed or put back since the positions were last
//! matched to the table move them ([`shifted`], by the reports' lasting ids).

use std::collections::BTreeMap;

use app_model::project::{FolderItem, ProjectFolder, TableId};
use serde_json::{Value, json};

use super::super::bad;
use super::super::project::{Member, key, parts, parts_mut, project_json};
use crate::{AgentResult, Session};

/// The ids of each member table's reports, by open table id.
pub(crate) fn report_ids(session: &Session, members: &[Member]) -> BTreeMap<String, Vec<u64>> {
    members.iter().map(|m| (m.table.clone(), session.phone_report_ids.of(&m.table))).collect()
}

/// `folders` with each report's position in `was` (the tables' report ids
/// when the positions were last matched) replaced by its position in `now`;
/// removed reports are left out.
pub(crate) fn shifted(
    folders: &[ProjectFolder],
    members: &[Member],
    was: &BTreeMap<String, Vec<u64>>,
    now: &BTreeMap<String, Vec<u64>>,
) -> Vec<ProjectFolder> {
    let position = |table: &TableId, index: usize| -> Option<usize> {
        let m = members.iter().find(|m| &m.id == table)?;
        let now = now.get(&m.table)?;
        match was.get(&m.table) {
            Some(was) => now.iter().position(|id| Some(id) == was.get(index)),
            None => (index < now.len()).then_some(index),
        }
    };
    folders
        .iter()
        .map(|f| ProjectFolder {
            name: f.name.clone(),
            folders: shifted(&f.folders, members, was, now),
            items: f
                .items
                .iter()
                .filter_map(|item| match item {
                    FolderItem::Report { table, index } => {
                        position(table, *index).map(|index| FolderItem::Report { table: table.clone(), index })
                    }
                    other => Some(other.clone()),
                })
                .collect(),
        })
        .collect()
}

/// Bring project `k`'s folders up to date with its tables' reports.
fn sync(session: &mut Session, k: &str) -> AgentResult<()> {
    let p = parts(session, k)?;
    let now = report_ids(session, &p.members);
    let folders = shifted(&p.shell.folders, &p.members, &p.report_ids, &now);
    let p = parts_mut(session, k)?;
    p.shell.folders = folders;
    p.report_ids = now;
    Ok(())
}

/// `item`'s key; `id` is a report's lasting id.
fn item_key(item: &FolderItem, id: Option<u64>) -> String {
    match item {
        FolderItem::Table(t) => format!("table:{}", t.as_str()),
        FolderItem::Report { table, index } => {
            id.map_or_else(|| format!("report:{}:{index}", table.as_str()), |id| format!("report:{id}"))
        }
        FolderItem::Dashboard(d) => format!("dashboard:{}", d.as_str()),
        FolderItem::Notebook(n) => format!("notebook:{n}"),
    }
}

/// Every item the project has, in tree order: each table, then its
/// reports; dashboards; notebooks. Each with its key, kind, label and the
/// open table (for tables and reports).
fn all_items(session: &Session, k: &str) -> AgentResult<Vec<(FolderItem, Value)>> {
    let p = parts(session, k)?;
    let mut out = Vec::new();
    for m in &p.members {
        let Some(doc) = session.document(&m.table) else { continue };
        let t = &doc.project.table;
        let item = FolderItem::Table(m.id.clone());
        out.push((
            item.clone(),
            json!({ "key": item_key(&item, None), "kind": "table", "label": t.name(), "table": m.table }),
        ));
        let ids = session.phone_report_ids.of(&m.table);
        for (i, r) in doc.project.reports.iter().enumerate() {
            let title = app_model::report_cache::title(r, t, &doc.project.rows);
            let item = FolderItem::Report { table: m.id.clone(), index: i };
            out.push((
                item.clone(),
                json!({ "key": item_key(&item, ids.get(i).copied()), "kind": "report", "label": title, "table": m.table, "report": i }),
            ));
        }
    }
    for d in &p.shell.dashboards {
        let item = FolderItem::Dashboard(d.id.clone());
        out.push((
            item.clone(),
            json!({ "key": item_key(&item, None), "kind": "dashboard", "label": d.name, "dashboard": d.id.0 }),
        ));
    }
    for n in &p.shell.notebooks {
        let item = FolderItem::Notebook(n.name.clone());
        out.push((item.clone(), json!({ "key": item_key(&item, None), "kind": "notebook", "label": n.name })));
    }
    Ok(out)
}

fn folder_json(f: &ProjectFolder, path: &[usize], labels: &[(FolderItem, Value)]) -> Value {
    let items: Vec<Value> =
        f.items.iter().filter_map(|i| labels.iter().find(|(item, _)| item == i).map(|(_, v)| v.clone())).collect();
    let folders: Vec<Value> = f
        .folders
        .iter()
        .enumerate()
        .map(|(i, sub)| {
            let mut p = path.to_vec();
            p.push(i);
            folder_json(sub, &p, labels)
        })
        .collect();
    json!({ "name": f.name, "path": path, "items": items, "folders": folders })
}

/// `project_folders`: the folders as a tree, and the items in no folder.
pub(crate) fn show(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let k = key(args)?;
    sync(session, &k)?;
    let labels = all_items(session, &k)?;
    let p = parts(session, &k)?;
    let folders: Vec<Value> = p.shell.folders.iter().enumerate().map(|(i, f)| folder_json(f, &[i], &labels)).collect();
    let placed: Vec<&FolderItem> = p.shell.folders.iter().flat_map(ProjectFolder::all_items).collect();
    let loose: Vec<Value> = labels.iter().filter(|(item, _)| !placed.contains(&item)).map(|(_, v)| v.clone()).collect();
    Ok(json!({ "folders": folders, "loose": loose }))
}

fn path(args: &Value, key: &str) -> AgentResult<Vec<usize>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| {
                v.as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or_else(|| bad(format!("`{key}` is a list of positions")))
            })
            .collect(),
        Some(_) => Err(bad(format!("`{key}` is a list of positions"))),
    }
}

/// The folder list `path` leads into (the top list for an empty path).
fn list_at<'a>(folders: &'a mut Vec<ProjectFolder>, path: &[usize]) -> AgentResult<&'a mut Vec<ProjectFolder>> {
    let mut at = folders;
    for &i in path {
        at = &mut at.get_mut(i).ok_or_else(|| bad("there is no such folder"))?.folders;
    }
    Ok(at)
}

fn folder_at<'a>(folders: &'a mut Vec<ProjectFolder>, path: &[usize]) -> AgentResult<&'a mut ProjectFolder> {
    let (last, parent) = path.split_last().ok_or_else(|| bad("name a folder"))?;
    list_at(folders, parent)?.get_mut(*last).ok_or_else(|| bad("there is no such folder"))
}

fn remove_item(folders: &mut [ProjectFolder], item: &FolderItem) {
    for f in folders {
        f.items.retain(|i| i != item);
        remove_item(&mut f.folders, item);
    }
}

fn name(args: &Value) -> AgentResult<String> {
    let n = super::super::text(args, "name")?.trim();
    if n.is_empty() {
        return Err(bad("a folder needs a name"));
    }
    Ok(n.to_owned())
}

/// `folder_edit`: change the folders (see the module's notes).
pub(crate) fn edit(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let k = key(args)?;
    sync(session, &k)?;
    let known = all_items(session, &k)?;
    let op = super::super::text(args, "op")?;
    let mut folders = parts(session, &k)?.shell.folders.clone();
    match op {
        "new" => list_at(&mut folders, &path(args, "parent")?)?.push(ProjectFolder::new(name(args)?)),
        "rename" => folder_at(&mut folders, &path(args, "path")?)?.name = name(args)?,
        "remove" => {
            let at = path(args, "path")?;
            let (last, parent) = at.split_last().ok_or_else(|| bad("name a folder"))?;
            let list = list_at(&mut folders, parent)?;
            if *last >= list.len() {
                return Err(bad("there is no such folder"));
            }
            let gone = list.remove(*last);
            // What it held moves up a level, in its place.
            for (j, f) in gone.folders.into_iter().enumerate() {
                list.insert(last + j, f);
            }
            if let Some(parent_path) = (!parent.is_empty()).then_some(parent) {
                folder_at(&mut folders, parent_path)?.items.extend(gone.items);
            }
        }
        "move_item" => {
            let item = super::super::text(args, "item")?;
            let item = known.into_iter().find(|(_, shown)| shown["key"] == item).map(|(i, _)| i);
            let item = item.ok_or_else(|| bad("the project has no such item"))?;
            remove_item(&mut folders, &item);
            if args.get("to").is_some_and(|t| !t.is_null()) {
                folder_at(&mut folders, &path(args, "to")?)?.items.push(item);
            }
        }
        "move_folder" => {
            let from = path(args, "path")?;
            let to = path(args, "to")?;
            if to.starts_with(&from) {
                return Err(bad("a folder cannot go inside itself"));
            }
            let (last, parent) = from.split_last().ok_or_else(|| bad("name a folder"))?;
            let list = list_at(&mut folders, parent)?;
            if *last >= list.len() {
                return Err(bad("there is no such folder"));
            }
            let moving = list.remove(*last);
            // Positions after the removed folder move up by one.
            let mut to = to;
            if to.len() > parent.len() && to[..parent.len()] == *parent && to[parent.len()] > *last {
                to[parent.len()] -= 1;
            }
            list_at(&mut folders, &to)?.push(moving);
        }
        other => return Err(bad(format!("unknown folder change {other:?}"))),
    }
    let p = parts_mut(session, &k)?;
    p.shell.folders = folders;
    p.changed = true;
    let mut tree = show(session, &k_args(&k))?;
    tree["project"] = project_json(session, &k)?;
    Ok(tree)
}

fn k_args(k: &str) -> Value {
    json!({ "project": k })
}

//! The iPhone's files, scripts and remaining desktop functions: pictures
//! opened as tables, a report's own row filter and column switcher, assay
//! curve templates, scripts run over a folder of files, the project tree's
//! folders, crash reports, and two form extras (the script a form's
//! settings make, and the report's "Show in report" choices before it runs).
//!
//! | command | arguments | result |
//! |---|---|---|
//! | `image_preview` | `path` | `width`, `height`, `colour`, `pixels`, `large`, `full_allowed`, `reduced` (`[columns, rows]`), `crop` (`[left, top, width, height]`), `thumbnail` (PNG, base64), `thumbnail_size` |
//! | `open_image` | `path`, `channels` (`grey` or `rgb`), `size` (`reduce`, `crop` or `full`), `crop`, `pixel_size` | `tables`, `notes` |
//! | `report_scope` | `table`, `report` | `filter`, `switcher`, `candidates`, `role`, `current`, `columns`, `limits` |
//! | `set_report_scope` | `table`, `report`, optional `filter` (conditions), `switcher` (column names or null), `limits` (`lower`, `upper`, `target`) | the scope |
//! | `switch_report_column` | `table`, `report`, `column` | the scope |
//! | `curve_templates` | | `groups` (`label`, `templates`) |
//! | `run_curve_template` | `table`, `template`, `response`, `x`, … (see [`curves`]) | `report`, `title` |
//! | `batch_start` | `source`, `folder`, `pattern` | `run`, `files` |
//! | `batch_poll` | `run` | `lines`, `done`; when done `files`, `failed`, `stopped`, `seconds`, `table` |
//! | `batch_stop` | `run` | |
//! | `project_folders` | `project` | `folders` (tree), `loose` (items in no folder) |
//! | `folder_edit` | `project`, `op`, … (see [`folders`]) | as `project_folders` |
//! | `crash_reports` | | `reports` (`name`, `text`) |
//! | `remove_crash_reports` | `name` (optional; all when left out) | |
//! | `form_script` | `table`, `analysis`, `values` | `script` |
//! | `form_switches` | `table`, `analysis`, `values` | `switches` (`key`, `label`, `on`) |

mod batch;
#[cfg_attr(not(feature = "ffi"), allow(dead_code))]
pub(crate) mod crash;
mod curves;
pub(crate) mod dashboards;
pub(crate) mod folders;
mod forms;
mod image_open;
mod scope;
#[cfg(test)]
mod tests;

use serde_json::Value;

use super::bad;
use crate::{AgentResult, Session};

pub(crate) use forms::with_switches;

/// The commands of this module.
pub(crate) const COMMANDS: [&str; 16] = [
    "image_preview",
    "open_image",
    "report_scope",
    "set_report_scope",
    "switch_report_column",
    "curve_templates",
    "run_curve_template",
    "batch_start",
    "batch_poll",
    "batch_stop",
    "project_folders",
    "folder_edit",
    "crash_reports",
    "remove_crash_reports",
    "form_script",
    "form_switches",
];

/// Run one of [`COMMANDS`].
pub(crate) fn call(session: &mut Session, command: &str, args: &Value) -> AgentResult<Value> {
    match command {
        "image_preview" => image_open::preview(args),
        "open_image" => image_open::open(session, args),
        "report_scope" => scope::show(session, args),
        "set_report_scope" => scope::set(session, args),
        "switch_report_column" => scope::switch(session, args),
        "curve_templates" => Ok(curves::list()),
        "run_curve_template" => curves::run(session, args),
        "batch_start" => batch::start(args),
        "batch_poll" => batch::poll(session, args),
        "batch_stop" => batch::stop(args),
        "project_folders" => folders::show(session, args),
        "folder_edit" => folders::edit(session, args),
        "crash_reports" => crash::list(),
        "remove_crash_reports" => crash::remove(args),
        "form_script" => forms::script(session, args),
        "form_switches" => forms::switches(session, args),
        other => Err(bad(format!("unknown command {other:?}"))),
    }
}

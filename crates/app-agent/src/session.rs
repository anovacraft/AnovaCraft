//! A self-contained session: the open tables held by a program without the
//! application window (the `anovacraft-mcp` helper, the App Intents bridge).

use serde_json::Value;
use stat_script::{DocumentChange, OpenDocument, Workspace};

use crate::{AgentResult, Context, Outcome, Policy, call_tool, table_id};

/// Open tables, the current one, and the script of the changes made.
#[derive(Debug, Clone, Default)]
pub struct Session {
    documents: Vec<OpenDocument>,
    active: Option<usize>,
    next_key: u64,
    journal: Vec<String>,
    /// Before each change: the tool, the open tables, the current one and
    /// the journal length, for undo.
    history: Vec<(String, Vec<OpenDocument>, Option<usize>, usize)>,
    /// No copies for [`history`](Self::history): the iPhone app undoes
    /// through its own edit history, so copies of every open table would only
    /// take memory.
    no_history: bool,
    /// File and code permissions.
    pub policy: Policy,
    /// For the iPhone app ([`crate::phone`]): how many reports were run on
    /// each table (by id) since it was opened or saved; they are its first
    /// reports, newest first.
    pub(crate) phone_added: std::collections::BTreeMap<String, usize>,
    /// For the iPhone app: each open project's parts beyond its tables
    /// (dashboards, notes, notebooks, folders), by project key
    /// ([`crate::phone::project`]).
    pub(crate) phone_projects: std::collections::BTreeMap<String, crate::phone::project::ProjectParts>,
    /// For the iPhone app: how each derived table (by id) was made, its
    /// sources named by their ids in this session ([`crate::phone`]'s Data
    /// menu).
    pub(crate) phone_lineage: std::collections::BTreeMap<String, app_model::project::TableLineage>,
    /// For the iPhone app: undo and redo of data edits, and which tables
    /// changed since they were opened or saved ([`crate::phone::editing`]).
    pub(crate) phone_edits: crate::phone::editing::Edits,
    /// For the iPhone app: the working table of each dashboard report tile
    /// opened live (its table's data, the dashboard's filtered rows and the
    /// tile's report), by `project/dashboard/tile`
    /// ([`crate::phone::dashboards`]).
    pub(crate) phone_tiles: std::collections::BTreeMap<String, String>,
    /// For the iPhone app: each dashboard's undo and redo steps, by
    /// `project/dashboard` ([`crate::phone::extras::dashboards`]).
    pub(crate) phone_dashboard_history:
        std::collections::BTreeMap<String, crate::phone::extras::dashboards::History>,
    /// For the iPhone app: the lasting id of each open table's reports
    /// ([`crate::phone::report_ids`]).
    pub(crate) phone_report_ids: crate::phone::report_ids::ReportIds,
}

/// How many changes undo can go back.
const UNDO_LIMIT: usize = 20;

impl Session {
    /// An empty session with `policy`.
    #[must_use]
    pub fn new(policy: Policy) -> Self {
        Self { next_key: 1, policy, ..Self::default() }
    }

    /// Keep no copies of the open tables for the `undo` tool (the iPhone app
    /// undoes through its own edit history).
    pub(crate) fn without_undo_history(&mut self) {
        self.no_history = true;
        self.history.clear();
    }

    /// A session with copies of the tables `ids` and nothing else, to try a
    /// step in.
    pub(crate) fn scratch<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> Self {
        let ids: Vec<&String> = ids.into_iter().collect();
        let documents: Vec<OpenDocument> =
            self.documents.iter().filter(|d| ids.contains(&&table_id(d.key))).cloned().collect();
        Self {
            active: documents.len().checked_sub(1),
            documents,
            next_key: self.next_key,
            policy: self.policy.clone(),
            phone_lineage: self.phone_lineage.clone(),
            ..Self::default()
        }
    }

    /// The open tables, in the order they were opened.
    #[must_use]
    pub fn documents(&self) -> &[OpenDocument] {
        &self.documents
    }

    /// The Rhai statements of the changes made so far.
    #[must_use]
    pub fn script(&self) -> &[String] {
        &self.journal
    }

    /// Run a tool and apply its changes: a changed table replaces the open
    /// one, a new table opens (and becomes current).
    ///
    /// # Errors
    /// As [`call_tool`].
    pub fn call(&mut self, name: &str, args: &Value) -> AgentResult<Outcome> {
        if name == crate::UNDO_TOOL {
            return self.undo();
        }
        let workspace = Workspace { documents: self.documents.clone(), active: self.active };
        let outcome = call_tool(name, args, Context { workspace, policy: &self.policy, journal: &self.journal })?;
        Ok(self.apply(name, outcome))
    }

    /// Apply the changes of `outcome`, made by `name` (a tool, or a script
    /// the iPhone app ran outside [`call`](Self::call)): a changed table
    /// replaces the open one, a new table opens (and becomes current).
    pub(crate) fn apply(&mut self, name: &str, mut outcome: Outcome) -> Outcome {
        if !outcome.changes.is_empty() && !self.no_history {
            self.history.push((name.to_owned(), self.documents.clone(), self.active, self.journal.len()));
            if self.history.len() > UNDO_LIMIT {
                self.history.remove(0);
            }
        }
        let mut opened = Vec::new();
        for change in std::mem::take(&mut outcome.changes) {
            match change {
                DocumentChange::New { project } => {
                    let key = self.next_key.max(1);
                    self.next_key = key + 1;
                    opened.push((table_id(key), project.table.name().to_owned()));
                    self.documents.push(OpenDocument { key, project: *project });
                    self.active = Some(self.documents.len() - 1);
                }
                DocumentChange::Changed { key, project, .. } => {
                    if let Some(i) = self.documents.iter().position(|d| d.key == key) {
                        self.documents[i].project = *project;
                        self.active = Some(i);
                    }
                }
            }
        }
        outcome.note_new_tables(&opened);
        if !outcome.script.is_empty() {
            self.journal.push(outcome.script.clone());
        }
        outcome
    }

    /// Put the open tables back as they were before the most recent change.
    fn undo(&mut self) -> AgentResult<Outcome> {
        let Some((tool, documents, active, journal)) = self.history.pop() else {
            return Err(crate::AgentError::InvalidArguments("there is nothing to undo".into()));
        };
        self.documents = documents;
        self.active = active;
        self.journal.truncate(journal);
        Ok(Outcome::read(
            format!("Undid the last change ({tool}). {} table(s) open.", self.documents.len()),
            serde_json::json!({ "undone": tool, "tables": self.documents.len() }),
        ))
    }

    /// Add `project` as a new open table and make it current; returns its id.
    pub fn add_project(&mut self, project: app_model::Project) -> String {
        let key = self.next_key.max(1);
        self.next_key = key + 1;
        self.documents.push(OpenDocument { key, project });
        self.active = Some(self.documents.len() - 1);
        table_id(key)
    }

    /// Add `project` as an open table without making it current (a working
    /// copy the iPhone app shows inside a dashboard); returns its id.
    pub(crate) fn add_working_copy(&mut self, project: app_model::Project) -> String {
        let key = self.next_key.max(1);
        self.next_key = key + 1;
        self.documents.push(OpenDocument { key, project });
        if self.active.is_none() {
            self.active = Some(self.documents.len() - 1);
        }
        table_id(key)
    }

    /// The open table with id `id`.
    #[must_use]
    pub fn document(&self, id: &str) -> Option<&OpenDocument> {
        self.documents.iter().find(|d| table_id(d.key) == id)
    }

    /// The open table with id `id`, to change in place (the iPhone app's
    /// data edits, which keep their own undo history, and row states).
    pub(crate) fn document_mut(&mut self, id: &str) -> Option<&mut OpenDocument> {
        self.documents.iter_mut().find(|d| table_id(d.key) == id)
    }

    /// Put back open tables as a snapshot held them (the iPhone app's undo
    /// of a step made through [`Session::call`]): each listed table
    /// replaces the open one with its key, or opens again if it was closed.
    pub(crate) fn restore_documents(&mut self, documents: Vec<OpenDocument>) {
        for doc in documents {
            match self.documents.iter_mut().find(|d| d.key == doc.key) {
                Some(open) => *open = doc,
                None => {
                    self.next_key = self.next_key.max(doc.key + 1);
                    self.documents.push(doc);
                }
            }
        }
        if self.active.is_none() && !self.documents.is_empty() {
            self.active = Some(self.documents.len() - 1);
        }
    }

    /// Close the open tables named in `ids` (unknown ids are ignored); the
    /// undo history is cleared, since it may hold the closed tables.
    pub fn close(&mut self, ids: &[String]) {
        let before = self.documents.len();
        self.documents.retain(|d| !ids.contains(&table_id(d.key)));
        if self.documents.len() != before {
            self.history.clear();
            self.active = if self.documents.is_empty() { None } else { Some(self.documents.len() - 1) };
        }
    }

    /// Open a project or data file directly (the App Intents bridge opens the
    /// file the user picked, which may lie outside the policy's folders).
    ///
    /// # Errors
    /// The file cannot be read.
    pub fn open_path(&mut self, path: &std::path::Path) -> AgentResult<Vec<String>> {
        let opened = app_model::files::open_path(path).map_err(crate::AgentError::Failed)?;
        let mut ids = Vec::new();
        for o in opened {
            let key = self.next_key.max(1);
            self.next_key = key + 1;
            ids.push(table_id(key));
            let project = match o {
                app_model::file_formats::Opened::Project(p) => *p,
                app_model::file_formats::Opened::Table(table, _) => app_model::Project {
                    rows: stat_data::RowStateManager::new(table.n_rows()),
                    table,
                    reports: Vec::new(),
                    origin: None,
                    external: None,
                    scripts: Vec::new(),
                },
            };
            self.documents.push(OpenDocument { key, project });
            self.active = Some(self.documents.len() - 1);
        }
        Ok(ids)
    }
}

#[cfg(test)]
mod tests;

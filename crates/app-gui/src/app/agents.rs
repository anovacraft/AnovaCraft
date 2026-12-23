//! AI agents: the in-app MCP server (Settings ▸ AI agents).
//!
//! When it is on, the application serves the `app_agent` tools at
//! `http://127.0.0.1:<port>/mcp` (see `app_mcp::start_http`: bearer token,
//! loopback only, requests from web pages refused) on a small tokio runtime
//! of its own. Each tool call is handed to this window's thread and run
//! between frames on copies of the open tables, exactly as a script run is
//! (`script_workspace`, `apply_script_run`): data edits become one undoable
//! step, new tables open as new tabs, reports appear in the results. Calls
//! wait while a script or notebook cell runs. A tool that reads or writes
//! files asks the person first (unless they turned that off or allowed it
//! for the session), and files stay inside the chosen folders.

use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Instant;

use app_agent::{AgentError, AgentResult, Outcome, Policy, Safety};
use app_mcp::{AgentServer, Backend, BoxFuture, Discovery, HttpOptions, HttpServer};

use super::*;

/// A tool call waiting for this window's thread.
#[derive(Debug)]
pub(super) struct AgentRequest {
    /// The client's own name for itself (such as "claude-code").
    client: Option<String>,
    /// The tool.
    name: String,
    /// Its arguments.
    args: serde_json::Value,
    /// Where the outcome goes.
    reply: tokio::sync::oneshot::Sender<AgentResult<Outcome>>,
}

/// The [`Backend`] the server calls: it posts each call to the window and
/// waits for the outcome.
struct WindowBackend {
    policy: Arc<Mutex<Policy>>,
    sender: Mutex<mpsc::Sender<AgentRequest>>,
    ctx: egui::Context,
}

impl Backend for WindowBackend {
    fn policy(&self) -> Policy {
        self.policy.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn call(&self, client: Option<String>, name: String, args: serde_json::Value) -> BoxFuture<AgentResult<Outcome>> {
        let (reply, answer) = tokio::sync::oneshot::channel();
        let sent = self
            .sender
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(AgentRequest { client, name, args, reply })
            .is_ok();
        self.ctx.request_repaint();
        Box::pin(async move {
            if !sent {
                return Err(AgentError::Failed("AnovaCraft is closing".into()));
            }
            answer
                .await
                .unwrap_or_else(|_| Err(AgentError::Failed("AnovaCraft closed before the tool finished".into())))
        })
    }
}

/// The running server and what agents have done.
#[derive(Debug, Default)]
pub(super) struct AgentHost {
    runtime: Option<tokio::runtime::Runtime>,
    server: Option<HttpServer>,
    /// Port and token the server was started with (or tried, when it failed).
    started: Option<(u16, String)>,
    policy: Arc<Mutex<Policy>>,
    requests: Option<mpsc::Receiver<AgentRequest>>,
    queue: VecDeque<AgentRequest>,
    /// A call waiting for the person to allow file access.
    asking: Option<AgentRequest>,
    /// File access allowed for the rest of this session.
    files_allowed: bool,
    /// Rhai statements of the agents' changes, in order.
    journal: Vec<String>,
    /// Data edits agents made, for their undo tool: the document and its
    /// revisions just before and right after the edit (undo only while
    /// nobody edited since).
    undoable: Vec<AgentEdit>,
    /// The last client to call, and when.
    last: Option<(String, Instant)>,
    /// Tool calls answered since the server started.
    calls: usize,
    /// Why the server is not running although it is turned on.
    error: Option<String>,
    /// The AI agents window is open.
    pub(super) window_open: bool,
    /// The sandboxed helper asked for the server: it runs for the rest of
    /// this run whatever the setting says.
    pub(super) for_helper: bool,
    /// Folders the helper asked for that the person has not confirmed yet.
    pub(super) folder_asks: Vec<PathBuf>,
    /// The helper asked for scripts (`--allow-scripts`) and the person has
    /// not answered yet.
    pub(super) scripts_ask: bool,
    /// When the shared folder was last checked for a request.
    polled: Option<Instant>,
    /// Bookmarked folders have been opened again this run.
    restored: bool,
    /// A file call the person allowed while a script ran: it runs once the
    /// script has finished.
    approved: Option<AgentRequest>,
    /// The port while it is being dragged or typed (applied when done).
    port_draft: Option<u16>,
}

impl Drop for AgentHost {
    fn drop(&mut self) {
        self.stop();
    }
}

impl AgentHost {
    /// The endpoint URL while the server runs.
    pub(super) fn url(&self) -> Option<String> {
        self.server.as_ref().map(HttpServer::url)
    }

    /// Who used the server last and when, while it runs.
    pub(super) fn last_client(&self) -> Option<(&str, Instant)> {
        self.last.as_ref().map(|(c, t)| (c.as_str(), *t))
    }

    fn stop(&mut self) {
        let server = self.server.take();
        if let Some(server) = &server {
            server.stop();
            Discovery::remove();
        }
        if let Some(runtime) = self.runtime.take() {
            // Wait (briefly) until the port is let go, so a restart on the
            // same port can bind it.
            if let Some(server) = server {
                runtime.block_on(async {
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), server.stopped()).await;
                });
            }
            runtime.shutdown_background();
        }
        self.requests = None;
        for request in self.queue.drain(..).chain(self.asking.take()).chain(self.approved.take()) {
            let _ = request.reply.send(Err(AgentError::Failed("AI agent access was turned off".into())));
        }
        self.started = None;
    }

    fn start(&mut self, ctx: &egui::Context, port: u16, token: &str) {
        self.stop();
        self.started = Some((port, token.to_owned()));
        self.error = None;
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("anovacraft-agents")
            .enable_all()
            .build()
        {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(format!("could not start: {e}"));
                return;
            }
        };
        let (sender, receiver) = mpsc::channel();
        let backend = WindowBackend { policy: Arc::clone(&self.policy), sender: Mutex::new(sender), ctx: ctx.clone() };
        let server = AgentServer::new(Arc::new(backend));
        // Tests use any free port, so several test apps can run at once.
        let port = if cfg!(test) { 0 } else { port };
        let options = HttpOptions { port, token: token.to_owned() };
        let bound = runtime.block_on(async {
            // An old listener on this port may take a moment to close.
            let mut tries = 0;
            loop {
                match app_mcp::start_http(server.clone(), options.clone()).await {
                    Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && tries < 10 => {
                        tries += 1;
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                    }
                    result => break result,
                }
            }
        });
        match bound {
            Ok(server) => {
                let found = Discovery { url: server.url(), token: token.to_owned(), pid: std::process::id() };
                if !cfg!(test) {
                    let _ = found.write();
                }
                self.server = Some(server);
                self.runtime = Some(runtime);
                self.requests = Some(receiver);
                self.calls = 0;
            }
            Err(e) => {
                self.error = Some(format!("could not listen on port {port}: {e}"));
                runtime.shutdown_background();
            }
        }
    }
}

/// The folders agents may use: the chosen ones, or the default folder
/// (created once a run: this is called every frame, and a folder the user
/// deletes is not made again behind their back).
fn agent_folders(settings: &app_model::settings::AgentSettings) -> Vec<PathBuf> {
    static DEFAULT: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    if !settings.folders.is_empty() {
        return settings.folders.clone();
    }
    DEFAULT
        .get_or_init(|| app_agent::default_folder().filter(|d| cfg!(test) || std::fs::create_dir_all(d).is_ok()))
        .iter()
        .cloned()
        .collect()
}

/// A tool's title and safety class.
fn tool_info(name: &str, policy: &Policy) -> Option<(&'static str, Safety)> {
    app_agent::tool_specs(policy).into_iter().find(|s| s.name == name).map(|s| (s.title, s.safety))
}

/// A client's name as people know it.
fn client_name(client: Option<&str>) -> String {
    match client {
        Some("claude-code") => "Claude Code".to_owned(),
        Some("claude-ai") | Some("claude-desktop") => "Claude".to_owned(),
        Some(name) if !name.trim().is_empty() => name.trim().to_owned(),
        _ => "An AI agent".to_owned(),
    }
}

/// The path or file name in a tool's arguments, for the confirmation.
fn file_argument(args: &serde_json::Value) -> String {
    ["path", "folder", "name"]
        .iter()
        .find_map(|k| args.get(*k).and_then(serde_json::Value::as_str))
        .unwrap_or("a file")
        .to_owned()
}

impl StatsApp {
    /// Start, stop or restart the server to match the settings, then run the
    /// calls that arrived. Called once per frame.
    pub(super) fn agents_frame(&mut self, ctx: &egui::Context) {
        if !self.agents.restored {
            self.agents.restored = true;
            #[cfg(target_os = "macos")]
            crate::macos_bookmarks::restore_folders(&self.settings.agents.folders);
        }
        self.poll_helper_requests(ctx);
        let wanted = self.settings.agents.server || self.agents.for_helper;
        if wanted && self.settings.agents.token.is_empty() {
            self.settings.agents.token = app_mcp::new_token();
            if let Err(e) = save_settings(&self.settings) {
                self.error(format!("The AI agents token could not be saved: {e}"));
            }
        }
        let config = (self.settings.agents.port, self.settings.agents.token.clone());
        match (wanted, self.agents.started.as_ref()) {
            (true, Some(started)) if *started == config => {}
            (true, _) => self.agents.start(ctx, config.0, &config.1),
            (false, Some(_)) => self.agents.stop(),
            (false, None) => {}
        }
        self.agent_folder_asks(ctx);
        if self.agents.requests.is_none() {
            return;
        }
        *self.agents.policy.lock().unwrap_or_else(PoisonError::into_inner) =
            Policy { folders: agent_folders(&self.settings.agents), allow_scripts: self.settings.agents.scripts };
        if let Some(requests) = &self.agents.requests {
            self.agents.queue.extend(requests.try_iter());
        }
        // One call per frame, and none while a script changes the tables.
        if self.agents.asking.is_none() && !self.any_script_running() {
            if let Some(request) = self.agents.approved.take() {
                let policy = self.agents.policy.lock().unwrap_or_else(PoisonError::into_inner).clone();
                self.run_agent_request(request, &policy);
            } else if let Some(request) = self.agents.queue.pop_front() {
                let policy = self.agents.policy.lock().unwrap_or_else(PoisonError::into_inner).clone();
                let files = tool_info(&request.name, &policy).is_some_and(|(_, s)| s == Safety::Files);
                if files && self.settings.agents.confirm_files && !self.agents.files_allowed {
                    self.agents.asking = Some(request);
                } else {
                    self.run_agent_request(request, &policy);
                }
                if !self.agents.queue.is_empty() {
                    ctx.request_repaint();
                }
            }
        }
        self.agent_confirmation(ctx);
    }

    /// Run one tool call on the open tables and merge what it changed.
    fn run_agent_request(&mut self, request: AgentRequest, policy: &Policy) {
        let AgentRequest { client, name, args, reply } = request;
        let who = client_name(client.as_deref());
        self.agents.last = Some((who.clone(), Instant::now()));
        self.agents.calls += 1;
        if name == app_agent::UNDO_TOOL {
            let result = self.undo_agent_edit();
            let _ = reply.send(result);
            return;
        }
        let before: Vec<u64> = self.documents.iter().map(|d| d.id).collect();
        let revisions: Vec<(u64, u64)> = self.documents.iter().map(|d| (d.id, d.revision)).collect();
        let workspace = self.script_workspace();
        let context = app_agent::Context { workspace, policy, journal: &self.agents.journal };
        let mut result = app_agent::call_tool(&name, &args, context);
        if let Ok(outcome) = &mut result {
            let changes = std::mem::take(&mut outcome.changes);
            if !changes.is_empty() {
                let edited: Vec<u64> = changes
                    .iter()
                    .filter_map(|c| match c {
                        stat_script::DocumentChange::Changed { key, edits, .. } if !edits.is_empty() => Some(*key),
                        _ => None,
                    })
                    .collect();
                let notes = self.apply_script_run(WorkspaceRun { result: Ok(()), changes });
                for id in edited {
                    if let Some(doc) = self.documents.iter().find(|d| d.id == id) {
                        let before = revisions.iter().find(|(d, _)| *d == id).map_or(u64::MAX, |r| r.1);
                        self.agents.undoable.push(AgentEdit { document: id, before, after: doc.revision });
                    }
                }
                let opened: Vec<(String, String)> = self
                    .documents
                    .iter()
                    .filter(|d| !before.contains(&d.id))
                    .map(|d| (app_agent::table_id(d.id), d.table.name().to_owned()))
                    .collect();
                outcome.note_new_tables(&opened);
                if !notes.is_empty() {
                    self.info(format!("{who}: {}", notes.join(" ")));
                }
            }
            if !outcome.script.is_empty() {
                self.agents.journal.push(outcome.script.clone());
            }
        }
        self.script_revisions.clear();
        self.script_reports.clear();
        let _ = reply.send(result);
    }

    /// The undo tool: undo the last data edit an agent made, with the app's
    /// own Undo, if that table has not been edited since.
    fn undo_agent_edit(&mut self) -> Result<app_agent::Outcome, app_agent::AgentError> {
        let Some(AgentEdit { document: id, before, after: revision }) = self.agents.undoable.pop() else {
            return Err(app_agent::AgentError::InvalidArguments(
                "no data edit by an agent is left to undo; row states, reports and new tables are for the person to change".into(),
            ));
        };
        let Some(index) = self.documents.iter().position(|d| d.id == id) else {
            return Err(app_agent::AgentError::Failed("the table that edit changed is no longer open".into()));
        };
        if self.documents[index].revision != revision {
            self.agents.undoable.clear();
            return Err(app_agent::AgentError::Failed(
                "the table has been edited since; ask the person to use Edit ▸ Undo".into(),
            ));
        }
        let previous = self.active;
        self.active = index;
        // The table's own undo: never the app's "bring back a removed dashboard".
        self.undo_redo_data(true);
        self.active = previous;
        let name = self.documents[index].table.name().to_owned();
        let now = self.documents[index].revision;
        if now == revision {
            return Err(app_agent::AgentError::Failed(format!("could not undo the edit to {name:?}")));
        }
        // The agent's edit just before this one, if nothing came between,
        // is now the table's last edit again.
        if let Some(last) = self.agents.undoable.iter_mut().rev().find(|e| e.document == id) {
            if last.after == before {
                last.after = now;
            }
        }
        self.agents.journal.push(format!("// undo the last edit to {}", app_agent::table_id(id)));
        Ok(app_agent::Outcome {
            text: format!("Undid the last agent edit to {name:?}; Edit ▸ Redo puts it back."),
            data: serde_json::json!({ "table": app_agent::table_id(id), "undone": true }),
            images: Vec::new(),
            changes: Vec::new(),
            script: String::new(),
        })
    }

    /// In the sandboxed (Mac App Store) build, look once a second for a
    /// request from the helper in the shared folder.
    fn poll_helper_requests(&mut self, ctx: &egui::Context) {
        if !cfg!(target_os = "macos") || !app_mcp::sandbox::sandboxed() {
            return;
        }
        let Some(dir) = app_mcp::sandbox::group_dir() else { return };
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        if self.agents.polled.is_some_and(|t| t.elapsed().as_millis() < 900) {
            return;
        }
        self.agents.polled = Some(Instant::now());
        if let Some(request) = app_mcp::sandbox::FolderRequest::take_from(&dir) {
            self.helper_request(ctx, &request.folders, request.allow_scripts);
        }
    }

    /// The helper asked for the server, for `folders` and (`scripts`) for
    /// running scripts: serve for the rest of this run, and ask about the
    /// folders not allowed yet and about scripts unless already answered.
    pub(super) fn helper_request(&mut self, ctx: &egui::Context, folders: &[PathBuf], scripts: bool) {
        self.agents.for_helper = true;
        let mut allowed = self.settings.agents.folders.clone();
        allowed.extend(self.agents.folder_asks.iter().cloned());
        let new = app_mcp::sandbox::folders_to_ask(folders, &allowed);
        let ask_scripts = scripts && !self.settings.agents.scripts && !self.settings.agents.helper_scripts_declined;
        if !new.is_empty() || (ask_scripts && !self.agents.scripts_ask) {
            self.agents.folder_asks.extend(new);
            self.agents.scripts_ask |= ask_scripts;
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        }
        ctx.request_repaint();
    }

    /// Ask the person to confirm, in the system's folder picker, each folder
    /// the helper named (the picker opens on the folder, so one click
    /// allows it; the folder is kept for later runs), and whether the
    /// assistant may run scripts (remembered either way).
    fn agent_folder_asks(&mut self, ctx: &egui::Context) {
        if self.agents.folder_asks.is_empty() && !self.agents.scripts_ask {
            return;
        }
        let mut allow = None;
        let mut skip = None;
        let mut scripts = None;
        crate::dialog_window::DialogWindow::new("AI agent access")
            .collapsible(false)
            .resizable(false)
            .centred()
            .show(ctx, |ui| {
                if !self.agents.folder_asks.is_empty() {
                    ui.label(
                        "An AI assistant set up with AnovaCraft's helper asks to use these folders. \
                         macOS lets AnovaCraft open a folder only after you confirm it: Allow opens the \
                         folder picker on that folder; click Open there.",
                    );
                    ui.add_space(6.0);
                }
                for (i, folder) in self.agents.folder_asks.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(folder.display().to_string()).monospace());
                        if ui.button("Allow…").clicked() {
                            allow = Some(i);
                        }
                        if ui.button("Not now").clicked() {
                            skip = Some(i);
                        }
                    });
                }
                if self.agents.scripts_ask {
                    if !self.agents.folder_asks.is_empty() {
                        ui.add_space(8.0);
                    }
                    ui.label(
                        "The assistant's set-up also asks to run scripts: Rhai code it writes, which can \
                         change data and read and write files in the folders AnovaCraft may use.",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Allow scripts").clicked() {
                            scripts = Some(true);
                        }
                        if ui.button("Don't allow scripts").clicked() {
                            scripts = Some(false);
                        }
                    });
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Your answers are remembered; change them in Settings ▸ AI agents.").weak().small(),
                );
            });
        if let Some(on) = scripts {
            self.agents.scripts_ask = false;
            if on {
                self.settings.agents.scripts = true;
            } else {
                self.settings.agents.helper_scripts_declined = true;
            }
            self.settings_changed(ctx);
        }
        if let Some(i) = skip {
            self.agents.folder_asks.remove(i);
        }
        let Some(i) = allow else { return };
        let asked = self.agents.folder_asks[i].clone();
        let Some(picked) = crate::file_io::pick_folder_at("Allow AI agents to use this folder", &asked) else {
            return;
        };
        self.agents.folder_asks.remove(i);
        self.allow_agent_folder(ctx, picked);
    }

    /// Add `folder` (just picked by the person) to the agents' folders and
    /// keep it open in later runs.
    fn allow_agent_folder(&mut self, ctx: &egui::Context, folder: PathBuf) {
        #[cfg(target_os = "macos")]
        crate::macos_bookmarks::remember_folder(&folder);
        if !self.settings.agents.folders.contains(&folder) {
            self.settings.agents.folders.push(folder);
            self.settings_changed(ctx);
        }
    }

    /// Ask before an agent reads or writes a file.
    fn agent_confirmation(&mut self, ctx: &egui::Context) {
        let Some(request) = &self.agents.asking else { return };
        let policy = self.agents.policy.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let title = tool_info(&request.name, &policy).map_or("Use a file", |(t, _)| t);
        let who = client_name(request.client.as_deref());
        let file = file_argument(&request.args);
        #[derive(PartialEq)]
        enum Answer {
            Allow,
            AllowAll,
            Deny,
        }
        let mut answer = None;
        crate::dialog_window::DialogWindow::new("Allow file access?")
            .collapsible(false)
            .resizable(false)
            .centred()
            .show(ctx, |ui| {
                ui.label(format!("{who} asks to “{}”:", title.to_lowercase()));
                ui.label(RichText::new(&file).monospace());
                ui.add_space(4.0);
                let folders: Vec<String> = policy.folders.iter().map(|f| f.display().to_string()).collect();
                ui.label(RichText::new(format!("Agents can only use files in {}.", folders.join(", "))).weak().small());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Allow").clicked() {
                        answer = Some(Answer::Allow);
                    }
                    if ui.button("Allow for this session").clicked() {
                        answer = Some(Answer::AllowAll);
                    }
                    if ui.button("Don't allow").clicked() {
                        answer = Some(Answer::Deny);
                    }
                });
            });
        let Some(answer) = answer else { return };
        let Some(request) = self.agents.asking.take() else { return };
        if answer == Answer::Deny {
            let _ = request.reply.send(Err(AgentError::NotAllowed("the person using AnovaCraft declined".into())));
            return;
        }
        if answer == Answer::AllowAll {
            self.agents.files_allowed = true;
        }
        // A script or notebook cell started while the question was open:
        // the call waits for it, as calls in the queue do.
        if self.any_script_running() {
            self.agents.approved = Some(request);
            ctx.request_repaint();
            return;
        }
        self.run_agent_request(request, &policy);
    }

    /// The status bar's note while agents are connected; clicking it opens
    /// the AI agents window.
    pub(super) fn agents_status(&self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        if self.agents.url().is_none() {
            return;
        }
        let text = match self.agents.last_client() {
            Some((who, when)) if when.elapsed().as_secs() < 600 => format!("● {who} connected"),
            _ => "● AI agents on".to_owned(),
        };
        let response = ui
            .add(egui::Label::new(RichText::new(text).small()).sense(egui::Sense::click()))
            .on_hover_text("AI agents can work with the open tables. Click for the settings.");
        if response.clicked() {
            actions.push(Action::AgentsWindow);
        }
        ui.separator();
    }

    /// The AI agents window: turn the server on or off, its port, token,
    /// folders and permissions, and how to connect a client.
    pub(super) fn agents_window(&mut self, ctx: &egui::Context) {
        if !self.agents.window_open {
            return;
        }
        let mut open = true;
        let mut changed = false;
        let mut copy = None;
        crate::dialog_window::DialogWindow::new("AI agents")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .centred()
            .show(ctx, |ui| {
                ui.label(
                    "AI assistants that support the Model Context Protocol (Claude Desktop, Claude Code and \
                     others) can open data, run analyses and read the reports in this window. Data edits \
                     they make can be undone with Edit ▸ Undo.",
                );
                ui.add_space(6.0);
                changed |= ui
                    .add(crate::dialog_kit::CheckBox::new(&mut self.settings.agents.server, "Let AI agents work with the open tables"))
                    .on_hover_text("Off by default. Only programs on this computer that know the token can connect.")
                    .changed();
                if self.agents.for_helper && !self.settings.agents.server {
                    ui.label(
                        RichText::new("On for this run: an assistant's helper started it.").weak().small(),
                    );
                }
                match (&self.agents.url(), &self.agents.error) {
                    (Some(url), _) => {
                        ui.label(RichText::new(format!("Listening at {url}")).weak().small());
                        let used = match self.agents.last_client() {
                            Some((who, when)) => {
                                format!("Last used by {who} {} ago; {} tool call(s).", ago(when), self.agents.calls)
                            }
                            None => "No agent has connected yet.".to_owned(),
                        };
                        ui.label(RichText::new(used).weak().small());
                    }
                    (None, Some(error)) if self.settings.agents.server => {
                        ui.colored_label(ui.visuals().error_fg_color, format!("The server {error}."));
                    }
                    _ => {}
                }
                ui.add_space(8.0);
                ui.label(RichText::new("Connection").strong());
                ui.horizontal(|ui| {
                    ui.label("Port");
                    // The server moves to the new port once the drag or
                    // typing is over, not at every value passed.
                    let draft = self.agents.port_draft.get_or_insert(self.settings.agents.port);
                    let r = ui.add(egui::DragValue::new(draft).range(1024..=65535));
                    if !(r.dragged() || r.has_focus()) {
                        let port = self.agents.port_draft.take().unwrap_or(self.settings.agents.port);
                        if port != self.settings.agents.port {
                            self.settings.agents.port = port;
                            changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Token");
                    let token = &self.settings.agents.token;
                    let shown = if token.len() > 4 { format!("••••••••{}", &token[token.len() - 4..]) } else { "—".into() };
                    ui.label(RichText::new(shown).monospace());
                    if ui.small_button("Copy").on_hover_text("Copy the token").clicked() {
                        copy = Some(self.settings.agents.token.clone());
                    }
                    if ui
                        .small_button("New token")
                        .on_hover_text("Make a new token; agents set up with the old one can no longer connect")
                        .clicked()
                    {
                        self.settings.agents.token = app_mcp::new_token();
                        changed = true;
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Files").strong());
                ui.label(
                    RichText::new("Agents can read and write files only in these folders.").weak().small(),
                );
                let shown_folders = agent_folders(&self.settings.agents);
                let mut remove = None;
                for (i, folder) in shown_folders.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(folder.display().to_string()).monospace().small());
                        if !self.settings.agents.folders.is_empty() && ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    self.settings.agents.folders.remove(i);
                    changed = true;
                }
                if ui.button("Add folder…").clicked() {
                    if let Some(folder) = crate::file_io::pick_folder("Folder AI agents may use") {
                        #[cfg(target_os = "macos")]
                        crate::macos_bookmarks::remember_folder(&folder);
                        if !self.settings.agents.folders.contains(&folder) {
                            self.settings.agents.folders.push(folder);
                            changed = true;
                        }
                    }
                }
                changed |= ui
                    .add(crate::dialog_kit::CheckBox::new(&mut self.settings.agents.confirm_files, "Ask before an agent reads or writes a file"))
                    .changed();
                let scripts_before = self.settings.agents.scripts;
                changed |= ui
                    .add(crate::dialog_kit::CheckBox::new(&mut self.settings.agents.scripts, "Let agents run scripts"))
                    .on_hover_text(
                        "Offer the run_script tool, which runs Rhai code the agent writes. Scripts can change \
                         data and read and write files anywhere this app can.",
                    )
                    .changed();
                if self.settings.agents.scripts != scripts_before {
                    // A choice made here is the answer the helper would ask for.
                    self.settings.agents.helper_scripts_declined = !self.settings.agents.scripts;
                }
                ui.add_space(8.0);
                ui.label(RichText::new("Connect an assistant").strong());
                let url = self
                    .agents
                    .url()
                    .unwrap_or_else(|| format!("http://127.0.0.1:{}/mcp", self.settings.agents.port));
                let token = self.settings.agents.token.clone();
                ui.horizontal(|ui| {
                    ui.label("Claude Code:");
                    if ui.small_button("Copy command").clicked() {
                        copy = Some(format!(
                            "claude mcp add --transport http anovacraft {url} --header \"Authorization: Bearer {token}\""
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Claude Desktop and other assistants:");
                    if ui.small_button("Copy configuration").clicked() {
                        copy = Some(desktop_config());
                    }
                });
                ui.label(
                    RichText::new(
                        "The configuration starts AnovaCraft itself as a relay (mcp connect), which finds this \
                         window while the setting above is on.",
                    )
                    .weak()
                    .small(),
                );
                if !self.agents.journal.is_empty() {
                    ui.add_space(8.0);
                    if ui
                        .button("Copy agents' steps as a script")
                        .on_hover_text("A Rhai script that repeats the changes agents made")
                        .clicked()
                    {
                        copy = Some(self.agents.journal.join("\n"));
                    }
                }
            });
        if let Some(text) = copy {
            ctx.copy_text(text);
            self.info("Copied.");
        }
        if changed {
            self.settings_changed(ctx);
        }
        if !open {
            self.agents.window_open = false;
        }
    }
}

/// How long ago `when` was, roughly.
fn ago(when: Instant) -> String {
    let s = when.elapsed().as_secs();
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min", s / 60),
        _ => format!("{} h", s / 3600),
    }
}

/// The MCP client configuration (Claude Desktop's `claude_desktop_config.json`
/// form) that starts this program as the relay (`AnovaCraft mcp connect`),
/// so no separate helper needs to be installed.
fn desktop_config() -> String {
    serde_json::to_string_pretty(&desktop_config_json(std::env::current_exe().ok().as_deref())).unwrap_or_default()
}

/// [`desktop_config`] for the program at `exe`.
fn desktop_config_json(exe: Option<&std::path::Path>) -> serde_json::Value {
    let command = exe.map_or_else(|| "AnovaCraft".to_owned(), |p| p.display().to_string());
    serde_json::json!({ "mcpServers": { "anovacraft": { "command": command, "args": ["mcp", "connect"] } } })
}

#[cfg(test)]
mod config_tests {
    use super::desktop_config_json;

    /// Assistants start the application itself in agent mode: the bundles
    /// carry no separate helper.
    #[test]
    fn the_configuration_starts_this_program_as_the_relay() {
        let exe = std::path::Path::new("/Applications/AnovaCraft.app/Contents/MacOS/AnovaCraft");
        let config = desktop_config_json(Some(exe));
        let server = &config["mcpServers"]["anovacraft"];
        assert_eq!(server["command"], exe.display().to_string());
        assert_eq!(server["args"], serde_json::json!(["mcp", "connect"]));
    }
}

/// A data edit an agent made, for its undo tool.
#[derive(Debug, Clone, Copy)]
struct AgentEdit {
    /// The edited document.
    document: u64,
    /// Its revision just before the edit.
    before: u64,
    /// Its revision right after the edit (or after undoing the edit that
    /// followed it).
    after: u64,
}

//! Settings ▸ AI agents: the in-app MCP server. A real MCP client, on a
//! thread of its own, calls tools while the window runs frames.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult, ClientConfig};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use serde_json::{Value, json};

use super::*;

/// What the client thread reports: each call's text and whether it failed.
type Replies = mpsc::Receiver<Vec<(String, bool)>>;

/// Connect to `url` with `token` on a thread of its own and make `calls`.
fn client(url: String, token: String, calls: Vec<(&'static str, Value)>) -> Replies {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async move {
            let transport = StreamableHttpClientTransport::from_config(
                StreamableHttpClientTransportConfig::with_uri(url).auth_header(token),
            );
            let client = ClientConfig::default().serve(transport).await.unwrap();
            let mut replies = Vec::new();
            for (name, args) in calls {
                let mut request = CallToolRequestParams::new(name);
                request.arguments = args.as_object().cloned();
                let result: CallToolResult = client.call_tool(request).await.unwrap();
                let text = serde_json::to_value(&result.content).unwrap()[0]["text"].as_str().unwrap_or("").to_owned();
                replies.push((text, result.is_error == Some(true)));
            }
            let _ = client.cancel().await;
            let _ = send.send(replies);
        });
    });
    receive
}

/// Run frames until the client thread reports (at most 60 s).
fn wait(gui: &mut Gui, replies: &Replies) -> Vec<(String, bool)> {
    let start = Instant::now();
    loop {
        gui.harness.step();
        if let Ok(r) = replies.try_recv() {
            gui.run();
            return r;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "the agent's calls did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Turn the server on from Settings ▸ AI agents; returns its URL and token.
fn turn_on(gui: &mut Gui) -> (String, String) {
    gui.app_mut().settings_open = true;
    gui.run();
    gui.click("AI agents…");
    assert!(gui.app().agents.window_open);
    let tick = |n: &Node<'_>| {
        n.role() == Role::CheckBox && n.label().as_deref() == Some("Let AI agents work with the open tables")
    };
    gui.harness.get_by(tick).simulate_click();
    gui.run();
    let url = gui.app().agents.url().expect("the server runs once turned on");
    let token = gui.app().settings.agents.token.clone();
    assert_eq!(token.len(), 32, "a token is made when the server is first turned on");
    (url, token)
}

/// The server is off until turned on; an agent's analysis then lands in the
/// window's results as a report, its data edit is one undoable step, and
/// the status bar names the agent.
#[test]
fn an_agent_works_on_the_open_tables() {
    let mut gui = Gui::with_sample("Norris");
    assert!(gui.app().agents.url().is_none(), "off by default");
    let (url, token) = turn_on(&mut gui);
    let reports_before = gui.app().documents[0].reports.len();
    let first = |gui: &Gui| gui.app().documents[0].table.column(1).unwrap().cell_text(0);
    let original = first(&gui);
    let replies = client(
        url,
        token,
        vec![
            ("list_tables", json!({})),
            (
                "run_analysis",
                json!({ "analysis": "linear-model", "settings": { "response": "Reading", "predictors": ["Reference"] } }),
            ),
            ("edit_data", json!({ "edits": [{ "op": "set_cell", "row": 0, "column": "Reading", "value": 12345.5 }] })),
        ],
    );
    let replies = wait(&mut gui, &replies);
    assert!(replies.iter().all(|(_, failed)| !failed), "{replies:?}");
    assert!(replies[0].0.contains("Norris"), "{}", replies[0].0);
    let doc = &gui.app().documents[0];
    assert_eq!(doc.reports.len(), reports_before + 1, "the agent's report is in the window");
    assert_eq!(doc.table.column(1).unwrap().name, "Reading");
    assert_eq!(first(&gui), "12345.5", "the agent's edit is in the table");
    assert!(gui.painted_text().iter().any(|t| t.contains("connected")), "the status bar names the agent");
    gui.grid(vec![GridRequest::Undo]);
    assert_eq!(first(&gui), original, "Edit ▸ Undo takes the edit back");

    // Turning it off stops the server.
    gui.app_mut().settings.agents.server = false;
    gui.run();
    assert!(gui.app().agents.url().is_none());
}

/// An agent's undo takes back its own last data edit, and refuses once the
/// person has edited that table since; a type change lands in place.
#[test]
fn an_agent_undoes_its_own_edit() {
    let mut gui = Gui::with_sample("Norris");
    let (url, token) = turn_on(&mut gui);
    let first = |gui: &Gui| gui.app().documents[0].table.column(1).unwrap().cell_text(0);
    let original = first(&gui);
    let replies = client(
        url.clone(),
        token.clone(),
        vec![
            ("edit_data", json!({ "edits": [{ "op": "set_cell", "row": 0, "column": "Reading", "value": 777 }] })),
            ("undo", json!({})),
            ("undo", json!({})),
            ("edit_data", json!({ "edits": [{ "op": "set_type", "column": "Reading", "type": "text" }] })),
        ],
    );
    let replies = wait(&mut gui, &replies);
    assert!(!replies[0].1 && !replies[1].1, "{replies:?}");
    assert!(replies[2].1, "nothing more to undo: {}", replies[2].0);
    assert!(!replies[3].1, "{}", replies[3].0);
    assert_eq!(first(&gui), original, "the agent's edit was undone");
    let reading = gui.app().documents[0].table.column(1).unwrap().clone();
    assert_eq!(reading.kind(), stat_data::ColumnKind::Text, "the type changed in place");
    // The person edits the table; the agent's undo then leaves it alone.
    gui.grid(vec![GridRequest::Undo]);
    let replies = wait(&mut gui, &client(url, token, vec![("undo", json!({}))]));
    assert!(replies[0].1, "refused after the person's edit: {}", replies[0].0);
}

/// An agent undoes two edits in a row, each in turn; the person's menus
/// stay on the table they were using.
#[test]
fn an_agent_undoes_two_edits_in_turn() {
    let mut gui = Gui::with_sample("Norris");
    let plant = app_model::sample::catalog().iter().position(|s| s.name.starts_with("Plant growth")).unwrap();
    gui.perform(Action::OpenSample(plant));
    let shown = gui.app().active;
    assert_ne!(shown, 0);
    let (url, token) = turn_on(&mut gui);
    let first = |gui: &Gui| gui.app().documents[0].table.column(1).unwrap().cell_text(0);
    let original = first(&gui);
    let norris = app_agent::table_id(gui.app().documents[0].id);
    let edit = |v: f64| {
        ("edit_data", json!({ "table": norris, "edits": [{ "op": "set_cell", "row": 0, "column": "Reading", "value": v }] }))
    };
    let replies = client(url, token, vec![("list_tables", json!({})), edit(777.0), edit(888.0), ("undo", json!({})), ("undo", json!({}))]);
    let replies = wait(&mut gui, &replies);
    assert!(replies.iter().all(|(_, failed)| !failed), "{replies:?}");
    assert_eq!(first(&gui), original, "both edits were undone");
    assert_eq!(gui.app().active, shown, "the person's table stays the command target");
}

/// Reading or writing a file asks first; "Don't allow" refuses the call.
#[test]
fn file_access_asks_first() {
    let dir = temp_dir("agents-files");
    let mut gui = Gui::with_sample("Norris");
    gui.app_mut().settings.agents.folders = vec![dir.clone()];
    let (url, token) = turn_on(&mut gui);
    let replies = client(url.clone(), token.clone(), vec![("save_table", json!({ "path": "norris.csv" }))]);
    let start = Instant::now();
    while !gui.shows("Don't allow") {
        gui.harness.step();
        assert!(start.elapsed() < Duration::from_secs(60), "no question was asked");
        std::thread::sleep(Duration::from_millis(5));
    }
    gui.click("Don't allow");
    let replies = wait(&mut gui, &replies);
    assert!(replies[0].1, "refused: {}", replies[0].0);
    assert!(!dir.join("norris.csv").exists());

    // Allowed, the file is written in the chosen folder.
    let replies = client(url, token, vec![("save_table", json!({ "path": "norris.csv" }))]);
    let start = Instant::now();
    while !gui.shows("Allow") {
        gui.harness.step();
        assert!(start.elapsed() < Duration::from_secs(60), "no question was asked");
        std::thread::sleep(Duration::from_millis(5));
    }
    gui.click("Allow");
    let replies = wait(&mut gui, &replies);
    assert!(!replies[0].1, "{}", replies[0].0);
    assert!(dir.join("norris.csv").is_file());
}

/// The App Store build's helper asks for folders and scripts: the server
/// starts for the run, and each folder not yet allowed is offered for
/// confirmation (Allow… opens the folder picker and the confirmed folder
/// joins the agents' folders, Not now drops the ask); scripts are asked
/// about once and the answer is remembered.
#[test]
fn helper_folder_requests_are_confirmed_in_the_picker() {
    let mut gui = Gui::start();
    // Paths as an assistant's configuration names them (they need not exist).
    let base = PathBuf::from("/Users/you/Documents");
    let (data, other, third) = (base.join("Survey data"), base.join("Lab results"), base.join("Field trials"));
    gui.app_mut().settings.agents.folders = vec![data.clone()];
    let ctx = gui.harness.ctx.clone();
    gui.app_mut().helper_request(&ctx, &[data.join("2024"), other.clone(), third.clone()], true);
    gui.run();
    assert!(gui.app().agents.for_helper, "the server runs for the helper");
    assert!(gui.app().agents.url().is_some(), "the server started although the setting is off");
    assert!(!gui.app().settings.agents.server, "the setting itself is unchanged");
    assert_eq!(gui.app().agents.folder_asks, [other.clone(), third.clone()], "an allowed folder's subfolder is not asked");
    assert!(gui.shows(&other.display().to_string()), "the folder is named");
    assert!(gui.app().agents.scripts_ask, "--allow-scripts is asked about");
    gui.shot("agents-helper-folders");

    crate::file_io::test_save_answer::set(Some(other.clone()));
    // One Allow… per folder: the first is Other's.
    gui.harness.get_all_by_label("Allow…").next().expect("an Allow button").simulate_click();
    gui.run();
    assert_eq!(gui.app().settings.agents.folders, [data.clone(), other]);
    assert_eq!(gui.app().agents.folder_asks, [third]);

    gui.click("Not now");
    gui.run();
    assert!(gui.app().agents.folder_asks.is_empty());
    assert!(gui.shows("AI agent access"), "still open for the scripts question");

    gui.click("Don't allow scripts");
    gui.run();
    assert!(!gui.app().settings.agents.scripts);
    assert!(gui.app().settings.agents.helper_scripts_declined, "the answer is remembered");
    assert!(!gui.shows("AI agent access"), "the prompt closes");
    // Asked again by a later run of the helper: no question this time.
    gui.app_mut().helper_request(&ctx, &[], true);
    gui.run();
    assert!(!gui.app().agents.scripts_ask);

    // Allowing turns the setting on.
    gui.app_mut().settings.agents.helper_scripts_declined = false;
    gui.app_mut().helper_request(&ctx, &[], true);
    gui.run();
    gui.click("Allow scripts");
    gui.run();
    assert!(gui.app().settings.agents.scripts);
}

/// Turning the server off lets go of its port at once, so turning it on
/// again (or a new token) can listen on the same port.
#[test]
fn turning_off_frees_the_port() {
    let mut gui = Gui::with_sample("Norris");
    let (url, _) = turn_on(&mut gui);
    let address = url.trim_start_matches("http://").trim_end_matches("/mcp").to_owned();
    gui.app_mut().settings.agents.server = false;
    gui.run();
    assert!(gui.app().agents.url().is_none());
    std::net::TcpListener::bind(&address).expect("the old port is free once the server is off");
}

/// Allowing a file call while a script runs keeps it waiting until the
/// script has finished, so the script's changes land in its own table.
#[test]
fn a_file_call_allowed_during_a_script_waits_for_it() {
    let dir = temp_dir("agents-script");
    let mut gui = Gui::with_sample("Norris");
    gui.app_mut().settings.agents.folders = vec![dir.clone()];
    let (url, token) = turn_on(&mut gui);
    let replies = client(url, token, vec![("save_table", json!({ "path": "norris.csv" }))]);
    let start = Instant::now();
    while !gui.shows("Allow") {
        gui.harness.step();
        assert!(start.elapsed() < Duration::from_secs(60), "no question was asked");
        std::thread::sleep(Duration::from_millis(5));
    }
    let ctx = gui.harness.ctx.clone();
    let source = "let n = 0; for i in 0..3000000 { n += 1; } let t = current_table(); t.set_cell(0, \"Reading\", 4321.5);";
    gui.app_mut().run_script(&ctx, source.to_owned(), None);
    assert!(gui.app().any_script_running());
    let tables = gui.app().documents.len();
    gui.click("Allow");
    let replies = wait(&mut gui, &replies);
    assert!(!replies[0].1, "{}", replies[0].0);
    let start = Instant::now();
    while gui.app().any_script_running() {
        gui.harness.step();
        assert!(start.elapsed() < Duration::from_secs(120), "the script did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
    gui.run();
    gui.run();
    assert_eq!(gui.app().documents.len(), tables, "no separate table opened");
    assert_eq!(gui.app().documents[0].table.column(1).unwrap().cell_text(0), "4321.5");
}

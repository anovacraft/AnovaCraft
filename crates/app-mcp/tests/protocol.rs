//! The server spoken to as an MCP client would: over HTTP with a token, and
//! over stdio through the `anovacraft-mcp` program (directly and relaying to
//! the HTTP server).

use std::sync::Arc;

use app_agent::Policy;
use app_mcp::{AgentServer, HttpOptions, SessionBackend, new_token, start_http};
use rmcp::model::{CallToolRequestParams, ClientConfig, GetPromptRequestParams, ReadResourceRequestParams};
use rmcp::service::RunningService;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::{StreamableHttpClientTransport, TokioChildProcess};
use rmcp::{RoleClient, ServiceExt};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn call(name: &str, args: Value) -> CallToolRequestParams {
    let mut p = CallToolRequestParams::new(name.to_owned());
    p.arguments = args.as_object().cloned();
    p
}

fn text(result: &rmcp::model::CallToolResult) -> String {
    serde_json::to_value(&result.content).unwrap()[0]["text"].as_str().unwrap_or_default().to_owned()
}

/// Open a sample, fit a model and read it back: the whole agent workflow.
async fn workflow(client: &RunningService<RoleClient, ClientConfig>) {
    let tools = client.list_tools(None).await.unwrap().tools;
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert!(names.contains(&"run_analysis") && names.contains(&"get_report"), "{names:?}");
    assert!(!names.contains(&"run_script"), "scripts are off unless allowed");
    let describe = tools.iter().find(|t| t.name == "describe_table").unwrap();
    assert_eq!(describe.annotations.as_ref().unwrap().read_only_hint, Some(true));

    let opened = client.call_tool(call("open_sample", json!({ "name": "Norris" }))).await.unwrap();
    assert_ne!(opened.is_error, Some(true), "{}", text(&opened));
    let run = client
        .call_tool(call(
            "run_analysis",
            json!({ "analysis": "linear-model", "settings": { "response": "Reading", "predictors": ["Reference"] } }),
        ))
        .await
        .unwrap();
    assert_ne!(run.is_error, Some(true), "{}", text(&run));
    let report = client.call_tool(call("get_report", json!({ "report": 0 }))).await.unwrap();
    assert!(text(&report).contains("Reference"), "{}", text(&report));

    // Errors come back as tool results the agent can read.
    let bad = client.call_tool(call("run_analysis", json!({ "analysis": "no-such-kind" }))).await.unwrap();
    assert_eq!(bad.is_error, Some(true));
    assert!(text(&bad).contains("no-such-kind"), "{}", text(&bad));

    let resource =
        client.read_resource(ReadResourceRequestParams::new("anovacraft://reference/analyses")).await.unwrap();
    assert!(serde_json::to_string(&resource).unwrap().contains("control-chart"));
    let prompts = client.list_prompts(None).await.unwrap().prompts;
    assert!(prompts.iter().any(|p| p.name == "design-experiment"));
    let mut request = GetPromptRequestParams::new("explore-table");
    request.arguments = Some(serde_json::Map::new());
    let prompt = client.get_prompt(request).await.unwrap();
    assert!(serde_json::to_string(&prompt).unwrap().contains("describe_table"));
}

fn server() -> AgentServer {
    AgentServer::new(Arc::new(SessionBackend::new(Policy::default())))
}

async fn http_client(url: &str, token: &str) -> RunningService<RoleClient, ClientConfig> {
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(url.to_owned()).auth_header(token.to_owned()),
    );
    ClientConfig::default().serve(transport).await.unwrap()
}

/// A raw HTTP POST to the endpoint, returning the status line.
async fn raw_post(address: std::net::SocketAddr, headers: &str) -> String {
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let request = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).await.unwrap();
    reply.lines().next().unwrap_or_default().to_owned()
}

#[tokio::test]
async fn http_endpoint_serves_the_tools_with_the_token_only() {
    let token = new_token();
    let http = start_http(server(), HttpOptions { port: 0, token: token.clone() }).await.unwrap();
    assert!(http.address.ip().is_loopback());

    let client = http_client(&http.url(), &token).await;
    workflow(&client).await;
    client.cancel().await.unwrap();

    // No token, a wrong token, or a web page's Origin: refused.
    assert!(raw_post(http.address, "").await.contains("401"));
    assert!(raw_post(http.address, "Authorization: Bearer wrong\r\n").await.contains("401"));
    let from_page =
        raw_post(http.address, &format!("Authorization: Bearer {token}\r\nOrigin: https://example.com\r\n")).await;
    assert!(from_page.contains("403"), "{from_page}");

    http.stop();
    http.stopped().await;
}

fn helper() -> tokio::process::Command {
    tokio::process::Command::new(env!("CARGO_BIN_EXE_anovacraft-mcp"))
}

#[tokio::test]
async fn stdio_helper_serves_the_tools() {
    let folder = std::env::temp_dir().join(format!("anovacraft-mcp-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut command = helper();
    command.arg("--folder").arg(&folder);
    let client = ClientConfig::default().serve(TokioChildProcess::new(command).unwrap()).await.unwrap();
    workflow(&client).await;
    // Files go to the allowed folder.
    let saved = client.call_tool(call("save_table", json!({ "path": "norris.csv" }))).await.unwrap();
    assert_ne!(saved.is_error, Some(true), "{}", text(&saved));
    assert!(folder.join("norris.csv").is_file());
    let outside = client.call_tool(call("save_table", json!({ "path": "/tmp/../etc/x.csv" }))).await.unwrap();
    assert_eq!(outside.is_error, Some(true));
    client.cancel().await.unwrap();
    let _ = std::fs::remove_dir_all(&folder);
}

#[tokio::test]
async fn stdio_relay_reaches_the_http_endpoint() {
    let token = new_token();
    let http = start_http(server(), HttpOptions { port: 0, token: token.clone() }).await.unwrap();
    let mut command = helper();
    command.args(["connect", "--url", &http.url(), "--token", &token]);
    let client = ClientConfig::default().serve(TokioChildProcess::new(command).unwrap()).await.unwrap();
    workflow(&client).await;
    client.cancel().await.unwrap();
    http.stop();
}

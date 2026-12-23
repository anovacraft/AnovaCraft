//! # app-mcp
//!
//! A [Model Context Protocol](https://modelcontextprotocol.io) server that
//! offers the [`app_agent`] tools to AI agents (Claude Desktop, Claude Code
//! and other MCP clients). It runs in two ways:
//!
//! - **The `anovacraft-mcp` helper** (stdio): the client starts it as a
//!   child process. It keeps its own [`app_agent::Session`], so it works
//!   without the application window. Files are read and written only in
//!   the folders given with `--folder`; `run_script` is offered only with
//!   `--allow-scripts`.
//! - **The application's server** (Streamable HTTP on `127.0.0.1`): turned
//!   on in Settings ▸ AI agents. Agents then work on the tables open in the
//!   window, and every change is one undoable step. Requests must carry the
//!   bearer token shown in Settings, and requests from web pages (with an
//!   `Origin` header) are refused. `anovacraft-mcp connect` relays a stdio
//!   client to it.
//! - **Inside the Mac App Store build** the helper is sandboxed and cannot
//!   open the folders it is given, so it asks the application for them and
//!   relays to its server, starting the application when needed (see
//!   [`sandbox`]).
//!
//! The tools, resources and prompts are the same either way; see
//! [`AgentServer`].

pub mod cli;
mod bridge;
mod discovery;
mod handler;
mod http;
mod prompts;
mod resources;
pub mod sandbox;

pub use bridge::run_bridge;
pub use discovery::{Discovery, discovery_path};
pub use handler::{AgentServer, Backend, BoxFuture, SessionBackend};
pub use http::{HttpOptions, HttpServer, new_token, start_http};

use rmcp::ServiceExt;

/// Any error from serving.
pub type ServeError = Box<dyn std::error::Error + Send + Sync>;

/// Serve `server` on standard input and output until the client closes it.
///
/// # Errors
/// The client did not complete the handshake, or the connection failed.
pub async fn serve_stdio(server: AgentServer) -> Result<(), ServeError> {
    let running = server.serve(rmcp::transport::stdio()).await?;
    running.waiting().await?;
    Ok(())
}

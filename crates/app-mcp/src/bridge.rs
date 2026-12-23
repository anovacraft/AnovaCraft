//! `anovacraft-mcp connect`: a stdio server that relays every request to the
//! application's HTTP endpoint, for clients that only start stdio servers
//! (and for the App Store build, whose sandbox does not let other programs
//! start its helper).

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, ClientConfig, GetPromptRequestParams, GetPromptResponse,
    ListPromptsResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ServerConfig,
};
use rmcp::service::{Peer, RequestContext, ServiceError};
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::{ErrorData, RoleClient, RoleServer, ServerHandler, ServiceExt};

use crate::ServeError;
use crate::handler::INSTRUCTIONS;

#[derive(Clone)]
struct Relay {
    app: Peer<RoleClient>,
    info: ServerConfig,
}

impl std::fmt::Debug for Relay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Relay").finish_non_exhaustive()
    }
}

fn relayed(e: ServiceError) -> ErrorData {
    match e {
        ServiceError::McpError(data) => data,
        other => ErrorData::internal_error(format!("AnovaCraft did not answer: {other}"), None),
    }
}

impl ServerHandler for Relay {
    fn get_info(&self) -> ServerConfig {
        self.info.clone()
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        self.app.list_tools(request).await.map_err(relayed)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.app.call_tool_once(request).await.map_err(relayed)
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        self.app.list_resources(request).await.map_err(relayed)
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        self.app.read_resource_once(request).await.map_err(relayed)
    }

    async fn list_prompts(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        self.app.list_prompts(request).await.map_err(relayed)
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        self.app.get_prompt_once(request).await.map_err(relayed)
    }
}

/// Relay standard input and output to the application at `url` with
/// `token`, until the stdio client closes.
///
/// # Errors
/// The application cannot be reached or refused the token.
pub async fn run_bridge(url: &str, token: &str) -> Result<(), ServeError> {
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(url.to_owned()).auth_header(token.to_owned()),
    );
    let app = ClientConfig::default().serve(transport).await?;
    let remote = app.peer().peer_info();
    let mut info = ServerConfig::new(remote.as_ref().map(|i| i.capabilities.clone()).unwrap_or_default())
        .with_instructions(
            remote.as_ref().and_then(|i| i.instructions.clone()).unwrap_or_else(|| INSTRUCTIONS.to_owned()),
        );
    if let Some(server) = remote.as_ref().and_then(|i| i.server_info.clone()) {
        info = info.with_server_info(server);
    }
    let relay = Relay { app: app.peer().clone(), info };
    let running = relay.serve(rmcp::transport::stdio()).await?;
    running.waiting().await?;
    let _ = app.cancel().await;
    Ok(())
}

//! The localhost Streamable HTTP endpoint the application serves.
//!
//! It listens on `127.0.0.1` only, answers at `/mcp`, and refuses any
//! request that lacks `Authorization: Bearer <token>`, carries a `Host` other
//! than a loopback name, or carries an `Origin` header (web pages send one,
//! MCP clients do not), so neither other computers nor web pages open in a
//! browser can reach it.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::AgentServer;

/// Where and how to listen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpOptions {
    /// Port on 127.0.0.1 (0 picks a free one).
    pub port: u16,
    /// The bearer token clients must send.
    pub token: String,
}

/// A running endpoint. Dropping it does not stop it; call [`Self::stop`].
#[derive(Debug)]
pub struct HttpServer {
    /// The address it listens on.
    pub address: SocketAddr,
    cancel: CancellationToken,
    task: JoinHandle<()>,
}

impl HttpServer {
    /// The endpoint's URL, as clients are configured with.
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}/mcp", self.address)
    }

    /// Stop listening and close open connections.
    pub fn stop(&self) {
        self.cancel.cancel();
    }

    /// Wait until it has stopped.
    pub async fn stopped(self) {
        let _ = self.task.await;
    }
}

/// A new random bearer token (32 hexadecimal digits from the system's
/// random source, mixed with the time and process).
#[must_use]
pub fn new_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::new();
    for i in 0..2u8 {
        let mut h = RandomState::new().build_hasher();
        h.write_u8(i);
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
        h.write_u32(std::process::id());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

/// Equal strings, compared in time that does not depend on where they differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn check_token(State(token): State<Arc<String>>, request: Request, next: Next) -> Response {
    let given = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or_default();
    if token.is_empty() || !same(given.trim().as_bytes(), token.as_bytes()) {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "AnovaCraft: missing or wrong token",
        )
            .into_response();
    }
    next.run(request).await
}

/// Start serving `server` on 127.0.0.1.
///
/// # Errors
/// The port is in use or cannot be bound.
pub async fn start_http(server: AgentServer, options: HttpOptions) -> std::io::Result<HttpServer> {
    let cancel = CancellationToken::new();
    let config = StreamableHttpServerConfig::default()
        .with_allowed_hosts(["localhost", "127.0.0.1"])
        .enforce_origin_validation()
        .with_cancellation_token(cancel.child_token());
    let service =
        StreamableHttpService::new(move || Ok(server.clone()), Arc::new(LocalSessionManager::default()), config);
    let router = Router::new()
        .route_service("/mcp", service)
        .layer(middleware::from_fn_with_state(Arc::new(options.token), check_token));
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, options.port)).await?;
    let address = listener.local_addr()?;
    let stop = cancel.clone();
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, router).with_graceful_shutdown(async move { stop.cancelled_owned().await }).await;
    });
    Ok(HttpServer { address, cancel, task })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_distinct_and_compared_exactly() {
        let a = new_token();
        let b = new_token();
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert!(same(a.as_bytes(), a.as_bytes()));
        assert!(!same(a.as_bytes(), b.as_bytes()));
        assert!(!same(a.as_bytes(), &a.as_bytes()[1..]));
    }
}

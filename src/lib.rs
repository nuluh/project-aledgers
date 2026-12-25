mod mcp;
mod rest;

use axum::Router;

/// Compose both transports without starting a network listener.
pub fn app() -> Router {
    rest::router().nest_service("/mcp", mcp::service())
}

/// Shared read-only operation used by both interfaces.
fn health() -> &'static str {
    "ok"
}

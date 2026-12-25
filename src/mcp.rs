use rmcp::{
    ServerHandler, tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};

pub(crate) struct AledgeMcp;

#[tool_router]
impl AledgeMcp {
    #[tool(description = "Check whether the aledge.rs backend is responding.")]
    async fn health(&self) -> String {
        crate::health().into()
    }
}

#[tool_handler(name = "aledge.rs")]
impl ServerHandler for AledgeMcp {}

pub(crate) fn service() -> StreamableHttpService<AledgeMcp, LocalSessionManager> {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .enforce_origin_validation();

    StreamableHttpService::new(
        || Ok(AledgeMcp),
        LocalSessionManager::default().into(),
        config,
    )
}

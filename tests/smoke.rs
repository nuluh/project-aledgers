use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn rest_health() {
    let response = aledge::app()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), json!({"status": "ok"}));
}

async fn mcp_request(app: &Router, message: Value) -> Value {
    let request = Request::post("/mcp")
        .header("host", "localhost:8080")
        .header("accept", "application/json, text/event-stream")
        .header("content-type", "application/json")
        .header("mcp-protocol-version", "2025-11-25")
        .body(Body::from(message.to_string()))
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    let reply: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(reply["id"], message["id"]);
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"].clone()
}

#[tokio::test]
async fn mcp_health() {
    let app = aledge::app();
    let info = mcp_request(&app, json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "smoke-test", "version": "0.1.0"}
        }
    })).await;
    assert_eq!(info["serverInfo"]["name"], "aledge.rs");
    assert!(info["capabilities"]["tools"].is_object());

    let tools = mcp_request(&app, json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    })).await;
    assert!(tools["tools"].as_array().unwrap().iter().any(|tool| tool["name"] == "health"));

    let result = mcp_request(&app, json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {"name": "health", "arguments": {}}
    })).await;
    assert_ne!(result["isError"], true);
    assert_eq!(result["content"][0]["text"], "ok");
}

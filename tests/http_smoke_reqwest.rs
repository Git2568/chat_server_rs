// File: tests/http_smoke_reqwest.rs
// Generated: 2026-03-12 11:25:00 +08:00
// Author: Codex (assistant)
// Summary: Optional HTTP smoke test using reqwest (ignored by default).
// Comment: Run in CI on schedule or workflow_dispatch.

use std::net::SocketAddr;
use std::time::Duration;

use reqwest::Client;
use serde_json::Value;

#[tokio::test]
#[ignore]
async fn http_smoke_reqwest() {
    let state = app::default_state();
    let app = app::build_app(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let addr: SocketAddr = listener.local_addr().expect("local addr");

    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_make_service())
            .await
            .expect("serve");
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    let client = Client::new();
    let base = format!("http://{}", addr);

    let health: Value = client
        .get(format!("{}/healthz", base))
        .send()
        .await
        .expect("healthz request")
        .json()
        .await
        .expect("healthz json");
    assert_eq!(health["status"], "ok");

    server.abort();
}

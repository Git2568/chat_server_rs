//! File: crates/app/src/main.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Application entrypoint.
//! Comment: Starts HTTP server for REST endpoints.

use std::net::SocketAddr;
use axum::Router;
use app::{build_app, default_state};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let state = default_state();
    let app: Router = build_app(state);

    let addr: SocketAddr = "0.0.0.0:3000".parse().expect("valid listen addr");
    println!("HTTP listening on {}", addr);

    axum::serve(
        tokio::net::TcpListener::bind(addr).await.expect("bind addr"),
        app.into_make_service(),
    )
        .await
        .expect("serve");
}

//! File: crates/app/src/main.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Application entrypoint.
//! Comment: Starts HTTP server for REST endpoints.

use app::{build_app, default_state};
use axum::Router;
use std::net::SocketAddr;

struct CliConfig {
    database_url: Option<String>,
    listen: Option<String>,
}

fn parse_args() -> CliConfig {
    let mut database_url = None;
    let mut listen = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--database-url" {
            if let Some(value) = args.next() {
                database_url = Some(value);
            }
            continue;
        }
        if let Some(value) = arg.strip_prefix("--database-url=") {
            database_url = Some(value.to_string());
            continue;
        }
        if arg == "--database-url-test" {
            let value = std::env::var("DATABASE_URL_TEST")
                .expect("DATABASE_URL_TEST must be set for --database-url-test");
            database_url = Some(value);
            continue;
        }
        if arg == "--listen" {
            if let Some(value) = args.next() {
                listen = Some(value);
            }
            continue;
        }
        if let Some(value) = arg.strip_prefix("--listen=") {
            listen = Some(value.to_string());
            continue;
        }
        if arg == "--help" || arg == "-h" {
            eprintln!(
                "Usage: chat-server-rs [--database-url URL] [--database-url-test] [--listen ADDR]"
            );
            std::process::exit(0);
        }
    }

    CliConfig {
        database_url,
        listen,
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let cli = parse_args();
    if let Some(database_url) = cli.database_url {
        std::env::set_var("DATABASE_URL", database_url);
    }
    let state = default_state();
    let app: Router = build_app(state);

    let addr: SocketAddr = cli
        .listen
        .unwrap_or_else(|| "0.0.0.0:3000".to_string())
        .parse()
        .expect("valid listen addr");
    println!("HTTP listening on {}", addr);

    axum::serve(
        tokio::net::TcpListener::bind(addr)
            .await
            .expect("bind addr"),
        app.into_make_service(),
    )
    .await
    .expect("serve");
}

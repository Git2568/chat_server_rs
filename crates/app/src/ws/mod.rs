//! File: crates/app/src/ws/mod.rs
//! Summary: Minimal WebSocket entry for the MVP heartbeat path.

pub mod error;
pub mod handler;
pub mod heartbeat;

use axum::{routing::get, Router};

use crate::app_state::SharedState;

pub fn router(state: SharedState) -> Router {
    Router::new().route("/ws", get(handler::ws_upgrade)).with_state(state)
}

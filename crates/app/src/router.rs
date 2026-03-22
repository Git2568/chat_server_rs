//! File: crates/app/src/router.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Application router assembly.
//! Comment: Combine HTTP and WS routes here.

use axum::Router;

use crate::app_state::SharedState;

pub fn app_router(state: SharedState) -> Router {
    crate::http::router(state.clone()).merge(crate::ws::router(state))
}

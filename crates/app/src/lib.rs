//! File: crates/app/src/lib.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Library entry for the app crate to support integration tests.
//! Comment: Keep HTTP wiring here; main.rs should just boot.

use std::sync::Arc;

use axum::Router;

pub mod app_state;
pub mod db;
pub mod domain;
pub mod http;
pub mod infra;
pub mod repo;
pub mod router;
pub mod service;
pub mod ws;

pub use app_state::{AppState, SharedState};

pub fn default_state() -> SharedState {
    Arc::new(AppState::new())
}

pub fn build_app(state: SharedState) -> Router {
    router::app_router(state)
}

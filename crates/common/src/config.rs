//! File: crates/common/src/config.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Configuration structure for the app.
//! Comment: Load from env or file in the app crate.

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub env: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            env: "dev".to_string(),
        }
    }
}

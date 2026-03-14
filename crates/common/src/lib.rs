//! File: crates/common/src/lib.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Shared utilities and types.
//! Comment: Keep this crate small and dependency-light.

pub mod error;
pub mod types;
pub mod config;
pub mod utils;

pub use error::CommonError;
pub use types::UserId;
pub use config::AppConfig;
pub use utils::format_user;

pub fn common_hello() -> String {
    "common: hello".to_string()
}

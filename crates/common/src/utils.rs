//! File: crates/common/src/utils.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Small utility helpers.
//! Comment: Avoid pulling heavy dependencies here.

pub fn format_user(id: u64) -> String {
    format!("user-{}", id)
}

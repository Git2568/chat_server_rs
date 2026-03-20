//! File: crates/protocol/src/event.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Event definitions for real-time updates.
//! Comment: Keep event naming consistent.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventKind {
    Ready,
    MessageCreate,
    HistoryChunk,
    ReadUpdated,
    MessageUpdate,
    MessageDelete,
    PresenceUpdate,
    UserTyping,
}

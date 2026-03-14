//! File: crates/protocol/src/model.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Protocol-level shared models.
//! Comment: Keep minimal and stable.

use common::UserId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserView {
    pub id: UserId,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageView {
    pub id: String,
    pub channel_id: String,
    pub author_id: UserId,
    pub content: String,
    pub seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadyEvent {
    pub user: UserView,
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumedEvent {
    pub session_id: String,
    pub last_seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresenceEvent {
    pub user_id: UserId,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserTypingEvent {
    pub channel_id: String,
    pub user_id: UserId,
    pub is_typing: bool,
}

//! File: crates/protocol/src/server.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Server-to-client protocol structures.
//! Comment: Keep serializable shapes here.
//! Reminder:
//! - ServerEnvelope<T> MUST stay distinct from ClientEnvelope<T>.
//!   Reason: semantics differ; unifying causes null-heavy payloads and loses type-level separation.
//! - Metadata stays semi-flat (req_id/seq/ack_seq) and uses skip-None to keep JSON readable.
//! - MVP supported server ops: hello / ready / heartbeat_ack / message_created / history_chunk / read_updated / error.
//! - Presence/typing/resume stay reserved until later phases.

use crate::error_code::ErrorCode;
use crate::model::MessageView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerOp {
    Hello,
    Ready,
    Resumed,
    HeartbeatAck,
    MessageCreated,
    HistoryChunk,
    ReadUpdated,
    PresenceUpdated,
    UserTyping,
    Error,
}

impl ServerOp {
    pub fn is_mvp_supported(self) -> bool {
        matches!(
            self,
            ServerOp::Hello
                | ServerOp::Ready
                | ServerOp::HeartbeatAck
                | ServerOp::MessageCreated
                | ServerOp::HistoryChunk
                | ServerOp::ReadUpdated
                | ServerOp::Error
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerEnvelope<T> {
    pub op: ServerOp,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub req_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack_seq: Option<i64>,

    pub data: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelloEvent {
    pub heartbeat_interval_ms: u64,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatAck {
    pub last_seq: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageCreatedEvent {
    pub channel_id: u64,
    pub message: MessageView,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryChunkEvent {
    pub channel_id: u64,
    pub messages: Vec<MessageView>,
    pub has_more: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadUpdatedEvent {
    pub channel_id: u64,
    pub user_id: common::UserId,
    pub last_read_seq_in_channel: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEvent {
    pub code: ErrorCode,
    pub message: String,
}

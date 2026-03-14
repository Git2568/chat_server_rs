//! File: crates/protocol/src/client.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Client-to-server protocol structures.
//! Comment: Keep serializable shapes here.
//!
//! Reminder:
//! - ClientEnvelope<T> MUST stay distinct from ServerEnvelope<T>.
//!   Reason: semantics differ; unifying causes null-heavy payloads and loses type-level separation.
//! - Metadata stays semi-flat (req_id/seq/ack_seq) and uses skip-None to keep JSON readable.
//! - JSON examples + compatibility tests + CI automation + TS types are mandatory follow-ups.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientOp {
    Hello,
    Identify,
    Resume,
    Heartbeat,
    SendMessage,
    FetchHistory,
    MarkRead,
    TypingStart,
    TypingStop,
    JoinChannel,
    LeaveChannel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientEnvelope<T> {
    pub op: ClientOp,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub req_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub seq: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ack_seq: Option<i64>,

    pub data: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelloReq {
    pub client_name: String,
    pub client_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentifyReq {
    pub token: String,
    pub client_name: String,
    pub client_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumeReq {
    pub session_id: String,
    pub last_seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatReq {
    pub last_seq: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessageReq {
    pub channel_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FetchHistoryReq {
    pub channel_id: String,
    pub before_seq: Option<i64>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkReadReq {
    pub channel_id: String,
    pub last_read_seq: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypingReq {
    pub channel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinChannelReq {
    pub channel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveChannelReq {
    pub channel_id: String,
}

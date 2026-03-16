//! File: crates/protocol/src/lib.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Protocol root module.
//! Comment: Keep protocol stable; version carefully.
//! Reminder:
//! - DO NOT unify ClientEnvelope<T> and ServerEnvelope<T>.
//! - Keep metadata semi-flat with skip-None serialization (no nested meta object).
//! - Must produce JSON examples, compatibility tests, CI automation, and TS types for clients.

pub mod client;
pub mod server;
pub mod event;
pub mod opcode;
pub mod model;
pub mod error_code;
pub mod channel_type;

pub use client::{ClientEnvelope, ClientOp};
pub use model::MessageView;
pub use model::ChannelView;
pub use opcode::OpCode;
pub use server::{ServerEnvelope, ServerOp};
pub use error_code::ErrorCode;
pub use channel_type::ChannelType;

pub fn protocol_hello() -> String {
    "protocol: hello".to_string()
}

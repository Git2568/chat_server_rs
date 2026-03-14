//! File: crates/protocol/src/opcode.rs
//! Generated: 2026-03-12 11:25:00 +08:00
//! Author: Codex (assistant)
//! Summary: Operation codes for the gateway protocol.
//! Comment: Match client/server opcodes exactly.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(u8)]
pub enum OpCode {
    Dispatch = 0,
    Heartbeat = 1,
    Identify = 2,
    Resume = 3,
    HeartbeatAck = 4,
    Error = 5,
}

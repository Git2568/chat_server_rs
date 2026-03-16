//! File: crates/app/src/ws/error.rs
//! Summary: Helpers for WS error envelopes.
//! Comment: Keep error codes aligned with protocol::ErrorCode.

use protocol::server::ErrorEvent;
use protocol::{ErrorCode, ServerEnvelope, ServerOp};

pub fn error_envelope(
    req_id: Option<String>,
    code: ErrorCode,
    message: impl Into<String>,
) -> ServerEnvelope<ErrorEvent> {
    ServerEnvelope {
        op: ServerOp::Error,
        req_id,
        seq: None,
        ack_seq: None,
        data: ErrorEvent {
            code,
            message: message.into(),
        },
    }
}

//! File: crates/protocol/src/error_code.rs
//! Summary: Shared error codes for HTTP and WS.
//! Comment: Keep stable across protocol versions.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InvalidParams,
    InvalidClientMsgId,
    InvalidContent,
    InvalidCredentials,
    AccountUnverified,
    AccountDisabled,
    AccountDeleted,
    UserExists,
    UserNotFound,
    Unauthorized,
    ChannelNotFound,
    ChannelMemberNotFound,
    ReplyToNotFound,
    Forbidden,
    UndefinedTable,
    UndefinedColumn,
    InternalError,
}

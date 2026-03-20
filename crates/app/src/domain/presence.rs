//! File: crates/app/src/domain/presence.rs
//! Summary: Shared presence domain types.
//! Comment: Presence is planned to live in Redis; current MVP uses placeholders only.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PresenceStatus {
    Online,
    Offline,
    Idle,
    Dnd,
    Unknown,
}

impl PresenceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
            Self::Idle => "idle",
            Self::Dnd => "dnd",
            Self::Unknown => "unknown",
        }
    }

    pub fn as_code(&self) -> i16 {
        match self {
            Self::Unknown => 0,
            Self::Online => 1,
            Self::Offline => 2,
            Self::Idle => 3,
            Self::Dnd => 4,
        }
    }
}

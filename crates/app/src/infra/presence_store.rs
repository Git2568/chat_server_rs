//! File: crates/app/src/infra/presence_store.rs
//! Summary: Presence storage abstraction.
//! Comment: Real presence is expected to move to Redis; current implementation is a no-op placeholder.

use crate::domain::presence::PresenceStatus;

pub trait PresenceStore: Send + Sync {
    fn get_presence(&self, user_id: u64) -> PresenceStatus;
    fn backend_name(&self) -> &'static str;
}

#[derive(Clone, Default)]
pub struct NoopPresenceStore;

impl PresenceStore for NoopPresenceStore {
    fn get_presence(&self, _user_id: u64) -> PresenceStatus {
        PresenceStatus::Unknown
    }

    fn backend_name(&self) -> &'static str {
        "noop"
    }
}

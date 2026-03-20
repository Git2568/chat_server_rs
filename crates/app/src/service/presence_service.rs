//! File: crates/app/src/service/presence_service.rs
//! Summary: Presence query service.
//! Comment: Presence backend is reserved for Redis; current MVP uses a placeholder store.

use std::sync::Arc;

use crate::domain::presence::PresenceStatus;
use crate::infra::presence_store::PresenceStore;

#[derive(Clone)]
pub struct PresenceService {
    store: Arc<dyn PresenceStore>,
}

impl PresenceService {
    pub fn new(store: Arc<dyn PresenceStore>) -> Self {
        Self { store }
    }

    pub fn get_presence_status(&self, user_id: u64) -> PresenceStatus {
        self.store.get_presence(user_id)
    }

    pub fn backend_name(&self) -> &'static str {
        self.store.backend_name()
    }
}

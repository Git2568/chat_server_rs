//! File: crates/app/src/repo/guild_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Guild repository (mock).
//! Comment: Replace with DB queries later.

#[derive(Clone, Default)]
pub struct GuildRepo;

#[derive(Clone)]
pub struct GuildRecord {
    pub id: u64,
    pub name: String,
}

impl GuildRepo {
    pub fn new() -> Self {
        Self
    }

    pub fn list_for_user(&self, _user_id: u64) -> Vec<GuildRecord> {
        vec![GuildRecord {
            id: 1,
            name: "example".to_string(),
        }]
    }
}

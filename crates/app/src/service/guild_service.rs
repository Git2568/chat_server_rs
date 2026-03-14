//! File: crates/app/src/service/guild_service.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Guild service (mock).
//! Comment: Replace with real DB queries.

use crate::repo::guild_repo::GuildRepo;

#[derive(Clone, Default)]
pub struct GuildService {
    guild_repo: GuildRepo,
}

#[derive(Clone)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

impl GuildService {
    pub fn new(guild_repo: GuildRepo) -> Self {
        Self { guild_repo }
    }

    pub fn list_guilds(&self, _user_id: u64) -> Vec<GuildSummary> {
        self.guild_repo
            .list_for_user(_user_id)
            .into_iter()
            .map(|g| GuildSummary { id: g.id, name: g.name })
            .collect()
    }
}

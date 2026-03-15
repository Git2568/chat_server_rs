//! File: crates/app/src/service/guild_service.rs
//! Summary: Guild service (DB-backed).
//! Comment: Business logic stays here; data access in repo.

use crate::repo::guild_repo::GuildRepo;

#[derive(Clone)]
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

    pub async fn list_guilds(&self, user_id: u64) -> Result<Vec<GuildSummary>, sqlx::Error> {
        let records = self.guild_repo.list_for_user(user_id as i64).await?;
        Ok(records
            .into_iter()
            .map(|g| GuildSummary {
                id: g.id as u64,
                name: g.name,
            })
            .collect())
    }
}

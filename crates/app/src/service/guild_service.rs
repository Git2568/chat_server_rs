//! File: crates/app/src/service/guild_service.rs
//! Summary: Guild service (DB-backed).
//! Comment: Business logic stays here; data access in repo.

use std::collections::HashSet;
use std::sync::Arc;

use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::guild_repo::GuildRepo;

#[derive(Clone)]
pub struct GuildService {
    guild_repo: GuildRepo,
    id_gen: Arc<SnowflakeGenerator>,
    super_admin_user_ids: HashSet<u64>,
}

#[derive(Clone)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

#[derive(Debug)]
pub enum GuildError {
    InvalidName,
    GuildNotFound,
    GuildMemberNotFound,
    OwnerCannotLeave,
    Forbidden,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for GuildError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl GuildService {
    pub fn new(guild_repo: GuildRepo, id_gen: Arc<SnowflakeGenerator>) -> Self {
        Self {
            guild_repo,
            id_gen,
            super_admin_user_ids: parse_super_admin_user_ids(),
        }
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

    pub async fn create_guild(
        &self,
        owner_user_id: u64,
        name: &str,
    ) -> Result<GuildSummary, GuildError> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() || trimmed_name.chars().count() > 100 {
            return Err(GuildError::InvalidName);
        }

        let guild_id = self.id_gen.next_id();
        self.guild_repo
            .create_guild_with_owner(guild_id, owner_user_id as i64, trimmed_name)
            .await?;

        Ok(GuildSummary {
            id: guild_id as u64,
            name: trimmed_name.to_string(),
        })
    }

    pub async fn delete_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)? as u64;

        let is_super_admin = self.super_admin_user_ids.contains(&requester_user_id);
        if requester_user_id != owner_user_id && !is_super_admin {
            return Err(GuildError::Forbidden);
        }

        let rows = self.guild_repo.delete_guild(guild_id as i64).await?;
        if rows == 0 {
            return Err(GuildError::GuildNotFound);
        }

        Ok(())
    }

    pub async fn leave_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)? as u64;

        if requester_user_id == owner_user_id {
            return Err(GuildError::OwnerCannotLeave);
        }

        let removed = self
            .guild_repo
            .delete_guild_member(guild_id as i64, requester_user_id as i64)
            .await?;

        if removed == 0 {
            return Err(GuildError::GuildMemberNotFound);
        }

        Ok(())
    }
}

fn parse_super_admin_user_ids() -> HashSet<u64> {
    std::env::var("SUPER_ADMIN_USER_IDS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<u64>().ok())
        .collect()
}

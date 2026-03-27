//! File: crates/app/src/service/user_service.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: User profile service for self profile read/update.
//! Comment: Validate user input here; keep repo focused on parameterized SQL.

use crate::domain::user::AccountStatus;
use crate::repo::guild_repo::GuildRepo;
use crate::repo::user_repo::{UserProfileRecord, UserRepo};
use crate::service::presence_service::PresenceService;

#[derive(Clone)]
pub struct UserService {
    user_repo: UserRepo,
    guild_repo: GuildRepo,
    presence_service: PresenceService,
}

#[derive(Clone)]
pub struct UserProfileView {
    pub id: u64,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub account_status: i16,
    pub presence_status: i16,
}

#[derive(Debug)]
pub enum UserError {
    UserNotFound,
    InvalidDisplayName,
    InvalidAvatarUrl,
    EmptyUpdate,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for UserError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl UserService {
    pub fn new(user_repo: UserRepo, guild_repo: GuildRepo, presence_service: PresenceService) -> Self {
        Self {
            user_repo,
            guild_repo,
            presence_service,
        }
    }

    pub async fn get_self_profile(&self, user_id: u64) -> Result<UserProfileView, UserError> {
        let user = self
            .user_repo
            .find_profile_by_id(user_id as i64)
            .await?
            .ok_or(UserError::UserNotFound)?;

        Ok(self.map_profile(user))
    }

    pub async fn update_self_profile(
        &self,
        user_id: u64,
        display_name: Option<String>,
        avatar_url: Option<String>,
    ) -> Result<UserProfileView, UserError> {
        let display_name = match display_name {
            Some(value) => Some(validate_display_name(&value)?),
            None => None,
        };
        let avatar_url = match avatar_url {
            Some(value) => Some(validate_avatar_url(&value)?),
            None => None,
        };

        if display_name.is_none() && avatar_url.is_none() {
            return Err(UserError::EmptyUpdate);
        }

        let user = self
            .user_repo
            .update_profile(
                user_id as i64,
                display_name.as_deref(),
                avatar_url.as_deref(),
            )
            .await?
            .ok_or(UserError::UserNotFound)?;

        if display_name.is_some() {
            self.guild_repo
                .refresh_search_docs_for_owner(user_id as i64)
                .await?;
        }

        Ok(self.map_profile(user))
    }

    fn map_profile(&self, user: UserProfileRecord) -> UserProfileView {
        UserProfileView {
            id: user.id as u64,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            account_status: AccountStatus::from_db_code(user.status).as_code(),
            presence_status: self
                .presence_service
                .get_presence_status(user.id as u64)
                .as_code(),
        }
    }
}

fn validate_display_name(value: &str) -> Result<String, UserError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 || contains_control(trimmed) {
        return Err(UserError::InvalidDisplayName);
    }
    Ok(trimmed.to_string())
}

fn validate_avatar_url(value: &str) -> Result<String, UserError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 || contains_control(trimmed) {
        return Err(UserError::InvalidAvatarUrl);
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(UserError::InvalidAvatarUrl);
    }
    Ok(trimmed.to_string())
}

fn contains_control(value: &str) -> bool {
    value.chars().any(|ch| ch.is_control())
}

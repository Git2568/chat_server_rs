//! File: crates/app/src/service/channel_service.rs
//! Summary: Channel service (DB-backed).
//! Comment: Handles membership checks and channel listing.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::channel_repo::ChannelRepo;
use crate::repo::guild_repo::GuildRepo;
use crate::repo::member_repo::MemberRepo;
use crate::repo::user_repo::UserRepo;
use protocol::ChannelType;

#[derive(Clone)]
pub struct ChannelService {
    channel_repo: ChannelRepo,
    member_repo: MemberRepo,
    guild_repo: GuildRepo,
    user_repo: UserRepo,
    id_gen: Arc<SnowflakeGenerator>,
}

#[derive(Clone)]
pub struct ChannelSummary {
    pub id: u64,
    pub guild_id: Option<u64>,
    pub channel_type: ChannelType,
    pub name: String,
}

#[derive(Debug)]
pub enum ChannelError {
    ChannelNotFound,
    UserNotFound,
    Forbidden,
    NotMember,
    MembershipManagedByGuild,
    InvalidName,
    InvalidChannelType,
    InvalidChannelTypeForEndpoint,
    InvalidMemberCount,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for ChannelError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl ChannelService {
    pub fn new(
        channel_repo: ChannelRepo,
        member_repo: MemberRepo,
        guild_repo: GuildRepo,
        user_repo: UserRepo,
        id_gen: Arc<SnowflakeGenerator>,
    ) -> Self {
        Self {
            channel_repo,
            member_repo,
            guild_repo,
            user_repo,
            id_gen,
        }
    }

    pub async fn create_guild_channel(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        channel_type: ChannelType,
        name: &str,
    ) -> Result<ChannelSummary, ChannelError> {
        let trimmed_name = validate_channel_name(name)?;
        if !matches!(
            channel_type,
            ChannelType::GuildText | ChannelType::Announcement
        ) {
            return Err(ChannelError::InvalidChannelTypeForEndpoint);
        }

        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(ChannelError::ChannelNotFound)? as u64;

        if requester_user_id != owner_user_id {
            return Err(ChannelError::Forbidden);
        }

        let channel_id = self.id_gen.next_id();
        self.channel_repo
            .create_guild_channel(
                channel_id,
                guild_id as i64,
                requester_user_id as i64,
                channel_type.into(),
                trimmed_name,
            )
            .await?;

        Ok(ChannelSummary {
            id: channel_id as u64,
            guild_id: Some(guild_id),
            channel_type,
            name: trimmed_name.to_string(),
        })
    }

    pub async fn create_independent_channel(
        &self,
        requester_user_id: u64,
        channel_type: ChannelType,
        name: &str,
        member_user_ids: Vec<u64>,
    ) -> Result<ChannelSummary, ChannelError> {
        let trimmed_name = validate_channel_name(name)?;
        if !matches!(channel_type, ChannelType::Dm | ChannelType::GroupDm) {
            return Err(ChannelError::InvalidChannelTypeForEndpoint);
        }

        let member_ids = normalize_member_ids(requester_user_id, member_user_ids);
        match channel_type {
            ChannelType::Dm if member_ids.len() != 2 => return Err(ChannelError::InvalidMemberCount),
            ChannelType::GroupDm if member_ids.len() < 3 => {
                return Err(ChannelError::InvalidMemberCount)
            }
            _ => {}
        }

        let existing_user_ids = self
            .user_repo
            .list_existing_user_ids(&member_ids)
            .await?;
        if existing_user_ids.len() != member_ids.len() {
            return Err(ChannelError::UserNotFound);
        }

        let channel_id = self.id_gen.next_id();
        self.channel_repo
            .create_independent_channel(
                channel_id,
                requester_user_id as i64,
                channel_type.into(),
                trimmed_name,
                &member_ids,
            )
            .await?;

        Ok(ChannelSummary {
            id: channel_id as u64,
            guild_id: None,
            channel_type,
            name: trimmed_name.to_string(),
        })
    }

    pub async fn list_guild_channels(
        &self,
        user_id: u64,
        guild_id: u64,
        channel_type: Option<ChannelType>,
    ) -> Result<Vec<ChannelSummary>, ChannelError> {
        let is_member = self
            .member_repo
            .is_guild_member(user_id as i64, guild_id as i64)
            .await?;
        if !is_member {
            return Err(ChannelError::Forbidden);
        }

        let channels = self
            .channel_repo
            .list_by_guild(guild_id as i64, channel_type.map(Into::into))
            .await?
            .into_iter()
            .map(|c| {
                Ok(ChannelSummary {
                    id: c.id as u64,
                    guild_id: c.guild_id.map(|id| id as u64),
                    channel_type: ChannelType::try_from(c.channel_type)
                        .map_err(|_| ChannelError::InvalidChannelType)?,
                    name: c.name,
                })
            })
            .collect::<Result<Vec<_>, ChannelError>>()?;

        Ok(channels)
    }

    pub async fn list_user_channels(
        &self,
        user_id: u64,
    ) -> Result<Vec<ChannelSummary>, ChannelError> {
        let channels = self
            .channel_repo
            .list_for_user(user_id as i64)
            .await?
            .into_iter()
            .map(|c| {
                Ok(ChannelSummary {
                    id: c.id as u64,
                    guild_id: c.guild_id.map(|id| id as u64),
                    channel_type: ChannelType::try_from(c.channel_type)
                        .map_err(|_| ChannelError::InvalidChannelType)?,
                    name: c.name,
                })
            })
            .collect::<Result<Vec<_>, ChannelError>>()?;

        Ok(channels)
    }

    pub async fn get_channel_detail(
        &self,
        user_id: u64,
        channel_id: u64,
    ) -> Result<ChannelSummary, ChannelError> {
        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(ChannelError::ChannelNotFound)?;

        let is_member = if let Some(guild_id) = channel.guild_id {
            self.member_repo
                .is_guild_member(user_id as i64, guild_id)
                .await?
        } else {
            self.member_repo
                .is_channel_member(user_id as i64, channel.id)
                .await?
        };

        if !is_member {
            return Err(ChannelError::Forbidden);
        }

        Ok(ChannelSummary {
            id: channel.id as u64,
            guild_id: channel.guild_id.map(|id| id as u64),
            channel_type: ChannelType::try_from(channel.channel_type)
                .map_err(|_| ChannelError::InvalidChannelType)?,
            name: channel.name,
        })
    }

    pub async fn join_channel(
        &self,
        requester_id: u64,
        channel_id: u64,
        target_user_id: u64,
    ) -> Result<(), ChannelError> {
        if requester_id != target_user_id {
            return Err(ChannelError::Forbidden);
        }

        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(ChannelError::ChannelNotFound)?;

        if channel.guild_id.is_some() {
            return Err(ChannelError::MembershipManagedByGuild);
        }

        self.member_repo
            .insert_channel_member(channel_id as i64, target_user_id as i64)
            .await?;

        Ok(())
    }

    pub async fn leave_channel(
        &self,
        requester_id: u64,
        channel_id: u64,
        target_user_id: u64,
    ) -> Result<(), ChannelError> {
        if requester_id != target_user_id {
            return Err(ChannelError::Forbidden);
        }

        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(ChannelError::ChannelNotFound)?;

        if channel.guild_id.is_some() {
            return Err(ChannelError::MembershipManagedByGuild);
        }

        let removed = self
            .member_repo
            .delete_channel_member(channel_id as i64, target_user_id as i64)
            .await?;

        if removed == 0 {
            return Err(ChannelError::NotMember);
        }

        Ok(())
    }

    pub async fn delete_channel(
        &self,
        requester_user_id: u64,
        channel_id: u64,
    ) -> Result<(), ChannelError> {
        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(ChannelError::ChannelNotFound)?;

        if let Some(guild_id) = channel.guild_id {
            let owner_user_id = self
                .guild_repo
                .find_owner_user_id(guild_id)
                .await?
                .ok_or(ChannelError::ChannelNotFound)? as u64;

            if requester_user_id != owner_user_id {
                return Err(ChannelError::Forbidden);
            }
        } else {
            let is_member = self
                .member_repo
                .is_channel_member(requester_user_id as i64, channel.id)
                .await?;
            if !is_member {
                return Err(ChannelError::Forbidden);
            }
        }

        let deleted = self.channel_repo.delete_channel(channel_id as i64).await?;
        if deleted == 0 {
            return Err(ChannelError::ChannelNotFound);
        }

        Ok(())
    }
}

fn validate_channel_name(name: &str) -> Result<&str, ChannelError> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() || trimmed_name.chars().count() > 100 {
        return Err(ChannelError::InvalidName);
    }
    Ok(trimmed_name)
}

fn normalize_member_ids(requester_user_id: u64, member_user_ids: Vec<u64>) -> Vec<i64> {
    let mut member_ids = BTreeSet::new();
    member_ids.insert(requester_user_id as i64);
    for user_id in member_user_ids {
        member_ids.insert(user_id as i64);
    }
    member_ids.into_iter().collect()
}

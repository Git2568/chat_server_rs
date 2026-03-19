//! File: crates/app/src/service/channel_service.rs
//! Summary: Channel service (DB-backed).
//! Comment: Handles membership checks and channel listing.

use crate::repo::channel_repo::ChannelRepo;
use crate::repo::member_repo::MemberRepo;
use protocol::ChannelType;

#[derive(Clone)]
pub struct ChannelService {
    channel_repo: ChannelRepo,
    member_repo: MemberRepo,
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
    Forbidden,
    NotMember,
    InvalidChannelType,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for ChannelError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl ChannelService {
    pub fn new(channel_repo: ChannelRepo, member_repo: MemberRepo) -> Self {
        Self {
            channel_repo,
            member_repo,
        }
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

        if let Some(guild_id) = channel.guild_id {
            let is_member = self
                .member_repo
                .is_guild_member(requester_id as i64, guild_id)
                .await?;
            if !is_member {
                return Err(ChannelError::Forbidden);
            }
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

        if let Some(guild_id) = channel.guild_id {
            let is_member = self
                .member_repo
                .is_guild_member(requester_id as i64, guild_id)
                .await?;
            if !is_member {
                return Err(ChannelError::Forbidden);
            }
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
}

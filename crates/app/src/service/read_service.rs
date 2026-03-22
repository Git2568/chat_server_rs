//! File: crates/app/src/service/read_service.rs
//! Summary: Read cursor service.
//! Comment: Enforces membership checks before updating cursors.

use crate::repo::channel_repo::ChannelRepo;
use crate::repo::member_repo::MemberRepo;
use crate::repo::read_state_repo::ReadStateRepo;
use common::UserId;
use protocol::server::ReadUpdatedEvent;

#[derive(Clone)]
pub struct ReadService {
    read_state_repo: ReadStateRepo,
    channel_repo: ChannelRepo,
    member_repo: MemberRepo,
}

#[derive(Debug)]
pub enum ReadError {
    ChannelNotFound,
    Forbidden,
    Db(sqlx::Error),
}

#[derive(Clone)]
pub struct MarkReadResult {
    pub channel_id: u64,
    pub user_id: u64,
    pub last_read_seq_in_channel: i64,
}

impl MarkReadResult {
    pub fn into_read_updated_event(self) -> ReadUpdatedEvent {
        ReadUpdatedEvent {
            channel_id: self.channel_id,
            user_id: UserId(self.user_id),
            last_read_seq_in_channel: self.last_read_seq_in_channel,
        }
    }
}

impl From<sqlx::Error> for ReadError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl ReadService {
    pub fn new(
        read_state_repo: ReadStateRepo,
        channel_repo: ChannelRepo,
        member_repo: MemberRepo,
    ) -> Self {
        Self {
            read_state_repo,
            channel_repo,
            member_repo,
        }
    }

    pub async fn mark_read(
        &self,
        user_id: u64,
        channel_id: u64,
        last_read_seq_in_channel: u64,
    ) -> Result<MarkReadResult, ReadError> {
        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(ReadError::ChannelNotFound)?;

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
            return Err(ReadError::Forbidden);
        }

        self.read_state_repo
            .upsert_read_cursor(
                user_id as i64,
                channel_id as i64,
                last_read_seq_in_channel as i64,
            )
            .await?;

        Ok(MarkReadResult {
            channel_id,
            user_id,
            last_read_seq_in_channel: last_read_seq_in_channel as i64,
        })
    }
}

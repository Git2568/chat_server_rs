//! File: crates/app/src/service/message_service.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Message service.
//! Comment: Uses repo for DB access; pagination is basic for now.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use common::UserId;
use protocol::model::MessageView;
use protocol::server::HistoryChunkEvent;

use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::channel_repo::ChannelRepo;
use crate::repo::channel_sequence_repo::ChannelSequenceRepo;
use crate::repo::guild_repo::GuildRepo;
use crate::repo::member_repo::MemberRepo;
use crate::repo::message_repo::{MessageInsert, MessageRepo};

#[derive(Clone)]
pub struct MessageService {
    message_repo: MessageRepo,
    channel_repo: ChannelRepo,
    guild_repo: GuildRepo,
    member_repo: MemberRepo,
    seq_repo: ChannelSequenceRepo,
    id_gen: Arc<SnowflakeGenerator>,
}

#[derive(Clone)]
pub struct SendMessageResult {
    pub message: MessageView,
}

#[derive(Clone)]
pub struct FetchHistoryResult {
    pub channel_id: u64,
    pub messages: Vec<MessageView>,
    pub has_more: bool,
}

impl FetchHistoryResult {
    pub fn into_history_chunk_event(self) -> HistoryChunkEvent {
        HistoryChunkEvent {
            channel_id: self.channel_id,
            messages: self.messages,
            has_more: self.has_more,
        }
    }
}

impl MessageService {
    pub fn new(
        message_repo: MessageRepo,
        channel_repo: ChannelRepo,
        guild_repo: GuildRepo,
        member_repo: MemberRepo,
        seq_repo: ChannelSequenceRepo,
        id_gen: Arc<SnowflakeGenerator>,
    ) -> Self {
        Self {
            message_repo,
            channel_repo,
            guild_repo,
            member_repo,
            seq_repo,
            id_gen,
        }
    }

    pub async fn list_messages(
        &self,
        user_id: u64,
        channel_id: u64,
        before_seq: Option<u64>,
        limit: usize,
    ) -> Result<FetchHistoryResult, MessageError> {
        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(MessageError::ChannelNotFound)?;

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
            return Err(MessageError::Forbidden);
        }

        let records = self
            .message_repo
            .list_by_channel(
                channel_id as i64,
                before_seq.map(|v| v as i64),
                limit as i64,
            )
            .await?;

        let mut messages: Vec<MessageView> = records
            .into_iter()
            .map(|m| MessageView {
                id: m.id as u64,
                channel_id: m.channel_id as u64,
                author_id: UserId(m.author_id as u64),
                content: m.content,
                seq_in_channel: m.seq_in_channel,
                client_msg_id: m.client_msg_id,
                reply_to_message_id: m.reply_to_message_id.map(|v| v as u64),
                created_at_ms: m.created_at_ms,
            })
            .collect();

        let has_more = messages.len() == limit;
        messages.reverse();
        Ok(FetchHistoryResult {
            channel_id,
            messages,
            has_more,
        })
    }

    pub async fn send_message(
        &self,
        user_id: u64,
        channel_id: u64,
        content: &str,
        client_msg_id: Option<&str>,
        reply_to_message_id: Option<u64>,
    ) -> Result<SendMessageResult, MessageError> {
        if content.trim().is_empty() {
            return Err(MessageError::InvalidContent);
        }

        let channel = self
            .channel_repo
            .get_channel(channel_id as i64)
            .await?
            .ok_or(MessageError::ChannelNotFound)?;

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
            return Err(MessageError::Forbidden);
        }

        if let Some(reply_to_message_id) = reply_to_message_id {
            let reply_to = self
                .message_repo
                .get_by_id(reply_to_message_id as i64)
                .await?;
            match reply_to {
                Some(message) if message.channel_id == channel_id as i64 => {}
                _ => return Err(MessageError::ReplyToNotFound),
            }
        }

        let mut tx = self.message_repo.begin_tx().await?;

        if let Some(client_msg_id) = client_msg_id {
            if let Some(message_id) = self
                .message_repo
                .find_dedup_tx(&mut tx, user_id as i64, client_msg_id)
                .await?
            {
                tx.commit().await?;
                if let Some(existing) = self.message_repo.get_by_id(message_id).await? {
                    return Ok(SendMessageResult {
                        message: MessageView {
                            id: existing.id as u64,
                            channel_id: existing.channel_id as u64,
                            author_id: UserId(existing.author_id as u64),
                            content: existing.content,
                            seq_in_channel: existing.seq_in_channel,
                            client_msg_id: existing.client_msg_id,
                            reply_to_message_id: existing.reply_to_message_id.map(|v| v as u64),
                            created_at_ms: existing.created_at_ms,
                        },
                    });
                }
                return Err(MessageError::Db(sqlx::Error::RowNotFound));
            }
        }

        let seq = self
            .seq_repo
            .next_seq_tx(&mut tx, channel_id as i64)
            .await?;

        let message_id = self.id_gen.next_id();
        let msg = MessageInsert {
            id: message_id,
            channel_id: channel_id as i64,
            author_id: user_id as i64,
            client_msg_id: client_msg_id.map(|v| v.to_string()),
            content: content.to_string(),
            reply_to_message_id: reply_to_message_id.map(|v| v as i64),
            seq_in_channel: seq,
        };

        self.message_repo.insert_message_tx(&mut tx, &msg).await?;

        if let Some(client_msg_id) = client_msg_id {
            self.message_repo
                .insert_dedup_tx(&mut tx, user_id as i64, client_msg_id, message_id)
                .await?;
        }

        tx.commit().await?;

        if let Some(guild_id) = channel.guild_id {
            self.guild_repo.touch_guild_activity(guild_id).await?;
            self.guild_repo.bump_interaction_heat(guild_id, 1).await?;
        }

        Ok(SendMessageResult {
            message: MessageView {
                id: message_id as u64,
                channel_id,
                author_id: UserId(user_id),
                content: content.to_string(),
                seq_in_channel: seq,
                client_msg_id: client_msg_id.map(str::to_string),
                reply_to_message_id,
                created_at_ms: current_time_ms(),
            },
        })
    }
}

fn current_time_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Debug)]
pub enum MessageError {
    InvalidContent,
    ChannelNotFound,
    Forbidden,
    ReplyToNotFound,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for MessageError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

//! File: crates/app/src/service/message_service.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Message service.
//! Comment: Uses repo for DB access; pagination is basic for now.

use crate::repo::message_repo::MessageRepo;

#[derive(Clone)]
pub struct MessageService {
    message_repo: MessageRepo,
}

#[derive(Clone)]
pub struct MessageView {
    pub id: u64,
    pub channel_id: u64,
    pub author_id: u64,
    pub content: String,
}

impl MessageService {
    pub fn new(message_repo: MessageRepo) -> Self {
        Self { message_repo }
    }

    pub async fn list_messages(
        &self,
        channel_id: u64,
        limit: usize,
    ) -> Result<Vec<MessageView>, sqlx::Error> {
        let records = self
            .message_repo
            .list_by_channel(channel_id as i64, None, limit as i64)
            .await?;

        Ok(records
            .into_iter()
            .map(|m| MessageView {
                id: m.id as u64,
                channel_id: m.channel_id as u64,
                author_id: m.author_id as u64,
                content: m.content,
            })
            .collect())
    }
}

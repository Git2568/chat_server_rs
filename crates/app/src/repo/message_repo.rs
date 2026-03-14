//! File: crates/app/src/repo/message_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Message repository (Postgres).
//! Comment: Keep SQL in repo layer only.

use sqlx::PgPool;

#[derive(Clone)]
pub struct MessageRepo {
    pool: PgPool,
}

#[derive(Clone)]
pub struct MessageRecord {
    pub id: i64,
    pub channel_id: i64,
    pub author_id: i64,
    pub content: String,
    pub seq_in_channel: i64,
}

#[derive(Clone)]
pub struct MessageInsert {
    pub id: i64,
    pub channel_id: i64,
    pub author_id: i64,
    pub client_msg_id: Option<String>,
    pub content: String,
    pub reply_to_message_id: Option<i64>,
    pub seq_in_channel: i64,
}

impl MessageRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_by_channel(
        &self,
        channel_id: i64,
        before_seq: Option<i64>,
        limit: i64,
    ) -> Result<Vec<MessageRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            MessageRecord,
            r#"
            SELECT id, channel_id, author_id, content, seq_in_channel
            FROM messages
            WHERE channel_id = $1
              AND ($2::bigint IS NULL OR seq_in_channel < $2)
            ORDER BY seq_in_channel DESC
            LIMIT $3
            "#,
            channel_id,
            before_seq,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn insert_message(
        &self,
        msg: &MessageInsert,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO messages (
                id,
                channel_id,
                author_id,
                client_msg_id,
                content,
                reply_to_message_id,
                seq_in_channel
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            msg.id,
            msg.channel_id,
            msg.author_id,
            msg.client_msg_id,
            msg.content,
            msg.reply_to_message_id,
            msg.seq_in_channel
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

//! File: crates/app/src/repo/message_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Message repository (Postgres).
//! Comment: Keep SQL in repo layer only.

use sqlx::{PgPool, Postgres, Transaction};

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

    pub async fn begin_tx(&self) -> Result<Transaction<'_, Postgres>, sqlx::Error> {
        self.pool.begin().await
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

    pub async fn get_by_id(
        &self,
        message_id: i64,
    ) -> Result<Option<MessageRecord>, sqlx::Error> {
        let record = sqlx::query_as!(
            MessageRecord,
            r#"
            SELECT id, channel_id, author_id, content, seq_in_channel
            FROM messages
            WHERE id = $1
            "#,
            message_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    pub async fn find_dedup(
        &self,
        user_id: i64,
        client_msg_id: &str,
    ) -> Result<Option<i64>, sqlx::Error> {
        let record = sqlx::query_scalar!(
            r#"
            SELECT message_id
            FROM message_dedup
            WHERE user_id = $1 AND client_msg_id = $2
            "#,
            user_id,
            client_msg_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    pub async fn find_dedup_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        user_id: i64,
        client_msg_id: &str,
    ) -> Result<Option<i64>, sqlx::Error> {
        let record = sqlx::query_scalar!(
            r#"
            SELECT message_id
            FROM message_dedup
            WHERE user_id = $1 AND client_msg_id = $2
            "#,
            user_id,
            client_msg_id
        )
        .fetch_optional(tx.as_mut())
        .await?;

        Ok(record)
    }

    pub async fn insert_dedup_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        user_id: i64,
        client_msg_id: &str,
        message_id: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO message_dedup (user_id, client_msg_id, message_id)
            VALUES ($1, $2, $3)
            ON CONFLICT (user_id, client_msg_id) DO NOTHING
            "#,
            user_id,
            client_msg_id,
            message_id
        )
        .execute(tx.as_mut())
        .await?;

        Ok(())
    }

    pub async fn insert_message_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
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
        .execute(tx.as_mut())
        .await?;

        Ok(())
    }
}

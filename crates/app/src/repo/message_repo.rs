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

// 消息记录结构体，映射数据库中的消息表
#[derive(Clone)]
pub struct MessageRecord {
    pub id: i64,
    pub channel_id: i64,
    pub author_id: i64,
    pub content: String,
    pub seq_in_channel: i64,
    pub client_msg_id: Option<String>,
    pub reply_to_message_id: Option<i64>,
    pub created_at_ms: i64,
}

// 消息插入参数结构体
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

// 实现MessageRepo，提供消息相关的数据库操作方法
impl MessageRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin_tx(&self) -> Result<Transaction<'_, Postgres>, sqlx::Error> {
        self.pool.begin().await
    }

    // 根据频道 ID 列出消息记录的方法，支持分页查询
    pub async fn list_by_channel(
        &self,
        channel_id: i64,
        before_seq: Option<i64>,
        limit: i64,
    ) -> Result<Vec<MessageRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            MessageRecord,
            r#"
            SELECT
                id,
                channel_id,
                author_id,
                content,
                seq_in_channel,
                client_msg_id,
                reply_to_message_id,
                CAST(EXTRACT(EPOCH FROM created_at) * 1000 AS BIGINT) AS "created_at_ms!"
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

    // 根据消息 ID 查询消息记录的方法
    pub async fn get_by_id(&self, message_id: i64) -> Result<Option<MessageRecord>, sqlx::Error> {
        let record = sqlx::query_as!(
            MessageRecord,
            r#"
            SELECT
                id,
                channel_id,
                author_id,
                content,
                seq_in_channel,
                client_msg_id,
                reply_to_message_id,
                CAST(EXTRACT(EPOCH FROM created_at) * 1000 AS BIGINT) AS "created_at_ms!"
            FROM messages
            WHERE id = $1
            "#,
            message_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    // 查询幂等记录的方法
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

    // 查询幂等记录的事务方法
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

    // 插入消息记录和幂等记录的事务方法，确保原子性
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

    // 插入消息记录的事务方法，返回错误以便调用者处理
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

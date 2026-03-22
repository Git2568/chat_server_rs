//! File: crates/app/src/repo/read_state_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Read cursor repository (Postgres).
//! 读游标的仓库层,针对 PostgreSQL 的实现
//! Comment: Enforces monotonic updates via SQL.
//! 强制单调递增更新（读游标只会往前不会后退）,这个保证是通过 SQL 语句实现的

use sqlx::PgPool;

// ReadStateRepo 包含一个 PgPool 连接池,用于数据库交互
#[derive(Clone)]
pub struct ReadStateRepo {
    pool: PgPool,
}

// 读游标记录的结构,包含(用户 ID,频道 ID 和最后读取的消息 ID)
#[derive(Clone)]
pub struct ReadCursorRecord {
    pub user_id: i64,
    pub channel_id: i64,
    pub last_read_seq_in_channel: Option<i64>,
}

// 方法实现,定义了这个仓库的具体操作,比如 upsert 和 fetch 读游标
impl ReadStateRepo {
    // new 方法是一个构造函数,接受一个 PgPool 连接池并返回一个新的 ReadStateRepo 实例
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Upsert read cursor with monotonic guarantee.
    /// 带有单调递增保证的 upsert 读游标
    pub async fn upsert_read_cursor(
        &self,
        user_id: i64,
        channel_id: i64,
        last_read_seq_in_channel: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO read_cursors (user_id, channel_id, last_read_seq_in_channel, updated_at)
            VALUES ($1, $2, $3, NOW())
            ON CONFLICT (user_id, channel_id)
            DO UPDATE SET
                last_read_seq_in_channel = GREATEST(
                    COALESCE(read_cursors.last_read_seq_in_channel, 0),
                    EXCLUDED.last_read_seq_in_channel
                ),
                updated_at = NOW()
            "#,
            user_id,
            channel_id,
            last_read_seq_in_channel
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    // Fetch read cursor for a user and channel.
    /// 获取用户在某个频道的读游标
    /// 这个方法会返回一个 Option 包裹的 ReadCursorRecord,如果没有记录则返回 None,否则返回 Some(Record)
    pub async fn fetch_read_cursor(
        &self,
        user_id: i64,
        channel_id: i64,
    ) -> Result<Option<ReadCursorRecord>, sqlx::Error> {
        let record = sqlx::query_as!(
            ReadCursorRecord,
            r#"
            SELECT user_id, channel_id, last_read_seq_in_channel
            FROM read_cursors
            WHERE user_id = $1 AND channel_id = $2
            "#,
            user_id,
            channel_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }
}

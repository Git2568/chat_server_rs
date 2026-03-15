//! File: crates/app/src/repo/channel_repo.rs
//! Summary: Channel repository (Postgres).
//! Comment: Data access only; no permission logic.

use sqlx::PgPool;

#[derive(Clone)]
pub struct ChannelRepo {
    pool: PgPool,
}

#[derive(Clone)]
pub struct ChannelRecord {
    pub id: i64,
    pub guild_id: Option<i64>,
    pub channel_type: i16,
    pub name: String,
}

impl ChannelRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_channel(&self, channel_id: i64) -> Result<Option<ChannelRecord>, sqlx::Error> {
        let record = sqlx::query_as!(
            ChannelRecord,
            r#"
            SELECT id, guild_id, channel_type, name
            FROM channels
            WHERE id = $1
            "#,
            channel_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    pub async fn list_by_guild(
        &self,
        guild_id: i64,
        channel_type: Option<i16>,
    ) -> Result<Vec<ChannelRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            ChannelRecord,
            r#"
            SELECT id, guild_id, channel_type, name
            FROM channels
            WHERE guild_id = $1
              AND ($2::smallint IS NULL OR channel_type = $2)
            ORDER BY id ASC
            "#,
            guild_id,
            channel_type
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn list_for_user(
        &self,
        user_id: i64,
    ) -> Result<Vec<ChannelRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            ChannelRecord,
            r#"
            SELECT c.id as "id!", c.guild_id as "guild_id?", c.channel_type as "channel_type!", c.name as "name!"
            FROM channels c
            INNER JOIN guild_members gm ON gm.guild_id = c.guild_id
            WHERE c.guild_id IS NOT NULL AND gm.user_id = $1
            UNION
            SELECT c.id as "id!", c.guild_id as "guild_id?", c.channel_type as "channel_type!", c.name as "name!"
            FROM channels c
            INNER JOIN channel_members cm ON cm.channel_id = c.id
            WHERE c.guild_id IS NULL AND cm.user_id = $1
            ORDER BY 1 ASC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }
}

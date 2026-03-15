//! File: crates/app/src/repo/member_repo.rs
//! Summary: Membership repository (Postgres).
//! Comment: Data access only; no permission logic.

use sqlx::PgPool;

#[derive(Clone)]
pub struct MemberRepo {
    pool: PgPool,
}

impl MemberRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn is_guild_member(
        &self,
        user_id: i64,
        guild_id: i64,
    ) -> Result<bool, sqlx::Error> {
        let record = sqlx::query_scalar!(
            r#"
            SELECT 1 as "one!"
            FROM guild_members
            WHERE user_id = $1 AND guild_id = $2
            "#,
            user_id,
            guild_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.is_some())
    }

    pub async fn is_channel_member(
        &self,
        user_id: i64,
        channel_id: i64,
    ) -> Result<bool, sqlx::Error> {
        let record = sqlx::query_scalar!(
            r#"
            SELECT 1 as "one!"
            FROM channel_members
            WHERE user_id = $1 AND channel_id = $2
            "#,
            user_id,
            channel_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.is_some())
    }

    pub async fn insert_channel_member(
        &self,
        channel_id: i64,
        user_id: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO channel_members (channel_id, user_id, joined_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (channel_id, user_id) DO NOTHING
            "#,
            channel_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_channel_member(
        &self,
        channel_id: i64,
        user_id: i64,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM channel_members
            WHERE channel_id = $1 AND user_id = $2
            "#,
            channel_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}

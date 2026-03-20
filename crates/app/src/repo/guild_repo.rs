//! File: crates/app/src/repo/guild_repo.rs
//! Summary: Guild repository (Postgres).
//! Comment: Data access only; no permission logic.

use sqlx::PgPool;

#[derive(Clone)]
pub struct GuildRepo {
    pool: PgPool,
}

#[derive(Clone)]
pub struct GuildRecord {
    pub id: i64,
    pub name: String,
}

impl GuildRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_for_user(&self, user_id: i64) -> Result<Vec<GuildRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            GuildRecord,
            r#"
            SELECT g.id, g.name
            FROM guilds g
            INNER JOIN guild_members gm ON gm.guild_id = g.id
            WHERE gm.user_id = $1
            ORDER BY g.id ASC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn create_guild_with_owner(
        &self,
        guild_id: i64,
        owner_user_id: i64,
        name: &str,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO guilds (id, name, owner_user_id, created_at)
            VALUES ($1, $2, $3, NOW())
            "#,
        )
        .bind(guild_id)
        .bind(name)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO guild_members (guild_id, user_id, role_bits, joined_at)
            VALUES ($1, $2, 0, NOW())
            "#,
        )
        .bind(guild_id)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn find_owner_user_id(&self, guild_id: i64) -> Result<Option<i64>, sqlx::Error> {
        let owner_user_id = sqlx::query_scalar!(
            r#"
            SELECT owner_user_id
            FROM guilds
            WHERE id = $1
            "#,
            guild_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(owner_user_id)
    }

    pub async fn delete_guild(&self, guild_id: i64) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM guilds
            WHERE id = $1
            "#,
            guild_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn delete_guild_member(
        &self,
        guild_id: i64,
        user_id: i64,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM guild_members
            WHERE guild_id = $1 AND user_id = $2
            "#,
            guild_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}

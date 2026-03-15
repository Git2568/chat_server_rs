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
}

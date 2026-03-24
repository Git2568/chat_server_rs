//! File: crates/app/src/repo/user_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: User repository (Postgres).
//! Comment: Only data access here.

use sqlx::{FromRow, PgPool};

#[derive(Clone)]
pub struct UserRepo {
    pool: PgPool,
}

// 用户记录结构，目前专门负责登录验证
#[derive(Clone)]
pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub status: i16,
}

#[derive(Clone, FromRow)]
pub struct UserProfileRecord {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub status: i16,
}

impl UserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<UserRecord>, sqlx::Error> {
        let record = sqlx::query_as!(
            UserRecord,
            r#"
            SELECT id, username, password_hash, status
            FROM users
            WHERE username = $1
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    // 插入新用户(注册时使用)
    pub async fn insert_user(
        &self,
        id: i64,
        username: &str,
        display_name: &str,
        password_hash: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, username, display_name, password_hash, status)
            VALUES ($1, $2, $3, $4, 1)
            "#,
            id,
            username,
            display_name,
            password_hash
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn find_profile_by_id(
        &self,
        user_id: i64,
    ) -> Result<Option<UserProfileRecord>, sqlx::Error> {
        let record = sqlx::query_as::<_, UserProfileRecord>(
            r#"
            SELECT id, username, display_name, avatar_url, status
            FROM users
            WHERE id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    pub async fn list_existing_user_ids(
        &self,
        user_ids: &[i64],
    ) -> Result<Vec<i64>, sqlx::Error> {
        if user_ids.is_empty() {
            return Ok(Vec::new());
        }

        let records = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT id
            FROM users
            WHERE id = ANY($1)
            "#,
        )
        .bind(user_ids)
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn update_profile(
        &self,
        user_id: i64,
        display_name: Option<&str>,
        avatar_url: Option<&str>,
    ) -> Result<Option<UserProfileRecord>, sqlx::Error> {
        let record = sqlx::query_as::<_, UserProfileRecord>(
            r#"
            UPDATE users
            SET
                display_name = COALESCE($2, display_name),
                avatar_url = COALESCE($3, avatar_url),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, username, display_name, avatar_url, status
            "#,
        )
        .bind(user_id)
        .bind(display_name)
        .bind(avatar_url)
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }
}

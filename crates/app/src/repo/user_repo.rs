//! File: crates/app/src/repo/user_repo.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: User repository (Postgres).
//! Comment: Only data access here.

use sqlx::PgPool;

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
            SELECT id, username, password_hash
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
            INSERT INTO users (id, username, display_name, password_hash)
            VALUES ($1, $2, $3, $4)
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

}


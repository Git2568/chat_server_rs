//! File: crates/app/src/service/auth_service.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Auth service.
//! Comment: Password verification + token issuing.

use argon2::password_hash::PasswordHash;
use argon2::password_hash::PasswordHasher;
use argon2::password_hash::PasswordVerifier;
use argon2::password_hash::SaltString;
use argon2::Argon2;
use rand_core::OsRng;

use std::sync::Arc;

use crate::domain::user::AccountStatus;
use crate::infra::jwt::{encode_token, Claims};
use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::user_repo::UserRepo;

#[derive(Clone)]
pub struct AuthService {
    user_repo: UserRepo,
    id_gen: Arc<SnowflakeGenerator>,
}

impl AuthService {
    pub fn new(user_repo: UserRepo, id_gen: Arc<SnowflakeGenerator>) -> Self {
        Self { user_repo, id_gen }
    }

    // 登录逻辑,验证用户名和密码
    // 如果成功则生成 JWT 令牌并返回
    pub async fn login(&self, username: &str, password: &str) -> Result<(String, i64), AuthError> {
        let user = self
            .user_repo
            .find_by_username(username)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        self.ensure_account_active(user.status)?;

        let parsed_hash =
            PasswordHash::new(&user.password_hash).map_err(|_| AuthError::InvalidCredentials)?;
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| AuthError::InvalidCredentials)?;

        let now = unix_timestamp();
        let claims = Claims {
            sub: user.id,
            iat: now as usize,
            exp: (now + TOKEN_TTL_SECS) as usize,
        };

        let token = encode_token(&claims).map_err(AuthError::Jwt)?;
        Ok((token, user.id))
    }

    pub async fn ensure_user_can_access(&self, user_id: i64) -> Result<(), AuthError> {
        let user = self
            .user_repo
            .find_profile_by_id(user_id)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;
        self.ensure_account_active(user.status)
    }

    pub async fn register(
        &self,
        username: &str,
        password: &str,
        display_name: &str,
    ) -> Result<(String, i64), AuthError> {
        if self.user_repo.find_by_username(username).await?.is_some() {
            return Err(AuthError::UserExists);
        }

        let password_hash = Self::hash_password(password)?;
        let user_id = self.id_gen.next_id();

        self.user_repo
            .insert_user(user_id, username, display_name, &password_hash)
            .await?;

        let now = unix_timestamp();
        // 生成 JWT 令牌,有效期为 7 天
        let claims = Claims {
            sub: user_id,
            iat: now as usize,
            exp: (now + TOKEN_TTL_SECS) as usize,
        };
        let token = encode_token(&claims).map_err(AuthError::Jwt)?;
        Ok((token, user_id))
    }

    // 使用 Argon2 算法对密码进行哈希处理,生成安全的密码哈希字符串
    pub fn hash_password(password: &str) -> Result<String, AuthError> {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| AuthError::InvalidCredentials)?;
        Ok(hash.to_string())
    }

    fn ensure_account_active(&self, db_status: i16) -> Result<(), AuthError> {
        match AccountStatus::from_db_code(db_status) {
            AccountStatus::Active => Ok(()),
            AccountStatus::Disabled => Err(AuthError::AccountDisabled),
            AccountStatus::Unverified => Err(AuthError::AccountUnverified),
            AccountStatus::Deleted => Err(AuthError::AccountDeleted),
        }
    }
}

// 定义认证错误类型
#[derive(Debug)]
pub enum AuthError {
    InvalidCredentials,
    AccountUnverified,
    AccountDisabled,
    AccountDeleted,
    UserExists,
    // JWT_Err(EncodeError etc.)
    Jwt(jsonwebtoken::errors::Error),
    // SQL_Err(LinkErr,queryErr etc.)
    Sql(sqlx::Error),
}

// 实现从 sqlx::Error 到 AuthError 的转换,方便在 AuthService 中使用 ? 运算符进行错误传播
impl From<sqlx::Error> for AuthError {
    fn from(err: sqlx::Error) -> Self {
        Self::Sql(err)
    }
}

// JWT 令牌的有效期,这里设置为 7 天 (单位:秒)
const TOKEN_TTL_SECS: i64 = 60 * 60 * 24 * 7;

// 获取当前 Unix 时间戳,用于 JWT 令牌的 iat 和 exp 字段
fn unix_timestamp() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

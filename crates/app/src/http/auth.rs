//! File: crates/app/src/http/auth.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Auth endpoints (login + bearer extraction).
//! Comment: Login issues JWT; Bearer required for protected endpoints.

// HTTP API 接口层，负责处理与认证相关的 HTTP 请求
// 如登录和注册，以及从请求中提取 Bearer Token 进行用户认证。

use axum::extract::{FromRequestParts, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::infra::jwt::decode_token;
use crate::app_state::SharedState;
use crate::service::auth_service::AuthError;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: i64,
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub display_name: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub token: String,
    pub user_id: i64,
}

// 登录Handler,处理登录请求,验证用户凭据
// input: State 共享应用状态, Json<LoginRequest> 登录请求体
// output: LoginResponse {JWT token, user_id}
pub async fn login(
    // 从请求中提取共享应用状态和登录请求体
    State(state): State<SharedState>,
    // Json(payload) 从请求体中提取 JSON 数据并反序列化为 LoginRequest 结构体
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    let (token, user_id) = state
        .auth_service
        .login(&payload.username, &payload.password)
        .await
        .map_err(|err| match err {
            AuthError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;
    Ok(Json(LoginResponse { token, user_id }))
}

pub async fn register(
    State(state): State<SharedState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, StatusCode> {
    let (token, user_id) = state
        .auth_service
        .register(&payload.username, &payload.password, &payload.display_name)
        .await
        .map_err(|err| match err {
            AuthError::UserExists => StatusCode::CONFLICT,
            AuthError::InvalidCredentials => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;
    Ok(Json(RegisterResponse { token, user_id }))
}

// 认证用户结构体,包含用户ID等信息,用于在受保护的HTTP端点中表示已认证的用户
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: i64,
}

// 实现 FromRequestParts trait,用于从 HTTP 请求中提取认证用户信息
#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let claims = decode_token(token).map_err(|_| StatusCode::UNAUTHORIZED)?;

        Ok(AuthUser { user_id: claims.sub })
    }
}

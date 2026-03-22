//! File: crates/app/src/http/auth.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Auth endpoints (login + bearer extraction).
//! Comment: Login issues JWT; Bearer required for protected endpoints.

// HTTP API 接口层，负责处理与认证相关的 HTTP 请求
// 如登录和注册，以及从请求中提取 Bearer Token 进行用户认证。

use axum::extract::{FromRequestParts, State};
use axum::http::{header, request::Parts, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use protocol::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::error::json_error;
use crate::infra::jwt::decode_token;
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
    State(state): State<SharedState>,
    Json(payload): Json<LoginRequest>,
) -> Response {
    match state
        .auth_service
        .login(&payload.username, &payload.password)
        .await
    {
        Ok((token, user_id)) => Json(LoginResponse { token, user_id }).into_response(),
        Err(AuthError::AccountUnverified) => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::AccountUnverified,
            "account is unverified",
        ),
        Err(AuthError::AccountDisabled) => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::AccountDisabled,
            "account is disabled",
        ),
        Err(AuthError::AccountDeleted) => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::AccountDeleted,
            "account is deleted",
        ),
        Err(AuthError::InvalidCredentials) => json_error(
            StatusCode::UNAUTHORIZED,
            ErrorCode::InvalidCredentials,
            "invalid credentials",
        ),
        Err(_) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::InternalError,
            "internal server error",
        ),
    }
}

pub async fn register(
    State(state): State<SharedState>,
    Json(payload): Json<RegisterRequest>,
) -> Response {
    match state
        .auth_service
        .register(&payload.username, &payload.password, &payload.display_name)
        .await
    {
        Ok((token, user_id)) => Json(RegisterResponse { token, user_id }).into_response(),
        Err(AuthError::UserExists) => json_error(
            StatusCode::CONFLICT,
            ErrorCode::UserExists,
            "user already exists",
        ),
        Err(AuthError::InvalidCredentials) => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidCredentials,
            "invalid credentials",
        ),
        Err(_) => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::InternalError,
            "internal server error",
        ),
    }
}

// 认证用户结构体,包含用户ID等信息,用于在受保护的HTTP端点中表示已认证的用户
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: i64,
}

// 实现 FromRequestParts trait,用于从 HTTP 请求中提取认证用户信息
#[axum::async_trait]
impl FromRequestParts<SharedState> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &SharedState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| {
                json_error(
                    StatusCode::UNAUTHORIZED,
                    ErrorCode::Unauthorized,
                    "missing authorization",
                )
            })?;

        let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
            json_error(
                StatusCode::UNAUTHORIZED,
                ErrorCode::Unauthorized,
                "invalid authorization",
            )
        })?;

        let claims = decode_token(token).map_err(|_| {
            json_error(
                StatusCode::UNAUTHORIZED,
                ErrorCode::Unauthorized,
                "invalid token",
            )
        })?;

        state
            .auth_service
            .ensure_user_can_access(claims.sub)
            .await
            .map_err(|err| match err {
                AuthError::AccountUnverified => json_error(
                    StatusCode::FORBIDDEN,
                    ErrorCode::AccountUnverified,
                    "account is unverified",
                ),
                AuthError::AccountDisabled => json_error(
                    StatusCode::FORBIDDEN,
                    ErrorCode::AccountDisabled,
                    "account is disabled",
                ),
                AuthError::AccountDeleted => json_error(
                    StatusCode::FORBIDDEN,
                    ErrorCode::AccountDeleted,
                    "account is deleted",
                ),
                AuthError::InvalidCredentials => {
                    json_error(StatusCode::UNAUTHORIZED, ErrorCode::Unauthorized, "invalid token")
                }
                _ => json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorCode::InternalError,
                    "internal server error",
                ),
            })?;

        Ok(AuthUser {
            user_id: claims.sub,
        })
    }
}

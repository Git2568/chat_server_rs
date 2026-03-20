//! File: crates/app/src/http/user.rs
//! Summary: Current-user profile endpoints.
//! Comment: Requires bearer auth and delegates validation to UserService.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use protocol::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;
use crate::http::error::{json_error, map_db_error};
use crate::service::user_service::UserError;

#[derive(Serialize)]
pub struct MeResponse {
    pub id: u64,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub account_status: i16,
    pub presence_status: i16,
}

#[derive(Deserialize)]
pub struct UpdateMeRequest {
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
}

pub async fn get_me(State(state): State<SharedState>, auth: AuthUser) -> Response {
    match state
        .user_service
        .get_self_profile(auth.user_id as u64)
        .await
    {
        Ok(user) => Json(MeResponse {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            account_status: user.account_status,
            presence_status: user.presence_status,
        })
        .into_response(),
        Err(err) => map_user_error(err),
    }
}

pub async fn patch_me(
    State(state): State<SharedState>,
    auth: AuthUser,
    Json(payload): Json<UpdateMeRequest>,
) -> Response {
    match state
        .user_service
        .update_self_profile(
            auth.user_id as u64,
            payload.display_name,
            payload.avatar_url,
        )
        .await
    {
        Ok(user) => Json(MeResponse {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_url: user.avatar_url,
            account_status: user.account_status,
            presence_status: user.presence_status,
        })
        .into_response(),
        Err(err) => map_user_error(err),
    }
}

fn map_user_error(err: UserError) -> Response {
    match err {
        UserError::UserNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::UserNotFound,
            "user not found",
        ),
        UserError::InvalidDisplayName => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid display_name",
        ),
        UserError::InvalidAvatarUrl => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid avatar_url",
        ),
        UserError::EmptyUpdate => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "no updatable fields provided",
        ),
        UserError::Db(err) => map_db_error(err),
    }
}

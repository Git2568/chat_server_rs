//! File: crates/app/src/http/channel.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Channel/guild list endpoints.
//! Comment: Wire to guild_service/channel_service later.

use axum::{extract::Path, extract::Query, extract::State, http::StatusCode, response::IntoResponse, response::Response, Json};
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;
use crate::service::channel_service::ChannelError;
use crate::service::read_service::ReadError;

#[derive(Serialize)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

pub async fn list_guilds(
    State(state): State<SharedState>,
    auth: AuthUser,
) -> Result<Json<Vec<GuildSummary>>, StatusCode> {
    let guilds = state
        .guild_service
        .list_guilds(auth.user_id as u64)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .into_iter()
        .map(|g| GuildSummary { id: g.id, name: g.name })
        .collect();
    Ok(Json(guilds))
}

#[derive(Deserialize)]
pub struct MarkReadRequest {
    pub last_read_message_id: u64,
}

#[derive(Serialize)]
pub struct ChannelSummary {
    pub id: u64,
    pub guild_id: Option<u64>,
    pub channel_type: i16,
    pub name: String,
}

#[derive(Deserialize)]
pub struct ChannelQuery {
    pub channel_type: Option<i16>,
}

#[derive(Deserialize)]
pub struct JoinChannelRequest {
    pub user_id: u64,
}

#[derive(Deserialize)]
pub struct LeaveChannelRequest {
    pub user_id: u64,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub code: &'static str,
    pub message: &'static str,
}

pub async fn mark_read(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<MarkReadRequest>,
) -> Response {
    match state
        .read_service
        .mark_read(auth.user_id as u64, channel_id, payload.last_read_message_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_read_error(err),
    }
}

pub async fn list_guild_channels(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    Query(query): Query<ChannelQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .channel_service
        .list_guild_channels(auth.user_id as u64, guild_id, query.channel_type)
        .await
    {
        Ok(channels) => Json(
            channels
                .into_iter()
                .map(|c| ChannelSummary {
                    id: c.id,
                    guild_id: c.guild_id,
                    channel_type: c.channel_type,
                    name: c.name,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_channel_error(err),
    }
}

pub async fn list_channels(
    State(state): State<SharedState>,
    auth: AuthUser,
) -> Response {
    match state.channel_service.list_user_channels(auth.user_id as u64).await {
        Ok(channels) => Json(
            channels
                .into_iter()
                .map(|c| ChannelSummary {
                    id: c.id,
                    guild_id: c.guild_id,
                    channel_type: c.channel_type,
                    name: c.name,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_channel_error(err),
    }
}

pub async fn get_channel(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .channel_service
        .get_channel_detail(auth.user_id as u64, channel_id)
        .await
    {
        Ok(channel) => Json(ChannelSummary {
            id: channel.id,
            guild_id: channel.guild_id,
            channel_type: channel.channel_type,
            name: channel.name,
        })
        .into_response(),
        Err(err) => map_channel_error(err),
    }
}

pub async fn join_channel(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<JoinChannelRequest>,
) -> Response {
    match state
        .channel_service
        .join_channel(auth.user_id as u64, channel_id, payload.user_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_channel_error(err),
    }
}

pub async fn leave_channel(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<LeaveChannelRequest>,
) -> Response {
    match state
        .channel_service
        .leave_channel(auth.user_id as u64, channel_id, payload.user_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_channel_error(err),
    }
}

fn map_read_error(err: ReadError) -> Response {
    match err {
        ReadError::ChannelNotFound => {
            return (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    code: "CHANNEL_NOT_FOUND",
                    message: "channel not found",
                }),
            )
                .into_response();
        }
        ReadError::Forbidden => {
            return (
                StatusCode::FORBIDDEN,
                Json(ErrorResponse {
                    code: "FORBIDDEN",
                    message: "permission denied",
                }),
            )
                .into_response();
        }
        ReadError::Db(err) => map_db_error(err),
    }
}

fn map_channel_error(err: ChannelError) -> Response {
    match err {
        ChannelError::ChannelNotFound => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                code: "CHANNEL_NOT_FOUND",
                message: "channel not found",
            }),
        )
            .into_response(),
        ChannelError::Forbidden => (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                code: "FORBIDDEN",
                message: "permission denied",
            }),
        )
            .into_response(),
        ChannelError::NotMember => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                code: "CHANNEL_MEMBER_NOT_FOUND",
                message: "channel member not found",
            }),
        )
            .into_response(),
        ChannelError::Db(err) => map_db_error(err),
    }
}

fn map_db_error(err: sqlx::Error) -> Response {
    if let sqlx::Error::Database(db_err) = &err {
        if let Some(code) = db_err.code() {
            if code == "23503" {
                return (
                    StatusCode::NOT_FOUND,
                    Json(ErrorResponse {
                        code: "CHANNEL_NOT_FOUND",
                        message: "channel not found",
                    }),
                )
                    .into_response();
            }
            if code == "42P01" {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        code: "UNDEFINED_TABLE",
                        message: "undefined table",
                    }),
                )
                    .into_response();
            }
            if code == "42703" {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        code: "UNDEFINED_COLUMN",
                        message: "undefined column",
                    }),
                )
                    .into_response();
            }
        }
    }

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse {
            code: "INTERNAL_ERROR",
            message: "internal server error",
        }),
    )
        .into_response()
}

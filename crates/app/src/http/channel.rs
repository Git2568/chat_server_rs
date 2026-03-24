//! File: crates/app/src/http/channel.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Channel/guild list endpoints.
//! Comment: Wire to guild_service/channel_service later.

use axum::{
    extract::Path, extract::Query, extract::State, http::StatusCode, response::IntoResponse,
    response::Response, Json,
};
use protocol::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;
use crate::http::error::{json_error, map_db_error};
use crate::service::channel_service::ChannelError;
use crate::service::guild_service::GuildError;
use crate::service::read_service::ReadError;
use protocol::ChannelType;

#[derive(Serialize)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CreateGuildRequest {
    pub name: String,
}

pub async fn create_guild(
    State(state): State<SharedState>,
    auth: AuthUser,
    Json(payload): Json<CreateGuildRequest>,
) -> Response {
    match state
        .guild_service
        .create_guild(auth.user_id as u64, &payload.name)
        .await
    {
        Ok(guild) => (
            StatusCode::CREATED,
            Json(GuildSummary {
                id: guild.id,
                name: guild.name,
            }),
        )
            .into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn delete_guild(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .delete_guild(auth.user_id as u64, guild_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn leave_guild(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .leave_guild(auth.user_id as u64, guild_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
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
        .map(|g| GuildSummary {
            id: g.id,
            name: g.name,
        })
        .collect();
    Ok(Json(guilds))
}

#[derive(Deserialize)]
pub struct MarkReadRequest {
    pub last_read_seq_in_channel: u64,
}

#[derive(Serialize)]
pub struct ChannelSummary {
    pub id: u64,
    pub guild_id: Option<u64>,
    pub channel_type: ChannelType,
    pub name: String,
}

#[derive(Deserialize)]
pub struct ChannelQuery {
    pub channel_type: Option<ChannelType>,
}

#[derive(Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    pub channel_type: ChannelType,
}

#[derive(Deserialize)]
pub struct CreateIndependentChannelRequest {
    pub name: String,
    pub channel_type: ChannelType,
    pub member_user_ids: Vec<u64>,
}

#[derive(Deserialize)]
pub struct JoinChannelRequest {
    pub user_id: u64,
}

#[derive(Deserialize)]
pub struct LeaveChannelRequest {
    pub user_id: u64,
}

pub async fn mark_read(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<MarkReadRequest>,
) -> Response {
    match state
        .read_service
        .mark_read(
            auth.user_id as u64,
            channel_id,
            payload.last_read_seq_in_channel,
        )
        .await
    {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_read_error(err),
    }
}

// TODO: 目前只能列出自己加入的频道，后续可以加管理员权限列出其他人的频道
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

pub async fn create_guild_channel(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<CreateChannelRequest>,
) -> Response {
    match state
        .channel_service
        .create_guild_channel(
            auth.user_id as u64,
            guild_id,
            payload.channel_type,
            &payload.name,
        )
        .await
    {
        Ok(channel) => (
            StatusCode::CREATED,
            Json(ChannelSummary {
                id: channel.id,
                guild_id: channel.guild_id,
                channel_type: channel.channel_type,
                name: channel.name,
            }),
        )
            .into_response(),
        Err(err) => map_channel_error(err),
    }
}

// TODO: 目前只能列出自己加入的频道，后续可以加管理员权限列出其他人的频道
pub async fn list_channels(State(state): State<SharedState>, auth: AuthUser) -> Response {
    match state
        .channel_service
        .list_user_channels(auth.user_id as u64)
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

pub async fn create_independent_channel(
    State(state): State<SharedState>,
    auth: AuthUser,
    Json(payload): Json<CreateIndependentChannelRequest>,
) -> Response {
    match state
        .channel_service
        .create_independent_channel(
            auth.user_id as u64,
            payload.channel_type,
            &payload.name,
            payload.member_user_ids,
        )
        .await
    {
        Ok(channel) => (
            StatusCode::CREATED,
            Json(ChannelSummary {
                id: channel.id,
                guild_id: channel.guild_id,
                channel_type: channel.channel_type,
                name: channel.name,
            }),
        )
            .into_response(),
        Err(err) => map_channel_error(err),
    }
}

// TODO: 频道详情接口可以返回更多信息，比如成员列表、权限等，目前先简单返回频道基本信息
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

pub async fn delete_channel(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .channel_service
        .delete_channel(auth.user_id as u64, channel_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_channel_error(err),
    }
}

// TODO: 目前只能加入自己，后续可以加管理员权限加入其他人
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

// TODO: 目前只能离开自己，后续可以加管理员权限离开其他人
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

// 频道相关读取错误映射
fn map_read_error(err: ReadError) -> Response {
    match err {
        ReadError::ChannelNotFound => {
            return json_error(
                StatusCode::NOT_FOUND,
                ErrorCode::ChannelNotFound,
                "channel not found",
            );
        }
        ReadError::Forbidden => {
            return json_error(
                StatusCode::FORBIDDEN,
                ErrorCode::Forbidden,
                "permission denied",
            );
        }
        ReadError::Db(err) => map_db_error(err),
    }
}

// 频道相关错误映射
fn map_channel_error(err: ChannelError) -> Response {
    match err {
        ChannelError::ChannelNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "channel not found",
        ),
        ChannelError::UserNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::UserNotFound,
            "user not found",
        ),
        ChannelError::Forbidden => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::Forbidden,
            "permission denied",
        ),
        ChannelError::NotMember => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelMemberNotFound,
            "channel member not found",
        ),
        ChannelError::MembershipManagedByGuild => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "guild channel membership is managed by guild membership",
        ),
        ChannelError::InvalidName => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid channel name",
        ),
        ChannelError::InvalidChannelType => json_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::InternalError,
            "invalid channel type",
        ),
        ChannelError::InvalidChannelTypeForEndpoint => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid channel type for this endpoint",
        ),
        ChannelError::InvalidMemberCount => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid member count for this channel type",
        ),
        ChannelError::Db(err) => map_db_error(err),
    }
}

fn map_guild_error(err: GuildError) -> Response {
    match err {
        GuildError::InvalidName => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild name",
        ),
        GuildError::GuildNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "guild not found",
        ),
        GuildError::GuildMemberNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelMemberNotFound,
            "guild member not found",
        ),
        GuildError::OwnerCannotLeave => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "guild owner cannot leave guild",
        ),
        GuildError::Forbidden => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::Forbidden,
            "permission denied",
        ),
        GuildError::Db(err) => map_db_error(err),
    }
}

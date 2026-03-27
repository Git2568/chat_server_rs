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

#[derive(Serialize)]
pub struct GuildSearchSummary {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: u64,
    pub interaction_heat: i64,
    pub matched_fields: Vec<String>,
    pub score: i64,
}

#[derive(Serialize)]
pub struct GuildSearchPage {
    pub items: Vec<GuildSearchSummary>,
    pub next_cursor: Option<String>,
}

#[derive(Serialize)]
pub struct DiscoverGuildDetailResponse {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub banner_url: Option<String>,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: u64,
    pub interaction_heat: i64,
}

#[derive(Serialize)]
pub struct GuildCategorySummary {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub sort_order: i32,
    pub is_enabled: bool,
}

#[derive(Deserialize)]
pub struct CreateGuildRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateGuildProfileRequest {
    pub description: Option<String>,
    pub banner_url: Option<String>,
    pub is_discoverable: Option<bool>,
    pub join_mode: Option<i16>,
}

#[derive(Deserialize)]
pub struct SearchGuildQuery {
    pub q: String,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct DiscoverGuildListQuery {
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct DiscoverGuildByTagQuery {
    pub tag: String,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Deserialize)]
pub struct DiscoverGuildByCategoryQuery {
    pub category_id: u64,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Serialize)]
pub struct GuildStringListResponse {
    pub items: Vec<String>,
}

#[derive(Deserialize)]
pub struct CreateGuildTagRequest {
    pub tag: String,
}

#[derive(Deserialize)]
pub struct UpdateGuildTagRequest {
    pub old_tag: String,
    pub new_tag: String,
}

#[derive(Deserialize)]
pub struct DeleteGuildTagRequest {
    pub tag: String,
}

#[derive(Deserialize)]
pub struct CreateGuildHotTopicRequest {
    pub topic: String,
}

#[derive(Deserialize)]
pub struct UpdateGuildHotTopicRequest {
    pub old_topic: String,
    pub new_topic: String,
}

#[derive(Deserialize)]
pub struct DeleteGuildHotTopicRequest {
    pub topic: String,
}

#[derive(Deserialize)]
pub struct UpdateGuildCategoryRequest {
    pub category_id: u64,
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

pub async fn search_guilds(
    State(state): State<SharedState>,
    Query(query): Query<SearchGuildQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .search_guilds(auth.user_id as u64, &query.q, query.limit, query.cursor.as_deref())
        .await
    {
        Ok(page) => guild_search_page_response(page).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_featured_guilds(
    State(state): State<SharedState>,
    Query(query): Query<DiscoverGuildListQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .list_featured_guilds(auth.user_id as u64, query.limit, query.cursor.as_deref())
        .await
    {
        Ok(page) => guild_search_page_response(page).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_trending_guilds(
    State(state): State<SharedState>,
    Query(query): Query<DiscoverGuildListQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .list_trending_guilds(auth.user_id as u64, query.limit, query.cursor.as_deref())
        .await
    {
        Ok(page) => guild_search_page_response(page).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_guilds_by_tag(
    State(state): State<SharedState>,
    Query(query): Query<DiscoverGuildByTagQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .list_guilds_by_tag(
            auth.user_id as u64,
            &query.tag,
            query.limit,
            query.cursor.as_deref(),
        )
        .await
    {
        Ok(page) => guild_search_page_response(page).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_guilds_by_category(
    State(state): State<SharedState>,
    Query(query): Query<DiscoverGuildByCategoryQuery>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .list_guilds_by_category(
            auth.user_id as u64,
            query.category_id,
            query.limit,
            query.cursor.as_deref(),
        )
        .await
    {
        Ok(page) => guild_search_page_response(page).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_discover_categories(
    State(state): State<SharedState>,
    _auth: AuthUser,
) -> Response {
    match state.guild_service.list_discover_categories().await {
        Ok(items) => Json(
            items.into_iter()
                .map(|item| GuildCategorySummary {
                    id: item.id,
                    slug: item.slug,
                    name: item.name,
                    sort_order: item.sort_order,
                    is_enabled: item.is_enabled,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn get_discover_guild_detail(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .get_discover_guild_detail(auth.user_id as u64, guild_id)
        .await
    {
        Ok(guild) => Json(DiscoverGuildDetailResponse {
            id: guild.id,
            name: guild.name,
            description: guild.description,
            banner_url: guild.banner_url,
            is_discoverable: guild.is_discoverable,
            join_mode: guild.join_mode,
            is_joined: guild.is_joined,
            founder_name: guild.founder_name,
            tags: guild.tags,
            hot_topics: guild.hot_topics,
            member_count: guild.member_count,
            interaction_heat: guild.interaction_heat,
        })
        .into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn join_guild(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
) -> Response {
    match state
        .guild_service
        .join_guild(auth.user_id as u64, guild_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn update_guild_profile(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<UpdateGuildProfileRequest>,
) -> Response {
    match state
        .guild_service
        .update_guild_profile(
            auth.user_id as u64,
            guild_id,
            payload.description,
            payload.banner_url,
            payload.is_discoverable,
            payload.join_mode,
        )
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_guild_tags(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    _auth: AuthUser,
) -> Response {
    match state.guild_service.list_guild_tags(guild_id).await {
        Ok(items) => Json(GuildStringListResponse { items }).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_guild_categories(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    _auth: AuthUser,
) -> Response {
    match state.guild_service.list_guild_categories(guild_id).await {
        Ok(items) => Json(
            items.into_iter()
                .map(|item| GuildCategorySummary {
                    id: item.id,
                    slug: item.slug,
                    name: item.name,
                    sort_order: item.sort_order,
                    is_enabled: item.is_enabled,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn create_guild_category(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<UpdateGuildCategoryRequest>,
) -> Response {
    match state
        .guild_service
        .add_guild_category(auth.user_id as u64, guild_id, payload.category_id)
        .await
    {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn delete_guild_category(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<UpdateGuildCategoryRequest>,
) -> Response {
    match state
        .guild_service
        .delete_guild_category(auth.user_id as u64, guild_id, payload.category_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn create_guild_tag(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<CreateGuildTagRequest>,
) -> Response {
    match state
        .guild_service
        .create_guild_tag(auth.user_id as u64, guild_id, &payload.tag)
        .await
    {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn update_guild_tag(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<UpdateGuildTagRequest>,
) -> Response {
    match state
        .guild_service
        .update_guild_tag(
            auth.user_id as u64,
            guild_id,
            &payload.old_tag,
            &payload.new_tag,
        )
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn delete_guild_tag(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<DeleteGuildTagRequest>,
) -> Response {
    match state
        .guild_service
        .delete_guild_tag(auth.user_id as u64, guild_id, &payload.tag)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn list_guild_hot_topics(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    _auth: AuthUser,
) -> Response {
    match state.guild_service.list_guild_hot_topics(guild_id).await {
        Ok(items) => Json(GuildStringListResponse { items }).into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn create_guild_hot_topic(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<CreateGuildHotTopicRequest>,
) -> Response {
    match state
        .guild_service
        .create_guild_hot_topic(auth.user_id as u64, guild_id, &payload.topic)
        .await
    {
        Ok(()) => StatusCode::CREATED.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn update_guild_hot_topic(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<UpdateGuildHotTopicRequest>,
) -> Response {
    match state
        .guild_service
        .update_guild_hot_topic(
            auth.user_id as u64,
            guild_id,
            &payload.old_topic,
            &payload.new_topic,
        )
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
}

pub async fn delete_guild_hot_topic(
    State(state): State<SharedState>,
    Path(guild_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<DeleteGuildHotTopicRequest>,
) -> Response {
    match state
        .guild_service
        .delete_guild_hot_topic(auth.user_id as u64, guild_id, &payload.topic)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(err) => map_guild_error(err),
    }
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
        GuildError::InvalidTag => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild tag",
        ),
        GuildError::InvalidDescription => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild description",
        ),
        GuildError::InvalidBannerUrl => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild banner_url",
        ),
        GuildError::InvalidJoinMode => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild join_mode",
        ),
        GuildError::InvalidHotTopic => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidParams,
            "invalid guild hot topic",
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
        GuildError::GuildTagNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "guild tag not found",
        ),
        GuildError::GuildHotTopicNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "guild hot topic not found",
        ),
        GuildError::GuildCategoryNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "guild category not found",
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

fn guild_search_page_response(page: crate::service::guild_service::GuildSearchPage) -> Json<GuildSearchPage> {
    Json(GuildSearchPage {
        items: page
            .items
            .into_iter()
            .map(|g| GuildSearchSummary {
                id: g.id,
                name: g.name,
                description: g.description,
                is_discoverable: g.is_discoverable,
                join_mode: g.join_mode,
                is_joined: g.is_joined,
                founder_name: g.founder_name,
                tags: g.tags,
                hot_topics: g.hot_topics,
                member_count: g.member_count,
                interaction_heat: g.interaction_heat,
                matched_fields: g.matched_fields,
                score: g.score,
            })
            .collect::<Vec<_>>(),
        next_cursor: page.next_cursor,
    })
}

//! File: crates/app/src/http/channel.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Channel/guild list endpoints.
//! Comment: Wire to guild_service/channel_service later.

use axum::{extract::Path, extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;

#[derive(Serialize)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

// 列出用户所属频道的请求
// input: State 共享应用状态, AuthUser 认证用户信息
// output: Json<Vec<GuildSummary>> 用户所属频道列表
pub async fn list_guilds(
    State(state): State<SharedState>,
    auth: AuthUser,
) -> Json<Vec<GuildSummary>> {
    let guilds = state
        .guild_service
        .list_guilds(auth.user_id as u64)
        .into_iter()
        .map(|g| GuildSummary { id: g.id, name: g.name })
        .collect();
    Json(guilds)
}

#[derive(Deserialize)]
pub struct MarkReadRequest {
    pub last_read_message_id: u64,
}

// 请求：将频道最新消息标记为已读
pub async fn mark_read(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<MarkReadRequest>,
) -> Result<StatusCode, StatusCode> {
    state
        .read_service
        .mark_read(auth.user_id as u64, channel_id, payload.last_read_message_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
}

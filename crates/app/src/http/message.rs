//! File: crates/app/src/http/message.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Message history endpoints.
//! Comment: Wire to message_service later.

use axum::{extract::Path, extract::State, http::StatusCode, Json};
use serde::Serialize;

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;

// 消息视图结构体,用于展示频道消息的基本信息
#[derive(Serialize)]
pub struct MessageView {
    // 消息ID
    pub id: u64,
    // 频道ID
    pub channel_id: u64,
    // 消息作者ID
    pub author_id: u64,
    // 消息内容
    pub content: String,
}

// 请求：列表展示频道的所有信息
// input: State 共享应用状态, Path(channel_id) 频道ID, AuthUser 认证用户信息
// output: Json<Vec<MessageView>> 频道消息列表
pub async fn list_messages(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    _auth: AuthUser,
) -> Result<Json<Vec<MessageView>>, StatusCode> {
    let messages = state
        .message_service
        .list_messages(channel_id, 50)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(
        messages
            .into_iter()
            .map(|m| MessageView {
                id: m.id,
                channel_id: m.channel_id,
                author_id: m.author_id,
                content: m.content,
            })
            .collect(),
    ))
}

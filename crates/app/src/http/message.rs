//! File: crates/app/src/http/message.rs
//! Summary: Message history endpoints (DB-backed).
//! Comment: Uses MessageService for membership checks and sequencing.

use axum::{
    extract::Path, extract::Query, extract::State, http::StatusCode, response::IntoResponse,
    response::Response, Json,
};
use protocol::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;
use crate::http::error::{json_error, map_db_error};
use crate::service::message_service::MessageError;
use tracing::info;

#[derive(Serialize)]
pub struct MessageView {
    pub id: u64,
    pub channel_id: u64,
    pub author_id: u64,
    pub content: String,
    pub seq_in_channel: u64,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub before_seq: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Deserialize)]
pub struct SendMessageRequest {
    pub content: String,
    #[serde(default)]
    pub client_msg_id: String,
    pub reply_to_message_id: Option<u64>,
}

pub async fn list_messages(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    Query(query): Query<ListQuery>,
    auth: AuthUser,
) -> Response {
    let limit = query.limit.unwrap_or(50).min(100) as usize;
    match state
        .message_service
        .list_messages(auth.user_id as u64, channel_id, query.before_seq, limit)
        .await
    {
        Ok(result) => Json(
            result
                .messages
                .into_iter()
                .map(|m| MessageView {
                    id: m.id,
                    channel_id: m.channel_id,
                    author_id: m.author_id.0,
                    content: m.content,
                    seq_in_channel: m.seq_in_channel as u64,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_message_error(err),
    }
}

// TODO: 目前只能发送文本消息，后续可以加图片、文件等消息类型，并且 content 字段可以改成更通用的结构
// 输入参数：
// content（必填，字符串，消息内容），
// client_msg_id（必填，字符串，客户端消息 ID，用于幂等），
// reply_to_message_id（选填，整数，要回复的消息 ID）
// 输出参数：
// 成功：200 OK + 消息对象（包含 id、channel_id、author_id、content、seq_in_channel）
// 失败：错误响应
pub async fn send_message(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<SendMessageRequest>,
) -> Response {
    let client_msg_id = payload.client_msg_id.trim();
    if client_msg_id.is_empty() {
        return json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidClientMsgId,
            "client_msg_id is required",
        );
    }
    if client_msg_id.len() > 64 {
        return json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidClientMsgId,
            "client_msg_id is too long",
        );
    }

    info!(
        user_id = auth.user_id,
        channel_id,
        client_msg_id = client_msg_id,
        "send_message request"
    );
    match state
        .message_service
        .send_message(
            auth.user_id as u64,
            channel_id,
            payload.content.trim(),
            Some(client_msg_id),
            payload.reply_to_message_id,
        )
        .await
    {
        Ok(result) => (
            StatusCode::OK,
            Json(MessageView {
                id: result.message.id,
                channel_id: result.message.channel_id,
                author_id: result.message.author_id.0,
                content: result.message.content,
                seq_in_channel: result.message.seq_in_channel as u64,
            }),
        )
            .into_response(),
        Err(err) => map_message_error(err),
    }
}

// 映射MessageError 到 HTTP 错误响应，保持错误响应格式一致
fn map_message_error(err: MessageError) -> Response {
    match err {
        MessageError::InvalidContent => json_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidContent,
            "content is empty",
        ),
        MessageError::ChannelNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ChannelNotFound,
            "channel not found",
        ),
        MessageError::Forbidden => json_error(
            StatusCode::FORBIDDEN,
            ErrorCode::Forbidden,
            "permission denied",
        ),
        MessageError::ReplyToNotFound => json_error(
            StatusCode::NOT_FOUND,
            ErrorCode::ReplyToNotFound,
            "reply_to message not found",
        ),
        MessageError::Db(err) => map_db_error(err),
    }
}

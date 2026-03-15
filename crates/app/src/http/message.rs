//! File: crates/app/src/http/message.rs
//! Summary: Message history endpoints (DB-backed).
//! Comment: Uses MessageService for membership checks and sequencing.

use axum::{extract::Path, extract::Query, extract::State, http::StatusCode, response::IntoResponse, response::Response, Json};
use serde::{Deserialize, Serialize};

use crate::app_state::SharedState;
use crate::http::auth::AuthUser;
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
    pub client_msg_id: Option<String>,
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
        Ok(messages) => Json(
            messages
                .into_iter()
                .map(|m| MessageView {
                    id: m.id,
                    channel_id: m.channel_id,
                    author_id: m.author_id,
                    content: m.content,
                    seq_in_channel: m.seq_in_channel,
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => map_message_error(err),
    }
}

pub async fn send_message(
    State(state): State<SharedState>,
    Path(channel_id): Path<u64>,
    auth: AuthUser,
    Json(payload): Json<SendMessageRequest>,
) -> Response {
    info!(
        user_id = auth.user_id,
        channel_id,
        client_msg_id = payload.client_msg_id.as_deref().unwrap_or(""),
        "send_message request"
    );
    match state
        .message_service
        .send_message(
            auth.user_id as u64,
            channel_id,
            payload.content.trim(),
            payload.client_msg_id.as_deref(),
            payload.reply_to_message_id,
        )
        .await
    {
        Ok(message) => (
            StatusCode::OK,
            Json(MessageView {
                id: message.id,
                channel_id: message.channel_id,
                author_id: message.author_id,
                content: message.content,
                seq_in_channel: message.seq_in_channel,
            }),
        )
            .into_response(),
        Err(err) => map_message_error(err),
    }
}

fn map_message_error(err: MessageError) -> Response {
    match err {
        MessageError::InvalidContent => (
            StatusCode::BAD_REQUEST,
            Json(error_body("INVALID_CONTENT", "content is empty")),
        )
            .into_response(),
        MessageError::ChannelNotFound => (
            StatusCode::NOT_FOUND,
            Json(error_body("CHANNEL_NOT_FOUND", "channel not found")),
        )
            .into_response(),
        MessageError::Forbidden => (
            StatusCode::FORBIDDEN,
            Json(error_body("FORBIDDEN", "permission denied")),
        )
            .into_response(),
        MessageError::ReplyToNotFound => (
            StatusCode::NOT_FOUND,
            Json(error_body("REPLY_TO_NOT_FOUND", "reply_to message not found")),
        )
            .into_response(),
        MessageError::Db(err) => map_db_error(err),
    }
}

fn map_db_error(err: sqlx::Error) -> Response {
    if let sqlx::Error::Database(db_err) = &err {
        if let Some(code) = db_err.code() {
            if code == "23503" {
                return (
                    StatusCode::NOT_FOUND,
                    Json(error_body("CHANNEL_NOT_FOUND", "channel not found")),
                )
                    .into_response();
            }
            if code == "42P01" {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(error_body("UNDEFINED_TABLE", "undefined table")),
                )
                    .into_response();
            }
            if code == "42703" {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(error_body("UNDEFINED_COLUMN", "undefined column")),
                )
                    .into_response();
            }
        }
    }

    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(error_body("INTERNAL_ERROR", "internal server error")),
    )
        .into_response()
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
}

fn error_body(code: &'static str, message: &'static str) -> ErrorBody {
    ErrorBody { code, message }
}

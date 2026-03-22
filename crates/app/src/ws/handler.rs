//! File: crates/app/src/ws/handler.rs
//! Summary: Minimal WS handler that supports hello, identify and heartbeat_ack.

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use common::UserId;
use protocol::client::{ClientEnvelope, ClientOp, HeartbeatReq, IdentifyReq};
use protocol::server::{HeartbeatAck, HelloEvent};
use protocol::{ErrorCode, ReadyEvent, ServerEnvelope, ServerOp};
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::app_state::SharedState;
use crate::infra::jwt::decode_token;
use crate::service::auth_service::AuthError;
use crate::ws::error::error_envelope;
use crate::ws::heartbeat::HEARTBEAT_INTERVAL_MS;

pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: SharedState) {
    if send_json(
        &mut socket,
        &ServerEnvelope {
            op: ServerOp::Hello,
            req_id: None,
            seq: None,
            ack_seq: None,
            data: HelloEvent {
                heartbeat_interval_ms: HEARTBEAT_INTERVAL_MS,
                session_id: None,
            },
        },
    )
    .await
    .is_err()
    {
        return;
    }

    while let Some(Ok(message)) = socket.recv().await {
        match message {
            Message::Text(text) => {
                if handle_text_message(&mut socket, &state, &text).await.is_err() {
                    break;
                }
            }
            Message::Close(_) => break,
            Message::Ping(payload) => {
                if socket.send(Message::Pong(payload)).await.is_err() {
                    break;
                }
            }
            Message::Binary(_) | Message::Pong(_) => {}
        }
    }
}

async fn handle_text_message(
    socket: &mut WebSocket,
    state: &SharedState,
    text: &str,
) -> Result<(), ()> {
    let envelope = match serde_json::from_str::<ClientEnvelope<serde_json::Value>>(text) {
        Ok(envelope) => envelope,
        Err(_) => {
            return send_json(
                socket,
                &error_envelope(None, ErrorCode::InvalidParams, "invalid websocket payload"),
            )
            .await;
        }
    };

    match envelope.op {
        ClientOp::Identify => {
            let identify =
                serde_json::from_value::<IdentifyReq>(envelope.data).map_err(|_| ())?;
            handle_identify(socket, state, envelope.req_id, identify).await
        }
        ClientOp::Heartbeat => {
            let heartbeat = serde_json::from_value::<HeartbeatReq>(envelope.data).map_err(|_| ())?;
            let ack = ServerEnvelope {
                op: ServerOp::HeartbeatAck,
                req_id: envelope.req_id,
                seq: None,
                ack_seq: None,
                data: HeartbeatAck {
                    last_seq: heartbeat.last_seq,
                },
            };
            send_json(socket, &ack).await
        }
        _ => {
            let error = error_envelope(
                envelope.req_id,
                ErrorCode::InvalidParams,
                "unsupported websocket op in heartbeat-only path",
            );
            send_json(socket, &error).await
        }
    }
}

async fn handle_identify(
    socket: &mut WebSocket,
    state: &SharedState,
    req_id: Option<String>,
    identify: IdentifyReq,
) -> Result<(), ()> {
    let claims = match decode_token(&identify.token) {
        Ok(claims) => claims,
        Err(_) => {
            let error = error_envelope(req_id, ErrorCode::Unauthorized, "invalid token");
            return send_json(socket, &error).await;
        }
    };

    if let Err(err) = state.auth_service.ensure_user_can_access(claims.sub).await {
        let (code, message) = match err {
            AuthError::AccountUnverified => {
                (ErrorCode::AccountUnverified, "account is unverified")
            }
            AuthError::AccountDisabled => (ErrorCode::AccountDisabled, "account is disabled"),
            AuthError::AccountDeleted => (ErrorCode::AccountDeleted, "account is deleted"),
            AuthError::InvalidCredentials => (ErrorCode::Unauthorized, "invalid token"),
            AuthError::Jwt(_) | AuthError::Sql(_) | AuthError::UserExists => {
                (ErrorCode::InternalError, "internal server error")
            }
        };
        let error = error_envelope(req_id, code, message);
        return send_json(socket, &error).await;
    }

    let profile = match state.user_service.get_self_profile(claims.sub as u64).await {
        Ok(profile) => profile,
        Err(_) => {
            let error = error_envelope(req_id, ErrorCode::InternalError, "internal server error");
            return send_json(socket, &error).await;
        }
    };

    let ready = ServerEnvelope {
        op: ServerOp::Ready,
        req_id,
        seq: None,
        ack_seq: None,
        data: ReadyEvent {
            user: protocol::model::UserView {
                id: UserId(profile.id),
                username: profile.username,
                display_name: profile.display_name,
            },
            session_id: generate_session_id(claims.sub),
        },
    };

    send_json(socket, &ready).await
}

async fn send_json<T: Serialize>(socket: &mut WebSocket, value: &T) -> Result<(), ()> {
    let text = serde_json::to_string(value).map_err(|_| ())?;
    socket.send(Message::Text(text.into())).await.map_err(|_| ())
}

fn generate_session_id(user_id: i64) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    format!("ws-{}-{}", user_id, millis)
}

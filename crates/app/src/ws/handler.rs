//! File: crates/app/src/ws/handler.rs
//! Summary: Minimal WS handler that supports hello and heartbeat_ack.

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use protocol::client::{ClientEnvelope, ClientOp, HeartbeatReq};
use protocol::server::{HeartbeatAck, HelloEvent};
use protocol::{ErrorCode, ServerEnvelope, ServerOp};
use serde::Serialize;

use crate::app_state::SharedState;
use crate::ws::error::error_envelope;
use crate::ws::heartbeat::HEARTBEAT_INTERVAL_MS;

pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    State(_state): State<SharedState>,
) -> Response {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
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
                if handle_text_message(&mut socket, &text).await.is_err() {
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

async fn handle_text_message(socket: &mut WebSocket, text: &str) -> Result<(), ()> {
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

async fn send_json<T: Serialize>(socket: &mut WebSocket, value: &T) -> Result<(), ()> {
    let text = serde_json::to_string(value).map_err(|_| ())?;
    socket.send(Message::Text(text.into())).await.map_err(|_| ())
}

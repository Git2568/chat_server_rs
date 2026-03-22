// File: examples/generate_json.rs
// Generated: 2026-03-12 11:25:00 +08:00
// Author: Codex (assistant)
// Summary: Generate protocol JSON examples and optional consistency check.
// Comment: Run with `cargo run --example generate_json -- --check`.
// Reminder:
// - Keep examples in sync with protocol types; use this as a CI-able check.
// - Do not rely on extra tooling; this should work from a clean repo.

use protocol::client::{
    ClientEnvelope, ClientOp, FetchHistoryReq, HeartbeatReq, HelloReq, IdentifyReq, JoinChannelReq,
    LeaveChannelReq, MarkReadReq, ResumeReq, SendMessageReq, TypingReq,
};
use protocol::model::{
    ChannelView, MessageView, PresenceEvent, ReadyEvent, ResumedEvent, UserTypingEvent, UserView,
};
use protocol::server::{
    ErrorEvent, HeartbeatAck, HelloEvent, HistoryChunkEvent, MessageCreatedEvent, ReadUpdatedEvent,
    ServerEnvelope, ServerOp,
};
use protocol::ErrorCode;
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let check_mode = args.iter().any(|a| a == "--check");

    let client_hello = ClientEnvelope {
        op: ClientOp::Hello,
        req_id: Some("req-0".to_string()),
        seq: None,
        ack_seq: None,
        data: HelloReq {
            client_name: "desktop".to_string(),
            client_version: "0.1.0".to_string(),
        },
    };

    let client_identify = ClientEnvelope {
        op: ClientOp::Identify,
        req_id: Some("req-1".to_string()),
        seq: None,
        ack_seq: None,
        data: IdentifyReq {
            token: "token-xyz".to_string(),
            client_name: "desktop".to_string(),
            client_version: "0.1.0".to_string(),
        },
    };

    let client_heartbeat = ClientEnvelope {
        op: ClientOp::Heartbeat,
        req_id: None,
        seq: None,
        ack_seq: Some(42),
        data: HeartbeatReq { last_seq: Some(42) },
    };

    let client_resume = ClientEnvelope {
        op: ClientOp::Resume,
        req_id: Some("req-1r".to_string()),
        seq: None,
        ack_seq: None,
        data: ResumeReq {
            session_id: "sess-1".to_string(),
            last_seq: 12,
        },
    };

    let client_send_message = ClientEnvelope {
        op: ClientOp::SendMessage,
        req_id: Some("req-2".to_string()),
        seq: None,
        ack_seq: None,
        data: SendMessageReq {
            channel_id: 1001,
            client_msg_id: Some("cli-msg-1".to_string()),
            reply_to_message_id: Some(9000),
            content: "hello world".to_string(),
        },
    };

    let client_fetch_history = ClientEnvelope {
        op: ClientOp::FetchHistory,
        req_id: Some("req-3".to_string()),
        seq: None,
        ack_seq: None,
        data: FetchHistoryReq {
            channel_id: 1001,
            before_seq: Some(10),
            limit: Some(50),
        },
    };

    let client_mark_read = ClientEnvelope {
        op: ClientOp::MarkRead,
        req_id: Some("req-4".to_string()),
        seq: None,
        ack_seq: None,
        data: MarkReadReq {
            channel_id: 1001,
            last_read_seq_in_channel: 10,
        },
    };

    let client_typing_start = ClientEnvelope {
        op: ClientOp::TypingStart,
        req_id: None,
        seq: None,
        ack_seq: None,
        data: TypingReq { channel_id: 1001 },
    };

    let client_typing_stop = ClientEnvelope {
        op: ClientOp::TypingStop,
        req_id: None,
        seq: None,
        ack_seq: None,
        data: TypingReq { channel_id: 1001 },
    };

    let client_join_channel = ClientEnvelope {
        op: ClientOp::JoinChannel,
        req_id: Some("req-5".to_string()),
        seq: None,
        ack_seq: None,
        data: JoinChannelReq { channel_id: 1001 },
    };

    let client_leave_channel = ClientEnvelope {
        op: ClientOp::LeaveChannel,
        req_id: Some("req-6".to_string()),
        seq: None,
        ack_seq: None,
        data: LeaveChannelReq { channel_id: 1001 },
    };

    let server_hello_ack = ServerEnvelope {
        op: ServerOp::Hello,
        req_id: None,
        seq: Some(1),
        ack_seq: None,
        data: HelloEvent {
            heartbeat_interval_ms: 45_000,
            session_id: Some("sess-1".to_string()),
        },
    };

    let user = UserView {
        id: common::UserId(42),
        username: "alice".to_string(),
        display_name: "Alice".to_string(),
    };

    let message = MessageView {
        id: 9001,
        channel_id: 1001,
        author_id: user.id,
        content: "hello world".to_string(),
        seq_in_channel: 2,
        client_msg_id: Some("cli-msg-1".to_string()),
        reply_to_message_id: Some(9000),
        created_at_ms: 1_710_000_000_000,
    };

    let server_ready = ServerEnvelope {
        op: ServerOp::Ready,
        req_id: None,
        seq: Some(1),
        ack_seq: None,
        data: ReadyEvent {
            user: user.clone(),
            session_id: "sess-1".to_string(),
        },
    };

    let server_resumed = ServerEnvelope {
        op: ServerOp::Resumed,
        req_id: None,
        seq: Some(12),
        ack_seq: None,
        data: ResumedEvent {
            session_id: "sess-1".to_string(),
            last_seq: 12,
        },
    };

    let server_heartbeat_ack = ServerEnvelope {
        op: ServerOp::HeartbeatAck,
        req_id: None,
        seq: Some(12),
        ack_seq: None,
        data: HeartbeatAck { last_seq: Some(12) },
    };

    let server_message_created = ServerEnvelope {
        op: ServerOp::MessageCreated,
        req_id: None,
        seq: Some(2),
        ack_seq: None,
        data: MessageCreatedEvent {
            channel_id: 1001,
            message: message.clone(),
        },
    };

    let server_history_chunk = ServerEnvelope {
        op: ServerOp::HistoryChunk,
        req_id: Some("req-3".to_string()),
        seq: Some(10),
        ack_seq: None,
        data: HistoryChunkEvent {
            channel_id: 1001,
            messages: vec![message.clone()],
            has_more: true,
        },
    };

    let server_read_updated = ServerEnvelope {
        op: ServerOp::ReadUpdated,
        req_id: None,
        seq: Some(11),
        ack_seq: None,
        data: ReadUpdatedEvent {
            channel_id: 1001,
            user_id: user.id,
            last_read_seq_in_channel: 10,
        },
    };

    let server_presence_updated = ServerEnvelope {
        op: ServerOp::PresenceUpdated,
        req_id: None,
        seq: Some(12),
        ack_seq: None,
        data: PresenceEvent {
            user_id: user.id,
            status: "online".to_string(),
        },
    };

    let server_user_typing = ServerEnvelope {
        op: ServerOp::UserTyping,
        req_id: None,
        seq: Some(13),
        ack_seq: None,
        data: UserTypingEvent {
            channel_id: 1001,
            user_id: user.id,
            is_typing: true,
        },
    };

    let server_error_invalid_token = ServerEnvelope {
        op: ServerOp::Error,
        req_id: Some("req-2".to_string()),
        seq: Some(14),
        ack_seq: None,
        data: ErrorEvent {
            code: ErrorCode::Unauthorized,
            message: "token expired".to_string(),
        },
    };

    let server_error_rate_limited = ServerEnvelope {
        op: ServerOp::Error,
        req_id: Some("req-2".to_string()),
        seq: Some(15),
        ack_seq: None,
        data: ErrorEvent {
            code: ErrorCode::InternalError,
            message: "too many requests".to_string(),
        },
    };

    let server_error_channel_not_found = ServerEnvelope {
        op: ServerOp::Error,
        req_id: Some("req-3".to_string()),
        seq: Some(16),
        ack_seq: None,
        data: ErrorEvent {
            code: ErrorCode::ChannelNotFound,
            message: "channel does not exist".to_string(),
        },
    };

    let channel = ChannelView {
        id: 1001,
        guild_id: Some(7001),
        name: "general".to_string(),
    };

    let base_dir = Path::new("examples.json");
    let client_dir = base_dir.join("client");
    let client_typings_dir = client_dir.join("typings");
    let server_dir = base_dir.join("server");
    let server_events_dir = server_dir.join("events");
    let server_responses_dir = server_dir.join("responses");
    let server_errors_dir = server_dir.join("errors");
    let shared_dir = base_dir.join("shared");

    let files = [
        (
            client_dir.join("hello.json"),
            serde_json::to_string_pretty(&client_hello).expect("serialize client hello"),
        ),
        (
            client_dir.join("identify.json"),
            serde_json::to_string_pretty(&client_identify).expect("serialize client identify"),
        ),
        (
            client_dir.join("resume.json"),
            serde_json::to_string_pretty(&client_resume).expect("serialize client resume"),
        ),
        (
            client_dir.join("heartbeat.json"),
            serde_json::to_string_pretty(&client_heartbeat).expect("serialize client heartbeat"),
        ),
        (
            client_dir.join("send_message.json"),
            serde_json::to_string_pretty(&client_send_message)
                .expect("serialize client send_message"),
        ),
        (
            client_dir.join("fetch_history.json"),
            serde_json::to_string_pretty(&client_fetch_history)
                .expect("serialize client fetch_history"),
        ),
        (
            client_dir.join("mark_read.json"),
            serde_json::to_string_pretty(&client_mark_read).expect("serialize client mark_read"),
        ),
        (
            client_typings_dir.join("start.json"),
            serde_json::to_string_pretty(&client_typing_start)
                .expect("serialize client typing_start"),
        ),
        (
            client_typings_dir.join("stop.json"),
            serde_json::to_string_pretty(&client_typing_stop)
                .expect("serialize client typing_stop"),
        ),
        (
            client_dir.join("join_channel.json"),
            serde_json::to_string_pretty(&client_join_channel)
                .expect("serialize client join_channel"),
        ),
        (
            client_dir.join("leave_channel.json"),
            serde_json::to_string_pretty(&client_leave_channel)
                .expect("serialize client leave_channel"),
        ),
        (
            server_responses_dir.join("hello.json"),
            serde_json::to_string_pretty(&server_hello_ack).expect("serialize server hello"),
        ),
        (
            server_responses_dir.join("heartbeat_ack.json"),
            serde_json::to_string_pretty(&server_heartbeat_ack)
                .expect("serialize server heartbeat_ack"),
        ),
        (
            server_events_dir.join("ready.json"),
            serde_json::to_string_pretty(&server_ready).expect("serialize server ready"),
        ),
        (
            server_events_dir.join("resumed.json"),
            serde_json::to_string_pretty(&server_resumed).expect("serialize server resumed"),
        ),
        (
            server_events_dir.join("message_created.json"),
            serde_json::to_string_pretty(&server_message_created)
                .expect("serialize server message_created"),
        ),
        (
            server_events_dir.join("history_chunk.json"),
            serde_json::to_string_pretty(&server_history_chunk)
                .expect("serialize server history_chunk"),
        ),
        (
            server_events_dir.join("read_updated.json"),
            serde_json::to_string_pretty(&server_read_updated)
                .expect("serialize server read_updated"),
        ),
        (
            server_events_dir.join("presence_updated.json"),
            serde_json::to_string_pretty(&server_presence_updated)
                .expect("serialize server presence_updated"),
        ),
        (
            server_events_dir.join("user_typing.json"),
            serde_json::to_string_pretty(&server_user_typing)
                .expect("serialize server user_typing"),
        ),
        (
            server_errors_dir.join("invalid_token.json"),
            serde_json::to_string_pretty(&server_error_invalid_token)
                .expect("serialize server error invalid_token"),
        ),
        (
            server_errors_dir.join("rate_limited.json"),
            serde_json::to_string_pretty(&server_error_rate_limited)
                .expect("serialize server error rate_limited"),
        ),
        (
            server_errors_dir.join("channel_not_found.json"),
            serde_json::to_string_pretty(&server_error_channel_not_found)
                .expect("serialize server error channel_not_found"),
        ),
        (
            server_responses_dir.join("fetch_history_chunk.json"),
            serde_json::to_string_pretty(&server_history_chunk)
                .expect("serialize server fetch_history_chunk"),
        ),
        (
            shared_dir.join("message_view.json"),
            serde_json::to_string_pretty(&message).expect("serialize shared message_view"),
        ),
        (
            shared_dir.join("user_view.json"),
            serde_json::to_string_pretty(&user).expect("serialize shared user_view"),
        ),
        (
            shared_dir.join("channel_view.json"),
            serde_json::to_string_pretty(&channel).expect("serialize shared channel_view"),
        ),
    ];

    if check_mode {
        for (path, output) in files.iter() {
            let existing =
                fs::read_to_string(path).unwrap_or_else(|_| panic!("missing {}", path.display()));
            assert_eq!(
                normalize_newlines(&existing),
                normalize_newlines(output),
                "protocol examples are out of date; re-run without --check"
            );
        }
        return;
    }

    fs::create_dir_all(&client_dir).expect("create client examples dir");
    fs::create_dir_all(&client_typings_dir).expect("create client typings dir");
    fs::create_dir_all(&server_dir).expect("create server examples dir");
    fs::create_dir_all(&server_events_dir).expect("create server events dir");
    fs::create_dir_all(&server_responses_dir).expect("create server responses dir");
    fs::create_dir_all(&server_errors_dir).expect("create server errors dir");
    fs::create_dir_all(&shared_dir).expect("create shared examples dir");

    for (path, output) in files.iter() {
        fs::write(path, output).expect("write protocol example");
        println!("Wrote {}", path.display());
    }
}

fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

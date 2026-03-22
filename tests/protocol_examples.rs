// File: tests/protocol_examples.rs
// Generated: 2026-03-12 11:25:00 +08:00
// Author: Codex (assistant)
// Summary: Integration test that validates protocol JSON examples.
// Comment: This test deserializes fixed JSON and asserts key fields.

use protocol::client::{ClientEnvelope, ClientOp, HeartbeatReq, IdentifyReq, SendMessageReq};
use protocol::model::MessageView;
use protocol::server::{HelloEvent, MessageCreatedEvent, ServerEnvelope, ServerOp};
use protocol::ErrorCode;
use serde::Deserialize;
use std::fs;

// 这个测试确保 protocol/examples.json 中的 JSON 示例能够正确反序列化为协议定义的 Rust 结构体，
// 并且关键字段具有预期的值。这有助于验证文档中的示例与实际协议实现的一致性。
#[test]
fn protocol_examples_match_expected_fields() {
    let hello: ClientEnvelope<protocol::client::HelloReq> =
        read_json("examples.json/client/hello.json");
    let identify: ClientEnvelope<IdentifyReq> = read_json("examples.json/client/identify.json");
    let resume: ClientEnvelope<protocol::client::ResumeReq> =
        read_json("examples.json/client/resume.json");
    let heartbeat: ClientEnvelope<HeartbeatReq> = read_json("examples.json/client/heartbeat.json");
    let send_message: ClientEnvelope<SendMessageReq> =
        read_json("examples.json/client/send_message.json");
    let fetch_history: ClientEnvelope<protocol::client::FetchHistoryReq> =
        read_json("examples.json/client/fetch_history.json");
    let mark_read: ClientEnvelope<protocol::client::MarkReadReq> =
        read_json("examples.json/client/mark_read.json");
    let typing_start: ClientEnvelope<protocol::client::TypingReq> =
        read_json("examples.json/client/typings/start.json");
    let typing_stop: ClientEnvelope<protocol::client::TypingReq> =
        read_json("examples.json/client/typings/stop.json");
    let join_channel: ClientEnvelope<protocol::client::JoinChannelReq> =
        read_json("examples.json/client/join_channel.json");
    let leave_channel: ClientEnvelope<protocol::client::LeaveChannelReq> =
        read_json("examples.json/client/leave_channel.json");

    let hello_ack: ServerEnvelope<HelloEvent> =
        read_json("examples.json/server/responses/hello.json");
    let heartbeat_ack: ServerEnvelope<protocol::server::HeartbeatAck> =
        read_json("examples.json/server/responses/heartbeat_ack.json");
    let ready: ServerEnvelope<protocol::model::ReadyEvent> =
        read_json("examples.json/server/events/ready.json");
    let resumed: ServerEnvelope<protocol::model::ResumedEvent> =
        read_json("examples.json/server/events/resumed.json");
    let message_created: ServerEnvelope<MessageCreatedEvent> =
        read_json("examples.json/server/events/message_created.json");
    let history_chunk: ServerEnvelope<protocol::server::HistoryChunkEvent> =
        read_json("examples.json/server/events/history_chunk.json");
    let read_updated: ServerEnvelope<protocol::server::ReadUpdatedEvent> =
        read_json("examples.json/server/events/read_updated.json");
    let presence_updated: ServerEnvelope<protocol::model::PresenceEvent> =
        read_json("examples.json/server/events/presence_updated.json");
    let user_typing: ServerEnvelope<protocol::model::UserTypingEvent> =
        read_json("examples.json/server/events/user_typing.json");
    let error_invalid_token: ServerEnvelope<protocol::server::ErrorEvent> =
        read_json("examples.json/server/errors/invalid_token.json");
    let error_rate_limited: ServerEnvelope<protocol::server::ErrorEvent> =
        read_json("examples.json/server/errors/rate_limited.json");
    let error_channel_not_found: ServerEnvelope<protocol::server::ErrorEvent> =
        read_json("examples.json/server/errors/channel_not_found.json");
    let fetch_history_chunk: ServerEnvelope<protocol::server::HistoryChunkEvent> =
        read_json("examples.json/server/responses/fetch_history_chunk.json");

    let message_view: MessageView = read_json("examples.json/shared/message_view.json");
    let user_view: protocol::model::UserView = read_json("examples.json/shared/user_view.json");
    let channel_view: protocol::model::ChannelView =
        read_json("examples.json/shared/channel_view.json");

    // Client: Identify
    assert!(matches!(identify.op, ClientOp::Identify));
    assert_eq!(identify.req_id.as_deref(), Some("req-1"));
    assert_eq!(identify.data.token, "token-xyz");
    assert_eq!(identify.data.client_name, "desktop");
    assert_eq!(identify.data.client_version, "0.1.0");

    // Client: Heartbeat
    assert!(matches!(heartbeat.op, ClientOp::Heartbeat));
    assert_eq!(heartbeat.ack_seq, Some(42));
    assert_eq!(heartbeat.data.last_seq, Some(42));

    // Client: SendMessage
    assert!(matches!(send_message.op, ClientOp::SendMessage));
    assert_eq!(send_message.req_id.as_deref(), Some("req-2"));
    assert_eq!(send_message.data.channel_id, 1001);
    assert_eq!(
        send_message.data.client_msg_id.as_deref(),
        Some("cli-msg-1")
    );
    assert_eq!(send_message.data.reply_to_message_id, Some(9000));
    assert_eq!(send_message.data.content, "hello world");

    // Client: Hello
    assert!(matches!(hello.op, ClientOp::Hello));
    assert_eq!(hello.req_id.as_deref(), Some("req-0"));
    assert_eq!(hello.data.client_name, "desktop");

    // Client: Resume
    assert!(matches!(resume.op, ClientOp::Resume));
    assert_eq!(resume.req_id.as_deref(), Some("req-1r"));
    assert_eq!(resume.data.session_id, "sess-1");
    assert_eq!(resume.data.last_seq, 12);

    // Client: FetchHistory
    assert!(matches!(fetch_history.op, ClientOp::FetchHistory));
    assert_eq!(fetch_history.req_id.as_deref(), Some("req-3"));
    assert_eq!(fetch_history.data.channel_id, 1001);
    assert_eq!(fetch_history.data.before_seq, Some(10));
    assert_eq!(fetch_history.data.limit, Some(50));

    // Client: MarkRead
    assert!(matches!(mark_read.op, ClientOp::MarkRead));
    assert_eq!(mark_read.req_id.as_deref(), Some("req-4"));
    assert_eq!(mark_read.data.last_read_seq_in_channel, 10);

    // Client: Typing
    assert!(matches!(typing_start.op, ClientOp::TypingStart));
    assert!(matches!(typing_stop.op, ClientOp::TypingStop));

    // Client: Join/Leave
    assert!(matches!(join_channel.op, ClientOp::JoinChannel));
    assert!(matches!(leave_channel.op, ClientOp::LeaveChannel));

    // Server: HelloAck
    assert!(matches!(hello_ack.op, ServerOp::Hello));
    assert_eq!(hello_ack.seq, Some(1));
    assert_eq!(hello_ack.data.heartbeat_interval_ms, 45_000);
    assert_eq!(hello_ack.data.session_id.as_deref(), Some("sess-1"));

    // Server: HeartbeatAck
    assert!(matches!(heartbeat_ack.op, ServerOp::HeartbeatAck));
    assert_eq!(heartbeat_ack.data.last_seq, Some(12));

    // Server: Ready
    assert!(matches!(ready.op, ServerOp::Ready));
    assert_eq!(ready.data.session_id, "sess-1");

    // Server: Resumed
    assert!(matches!(resumed.op, ServerOp::Resumed));
    assert_eq!(resumed.data.last_seq, 12);

    // Server: MessageCreated
    assert!(matches!(message_created.op, ServerOp::MessageCreated));
    assert_eq!(message_created.seq, Some(2));
    let msg: &MessageView = &message_created.data.message;
    assert_eq!(msg.id, 9001);
    assert_eq!(msg.channel_id, 1001);
    assert_eq!(msg.author_id.0, 42);
    assert_eq!(msg.content, "hello world");
    assert_eq!(msg.seq_in_channel, 2);

    // Server: HistoryChunk
    assert!(matches!(history_chunk.op, ServerOp::HistoryChunk));
    assert!(history_chunk.data.has_more);
    assert_eq!(history_chunk.data.messages.len(), 1);

    // Server: ReadUpdated
    assert!(matches!(read_updated.op, ServerOp::ReadUpdated));
    assert_eq!(read_updated.data.last_read_seq_in_channel, 10);

    // Server: PresenceUpdated
    assert!(matches!(presence_updated.op, ServerOp::PresenceUpdated));
    assert_eq!(presence_updated.data.status, "online");

    // Server: UserTyping
    assert!(matches!(user_typing.op, ServerOp::UserTyping));
    assert!(user_typing.data.is_typing);

    // Server: Error (invalid_token)
    assert!(matches!(error_invalid_token.op, ServerOp::Error));
    assert_eq!(error_invalid_token.data.code, ErrorCode::Unauthorized);

    // Server: Error (rate_limited)
    assert!(matches!(error_rate_limited.op, ServerOp::Error));
    assert_eq!(error_rate_limited.data.code, ErrorCode::InternalError);

    // Server: Error (channel_not_found)
    assert!(matches!(error_channel_not_found.op, ServerOp::Error));
    assert_eq!(
        error_channel_not_found.data.code,
        ErrorCode::ChannelNotFound
    );

    // Server: fetch_history_chunk (legacy placement)
    assert!(matches!(fetch_history_chunk.op, ServerOp::HistoryChunk));
    assert_eq!(fetch_history_chunk.data.channel_id, 1001);

    // Shared: MessageView
    assert_eq!(message_view.id, 9001);
    assert_eq!(message_view.channel_id, 1001);
    assert_eq!(message_view.author_id.0, 42);
    assert_eq!(message_view.content, "hello world");
    assert_eq!(message_view.seq_in_channel, 2);

    // Shared: UserView
    assert_eq!(user_view.id.0, 42);
    assert_eq!(user_view.username, "alice");
    assert_eq!(user_view.display_name, "Alice");

    // Shared: ChannelView
    assert_eq!(channel_view.id, 1001);
    assert_eq!(channel_view.guild_id, Some(7001));
    assert_eq!(channel_view.name, "general");
}

// 辅助函数：读取 JSON 文件并反序列化为指定类型
fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> T {
    let json = fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("missing {}; run `cargo run --example generate_json`", path));
    serde_json::from_str(&json).unwrap_or_else(|_| panic!("failed to parse {}", path))
}

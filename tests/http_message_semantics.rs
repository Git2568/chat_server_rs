// File: tests/http_message_semantics.rs
// Summary: HTTP tests for message permissions and pagination semantics.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

#[tokio::test]
async fn http_message_end_to_end_send_then_fetch_history() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_roundtrip").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    let send_body = serde_json::json!({
        "content": "hello roundtrip",
        "client_msg_id": "roundtrip-1"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(send_body))
                .unwrap(),
        )
        .await
        .expect("send response");
    assert_eq!(response.status(), StatusCode::OK);
    let sent = read_json(response).await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages?limit=10")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("fetch response");
    assert_eq!(response.status(), StatusCode::OK);
    let messages = read_json(response).await;
    let arr = messages.as_array().expect("messages array");
    let last = arr.last().expect("last message");

    assert_eq!(last["id"], sent["id"]);
    assert_eq!(last["seq_in_channel"], sent["seq_in_channel"]);
    assert_eq!(last["content"], "hello roundtrip");
    assert_eq!(last["channel_id"], 1);
}

#[tokio::test]
async fn http_fetch_history_before_seq_and_limit_semantics() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_history").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;
    seed_message(&pool, 1, user_id, 1001, 1, "m1").await;
    seed_message(&pool, 1, user_id, 1002, 2, "m2").await;
    seed_message(&pool, 1, user_id, 1003, 3, "m3").await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages?before_seq=3&limit=2")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("history response");
    assert_eq!(response.status(), StatusCode::OK);
    let messages = read_json(response).await;
    let arr = messages.as_array().expect("messages array");

    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["seq_in_channel"], 1);
    assert_eq!(arr[0]["content"], "m1");
    assert_eq!(arr[1]["seq_in_channel"], 2);
    assert_eq!(arr[1]["content"], "m2");
}

#[tokio::test]
async fn http_fetch_history_uses_default_limit_and_caps_max_limit() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_limit").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    for seq in 1..=120_i64 {
        seed_message(
            &pool,
            1,
            user_id,
            5000 + seq,
            seq,
            &format!("m{seq}"),
        )
        .await;
    }

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("default limit response");
    assert_eq!(response.status(), StatusCode::OK);
    let default_messages = read_json(response).await;
    let default_arr = default_messages.as_array().expect("messages array");
    assert_eq!(default_arr.len(), 50);
    assert_eq!(default_arr.first().expect("first")["seq_in_channel"], 71);
    assert_eq!(default_arr.last().expect("last")["seq_in_channel"], 120);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages?limit=999")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("capped limit response");
    assert_eq!(response.status(), StatusCode::OK);
    let capped_messages = read_json(response).await;
    let capped_arr = capped_messages.as_array().expect("messages array");
    assert_eq!(capped_arr.len(), 100);
    assert_eq!(capped_arr.first().expect("first")["seq_in_channel"], 21);
    assert_eq!(capped_arr.last().expect("last")["seq_in_channel"], 120);
}

#[tokio::test]
async fn http_message_related_endpoints_forbid_non_member() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    seed_guild_and_channel(&pool, 100).await;

    let (token, outsider_id) = register_user(&app, "outsider").await;
    support::activate_user(&pool, outsider_id).await;
    assert!(outsider_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let send_body = serde_json::json!({
        "content": "intrude",
        "client_msg_id": "outsider-1"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(send_body))
                .unwrap(),
        )
        .await
        .expect("send forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let read_body = serde_json::json!({
        "last_read_seq_in_channel": 10
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/read")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(read_body))
                .unwrap(),
        )
        .await
        .expect("mark_read forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");
}

#[tokio::test]
async fn http_private_channel_member_can_send_fetch_and_mark_read() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "dm_member").await;
    support::activate_user(&pool, user_id).await;
    seed_private_channel_with_member(&pool, 10, user_id).await;

    let send_body = serde_json::json!({
        "content": "dm hello",
        "client_msg_id": "dm-1"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(send_body))
                .unwrap(),
        )
        .await
        .expect("private send response");
    assert_eq!(response.status(), StatusCode::OK);
    let sent = read_json(response).await;
    assert_eq!(sent["channel_id"], 10);
    assert_eq!(sent["author_id"], user_id);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("private fetch response");
    assert_eq!(response.status(), StatusCode::OK);
    let messages = read_json(response).await;
    let arr = messages.as_array().expect("messages array");
    let last = arr.last().expect("last message");
    assert_eq!(last["id"], sent["id"]);
    assert_eq!(last["content"], "dm hello");

    let read_body = serde_json::json!({
        "last_read_seq_in_channel": sent["seq_in_channel"]
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/read")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(read_body))
                .unwrap(),
        )
        .await
        .expect("private mark read response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let record = sqlx::query!(
        r#"
        SELECT last_read_seq_in_channel
        FROM read_cursors
        WHERE user_id = $1 AND channel_id = 10
        "#,
        user_id
    )
    .fetch_one(&pool)
    .await
    .expect("fetch read cursor");
    assert_eq!(
        record.last_read_seq_in_channel,
        sent["seq_in_channel"].as_i64()
    );
}

#[tokio::test]
async fn http_private_channel_forbids_non_member_for_message_endpoints() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 200, "dm_owner").await;
    seed_private_channel_with_member(&pool, 10, 200).await;

    let (token, outsider_id) = register_user(&app, "dm_outsider").await;
    support::activate_user(&pool, outsider_id).await;
    assert!(outsider_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("private fetch forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let send_body = serde_json::json!({
        "content": "dm intrude",
        "client_msg_id": "dm-outsider-1"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(send_body))
                .unwrap(),
        )
        .await
        .expect("private send forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let read_body = serde_json::json!({
        "last_read_seq_in_channel": 10
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/read")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(read_body))
                .unwrap(),
        )
        .await
        .expect("private mark_read forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");
}

#[tokio::test]
async fn http_private_channel_reply_to_same_channel_succeeds_and_cross_channel_fails() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "dm_reply").await;
    support::activate_user(&pool, user_id).await;
    seed_private_channel_with_member(&pool, 10, user_id).await;
    seed_private_channel_with_member(&pool, 11, user_id).await;
    seed_message(&pool, 10, user_id, 8001, 1, "parent").await;
    seed_message(&pool, 11, user_id, 9001, 1, "other-parent").await;

    let ok_body = serde_json::json!({
        "content": "reply ok",
        "client_msg_id": "dm-reply-ok",
        "reply_to_message_id": 8001
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(ok_body))
                .unwrap(),
        )
        .await
        .expect("private reply success response");
    assert_eq!(response.status(), StatusCode::OK);
    let ok_payload = read_json(response).await;
    assert_eq!(ok_payload["channel_id"], 10);
    assert_eq!(ok_payload["content"], "reply ok");
    assert_eq!(ok_payload["seq_in_channel"], 2);

    let bad_body = serde_json::json!({
        "content": "reply bad",
        "client_msg_id": "dm-reply-bad",
        "reply_to_message_id": 9001
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(bad_body))
                .unwrap(),
        )
        .await
        .expect("private reply failure response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(read_json(response).await["code"], "REPLY_TO_NOT_FOUND");
}

async fn register_user(app: &axum::Router, username: &str) -> (String, i64) {
    let body = serde_json::json!({
        "username": username,
        "password": "pw123456",
        "display_name": username
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/register")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("register response");
    assert_eq!(response.status(), StatusCode::OK);
    let register: Value = read_json(response).await;
    let token = register["token"].as_str().unwrap_or("").to_string();
    let user_id = register["user_id"].as_i64().unwrap_or(0);
    (token, user_id)
}

async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

async fn seed_user(pool: &PgPool, user_id: i64, username: &str) {
    sqlx::query!(
        r#"
        INSERT INTO users (id, username, display_name, password_hash)
        VALUES ($1, $2, $2, 'seed-hash')
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id,
        username
    )
    .execute(pool)
    .await
    .expect("insert user");
}

async fn seed_guild_and_channel(pool: &PgPool, user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO guilds (id, name, owner_user_id)
        VALUES (1, 'example', $1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert guild");

    sqlx::query!(
        r#"
        INSERT INTO guild_members (guild_id, user_id)
        VALUES (1, $1)
        ON CONFLICT (guild_id, user_id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert guild member");

    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by)
        VALUES (1, 1, 'general', 1, $1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert channel");
}

async fn seed_private_channel_with_member(pool: &PgPool, channel_id: i64, user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by)
        VALUES ($1, NULL, 'dm', 2, $2)
        ON CONFLICT (id) DO NOTHING
        "#,
        channel_id,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert private channel");

    sqlx::query!(
        r#"
        INSERT INTO channel_members (channel_id, user_id)
        VALUES ($1, $2)
        ON CONFLICT (channel_id, user_id) DO NOTHING
        "#,
        channel_id,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert private channel member");
}

async fn seed_message(
    pool: &PgPool,
    channel_id: i64,
    author_id: i64,
    message_id: i64,
    seq_in_channel: i64,
    content: &str,
) {
    sqlx::query!(
        r#"
        INSERT INTO messages (id, channel_id, author_id, content, seq_in_channel)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (id) DO NOTHING
        "#,
        message_id,
        channel_id,
        author_id,
        content,
        seq_in_channel
    )
    .execute(pool)
    .await
    .expect("insert message");

    sqlx::query!(
        r#"
        INSERT INTO channel_sequences (channel_id, next_seq)
        VALUES ($1, $2)
        ON CONFLICT (channel_id) DO UPDATE
        SET next_seq = GREATEST(channel_sequences.next_seq, EXCLUDED.next_seq)
        "#,
        channel_id,
        seq_in_channel
    )
    .execute(pool)
    .await
    .expect("upsert channel sequence");
}

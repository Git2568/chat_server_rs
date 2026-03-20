// File: tests/http_reply_to.rs
// Summary: HTTP tests for reply_to_message_id channel validation.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

// 建立测试环境和数据库连接
async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试主体：尝试在一个频道中回复另一个频道的消息，应该被拒绝
#[tokio::test]
async fn http_reply_to_other_channel_rejected() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channels(&pool, user_id).await;
    seed_message(&pool, 2, user_id, 2001, 1, "other").await;

    let body = serde_json::json!({
        "content": "hello",
        "client_msg_id": "req-1",
        "reply_to_message_id": 2001
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("reply_to response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "REPLY_TO_NOT_FOUND");
}

// 辅助函数：注册用户、读取 JSON 响应、预设频道和消息等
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

// 辅助函数：读取 JSON 响应体
async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

// 辅助函数：预设一个公会、频道和消息
async fn seed_guild_and_channels(pool: &PgPool, user_id: i64) {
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
        VALUES (1, 1, 'general', 1, $1),
               (2, 1, 'random', 1, $1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert channels");
}

// 辅助函数：预设一条消息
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
}

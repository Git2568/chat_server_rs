// File: tests/http_client_msg_id.rs
// Summary: HTTP tests for client_msg_id validation and idempotency.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试主体：发送消息时，如果 client_msg_id 缺失、为空或过长，应该返回 400 错误；
// 如果相同的 client_msg_id 重复发送，应该返回相同的消息 ID 和 seq_in_channel
#[tokio::test]
async fn http_client_msg_id_missing_or_empty() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_missing").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    let body = serde_json::json!({
        "content": "hello"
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
        .expect("missing client_msg_id response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_CLIENT_MSG_ID");

    let body = serde_json::json!({
        "content": "hello",
        "client_msg_id": ""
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
        .expect("empty client_msg_id response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_CLIENT_MSG_ID");
}

// 测试主体：发送消息时，如果 client_msg_id 长度超过 64 字符，应该返回 400 错误；
#[tokio::test]
async fn http_client_msg_id_too_long() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_long").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    let body = serde_json::json!({
        "content": "hello",
        "client_msg_id": "a".repeat(65)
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
        .expect("long client_msg_id response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_CLIENT_MSG_ID");
}

// 测试主体：发送消息时，如果 client_msg_id 长度超过 64 字符，应该返回 400 错误；
#[tokio::test]
async fn http_client_msg_id_idempotent() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice_idem").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    let body = serde_json::json!({
        "content": "hello",
        "client_msg_id": "req-1"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body.clone()))
                .unwrap(),
        )
        .await
        .expect("first send response");
    assert_eq!(response.status(), StatusCode::OK);
    let first = read_json(response).await;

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
        .expect("second send response");
    assert_eq!(response.status(), StatusCode::OK);
    let second = read_json(response).await;

    assert_eq!(first["id"], second["id"]);
    assert_eq!(first["seq_in_channel"], second["seq_in_channel"]);
}

// 辅助函数：注册用户、读取 JSON 响应、预设频道等
async fn register_user(app: &axum::Router, username: &str) -> (String, i64) {
    let body = serde_json::json!({
        "username": username,
        "password": "pw123456",
        "display_name": "Alice"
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

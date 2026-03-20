// File: tests/http_regression.rs
// Generated: 2026-03-12 11:25:00 +08:00
// Author: Codex (assistant)
// Summary: HTTP regression test (in-process).
// Comment: Uses axum + tower ServiceExt (no network).

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试主体：烟雾测试，覆盖注册、登录、获取频道列表和消息列表等基本功能，确保没有明显的回归
#[tokio::test]
async fn http_regression_smoke() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    // GET /healthz
    let response = app
        .clone()
        .oneshot(Request::get("/healthz").body(Body::empty()).unwrap())
        .await
        .expect("healthz response");
    assert_eq!(response.status(), StatusCode::OK);
    let health: Value = read_json(response).await;
    assert_eq!(health["status"], "ok");

    // POST /api/register
    let body = serde_json::json!({
        "username": "alice",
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
    assert!(token.len() > 10);
    assert!(user_id > 0);
    support::activate_user(&pool, user_id).await;

    seed_guild_and_channel(&pool, user_id).await;

    // POST /api/login
    let body = serde_json::json!({ "username": "alice", "password": "pw123456" }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/login")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("login response");
    assert_eq!(response.status(), StatusCode::OK);
    let login: Value = read_json(response).await;
    assert!(login["user_id"].as_i64().unwrap_or(0) > 0);
    let token = login["token"].as_str().unwrap_or("").to_string();
    assert!(token.len() > 10);

    // GET /api/guilds
    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("guilds response");
    assert_eq!(response.status(), StatusCode::OK);
    let guilds: Value = read_json(response).await;
    assert!(guilds.is_array());
    assert_eq!(guilds[0]["name"], "example");

    // GET /api/channels/:id/messages
    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/1/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("messages response");
    assert_eq!(response.status(), StatusCode::OK);
    let messages: Value = read_json(response).await;
    assert!(messages.is_array());
    if let Some(first) = messages.as_array().and_then(|arr| arr.first()) {
        assert_eq!(first["channel_id"], 1);
    }
}

// 辅助函数：注册用户、读取 JSON 响应、预设频道等
async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

// 辅助函数：预设一个公会、频道和消息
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

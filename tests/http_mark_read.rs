// File: tests/http_mark_read.rs
// Summary: HTTP tests for read cursor monotonicity.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试主体：标记已读时，如果 last_read_seq_in_channel 比之前的更小，应该保持之前的值不变
#[tokio::test]
async fn http_mark_read_monotonic() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_and_channel(&pool, user_id).await;

    let body = serde_json::json!({ "last_read_seq_in_channel": 100 }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/read")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("mark_read response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let body = serde_json::json!({ "last_read_seq_in_channel": 50 }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/1/read")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("mark_read response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let record = sqlx::query!(
        r#"
        SELECT last_read_seq_in_channel
        FROM read_cursors
        WHERE user_id = $1 AND channel_id = 1
        "#,
        user_id
    )
    .fetch_one(&pool)
    .await
    .expect("fetch read cursor");

    assert_eq!(record.last_read_seq_in_channel.unwrap_or(0), 100);
}

// 辅助函数：注册用户、预设频道等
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

// File: tests/http_channel_membership.rs
// Summary: HTTP tests for channel join/leave permissions.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试加入和离开频道的权限，用户只能加入/离开自己的频道，不能操作其他用户的频道。
#[tokio::test]
async fn http_join_leave_permissions() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "alice").await;
    support::activate_user(&pool, user_id).await;
    let (_, other_user_id) = register_user(&app, "bob").await;
    support::activate_user(&pool, other_user_id).await;
    seed_private_channel(&pool, user_id).await;

    // Forbidden: requester != target
    let body = serde_json::json!({ "user_id": other_user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/members")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("join forbidden response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "FORBIDDEN");

    // Join self
    let body = serde_json::json!({ "user_id": user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/members")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("join self response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Leave self
    let body = serde_json::json!({ "user_id": user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/members/leave")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("leave self response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Leave again -> not member
    let body = serde_json::json!({ "user_id": user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/10/members/leave")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("leave not member response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "CHANNEL_MEMBER_NOT_FOUND");
}

#[tokio::test]
async fn http_guild_channel_join_leave_rejected() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "guild_member").await;
    support::activate_user(&pool, user_id).await;
    seed_guild_channel(&pool, user_id).await;

    let body = serde_json::json!({ "user_id": user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/20/members")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("guild join response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_PARAMS");

    let body = serde_json::json!({ "user_id": user_id }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/20/members/leave")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("guild leave response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_PARAMS");
}

// 辅助函数：注册用户并返回 token 和 user_id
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

// 辅助函数：读取响应体并解析为 JSON
async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

// 辅助函数：在数据库中插入一个私密频道，created_by 是 user_id
async fn seed_private_channel(pool: &PgPool, user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by)
        VALUES (10, NULL, 'dm', 2, $1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert channel");
}

async fn seed_guild_channel(pool: &PgPool, user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO guilds (id, name, owner_user_id)
        VALUES (2, 'guild', $1)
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
        VALUES (2, $1)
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
        VALUES (20, 2, 'general', 1, $1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert guild channel");
}

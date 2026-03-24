// File: tests/http_channel_lifecycle.rs
// Summary: HTTP tests for channel create/delete lifecycle.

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
async fn http_guild_owner_can_create_guild_channel() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_user_id) = register_user(&app, "guild_owner_create").await;
    let guild_id = create_guild(&app, &token, "Rust Guild").await;

    let body = serde_json::json!({
        "name": " general ",
        "channel_type": 1
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post(format!("/api/guilds/{guild_id}/channels"))
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("create guild channel response");
    assert_eq!(response.status(), StatusCode::CREATED);

    let payload = read_json(response).await;
    let channel_id = payload["id"].as_i64().unwrap_or(0);
    assert!(channel_id > 0);
    assert_eq!(payload["guild_id"], guild_id);
    assert_eq!(payload["channel_type"], 1);
    assert_eq!(payload["name"], "general");

    let row = sqlx::query!(
        r#"
        SELECT guild_id, name, channel_type, created_by
        FROM channels
        WHERE id = $1
        "#,
        channel_id
    )
    .fetch_one(&pool)
    .await
    .expect("fetch created guild channel");
    assert_eq!(row.guild_id, Some(guild_id));
    assert_eq!(row.name, "general");
    assert_eq!(row.channel_type, 1);
    assert_eq!(row.created_by, owner_user_id);
}

#[tokio::test]
async fn http_non_owner_cannot_create_guild_channel() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, _owner_user_id) = register_user(&app, "guild_owner_forbidden").await;
    let guild_id = create_guild(&app, &owner_token, "Owner Guild").await;

    let (member_token, member_user_id) = register_user(&app, "guild_member_forbidden").await;
    add_guild_member(&pool, guild_id, member_user_id).await;

    let body = serde_json::json!({
        "name": "news",
        "channel_type": 4
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post(format!("/api/guilds/{guild_id}/channels"))
                .header("authorization", format!("Bearer {member_token}"))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("non-owner create guild channel response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");
}

#[tokio::test]
async fn http_can_create_independent_dm_channel() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, _alice_user_id) = register_user(&app, "dm_alice").await;
    let (_, bob_user_id) = register_user(&app, "dm_bob").await;

    let body = serde_json::json!({
        "name": " alice-bob ",
        "channel_type": 2,
        "member_user_ids": [bob_user_id]
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("create dm channel response");
    assert_eq!(response.status(), StatusCode::CREATED);

    let payload = read_json(response).await;
    let channel_id = payload["id"].as_i64().unwrap_or(0);
    assert!(channel_id > 0);
    assert!(payload["guild_id"].is_null());
    assert_eq!(payload["channel_type"], 2);
    assert_eq!(payload["name"], "alice-bob");

    let member_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) as "count!"
        FROM channel_members
        WHERE channel_id = $1
        "#,
        channel_id
    )
    .fetch_one(&pool)
    .await
    .expect("count channel members");
    assert_eq!(member_count, 2);
}

#[tokio::test]
async fn http_create_independent_dm_rejects_missing_user() {
    let _lock = support::test_lock();
    let _pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, _alice_user_id) = register_user(&app, "dm_missing_alice").await;

    let body = serde_json::json!({
        "name": "alice-missing",
        "channel_type": 2,
        "member_user_ids": [999999999_u64]
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("create dm missing user response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(read_json(response).await["code"], "USER_NOT_FOUND");
}

#[tokio::test]
async fn http_guild_owner_can_delete_guild_channel() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_user_id) = register_user(&app, "guild_delete_owner").await;
    seed_guild_channel(&pool, 10, 1010, owner_user_id).await;

    let response = app
        .clone()
        .oneshot(
            Request::delete("/api/channels/1010")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("delete guild channel response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let exists = sqlx::query_scalar!(
        r#"
        SELECT 1 as "one!"
        FROM channels
        WHERE id = 1010
        "#
    )
    .fetch_optional(&pool)
    .await
    .expect("check deleted guild channel");
    assert!(exists.is_none());
}

#[tokio::test]
async fn http_independent_channel_member_can_delete_channel() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, alice_user_id) = register_user(&app, "dm_delete_alice").await;
    let (_, bob_user_id) = register_user(&app, "dm_delete_bob").await;
    seed_independent_channel(&pool, 2020, alice_user_id, &[alice_user_id, bob_user_id]).await;

    let response = app
        .clone()
        .oneshot(
            Request::delete("/api/channels/2020")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("delete independent channel response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let exists = sqlx::query_scalar!(
        r#"
        SELECT 1 as "one!"
        FROM channels
        WHERE id = 2020
        "#
    )
    .fetch_optional(&pool)
    .await
    .expect("check deleted independent channel");
    assert!(exists.is_none());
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

async fn create_guild(app: &axum::Router, token: &str, name: &str) -> i64 {
    let body = serde_json::json!({ "name": name }).to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("create guild response");
    assert_eq!(response.status(), StatusCode::CREATED);
    read_json(response).await["id"].as_i64().unwrap_or(0)
}

async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

async fn add_guild_member(pool: &PgPool, guild_id: i64, user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO guild_members (guild_id, user_id)
        VALUES ($1, $2)
        ON CONFLICT (guild_id, user_id) DO NOTHING
        "#,
        guild_id,
        user_id
    )
    .execute(pool)
    .await
    .expect("insert guild member");
}

async fn seed_guild_channel(pool: &PgPool, guild_id: i64, channel_id: i64, owner_user_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO guilds (id, name, owner_user_id)
        VALUES ($1, 'guild', $2)
        ON CONFLICT (id) DO NOTHING
        "#,
        guild_id,
        owner_user_id
    )
    .execute(pool)
    .await
    .expect("insert guild");

    sqlx::query!(
        r#"
        INSERT INTO guild_members (guild_id, user_id)
        VALUES ($1, $2)
        ON CONFLICT (guild_id, user_id) DO NOTHING
        "#,
        guild_id,
        owner_user_id
    )
    .execute(pool)
    .await
    .expect("insert owner guild member");

    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by)
        VALUES ($1, $2, 'general', 1, $3)
        ON CONFLICT (id) DO NOTHING
        "#,
        channel_id,
        guild_id,
        owner_user_id
    )
    .execute(pool)
    .await
    .expect("insert guild channel");
}

async fn seed_independent_channel(
    pool: &PgPool,
    channel_id: i64,
    created_by: i64,
    member_user_ids: &[i64],
) {
    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by)
        VALUES ($1, NULL, 'dm', 2, $2)
        ON CONFLICT (id) DO NOTHING
        "#,
        channel_id,
        created_by
    )
    .execute(pool)
    .await
    .expect("insert independent channel");

    for &user_id in member_user_ids {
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
        .expect("insert channel member");
    }
}

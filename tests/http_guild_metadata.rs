// File: tests/http_guild_metadata.rs
// Summary: HTTP tests for guild tags and hot topics CRUD.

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
async fn http_guild_owner_can_crud_tags_and_hot_topics() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_user_id) = register_user(&app, "guild_meta_owner").await;
    seed_guild(&pool, 7001, owner_user_id, "Meta Guild").await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/7001/tags")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "tag": "rust" }"#))
                .unwrap(),
        )
        .await
        .expect("create tag response");
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/guilds/7001/tags")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "old_tag": "rust", "new_tag": "systems" }"#))
                .unwrap(),
        )
        .await
        .expect("update tag response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds/7001/tags")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list tags response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0], "systems");

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/7001/hot-topics")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "topic": "tokio" }"#))
                .unwrap(),
        )
        .await
        .expect("create topic response");
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/guilds/7001/hot-topics")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "old_topic": "tokio", "new_topic": "axum" }"#))
                .unwrap(),
        )
        .await
        .expect("update topic response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds/7001/hot-topics")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list topics response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0], "axum");

    let response = app
        .clone()
        .oneshot(
            Request::delete("/api/guilds/7001/tags")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "tag": "systems" }"#))
                .unwrap(),
        )
        .await
        .expect("delete tag response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::delete("/api/guilds/7001/hot-topics")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "topic": "axum" }"#))
                .unwrap(),
        )
        .await
        .expect("delete topic response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert!(list_scalar_strings(&pool, "SELECT tag FROM guild_tags WHERE guild_id = 7001 ORDER BY tag")
        .await
        .is_empty());
    assert!(list_scalar_strings(
        &pool,
        "SELECT topic FROM guild_hot_topics WHERE guild_id = 7001 ORDER BY topic"
    )
    .await
    .is_empty());
}

#[tokio::test]
async fn http_non_owner_cannot_modify_guild_tags_or_hot_topics() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 7100, "meta_owner_seed", "Meta Owner").await;
    seed_guild(&pool, 7101, 7100, "Locked Guild").await;
    let (token, outsider_id) = register_user(&app, "meta_outsider").await;
    assert!(outsider_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/7101/tags")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "tag": "forbidden" }"#))
                .unwrap(),
        )
        .await
        .expect("non-owner create tag");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/7101/hot-topics")
                .header("authorization", format!("Bearer {token}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{ "topic": "forbidden" }"#))
                .unwrap(),
        )
        .await
        .expect("non-owner create topic");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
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

async fn seed_user(pool: &PgPool, user_id: i64, username: &str, display_name: &str) {
    sqlx::query!(
        r#"
        INSERT INTO users (id, username, display_name, password_hash, status)
        VALUES ($1, $2, $3, 'seed-hash', 1)
        ON CONFLICT (id) DO NOTHING
        "#,
        user_id,
        username,
        display_name
    )
    .execute(pool)
    .await
    .expect("insert user");
}

async fn seed_guild(pool: &PgPool, guild_id: i64, owner_user_id: i64, name: &str) {
    sqlx::query!(
        r#"
        INSERT INTO guilds (id, name, owner_user_id)
        VALUES ($1, $2, $3)
        ON CONFLICT (id) DO NOTHING
        "#,
        guild_id,
        name,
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
    .expect("insert guild member");
}

async fn list_scalar_strings(pool: &PgPool, sql: &str) -> Vec<String> {
    sqlx::query_scalar::<_, String>(sql)
        .fetch_all(pool)
        .await
        .expect("list scalar strings")
}

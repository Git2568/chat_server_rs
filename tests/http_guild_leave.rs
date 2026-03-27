// File: tests/http_guild_leave.rs
// Summary: HTTP tests for ordinary member leaving a guild.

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
async fn http_member_can_leave_guild_and_loses_visibility() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    let (token, member_user_id) = register_user(&app, "member_leave").await;
    seed_guild_with_member_and_channel(&pool, 1, 100, member_user_id).await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/leave")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("leave guild response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let membership = sqlx::query_scalar!(
        r#"
        SELECT 1 as "one!"
        FROM guild_members
        WHERE guild_id = 1 AND user_id = $1
        "#,
        member_user_id
    )
    .fetch_optional(&pool)
    .await
    .expect("fetch guild membership");
    assert!(membership.is_none());

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list guilds response");
    assert_eq!(response.status(), StatusCode::OK);
    let guilds = read_json(response).await;
    let guild_arr = guilds.as_array().expect("guilds array");
    assert!(guild_arr.is_empty());

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds/1/channels")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list guild channels response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");
}

#[tokio::test]
async fn http_member_after_leaving_guild_cannot_access_guild_channel_messages() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    let (token, member_user_id) = register_user(&app, "member_message_forbidden").await;
    seed_guild_with_member_and_channel(&pool, 1, 100, member_user_id).await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/leave")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("leave guild response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/channels/10/messages")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list messages after leave response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let send_body = serde_json::json!({
        "content": "should fail",
        "client_msg_id": "after-leave-1"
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
        .expect("send message after leave response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");

    let read_body = serde_json::json!({
        "last_read_seq_in_channel": 1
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
        .expect("mark read after leave response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_eq!(read_json(response).await["code"], "FORBIDDEN");
}

#[tokio::test]
async fn http_guild_owner_cannot_leave_guild() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_user_id) = register_user(&app, "owner_cannot_leave").await;
    seed_guild_with_member_and_channel(&pool, 1, owner_user_id, owner_user_id).await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/leave")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("owner leave guild response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "INVALID_PARAMS");
}

#[tokio::test]
async fn http_non_member_cannot_leave_guild() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    seed_guild_with_member_and_channel(&pool, 1, 100, 100).await;
    let (token, outsider_user_id) = register_user(&app, "outsider_leave").await;
    assert!(outsider_user_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/leave")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("outsider leave guild response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let payload = read_json(response).await;
    assert_eq!(payload["code"], "CHANNEL_MEMBER_NOT_FOUND");
}

#[tokio::test]
async fn http_user_can_join_guild_and_gain_visibility() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    seed_guild_with_member_and_channel(&pool, 1, 100, 100).await;
    let (token, user_id) = register_user(&app, "join_member").await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/join")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("join guild response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let membership = sqlx::query_scalar!(
        r#"
        SELECT 1 as "one!"
        FROM guild_members
        WHERE guild_id = 1 AND user_id = $1
        "#,
        user_id
    )
    .fetch_optional(&pool)
    .await
    .expect("fetch joined membership");
    assert!(membership.is_some());

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list guilds after join");
    assert_eq!(response.status(), StatusCode::OK);
    let guilds = read_json(response).await;
    let guild_arr = guilds.as_array().expect("guilds array");
    assert_eq!(guild_arr.len(), 1);
    assert_eq!(guild_arr[0]["id"], 1);
}

#[tokio::test]
async fn http_join_guild_is_idempotent_for_existing_member() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    seed_user(&pool, 100, "owner").await;
    let (token, user_id) = register_user(&app, "join_existing").await;
    seed_guild_with_member_and_channel(&pool, 1, 100, user_id).await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/1/join")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("join existing member response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) as "count!"
        FROM guild_members
        WHERE guild_id = 1 AND user_id = $1
        "#,
        user_id
    )
    .fetch_one(&pool)
    .await
    .expect("count guild membership");
    assert_eq!(count, 1);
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

async fn seed_guild_with_member_and_channel(
    pool: &PgPool,
    guild_id: i64,
    owner_user_id: i64,
    member_user_id: i64,
) {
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
        VALUES (10, $1, 'general', 1, $2)
        ON CONFLICT (id) DO NOTHING
        "#,
        guild_id,
        owner_user_id
    )
    .execute(pool)
    .await
    .expect("insert guild channel");

    if member_user_id != owner_user_id {
        sqlx::query!(
            r#"
            INSERT INTO guild_members (guild_id, user_id)
            VALUES ($1, $2)
            ON CONFLICT (guild_id, user_id) DO NOTHING
            "#,
            guild_id,
            member_user_id
        )
        .execute(pool)
        .await
        .expect("insert extra guild member");
    }
}

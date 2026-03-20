// File: tests/http_user_profile.rs
// Summary: HTTP tests for current-user profile response shape.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

#[tokio::test]
async fn http_me_returns_account_and_presence_status_fields() {
    let _lock = support::test_lock();
    let _pool = support::setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "me_status_fields").await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/me")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("get me response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;

    assert_eq!(payload["id"], user_id);
    assert_eq!(payload["username"], "me_status_fields");
    assert_eq!(payload["account_status"], 1);
    assert_eq!(payload["presence_status"], 0);
    assert!(payload.get("status").is_none());
}

#[tokio::test]
async fn http_patch_me_returns_account_and_presence_status_fields() {
    let _lock = support::test_lock();
    let _pool = support::setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, _) = register_user(&app, "patch_me_status_fields").await;

    let body = serde_json::json!({
        "display_name": "Updated Name",
        "avatar_url": "https://example.com/avatar.png"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/me")
                .header("authorization", format!("Bearer {}", token))
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .expect("patch me response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;

    assert_eq!(payload["display_name"], "Updated Name");
    assert_eq!(payload["avatar_url"], "https://example.com/avatar.png");
    assert_eq!(payload["account_status"], 1);
    assert_eq!(payload["presence_status"], 0);
    assert!(payload.get("status").is_none());
}

#[tokio::test]
async fn http_me_maps_unknown_db_account_status_to_disabled_code() {
    let _lock = support::test_lock();
    let pool = support::setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, user_id) = register_user(&app, "me_status_fallback").await;
    force_user_status(&pool, user_id, 99).await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/me")
                .header("authorization", format!("Bearer {}", token))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("get me response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;

    assert_eq!(payload["account_status"], 2);
    assert_eq!(payload["presence_status"], 0);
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
    let payload = read_json(response).await;
    let token = payload["token"].as_str().unwrap_or("").to_string();
    let user_id = payload["user_id"].as_i64().unwrap_or(0);
    (token, user_id)
}

async fn read_json(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("json parse")
}

async fn force_user_status(pool: &PgPool, user_id: i64, status: i16) {
    sqlx::query!(
        r#"
        UPDATE users
        SET status = $2
        WHERE id = $1
        "#,
        user_id,
        status
    )
    .execute(pool)
    .await
    .expect("update user status");
}

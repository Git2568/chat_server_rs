// File: tests/http_auth.rs
// Generated: 2026-03-13 12:20:00 +08:00
// Author: Codex (assistant)
// Summary: Auth register/login integration tests against test DB.
// Comment: Requires DATABASE_URL or DATABASE_URL_TEST and JWT_SECRET in env.

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::json;
use sqlx::PgPool;

mod support;

async fn setup_env_and_db() -> PgPool {
    support::setup_env_and_db().await
}

// 测试主体：注册一个新用户，登录，尝试重复注册和错误登录
#[tokio::test]
async fn register_and_login() {
    let _lock = support::test_lock();
    let _pool = setup_env_and_db().await;

    let state = app::default_state();
    let app = app::build_app(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let addr: SocketAddr = listener.local_addr().expect("local addr");

    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_make_service())
            .await
            .expect("serve");
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    let client = support::build_reqwest_client();
    let base = format!("http://{}", addr);

    let register = client
        .post(format!("{}/api/register", base))
        .json(&json!({
            "username": "test_user",
            "password": "pw123456",
            "display_name": "Test User"
        }))
        .send()
        .await
        .expect("register request");
    let register_status = register.status();
    let register_text = register.text().await.unwrap_or_default();
    assert!(
        register_status.is_success(),
        "register failed: {} {}",
        register_status,
        register_text
    );

    let register_body: serde_json::Value =
        serde_json::from_str(&register_text).expect("register json");
    assert!(register_body["token"].as_str().unwrap_or("").len() > 10);
    let user_id = register_body["user_id"].as_i64().unwrap_or(0);
    force_user_status(&_pool, user_id, 1).await;

    let login = client
        .post(format!("{}/api/login", base))
        .json(&json!({
            "username": "test_user",
            "password": "pw123456"
        }))
        .send()
        .await
        .expect("login request");
    let login_status = login.status();
    let login_text = login.text().await.unwrap_or_default();
    assert!(
        login_status.is_success(),
        "login failed: {} {}",
        login_status,
        login_text
    );

    let login_body: serde_json::Value = serde_json::from_str(&login_text).expect("login json");
    assert!(login_body["token"].as_str().unwrap_or("").len() > 10);

    let dup = client
        .post(format!("{}/api/register", base))
        .json(&json!({
            "username": "test_user",
            "password": "pw123456",
            "display_name": "Test User"
        }))
        .send()
        .await
        .expect("dup register");
    assert_eq!(dup.status().as_u16(), 409);

    let bad_login = client
        .post(format!("{}/api/login", base))
        .json(&json!({
            "username": "test_user",
            "password": "wrong"
        }))
        .send()
        .await
        .expect("bad login");
    assert_eq!(bad_login.status().as_u16(), 401);

    server.abort();
}

#[tokio::test]
async fn unverified_account_is_blocked_by_default() {
    let _lock = support::test_lock();
    let _pool = setup_env_and_db().await;

    let state = app::default_state();
    let app = app::build_app(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let addr: SocketAddr = listener.local_addr().expect("local addr");

    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_make_service())
            .await
            .expect("serve");
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    let client = support::build_reqwest_client();
    let base = format!("http://{}", addr);

    let register = client
        .post(format!("{}/api/register", base))
        .json(&json!({
            "username": "unverified_user",
            "password": "pw123456",
            "display_name": "Unverified User"
        }))
        .send()
        .await
        .expect("register request");
    assert_eq!(register.status().as_u16(), 200);
    let register_body: serde_json::Value = register.json().await.expect("register json");
    let token = register_body["token"].as_str().unwrap_or("").to_string();

    let login = client
        .post(format!("{}/api/login", base))
        .json(&json!({
            "username": "unverified_user",
            "password": "pw123456"
        }))
        .send()
        .await
        .expect("login request");
    assert_eq!(login.status().as_u16(), 403);
    let login_body: serde_json::Value = login.json().await.expect("login body");
    assert_eq!(login_body["code"], "ACCOUNT_UNVERIFIED");

    let me = client
        .get(format!("{}/api/me", base))
        .bearer_auth(token)
        .send()
        .await
        .expect("me request");
    assert_eq!(me.status().as_u16(), 403);
    let me_body: serde_json::Value = me.json().await.expect("me body");
    assert_eq!(me_body["code"], "ACCOUNT_UNVERIFIED");

    server.abort();
}

#[tokio::test]
async fn disabled_account_cannot_login_or_use_existing_token() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;

    let state = app::default_state();
    let app = app::build_app(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind listener");
    let addr: SocketAddr = listener.local_addr().expect("local addr");

    let server = tokio::spawn(async move {
        axum::serve(listener, app.into_make_service())
            .await
            .expect("serve");
    });

    tokio::time::sleep(Duration::from_millis(50)).await;

    let client = support::build_reqwest_client();
    let base = format!("http://{}", addr);

    let register = client
        .post(format!("{}/api/register", base))
        .json(&json!({
            "username": "disabled_user",
            "password": "pw123456",
            "display_name": "Disabled User"
        }))
        .send()
        .await
        .expect("register request");
    assert_eq!(register.status().as_u16(), 200);
    let register_body: serde_json::Value = register.json().await.expect("register json");
    let token = register_body["token"].as_str().unwrap_or("").to_string();
    let user_id = register_body["user_id"].as_i64().unwrap_or(0);

    force_user_status(&pool, user_id, 2).await;

    let login = client
        .post(format!("{}/api/login", base))
        .json(&json!({
            "username": "disabled_user",
            "password": "pw123456"
        }))
        .send()
        .await
        .expect("login request");
    assert_eq!(login.status().as_u16(), 403);
    let login_body: serde_json::Value = login.json().await.expect("login body");
    assert_eq!(login_body["code"], "ACCOUNT_DISABLED");

    let me = client
        .get(format!("{}/api/me", base))
        .bearer_auth(token)
        .send()
        .await
        .expect("me request");
    assert_eq!(me.status().as_u16(), 403);
    let me_body: serde_json::Value = me.json().await.expect("me body");
    assert_eq!(me_body["code"], "ACCOUNT_DISABLED");

    server.abort();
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

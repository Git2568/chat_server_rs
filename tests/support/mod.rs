// File: tests/support/mod.rs
// Summary: Shared test helpers for integration tests.

use sqlx::migrate::Migrator;
use sqlx::PgPool;
use std::path::PathBuf;

fn load_env() {
    dotenvy::dotenv().ok();

    if std::env::var("JWT_SECRET").is_err() {
        std::env::set_var("JWT_SECRET", "test-secret");
    }
    if std::env::var("WORKER_ID").is_err() {
        std::env::set_var("WORKER_ID", "1");
    }
    if std::env::var("NO_PROXY").is_err() {
        std::env::set_var("NO_PROXY", "127.0.0.1,localhost");
    }
}

fn require_database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("DATABASE_URL or DATABASE_URL_TEST must be set for tests")
}

pub async fn setup_env_and_db() -> PgPool {
    load_env();

    let database_url = require_database_url();
    std::env::set_var("DATABASE_URL", &database_url);

    let pool = PgPool::connect(&database_url).await.expect("connect db");
    let migrations = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations");
    Migrator::new(migrations)
        .await
        .expect("load migrations")
        .run(&pool)
        .await
        .expect("run migrations");
    sqlx::query("TRUNCATE TABLE users RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("truncate users");

    pool
}

#[allow(dead_code)]
pub fn build_reqwest_client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("build client")
}

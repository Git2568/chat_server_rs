// File: tests/support/mod.rs
// Summary: Shared test helpers for integration tests.

use sqlx::migrate::Migrator;
use sqlx::PgPool;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

// 加载环境变量，确保测试所需的变量存在。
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

// 确保测试数据库 URL 存在，优先使用 DATABASE_URL_TEST 环境变量，如果没有则使用 DATABASE_URL。
fn require_database_url() -> String {
    std::env::var("DATABASE_URL_TEST")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("DATABASE_URL or DATABASE_URL_TEST must be set for tests")
}

// 生成一个随机的 schema 名称，格式为 test_{pid}_{nanos}，确保每次测试使用独立的 schema。
fn random_schema_name() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("test_{}_{}", std::process::id(), nanos)
}

// 在数据库 URL 中添加 search_path 参数，指向指定的 schema。
fn with_search_path(mut base: String, schema: &str) -> String {
    let suffix = format!("options=-c%20search_path%3D{}", schema);
    if base.contains('?') {
        base.push('&');
        base.push_str(&suffix);
    } else {
        base.push('?');
        base.push_str(&suffix);
    }
    base
}

// 全局测试锁，确保每次只有一个测试在运行
static TEST_MUTEX: OnceLock<Mutex<()>> = OnceLock::new();

// 获取测试锁，确保测试之间不会互相干扰
pub fn test_lock() -> MutexGuard<'static, ()> {
    TEST_MUTEX
        .get_or_init(|| Mutex::new(()))
        .lock()
        .expect("lock test mutex")
}

// 设置测试环境和数据库，创建一个新的 schema 并运行迁移，返回连接池。
pub async fn setup_env_and_db() -> PgPool {
    load_env();

    let database_url = require_database_url();

    let admin_pool = PgPool::connect(&database_url).await.expect("connect db");
    let schema = random_schema_name();
    let create_schema = format!(r#"CREATE SCHEMA IF NOT EXISTS "{}""#, schema);
    sqlx::query(&create_schema)
        .execute(&admin_pool)
        .await
        .expect("create schema");

    let database_url = with_search_path(database_url, &schema);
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

pub async fn activate_user(pool: &PgPool, user_id: i64) {
    sqlx::query!(
        r#"
        UPDATE users
        SET status = 1
        WHERE id = $1
        "#,
        user_id
    )
    .execute(pool)
    .await
    .expect("activate user");
}

// 构建一个 reqwest 客户端，配置为不使用代理，适合在测试环境中直接连接到本地服务器。
#[allow(dead_code)]
pub fn build_reqwest_client() -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("build client")
}

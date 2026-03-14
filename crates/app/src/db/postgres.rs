//! File: crates/app/src/db/postgres.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Postgres connection helpers.
//! Comment: Use connect_lazy for now to keep AppState sync.

use sqlx::PgPool;

pub fn connect_lazy(database_url: &str) -> PgPool {
    PgPool::connect_lazy(database_url).expect("connect_lazy to Postgres failed")
}

pub fn connect_lazy_from_env() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set, e.g. postgres://user:pass@localhost:5432/chat");
    connect_lazy(&database_url)
}

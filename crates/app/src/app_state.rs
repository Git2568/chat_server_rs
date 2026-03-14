//! File: crates/app/src/app_state.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Shared application state for HTTP handlers.
//! Comment: Keep lightweight; store db pools/clients here later.

use std::sync::Arc;

use sqlx::PgPool;

use crate::db::postgres;
use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::guild_repo::GuildRepo;
use crate::repo::message_repo::MessageRepo;
use crate::repo::read_state_repo::ReadStateRepo;
use crate::repo::user_repo::UserRepo;
use crate::service::auth_service::AuthService;
use crate::service::guild_service::GuildService;
use crate::service::message_service::MessageService;
use crate::service::read_service::ReadService;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub id_gen: Arc<SnowflakeGenerator>,
    pub auth_service: AuthService,
    pub guild_service: GuildService,
    pub message_service: MessageService,
    pub read_service: ReadService,
}


impl AppState {
    pub fn new() -> Self {
        let db = postgres::connect_lazy_from_env();
        let id_gen = Arc::new(SnowflakeGenerator::from_env());
        let user_repo = UserRepo::new(db.clone());
        let guild_repo = GuildRepo::new();
        let message_repo = MessageRepo::new(db.clone());
        let read_state_repo = ReadStateRepo::new(db.clone());
        Self {
            db,
            id_gen: id_gen.clone(),
            auth_service: AuthService::new(user_repo, id_gen),
            guild_service: GuildService::new(guild_repo),
            message_service: MessageService::new(message_repo),
            read_service: ReadService::new(read_state_repo),
        }
    }
}

pub type SharedState = Arc<AppState>;

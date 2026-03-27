//! File: crates/app/src/app_state.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Shared application state for HTTP handlers.
//! Comment: Keep lightweight; store db pools/clients here later.

use std::sync::Arc;

use sqlx::PgPool;

use crate::db::postgres;
use crate::infra::presence_store::NoopPresenceStore;
use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::channel_repo::ChannelRepo;
use crate::repo::channel_sequence_repo::ChannelSequenceRepo;
use crate::repo::guild_repo::GuildRepo;
use crate::repo::member_repo::MemberRepo;
use crate::repo::message_repo::MessageRepo;
use crate::repo::read_state_repo::ReadStateRepo;
use crate::repo::user_repo::UserRepo;
use crate::service::auth_service::AuthService;
use crate::service::channel_service::ChannelService;
use crate::service::guild_service::GuildService;
use crate::service::message_service::MessageService;
use crate::service::presence_service::PresenceService;
use crate::service::read_service::ReadService;
use crate::service::user_service::UserService;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub id_gen: Arc<SnowflakeGenerator>,
    pub auth_service: AuthService,
    pub guild_service: GuildService,
    pub channel_service: ChannelService,
    pub message_service: MessageService,
    pub presence_service: PresenceService,
    pub read_service: ReadService,
    pub user_service: UserService,
}

impl AppState {
    pub fn new() -> Self {
        let db = postgres::connect_lazy_from_env();
        let id_gen = Arc::new(SnowflakeGenerator::from_env());
        let user_repo = UserRepo::new(db.clone());
        let guild_repo = GuildRepo::new(db.clone());
        let channel_repo = ChannelRepo::new(db.clone());
        let member_repo = MemberRepo::new(db.clone());
        let channel_seq_repo = ChannelSequenceRepo::new(db.clone());
        let message_repo = MessageRepo::new(db.clone());
        let read_state_repo = ReadStateRepo::new(db.clone());
        let presence_store = Arc::new(NoopPresenceStore);
        let presence_service = PresenceService::new(presence_store);
        Self {
            db,
            id_gen: id_gen.clone(),
            auth_service: AuthService::new(user_repo.clone(), id_gen.clone()),
            guild_service: GuildService::new(guild_repo.clone(), id_gen.clone()),
            channel_service: ChannelService::new(
                channel_repo.clone(),
                member_repo.clone(),
                guild_repo.clone(),
                user_repo.clone(),
                id_gen.clone(),
            ),
            message_service: MessageService::new(
                message_repo,
                channel_repo.clone(),
                guild_repo.clone(),
                member_repo.clone(),
                channel_seq_repo,
                id_gen.clone(),
            ),
            presence_service: presence_service.clone(),
            read_service: ReadService::new(read_state_repo, channel_repo, member_repo.clone()),
            user_service: UserService::new(user_repo, guild_repo.clone(), presence_service),
        }
    }
}

pub type SharedState = Arc<AppState>;

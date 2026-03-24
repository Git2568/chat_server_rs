//! File: crates/app/src/http/mod.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: HTTP routing layer.
//! Comment: Keep handlers thin; delegate to services.

use axum::routing::{delete, get, post};
use axum::Router;

// SharedState 是一个类型别名,它表示一个线程安全的共享应用状态,使用 Arc 包装 AppState 结构体
use crate::app_state::SharedState;

mod auth;
mod channel;
mod error;
mod health;
mod message;
mod user;

// router 函数定义了 HTTP 路由
// 它接受一个共享的应用状态并返回一个配置好的 Router 实例
// 这个 Router 包含了所有的 HTTP 路由和对应的处理函数
pub fn router(state: SharedState) -> Router {
    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/api/register", post(auth::register))
        .route("/api/login", post(auth::login))
        .route("/api/me", get(user::get_me).patch(user::patch_me))
        .route("/api/users/me", get(user::get_me))
        .route(
            "/api/guilds",
            get(channel::list_guilds).post(channel::create_guild),
        )
        .route("/api/guilds/:id", delete(channel::delete_guild))
        .route("/api/guilds/:id/leave", post(channel::leave_guild))
        .route(
            "/api/guilds/:id/channels",
            get(channel::list_guild_channels).post(channel::create_guild_channel),
        )
        .route(
            "/api/channels",
            get(channel::list_channels).post(channel::create_independent_channel),
        )
        .route(
            "/api/channels/:id",
            get(channel::get_channel).delete(channel::delete_channel),
        )
        .route("/api/channels/:id/read", post(channel::mark_read))
        .route("/api/channels/:id/members", post(channel::join_channel))
        .route(
            "/api/channels/:id/members/leave",
            post(channel::leave_channel),
        )
        .route(
            "/api/channels/:id/messages",
            get(message::list_messages).post(message::send_message),
        )
        .with_state(state)
}

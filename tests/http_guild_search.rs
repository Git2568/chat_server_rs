// File: tests/http_guild_search.rs
// Summary: HTTP tests for guild fuzzy search.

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
async fn http_guild_search_matches_name_tag_hot_topics_and_founder() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, requester_id) = register_user(&app, "search_requester").await;
    seed_user(&pool, 100, "rust_founder", "Rust Founder").await;
    seed_user(&pool, 200, "topic_founder", "Topic Founder").await;
    seed_user(&pool, 300, "tag_founder", "Tag Founder").await;
    seed_user(&pool, 400, "id_founder", "ID Founder").await;
    seed_guild(&pool, 1001, 100, "Rustaceans", &["rust", "systems"], &["tokio", "axum"]).await;
    seed_guild(&pool, 2002, 200, "Topic Hub", &["backend"], &["websocket", "federation"]).await;
    seed_guild(&pool, 3003, 300, "Tag Plaza", &["gaming", "music"], &[]).await;
    seed_guild(&pool, 4004, 400, "Numeric Guild", &["numbers"], &[]).await;
    assert!(requester_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=rust&limit=10")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search by name response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let arr = payload["items"].as_array().expect("search results");
    assert_eq!(arr[0]["name"], "Rustaceans");
    assert_eq!(arr[0]["is_discoverable"], true);
    assert_eq!(arr[0]["join_mode"], 1);
    assert!(arr[0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "name" || item == "tag" || item == "founder_name"));

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=gaming")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search by tag response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["name"], "Tag Plaza");
    assert!(payload["items"][0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "tag"));

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=websocket")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search by hot topic response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["name"], "Topic Hub");
    assert!(payload["items"][0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "hot_topics"));

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=Rust%20Founder")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search by founder response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["name"], "Rustaceans");
    assert!(payload["items"][0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "founder_name"));
}

#[tokio::test]
async fn http_guild_search_matches_exact_id_and_trims_empty_query() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, requester_id) = register_user(&app, "search_requester_id").await;
    seed_user(&pool, 500, "owner500", "Owner 500").await;
    seed_guild(&pool, 5555, 500, "Guild 5555", &["id"], &[]).await;
    assert!(requester_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=5555")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search by id response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["id"], 5555);
    assert!(payload["items"][0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "guild_id"));

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=%20%20%20")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search empty query response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert!(payload["items"].as_array().expect("empty results").is_empty());
    assert!(payload["next_cursor"].is_null());
}

#[tokio::test]
async fn http_guild_search_supports_cursor_pagination() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, requester_id) = register_user(&app, "search_requester_cursor").await;
    seed_user(&pool, 601, "rust_owner_1", "Rust Owner 1").await;
    seed_user(&pool, 602, "rust_owner_2", "Rust Owner 2").await;
    seed_user(&pool, 603, "rust_owner_3", "Rust Owner 3").await;
    seed_guild(&pool, 6101, 601, "Rust One", &["rust"], &["tokio"]).await;
    seed_guild(&pool, 6102, 602, "Rust Two", &["rust"], &["axum"]).await;
    seed_guild(&pool, 6103, 603, "Rust Three", &["rust"], &["sqlx"]).await;
    assert!(requester_id > 0);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=rust&limit=2")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("first search page");
    assert_eq!(response.status(), StatusCode::OK);
    let first_page = read_json(response).await;
    let first_items = first_page["items"].as_array().expect("first page items");
    assert_eq!(first_items.len(), 2);
    let next_cursor = first_page["next_cursor"]
        .as_str()
        .expect("next cursor")
        .to_string();

    let response = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/discover/guilds/search?q=rust&limit=2&cursor={next_cursor}"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("second search page");
    assert_eq!(response.status(), StatusCode::OK);
    let second_page = read_json(response).await;
    let second_items = second_page["items"].as_array().expect("second page items");
    assert_eq!(second_items.len(), 1);
    assert!(second_page["next_cursor"].is_null());

    let first_ids = first_items
        .iter()
        .filter_map(|item| item["id"].as_i64())
        .collect::<Vec<_>>();
    let second_id = second_items[0]["id"].as_i64().expect("second page id");
    assert!(!first_ids.contains(&second_id));
}

#[tokio::test]
async fn http_guild_search_returns_description_member_count_and_interaction_heat() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "discover_owner").await;
    let (joiner_token, _joiner_id) = register_user(&app, "discover_joiner").await;

    seed_guild_with_profile(
        &pool,
        7001,
        owner_id,
        "AliceHub",
        "AliceHub community for games and Rust",
        &["rust", "games"],
        &["tokio"],
    )
    .await;
    seed_guild_channel(&pool, 7101, 7001, owner_id, "general").await;

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=AliceHub&limit=10")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("initial discover search");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let item = &payload["items"][0];
    assert_eq!(item["name"], "AliceHub");
    assert_eq!(item["description"], "AliceHub community for games and Rust");
    assert_eq!(item["is_joined"], true);
    assert_eq!(item["member_count"], 1);
    assert_eq!(item["interaction_heat"], 0);

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/7001/join")
                .header("authorization", format!("Bearer {joiner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("join guild response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let send_body = serde_json::json!({
        "content": "hello guild",
        "client_msg_id": "discover-msg-1",
        "reply_to_message_id": null
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/channels/7101/messages")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(send_body))
                .unwrap(),
        )
        .await
        .expect("send message response");
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=AliceHub&limit=10")
                .header("authorization", format!("Bearer {joiner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("discover search after updates");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let item = &payload["items"][0];
    assert_eq!(item["is_joined"], true);
    assert_eq!(item["member_count"], 2);
    assert_eq!(item["interaction_heat"], 1);
    assert_eq!(item["description"], "AliceHub community for games and Rust");
}

#[tokio::test]
async fn http_guild_search_tracks_founder_display_name_updates() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "founder_profile_owner").await;
    seed_guild_with_profile(
        &pool,
        7201,
        owner_id,
        "Founder Guild",
        "Guild owned by founder profile",
        &["backend"],
        &["search"],
    )
    .await;

    let patch_body = serde_json::json!({
        "display_name": "Founder Prime"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/me")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(patch_body))
                .unwrap(),
        )
        .await
        .expect("patch me response");
    assert_eq!(response.status(), StatusCode::OK);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=Founder%20Prime")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search founder by updated display name");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["name"], "Founder Guild");
    assert_eq!(payload["items"][0]["founder_name"], "Founder Prime");
    assert!(payload["items"][0]["matched_fields"]
        .as_array()
        .expect("matched fields")
        .iter()
        .any(|item| item == "founder_name"));
}

#[tokio::test]
async fn http_guild_search_tracks_guild_description_updates() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "guild_profile_owner").await;
    seed_guild_with_profile(
        &pool,
        7301,
        owner_id,
        "Profile Guild",
        "old description",
        &["search"],
        &["guild"],
    )
    .await;

    let patch_body = serde_json::json!({
        "description": "new discover description"
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/guilds/7301/profile")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(patch_body))
                .unwrap(),
        )
        .await
        .expect("patch guild profile response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=Profile%20Guild")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("search guild after description update");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["description"], "new discover description");

    let row = sqlx::query!(
        r#"
        SELECT description, banner_url, is_discoverable, join_mode
        FROM guilds
        WHERE id = $1
        "#,
        7301_i64
    )
    .fetch_one(&pool)
    .await
    .expect("load guild row");
    assert_eq!(row.description.as_deref(), Some("new discover description"));
    assert_eq!(row.banner_url, None);
    assert!(row.is_discoverable);
    assert_eq!(row.join_mode, 1);
}

#[tokio::test]
async fn http_guild_profile_updates_discover_fields() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "guild_discover_owner").await;
    seed_guild_with_profile(
        &pool,
        7401,
        owner_id,
        "Discover Profile Guild",
        "discover profile",
        &["discover"],
        &["profile"],
    )
    .await;

    let patch_body = serde_json::json!({
        "description": "discover ready guild",
        "banner_url": "https://example.com/banner.png",
        "is_discoverable": true,
        "join_mode": 2
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::patch("/api/guilds/7401/profile")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(patch_body))
                .unwrap(),
        )
        .await
        .expect("patch guild discover profile response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let row = sqlx::query!(
        r#"
        SELECT description, banner_url, is_discoverable, join_mode
        FROM guilds
        WHERE id = $1
        "#,
        7401_i64
    )
    .fetch_one(&pool)
    .await
    .expect("load discover guild row");
    assert_eq!(row.description.as_deref(), Some("discover ready guild"));
    assert_eq!(row.banner_url.as_deref(), Some("https://example.com/banner.png"));
    assert!(row.is_discoverable);
    assert_eq!(row.join_mode, 2);
}

#[tokio::test]
async fn http_guild_search_only_returns_discoverable_published_guilds() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "discover_filter_owner").await;
    seed_guild_with_profile(
        &pool,
        7501,
        owner_id,
        "Public Search Guild",
        "visible guild",
        &["public"],
        &["search"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7502,
        owner_id,
        "Hidden Search Guild",
        "hidden guild",
        &["hidden"],
        &["search"],
    )
    .await;

    sqlx::query!(
        r#"
        UPDATE guilds
        SET is_discoverable = TRUE, discover_status = 1
        WHERE id = $1
        "#,
        7501_i64
    )
    .execute(&pool)
    .await
    .expect("publish visible guild");

    sqlx::query!(
        r#"
        UPDATE guilds
        SET is_discoverable = FALSE, discover_status = 0
        WHERE id = $1
        "#,
        7502_i64
    )
    .execute(&pool)
    .await
    .expect("hide second guild");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/search?q=Search%20Guild")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("discover filtered search");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let items = payload["items"].as_array().expect("search items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["name"], "Public Search Guild");
    assert_eq!(items[0]["is_discoverable"], true);
    assert_eq!(items[0]["is_joined"], true);
    assert_eq!(items[0]["join_mode"], 1);
}

#[tokio::test]
async fn http_discover_guild_detail_returns_join_state_and_profile_fields() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "discover_detail_owner").await;
    let (member_token, member_id) = register_user(&app, "discover_detail_member").await;
    seed_guild_with_profile(
        &pool,
        7601,
        owner_id,
        "Detail Guild",
        "guild detail description",
        &["detail"],
        &["discover"],
    )
    .await;
    sqlx::query!(
        r#"
        UPDATE guilds
        SET banner_url = 'https://example.com/detail-banner.png',
            join_mode = 2
        WHERE id = $1
        "#,
        7601_i64
    )
    .execute(&pool)
    .await
    .expect("update guild detail profile");

    sqlx::query!(
        r#"
        INSERT INTO guild_members (guild_id, user_id, role_bits, joined_at)
        VALUES ($1, $2, 0, NOW())
        ON CONFLICT (guild_id, user_id) DO NOTHING
        "#,
        7601_i64,
        member_id
    )
    .execute(&pool)
    .await
    .expect("insert detail member");

    sqlx::query(
        r#"
        UPDATE guild_stats
        SET member_count = 2, interaction_heat = 7
        WHERE guild_id = $1
        "#,
    )
    .bind(7601_i64)
    .execute(&pool)
    .await
    .expect("update detail stats");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/7601")
                .header("authorization", format!("Bearer {member_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("discover detail response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["id"], 7601);
    assert_eq!(payload["name"], "Detail Guild");
    assert_eq!(payload["description"], "guild detail description");
    assert_eq!(
        payload["banner_url"],
        "https://example.com/detail-banner.png"
    );
    assert_eq!(payload["join_mode"], 2);
    assert_eq!(payload["is_discoverable"], true);
    assert_eq!(payload["is_joined"], true);
    assert_eq!(payload["member_count"], 2);
    assert_eq!(payload["interaction_heat"], 7);
    assert_eq!(payload["founder_name"], "discover_detail_owner");
    assert_eq!(payload["tags"][0], "detail");
    assert_eq!(payload["hot_topics"][0], "discover");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/7601")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("owner discover detail response");
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn http_discover_featured_lists_by_weight_then_heat() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_id) = register_user(&app, "discover_featured_owner").await;
    seed_guild_with_profile(
        &pool,
        7701,
        owner_id,
        "Featured Alpha",
        "featured alpha",
        &["featured"],
        &["alpha"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7702,
        owner_id,
        "Featured Beta",
        "featured beta",
        &["featured"],
        &["beta"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7703,
        owner_id,
        "Featured Hidden",
        "hidden featured",
        &["featured"],
        &["hidden"],
    )
    .await;

    sqlx::query!(
        r#"
        UPDATE guilds
        SET discover_weight = 8
        WHERE id = $1
        "#,
        7701_i64
    )
    .execute(&pool)
    .await
    .expect("set featured alpha weight");

    sqlx::query!(
        r#"
        UPDATE guilds
        SET discover_weight = 5
        WHERE id = $1
        "#,
        7702_i64
    )
    .execute(&pool)
    .await
    .expect("set featured beta weight");

    sqlx::query!(
        r#"
        UPDATE guilds
        SET discover_weight = 99, is_discoverable = FALSE, discover_status = 0
        WHERE id = $1
        "#,
        7703_i64
    )
    .execute(&pool)
    .await
    .expect("hide featured guild");

    sqlx::query(
        r#"
        UPDATE guild_stats
        SET interaction_heat = $2
        WHERE guild_id = $1
        "#,
    )
    .bind(7701_i64)
    .bind(2_i64)
    .execute(&pool)
    .await
    .expect("set alpha heat");

    sqlx::query(
        r#"
        UPDATE guild_stats
        SET interaction_heat = $2
        WHERE guild_id = $1
        "#,
    )
    .bind(7702_i64)
    .bind(40_i64)
    .execute(&pool)
    .await
    .expect("set beta heat");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/featured?limit=10")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("featured list response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let items = payload["items"].as_array().expect("featured items");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["name"], "Featured Alpha");
    assert_eq!(items[1]["name"], "Featured Beta");
    assert_eq!(items[0]["matched_fields"], serde_json::json!([]));
    assert!(items[0]["score"].as_i64().unwrap_or_default() > items[1]["score"].as_i64().unwrap_or_default());
}

#[tokio::test]
async fn http_discover_trending_lists_by_heat_and_supports_cursor() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_id) = register_user(&app, "discover_trending_owner").await;
    seed_guild_with_profile(
        &pool,
        7801,
        owner_id,
        "Trending One",
        "trending one",
        &["trend"],
        &["one"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7802,
        owner_id,
        "Trending Two",
        "trending two",
        &["trend"],
        &["two"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7803,
        owner_id,
        "Trending Three",
        "trending three",
        &["trend"],
        &["three"],
    )
    .await;

    for (guild_id, member_count, interaction_heat) in [(7801_i64, 5_i64, 10_i64), (7802_i64, 3_i64, 30_i64), (7803_i64, 9_i64, 20_i64)] {
        sqlx::query(
            r#"
            UPDATE guild_stats
            SET member_count = $2,
                interaction_heat = $3
            WHERE guild_id = $1
            "#,
        )
        .bind(guild_id)
        .bind(member_count)
        .bind(interaction_heat)
        .execute(&pool)
        .await
        .expect("set trending stats");
    }

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/trending?limit=2")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("trending first page");
    assert_eq!(response.status(), StatusCode::OK);
    let first_page = read_json(response).await;
    let first_items = first_page["items"].as_array().expect("trending items");
    assert_eq!(first_items.len(), 2);
    assert_eq!(first_items[0]["name"], "Trending Two");
    assert_eq!(first_items[1]["name"], "Trending Three");
    let next_cursor = first_page["next_cursor"]
        .as_str()
        .expect("trending next cursor")
        .to_string();

    let response = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/discover/guilds/trending?limit=2&cursor={next_cursor}"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("trending second page");
    assert_eq!(response.status(), StatusCode::OK);
    let second_page = read_json(response).await;
    let second_items = second_page["items"].as_array().expect("second trending items");
    assert_eq!(second_items.len(), 1);
    assert_eq!(second_items[0]["name"], "Trending One");
    assert!(second_page["next_cursor"].is_null());
}

#[tokio::test]
async fn http_discover_by_tag_filters_and_sorts_with_cursor() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_id) = register_user(&app, "discover_tag_owner").await;
    seed_guild_with_profile(
        &pool,
        7901,
        owner_id,
        "Tag Rust One",
        "rust one",
        &["rust", "backend"],
        &["one"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7902,
        owner_id,
        "Tag Rust Two",
        "rust two",
        &["rust"],
        &["two"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        7903,
        owner_id,
        "Tag Other",
        "other tag",
        &["gaming"],
        &["other"],
    )
    .await;

    sqlx::query(
        r#"
        UPDATE guild_stats
        SET member_count = $2,
            interaction_heat = $3
        WHERE guild_id = $1
        "#,
    )
    .bind(7901_i64)
    .bind(5_i64)
    .bind(20_i64)
    .execute(&pool)
    .await
    .expect("set rust one stats");

    sqlx::query(
        r#"
        UPDATE guild_stats
        SET member_count = $2,
            interaction_heat = $3
        WHERE guild_id = $1
        "#,
    )
    .bind(7902_i64)
    .bind(3_i64)
    .bind(30_i64)
    .execute(&pool)
    .await
    .expect("set rust two stats");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-tag?tag=rust&limit=1")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("by-tag first page");
    assert_eq!(response.status(), StatusCode::OK);
    let first_page = read_json(response).await;
    let first_items = first_page["items"].as_array().expect("by-tag items");
    assert_eq!(first_items.len(), 1);
    assert_eq!(first_items[0]["name"], "Tag Rust Two");
    assert_eq!(first_items[0]["matched_fields"], serde_json::json!([]));
    let next_cursor = first_page["next_cursor"]
        .as_str()
        .expect("by-tag next cursor")
        .to_string();

    let response = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/discover/guilds/by-tag?tag=rust&limit=2&cursor={next_cursor}"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("by-tag second page");
    assert_eq!(response.status(), StatusCode::OK);
    let second_page = read_json(response).await;
    let second_items = second_page["items"].as_array().expect("second by-tag items");
    assert_eq!(second_items.len(), 1);
    assert_eq!(second_items[0]["name"], "Tag Rust One");
    assert!(second_page["next_cursor"].is_null());
}

#[tokio::test]
async fn http_discover_by_tag_rejects_invalid_tag() {
    let _lock = support::test_lock();
    let _pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, _owner_id) = register_user(&app, "discover_tag_invalid_owner").await;
    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-tag?tag=%20%20%20")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("invalid by-tag response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn http_discover_by_category_filters_and_sorts_with_cursor() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_id) = register_user(&app, "discover_category_owner").await;
    seed_guild_with_profile(
        &pool,
        8001,
        owner_id,
        "Category Code One",
        "category one",
        &["rust"],
        &["one"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        8002,
        owner_id,
        "Category Code Two",
        "category two",
        &["rust"],
        &["two"],
    )
    .await;
    seed_guild_with_profile(
        &pool,
        8003,
        owner_id,
        "Category Other",
        "category other",
        &["game"],
        &["other"],
    )
    .await;

    seed_guild_category(&pool, 9001, "coding", "Coding").await;
    seed_guild_category(&pool, 9002, "gaming", "Gaming").await;
    seed_guild_category_map(&pool, 8001, 9001).await;
    seed_guild_category_map(&pool, 8002, 9001).await;
    seed_guild_category_map(&pool, 8003, 9002).await;

    for (guild_id, member_count, interaction_heat) in
        [(8001_i64, 5_i64, 20_i64), (8002_i64, 3_i64, 30_i64), (8003_i64, 9_i64, 99_i64)]
    {
        sqlx::query(
            r#"
            UPDATE guild_stats
            SET member_count = $2,
                interaction_heat = $3
            WHERE guild_id = $1
            "#,
        )
        .bind(guild_id)
        .bind(member_count)
        .bind(interaction_heat)
        .execute(&pool)
        .await
        .expect("set category stats");
    }

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-category?category_id=9001&limit=1")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("by-category first page");
    assert_eq!(response.status(), StatusCode::OK);
    let first_page = read_json(response).await;
    let first_items = first_page["items"].as_array().expect("by-category items");
    assert_eq!(first_items.len(), 1);
    assert_eq!(first_items[0]["name"], "Category Code Two");
    let next_cursor = first_page["next_cursor"]
        .as_str()
        .expect("by-category next cursor")
        .to_string();

    let response = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/discover/guilds/by-category?category_id=9001&limit=2&cursor={next_cursor}"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("by-category second page");
    assert_eq!(response.status(), StatusCode::OK);
    let second_page = read_json(response).await;
    let second_items = second_page["items"].as_array().expect("second by-category items");
    assert_eq!(second_items.len(), 1);
    assert_eq!(second_items[0]["name"], "Category Code One");
    assert!(second_page["next_cursor"].is_null());
}

#[tokio::test]
async fn http_discover_by_category_ignores_disabled_category() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, owner_id) = register_user(&app, "discover_category_disabled_owner").await;
    seed_guild_with_profile(
        &pool,
        8101,
        owner_id,
        "Disabled Category Guild",
        "disabled category guild",
        &["rust"],
        &["disabled"],
    )
    .await;
    seed_guild_category(&pool, 9101, "disabled", "Disabled").await;
    seed_guild_category_map(&pool, 8101, 9101).await;

    sqlx::query!(
        r#"
        UPDATE guild_categories
        SET is_enabled = FALSE
        WHERE id = $1
        "#,
        9101_i64
    )
    .execute(&pool)
    .await
    .expect("disable category");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-category?category_id=9101")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("disabled by-category response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert!(payload["items"].as_array().expect("disabled category items").is_empty());
}

#[tokio::test]
async fn http_discover_categories_lists_enabled_items_in_order() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (token, _owner_id) = register_user(&app, "discover_categories_owner").await;
    seed_guild_category(&pool, 9201, "gaming", "Gaming").await;
    seed_guild_category(&pool, 9202, "coding", "Coding").await;
    seed_guild_category(&pool, 9203, "hidden", "Hidden").await;

    sqlx::query!(
        r#"
        UPDATE guild_categories
        SET sort_order = 2
        WHERE id = $1
        "#,
        9201_i64
    )
    .execute(&pool)
    .await
    .expect("update gaming sort");

    sqlx::query!(
        r#"
        UPDATE guild_categories
        SET sort_order = 1
        WHERE id = $1
        "#,
        9202_i64
    )
    .execute(&pool)
    .await
    .expect("update coding sort");

    sqlx::query!(
        r#"
        UPDATE guild_categories
        SET is_enabled = FALSE
        WHERE id = $1
        "#,
        9203_i64
    )
    .execute(&pool)
    .await
    .expect("disable hidden category");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/categories")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("discover categories response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let items = payload.as_array().expect("discover categories items");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["name"], "Coding");
    assert_eq!(items[1]["name"], "Gaming");
}

#[tokio::test]
async fn http_guild_categories_can_be_bound_and_unbound_by_owner() {
    let _lock = support::test_lock();
    let pool = setup_env_and_db().await;
    let state = app::default_state();
    let app = app::build_app(state);

    let (owner_token, owner_id) = register_user(&app, "guild_category_bind_owner").await;
    let (other_token, _other_id) = register_user(&app, "guild_category_bind_other").await;
    seed_guild_with_profile(
        &pool,
        8201,
        owner_id,
        "Bound Category Guild",
        "category binding guild",
        &["rust"],
        &["binding"],
    )
    .await;
    seed_guild_category(&pool, 9301, "coding", "Coding").await;

    let create_body = serde_json::json!({
        "category_id": 9301
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/8201/categories")
                .header("authorization", format!("Bearer {other_token}"))
                .header("content-type", "application/json")
                .body(Body::from(create_body.clone()))
                .unwrap(),
        )
        .await
        .expect("forbidden bind category response");
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let response = app
        .clone()
        .oneshot(
            Request::post("/api/guilds/8201/categories")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(create_body))
                .unwrap(),
        )
        .await
        .expect("bind category response");
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/guilds/8201/categories")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("list guild categories response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    let items = payload.as_array().expect("guild categories items");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], 9301);
    assert_eq!(items[0]["slug"], "coding");

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-category?category_id=9301")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("by-category after bind response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert_eq!(payload["items"][0]["id"], 8201);

    let delete_body = serde_json::json!({
        "category_id": 9301
    })
    .to_string();
    let response = app
        .clone()
        .oneshot(
            Request::delete("/api/guilds/8201/categories")
                .header("authorization", format!("Bearer {owner_token}"))
                .header("content-type", "application/json")
                .body(Body::from(delete_body))
                .unwrap(),
        )
        .await
        .expect("unbind category response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .clone()
        .oneshot(
            Request::get("/api/discover/guilds/by-category?category_id=9301")
                .header("authorization", format!("Bearer {owner_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("by-category after unbind response");
    assert_eq!(response.status(), StatusCode::OK);
    let payload = read_json(response).await;
    assert!(payload["items"].as_array().expect("items after unbind").is_empty());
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

async fn seed_guild(
    pool: &PgPool,
    guild_id: i64,
    owner_user_id: i64,
    name: &str,
    tags: &[&str],
    hot_topics: &[&str],
) {
    seed_guild_with_profile(pool, guild_id, owner_user_id, name, "", tags, hot_topics).await;
}

async fn seed_guild_with_profile(
    pool: &PgPool,
    guild_id: i64,
    owner_user_id: i64,
    name: &str,
    description: &str,
    tags: &[&str],
    hot_topics: &[&str],
) {
    sqlx::query!(
        r#"
        INSERT INTO guilds (
            id,
            name,
            owner_user_id,
            description,
            is_discoverable,
            discover_status,
            created_at,
            updated_at,
            last_active_at
        )
        VALUES ($1, $2, $3, $4, TRUE, 1, NOW(), NOW(), NOW())
        ON CONFLICT (id) DO NOTHING
        "#,
        guild_id,
        name,
        owner_user_id,
        description
    )
    .execute(pool)
    .await
    .expect("insert guild");

    sqlx::query!(
        r#"
        INSERT INTO guild_members (guild_id, user_id, role_bits, joined_at)
        VALUES ($1, $2, 0, NOW())
        ON CONFLICT (guild_id, user_id) DO NOTHING
        "#,
        guild_id,
        owner_user_id
    )
    .execute(pool)
    .await
    .expect("insert guild owner member");

    sqlx::query(
        r#"
        INSERT INTO guild_stats (guild_id, member_count, active_user_count_7d, message_count_7d, discover_score, interaction_heat, updated_at)
        VALUES ($1, 1, 0, 0, 0, 0, NOW())
        ON CONFLICT (guild_id) DO NOTHING
        "#,
    )
    .bind(guild_id)
    .execute(pool)
    .await
    .expect("insert guild stats");

    for &tag in tags {
        sqlx::query(
            r#"
            INSERT INTO guild_tags (guild_id, tag)
            VALUES ($1, $2)
            ON CONFLICT (guild_id, tag) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .bind(tag)
        .execute(pool)
        .await
        .expect("insert guild tag");
    }

    for &topic in hot_topics {
        sqlx::query(
            r#"
            INSERT INTO guild_hot_topics (guild_id, topic)
            VALUES ($1, $2)
            ON CONFLICT (guild_id, topic) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .bind(topic)
        .execute(pool)
        .await
        .expect("insert guild hot topic");
    }
}

async fn seed_guild_channel(
    pool: &PgPool,
    channel_id: i64,
    guild_id: i64,
    created_by: i64,
    name: &str,
) {
    sqlx::query!(
        r#"
        INSERT INTO channels (id, guild_id, name, channel_type, created_by, created_at)
        VALUES ($1, $2, $3, 1, $4, NOW())
        ON CONFLICT (id) DO NOTHING
        "#,
        channel_id,
        guild_id,
        name,
        created_by
    )
    .execute(pool)
    .await
    .expect("insert guild channel");

    sqlx::query!(
        r#"
        INSERT INTO channel_sequences (channel_id, next_seq)
        VALUES ($1, 1)
        ON CONFLICT (channel_id) DO NOTHING
        "#,
        channel_id
    )
    .execute(pool)
    .await
    .expect("insert channel sequence");
}

async fn seed_guild_category(pool: &PgPool, category_id: i64, slug: &str, name: &str) {
    sqlx::query!(
        r#"
        INSERT INTO guild_categories (id, slug, name, sort_order, is_enabled, created_at, updated_at)
        VALUES ($1, $2, $3, 0, TRUE, NOW(), NOW())
        ON CONFLICT (id) DO NOTHING
        "#,
        category_id,
        slug,
        name
    )
    .execute(pool)
    .await
    .expect("insert guild category");
}

async fn seed_guild_category_map(pool: &PgPool, guild_id: i64, category_id: i64) {
    sqlx::query!(
        r#"
        INSERT INTO guild_category_map (guild_id, category_id, created_at)
        VALUES ($1, $2, NOW())
        ON CONFLICT (guild_id, category_id) DO NOTHING
        "#,
        guild_id,
        category_id
    )
    .execute(pool)
    .await
    .expect("insert guild category map");
}

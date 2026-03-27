//! File: crates/app/src/service/guild_service.rs
//! Summary: Guild service (DB-backed).
//! Comment: Business logic stays here; data access in repo.

use std::collections::HashSet;
use std::sync::Arc;

use crate::infra::snowflake::SnowflakeGenerator;
use crate::repo::guild_repo::{DiscoverListKind, GuildCategoryRecord, GuildRepo, GuildSearchRecord};

#[derive(Clone)]
pub struct GuildService {
    guild_repo: GuildRepo,
    id_gen: Arc<SnowflakeGenerator>,
    super_admin_user_ids: HashSet<u64>,
}

#[derive(Clone)]
pub struct GuildSummary {
    pub id: u64,
    pub name: String,
}

#[derive(Clone)]
pub struct GuildSearchSummary {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: u64,
    pub interaction_heat: i64,
    pub matched_fields: Vec<String>,
    pub score: i64,
}

#[derive(Clone)]
pub struct GuildSearchPage {
    pub items: Vec<GuildSearchSummary>,
    pub next_cursor: Option<String>,
}

#[derive(Clone)]
pub struct DiscoverGuildDetail {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub banner_url: Option<String>,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: u64,
    pub interaction_heat: i64,
}

#[derive(Clone)]
pub struct GuildCategorySummary {
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub sort_order: i32,
    pub is_enabled: bool,
}

#[derive(Debug)]
pub enum GuildError {
    InvalidName,
    InvalidTag,
    InvalidDescription,
    InvalidBannerUrl,
    InvalidJoinMode,
    InvalidHotTopic,
    GuildNotFound,
    GuildMemberNotFound,
    GuildTagNotFound,
    GuildHotTopicNotFound,
    GuildCategoryNotFound,
    OwnerCannotLeave,
    Forbidden,
    Db(sqlx::Error),
}

impl From<sqlx::Error> for GuildError {
    fn from(err: sqlx::Error) -> Self {
        Self::Db(err)
    }
}

impl GuildService {
    pub fn new(guild_repo: GuildRepo, id_gen: Arc<SnowflakeGenerator>) -> Self {
        Self {
            guild_repo,
            id_gen,
            super_admin_user_ids: parse_super_admin_user_ids(),
        }
    }

    pub async fn list_guilds(&self, user_id: u64) -> Result<Vec<GuildSummary>, sqlx::Error> {
        let records = self.guild_repo.list_for_user(user_id as i64).await?;
        Ok(records
            .into_iter()
            .map(|g| GuildSummary {
                id: g.id as u64,
                name: g.name,
            })
            .collect())
    }

    pub async fn create_guild(
        &self,
        owner_user_id: u64,
        name: &str,
    ) -> Result<GuildSummary, GuildError> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() || trimmed_name.chars().count() > 100 {
            return Err(GuildError::InvalidName);
        }

        let guild_id = self.id_gen.next_id();
        self.guild_repo
            .create_guild_with_owner(guild_id, owner_user_id as i64, trimmed_name)
            .await?;

        Ok(GuildSummary {
            id: guild_id as u64,
            name: trimmed_name.to_string(),
        })
    }

    pub async fn update_guild_profile(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        description: Option<String>,
        banner_url: Option<String>,
        is_discoverable: Option<bool>,
        join_mode: Option<i16>,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let description = match description {
            Some(value) => Some(validate_description(&value)?),
            None => None,
        };
        let banner_url = match banner_url {
            Some(value) => Some(validate_banner_url(&value)?),
            None => None,
        };
        let join_mode = match join_mode {
            Some(value) => Some(validate_join_mode(value)?),
            None => None,
        };
        self.guild_repo
            .update_guild_profile(
                guild_id as i64,
                description.as_deref(),
                banner_url.as_deref(),
                is_discoverable,
                join_mode,
            )
            .await?;
        Ok(())
    }

    pub async fn search_guilds(
        &self,
        requester_user_id: u64,
        keyword: &str,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        let trimmed_keyword = keyword.trim();
        if trimmed_keyword.is_empty() {
            return Ok(GuildSearchPage {
                items: Vec::new(),
                next_cursor: None,
            });
        }

        let limit = limit.unwrap_or(20).clamp(1, 50) as i64;
        let page_size = limit as usize;
        let (cursor_score, cursor_id) = parse_search_cursor(cursor);
        let lower_keyword = trimmed_keyword.to_ascii_lowercase();

        let records = self
            .guild_repo
            .search_guilds(
                requester_user_id as i64,
                trimmed_keyword,
                cursor_score,
                cursor_id,
                limit + 1,
            )
            .await?;
        Ok(build_search_page(records, page_size, Some(&lower_keyword)))
    }

    pub async fn list_featured_guilds(
        &self,
        requester_user_id: u64,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        self.list_discover_guilds(requester_user_id, DiscoverListKind::Featured, limit, cursor)
            .await
    }

    pub async fn list_trending_guilds(
        &self,
        requester_user_id: u64,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        self.list_discover_guilds(requester_user_id, DiscoverListKind::Trending, limit, cursor)
            .await
    }

    pub async fn list_guilds_by_tag(
        &self,
        requester_user_id: u64,
        tag: &str,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        let tag = validate_tag(tag)?;
        let limit = limit.unwrap_or(20).clamp(1, 50) as i64;
        let page_size = limit as usize;
        let (cursor_score, cursor_id) = parse_search_cursor(cursor);

        let records = self
            .guild_repo
            .list_discover_guilds_by_tag(
                requester_user_id as i64,
                tag,
                cursor_score,
                cursor_id,
                limit + 1,
            )
            .await?;

        Ok(build_search_page(records, page_size, None))
    }

    pub async fn list_guilds_by_category(
        &self,
        requester_user_id: u64,
        category_id: u64,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        let limit = limit.unwrap_or(20).clamp(1, 50) as i64;
        let page_size = limit as usize;
        let (cursor_score, cursor_id) = parse_search_cursor(cursor);

        let records = self
            .guild_repo
            .list_discover_guilds_by_category(
                requester_user_id as i64,
                category_id as i64,
                cursor_score,
                cursor_id,
                limit + 1,
            )
            .await?;

        Ok(build_search_page(records, page_size, None))
    }

    pub async fn list_discover_categories(&self) -> Result<Vec<GuildCategorySummary>, GuildError> {
        let records = self.guild_repo.list_discover_categories().await?;
        Ok(map_category_records(records))
    }

    pub async fn list_guild_categories(
        &self,
        guild_id: u64,
    ) -> Result<Vec<GuildCategorySummary>, GuildError> {
        self.ensure_guild_exists(guild_id).await?;
        let records = self.guild_repo.list_guild_categories(guild_id as i64).await?;
        Ok(map_category_records(records))
    }

    pub async fn add_guild_category(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        category_id: u64,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        if !self
            .guild_repo
            .category_exists_and_enabled(category_id as i64)
            .await?
        {
            return Err(GuildError::GuildCategoryNotFound);
        }
        self.guild_repo
            .insert_guild_category_map(guild_id as i64, category_id as i64)
            .await?;
        Ok(())
    }

    pub async fn delete_guild_category(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        category_id: u64,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let deleted = self
            .guild_repo
            .delete_guild_category_map(guild_id as i64, category_id as i64)
            .await?;
        if deleted == 0 {
            return Err(GuildError::GuildCategoryNotFound);
        }
        Ok(())
    }

    async fn list_discover_guilds(
        &self,
        requester_user_id: u64,
        kind: DiscoverListKind,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<GuildSearchPage, GuildError> {
        let limit = limit.unwrap_or(20).clamp(1, 50) as i64;
        let page_size = limit as usize;
        let (cursor_score, cursor_id) = parse_search_cursor(cursor);

        let records = self
            .guild_repo
            .list_discover_guilds(
                requester_user_id as i64,
                kind,
                cursor_score,
                cursor_id,
                limit + 1,
            )
            .await?;

        Ok(build_search_page(records, page_size, None))
    }

    pub async fn get_discover_guild_detail(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<DiscoverGuildDetail, GuildError> {
        let record = self
            .guild_repo
            .get_discover_guild_detail(requester_user_id as i64, guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)?;

        Ok(DiscoverGuildDetail {
            id: record.id as u64,
            name: record.name,
            description: record.description,
            banner_url: record.banner_url,
            is_discoverable: record.is_discoverable,
            join_mode: record.join_mode,
            is_joined: record.is_joined,
            founder_name: record.founder_name,
            tags: record.tags,
            hot_topics: record.hot_topics,
            member_count: record.member_count.max(0) as u64,
            interaction_heat: record.interaction_heat,
        })
    }

    pub async fn delete_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)? as u64;

        let is_super_admin = self.super_admin_user_ids.contains(&requester_user_id);
        if requester_user_id != owner_user_id && !is_super_admin {
            return Err(GuildError::Forbidden);
        }

        let rows = self.guild_repo.delete_guild(guild_id as i64).await?;
        if rows == 0 {
            return Err(GuildError::GuildNotFound);
        }

        Ok(())
    }

    pub async fn leave_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)? as u64;

        if requester_user_id == owner_user_id {
            return Err(GuildError::OwnerCannotLeave);
        }

        let removed = self
            .guild_repo
            .delete_guild_member(guild_id as i64, requester_user_id as i64)
            .await?;

        if removed == 0 {
            return Err(GuildError::GuildMemberNotFound);
        }

        Ok(())
    }

    pub async fn join_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        self.ensure_guild_exists(guild_id).await?;
        self.guild_repo
            .insert_guild_member(guild_id as i64, requester_user_id as i64)
            .await?;
        Ok(())
    }

    pub async fn list_guild_tags(&self, guild_id: u64) -> Result<Vec<String>, GuildError> {
        self.ensure_guild_exists(guild_id).await?;
        self.guild_repo.list_guild_tags(guild_id as i64).await.map_err(Into::into)
    }

    pub async fn create_guild_tag(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        tag: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let tag = validate_tag(tag)?;
        self.guild_repo.insert_guild_tag(guild_id as i64, tag).await?;
        Ok(())
    }

    pub async fn update_guild_tag(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        old_tag: &str,
        new_tag: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let old_tag = validate_tag(old_tag)?;
        let new_tag = validate_tag(new_tag)?;
        let updated = self
            .guild_repo
            .update_guild_tag(guild_id as i64, old_tag, new_tag)
            .await?;
        if updated == 0 {
            return Err(GuildError::GuildTagNotFound);
        }
        Ok(())
    }

    pub async fn delete_guild_tag(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        tag: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let tag = validate_tag(tag)?;
        let deleted = self.guild_repo.delete_guild_tag(guild_id as i64, tag).await?;
        if deleted == 0 {
            return Err(GuildError::GuildTagNotFound);
        }
        Ok(())
    }

    pub async fn list_guild_hot_topics(&self, guild_id: u64) -> Result<Vec<String>, GuildError> {
        self.ensure_guild_exists(guild_id).await?;
        self.guild_repo
            .list_guild_hot_topics(guild_id as i64)
            .await
            .map_err(Into::into)
    }

    pub async fn create_guild_hot_topic(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        topic: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let topic = validate_hot_topic(topic)?;
        self.guild_repo
            .insert_guild_hot_topic(guild_id as i64, topic)
            .await?;
        Ok(())
    }

    pub async fn update_guild_hot_topic(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        old_topic: &str,
        new_topic: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let old_topic = validate_hot_topic(old_topic)?;
        let new_topic = validate_hot_topic(new_topic)?;
        let updated = self
            .guild_repo
            .update_guild_hot_topic(guild_id as i64, old_topic, new_topic)
            .await?;
        if updated == 0 {
            return Err(GuildError::GuildHotTopicNotFound);
        }
        Ok(())
    }

    pub async fn delete_guild_hot_topic(
        &self,
        requester_user_id: u64,
        guild_id: u64,
        topic: &str,
    ) -> Result<(), GuildError> {
        self.ensure_can_manage_guild(requester_user_id, guild_id).await?;
        let topic = validate_hot_topic(topic)?;
        let deleted = self
            .guild_repo
            .delete_guild_hot_topic(guild_id as i64, topic)
            .await?;
        if deleted == 0 {
            return Err(GuildError::GuildHotTopicNotFound);
        }
        Ok(())
    }

    async fn ensure_guild_exists(&self, guild_id: u64) -> Result<(), GuildError> {
        self.guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)?;
        Ok(())
    }

    async fn ensure_can_manage_guild(
        &self,
        requester_user_id: u64,
        guild_id: u64,
    ) -> Result<(), GuildError> {
        let owner_user_id = self
            .guild_repo
            .find_owner_user_id(guild_id as i64)
            .await?
            .ok_or(GuildError::GuildNotFound)? as u64;
        let is_super_admin = self.super_admin_user_ids.contains(&requester_user_id);
        if requester_user_id != owner_user_id && !is_super_admin {
            return Err(GuildError::Forbidden);
        }
        Ok(())
    }
}

fn build_search_page(
    records: Vec<GuildSearchRecord>,
    page_size: usize,
    lower_keyword: Option<&str>,
) -> GuildSearchPage {
    let has_more = records.len() > page_size;
    let records = records.into_iter().take(page_size).collect::<Vec<_>>();
    let next_cursor = if has_more {
        records
            .last()
            .map(|record| format!("{}:{}", record.score, record.id))
    } else {
        None
    };

    let items = records
        .into_iter()
        .map(|record| GuildSearchSummary {
            id: record.id as u64,
            name: record.name.clone(),
            description: record.description.clone(),
            is_discoverable: record.is_discoverable,
            join_mode: record.join_mode,
            is_joined: record.is_joined,
            founder_name: record.founder_name.clone(),
            tags: record.tags.clone(),
            hot_topics: record.hot_topics.clone(),
            member_count: record.member_count.max(0) as u64,
            interaction_heat: record.interaction_heat,
            matched_fields: lower_keyword
                .map(|keyword| {
                    build_matched_fields(
                        record.id,
                        &record.name,
                        &record.founder_name,
                        &record.tags,
                        &record.hot_topics,
                        keyword,
                    )
                })
                .unwrap_or_default(),
            score: record.score,
        })
        .collect();

    GuildSearchPage { items, next_cursor }
}

fn map_category_records(records: Vec<GuildCategoryRecord>) -> Vec<GuildCategorySummary> {
    records
        .into_iter()
        .map(|record| GuildCategorySummary {
            id: record.id as u64,
            slug: record.slug,
            name: record.name,
            sort_order: record.sort_order,
            is_enabled: record.is_enabled,
        })
        .collect()
}

fn build_matched_fields(
    guild_id: i64,
    name: &str,
    founder_name: &str,
    tags: &[String],
    hot_topics: &[String],
    lower_keyword: &str,
) -> Vec<String> {
    let mut matched_fields = Vec::new();

    if guild_id.to_string() == lower_keyword {
        matched_fields.push("guild_id".to_string());
    }
    if name.to_ascii_lowercase().contains(lower_keyword) {
        matched_fields.push("name".to_string());
    }
    if tags
        .iter()
        .any(|tag| tag.to_ascii_lowercase().contains(lower_keyword))
    {
        matched_fields.push("tag".to_string());
    }
    if founder_name.to_ascii_lowercase().contains(lower_keyword) {
        matched_fields.push("founder_name".to_string());
    }
    if hot_topics
        .iter()
        .any(|topic| topic.to_ascii_lowercase().contains(lower_keyword))
    {
        matched_fields.push("hot_topics".to_string());
    }

    matched_fields
}

fn parse_search_cursor(cursor: Option<&str>) -> (Option<i64>, Option<i64>) {
    let Some(cursor) = cursor else {
        return (None, None);
    };
    let mut parts = cursor.split(':');
    let score = parts.next().and_then(|part| part.parse::<i64>().ok());
    let id = parts.next().and_then(|part| part.parse::<i64>().ok());
    if parts.next().is_some() {
        return (None, None);
    }
    (score, id)
}

fn validate_tag(tag: &str) -> Result<&str, GuildError> {
    let trimmed = tag.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 64 {
        return Err(GuildError::InvalidTag);
    }
    Ok(trimmed)
}

fn validate_hot_topic(topic: &str) -> Result<&str, GuildError> {
    let trimmed = topic.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 100 {
        return Err(GuildError::InvalidHotTopic);
    }
    Ok(trimmed)
}

fn validate_description(description: &str) -> Result<String, GuildError> {
    let trimmed = description.trim();
    if trimmed.chars().count() > 500 {
        return Err(GuildError::InvalidDescription);
    }
    Ok(trimmed.to_string())
}

fn validate_banner_url(value: &str) -> Result<String, GuildError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 || contains_control(trimmed) {
        return Err(GuildError::InvalidBannerUrl);
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(GuildError::InvalidBannerUrl);
    }
    Ok(trimmed.to_string())
}

fn validate_join_mode(value: i16) -> Result<i16, GuildError> {
    if (1..=3).contains(&value) {
        Ok(value)
    } else {
        Err(GuildError::InvalidJoinMode)
    }
}

fn contains_control(value: &str) -> bool {
    value.chars().any(|ch| ch.is_control())
}

fn parse_super_admin_user_ids() -> HashSet<u64> {
    std::env::var("SUPER_ADMIN_USER_IDS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse::<u64>().ok())
        .collect()
}

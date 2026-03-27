//! File: crates/app/src/repo/guild_repo.rs
//! Summary: Guild repository (Postgres).
//! Comment: Data access only; no permission logic.

use sqlx::{FromRow, PgPool};

#[derive(Clone)]
pub struct GuildRepo {
    pool: PgPool,
}

#[derive(Clone)]
pub struct GuildRecord {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, FromRow)]
pub struct GuildSearchRecord {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: i64,
    pub interaction_heat: i64,
    pub score: i64,
}

#[derive(Clone, FromRow)]
pub struct DiscoverGuildDetailRecord {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub banner_url: Option<String>,
    pub is_discoverable: bool,
    pub join_mode: i16,
    pub is_joined: bool,
    pub founder_name: String,
    pub tags: Vec<String>,
    pub hot_topics: Vec<String>,
    pub member_count: i64,
    pub interaction_heat: i64,
}

#[derive(Clone, FromRow)]
pub struct GuildCategoryRecord {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub sort_order: i32,
    pub is_enabled: bool,
}

#[derive(Clone, Copy)]
pub enum DiscoverListKind {
    Featured,
    Trending,
}

impl GuildRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_for_user(&self, user_id: i64) -> Result<Vec<GuildRecord>, sqlx::Error> {
        let records = sqlx::query_as!(
            GuildRecord,
            r#"
            SELECT g.id, g.name
            FROM guilds g
            INNER JOIN guild_members gm ON gm.guild_id = g.id
            WHERE gm.user_id = $1
            ORDER BY g.id ASC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn create_guild_with_owner(
        &self,
        guild_id: i64,
        owner_user_id: i64,
        name: &str,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO guilds (id, name, owner_user_id, created_at)
            VALUES ($1, $2, $3, NOW())
            "#,
        )
        .bind(guild_id)
        .bind(name)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO guild_members (guild_id, user_id, role_bits, joined_at)
            VALUES ($1, $2, 0, NOW())
            "#,
        )
        .bind(guild_id)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO guild_search_docs (guild_id, hot_topics_text, updated_at)
            VALUES ($1, '', NOW())
            ON CONFLICT (guild_id) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            UPDATE guild_search_docs
            SET name_text = $2,
                description_text = '',
                founder_name_text = COALESCE(
                    (SELECT display_name FROM users WHERE id = $3),
                    ''
                ),
                updated_at = NOW()
            WHERE guild_id = $1
            "#,
        )
        .bind(guild_id)
        .bind(name)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO guild_stats (guild_id, member_count, updated_at)
            VALUES ($1, 1, NOW())
            ON CONFLICT (guild_id) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn find_owner_user_id(&self, guild_id: i64) -> Result<Option<i64>, sqlx::Error> {
        let owner_user_id = sqlx::query_scalar!(
            r#"
            SELECT owner_user_id
            FROM guilds
            WHERE id = $1
            "#,
            guild_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(owner_user_id)
    }

    pub async fn update_guild_profile(
        &self,
        guild_id: i64,
        description: Option<&str>,
        banner_url: Option<&str>,
        is_discoverable: Option<bool>,
        join_mode: Option<i16>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            UPDATE guilds
            SET description = COALESCE($2, description),
                banner_url = COALESCE($3, banner_url),
                is_discoverable = COALESCE($4, is_discoverable),
                join_mode = COALESCE($5, join_mode),
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(guild_id)
        .bind(description)
        .bind(banner_url)
        .bind(is_discoverable)
        .bind(join_mode)
        .execute(&self.pool)
        .await?;

        self.refresh_guild_search_doc(guild_id).await?;
        Ok(())
    }

    pub async fn delete_guild(&self, guild_id: i64) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM guilds
            WHERE id = $1
            "#,
            guild_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn delete_guild_member(
        &self,
        guild_id: i64,
        user_id: i64,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM guild_members
            WHERE guild_id = $1 AND user_id = $2
            "#,
            guild_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.adjust_member_count(guild_id, -1).await?;
        }

        Ok(result.rows_affected())
    }

    pub async fn insert_guild_member(
        &self,
        guild_id: i64,
        user_id: i64,
    ) -> Result<(), sqlx::Error> {
        let result = sqlx::query!(
            r#"
            INSERT INTO guild_members (guild_id, user_id, role_bits, joined_at)
            VALUES ($1, $2, 0, NOW())
            ON CONFLICT (guild_id, user_id) DO NOTHING
            "#,
            guild_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.adjust_member_count(guild_id, 1).await?;
        }

        Ok(())
    }

    pub async fn bump_interaction_heat(&self, guild_id: i64, delta: i64) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_stats (guild_id, interaction_heat, updated_at)
            VALUES ($1, GREATEST($2, 0), NOW())
            ON CONFLICT (guild_id) DO UPDATE
            SET interaction_heat = GREATEST(guild_stats.interaction_heat + $2, 0),
                updated_at = NOW()
            "#,
        )
        .bind(guild_id)
        .bind(delta)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn touch_guild_activity(&self, guild_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            UPDATE guilds
            SET last_active_at = NOW(),
                updated_at = NOW()
            WHERE id = $1
            "#,
            guild_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn refresh_search_docs_for_owner(&self, owner_user_id: i64) -> Result<(), sqlx::Error> {
        let guild_ids = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT id
            FROM guilds
            WHERE owner_user_id = $1
            "#,
        )
        .bind(owner_user_id)
        .fetch_all(&self.pool)
        .await?;

        for guild_id in guild_ids {
            self.refresh_guild_search_doc(guild_id).await?;
        }

        Ok(())
    }

    async fn adjust_member_count(&self, guild_id: i64, delta: i64) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_stats (guild_id, member_count, updated_at)
            VALUES ($1, GREATEST($2, 0), NOW())
            ON CONFLICT (guild_id) DO UPDATE
            SET member_count = GREATEST(guild_stats.member_count + $2, 0),
                updated_at = NOW()
            "#,
        )
        .bind(guild_id)
        .bind(delta)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn search_guilds(
        &self,
        requester_user_id: i64,
        keyword: &str,
        cursor_score: Option<i64>,
        cursor_id: Option<i64>,
        limit: i64,
    ) -> Result<Vec<GuildSearchRecord>, sqlx::Error> {
        let prefix_pattern = format!("{keyword}%");
        let contains_pattern = format!("%{keyword}%");

        let records = sqlx::query_as::<_, GuildSearchRecord>(
            r#"
            WITH scored AS (
                SELECT
                    g.id,
                    g.name,
                    COALESCE(g.description, '') AS description,
                    g.is_discoverable,
                    g.join_mode,
                    (gm.user_id IS NOT NULL) AS is_joined,
                    u.display_name AS founder_name,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(gt.tag ORDER BY gt.tag)
                            FROM guild_tags gt
                            WHERE gt.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS tags,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(ght.topic ORDER BY ght.topic)
                            FROM guild_hot_topics ght
                            WHERE ght.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS hot_topics,
                    COALESCE(gs.member_count, 0) AS member_count,
                    COALESCE(gs.interaction_heat, 0) AS interaction_heat,
                    (
                        CASE
                            WHEN $1 ~ '^[0-9]+$' AND g.id = CAST($1 AS BIGINT) THEN 100
                            ELSE 0
                        END
                        + CASE WHEN g.name ILIKE $2 THEN 80 ELSE 0 END
                        + CASE WHEN g.name ILIKE $3 THEN 60 ELSE 0 END
                        + CASE
                            WHEN EXISTS (
                                SELECT 1
                                FROM guild_tags gt2
                                WHERE gt2.guild_id = g.id
                                  AND gt2.tag ILIKE $3
                            ) THEN 50
                            ELSE 0
                        END
                        + CASE WHEN u.display_name ILIKE $3 THEN 40 ELSE 0 END
                        + CASE
                            WHEN EXISTS (
                                SELECT 1
                                FROM guild_hot_topics ght2
                                WHERE ght2.guild_id = g.id
                                  AND ght2.topic ILIKE $3
                            ) THEN 20
                            ELSE 0
                        END
                    )::BIGINT AS score
                FROM guilds g
                INNER JOIN users u ON u.id = g.owner_user_id
                LEFT JOIN guild_members gm
                    ON gm.guild_id = g.id
                   AND gm.user_id = $7
                LEFT JOIN guild_stats gs ON gs.guild_id = g.id
                WHERE
                    g.is_discoverable = TRUE
                    AND g.discover_status = 1
                    AND (
                        (($1 ~ '^[0-9]+$' AND g.id = CAST($1 AS BIGINT)))
                        OR g.name ILIKE $3
                        OR u.display_name ILIKE $3
                        OR EXISTS (
                            SELECT 1
                            FROM guild_tags gt3
                            WHERE gt3.guild_id = g.id
                              AND gt3.tag ILIKE $3
                        )
                        OR EXISTS (
                            SELECT 1
                            FROM guild_hot_topics ght3
                            WHERE ght3.guild_id = g.id
                              AND ght3.topic ILIKE $3
                        )
                    )
            )
            SELECT id, name, description, is_discoverable, join_mode, is_joined, founder_name, tags, hot_topics, member_count, interaction_heat, score
            FROM scored
            WHERE
                ($4::BIGINT IS NULL OR $5::BIGINT IS NULL)
                OR score < $4
                OR (score = $4 AND id > $5)
            ORDER BY score DESC, id ASC
            LIMIT $6
            "#,
        )
        .bind(keyword)
        .bind(prefix_pattern)
        .bind(contains_pattern)
        .bind(cursor_score)
        .bind(cursor_id)
        .bind(limit)
        .bind(requester_user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn list_discover_guilds(
        &self,
        requester_user_id: i64,
        kind: DiscoverListKind,
        cursor_score: Option<i64>,
        cursor_id: Option<i64>,
        limit: i64,
    ) -> Result<Vec<GuildSearchRecord>, sqlx::Error> {
        let order_score_expr = match kind {
            DiscoverListKind::Featured => {
                "(g.discover_weight::BIGINT * 1000000) + COALESCE(gs.interaction_heat, 0)"
            }
            DiscoverListKind::Trending => {
                "(COALESCE(gs.interaction_heat, 0) * 1000000) + COALESCE(gs.member_count, 0)"
            }
        };

        let sql = format!(
            r#"
            WITH ranked AS (
                SELECT
                    g.id,
                    g.name,
                    COALESCE(g.description, '') AS description,
                    g.is_discoverable,
                    g.join_mode,
                    (gm.user_id IS NOT NULL) AS is_joined,
                    u.display_name AS founder_name,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(gt.tag ORDER BY gt.tag)
                            FROM guild_tags gt
                            WHERE gt.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS tags,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(ght.topic ORDER BY ght.topic)
                            FROM guild_hot_topics ght
                            WHERE ght.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS hot_topics,
                    COALESCE(gs.member_count, 0) AS member_count,
                    COALESCE(gs.interaction_heat, 0) AS interaction_heat,
                    ({order_score_expr})::BIGINT AS score
                FROM guilds g
                INNER JOIN users u ON u.id = g.owner_user_id
                LEFT JOIN guild_members gm
                    ON gm.guild_id = g.id
                   AND gm.user_id = $1
                LEFT JOIN guild_stats gs ON gs.guild_id = g.id
                WHERE g.is_discoverable = TRUE
                  AND g.discover_status = 1
            )
            SELECT id, name, description, is_discoverable, join_mode, is_joined, founder_name, tags, hot_topics, member_count, interaction_heat, score
            FROM ranked
            WHERE
                ($2::BIGINT IS NULL OR $3::BIGINT IS NULL)
                OR score < $2
                OR (score = $2 AND id > $3)
            ORDER BY score DESC, id ASC
            LIMIT $4
            "#
        );

        let records = sqlx::query_as::<_, GuildSearchRecord>(&sql)
            .bind(requester_user_id)
            .bind(cursor_score)
            .bind(cursor_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;

        Ok(records)
    }

    pub async fn list_discover_guilds_by_tag(
        &self,
        requester_user_id: i64,
        tag: &str,
        cursor_score: Option<i64>,
        cursor_id: Option<i64>,
        limit: i64,
    ) -> Result<Vec<GuildSearchRecord>, sqlx::Error> {
        let records = sqlx::query_as::<_, GuildSearchRecord>(
            r#"
            WITH ranked AS (
                SELECT
                    g.id,
                    g.name,
                    COALESCE(g.description, '') AS description,
                    g.is_discoverable,
                    g.join_mode,
                    (gm.user_id IS NOT NULL) AS is_joined,
                    u.display_name AS founder_name,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(gt.tag ORDER BY gt.tag)
                            FROM guild_tags gt
                            WHERE gt.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS tags,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(ght.topic ORDER BY ght.topic)
                            FROM guild_hot_topics ght
                            WHERE ght.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS hot_topics,
                    COALESCE(gs.member_count, 0) AS member_count,
                    COALESCE(gs.interaction_heat, 0) AS interaction_heat,
                    (
                        (COALESCE(gs.interaction_heat, 0) * 1000000)
                        + COALESCE(gs.member_count, 0)
                    )::BIGINT AS score
                FROM guilds g
                INNER JOIN users u ON u.id = g.owner_user_id
                INNER JOIN guild_tags filter_gt
                    ON filter_gt.guild_id = g.id
                   AND filter_gt.tag = $2
                LEFT JOIN guild_members gm
                    ON gm.guild_id = g.id
                   AND gm.user_id = $1
                LEFT JOIN guild_stats gs ON gs.guild_id = g.id
                WHERE g.is_discoverable = TRUE
                  AND g.discover_status = 1
            )
            SELECT id, name, description, is_discoverable, join_mode, is_joined, founder_name, tags, hot_topics, member_count, interaction_heat, score
            FROM ranked
            WHERE
                ($3::BIGINT IS NULL OR $4::BIGINT IS NULL)
                OR score < $3
                OR (score = $3 AND id > $4)
            ORDER BY score DESC, id ASC
            LIMIT $5
            "#,
        )
        .bind(requester_user_id)
        .bind(tag)
        .bind(cursor_score)
        .bind(cursor_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn list_discover_guilds_by_category(
        &self,
        requester_user_id: i64,
        category_id: i64,
        cursor_score: Option<i64>,
        cursor_id: Option<i64>,
        limit: i64,
    ) -> Result<Vec<GuildSearchRecord>, sqlx::Error> {
        let records = sqlx::query_as::<_, GuildSearchRecord>(
            r#"
            WITH ranked AS (
                SELECT
                    g.id,
                    g.name,
                    COALESCE(g.description, '') AS description,
                    g.is_discoverable,
                    g.join_mode,
                    (gm.user_id IS NOT NULL) AS is_joined,
                    u.display_name AS founder_name,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(gt.tag ORDER BY gt.tag)
                            FROM guild_tags gt
                            WHERE gt.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS tags,
                    COALESCE(
                        (
                            SELECT ARRAY_AGG(ght.topic ORDER BY ght.topic)
                            FROM guild_hot_topics ght
                            WHERE ght.guild_id = g.id
                        ),
                        ARRAY[]::TEXT[]
                    ) AS hot_topics,
                    COALESCE(gs.member_count, 0) AS member_count,
                    COALESCE(gs.interaction_heat, 0) AS interaction_heat,
                    (
                        (COALESCE(gs.interaction_heat, 0) * 1000000)
                        + COALESCE(gs.member_count, 0)
                    )::BIGINT AS score
                FROM guilds g
                INNER JOIN users u ON u.id = g.owner_user_id
                INNER JOIN guild_category_map gcm
                    ON gcm.guild_id = g.id
                   AND gcm.category_id = $2
                INNER JOIN guild_categories gc
                    ON gc.id = gcm.category_id
                   AND gc.is_enabled = TRUE
                LEFT JOIN guild_members gm
                    ON gm.guild_id = g.id
                   AND gm.user_id = $1
                LEFT JOIN guild_stats gs ON gs.guild_id = g.id
                WHERE g.is_discoverable = TRUE
                  AND g.discover_status = 1
            )
            SELECT id, name, description, is_discoverable, join_mode, is_joined, founder_name, tags, hot_topics, member_count, interaction_heat, score
            FROM ranked
            WHERE
                ($3::BIGINT IS NULL OR $4::BIGINT IS NULL)
                OR score < $3
                OR (score = $3 AND id > $4)
            ORDER BY score DESC, id ASC
            LIMIT $5
            "#,
        )
        .bind(requester_user_id)
        .bind(category_id)
        .bind(cursor_score)
        .bind(cursor_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn get_discover_guild_detail(
        &self,
        requester_user_id: i64,
        guild_id: i64,
    ) -> Result<Option<DiscoverGuildDetailRecord>, sqlx::Error> {
        let record = sqlx::query_as::<_, DiscoverGuildDetailRecord>(
            r#"
            SELECT
                g.id,
                g.name,
                COALESCE(g.description, '') AS description,
                g.banner_url,
                g.is_discoverable,
                g.join_mode,
                (gm.user_id IS NOT NULL) AS is_joined,
                u.display_name AS founder_name,
                COALESCE(
                    (
                        SELECT ARRAY_AGG(gt.tag ORDER BY gt.tag)
                        FROM guild_tags gt
                        WHERE gt.guild_id = g.id
                    ),
                    ARRAY[]::TEXT[]
                ) AS tags,
                COALESCE(
                    (
                        SELECT ARRAY_AGG(ght.topic ORDER BY ght.topic)
                        FROM guild_hot_topics ght
                        WHERE ght.guild_id = g.id
                    ),
                    ARRAY[]::TEXT[]
                ) AS hot_topics,
                COALESCE(gs.member_count, 0) AS member_count,
                COALESCE(gs.interaction_heat, 0) AS interaction_heat
            FROM guilds g
            INNER JOIN users u ON u.id = g.owner_user_id
            LEFT JOIN guild_members gm
                ON gm.guild_id = g.id
               AND gm.user_id = $1
            LEFT JOIN guild_stats gs ON gs.guild_id = g.id
            WHERE g.id = $2
              AND g.is_discoverable = TRUE
              AND g.discover_status = 1
            "#,
        )
        .bind(requester_user_id)
        .bind(guild_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    pub async fn list_discover_categories(&self) -> Result<Vec<GuildCategoryRecord>, sqlx::Error> {
        let records = sqlx::query_as::<_, GuildCategoryRecord>(
            r#"
            SELECT id, slug, name, sort_order, is_enabled
            FROM guild_categories
            WHERE is_enabled = TRUE
            ORDER BY sort_order ASC, name ASC, id ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn list_guild_categories(
        &self,
        guild_id: i64,
    ) -> Result<Vec<GuildCategoryRecord>, sqlx::Error> {
        let records = sqlx::query_as::<_, GuildCategoryRecord>(
            r#"
            SELECT gc.id, gc.slug, gc.name, gc.sort_order, gc.is_enabled
            FROM guild_category_map gcm
            INNER JOIN guild_categories gc ON gc.id = gcm.category_id
            WHERE gcm.guild_id = $1
            ORDER BY gc.sort_order ASC, gc.name ASC, gc.id ASC
            "#,
        )
        .bind(guild_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(records)
    }

    pub async fn insert_guild_category_map(
        &self,
        guild_id: i64,
        category_id: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_category_map (guild_id, category_id, created_at)
            SELECT $1, gc.id, NOW()
            FROM guild_categories gc
            WHERE gc.id = $2
              AND gc.is_enabled = TRUE
            ON CONFLICT (guild_id, category_id) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .bind(category_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_guild_category_map(
        &self,
        guild_id: i64,
        category_id: i64,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query!(
            r#"
            DELETE FROM guild_category_map
            WHERE guild_id = $1
              AND category_id = $2
            "#,
            guild_id,
            category_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn category_exists_and_enabled(
        &self,
        category_id: i64,
    ) -> Result<bool, sqlx::Error> {
        let exists = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM guild_categories
                WHERE id = $1
                  AND is_enabled = TRUE
            ) AS "exists!"
            "#,
            category_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(exists)
    }

    pub async fn list_guild_tags(&self, guild_id: i64) -> Result<Vec<String>, sqlx::Error> {
        let tags = sqlx::query_scalar::<_, String>(
            r#"
            SELECT tag
            FROM guild_tags
            WHERE guild_id = $1
            ORDER BY tag ASC
            "#,
        )
        .bind(guild_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(tags)
    }

    pub async fn insert_guild_tag(&self, guild_id: i64, tag: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_tags (guild_id, tag, created_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (guild_id, tag) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .bind(tag)
        .execute(&self.pool)
        .await?;

        self.refresh_guild_search_doc(guild_id).await?;

        Ok(())
    }

    pub async fn update_guild_tag(
        &self,
        guild_id: i64,
        old_tag: &str,
        new_tag: &str,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE guild_tags
            SET tag = $3
            WHERE guild_id = $1 AND tag = $2
            "#,
        )
        .bind(guild_id)
        .bind(old_tag)
        .bind(new_tag)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.refresh_guild_search_doc(guild_id).await?;
        }

        Ok(result.rows_affected())
    }

    pub async fn delete_guild_tag(&self, guild_id: i64, tag: &str) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM guild_tags
            WHERE guild_id = $1 AND tag = $2
            "#,
        )
        .bind(guild_id)
        .bind(tag)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.refresh_guild_search_doc(guild_id).await?;
        }

        Ok(result.rows_affected())
    }

    pub async fn list_guild_hot_topics(&self, guild_id: i64) -> Result<Vec<String>, sqlx::Error> {
        let topics = sqlx::query_scalar::<_, String>(
            r#"
            SELECT topic
            FROM guild_hot_topics
            WHERE guild_id = $1
            ORDER BY topic ASC
            "#,
        )
        .bind(guild_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(topics)
    }

    pub async fn insert_guild_hot_topic(
        &self,
        guild_id: i64,
        topic: &str,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_hot_topics (guild_id, topic, created_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (guild_id, topic) DO NOTHING
            "#,
        )
        .bind(guild_id)
        .bind(topic)
        .execute(&self.pool)
        .await?;

        self.refresh_guild_search_doc(guild_id).await?;

        Ok(())
    }

    pub async fn update_guild_hot_topic(
        &self,
        guild_id: i64,
        old_topic: &str,
        new_topic: &str,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE guild_hot_topics
            SET topic = $3
            WHERE guild_id = $1 AND topic = $2
            "#,
        )
        .bind(guild_id)
        .bind(old_topic)
        .bind(new_topic)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.refresh_guild_search_doc(guild_id).await?;
        }

        Ok(result.rows_affected())
    }

    pub async fn delete_guild_hot_topic(
        &self,
        guild_id: i64,
        topic: &str,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM guild_hot_topics
            WHERE guild_id = $1 AND topic = $2
            "#,
        )
        .bind(guild_id)
        .bind(topic)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            self.refresh_guild_search_doc(guild_id).await?;
        }

        Ok(result.rows_affected())
    }

    async fn refresh_guild_search_doc(&self, guild_id: i64) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO guild_search_docs (
                guild_id,
                name_text,
                description_text,
                tags_text,
                hot_topics_text,
                founder_name_text,
                updated_at
            )
            SELECT
                g.id,
                g.name,
                COALESCE(g.description, ''),
                COALESCE(
                    (
                        SELECT STRING_AGG(gt.tag, ' ' ORDER BY gt.tag)
                        FROM guild_tags gt
                        WHERE gt.guild_id = g.id
                    ),
                    ''
                ),
                COALESCE(
                    (
                        SELECT STRING_AGG(ght.topic, ' ' ORDER BY ght.topic)
                        FROM guild_hot_topics ght
                        WHERE ght.guild_id = g.id
                    ),
                    ''
                ),
                COALESCE(u.display_name, ''),
                NOW()
            FROM guilds g
            INNER JOIN users u ON u.id = g.owner_user_id
            WHERE g.id = $1
            ON CONFLICT (guild_id) DO UPDATE
            SET name_text = EXCLUDED.name_text,
                description_text = EXCLUDED.description_text,
                tags_text = EXCLUDED.tags_text,
                hot_topics_text = EXCLUDED.hot_topics_text,
                founder_name_text = EXCLUDED.founder_name_text,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(guild_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

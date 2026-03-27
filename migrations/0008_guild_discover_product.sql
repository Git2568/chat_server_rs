-- File: migrations/0008_guild_discover_product.sql
-- Summary: Upgrade guild-related schema for product-level discover support.

ALTER TABLE guilds
    ADD COLUMN IF NOT EXISTS description TEXT,
    ADD COLUMN IF NOT EXISTS banner_url TEXT,
    ADD COLUMN IF NOT EXISTS is_discoverable BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS discover_status SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS discover_weight INT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS join_mode SMALLINT NOT NULL DEFAULT 1,
    ADD COLUMN IF NOT EXISTS last_active_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

UPDATE guilds
SET last_active_at = COALESCE(last_active_at, created_at),
    updated_at = COALESCE(updated_at, created_at);

ALTER TABLE guild_search_docs
    ADD COLUMN IF NOT EXISTS name_text TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS description_text TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS tags_text TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS founder_name_text TEXT NOT NULL DEFAULT '';

UPDATE guild_search_docs docs
SET name_text = g.name,
    description_text = COALESCE(g.description, ''),
    founder_name_text = COALESCE(u.display_name, '')
FROM guilds g
JOIN users u ON u.id = g.owner_user_id
WHERE docs.guild_id = g.id
  AND (
        docs.name_text = ''
        OR docs.description_text = ''
        OR docs.founder_name_text = ''
      );

CREATE TABLE IF NOT EXISTS guild_stats (
    guild_id               BIGINT PRIMARY KEY REFERENCES guilds(id) ON DELETE CASCADE,
    member_count           BIGINT NOT NULL DEFAULT 0,
    active_user_count_7d   BIGINT NOT NULL DEFAULT 0,
    message_count_7d       BIGINT NOT NULL DEFAULT 0,
    join_count_7d          BIGINT NOT NULL DEFAULT 0,
    discover_score         BIGINT NOT NULL DEFAULT 0,
    updated_at             TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO guild_stats (guild_id, member_count, updated_at)
SELECT g.id,
       COUNT(gm.user_id)::BIGINT AS member_count,
       NOW()
FROM guilds g
LEFT JOIN guild_members gm ON gm.guild_id = g.id
GROUP BY g.id
ON CONFLICT (guild_id) DO NOTHING;

CREATE TABLE IF NOT EXISTS guild_categories (
    id           BIGINT PRIMARY KEY,
    slug         VARCHAR(64) NOT NULL UNIQUE,
    name         VARCHAR(64) NOT NULL,
    sort_order   INT NOT NULL DEFAULT 0,
    is_enabled   BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS guild_category_map (
    guild_id      BIGINT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    category_id   BIGINT NOT NULL REFERENCES guild_categories(id) ON DELETE CASCADE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (guild_id, category_id)
);

CREATE TABLE IF NOT EXISTS guild_discover_audit_logs (
    id                 BIGSERIAL PRIMARY KEY,
    guild_id           BIGINT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    operator_user_id   BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    action             VARCHAR(64) NOT NULL,
    old_value          JSONB,
    new_value          JSONB,
    reason             TEXT,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_guilds_discover_status_id
ON guilds (discover_status, id);

CREATE INDEX IF NOT EXISTS idx_guilds_is_discoverable_status_id
ON guilds (is_discoverable, discover_status, id);

CREATE INDEX IF NOT EXISTS idx_guilds_discover_weight_id
ON guilds (discover_weight DESC, id ASC);

CREATE INDEX IF NOT EXISTS idx_guilds_last_active_at_id
ON guilds (last_active_at DESC, id ASC);

CREATE INDEX IF NOT EXISTS idx_guild_stats_discover_score_id
ON guild_stats (discover_score DESC, guild_id ASC);

CREATE INDEX IF NOT EXISTS idx_guild_stats_member_count_id
ON guild_stats (member_count DESC, guild_id ASC);

CREATE INDEX IF NOT EXISTS idx_guild_stats_active_user_count_7d_id
ON guild_stats (active_user_count_7d DESC, guild_id ASC);

CREATE INDEX IF NOT EXISTS idx_guild_category_map_category_id_guild_id
ON guild_category_map (category_id, guild_id);

CREATE INDEX IF NOT EXISTS idx_guild_discover_audit_logs_guild_id_created_at
ON guild_discover_audit_logs (guild_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_guild_discover_audit_logs_operator_user_id_created_at
ON guild_discover_audit_logs (operator_user_id, created_at DESC);

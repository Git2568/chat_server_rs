CREATE TABLE IF NOT EXISTS guild_tags (
    guild_id     BIGINT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    tag          VARCHAR(64) NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (guild_id, tag)
);

CREATE TABLE IF NOT EXISTS guild_search_docs (
    guild_id          BIGINT PRIMARY KEY REFERENCES guilds(id) ON DELETE CASCADE,
    hot_topics_text   TEXT NOT NULL DEFAULT '',
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_guild_tags_tag ON guild_tags (tag);
CREATE INDEX IF NOT EXISTS idx_guild_search_docs_hot_topics_text ON guild_search_docs (guild_id);

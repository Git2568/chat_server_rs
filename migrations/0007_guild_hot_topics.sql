CREATE TABLE IF NOT EXISTS guild_hot_topics (
    guild_id     BIGINT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    topic        VARCHAR(100) NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (guild_id, topic)
);

CREATE INDEX IF NOT EXISTS idx_guild_hot_topics_topic ON guild_hot_topics (topic);

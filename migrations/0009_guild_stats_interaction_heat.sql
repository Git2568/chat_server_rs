-- File: migrations/0009_guild_stats_interaction_heat.sql
-- Summary: Add a display-oriented interaction heat field for guild discover cards.

ALTER TABLE guild_stats
    ADD COLUMN IF NOT EXISTS interaction_heat BIGINT NOT NULL DEFAULT 0;

UPDATE guild_stats
SET interaction_heat = GREATEST(
    interaction_heat,
    COALESCE(message_count_7d, 0) + COALESCE(active_user_count_7d, 0) * 10
);

CREATE INDEX IF NOT EXISTS idx_guild_stats_interaction_heat_id
ON guild_stats (interaction_heat DESC, guild_id ASC);

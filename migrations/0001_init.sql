-- File: migrations/0001_init.sql
-- Generated: 2026-03-12 11:19:15 +08:00
-- Author: Codex (assistant)
-- Summary: Create core chat tables based on sql-prepare.txt (users/guilds/channels/messages/sessions/read_cursors).
-- Comment: Base schema aligned to the design doc; can be evolved in later migrations.

-- 3.1 users
CREATE TABLE IF NOT EXISTS users (
    id              BIGINT PRIMARY KEY,
    username        VARCHAR(32) NOT NULL UNIQUE,
    display_name    VARCHAR(64) NOT NULL,
    avatar_url      TEXT,
    password_hash   TEXT NOT NULL,
    status          SMALLINT NOT NULL DEFAULT 1,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3.2 guilds + guild_members
CREATE TABLE IF NOT EXISTS guilds (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(100) NOT NULL,
    owner_user_id   BIGINT NOT NULL REFERENCES users(id),
    avatar_url      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS guild_members (
    guild_id        BIGINT NOT NULL REFERENCES guilds(id) ON DELETE CASCADE,
    user_id         BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    nickname        VARCHAR(64),
    role_bits       BIGINT NOT NULL DEFAULT 0,
    joined_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (guild_id, user_id)
);

-- 3.3 channels
CREATE TABLE IF NOT EXISTS channels (
    id              BIGINT PRIMARY KEY,
    guild_id        BIGINT REFERENCES guilds(id) ON DELETE CASCADE,
    name            VARCHAR(100) NOT NULL,
    channel_type    SMALLINT NOT NULL,
    topic           TEXT,
    position        INT NOT NULL DEFAULT 0,
    created_by      BIGINT NOT NULL REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3.4 channel_members (for DMs/private channels)
CREATE TABLE IF NOT EXISTS channel_members (
    channel_id       BIGINT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    user_id          BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    last_read_msg_id BIGINT,
    joined_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (channel_id, user_id)
);

-- 3.5 messages
CREATE TABLE IF NOT EXISTS messages (
    id                   BIGINT PRIMARY KEY,
    channel_id           BIGINT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    author_id            BIGINT NOT NULL REFERENCES users(id),
    client_msg_id        VARCHAR(64),
    content              TEXT NOT NULL,
    reply_to_message_id  BIGINT REFERENCES messages(id),
    seq_in_channel       BIGINT NOT NULL,
    status               SMALLINT NOT NULL DEFAULT 1,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    edited_at            TIMESTAMPTZ,
    deleted_at           TIMESTAMPTZ
);

-- 3.6 idempotency for client_msg_id
CREATE UNIQUE INDEX IF NOT EXISTS ux_messages_channel_client_msg_id
ON messages(channel_id, author_id, client_msg_id)
WHERE client_msg_id IS NOT NULL;

-- 3.7 gateway_events (for resume)
CREATE TABLE IF NOT EXISTS gateway_events (
    event_id         BIGSERIAL PRIMARY KEY,
    user_id          BIGINT NOT NULL,
    channel_id       BIGINT,
    event_type       VARCHAR(64) NOT NULL,
    payload          JSONB NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3.8 sessions
CREATE TABLE IF NOT EXISTS sessions (
    session_id       VARCHAR(128) PRIMARY KEY,
    user_id          BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    device_id        VARCHAR(128) NOT NULL,
    last_event_id    BIGINT NOT NULL DEFAULT 0,
    last_seen_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at       TIMESTAMPTZ NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3.9 read_cursors
CREATE TABLE IF NOT EXISTS read_cursors (
    user_id                BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    channel_id             BIGINT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    last_read_seq_in_channel BIGINT,
    updated_at             TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, channel_id)
);

-- 3.10 attachments
CREATE TABLE IF NOT EXISTS attachments (
    id               BIGINT PRIMARY KEY,
    message_id       BIGINT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    file_name        VARCHAR(255) NOT NULL,
    content_type     VARCHAR(128),
    file_size        BIGINT NOT NULL,
    storage_key      TEXT NOT NULL,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 10. event_outbox
CREATE TABLE IF NOT EXISTS event_outbox (
    seq             BIGINT PRIMARY KEY,
    user_id         BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    event_type      VARCHAR(64) NOT NULL,
    payload         JSONB NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_channels_name ON channels (name);
CREATE INDEX IF NOT EXISTS idx_channel_members_user ON channel_members (user_id);
CREATE INDEX IF NOT EXISTS idx_messages_channel_created_at ON messages (channel_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_messages_channel_id_id_desc ON messages (channel_id, id DESC);
CREATE INDEX IF NOT EXISTS idx_messages_channel_seq ON messages (channel_id, seq_in_channel DESC);
CREATE INDEX IF NOT EXISTS idx_messages_author_user_id ON messages (author_id);
CREATE INDEX IF NOT EXISTS idx_gateway_events_created_at ON gateway_events (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_gateway_events_channel_id_event_id ON gateway_events (channel_id, event_id ASC);
CREATE INDEX IF NOT EXISTS idx_gateway_events_user_id ON gateway_events (user_id);
CREATE INDEX IF NOT EXISTS idx_gateway_events_channel_id ON gateway_events (channel_id);
CREATE INDEX IF NOT EXISTS idx_attachments_message_id ON attachments (message_id);
CREATE INDEX IF NOT EXISTS idx_event_outbox_user_id ON event_outbox (user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions (user_id);
CREATE INDEX IF NOT EXISTS idx_read_cursors_channel_id ON read_cursors (channel_id);
CREATE INDEX IF NOT EXISTS idx_channel_members_user_id ON channel_members (user_id);
CREATE UNIQUE INDEX IF NOT EXISTS ux_attachments_storage_key ON attachments (storage_key);

-- File: migrations/0002_message_sequences_dedup.sql
-- Summary: Add channel_sequences and message_dedup for MVP send_message flow.

CREATE TABLE IF NOT EXISTS channel_sequences (
    channel_id     BIGINT PRIMARY KEY REFERENCES channels(id) ON DELETE CASCADE,
    next_seq       BIGINT NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS message_dedup (
    user_id        BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    client_msg_id  VARCHAR(64) NOT NULL,
    message_id     BIGINT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, client_msg_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS ux_messages_channel_seq
ON messages (channel_id, seq_in_channel);

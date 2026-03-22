-- Make read_cursors compatible with the seq-based read marker naming.
-- This migration must work for both:
-- 1. older schemas that still have last_read_message_id
-- 2. fresh schemas where 0001_init.sql already uses last_read_seq_in_channel

DO $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'read_cursors'
          AND column_name = 'last_read_message_id'
    ) AND NOT EXISTS (
        SELECT 1
        FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'read_cursors'
          AND column_name = 'last_read_seq_in_channel'
    ) THEN
        EXECUTE 'ALTER TABLE read_cursors RENAME COLUMN last_read_message_id TO last_read_seq_in_channel';
    END IF;
END $$;

COMMENT ON COLUMN read_cursors.last_read_seq_in_channel IS
    '用户在此频道中已读到的最大消息序号（单调递增）';

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'check_seq_positive'
    ) THEN
        EXECUTE '
            ALTER TABLE read_cursors
            ADD CONSTRAINT check_seq_positive
            CHECK (last_read_seq_in_channel > 0)
        ';
    END IF;
END $$;

//! File: crates/app/src/repo/channel_sequence_repo.rs
//! Summary: Channel sequence allocation (Postgres).
//! Comment: Allocates seq_in_channel in a transaction.

use sqlx::{PgPool, Postgres, Transaction};

#[derive(Clone)]
pub struct ChannelSequenceRepo {
    _pool: PgPool,
}

impl ChannelSequenceRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { _pool: pool }
    }

    pub async fn next_seq_tx(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        channel_id: i64,
    ) -> Result<i64, sqlx::Error> {
        let record = sqlx::query_scalar!(
            r#"
            INSERT INTO channel_sequences (channel_id, next_seq)
            VALUES ($1, 1)
            ON CONFLICT (channel_id)
            DO UPDATE SET next_seq = channel_sequences.next_seq + 1
            RETURNING next_seq
            "#,
            channel_id
        )
        .fetch_one(tx.as_mut())
        .await?;

        Ok(record)
    }
}

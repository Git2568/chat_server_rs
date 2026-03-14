//! File: crates/app/src/infra/snowflake.rs
//! Generated: 2026-03-12 11:19:15 +08:00
//! Author: Codex (assistant)
//! Summary: Snowflake-style ID generator.
//! Comment: Simple mutex-based implementation for MVP.

use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const EPOCH_MILLIS: i64 = 1_700_000_000_000; // 2023-11-14T22:13:20Z
const WORKER_ID_BITS: u8 = 10;
const SEQ_BITS: u8 = 12;
const MAX_WORKER_ID: i64 = (1 << WORKER_ID_BITS) - 1;
const MAX_SEQUENCE: i64 = (1 << SEQ_BITS) - 1;

#[derive(Debug)]
struct State {
    last_ts: i64,
    sequence: i64,
}

#[derive(Debug)]
pub struct SnowflakeGenerator {
    worker_id: i64,
    state: Mutex<State>,
}

impl SnowflakeGenerator {
    pub fn new(worker_id: i64) -> Self {
        let worker_id = worker_id.clamp(0, MAX_WORKER_ID);
        Self {
            worker_id,
            state: Mutex::new(State {
                last_ts: -1,
                sequence: 0,
            }),
        }
    }

    pub fn from_env() -> Self {
        let worker_id = std::env::var("WORKER_ID")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(1);
        Self::new(worker_id)
    }

    pub fn next_id(&self) -> i64 {
        loop {
            let now = current_millis();
            let mut state = self.state.lock().expect("snowflake lock");

            if now == state.last_ts {
                state.sequence = (state.sequence + 1) & MAX_SEQUENCE;
                if state.sequence == 0 {
                    drop(state);
                    continue;
                }
            } else {
                state.sequence = 0;
                state.last_ts = now;
            }

            let ts_part = (now - EPOCH_MILLIS) << (WORKER_ID_BITS + SEQ_BITS);
            let worker_part = self.worker_id << SEQ_BITS;
            let id = ts_part | worker_part | state.sequence;
            return id;
        }
    }
}

fn current_millis() -> i64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    now.as_millis() as i64
}

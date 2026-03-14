//! File: crates/app/src/service/read_service.rs
//! Generated: 2026-03-13 11:40:00 +08:00
//! Author: Codex (assistant)
//! Summary: Read cursor service.
//! Comment: Keep logic minimal; enforce monotonic updates in repo.

use crate::repo::read_state_repo::ReadStateRepo;

// ReadService 定义了一个结构体,它包含一个 ReadStateRepo 实例,用于处理与读游标相关的业务逻辑
#[derive(Clone)]
pub struct ReadService {
    read_state_repo: ReadStateRepo,
}

// ReadService 的方法实现块,定义了这个服务的具体操作,比如 mark_read（设定读游标）
impl ReadService {
    pub fn new(read_state_repo: ReadStateRepo) -> Self {
        Self { read_state_repo }
    }

    pub async fn mark_read(
        &self,
        user_id: u64,
        channel_id: u64,
        last_read_message_id: u64,
    ) -> Result<(), sqlx::Error> {
        self.read_state_repo
            .upsert_read_cursor(
                user_id as i64,
                channel_id as i64,
                last_read_message_id as i64,
            )
            .await
    }
}

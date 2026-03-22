# AGENTS.md

## 项目目标

本项目第一版（MVP）目标是实现一个 **Discord-like 文本聊天室系统**，采用：

- 服务端：Rust + Tokio + Axum + WebSocket + PostgreSQL
- 客户端：Qt + QWebSocket

第一版只聚焦以下能力：

- 用户鉴权与建立 WebSocket 长连接
- 文本消息发送与广播
- 频道历史消息拉取
- 已读游标同步
- 自动重连后重新拉取历史消息

第一版 **不实现**：

- resume / ack / 事件精确补发
- typing / presence
- attachments
- message edit / delete
- 分布式 gateway
- Kafka / NATS / 事件总线

## 当前进度（非MVP完成）

当前代码仍是“第一版刚开始”的状态，但已有局部落地：

- HTTP 入口已搭建；注册/登录已接入真实 DB（`sqlx` + `users` 表）
- guild/channel/channel_members/read/message 已接入真实 DB（仍未引入 WS 主链路）
- HTTP 已支持：guild 列表、频道列表/详情、频道成员加入/退出、消息发送/拉取、mark_read
- WebSocket 层（`crates/app/src/ws`）是 skeleton
- `protocol` 中已定义较多 op/event（含 resume/typing），但并未在业务层实现
- migrations 已有雏形（`0001_init.sql` + 后续增量迁移）

## AGENTS 文档关系

- `AGENTS.md`：第一版总体设计与约束
- `AGENTS-PHASE1.md`：实现细则与补充规则
- `AGENTS-PHASE2.md`：第二阶段设计与一致性约束（含协议演进 + 运维/部署/监控/安全）
- `AGENTS-current.md`：当前进度与短期计划

---

## 设计原则

### 1. 先做稳定 MVP，不提前引入二阶段复杂度

以下机制不进入第一版主路径：

- outbox / delivery_seq / replay / resume
- 分布式消息投递
- 复杂状态同步

### 2. 明确分层边界

- `ws/`：连接管理、包解析、投递
- `service/`：业务规则、权限校验、事务编排
- `repo/`：数据库访问，不含业务逻辑
- `protocol` crate：协议结构、op/event 定义
- `domain/`：领域模型
- `infra/`、`db/`：基础设施

禁止：

- gateway 直接写复杂业务逻辑
- repo 做权限判断
- service 直接操作 socket

### 3. 数据流清晰

推荐调用方向：`ws -> service -> repo`。服务层若需广播，返回 fanout 信息，由 ws/hub 投递。

---

## 服务端结构（现有 workspace）

```
crates/
├─ app/src/
│  ├─ http/
│  ├─ ws/
│  ├─ service/
│  ├─ repo/
│  ├─ domain/
│  ├─ db/
│  └─ infra/
├─ protocol/src/
└─ common/src/
```

---

## 协议要求

### Envelope 设计

当前协议分为两种 envelope：`ClientEnvelope<T>` 与 `ServerEnvelope<T>`，**不要合并**。保持语义清晰，避免 null-heavy 结构。

### 现有 op 定义（不代表已实现）

`ClientOp` 已包含 identify/heartbeat/send_message/fetch_history/mark_read，以及 resume/typing/join/leave 等预留项。

`ServerOp` 包含 hello/ready/response/event/error/heartbeat_ack 及 resumed 等预留项。

### MVP 实际支持

- request：`send_message` / `fetch_history` / `mark_read`
- server event：`message_created` / `read_updated`

### 第一版不实现（仅协议预留）

`resume/resumed/ack/typing/presence/message_updated/message_deleted` 仅保留结构，不进入业务实现。

---

## 数据库要求（目标，尚未完整落地）

- 所有业务主键统一使用 `bigint` + Snowflake 风格 ID
- 核心表：`users / guilds / guild_members / channels / channel_members / messages / read_cursors / sessions / channel_sequences / message_dedup`
- `messages` 必须保证 `(channel_id, seq_in_channel)` 唯一
- `channel_sequences` 用于 O(1) 分配 `seq_in_channel`
- `message_dedup` 用于 `(user_id, client_msg_id)` 幂等
- `read_cursors` 必须单调递增，不允许回退

---

## MessageService 目标流程

`send_message` 目标流程：

1. 参数校验
2. 频道访问权限校验
3. 幂等检查（message_dedup）
4. 事务写入 messages + message_dedup
5. 返回 response + fanout

第一版不保证“广播必达”，客户端重连后通过 `fetch_history` 补齐。

---

## 历史消息与已读

- `fetch_history`：按 `seq_in_channel desc` 查询，返回前反转为升序
- `mark_read`：更新 `read_cursors` 时使用单调更新策略（如 `greatest(old, new)`）

---

## 连接状态机与心跳（目标要求）

- 状态至少包含：`Disconnected`/`Connecting`/`WaitingHello`/`Identifying`/`Ready`/`Closing`/`Closed`
- 心跳：server `hello` 下发 interval，client 定期 `heartbeat`，server 回 `heartbeat_ack`

---

## Snowflake ID 生成

- 64 位整数，全局唯一、趋势递增
- 41-bit timestamp + 10-bit worker_id + 12-bit sequence
- 线程安全，时钟回拨保守处理

---

## 代码风格

- Rust：优先清晰 struct/enum，避免大量 `serde_json::Value`
- SQL：明确索引与事务边界，不写隐式依赖顺序的 SQL
- 命名：`seq_in_channel`、`client_msg_id`、`last_read_seq_in_channel` 等关键术语保持一致

---

## 二阶段禁入项（未明确进入 Phase2 前）

- ack / replay / outbox / delivery_seq
- presence/typing 持久化
- 分布式 fanout
- Kafka/NATS/Redis Stream 作为主链路

恢复策略只允许：重连、重新 identify、重新 fetch_history、客户端幂等去重。

---

## 推荐推进顺序（结合当前进度）

1. 夯实 `protocol` 与 examples/json 测试
2. 引入 sqlx + 真实 repo（替换 mock）
3. 完成 `MessageService` 业务流程
4. 实现 `ws` 连接与 hub
5. 打通 identify/send_message/fetch_history/mark_read

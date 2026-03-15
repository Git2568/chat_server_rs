# AGENTS-FIX1.md

## Repository / 数据库访问规范（目标，尚未完全落地）

### SQL 框架

目标统一使用：

```
sqlx
```

原则：

- 使用 `sqlx::query!` 或 `query_as!`
- 不允许拼接 SQL 字符串
- SQL 必须可编译期检查

`crates/app/src/repo` 已接入模块化 DB，后续在以上规范内完善覆盖率。

---

## Repository 层职责

Repository 只负责：

- SQL 查询
- Row → Model 映射
- 数据库事务

禁止：

- 权限判断
- websocket 操作
- JSON 协议逻辑
- 业务流程控制

---

# 数据库 Migration 规范

统一使用：

```
sqlx migrate
```

目录：

```
migrations/
```

规则：

- 每个 migration 只做一个逻辑变更
- 不允许修改历史 migration
- 必须保证 migration 幂等

---

# AppState 设计规范（按当前代码为准）

当前实现：`AppState` 仅持有 service（见 `crates/app/src/app_state.rs`）。

后续引入 DB 时再扩展为：

- `PgPool`
- `SnowflakeGenerator`
- 各类 Repo
- `GatewayHubHandle`

原则：

- 不要在 service 内 new repo
- 依赖统一从 `AppState` 注入

---

# Gateway Router 规范（待实现）

实现位置：`crates/app/src/ws`。

Gateway Router 只负责：

- Packet 解析
- 分发到对应 handler

推荐结构：

```
ws/
  router.rs
  handlers/
      identify.rs
      send_message.rs
      fetch_history.rs
      mark_read.rs
```

---

# 错误处理规范（目标）

统一使用 `thiserror`。Gateway 必须转换为 error packet：

```json
{
  "op": "error",
  "code": "CHANNEL_NOT_FOUND",
  "message": "channel not found"
}
```

---

# 日志规范（目标）

计划统一使用：

```
tracing
```

日志建议包含：`user_id / channel_id / message_id / req_id`。

---

# 并发规范（目标约束）

以下资源必须遵守单写原则：

- Connection 状态（Connection Actor）
- 在线连接表（Gateway Hub）
- 消息顺序（MessageService + DB）
- 已读游标（ReadService）

禁止：

- 多线程同时修改连接状态
- Service 直接修改 Gateway Hub 内部结构

---

# 单元测试规范（当前仅部分覆盖）

目前已有 protocol 示例测试（`tests/`）。后续至少覆盖：

- MessageService
- SnowflakeGenerator
- Permission check
- Channel sequence allocation

---

# 性能目标（第一版目标）

```
单节点
10k WebSocket
1k msg/sec
```

要求：

- 不扫描大表
- seq 分配 O(1)
- 只对在线用户广播

---

# PR 评审必须检查

- 是否违反分层
- 是否破坏幂等
- 是否影响 seq_in_channel
- 是否直接操作 socket
- 是否引入二阶段机制

---

# AI Agent 代码生成约束

- 不修改核心表结构
- 不引入 Kafka / MQ
- 不改变协议 envelope（保持 Client/Server 分离）
- gateway 不写业务逻辑
- MessageService 事务流程不可简化

---

# 二阶段特性开关（未实现）

```
resume
event_outbox
delivery_seq
presence
typing
```

如需引入，必须显式 feature flag 控制。

---

# Phase 1 (MVP) 设计要点

## 1 MVP 范围

- 用户鉴权与 WebSocket 长连接
- 文本消息发送 / 广播 / 历史拉取
- 已读游标同步
- 断线后重连 + fetch_history

## 2 不实现（仅预留）

- resume / ack / replay / outbox / delivery_seq
- presence / typing
- attachments
- message edit / delete
- 多节点 fanout

## 3 MVP 协议实际支持

- request：send_message / fetch_history / mark_read
- event：message_created / read_updated
- Client/Server envelope 不合并

## 4 MessageService 流程

1. 参数校验
2. 频道访问权限
3. message_dedup 幂等检查
4. 事务写入 messages + message_dedup
5. 返回 response + fanout 信息

## 5 历史/已读策略

- fetch_history：`seq_in_channel desc` 查询，返回前反转升序
- mark_read：`greatest(old, new)`，单调递增

## 6 心跳与状态机

- Disconnected / Connecting / WaitingHello / Identifying / Ready / Closing / Closed
- hello 下发 interval，client heartbeat，server heartbeat_ack

## 7 Snowflake ID

- 64-bit，41-bit timestamp + 10-bit worker_id + 12-bit sequence
- 线程安全，回拨保守处理


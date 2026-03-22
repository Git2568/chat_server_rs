# AGENTS-current.md

## 当前进度概览

### 已接入真实 DB 的能力

- 认证：注册 / 登录（JWT）
- guild：按成员关系查询，支持创建 / 删除
- channel：按 guild 或用户可访问关系查询
- channel_members：加入 / 退出（当前仅允许本人）
- messages：发送 / 拉取
  - 已包含 `client_msg_id` 幂等
  - 已包含 `seq_in_channel` 分配
  - 已包含 `reply_to_message_id` 同频道校验
- read_cursors：`mark_read`（含成员校验）
- users：支持读取和更新“自己的资料”
  - `GET /api/me`
  - `GET /api/users/me`
  - `PATCH /api/me`

### HTTP 当前已支持

- `POST /api/register`
- `POST /api/login`
- `GET /api/me`
- `GET /api/users/me`
- `PATCH /api/me`
- `GET /api/guilds`
- `POST /api/guilds`
- `DELETE /api/guilds/:id`
- `GET /api/guilds/:id/channels?channel_type=`
- `GET /api/channels`
- `GET /api/channels/:id`
- `POST /api/channels/:id/members`
- `POST /api/channels/:id/members/leave`
- `GET /api/channels/:id/messages?before_seq=&limit=`
- `POST /api/channels/:id/messages`
- `POST /api/channels/:id/read`
- `POST /api/guilds/:id/channels`（计划中，当前未实现）

### 协议 / protocol 当前状态

- 已完成一轮“聊天 MVP 导向”的协议整理
- 明确了 MVP 主链路实际支持的 op：
  - client：`identify` / `heartbeat` / `send_message` / `fetch_history` / `mark_read`
  - server：`hello` / `ready` / `heartbeat_ack` / `message_created` / `history_chunk` / `read_updated` / `error`
- 预留但暂不进入 MVP 主链路的 op / event 仍保留结构：
  - `resume` / `resumed`
  - `presence_updated`
  - `user_typing`
  - `join_channel` / `leave_channel`
- 协议共享模型已对齐聊天核心术语：
  - `MessageView` 使用 `seq_in_channel`
  - `SendMessageReq` 包含 `client_msg_id` / `reply_to_message_id`
  - `ChannelView` 增加 `guild_id`
  - 协议中的 ID 统一为数值型（`u64` / `UserId`）
- JSON 示例已重新生成
- 协议示例测试已通过

### 错误码与校验

- HTTP / WS 共用 `ErrorCode`
- `client_msg_id` 已强制必填，并增加格式 / 长度校验
- `reply_to_message_id` 已增加“同频道”校验
- `PATCH /api/me` 已增加输入校验：
  - `display_name`：去首尾空白、非空、长度限制、拒绝控制字符
  - `avatar_url`：去首尾空白、长度限制、仅允许 `http/https`、拒绝控制字符
- 用户资料更新使用参数化 SQL，避免注入风险

### 测试与工程状态

- 协议示例测试已通过：`protocol_examples_match_expected_fields`
- `cargo check` 当前通过
- WebSocket 仍为 skeleton，尚未打通业务主链路
- Phase2 / V2 结构仍仅保留协议形状，未进入业务实现
- migrations 已包含 `0001_init.sql` 与后续增量迁移
- 二进制名称为 `chat-server-rs`

## 当前判断

项目应停止扩散到用户状态、presence、调试开关、他人资料查看等支线，集中推进 Chat 核心闭环。

当前最重要的未完成部分不是 HTTP 边角，而是：

1. `MessageService` 与 `protocol::MessageView` 的最终对齐
2. WebSocket 主链路打通
3. 以 `identify / send_message / fetch_history / mark_read` 为核心的端到端闭环
4. guild 内新增频道能力（当前未实现）
5. guild 管理员及以上的频道管理权限模型（当前未实现）

## 短期计划（下一阶段）

### 1. 打实 Chat 核心服务层

- 对齐 `MessageService` 的输入 / 输出到当前 `protocol` 结构
- 明确 `send_message` 返回结构与 fanout 结构
- 统一 `fetch_history` 的分页语义与 `before_seq` / `limit`
- 明确 `mark_read` 的协议语义统一使用 `last_read_seq_in_channel`

### 2. 打通 WS MVP 主链路

- server -> client：`hello`
- client -> server：`identify`
- client -> server：`heartbeat`
- client -> server：`send_message`
- client -> server：`fetch_history`
- client -> server：`mark_read`
- server -> client：`ready`
- server -> client：`heartbeat_ack`
- server -> client：`message_created`
- server -> client：`history_chunk`
- server -> client：`read_updated`

### 3. 补齐围绕 Chat 的测试

- `MessageService` 单测
- `fetch_history` / `mark_read` 语义测试
- WS identify / send_message / fetch_history / mark_read 路径测试
- 协议 JSON 示例继续作为回归基线

### 4. 后续功能（先记计划，不进入当前实现）

- 增加 `POST /api/guilds/:id/channels`，支持在 guild 下创建频道
- 频道创建先只覆盖文本频道主链路，避免提前扩散到附件/公告流
- 频道创建权限目标为 guild owner / 管理员及以上，不对普通成员开放
- 在引入权限模型前，不先落地“任何成员都能建频道”的临时接口
- 上述能力进入实现时，再同步更新 `chat_common/docs/http.md` 与相关公共枚举/文档

## 暂不推进的内容

以下内容目前都不要进入主路径：

- `resume / resumed / ack / replay`
- `presence / typing` 真实业务实现
- “查看他人资料”接口
- 开发者调试开关 / settings 分层
- 用户状态系统（在线 / 忙碌 / 离开 / 离线 / ban）
- guild 频道创建与频道管理权限模型（先记计划，暂不进入当前实现）
- 附件、编辑、删除、分布式 fanout

# AGENTS-current.md

## 当前进度概览

- 已接入真实 DB 的能力
  - 认证：注册/登录（JWT）
  - guild：按成员关系查询
  - channel：按 guild 或用户可访问查询
  - channel_members：加入/退出（仅允许本人）
  - messages：发送/拉取（含 `client_msg_id` 幂等、`seq_in_channel` 分配）
  - read_cursors：mark_read（含成员校验）
- HTTP 已支持
  - `POST /api/register`
  - `POST /api/login`
  - `GET /api/guilds`
  - `GET /api/guilds/:id/channels?channel_type=`
  - `GET /api/channels`
  - `GET /api/channels/:id`
  - `POST /api/channels/:id/members`
  - `POST /api/channels/:id/members/leave`
  - `GET /api/channels/:id/messages?before_seq=&limit=`
  - `POST /api/channels/:id/messages`
  - `POST /api/channels/:id/read`
- HTTP 错误码已统一，与 WS 协议共用 `ErrorCode`
- `client_msg_id` 已强制必填，并增加格式和长度校验
- `reply_to_message_id` 已增加“同频道”校验
- 新增 `docs/ERROR_CODES.md`
- 测试已使用仓库级 schema 隔离（每次测试创建独立 schema）
- WebSocket 仍为 skeleton
- 协议 V2/Phase2 仅保留结构，未进入业务实现
- migrations 已含 `0001_init.sql` 与增量迁移（注意避免修改已应用迁移）
- 二进制名称为 `chat-server-rs`，Windows 图标自动嵌入

## 短期计划（1-2 周）

1. 补齐 WS 主链路
   - identify / hello / heartbeat / ready
   - send_message / fetch_history / mark_read
2. 抽取统一日志字段
   - HTTP 与 WS 保持一致（req_id/user_id/channel_id/message_id）
3. 补充测试
   - MessageService / ReadService / ChannelService 单测
   - WS 路径测试覆盖 identify/send_message/fetch_history/mark_read

## HTTP 接口任务

1. 读游标语义对齐 seq_in_channel

- 设计要求是 last_read_seq（单调递增），但现在 HTTP/Service/Repo/DB 用的是 last_read_message_id。
- 将设计中的 last_read_seq 改为 last_read_message_id 即可，因为代码中大多数都是 last_read_message_id 来实现的。

2. send_message 的幂等规则落地一致

- 已完成：client_msg_id 必填、格式/长度校验、错误码统一，测试覆盖去重。

3. reply_to_message_id 的合法性校验

- 已完成：Service 层校验 reply_to 属于同一 channel_id，否则返回 REPLY_TO_NOT_FOUND。

4. 统一 HTTP 错误码与响应结构

- 已完成：HTTP/WS 共用 `ErrorCode`，HTTP 统一错误响应结构。

5. 请求参数与数据边界校验

- 建议补齐：用户名/密码长度、content 长度、limit 上限、channel_type 合法值、before_seq 下界。
- 对齐设计目标，减少“隐藏 500”。

6. HTTP 测试覆盖补齐

- 已完成：频道加入/退出、client_msg_id 校验+去重、reply_to 同频道、mark_read 单调性、smoke。
- 新增测试文件：tests/http_client_msg_id.rs、tests/http_channel_membership.rs、tests/http_reply_to.rs、tests/http_mark_read.rs

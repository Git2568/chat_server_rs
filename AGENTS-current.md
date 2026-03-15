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
- WebSocket 仍为 skeleton
- 协议 V2/Phase2 仅保留结构，未进入业务实现
- migrations 已含 `0001_init.sql` 与增量迁移（注意避免修改已应用迁移）

## 短期计划（1-2 周）

1. 补齐 WS 主链路
   - identify / hello / heartbeat / ready
   - send_message / fetch_history / mark_read
2. 抽取统一错误码映射与日志字段
   - HTTP 与 WS 保持一致
3. 补充测试
   - MessageService / ReadService / ChannelService 单测
   - HTTP 集成测试覆盖新增接口

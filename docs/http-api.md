**HTTP API (MVP)**

Base URL: `http://{host}:{port}`

All protected endpoints require header:
- `Authorization: Bearer <token>`

---

**Auth**

`POST /api/register`
- Body:
  - `username` (string) 用户名
  - `password` (string) 密码
  - `display_name` (string) 显示名
- Response:
  - `token` (string) JWT
  - `user_id` (number)

`POST /api/login`
- Body:
  - `username` (string)
  - `password` (string)
- Response:
  - `token` (string) JWT
  - `user_id` (number)

---

**Guilds**

`GET /api/guilds`
- Auth required
- Response: `[{ id, name }]`

`GET /api/guilds/:id/channels`
- Auth required
- Query:
  - `channel_type` (number, optional) 频道类型过滤
- Response: `[{ id, guild_id, channel_type, name }]`

---

**Channels**

`GET /api/channels`
- Auth required
- 说明: 返回当前用户可访问的所有频道（guild 成员频道 + 私密/DM 频道）
- Response: `[{ id, guild_id, channel_type, name }]`

`GET /api/channels/:id`
- Auth required
- Response: `{ id, guild_id, channel_type, name }`

`POST /api/channels/:id/members`
- Auth required
- Body:
  - `user_id` (number) 目前仅允许自己加入
- Response: `204 No Content`

`POST /api/channels/:id/members/leave`
- Auth required
- Body:
  - `user_id` (number) 目前仅允许自己退出
- Response: `204 No Content`

`POST /api/channels/:id/read`
- Auth required
- Body:
  - `last_read_message_id` (number) 最后已读消息 ID
- Response: `204 No Content`

---

**Messages**

`GET /api/channels/:id/messages`
- Auth required
- Query:
  - `before_seq` (number, optional) 小于该序号的历史
  - `limit` (number, optional, default 50, max 100)
- Response: `[{ id, channel_id, author_id, content, seq_in_channel }]`
- 说明: 返回已按 `seq_in_channel` 升序排列

`POST /api/channels/:id/messages`
- Auth required
- Body:
  - `content` (string) 消息内容
  - `client_msg_id` (string, optional) 客户端幂等 ID
  - `reply_to_message_id` (number, optional) 回复目标消息
- Response: `{ id, channel_id, author_id, content, seq_in_channel }`

---

**Errors**

统一 JSON 格式（部分接口）:
- `code` (string)
- `message` (string)

常见:
- `FORBIDDEN`
- `CHANNEL_NOT_FOUND`
- `UNDEFINED_TABLE`
- `UNDEFINED_COLUMN`
- `INTERNAL_ERROR`

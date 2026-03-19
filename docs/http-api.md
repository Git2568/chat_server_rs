**HTTP API (MVP)**

Base URL: `http://{host}:{port}`

All protected endpoints require header:
- `Authorization: Bearer <token>`

---

**Auth**

`POST /api/register`
- Body:
  - `username` (string)
  - `password` (string)
  - `display_name` (string)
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

`POST /api/guilds`

- Auth required
- Body:
  - `name` (string, required, trimmed, length 1..100)
- Response:
  - `201 Created`
  - `{ id, name }`
- Error:
  - `400 INVALID_PARAMS` (`invalid guild name`)

`DELETE /api/guilds/:id`
- Auth required
- Response:
  - `204 No Content`
- Permission:
  - Guild owner can delete
  - Super admin can delete (configured by env `SUPER_ADMIN_USER_IDS`, comma-separated user IDs)
- Error:
  - `403 FORBIDDEN`
  - `404 CHANNEL_NOT_FOUND` (`guild not found`)

`GET /api/guilds/:id/channels`

只查某一个 guild 下的频道，可用 channel_type 过滤。你必须是这个 guild 的成员

- Auth required
- Query:
  - `channel_type` (number, optional)
- Response: `[{ id, guild_id, channel_type, name }]`

---

**Channels**

`GET /api/channels`

查当前用户可访问的全部频道集合，跨多个 guild（以及私聊/DM 频道，如果有）。不限定某个 guild

- Auth required
- Notes: returns channels accessible by current user (guild member channels + private/DM channels)
- Response: `[{ id, guild_id, channel_type, name }]`

`GET /api/channels/:id`

查单个频道详情

- Auth required
- Response: `{ id, guild_id, channel_type, name }`

`POST /api/channels/:id/members`

查询频道中所有成员

- Auth required
- Body:
  - `user_id` (number, currently only self-join is allowed)
- Response: `204 No Content`

`POST /api/channels/:id/members/leave`
- Auth required
- Body:
  - `user_id` (number, currently only self-leave is allowed)
- Response: `204 No Content`

`POST /api/channels/:id/read`
- Auth required
- Body:
  - `last_read_message_id` (number)
- Response: `204 No Content`

---

**Messages**

`GET /api/channels/:id/messages`
- Auth required
- Query:
  - `before_seq` (number, optional)
  - `limit` (number, optional, default 50, max 100)
- Response: `[{ id, channel_id, author_id, content, seq_in_channel }]`
- Notes: returned in ascending order by `seq_in_channel`

`POST /api/channels/:id/messages`
- Auth required
- Body:
  - `content` (string)
  - `client_msg_id` (string, optional)
  - `reply_to_message_id` (number, optional)
- Response: `{ id, channel_id, author_id, content, seq_in_channel }`

---

**Errors**

Uniform JSON shape (on error responses):
- `code` (string)
- `message` (string)

Common codes:
- `INVALID_PARAMS`
- `UNAUTHORIZED`
- `FORBIDDEN`
- `CHANNEL_NOT_FOUND`
- `UNDEFINED_TABLE`
- `UNDEFINED_COLUMN`
- `INTERNAL_ERROR`

**HTTP API (Current MVP)**

Base URL: `http://{host}:{port}`

All protected endpoints require:

- `Authorization: Bearer <token>`

All JSON errors use the same shape:

```json
{ "code": "FORBIDDEN", "message": "permission denied" }
```

Current implementation is HTTP-first. WebSocket is still skeleton and is not part of this document.

---

**Conventions**

- IDs are numeric (`u64` in API payloads).
- Protected endpoints require a valid JWT bearer token.
- Guild channels are authorized by `guild_members`.
- Independent channels (`guild_id = null`) are authorized by `channel_members`.
- Guild channel membership is managed by guild membership.
  Guild channels do not support join/leave channel operations.
- Message history is returned in ascending `seq_in_channel` order.

Channel type values:

- `1` = `GuildText`
- `2` = `Dm`
- `3` = `GroupDm`
- `4` = `Announcement`

---

**Health**

`GET /healthz`

- Auth required: no
- Response:

```json
{ "status": "ok" }
```

---

**Auth**

`POST /api/register`

- Auth required: no
- Body:
  - `username` (string, required)
  - `password` (string, required)
  - `display_name` (string, required)
- Success:
  - `200 OK`

```json
{
  "token": "jwt",
  "user_id": 123
}
```

- Errors:
  - `409 USER_EXISTS`
  - `400 INVALID_CREDENTIALS`
  - `500 INTERNAL_ERROR`

Notes:

- Current implementation does not expose detailed per-field validation errors for register.
- On success, registration also returns a JWT.
- New accounts are created with `account_status = 1` (`active`) by default.

`POST /api/login`

- Auth required: no
- Body:
  - `username` (string, required)
  - `password` (string, required)
- Success:
  - `200 OK`

```json
{
  "token": "jwt",
  "user_id": 123
}
```

- Errors:
  - `403 FORBIDDEN` (`account is not active`)
  - `401 INVALID_CREDENTIALS`
  - `500 INTERNAL_ERROR`

Auth failures on protected endpoints:

- Missing `Authorization` header:
  - `401 UNAUTHORIZED`
- Invalid bearer format:
  - `401 UNAUTHORIZED`
- Invalid / expired token:
  - `401 UNAUTHORIZED`
- Account exists but is not active:
  - `403 FORBIDDEN`

---

**Current User**

`GET /api/me`

- Auth required: yes
- Success:
  - `200 OK`

```json
{
  "id": 123,
  "username": "alice",
  "display_name": "Alice",
  "avatar_url": "https://example.com/a.png",
  "account_status": 1,
  "presence_status": 0
}
```

- Errors:
  - `404 USER_NOT_FOUND`
  - `500 INTERNAL_ERROR`

`GET /api/users/me`

- Same behavior and response shape as `GET /api/me`

`PATCH /api/me`

- Auth required: yes
- Body:
  - `display_name` (string, optional)
  - `avatar_url` (string, optional)
- Success:
  - `200 OK`
  - Returns the updated profile with the same shape as `GET /api/me`

Status field semantics:

- `account_status`
  - source data is `users.status`
  - external value is produced by a server-side enum mapping, not raw DB passthrough
  - mapping:
    - `1 = active`
    - `2 = disabled`
    - `3 = unverified`
    - `4 = deleted`
  - unknown DB values currently fall back to `2` (`disabled`)
  - only `1` (`active`) is allowed to login and access protected endpoints
- `presence_status`
  - returned as numeric enum
  - mapping:
    - `0 = unknown`
    - `1 = online`
    - `2 = offline`
    - `3 = idle`
    - `4 = dnd`
  - current implementation always returns `0`
  - presence storage is reserved for Redis, but Redis is not connected in the current MVP

Validation rules:

- `display_name`
  - trimmed before validation
  - must not be empty after trimming
  - max length `64`
  - control characters rejected
- `avatar_url`
  - trimmed before validation
  - must not be empty after trimming
  - max length `2048`
  - must start with `http://` or `https://`
  - control characters rejected
- At least one updatable field must be provided

Errors:

- `400 INVALID_PARAMS` (`invalid display_name`)
- `400 INVALID_PARAMS` (`invalid avatar_url`)
- `400 INVALID_PARAMS` (`no updatable fields provided`)
- `404 USER_NOT_FOUND`
- `500 INTERNAL_ERROR`

---

**Guilds**

`GET /api/guilds`

- Auth required: yes
- Returns guilds where the current user is a `guild_members` member
- Success:
  - `200 OK`

```json
[
  { "id": 1, "name": "example" }
]
```

`GET /api/discover/guilds/search?q=<keyword>&limit=<u32>&cursor=<cursor>`

- Auth required: yes
- Meaning:
  - searches discoverable guilds by fuzzy keyword
  - current search fields include guild name, guild tag, hot topics text, guild id, founder name
- Query:
  - `q` (string, required)
  - `limit` (number, optional, default `20`, max `50`)
- Success:
  - `200 OK`

```json
{
  "items": [
    {
      "id": 1,
      "name": "Rustaceans",
      "founder_name": "Rust Founder",
      "tags": ["rust", "systems"],
      "hot_topics": ["tokio", "axum"],
      "matched_fields": ["name", "tag"],
      "score": 130
    }
  ],
  "next_cursor": "130:1"
}
```

Search behavior:

- empty or whitespace-only `q` returns an empty array
- exact guild id match has the highest priority
- then guild name prefix and fuzzy matches
- then tag / founder name / hot topics matches
- current implementation searches all guilds
- pagination uses an opaque `score:id` cursor returned as `next_cursor`

`GET /api/guilds/:id/tags`

- Auth required: yes
- Success:
  - `200 OK`

```json
{ "items": ["rust", "systems"] }
```

`POST /api/guilds/:id/tags`

- Auth required: yes
- Body:
  - `tag` (string, required)
- Success:
  - `201 Created`

`PATCH /api/guilds/:id/tags`

- Auth required: yes
- Body:
  - `old_tag` (string, required)
  - `new_tag` (string, required)
- Success:
  - `204 No Content`

`DELETE /api/guilds/:id/tags`

- Auth required: yes
- Body:
  - `tag` (string, required)
- Success:
  - `204 No Content`

Tag behavior:

- current implementation allows guild owner or super admin to modify tags
- read is available to any authenticated user
- tag is trimmed before validation
- tag length must be `1..64`

`GET /api/guilds/:id/hot-topics`

- Auth required: yes
- Success:
  - `200 OK`

```json
{ "items": ["tokio", "axum"] }
```

`POST /api/guilds/:id/hot-topics`

- Auth required: yes
- Body:
  - `topic` (string, required)
- Success:
  - `201 Created`

`PATCH /api/guilds/:id/hot-topics`

- Auth required: yes
- Body:
  - `old_topic` (string, required)
  - `new_topic` (string, required)
- Success:
  - `204 No Content`

`DELETE /api/guilds/:id/hot-topics`

- Auth required: yes
- Body:
  - `topic` (string, required)
- Success:
  - `204 No Content`

Hot topics behavior:

- current implementation allows guild owner or super admin to modify hot topics
- read is available to any authenticated user
- topic is trimmed before validation
- topic length must be `1..100`

Errors:

- `500 INTERNAL_ERROR`

`POST /api/guilds`

- Auth required: yes
- Body:
  - `name` (string, required)
- Success:
  - `201 Created`

```json
{ "id": 1, "name": "example" }
```

Validation:

- trimmed before validation
- length must be `1..100`

Errors:

- `400 INVALID_PARAMS` (`invalid guild name`)
- `500 INTERNAL_ERROR`

`DELETE /api/guilds/:id`

- Auth required: yes
- Success:
  - `204 No Content`

Permission:

- Guild owner can delete
- Super admin can delete
  - configured by env `SUPER_ADMIN_USER_IDS`
  - comma-separated numeric user IDs

Errors:

- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND` (`guild not found`)
- `500 INTERNAL_ERROR`

Note:

- Current implementation reuses `CHANNEL_NOT_FOUND` for a missing guild.

`POST /api/guilds/:id/leave`

- Auth required: yes
- Meaning:
  - current user leaves the guild as an ordinary member
  - owner cannot leave with this endpoint
- Success:
  - `204 No Content`

Errors:

- `400 INVALID_PARAMS` (`guild owner cannot leave guild`)
- `404 CHANNEL_NOT_FOUND` (`guild not found`)
- `404 CHANNEL_MEMBER_NOT_FOUND` (`guild member not found`)
- `500 INTERNAL_ERROR`

Notes:

- After leaving a guild, the user loses access to all guild channels under that guild.
- Current implementation reuses `CHANNEL_MEMBER_NOT_FOUND` for missing guild membership.

`GET /api/guilds/:id/channels`

- Auth required: yes
- Query:
  - `channel_type` (number, optional)
- Success:
  - `200 OK`

```json
[
  {
    "id": 10,
    "guild_id": 1,
    "channel_type": 1,
    "name": "general"
  }
]
```

Permission:

- Current user must be a member of the guild

Errors:

- `403 FORBIDDEN`
- `500 INTERNAL_ERROR`

---

**Channels**

`GET /api/channels`

- Auth required: yes
- Meaning:
  - returns all channels accessible to the current user
  - includes guild channels from guild membership
  - includes independent channels from channel membership
- Success:
  - `200 OK`

```json
[
  {
    "id": 10,
    "guild_id": 1,
    "channel_type": 1,
    "name": "general"
  },
  {
    "id": 20,
    "guild_id": null,
    "channel_type": 2,
    "name": "dm"
  }
]
```

`POST /api/guilds/:id/channels`

- Auth required: yes
- Body:
  - `name` (string, required)
  - `channel_type` (number, required)
- Success:
  - `201 Created`

```json
{
  "id": 11,
  "guild_id": 1,
  "channel_type": 1,
  "name": "general"
}
```

Validation and permission:

- `name` is trimmed before validation
- `name` length must be `1..100`
- current implementation only accepts `GuildText(1)` and `Announcement(4)`
- current implementation only allows the guild owner to create guild channels

Errors:

- `400 INVALID_PARAMS` (`invalid channel name` / `invalid channel type for this endpoint`)
- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND` (`guild not found`, current implementation reuses this code)
- `500 INTERNAL_ERROR`

`POST /api/channels`

- Auth required: yes
- Body:
  - `name` (string, required)
  - `channel_type` (number, required)
  - `member_user_ids` (number array, required)
- Success:
  - `201 Created`

```json
{
  "id": 20,
  "guild_id": null,
  "channel_type": 2,
  "name": "alice-bob"
}
```

Validation and behavior:

- `name` is trimmed before validation
- `name` length must be `1..100`
- current implementation only accepts `Dm(2)` and `GroupDm(3)`
- requester is always added to the final member set automatically
- `Dm(2)` requires exactly 2 distinct members after auto-including the requester
- `GroupDm(3)` requires at least 3 distinct members after auto-including the requester
- all member users must exist
- channel row and `channel_members` rows are inserted in one transaction

Errors:

- `400 INVALID_PARAMS` (`invalid channel name` / `invalid channel type for this endpoint` / `invalid member count for this channel type`)
- `404 USER_NOT_FOUND`
- `500 INTERNAL_ERROR`

`DELETE /api/channels/:id`

- Auth required: yes
- Success:
  - `204 No Content`

Permission and behavior:

- Guild channel: only the guild owner can delete the channel
- Independent channel: any current channel member can delete the channel
- deletion relies on database cascades to remove dependent rows

Errors:

- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `500 INTERNAL_ERROR`

`GET /api/channels/:id`

- Auth required: yes
- Success:
  - `200 OK`

```json
{
  "id": 10,
  "guild_id": 1,
  "channel_type": 1,
  "name": "general"
}
```

Permission:

- Guild channel: current user must be in `guild_members`
- Independent channel: current user must be in `channel_members`

Errors:

- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `500 INTERNAL_ERROR`

`POST /api/channels/:id/members`

- Auth required: yes
- Meaning:
  - join an independent channel
  - current implementation only allows self-join
- Body:

```json
{ "user_id": 123 }
```

- Success:
  - `204 No Content`

Permission and behavior:

- `requester_user_id` must equal `user_id`
- Only independent channels support this endpoint
- Guild channels reject this operation because membership is managed by the guild

Errors:

- `400 INVALID_PARAMS` (`guild channel membership is managed by guild membership`)
- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `500 INTERNAL_ERROR`

`POST /api/channels/:id/members/leave`

- Auth required: yes
- Meaning:
  - leave an independent channel
  - current implementation only allows self-leave
- Body:

```json
{ "user_id": 123 }
```

- Success:
  - `204 No Content`

Permission and behavior:

- `requester_user_id` must equal `user_id`
- Only independent channels support this endpoint
- Guild channels reject this operation because membership is managed by the guild

Errors:

- `400 INVALID_PARAMS` (`guild channel membership is managed by guild membership`)
- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `404 CHANNEL_MEMBER_NOT_FOUND`
- `500 INTERNAL_ERROR`

---

**Read State**

`POST /api/channels/:id/read`

- Auth required: yes
- Body:

```json
{ "last_read_message_id": 123456 }
```

- Success:
  - `204 No Content`

Permission:

- Guild channel: current user must be in `guild_members`
- Independent channel: current user must be in `channel_members`

Semantics:

- Stored in `read_cursors`
- Monotonic update: read cursor never moves backward

Errors:

- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `500 INTERNAL_ERROR`

---

**Messages**

`GET /api/channels/:id/messages`

- Auth required: yes
- Query:
  - `before_seq` (number, optional)
  - `limit` (number, optional, default `50`, max `100`)
- Success:
  - `200 OK`

```json
[
  {
    "id": 1001,
    "channel_id": 10,
    "author_id": 123,
    "content": "hello",
    "seq_in_channel": 1
  }
]
```

Semantics:

- SQL fetch order is descending by `seq_in_channel`
- API response reverses before returning
- Final response order is ascending by `seq_in_channel`
- `before_seq` is exclusive

Permission:

- Guild channel: current user must be in `guild_members`
- Independent channel: current user must be in `channel_members`

Errors:

- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `500 INTERNAL_ERROR`

`POST /api/channels/:id/messages`

- Auth required: yes
- Body:

```json
{
  "content": "hello",
  "client_msg_id": "req-1",
  "reply_to_message_id": 1000
}
```

- Fields:
  - `content` (string, required)
  - `client_msg_id` (string, required in current HTTP implementation)
  - `reply_to_message_id` (number, optional)

- Success:
  - `200 OK`

```json
{
  "id": 1001,
  "channel_id": 10,
  "author_id": 123,
  "content": "hello",
  "seq_in_channel": 2
}
```

Validation and semantics:

- `content`
  - trimmed before service validation
  - must not be empty after trimming
- `client_msg_id`
  - required
  - empty string rejected
  - max length `64`
  - used for idempotency
- `reply_to_message_id`
  - if provided, target message must exist
  - target message must be in the same channel
- `seq_in_channel`
  - allocated per channel
- Repeating the same `(user_id, client_msg_id)` returns the existing message

Permission:

- Guild channel: current user must be in `guild_members`
- Independent channel: current user must be in `channel_members`

Errors:

- `400 INVALID_CLIENT_MSG_ID`
- `400 INVALID_CONTENT`
- `403 FORBIDDEN`
- `404 CHANNEL_NOT_FOUND`
- `404 REPLY_TO_NOT_FOUND`
- `500 INTERNAL_ERROR`

---

**Current Error Codes Used by HTTP**

These are the codes currently used by the implemented HTTP handlers:

- `INVALID_CLIENT_MSG_ID`
- `INVALID_CONTENT`
- `INVALID_CREDENTIALS`
- `USER_EXISTS`
- `UNAUTHORIZED`
- `USER_NOT_FOUND`
- `FORBIDDEN`
- `CHANNEL_NOT_FOUND`
- `CHANNEL_MEMBER_NOT_FOUND`
- `REPLY_TO_NOT_FOUND`
- `INVALID_PARAMS`
- `UNDEFINED_TABLE`
- `UNDEFINED_COLUMN`
- `INTERNAL_ERROR`

See also: [ERROR_CODES.md](/D:/rust/chat_server_rs/docs/ERROR_CODES.md)

---

**Implementation Notes**

- Guild membership and independent channel membership are intentionally different:
  - guild channels do not have per-channel leave semantics
  - independent channels do
- `GET /api/me` and `GET /api/users/me` are aliases
- Current user profile returns:
  - `account_status` for account-level state
  - `presence_status` for online-state placeholder
- Presence is reserved for Redis-backed storage in the future.
  The current backend is a no-op placeholder and always resolves to `0` (`unknown`).
- Current HTTP implementation uses `last_read_message_id`
  rather than `last_read_seq`
- Some missing-guild and missing-guild-member cases currently reuse channel-oriented error codes
  to stay within the existing shared error-code set

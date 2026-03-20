# Chat Server (Rust)

Discord-like text chat MVP built with Rust, Tokio, Axum, WebSocket, and PostgreSQL.

**Status**
MVP is in progress. HTTP endpoints are available. WebSocket is skeleton and not yet wired.

**MVP Scope**
- User authentication and WebSocket long connection
- Text message send and broadcast
- Channel history fetch
- Read cursor sync
- Reconnect then fetch history

**Out of Scope for MVP**
- Resume/ack/replay/outbox
- Typing/presence
- Attachments
- Message edit/delete
- Distributed gateway

**Repository Layout**
```
crates/
  app/        HTTP + WS server
  protocol/   protocol types and envelopes
  common/     shared types
docs/         design notes and error codes
migrations/   SQL migrations
tests/        integration tests
```

**HTTP Endpoints**
- `POST /api/register`
- `POST /api/login`
- `GET /api/guilds`
- `GET /api/guilds/:id/channels?channel_type=`
- `POST /api/guilds/:id/leave`
- `GET /api/channels`
- `GET /api/channels/:id`
- `POST /api/channels/:id/members`
- `POST /api/channels/:id/members/leave`
- `GET /api/channels/:id/messages?before_seq=&limit=`
- `POST /api/channels/:id/messages`
- `POST /api/channels/:id/read`
- `GET /healthz`

**Error Codes**
See `docs/ERROR_CODES.md`.

**Build**
```bash
cargo check
```

**Run**
```bash
cargo run -p app
```

**Windows Icon**
- Place `chat-server-rs.ico` in `icon/`.
- Build will embed the icon into `chat-server-rs.exe`.

**CLI Options**
```text
--database-url URL       Override DATABASE_URL
--database-url-test      Use DATABASE_URL_TEST
--listen ADDR            Override listen address (default 0.0.0.0:3000)
```

**Tests**
```bash
cargo test
```

Tests create an isolated schema per run. The database user must have permission to
create schemas.

**Required Env**
- `DATABASE_URL` or `DATABASE_URL_TEST`
- `JWT_SECRET`
- `WORKER_ID`

**Notes**
- `client_msg_id` is required for message send idempotency.
- Read cursor uses `last_read_message_id`.
- New accounts default to `account_status = 3` (`unverified`).
- Only `account_status = 1` (`active`) may use protected endpoints.
- Presence is reserved for Redis-backed storage, but Redis is not connected in the current MVP.
- Current `presence_status` is a placeholder and resolves to `0` (`unknown`).

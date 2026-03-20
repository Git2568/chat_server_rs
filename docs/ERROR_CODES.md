# Error Codes

This document lists shared error codes for both HTTP and WebSocket responses.
All error codes are serialized in `SCREAMING_SNAKE_CASE`.

**HTTP error shape**
```json
{ "code": "INVALID_CLIENT_MSG_ID", "message": "client_msg_id is required" }
```

**WS error shape**
```json
{
  "op": "error",
  "req_id": "req-1",
  "data": { "code": "INVALID_CLIENT_MSG_ID", "message": "client_msg_id is required" }
}
```

## Code List

| Code | Meaning | Typical HTTP Status |
| --- | --- | --- |
| `INVALID_CLIENT_MSG_ID` | `client_msg_id` missing/empty/invalid | 400 |
| `INVALID_CONTENT` | message content is empty/invalid | 400 |
| `INVALID_CREDENTIALS` | login/register credentials invalid | 400/401 |
| `USER_EXISTS` | username already registered | 409 |
| `USER_NOT_FOUND` | user does not exist | 404 |
| `UNAUTHORIZED` | missing/invalid auth token | 401 |
| `CHANNEL_NOT_FOUND` | channel does not exist | 404 |
| `CHANNEL_MEMBER_NOT_FOUND` | user not a channel member | 404 |
| `REPLY_TO_NOT_FOUND` | reply target missing/invalid | 404 |
| `FORBIDDEN` | permission denied | 403 |
| `UNDEFINED_TABLE` | database schema missing table | 500 |
| `UNDEFINED_COLUMN` | database schema missing column | 500 |
| `INTERNAL_ERROR` | unexpected internal error | 500 |

## Notes

- HTTP and WS must use the same error codes.
- Do not introduce new codes without updating this list.
- `presence_status` is currently a placeholder field.
  Real online-state storage is reserved for Redis and is not connected in the current MVP.

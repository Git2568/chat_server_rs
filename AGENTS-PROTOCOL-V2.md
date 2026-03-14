# AGENTS-PROTOCOL-V2.md

## 文档目标

本文件定义 **WebSocket 协议第二阶段（V2）演进规范**。

V2 的目标是在保持 **第一版协议完全可用** 的前提下，引入以下能力：

- resume / session 恢复
- ack / delivery 确认
- delivery_seq
- event replay
- presence / typing 等实时事件
- attachments / message edit / delete
- 多节点 gateway 的事件一致性基础

本文件必须满足以下原则：

- 不破坏 AGENTS.md 中定义的 MVP 行为
- 旧客户端仍然可以连接新服务器
- 新客户端仍然可以连接旧服务器
- 所有演进必须 **向后兼容**

---

# 1 Envelope V2

Envelope V2 在 V1 基础上增加字段，但保持兼容。

## Envelope 结构

```json
{
  "v": 2,
  "op": "event",
  "event": "message_created",
  "req_id": "uuid",
  "seq": 123,
  "delivery_seq": 9001,
  "session_id": "uuid",
  "data": {}
}
```
字段说明：
v	Envelope 版本
op	操作类型
event	事件名称
req_id	请求关联 ID
seq	保留序号
delivery_seq	事件投递序号
session_id	当前连接会话
data	payload

# 2 新增 Operation Type
V2 引入新的 op 类型。

客户端 -> 服务端：

op	说明
resume	恢复会话
ack	确认已接收事件

服务端 -> 客户端：

op	说明
resumed	会话恢复成功
replay	补发历史事件

# 3 Session 模型

V2 引入 session_id。

每次 identify 成功后，服务端返回：
``` json
{
  "op": "ready",
  "session_id": "uuid"
}
```
客户端必须保存：

session_id
last_delivery_seq

# 4 Delivery Sequence

V2 引入：

delivery_seq

特点：

每个 session 单调递增

所有 event 都带 delivery_seq

客户端用于检测丢包

示例：

``` json
{
  "op": "event",
  "event": "message_created",
  "delivery_seq": 101
}
```

# 5 Resume 流程

客户端 reconnect

客户端发送：
``` json
{
  "op": "resume",
  "session_id": "uuid",
  "last_delivery_seq": 100
}
```
服务端行为：

查找 session

判断 session 是否有效

replay 未收到事件

返回：

{
  "op": "resumed"
}

# 6 Event Replay

如果发现：

last_delivery_seq < current

服务器发送：

{
  "op": "replay",
  "events": []
}

events 按 delivery_seq 排序。

# 7 Ack 机制

客户端可以发送：

{
  "op": "ack",
  "delivery_seq": 120
}

含义：

客户端已收到 <=120 的事件

服务器可以：

清理 replay buffer

更新 session state

# 8 Presence Event

V2 新增：

presence_update

schema：

{
  "user_id": 42,
  "status": "online"
}

状态：

status
online
idle
offline
9 Typing Event
{
  "event": "typing_start",
  "data": {
    "channel_id": 1001,
    "user_id": 42
  }
}

特点：

不持久化

不 replay

# 10 Message Update

V2 支持编辑消息。

message_updated

schema：

{
  "message_id": 123,
  "channel_id": 1001,
  "content": "edited"
}

# 11 Message Delete
message_deleted

schema：

{
  "message_id": 123,
  "channel_id": 1001
}
# 12 Attachment Event

发送消息时：

{
  "attachments": [
    {
      "id": 1,
      "url": "...",
      "size": 12345
    }
  ]
}
# 13 Event Replay Buffer

服务器必须维护：

session_event_buffer

策略：

ring buffer

1000 events

或 10 minutes

超过范围：

resume_failed

客户端必须：

re-identify
fetch_history

# 14 Resume Failure

服务器返回：

{
  "op": "error",
  "code": 4101,
  "message": "resume failed"
}

客户端策略：

reconnect
identify
fetch_history

# 15 Client 降级策略

如果服务器：

v = 1

客户端必须：

disable resume
disable ack
disable replay

仅使用：

identify
fetch_history
# 16 Server 降级策略

如果客户端：

v = 1

服务器：

不发送 delivery_seq
不发送 replay
不发送 resumed

仅使用 V1 行为。

# 17 Error Code 扩展

V2 新增错误码：

code	含义
4101	resume failed
4102	session expired
4103	replay overflow
4104	invalid delivery_seq
18 Payload Size

V2 不改变 V1 限制。

但 attachments：

类型	限制
attachment metadata	16 KB
upload file	10 MB
19 JSON Schema 扩展

Envelope V2：

{
  "type":"object",
  "required":["v","op"],
  "properties":{
    "v":{"type":"integer"},
    "op":{"type":"string"},
    "event":{"type":"string"},
    "delivery_seq":{"type":"integer"},
    "session_id":{"type":"string"},
    "data":{"type":"object"}
  }
}
# 20 Gateway 多节点支持

为未来多节点设计：

delivery_seq MUST be per-session

而不是全局。

广播路径：

service -> gateway hub -> session delivery_seq
# 21 协议设计原则

协议必须满足：

旧客户端可以连接新服务器
新客户端可以连接旧服务器

核心原则：

forward compatible
backward compatible
# 22 一句话总结

V1 的恢复策略：

reconnect + fetch_history

V2 的恢复策略：

resume + replay + ack

V2 提供：

精确事件恢复

丢包检测

session continuity

实时事件一致性

但仍然保持 与 MVP 协议兼容。























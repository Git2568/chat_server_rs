# AGENTS-PHASE2.md

## 文档目标

本文件定义项目 **第二阶段（Phase 2）特性引入规范**。

第一阶段（MVP）已经明确：系统只提供稳定、清晰、边界明确的聊天底座。根据 `AGENTS.md`，第一版恢复策略仅包括：

- 重连
- 重新 identify
- 重新 fetch_history
- 客户端基于 `client_msg_id` 去重

第二阶段的目标，不是推翻第一版，而是在 **不破坏 MVP 主路径** 的前提下，正式引入更强的实时性、一致性和扩展能力，包括：

- resume / ack
- outbox / delivery_seq
- presence
- typing
- attachments
- 多节点广播
- 更强的 reconnect 恢复能力
- 更明确的事件一致性与客户端降级规则

---

# 1 Phase 2 总原则

## 1.1 不破坏 MVP

第二阶段所有能力必须遵守：

- 第一版客户端仍可连接第二阶段服务端
- 未开启 Phase 2 特性的部署仍可按 MVP 模式运行
- 不允许把二阶段复杂度强行混入第一版核心路径
- 所有 Phase 2 能力必须通过 **显式开关** 或 **协议能力协商** 启用

---

## 1.2 引入顺序必须渐进

第二阶段特性不允许一次性整体上线，必须分批引入：

1. 协议能力协商
2. resume / ack
3. outbox / delivery_seq
4. presence / typing
5. attachments
6. 多节点广播
7. 事件精确恢复与补发优化

---

## 1.3 复杂行为必须数据化

第二阶段允许更复杂的行为，但必须仍然符合：

```text
gateway -> service -> repository
```

禁止：
gateway 临时拼业务状态
service 直接持有 socket
repository 自行决定投递语义
多节点广播逻辑散落在 ws handler 中

## 1.4 必须允许降级

所有 Phase 2 特性都必须允许：

- 客户端不支持时降级
- 服务端未开启时降级
- 运行时异常时回退到第一版恢复策略

Phase 2 的设计目标不是“所有高级特性永远可用”，而是：
在高级能力可用时增强体验，在不可用时仍保持 MVP 可运行。

# 2 Phase 2 能力总览

第二阶段将正式引入以下能力：

能力	是否持久化	是否必须	说明
resume	否 / 部分会话状态	是	断线恢复连接上下文
ack	否 / 可持久化游标	是	客户端确认接收事件
delivery_seq	是	是	事件投递序列
outbox	是	是	用户级或会话级待投递事件存储
presence	否 / 可选轻持久化	否	在线状态
typing	否	否	临时打字提示
attachments	是	否	附件元数据与对象存储
多节点广播	是	是	多 gateway 一致投递
replay	是	是	基于 delivery_seq 的补发

# 3 协议演进总规范

## 3.1 必须通过能力协商启用

客户端与服务端在 hello / ready 阶段必须协商能力，而不是直接假设对方支持 Phase 2。

示例：
``` json
{
  "op": "hello",
  "data": {
    "heartbeat_interval": 30000,
    "protocol_version": 2,
    "capabilities": [
      "resume",
      "ack",
      "delivery_seq",
      "presence",
      "typing"
    ]
  }
}
```
客户端 identify / resume 可带上自身能力：
``` json
{
  "op": "identify",
  "data": {
    "token": "jwt-or-session-token",
    "client_capabilities": [
      "resume",
      "ack",
      "delivery_seq"
    ]
  }
}
```
最终启用能力以 双方交集 为准。

## 3.2 协议版本与能力分离

第二阶段要求：

- protocol_version 表示 envelope / 主协议版本
- capabilities 表示可选高级能力

禁止把所有新功能都绑定到一次大版本升级。

例如：

- protocol_version = 2
- 但某个部署可以只开启 resume + ack
- 不开启 attachments

## 3.3 未协商成功即视为不支持

如果客户端没有声明某能力，服务端必须默认：

不使用该能力

不下发依赖该能力的协议字段

必要时自动退回 MVP 模式

# 4 resume / ack 正式引入规范
## 4.1 引入目标

第一版恢复策略是：
``` plaintext
disconnect -> reconnect -> identify -> fetch_history
```
第二阶段要升级为：
``` plaintext
disconnect -> reconnect -> resume -> replay missed events
```
目标：

- 减少重连后全量历史拉取
- 降低重复展示 / 闪烁
- 提高实时事件连续性

## 4.2 session_id 正式化

第二阶段必须引入 session_id。

要求：

- 每个逻辑会话分配唯一 session_id
- session_id 必须可用于 resume
- 会话必须与 user_id 绑定
- 会话应记录最近 ack 的 delivery_seq

建议字段：

- session_id
- user_id
- created_at
- last_seen_at
- last_acked_delivery_seq
- expires_at

## 4.3 delivery_seq 正式化

第二阶段必须定义 delivery_seq。

规则

delivery_seq 用于 事件投递顺序
- 必须单调递增
- 必须有明确作用域
- 推荐作用域：per session
- 不建议使用全局单一 delivery_seq 作为第一实现

原因

使用 per-session delivery_seq 更容易：
- resume
- replay
- 多节点广播
- 控制 buffer 大小
- 降低全局顺序竞争

## 4.4 ack 语义

客户端收到事件后，应通过 ack 明确确认自己已经接收到某个 delivery_seq。

示例：
``` json
{
  "op": "ack",
  "data": {
    "delivery_seq": 12345
  }
}
```
语义要求：

- ack 表示：客户端已收到并可认为已处理 <= delivery_seq 的所有事件
- ack 必须单调递增
- 服务端不得因乱序 ack 导致游标回退
- 服务端可用 greatest(old, new) 更新会话 ack 状态

## 4.5 resume 语义

客户端重连后发送：

{
  "op": "resume",
  "data": {
    "session_id": "uuid",
    "last_acked_delivery_seq": 12345
  }
}

服务端流程必须为：

1.校验 session_id
2.校验会话归属用户
3.判断会话是否过期
4.判断 replay buffer / outbox 是否仍可提供缺失事件
5.若可恢复，则 replay (12345, latest] 区间事件
6.恢复成功后返回 resumed

若无法恢复：

- 返回明确错误码
- 指示客户端退回 identify + fetch_history

## 4.6 resume 失败回退要求

resume 失败时客户端必须退回 MVP 路径：
``` plaintext
reconnect
-> identify
-> ready
-> fetch_history
-> client dedup
```
禁止：

- resume 失败后客户端继续以旧 session 强行发送 ack
- 服务端 silently ignore resume failure

必须返回显式错误，如：

- RESUME_SESSION_NOT_FOUND
- RESUME_SESSION_EXPIRED
- RESUME_GAP_TOO_LARGE
- RESUME_NOT_SUPPORTED

# 5 outbox / delivery_seq 正式引入规范
## 5.1 为什么需要 outbox

第一版中，“写库成功”代表消息存在，但“广播不保证必达”。恢复依赖客户端重连后补拉历史。

第二阶段若要支持：

- resume
- ack
- replay
- 精确补发
- 多节点一致投递

则必须引入可恢复的投递数据源。

这个数据源就是：
- 用户级 outbox
- 会话级 outbox
- 或等价的可重放事件日志

## 5.2 outbox 的职责

outbox 的职责不是保存业务真相，而是保存 需要投递给客户端的事件。

必须明确区分：

- messages：业务事实
- outbox events：投递事实

## 5.3 推荐模型

推荐引入：

方案 A：user_outbox
(user_id, delivery_seq) -> event

优点：

- 多设备共享用户投递流
- 多节点 replay 简单

缺点：

- 多会话 ack 复杂

方案 B：session_outbox
(session_id, delivery_seq) -> event

优点：

- resume 语义自然
- ack 逻辑简单

缺点：

- 多 session fanout 成本更高

方案 C：hybrid（推荐长期方案）

- 业务事件先进入用户级 event log
- 投递到 session 时映射成 session delivery_seq

这最灵活，但实现复杂度更高。
第二阶段初版建议先做 session_outbox 或 user_outbox 之一，不建议一步到位 hybrid。

## 5.4 最小可行建议

第二阶段第一实现建议：

- 先用 session_outbox
- 每个在线 session 有自己的 delivery_seq
- 每个需要 replay 的事件都写入 session replay buffer / 持久层

这样最容易保证：

- ack
- resume
- replay
- 多端不互相污染

## 5.5 outbox 事件内容要求

outbox 事件必须包含：

- delivery_seq
- session_id / user_id
- event_type
- payload
- created_at

可选包含：

- guild_id
- channel_id
- message_id
- trace_id
- req_id

要求：

- payload 必须是稳定 schema
- event_type 不得依赖临时逻辑字符串拼接
- replay 时必须按 delivery_seq 顺序输出

## 5.6 持久化要求

outbox / replay buffer 可以采用两级结构：

短期缓存层

- 内存 ring buffer
- 低延迟
- 适合短时断线恢复

持久层

- PostgreSQL
- Redis Stream
- Kafka / NATS JetStream（仅当明确进入更大规模架构）

第二阶段基础版推荐：

- 先以内存 + PostgreSQL 实现
- 不要一开始把 Kafka 作为唯一真相来源

# 6 presence 正式引入规范
## 6.1 presence 是软状态

presence 不是业务真相，不要求强一致持久化。

presence 的目标：

- 显示用户在线状态
- 提供更好的聊天体验

不应让 presence 影响：

- 权限判断
- 消息写入真相
- 已读真相
- 历史消息真相

## 6.2 状态集合

推荐状态：

- online
- idle
- offline

可后续扩展：

- dnd
- invisible

## 6.3 状态来源

presence 可以基于：

- 活跃 websocket 连接
- 最近 heartbeat
- 最近用户操作时间

建议规则：

- 至少一个活跃 session -> online
- 长时间无交互但连接仍在 -> idle
- 全部连接断开 -> offline

## 6.4 广播规则

presence_update 应为轻量广播事件：

{
  "op": "event",
  "event": "presence_update",
  "data": {
    "user_id": 42,
    "status": "online",
    "updated_at": "2026-03-13T10:00:00Z"
  }
}

必须保证：

- presence 变化不会冲击主消息链路
- 不要求 replay 全量 presence 历史
- resume 时可只下发当前快照而非所有变更历史

## 6.5 多节点 presence

多节点情况下必须统一“在线判定”来源。

建议：

- 以共享 presence store 维护用户在线计数或 session 状态
- gateway 本地只负责上报本节点 session 生命周期

禁止：

- 仅靠单节点内存推断全局用户在线状态

# 7 typing 正式引入规范
## 7.1 typing 是纯临时信号

typing 事件：

- 不持久化
- 不进入历史消息
- 默认不 replay
- 超时自动失效

## 7.2 基本事件

引入：

- typing_start
- 可选 typing_stop

更推荐实现：

- 只发 typing_start
- 客户端本地 3~8 秒自动超时隐藏

这样比强依赖 typing_stop 更稳健。

## 7.3 typing 防刷要求

typing 必须限频。

建议：

- 同用户同频道 2~5 秒内最多广播一次
- 客户端也应本地去重

禁止：

- 每次按键都转化为 typing 广播

## 7.4 typing 不得污染恢复逻辑

typing 不属于必须恢复的事件。
resume / replay 时：

- 默认不 replay typing
- 允许恢复后重新采样当前 typing 状态
- 或完全忽略

# 8 attachments 正式引入规范
## 8.1 附件与消息解耦

attachments 正式引入时，必须把：

- 文件上传
- 消息创建
- 附件元数据写入

明确拆开。

禁止第一版式“消息包里直接塞大二进制”。

## 8.2 推荐流程

推荐三步流程：

1.客户端请求上传凭证 / upload slot
2.客户端将文件传到对象存储
3.客户端发送 send_message，其中附带 attachment metadata

这样消息写库时只保存：

- attachment_id
- file_name
- mime_type
- size
- object_key / url
- hash（可选）

## 8.3 必须有附件状态机

附件至少应有状态：

- pending
- uploaded
- linked
- failed
- deleted

避免出现：

- 文件上传成功但消息未发送
- 消息发送成功但附件元数据不存在
- 孤儿附件无法清理

## 8.4 消息与附件事务边界

消息与附件不一定能在同一物理事务里完成，因此必须定义一致性规则：

推荐

- 上传完成后附件状态为 uploaded
- 发送消息时在 DB 事务里把附件与 message 绑定成 linked

若消息发送失败：

- 附件保留为 uploaded
- 后台清理未绑定超时附件

## 8.5 安全要求

attachments 必须引入：

- mime/type 校验
- size 限制
- 扩展名校验
- 病毒扫描（如进入生产）
- 受控下载 URL 或签名 URL

禁止：

- 客户端直接信任任意 URL
- 服务端把任意文件路径暴露给客户端

# 9 多节点广播正式引入规范
## 9.1 为什么 MVP 不适合直接多节点

第一版 gateway/hub 是单进程模型：

内存连接表

本地 fanout

失败依赖重连补历史

这对 MVP 足够，但多节点后会出现：

用户连接分散在不同 gateway

本地 hub 无法得知其他节点在线连接

广播无法只靠单节点内存完成

因此 Phase 2 必须正式定义跨节点广播路径。

## 9.2 多节点广播的基本原则

多节点广播必须拆分为：

业务真相写入

目标受众解析

跨节点 fanout 分发

目标节点本地投递

ack / replay 追踪

禁止把“写库 + 跨节点广播 + 本地 socket 推送”全部塞在同一个 ws handler 里。

## 9.3 推荐架构

推荐逻辑链路：

gateway -> service -> repository(transaction commit)
-> event publisher
-> fanout bus
-> target gateway node
-> local session delivery
service 层职责

产出领域事件 / fanout descriptor

fanout bus 职责

跨节点传递投递任务

gateway node 职责

只负责把任务转换为 session delivery

## 9.4 广播总线选择

Phase 2 不强制唯一中间件，但应按规模分层：

小规模

- PostgreSQL NOTIFY/LISTEN
- Redis Pub/Sub

中规模

- Redis Stream
- NATS

大规模

- Kafka
- JetStream
- 专门 event bus

要求：

选择何种总线不应改变协议层语义

协议层只关心 delivery / replay / ack

## 9.5 多节点下的 session 归属

必须引入：

- session_id -> gateway_node_id
- 或 conn_id -> gateway_node_id

网关节点应在连接建立、断开时注册 / 注销自身拥有的 session。

多节点广播时只将投递任务交给持有目标 session 的节点。

## 9.6 多节点与 replay 的关系

多节点后 resume 必须不依赖“原节点还活着”。

因此 replay 数据不能只存在单节点内存。

至少要满足其一：

- replay buffer 持久化
- session outbox 存储在共享存储
- 用户 outbox 可被任意节点读取

---
 
# 10 read cursor 与 Phase 2 的关系

read cursor 在 MVP 中已经存在，Phase 2 不改变其业务真相。

但 Phase 2 要求更明确地区分：

last_read_seq：业务已读真相

last_acked_delivery_seq：客户端事件接收真相

二者不能混用。

说明

- 用户看到某条消息，并不等于它一定已经 mark_read
- 客户端 ack 某个 event，也不等于它一定要更新 read cursor

因此：

- ack 不得自动推进 read cursor
- read cursor 仍由显式 mark_read 或等价操作维护

# 11 一致性要求
## 11.1 业务真相优先于投递真相

必须始终遵守：

- messages 是业务真相
- read_cursors 是业务真相
- outbox / replay 是投递真相

业务真相与投递真相不一致时：

- 以业务真相为准
- 客户端可通过 replay / fetch_history 补偿

## 11.2 广播失败不允许回滚业务事务

第二阶段仍不建议把“广播是否成功”纳入消息事务提交条件。

推荐语义：

- 消息写入成功 -> 业务成功
- 投递由 outbox / bus / replay 机制保证尽力送达或可恢复

## 11.3 replay 与历史拉取并存

即便有 replay，仍必须保留 fetch_history。

原因：

- replay buffer 有范围限制
- 客户端可能长时间离线
- session 可能过期
- 历史消息恢复不能依赖 replay 单一路径

最终恢复策略是双层的：

快路径
resume + replay

慢路径
identify + fetch_history

# 12 客户端正式配合规范
## 12.1 客户端必须维护的状态

Phase 2 客户端必须维护：

- session_id
- last_acked_delivery_seq
- pending_messages_by_client_msg_id
- last_read_seq_by_channel

## 12.2 客户端 reconnect 策略

建议：

1.连接建立
2.收到 hello
3.若本地有有效 session 且服务端支持 resume
- 先尝试 resume

4.若 resume 失败
- 回退 identify
5.ready/resumed 后继续正常流

## 12.3 客户端去重策略仍必须保留

即使进入 Phase 2，客户端仍必须基于以下信息做去重：

- client_msg_id
- message_id
- seq_in_channel
- delivery_seq（用于 event 级别去重，可选）

因为以下情况仍可能出现：

- replay 与 fetch_history 重叠
- reconnect 期间重复收到 message_created
- 多设备同步时事件顺序抖动

---

# 13 服务端存储建议
## 13.1 推荐新增表

Phase 2 可新增：

- sessions
- session_outbox
- user_presence
- attachments
- attachment_uploads
- gateway_nodes
- gateway_sessions
- event_replay_checkpoints

具体落地可按实现调整，但语义必须清晰。

## 13.2 session_outbox 示例字段

建议字段：

- session_id
- delivery_seq
- event_type
- payload_json
- created_at
- expires_at

唯一约束：

(session_id, delivery_seq)

索引建议：

(session_id, delivery_seq asc)

expires_at

## 13.3 presence 存储建议

若需要共享 presence，可维护：

- user_id
- online_sessions
- status
- last_active_at
- updated_at

但 presence 不宜设计成高写放大、强事务压力的核心表。

# 14 错误码扩展规范

Phase 2 推荐新增错误码空间：

## 14.1 41xx resume / ack

- 4101 RESUME_NOT_SUPPORTED
- 4102 RESUME_SESSION_NOT_FOUND
- 4103 RESUME_SESSION_EXPIRED
- 4104 RESUME_GAP_TOO_LARGE
- 4105 INVALID_ACK_SEQUENCE

## 14.2 42xx attachments

- 4201 ATTACHMENT_TOO_LARGE
- 4202 ATTACHMENT_TYPE_NOT_ALLOWED
- 4203 ATTACHMENT_UPLOAD_NOT_FOUND
- 4204 ATTACHMENT_NOT_UPLOADED
- 4205 ATTACHMENT_LINK_FAILED

## 14.3 43xx presence / typing

- 4301 PRESENCE_NOT_SUPPORTED
- 4302 TYPING_RATE_LIMITED

## 14.4 44xx cluster / delivery

- 4401 DELIVERY_NOT_AVAILABLE
- 4402 GATEWAY_NODE_UNAVAILABLE
- 4403 REPLAY_STORE_UNAVAILABLE

---

# 15 负载与容量约束

随着 Phase 2 引入更多事件类型，必须定义容量边界。

## 15.1 普通文本消息

内容长度上限：按业务规则

单 envelope payload：建议 <= 16 KB

## 15.2 typing / presence

必须保持小 payload

单事件建议 <= 1 KB

## 15.3 attachments metadata

单消息 attachment metadata 建议 <= 16 KB

单 attachment 元数据建议控制在 1 KB 以内

## 15.4 replay 批量返回

单次 replay 事件数必须限制

建议每批 100~500 条

超过则分页 replay 或回退 fetch_history

# 16 发布顺序建议

Phase 2 建议按以下顺序发布：

### 阶段 2.1

协议能力协商

session_id

ack / delivery_seq 基础字段

单节点 replay buffer

### 阶段 2.2

resume

replay

ack 持久化

session_outbox

### 阶段 2.3

presence

typing

客户端降级完备

### 阶段 2.4

attachments

对象存储接入

附件状态机

### 阶段 2.5

多节点 session 注册

多节点广播

共享 replay / outbox 存储

### 阶段 2.6

更高级的事件精确补发

用户级 outbox / 混合模型

更复杂的 QoS 与可观测性

---

# 17 明确禁止事项

进入 Phase 2 后，仍然禁止以下做法：

- 没有能力协商就默认启用 resume
- ack 与 read cursor 混用
- presence 持久化成强一致业务真相
- typing 进入历史消息
- 附件直接塞进 websocket payload
- replay 数据只保留在某个单节点内存却宣称可多节点恢复
- service 层直接操作 socket
- gateway 层直接写复杂业务判断
- 通过前端“看起来没问题”替代协议级正确性

# 18 与 MVP 的关系总结

第一版的核心恢复策略：
``` plaintext
重连
-> identify
-> fetch_history
-> 客户端去重
```
第二阶段正式引入后，恢复策略升级为：
``` plaintext
优先：
reconnect
-> resume
-> replay
-> ack continue

失败时回退：
identify
-> fetch_history
-> client dedup
```
这意味着：

Phase 2 提供更好的实时一致性

但 MVP 路径依然必须保留

所有高级能力都必须可禁用、可降级、可回退

---

# 19 一句话约束

第二阶段的目标不是“把 Discord/Slack 的所有高级机制一次性塞进现有代码”，而是：

在不破坏 MVP 清晰边界的前提下，把恢复、投递、一致性和扩展能力逐步正规化。




















# AGENTS-FIX2.md

## 目的

本文件补充 **并发一致性与重复消息防护规范**。

实时聊天系统最常见的问题不是功能缺失，而是：

* 消息重复
* 消息乱序
* reconnect 后 UI 混乱
* 多端同步冲突
* 广播与数据库状态不一致

本文件规定 **必须遵守的并发与一致性规则**。

---

# 一、消息重复来源与规避策略

聊天室系统中消息重复通常来自以下六种来源：

1. 用户重复点击发送
2. 客户端网络重试
3. 客户端重连补发
4. WebSocket response 丢失
5. 服务端重试机制
6. 多连接同时发送

## 1.1 必须使用 client_msg_id

所有发送消息请求必须包含：

```
client_msg_id
```

要求：

* 由客户端生成 UUID
* 同一条消息重试必须使用同一个 client_msg_id

示例：

```json
{
  "op": "request",
  "event": "send_message",
  "data": {
    "channel_id": 10,
    "content": "hello",
    "client_msg_id": "uuid"
  }
}
```

---

## 1.2 message_dedup 表必须存在

```
message_dedup
(user_id, client_msg_id)
```

唯一约束：

```
PRIMARY KEY (user_id, client_msg_id)
```

流程：

1. send_message 请求进入 service
2. 查询 message_dedup
3. 如果存在：

   * 直接返回原 message_id
   * 不再写 messages
4. 如果不存在：

   * 创建消息
   * 写入 message_dedup

这样可以保证 **服务端幂等**。

---

# 二、seq_in_channel 一致性

## 2.1 seq 必须由服务器分配

客户端绝不能提供 seq。

唯一合法来源：

```
channel_sequences
```

---

## 2.2 seq 分配必须在事务内

正确流程：

```
BEGIN
update channel_sequences
set next_seq = next_seq + 1
returning next_seq
insert messages
COMMIT
```

必须保证：

* seq 与 message 写入同一事务

禁止：

* 先获取 seq 再写库
* seq 在应用内自增

---

## 2.3 messages 必须有唯一约束

```
UNIQUE(channel_id, seq_in_channel)
```

作用：

* 防止并发错误
* 防止序号冲突

---

# 三、广播与数据库一致性

## 3.1 原则

聊天室必须遵守：

```
数据库成功 = 消息存在
```

广播只是实时优化。

系统不能依赖广播作为唯一消息来源。

---

## 3.2 正确流程

```
1 写入数据库
2 提交事务
3 查询目标用户
4 执行广播
```

禁止：

```
先广播
再写数据库
```

否则会出现：

* 客户端看到消息
* 数据库却没有记录

---

## 3.3 广播失败处理

如果广播失败：

允许行为：

* 忽略
* 记录日志

恢复机制：

```
reconnect + fetch_history
```

第一版不实现 replay。

---

# 四、reconnect 一致性

客户端重连时必须执行：

```
identify
fetch_history
```

服务端必须允许：

```
重复 fetch_history
```

客户端负责：

* 根据 message_id 去重

---

## 4.1 reconnect 后可能发生

```
客户端
 ├ 已显示消息
 └ 又收到历史消息
```

解决方式：

客户端使用：

```
message_id
```

去重。

---

# 五、多连接用户同步

一个用户可能有多个连接：

```
Desktop
Mobile
Web
```

规则：

广播必须发送到：

```
user_id -> 所有 conn_id
```

---

## 5.1 read_cursor 更新

多个设备可能同时 mark_read。

更新 SQL 必须使用：

```
greatest(old_seq, new_seq)
```

示例：

```sql
update read_cursors
set last_read_seq = greatest(last_read_seq, $1)
```

这样可以防止：

```
已读回退
```

---

# 六、消息乱序防护

聊天室 UI 只允许按：

```
seq_in_channel
```

排序。

禁止按：

* message_id
* created_at

因为：

```
时间戳可能不严格单调
```

---

# 七、fetch_history 一致性

历史消息查询必须：

```
order by seq_in_channel desc
```

返回给客户端前：

```
reverse
```

这样客户端可以直接 append。

---

# 八、并发修改规则

必须遵守：

| 对象            | 唯一写入位置              |
| ------------- | ------------------- |
| Connection 状态 | Connection Actor    |
| 在线连接表         | Gateway Hub         |
| 消息 seq        | MessageService + DB |
| read_cursor   | ReadService         |

禁止跨模块修改。

---

# 九、服务端重启恢复

服务端重启后：

允许丢失：

* 在线连接
* in-memory 状态

不允许丢失：

* messages
* seq_in_channel
* read_cursors

恢复方式：

```
客户端 reconnect
fetch_history
```

---

# 十、消息最终一致性模型

系统采用：

```
DB 强一致
广播 最终一致
客户端 去重
```

因此必须保证：

* message_id 全局唯一
* seq_in_channel 单调

---

# 十一、日志必须记录

以下事件必须记录：

* message_created
* message_dedup_hit
* broadcast_failure
* reconnect

日志必须包含：

```
user_id
channel_id
message_id
seq_in_channel
req_id
```

---

# 十二、严禁破坏的系统不变量

以下规则属于 **系统不变量**：

1. message_id 全局唯一
2. seq_in_channel 单调递增
3. (channel_id, seq_in_channel) 唯一
4. read_cursor 不允许回退
5. message_dedup 保证幂等

任何代码修改不得破坏以上规则。

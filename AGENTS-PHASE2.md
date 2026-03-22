# AGENTS-PHASE2.md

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
set last_read_seq_in_channel = greatest(last_read_seq_in_channel, $1)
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

---

# Phase 2 设计与协议 V2

## 1 总原则

- 不破坏 MVP 兼容性
- 能力协商启用，不默认开启
- 可降级、可回退

## 2 能力清单（Phase 2）

- resume / ack / delivery_seq / replay
- outbox
- presence / typing
- attachments
- 多节点 fanout

## 3 能力协商

- hello/ready 阶段协商 capabilities
- 协议版本与能力分离
- 未协商成功即视为不支持

## 4 resume / ack / replay 语义

- resume 需 session_id
- ack 单调递增，使用 greatest(old, new)
- replay 仅在 buffer 有效期内
- resume 失败需明确错误码并回退到 identify + fetch_history

## 5 delivery_seq 约束

- per-session 单调递增
- 不建议全局 delivery_seq

## 6 outbox 方向

- user_outbox 或 session_outbox
- 业务事实与投递事实分离
- replay 依赖 outbox

## 7 presence / typing

- presence 为软状态
- typing 不持久化、不 replay

## 8 attachments

- 上传与消息创建解耦
- 需要附件状态机
- 限制大小与类型

## 9 多节点 fanout

- 先写库，再跨节点投递
- replay 数据不可仅存单节点内存

## 10 错误码扩展建议

- 41xx resume/ack
- 42xx attachments
- 43xx presence/typing
- 44xx cluster/delivery

---

# Protocol V2 要点（WebSocket）

## 1 Envelope V2

- `v` 字段标识协议版本
- 保留 `ClientEnvelope` / `ServerEnvelope` 分离
- 新字段：`delivery_seq`、`session_id`

## 2 新增 op

- client -> server：`resume`、`ack`
- server -> client：`resumed`、`replay`

## 3 Session

- identify 成功返回 `session_id`
- client 保存 `session_id` 与 `last_delivery_seq`

## 4 Replay

- `last_delivery_seq < current` 触发 replay
- replay 按 `delivery_seq` 升序

## 5 降级策略

- client 不支持 V2：禁用 resume/ack/replay
- server 不支持 V2：仅使用 V1 行为

---

# 项目后期与完成后（运维/部署/监控/安全）

以下内容属于 **项目后期与完成后** 的计划，MVP 与 Phase 1 不引入。

## 运维与部署（细化）

- 环境分层：`dev / staging / prod`，严格配置隔离
- 配置管理：环境变量 + 配置文件（禁止把密钥入库/入 Git）
- 密钥管理：定期轮换、权限最小化、审计可追踪
- 数据库迁移：先备份再迁移，失败可回滚
- 发布策略：灰度/蓝绿发布，可快速回退
- 备份策略：全量 + 增量，定期演练恢复
- 资源规划：CPU/内存/连接数容量预估，提前压测

## 监控与告警（细化）

- 指标：
  - HTTP：QPS、P99 延迟、5xx/4xx 比例
  - WS：在线连接数、断线率、重连率
  - DB：连接池占用、慢查询、事务耗时
  - 业务：message_dedup 命中率、send_message 失败率
- 日志：
  - 结构化日志，包含 `req_id/user_id/channel_id/message_id/seq_in_channel`
  - 日志分级与采样策略（避免刷屏）
- 告警：
  - 延迟异常、错误率突增、DB 连接池耗尽
  - 关键表写入失败或迁移失败
- 可视化：关键看板（实时流量、错误、连接、DB）

## 安全（细化）

- 身份与权限：
  - JWT 过期与刷新策略
  - 最小权限数据库账号（分读写）
- 访问控制：
  - IP/用户维度的速率限制
  - 重要接口审计日志
- 数据保护：
  - 敏感字段脱敏
  - 备份数据加密
- 安全运营：
  - 异常行为检测
  - 安全事件响应预案

## 可能用到的软件（按先后顺序与必要性）

1. PostgreSQL（自建或云托管）。必要性：必需。阶段：上线前。
2. Docker 或 Docker Compose（择一）。必要性：强烈建议。阶段：内测到生产过渡。
3. 反向代理/网关：Nginx 或 Caddy（择一）。必要性：强烈建议。阶段：对外提供服务前。
4. Prometheus + Grafana。必要性：建议。阶段：开始承载真实用户前。
5. 结构化日志方案：Loki 或 ELK（择一）。必要性：建议。阶段：开始承载真实用户前。
6. Alertmanager。必要性：建议。阶段：开始承载真实用户前。
7. 密钥管理：Vault 或云厂商 Secrets Manager（择一）。必要性：建议。阶段：进入生产环境后。
8. Kubernetes 或 Envoy（择一）。必要性：按规模可选。阶段：多节点与高可用需求出现后。

## 按部署范围的必要操作与组件

1. 单机测试部署
- 必要操作：本地运行、基础配置、数据库初始化、基础日志
- 可能用到的软件：PostgreSQL、本地日志查看工具

2. 局域网联机部署
- 必要操作：内网可访问的服务启动、固定端口、基础权限与防火墙策略
- 可能用到的软件：PostgreSQL、Nginx/Caddy（反向代理）、Docker 或 Docker Compose

3. 公网联机部署
- 必要操作：域名与证书、TLS、限流、基础告警、日志留存
- 可能用到的软件：Nginx/Caddy、Prometheus + Grafana、Loki/ELK、Alertmanager

4. 分布式部署
- 必要操作：多节点扩展、滚动发布、服务发现、集中配置与密钥管理
- 可能用到的软件：Kubernetes、Envoy（或云厂商负载均衡）、Vault/Secrets Manager

## 可执行清单（按部署范围）

说明：`aa.md` 表格中出现的验收项必须严格使用其“你设定的目标”值；未出现在 `aa.md` 的量化指标保持本清单中的数值要求。

单机测试部署
- 初始化数据库并执行迁移
- 验收标准/输出物：`sqlx migrate run` 成功；关键表（users/guilds/channels/messages/read_cursors）存在；无错误级别日志
- 配置 `DATABASE_URL` 与基础运行参数
- 验收标准/输出物：服务启动成功；启动耗时 < 30s；退出码为 0
- 启动服务并完成健康检查
- 验收标准/输出物：健康检查连续 3 次返回 200；平均响应 < 200ms
- 验证基础 API（登录/发消息/拉历史/已读）
- 验收标准/输出物：`/api/login`、`/api/channels/:id/messages`、`/api/channels/:id/read` 连续 10 次返回 2xx；读回数据与写入一致
- 记录启动日志与错误日志
- 验收标准/输出物：日志含启动完成标记；无 panic；error 级别日志为 0

局域网联机部署
- 固定服务端口并开放内网访问
- 验收标准/输出物：同网段 2 台以上客户端可访问；P95 响应 < 300ms
- 配置反向代理基础转发
- 验收标准/输出物：通过代理访问成功；`X-Forwarded-For` 与 `X-Request-Id` 正确透传
- 设置最小化防火墙规则
- 验收标准/输出物：仅开放业务端口与管理端口；其余端口拒绝连接
- 验证多客户端同时连接与消息广播
- 验收标准/输出物：10 个并发客户端广播一致；端到端延迟 P95 < 500ms
- 记录访问日志与错误日志
- 验收标准/输出物：每个请求具备 `req_id`；可追溯 user_id 与 channel_id

公网联机部署
- 绑定域名并配置 TLS 证书
- 验收标准/输出物：HTTPS 正常；证书剩余有效期 > 14 天；TLS 版本 >= 1.2
- 设置限流与基础安全策略
- 验收标准/输出物：超过阈值请求返回 429；恶意请求被拒绝且记录审计日志
- 打通监控与告警（至少错误率与延迟）
- 验收标准/输出物：仪表盘可见；当 5xx > 1% 或 P99 > 1s 触发告警
- 开启日志留存并设置保留周期
- 验收标准/输出物：日志可查询；保留周期 >= 7 天；日志滚动正常
- 验证公网访问与重连可靠性
- 验收标准/输出物：公网访问可用性 >= 99%；断线重连后 30s 内可拉取历史

分布式部署
- 建立多节点部署与滚动发布流程
- 验收标准/输出物：滚动发布期间可用性 >= 99.5%；无请求整体失败
- 配置负载均衡与服务发现
- 验收标准/输出物：节点间流量分配偏差 < 20%；新节点 60s 内加入流量
- 引入集中化配置与密钥管理
- 验收标准/输出物：配置集中修改 5 分钟内生效；密钥可无停机轮换
- 打通跨节点监控与日志聚合
- 验收标准/输出物：可按节点/实例过滤；查询响应 < 3s
- 验证节点故障下的可用性
- 验收标准/输出物：单节点故障时服务可用性 >= 99%；错误率不超过 2%


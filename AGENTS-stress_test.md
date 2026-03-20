# AGENTS-stress_test.md

## 目标

本文件用于定义当前项目的压力测试方案，重点验证第一版聊天 MVP 在真实数据库下的承载能力。

当前阶段的核心目标不是验证 WebSocket 主链路，而是验证已经实现的 HTTP + PostgreSQL 聊天闭环是否能支撑中小规模上线，并识别瓶颈位置。

重点关注：

- 1000 活跃用户分散在不同 guild / channel 聊天时是否稳定
- 消息发送、历史拉取、已读同步是否可持续运行
- 瓶颈是在应用层、连接池、数据库，还是单频道热点写入

---

## 当前实现前提

当前代码中，真正已实现并可压测的是 HTTP 聊天链路：

- `POST /api/login`
- `GET /api/channels/:id/messages`
- `POST /api/channels/:id/messages`
- `POST /api/channels/:id/read`

当前 `ws/` 仍是 skeleton，尚未打通 `identify / send_message / fetch_history / mark_read` 的 WebSocket 主链路，因此当前压测不以 WS 为主。

---

## 脚本目录约定

压测相关文件统一放在 `scripts/` 下，但需要按职责拆分，避免把造数、启动、压测入口混在一起。

建议目录结构：

```text
scripts/
├─ stress/
│  ├─ README.md
│  ├─ env/
│  │  ├─ local.example.env
│  │  └─ test.example.env
│  ├─ seed/
│  │  ├─ seed_baseline.*
│  │  ├─ seed_hot_channels.*
│  │  └─ reset_stress_data.*
│  ├─ k6/
│  │  ├─ smoke.js
│  │  ├─ dispersed_chat.js
│  │  ├─ hot_channels.js
│  │  ├─ read_heavy.js
│  │  └─ write_heavy.js
│  ├─ sql/
│  │  ├─ inspect_pool.sql
│  │  ├─ inspect_locks.sql
│  │  ├─ inspect_tps.sql
│  │  └─ inspect_slow_paths.sql
│  └─ run/
│     ├─ smoke.ps1
│     ├─ baseline.ps1
│     ├─ target_1000.ps1
│     ├─ hotspot.ps1
│     └─ soak.ps1
```

目录职责约定：

- `scripts/stress/seed/`
  - 只负责造数、清理数据、重建测试基线
- `scripts/stress/k6/`
  - 只放 k6 场景脚本，不混入数据库初始化逻辑
- `scripts/stress/sql/`
  - 只放观测数据库状态的 SQL，不放业务迁移
- `scripts/stress/run/`
  - 只放执行入口，用来串联“启动前检查、造数、运行压测、采集结果”
- `scripts/stress/env/`
  - 只放压测环境变量样例，不放真实密码

命名约定：

- 文件名使用小写字母 + 下划线
- 文件名直接体现压测模型和阶段
- 避免使用 `test.ps1`、`run.ps1` 这种没有语义的信息名

与现有脚本的关系：

- 现有 `scripts/http_smoke_test.ps1`、`scripts/http_smoke_test.bat` 可以保留
- 如果后续继续维护压测脚本，建议逐步迁移到 `scripts/stress/` 目录下

---

## 当前可配置入口

### 已有入口

- `.env` 中的 `DATABASE_URL`
- `.env` 中的 `DATABASE_URL_TEST`
- 启动参数 `--database-url`
- 启动参数 `--database-url-test`
- 启动参数 `--listen`

### 当前缺失的正式入口

以下能力目前没有正式配置入口，若后续要做高并发验证，建议补齐：

- `DB_MAX_CONNECTIONS`
- `DB_MIN_CONNECTIONS`
- `DB_ACQUIRE_TIMEOUT_MS`
- `DB_IDLE_TIMEOUT_SECS`
- `DB_MAX_LIFETIME_SECS`
- HTTP request timeout
- 数据库 statement timeout
- 限流 / 背压配置
- WebSocket 心跳 / 超时配置

### 当前数据库连接现状

当前数据库连接使用 `sqlx::PgPool::connect_lazy(...)`，未显式设置连接池大小、获取超时、空闲超时、生命周期等参数。现阶段压测结果会明显受到默认池配置影响。

---

## 主要性能风险判断

### 1. 每次发送消息存在多次数据库往返

当前 `send_message` 流程包含：

1. 校验频道存在
2. 校验成员关系
3. 可选校验 `reply_to_message_id`
4. 查询幂等记录
5. 分配 `seq_in_channel`
6. 插入 `messages`
7. 插入 `message_dedup`

因此一次发消息不是单 SQL 写入，而是多次数据库访问。

### 2. 热点频道存在单行竞争风险

`seq_in_channel` 通过 `channel_sequences` 为每个频道分配。  
不同频道之间可以并行，但同一频道高频发言时，会在同一行上产生竞争。

### 3. 已读同步会额外制造写压力

`mark_read` 当前直接写 `read_cursors`，如果客户端同步过于频繁，会增加数据库写放大。

### 4. 当前还没有连接池和超时调优入口

如果压测中出现排队、请求抖动或超时，先到上限的很可能不是 PostgreSQL 本身，而是默认连接池和应用层等待。

---

## 压测范围

本轮压测只覆盖当前已经落地的聊天核心接口：

- 登录：`POST /api/login`
- 发消息：`POST /api/channels/:id/messages`
- 拉历史：`GET /api/channels/:id/messages?before_seq=&limit=`
- 已读同步：`POST /api/channels/:id/read`

不纳入本轮主测试：

- WebSocket 主链路
- resume / ack / replay
- presence / typing
- 附件、编辑、删除

---

## 压测模型

### 模型 A：分散聊天模型

这是当前最重要的目标模型，对应“1000 人在不同社群不同频道聊天”。

建议数据规模：

- 1000 用户
- 100 个 guild
- 500 个 channel
- 每频道 2 到 10 人
- 用户只在自己可访问的频道里活动

请求行为建议：

- 70% 拉历史
- 20% `mark_read`
- 10% 发消息

消息频率建议：

- 普通活跃用户：每 20 到 60 秒 1 条
- 较活跃用户：每 5 到 10 秒 1 条

### 模型 B：热点频道模型

用于验证单频道热点写入和 `channel_sequences` 竞争。

建议数据规模：

- 1000 用户中抽 200 人
- 集中在 5 个频道
- 每频道保持持续高频发言

请求行为建议：

- 50% 发消息
- 30% 拉历史
- 20% `mark_read`

目标是逐步抬高每频道每秒消息数，观察写入冲突、延迟和排队增长。

### 模型 C：读多写少模型

接近真实聊天客户端空闲浏览场景。

请求行为建议：

- 90% 拉历史
- 8% `mark_read`
- 2% 发消息

### 模型 D：写压模型

用于验证发送消息主路径的上限。

请求行为建议：

- 60% 发消息
- 20% 拉历史
- 20% `mark_read`

---

## 压测阶段

### 1. 冒烟阶段

目标：

- 验证压测脚本正确
- 验证鉴权、成员关系、频道权限、数据准备是否正确

建议参数：

- 20 到 50 并发用户
- 持续 5 分钟

### 2. 基线阶段

目标：

- 建立单机环境下的稳定性能基线
- 初步观察数据库连接数、CPU、慢查询

建议参数：

- 200 活跃用户
- 持续 15 分钟

### 3. 目标负载阶段

目标：

- 直接验证“1000 活跃用户分散聊天”是否稳定

建议参数：

- 1000 活跃用户
- 优先采用模型 A
- 持续 30 分钟

### 4. 峰值阶段

目标：

- 找出容量拐点，而不是维持稳定

建议参数：

- 从 1000 逐步抬高到 1500、2000
- 每档持续 10 到 15 分钟

### 5. 长稳阶段

目标：

- 观察连接泄漏、慢查询累积、数据库膨胀、错误率漂移

建议参数：

- 500 活跃用户
- 持续 2 到 4 小时

---

## 数据准备要求

压测前必须先完成造数，不要在压测流程里混入大量建 guild / 建 channel 操作。

建议准备：

- 1000 个用户
- 100 个 guild
- 500 个 channel
- 合理的 guild_members / channel_members 关系
- 每个频道预灌 200 到 1000 条历史消息

预灌历史消息的目的：

- 避免只压到空表路径
- 让 `fetch_history` 能反映真实索引和分页行为
- 让 `mark_read` 有真实的游标更新语义

---

## 造数约定

### 总原则

造数必须满足“可重复、可清理、可区分、可扩容”四个要求。

- 可重复：同一套脚本重复执行后，数据结构应稳定
- 可清理：能只清理压测数据，不影响正常开发数据
- 可区分：压测数据要有统一命名前缀或标签
- 可扩容：能从 100 用户平滑扩展到 1000、5000 用户

### 造数范围

造数脚本至少要覆盖：

- users
- guilds
- guild_members
- channels
- channel_members
- messages
- channel_sequences
- read_cursors

### 数据标识约定

为了便于清理和排查，所有压测数据建议带统一前缀：

- 用户名：`stress_user_000001`
- guild 名称：`stress_guild_0001`
- channel 名称：`stress_channel_0001`
- 客户端消息 ID：`stress-{user_id}-{counter}`

如果后续增加专用说明字段或 metadata，也应带 `stress` 标记。

### 用户与频道分配约定

分散模型建议使用固定映射，避免每次压测分布完全不同导致结果不可比较。

建议规则：

- 每个用户固定属于 1 到 3 个 guild
- 每个 guild 固定包含 3 到 8 个频道
- 每个用户固定加入 2 到 10 个可访问频道
- 每轮压测尽量复用同一份成员关系

热点模型建议单独造数，不和分散模型混用：

- 专门准备少量热点频道
- 热点频道成员集合固定
- 保证每次回归测试打到同一批热点对象

### 历史消息预灌约定

每个频道在正式压测前预灌历史消息：

- 基线建议：每频道 200 条
- 更接近真实场景：每频道 1000 条
- 热点频道可提升到每频道 5000 条

预灌要求：

- 保证 `seq_in_channel` 连续递增
- `author_id` 来自真实成员集合
- `client_msg_id` 保持唯一
- 可以按固定模板生成 `content`，但应保留一定长度差异

### 已读游标准备约定

为了让 `mark_read` 更接近真实场景，建议预置部分读游标：

- 约 30% 用户在所属频道有已有 `read_cursors`
- 约 70% 用户无已有游标，模拟首次进入频道

这样可以同时覆盖 insert 和 update 两条路径。

### 清理约定

压测数据清理必须是可控的，禁止使用无条件全表清空。

建议清理策略：

- 仅删除带 `stress_` 前缀的 guild / channel / user
- 通过外键级联删除关联成员、消息、游标、去重记录
- 清理脚本和造数脚本分离，不要合并在一个入口里

### 扩容约定

造数脚本至少支持以下参数化输入：

- 用户数
- guild 数
- 每 guild 频道数
- 每频道成员数范围
- 每频道预灌消息数
- 热点频道数
- 热点频道成员数

建议脚本参数示例：

- `user_count`
- `guild_count`
- `channels_per_guild`
- `members_per_channel_min`
- `members_per_channel_max`
- `messages_per_channel`
- `hot_channel_count`

### 与现有测试 seed 的关系

当前 `tests/` 中已经有一些小规模 `seed_*` 辅助函数，这些适合接口测试和回归测试，但不适合作为正式压测造数入口。

正式压测造数应满足：

- 支持批量数据
- 支持重复执行
- 支持清理
- 支持分散模型与热点模型切换

不要直接把 `tests/` 中的临时 seed 逻辑照搬成压测脚本。

---

## 关键指标

### 应用层指标

- RPS
- 成功率
- 错误率
- 超时率
- p50 / p95 / p99 延迟

### 数据库层指标

- CPU 使用率
- 活跃连接数
- 等待中的连接数
- TPS
- 慢查询数量
- 锁等待时间
- 行级冲突情况

### 业务正确性指标

- `send_message` 是否成功返回
- `messages(channel_id, seq_in_channel)` 是否保持唯一
- `seq_in_channel` 是否连续、是否出现异常跳变
- `message_dedup` 是否按 `(user_id, client_msg_id)` 生效
- `mark_read` 是否保持单调递增

---

## 重点观察点

### 1. `channel_sequences` 是否成为热点

如果模型 B 下延迟明显抬升、数据库锁等待增加，优先怀疑单频道 `channel_sequences` 行竞争。

### 2. 默认连接池是否过小

如果数据库 CPU 不高，但应用延迟和超时先上升，应优先检查连接池等待和连接数量不足。

### 3. 历史消息查询是否稳定命中索引

`fetch_history` 依赖 `channel_id + seq_in_channel` 的分页能力。  
若随着数据规模增大延迟明显抬升，需要检查索引命中和 SQL 执行计划。

### 4. 已读同步是否过频

如果 `mark_read` 被客户端高频调用，它可能在“看起来不重”的场景里制造大量额外写入。

---

## 建议压测工具

### 首选：k6

适合当前 HTTP 接口压测，优点是：

- 脚本化用户行为简单
- 易于组织登录、发消息、拉历史、mark_read 混合流量
- 易于拆分分散模型和热点模型

### 备选：Locust

如果需要更灵活的用户状态管理和复杂频道分配逻辑，可以使用 Locust。

### 当前不建议优先做的内容

暂不建议先引入 WebSocket 压测工具，因为当前 WS 业务路径尚未打通，结果没有代表性。

---

## 判定标准

在“1000 活跃用户分散聊天”的目标负载下，建议以如下标准作为 MVP 稳定性门槛：

- 错误率 < 0.1%
- `POST /api/channels/:id/messages` 的 p95 < 200ms
- `POST /api/channels/:id/messages` 的 p99 < 500ms
- `GET /api/channels/:id/messages` 的 p95 < 150ms
- 无明显连接池等待堆积
- 无唯一约束冲突泛滥
- 无 `seq_in_channel` 异常
- 无读游标回退

如果模型 A 能稳定满足以上标准，可认为当前单机 MVP 对“1000 人分散聊天”是有把握的。

---

## 执行顺序建议

建议严格按以下顺序推进：

1. 先补造数脚本，准备用户、guild、channel、成员关系和历史消息
2. 先跑冒烟阶段，确认脚本和权限无误
3. 再跑基线阶段，建立单机数据
4. 再跑 1000 活跃用户的分散模型
5. 最后跑热点模型和峰值模型，专门找瓶颈

---

## 后续建议

如果压测结果不理想，优先检查和补齐以下能力：

1. 为 `sqlx::PgPool` 增加正式配置入口：
   - `max_connections`
   - `min_connections`
   - `acquire_timeout`
   - `idle_timeout`
   - `max_lifetime`
2. 为 HTTP 层增加请求超时与基础限流
3. 对热点频道重点观察 `channel_sequences` 的竞争情况
4. 在压测前后保留数据库统计信息和慢查询日志

在当前阶段，不建议因为压测结果直接跳到分布式 fanout、Kafka、resume/outbox 等二阶段设计。应先把单机 MVP 的连接池、超时、索引、热点竞争问题看清楚。

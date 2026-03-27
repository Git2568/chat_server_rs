# AGENTS-current.md

## 当前进度概览

### 已接入真实 DB 的能力

- 认证：注册 / 登录（JWT）
  - 当前为“注册即激活”
- guild：按成员关系查询，支持创建 / 删除
  - 支持社群搜索（名称 / Tag / 热门话题 / 社群 ID / 创始人名称）
  - 支持 guild tags CRUD
  - 支持 guild hot topics CRUD
- channel：按 guild 或用户可访问关系查询
  - 支持 guild 内创建频道
  - 支持独立频道创建 / 删除
- channel_members：加入 / 退出（当前仅允许本人）
- messages：发送 / 拉取
  - 已包含 `client_msg_id` 幂等
  - 已包含 `seq_in_channel` 分配
  - 已包含 `reply_to_message_id` 同频道校验
- read_cursors：`mark_read`（含成员校验）
- users：支持读取和更新“自己的资料”
  - `GET /api/me`
  - `GET /api/users/me`
  - `PATCH /api/me`

### HTTP 当前已支持

- `POST /api/register`
- `POST /api/login`
- `GET /api/me`
- `GET /api/users/me`
- `PATCH /api/me`
- `GET /api/guilds`
- `POST /api/guilds`
- `GET /api/discover/guilds/search?q=&limit=&cursor=`
- `GET /api/guilds/:id/tags`
- `POST /api/guilds/:id/tags`
- `PATCH /api/guilds/:id/tags`
- `DELETE /api/guilds/:id/tags`
- `GET /api/guilds/:id/hot-topics`
- `POST /api/guilds/:id/hot-topics`
- `PATCH /api/guilds/:id/hot-topics`
- `DELETE /api/guilds/:id/hot-topics`
- `DELETE /api/guilds/:id`
- `POST /api/guilds/:id/leave`
- `GET /api/guilds/:id/channels?channel_type=`
- `POST /api/guilds/:id/channels`
- `GET /api/channels`
- `POST /api/channels`
- `GET /api/channels/:id`
- `DELETE /api/channels/:id`
- `POST /api/channels/:id/members`
- `POST /api/channels/:id/members/leave`
- `GET /api/channels/:id/messages?before_seq=&limit=`
- `POST /api/channels/:id/messages`
- `POST /api/channels/:id/read`

### 协议 / protocol 当前状态

- 已完成一轮“聊天 MVP 导向”的协议整理
- 明确了 MVP 主链路实际支持的 op：
  - client：`identify` / `heartbeat` / `send_message` / `fetch_history` / `mark_read`
  - server：`hello` / `ready` / `heartbeat_ack` / `message_created` / `history_chunk` / `read_updated` / `error`
- 预留但暂不进入 MVP 主链路的 op / event 仍保留结构：
  - `resume` / `resumed`
  - `presence_updated`
  - `user_typing`
  - `join_channel` / `leave_channel`
- 协议共享模型已对齐聊天核心术语：
  - `MessageView` 使用 `seq_in_channel`
  - `SendMessageReq` 包含 `client_msg_id` / `reply_to_message_id`
  - `ChannelView` 增加 `guild_id`
  - 协议中的 ID 统一为数值型（`u64` / `UserId`）
- JSON 示例已重新生成
- 协议示例测试已通过

### 错误码与校验

- HTTP / WS 共用 `ErrorCode`
- 注册默认写入 `account_status = 1`（active）
- `client_msg_id` 已强制必填，并增加格式 / 长度校验
- `reply_to_message_id` 已增加“同频道”校验
- `PATCH /api/me` 已增加输入校验：
  - `display_name`：去首尾空白、非空、长度限制、拒绝控制字符
  - `avatar_url`：去首尾空白、长度限制、仅允许 `http/https`、拒绝控制字符
- guild tags 输入校验：
  - trim 后非空
  - 长度限制 `1..64`
- guild hot topics 输入校验：
  - trim 后非空
  - 长度限制 `1..100`
- 用户资料更新使用参数化 SQL，避免注入风险

### 测试与工程状态

- 协议示例测试已通过：`protocol_examples_match_expected_fields`
- `cargo check` 当前通过
- `cargo test` 当前通过
- WebSocket 仍为 skeleton，尚未打通业务主链路
- Phase2 / V2 结构仍仅保留协议形状，未进入业务实现
- migrations 已包含 `0001_init.sql` 与后续增量迁移
  - 已增加 guild 搜索 / tags / hot topics 相关迁移
- 二进制名称为 `chat-server-rs`

## 当前判断

项目主线仍应优先保证 Chat MVP 与 WS 主链路，但 guild 发现能力已经进入第一批可用状态：

- 社群搜索已可用
- Tag / 热门话题已支持手工维护
- 搜索已支持游标分页

当前“热门话题”仍是手工维护词条，不是从消息自动抽取。

当前最重要的未完成部分不是 HTTP 边角，而是：

1. `MessageService` 与 `protocol::MessageView` 的最终对齐
2. WebSocket 主链路打通
3. 以 `identify / send_message / fetch_history / mark_read` 为核心的端到端闭环
4. guild 管理员及以上的频道 / 元数据管理权限模型进一步细化
5. 热门话题从“手工维护”演进到“自动生成”

## 短期计划（下一阶段）

### 1. 打实 Chat 核心服务层

- 对齐 `MessageService` 的输入 / 输出到当前 `protocol` 结构
- 明确 `send_message` 返回结构与 fanout 结构
- 统一 `fetch_history` 的分页语义与 `before_seq` / `limit`
- 明确 `mark_read` 的协议语义统一使用 `last_read_seq_in_channel`

### 2. 打通 WS MVP 主链路

- server -> client：`hello`
- client -> server：`identify`
- client -> server：`heartbeat`
- client -> server：`send_message`
- client -> server：`fetch_history`
- client -> server：`mark_read`
- server -> client：`ready`
- server -> client：`heartbeat_ack`
- server -> client：`message_created`
- server -> client：`history_chunk`
- server -> client：`read_updated`

### 3. 补齐围绕 Chat 的测试

- `MessageService` 单测
- `fetch_history` / `mark_read` 语义测试
- WS identify / send_message / fetch_history / mark_read 路径测试
- 协议 JSON 示例继续作为回归基线

### 4. 社群发现能力继续收敛

- Tag / 热门话题的大小写归一化、重复词去重策略
- 搜索结果补充 `member_count` / `is_joined`
- 搜索游标从当前 `score:id` 继续收敛为更稳定的分页契约
- guild 元数据写权限从 owner / super admin 进一步扩展到管理员角色模型

基于当前已完成的 discover 数据库升级，下一步需要优先接上的接口为：

- `GET /api/discover/guilds/search`
  - 返回补齐后的 discover 字段：
  - `description`
  - `avatar_url`
  - `banner_url`
  - `member_count`
  - `is_joined`
  - `join_mode`
- `GET /api/discover/guilds/:id`
  - 返回 discover 详情页所需字段：
  - guild 基础资料
  - `founder_name`
  - `tags`
  - `hot_topics`
  - `member_count`
  - `active_user_count_7d`
  - `message_count_7d`
  - `is_joined`
  - `join_mode`
- `GET /api/discover/guilds/featured`
  - 作为发现首页推荐列表
  - 初期可基于 `discover_weight` + `guild_stats` 排序
- `GET /api/discover/guilds/trending`
  - 作为热门社群列表
  - 初期可基于 `discover_score` / `active_user_count_7d` / `message_count_7d`
- `GET /api/discover/guilds/by-tag?tag=&cursor=&limit=`
  - 按 tag 浏览 discover 社群
- `GET /api/discover/guilds/by-category?category_id=&cursor=&limit=`
  - 按 category 浏览 discover 社群
- `PATCH /api/admin/guilds/:id/discover-status`
  - 管理 discover 上下架：
  - `draft / published / hidden / banned`
- `PATCH /api/admin/guilds/:id/discover-weight`
  - 管理 discover 人工权重
- `PATCH /api/admin/guilds/:id/discover-profile`
  - 管理 discover 展示资料：
  - `description`
  - `banner_url`
  - `is_discoverable`
  - `join_mode`

同时需要补的配套逻辑：

- `create_guild` 后初始化 discover 主字段与 `guild_stats`
- `join_guild` / `leave_guild` 联动更新 `guild_stats.member_count`
- guild tag / hot topic / owner display_name 变更时同步刷新 `guild_search_docs`
- search / featured / trending / by-tag / by-category 统一使用 discover 准入条件：
  - `is_discoverable = true`
  - `discover_status = published`
- 后续增加定时任务或批处理，维护：
  - `active_user_count_7d`
  - `message_count_7d`
  - `join_count_7d`
  - `discover_score`

### 5. 后续模块：热门话题自动生成（设计方向，暂未实现）

模块定位：

- 该能力单独视为一个后续模块：`HotTopicGenerator`
- 当前不进入 HTTP / WS 主链路
- 当前已实现的 `guild_hot_topics` CRUD 仅作为手工维护与未来自动生成结果的承载层

目标：将当前“手工维护的 hot topics”逐步升级为“基于消息内容自动抽取并聚合”的结果，但不阻塞现有可用接口。

建议分阶段推进：

1. 数据准备

- 从数据库拉取一定时间窗口内的消息
- 时间窗口按社群活跃度调节
- 过滤无效内容：
  - 系统消息
  - 过短消息
  - 纯表情 / 无语义消息
- 如果后续引入点赞 / 回复计数，可将其作为额外权重

2. 文本处理

- 中文分词：优先评估 `jieba-rs`
- 去除停用词
- 统计词频

3. 热度计算

- 先定义基础热度公式
- 再将关键词聚合到话题层
- 话题热度由关键词热度累加得到

4. 话题聚类

- 方案 A：TF-IDF + 短语提取
  - 用于提取更有意义的短语 / 主题词
- 方案 B：Embedding + 聚类
  - 用向量相似度将近义表达聚到同一话题

实现约束：

- 第一阶段不要在消息发送主事务中同步计算话题
- 优先做异步批处理 / 定时任务
- 自动生成结果先回填到 `guild_hot_topics`
- 保留手工维护接口，避免自动算法不稳定时无法运营修正
- 模块边界建议：
  - 输入：messages / guild / channel 基础数据
  - 输出：结构化 `guild_hot_topics`
  - 不直接耦合 WebSocket 投递层

## 暂不推进的内容

以下内容目前都不要进入主路径：

- `resume / resumed / ack / replay`
- `presence / typing` 真实业务实现
- “查看他人资料”接口
- 开发者调试开关 / settings 分层
- 用户状态系统（在线 / 忙碌 / 离开 / 离线 / ban）
- 附件、编辑、删除、分布式 fanout

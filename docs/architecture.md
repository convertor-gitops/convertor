# Convertor 需求推演、编排管线与一期交付契约

本文承接 [principles.md](principles.md) 的第一性原理，固化从用户真实使用时间线推导出的核心目标、统一可插拔编排管线（Pipeline）、第一期客户端支持边界与推荐工作流，以及对外交付的 6 个订阅 API 契约。

---

## 1. 核心目标与 `t0 -> t1` 用户生命周期推演

### 1.1 唯一核心目标

> **一次定好编排意图，后续上游发生节点增删、改名、换编号时，让用户免动手，终端配置自动适应上游变更。**

**反事实基准**：假如上游节点池永久不变，用户在首次拿到配置后于本地手动编辑一次即可长期使用，无需持续在线的编排器。Convertor 的存在完全是为了自动消化 `t0` 之后的持续上游变更。

### 1.2 `t0`（首次接入订阅）：保下限、拉上限

- **保下限（开箱即用）**：对不想折腾分组或分流的用户（极端情况如仅填入单一订阅源、零编排条件），必须确保产出一份结构完整、分流保底可用的配置——单源近乎原样直通，多源执行去中间兜底后追加唯一末尾兜底的最小惊讶结构合并。
- **拉上限（深度定制）**：对有编排诉求的用户，支持多订阅源与自建节点汇聚、按特征打标分组、按个人意图编排分流规则。

### 1.3 `t1`（上游变更二次拉取）：阻断级联失效

无编排器时，`t1` 更新节点池会陷入两难：

1. **整包重拉上游**：节点池虽更新，但用户在 `t0` 修改的宿主设置、自定义组与分流规则被上游覆盖冲毁。
2. **仅换节点池**：节点增删改名会触发连锁崩塌——节点池变动 ➔ 写死旧节点名或脆弱编号正则的**策略组失配** ➔ 依赖策略组的**分流规则断裂**。

**破局机制**：以**「策略组」作为吸收动态变化的秩序边界**——对下按稳定的节点特征条件动态吸纳新节点、淘汰失效节点；对上以恒定组名承接分流规则；再配合各客户端原生的自动更新机制，在 `t1` 免人工干预完成同步。

---

## 2. 统一可插拔编排管线（Pipeline）与编排公理

### 2.1 宏观 `Plan`、按端取源解耦与流水线模型

前端编辑和保存方案以 [Plan 编排模型与 JSON 契约](plan.md) 及其[完整示例](plan-example.json)为准。

- **编排层客户端无关，取源与编码按 `client` 分派**：
  - 前端工作台构造并编码进 URL 的宏观 `Plan` 包含：**逻辑订阅源声明（含源级预处理配置） + 自建节点 + 编排规则（标签、策略组、分流规则）**。
  - 每个逻辑订阅源（`Source`）拥有统一的逻辑身份、名称、节点前缀和源级排除条件。打标、分组和分流声明跨三端复用。
  - 借用上游规则的顺序和目标覆盖由 [`rules.members`](plan.md#ruleplan) 表达。需要按上游策略和参数分桶时，先在 [`automatic_rule_sets`](plan.md#automaticrulesetplan) 声明来源范围与分桶方式。来源页的快捷操作和规则页编辑同一份声明。
  - 针对「上游 `sub_url` 与客户端强相关（不同格式参数、UA 识别及 Snell / VLESS 等专有协议差异）」的客观事实，`Source` 内部将物理取源入口建模为按 `client`（`surge` | `shadowrocket` | `mihomo`）分行的链接表（每端至多一条 URL，可选配置自定义 `User-Agent`［缺省跟随请求目标客户端标准 UA］、附加 `Query` 参数与 `Basic Auth`）。请求某 `client` 时仅拉取各源对应客户端的链接，实现**同客户端原生源进 ➔ 客户端无关语义编排 ➔ 同客户端原生格式出**，避免有损跨协议硬转。
- **可插拔原地加工管线**：
  - 管线入口初始化一份空的待填充内部结构 `StructuredConfig`（随管线上下文传递）；
  - 中间每个处理阶段（`Processor`）遵循统一输入输出接口，对 `StructuredConfig` 进行原地加工（in-place mutation）；
  - 唯独最末端的 `encode` 阶段为纯只读投影，按请求方渲染为目标客户端配置文本或 Web 前端 JSON。

### 2.2 标准管线阶段

```text
Plan (Logical Sources[per-client links] + Custom Nodes + Orchestration Rules)
  │
  ├─ 1. fetch        唯一含网络 I/O 的阶段：按请求 client 拉取对应源文本及单层外部节点/规则依赖
  ├─ 2. preprocess   反序列化为统一内部结构 + 订阅源级预处理（统一前缀、源级排除；不含编排打标）
  ├─ 3. merge_nodes  合并多订阅源有效节点与用户自建节点
  ├─ 4. tag_nodes    通过「不含标签条件」的 Selector 为节点附加内部流转标签 Tag
  ├─ 5. build_groups 通过「含标签条件」的 Selector 将节点归入编排规则声明的策略组
  ├─ 6. build_rules  构建统一有序分流规则表（含自定义规则、吸纳的上游自家规则及兜底规则）
  └─ 7. encode       只读阶段：擦除内部临时元数据，按 client 枚举与交付视图渲染文本或前端预览 JSON
```

### 2.3 三条核心编排公理

1. **`Tag` 纯内部流转与输出擦除公理**：目前没有任何主流代理客户端原生支持在节点（`proxy`）上附带 `tag` 字段。打标的唯一目的是服务管线内部后续的 `build_groups` 组合筛选；在 `encode` 产出任何客户端配置或节点列表时，**`Tag` 必须被彻底擦除**（且 `preprocess` 源级排除与 `tag_nodes` 自身均不得引用 `Tag` 条件）。
2. **分组即秩序公理**：前序的拉取、合并、打标与选择器全部服务于「分组」。分组使无序易变的外部节点变得有序、有边界、受管理；分什么组由用户在 `Plan` 中静态指定，从而保证无论上游如何增删改名，产出的组结构对用户始终稳定可预期。
3. **供应免编排（由策略组与规则表自动派生）公理**：「供应（Provider）」不是独立于分组和分流之外的业务意图，`Plan` 与工作台中**不设独立的「节点供应」或「规则供应」编排层**：
   - **节点供应自动派生**：全量有效节点总池直接作为全量节点列表（API 2）供应；每一个编排产出的策略组（含自定义组与自动分组生成的组）以**策略组名**为索引，自动过滤掉嵌套子策略组与内置策略（`DIRECT` / `REJECT`），保留其**直接代理节点成员**作为按组分桶的 `proxy` payload（API 6）供应。
   - **规则供应自动派生**：最终有序规则表（剔除末尾 `FINAL` / `MATCH`）按每条规则指向的**目标策略名**（含策略组与 `DIRECT` / `REJECT`）自动聚合成桶，剥除末尾目标策略列后作为按组分桶的 `rule-set` payload（API 5）供应（上游自家规则的借用与目标映射归属 `build_rules` 统一合入规则表，不单设规则供应编排）。
   - **完整配置去套娃**：完整配置（API 1）直接输出自包含的内联结构，绝不反向套娃引用 Convertor 自身的 `proxy-provider` / `rule-provider` 链接。

---

## 3. 第一期支持客户端族与自适应推荐工作流

第一期严格锁定并完美支持 **3 种客户端**，通过统一的 `client` 枚举标识：`surge` | `shadowrocket` | `mihomo`。

- **`surge`**：完美支持全套原生装配能力。
- **`shadowrocket`**：遵循「机制与策略分离」不限定用户用法，但基于实测客户端边界提供一条闭环推荐路径。
- **`mihomo`**：以 **`mihomo` 原版 CLI（裸核）** 为基准，不刻意为特定 GUI 做私有适配；原版 CLI 跑通后，Clash Verge Rev、Clash Party、FlClash、Stash 等兼容 Meta YAML 规范（且自带本地 Merge / `.stoverride` 覆写层）的 GUI 客户端天然无缝兼容。

### 3.1 Surge（`client=surge`）

- **整包托管路径**：直接订阅 API 1（带 `#!MANAGED-CONFIG`），`t1` 由客户端按周期自动重拉整包完成节点、策略组、规则同步。
- **本地壳分段引用路径（Detached / Linked Profile）**：
  - **`t0`**：拉取完整托管配置后复制一份去掉 `#!MANAGED-CONFIG` 头的本地主壳（自管 `[General]` 与本地规则），将 `[Proxy]`、`[Proxy Group]` 等动态段改为 `#!include` 引用托管配置（或分段 `#!include` API 2 / 3 / 4，亦可按组使用 `policy-path` 挂载 API 6 + `RULE-SET` 挂载 API 5）。
  - **`t1`**：托管源或外部供应自动后台更新，本地壳零改动，`[Proxy]`、`[Proxy Group]` 与 `[Rule]` 全部自适应。

### 3.2 Shadowrocket（`client=shadowrocket`）

- **客户端客观边界**：
  - `.conf` 支持通过 `[General]` 内的 `update-url` 自动更新（前提为通过远程 URL 导入，并在 App 内开启「打开时更新 / 自动后台更新」及系统后台刷新）；
  - 不支持 Surge 的 `#!include` 与组级 `policy-path`；
  - 远程 `.conf` 自动更新会整文件覆盖，用户本地私有规则需写入不带 `update-url` 的本地「模块（Module）」（优先级高于 `.conf` 且不被覆盖）。
- **推荐双轨路径**：
  - **`t0`（两步接入）**：① 首页添加 **API 2 (`client=shadowrocket`)** 作为全量 Base64 节点「订阅（Subscribe）」；② 配置页通过远程 URL 添加 **API 1 (`client=shadowrocket`)**（含 `update-url`、`[Proxy Group]`、`[Rule]`，契约约束不含 `[Proxy]` 以免与首页订阅节点重复）；本地私有覆盖规则放入本地 `Module`。
  - **`t1`（自动同步）**：Base64 订阅与远程 `.conf`（经 `update-url`）双双自动更新，节点池与策略组成员同步自适应，本地 `Module` 保持不动。

### 3.3 `mihomo` 原版 CLI（`client=mihomo`）

- **客户端客观边界与三公理**：
  1. 输出节点时 `tag` 必然被擦除；
  2. 原版 `mihomo` 无 `proxy-group-provider`（也无远程 HTTP `#!include` 策略组列表或完整带目标规则表的机制，运行时仅 `proxy-providers` 与 `rule-providers` 支持定时远程热更）；
  3. 用户仍需按组管理节点并将其用于分流。
  - 补充实证约束：裸 CLI 若完全省略入站端口与 `tun`，默认监听端口为 `0`（不接管任何流量）；`proxy-provider` 载荷必须包含顶层 `proxies:` 键（详见 [progress-snapshot.md](progress-snapshot.md) 第 3 节 F1/F5/F17）。
- **使用路径**：
  - **整包直跑 / GUI 覆写**：直接拉取 **API 1 (`client=mihomo`)** 启动；在具备本地 Merge / `.stoverride` 覆写能力的 GUI 客户端中订阅 API 1，即可在保留本机 `dns`/`tun`/私有规则的前提下于 `t1` 自动更新 `proxies`、`proxy-groups` 与 `rules`。
  - **本地自管 `config.yaml` 壳**：`t0` 可借 API 3、API 4 获取策略组与规则骨架初始化本地壳；运行时本地各策略组通过 `proxy-providers` 一对一挂载 **API 6（按策略组分桶的 `proxy` payload，`use: [p_<组名>]`）**，动态规则通过 `rule-providers` 挂载 **API 5（按策略组分桶的 `rule-set` payload）**。无需手写任何脆弱节点名正则，即可在 `t1` 原生免动手按组自适应。

---

## 4. 第一期对外订阅交付 API 契约（`1 + 3 + 2` 共 6 APIs × 3 Clients）

### 4.1 参数约束原则与 `1 + 3 + 2` 对称结构

不引入零散的格式布尔开关（如 `omit_proxies`），统一通过必填枚举参数 **`client`（可选值：`surge` | `shadowrocket` | `mihomo`）** 驱动输出形态；分桶接口统一以**策略组名（或目标策略名）**作为索引参数。**6 个 API 均须完整支持这 3 种客户端**，构成工整的三层对称结构：

- **`1` 个完整配置**：API 1（自包含最小可用完整配置）
- **`3` 个全量区段**：API 2（全量节点列表）、API 3（策略组列表）、API 4（完整 `rules` 列表含兜底）
- **`2` 个按策略组名索引的分桶 Provider 载荷**：API 5（按策略组分桶的 `rule-set` payload）、API 6（按策略组分桶的 `proxy` payload）

### 4.2 `6 APIs × 3 Clients` 输出契约矩阵

| API | `client=surge` | `client=shadowrocket` | `client=mihomo` |
| :--- | :--- | :--- | :--- |
| **1. 最小可用完整配置** | `#!MANAGED-CONFIG <self_url>` + 空 `[General]` + 内联 `[Proxy]` + `[Proxy Group]` + `[Rule]`（含 `FINAL`） | `[General]`（仅 `update-url = <self_url>`）+ `[Proxy Group]` + `[Rule]`（含 `FINAL`），**契约约束不含 `[Proxy]`** | `mixed-port: 7890`（其余默认项全省略）+ 内联 `proxies:` + `proxy-groups:` + `rules:`（含 `MATCH`） |
| **2. 全量节点列表** | `[Proxy]` 段头 + 全量 Surge 节点行（同时兼容 `#!include` 与 `policy-path`） | 全量节点 Base64 分享 URI 列表（对应 SR 首页「订阅」） | `proxies:` 顶层键 + 全量节点 YAML 列表（兼容 `proxy-providers`） |
| **3. 策略组（节点组）列表** | `[Proxy Group]` 段头 + Surge 策略组行（支持 `#!include`） | `[Proxy Group]` 段头 + 策略组行（供建壳或外部拼装） | `proxy-groups:` 顶层键 YAML 列表（供 `t0` 建壳或外部拼装） |
| **4. 完整 `rules` 列表（含 `final`）** | `[Rule]` 段头 + 完整带目标规则行 + 末尾 `FINAL`（支持 `#!include`） | `[Rule]` 段头 + 完整带目标规则行 + 末尾 `FINAL`（供建壳或外部拼装） | `rules:` 顶层键 YAML 列表，含末尾 `MATCH`（供 `t0` 建壳或外部拼装） |
| **5. 按策略组分桶的 `rule-set` payload** | 剥除目标列的纯 Surge 规则行（供 `RULE-SET,<url>,<Group>` 挂载，不含 `FINAL`） | 剥除目标列的纯规则行（供 `RULE-SET,<url>,<Group>` 挂载，不含 `FINAL`） | `payload:` 顶层键 YAML 列表（供 `behavior: classical, format: yaml` 的 `rule-providers` 挂载，不含 `MATCH`） |
| **6. 按策略组分桶的 `proxy` payload** | `[Proxy]` 段头 + 该组直接 Surge 节点行（供组级 `policy-path` 挂载，过滤嵌套组与内置策略） | 该组直接节点的 Base64 分享 URI 列表（过滤嵌套组与内置策略） | `proxies:` 顶层键 + 该组直接节点 YAML 列表（供组级 `proxy-providers` 一对一挂载，过滤嵌套组与内置策略） |

### 4.3 逐项语义补充

1. **API 1（最小可用完整配置）**：所有属于客户端默认值且可省略的宿主设置一律保持缺省；仅保留保障最小可用与自动更新所必需的最小声明（Surge 的 `#!MANAGED-CONFIG`、Shadowrocket 的 `update-url`、原版 `mihomo` CLI 的最小入站 `mixed-port: 7890`）。主配置纯内联自包含，不套娃引用 API 5 / API 6。
2. **API 2（全量节点列表）**：输出合并后的全体有效节点（已擦除 `Tag`）。Surge 侧显式带上 `[Proxy]` 段头，同时满足 `#!include` 对段头的硬要求与 `policy-path` 解析规范；`mihomo` 侧显式带上顶层 `proxies:` 键以通过 `proxy-provider` 校验。
3. **API 3（策略组列表）与 API 4（完整 `rules` 列表）**：三端均输出带合法段头/顶层键的完整片段；其中 Surge 支持原生 `#!include` 动态挂载，Shadowrocket 与 `mihomo` 原版 CLI 无对应远程挂载语法，主要服务于 `t0` 建壳初始化与宿主机工具拼装。
4. **API 5（按策略组分桶的 `rule-set` payload）**：以目标策略名（自定义组名、自动分组组名或 `DIRECT` / `REJECT`）索引，保持桶内规则相对顺序并剥除目标列，绝不包含 `FINAL` / `MATCH`（单层外部规则依赖已在 `fetch` 阶段展开合入）。需知晓其固有语义：当原始规则表在不同策略组之间存在交错包含关系时，按策略组分桶会将跨组交错优先级压平为壳配置中各 `RULE-SET` 的排列顺序。
5. **API 6（按策略组分桶的 `proxy` payload）**：以编排产出的策略组名（含自定义组与自动分组生成的组）索引，**仅输出该组的直接代理节点成员**，自动剔除组内嵌套引用的其他子策略组及 `DIRECT` / `REJECT` 等内置策略，并彻底擦除节点 `Tag`。若请求的策略组名在当前 `Plan` 中不存在，明确返回 `404` / `422` 错误（不静默吞错）；若该组存在但过滤嵌套组后剩 `0` 个直接节点（如纯聚合路由组），则返回对应客户端的良构空节点载荷（如 `mihomo` 返回 `proxies: []`）。

---

## 5. 待决事项（Open Questions）

以下设计点留待后续逐项敲定：

1. **零编排基线**。单源或多源在用户未定义任何策略组或分流规则时，上游自带策略组与规则如何保底直通。
2. **「保证良构，不保证有效」的冲突与空组边界行为**：
   - 当自定义策略组在当前源快照下匹配到 `0` 个节点（空组）、或出现跨源节点/策略组重名时，三端各自如何生成语法良构的配置并显式暴露错误，避免静默删组、静默跳过规则或静默篡改 `FINAL` 目标。
3. **HTTP 路由路径与参数编码细节**：
   - 6 个 API 的最终 HTTP 路径命名（如 `/config`、`/proxies`、`/groups`、`/rules`、`/rule-set`、`/proxy-set` 或统一前缀）、组名索引参数名（如 `group`）及 `Plan` 压缩载荷编码格式细节。

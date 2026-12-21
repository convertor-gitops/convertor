# Plan 编排模型与前端 JSON 契约

[`convertor_model::plan::Plan`](../crates/convertor-model/src/plan.rs) 保存用户写下的编排意图。每次取源后，同一份 Plan 对当前快照重新求值。预览命中、自动生成的组和规则桶都留在本次求值中。

**前端实现以本文和 [plan-example.json](plan-example.json) 为准。** 从 [Plan 总览](#plan) 确定表单结构，按 [JSON 读写](#json-读写) 实现序列化，再用[双来源示例](#示例推演)核对成员顺序、引用和策略覆盖。

本文定义编辑器保存的 Plan。预览和 URL 导出遵循[第一要义](principles.md)，客户端交付视图见[架构契约](architecture.md)。当前工作台的 TypeScript 类和 HTTP 接口尚未接入这套模型。

## Plan

树中 `字段: 类型` 表示结构体字段，`变体(类型)` 表示枚举的一个分支。`Vec<T>` 下展开的是单个元素。来源、标签、自动分组、策略组和自动规则分桶的 ID 各自包装一个 `u32`，在 JSON 中直接写数字。

```text
Plan
├── sources: Vec<Source>                        逻辑订阅源
│   ├── id: SourceId
│   ├── name: String
│   ├── links: BTreeMap<ClientType, SourceLink>
│   ├── prefix: Option<String>
│   └── exclude: Option<ExcludeSelector>
├── custom_proxies: Vec<Proxy>                  自建节点
├── tags: Vec<TagPlan>                          打标声明
│   ├── id: TagId
│   ├── name: String
│   └── selector: TagSelector
├── automatic_groupings: Vec<AutomaticGroupingPlan>
│   ├── id: AutomaticGroupingId
│   ├── scope: ProxySelector                    哪些节点参与分组
│   └── levels: Vec<GroupLevel>                 每层按什么分、怎样选
├── groups: Vec<GroupPlan>                      一条声明对应一个策略组
│   ├── id: GroupId
│   ├── name: String
│   ├── strategy: GroupStrategy
│   └── members: Vec<GroupMember>
│       ├── Policy(PolicyRef)                   明确引用一个策略
│       └── Select(PolicySelector)              动态取得一批成员
├── automatic_rule_sets: Vec<AutomaticRuleSetPlan>
│   ├── id: AutomaticRuleSetId
│   ├── scope: SourceScope                      哪些来源参与分桶
│   ├── grouping: RuleGrouping                  合并或按来源分开
│   └── exclude: Vec<RuleMatch>                 哪些上游规则不进桶
└── rules: RulePlan                             整张有序规则表
    └── members: Vec<RuleMember>
        ├── Rule(ExplicitRule)                  手写一条规则
        └── Select
            ├── selector: RuleSelector          从上游取规则或规则集
            └── override_target: Option<PolicyRef>
```

- **节点路径**　[来源](#source)中的有效节点与[自建节点](#proxy)合并后，[打标](#tagplan)和[节点选择](#selector)为[自动分组](#automaticgroupingplan)与[自定义组](#groupplan)提供输入。
- **规则路径**　[自动分桶](#automaticrulesetplan)产生可引用的规则集。[规则表](#ruleplan)决定取哪条规则、怎样引入、放在什么位置。两条路径共用 [PolicyRef](#policyref)。
- **保存边界**　七个顶层字段都可省略。`{}` 可反序列化为 `Plan::default()`，其中各列表和 `rules.members` 均为空。编辑与保存无需上游快照。目标客户端在取源、交付时传入。
- **实现边界**　当前 crate 已提供节点条件的编译和匹配、规则选择与分桶。下文的自动组生成和组成员装配描述声明语义，完整的分组求值和客户端配置交付仍需由管线实现。

## JSON 读写

### 编辑器保存什么

| 操作 | 写入位置 | 需要保留的语义 |
|---|---|---|
| 给同一订阅增加另一个客户端入口 | `sources[].links` | 共用一个来源 ID。切换预览端不会删掉其他端的链接 |
| 编辑排除条件或打标条件 | `sources[].exclude`、`tags[].selector` | 前者命中即排除，后者命中即打标。两者都不能引用标签 |
| 调整自动分组的层级 | `automatic_groupings[].levels` | 每层的维度和策略一起移动 |
| 排序组成员或规则 | `groups[].members`、`rules.members` | 以数组顺序为准，每条手写规则占一项 |
| 借用上游规则 | `rules.members[].select` | 单条规则在 `selector.rule.source` 选来源。规则集引用 `automatic_rule_sets` 中的分桶声明 |
| 切换继承或覆盖目标 | `rules.members[].select.override_target` | 继承时省略该字段，覆盖时写入一个 `PolicyRef`。原始桶键不变 |

目标客户端、展开状态、搜索词、快照和预览结果保存在 Plan 外。预览加载中、失败、过期或出现冲突时，用户仍可编辑 Plan 和导出 URL。链接中的来源地址及认证信息按订阅凭据处理。

### 从 Rust 类型到 JSON

结构体沿用树中的字段名。枚举按下表区分，特别注意同一个 `SourceId` 在不同选择器中的嵌套层次。

| 类型 | JSON 示例 |
|---|---|
| `Selector<T>` | `{"op":"all","args":[]}`、`{"op":"not","args":{"op":"any","args":[]}}`。一层 `not` 只接一棵子树 |
| `ExcludeCondition`、`NodeCondition` | `{"field":"region","test":"US"}`。无参数的自建条件写作 `{"field":"is_custom"}`，仅后者可用 |
| `StringMatch` | `{"op":"contains","value":"家宽"}`、`{"op":"regex","value":{"pattern":"^HK","case_insensitive":true}}` |
| `TagSelector` | `{"op":"atom","args":{"field":"source","test":7}}` |
| `ProxySelector` | `{"op":"atom","args":{"node":{"field":"source","test":7}}}` 或 `{"op":"atom","args":{"has_tag":9}}` |
| `GroupDimension`、`GroupStrategy` | `"region"`、`{"tag":9}` 和 `{"kind":"select"}`。策略参数与 `kind` 同级 |
| `PolicyRef` | `{"builtin":"DIRECT"}` 或 `{"named":"A-美国"}` |
| `GroupMember` | `{"policy":{"named":"常用"}}` 或 `{"select":{"top_level_groups":11}}` |
| `SourceScope`、`RuleGrouping` | `"all"` 或 `{"only":[7,2]}`，分桶方式为 `"merged"` 或 `"per_source"` |
| `RuleMember::Rule` | `{"rule":{"condition":"match_all","target":{"named":"常用"}}}` |
| `RuleMember::Select` | `{"select":{"selector":{"rule_set":{"all":30}},"override_target":{"named":"常用"}}}` |
| `RuleMatch` | `"subscription_host"` 或 `{"exact":{"domain":"example.com"}}` |

未单独标注的枚举变体使用 `snake_case`，如 `DomainSuffix` 写作 `domain_suffix`。除表中带 `op`、`field`、`kind` 的枚举外，无参数变体写作字符串，有参数的变体写作单键对象。协议标识按 [Proxy 对照表](#proxy) 写入。

顶层字段按缺省值补齐，未知顶层字段会被拒绝。`Option<T>` 接受字段省略或 `null`，有值时直接写入 `T`。普通列表按结构要求提供，例如 `GroupPlan.members` 和 `AutomaticGroupingPlan.levels` 必须存在。读写往返比较反序列化后的模型，允许默认值补齐、空选项省略和集合顺序规范化。

## Source

[来源定义](../crates/convertor-model/src/plan/source.rs) · [客户端类型](../crates/convertor-model/src/client.rs)

```text
Source
├── id: SourceId(u32)
├── name: String
├── links: BTreeMap<ClientType, SourceLink>
│   ├── ClientType
│   │   ├── Surge
│   │   ├── Shadowrocket
│   │   └── Mihomo
│   └── SourceLink
│       ├── url: String
│       ├── user_agent: Option<String>
│       ├── query: Vec<(String, String)>
│       └── basic_auth: Option<BasicAuth>
│           ├── username: String
│           └── password: String
├── prefix: Option<String>
└── exclude: Option<ExcludeSelector>
```

`SourceId` 标识逻辑来源。改显示名或替换某端的 URL 时可以保留同一个 ID。`links` 用 `surge`、`shadowrocket`、`mihomo` 作键，同端重复键会被拒绝。`query` 按顺序保留同名参数，缺省为 `[]`。`basic_auth` 只用于对应入口。

`prefix` 和 `exclude` 作用于本源的节点。规则的采纳位置和目标覆盖统一写在 `rules.members` 中。来源页若提供「沿用自家规则」操作，应与规则页编辑同一份声明。

## Proxy

[节点定义](../crates/convertor-model/src/profile/proxy.rs) · [协议标识](../crates/convertor-model/src/profile/proxy/protocol.rs) · [中继引用](../crates/convertor-model/src/profile/proxy/relay.rs)

`custom_proxies` 与 Profile 共用 `Proxy`。自建节点没有订阅源 ID，打标和分组时可通过 `IsCustom` 选中。

```text
Proxy
├── name: String
├── protocol: ProxyProtocol                    按 kind 选择一份协议配置
│   ├── endpoint: Endpoint                     仅限具有固定远端的协议
│   │   ├── server: Host
│   │   └── port: u16
│   ├── …                                      协议认证、传输及其专属选项
│   ├── outbound: Option<OutboundOptions>       接口、UDP、TFO 等出站选项
│   └── extra: ExtraFields                     未建模的同端扩展
├── relay: Option<ProxyRelay>
│   ├── Named(String)
│   └── Uuid(Uuid)
├── probe: Option<ProxyProbe>
│   ├── url: Option<HttpUrl>
│   ├── timeout_secs: Option<NonZeroU64>
│   └── udp: Option<String>
└── comment: Option<String>
```

```json
{
  "name": "自建出口",
  "protocol": {
    "kind": "snell",
    "endpoint": { "server": "192.0.2.10", "port": 443 },
    "version": 4,
    "psk": "example",
    "shadow_tls": { "version": 3, "sni": "example.com", "password": "example" },
    "outbound": { "udp": true }
  },
  "relay": { "named": "入口组" },
  "probe": { "url": "https://probe.example/test", "timeout_secs": 4 }
}
```

- **编辑器迁移**　原有字符串 `protocol` 变为对象，以 `protocol.kind` 选择表单。常规远端的 `server` 和 `port` 迁入 `protocol.endpoint`。Mieru 支持端口范围，使用 `protocol.server` 和 `protocol.port`（见 [Mieru 示例](proxy-examples.json#L366)），认证与传输配置按协议迁移，`test_url` 和 `test_timeout_secs` 迁入 `probe.url` 和 `probe.timeout_secs`。本版不兼容先前的扁平节点 JSON。切换协议时要明确处理原参数，切换交付客户端时保留节点原样。
- **字段归属**　[`Host`](../crates/convertor-model/src/profile/proxy/host.rs) 使用单个字符串保存域名、IPv4 或 IPv6，不执行 DNS 查询。主机和端口分开填写。WireGuard 将地址放在各自的 `peers[].endpoint`，Tailscale 以 `auth` 表达登录，External 只保存程序声明。中继 UUID 与节点认证 UUID 相互独立。节点探测地址使用 [`HttpUrl`](../crates/convertor-model/src/http_url.rs)，与组和供应的测速配置分开。
- **协议约束**　`tuic` 使用 `token`，`tuic-v5` 使用 `uuid` 和 `password`。WireGuard 私钥使用 `{"inline":"…"}` 或 `{"keystore":"…"}`。Tailscale 登录使用 `{"auth_key":"…"}` 或 `"interactive"`。保留 `false`、空密码和显式空列表的含义。已建模字段直接写入协议对象，未知原生字段放入 `protocol.extra`，不会用其覆盖已建模字段。
- **输入与交付**　[`ProxyProtocol`](../crates/convertor-model/src/profile/proxy/protocol.rs) 持有配置，`kind()` 返回用于分组、能力查询的 `ProxyProtocolKind`。下表列出判别值。每种类型均有 [JSON 样本](proxy-examples.json) 和 [字段依据](proxy-parameters.md)。样本使用占位凭据，适用于模型测试。可交付范围见[客户端能力说明](client-capabilities.md)。

| 变体 | JSON | 变体 | JSON | 变体 | JSON |
|---|---|---|---|---|---|
| `Http` | `http` | `Vmess` | `vmess` | `External` | `external` |
| `Https` | `https` | `Vless` | `vless` | `Lua` | `lua` |
| `H2Connect` | `h2-connect` | `Trojan` | `trojan` | `SSH` | `ssh` |
| `Http2` | `http2` | `Hysteria` | `hysteria` | `Masque` | `masque` |
| `Http3` | `http3` | `Hysteria2` | `hysteria2` | `TrustTunnel` | `trust-tunnel` |
| `Socks5` | `socks5` | `Tuic` | `tuic` | `Mieru` | `mieru` |
| `Socks5Tls` | `socks5-tls` | `TuicV5` | `tuic-v5` | `Sudoku` | `sudoku` |
| `SS` | `ss` | `AnyTls` | `anytls` | `ShadowQuic` | `shadowquic` |
| `SSR` | `ssr` | `WireGuard` | `wireguard` | `Juicity` | `juicity` |
| `Snell` | `snell` | `Tailscale` | `tailscale` | `Brook` | `brook` |
| `EasyTier` | `easytier` | `ZeroTier` | `zerotier` | `Relay` | `relay` |
| `OpenConnect` | `openconnect` | `OpenVpn` | `openvpn` | | |

读取时 `TrustTunnel` 也接受 `trusttunnel`。`ProxyProtocol::Relay` 表示协议，`Proxy.relay` 表示中继关系。

## TagPlan

[标签定义](../crates/convertor-model/src/plan/tag.rs)

```text
TagPlan
├── id: TagId(u32)
├── name: String
└── selector: TagSelector
```

每个标签独立匹配合并后的节点池。一个节点可命中多个标签。后续选择通过 `TagId` 引用标签，交付给客户端时擦除标签。

## Selector

[节点选择器](../crates/convertor-model/src/plan/selector.rs) · [匹配实现](../crates/convertor-model/src/plan/selector/matching.rs)

```text
Selector<T>
├── All(Vec<Self>)                    所有子条件成立
├── Any(Vec<Self>)                    任一子条件成立
├── Not(Box<Self>)                    子条件取反
└── Atom(T)                           当前阶段允许的原子条件

ExcludeSelector = Selector<ExcludeCondition>
└── ExcludeCondition
    ├── Name(StringMatch)
    └── Region(String)

TagSelector = Selector<NodeCondition>
└── NodeCondition
    ├── Name(StringMatch)
    ├── Region(String)
    ├── Source(SourceId)
    └── IsCustom

ProxySelector = Selector<TaggedNodeCondition>
└── TaggedNodeCondition
    ├── Node(NodeCondition)
    └── HasTag(TagId)

StringMatch
├── Equals(String)
├── Contains(String)
├── StartsWith(String)
├── EndsWith(String)
└── Regex
    ├── pattern: String
    └── case_insensitive: bool
```

| 位置 | 条件类型 | 可查询的内容 |
|---|---|---|
| `Source.exclude` | `ExcludeSelector` | 本源内的名称、地区 |
| `TagPlan.selector` | `TagSelector` | 名称、地区、来源、自建身份 |
| `AutomaticGroupingPlan.scope`、`PolicySelector::Proxies` | `ProxySelector` | 上述节点属性及已计算的标签 |

`Region("HK")` 匹配从节点原始名称识别的地区代码。未识别时，任何具体的 `Region` 条件都不会命中。`Contains` 按单个字面子串匹配。名称多选由 `Any` 组合多个 `Equals`。

`All([])` 匹配全部，`Any([])` 不命中任何节点。树可以递归嵌套，求值按顺序短路。`compile()` 会预先检查整棵树中的正则，并在出错时给出相对选择器根节点的路径。

例如，选取「来源 A 的美国家宽节点，或者自建节点」，假设 A 的 ID 为 7，「家宽」的 ID 为 9。

```text
ProxySelector::Any
├── All
│   ├── Atom(Node(Source(SourceId(7))))
│   ├── Atom(Node(Region("US")))
│   └── Atom(HasTag(TagId(9)))
└── Atom(Node(IsCustom))
```

## AutomaticGroupingPlan

[自动分组声明](../crates/convertor-model/src/plan/automatic_grouping.rs)

```text
AutomaticGroupingPlan
├── id: AutomaticGroupingId(u32)
├── scope: ProxySelector
└── levels: Vec<GroupLevel>
    ├── dimension: GroupDimension
    │   ├── Source
    │   ├── Region
    │   ├── Protocol
    │   └── Tag(TagId)
    └── strategy: GroupStrategy
```

一条声明描述一棵组树。先限定 `scope`，再由外到内遍历 `levels`。每层在父桶内继续分组，独立选择 `strategy`。中间层引用子组，叶子层选取节点。`Protocol` 可用于分桶，节点选择器仍只开放上一节列出的条件。

[示例](plan-example.json)中的声明 11 排除自建节点，先按地区手选，再在每个地区内按来源测速。下图只展示层级关系，组名取决于后续生成逻辑。

```text
AutomaticGroupingId(11)
├── 美国 · Select
│   ├── 机场 A · UrlTest
│   └── 机场 B · UrlTest
└── 日本 · Select
    └── 机场 A · UrlTest
```

`TopLevelGroups(AutomaticGroupingId(11))` 在这个例子中只引入美国组、日本组。

## GroupPlan

[策略组声明与组策略](../crates/convertor-model/src/plan/group.rs) · [策略引用与选择](../crates/convertor-model/src/plan/policy.rs)

```text
GroupPlan
├── id: GroupId(u32)
├── name: String
├── strategy: GroupStrategy
└── members: Vec<GroupMember>
    ├── Policy(PolicyRef)
    └── Select(PolicySelector)
        ├── Proxies(ProxySelector)
        ├── TopLevelGroups(AutomaticGroupingId)
        └── Flatten(String)

GroupStrategy
├── Select
├── UrlTest
│   ├── url: HttpUrl
│   ├── interval: u64                 秒
│   └── tolerance: u64                毫秒
├── Fallback
│   ├── url: HttpUrl
│   └── interval: u64                 秒
└── LoadBalance
```

一条 `GroupPlan` 声明一个 `ProxyGroup`。各项在自己的位置贡献成员，按声明顺序拼接。`GroupId` 用于编辑和追踪。`Fallback` 表示组内故障转移，流量兜底由规则表的 `MatchAll` 表达。

| 成员写法 | 加入当前组的内容 |
|---|---|
| `Policy(Named("A-美国"))` | 引用名为「A-美国」的策略，若为子组则保留其选择策略 |
| `Select(Flatten("A-美国"))` | 递归取该组内的代理节点，跳过内置策略，保持成员顺序 |
| `Select(Proxies(selector))` | 节点池中符合条件的直接节点 |
| `Select(TopLevelGroups(id))` | 指定自动分组声明生成的全部顶层组 |

自定义组和自动生成的组都可以按名称引用或平铺。交付契约中的 [API 6](architecture.md#43-逐项语义补充) 只取最终组的直接节点。引用子组不会让 API 6 递归收集其节点，显式平铺则会把节点加入当前组。

## PolicyRef

[Plan 的策略引用](../crates/convertor-model/src/plan/policy.rs) · [Profile 的策略引用](../crates/convertor-model/src/profile/policy.rs)

```text
PolicyRef
├── Builtin(BuiltinPolicy)
│   ├── Direct                        "DIRECT"
│   ├── Reject                        "REJECT"
│   └── RejectDrop                    "REJECT-DROP"
└── Named(String)                     节点名或组名
```

一个明确的组成员、一条手写规则的目标、上游规则的目标覆盖都使用 `plan::PolicyRef`。单个策略按名称引用，重命名时要同步检查引用。即使本次快照没有同名策略，手写规则仍保留指定名称。

`profile::PolicyRef` 还可表示客户端专属的 `Native` 动作。继承上游规则时保留原生动作，定位规则桶时用其原生名称构造 `Named`。

## AutomaticRuleSetPlan

[规则分桶声明与桶键](../crates/convertor-model/src/plan/automatic_rule_set.rs) · [分桶实现](../crates/convertor-model/src/plan/rule/selection/buckets.rs)

```text
AutomaticRuleSetPlan
├── id: AutomaticRuleSetId(u32)
├── scope: SourceScope
│   ├── All
│   └── Only(Vec<SourceId>)
├── grouping: RuleGrouping
│   ├── Merged
│   └── PerSource
└── exclude: Vec<RuleMatch>

RuleSetKey
├── source: Option<SourceId>
├── policy: PolicyRef
└── options: RuleOptions = BTreeSet<RuleOption>
```

**`scope` 决定取哪些来源，`grouping` 决定不同来源的规则能否进入同一个桶。** `All` 覆盖全部来源，`Only([])` 选不到任何来源。`Only` 只限定范围，跨源顺序始终按 `Plan.sources`。`exclude` 缺省为空，仅影响本条声明。

完整的定位信息是 `AutomaticRuleSetId` 加 `RuleSetKey`。假设 A、B 都有目标为「美国」且参数相同的规则。

| 分桶方式 | `RuleSetKey.source` | 两个来源的结果 |
|---|---|---|
| `Merged` | `None` | 合为一个「美国」桶 |
| `PerSource` | `Some(SourceId)` | A 的「美国」桶和 B 的「美国」桶各自独立 |

- `policy` 始终取上游原始策略。覆盖目标只影响本次引用或平铺的输出。
- `options` 用完整参数字符串的集合定位桶。参数顺序和重复项不影响桶身份，原始规则的 `Vec<RuleOption>` 仍保留原序和重复项。桶键按参数原文的字典序编码。空集合只匹配无附加参数的桶。
- 相同来源、相同策略下，`[]`、`["no-resolve"]` 和 `["extended-matching"]` 对应三个桶。这里按参数组合分桶，客户端对各个参数的支持范围另行判断。
- 声明自动分桶不会插入规则。只有 `RulePlan.members` 中的选择才决定引用位置。

## RulePlan

[规则编排声明](../crates/convertor-model/src/plan/rule.rs) · [配置主规则和规则集条目](../crates/convertor-model/src/profile/rule.rs)

```text
RulePlan
└── members: Vec<RuleMember>
    ├── Rule(ExplicitRule)
    │   ├── condition: RuleCondition
    │   ├── target: PolicyRef
    │   ├── options: Vec<RuleOption>
    │   └── comment: Option<String>
    └── Select
        ├── selector: RuleSelector
        │   ├── Rule
        │   │   ├── source: SourceId
        │   │   └── matcher: RuleMatch
        │   ├── RuleSet(RuleSetSelector)
        │   └── Flatten(RuleSetSelector)
        └── override_target: Option<PolicyRef>

RuleMatch
├── Exact(RuleCondition)
└── SubscriptionHost

RuleSetSelector
├── All(AutomaticRuleSetId)
└── One
    ├── from: AutomaticRuleSetId
    └── key: RuleSetKey

RuleCondition
├── Domain(String)
├── DomainSuffix(String)
├── DomainKeyword(String)
├── IpCidr(String)
├── IpCidr6(String)
├── GeoIp(String)
├── ProcessName(String)
├── UserAgent(String)
├── RuleSet(String)
└── MatchAll
```

`RulePlan` 表示整张规则表。每条手写规则占一个成员位置，动态选择可在该位置展开为零到多项。
`RuleMember::Rule(ExplicitRule)` 在 JSON 中仍使用 `rule` 键。
[`plan::ExplicitRule`](../crates/convertor-model/src/plan/rule.rs) 和 [`profile::Rule`](../crates/convertor-model/src/profile/rule.rs)
各自定义主规则，共用 `RuleCondition` 和 `RuleOption`。两者都要求填写目标。手写规则使用跨客户端的 `plan::PolicyRef`，
求值时通过 `From<plan::ExplicitRule>` 转为配置主规则。上游配置使用 `profile::PolicyRef`，可以保留客户端专属的原生动作。
规则集中的条目使用 `profile::RuleSetItem`，目标由引用该集合的主规则指定。

[`RuleOption`](../crates/convertor-model/src/profile/rule_option.rs) 在 JSON 中仍写作字符串。仅精确识别 `no-resolve`、`extended-matching`、`pre-matching`、`dns-failed` 和 `src`。带值参数、大小写变体及其他未知参数通过 `Other` 原样保留。编码主规则和规则集条目时使用各行自身的参数列表，不能从桶键还原。

### 三种选择共用同一个目标覆盖字段

| `RuleSelector` | 从哪里选 | 在当前位置得到什么 |
|---|---|---|
| `Rule { source, matcher }` | 一个来源的普通主规则 | 所有命中的规则，保持源内顺序 |
| `RuleSet(All(id))` 或 `RuleSet(One { from, key })` | 一套自动分桶结果 | 每个选中的桶对应一条引用及一份无目标载荷 |
| `Flatten(All(id))` 或 `Flatten(One { from, key })` | 一套自动分桶结果 | 直接插入桶内普通规则 |

- `override_target: None` 或省略字段时，每条规则或每个桶继承原目标。`Some(PolicyRef)` 统一替换目标，保留规则参数、注释和原始桶键。
- `RuleMatch::Exact` 比较条件类型和匹配值。`SubscriptionHost` 取当前端订阅 URL 的主机名，与 `Domain`、`DomainSuffix`、`DomainKeyword` 的值完整比较，忽略 ASCII 大小写和末尾的点。它只参与匹配，不指定策略。
- 直接选取和分桶排除共用 `RuleMatch`。如果订阅主机规则需要单独放在开头，可在分桶声明里显式排除 `SubscriptionHost`，再从该来源直接选取。
- 上游 `MatchAll` 不参与选择或分桶。手写 `MatchAll` 表达用户指定的终结规则。`select_rules` 不补写兜底，不调整手写规则的顺序。
- `RuleCondition::RuleSet(String)` 是手写的规则集引用。`RuleSelector::RuleSet` 选择本次自动分桶得到的内容。两处的 `RuleSet` 用途不同。

### 顺序与分桶

假设一个来源有三条规则，第一条和第三条进 X 桶，第二条进 Y 桶。

```text
上游原序                        X₁ → Y₁ → X₂
RuleSet(All(id))                引用 X [X₁, X₂] → 引用 Y [Y₁]
Flatten(All(id))                X₁ → Y₁ → X₂
Flatten(One { from, key: X })   X₁ → X₂
```

按桶引用时，桶按首次出现排序，桶内保留相对顺序。需要保留跨桶交错优先级时用 `Flatten(All(id))`。

## 示例推演

[完整示例](plan-example.json) 同时声明了机场 A（`SourceId(7)`）和机场 B（`SourceId(2)`）。两者都有名为「美国」的上游策略。方案手动声明了 `A-美国`、`B-美国` 两个组，并显式指定规则目标。下表给出一份用于推演的上游快照，订阅和节点地址均为示例值。

| 来源 | 按源内顺序排列的普通规则 |
|---|---|
| A | `DOMAIN,sub.a.example,入口` → `DOMAIN,a.example,美国` → `IP-CIDR,192.0.2.0/24,DIRECT,no-resolve` |
| B | `DOMAIN,b.example,美国` → `IP-CIDR,198.51.100.0/24,DIRECT,no-resolve` |

声明 30 按来源分桶，声明 31 合并来源后分桶。两者都排除订阅主机规则，规则表在第二个位置单独选取 A 的订阅主机规则。按 `rules.members` 展开得到以下结果。

```text
规则表
├── 手写规则       manual.example → 常用
├── 直接选取 A     sub.a.example → 入口                 继承上游目标
├── 引用桶 30      A / 美国 / [] → A-美国              覆盖目标
│   └── 载荷       DOMAIN,a.example
├── 平铺桶 30      B / 美国 / [] → B-美国              覆盖目标
│   └── 主规则     DOMAIN,b.example,B-美国
├── 引用桶 31      合并 / DIRECT / [no-resolve] → DIRECT
│   ├── 载荷       IP-CIDR,192.0.2.0/24,no-resolve
│   └── 载荷       IP-CIDR,198.51.100.0/24,no-resolve
└── 手写终结规则   MatchAll → 常用
```

示例没有声明名为「入口」的策略，第二项仍保留该名称。下次取源时，A 新增的无参数「美国」规则会进入第三项的载荷，B 新增的同类规则会在第四项直接展开。方案和两个覆盖目标保持不变。

## 求值边界

### 节点匹配

三个节点选择器的 `compile()` 都返回 `Result<CompiledSelector, InvalidSelectorRegex>`。编译后的选择器可以逐个匹配节点。下列输入和诊断只属于当前求值。

```text
SelectorInput<'a>
├── name: &'a str
├── region: Option<&'a str>           从节点原名识别出的地区代码
├── source: Option<SourceId>          自建节点为 None
└── tags: &'a [TagId]                 本次打标结果

InvalidSelectorRegex
└── path: String                      指向原子条件的 JSON Pointer
```

### 规则选择

[`Plan::select_rules`](../crates/convertor-model/src/plan/rule/selection.rs) 接受 `ClientType` 和主规则快照
`&BTreeMap<SourceId, &[profile::Rule]>`。例如 Mihomo 和 Shadowrocket 可以直接提供 `rules.as_slice()`。
从 Fat Profile 取快照时，调用方先装配就地供应，跳过独立注释，按原序提供主规则。
选择器只读取当前规则表引用的来源，不执行网络请求或解析外部依赖。下列结果不序列化进 Plan。

```text
Result<Vec<SelectedRule>, RuleSelectionError>
├── SelectedRule
│   ├── Rule(profile::Rule)
│   └── RuleSet
│       ├── from: AutomaticRuleSetId
│       ├── key: RuleSetKey
│       ├── target: profile::PolicyRef
│       └── payload: Vec<profile::RuleSetItem>    条目没有 target 字段
└── RuleSelectionError
    ├── DuplicateSource(SourceId)
    ├── UnknownSource(SourceId)
    ├── MissingRules(SourceId)
    ├── InvalidSubscriptionHost(SourceId)
    ├── DuplicateGrouping(AutomaticRuleSetId)
    ├── UnknownGrouping(AutomaticRuleSetId)
    └── InvalidBucketSource(AutomaticRuleSetId)
```

| 输入状态 | 选择结果 |
|---|---|
| 来源未配置当前端入口 | 该来源贡献零条规则 |
| 已配置入口且需要这个来源，但缺少快照 | `MissingRules` |
| 快照明确为空，或合法桶键本次未命中 | 贡献零条规则 |
| 主规则缺少目标或目标为 `null` | 读取时拒绝，无法构造主规则快照 |
| 主规则写了目标名称，但没有同名策略 | 保留名称，选择阶段不查找策略定义 |
| `One` 的来源与分桶方式或范围不符 | `InvalidBucketSource` |

`SelectedRule::RuleSet` 保留原始桶键与最终目标，具体引用名称或地址留给交付阶段。[API 5](architecture.md#43-逐项语义补充) 的现有契约按最终目标策略名聚合。多个原始桶可以指向相同的最终目标，仅凭该目标无法反查一个特定的上游桶。

## 验证入口

[示例回归测试](../crates/convertor-model/tests/rules.rs) 直接读取 `docs/plan-example.json`，检查 JSON 往返并使用上文两份模拟快照验证三端的规则选择。前端可以复用同一份文件测试导入、编辑和导出。单独运行示例检查可用以下命令。

```sh
cargo test --locked -p convertor-model --test rules documented_plan
```

[Plan 往返测试](../crates/convertor-model/tests/plan.rs) · [节点选择测试](../crates/convertor-model/tests/selector.rs) · [规则选择测试](../crates/convertor-model/tests/rules.rs) · [自建节点测试](../crates/convertor-model/tests/proxy.rs)

```sh
cargo test --locked -p convertor-model
```

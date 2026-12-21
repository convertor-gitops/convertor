# Fat Profile 与客户端原生文档

## 1. 文档边界

### convertor-model 的客户端文档

[`client_profile::ClientProfile`](../crates/convertor-model/src/client_profile.rs) 是三端文档的枚举。它与 `profile`
模块平级。各端直接复用节点、组、规则或供应的具体类型，文档内没有 `profile` 字段。序列化时 `client` 选择变体，`document`
保存该端的文档。客户端身份只在这一层声明。各端的宿主设置和 Surge 托管头在对应的客户端模块内定义，
调用方可从 `convertor_model::client_profile` 直接导入这些类型。

| 变体                                                                                 | 文件头与宿主设置                                                  | 区段布局                                                                                                |
|--------------------------------------------------------------------------------------|-------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------|
| [Surge](../crates/convertor-model/src/client_profile/surge_profile.rs)               | `Option<SurgeHeader>` 保存托管指令，`SurgeGeneral` 保存有序区段行 | 节点、组和主规则保留原位供应，`rule_providers` 保存具名内嵌规则集                                             |
| [Mihomo](../crates/convertor-model/src/client_profile/mihomo_profile.rs)             | `Option<MihomoGeneral>` 保存已启用的混合端口                      | 直接声明节点、组和主规则，另有 `proxy-providers`、`rule-providers`                                      |
| [Shadowrocket](../crates/convertor-model/src/client_profile/shadowrocket_profile.rs) | `Option<ShadowrocketGeneral>` 保存配置更新地址                    | 本地配置可带节点。[API 1](architecture.md#43-逐项语义补充) 新建的远程配置只带组与主规则，节点走独立订阅 |

只有 Surge 托管文档会序列化 `document.header`。Mihomo 和 Shadowrocket 的文档 JSON 不接受该字段，
旧 JSON 中的 `"header": {}` 需要移除。三端的 `document.general` 均直接使用各自的字段，无须再传入 `client`。

`ClientProfile::new(client, self_url)` 初始化文件头和宿主设置，策略列表为空。`encode_preamble()`
只输出这两部分。阅读已有 UTF-8 文本时，调用方指定客户端，`decode` 不猜测文件类型，也不获取任何外部资源。
三端都可以保留原生文档，取出 Fat Profile 参与编排，再把编排结果写回同一份文档。

```rust
let mut document = ClientProfile::decode(client, expect)?;
assert_eq!(expect.as_bytes(), document.encode()?.as_bytes());
let profile = document.to_profile();
document.apply_profile(profile)?;
assert_eq!(expect.as_bytes(), document.encode()?.as_bytes());
```

原生文档的 `layout` 随 JSON 一同保存。无修改时，往返保留 BOM、空白、注释、行尾和文件结尾。
修改已识别字段时，编码器读取当前结构化值，尽可能复用原位置的排版。仅保存 Fat Profile 会失去宿主配置、未识别条目和排版。
[三端测试](../crates/convertor-model/tests/client_profile.rs) 同时验证原生文本、Fat Profile 写回和 JSON 中转。

### Surge 原生文本往返

[`SurgeProfile::decode` 与 `encode`](../crates/convertor-model/src/client_profile/surge_profile/document.rs) 在内存中处理
UTF-8
文本。调用方保留原生文档，取出 Fat Profile 参与编排，再将已装配的策略写回。无修改时可以直接比较原始字节。

```rust
let mut document = SurgeProfile::decode(expect)?;
assert_eq!(expect, document.encode()?);
let profile = document.to_profile();
document.apply_profile(profile)?;
assert_eq!(expect, document.encode()?);
```

- `[Proxy]`、`[Proxy Group]`、`[Rule]` 和具名 `[Ruleset ...]` 使用 Surge 专属的
  [`SectionEntry`](../crates/convertor-model/src/client_profile/surge_profile/section.rs)。`Item` 和 `Provider`
  表示实体行和就地供应，
  `Comment` 和 `Blank` 分别保留独立注释和空行。空行中的制表符、空格也原样保存。
- 具名规则集在 Rust 和文档 JSON 中使用 `rule_providers` 字段，旧 JSON 中的 `rulesets` 需要改名。Surge 原生文件仍使用
  `[Ruleset <name>]`。主规则写目标策略，规则集条目只写条件和参数，目标由引用集合的主规则给出。修改引用的目标不改写载荷。
- `general.lines` 保存宿主设置，`other_sections` 按原始名称和顺序保留 URL Rewrite 等区段。通用区段也将 [
  `#!include`](https://manual.nssurge.com/profile/format.html#detached-profile-section) 解析成当前位置的
  Provider。多文件次序、远程 URL、通配区段都留在文档里，解码不读取外部资源。
- `layout` 随文档 JSON 保存 BOM、区段位置、各行换行方式、分隔符、引号与必要的非规范拼写。已识别行从当前结构化值编码。原生语法超出模型范围的行可通过
  `verbatim_lines()` 查看。它们随原文档保留，不作为已解析策略参与编排。
- 当前节点行覆盖 [测试中的 18 种协议](../crates/convertor-model/tests/surge_roundtrip.rs)
  ，包括独立的外部程序声明。WireGuard、Tailscale 的跨区段关联尚未转换为逻辑节点，引用行和原生区段按原位置保留。未装配的具名供应不能直接写回
  Surge，编码时也不会把缺失的外部资源当作空列表。
- [原生往返测试](../crates/convertor-model/tests/surge_roundtrip.rs) 读取 `mock_profile.conf` 和
  `conversion_profile.conf`，比较直接往返及 JSON 中转后的完整文本，检查字段修改、注释、未识别区段、混合换行和末尾换行。
- [注释和空白回归测试](../crates/convertor-model/tests/surge_comments.rs) 覆盖 120 组注释符、间距、换行和文件结尾的组合，
  另有 3 组无前置空白的标记和 7 组空行、注释及文件结尾样本。区段改名只替换名称，新增字段沿用同行分隔符。
  值中若有空白后紧跟 `#`、`;` 或 `//`，写出时用引号保护，避免重新读取时把值截断。

### Mihomo 原生文本往返

[`MihomoProfile::decode` 与 `encode`](../crates/convertor-model/src/client_profile/mihomo_profile.rs)
处理单份顶层为映射的 YAML，也接受空文件和纯注释文件。

- 新建文档的 `general` 默认启用混合端口 7890。读取原文时，若 `mixed-port` 缺省、为空或为零，`general` 为 `None`，写回保留原来的形式。
- `proxies`、`proxy-groups`、`rules`、[`proxy-providers`](https://wiki.metacubex.one/config/proxy-providers/)
  和 [`rule-providers`](https://wiki.metacubex.one/config/rule-providers/) 进入相应的类型化字段。
  具名供应按声明顺序保存。一个原生供应对应一个来源，内联正文与外部来源的备用内容都从 `payload` 读取。多来源供应需先完成装配。
- YAML 独立注释与空行由原生布局保存。写出时跳过 Fat Profile 的独立注释，包括 `classical` 规则供应的内联和备用正文中的注释。
  从其他客户端写入节点和组时，`apply_profile` 会舍弃这两类声明的行尾备注。原有 YAML 无修改往返仍保留全部注释。
- 其他顶层键（例如 `dns` 和 `tun`）保存在 `extra`。未识别的协议、策略组类型、规则和供应留在文档中，可通过
  `layout.unmodeled(section)` 查看。供应中的未知条目按名称和原位置保留，可通过 `layout.unmodeled_payload(section, name)`
  查看。
  已识别条目缺少必要参数、重复键或 YAML 语法错误会返回错误。
- [YAML 布局](../crates/convertor-model/src/client_profile/mihomo_profile/yaml.rs) 保留流式和块式写法、键序、引号和标量原始拼写。
  节点、组和具名供应支持用 `<<: *defaults` 合并单个顶层映射模板，未实现任意嵌套模板的递归求值。
- [往返测试](../crates/convertor-model/tests/mihomo_roundtrip.rs) 使用仓库中的 `mock_profile.yaml` 和
  `conversion_profile.yaml`，另测局部修改、增删条目、混合换行、模板和未知条目。

### Shadowrocket 原生文本往返

[`ShadowrocketProfile::decode` 与
`encode`](../crates/convertor-model/src/client_profile/shadowrocket_profile/document.rs)
处理原生 `.conf`。与 Surge 共用行内引号、注释和空白处理，按 Shadowrocket 的策略名称解析组成员和规则目标。

- `[General]` 的 `update-url` 对应 `general`。本地文件未设置地址时为 `None`，新建远程配置时由 `new(self_url)` 填入。
- `[Proxy Group]` 和 `[Rule]`
  进入类型化列表。原文显式声明的 [本地节点](https://github.com/LOWERTOP/Shadowrocket/blob/main/lazy_group.conf#L114-L150)
  保存在 `local_proxies`，可以通过 Fat Profile 修改。新建远程配置时，`apply_profile` 不把独立订阅节点写进 `.conf`。
- 本地节点、组和主规则中的独立注释和空行随条目列表读写。其他设置、区段及未建模的行按位置保留，可通过 `layout.verbatim_lines()` 查看。
  [往返测试](../crates/convertor-model/tests/shadowrocket_roundtrip.rs)
  覆盖[配置样本](../crates/convertor-model/tests/fixtures/shadowrocket.conf)、
  本地节点、远程配置和部分字段编辑。

### convertor-model 的 Fat Profile

[`profile::Profile`](../crates/convertor-model/src/profile.rs) 是 Convertor
内部流转的完整策略数据结构，容纳各客户端需要的字段并集。文件头、宿主设置与原生排版留在各自的客户端文档中。[内部配置示例](profile-example.json)
演示直接声明与嵌套引用，[多来源示例](provider-example.json) 同时使用具名区块和区段内供应。

三个有序列表和 classical 规则集正文共用 [`Entry<T, P>`](../crates/convertor-model/src/profile/entry.rs)。
`Item(T)` 直接定义一项，`Provider(Box<P>)` 在同一位置引入一批同类内容，`Comment(String)` 保存一行独立注释或空白。
[四个类型别名](../crates/convertor-model/src/profile.rs) 在使用处固定实体与供应的配对。例如 `Profile.proxies` 只接受 `ProxyEntry`。

| 使用位置 | 条目别名 | 实体 `T` | 就地供应 `P` |
|---|---|---|---|
| `Profile.proxies` | `ProxyEntry` | `Proxy` | `ProxyProvider` |
| `Profile.proxy_groups` | `ProxyGroupEntry` | `ProxyGroup` | `PolicyProvider` |
| `Profile.rules` | `RuleEntry` | `Rule` | `RuleSource<Rule>` |
| `RuleProvider::Classical` 的 `payload` | `RuleSetEntry` | `RuleSetItem` | `RuleSource<RuleSetItem>` |

[`profile::Rule` 和 `profile::RuleSetItem`](../crates/convertor-model/src/profile/rule.rs) 分别表示带目标的主规则和无目标的规则集条目。
主规则必须有 `profile::PolicyRef` 类型的目标。规则集条目在 JSON 中省略 `target`，显式传入 `"target": null` 也会被拒绝。
规则集的 JSON 和原生文本读写均拒绝终结条件 `MatchAll`（`FINAL` / `MATCH`）。
`Rule::into_rule_set_item()` 剥离目标，遇到终结规则返回 `None`。`RuleSetItem::with_target(target)` 使用引用方的策略还原主规则。
两种转换都保留匹配条件、选项原序、重复选项和行尾备注。

[`select_rules` 的结果](plan.md#规则选择) 可直接交给对应的列表。主规则用 `RuleEntry::Item(rule)` 放入 `Profile.rules`，
规则集载荷用 `payload.into_iter().map(RuleSetEntry::Item).collect()` 放入 classical 供应的内联正文。

三个独立具名列表 `proxy_providers`、`policy_providers` 和 `rule_providers` 分别直接保存 `ProxyProvider`、`PolicyProvider` 和 `RuleProvider`。
六个列表均保留声明顺序，缺省为空。API 5、6 按[交付契约](architecture.md#43-逐项语义补充)
从编排结果派生。它们的载荷不写回声明，也不加入 [Plan](plan.md)。

#### 声明位置与来源

- 独立列表中每个资源都必须有名称。节点和组直接读取 `ProxyProvider.name`、`PolicyProvider.name`。
  规则的名称与来源一起保存在 `RuleSource.name`，三种规则供应都可以通过 `RuleProvider::name()` 读取。
  JSON 中的 `name` 与 `sources` 同级。资源名和策略名分开管理。例如 Mihomo 的 [
  `use`](https://wiki.metacubex.one/config/proxy-groups/#use) 按名称使用节点供应。Fat Profile
  还支持具名的策略组供应，渲染器负责判断目标端的表达能力。
- 声明的 JSON 使用 `{"item": ...}`、`{"provider": ...}` 和 `{"comment": "# 自建节点"}`。
  独立注释按原位置参与读写，策略索引和实体提取跳过这些条目。空串或纯空白表示空行，行尾备注随实体或供应保存。
  Surge 和 Shadowrocket 保留原有缩进及 `#`、`;`、`//` 标记，写出无标记正文时补上 `# `。换行符由原生布局管理。
  `#!include` 等指令由原生文档单独处理，手写到 `Comment` 中只会作为注释输出。
- 单个 Provider 的 `name` 字段由 Serde 处理。省略时使用 [`ANONYMOUS_PROVIDER_NAME`](../crates/convertor-model/src/profile/provider.rs)，
  显式字符串按原值读取，`null` 会被拒绝。单独序列化或写回就地供应时省略匿名占位名。
  独立列表仍要求显式名称，名为 `ANONYMOUS_PROVIDER` 的资源在列表中按真实名称保存和引用。
  [Surge 分离配置](https://manual.nssurge.com/profile/format.html#detached-profile-section)中的一行
  `#!include A.dconf, B.dconf` 对应一个 `provider`，两份文件在同一个位置依次生效。组内的 [
  `policy-path`](https://manual.nssurge.com/policy-groups/policy-including.html) 属于该组，和在整个节点段引入资源的作用范围不同。
- 每条供应的 `sources` 保存有序的获取声明。客户端本地文件路径按原文保留。读取模型不访问网络或文件系统，不执行过滤、覆写或备用策略。

```json
{
  "provider": {
    "sources": [
      {"type":"file","path":"A.dconf"},
      {"type":"http","url":"https://example.com/nodes","interval":3600,"payload":[{"named":"入口"}]},
      {"type":"inline","payload":[{"named":"东京"}]}
    ]
  }
}
```

| [来源类型](../crates/convertor-model/src/profile/provider/source.rs) | 获取参数                                                                   | `payload`    |
|----------------------------------------------------------------------|----------------------------------------------------------------------------|--------------|
| `http`                                                               | 必填 `url`，可声明缓存 `path`、`interval`、`proxy`、`header`、`size-limit` | 可选备用内容 |
| `file`                                                               | 必填 `path`，可声明 `interval`                                             | 可选备用内容 |
| `inline`                                                             | 直接提供内容                                                               | 必填正文     |

`sources` 是 Convertor
组合多种来源的公共结构。各来源沿用 [Mihomo 节点供应](https://wiki.metacubex.one/config/proxy-providers/)的 `type` 与
`payload` 命名。外部来源未声明备用内容和显式提供空列表有区别。上例的「东京」独立于 HTTP 的成功与否，「入口」只出现在 HTTP
的备用声明里。备用内容对各类资源的实际支持由对应渲染器判断。

- [节点供应](../crates/convertor-model/src/profile/provider/proxy.rs) 保存 `health-check`、`age-secret-key`、`filter`、
  `exclude-filter`、`exclude-type` 与 `override`。健康检查的 `interval` 单位为秒，`timeout` 单位为毫秒。
- [具名规则集](../crates/convertor-model/src/profile/provider/rule.rs)
  按 [Mihomo 规则供应](https://wiki.metacubex.one/config/rule-providers/)的 `behavior` 区分 `domain`、`ipcidr` 和
  `classical`，保留 `format` 与 `path-in-bundle`。前两者的载荷为字符串列表，后者使用 `Vec<RuleSetEntry>`。
  例如 `[Ruleset Streaming]` 的两条规则间插入一行 `#!include` 时，内联正文依次为 `Item`、`Provider`、`Item`。
  这保留了有序引入关系，也区分了从同名区段引入内容和直接读取外部规则列表两种用法。
- `InlinePolicy<T>` 允许内联完整定义或用现有 `PolicyRef` 复用策略。需要读取对象时，`resolve(&index)`
  借用对应定义。就地内联的定义进入策略索引，引用不会产生同名副本。独立具名资源及外部备用内容不会被提前当作生效的节点或组。

#### 策略定义和引用

[`Policy`](../crates/convertor-model/src/profile/policy.rs) 是节点、策略组、通用内置动作和客户端原生动作的共同接口。组成员和主规则目标只保存
`PolicyRef`。读取 `reference.name()` 即可写出策略名，即使本次没有同名定义，也保留该引用。

需要访问定义时，调用 [`Profile::resolve_policy(&reference)`](../crates/convertor-model/src/profile/resolution.rs)
借用实际策略。内置动作由引用直接提供。`Named` 在节点和组的直接及就地内联定义中按原名精确查找，跳过未展开的引用。改名后旧引用仍指向原名称。找不到定义返回
`Missing`，同名定义超过一个返回 `Ambiguous`。这两个错误只影响查询该名称的操作。

批量访问时可复用 `profile.policy_index()`。索引借用当前配置，不进入 JSON。以[示例](profile-example.json)
中的「常用」组为例，它依次引用子组「媒体」、节点「入口」和内置动作 `DIRECT`。

| 操作                            | 结果                                                            |
|---------------------------------|-----------------------------------------------------------------|
| `index.direct_proxies("常用")`  | 仅「入口」。API 6 跳过子组和内置动作，只有子组的组返回空列表    |
| `index.flatten_proxies("常用")` | 「香港 01」、「入口」。按成员顺序递归取节点，保留重复出现的成员 |

两种操作都只读取已装配的成员。请求的名称指向节点时返回 `NotGroup`。递归平铺遇到环时返回 `GroupCycle`
及环路路径。[回归测试](../crates/convertor-model/tests/policy.rs) 覆盖名称绑定、重名、缺失和组嵌套。

### 旧版 convertor::core 的原生文档

下文描述 `convertor::core::profile` 的读写实现。

`core::profile::Profile` 保存主配置中的五类声明：

```rust
pub struct Profile {
    pub proxies: Vec<ProxyEntry>,
    pub proxy_providers: Vec<ProxyProvider>,
    pub proxy_groups: Vec<ProxyGroupEntry>,
    pub rule_providers: Vec<RuleProvider>,
    pub rules: Vec<RuleEntry>,
}

pub type ProxyEntry = SectionEntry<Proxy>;
pub type ProxyGroupEntry = SectionEntry<ProxyGroup>;
pub type RuleEntry = SectionEntry<Rule>;

pub enum SectionEntry<T> {
    Item(T),
    Include { sources: Vec<ExternalResource>, comment: Option<String> },
    Comment(String),
}
```

`SectionEntry` 表示一个条目；`Vec` 保留在 Profile 字段上。Comment 同时承载空行。include
与直接定义保持声明顺序。解析只读取传入的主文件，不联网、不访问引用文件、不递归展开。

`ClientProfile::Surge / Clash` 封装完整原生文档；`SurgeProfile`、`ClashProfile` 各自持有一个公共 `profile` 字段。Surge
保留头部、General、URL Rewrite、其它区段；Clash 保留其它顶级配置。区段顺序、末尾换行等属于原生文档元数据，不进入公共 Profile。

## 2. 节点、组与规则

### Proxy

`name / protocol / server / port` 表示节点名称、协议及地址。`password` 为可选值，未配置密码与空字符串不同。
`cipher / sni / udp / tfo / skip_cert_verify` 表示已建模的连接选项。`tags` 为节点标签，`extra` 保留其它协议字段，`comment`
保存附属注释。

### ProxyGroup

| 字段        | 意义                                                     |
|-------------|----------------------------------------------------------|
| name        | 原生组名                                                 |
| strategy    | select、url-test 或已有 smart 策略                       |
| members     | 节点、其它组或内置动作；类型为 ProxyGroupMemberName      |
| providers   | Mihomo 的 use 列表，保持列表顺序                         |
| policy_path | Surge 组自己的外部节点资源与更新间隔                     |
| options     | 检测 URL、间隔、容差、超时、lazy、状态码、过滤与扩展字段 |
| comment     | 附属注释                                                 |

`ProxyGroupMemberName` 包装 `PolicyNameRef`：`Named(String)` 是节点或组名，`BuiltIn(BuiltInPolicy)` 是 DIRECT、REJECT
等内置动作；名称在解析阶段不解成对象 ID，歧义由 Evaluator 报错。规则目标和下载策略分别用同形的 `RuleTargetName`、
`DownloadViaName`。`members` 与 `providers` 是两份独立列表，不表达交错排序。

Surge `policy-path` 始终属于原组，不生成 ProxyProvider，不修改根级声明顺序。Mihomo `use` 才引用根级命名
ProxyProvider。无对应客户端语义的字段组合在渲染时报错。

### Rule

`rule_type / value / target / options / comment` 分别表示规则类型、匹配值、目标、按顺序保存的选项及注释。FINAL/MATCH 没有
value。主规则具有 target；规则集合的规则不含 target。

RULE-SET 的 value 直接保存主文件中的名称、URL、文件路径或内置集合名。不会为每条引用生成 Provider。

## 3. Provider

只有主文件中真实的命名声明进入 `proxy_providers` / `rule_providers`。

| 字段            | 意义                                                       |
|-----------------|------------------------------------------------------------|
| name            | 配置中的声明名称，无生成 ID                                |
| source          | Inline 或 External(Http / File)                            |
| payload         | 声明中内嵌的内容；None 表示未声明，Some([]) 表示显式空内容 |
| update_interval | 更新间隔                                                   |
| request_headers | 请求头名称及多个值                                         |
| cache_path      | HTTP 资源的本地缓存路径，与 File 来源分开                  |
| download_via    | 下载使用的策略引用                                         |
| size_limit      | 内容大小限制                                               |
| extra / comment | 扩展字段与注释                                             |

ProxyProvider 额外保存 health_check、filter、exclude_filter、exclude_types、overrides。RuleProvider 额外保存
behavior、format。其 payload 为 `Classical(Vec<RuleEntry>)`、`Domain(Vec<String>)` 或 `IpCidr(Vec<String>)`，必须与 behavior
一致。

Surge `[Ruleset Streaming]` 映射为 name=Streaming、source=Inline、payload=Classical 的 RuleProvider。该区段中的 include
仍保存为条目。

不保存 resolved，不把下载结果写回 payload。Evaluator 的已解析依赖由调用方单独提供。

## 4. Parse / Render

```rust
pub trait Parse: Sized {
    fn parse(content: &str, client: ProxyClient) -> Result<Self, ParseError>;
}
pub trait Render {
    fn render(&self, content: &mut String, client: ProxyClient) -> Result<(), RenderError>;
}
```

Profile、ClientProfile、原生文档、节点、组、规则使用同一套运行时 client 参数。Clash 根部解析一次
YAML，再将字段传给子对象；渲染手工控制结构、分隔、转义与缩进。外部调用始终是：

```rust
let document = ClientProfile::parse(content, client)?;
let mut output = String::new();
document.render(&mut output, client)?;
```

渲染追加内容，不清空缓冲区。完整文档先验证并写入临时缓冲，失败不留下半份配置。结构化 Serde 与客户端语法分离；JSON
往返保留所有公共及原生文档字段。

## 5. 求值与旧转换的迁移

`EvaluationSource { source_id, client, profile }` 接收公共 Profile。Evaluator 不返回 General/DNS 等设置。调用方用
Plan.output.settings_source 找到基础 ClientProfile，并通过 `base.assemble(evaluation.profile)` 装配完整结果。

未提供的外部资源不能视为空内容。Evaluator 通过 ResolvedDependencies 接收外部节点和规则；Mihomo proxy-provider、Surge
policy-path、Mihomo rule-provider 与 Surge URL RULE-SET 均由 SourceProfile 加载流程解析，section include 仍明确报错。

调用方可以使用 `SubscriptionFetcher::resolve_node_dependencies(&sources, &supplied).await` 补齐 HTTP 节点资源，再调用
`evaluate`。下载结果留在依赖表，不写回主文件 payload。详细支持范围和示例见 [外部节点依赖](node-dependencies.md)。

旧转换组织逻辑位于私有 `core::legacy`，公共入口为 `core::conversion::convert`。结果 `ConvertedProfile` 将完整文档与
`proxy_exports / rule_exports` 分开。convd 缓存该结果，原有 Provider 下载端点读取导出表。confly 使用导出表生成链接。新
Evaluator 不运行旧自动整理流程。

## 6. 验收机制

### 固定主文件基线

- `test-assets/surge/mock_profile.conf`：直接定义与 include 混排、组内 policy-path、内嵌 Ruleset、命名/内置/URL/文件
  RULE-SET 引用。
- `test-assets/clash/mock_profile.yaml`：HTTP/File/Inline 节点 Provider、多个 use、HTTP/File/Inline 规则
  Provider、classical/domain/ipcidr payload、空 payload、扩展字段。
- 原有样本保存在对应 `conversion_profile.*`，继续服务旧转换和 HTTP/CLI 回归。

最低门槛：两份扩充后的 mock 执行 parse → render，以及 parse → JSON → parse JSON →
render，必须与源文件逐字节相同。不得通过修改源文件为实际输出、缓存整份原文或归一化比较绕过失败。

### 防止伪往返

- 对节点、组、引用位置、Provider 类型及 payload 内容作结构断言。
- 修改节点地址、组成员和规则目标后再渲染，重新解析并比较模型。
- 验证追加缓冲区、错误时完整文档不写入、Unicode/转义/未知字段/注释保留。
- 验证非法 payload/behavior、客户端不支持的字段组合及未展开引用。
- 任意其它输入要求已支持声明的语义保留，不承诺任意排版、任意注释位置都逐字节还原。

### 工作区回归

```sh
cargo test -p convertor
cargo test -p convd
cargo test -p confly
cargo check --workspace --all-targets
```

旧快照中的结构变化来自公共模型迁移，文本变化来自显式渲染格式；逐项审阅后更新。转换导出的规则/节点内容继续独立回归。

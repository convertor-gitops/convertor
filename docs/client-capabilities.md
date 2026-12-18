# 客户端协议能力核对记录

核对日期为 2026-12-17。本文说明 [convertor-model](../crates/convertor-model/src/client.rs) 中各项数据的依据和边界。原生能力与 Convertor 的解析、编码实现进度分别维护。各协议的结构化字段、原生参数及来源见[节点参数对照](proxy-parameters.md)和[全部示例](proxy-examples.json)。

## 从声明查询

在仓库根目录运行以下命令可直接查看三端 JSON，输出来自各端 Rust 声明。

```sh
cargo run -q -p convertor-model --example capabilities
cargo test -p convertor-model --test capability
```

- `client.capabilities()` 返回该端的清单。`capability(kind)`、`supports(kind)` 和 `kind.supported_clients()` 都从它派生。未登记表示没有确认该端提供这种节点，不能据此断言客户端明确禁止。
- `features.protocol` 是模型标识，`native_type` 是文档中的原生关键字。两个标识不一定相同。例如 Mihomo 的 HTTPS 以 HTTP 节点加 TLS 表达。
- `parameters` 记录核对过的协议参数名，不含所有通用字段，也不意味着能验证每个参数的每个取值。受限组合查看 `features.options`。参数附加版本要求查看 `feature_versions`，依据见 `source` 和 `additional_sources`。
- `availability` 使用客户端版本号。没有明确门槛就留空，不能用某次修复、文档更新时间或最低操作系统版本代替协议起始版本。
- `proxy.compatibility(client)` 默认按完整配置检查。传入 `ExportTarget` 可以指定平台、版本和交付视图。检查只读，不改节点、移除参数或阻塞 Plan 保存。
- `proxy.protocol.kind()` 从带参数的协议枚举派生查询标识。兼容性检查直接读取类型化选项。尚未映射的 `extra` 不充当认证字段，有扩展时保留未核实诊断。

报告保留每项诊断。明确不兼容时结论为 `Unsupported`，否则依次检查 `Unverified` 与 `Conditional`。只有已检查项均通过才报告 `Supported`。它不验证凭据真实性、真实网络连通性或尚未交给检查器的外部区段内容。

## 官方依据和核对范围

### [Surge](../crates/convertor-model/src/client/surge.rs)

按[协议总表](https://manual.nssurge.com/policies/overview.html)核对各协议页面，同时检查[通用参数](https://manual.nssurge.com/policies/parameters.html)、[TLS 参数](https://manual.nssurge.com/policies/tls.html)和 [UDP 支持表](https://manual.nssurge.com/policies/udp.html)。[VLESS](https://manual.nssurge.com/policies/vless.html) 按官方组合表检查，Vision 还会受 Encryption 约束。[Snell](https://manual.nssurge.com/policies/snell.html) 按协议版本分别判断混淆、复用和 UDP。

[WireGuard](https://manual.nssurge.com/policies/wireguard.html) 和 [Tailscale](https://manual.nssurge.com/policies/tailscale.html) 的完整配置需要命名区段。[SSH](https://manual.nssurge.com/policies/ssh.html) 使用密钥引用时另需 Keystore。[policy-path](https://manual.nssurge.com/policy-groups/policy-including.html) 从完整文件中只读取代理段。因此节点列表报告宿主区段依赖，不能假定附加区段会一起导入。

Snell 的 `obfs=tls` 与 [Shadow TLS](https://manual.nssurge.com/policies/tls.html#shadow-tls) 分开。前者在 Surge v4 协议配置中不可用，后者可以搭配 Snell v4。Shadow TLS v3 还要求 SNI。Mihomo 在 [Snell 的 obfs-opts](https://wiki.metacubex.one/config/proxies/snell/) 中选择一种模式。客户端能接受的版本值只用于配置检查，模型不会自动改写版本。

Surge Mac 6.12.0 的本地离线校验抽查了八份样本。VLESS TCP + TLS、gRPC + TLS、Snell v4 + HTTP 混淆、无混淆的 Snell v6 通过。gRPC + Vision、WebSocket + REALITY、Snell v6 + HTTP 混淆、SS 2022 的 ChaCha20 套件被拒。此项只检查原生配置解析。

### [Mihomo](../crates/convertor-model/src/client/mihomo.rs)

以[原版内核的出站协议目录](https://wiki.metacubex.one/config/proxies/)为入口，逐项对照各协议的配置示例和参数章节。另查 [TLS](https://wiki.metacubex.one/config/proxies/tls/)、[传输层](https://wiki.metacubex.one/config/proxies/transport/)、[前置代理](https://wiki.metacubex.one/config/proxies/dialer-proxy/)和[节点集合](https://wiki.metacubex.one/config/proxy-providers/content/)。不从 GUI 功能反推内核能力。

[VLESS](https://wiki.metacubex.one/config/proxies/vless/) 的独立传输选项无法单独证明任意组合成立。[AnyTLS](https://wiki.metacubex.one/config/proxies/anytls/) 明确排除 REALITY。[TUIC](https://wiki.metacubex.one/config/proxies/tuic/) 共用一个类型关键字，由认证参数区分 v4 和 v5。[代理组测速](https://wiki.metacubex.one/config/proxy-groups/#url)与[供应健康检查](https://wiki.metacubex.one/config/proxy-providers/#health-checkurl)不能自动替代节点级覆盖。

### [Shadowrocket](../crates/convertor-model/src/client/shadowrocket.rs)

[LOWERTOP 手册](https://lowertop.github.io/Shadowrocket/) 的[维护说明](https://github.com/LOWERTOP/Shadowrocket#readme)明确标注社区维护，覆盖正式版和 TestFlight。可用于查找术语和待核实项。下表的依据限定为开发者发布的信息。本轮未启动客户端或代理服务。

来源链为[开发者官网](https://shadowlaunch.com/) → [官方用户群](https://t.me/ShadowrocketApp) → [公告频道](https://t.me/s/ShadowrocketNews)，另查 [App Store 开发者版本记录](https://apps.apple.com/us/app/shadowrocket/id932747118)。只用正式发布记录和官方类型清单，未将测试版预告、第三方手册或同名协议在其他客户端的语法当作字段规范。

| 依据 | 用于确认 |
| --- | --- |
| [早期类型清单](https://t.me/s/ShadowrocketNews?before=377)、[2.2.12](https://t.me/s/ShadowrocketNews?after=380) | 基础协议及 TUIC 后端 |
| [2.2.24–30](https://t.me/s/ShadowrocketNews?before=421)、[2.2.33–35](https://t.me/s/ShadowrocketNews?before=442) | WireGuard、Vision、REALITY、TUIC v5、Hysteria2、Juicity |
| [2.2.44](https://t.me/s/ShadowrocketNews?after=565)、[2.2.46](https://t.me/s/ShadowrocketNews?before=646)、[2.2.54](https://t.me/s/ShadowrocketNews?before=719) | Hysteria2 URL、VMess/VLESS 的部分传输能力、Trojan REALITY |
| [2.2.61](https://t.me/s/ShadowrocketNews?before=893)、[2.2.64](https://t.me/s/ShadowrocketNews?before=939)、[2.2.79](https://t.me/s/ShadowrocketNews?before=1340) | SS UDP over TCP、AnyTLS、HTTP/3 |
| [2.2.81](https://t.me/s/ShadowrocketNews?before=1473)、[2.2.90](https://t.me/s/ShadowrocketNews?before=1581)、[2.2.92](https://t.me/s/ShadowrocketNews?before=1642) | Mieru、OpenConnect、TrustTunnel、MASQUE、Sudoku。Tailscale 记录为全局隧道，所以没有登记为独立代理节点 |

未找到开发者公开的完整节点参数名、取值及订阅 URI 映射表。`native_type` 暂为空，`parameters` 为空数组。已确认的特性仍记入对应的类型化声明。`ShareUri` 只说明有对应节点 URL 的记录，完整字段保真度仍返回 `Unverified`。API 1 采用外部节点订阅是[本项目的一期约定](architecture.md#L91)。

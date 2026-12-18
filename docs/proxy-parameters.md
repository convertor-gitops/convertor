# 代理节点参数对照

核对日期为 2026-12-17。这里记录 [Proxy](plan.md#proxy) 的第一版声明结构、原生参数名称和证据范围。客户端能力以 [Rust 清单](../crates/convertor-model/src/client.rs) 为准。[JSON 样本](proxy-examples.json) 覆盖全部 35 个协议标识，使用示例地址和占位凭据，未执行连接。

## 阅读方式

- 同一份协议配置可用于自建节点、上游节点和节点供应。只在目标客户端有明确对应时使用原生字段。空白或缺席表示本轮未确认映射。原生关键字及其可选值、版本限制见各列链接。Rust 名称属于模型 JSON。
- 表格路径从 `protocol` 开始，枚举分支也写在路径中。唯一的节点级例外是 `relay`。相同语义合并到同一个字段，原生值仍可能需要换单位、拆分或转换。复杂选项组以官方文档的结构入口为单位登记。
- 下表覆盖能力清单中的 Surge、Mihomo 协议参数名。原生参数出现于文档并不证明任意取值、跨项组合或分享格式均可用。这里只声明配置，不会访问地址、执行命令、加载脚本或读取密钥文件。
- 构造节点时以 `kind` 选择协议，额外的已知字段不可随意放到其他协议。未结构化的原生扩展可在 `extra` 中保留，仅供同端处理。客户端能力检查返回未核实，扩展不替代必填字段。Relay 暂时要求显式提供 `extra`，其他协议缺省为空。

## 公共字段

| 逻辑字段 | Surge | Mihomo |
|---|---|---|
| 常规远端 | 代理声明的主机与端口 | server、port |
| relay | underlying-proxy | dialer-proxy |
| probe.url / timeout_secs / udp | test-url、test-timeout、test-udp | 节点级覆盖未确认 |
| outbound | interface、allow-other-interface、dns-follow-interface、no-error-alert、ip-version、hybrid、tfo、tos、ecn、block-quic | interface-name、routing-mark、ip-version、tfo、mptcp、udp |
| tls | sni、skip-cert-verify、server-cert-verify-name、server-cert-fingerprint-sha256、alpn、client-fingerprint、ech-config、client-cert | sni 或 servername、skip-cert-verify、name-cert-verify、fingerprint、alpn、client-fingerprint、ech-opts、certificate、private-key |
| shadow_tls | shadow-tls-password、shadow-tls-version、shadow-tls-sni | shadow-tls-opts 或插件 |
| transport | ws、grpc、xhttp 等参数组合 | network 及各自的选项组 |

依据见 [Surge 出站](https://manual.nssurge.com/policies/parameters.html)、[TLS](https://manual.nssurge.com/policies/tls.html)、[UDP](https://manual.nssurge.com/policies/udp.html)，以及 [Mihomo 通用字段](https://wiki.metacubex.one/config/proxies/)、[TLS](https://wiki.metacubex.one/config/proxies/tls/) 和 [传输设置](https://wiki.metacubex.one/config/proxies/transport/)。公共选项仍受协议约束。远端主机使用 [Host](../crates/convertor-model/src/profile/proxy/host.rs)，接受域名和 IPv4、IPv6 字面量。WireGuard 的远端在各个 Peer。中继只描述连接关系。

## Shadowrocket 的证据范围

[开发者官网](https://shadowlaunch.com/)链接[用户群](https://t.me/ShadowrocketApp)，群说明链接[公告](https://t.me/s/ShadowrocketNews)。另核对了 [App Store](https://apps.apple.com/us/app/shadowrocket/id932747118)。[Shadowrocket 使用手册](https://lowertop.github.io/Shadowrocket/)由 [LOWERTOP 社区维护](https://github.com/LOWERTOP/Shadowrocket#readme)，含测试版资料。未找到覆盖这些节点的开发者全量参数和分享 URI 规范。按[正式发布记录](client-capabilities.md#shadowrocket)核对已公布的协议与特性，原生参数映射仍保留未核实状态。

| 已登记协议 | 核对入口 |
|---|---|
| lua、http、https、http2、socks5、socks5-tls、snell、brook、relay | [公告](https://t.me/s/ShadowrocketNews?before=377) |
| http3 | [公告](https://t.me/s/ShadowrocketNews?before=1340) |
| ss | [公告](https://t.me/s/ShadowrocketNews?before=893)、[补充1](https://t.me/s/ShadowrocketNews?before=377) |
| ssr、hysteria | [App Store](https://apps.apple.com/us/app/shadowrocket/id932747118)、[补充1](https://t.me/s/ShadowrocketNews?before=377) |
| vmess | [公告](https://t.me/s/ShadowrocketNews?before=719)、[补充1](https://t.me/s/ShadowrocketNews?before=377)、[补充2](https://t.me/s/ShadowrocketNews?before=646)、[App Store](https://apps.apple.com/us/app/shadowrocket/id932747118) |
| vless | [公告](https://t.me/s/ShadowrocketNews?before=421)、[补充1](https://t.me/s/ShadowrocketNews?before=377)、[补充2](https://t.me/s/ShadowrocketNews?before=646)、[补充3](https://t.me/s/ShadowrocketNews?before=719)、[App Store](https://apps.apple.com/us/app/shadowrocket/id932747118) |
| trojan | [公告](https://t.me/s/ShadowrocketNews?before=421)、[补充1](https://t.me/s/ShadowrocketNews?before=377)、[补充2](https://t.me/s/ShadowrocketNews?before=719) |
| hysteria2 | [公告](https://t.me/s/ShadowrocketNews?before=442)、[补充1](https://t.me/s/ShadowrocketNews?after=565) |
| tuic | [公告](https://t.me/s/ShadowrocketNews?after=380) |
| tuic-v5、juicity | [公告](https://t.me/s/ShadowrocketNews?before=442) |
| anytls | [公告](https://t.me/s/ShadowrocketNews?before=939) |
| wireguard | [公告](https://t.me/s/ShadowrocketNews?before=421) |
| ssh | [App Store](https://apps.apple.com/us/app/shadowrocket/id932747118) |
| masque | [公告](https://t.me/s/ShadowrocketNews?before=1581) |
| trust-tunnel、mieru、openconnect | [公告](https://t.me/s/ShadowrocketNews?before=1473) |
| sudoku | [公告](https://t.me/s/ShadowrocketNews?before=1642) |

以下仅见于当前 Shadowrocket 协议清单的类型，按可证实的范围保存。

- HTTP2、HTTP3 复用 HTTP 的逻辑参数。没有把 Surge 的 H2 CONNECT 等同于这里的 HTTP2。
- [Lua 后端示例](https://github.com/Shadowrocket/lua-backend)和[公告](https://t.me/s/ShadowrocketNews?before=377)能确认脚本和后端参数。模型用 URL 和参数对象承载。Relay 只保留原始选项。
- [Juicity 项目](https://github.com/juicity/juicity/blob/main/README.md)、[Brook 项目](https://github.com/txthinking/brook/blob/master/protocol/user.md)、[OpenConnect 手册](https://www.infradead.org/openconnect/manual.html)用于核对各自协议的基础字段。具体客户端是否支持每个参数仍待确认。

## 协议专属字段

WireGuard、Tailscale 的 `section_name` 可保留原生区段名。这里声明逻辑节点的配置，`section_name` 本身不提供密钥或登录身份。Surge 主配置需要同时写出所引用的区段，单独的代理列表需要宿主提供区段。SSH 和 WireGuard 的 Keystore 引用只存条目名，不能当作实际私钥跨端复用。参见 [Surge WireGuard](https://manual.nssurge.com/policies/wireguard.html)、[Tailscale](https://manual.nssurge.com/policies/tailscale.html)、[SSH](https://manual.nssurge.com/policies/ssh.html) 和 [policy-path](https://manual.nssurge.com/policy-groups/policy-including.html)。

TUIC v4 和 v5 分别使用令牌与 UUID 加密码。Mihomo 两者都写 `type: tuic`。Snell 的简单混淆与 Shadow TLS 分开记录。Hysteria2 用 `port_hopping.interval_secs` 表示固定秒数或 `{"min":15,"max":30}` 区间。后者目前只在 Mihomo 的 `hop-interval` 核实。高级插件、TLS Mirror、AmneziaWG 等未逐层类型化的配置保留原生结构，不能据此推断其跨端可移植性。

### http

[Http](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge http](https://manual.nssurge.com/policies/http.html) · [Mihomo http](https://wiki.metacubex.one/config/proxies/http/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `password` | password | password |
| `always_use_connect` | always-use-connect |  |
| `headers` | headers | headers |
| `tls.enabled` |  | tls |

### https

[Http](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge https](https://manual.nssurge.com/policies/http.html) · [Mihomo http](https://wiki.metacubex.one/config/proxies/http/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `password` | password | password |
| `always_use_connect` | always-use-connect |  |
| `headers` | headers | headers |
| `tls.sni` | sni | sni |
| `tls.skip_cert_verify` | skip-cert-verify | skip-cert-verify |
| `tls.enabled` |  | tls |
| `tls.verify_name` |  | name-cert-verify |
| `tls.fingerprint` |  | fingerprint |

### h2-connect

[H2Connect](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge h2-connect](https://manual.nssurge.com/policies/http.html)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username |  |
| `password` | password |  |
| `headers` | headers |  |
| `max_streams` | max-streams |  |
| `outbound.udp` | udp-relay |  |

### http2

[Http](../crates/convertor-model/src/profile/proxy/http.rs) · 仅有上述 Shadowrocket 类型依据。

### http3

[Http](../crates/convertor-model/src/profile/proxy/http.rs) · 仅有上述 Shadowrocket 类型依据。

### socks5

[Socks5](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge socks5](https://manual.nssurge.com/policies/socks5.html) · [Mihomo socks5](https://wiki.metacubex.one/config/proxies/socks/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `password` | password | password |
| `outbound.udp` | udp-relay | udp |
| `tls.enabled` |  | tls |

### socks5-tls

[Socks5](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge socks5-tls](https://manual.nssurge.com/policies/socks5.html) · [Mihomo socks5](https://wiki.metacubex.one/config/proxies/socks/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `password` | password | password |
| `outbound.udp` | udp-relay | udp |
| `tls.sni` | sni |  |
| `tls.skip_cert_verify` | skip-cert-verify | skip-cert-verify |
| `tls.enabled` |  | tls |
| `tls.fingerprint` |  | fingerprint |
| `tls.verify_name` |  | name-cert-verify |

### ss

[Shadowsocks](../crates/convertor-model/src/profile/proxy/secure.rs) · [Surge ss](https://manual.nssurge.com/policies/shadowsocks.html) · [补充](https://manual.nssurge.com/policies/tls.html) · [Mihomo ss](https://wiki.metacubex.one/config/proxies/ss/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `cipher` | encrypt-method | cipher |
| `password` | password | password |
| `outbound.udp` | udp-relay | udp |
| `udp_port` | udp-port |  |
| `plugin.obfs.mode` | obfs |  |
| `plugin.obfs.host` | obfs-host |  |
| `plugin.obfs.uri` | obfs-uri |  |
| `plugin.shadow_tls.password` | shadow-tls-password |  |
| `plugin.shadow_tls.version` | shadow-tls-version |  |
| `plugin.shadow_tls.sni` | shadow-tls-sni |  |
| `udp_over_tcp` |  | udp-over-tcp |
| `udp_over_tcp_version` |  | udp-over-tcp-version |
| `plugin` |  | plugin、plugin-opts |
| `client_fingerprint` |  | client-fingerprint |
| `smux` |  | smux |

### ssr

[ShadowsocksR](../crates/convertor-model/src/profile/proxy/secure.rs) · [Mihomo ssr](https://wiki.metacubex.one/config/proxies/ssr/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `cipher` |  | cipher |
| `password` |  | password |
| `obfs` |  | obfs |
| `protocol` |  | protocol |
| `obfs_param` |  | obfs-param |
| `protocol_param` |  | protocol-param |
| `outbound.udp` |  | udp |

### snell

[Snell](../crates/convertor-model/src/profile/proxy/secure.rs) · [Surge snell](https://manual.nssurge.com/policies/snell.html) · [补充](https://manual.nssurge.com/policies/tls.html) · [Mihomo snell](https://wiki.metacubex.one/config/proxies/snell/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `psk` | psk | psk |
| `version` | version | version |
| `reuse` | reuse | reuse |
| `obfs.mode` | obfs |  |
| `obfs.host` | obfs-host |  |
| `obfs.uri` | obfs-uri |  |
| `udp_port` | udp-port |  |
| `mode` | mode | mode |
| `shadow_tls.password` | shadow-tls-password |  |
| `shadow_tls.version` | shadow-tls-version |  |
| `shadow_tls.sni` | shadow-tls-sni |  |
| `user_key` |  | userkey |
| `outbound.udp` |  | udp |
| `obfs / shadow_tls / restls / jls` |  | obfs-opts |
| `client_fingerprint` |  | client-fingerprint |

### vmess

[Vmess](../crates/convertor-model/src/profile/proxy/streams.rs) · [Surge vmess](https://manual.nssurge.com/policies/vmess.html) · [Mihomo vmess](https://wiki.metacubex.one/config/proxies/vmess/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `uuid` | username | uuid |
| `cipher` | encrypt-method | cipher |
| `aead` | vmess-aead |  |
| `tls.enabled` | tls | tls |
| `transport.ws` | ws |  |
| `transport.ws.path` | ws-path |  |
| `transport.ws.headers` | ws-headers |  |
| `transport.http_upgrade` | ws-http-upgrade |  |
| `alter_id` |  | alterId |
| `global_padding` |  | global-padding |
| `authenticated_length` |  | authenticated-length |
| `packet_encoding` |  | packet-encoding |
| `outbound.udp` |  | udp |
| `tls.sni` |  | servername |
| `tls.alpn` |  | alpn |
| `tls.fingerprint` |  | fingerprint |
| `tls.client_fingerprint` |  | client-fingerprint |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `shadow_tls` |  | shadow-tls-opts |
| `restls` |  | restls-opts |
| `jls` |  | jls-opts |
| `reality` |  | reality-opts |
| `tls_mirror` |  | tlsmirror-opts |
| `transport` |  | network |
| `smux` |  | smux |

### vless

[Vless](../crates/convertor-model/src/profile/proxy/streams.rs) · [Surge vless](https://manual.nssurge.com/policies/vless.html) · [Mihomo vless](https://wiki.metacubex.one/config/proxies/vless/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `uuid` | username | uuid |
| `flow` | flow | flow |
| `reality.public_key` | reality-public-key |  |
| `reality.short_id` | reality-short-id |  |
| `reality.mldsa65_verify` | reality-mldsa65-verify |  |
| `encryption` | encryption | encryption |
| `tls.enabled` | tls | tls |
| `transport.ws` | ws |  |
| `transport.ws.path` | ws-path |  |
| `transport.ws.headers` | ws-headers |  |
| `transport.http_upgrade` | ws-http-upgrade |  |
| `transport.grpc` | grpc |  |
| `transport.grpc.service_name` | grpc-service-name |  |
| `transport.grpc.mode` | grpc-mode |  |
| `transport.grpc.authority` | grpc-authority |  |
| `transport.xhttp` | xhttp |  |
| `transport.xhttp.path` | xhttp-path |  |
| `transport.xhttp.host` | xhttp-host |  |
| `transport.xhttp.mode` | xhttp-mode |  |
| `transport.xhttp.headers` | xhttp-headers |  |
| `packet_encoding` |  | packet-encoding |
| `outbound.udp` |  | udp |
| `tls.sni` |  | servername |
| `tls.alpn` |  | alpn |
| `tls.fingerprint` |  | fingerprint |
| `tls.client_fingerprint` |  | client-fingerprint |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `shadow_tls` |  | shadow-tls-opts |
| `restls` |  | restls-opts |
| `jls` |  | jls-opts |
| `reality` |  | reality-opts |
| `transport` |  | network |
| `smux` |  | smux |

### trojan

[Trojan](../crates/convertor-model/src/profile/proxy/streams.rs) · [Surge trojan](https://manual.nssurge.com/policies/trojan.html) · [Mihomo trojan](https://wiki.metacubex.one/config/proxies/trojan/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `password` | password | password |
| `transport.ws` | ws |  |
| `transport.ws.path` | ws-path |  |
| `transport.ws.headers` | ws-headers |  |
| `transport.http_upgrade` | ws-http-upgrade |  |
| `tls.sni` | sni | sni |
| `tls.skip_cert_verify` | skip-cert-verify | skip-cert-verify |
| `outbound.udp` |  | udp |
| `tls.alpn` |  | alpn |
| `tls.client_fingerprint` |  | client-fingerprint |
| `tls.fingerprint` |  | fingerprint |
| `tls.verify_name` |  | name-cert-verify |
| `shadow_tls` |  | shadow-tls-opts |
| `restls` |  | restls-opts |
| `jls` |  | jls-opts |
| `ss` |  | ss-opts |
| `reality` |  | reality-opts |
| `transport` |  | network |
| `smux` |  | smux |

### hysteria

[Hysteria](../crates/convertor-model/src/profile/proxy/quic.rs) · [Mihomo hysteria](https://wiki.metacubex.one/config/proxies/hysteria/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `ports` |  | ports |
| `auth_str` |  | auth-str |
| `obfs` |  | obfs |
| `tls.alpn` |  | alpn |
| `protocol` |  | protocol |
| `up` |  | up |
| `down` |  | down |
| `tls.sni` |  | sni |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `recv_window_conn` |  | recv-window-conn |
| `recv_window` |  | recv-window |
| `disable_mtu_discovery` |  | disable_mtu_discovery |
| `tls.fingerprint` |  | fingerprint |
| `fast_open` |  | fast-open |

### hysteria2

[Hysteria2](../crates/convertor-model/src/profile/proxy/quic.rs) · [Surge hysteria2](https://manual.nssurge.com/policies/hysteria2.html) · [Mihomo hysteria2](https://wiki.metacubex.one/config/proxies/hysteria2/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `password` | password | password |
| `down` | download-bandwidth | down |
| `port_hopping.ports` | port-hopping | ports |
| `port_hopping.interval_secs` | port-hopping-interval | hop-interval |
| `obfs.salamander` | salamander-password |  |
| `obfs.gecko.password` | gecko-password |  |
| `up` |  | up |
| `bbr_profile` |  | bbr-profile |
| `obfs` |  | obfs |
| `obfs.salamander / obfs.gecko.password` |  | obfs-password |
| `obfs.gecko.min_packet_size` |  | obfs-min-packet-size |
| `obfs.gecko.max_packet_size` |  | obfs-max-packet-size |
| `tls.sni` |  | sni |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `tls.fingerprint` |  | fingerprint |
| `tls.alpn` |  | alpn |
| `realm` |  | realm-opts |
| `handshake_timeout_secs` |  | handshake-timeout |

### tuic

[Tuic](../crates/convertor-model/src/profile/proxy/quic.rs) · [Surge tuic](https://manual.nssurge.com/policies/tuic.html) · [Mihomo tuic](https://wiki.metacubex.one/config/proxies/tuic/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `token` | token | token |
| `tls.alpn` | alpn | alpn |
| `port_hopping.ports` | port-hopping |  |
| `port_hopping.interval_secs` | port-hopping-interval |  |
| `ip` |  | ip |
| `heartbeat_interval_ms` |  | heartbeat-interval |
| `disable_sni` |  | disable-sni |
| `reduce_rtt` |  | reduce-rtt |
| `request_timeout_ms` |  | request-timeout |
| `udp_relay_mode` |  | udp-relay-mode |
| `congestion_controller` |  | congestion-controller |
| `bbr_profile` |  | bbr-profile |
| `max_udp_relay_packet_size` |  | max-udp-relay-packet-size |
| `fast_open` |  | fast-open |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `max_open_streams` |  | max-open-streams |
| `tls.sni` |  | sni |

### tuic-v5

[TuicV5](../crates/convertor-model/src/profile/proxy/quic.rs) · [Surge tuic-v5](https://manual.nssurge.com/policies/tuic.html) · [Mihomo tuic](https://wiki.metacubex.one/config/proxies/tuic/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `uuid` | uuid | uuid |
| `password` | password | password |
| `tls.alpn` | alpn | alpn |
| `port_hopping.ports` | port-hopping |  |
| `port_hopping.interval_secs` | port-hopping-interval |  |
| `ip` |  | ip |
| `heartbeat_interval_ms` |  | heartbeat-interval |
| `disable_sni` |  | disable-sni |
| `reduce_rtt` |  | reduce-rtt |
| `request_timeout_ms` |  | request-timeout |
| `udp_relay_mode` |  | udp-relay-mode |
| `congestion_controller` |  | congestion-controller |
| `bbr_profile` |  | bbr-profile |
| `max_udp_relay_packet_size` |  | max-udp-relay-packet-size |
| `fast_open` |  | fast-open |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `max_open_streams` |  | max-open-streams |
| `tls.sni` |  | sni |

### anytls

[AnyTls](../crates/convertor-model/src/profile/proxy/streams.rs) · [Surge anytls](https://manual.nssurge.com/policies/anytls.html) · [Mihomo anytls](https://wiki.metacubex.one/config/proxies/anytls/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `password` | password | password |
| `reuse` | reuse |  |
| `tls.client_fingerprint` |  | client-fingerprint |
| `outbound.udp` |  | udp |
| `client_metadata` |  | client-metadata |
| `idle_session_check_interval_secs` |  | idle-session-check-interval |
| `idle_session_timeout_secs` |  | idle-session-timeout |
| `min_idle_session` |  | min-idle-session |
| `tls.sni` |  | sni |
| `tls.alpn` |  | alpn |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `shadow_tls` |  | shadow-tls-opts |
| `restls` |  | restls-opts |
| `jls` |  | jls-opts |

### wireguard

[WireGuard](../crates/convertor-model/src/profile/proxy/tunnel.rs) · [Surge wireguard](https://manual.nssurge.com/policies/wireguard.html) · [Mihomo wireguard](https://wiki.metacubex.one/config/proxies/wg/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `section_name` | section-name |  |
| `private_key.inline` | private-key | private-key |
| `private_key.keystore` | private-key-keystore-name |  |
| `ip` | self-ip | ip |
| `ipv6` | self-ip-v6 | ipv6 |
| `dns` | dns-server | dns |
| `prefer_ipv6` | prefer-ipv6 |  |
| `mtu` | mtu | mtu |
| `peers` | peer | peers |
| `peers[].allowed_ips` | allowed-ips | allowed-ips |
| `peers[].endpoint` | endpoint |  |
| `peers[].public_key` | public-key | public-key |
| `peers[].keepalive_secs` | keepalive | persistent-keepalive |
| `peers[].pre_shared_key` | preshared-key | pre-shared-key |
| `peers[].reserved` | client-id | reserved |
| `allow_peer_access` | allow-peer-access |  |
| `peer_passthrough_ports` | peer-passthrough-ports |  |
| `listen_port` | listen-port |  |
| `outbound.udp` |  | udp |
| `remote_dns_resolve` |  | remote-dns-resolve |
| `ip_stack` |  | ip-stack |
| `amnezia_wg` |  | amnezia-wg-option |

### tailscale

[Tailscale](../crates/convertor-model/src/profile/proxy/tunnel.rs) · [Surge tailscale](https://manual.nssurge.com/policies/tailscale.html) · [Mihomo tailscale](https://wiki.metacubex.one/config/proxies/tailscale/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `section_name` | section-name |  |
| `auth.auth_key` | auth-key | auth-key |
| `auth.interactive` | interactive-login |  |
| `control_url` | control-url | control-url |
| `hostname` | hostname | hostname |
| `auto_add_magic_dns_rule` | auto-add-magic-dns-rule |  |
| `derp_only` | derp-only |  |
| `exit_node` | exit-node | exit-node |
| `dns` | dns-server |  |
| `prefer_ipv6` | prefer-ipv6 |  |
| `mtu` | mtu |  |
| `idle_keepalive_secs` | idle-keepalive |  |
| `magic_dns_short_name` | magic-dns-short-name |  |
| `listen_port` | listen-port |  |
| `allow_peer_access` | allow-peer-access |  |
| `peer_passthrough_ports` | peer-passthrough-ports |  |
| `advertise_exit_node` | advertise-exit-node |  |
| `advertise_routes` | advertise-routes |  |
| `state_dir` |  | state-dir |
| `ephemeral` |  | ephemeral |
| `outbound.udp` |  | udp |
| `accept_routes` |  | accept-routes |
| `exit_node_allow_lan_access` |  | exit-node-allow-lan-access |

### easytier

[EasyTier](../crates/convertor-model/src/profile/proxy/network.rs) · [Mihomo easytier](https://wiki.metacubex.one/config/proxies/easytier/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `network_name` |  | network-name |
| `network_secret` |  | network-secret |
| `hostname` |  | hostname |
| `ipv4` |  | ipv4 |
| `dhcp` |  | dhcp |
| `peers` |  | peers |
| `secure_mode` |  | secure-mode |
| `local_private_key` |  | local-private-key |
| `local_public_key` |  | local-public-key |
| `listeners` |  | listeners |
| `no_listener` |  | no-listener |
| `mapped_listeners` |  | mapped-listeners |
| `exit_nodes` |  | exit-nodes |
| `proxy_networks` |  | proxy-networks |
| `instance_name` |  | instance-name |
| `state_dir` |  | state-dir |
| `outbound.udp` |  | udp |
| `accept_dns` |  | accept-dns |
| `enable_exit_node` |  | enable-exit-node |
| `enable_encryption` |  | enable-encryption |
| `encryption_algorithm` |  | encryption-algorithm |
| `private_mode` |  | private-mode |
| `latency_first` |  | latency-first |
| `disable_p2p` |  | disable-p2p |
| `enable_kcp_proxy` |  | enable-kcp-proxy |
| `disable_kcp_input` |  | disable-kcp-input |
| `enable_quic_proxy` |  | enable-quic-proxy |
| `disable_quic_input` |  | disable-quic-input |
| `mtu` |  | mtu |
| `tld_dns_zone` |  | tld-dns-zone |

### zerotier

[ZeroTier](../crates/convertor-model/src/profile/proxy/network.rs) · [Mihomo zerotier](https://wiki.metacubex.one/config/proxies/zerotier/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `network` |  | network |
| `state_dir` |  | state-dir |
| `identity_secret` |  | identity-secret |
| `planet` |  | planet |
| `mtu` |  | mtu |
| `physical_mtu` |  | physical-mtu |
| `ip_stack` |  | ip-stack |
| `primary_port` |  | primary-port |
| `secondary_port` |  | secondary-port |
| `tcp_fallback_mode` |  | tcp-fallback-mode |
| `tcp_fallback_relay` |  | tcp-fallback-relay |
| `remote_trace_target` |  | remote-trace-target |
| `remote_trace_level` |  | remote-trace-level |
| `low_bandwidth` |  | low-bandwidth |
| `encrypted_hello` |  | encrypted-hello |
| `orbit` |  | orbit |
| `outbound.udp` |  | udp |
| `remote_dns_resolve` |  | remote-dns-resolve |
| `dns` |  | dns |

### external

[External](../crates/convertor-model/src/profile/proxy/network.rs) · [Surge external](https://manual.nssurge.com/policies/external.html)

| 字段 | Surge | Mihomo |
|---|---|---|
| `exec` | exec |  |
| `local_port` | local-port |  |
| `args` | args |  |
| `addresses` | addresses |  |
| `outbound.udp` | udp-relay |  |

### lua

[Lua](../crates/convertor-model/src/profile/proxy/network.rs) · 仅有上述 Shadowrocket 类型依据。

### ssh

[Ssh](../crates/convertor-model/src/profile/proxy/secure.rs) · [Surge ssh](https://manual.nssurge.com/policies/ssh.html) · [Mihomo ssh](https://wiki.metacubex.one/config/proxies/ssh/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `auth.password` | password | password |
| `auth.keystore` | private-key |  |
| `idle_timeout_secs` | idle-timeout |  |
| `server_fingerprint` | server-fingerprint |  |
| `auth.private_key.key` |  | private-key |
| `auth.private_key.passphrase` |  | private-key-passphrase |
| `host_key` |  | host-key |
| `host_key_algorithms` |  | host-key-algorithms |

### masque

[Masque](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge masque](https://manual.nssurge.com/policies/masque.html) · [Mihomo masque](https://wiki.metacubex.one/config/proxies/masque/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `auth.basic.username` | username |  |
| `auth.basic.password` | password |  |
| `port_hopping.ports` | port-hopping |  |
| `port_hopping.interval_secs` | port-hopping-interval |  |
| `tls.alpn` | alpn |  |
| `auth.key_pair.private_key` |  | private-key |
| `auth.key_pair.public_key` |  | public-key |
| `ip` |  | ip |
| `ipv6` |  | ipv6 |
| `mtu` |  | mtu |
| `outbound.udp` |  | udp |
| `ip_stack` |  | ip-stack |
| `tls.sni` |  | sni |
| `remote_dns_resolve` |  | remote-dns-resolve |
| `dns` |  | dns |
| `congestion_controller` |  | congestion-controller |
| `bbr_profile` |  | bbr-profile |
| `handshake_timeout_secs` |  | handshake-timeout |
| `network` |  | network |

### trust-tunnel

[TrustTunnel](../crates/convertor-model/src/profile/proxy/http.rs) · [Surge trust-tunnel](https://manual.nssurge.com/policies/trust-tunnel.html) · [Mihomo trusttunnel](https://wiki.metacubex.one/config/proxies/trusttunnel/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` | username | username |
| `password` | password | password |
| `headers` | headers |  |
| `max_streams` | max-streams | max-streams |
| `quic` | h3 | quic |
| `client_random.auth_key` | client-random-auth-key |  |
| `client_random.prefix` | client-random-prefix |  |
| `tls.client_fingerprint` |  | client-fingerprint |
| `health_check` |  | health-check |
| `outbound.udp` |  | udp |
| `tls.sni` |  | sni |
| `tls.alpn` |  | alpn |
| `tls.skip_cert_verify` |  | skip-cert-verify |
| `tls.verify_name` |  | name-cert-verify |
| `congestion_controller` |  | congestion-controller |
| `bbr_profile` |  | bbr-profile |
| `max_connections` |  | max-connections |
| `min_streams` |  | min-streams |

### mieru

[Mieru](../crates/convertor-model/src/profile/proxy/streams.rs) · [Mihomo mieru](https://wiki.metacubex.one/config/proxies/mieru/)。此协议的主机在 `protocol.server`，单端口或范围在 `protocol.port`。

| 字段 | Surge | Mihomo |
|---|---|---|
| `port.range` |  | port-range |
| `transport` |  | transport |
| `username` |  | username |
| `password` |  | password |
| `multiplexing` |  | multiplexing |
| `handshake_mode` |  | handshake-mode |
| `traffic_pattern` |  | traffic-pattern |

### sudoku

[Sudoku](../crates/convertor-model/src/profile/proxy/streams.rs) · [Mihomo sudoku](https://wiki.metacubex.one/config/proxies/sudoku/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `key` |  | key |
| `aead_method` |  | aead-method |
| `padding_min` |  | padding-min |
| `padding_max` |  | padding-max |
| `table_type` |  | table-type |
| `custom_table` |  | custom-table |
| `custom_tables` |  | custom-tables |
| `multiplex` |  | multiplex |
| `http_mask` |  | httpmask |

### shadowquic

[ShadowQuic](../crates/convertor-model/src/profile/proxy/quic.rs) · [Mihomo shadowquic](https://wiki.metacubex.one/config/proxies/shadowquic/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `username` |  | username |
| `password` |  | password |
| `tls.sni` |  | sni |
| `tls.alpn` |  | alpn |
| `quic_versions` |  | quic-versions |
| `udp_over_stream` |  | udp-over-stream |
| `zero_rtt` |  | zero-rtt |
| `keep_alive_interval_ms` |  | keep-alive-interval |
| `congestion_controller` |  | congestion-controller |
| `up` |  | up |
| `down` |  | down |
| `cwnd` |  | cwnd |
| `bbr_profile` |  | bbr-profile |
| `max_datagram_frame_size` |  | max-datagram-frame-size |
| `max_open_streams` |  | max-open-streams |
| `recv_window_conn` |  | recv-window-conn |
| `recv_window` |  | recv-window |
| `disable_mtu_discovery` |  | disable-mtu-discovery |

### juicity

[Juicity](../crates/convertor-model/src/profile/proxy/quic.rs) · 仅有上述 Shadowrocket 类型依据。

### brook

[Brook](../crates/convertor-model/src/profile/proxy/network.rs) · 仅有上述 Shadowrocket 类型依据。

### relay

[Relay](../crates/convertor-model/src/profile/proxy/network.rs) · 仅有上述 Shadowrocket 类型依据。

### openconnect

[OpenConnect](../crates/convertor-model/src/profile/proxy/tunnel.rs) · 仅有上述 Shadowrocket 类型依据。

### openvpn

[OpenVpn](../crates/convertor-model/src/profile/proxy/tunnel.rs) · [Mihomo openvpn](https://wiki.metacubex.one/config/proxies/openvpn/)

| 字段 | Surge | Mihomo |
|---|---|---|
| `proto` |  | proto |
| `auth.password.username` |  | username |
| `auth.password.password` |  | password |
| `auth.certificate.cert` |  | cert |
| `auth.certificate.key` |  | key |
| `control_key.tls_auth.key` |  | tls-auth |
| `control_key.tls_auth.key_direction` |  | key-direction |
| `ca` |  | ca |
| `control_key.tls_crypt` |  | tls-crypt |
| `control_key.tls_crypt_v2` |  | tls-crypt-v2 |
| `peer_info` |  | peer-info |
| `ping` |  | ping |
| `ping_restart` |  | ping-restart |
| `tran_window` |  | tran-window |
| `handshake_timeout` |  | handshake-timeout |
| `dev` |  | dev |
| `cipher` |  | cipher |
| `data_ciphers` |  | data-ciphers |
| `data_ciphers_fallback` |  | data-ciphers-fallback |
| `digest` |  | auth |
| `comp_lzo` |  | comp-lzo |
| `outbound.udp` |  | udp |
| `mtu` |  | mtu |
| `ip_stack` |  | ip-stack |
| `relay` |  | dialer-proxy |
| `remote_dns_resolve` |  | remote-dns-resolve |
| `dns` |  | dns |

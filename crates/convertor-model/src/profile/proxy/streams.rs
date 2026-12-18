use super::super::ExtraFields;
use super::common::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// VMess，UUID 对应 Surge 的 username。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vmess {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户身份。
    pub uuid: Uuid,
    /// 旧协议的额外 ID 数量。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alter_id: Option<u32>,
    /// 加密方法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cipher: Option<String>,
    /// VMess AEAD 握手开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aead: Option<bool>,
    /// 全局填充。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_padding: Option<bool>,
    /// 长度认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authenticated_length: Option<bool>,
    /// UDP 封包方式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packet_encoding: Option<String>,
    /// TLS Mirror 的原生选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls_mirror: Option<ExtraFields>,
    /// 传输方式和对应参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<StreamTransport>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// Shadow TLS 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_tls: Option<ShadowTls>,
    /// Restls 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restls: Option<Restls>,
    /// JLS 认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jls: Option<Credentials>,
    /// REALITY 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reality: Option<Reality>,
    /// 流复用设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smux: Option<Smux>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// VLESS。传输、安全选项、Vision 与 Encryption 的组合由客户端能力判断。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vless {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户身份。
    pub uuid: Uuid,
    /// 流控名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow: Option<String>,
    /// VLESS Encryption 配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encryption: Option<String>,
    /// UDP 封包方式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packet_encoding: Option<String>,
    /// 传输方式和对应参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<StreamTransport>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// Shadow TLS 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_tls: Option<ShadowTls>,
    /// Restls 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restls: Option<Restls>,
    /// JLS 认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jls: Option<Credentials>,
    /// REALITY 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reality: Option<Reality>,
    /// 流复用设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smux: Option<Smux>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Trojan 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trojan {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 服务端密码。
    pub password: String,
    /// 附加 Shadowsocks 加密配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ss: Option<TrojanShadowsocks>,
    /// 传输方式和对应参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<StreamTransport>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// Shadow TLS 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_tls: Option<ShadowTls>,
    /// Restls 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restls: Option<Restls>,
    /// JLS 认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jls: Option<Credentials>,
    /// REALITY 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reality: Option<Reality>,
    /// 流复用设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smux: Option<Smux>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Trojan 的 ss-opts。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrojanShadowsocks {
    /// 启用附加加密。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 加密方法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// 附加密码。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

/// AnyTLS 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnyTls {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 认证密码。
    pub password: String,
    /// 是否复用连接。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reuse: Option<bool>,
    /// 显式指定的客户端元数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_metadata: Option<String>,
    /// 空闲会话检查间隔秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_session_check_interval_secs: Option<u64>,
    /// 空闲会话超时秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_session_timeout_secs: Option<u64>,
    /// 保留的最少空闲会话数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_idle_session: Option<u32>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// Shadow TLS 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_tls: Option<ShadowTls>,
    /// Restls 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restls: Option<Restls>,
    /// JLS 认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jls: Option<Credentials>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// REALITY 的配置，服务端名称由 TLS 设置中的 sni 提供。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reality {
    /// 服务端公钥。
    pub public_key: String,
    /// 短标识。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_id: Option<String>,
    /// ML-DSA-65 校验公钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mldsa65_verify: Option<String>,
    /// 密钥交换扩展开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub support_x25519mlkem768: Option<bool>,
}

/// 一次连接只选一种传输。客户端原生的选择开关与参数合并保存。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum StreamTransport {
    /// 直接 TCP。
    Tcp,
    /// WebSocket。
    Ws(WebSocket),
    /// HTTP Upgrade。
    HttpUpgrade(WebSocket),
    /// HTTP。
    Http(HttpTransport),
    /// HTTP/2。
    H2(H2Transport),
    /// gRPC。
    Grpc(Grpc),
    /// XHTTP。
    #[serde(rename = "xhttp")]
    XHttp(XHttp),
    /// mKCP，保留参数原文。
    Mkcp(ExtraFields),
    /// MeKya，保留参数原文。
    Mekya(ExtraFields),
}

/// WebSocket 和 HTTP Upgrade 的握手字段。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebSocket {
    /// 请求路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// 请求头。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 首包携带的数据上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_early_data: Option<u32>,
    /// 携带早期数据的请求头名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub early_data_header_name: Option<String>,
    /// HTTP Upgrade 快速打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_open: Option<bool>,
}

/// HTTP 传输参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpTransport {
    /// 请求方法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// 候选路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
    /// 请求头。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
}

/// HTTP/2 传输参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct H2Transport {
    /// 候选 Host。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<Vec<String>>,
    /// 请求路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// gRPC 传输参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grpc {
    /// 服务名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_name: Option<String>,
    /// 请求模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// 请求 authority。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authority: Option<String>,
    /// 客户端标识。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    /// 心跳间隔秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ping_interval_secs: Option<u64>,
    /// 最大连接数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<u32>,
    /// 最小流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_streams: Option<u32>,
    /// 最大流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streams: Option<u32>,
}

/// XHTTP 传输参数。高级填充与分包配置可通过原生扩展保留。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct XHttp {
    /// Host。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// 请求路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// 传输模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// 请求头。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 省略 gRPC 头。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_grpc_header: Option<bool>,
    /// 其他 XHTTP 原生字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Mieru 可在单一端口或端口区间上工作。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mieru {
    /// 远端域名或 IP 地址。
    pub server: super::Host,
    /// 端口选择。
    pub port: MieruPort,
    /// TCP 或 UDP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    /// 用户名。
    pub username: String,
    /// 密码。
    pub password: String,
    /// 复用级别。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplexing: Option<String>,
    /// 握手模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handshake_mode: Option<String>,
    /// 流量特征。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_pattern: Option<String>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 单一端口与端口范围互斥。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MieruPort {
    /// 单端口。
    Single(u16),
    /// 原生端口区间。
    Range(String),
}

/// Sudoku 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sudoku {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 客户端密钥。
    pub key: String,
    /// 加密方式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aead_method: Option<String>,
    /// 最小填充率。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_min: Option<u8>,
    /// 最大填充率。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_max: Option<u8>,
    /// 编码表类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_type: Option<String>,
    /// 自定义编码表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_table: Option<String>,
    /// 候选编码表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_tables: Option<Vec<String>>,
    /// 多路复用模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplex: Option<String>,
    /// HTTP 外观参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_mask: Option<HttpMask>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Sudoku HTTP 外观参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpMask {
    /// 禁用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable: Option<bool>,
    /// 模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// TLS 开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<bool>,
    /// 主机名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// 路径前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_root: Option<String>,
    /// 多路复用模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplex: Option<String>,
    /// 启用独立下行。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_pure_downlink: Option<bool>,
}

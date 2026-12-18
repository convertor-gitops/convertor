use super::super::ExtraFields;
use super::common::*;
use serde::{Deserialize, Serialize};

/// Shadowsocks（含 2022）。加密方法名称同时用于原生 cipher 和 encrypt-method。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shadowsocks {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 加密方法。
    pub cipher: String,
    /// 预共享密钥。部分客户端允许 none 方法省略此项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// 独立 UDP 端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_port: Option<u16>,
    /// 通过 TCP 承载 UDP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_over_tcp: Option<bool>,
    /// UDP over TCP 版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_over_tcp_version: Option<u8>,
    /// 插件及其参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<ShadowsocksPlugin>,
    /// 握手插件使用的客户端指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_fingerprint: Option<String>,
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

/// Shadowsocks 插件与插件专属选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ShadowsocksPlugin {
    /// HTTP 或 TLS 简单混淆。
    Obfs(SimpleObfs),
    /// Shadow TLS 握手。
    ShadowTls(ShadowTls),
    /// Restls 握手。
    Restls(Restls),
    /// JLS 认证。
    Jls(JlsPlugin),
    /// V2Ray 插件原生选项。
    V2ray(WebSocketPlugin),
    /// Gost 插件原生选项。
    Gost(WebSocketPlugin),
    /// Kcptun 插件原生选项。
    Kcptun(ExtraFields),
}

/// V2Ray 与 Gost 的 WebSocket 插件配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebSocketPlugin {
    /// 插件模式。
    pub mode: String,
    /// 握手主机。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// 请求路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// TLS 连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 多路复用开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mux: Option<bool>,
    /// 自定义请求头。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 使用 HTTP Upgrade。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_upgrade: Option<bool>,
}

/// Shadowsocks JLS 插件。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JlsPlugin {
    /// 握手主机。
    pub host: String,
    /// 认证用户名。
    pub username: String,
    /// 认证密码。
    pub password: String,
    /// 协议协商列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpn: Option<Vec<String>>,
}

/// 简单混淆字段。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimpleObfs {
    /// 混淆方式。
    pub mode: ObfsMode,
    /// 混淆主机名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// HTTP 混淆请求 URI。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// Simple-obfs 的两种模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ObfsMode {
    /// HTTP 混淆。
    Http,
    /// TLS 混淆。
    Tls,
}

/// ShadowsocksR 的认证协议与混淆参数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowsocksR {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 加密方法。
    pub cipher: String,
    /// 密码。
    pub password: String,
    /// SSR 认证协议。
    pub protocol: String,
    /// 协议参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol_param: Option<String>,
    /// 混淆方式。
    pub obfs: String,
    /// 混淆参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obfs_param: Option<String>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Snell。协议版本按用户声明保存，缺省时不代填。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snell {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 预共享密钥。
    pub psk: String,
    /// Snell 协议版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u8>,
    /// v6 ClientID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_key: Option<String>,
    /// 是否复用连接。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reuse: Option<bool>,
    /// v6 传输模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<SnellMode>,
    /// 独立 UDP 端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_port: Option<u16>,
    /// 简单混淆，支持范围随协议版本变化。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obfs: Option<SimpleObfs>,
    /// Shadow TLS 配置，独立于简单混淆。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_tls: Option<ShadowTls>,
    /// Restls 选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restls: Option<Restls>,
    /// JLS 认证。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jls: Option<Credentials>,
    /// 握手指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_fingerprint: Option<String>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Snell v6 传输模式名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SnellMode {
    /// 标准模式。
    Default,
    /// 不进行流量整形。
    Unshaped,
    /// 原始模式。
    UnsafeRaw,
}

/// SSH 的用户认证与服务端身份校验。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ssh {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    pub username: String,
    /// 认证配置。
    pub auth: SshAuth,
    /// 连接空闲超时秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_timeout_secs: Option<u64>,
    /// 服务端密钥指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_fingerprint: Option<String>,
    /// 服务端主机公钥列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_key: Option<Vec<String>>,
    /// 接受的主机密钥算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_key_algorithms: Option<Vec<String>>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 区分本地密钥库名与实际私钥内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SshAuth {
    /// 密码认证。
    Password(String),
    /// 引用命名密钥。
    Keystore(String),
    /// 私钥内容或客户端可访问的文件路径。
    PrivateKey {
        /// 原生 private-key 字段。路径由客户端处理，模型不读取文件。
        key: String,
        /// 私钥口令。
        #[serde(skip_serializing_if = "Option::is_none")]
        passphrase: Option<String>,
    },
}

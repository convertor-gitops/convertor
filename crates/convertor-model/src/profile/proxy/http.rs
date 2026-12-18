use super::super::ExtraFields;
use super::common::*;
use serde::{Deserialize, Serialize};

/// HTTP 系列代理。协议变体区分 HTTP、HTTPS 和独立的 HTTP/2、HTTP/3 类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Http {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 密码，显式空密码与缺省分开表达。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// 握手头部。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 是否总是使用 CONNECT。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub always_use_connect: Option<bool>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// HTTP/2 CONNECT 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct H2Connect {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 密码，显式空密码与缺省分开表达。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// 握手头部。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 每条连接的并发流上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streams: Option<u32>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// SOCKS5 与 SOCKS5 over TLS。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Socks5 {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 密码，显式空密码与缺省分开表达。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// TrustTunnel 的认证和多路复用选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustTunnel {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    pub username: String,
    /// 密码。
    pub password: String,
    /// 代理握手头部。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Headers>,
    /// 使用 HTTP/3 对应 Surge 的 h3 和 Mihomo 的 quic。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quic: Option<bool>,
    /// 每条连接的流上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streams: Option<u32>,
    /// 每条连接的最小流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_streams: Option<u32>,
    /// 连接数上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<u32>,
    /// 健康检查。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check: Option<bool>,
    /// 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// ClientHello 的认证或前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_random: Option<ClientRandom>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 两种互斥的 ClientHello 随机字段设置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientRandom {
    /// 用于生成认证数据的密钥。
    AuthKey(String),
    /// 固定前缀。
    Prefix(String),
}

/// MASQUE 的 HTTP 认证和密钥对接入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Masque {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 服务端要求的认证方式。
    pub auth: MasqueAuth,
    /// 出站模式，例如 quic、h2、h3-l4proxy。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// 自定义请求 URI，订阅格式映射待核实。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// 端口跳跃。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_hopping: Option<PortHopping>,
    /// 本地 IPv4 前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// 本地 IPv6 前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<String>,
    /// 隧道 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// IP 栈设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_stack: Option<IpStack>,
    /// 远程解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_dns_resolve: Option<bool>,
    /// DNS 服务器列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Vec<String>>,
    /// 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// 握手超时秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handshake_timeout_secs: Option<u64>,
    /// TLS 连接设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tls: Option<TlsOptions>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 不同 MASQUE 接入类型所需的凭据。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MasqueAuth {
    /// 未指定 HTTP 认证。
    Anonymous,
    /// HTTP 用户名与密码。
    Basic(Credentials),
    /// 使用密钥对接入。
    KeyPair {
        /// 客户端私钥。
        private_key: String,
        /// 服务端公钥。
        public_key: String,
    },
}

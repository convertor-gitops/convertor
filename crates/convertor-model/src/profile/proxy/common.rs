use super::Host;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 有固定远端的协议共用的连接地址，不触发 DNS 解析。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// 远端域名、IPv4 或 IPv6 地址。
    pub server: Host,
    /// 服务端口。
    pub port: u16,
}

/// 同一名称可有多个请求头值。
pub type Headers = BTreeMap<String, Vec<String>>;

/// 可复用的出站参数。特定协议、客户端和版本能否承载这些设置由能力检查判断。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboundOptions {
    /// UDP 转发开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp: Option<bool>,
    /// TCP Fast Open。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tfo: Option<bool>,
    /// 多路径 TCP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mptcp: Option<bool>,
    /// 绑定的网络接口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<String>,
    /// 出站路由标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_mark: Option<u32>,
    /// 出站地址族偏好。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_version: Option<String>,
    /// 指定接口不可用时是否允许其他接口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_other_interface: Option<bool>,
    /// DNS 查询是否跟随绑定接口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_follow_interface: Option<bool>,
    /// 是否禁用错误提示。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_error_alert: Option<bool>,
    /// 混合出站模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<String>,
    /// IP 服务类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tos: Option<u8>,
    /// 显式拥塞通知模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecn: Option<String>,
    /// QUIC 拦截模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_quic: Option<String>,
}

/// TLS 配置。仅显式填写的选项参与交付，不为客户端补写默认值。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TlsOptions {
    /// 适用于 TLS 可选的协议。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 服务名称，包含原生 servername 的语义。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sni: Option<String>,
    /// 应用层协议协商顺序。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpn: Option<Vec<String>>,
    /// 跳过证书校验。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_cert_verify: Option<bool>,
    /// 单独指定证书校验名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_name: Option<String>,
    /// 服务端证书指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// 客户端握手指纹。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_fingerprint: Option<String>,
    /// 加密 ClientHello 设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ech: Option<EchOptions>,
    /// 客户端身份证书。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_certificate: Option<ClientCertificate>,
}

/// 加密 ClientHello 选项。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EchOptions {
    /// 启用 ECH。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// ECH 配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<String>,
    /// 查询 ECH 配置时的服务器名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_server_name: Option<String>,
}

/// 双向 TLS 客户端身份的两种来源。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientCertificate {
    /// 按名称引用本地证书。
    Keystore(String),
    /// 同时提供证书和私钥。
    Inline {
        /// 客户端证书。
        certificate: String,
        /// 配对的私钥。
        private_key: String,
    },
}

/// Shadow TLS 配置。与 simple-obfs 的 TLS 模式独立。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowTls {
    /// 握手密码。
    pub password: String,
    /// Shadow TLS 版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u8>,
    /// 握手主机名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sni: Option<String>,
    /// 握手协议列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpn: Option<Vec<String>>,
}

/// Restls 配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Restls {
    /// 认证密码。
    pub password: String,
    /// 握手主机名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// 协议版本提示。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_hint: Option<String>,
    /// 握手后载体流量脚本原文。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
}

/// 用户名与密码认证。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    /// 用户名。
    pub username: String,
    /// 密码，显式空字符串保留。
    pub password: String,
}

/// 端口跳跃。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortHopping {
    /// 端口列表或区间表达式。
    pub ports: String,
    /// 跳跃间隔，单位为秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_secs: Option<HopInterval>,
}

/// 跳端口间隔（秒）。Mihomo Hysteria2 还允许指定随机区间。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum HopInterval {
    /// 固定秒数。
    Fixed(u64),
    /// 最小、最大间隔组成的区间。
    Range {
        /// 间隔下界。
        min: u64,
        /// 间隔上界。
        max: u64,
    },
}

/// 内置 IP 栈的声明参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpStack {
    /// 栈类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// TCP 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
}

/// 流复用设置。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Smux {
    /// 是否启用。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 复用协议。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    /// 最大连接数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<u32>,
    /// 每条连接的最小流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_streams: Option<u32>,
    /// 每条连接的最大流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_streams: Option<u32>,
    /// 是否统计流量。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statistic: Option<bool>,
    /// 是否只复用 TCP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_tcp: Option<bool>,
    /// 是否启用填充。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<bool>,
    /// Brutal 参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brutal: Option<BrutalOptions>,
}

/// Brutal 流控设置。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrutalOptions {
    /// 启用开关。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// 上行带宽及单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// 下行带宽及单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,
}

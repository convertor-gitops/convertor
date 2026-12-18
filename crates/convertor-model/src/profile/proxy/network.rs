use super::super::ExtraFields;
use super::common::*;
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// EasyTier 虚拟网络。远端连接由 peers 或监听端配置决定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EasyTier {
    /// 网络名称。
    pub network_name: String,
    /// 网络密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_secret: Option<String>,
    /// 主机名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// 覆盖网络 IPv4 地址及前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv4: Option<String>,
    /// 自动获取网络地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhcp: Option<bool>,
    /// 远端连接地址列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peers: Option<Vec<String>>,
    /// 安全模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secure_mode: Option<bool>,
    /// 本地私钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_private_key: Option<String>,
    /// 本地公钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_public_key: Option<String>,
    /// 监听地址列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listeners: Option<Vec<String>>,
    /// 禁用监听。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_listener: Option<bool>,
    /// 端口映射后的监听地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapped_listeners: Option<Vec<String>>,
    /// 出口节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_nodes: Option<Vec<String>>,
    /// 代理网段。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_networks: Option<Vec<String>>,
    /// 实例名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_name: Option<String>,
    /// 状态目录。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_dir: Option<String>,
    /// 接受 DNS。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_dns: Option<bool>,
    /// 宣告出口节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_exit_node: Option<bool>,
    /// 启用加密。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_encryption: Option<bool>,
    /// 加密算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encryption_algorithm: Option<String>,
    /// 私有模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private_mode: Option<bool>,
    /// 延迟优先。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_first: Option<bool>,
    /// 禁用点对点连接。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_p2p: Option<bool>,
    /// 启用 KCP 代理。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_kcp_proxy: Option<bool>,
    /// 禁用 KCP 入站。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_kcp_input: Option<bool>,
    /// 启用 QUIC 代理。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_quic_proxy: Option<bool>,
    /// 禁用 QUIC 入站。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_quic_input: Option<bool>,
    /// 接口 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// 内部 DNS 域。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tld_dns_zone: Option<String>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// ZeroTier 虚拟网络。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZeroTier {
    /// 网络 ID，保留前导零。
    pub network: String,
    /// 状态目录。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_dir: Option<String>,
    /// 节点身份。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_secret: Option<String>,
    /// Planet 配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planet: Option<String>,
    /// 接口 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// 物理 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical_mtu: Option<u16>,
    /// IP 栈设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_stack: Option<IpStack>,
    /// 主 UDP 端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_port: Option<u16>,
    /// 次 UDP 端口，允许 -1。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_port: Option<i32>,
    /// TCP 中继回退模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_fallback_mode: Option<String>,
    /// 中继服务器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_fallback_relay: Option<String>,
    /// 远程跟踪目标。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_trace_target: Option<String>,
    /// 跟踪级别。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_trace_level: Option<u32>,
    /// 低带宽模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_bandwidth: Option<bool>,
    /// 加密 Hello。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encrypted_hello: Option<bool>,
    /// 私有根服务器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orbit: Option<Vec<Moon>>,
    /// 远端解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_dns_resolve: Option<bool>,
    /// 解析服务器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Vec<String>>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// ZeroTier Moon 标识。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moon {
    /// World ID。
    pub world: String,
    /// 根节点 ID。
    pub seed: String,
}

/// Surge 外部程序声明。模型仅保存参数，从不启动程序。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct External {
    /// 可执行文件路径。
    pub exec: String,
    /// 程序提供的本地 SOCKS5 端口。
    pub local_port: u16,
    /// 有序参数列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    /// 排除的远端地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<IpAddr>>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Brook 的基础连接参数，客户端分享链接映射待核实。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brook {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 认证密码。
    pub password: String,
    /// 用户令牌。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Shadowrocket Lua 后端。脚本引用与后端自定义参数仅作数据保存。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lua {
    /// 脚本资源地址。
    pub url: HttpUrl,
    /// 后端自行定义的参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<ExtraFields>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// Shadowrocket Relay 节点。官方只确认了类型，原生配置保留为不透明数据。
/// 这是独立的协议，与前置代理引用 [`ProxyRelay`](super::ProxyRelay) 分开。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relay {
    /// 未经核实的原生配置。
    pub extra: ExtraFields,
    /// 出站选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
}

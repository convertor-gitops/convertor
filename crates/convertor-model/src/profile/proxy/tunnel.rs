use super::super::ExtraFields;
use super::common::*;
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr};

/// WireGuard 接口。远端地址由各自的 Peer 持有。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireGuard {
    /// 本地密钥或宿主密钥库引用。
    pub private_key: WireGuardKey,
    /// 隧道内 IPv4 地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<Ipv4Addr>,
    /// 隧道内 IPv6 地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6: Option<Ipv6Addr>,
    /// 有序对端列表，单个对端也使用此列表。
    pub peers: Vec<WireGuardPeer>,
    /// 原生配置中引用的区段名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_name: Option<String>,
    /// DNS 服务器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Vec<String>>,
    /// 优先 IPv6。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefer_ipv6: Option<bool>,
    /// 隧道 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// 本地监听端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<u16>,
    /// 允许对端主动访问本机。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_peer_access: Option<bool>,
    /// 允许直达本机的端口范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_passthrough_ports: Option<String>,
    /// 在远端解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_dns_resolve: Option<bool>,
    /// IP 栈设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_stack: Option<IpStack>,
    /// AmneziaWG 原生设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amnezia_wg: Option<ExtraFields>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// WireGuard 私钥的提供方式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireGuardKey {
    /// 内联密钥。
    Inline(String),
    /// 引用宿主 Keystore 中的命名密钥。
    Keystore(String),
}

/// 一个 WireGuard 对端。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireGuardPeer {
    /// 对端公钥。
    pub public_key: String,
    /// 对端地址，允许使用监听端口等待接入的模式省略。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<Endpoint>,
    /// 对端可路由的 CIDR 列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_ips: Option<Vec<String>>,
    /// 额外预共享密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_shared_key: Option<String>,
    /// 保活间隔秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keepalive_secs: Option<u16>,
    /// 保留的三个字节，对应 Surge client-id 和 Mihomo reserved。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserved: Option<[u8; 3]>,
}

/// Tailscale 通过控制面发现对端。交互登录不包含本地登录状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tailscale {
    /// 登录方式。
    pub auth: TailscaleAuth,
    /// 当前设备名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// 自定义控制服务地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<HttpUrl>,
    /// 出口节点名称、标识或地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_node: Option<String>,
    /// 原生配置中引用的区段名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_name: Option<String>,
    /// DNS 服务器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Vec<String>>,
    /// 优先 IPv6。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefer_ipv6: Option<bool>,
    /// 隧道 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// 本地监听端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listen_port: Option<u16>,
    /// 允许对端主动访问本机。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_peer_access: Option<bool>,
    /// 允许直达本机的端口范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_passthrough_ports: Option<String>,
    /// 自动添加 MagicDNS 规则。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_add_magic_dns_rule: Option<bool>,
    /// 允许使用短名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magic_dns_short_name: Option<bool>,
    /// 仅使用 DERP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub derp_only: Option<bool>,
    /// 空闲会话保留秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_keepalive_secs: Option<i64>,
    /// 宣告本机作为出口节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advertise_exit_node: Option<bool>,
    /// 本机宣告的路由。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advertise_routes: Option<Vec<String>>,
    /// 状态目录。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state_dir: Option<String>,
    /// 临时节点。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral: Option<bool>,
    /// 接收子网路由。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_routes: Option<bool>,
    /// 允许使用出口时访问本地网络。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit_node_allow_lan_access: Option<bool>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 登录方式二选一。交互式登录依赖本地授权。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TailscaleAuth {
    /// 注册密钥。
    AuthKey(String),
    /// 在目标客户端完成登录。
    Interactive,
}

/// OpenVPN 配置。密钥与证书仅作为配置数据保存。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenVpn {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 传输协议。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proto: Option<String>,
    /// CA 证书。
    pub ca: String,
    /// 用户认证方式。
    pub auth: OpenVpnAuth,
    /// 控制通道密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_key: Option<OpenVpnControlKey>,
    /// 客户端信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peer_info: Option<BTreeMap<String, String>>,
    /// 心跳间隔。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ping: Option<u32>,
    /// 心跳重启阈值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ping_restart: Option<u32>,
    /// 旧数据密钥保留时间。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tran_window: Option<u32>,
    /// 握手超时。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handshake_timeout: Option<u32>,
    /// 虚拟设备类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev: Option<String>,
    /// 加密算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cipher: Option<String>,
    /// 数据加密算法列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_ciphers: Option<Vec<String>>,
    /// 数据加密回退算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_ciphers_fallback: Option<String>,
    /// 原生 auth 消息摘要算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// LZO 压缩配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comp_lzo: Option<String>,
    /// 隧道 MTU。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mtu: Option<u16>,
    /// IP 栈设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_stack: Option<IpStack>,
    /// 远端解析。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_dns_resolve: Option<bool>,
    /// DNS 服务器列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns: Option<Vec<String>>,
    /// 出站连接选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<OutboundOptions>,
    /// 尚未建模的原生扩展，不用于覆盖结构化字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// OpenVPN 认证。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum OpenVpnAuth {
    /// 用户名与密码。
    Password(Credentials),
    /// 客户端证书与密钥。
    Certificate {
        /// 证书内容。
        cert: String,
        /// 私钥内容。
        key: String,
    },
}

/// OpenVPN 控制通道的互斥选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum OpenVpnControlKey {
    /// 使用预共享密钥。
    TlsAuth {
        /// 密钥内容。
        key: String,
        /// 认证方向。
        #[serde(skip_serializing_if = "Option::is_none")]
        key_direction: Option<String>,
    },
    /// 静态控制通道密钥。
    TlsCrypt(String),
    /// v2 控制通道密钥。
    TlsCryptV2(String),
}

/// OpenConnect 的服务器与登录选项。具体客户端分享格式待核实。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenConnect {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 登录路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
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

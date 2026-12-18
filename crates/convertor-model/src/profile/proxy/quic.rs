use super::super::ExtraFields;
use super::common::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// TUIC v4 使用令牌认证。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuic {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// v4 令牌。
    pub token: String,
    /// 端口跳跃。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_hopping: Option<PortHopping>,
    /// 心跳间隔毫秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_interval_ms: Option<u64>,
    /// 禁用 SNI。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_sni: Option<bool>,
    /// 启用低延迟握手。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_rtt: Option<bool>,
    /// 请求超时毫秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_timeout_ms: Option<u64>,
    /// UDP 转发模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_relay_mode: Option<String>,
    /// 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// UDP 转发包大小上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_udp_relay_packet_size: Option<u32>,
    /// 快速打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_open: Option<bool>,
    /// 最大并发流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_open_streams: Option<u32>,
    /// 连接 IP 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<std::net::IpAddr>,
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

/// TUIC v5 同时需要 UUID 和密码。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TuicV5 {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户身份。
    pub uuid: Uuid,
    /// 用户密码。
    pub password: String,
    /// 端口跳跃。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_hopping: Option<PortHopping>,
    /// 心跳间隔毫秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_interval_ms: Option<u64>,
    /// 禁用 SNI。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_sni: Option<bool>,
    /// 启用低延迟握手。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reduce_rtt: Option<bool>,
    /// 请求超时毫秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_timeout_ms: Option<u64>,
    /// UDP 转发模式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_relay_mode: Option<String>,
    /// 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// UDP 转发包大小上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_udp_relay_packet_size: Option<u32>,
    /// 快速打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_open: Option<bool>,
    /// 最大并发流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_open_streams: Option<u32>,
    /// 连接 IP 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<std::net::IpAddr>,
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

/// Hysteria v1 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hysteria {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 字符串认证凭据。
    pub auth_str: String,
    /// 候选端口范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<String>,
    /// 混淆密码。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obfs: Option<String>,
    /// 底层协议名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    /// 上行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// 下行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,
    /// 连接接收窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recv_window_conn: Option<u64>,
    /// 接收窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recv_window: Option<u64>,
    /// 禁止路径 MTU 探测。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_mtu_discovery: Option<bool>,
    /// 快速打开。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_open: Option<bool>,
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

/// Hysteria v2 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hysteria2 {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 认证密码。
    pub password: String,
    /// 端口跳跃。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port_hopping: Option<PortHopping>,
    /// 混淆参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obfs: Option<Hysteria2Obfs>,
    /// 上行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// 下行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// Realm 原生配置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<ExtraFields>,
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

/// 两种混淆方式互斥。密码属于被选中的方式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Hysteria2Obfs {
    /// Salamander 密码。
    Salamander(String),
    /// Gecko 密码与可选的包大小范围。
    Gecko {
        /// 混淆密码。
        password: String,
        /// 最小包大小，字节。
        #[serde(skip_serializing_if = "Option::is_none")]
        min_packet_size: Option<u32>,
        /// 最大包大小，字节。
        #[serde(skip_serializing_if = "Option::is_none")]
        max_packet_size: Option<u32>,
    },
}

/// ShadowQUIC 代理。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowQuic {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户名。
    pub username: String,
    /// 密码。
    pub password: String,
    /// 可选 QUIC 版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quic_versions: Option<Vec<String>>,
    /// UDP 经数据流转发。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_over_stream: Option<bool>,
    /// 启用 0-RTT。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zero_rtt: Option<bool>,
    /// 保活间隔毫秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive_interval_ms: Option<u64>,
    /// 拥塞控制算法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_controller: Option<String>,
    /// 上行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// 下行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,
    /// 拥塞窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cwnd: Option<u32>,
    /// BBR 参数档位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbr_profile: Option<String>,
    /// 数据报帧大小上限。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_datagram_frame_size: Option<u32>,
    /// 最大并发流数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_open_streams: Option<u32>,
    /// 连接接收窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recv_window_conn: Option<u64>,
    /// 接收窗口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recv_window: Option<u64>,
    /// 禁止路径 MTU 探测。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_mtu_discovery: Option<bool>,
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

/// Juicity 按协议项目的分享链接建模。Shadowrocket 映射仍需单独核实。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Juicity {
    /// 远端地址。
    pub endpoint: Endpoint,
    /// 用户身份。
    pub uuid: Uuid,
    /// 用户密码。
    pub password: String,
    /// 拥塞控制方式。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub congestion_control: Option<String>,
    /// 证书链摘要。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_certchain_sha256: Option<String>,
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

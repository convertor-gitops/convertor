//! 方案、自建与上游节点共用同一份协议配置。客户端能力由 `client` 独立声明。

mod common;
mod host;
mod http;
mod network;
mod protocol;
mod quic;
mod relay;
mod secure;
mod streams;
mod tunnel;

pub use common::*;
pub use host::{Host, InvalidHost};
pub use http::*;
pub use network::*;
pub use protocol::{ProxyProtocol, ProxyProtocolKind};
pub use quic::*;
pub use relay::ProxyRelay;
pub use secure::*;
pub use streams::*;
pub use tunnel::*;

use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

/// 可作为策略引用的逻辑节点。来源和编排标签由求值上下文持有。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proxy {
    /// 客户端中的策略名称。
    pub name: String,
    /// 连接地址、认证和传输参数由选定的协议声明。
    pub protocol: ProxyProtocol,
    /// 连接当前节点前使用的前置代理。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relay: Option<ProxyRelay>,
    /// 只覆盖本节点的探测设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<ProxyProbe>,
    /// 节点行尾注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// 节点探测设置，与组的测速策略和供应健康检查分别维护。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyProbe {
    /// HTTP(S) 测速地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<HttpUrl>,
    /// 测速超时，单位为秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<NonZeroU64>,
    /// UDP 测试目标，保留客户端指定的主机和地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp: Option<String>,
}

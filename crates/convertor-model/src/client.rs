//! 客户端原生能力。每个客户端独立维护声明，反向查询只遍历这些声明。
//! 这里记录客户端的表达范围，不代表 Convertor 已经实现相应的解析器或编码器。

mod capability;
mod compatibility;
mod mihomo;
mod shadowrocket;
mod surge;

pub use crate::profile::ProxyProtocolKind;
pub use capability::*;
pub use compatibility::{Compatibility, Diagnostic, ExportTarget, Outcome};
use serde::{Deserialize, Serialize};

/// 物理取源和交付使用的客户端标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClientType {
    /// Surge。
    Surge,
    /// Shadowrocket。
    Shadowrocket,
    /// Mihomo 原版内核。
    Mihomo,
}

impl ClientType {
    /// 反查时按固定顺序遍历已注册的客户端。
    pub const ALL: [Self; 3] = [Self::Surge, Self::Shadowrocket, Self::Mihomo];

    /// 当前有官方记录的平台。特定协议或参数还可能有更窄的适用范围。
    pub fn platforms(self) -> &'static [Platform] {
        match self {
            Self::Surge => surge::PLATFORMS,
            Self::Shadowrocket => shadowrocket::PLATFORMS,
            Self::Mihomo => mihomo::PLATFORMS,
        }
    }

    /// 官方资料确认的节点协议声明。未列出表示尚未确认。
    pub fn capabilities(self) -> &'static [ProtocolCapability] {
        match self {
            Self::Surge => surge::CAPABILITIES,
            Self::Shadowrocket => shadowrocket::CAPABILITIES,
            Self::Mihomo => mihomo::CAPABILITIES,
        }
    }

    /// 查询一个协议的原生特性、版本要求、交付方式和依据。
    pub fn capability(self, kind: ProxyProtocolKind) -> Option<&'static ProtocolCapability> {
        self.capabilities().iter().find(|entry| entry.kind() == kind)
    }

    /// 枚举可用的代理协议，排除仅作为原生动作或全局模组出现的类型。
    pub fn supported_protocols(self) -> impl Iterator<Item = ProxyProtocolKind> {
        self.capabilities().iter().map(ProtocolCapability::kind)
    }

    /// 是否有官方资料确认该协议可作为代理节点。具体节点另做参数和交付视图检查。
    pub fn supports(self, kind: ProxyProtocolKind) -> bool {
        self.capability(kind).is_some()
    }
}

impl ProxyProtocolKind {
    /// 从各客户端的声明反查，不单独维护协议到客户端的列表。
    pub fn supported_clients(self) -> impl Iterator<Item = ClientType> {
        ClientType::ALL.into_iter().filter(move |client| client.supports(self))
    }
}

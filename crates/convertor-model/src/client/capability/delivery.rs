use serde::{Deserialize, Serialize};

/// 会交付代理节点的三种视图。组和规则片段本身不编码节点。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryView {
    /// API 1。
    Profile,
    /// API 2。
    ProxyList,
    /// API 6。
    ProxySet,
}

/// 需要独立声明的协议区段。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionKind {
    /// 命名 WireGuard 区段。
    WireGuard,
    /// 命名 Tailscale 区段。
    Tailscale,
    /// SSH 或 WireGuard 使用的密钥库。
    Keystore,
}

/// 原生交付所需的结构。客户端能够建立连接不等于分享格式能够承载完整参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeRepresentation {
    /// 直接写入代理条目。
    Inline,
    /// 写出节点行及关联的命名区段。
    Section(SectionKind),
    /// 需要本地主配置另行提供区段，节点列表不能独立承载。
    RequiresSection(SectionKind),
    /// 节点分享 URI，仍需核实具体参数是否可移植。
    ShareUri,
    /// 由独立节点订阅提供，主配置只引用节点。
    ExternalSubscription,
    /// 原生格式明确无法表达。
    Unsupported,
    /// 尚无可靠的格式依据。
    Unverified,
}

/// 同一协议在完整配置和节点载荷中的表达方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DeliveryCapability {
    /// 完整配置。
    pub profile: NodeRepresentation,
    /// 全量及按组节点列表。
    pub proxy_list: NodeRepresentation,
}

impl DeliveryCapability {
    /// 根据交付视图取得对应的表达方式。
    pub fn representation(self, view: DeliveryView) -> NodeRepresentation {
        match view {
            DeliveryView::Profile => self.profile,
            DeliveryView::ProxyList | DeliveryView::ProxySet => self.proxy_list,
        }
    }

    pub(crate) const INLINE: Self = Self {
        profile: NodeRepresentation::Inline,
        proxy_list: NodeRepresentation::Inline,
    };

    pub(crate) const fn section(kind: SectionKind) -> Self {
        Self {
            profile: NodeRepresentation::Section(kind),
            proxy_list: NodeRepresentation::RequiresSection(kind),
        }
    }
}

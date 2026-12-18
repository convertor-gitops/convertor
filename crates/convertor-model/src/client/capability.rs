//! 将客户端支持的原生能力和工作台交付视图分开记录。
mod delivery;
mod features;
mod platform;

use super::ProxyProtocolKind;
pub use delivery::{DeliveryCapability, DeliveryView, NodeRepresentation, SectionKind};
pub use features::*;
pub use platform::{FeatureVersion, Platform, PlatformSupport, Version};
use serde::Serialize;

/// 文档没有给出结论时保留未知，不能用缺席推导不支持。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    /// 官方文档明确支持。
    Supported,
    /// 官方文档明确排除。
    Unsupported,
    /// 官方资料不足以确定。
    Unverified,
}

/// 一条客户端原生协议声明。协议身份只保存在 features 的变体里。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ProtocolCapability {
    /// 协议特性，含参数值约束。
    pub features: ProtocolFeatures,
    /// 官方明确给出的平台版本条件。空列表不表示所有历史版本均支持。
    pub availability: &'static [PlatformSupport],
    /// 只在选用了相应特性时检查的附加门槛。
    pub feature_versions: &'static [FeatureVersion],
    /// 客户端声明使用的类型关键字，仅在原生语法有依据时填写。
    pub native_type: Option<&'static str>,
    /// 文档逐项确认的原生参数名，供检查、展示和追溯。未列举的参数仍需核实。
    pub parameters: &'static [&'static str],
    /// UDP 转发能力。版本相关的例外由对应特性进一步约束。
    pub udp: Support,
    /// 对应 API 1 与 API 2/6 的表达方式。
    pub delivery: DeliveryCapability,
    /// 该条声明的官方协议手册或正式发布记录。
    pub source: &'static str,
    /// 同一协议的其他官方参数或分享格式依据。
    pub additional_sources: &'static [&'static str],
}

impl ProtocolCapability {
    /// 从特性变体派生协议，避免维护第二个可冲突的协议字段。
    pub fn kind(&self) -> ProxyProtocolKind {
        self.features.kind()
    }

    pub(super) const fn documented(
        features: ProtocolFeatures,
        native_type: Option<&'static str>,
        parameters: &'static [&'static str],
        delivery: DeliveryCapability,
        source: &'static str,
    ) -> Self {
        Self {
            features,
            native_type,
            parameters,
            delivery,
            availability: &[],
            feature_versions: &[],
            udp: Support::Unverified,
            source,
            additional_sources: &[],
        }
    }

    pub(super) const fn since(mut self, availability: &'static [PlatformSupport]) -> Self {
        self.availability = availability;
        self
    }

    pub(super) const fn udp(mut self, udp: Support) -> Self {
        self.udp = udp;
        self
    }

    pub(super) const fn references(mut self, sources: &'static [&'static str]) -> Self {
        self.additional_sources = sources;
        self
    }

    pub(super) const fn with_versions(mut self, versions: &'static [FeatureVersion]) -> Self {
        self.feature_versions = versions;
        self
    }
}

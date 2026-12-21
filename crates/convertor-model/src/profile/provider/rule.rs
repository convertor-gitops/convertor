use super::ProviderSource;
use crate::profile::{ExtraFields, RuleSetEntry};
use serde::{Deserialize, Serialize};

/// 具名规则供应。behavior 决定内联和备用载荷中的条目类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "behavior", rename_all = "lowercase")]
pub enum RuleProvider {
    /// 规则集条目省略目标，正文中可按顺序引入其他规则来源。
    Classical(RuleSource<RuleSetEntry>),
    /// 域名模式。
    Domain(RuleSource<String>),
    /// IP 网段。
    IpCidr(RuleSource<String>),
}

impl RuleProvider {
    /// 供主规则引用的规则集名称。
    pub fn name(&self) -> &str {
        match self {
            Self::Classical(source) => &source.name,
            Self::Domain(source) | Self::IpCidr(source) => &source.name,
        }
    }
}

/// 规则资源。带目标的主规则段和无目标的规则集分别指定 T。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RuleSource<T> {
    /// 具名规则集使用自身的名称。就地引入时使用 [`super::ANONYMOUS_PROVIDER_NAME`]。
    #[serde(
        default = "super::anonymous_provider_name",
        skip_serializing_if = "super::is_anonymous_provider_name"
    )]
    pub name: String,
    /// 有序的远程、本地与内联来源。
    pub sources: Vec<ProviderSource<T>>,
    /// 资源格式。缺省时按目标客户端处理。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<RuleFormat>,
    /// Mihomo 规则包内的文件路径。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_in_bundle: Option<String>,
    /// 未建模的客户端扩展。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
    /// 声明的注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// 规则资源的原生格式声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleFormat {
    /// YAML 载荷。
    Yaml,
    /// 逐行文本。
    Text,
    /// Mihomo 二进制规则集。
    Mrs,
}

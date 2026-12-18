use super::ProviderSource;
use crate::profile::{ExtraFields, RuleCondition, RuleOption, RuleSetEntry};
use serde::{Deserialize, Serialize};

/// 具名规则供应。behavior 决定内联和备用载荷中的条目类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "behavior", rename_all = "lowercase")]
pub enum RuleProvider {
    /// 每条规则都省略目标，允许区段内再引用规则片段。
    Classical(RuleSource<RuleSetEntry>),
    /// 域名模式。
    Domain(RuleSource<String>),
    /// IP 网段。
    IpCidr(RuleSource<String>),
}

/// 规则资源。带目标的主规则段和无目标的规则集分别指定 T。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RuleSource<T> {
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

/// 规则集载荷中的一条匹配条件。目标由引用此集合的主规则指定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSetItem {
    /// 流量匹配条件。
    pub condition: RuleCondition,
    /// 原始参数顺序。
    #[serde(default)]
    pub options: Vec<RuleOption>,
    /// 规则注释。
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

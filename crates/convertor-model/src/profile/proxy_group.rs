use super::{ExternalResource, ExtraFields, PolicyRef};
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};

/// 一条原生策略组声明。显式成员与节点供应分别保留各自的顺序。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyGroup {
    /// 客户端配置中的组名。
    pub name: String,
    /// 组内成员选择方式。
    pub strategy: ProxyGroupType,
    /// 显式引用的节点、其他组或内置策略。
    #[serde(default)]
    pub members: Vec<PolicyRef>,
    /// Mihomo 的 `use` 列表，按名称引用节点供应。
    #[serde(default, rename = "use")]
    pub providers: Vec<String>,
    /// Surge 组自己的外部资源，不提升为命名供应。
    pub policy_path: Option<PolicyPath>,
    /// 检测、过滤及其他客户端选项。
    #[serde(default)]
    pub options: GroupOptions,
    /// 组声明的行尾注释。
    pub comment: Option<String>,
}

/// 原生组类型，具体参数由 [`GroupOptions`] 保留。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProxyGroupType {
    /// 手动选择。
    Select,
    /// 自动测速。
    UrlTest,
    /// 故障转移。
    Fallback,
    /// 负载均衡。
    LoadBalance,
    /// 智能选择。
    Smart,
}

/// Surge 组内声明的 `policy-path`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyPath {
    /// 外部节点资源。
    pub resource: ExternalResource,
    /// 更新间隔，单位为秒。
    pub update_interval: Option<u64>,
    /// Surge 对外部成员原名应用的前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_policy_name_prefix: Option<String>,
    /// Surge 对导入节点的修改表达式，按原文保留。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_policy_modifier: Option<String>,
}

/// 策略组原生选项。保留客户端未声明某个选项的状态。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GroupOptions {
    /// Surge 按组名依次引入其他组的成员。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub include_other_group: Vec<String>,
    /// 将所有直接定义的代理纳入当前组。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all_proxies: Option<bool>,
    /// Mihomo 引入所有节点供应。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_all_providers: Option<bool>,
    /// Surge 对外部成员应用的名称过滤，不影响显式成员。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_regex_filter: Option<String>,
    /// 策略组检测地址，与单个节点的测速覆盖分开保存。
    pub url: Option<HttpUrl>,
    /// 检测间隔，单位为秒。
    pub interval: Option<u64>,
    /// 切换容差，单位为毫秒。
    pub tolerance: Option<u64>,
    /// 客户端声明的检测超时。
    pub timeout: Option<u64>,
    /// 是否仅在使用时检测。
    pub lazy: Option<bool>,
    /// 期望的 HTTP 状态码或范围。
    pub expected_status: Option<String>,
    /// 选入外部节点的名称条件。
    pub filter: Option<String>,
    /// 排除节点的名称条件。
    pub exclude_filter: Option<String>,
    /// 排除的节点协议。
    pub exclude_types: Vec<String>,
    /// 尚未单独建模的组参数。
    pub extra: ExtraFields,
}

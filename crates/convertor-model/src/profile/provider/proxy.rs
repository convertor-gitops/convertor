use super::{InlinePolicy, ProviderSource};
use crate::http_url::HttpUrl;
use crate::profile::{ExtraFields, PolicyRef, Proxy};
use serde::{Deserialize, Serialize};

/// 节点供应。具名时可由 Mihomo 的 use 引用，也可在节点段中就地声明。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ProxyProvider {
    /// 组通过此名称引用节点供应。就地引入时使用 [`super::ANONYMOUS_PROVIDER_NAME`]。
    #[serde(
        default = "super::anonymous_provider_name",
        skip_serializing_if = "super::is_anonymous_provider_name"
    )]
    pub name: String,
    /// 多个来源按声明顺序保留。每个来源独立决定 payload 的用途。
    pub sources: Vec<ProviderSource<InlinePolicy<Proxy>>>,
    /// 加密代理集合的解密密钥。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub age_secret_key: Option<String>,
    /// 供应级测速，与组和节点的测速设置相互独立。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_check: Option<HealthCheck>,
    /// 选入节点的名称条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// 排除节点的名称条件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_filter: Option<String>,
    /// 排除的协议名，保留原始竖线分隔语法。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_type: Option<String>,
    /// 供应自身对节点参数的覆盖。
    #[serde(rename = "override", skip_serializing_if = "Option::is_none")]
    pub overrides: Option<ProxyOverrides>,
    /// 未建模的客户端扩展。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
    /// 声明的注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

/// 节点供应中声明的健康检查。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct HealthCheck {
    /// 是否启用检查。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// 供应节点的健康检查地址，独立于组级和节点级测速设置。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<HttpUrl>,
    /// 检测间隔，单位为秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u64>,
    /// 检测超时，单位为毫秒。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
    /// 是否按需检测。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lazy: Option<bool>,
    /// 期望的 HTTP 状态码或范围。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_status: Option<ExpectedStatus>,
    /// 客户端扩展参数。
    #[serde(skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

/// 健康检查接受单个状态码或包含多段范围的原始表达式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExpectedStatus {
    /// 单个 HTTP 状态码。
    Code(u16),
    /// 多个状态或区间，例如 `200/204/300-399`。
    Pattern(String),
}

/// Mihomo 的 override.proxy-name 条目。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameReplacement {
    /// 匹配原名的表达式。
    pub pattern: String,
    /// 替换文本。
    pub target: String,
}

/// 供应对节点的参数覆盖。保留显式 false 和空列表。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case", deny_unknown_fields)]
pub struct ProxyOverrides {
    /// 节点名称前缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_prefix: Option<String>,
    /// 节点名称后缀。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_suffix: Option<String>,
    /// 依次执行的正则名称替换。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_name: Option<Vec<NameReplacement>>,
    /// TCP Fast Open。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tfo: Option<bool>,
    /// 多路径 TCP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mptcp: Option<bool>,
    /// UDP 转发。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp: Option<bool>,
    /// 以 TCP 承载 UDP。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_over_tcp: Option<bool>,
    /// 上行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub up: Option<String>,
    /// 下行带宽，保留单位。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub down: Option<String>,
    /// 跳过服务器证书检查。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_cert_verify: Option<bool>,
    /// 指定证书校验名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_cert_verify: Option<String>,
    /// 引用前置代理或策略组。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialer_proxy: Option<PolicyRef>,
    /// 出站网络接口。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface_name: Option<String>,
    /// 出站路由标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_mark: Option<u32>,
    /// 出站地址族偏好。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_version: Option<String>,
    /// Mihomo 覆盖表达式，按原序保存，模型不执行。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_expr: Option<Vec<String>>,
    /// 未建模的覆盖参数。
    #[serde(skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
}

use super::{PolicyRef, RuleOption};
use serde::{Deserialize, Serialize};

/// 一条分流规则。原生配置中规则集条目可省略目标，方案中的手写规则则必须指定目标。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule<Target = Option<PolicyRef>> {
    /// 规则匹配的流量。
    pub condition: RuleCondition,
    /// 主规则有目标，规则集内的条目由引用方指定目标。
    pub target: Target,
    /// 按原始顺序保存的选项，例如 `no-resolve`。
    #[serde(default)]
    pub options: Vec<RuleOption>,
    /// 规则行尾注释。
    pub comment: Option<String>,
}

/// 方案和配置共用的流量匹配条件。终结条件不携带匹配值。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleCondition {
    /// 完整域名。
    Domain(String),
    /// 域名后缀。
    DomainSuffix(String),
    /// 域名关键词。
    DomainKeyword(String),
    /// IPv4 网段。
    IpCidr(String),
    /// IPv6 网段。
    IpCidr6(String),
    /// IP 所在国家或地区。
    GeoIp(String),
    /// 进程名称。
    ProcessName(String),
    /// HTTP User-Agent。
    UserAgent(String),
    /// 规则集引用。原生配置保留资源名称或地址，用户方案可显式借用外部规则。
    RuleSet(String),
    /// 匹配剩余流量。在 Surge 和 Shadowrocket 中写作 `FINAL`，在 Mihomo 中写作 `MATCH`。
    MatchAll,
}

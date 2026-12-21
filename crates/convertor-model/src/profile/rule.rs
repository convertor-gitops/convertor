use super::{PolicyRef, RuleOption};
use serde::{Deserialize, Serialize};

/// 配置中的一条主规则。目标可以是客户端专属策略。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// 规则匹配的流量。
    pub condition: RuleCondition,
    /// 必填目标，写出名称时无需在当前配置中查找定义。
    pub target: PolicyRef,
    /// 按原始顺序保存的选项，例如 `no-resolve`。
    #[serde(default)]
    pub options: Vec<RuleOption>,
    /// 规则行尾注释。
    pub comment: Option<String>,
}

/// 规则集载荷中的条目，目标由引用此集合的主规则指定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSetItem {
    /// 流量匹配条件，规则集不包含终结规则。
    #[serde(with = "rule_set_condition")]
    pub condition: RuleCondition,
    /// 保留原始选项的顺序及重复项。
    #[serde(default)]
    pub options: Vec<RuleOption>,
    /// 规则行尾注释。
    pub comment: Option<String>,
}

impl Rule {
    /// 剥离主规则的目标。终结规则不进入规则集。
    pub fn into_rule_set_item(self) -> Option<RuleSetItem> {
        self.condition.check_rule_set().ok()?;
        Some(RuleSetItem {
            condition: self.condition,
            options: self.options,
            comment: self.comment,
        })
    }
}

impl RuleSetItem {
    /// 用引用方的目标展开为主规则。
    pub fn with_target(self, target: PolicyRef) -> Rule {
        Rule {
            condition: self.condition,
            target,
            options: self.options,
            comment: self.comment,
        }
    }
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

impl RuleCondition {
    pub(crate) fn check_rule_set(&self) -> Result<(), &'static str> {
        match self {
            Self::MatchAll => Err("FINAL in rule set"),
            _ => Ok(()),
        }
    }
}

// 主规则和规则集共用条件枚举。只有规则集的读写要排除终结规则。
mod rule_set_condition {
    use super::RuleCondition;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(condition: &RuleCondition, output: S) -> Result<S::Ok, S::Error> {
        condition.check_rule_set().map_err(serde::ser::Error::custom)?;
        condition.serialize(output)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<RuleCondition, D::Error> {
        let condition = RuleCondition::deserialize(input)?;
        condition.check_rule_set().map_err(serde::de::Error::custom)?;
        Ok(condition)
    }
}

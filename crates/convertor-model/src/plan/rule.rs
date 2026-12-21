mod selection;

pub use selection::{RuleSelectionError, SelectedRule};

use super::{AutomaticRuleSetId, PolicyRef, RuleCondition, RuleOption, RuleSetKey, SourceId};
use crate::profile;
use serde::{Deserialize, Serialize};

/// 用户在方案中手写的分流规则，目标使用 Plan 的跨客户端策略引用。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExplicitRule {
    /// 匹配条件，也可以引用规则集或声明终结规则。
    pub condition: RuleCondition,
    /// 明确指定的目标，不要求当前快照中存在同名定义。
    pub target: PolicyRef,
    /// 按用户填写的顺序保留选项。
    #[serde(default)]
    pub options: Vec<RuleOption>,
    /// 规则行尾注释。
    pub comment: Option<String>,
}

/// 整张规则表的静态编排。未编写规则时也可以保存方案。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RulePlan {
    /// 各项在声明位置展开，保持手写规则与上游规则的相对优先级。
    pub members: Vec<RuleMember>,
}

/// 规则表中的一个位置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleMember {
    /// 原样使用一条手写规则，即使当前没有同名策略也保留目标。
    Rule(ExplicitRule),
    /// 从本次取源结果中选择规则。
    Select {
        /// 决定取得哪些规则，以及是否平铺规则集。
        selector: RuleSelector,
        /// 缺省时逐条继承上游目标。指定时只替换策略，保留规则参数和原始桶身份。
        #[serde(skip_serializing_if = "Option::is_none")]
        override_target: Option<PolicyRef>,
    },
}

/// 上游规则的选取方式。直接选取限定在一个来源，规则集的范围由分桶声明确定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleSelector {
    /// 在指定来源的原始普通规则中匹配。
    Rule {
        /// 所属订阅源。
        source: SourceId,
        /// 选取条件。
        matcher: RuleMatch,
    },
    /// 每个命中的桶产生一条规则集引用。
    RuleSet(RuleSetSelector),
    /// 展开桶内规则，按原始顺序插入当前规则表。
    Flatten(RuleSetSelector),
}

/// 仅决定某条上游规则是否命中。选取和分桶排除共用同一种匹配语义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleMatch {
    /// 规则类型与匹配值完全相同。
    Exact(RuleCondition),
    /// 匹配本次取源使用的订阅主机。
    SubscriptionHost,
}

/// 在一条自动分桶声明的结果中定位规则集。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleSetSelector {
    /// 选取全部桶，包含上游更新后新出现的桶。
    All(AutomaticRuleSetId),
    /// 只选取具有指定原始策略、参数和来源的桶。
    One {
        /// 产生该桶的自动分桶声明。
        from: AutomaticRuleSetId,
        /// 桶在本条声明内的身份。
        key: RuleSetKey,
    },
}

/// 将用户声明直接投影为带目标的主规则，无需查找策略定义。
impl From<ExplicitRule> for profile::Rule {
    fn from(rule: ExplicitRule) -> Self {
        Self {
            condition: rule.condition,
            target: rule.target.into(),
            options: rule.options,
            comment: rule.comment,
        }
    }
}

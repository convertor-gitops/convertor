use super::{PolicyRef, RuleMatch, RuleOption, SourceId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// 一条自动分桶声明的稳定身份。同一来源可以同时参与多条声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AutomaticRuleSetId(pub u32);

/// 从上游普通规则派生规则集。上游 FINAL / MATCH 不参与分桶。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutomaticRuleSetPlan {
    /// 供 [`RuleSetSelector`](super::RuleSetSelector) 引用的声明 ID。
    pub id: AutomaticRuleSetId,
    /// 允许参与分桶的订阅源。
    pub scope: SourceScope,
    /// 是否隔离不同来源中的同名策略。
    pub grouping: RuleGrouping,
    /// 在各自来源内排除的规则，仅影响这条分桶声明。
    #[serde(default)]
    pub exclude: Vec<RuleMatch>,
}

/// 一条分桶声明参与处理的来源范围。规则顺序遵循方案中的来源顺序。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceScope {
    /// 所有来源，包括之后新增的来源。
    All,
    /// 仅选中的来源。空列表不选取任何来源。
    Only(Vec<SourceId>),
}

/// 自动分桶的边界。两种方式都区分上游原始策略与规则参数组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleGrouping {
    /// 合并范围内的来源后分桶。
    Merged,
    /// 在每个来源内独立分桶。
    PerSource,
}

/// 用于定位桶的规则参数组合，包含参数值。顺序不影响桶身份，原规则仍保留参数原序。
pub type RuleOptions = BTreeSet<RuleOption>;

/// 一套自动分桶结果中的精确定位键。引用时覆盖目标不改变此键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSetKey {
    /// 合并模式为 `None`，分源模式为桶所属的来源。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceId>,
    /// 上游原始策略。
    pub policy: PolicyRef,
    /// 精确匹配此参数组合，缺省表示没有附加参数。
    #[serde(default)]
    pub options: RuleOptions,
}

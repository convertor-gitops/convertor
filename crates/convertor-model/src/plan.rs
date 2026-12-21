//! 用户维护的静态编排规约。同一份方案可以针对不同客户端分别取源和交付。

mod automatic_grouping;
mod automatic_rule_set;
mod group;
mod policy;
mod rule;
mod selector;
mod source;
mod tag;

pub use crate::profile::{
    BuiltinPolicy, ClientType, Endpoint, Host, Proxy, ProxyProbe, ProxyProtocol, ProxyProtocolKind, ProxyRelay, RuleCondition, RuleOption,
};
pub use automatic_grouping::{AutomaticGroupingId, AutomaticGroupingPlan, GroupDimension, GroupLevel};
pub use automatic_rule_set::{AutomaticRuleSetId, AutomaticRuleSetPlan, RuleGrouping, RuleOptions, RuleSetKey, SourceScope};
pub use group::{GroupId, GroupMember, GroupPlan, GroupStrategy};
pub use policy::{PolicyRef, PolicySelector};
pub use rule::{ExplicitRule, RuleMatch, RuleMember, RulePlan, RuleSelectionError, RuleSelector, RuleSetSelector, SelectedRule};
pub use selector::{
    CompiledSelector, ExcludeCondition, ExcludeSelector, InvalidSelectorRegex, NodeCondition, ProxySelector, Selector, SelectorInput,
    StringMatch, TagSelector, TaggedNodeCondition,
};
pub use source::{BasicAuth, Source, SourceId, SourceLink};
pub use tag::{TagId, TagPlan};

use serde::{Deserialize, Serialize};

/// 编排所需的全部静态输入。上游快照、命中结果和派生的供应载荷不写回方案。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Plan {
    /// 逻辑订阅源，按声明顺序参与合并。
    pub sources: Vec<Source>,
    /// 用户自建节点，与上游有效节点一起参与打标和分组。
    pub custom_proxies: Vec<Proxy>,
    /// 在合并后的节点池上独立计算的标签。
    pub tags: Vec<TagPlan>,
    /// 先按当前节点池展开自动分组，生成的组不写回方案。
    pub automatic_groupings: Vec<AutomaticGroupingPlan>,
    /// 用户逐个声明的策略组，与自动生成的组共用成员装配语义。
    pub groups: Vec<GroupPlan>,
    /// 由上游普通规则派生可选的规则集。声明分桶本身不向规则表插入任何规则。
    pub automatic_rule_sets: Vec<AutomaticRuleSetPlan>,
    /// 整张有序规则表，手写规则和上游选择可以交错排列。
    pub rules: RulePlan,
}

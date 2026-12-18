use super::{GroupStrategy, ProxySelector, TagId};
use serde::{Deserialize, Serialize};

/// 一条自动分组声明的身份，可用于引用它生成的全部顶层组。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AutomaticGroupingId(pub u32);

/// 在已打标的节点池上逐层分桶，展开为多条 [`GroupPlan`](super::GroupPlan)。
/// 中间层引用直接子组，最内层选取各自桶中的节点。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutomaticGroupingPlan {
    /// 标识整条分组声明，单个生成组可以用策略名称引用。
    pub id: AutomaticGroupingId,
    /// 参与本次自动分组的节点范围。
    pub scope: ProxySelector,
    /// 由外到内的分组层级，例如先按地区手选，再按来源测速。
    pub levels: Vec<GroupLevel>,
}

/// 同一层的所有桶使用相同的分组维度和策略。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupLevel {
    /// 在每个父桶中，按此维度继续分桶。
    pub dimension: GroupDimension,
    /// 这一层生成的策略组如何选择成员。
    pub strategy: GroupStrategy,
}

/// 一层分桶使用的属性。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupDimension {
    /// 按逻辑订阅源分组。
    Source,
    /// 按从节点名称识别出的地区分组。
    Region,
    /// 按代理协议分组。
    Protocol,
    /// 按是否具有指定标签分组。
    Tag(TagId),
}

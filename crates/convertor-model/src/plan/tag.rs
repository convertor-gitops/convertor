use super::TagSelector;
use serde::{Deserialize, Serialize};

/// 标签的稳定身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TagId(pub u32);

/// 一条打标声明。多个声明可以命中同一节点，标签仅在本次编排中使用。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagPlan {
    /// 供分组条件引用的标签 ID。
    pub id: TagId,
    /// 显示名称，例如「家宽」。
    pub name: String,
    /// 命中条件可以读取节点属性和来源，不能引用自身或其他标签。
    pub selector: TagSelector,
}

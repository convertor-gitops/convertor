mod matching;

pub use matching::{CompiledSelector, InvalidSelectorRegex, SelectorInput};

use super::{SourceId, TagId};
use serde::{Deserialize, Serialize};

/// 源级排除只看当前源内的名称和从名称识别的地区。
pub type ExcludeSelector = Selector<ExcludeCondition>;

/// 打标签时可以区分订阅源和自建节点，不能读取其他标签。
pub type TagSelector = Selector<NodeCondition>;

/// 自动分组的节点范围与策略组的节点选择共用此条件，可引用已计算的标签。
pub type ProxySelector = Selector<TaggedNodeCondition>;

/// 布尔表达式树。每层子树都使用同一种原子条件，嵌套表达逻辑分组。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", content = "args", rename_all = "snake_case", deny_unknown_fields)]
pub enum Selector<T> {
    /// 所有子条件均满足。空列表匹配全部。
    All(Vec<Self>),
    /// 至少一个子条件满足。空列表不匹配任何项。名称多选用多个精确匹配子条件表达。
    Any(Vec<Self>),
    /// 对子条件取反。
    Not(Box<Self>),
    /// 不再递归的领域条件。
    Atom(T),
}

impl<T> Selector<T> {
    /// 按树的嵌套关系求值。与、或按声明顺序短路，原子条件由调用方判定。
    pub fn matches(&self, test: &impl Fn(&T) -> bool) -> bool {
        match self {
            Self::All(children) => children.iter().all(|child| child.matches(test)),
            Self::Any(children) => children.iter().any(|child| child.matches(test)),
            Self::Not(child) => !child.matches(test),
            Self::Atom(condition) => test(condition),
        }
    }
}

/// 节点名称的匹配方式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", content = "value", rename_all = "snake_case", deny_unknown_fields)]
pub enum StringMatch {
    /// 与单个名称完全相等。手动多选由 [`Selector::Any`] 组合多个 Equals。
    Equals(String),
    /// 包含指定子串。
    Contains(String),
    /// 以指定前缀开头。
    StartsWith(String),
    /// 以指定后缀结尾。
    EndsWith(String),
    /// 正则表达式匹配。
    Regex {
        /// 表达式正文。
        pattern: String,
        /// 是否忽略大小写。
        case_insensitive: bool,
    },
}

/// 源级预处理时已知来源，且尚未合入自建节点。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", content = "test", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExcludeCondition {
    /// 当前订阅源内的节点名称。
    Name(StringMatch),
    /// 期望的地区代码，例如 HK。实际地区从节点名称识别。
    Region(String),
}

/// 合并后、打标前可查询的节点属性。分组也复用这些条件。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", content = "test", rename_all = "snake_case", deny_unknown_fields)]
pub enum NodeCondition {
    /// 节点名称。
    Name(StringMatch),
    /// 期望的地区代码，例如 HK。与源级排除共用从节点名称识别出的地区。
    Region(String),
    /// 属于指定订阅源。
    Source(SourceId),
    /// 属于用户自建节点。
    IsCustom,
}

/// 分组时既可直接按节点属性筛选，也可使用标签，无需先给所有节点打标。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaggedNodeCondition {
    /// 节点自身或来源属性。
    Node(NodeCondition),
    /// 节点具有指定标签。
    HasTag(TagId),
}

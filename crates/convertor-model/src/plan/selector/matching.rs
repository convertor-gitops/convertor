use super::{
    ExcludeCondition, ExcludeSelector, NodeCondition, ProxySelector, Selector, SourceId, StringMatch, TagId, TagSelector,
    TaggedNodeCondition,
};
use regex::{Regex, RegexBuilder};
use std::fmt;

/// 当前阶段可供筛选的节点信息。地区由预处理从原始名称识别，标签由打标阶段产生。
#[derive(Debug, Clone, Copy)]
pub struct SelectorInput<'a> {
    /// 当前阶段使用的名称。
    pub name: &'a str,
    /// 已识别的地区代码。未识别时不命中任何地区条件。
    pub region: Option<&'a str>,
    /// 订阅源 ID。自建节点为 None。
    pub source: Option<SourceId>,
    /// 本次求值得到的标签。仅策略组选择器能查询。
    pub tags: &'a [TagId],
}

/// 无效正则所在的原子条件。路径相对于选择器根节点，不回显正则正文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSelectorRegex {
    /// 指向 Atom 的 JSON Pointer，根节点用空字符串表示。
    pub path: String,
}

impl fmt::Display for InvalidSelectorRegex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid regular expression at selector{}", self.path)
    }
}

impl std::error::Error for InvalidSelectorRegex {}

/// 一次编译后可用于整个节点池。保留原树的逻辑结构，编译结果不进入 Plan。
pub struct CompiledSelector<'a>(Selector<Condition<'a>>);

enum Condition<'a> {
    Equals(&'a str),
    Contains(&'a str),
    StartsWith(&'a str),
    EndsWith(&'a str),
    Regex(Regex),
    Region(&'a str),
    Source(SourceId),
    IsCustom,
    HasTag(TagId),
}

impl<'a> Condition<'a> {
    fn name(test: &'a StringMatch) -> Result<Self, InvalidSelectorRegex> {
        Ok(match test {
            StringMatch::Equals(s) => Self::Equals(s),
            StringMatch::Contains(s) => Self::Contains(s),
            StringMatch::StartsWith(s) => Self::StartsWith(s),
            StringMatch::EndsWith(s) => Self::EndsWith(s),
            StringMatch::Regex { pattern, case_insensitive } => Self::Regex(
                RegexBuilder::new(pattern)
                    .case_insensitive(*case_insensitive)
                    .build()
                    .map_err(|_| InvalidSelectorRegex { path: String::new() })?,
            ),
        })
    }

    fn node(condition: &'a NodeCondition) -> Result<Self, InvalidSelectorRegex> {
        match condition {
            NodeCondition::Name(test) => Self::name(test),
            NodeCondition::Region(region) => Ok(Self::Region(region)),
            NodeCondition::Source(source) => Ok(Self::Source(*source)),
            NodeCondition::IsCustom => Ok(Self::IsCustom),
        }
    }
}

impl CompiledSelector<'_> {
    /// 用同一棵已编译的树匹配一个节点，不修改节点或方案。
    pub fn matches(&self, input: &SelectorInput<'_>) -> bool {
        self.0.matches(&|condition| match condition {
            Condition::Equals(s) => input.name == *s,
            Condition::Contains(s) => input.name.contains(*s),
            Condition::StartsWith(s) => input.name.starts_with(*s),
            Condition::EndsWith(s) => input.name.ends_with(*s),
            Condition::Regex(regex) => regex.is_match(input.name),
            Condition::Region(region) => input.region == Some(*region),
            Condition::Source(source) => input.source == Some(*source),
            Condition::IsCustom => input.source.is_none(),
            Condition::HasTag(tag) => input.tags.contains(tag),
        })
    }
}

impl<T> Selector<T> {
    // 编译时检查所有分支，避免匹配时短路掩盖后续分支中的无效正则。
    fn compile_with<'a>(
        &'a self,
        atom: fn(&'a T) -> Result<Condition<'a>, InvalidSelectorRegex>,
    ) -> Result<Selector<Condition<'a>>, InvalidSelectorRegex> {
        let child = |(index, item): (usize, &'a Self)| {
            item.compile_with(atom).map_err(|mut error| {
                error.path.insert_str(0, &format!("/args/{index}"));
                error
            })
        };
        Ok(match self {
            Self::All(items) => Selector::All(items.iter().enumerate().map(child).collect::<Result<_, _>>()?),
            Self::Any(items) => Selector::Any(items.iter().enumerate().map(child).collect::<Result<_, _>>()?),
            Self::Not(item) => Selector::Not(Box::new(item.compile_with(atom).map_err(|mut error| {
                error.path.insert_str(0, "/args");
                error
            })?)),
            Self::Atom(condition) => Selector::Atom(atom(condition)?),
        })
    }
}

impl ExcludeSelector {
    /// 编译来源内的排除条件。
    pub fn compile(&self) -> Result<CompiledSelector<'_>, InvalidSelectorRegex> {
        self.compile_with(|condition| match condition {
            ExcludeCondition::Name(test) => Condition::name(test),
            ExcludeCondition::Region(region) => Ok(Condition::Region(region)),
        })
        .map(CompiledSelector)
    }
}

impl TagSelector {
    /// 编译打标条件。
    pub fn compile(&self) -> Result<CompiledSelector<'_>, InvalidSelectorRegex> {
        self.compile_with(Condition::node).map(CompiledSelector)
    }
}

impl ProxySelector {
    /// 编译自定义组或自动分组的节点条件。
    pub fn compile(&self) -> Result<CompiledSelector<'_>, InvalidSelectorRegex> {
        self.compile_with(|condition| match condition {
            TaggedNodeCondition::Node(node) => Condition::node(node),
            TaggedNodeCondition::HasTag(tag) => Ok(Condition::HasTag(*tag)),
        })
        .map(CompiledSelector)
    }
}

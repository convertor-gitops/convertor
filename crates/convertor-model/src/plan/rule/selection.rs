mod buckets;

use super::{RuleMatch, RuleMember, RuleSelector, RuleSetSelector};
use crate::plan::{
    AutomaticRuleSetId, AutomaticRuleSetPlan, ClientType, Plan, PolicyRef, RuleCondition, RuleSetKey, SourceId, SourceScope,
};
use crate::profile;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use url::Url;

/// 规则选择结果，保持成员次序。规则集的引用地址由交付端决定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedRule {
    /// 手写、直接选取或平铺后得到的一条主规则。
    Rule(profile::Rule),
    /// 一条引用及其对应的无目标规则集。
    RuleSet {
        /// 自动分桶声明。
        from: AutomaticRuleSetId,
        /// 按上游目标定位的原始桶。
        key: RuleSetKey,
        /// 引用此桶时使用的策略。
        target: profile::PolicyRef,
        /// 桶内原序的规则内容，保留逐条选项与注释。
        payload: Vec<profile::Rule>,
    },
}

/// 规则选择时的输入错误。只记录声明身份，避免暴露订阅链接。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSelectionError {
    /// 重复的订阅源声明。
    DuplicateSource(SourceId),
    /// 选择了未声明的来源。
    UnknownSource(SourceId),
    /// 当前端的来源尚未提供规则快照。显式的空规则列表是有效输入。
    MissingRules(SourceId),
    /// 订阅地址无法提供用于匹配的主机名。
    InvalidSubscriptionHost(SourceId),
    /// 输入应为带目标的主规则，不能把无目标的规则集内容当作主规则。
    MissingTarget(SourceId, usize),
    /// 重复的分桶声明。
    DuplicateGrouping(AutomaticRuleSetId),
    /// 引用了未声明的自动分桶。
    UnknownGrouping(AutomaticRuleSetId),
    /// 选择键的来源与分桶方式或范围不符。
    InvalidBucketSource(AutomaticRuleSetId),
}

impl fmt::Display for RuleSelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rule selection failed: {self:?}")
    }
}

impl std::error::Error for RuleSelectionError {}

impl RuleMatch {
    fn matches(&self, condition: &RuleCondition, host: &str) -> bool {
        match self {
            Self::Exact(expected) => expected == condition,
            Self::SubscriptionHost => match condition {
                RuleCondition::Domain(value) | RuleCondition::DomainSuffix(value) | RuleCondition::DomainKeyword(value) => {
                    value.trim_end_matches('.').eq_ignore_ascii_case(host.trim_end_matches('.'))
                }
                _ => false,
            },
        }
    }
}

// 主规则的目标在读取快照时检查一次。之后三种选择方式都用相同的覆盖逻辑。
#[derive(Clone, Copy)]
struct Row<'a> {
    rule: &'a profile::Rule,
    original: &'a profile::PolicyRef,
}

impl Row<'_> {
    fn target(self, replacement: Option<&PolicyRef>) -> profile::PolicyRef {
        replacement.cloned().map(Into::into).unwrap_or_else(|| self.original.clone())
    }

    fn inline(self, replacement: Option<&PolicyRef>) -> SelectedRule {
        SelectedRule::Rule(self.with_target(Some(self.target(replacement))))
    }

    fn with_target(self, target: Option<profile::PolicyRef>) -> profile::Rule {
        profile::Rule {
            condition: self.rule.condition.clone(),
            target,
            options: self.rule.options.clone(),
            comment: self.rule.comment.clone(),
        }
    }
}

struct SourceRules<'a> {
    id: SourceId,
    host: String,
    rows: Vec<Row<'a>>,
}

impl<'a> SourceRules<'a> {
    fn read(id: SourceId, url: &str, rules: &'a [profile::Rule]) -> Result<Self, RuleSelectionError> {
        let host = Url::parse(url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .ok_or(RuleSelectionError::InvalidSubscriptionHost(id))?;
        let mut rows = Vec::with_capacity(rules.len());
        for (index, rule) in rules.iter().enumerate() {
            if rule.condition == RuleCondition::MatchAll {
                continue;
            }
            let original = rule.target.as_ref().ok_or(RuleSelectionError::MissingTarget(id, index))?;
            rows.push(Row { rule, original });
        }
        Ok(Self { id, host, rows })
    }
}

impl RuleSetSelector {
    fn grouping_id(&self) -> AutomaticRuleSetId {
        match self {
            Self::All(from) | Self::One { from, .. } => *from,
        }
    }
}

#[derive(Default)]
struct RuleInputs<'a> {
    sources: BTreeSet<SourceId>,
    groupings: BTreeMap<AutomaticRuleSetId, &'a AutomaticRuleSetPlan>,
}

impl Plan {
    fn required_rule_inputs(&self) -> Result<RuleInputs<'_>, RuleSelectionError> {
        use RuleSelectionError::*;
        let mut inputs = RuleInputs::default();
        let mut declarations = BTreeMap::new();
        for grouping in &self.automatic_rule_sets {
            if declarations.insert(grouping.id, grouping).is_some() {
                return Err(DuplicateGrouping(grouping.id));
            }
        }
        for member in &self.rules.members {
            let RuleMember::Select { selector, .. } = member else { continue };
            match selector {
                RuleSelector::Rule { source, .. } => {
                    inputs.sources.insert(*source);
                }
                RuleSelector::RuleSet(selection) | RuleSelector::Flatten(selection) => {
                    let id = selection.grouping_id();
                    let &grouping = declarations.get(&id).ok_or(UnknownGrouping(id))?;
                    inputs.groupings.insert(id, grouping);
                    if let RuleSetSelector::One { key, .. } = selection {
                        grouping.check_key(key)?;
                        // 独立来源的一个桶只依赖该来源。合并桶则需要完整范围。
                        if let Some(id) = key.source {
                            inputs.sources.insert(id);
                            continue;
                        }
                    }
                    match &grouping.scope {
                        SourceScope::All => inputs.sources.extend(self.sources.iter().map(|s| s.id)),
                        SourceScope::Only(ids) => inputs.sources.extend(ids),
                    }
                }
            }
        }
        Ok(inputs)
    }

    /// 对当前客户端已准备好的各来源主规则执行选择和分桶。输入按来源 ID 查找，顺序由方案决定。
    /// 只读取成员选中的来源，缺少该端入口的来源不贡献规则。
    /// 不访问网络、不解析外部依赖，也不根据策略是否存在改写规则或添加兜底。
    pub fn select_rules(
        &self,
        client: ClientType,
        upstream: &BTreeMap<SourceId, &[profile::Rule]>,
    ) -> Result<Vec<SelectedRule>, RuleSelectionError> {
        use RuleSelectionError::*;
        let mut inputs = self.required_rule_inputs()?;
        let mut sources = Vec::new();
        let mut seen = BTreeSet::new();
        for source in &self.sources {
            if !seen.insert(source.id) {
                return Err(DuplicateSource(source.id));
            }
            if inputs.sources.remove(&source.id)
                && let Some(link) = source.links.get(&client)
            {
                let rules = upstream.get(&source.id).ok_or(MissingRules(source.id))?;
                sources.push(SourceRules::read(source.id, &link.url, rules)?);
            }
        }
        if let Some(id) = inputs.sources.first() {
            return Err(UnknownSource(*id));
        }

        let sets = inputs
            .groupings
            .into_iter()
            .map(|(id, plan)| (id, plan.buckets(&sources)))
            .collect::<BTreeMap<_, _>>();

        let mut output = Vec::new();
        for member in &self.rules.members {
            let (selector, override_target) = match member {
                RuleMember::Rule(rule) => {
                    output.push(SelectedRule::Rule(rule.clone().into()));
                    continue;
                }
                RuleMember::Select { selector, override_target } => (selector, override_target.as_ref()),
            };
            match selector {
                RuleSelector::Rule { source, matcher } => {
                    if let Some(input) = sources.iter().find(|s| s.id == *source) {
                        output.extend(
                            input
                                .rows
                                .iter()
                                .filter(|row| matcher.matches(&row.rule.condition, &input.host))
                                .map(|row| row.inline(override_target)),
                        );
                    }
                }
                RuleSelector::RuleSet(selection) | RuleSelector::Flatten(selection) => {
                    let buckets = &sets[&selection.grouping_id()];
                    buckets.append(
                        selection,
                        matches!(selector, RuleSelector::Flatten(_)),
                        override_target,
                        &mut output,
                    );
                }
            }
        }
        Ok(output)
    }
}

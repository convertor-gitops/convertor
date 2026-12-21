use super::{RuleSelectionError, RuleSetSelector, SelectedRule, SourceRules, inline, selected_target};
use crate::plan::{AutomaticRuleSetPlan, PolicyRef, RuleGrouping, RuleSetKey, SourceId, SourceScope};
use crate::profile;
use std::collections::HashMap;

impl SourceScope {
    fn contains(&self, source: SourceId) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => ids.contains(&source),
        }
    }
}

struct Bucket<'a> {
    key: RuleSetKey,
    target: &'a profile::PolicyRef,
    rules: Vec<&'a profile::Rule>,
}

// 桶列表按首次出现排序。单独保留原序，让 Flatten(All) 能还原 A、B、A 的交错顺序。
pub(super) struct Buckets<'a> {
    ordered: Vec<&'a profile::Rule>,
    groups: Vec<Bucket<'a>>,
    indices: HashMap<RuleSetKey, usize>,
}

impl AutomaticRuleSetPlan {
    pub(super) fn check_key(&self, key: &RuleSetKey) -> Result<(), RuleSelectionError> {
        match (self.grouping, key.source) {
            (RuleGrouping::Merged, None) => Ok(()),
            (RuleGrouping::PerSource, Some(id)) if self.scope.contains(id) => Ok(()),
            _ => Err(RuleSelectionError::InvalidBucketSource(self.id)),
        }
    }

    pub(super) fn buckets<'a>(&self, sources: &[SourceRules<'a>]) -> Buckets<'a> {
        let mut groups = Vec::new();
        let mut indices = HashMap::new();
        let mut ordered = Vec::new();
        for input in sources.iter().filter(|s| self.scope.contains(s.id)) {
            let source = (self.grouping == RuleGrouping::PerSource).then_some(input.id);
            for rule in input.ordinary_rules() {
                if self.exclude.iter().any(|matcher| matcher.matches(&rule.condition, &input.host)) {
                    continue;
                }
                let policy = match &rule.target {
                    profile::PolicyRef::Builtin(action) => PolicyRef::Builtin(*action),
                    profile::PolicyRef::Named(name) => PolicyRef::Named(name.clone()),
                    profile::PolicyRef::Native(action) => PolicyRef::Named(action.name().into()),
                };
                let key = RuleSetKey {
                    source,
                    policy,
                    options: rule.options.iter().cloned().collect(),
                };
                let index = *indices.entry(key).or_insert_with_key(|key| {
                    groups.push(Bucket {
                        key: key.clone(),
                        target: &rule.target,
                        rules: Vec::new(),
                    });
                    groups.len() - 1
                });
                groups[index].rules.push(rule);
                ordered.push(rule);
            }
        }
        Buckets { ordered, groups, indices }
    }
}

impl Buckets<'_> {
    pub(super) fn append(
        &self,
        selection: &RuleSetSelector,
        flatten: bool,
        override_target: Option<&PolicyRef>,
        output: &mut Vec<SelectedRule>,
    ) {
        let groups = match selection {
            RuleSetSelector::All(_) if flatten => {
                output.extend(self.ordered.iter().map(|rule| inline(rule, override_target)));
                return;
            }
            RuleSetSelector::All(_) => &self.groups[..],
            RuleSetSelector::One { key, .. } => {
                // 声明有效，但当前快照可能未产生这个桶。
                let Some(&index) = self.indices.get(key) else { return };
                std::slice::from_ref(&self.groups[index])
            }
        };
        for bucket in groups {
            if flatten {
                output.extend(bucket.rules.iter().map(|rule| inline(rule, override_target)));
            } else {
                output.push(SelectedRule::RuleSet {
                    from: selection.grouping_id(),
                    key: bucket.key.clone(),
                    target: selected_target(bucket.target, override_target),
                    payload: bucket.rules.iter().filter_map(|&rule| rule.clone().into_rule_set_item()).collect(),
                });
            }
        }
    }
}

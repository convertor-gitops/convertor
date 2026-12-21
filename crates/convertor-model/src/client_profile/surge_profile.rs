mod detached;
mod document;
mod general;
mod header;
mod proxy;
mod section;
use super::{entries, ini as syntax};

pub use document::{SurgeCodecError, SurgeLayout, SurgeSection};
pub use general::{SurgeGeneral, SurgeLine, SurgeSectionProvider};
pub use header::SurgeHeader;
pub use section::SectionEntry;

use super::InvalidUpdateUrl;
use crate::profile::{
    PolicyProvider, Profile, ProviderSource, Proxy, ProxyGroup, ProxyProvider, Rule, RuleProvider, RuleSetItem, RuleSource,
};
use document::Section;
use section::apply_entries;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Surge 原生文档。区段中的文件和 URL 供应保留在原位置。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeProfile {
    /// 普通本地文档没有托管指令。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<SurgeHeader>,
    /// `[General]` 段。
    pub general: SurgeGeneral,
    /// `[Proxy]` 段。
    #[serde(default)]
    pub proxies: Vec<SectionEntry<Proxy, ProxyProvider>>,
    /// `[Proxy Group]` 段。
    #[serde(default)]
    pub proxy_groups: Vec<SectionEntry<ProxyGroup, PolicyProvider>>,
    /// `[Rule]` 段，保留规则与就地供应的相对顺序。
    #[serde(default)]
    pub rules: Vec<SectionEntry<Rule, RuleSource<Rule>>>,
    /// 各个具名的内嵌规则集。
    #[serde(default)]
    pub rule_providers: Vec<SurgeRuleSet>,
    /// 编排无需解释的区段，按出现顺序保留，允许同名区段。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_sections: Vec<SurgeSection>,
    /// 解码时记录的排版信息。新建文档使用标准排版。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<SurgeLayout>,
}

/// Surge 的 `[Ruleset <name>]`，目标由主规则引用方指定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeRuleSet {
    /// 规则集名称。
    pub name: String,
    /// 规则、就地供应和注释。
    pub rules: Vec<SectionEntry<RuleSetItem, RuleSource<RuleSetItem>>>,
}

impl SurgeProfile {
    /// 使用完整配置自身的更新地址创建托管文档。
    pub fn new(self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(Self {
            header: Some(SurgeHeader::new(self_url)?),
            general: SurgeGeneral::default(),
            proxies: Vec::new(),
            proxy_groups: Vec::new(),
            rules: Vec::new(),
            rule_providers: Vec::new(),
            other_sections: Vec::new(),
            layout: None,
        })
    }

    /// 提取供编排使用的 Fat Profile。宿主设置、未参与编排的区段和排版留在原文档。
    pub fn to_profile(&self) -> Profile {
        Profile {
            proxies: section::entries(&self.proxies),
            proxy_groups: section::entries(&self.proxy_groups),
            rules: section::entries(&self.rules),
            rule_providers: self
                .rule_providers
                .iter()
                .map(|set| {
                    RuleProvider::Classical(RuleSource {
                        name: set.name.clone(),
                        sources: vec![ProviderSource::Inline {
                            payload: section::entries(&set.rules),
                        }],
                        format: None,
                        path_in_bundle: None,
                        extra: Default::default(),
                        comment: None,
                    })
                })
                .collect(),
            ..Profile::default()
        }
    }

    /// 将已装配的策略区段写回，保留文档自身的宿主配置与其他区段。
    /// 尚需渲染器转换的独立供应会返回错误，不丢弃声明或部分覆盖文档。
    pub fn apply_profile(&mut self, profile: Profile) -> Result<(), &'static str> {
        let Profile {
            proxies,
            proxy_groups,
            rules,
            proxy_providers,
            policy_providers,
            rule_providers,
        } = profile;
        if !proxy_providers.is_empty() || !policy_providers.is_empty() {
            return Err("named node and group providers must be assembled before applying to Surge");
        }
        let mut updates = Vec::with_capacity(rule_providers.len());
        for provider in rule_providers {
            let RuleProvider::Classical(RuleSource {
                name,
                sources,
                format: None,
                path_in_bundle: None,
                extra,
                comment: None,
            }) = provider
            else {
                return Err("expected a Surge inline rule set");
            };
            if !extra.is_empty() {
                return Err("unmapped rule set parameters");
            }
            let mut rows = Vec::new();
            for source in sources {
                let ProviderSource::Inline { payload } = source else {
                    return Err("external rule set source must be assembled before applying to Surge");
                };
                rows.extend(payload);
            }
            updates.push((name, rows));
        }
        // 先验证所有供应，再写回原文档，避免失败时只更新一部分。
        apply_entries(&mut self.proxies, proxies, &mut self.layout, Section::Proxy);
        apply_entries(&mut self.proxy_groups, proxy_groups, &mut self.layout, Section::Group);
        apply_entries(&mut self.rules, rules, &mut self.layout, Section::Rule);
        // 删除或重排具名规则集时，独立注释和未建模的行跟随原来的规则集。
        let mut previous = HashMap::<_, Vec<_>>::new();
        for (index, set) in self.rule_providers.drain(..).enumerate().rev() {
            previous.entry(set.name).or_default().push((index, set.rules));
        }
        let mut origins = Vec::with_capacity(updates.len());
        for (name, entries) in updates {
            let (origin, mut rules) = previous
                .get_mut(&name)
                .and_then(Vec::pop)
                .map(|(index, rules)| (Some(index), rules))
                .unwrap_or_default();
            origins.push(origin);
            apply_entries(
                &mut rules,
                entries,
                &mut self.layout,
                Section::Ruleset(origin.unwrap_or(self.rule_providers.len())),
            );
            self.rule_providers.push(SurgeRuleSet { name, rules });
        }
        if let Some(layout) = &mut self.layout {
            layout.align_rulesets(&origins);
        }
        Ok(())
    }
}

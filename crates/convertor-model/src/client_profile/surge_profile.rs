mod document;
mod general;
mod header;
mod proxy;
use super::{entries, ini as syntax};

pub use document::{SurgeCodecError, SurgeLayout, SurgeSection};
pub use general::{SurgeGeneral, SurgeLine, SurgeSectionProvider};
pub use header::SurgeHeader;

use super::InvalidUpdateUrl;
use crate::profile::{
    NamedProvider, Profile, ProviderSource, ProxyEntry, ProxyGroupEntry, RuleEntry, RuleProvider, RuleSetEntry, RuleSource,
};
use serde::{Deserialize, Serialize};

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
    pub proxies: Vec<ProxyEntry>,
    /// `[Proxy Group]` 段。
    #[serde(default)]
    pub proxy_groups: Vec<ProxyGroupEntry>,
    /// `[Rule]` 段，保留规则与就地供应的相对顺序。
    #[serde(default)]
    pub rules: Vec<RuleEntry>,
    /// 各个具名的内嵌规则集。
    #[serde(default)]
    pub rulesets: Vec<SurgeRuleSet>,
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
    pub rules: Vec<RuleSetEntry>,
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
            rulesets: Vec::new(),
            other_sections: Vec::new(),
            layout: None,
        })
    }

    /// 提取供编排使用的 Fat Profile。宿主设置、未参与编排的区段和排版留在原文档。
    pub fn to_profile(&self) -> Profile {
        Profile {
            proxies: self.proxies.clone(),
            proxy_groups: self.proxy_groups.clone(),
            rules: self.rules.clone(),
            rule_providers: self
                .rulesets
                .iter()
                .map(|set| NamedProvider {
                    name: set.name.clone(),
                    provider: RuleProvider::Classical(RuleSource {
                        sources: vec![ProviderSource::Inline {
                            payload: set.rules.clone(),
                        }],
                        format: None,
                        path_in_bundle: None,
                        extra: Default::default(),
                        comment: None,
                    }),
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
        let mut rulesets = Vec::with_capacity(rule_providers.len());
        for named in rule_providers {
            let RuleProvider::Classical(RuleSource {
                sources,
                format: None,
                path_in_bundle: None,
                extra,
                comment: None,
            }) = named.provider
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
            rulesets.push(SurgeRuleSet {
                name: named.name,
                rules: rows,
            });
        }
        self.proxies = proxies;
        self.proxy_groups = proxy_groups;
        self.rules = rules;
        self.rulesets = rulesets;
        Ok(())
    }
}

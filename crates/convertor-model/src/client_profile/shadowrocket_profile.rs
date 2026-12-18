mod document;
mod proxy;

pub use document::{ShadowrocketCodecError, ShadowrocketLayout};

use super::{InvalidUpdateUrl, ShadowrocketGeneral, ShadowrocketHeader};
use crate::profile::{PolicyRef, Profile, Proxy, ProxyGroup, Rule, SectionEntry};
use serde::{Deserialize, Serialize};

/// Shadowrocket 原生配置文档。API 1 的节点由首页订阅独立交付。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowrocketProfile {
    /// 此端不写文件头。
    pub header: ShadowrocketHeader,
    /// 远程配置的更新设置。本地文件可省略更新地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general: Option<ShadowrocketGeneral>,
    /// 本地文件显式携带的代理。新建远程配置不从首页订阅拷贝节点。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub local_proxies: Vec<Proxy>,
    /// 可按名称引用首页订阅中的节点。
    #[serde(default)]
    pub proxy_groups: Vec<ProxyGroup>,
    /// 有目标的主规则。
    #[serde(default)]
    pub rules: Vec<Rule<PolicyRef>>,
    /// 保留原生区段、通用设置、注释和排版，不写入 Fat Profile。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ShadowrocketLayout>,
}

impl ShadowrocketProfile {
    /// 提取原文声明的本地节点、策略组和主规则，不加载首页订阅。
    pub fn to_profile(&self) -> Profile {
        Profile {
            proxies: self.local_proxies.iter().cloned().map(SectionEntry::Item).collect(),
            proxy_groups: self.proxy_groups.iter().cloned().map(SectionEntry::Item).collect(),
            rules: self.rules.iter().cloned().map(SectionEntry::Item).collect(),
            ..Profile::default()
        }
    }

    /// 写回已经装配的组和规则，不变更宿主设置。独立的节点池不写进远程配置。
    pub fn apply_profile(&mut self, profile: Profile) -> Result<(), &'static str> {
        if !profile.policy_providers.is_empty() || !profile.rule_providers.is_empty() {
            return Err("assemble named policy and rule providers before writing Shadowrocket");
        }
        let groups = super::direct_items(profile.proxy_groups)?;
        let rules = super::direct_items(profile.rules)?;
        if self.layout.as_ref().is_some_and(ShadowrocketLayout::has_proxy_section) || !self.local_proxies.is_empty() {
            if !profile.proxy_providers.is_empty() {
                return Err("assemble proxy providers before writing local proxies");
            }
            self.local_proxies = super::direct_items(profile.proxies)?;
        }
        self.proxy_groups = groups;
        self.rules = rules;
        Ok(())
    }

    /// 使用配置自身的更新地址初始化宿主设置。
    pub fn new(self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(Self {
            header: ShadowrocketHeader::default(),
            general: Some(ShadowrocketGeneral::minimal(self_url)?),
            local_proxies: Vec::new(),
            layout: None,
            proxy_groups: Vec::new(),
            rules: Vec::new(),
        })
    }
}

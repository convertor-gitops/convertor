mod document;
mod general;
mod proxy;

pub use document::{ShadowrocketCodecError, ShadowrocketLayout};
pub use general::ShadowrocketGeneral;

use super::InvalidUpdateUrl;
use crate::profile::{Profile, Proxy, ProxyGroup, Rule};
use document::{Section, Update};
use serde::{Deserialize, Serialize};

/// Shadowrocket 原生配置文档。API 1 的节点由首页订阅独立交付。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowrocketProfile {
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
    pub rules: Vec<Rule>,
    /// 保留原生排版。节点、组、规则中的独立注释在提取时按位置并入条目列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<ShadowrocketLayout>,
}

impl ShadowrocketProfile {
    /// 提取原文声明的本地节点、策略组和主规则，不加载首页订阅。
    pub fn to_profile(&self) -> Profile {
        Profile {
            proxies: self.entries(Section::Proxy, &self.local_proxies),
            proxy_groups: self.entries(Section::Group, &self.proxy_groups),
            rules: self.entries(Section::Rule, &self.rules),
            ..Profile::default()
        }
    }

    /// 写回已经装配的组和规则，不变更宿主设置。独立的节点池不写进远程配置。
    pub fn apply_profile(&mut self, profile: Profile) -> Result<(), &'static str> {
        if !profile.policy_providers.is_empty() || !profile.rule_providers.is_empty() {
            return Err("assemble named policy and rule providers before writing Shadowrocket");
        }
        let (groups, group_rows) = Update::prepare(&self.proxy_groups, profile.proxy_groups)?;
        let (rules, rule_rows) = Update::prepare(&self.rules, profile.rules)?;
        let local = self.layout.as_ref().is_some_and(ShadowrocketLayout::has_proxy_section) || !self.local_proxies.is_empty();
        let proxy_rows = if local {
            if !profile.proxy_providers.is_empty() {
                return Err("assemble proxy providers before writing local proxies");
            }
            let (nodes, rows) = Update::prepare(&self.local_proxies, profile.proxies)?;
            self.local_proxies = nodes;
            Some(rows)
        } else {
            None
        };
        if self.layout.is_none()
            && (group_rows.has_comments() || rule_rows.has_comments() || proxy_rows.as_ref().is_some_and(Update::has_comments))
        {
            self.layout = Some(ShadowrocketLayout::new(self.general.is_some(), local));
        }
        if let Some(layout) = &mut self.layout {
            if let Some(rows) = proxy_rows {
                layout.apply(Section::Proxy, rows);
            }
            layout.apply(Section::Group, group_rows);
            layout.apply(Section::Rule, rule_rows);
        }
        self.proxy_groups = groups;
        self.rules = rules;
        Ok(())
    }

    /// 使用配置自身的更新地址初始化宿主设置。
    pub fn new(self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(Self {
            general: Some(ShadowrocketGeneral::minimal(self_url)?),
            local_proxies: Vec::new(),
            layout: None,
            proxy_groups: Vec::new(),
            rules: Vec::new(),
        })
    }
}

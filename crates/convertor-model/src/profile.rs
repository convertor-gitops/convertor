//! Convertor 内部流转的完整策略配置，容纳各客户端所需字段的并集。

mod policy;
mod provider;
/// 逻辑节点、协议配置和可复用的参数结构。
pub mod proxy;
mod proxy_group;
mod resolution;
mod rule;
mod rule_option;

pub use crate::client::ClientType;
pub use policy::{BuiltinPolicy, NativeBuiltinPolicy, Policy, PolicyRef};
pub use provider::*;
pub use proxy::{Endpoint, Host, InvalidHost, Proxy, ProxyProbe, ProxyProtocol, ProxyProtocolKind, ProxyRelay};
pub use proxy_group::{GroupOptions, PolicyPath, ProxyGroup, ProxyGroupType};
pub use resolution::{PolicyIndex, ResolveError};
pub use rule::{Rule, RuleCondition};
pub use rule_option::RuleOption;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Convertor 内部的 Fat Profile。具名供应等待引用，区段内的供应在声明位置生效。
/// 各列表保留文档顺序，下载结果不回写到声明中。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    /// 节点段。
    pub proxies: Vec<ProxyEntry>,
    /// 具名节点供应，例如 Mihomo 的 `proxy-providers`。
    pub proxy_providers: Vec<NamedProvider<ProxyProvider>>,
    /// 策略组段。
    pub proxy_groups: Vec<ProxyGroupEntry>,
    /// 具名的策略组定义来源。是否存在原生独立区段取决于客户端。
    pub policy_providers: Vec<NamedProvider<PolicyProvider>>,
    /// 有序主规则段，保留各条规则的目标。
    pub rules: Vec<RuleEntry>,
    /// 具名规则集供应，由引用方指定策略。
    pub rule_providers: Vec<NamedProvider<RuleProvider>>,
}

/// 节点段中的直接定义或就地节点供应。
pub type ProxyEntry = SectionEntry<Proxy, ProxyProvider>;
/// 策略组段中的直接定义或就地策略组供应。
pub type ProxyGroupEntry = SectionEntry<ProxyGroup, PolicyProvider>;
/// 主规则及其就地供应都需要写明目标，目标策略无需在本次配置中存在。
pub type RuleEntry = SectionEntry<Rule<PolicyRef>, RuleSource<Rule<PolicyRef>>>;
/// 规则集内的规则由引用方指定目标。
pub type RuleSetEntry = SectionEntry<RuleSetItem, RuleSource<RuleSetItem>>;

/// 区段中有序的一项。类型参数把供应内容限定在所属区段。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionEntry<T, P> {
    /// 直接声明的单个条目。
    Item(T),
    /// 在当前位置引入一批条目，例如 Surge 的 `#!include`。
    Provider(Box<P>),
    /// 独立注释或空行。
    Comment(String),
}

impl<T, P> SectionEntry<T, P> {
    /// 只借用当前位置直接声明的内容。
    pub fn item(&self) -> Option<&T> {
        match self {
            Self::Item(item) => Some(item),
            Self::Provider(_) | Self::Comment(_) => None,
        }
    }
}

/// 保留同一客户端尚未显式建模的扩展选项。
pub type ExtraFields = BTreeMap<String, serde_json::Value>;

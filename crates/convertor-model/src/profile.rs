//! Convertor 内部流转的完整策略配置，容纳各客户端所需字段的并集。

mod entry;
mod policy;
mod provider;
/// 逻辑节点、协议配置和可复用的参数结构。
pub mod proxy;
mod proxy_group;
mod resolution;
mod rule;
mod rule_option;

pub use crate::client::ClientType;
pub use entry::Entry;
pub use policy::{BuiltinPolicy, NativeBuiltinPolicy, Policy, PolicyRef};
pub use provider::*;
pub use proxy::{Endpoint, Host, InvalidHost, Proxy, ProxyProbe, ProxyProtocol, ProxyProtocolKind, ProxyRelay};
pub use proxy_group::{GroupOptions, PolicyPath, ProxyGroup, ProxyGroupType};
pub use resolution::{PolicyIndex, ResolveError};
pub use rule::{Rule, RuleCondition, RuleSetItem};
pub use rule_option::RuleOption;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Convertor 内部的 Fat Profile。具名供应等待引用，就地供应在声明位置生效。
/// 各列表保留条目顺序，可携带独立注释和空行。具体排版由原生文档保留。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Profile {
    /// 节点及就地引入的节点供应。
    pub proxies: Vec<ProxyEntry>,
    /// 具名节点供应，例如 Mihomo 的 `proxy-providers`。
    #[serde(with = "named_providers")]
    pub proxy_providers: Vec<ProxyProvider>,
    /// 策略组及就地引入的策略组供应。
    pub proxy_groups: Vec<ProxyGroupEntry>,
    /// 具名的策略组定义来源。是否存在原生独立区段取决于客户端。
    #[serde(with = "named_providers")]
    pub policy_providers: Vec<PolicyProvider>,
    /// 有序主规则及其供应，每条规则都带目标。
    pub rules: Vec<RuleEntry>,
    /// 具名规则集供应，由引用方指定策略。
    #[serde(with = "named_providers")]
    pub rule_providers: Vec<RuleProvider>,
}

/// 节点列表中的直接定义或就地供应。写入其他供应类型会在编译时被拒绝。
///
/// ```compile_fail,E0308
/// use convertor_model::profile::{Entry, Profile, Proxy, RuleProvider};
///
/// fn insert(profile: &mut Profile, entry: Entry<Proxy, RuleProvider>) {
///     profile.proxies.push(entry);
/// }
/// ```
pub type ProxyEntry = Entry<Proxy, ProxyProvider>;
/// 策略组列表中的直接定义或就地供应。
pub type ProxyGroupEntry = Entry<ProxyGroup, PolicyProvider>;
/// 主规则及其就地供应都必须指定目标。
pub type RuleEntry = Entry<Rule, RuleSource<Rule>>;
/// 规则集的直接条目和就地供应都由引用方指定目标。
pub type RuleSetEntry = Entry<RuleSetItem, RuleSource<RuleSetItem>>;

/// 保留同一客户端尚未显式建模的扩展选项。
pub type ExtraFields = BTreeMap<String, serde_json::Value>;

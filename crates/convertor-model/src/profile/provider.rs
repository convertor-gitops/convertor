//! 具名与就地供应共用相同的来源描述。读取声明不访问外部资源。

mod proxy;
mod rule;
mod source;

pub use proxy::{ExpectedStatus, HealthCheck, NameReplacement, ProxyOverrides, ProxyProvider};
pub use rule::{RuleFormat, RuleProvider, RuleSetItem, RuleSource};
pub use source::{ExternalResource, ProviderSource};

use super::{ExtraFields, Policy, PolicyIndex, PolicyRef, ProxyGroup, ResolveError};
use serde::{Deserialize, Serialize};

/// 在独立区块中声明的供应。名称属于注册位置，区段内就地声明无需伪造名称。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedProvider<P> {
    /// 供其他配置项引用的资源名，与策略名称独立。
    pub name: String,
    /// 与区段内相同的声明，JSON 中与 name 同级。
    #[serde(flatten)]
    pub provider: P,
}

/// 内联节点或策略组可以直接给出定义，也可以复用已有策略。
/// 只有定义拥有配置。引用只保留名称或内置动作，不持有 Profile 内部的借用。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InlinePolicy<T> {
    /// 已有策略，例如 `{"named":"入口"}`。
    Ref(PolicyRef),
    /// 直接声明的节点或组，JSON 沿用其自身结构。
    Definition(T),
}

impl<T: Policy> InlinePolicy<T> {
    /// 在需要读取具体策略时才查表。直接定义的策略由当前内联列表持有。
    pub fn resolve<'a>(&'a self, index: &PolicyIndex<'a>) -> Result<&'a dyn Policy, ResolveError> {
        match self {
            Self::Ref(reference) => index.resolve_policy(reference),
            Self::Definition(policy) => Ok(policy),
        }
    }
}

/// 策略组定义的供应，既可具名，也可在策略组段的指定位置生效。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyProvider {
    /// 按文档顺序保留本地、远程和内联来源。
    pub sources: Vec<ProviderSource<InlinePolicy<ProxyGroup>>>,
    /// 客户端扩展字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
    /// 整条供应声明的注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

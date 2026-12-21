//! 具名与就地供应共用相同的来源描述。读取声明不访问外部资源。

mod proxy;
mod rule;
mod source;

pub use proxy::{ExpectedStatus, HealthCheck, NameReplacement, ProxyOverrides, ProxyProvider};
pub use rule::{RuleFormat, RuleProvider, RuleSource};
pub use source::{ExternalResource, ProviderSource};

use super::{ExtraFields, Policy, PolicyIndex, PolicyRef, ProxyGroup, ResolveError};
use serde::{Deserialize, Serialize};

/// 没有名称的就地供应使用此值。独立列表中的同名资源仍按真实名称处理。
pub const ANONYMOUS_PROVIDER_NAME: &str = "ANONYMOUS_PROVIDER";

pub(crate) fn anonymous_provider_name() -> String {
    ANONYMOUS_PROVIDER_NAME.to_owned()
}

pub(crate) fn is_anonymous_provider_name(name: &str) -> bool {
    name == ANONYMOUS_PROVIDER_NAME
}

/// 独立列表要求显式名称。即使资源名与匿名占位值同名，也要原样写出。
pub(crate) mod named_providers {
    use super::ANONYMOUS_PROVIDER_NAME;
    use serde::ser::SerializeSeq;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_json::Value;

    pub fn deserialize<'de, P: Deserialize<'de>, D: Deserializer<'de>>(input: D) -> Result<Vec<P>, D::Error> {
        Vec::<Value>::deserialize(input)?
            .into_iter()
            .map(|provider| {
                if provider.get("name").is_none() {
                    return Err(serde::de::Error::missing_field("name"));
                }
                P::deserialize(provider).map_err(serde::de::Error::custom)
            })
            .collect()
    }

    pub fn serialize<P: Serialize, S: Serializer>(providers: &[P], output: S) -> Result<S::Ok, S::Error> {
        let mut seq = output.serialize_seq(Some(providers.len()))?;
        for provider in providers {
            let mut value = serde_json::to_value(provider).map_err(serde::ser::Error::custom)?;
            if let Value::Object(fields) = &mut value {
                fields.entry("name").or_insert_with(|| ANONYMOUS_PROVIDER_NAME.into());
            }
            seq.serialize_element(&value)?;
        }
        seq.end()
    }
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
    /// 独立资源的名称。就地引入时使用 [`ANONYMOUS_PROVIDER_NAME`]。
    #[serde(default = "anonymous_provider_name", skip_serializing_if = "is_anonymous_provider_name")]
    pub name: String,
    /// 按文档顺序保留本地、远程和内联来源。
    pub sources: Vec<ProviderSource<InlinePolicy<ProxyGroup>>>,
    /// 客户端扩展字段。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
    /// 整条供应声明的注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

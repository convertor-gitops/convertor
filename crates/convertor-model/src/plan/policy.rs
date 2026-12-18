use super::{AutomaticGroupingId, BuiltinPolicy, ProxySelector};
use crate::profile::{self, Policy};
use serde::{Deserialize, Serialize};

/// 编排中明确指定的单个策略，供组成员、手写规则和上游规则的目标覆盖共用。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyRef {
    /// 三端通用的内置动作。
    Builtin(BuiltinPolicy),
    /// 节点或策略组的名称，包括自动生成的组名。声明时无需上游快照。
    Named(String),
}

impl PolicyRef {
    /// 读取方案指定的策略名，编辑与输出均不要求存在同名定义。
    pub fn name(&self) -> &str {
        match self {
            Self::Builtin(action) => action.name(),
            Self::Named(name) => name,
        }
    }
}

impl From<PolicyRef> for profile::PolicyRef {
    fn from(policy: PolicyRef) -> Self {
        match policy {
            PolicyRef::Builtin(action) => Self::Builtin(action),
            PolicyRef::Named(name) => Self::Named(name),
        }
    }
}

/// 策略组动态取得一批成员的方式。分流规则只能指定单个 [`PolicyRef`]。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicySelector {
    /// 从有效节点池中选出匹配的代理节点。
    Proxies(ProxySelector),
    /// 引用指定自动分组的所有顶层组。例如先按地区再按来源分组时，仅加入地区组。
    TopLevelGroups(AutomaticGroupingId),
    /// 按组名递归展开自定义组或自动生成的组，按成员顺序只取代理节点。
    Flatten(String),
}

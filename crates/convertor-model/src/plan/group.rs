use super::{PolicyRef, PolicySelector};
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};

/// 策略组声明的稳定身份，独立于展示名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GroupId(pub u32);

/// 一条声明对应一个 [`ProxyGroup`](crate::profile::ProxyGroup)。
/// 各成员在声明位置贡献策略引用，按顺序拼接成最终成员列表。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupPlan {
    /// 用于编辑和追踪声明。其他组与规则按策略名称引用它。
    pub id: GroupId,
    /// 交付给客户端的组名。
    pub name: String,
    /// 客户端如何选择组内成员。
    pub strategy: GroupStrategy,
    /// 有序的成员来源。
    pub members: Vec<GroupMember>,
}

/// 策略组中的一项成员声明。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupMember {
    /// 直接引用一个策略。引用子组时保留组结构。
    Policy(PolicyRef),
    /// 根据本次求值的节点或分组结果选出零个或多个策略。
    Select(PolicySelector),
}

/// 客户端在组内选择成员的方式。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GroupStrategy {
    /// 手动选择。
    Select,
    /// 定期测速并选择低延迟成员。
    UrlTest {
        /// 测速地址。
        url: HttpUrl,
        /// 测速间隔，单位为秒。
        interval: u64,
        /// 切换容差，单位为毫秒。
        tolerance: u64,
    },
    /// 按成员顺序进行组内故障转移，与分流规则表的末尾兜底无关。
    Fallback {
        /// 可用性检测地址。
        url: HttpUrl,
        /// 检测间隔，单位为秒。
        interval: u64,
    },
    /// 在组内成员间分配流量。
    LoadBalance,
}

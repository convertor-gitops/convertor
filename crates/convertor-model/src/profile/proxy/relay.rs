use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 连接当前节点时先经过的代理。多跳链由各节点分别声明自己的前一跳。
///
/// 例如 B 的前置代理是 A，连接顺序为客户端 → A → B → 目标。
/// 它与供应下载使用的策略、节点自身的 UDP 转发开关相互独立。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProxyRelay {
    /// 通过名称引用节点或组。对应 Surge 的 `underlying-proxy`、Mihomo 的 `dialer-proxy`。
    Named(String),
    /// Shadowrocket 以 UUID 指定的中转节点或订阅。
    Uuid(Uuid),
}

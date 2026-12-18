use crate::client_profile::InvalidUpdateUrl;
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};

/// Shadowrocket 远程配置的 `[General]` 段。
///
/// 配置和首页节点订阅分开更新。这里的地址只负责配置，组引用的节点由 API 2 提供。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowrocketGeneral {
    /// 远程 `.conf` 的更新地址。
    pub update_url: HttpUrl,
}

impl ShadowrocketGeneral {
    /// 使用当前配置的订阅地址，自动更新的开关和周期由客户端管理。
    pub fn minimal(self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(Self {
            update_url: self_url.to_owned().try_into()?,
        })
    }

    /// 将更新地址写在段内。
    pub fn encode(&self) -> String {
        format!("[General]\nupdate-url = {}\n", self.update_url.as_str())
    }
}

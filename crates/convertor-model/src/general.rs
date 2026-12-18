//! 完整配置的宿主声明。各端独立定义字段、最小值和原生写法。

mod mihomo;
mod shadowrocket;
mod surge;

pub use crate::http_url::{HttpUrl as UpdateUrl, InvalidHttpUrl as InvalidUpdateUrl};
pub use mihomo::MihomoGeneral;
pub use shadowrocket::ShadowrocketGeneral;
pub use surge::{SurgeGeneral, SurgeLine, SurgeSectionProvider};

use crate::profile::ClientType;
use serde::{Deserialize, Serialize};

/// 一份配置只对应一个客户端，客户端身份由变体唯一确定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "client", rename_all = "lowercase", deny_unknown_fields)]
pub enum General {
    /// Surge 的 `[General]` 段。
    Surge(SurgeGeneral),
    /// Shadowrocket 远程配置。
    Shadowrocket(ShadowrocketGeneral),
    /// Mihomo 顶层宿主设置。
    Mihomo(MihomoGeneral),
}

impl General {
    /// 构造最小宿主设置。只有 Shadowrocket 会在这个区段使用 `self_url`。
    pub fn minimal(client: ClientType, self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(match client {
            ClientType::Surge => Self::Surge(SurgeGeneral::default()),
            ClientType::Shadowrocket => Self::Shadowrocket(ShadowrocketGeneral::minimal(self_url)?),
            ClientType::Mihomo => Self::Mihomo(MihomoGeneral::default()),
        })
    }

    /// 从宿主声明确定交付端，避免额外存一份可能冲突的客户端标识。
    pub fn client_type(&self) -> ClientType {
        match self {
            Self::Surge(_) => ClientType::Surge,
            Self::Shadowrocket(_) => ClientType::Shadowrocket,
            Self::Mihomo(_) => ClientType::Mihomo,
        }
    }

    /// 只生成宿主设置，不含文件头。末尾带一个换行。
    pub fn encode(&self) -> String {
        match self {
            Self::Surge(general) => general.encode(),
            Self::Shadowrocket(general) => general.encode(),
            Self::Mihomo(general) => general.encode(),
        }
    }
}

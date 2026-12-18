//! 各客户端的文件头。空文件头也保留所属客户端，编码时不写入任何字符。

mod mihomo;
mod shadowrocket;
mod surge;

pub use mihomo::MihomoHeader;
pub use shadowrocket::ShadowrocketHeader;
pub use surge::SurgeHeader;

use super::ClientType;
use crate::general::InvalidUpdateUrl;
use serde::{Deserialize, Serialize};

/// 与宿主设置同级的文件头。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "client", rename_all = "lowercase", deny_unknown_fields)]
pub enum Header {
    /// Surge 托管指令。
    Surge(SurgeHeader),
    /// Shadowrocket 空文件头。
    Shadowrocket(ShadowrocketHeader),
    /// Mihomo 空文件头。
    Mihomo(MihomoHeader),
}

impl Header {
    /// 仅 Surge 会在文件头使用当前配置的订阅地址。
    pub fn minimal(client: ClientType, self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(match client {
            ClientType::Surge => Self::Surge(SurgeHeader::new(self_url)?),
            ClientType::Shadowrocket => Self::Shadowrocket(ShadowrocketHeader::default()),
            ClientType::Mihomo => Self::Mihomo(MihomoHeader::default()),
        })
    }

    /// 文件头所属的客户端。
    pub fn client_type(&self) -> ClientType {
        match self {
            Self::Surge(_) => ClientType::Surge,
            Self::Shadowrocket(_) => ClientType::Shadowrocket,
            Self::Mihomo(_) => ClientType::Mihomo,
        }
    }

    /// 只写出文件头，不包含与下一个区段之间的空行。
    pub fn encode(&self) -> String {
        match self {
            Self::Surge(header) => header.encode(),
            Self::Shadowrocket(_) | Self::Mihomo(_) => String::new(),
        }
    }
}

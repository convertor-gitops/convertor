//! 三端文档各自声明原生区段。只复用公共策略类型，不嵌入整份公共配置。

mod entries;
mod header;
mod ini;
mod mihomo_profile;
mod shadowrocket_profile;
mod surge_profile;

pub use crate::client::ClientType;
pub use crate::general::{
    self, General, InvalidUpdateUrl, MihomoGeneral, ShadowrocketGeneral, SurgeGeneral, SurgeLine, SurgeSectionProvider,
};
pub use header::{Header, MihomoHeader, ShadowrocketHeader, SurgeHeader};
pub use mihomo_profile::{MihomoCodecError, MihomoLayout, MihomoProfile};
pub use shadowrocket_profile::{ShadowrocketCodecError, ShadowrocketLayout, ShadowrocketProfile};
pub use surge_profile::{SurgeCodecError, SurgeLayout, SurgeProfile, SurgeRuleSet, SurgeSection};

use crate::profile::Profile;
use serde::{Deserialize, Serialize};
use std::fmt;

/// 按客户端区分原生文档错误，保留各端的行号与原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientProfileError {
    /// Surge 文本错误。
    Surge(SurgeCodecError),
    /// Mihomo YAML 错误。
    Mihomo(MihomoCodecError),
    /// Shadowrocket 文本错误。
    Shadowrocket(ShadowrocketCodecError),
    /// Fat Profile 中仍有需要展开或转化的声明。
    Assembly(&'static str),
}

impl fmt::Display for ClientProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surge(e) => e.fmt(f),
            Self::Mihomo(e) => e.fmt(f),
            Self::Shadowrocket(e) => e.fmt(f),
            Self::Assembly(reason) => f.write_str(reason),
        }
    }
}
impl std::error::Error for ClientProfileError {}

// 客户端列表只有实体项。原生注释留在文档布局中，不把未展开的供应静默丢弃。
fn direct_items<T, P>(entries: Vec<crate::profile::SectionEntry<T, P>>) -> Result<Vec<T>, &'static str> {
    use crate::profile::SectionEntry;
    entries
        .into_iter()
        .filter_map(|entry| match entry {
            SectionEntry::Item(item) => Some(Ok(item)),
            SectionEntry::Comment(_) => None,
            SectionEntry::Provider(_) => Some(Err("assemble positional providers before writing this client")),
        })
        .collect()
}

/// 客户端身份由变体确定，每个文档只能使用该端的文件头和宿主设置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "client", content = "document", rename_all = "lowercase", deny_unknown_fields)]
pub enum ClientProfile {
    /// Surge 托管配置。
    Surge(SurgeProfile),
    /// Mihomo 配置。
    Mihomo(MihomoProfile),
    /// Shadowrocket 远程配置。
    Shadowrocket(ShadowrocketProfile),
}

impl ClientProfile {
    /// 按调用方指定的客户端解析原文。两个 INI 客户端的语法有重叠，不按文本猜测。
    pub fn decode(client: ClientType, input: &str) -> Result<Self, ClientProfileError> {
        match client {
            ClientType::Surge => SurgeProfile::decode(input).map(Self::Surge).map_err(ClientProfileError::Surge),
            ClientType::Mihomo => MihomoProfile::decode(input).map(Self::Mihomo).map_err(ClientProfileError::Mihomo),
            ClientType::Shadowrocket => ShadowrocketProfile::decode(input)
                .map(Self::Shadowrocket)
                .map_err(ClientProfileError::Shadowrocket),
        }
    }

    /// 将当前文档写回原生文本。
    pub fn encode(&self) -> Result<String, ClientProfileError> {
        match self {
            Self::Surge(doc) => doc.encode().map_err(ClientProfileError::Surge),
            Self::Mihomo(doc) => doc.encode().map_err(ClientProfileError::Mihomo),
            Self::Shadowrocket(doc) => doc.encode().map_err(ClientProfileError::Shadowrocket),
        }
    }

    /// 提取参与编排的策略声明。
    pub fn to_profile(&self) -> Profile {
        match self {
            Self::Surge(doc) => doc.to_profile(),
            Self::Mihomo(doc) => doc.to_profile(),
            Self::Shadowrocket(doc) => doc.to_profile(),
        }
    }

    /// 将已装配的策略写回同一份文档，保留该端原有的宿主设置。
    pub fn apply_profile(&mut self, profile: Profile) -> Result<(), ClientProfileError> {
        match self {
            Self::Surge(doc) => doc.apply_profile(profile).map_err(ClientProfileError::Assembly),
            Self::Mihomo(doc) => doc.apply_profile(profile).map_err(ClientProfileError::Mihomo),
            Self::Shadowrocket(doc) => doc.apply_profile(profile).map_err(ClientProfileError::Assembly),
        }
    }

    /// 初始化宿主设置，留待编排阶段装配具体区段和终结规则。
    pub fn new(client: ClientType, self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(match client {
            ClientType::Surge => Self::Surge(SurgeProfile::new(self_url)?),
            ClientType::Mihomo => Self::Mihomo(MihomoProfile::default()),
            ClientType::Shadowrocket => Self::Shadowrocket(ShadowrocketProfile::new(self_url)?),
        })
    }

    /// 文档所属的客户端。
    pub fn client_type(&self) -> ClientType {
        match self {
            Self::Surge(_) => ClientType::Surge,
            Self::Mihomo(_) => ClientType::Mihomo,
            Self::Shadowrocket(_) => ClientType::Shadowrocket,
        }
    }

    /// 只写出文件头和宿主设置。节点、组和规则由后续编码处理。
    pub fn encode_preamble(&self) -> String {
        match self {
            Self::Surge(doc) => match &doc.header {
                Some(header) => format!("{}\n{}", header.encode(), doc.general.encode()),
                None => doc.general.encode(),
            },
            Self::Mihomo(doc) => doc.general.as_ref().map_or_else(String::new, MihomoGeneral::encode),
            Self::Shadowrocket(doc) => doc
                .general
                .as_ref()
                .map_or_else(|| "[General]\n".to_owned(), ShadowrocketGeneral::encode),
        }
    }
}

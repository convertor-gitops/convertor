//! 三端文档各自声明原生区段。只复用公共策略类型，不嵌入整份公共配置。

mod entries;
mod ini;
mod mihomo_profile;
mod shadowrocket_profile;
mod surge_profile;

pub use crate::client::ClientType;
pub use crate::http_url::InvalidHttpUrl as InvalidUpdateUrl;
pub use mihomo_profile::{MihomoCodecError, MihomoGeneral, MihomoLayout, MihomoProfile};
pub use shadowrocket_profile::{ShadowrocketCodecError, ShadowrocketGeneral, ShadowrocketLayout, ShadowrocketProfile};
pub use surge_profile::{
    SectionEntry, SurgeCodecError, SurgeGeneral, SurgeHeader, SurgeLayout, SurgeLine, SurgeProfile, SurgeRuleSet, SurgeSection,
    SurgeSectionProvider,
};

use crate::profile::{Entry, Profile};
use serde::{Deserialize, Serialize};

/// 按客户端区分原生文档错误，保留各端的行号与原因。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClientProfileError {
    /// Surge 文本错误。
    #[error(transparent)]
    Surge(#[from] SurgeCodecError),
    /// Mihomo YAML 错误。
    #[error(transparent)]
    Mihomo(#[from] MihomoCodecError),
    /// Shadowrocket 文本错误。
    #[error(transparent)]
    Shadowrocket(#[from] ShadowrocketCodecError),
    /// Fat Profile 中仍有需要展开或转化的声明。
    #[error("{0}")]
    Assembly(&'static str),
}

impl From<&'static str> for ClientProfileError {
    fn from(reason: &'static str) -> Self {
        Self::Assembly(reason)
    }
}

// 只接受实体列表的客户端跳过独立注释，仍需先装配就地供应。
fn direct_items<T, P>(entries: Vec<Entry<T, P>>) -> Result<Vec<T>, &'static str> {
    entries
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => Some(Ok(item)),
            Entry::Comment(_) => None,
            Entry::Provider(_) => Some(Err("assemble positional providers before writing this client")),
        })
        .collect()
}

// 列表缩短时按原序保留仍能匹配的声明。重复项优先保留首个匹配，
// 避免删除前面的规则后，末尾的 FINAL/MATCH 占用它的位置并越过未建模的规则。
fn removed_slots<'a, T: PartialEq + 'a>(
    before: impl Iterator<Item = &'a T> + Clone,
    after: impl Iterator<Item = &'a T> + Clone,
) -> Vec<bool> {
    let mut removed = before.clone().count().saturating_sub(after.clone().count());
    if removed == 0 {
        return Vec::new();
    }
    let mut next = after.peekable();
    before
        .map(|old| {
            if removed > 0 && next.peek().copied() != Some(old) {
                removed -= 1;
                true
            } else {
                next.next();
                false
            }
        })
        .collect()
}

/// 客户端身份由变体确定，文件头和宿主设置由各端按原生格式声明。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "client", content = "document", rename_all = "lowercase", deny_unknown_fields)]
pub enum ClientProfile {
    /// Surge 本地或托管配置。
    Surge(SurgeProfile),
    /// Mihomo 配置。
    Mihomo(MihomoProfile),
    /// Shadowrocket 本地或远程配置。
    Shadowrocket(ShadowrocketProfile),
}

impl ClientProfile {
    /// 按调用方指定的客户端解析原文。两个 INI 客户端的语法有重叠，不按文本猜测。
    pub fn decode(client: ClientType, input: &str) -> Result<Self, ClientProfileError> {
        Ok(match client {
            ClientType::Surge => Self::Surge(SurgeProfile::decode(input)?),
            ClientType::Mihomo => Self::Mihomo(MihomoProfile::decode(input)?),
            ClientType::Shadowrocket => Self::Shadowrocket(ShadowrocketProfile::decode(input)?),
        })
    }

    /// 将当前文档写回原生文本。
    pub fn encode(&self) -> Result<String, ClientProfileError> {
        Ok(match self {
            Self::Surge(doc) => doc.encode()?,
            Self::Mihomo(doc) => doc.encode()?,
            Self::Shadowrocket(doc) => doc.encode()?,
        })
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
            Self::Surge(doc) => doc.apply_profile(profile)?,
            Self::Mihomo(doc) => doc.apply_profile(profile)?,
            Self::Shadowrocket(doc) => doc.apply_profile(profile)?,
        }
        Ok(())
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

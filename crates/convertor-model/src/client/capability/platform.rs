use serde::{Deserialize, Serialize};

/// 按主版本、次版本、修订号进行数值比较。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version(pub u16, pub u16, pub u16);

/// 目标客户端所在平台。只在具体功能有平台条件时参与判断。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    /// iOS。
    Ios,
    /// macOS。
    MacOs,
    /// tvOS。
    TvOs,
    /// visionOS。
    VisionOs,
    /// FreeBSD。
    FreeBsd,
    /// Linux。
    Linux,
    /// Windows。
    Windows,
    /// Android。
    Android,
}

/// 某个平台的已知版本要求，不将应用版本与操作系统版本混用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PlatformSupport {
    /// 未区分平台的正式版公告使用 None。
    pub platform: Option<Platform>,
    /// 此功能的文档最低版本或官方明确宣布加入该功能的发行版本。
    pub minimum_version: Version,
}

/// 与整个协议的起始版本分开维护的单项能力门槛。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FeatureVersion {
    /// 模型字段或原生参数名。
    pub field: &'static str,
    /// 应用或平台的最低版本。
    pub availability: &'static [PlatformSupport],
    /// 该门槛的官方文档或正式版记录。
    pub source: &'static str,
}

impl FeatureVersion {
    pub(crate) const fn new(field: &'static str, availability: &'static [PlatformSupport], source: &'static str) -> Self {
        Self {
            field,
            availability,
            source,
        }
    }
}

impl PlatformSupport {
    pub(crate) const fn ios(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            platform: Some(Platform::Ios),
            minimum_version: Version(major, minor, patch),
        }
    }
    pub(crate) const fn macos(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            platform: Some(Platform::MacOs),
            minimum_version: Version(major, minor, patch),
        }
    }
    pub(crate) const fn app(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            platform: None,
            minimum_version: Version(major, minor, patch),
        }
    }
}

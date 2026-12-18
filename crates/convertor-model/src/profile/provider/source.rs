use crate::http_url::HttpUrl;
use crate::profile::{ExtraFields, PolicyRef, proxy::Headers};
use serde::{Deserialize, Serialize};

/// 单个外部位置，供只接受一个地址的配置项使用。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExternalResource {
    /// HTTP(S) 资源的完整地址。
    Http(HttpUrl),
    /// 客户端文件路径，不能直接解释成服务端路径。
    File(String),
}

/// 一个供应可以依次声明多个来源。每个来源单独记录获取方式和原文写明的 payload。
/// 外部来源的 payload 是备用内容，永远不用于缓存下载结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", rename_all_fields = "kebab-case", deny_unknown_fields)]
pub enum ProviderSource<T> {
    /// 远程资源。path 是缓存文件，url 是下载位置。
    Http {
        /// 保留完整 URL 和查询参数。
        url: HttpUrl,
        /// 客户端缓存路径。
        #[serde(skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        /// 刷新间隔（秒），保留客户端允许的负数哨兵。
        #[serde(skip_serializing_if = "Option::is_none")]
        interval: Option<i64>,
        /// 下载所用策略。
        #[serde(skip_serializing_if = "Option::is_none")]
        proxy: Option<PolicyRef>,
        /// 多值请求头。
        #[serde(default, skip_serializing_if = "Headers::is_empty")]
        header: Headers,
        /// 下载大小上限，单位为字节。
        #[serde(skip_serializing_if = "Option::is_none")]
        size_limit: Option<u64>,
        /// 缺省与显式空列表分别表示未提供备用内容和提供空内容。
        #[serde(skip_serializing_if = "Option::is_none")]
        payload: Option<Vec<T>>,
        /// 保留来源级扩展选项。
        #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
        extra: ExtraFields,
    },
    /// 客户端本地文件。此处的 path 是读取位置。
    File {
        /// 本地路径。
        path: String,
        /// 客户端检查文件的间隔（秒）。
        #[serde(skip_serializing_if = "Option::is_none")]
        interval: Option<i64>,
        /// 文件不可用时声明的备用内容。
        #[serde(skip_serializing_if = "Option::is_none")]
        payload: Option<Vec<T>>,
        /// 保留来源级扩展选项。
        #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
        extra: ExtraFields,
    },
    /// 直接提供内容，无需路径或 URL。
    Inline {
        /// 按声明顺序使用的正文，允许显式为空。
        payload: Vec<T>,
    },
}

impl<T> ProviderSource<T> {
    /// 只读取确定生效的内联正文。外部来源是否采用备用内容由实际加载结果决定。
    pub fn inline_payload(&self) -> Option<&[T]> {
        match self {
            Self::Inline { payload } => Some(payload),
            Self::Http { .. } | Self::File { .. } => None,
        }
    }

    /// 原文给出的备用内容，不在读配置时激活。
    pub fn fallback(&self) -> Option<&[T]> {
        match self {
            Self::Http { payload, .. } | Self::File { payload, .. } => payload.as_deref(),
            Self::Inline { .. } => None,
        }
    }
}

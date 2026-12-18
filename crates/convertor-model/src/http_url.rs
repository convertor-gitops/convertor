//! 订阅地址与测速地址共用的单行 HTTP(S) URL。

use serde::{Deserialize, Serialize};
use std::fmt;
use url::Url;

/// 保留原始 URL 和查询参数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct HttpUrl(String);

impl HttpUrl {
    /// 供配置编码使用的原始地址。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for HttpUrl {
    type Error = InvalidHttpUrl;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(InvalidHttpUrl);
        }
        // 编码时保留原文，不能依赖 URL 解析器自动补齐或移除斜杠。
        let (scheme, rest) = value.split_once("://").ok_or(InvalidHttpUrl)?;
        if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
            || rest.starts_with(['/', '\\'])
            || !Url::parse(&value).is_ok_and(|url| url.has_host())
        {
            return Err(InvalidHttpUrl);
        }
        Ok(Self(value))
    }
}

/// 地址不能写入客户端配置。错误信息不包含 URL 或凭据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidHttpUrl;

impl fmt::Display for InvalidHttpUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a single-line HTTP(S) URL")
    }
}

impl std::error::Error for InvalidHttpUrl {}

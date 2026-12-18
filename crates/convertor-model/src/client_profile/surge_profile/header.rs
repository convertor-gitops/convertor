use crate::client_profile::InvalidUpdateUrl;
use crate::http_url::HttpUrl;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Surge 托管 Profile 的文件头，位于所有配置区段之前。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeHeader {
    /// 首行 `#!MANAGED-CONFIG` 指向本份完整配置的订阅地址。
    pub managed_config: HttpUrl,
    /// 允许检查更新的最短间隔（秒）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u64>,
    /// 是否要求更新成功，保留未声明与显式 false 的区别。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict: Option<bool>,
    /// 未由 Convertor 解释的托管参数。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, String>,
    /// 托管指令的行尾注释。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl SurgeHeader {
    /// 使用完整配置的自身地址创建托管头。
    pub fn new(self_url: &str) -> Result<Self, InvalidUpdateUrl> {
        Ok(Self {
            managed_config: self_url.to_owned().try_into()?,
            interval: None,
            strict: None,
            extra: BTreeMap::new(),
            comment: None,
        })
    }

    /// 只写出文件首行。
    pub fn encode(&self) -> String {
        let mut line = format!("#!MANAGED-CONFIG {}", self.managed_config.as_str());
        if let Some(seconds) = self.interval {
            line.push_str(&format!(" interval={seconds}"));
        }
        if let Some(strict) = self.strict {
            line.push_str(&format!(" strict={strict}"));
        }
        for (key, value) in &self.extra {
            line.push_str(&format!(" {key}={value}"));
        }
        if let Some(comment) = &self.comment {
            line.push(' ');
            line.push_str(comment);
        }
        line.push('\n');
        line
    }
}

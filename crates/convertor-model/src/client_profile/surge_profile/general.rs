use super::SectionEntry;
use crate::profile::ExternalResource;
use serde::{Deserialize, Serialize};

/// 不参与策略编排的区段也可以在任意位置引入外部文件。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeSectionProvider {
    /// 就地引入的区段使用 [`crate::profile::ANONYMOUS_PROVIDER_NAME`]。
    #[serde(
        default = "crate::profile::anonymous_provider_name",
        skip_serializing_if = "crate::profile::is_anonymous_provider_name"
    )]
    pub name: String,
    /// 一行指令中的多个来源，按出现顺序保留。
    pub sources: Vec<ExternalResource>,
    /// 保留注释引导符。
    pub comment: Option<String>,
}

/// 通用区段行。普通行原样保存，分离区段的引用独立建模。
pub type SurgeLine = SectionEntry<String, SurgeSectionProvider>;

/// Surge 的 `[General]` 段。最小配置省略所有可选键。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeGeneral {
    /// 按顺序保留宿主配置、外部声明、注释和空白。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<SurgeLine>,
}

impl SurgeGeneral {
    /// 只写出宿主设置段，完整文档通过 SurgeProfile 保留原排版。
    pub fn encode(&self) -> String {
        let mut section = "[General]\n".to_owned();
        for line in &self.lines {
            section.push_str(&line.canonical());
            section.push('\n');
        }
        section
    }
}

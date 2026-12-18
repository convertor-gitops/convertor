use serde::{Deserialize, Serialize};

/// Shadowrocket 无文件头指令，更新地址由 `[General]` 段声明。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowrocketHeader {}

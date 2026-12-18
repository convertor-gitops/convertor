use serde::{Deserialize, Serialize};

/// Mihomo 无文件头指令，原生 YAML 直接从顶层配置开始。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MihomoHeader {}

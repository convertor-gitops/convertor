use serde::{Deserialize, Serialize};
use std::num::NonZeroU16;

/// Mihomo 原版 CLI 的宿主设置，直接写入 YAML 顶层。
///
/// 使用方需将流量送到[混合代理端口](https://wiki.metacubex.one/config/inbound/port/)。
/// 仅启动内核不会自动接管系统流量。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MihomoGeneral {
    /// HTTP(S) 与 SOCKS 共用的入站端口。零值会关闭该入口。
    #[serde(skip_serializing_if = "is_default_port")]
    pub mixed_port: NonZeroU16,
}

const DEFAULT_MIXED_PORT: NonZeroU16 = NonZeroU16::new(7890).unwrap();

fn is_default_port(port: &NonZeroU16) -> bool {
    *port == DEFAULT_MIXED_PORT
}

impl Default for MihomoGeneral {
    fn default() -> Self {
        Self {
            mixed_port: DEFAULT_MIXED_PORT,
        }
    }
}

impl MihomoGeneral {
    /// 结构化数据可省略默认值，原生 YAML 必须显式写出入站端口。
    pub fn encode(&self) -> String {
        format!("mixed-port: {}\n", self.mixed_port)
    }
}

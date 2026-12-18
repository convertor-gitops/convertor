//! 针对一份节点声明的静态检查，不解析外部依赖、不联网、不修改 Plan。
mod fields;
mod protocol;

use super::*;
use crate::profile::Proxy;
use serde::{Deserialize, Serialize};

/// 交付环境。未指定平台或版本时，检查结果保留尚未满足的版本条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportTarget {
    /// 请求客户端。
    pub client: ClientType,
    /// 本次交付视图。
    pub view: DeliveryView,
    /// 客户端平台。
    pub platform: Option<Platform>,
    /// 应用或内核版本。
    pub version: Option<Version>,
}

impl ExportTarget {
    /// 创建不假定客户端版本的检查目标。
    pub fn new(client: ClientType, view: DeliveryView) -> Self {
        Self {
            client,
            view,
            platform: None,
            version: None,
        }
    }
}

impl From<ClientType> for ExportTarget {
    fn from(client: ClientType) -> Self {
        Self::new(client, DeliveryView::Profile)
    }
}

/// 按阻断程度从低到高排列。未知能力不会被报告为已支持。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// 声明的参数在已核实的能力范围内。
    Supported,
    /// 需要满足额外条件。
    Conditional,
    /// 官方资料或当前检查器不足以判断。
    Unverified,
    /// 确定不能按要求表达。
    Unsupported,
}

/// 兼容性诊断，只包含字段和公开的能力条件，不回显节点参数值。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Diagnostic {
    /// 没有官方资料证明可作为此客户端的代理节点。
    ProtocolUnverified,
    /// 无法确认给定平台的支持范围。
    PlatformUnverified,
    /// 已指定历史版本，但文档没有给出协议起始版本。
    VersionUnverified,
    /// 最低版本条件尚待客户端确认。
    RequiresVersion {
        /// 当前涉及的功能。
        field: &'static str,
        /// 每个平台的已知要求。
        availability: Vec<PlatformSupport>,
    },
    /// 版本不满足要求。
    VersionTooOld {
        /// 受限字段。
        field: &'static str,
        /// 需要的最低版本。
        minimum: Version,
    },
    /// 主配置需要一份已解析的协议区段。
    RequiresSection {
        /// 区段类型。
        section: SectionKind,
    },
    /// 节点载荷本身无法携带此区段，宿主配置需要另行提供。
    RequiresHostSection {
        /// 区段类型。
        section: SectionKind,
    },
    /// 需要配套的独立节点订阅。
    RequiresSubscription,
    /// 缺少文档明确要求的参数。
    MissingParameter {
        /// 需要补充的字段。
        field: &'static str,
    },
    /// 此设备需要本地登录，配置文本不携带登录状态。
    RequiresLogin,
    /// Surge 外部程序策略要求 Mac 上已具备相应程序。
    RequiresMacProgram,
    /// 当前视图的格式或参数保真度尚未确认。
    DeliveryUnverified,
    /// 当前视图无法承载此类节点。
    DeliveryUnsupported,
    /// 参数值或组合明确不可用。
    Incompatible {
        /// 对应字段或组合。
        field: &'static str,
    },
    /// 字段尚无足够依据判定，或存在未建模的扩展。
    Unverified {
        /// 对应字段。
        field: &'static str,
    },
}

impl Diagnostic {
    fn outcome(&self) -> Outcome {
        use Diagnostic::*;
        match self {
            RequiresVersion { .. }
            | RequiresSection { .. }
            | RequiresHostSection { .. }
            | RequiresSubscription
            | RequiresLogin
            | RequiresMacProgram => Outcome::Conditional,
            ProtocolUnverified | PlatformUnverified | VersionUnverified | DeliveryUnverified | Unverified { .. } => Outcome::Unverified,
            VersionTooOld { .. } | DeliveryUnsupported | Incompatible { .. } | MissingParameter { .. } => Outcome::Unsupported,
        }
    }
}

/// 原生表达能力检查报告。不会把客户端支持误报为 Convertor 已完成编码。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Compatibility {
    /// 结论取全部诊断中最严格的一项。
    pub outcome: Outcome,
    /// 保留所有原因，供工作台定位。
    pub diagnostics: Vec<Diagnostic>,
}

pub(super) struct Check {
    pub(super) target: ExportTarget,
    diagnostics: Vec<Diagnostic>,
}

impl Check {
    pub(super) fn report(&mut self, diagnostic: Diagnostic) {
        if !self.diagnostics.contains(&diagnostic) {
            self.diagnostics.push(diagnostic);
        }
    }

    pub(super) fn parameter(&mut self, field: &'static str, support: Support) {
        match support {
            Support::Supported => (),
            Support::Unsupported => self.report(Diagnostic::Incompatible { field }),
            Support::Unverified => self.report(Diagnostic::Unverified { field }),
        }
    }

    pub(super) fn version(&mut self, field: &'static str, availability: &[PlatformSupport]) {
        if availability.is_empty() {
            return;
        }
        let entry = availability
            .iter()
            .find(|e| e.platform.is_none() || e.platform == self.target.platform);
        match (entry, self.target.version) {
            (Some(entry), Some(version)) => {
                if version < entry.minimum_version {
                    self.report(Diagnostic::VersionTooOld {
                        field,
                        minimum: entry.minimum_version,
                    });
                }
            }
            (None, _) if self.target.platform.is_some() => self.report(Diagnostic::PlatformUnverified),
            _ => self.report(Diagnostic::RequiresVersion {
                field,
                availability: availability.to_vec(),
            }),
        }
    }

    pub(super) fn delivery(&mut self, delivery: DeliveryCapability) {
        use NodeRepresentation::*;
        match delivery.representation(self.target.view) {
            Inline => (),
            Section(section) => self.report(Diagnostic::RequiresSection { section }),
            RequiresSection(section) => self.report(Diagnostic::RequiresHostSection { section }),
            ExternalSubscription => {
                self.report(Diagnostic::RequiresSubscription);
                if delivery.proxy_list == Unverified {
                    self.report(Diagnostic::DeliveryUnverified);
                }
            }
            ShareUri => (),
            Unverified => self.report(Diagnostic::DeliveryUnverified),
            Unsupported => self.report(Diagnostic::DeliveryUnsupported),
        }
    }
}

impl Proxy {
    /// 检查节点在目标端的原生能力。直接传 ClientType 时默认检查完整配置。
    /// 对版本和 API 2/6 有要求时传入 ExportTarget。
    pub fn compatibility(&self, target: impl Into<ExportTarget>) -> Compatibility {
        let mut check = Check {
            target: target.into(),
            diagnostics: vec![],
        };
        let client = check.target.client;
        if check
            .target
            .platform
            .is_some_and(|platform| !client.platforms().contains(&platform))
        {
            check.report(Diagnostic::PlatformUnverified);
        }
        if let Some(entry) = client.capability(self.protocol.kind()) {
            if check.target.version.is_some() && entry.availability.is_empty() {
                check.report(Diagnostic::VersionUnverified);
            }
            check.version("protocol", entry.availability);
            check.feature_versions(self, entry);
            check.delivery(entry.delivery);
            check.fields(&self.protocol, entry);
            check.protocol(self, entry);
            match client {
                ClientType::Surge => surge::check(self, &mut check),
                ClientType::Mihomo => mihomo::check(self, &mut check),
                ClientType::Shadowrocket => shadowrocket::check(&mut check),
            }
        } else {
            check.report(Diagnostic::ProtocolUnverified);
        }
        let outcome = check
            .diagnostics
            .iter()
            .map(Diagnostic::outcome)
            .max()
            .unwrap_or(Outcome::Supported);
        Compatibility {
            outcome,
            diagnostics: check.diagnostics,
        }
    }
}

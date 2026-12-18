use super::{ClientType, Proxy, ProxyGroup};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

/// 可作为组成员或规则目标的策略定义。配置中用 [`PolicyRef`] 引用，按需借用实际对象。
pub trait Policy: Debug {
    /// 客户端引用该策略时使用的名称。
    fn name(&self) -> &str;

    /// 当策略是代理节点时，借用它的完整连接配置。
    fn as_proxy(&self) -> Option<&Proxy> {
        None
    }

    /// 当策略是策略组时，借用该组自身的策略参数和成员列表。
    fn as_group(&self) -> Option<&ProxyGroup> {
        None
    }
}

impl Policy for Proxy {
    fn name(&self) -> &str {
        &self.name
    }

    fn as_proxy(&self) -> Option<&Proxy> {
        Some(self)
    }
}

impl Policy for ProxyGroup {
    fn name(&self) -> &str {
        &self.name
    }

    fn as_group(&self) -> Option<&ProxyGroup> {
        Some(self)
    }
}

/// 方案使用的内置动作，取三端规则策略中含义一致的部分。
///
/// 参见 [Surge 手册](https://manual.nssurge.com/policies/built-in.html)、
/// [Shadowrocket 社区手册](https://github.com/LOWERTOP/Shadowrocket/wiki#规则策略)
/// 和 [Mihomo 文档](https://wiki.metacubex.one/config/proxies/built-in/)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING-KEBAB-CASE")]
pub enum BuiltinPolicy {
    /// 直接连接。
    Direct,
    /// 拒绝请求。
    Reject,
    /// 静默丢弃请求。
    RejectDrop,
}

impl Policy for BuiltinPolicy {
    fn name(&self) -> &str {
        match self {
            Self::Direct => "DIRECT",
            Self::Reject => "REJECT",
            Self::RejectDrop => "REJECT-DROP",
        }
    }
}

/// 仅部分客户端提供的原生策略。保留在 Profile，避免将专有名称当成跨端动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING-KEBAB-CASE")]
pub enum NativeBuiltinPolicy {
    /// Surge 和 Shadowrocket 的显式拒绝策略。
    RejectNoDrop,
    /// Surge 和 Shadowrocket 的透明 GIF 响应。
    #[serde(rename = "REJECT-TINYGIF")]
    RejectTinyGif,
    /// Surge iOS 优先使用蜂窝网络。
    Cellular,
    /// Surge iOS 仅使用蜂窝网络。
    CellularOnly,
    /// Surge iOS 同时尝试蜂窝与 Wi-Fi。
    Hybrid,
    /// Surge iOS 禁用混合连接。
    NoHybrid,
    /// Shadowrocket 当前代理。
    Proxy,
    /// Shadowrocket 的 Tailscale 出口。
    Tailscale,
    /// Shadowrocket 空 JSON 对象响应。
    RejectDict,
    /// Shadowrocket 空 JSON 数组响应。
    RejectArray,
    /// Shadowrocket 空 HTTP 200 响应。
    #[serde(rename = "REJECT-200")]
    Reject200,
    /// Shadowrocket 空白图片响应。
    RejectImg,
    /// Shadowrocket 空白视频响应。
    RejectVideo,
    /// Mihomo 跳过当前分支，处于子规则时返回主规则。
    Pass,
    /// Mihomo 跳过当前规则，留在当前规则列表继续匹配。
    PassRule,
    /// Mihomo 策略组筛选无结果时的兼容出站。
    Compatible,
}

impl NativeBuiltinPolicy {
    /// 上游策略的原生名称。跨端方案按此名称定位来源规则桶。
    pub fn name(self) -> &'static str {
        match self {
            Self::RejectNoDrop => "REJECT-NO-DROP",
            Self::RejectTinyGif => "REJECT-TINYGIF",
            Self::Cellular => "CELLULAR",
            Self::CellularOnly => "CELLULAR-ONLY",
            Self::Hybrid => "HYBRID",
            Self::NoHybrid => "NO-HYBRID",
            Self::Proxy => "PROXY",
            Self::Tailscale => "TAILSCALE",
            Self::RejectDict => "REJECT-DICT",
            Self::RejectArray => "REJECT-ARRAY",
            Self::Reject200 => "REJECT-200",
            Self::RejectImg => "REJECT-IMG",
            Self::RejectVideo => "REJECT-VIDEO",
            Self::Pass => "PASS",
            Self::PassRule => "PASS-RULE",
            Self::Compatible => "COMPATIBLE",
        }
    }
}

impl Policy for NativeBuiltinPolicy {
    fn name(&self) -> &str {
        NativeBuiltinPolicy::name(*self)
    }
}

/// 一份配置希望使用的策略。具名引用按名称绑定，允许当前快照中没有同名定义。
/// 写出名称用 [`Self::name`]，需要访问对象时用 [`Profile::resolve_policy`](super::Profile::resolve_policy)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyRef {
    /// 节点或策略组名称。
    Named(String),
    /// 三端共用的内置策略。
    Builtin(BuiltinPolicy),
    /// 当前客户端识别的其他内置策略。
    Native(NativeBuiltinPolicy),
}

impl PolicyRef {
    /// 原样取得引用名称，写出规则和组成员时无需解析目标。
    pub fn name(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::Builtin(action) => action.name(),
            Self::Native(action) => action.name(),
        }
    }

    /// 只在来源客户端的语境中识别内置名称，保留其他同名的用户声明。
    pub fn from_name(client: ClientType, name: &str) -> Self {
        use NativeBuiltinPolicy::*;

        let builtin = [BuiltinPolicy::Direct, BuiltinPolicy::Reject, BuiltinPolicy::RejectDrop];
        if let Some(action) = builtin.into_iter().find(|action| action.name() == name) {
            return Self::Builtin(action);
        }
        let native: &[NativeBuiltinPolicy] = match client {
            ClientType::Surge => &[RejectNoDrop, RejectTinyGif, Cellular, CellularOnly, Hybrid, NoHybrid],
            ClientType::Shadowrocket => &[
                RejectNoDrop,
                RejectTinyGif,
                Proxy,
                Tailscale,
                RejectDict,
                RejectArray,
                Reject200,
                RejectImg,
                RejectVideo,
            ],
            ClientType::Mihomo => &[Pass, PassRule, Compatible],
        };
        native
            .iter()
            .copied()
            .find(|policy| policy.name() == name)
            .map(Self::Native)
            .unwrap_or_else(|| Self::Named(name.to_owned()))
    }
}

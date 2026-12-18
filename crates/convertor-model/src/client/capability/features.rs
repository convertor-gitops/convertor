use super::{PlatformSupport, ProxyProtocolKind, Support};
use serde::{Deserialize, Serialize};

/// 每个变体携带该协议独有的能力。普通参数名由 ProtocolCapability 记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "protocol", content = "options", rename_all = "kebab-case")]
pub enum ProtocolFeatures {
    /// HTTP 代理。
    Http,
    /// HTTPS 代理。
    Https,
    /// HTTP/2 CONNECT。
    H2Connect,
    /// HTTP/2 代理。
    Http2,
    /// HTTP/3 代理。
    Http3,
    /// SOCKS5。
    Socks5,
    /// SOCKS5 over TLS。
    Socks5Tls,
    /// Shadowsocks。
    #[serde(rename = "ss")]
    SS(ShadowsocksFeatures),
    /// ShadowsocksR。
    #[serde(rename = "ssr")]
    SSR,
    /// Snell。
    Snell(SnellFeatures),
    /// VMess。
    Vmess(StreamFeatures),
    /// VLESS。
    Vless(VlessFeatures),
    /// Trojan。
    Trojan(StreamFeatures),
    /// Hysteria。
    Hysteria,
    /// Hysteria 2。
    Hysteria2(Hysteria2Features),
    /// TUIC。
    Tuic(TuicFeatures),
    /// Surge 独立声明的 TUIC v5。
    TuicV5(TuicFeatures),
    /// AnyTLS。
    #[serde(rename = "anytls")]
    AnyTls(AnyTlsFeatures),
    /// WireGuard。
    #[serde(rename = "wireguard")]
    WireGuard(WireGuardFeatures),
    /// Tailscale 代理节点，与客户端内置的同名路由动作分开。
    Tailscale(TailscaleFeatures),
    /// EasyTier 虚拟网络。
    #[serde(rename = "easytier")]
    EasyTier,
    /// ZeroTier 虚拟网络。
    #[serde(rename = "zerotier")]
    ZeroTier,
    /// Surge Mac 的外部程序策略。
    External,
    /// Shadowrocket 的 Lua 类型。
    Lua,
    /// SSH。
    #[serde(rename = "ssh")]
    SSH,
    /// MASQUE。
    Masque(MasqueFeatures),
    /// Trust Tunnel。
    TrustTunnel,
    /// Mieru。
    Mieru,
    /// Sudoku。
    Sudoku,
    /// ShadowQUIC。
    #[serde(rename = "shadowquic")]
    ShadowQuic,
    /// Juicity。
    Juicity,
    /// Brook。
    Brook,
    /// Shadowrocket 的 Relay 协议。节点的前置代理引用另由 `ProxyRelay` 表达。
    Relay,
    /// OpenConnect。
    #[serde(rename = "openconnect")]
    OpenConnect,
    /// OpenVPN。
    #[serde(rename = "openvpn")]
    OpenVpn,
}

impl ProtocolFeatures {
    /// 供协议选择器和客户端反查使用的无数据标识。
    pub fn kind(&self) -> ProxyProtocolKind {
        match self {
            Self::Http => ProxyProtocolKind::Http,
            Self::Https => ProxyProtocolKind::Https,
            Self::H2Connect => ProxyProtocolKind::H2Connect,
            Self::Http2 => ProxyProtocolKind::Http2,
            Self::Http3 => ProxyProtocolKind::Http3,
            Self::Socks5 => ProxyProtocolKind::Socks5,
            Self::Socks5Tls => ProxyProtocolKind::Socks5Tls,
            Self::SS(_) => ProxyProtocolKind::SS,
            Self::SSR => ProxyProtocolKind::SSR,
            Self::Snell(_) => ProxyProtocolKind::Snell,
            Self::Vmess(_) => ProxyProtocolKind::Vmess,
            Self::Vless(_) => ProxyProtocolKind::Vless,
            Self::Trojan(_) => ProxyProtocolKind::Trojan,
            Self::Hysteria => ProxyProtocolKind::Hysteria,
            Self::Hysteria2(_) => ProxyProtocolKind::Hysteria2,
            Self::Tuic(_) => ProxyProtocolKind::Tuic,
            Self::TuicV5(_) => ProxyProtocolKind::TuicV5,
            Self::AnyTls(_) => ProxyProtocolKind::AnyTls,
            Self::WireGuard(_) => ProxyProtocolKind::WireGuard,
            Self::Tailscale(_) => ProxyProtocolKind::Tailscale,
            Self::EasyTier => ProxyProtocolKind::EasyTier,
            Self::ZeroTier => ProxyProtocolKind::ZeroTier,
            Self::External => ProxyProtocolKind::External,
            Self::Lua => ProxyProtocolKind::Lua,
            Self::SSH => ProxyProtocolKind::SSH,
            Self::Masque(_) => ProxyProtocolKind::Masque,
            Self::TrustTunnel => ProxyProtocolKind::TrustTunnel,
            Self::Mieru => ProxyProtocolKind::Mieru,
            Self::Sudoku => ProxyProtocolKind::Sudoku,
            Self::ShadowQuic => ProxyProtocolKind::ShadowQuic,
            Self::Juicity => ProxyProtocolKind::Juicity,
            Self::Brook => ProxyProtocolKind::Brook,
            Self::Relay => ProxyProtocolKind::Relay,
            Self::OpenConnect => ProxyProtocolKind::OpenConnect,
            Self::OpenVpn => ProxyProtocolKind::OpenVpn,
        }
    }
}

/// 协议的传输方式。HTTPUpgrade 与普通 WebSocket 分开判断。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Transport {
    /// 原始 TCP。
    Tcp,
    /// WebSocket。
    Ws,
    /// HTTP Upgrade。
    HttpUpgrade,
    /// HTTP。
    Http,
    /// HTTP/2。
    H2,
    /// gRPC。
    Grpc,
    /// XHTTP。
    XHttp,
    /// mKCP。
    Mkcp,
    /// MeKya。
    Mekya,
}

/// VLESS 的传输安全层，与 VLESS Encryption 独立。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Security {
    /// 不使用 TLS。
    None,
    /// TLS。
    Tls,
    /// REALITY。
    Reality,
}

/// 是否允许开启 Vision。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Vision {
    /// 允许。
    Allowed,
    /// 只有同时启用 VLESS Encryption 才允许。
    RequiresEncryption,
    /// 明确禁止。
    Forbidden,
}

/// 一条有文档依据的 VLESS 配置组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VlessCombination {
    /// 传输方式。
    pub transport: Transport,
    /// 传输安全层。
    pub security: Security,
    /// 该组合下的 Vision 限制。
    pub vision: Vision,
}

/// 客户端声明的 VLESS 能力。完整矩阵与只列出独立选项的文档分开表达。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct VlessFeatures {
    /// 完整矩阵。None 表示不能根据独立选项推断它们的笛卡尔积。
    pub combinations: Option<&'static [VlessCombination]>,
    /// 文档单独列出的传输方式。提供完整矩阵时从矩阵推导。
    pub transports: &'static [Transport],
    /// REALITY 支持状态。
    pub reality: Support,
    /// Vision 支持状态。
    pub vision: Support,
    /// VLESS Encryption 支持状态。
    pub encryption: Support,
}

/// 有确切取值范围的协议特性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ShadowsocksFeatures {
    /// 官方列出的加密方法，None 表示没有完整清单。
    pub ciphers: Option<&'static [&'static str]>,
    /// 有记录的插件或混淆方式。
    pub plugins: &'static [&'static str],
    /// UDP over TCP 支持状态。
    pub udp_over_tcp: Support,
}

/// Snell 每个版本的行为，防止将不同版本的选项混用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SnellVersion {
    /// 协议版本。
    pub version: u8,
    /// 此版本的混淆方式，空数组表示明确不支持混淆。
    pub obfs: &'static [&'static str],
    /// 能否转发 UDP。
    pub udp: bool,
    /// 是否可显式配置连接复用。
    pub configurable_reuse: bool,
    /// 特定版本的客户端要求。
    pub availability: &'static [PlatformSupport],
}

/// Snell 的版本清单。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SnellFeatures {
    /// 未公开版本限制时为 None。
    pub versions: Option<&'static [SnellVersion]>,
    /// 文档明确说明的缺省协议版本。
    pub default_version: Option<u8>,
}

/// VMess、Trojan 的传输选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct StreamFeatures {
    /// 已记录的传输方式。
    pub transports: &'static [Transport],
    /// REALITY 支持状态。
    pub reality: Support,
    /// 文档明确列出的加密套件。
    pub ciphers: Option<&'static [&'static str]>,
}

/// Hysteria 2 可选混淆。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Hysteria2Features {
    /// 已公开的混淆方式。
    pub obfs: &'static [&'static str],
    /// 是否能声明端口跳跃。
    pub port_hopping: Support,
}

/// TUIC 的认证方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TuicFeatures {
    /// v4 令牌。
    Token,
    /// v5 用户 ID 和密码。
    UuidPassword,
    /// 支持该协议，但没有充分依据确认认证参数。
    Unverified,
}

/// AnyTLS 能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AnyTlsFeatures {
    /// REALITY 是否可用。
    pub reality: Support,
    /// 会话复用是否有官方记录。
    pub reuse: Support,
}

/// MASQUE 的传输与覆盖能力。仅列入有直接资料的选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MasqueFeatures {
    /// 官方列出的传输方式。
    pub transports: &'static [MasqueTransport],
    /// 自定义 SNI。
    pub custom_sni: Support,
    /// 自定义 URI。
    pub custom_uri: Support,
}

/// MASQUE 传输类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MasqueTransport {
    /// HTTP/2。
    H2,
    /// HTTP/3。
    H3,
    /// Mihomo 的 HTTP/3 L4 代理模式。
    #[serde(rename = "h3-l4proxy")]
    H3L4Proxy,
}

/// WireGuard 隧道能力。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WireGuardFeatures {
    /// 多 Peer 能力。
    pub multiple_peers: Support,
    /// 引用设备密钥库时的版本要求。
    pub keystore: &'static [PlatformSupport],
}

/// Tailscale 作为代理节点时可用的登录方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TailscaleFeatures {
    /// 认证密钥。
    pub auth_key: Support,
    /// 本地交互登录。
    pub interactive_login: Support,
    /// 交互登录的客户端版本要求。
    pub interactive_since: &'static [PlatformSupport],
}

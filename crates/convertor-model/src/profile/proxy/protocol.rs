use super::super::ExtraFields;
use super::*;

// 协议标识与配置共用同一张表。一个节点只有一个判别值，不能另填不匹配的 kind。
macro_rules! protocols {
    ($( $(#[$meta:meta])* $variant:ident($config:ident), )+) => {
        /// 能力查询和自动分桶使用的协议标识。
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum ProxyProtocolKind {
            $( $(#[$meta])* $variant, )+
        }

        /// 节点实际使用的协议及参数。JSON 中由 `kind` 选择对应的字段集合。
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
        pub enum ProxyProtocol {
            $( $(#[$meta])* $variant($config), )+
        }

        impl ProxyProtocol {
            /// 从配置派生标识，不依赖具体客户端。
            pub fn kind(&self) -> ProxyProtocolKind {
                match self { $( Self::$variant(_) => ProxyProtocolKind::$variant, )+ }
            }

            /// 该协议声明的出站选项。
            pub fn outbound(&self) -> Option<&OutboundOptions> {
                match self { $( Self::$variant(config) => config.outbound.as_ref(), )+ }
            }

            /// 仅供同端保真的未建模扩展。
            pub fn extra(&self) -> &ExtraFields {
                match self { $( Self::$variant(config) => &config.extra, )+ }
            }
        }
    }
}

protocols! {
    /// HTTP 代理。
    Http(Http),
    /// HTTPS 代理。
    Https(Http),
    /// HTTP/2 CONNECT。
    H2Connect(H2Connect),
    /// HTTP/2 代理。
    Http2(Http),
    /// HTTP/3 代理。
    Http3(Http),
    /// SOCKS5。
    Socks5(Socks5),
    /// SOCKS5 over TLS。
    Socks5Tls(Socks5),
    /// Shadowsocks。
    #[serde(rename = "ss")]
    SS(Shadowsocks),
    /// ShadowsocksR。
    #[serde(rename = "ssr")]
    SSR(ShadowsocksR),
    /// Snell。
    Snell(Snell),
    /// VMess。
    Vmess(Vmess),
    /// VLESS。
    Vless(Vless),
    /// Trojan。
    Trojan(Trojan),
    /// Hysteria。
    Hysteria(Hysteria),
    /// Hysteria 2。
    Hysteria2(Hysteria2),
    /// TUIC v4，使用令牌。
    Tuic(Tuic),
    /// TUIC v5，使用 UUID 和密码。
    TuicV5(TuicV5),
    /// AnyTLS。
    #[serde(rename = "anytls")]
    AnyTls(AnyTls),
    /// WireGuard。
    #[serde(rename = "wireguard")]
    WireGuard(WireGuard),
    /// Tailscale 代理节点，与客户端内置的同名路由动作分开。
    Tailscale(Tailscale),
    /// EasyTier 虚拟网络。
    #[serde(rename = "easytier")]
    EasyTier(EasyTier),
    /// ZeroTier 虚拟网络。
    #[serde(rename = "zerotier")]
    ZeroTier(ZeroTier),
    /// Surge Mac 的外部程序策略。
    External(External),
    /// Shadowrocket 的 Lua 类型。
    Lua(Lua),
    /// SSH。
    #[serde(rename = "ssh")]
    SSH(Ssh),
    /// MASQUE。
    Masque(Masque),
    /// Trust Tunnel。
    #[serde(alias = "trusttunnel")]
    TrustTunnel(TrustTunnel),
    /// Mieru。
    Mieru(Mieru),
    /// Sudoku。
    Sudoku(Sudoku),
    /// ShadowQUIC。
    #[serde(rename = "shadowquic")]
    ShadowQuic(ShadowQuic),
    /// Juicity。
    Juicity(Juicity),
    /// Brook。
    Brook(Brook),
    /// Shadowrocket 的 Relay 协议。节点的前置代理引用另由 `ProxyRelay` 表达。
    Relay(Relay),
    /// OpenConnect。
    #[serde(rename = "openconnect")]
    OpenConnect(OpenConnect),
    /// OpenVPN。
    #[serde(rename = "openvpn")]
    OpenVpn(OpenVpn),
}

impl ProxyProtocol {
    /// TLS 设置由支持该配置的协议持有。
    pub fn tls(&self) -> Option<&TlsOptions> {
        match self {
            Self::Vmess(config) => config.tls.as_ref(),
            Self::Vless(config) => config.tls.as_ref(),
            Self::Trojan(config) => config.tls.as_ref(),
            Self::AnyTls(config) => config.tls.as_ref(),
            Self::Http(config) => config.tls.as_ref(),
            Self::Https(config) => config.tls.as_ref(),
            Self::Http2(config) => config.tls.as_ref(),
            Self::Http3(config) => config.tls.as_ref(),
            Self::H2Connect(config) => config.tls.as_ref(),
            Self::Socks5(config) => config.tls.as_ref(),
            Self::Socks5Tls(config) => config.tls.as_ref(),
            Self::TrustTunnel(config) => config.tls.as_ref(),
            Self::Masque(config) => config.tls.as_ref(),
            Self::Tuic(config) => config.tls.as_ref(),
            Self::TuicV5(config) => config.tls.as_ref(),
            Self::Hysteria(config) => config.tls.as_ref(),
            Self::Hysteria2(config) => config.tls.as_ref(),
            Self::ShadowQuic(config) => config.tls.as_ref(),
            Self::Juicity(config) => config.tls.as_ref(),
            Self::OpenConnect(config) => config.tls.as_ref(),
            _ => None,
        }
    }
}

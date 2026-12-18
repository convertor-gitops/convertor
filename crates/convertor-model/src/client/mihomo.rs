//! Mihomo 原版内核。proxies 条目和 YAML 节点集合使用同样的节点声明。
//! HTTPS 和 SOCKS5-TLS 通过 tls 开关表示，TUIC v4/v5 通过认证方式区分。
mod features;
use super::*;
use DeliveryCapability as D;
use ProtocolFeatures as F;
use Support::{Supported, Unsupported};
use features::*;

// https://wiki.metacubex.one/en/startup/faq/ 的内核构建目标。
pub(super) const PLATFORMS: &[Platform] = &[
    Platform::MacOs,
    Platform::Linux,
    Platform::Windows,
    Platform::Android,
    Platform::FreeBsd,
];

pub(super) const CAPABILITIES: &[ProtocolCapability] = &[
    ProtocolCapability::documented(
        F::EasyTier,
        Some("easytier"),
        &[
            "network-name",
            "network-secret",
            "hostname",
            "ipv4",
            "dhcp",
            "peers",
            "secure-mode",
            "local-private-key",
            "local-public-key",
            "listeners",
            "no-listener",
            "mapped-listeners",
            "exit-nodes",
            "proxy-networks",
            "instance-name",
            "state-dir",
            "udp",
            "accept-dns",
            "enable-exit-node",
            "enable-encryption",
            "encryption-algorithm",
            "private-mode",
            "latency-first",
            "disable-p2p",
            "enable-kcp-proxy",
            "disable-kcp-input",
            "enable-quic-proxy",
            "disable-quic-input",
            "mtu",
            "tld-dns-zone",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/easytier/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::ZeroTier,
        Some("zerotier"),
        &[
            "network",
            "state-dir",
            "identity-secret",
            "planet",
            "mtu",
            "physical-mtu",
            "ip-stack",
            "primary-port",
            "secondary-port",
            "tcp-fallback-mode",
            "tcp-fallback-relay",
            "remote-trace-target",
            "remote-trace-level",
            "low-bandwidth",
            "encrypted-hello",
            "orbit",
            "udp",
            "remote-dns-resolve",
            "dns",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/zerotier/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Http,
        Some("http"),
        &["username", "password", "tls", "headers"],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/http/",
    ),
    ProtocolCapability::documented(
        F::Https,
        Some("http"),
        &[
            "username",
            "password",
            "tls",
            "skip-cert-verify",
            "name-cert-verify",
            "sni",
            "fingerprint",
            "headers",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/http/",
    ),
    ProtocolCapability::documented(
        F::Socks5,
        Some("socks5"),
        &["username", "password", "tls", "udp"],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/socks/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Socks5Tls,
        Some("socks5"),
        &[
            "username",
            "password",
            "tls",
            "fingerprint",
            "skip-cert-verify",
            "name-cert-verify",
            "udp",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/socks/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::SS(SS),
        Some("ss"),
        &[
            "cipher",
            "password",
            "udp",
            "udp-over-tcp",
            "udp-over-tcp-version",
            "plugin",
            "plugin-opts",
            "client-fingerprint",
            "smux",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/ss/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::SSR,
        Some("ssr"),
        &["cipher", "password", "obfs", "protocol", "obfs-param", "protocol-param", "udp"],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/ssr/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Snell(SNELL),
        Some("snell"),
        &[
            "psk",
            "userkey",
            "version",
            "udp",
            "reuse",
            "mode",
            "obfs-opts",
            "client-fingerprint",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/snell/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Vmess(VMESS),
        Some("vmess"),
        &[
            "uuid",
            "alterId",
            "cipher",
            "global-padding",
            "authenticated-length",
            "packet-encoding",
            "udp",
            "tls",
            "servername",
            "alpn",
            "fingerprint",
            "client-fingerprint",
            "skip-cert-verify",
            "name-cert-verify",
            "shadow-tls-opts",
            "restls-opts",
            "jls-opts",
            "reality-opts",
            "tlsmirror-opts",
            "network",
            "smux",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/vmess/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Vless(VLESS),
        Some("vless"),
        &[
            "uuid",
            "flow",
            "packet-encoding",
            "udp",
            "tls",
            "servername",
            "alpn",
            "fingerprint",
            "client-fingerprint",
            "skip-cert-verify",
            "name-cert-verify",
            "shadow-tls-opts",
            "restls-opts",
            "jls-opts",
            "reality-opts",
            "encryption",
            "network",
            "smux",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/vless/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Trojan(TROJAN),
        Some("trojan"),
        &[
            "password",
            "udp",
            "sni",
            "alpn",
            "client-fingerprint",
            "fingerprint",
            "skip-cert-verify",
            "name-cert-verify",
            "shadow-tls-opts",
            "restls-opts",
            "jls-opts",
            "ss-opts",
            "reality-opts",
            "network",
            "smux",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/trojan/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::AnyTls(AnyTlsFeatures {
            reality: Unsupported,
            reuse: Support::Unverified,
        }),
        Some("anytls"),
        &[
            "password",
            "client-fingerprint",
            "udp",
            "client-metadata",
            "idle-session-check-interval",
            "idle-session-timeout",
            "min-idle-session",
            "sni",
            "alpn",
            "skip-cert-verify",
            "name-cert-verify",
            "shadow-tls-opts",
            "restls-opts",
            "jls-opts",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/anytls/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Mieru,
        Some("mieru"),
        &[
            "port-range",
            "transport",
            "username",
            "password",
            "multiplexing",
            "handshake-mode",
            "traffic-pattern",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/mieru/",
    ),
    ProtocolCapability::documented(
        F::Sudoku,
        Some("sudoku"),
        &[
            "key",
            "aead-method",
            "padding-min",
            "padding-max",
            "table-type",
            "custom-table",
            "custom-tables",
            "multiplex",
            "httpmask",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/sudoku/",
    ),
    ProtocolCapability::documented(
        F::Hysteria,
        Some("hysteria"),
        &[
            "ports",
            "auth-str",
            "obfs",
            "alpn",
            "protocol",
            "up",
            "down",
            "sni",
            "skip-cert-verify",
            "name-cert-verify",
            "recv-window-conn",
            "recv-window",
            "disable_mtu_discovery",
            "fingerprint",
            "fast-open",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/hysteria/",
    ),
    ProtocolCapability::documented(
        F::Hysteria2(Hysteria2Features {
            obfs: &["salamander", "gecko"],
            port_hopping: Supported,
        }),
        Some("hysteria2"),
        &[
            "ports",
            "hop-interval",
            "password",
            "up",
            "down",
            "bbr-profile",
            "obfs",
            "obfs-password",
            "obfs-min-packet-size",
            "obfs-max-packet-size",
            "sni",
            "skip-cert-verify",
            "name-cert-verify",
            "fingerprint",
            "alpn",
            "realm-opts",
            "handshake-timeout",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/hysteria2/",
    ),
    ProtocolCapability::documented(
        F::Tuic(TuicFeatures::Token),
        Some("tuic"),
        &[
            "token",
            "ip",
            "heartbeat-interval",
            "alpn",
            "disable-sni",
            "reduce-rtt",
            "request-timeout",
            "udp-relay-mode",
            "congestion-controller",
            "bbr-profile",
            "max-udp-relay-packet-size",
            "fast-open",
            "skip-cert-verify",
            "name-cert-verify",
            "max-open-streams",
            "sni",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/tuic/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::TuicV5(TuicFeatures::UuidPassword),
        Some("tuic"),
        &[
            "uuid",
            "password",
            "ip",
            "heartbeat-interval",
            "alpn",
            "disable-sni",
            "reduce-rtt",
            "request-timeout",
            "udp-relay-mode",
            "congestion-controller",
            "bbr-profile",
            "max-udp-relay-packet-size",
            "fast-open",
            "skip-cert-verify",
            "name-cert-verify",
            "max-open-streams",
            "sni",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/tuic/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::ShadowQuic,
        Some("shadowquic"),
        &[
            "username",
            "password",
            "sni",
            "alpn",
            "quic-versions",
            "udp-over-stream",
            "zero-rtt",
            "keep-alive-interval",
            "congestion-controller",
            "up",
            "down",
            "cwnd",
            "bbr-profile",
            "max-datagram-frame-size",
            "max-open-streams",
            "recv-window-conn",
            "recv-window",
            "disable-mtu-discovery",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/shadowquic/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::WireGuard(WireGuardFeatures {
            multiple_peers: Supported,
            keystore: &[],
        }),
        Some("wireguard"),
        &[
            "ip",
            "ipv6",
            "private-key",
            "public-key",
            "allowed-ips",
            "pre-shared-key",
            "reserved",
            "persistent-keepalive",
            "peers",
            "udp",
            "mtu",
            "remote-dns-resolve",
            "dns",
            "ip-stack",
            "amnezia-wg-option",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/wg/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Tailscale(TailscaleFeatures {
            auth_key: Supported,
            interactive_login: Supported,
            interactive_since: &[],
        }),
        Some("tailscale"),
        &[
            "hostname",
            "auth-key",
            "control-url",
            "state-dir",
            "ephemeral",
            "udp",
            "accept-routes",
            "exit-node",
            "exit-node-allow-lan-access",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/tailscale/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::SSH,
        Some("ssh"),
        &[
            "username",
            "password",
            "private-key",
            "private-key-passphrase",
            "host-key",
            "host-key-algorithms",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/ssh/",
    ),
    ProtocolCapability::documented(
        F::Masque(MasqueFeatures {
            transports: &[MasqueTransport::H3, MasqueTransport::H2, MasqueTransport::H3L4Proxy],
            custom_sni: Supported,
            custom_uri: Support::Unverified,
        }),
        Some("masque"),
        &[
            "private-key",
            "public-key",
            "ip",
            "ipv6",
            "mtu",
            "udp",
            "ip-stack",
            "sni",
            "remote-dns-resolve",
            "dns",
            "congestion-controller",
            "bbr-profile",
            "handshake-timeout",
            "network",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/masque/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::TrustTunnel,
        Some("trusttunnel"),
        &[
            "username",
            "password",
            "client-fingerprint",
            "health-check",
            "udp",
            "sni",
            "alpn",
            "skip-cert-verify",
            "name-cert-verify",
            "quic",
            "congestion-controller",
            "bbr-profile",
            "max-connections",
            "min-streams",
            "max-streams",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/trusttunnel/",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::OpenVpn,
        Some("openvpn"),
        &[
            "proto",
            "username",
            "password",
            "cert",
            "key",
            "tls-auth",
            "key-direction",
            "ca",
            "tls-crypt",
            "tls-crypt-v2",
            "peer-info",
            "ping",
            "ping-restart",
            "tran-window",
            "handshake-timeout",
            "dev",
            "cipher",
            "data-ciphers",
            "data-ciphers-fallback",
            "auth",
            "comp-lzo",
            "udp",
            "mtu",
            "ip-stack",
            "dialer-proxy",
            "remote-dns-resolve",
            "dns",
        ],
        D::INLINE,
        "https://wiki.metacubex.one/config/proxies/openvpn/",
    )
    .udp(Supported),
];

pub(super) fn check(proxy: &crate::profile::Proxy, check: &mut compatibility::Check) {
    use crate::profile::proxy::{ClientCertificate, MasqueAuth, ProxyProtocol as Node, ProxyRelay, SshAuth};
    use Support::Unverified;
    let protocol = &proxy.protocol;
    if proxy
        .probe
        .as_ref()
        .is_some_and(|p| p.url.is_some() || p.timeout_secs.is_some() || p.udp.is_some())
    {
        check.parameter("node_test", Unverified);
    }
    if matches!(proxy.relay, Some(ProxyRelay::Uuid(_))) {
        check.parameter("relay", Unverified);
    }
    if let Some(options) = protocol.outbound()
        && (options.allow_other_interface.is_some()
            || options.dns_follow_interface.is_some()
            || options.no_error_alert.is_some()
            || options.hybrid.is_some()
            || options.tos.is_some()
            || options.ecn.is_some()
            || options.block_quic.is_some())
    {
        check.parameter("outbound", Unverified);
    }
    if matches!(
        protocol.tls().and_then(|t| t.client_certificate.as_ref()),
        Some(ClientCertificate::Keystore(_))
    ) {
        check.parameter("tls.keystore", Unverified);
    }
    match protocol {
        Node::Masque(m) => {
            if !matches!(m.auth, MasqueAuth::KeyPair { .. }) {
                check.report(Diagnostic::MissingParameter { field: "masque.key_pair" });
            }
            if m.outbound.as_ref().and_then(|o| o.udp) == Some(true) && m.network.as_deref() == Some("h3-l4proxy") {
                check.parameter("masque.udp", Unsupported);
            }
        }
        Node::Vless(v) if v.flow.as_deref() == Some("xtls-rprx-vision-udp443") => check.parameter("vless.flow", Unverified),
        Node::Vmess(v) => {
            if v.alter_id.is_none() {
                check.report(Diagnostic::MissingParameter { field: "alterId" });
            }
            if v.cipher.is_none() {
                check.report(Diagnostic::MissingParameter { field: "cipher" });
            }
        }
        Node::WireGuard(w) => {
            if w.ip.is_none() {
                check.report(Diagnostic::MissingParameter { field: "ip" });
            }
            if w.peers.iter().any(|p| p.endpoint.is_none()) {
                check.report(Diagnostic::MissingParameter { field: "endpoint" });
            }
        }
        Node::SSH(s) if matches!(s.auth, SshAuth::Keystore(_)) => check.parameter("ssh.keystore", Unverified),
        Node::Snell(s) => {
            // Mihomo 只有一个 obfs-opts.mode 可用。
            let modes = [s.obfs.is_some(), s.shadow_tls.is_some(), s.restls.is_some(), s.jls.is_some()];
            if modes.into_iter().filter(|enabled| *enabled).count() > 1 {
                check.parameter("snell.obfs", Unsupported);
            }
        }
        Node::EasyTier(e) => {
            let listens = e.listeners.as_ref().is_some_and(|v| !v.is_empty());
            if listens && e.no_listener == Some(true) {
                check.parameter("listeners", Unsupported);
            }
            if !listens && e.no_listener != Some(false) && e.peers.as_ref().is_none_or(Vec::is_empty) {
                check.report(Diagnostic::MissingParameter { field: "peers" });
            }
            if e.local_public_key.is_some() && e.local_private_key.is_none() {
                check.report(Diagnostic::MissingParameter {
                    field: "local-private-key",
                });
            }
        }
        _ => (),
    }
}

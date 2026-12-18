//! Surge 的协议清单。共有参数和 UDP 矩阵另见官方 policies/parameters.html、tls.html、udp.html。
//! policy-path 只读 [Proxy]，不会同时引入协议独立区段。
mod features;

use super::*;
use DeliveryCapability as D;
use PlatformSupport as P;
use ProtocolFeatures as F;
use Support::{Supported, Unsupported, Unverified};
use features::*;

// https://manual.nssurge.com/ 的 Platform Differences。
pub(super) const PLATFORMS: &[Platform] = &[Platform::Ios, Platform::MacOs, Platform::TvOs];

pub(super) const CAPABILITIES: &[ProtocolCapability] = &[
    ProtocolCapability::documented(
        F::External,
        Some("external"),
        &["exec", "local-port", "args", "addresses", "udp-relay"],
        D {
            profile: NodeRepresentation::Inline,
            proxy_list: NodeRepresentation::Unverified,
        },
        "https://manual.nssurge.com/policies/external.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Http,
        Some("http"),
        &["username", "password", "always-use-connect", "headers"],
        D::INLINE,
        "https://manual.nssurge.com/policies/http.html",
    )
    .with_versions(&[FeatureVersion::new(
        "headers",
        &[P::macos(6, 6, 0)],
        "https://manual.nssurge.com/policies/http.html",
    )])
    .udp(Unsupported),
    ProtocolCapability::documented(
        F::Https,
        Some("https"),
        &["username", "password", "always-use-connect", "headers", "sni", "skip-cert-verify"],
        D::INLINE,
        "https://manual.nssurge.com/policies/http.html",
    )
    .with_versions(&[FeatureVersion::new(
        "headers",
        &[P::macos(6, 6, 0)],
        "https://manual.nssurge.com/policies/http.html",
    )])
    .udp(Unsupported),
    ProtocolCapability::documented(
        F::H2Connect,
        Some("h2-connect"),
        &["username", "password", "headers", "max-streams", "udp-relay"],
        D::INLINE,
        "https://manual.nssurge.com/policies/http.html",
    )
    .with_versions(&[FeatureVersion::new(
        "udp",
        &[P::ios(5, 22, 0), P::macos(6, 9, 0)],
        "https://manual.nssurge.com/policies/http.html",
    )])
    .udp(Supported)
    .since(&[P::macos(6, 6, 0)]),
    ProtocolCapability::documented(
        F::Socks5,
        Some("socks5"),
        &["username", "password", "udp-relay"],
        D::INLINE,
        "https://manual.nssurge.com/policies/socks5.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Socks5Tls,
        Some("socks5-tls"),
        &["username", "password", "udp-relay", "sni", "skip-cert-verify"],
        D::INLINE,
        "https://manual.nssurge.com/policies/socks5.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::SS(SS),
        Some("ss"),
        &[
            "encrypt-method",
            "password",
            "udp-relay",
            "udp-port",
            "obfs",
            "obfs-host",
            "obfs-uri",
            "shadow-tls-password",
            "shadow-tls-version",
            "shadow-tls-sni",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/shadowsocks.html",
    )
    .references(&["https://manual.nssurge.com/policies/tls.html"])
    .with_versions(&[FeatureVersion::new(
        "udp-port",
        &[P::ios(5, 14, 0), P::macos(5, 9, 0)],
        "https://manual.nssurge.com/policies/shadowsocks.html",
    )])
    .udp(Supported),
    ProtocolCapability::documented(
        F::Snell(SNELL),
        Some("snell"),
        &[
            "psk",
            "version",
            "reuse",
            "obfs",
            "obfs-host",
            "obfs-uri",
            "udp-port",
            "mode",
            "shadow-tls-password",
            "shadow-tls-version",
            "shadow-tls-sni",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/snell.html",
    )
    .references(&["https://manual.nssurge.com/policies/tls.html"])
    .udp(Supported),
    ProtocolCapability::documented(
        F::Vmess(VMESS),
        Some("vmess"),
        &[
            "username",
            "encrypt-method",
            "vmess-aead",
            "tls",
            "ws",
            "ws-path",
            "ws-headers",
            "ws-http-upgrade",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/vmess.html",
    )
    .with_versions(&[FeatureVersion::new(
        "ws-http-upgrade",
        &[P::ios(6, 0, 0), P::macos(6, 12, 0)],
        "https://manual.nssurge.com/policies/vmess.html",
    )])
    .udp(Supported),
    ProtocolCapability::documented(
        F::Trojan(TROJAN),
        Some("trojan"),
        &[
            "password",
            "ws",
            "ws-path",
            "ws-headers",
            "ws-http-upgrade",
            "sni",
            "skip-cert-verify",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/trojan.html",
    )
    .with_versions(&[FeatureVersion::new(
        "ws-http-upgrade",
        &[P::ios(6, 0, 0), P::macos(6, 12, 0)],
        "https://manual.nssurge.com/policies/trojan.html",
    )])
    .udp(Supported),
    ProtocolCapability::documented(
        F::Tuic(TuicFeatures::Token),
        Some("tuic"),
        &["token", "alpn", "port-hopping", "port-hopping-interval"],
        D::INLINE,
        "https://manual.nssurge.com/policies/tuic.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::TuicV5(TuicFeatures::UuidPassword),
        Some("tuic-v5"),
        &["uuid", "password", "alpn", "port-hopping", "port-hopping-interval"],
        D::INLINE,
        "https://manual.nssurge.com/policies/tuic.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Hysteria2(Hysteria2Features {
            obfs: &["salamander", "gecko"],
            port_hopping: Supported,
        }),
        Some("hysteria2"),
        &[
            "password",
            "download-bandwidth",
            "port-hopping",
            "port-hopping-interval",
            "salamander-password",
            "gecko-password",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/hysteria2.html",
    )
    .with_versions(&[
        FeatureVersion::new(
            "salamander-password",
            &[P::macos(6, 4, 3)],
            "https://manual.nssurge.com/policies/hysteria2.html",
        ),
        FeatureVersion::new(
            "gecko-password",
            &[P::ios(5, 20, 0), P::macos(6, 7, 0)],
            "https://manual.nssurge.com/policies/hysteria2.html",
        ),
    ])
    .udp(Supported)
    .since(&[P::ios(5, 8, 0), P::macos(5, 4, 0)]),
    ProtocolCapability::documented(
        F::Masque(MasqueFeatures {
            transports: &[MasqueTransport::H3],
            custom_sni: Supported,
            custom_uri: Unverified,
        }),
        Some("masque"),
        &["username", "password", "port-hopping", "port-hopping-interval", "alpn"],
        D::INLINE,
        "https://manual.nssurge.com/policies/masque.html",
    )
    .udp(Supported)
    .since(&[P::ios(5, 22, 0), P::macos(6, 9, 0)]),
    ProtocolCapability::documented(
        F::AnyTls(AnyTlsFeatures {
            reality: Unverified,
            reuse: Supported,
        }),
        Some("anytls"),
        &["password", "reuse"],
        D::INLINE,
        "https://manual.nssurge.com/policies/anytls.html",
    )
    .udp(Supported)
    .since(&[P::ios(5, 17, 0), P::macos(6, 4, 3)]),
    ProtocolCapability::documented(
        F::Vless(VLESS),
        Some("vless"),
        &[
            "username",
            "flow",
            "reality-public-key",
            "reality-short-id",
            "reality-mldsa65-verify",
            "encryption",
            "tls",
            "ws",
            "ws-path",
            "ws-headers",
            "ws-http-upgrade",
            "grpc",
            "grpc-service-name",
            "grpc-mode",
            "grpc-authority",
            "xhttp",
            "xhttp-path",
            "xhttp-host",
            "xhttp-mode",
            "xhttp-headers",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/vless.html",
    )
    .with_versions(&[FeatureVersion::new(
        "reality-mldsa65-verify",
        &[P::ios(6, 1, 0), P::macos(6, 13, 0)],
        "https://manual.nssurge.com/policies/vless.html",
    )])
    .udp(Supported)
    .since(&[P::ios(6, 0, 0), P::macos(6, 12, 0)]),
    ProtocolCapability::documented(
        F::TrustTunnel,
        Some("trust-tunnel"),
        &[
            "username",
            "password",
            "headers",
            "max-streams",
            "h3",
            "client-random-auth-key",
            "client-random-prefix",
        ],
        D::INLINE,
        "https://manual.nssurge.com/policies/trust-tunnel.html",
    )
    .with_versions(&[
        FeatureVersion::new(
            "headers",
            &[P::macos(6, 6, 0)],
            "https://manual.nssurge.com/policies/trust-tunnel.html",
        ),
        FeatureVersion::new(
            "max-streams",
            &[P::macos(6, 6, 0)],
            "https://manual.nssurge.com/policies/trust-tunnel.html",
        ),
        FeatureVersion::new(
            "h3",
            &[P::ios(5, 22, 0), P::macos(6, 9, 0)],
            "https://manual.nssurge.com/policies/trust-tunnel.html",
        ),
        FeatureVersion::new(
            "client-random-auth-key",
            &[P::ios(6, 0, 0), P::macos(6, 12, 0)],
            "https://manual.nssurge.com/policies/trust-tunnel.html",
        ),
        FeatureVersion::new(
            "client-random-prefix",
            &[P::ios(6, 1, 0), P::macos(6, 13, 0)],
            "https://manual.nssurge.com/policies/trust-tunnel.html",
        ),
    ])
    .udp(Unsupported)
    .since(&[P::macos(6, 4, 4)]),
    ProtocolCapability::documented(
        F::SSH,
        Some("ssh"),
        &["username", "password", "private-key", "idle-timeout", "server-fingerprint"],
        D::INLINE,
        "https://manual.nssurge.com/policies/ssh.html",
    )
    .udp(Unsupported),
    ProtocolCapability::documented(
        F::WireGuard(WireGuardFeatures {
            multiple_peers: Supported,
            keystore: &[P::ios(6, 1, 0), P::macos(6, 13, 0)],
        }),
        Some("wireguard"),
        &[
            "section-name",
            "private-key",
            "private-key-keystore-name",
            "self-ip",
            "self-ip-v6",
            "dns-server",
            "prefer-ipv6",
            "mtu",
            "peer",
            "allowed-ips",
            "endpoint",
            "public-key",
            "keepalive",
            "preshared-key",
            "client-id",
            "allow-peer-access",
            "peer-passthrough-ports",
            "listen-port",
        ],
        D::section(SectionKind::WireGuard),
        "https://manual.nssurge.com/policies/wireguard.html",
    )
    .udp(Supported),
    ProtocolCapability::documented(
        F::Tailscale(TailscaleFeatures {
            auth_key: Supported,
            interactive_login: Supported,
            interactive_since: &[P::ios(5, 21, 0), P::macos(6, 8, 0)],
        }),
        Some("tailscale"),
        &[
            "section-name",
            "auth-key",
            "interactive-login",
            "control-url",
            "hostname",
            "auto-add-magic-dns-rule",
            "derp-only",
            "exit-node",
            "dns-server",
            "prefer-ipv6",
            "mtu",
            "idle-keepalive",
            "magic-dns-short-name",
            "listen-port",
            "allow-peer-access",
            "peer-passthrough-ports",
            "advertise-exit-node",
            "advertise-routes",
        ],
        D::section(SectionKind::Tailscale),
        "https://manual.nssurge.com/policies/tailscale.html",
    )
    .with_versions(&[
        FeatureVersion::new(
            "interface",
            &[P::ios(6, 0, 0), P::macos(6, 12, 0)],
            "https://manual.nssurge.com/policies/tailscale.html",
        ),
        FeatureVersion::new(
            "auto-add-magic-dns-rule",
            &[P::ios(5, 21, 0), P::macos(6, 8, 0)],
            "https://manual.nssurge.com/policies/tailscale.html",
        ),
    ])
    .udp(Supported)
    .since(&[P::ios(5, 20, 0), P::macos(6, 7, 0)]),
];

// 参数级限制仅适用于对应客户端，不能由协议名反推其他端的行为。
pub(super) fn check(proxy: &crate::profile::Proxy, check: &mut compatibility::Check) {
    use crate::profile::proxy::{ClientCertificate, MasqueAuth, ProxyProtocol as Node, ProxyRelay, ShadowTls, SshAuth};
    let protocol = &proxy.protocol;
    let hopping = match protocol {
        Node::Hysteria2(h) => h.port_hopping.is_some(),
        Node::Tuic(t) => t.port_hopping.is_some(),
        Node::TuicV5(t) => t.port_hopping.is_some(),
        Node::Masque(m) => m.port_hopping.is_some(),
        _ => false,
    };
    if matches!(proxy.relay, Some(ProxyRelay::Uuid(_))) || (proxy.relay.is_some() && hopping) {
        check.parameter("relay", Unsupported);
    }
    if let Some(egress) = protocol.outbound() {
        if egress.routing_mark.is_some() {
            check.parameter("routing_mark", Unverified);
        }
        if egress.mptcp.is_some() {
            check.parameter("mptcp", Unverified);
        }
        if egress.dns_follow_interface.is_some() {
            check.version("dns-follow-interface", &[P::ios(5, 15, 2), P::macos(5, 2, 0)]);
        }
        if egress.interface.is_some() && matches!(protocol, Node::WireGuard(_)) {
            check.parameter("interface", Unsupported);
        }
    }
    if proxy
        .probe
        .as_ref()
        .and_then(|p| p.url.as_ref())
        .is_some_and(|url| url.as_str().to_ascii_lowercase().starts_with("https://"))
    {
        if matches!(protocol, Node::WireGuard(_) | Node::Tailscale(_)) {
            check.parameter("test_url", Unsupported);
        } else {
            check.version("test_url", &[P::ios(5, 23, 0), P::macos(6, 10, 0)]);
        }
    }

    if let Some(tls) = protocol.tls() {
        if tls.alpn.is_some() {
            check.version("alpn", &[P::ios(5, 20, 0), P::macos(6, 7, 0)]);
        }
        if tls.client_fingerprint.is_some() || tls.ech.is_some() {
            check.version("client-fingerprint/ech", &[P::ios(6, 1, 0), P::macos(6, 13, 0)]);
        }
        if tls.verify_name.is_some() {
            check.version("server-cert-verify-name", &[P::ios(5, 21, 0), P::macos(6, 8, 0)]);
        }
        match tls.client_certificate {
            Some(ClientCertificate::Keystore(_)) => check.delivery(D::section(SectionKind::Keystore)),
            Some(ClientCertificate::Inline { .. }) => check.parameter("tls.client_certificate", Unverified),
            None => (),
        }
    }

    // Shadow TLS 是独立参数，不能拿 Snell 的 simple-obfs 版本表判断。
    let shadow_tls = match protocol {
        Node::Snell(s) => s.shadow_tls.as_ref(),
        Node::Vmess(v) => v.shadow_tls.as_ref(),
        Node::Vless(v) => v.shadow_tls.as_ref(),
        Node::Trojan(t) => t.shadow_tls.as_ref(),
        Node::AnyTls(t) => t.shadow_tls.as_ref(),
        Node::SS(s) => {
            if let Some(crate::profile::proxy::ShadowsocksPlugin::ShadowTls(st)) = &s.plugin {
                Some(st)
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some(ShadowTls { version, sni, alpn, .. }) = shadow_tls {
        match version {
            Some(3) => {
                check.version("shadow-tls-version", &[P::ios(5, 5, 0), P::macos(5, 0, 3)]);
                if sni.is_none() {
                    check.report(Diagnostic::MissingParameter { field: "shadow-tls-sni" });
                }
            }
            Some(2) | None => check.version("shadow-tls-password", &[P::ios(5, 2, 0), P::macos(4, 10, 0)]),
            _ => check.parameter("shadow-tls-version", Unsupported),
        }
        if alpn.is_some() {
            check.parameter("shadow_tls.alpn", Unverified);
        }
    }
    match protocol {
        Node::Vless(v) if v.reality.is_some() && v.tls.as_ref().and_then(|t| t.sni.as_ref()).is_none() => {
            check.report(Diagnostic::MissingParameter { field: "sni" })
        }
        Node::External(_) => {
            if check.target.platform.is_some_and(|p| p != Platform::MacOs) {
                check.parameter("external.platform", Unsupported);
            }
            check.report(Diagnostic::RequiresMacProgram);
        }
        Node::WireGuard(w) => {
            if w.ip.is_none() && w.ipv6.is_none() {
                check.report(Diagnostic::MissingParameter { field: "self-ip" });
            }
            if w.listen_port.is_none() && w.peers.iter().any(|p| p.endpoint.is_none()) {
                check.report(Diagnostic::MissingParameter { field: "endpoint" });
            }
            if w.peers.iter().any(|p| p.allowed_ips.as_ref().is_none_or(Vec::is_empty)) {
                check.report(Diagnostic::MissingParameter { field: "allowed-ips" });
            }
            if w.listen_port.is_some() || w.allow_peer_access.is_some() {
                check.version("wireguard.listen", &[P::ios(6, 0, 0), P::macos(6, 11, 0)]);
            }
            if w.peer_passthrough_ports.is_some() {
                check.version("peer-passthrough-ports", &[P::ios(6, 1, 0), P::macos(6, 13, 0)]);
            }
        }
        Node::Tailscale(t) => {
            if t.advertise_exit_node.is_some() || t.advertise_routes.is_some() || t.allow_peer_access.is_some() {
                check.version("tailscale.advertise", &[P::ios(6, 0, 0), P::macos(6, 11, 0)]);
            }
            if t.peer_passthrough_ports.is_some() || t.magic_dns_short_name.is_some() || t.listen_port.is_some() {
                check.version("tailscale.listen", &[P::ios(6, 1, 0), P::macos(6, 13, 0)]);
            }
        }
        Node::SSH(s) => match &s.auth {
            SshAuth::Keystore(_) => check.delivery(D::section(SectionKind::Keystore)),
            SshAuth::PrivateKey { .. } => check.parameter("ssh.private_key", Unverified),
            SshAuth::Password(_) => (),
        },
        Node::Masque(m) if matches!(m.auth, MasqueAuth::KeyPair { .. }) => check.parameter("masque.key_pair", Unverified),
        _ => (),
    }
}

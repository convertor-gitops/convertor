use super::{Check, Diagnostic};
use crate::client::*;
use crate::profile::{Proxy, proxy::*};
use ProxyProtocol as P;
use Support::{Supported, Unsupported, Unverified};

impl VlessFeatures {
    /// 按完整组合检查，不能把分别出现过的传输层和安全选项直接组合成支持结论。
    pub fn combination(&self, transport: Transport, security: Security, vision: bool, encryption: bool) -> Support {
        if encryption && self.encryption != Supported {
            return self.encryption;
        }
        if vision && self.vision != Supported {
            return self.vision;
        }
        if security == Security::Reality && self.reality != Supported {
            return self.reality;
        }
        if let Some(matrix) = self.combinations {
            let Some(row) = matrix.iter().find(|row| row.transport == transport && row.security == security) else {
                return Unsupported;
            };
            return match (vision, row.vision) {
                (true, Vision::Forbidden) => Unsupported,
                (true, Vision::RequiresEncryption) if !encryption => Unsupported,
                _ => Supported,
            };
        }
        // 官方只列出独立开关时，只能确认单项能力。
        if security != Security::None || vision || encryption || !self.transports.contains(&transport) {
            Unverified
        } else {
            Supported
        }
    }
}

fn transport(option: &Option<StreamTransport>) -> Transport {
    use StreamTransport as T;
    match option {
        None | Some(T::Tcp) => Transport::Tcp,
        Some(T::Ws(_)) => Transport::Ws,
        Some(T::HttpUpgrade(_)) => Transport::HttpUpgrade,
        Some(T::Grpc(_)) => Transport::Grpc,
        Some(T::XHttp(_)) => Transport::XHttp,
        Some(T::H2(_)) => Transport::H2,
        Some(T::Http(_)) => Transport::Http,
        Some(T::Mkcp(_)) => Transport::Mkcp,
        Some(T::Mekya(_)) => Transport::Mekya,
    }
}

// 原生参数名只用来查客户端版本表。检查时直接读取类型化字段，不反序列化扩展参数。
fn uses(p: &P, field: &str) -> bool {
    match field {
        "udp" => p.outbound().and_then(|o| o.udp) == Some(true),
        "interface" => p.outbound().is_some_and(|o| o.interface.is_some()),
        "headers" => match p {
            P::Http(h) | P::Https(h) => h.headers.is_some(),
            P::TrustTunnel(t) => t.headers.is_some(),
            _ => false,
        },
        "ws-http-upgrade" => match p {
            P::Vmess(v) => transport(&v.transport) == Transport::HttpUpgrade,
            P::Trojan(t) => transport(&t.transport) == Transport::HttpUpgrade,
            _ => false,
        },
        "udp-port" => matches!(p, P::SS(s) if s.udp_port.is_some()),
        "max-streams" => matches!(p, P::TrustTunnel(t) if t.max_streams.is_some()),
        "h3" => matches!(p, P::TrustTunnel(t) if t.quic == Some(true)),
        "client-random-auth-key" => matches!(p, P::TrustTunnel(t) if matches!(t.client_random,Some(ClientRandom::AuthKey(_)))),
        "client-random-prefix" => matches!(p, P::TrustTunnel(t) if matches!(t.client_random,Some(ClientRandom::Prefix(_)))),
        "reality" => matches!(p,P::Vless(v) if v.reality.is_some()),
        "reality-mldsa65-verify" => matches!(p,P::Vless(v) if v.reality.as_ref().is_some_and(|r| r.mldsa65_verify.is_some())),
        "flow" => matches!(p,P::Vless(v) if v.flow.as_deref().is_some_and(|s| !s.is_empty())),
        "encryption" => matches!(p,P::Vless(v) if has_encryption(v)),
        "gecko-password" => matches!(p,P::Hysteria2(h) if matches!(h.obfs,Some(Hysteria2Obfs::Gecko{..}))),
        "salamander-password" => matches!(p,P::Hysteria2(h) if matches!(h.obfs,Some(Hysteria2Obfs::Salamander(_)))),
        "auto-add-magic-dns-rule" => matches!(p,P::Tailscale(t) if t.auto_add_magic_dns_rule.is_some()),
        _ => false,
    }
}

fn has_encryption(v: &Vless) -> bool {
    v.encryption.as_deref().is_some_and(|s| !s.is_empty() && s != "none")
}

fn simple_mode(obfs: &SimpleObfs) -> &'static str {
    match obfs.mode {
        ObfsMode::Http => "http",
        ObfsMode::Tls => "tls",
    }
}

impl Check {
    pub(super) fn feature_versions(&mut self, proxy: &Proxy, entry: &ProtocolCapability) {
        for requirement in entry.feature_versions {
            if uses(&proxy.protocol, requirement.field) {
                self.version(requirement.field, requirement.availability);
            }
        }
    }

    fn cipher(&mut self, cipher: &str, choices: Option<&[&str]>) {
        self.parameter(
            "cipher",
            match choices {
                None => Unverified,
                Some(names) if names.contains(&cipher) => Supported,
                Some(_) => Unsupported,
            },
        );
    }

    fn snell(&mut self, node: &Snell, features: SnellFeatures) {
        let Some(versions) = features.versions else {
            self.parameter("snell.version", Unverified);
            return;
        };
        let Some(version) = node.version.or(features.default_version) else {
            self.parameter("snell.version", Unverified);
            return;
        };
        let Some(spec) = versions.iter().find(|v| v.version == version) else {
            self.parameter("snell.version", Unsupported);
            return;
        };
        self.version("snell.version", spec.availability);
        if node.outbound.as_ref().and_then(|o| o.udp) == Some(true) && !spec.udp {
            self.parameter("udp", Unsupported);
        }
        if node.reuse.is_some() && !spec.configurable_reuse {
            self.parameter("snell.reuse", Unsupported);
        }
        if let Some(obfs) = &node.obfs
            && !spec.obfs.contains(&simple_mode(obfs))
        {
            self.parameter("snell.obfs", Unsupported);
        }
        if version != 6 && (node.mode.is_some() || node.user_key.is_some()) {
            self.parameter("snell.v6", Unsupported);
        }
    }

    fn vless(&mut self, node: &Vless, features: VlessFeatures) {
        let security = if node.reality.is_some() {
            Security::Reality
        } else if node.tls.as_ref().and_then(|tls| tls.enabled) == Some(true) {
            Security::Tls
        } else {
            Security::None
        };
        let vision = match node.flow.as_deref() {
            None | Some("") => false,
            Some("xtls-rprx-vision" | "xtls-rprx-vision-udp443") => true,
            _ => {
                self.parameter("vless.flow", Unverified);
                return;
            }
        };
        self.parameter(
            "vless.combination",
            features.combination(transport(&node.transport), security, vision, has_encryption(node)),
        );
    }

    fn stream(&mut self, features: StreamFeatures, network: &Option<StreamTransport>, reality: bool) {
        if reality {
            self.parameter("reality", features.reality);
        }
        if network.is_some() && !features.transports.contains(&transport(network)) {
            self.parameter("transport", Unverified);
        }
    }

    pub(super) fn protocol(&mut self, proxy: &Proxy, entry: &ProtocolCapability) {
        use ProtocolFeatures as F;
        let p = &proxy.protocol;
        if p.outbound().and_then(|o| o.udp) == Some(true) {
            self.parameter("udp", entry.udp);
        }
        if !p.extra().is_empty() {
            self.parameter("extra", Unverified);
        }
        match (p, entry.features) {
            (P::SS(node), F::SS(features)) => {
                self.cipher(&node.cipher, features.ciphers);
                if node.cipher != "none" && node.password.is_none() {
                    self.report(Diagnostic::MissingParameter { field: "password" });
                }
                if node.udp_over_tcp == Some(true) || node.udp_over_tcp_version.is_some() {
                    self.parameter("udp_over_tcp", features.udp_over_tcp);
                }
                if let Some(plugin) = &node.plugin {
                    use ShadowsocksPlugin::*;
                    let name = match plugin {
                        Obfs(obfs) => {
                            if features.plugins.contains(&"obfs") {
                                "obfs"
                            } else {
                                simple_mode(obfs)
                            }
                        }
                        ShadowTls(_) => "shadow-tls",
                        Restls(_) => "restls",
                        Jls(_) => "jls",
                        V2ray(_) => "v2ray-plugin",
                        Gost(_) => "gost-plugin",
                        Kcptun(_) => "kcptun",
                    };
                    if !features.plugins.contains(&name) {
                        self.parameter("ss.plugin", Unverified);
                    }
                }
            }
            (P::Snell(node), F::Snell(features)) => self.snell(node, features),
            (P::Vless(node), F::Vless(features)) => self.vless(node, features),
            (P::Vmess(node), F::Vmess(features)) => {
                if let Some(cipher) = &node.cipher {
                    self.cipher(cipher, features.ciphers);
                }
                self.stream(features, &node.transport, node.reality.is_some());
            }
            (P::Trojan(node), F::Trojan(features)) => self.stream(features, &node.transport, node.reality.is_some()),
            (P::Hysteria2(node), F::Hysteria2(features)) => {
                if let Some(obfs) = &node.obfs {
                    let name = match obfs {
                        Hysteria2Obfs::Gecko { .. } => "gecko",
                        Hysteria2Obfs::Salamander(_) => "salamander",
                    };
                    if !features.obfs.contains(&name) {
                        self.parameter("hysteria2.obfs", Unverified);
                    }
                }
                if node.port_hopping.is_some() {
                    self.parameter("port_hopping", features.port_hopping);
                }
            }
            (_, F::Tuic(TuicFeatures::Unverified) | F::TuicV5(TuicFeatures::Unverified)) => self.parameter("tuic.auth", Unverified),
            (P::WireGuard(node), F::WireGuard(features)) => {
                if node.peers.is_empty() {
                    self.report(Diagnostic::MissingParameter { field: "peers" });
                }
                if node.peers.len() > 1 {
                    self.parameter("wireguard.peers", features.multiple_peers);
                }
                if matches!(node.private_key, WireGuardKey::Keystore(_)) {
                    if features.keystore.is_empty() {
                        self.parameter("private-key-keystore-name", Unverified);
                    } else {
                        self.version("private-key-keystore-name", features.keystore);
                        self.delivery(DeliveryCapability::section(SectionKind::Keystore));
                    }
                }
            }
            (P::Tailscale(node), F::Tailscale(features)) => match node.auth {
                TailscaleAuth::Interactive => {
                    self.version("interactive-login", features.interactive_since);
                    self.parameter("interactive-login", features.interactive_login);
                    self.report(Diagnostic::RequiresLogin);
                }
                TailscaleAuth::AuthKey(_) => self.parameter("auth-key", features.auth_key),
            },
            (P::Masque(m), F::Masque(features)) => {
                if m.uri.is_some() {
                    self.parameter("masque.uri", features.custom_uri);
                }
                if let Some(network) = m.network.as_deref() {
                    let mode = match network {
                        "h2" => Some(MasqueTransport::H2),
                        "h3" | "quic" => Some(MasqueTransport::H3),
                        "h3-l4proxy" => Some(MasqueTransport::H3L4Proxy),
                        _ => None,
                    };
                    if !mode.is_some_and(|m| features.transports.contains(&m)) {
                        self.parameter("masque.network", Unverified);
                    }
                }
            }
            _ => (),
        }
    }
}

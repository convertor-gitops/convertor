//! 核对跨端配置并集中只在部分协议页有依据的参数。
//! 对照目标端登记的原生字段，值域和版本条件由协议及各客户端继续检查。

use super::{Check, ProtocolCapability, Support};
use crate::profile::proxy::{HopInterval, Hysteria2Obfs, ProxyProtocol as P, StreamTransport};

impl Check {
    pub(super) fn fields(&mut self, protocol: &P, entry: &ProtocolCapability) {
        // 下表把 Rust 字段映射到原生参数名。支持范围始终读取目标客户端的声明。
        macro_rules! mapped {
            ($node:ident, $($field:ident => $key:literal),+ $(,)?) => {
                $(if $node.$field.is_some() && !entry.parameters.contains(&$key) {
                    self.parameter(stringify!($field), Support::Unverified);
                })+
            };
        }
        macro_rules! tuic {
            ($node:ident) => {{
                mapped!($node,
                    port_hopping => "port-hopping", heartbeat_interval_ms => "heartbeat-interval",
                    disable_sni => "disable-sni", reduce_rtt => "reduce-rtt",
                    request_timeout_ms => "request-timeout", udp_relay_mode => "udp-relay-mode",
                    congestion_controller => "congestion-controller", bbr_profile => "bbr-profile",
                    max_udp_relay_packet_size => "max-udp-relay-packet-size", fast_open => "fast-open",
                    max_open_streams => "max-open-streams", ip => "ip");
            }};
        }
        if let Some(tls) = protocol.tls() {
            // TLS 已由协议变体确定时，显式开关不能与协议矛盾。
            match (protocol, tls.enabled) {
                (P::Http(_) | P::Socks5(_), Some(true))
                | (
                    P::Https(_) | P::Socks5Tls(_) | P::H2Connect(_) | P::Tuic(_) | P::TuicV5(_) | P::AnyTls(_) | P::Trojan(_),
                    Some(false),
                ) => {
                    self.parameter("tls.enabled", Support::Unsupported);
                }
                _ => (),
            }
        }
        match protocol {
            P::Http(h) | P::Https(h) => {
                mapped!(h, always_use_connect => "always-use-connect");
            }
            P::SS(s) => {
                mapped!(s,
                    udp_port => "udp-port",
                    smux => "smux",
                    client_fingerprint => "client-fingerprint",
                );
            }
            P::Snell(s) => {
                mapped!(s,
                    user_key => "userkey",
                    udp_port => "udp-port",
                    client_fingerprint => "client-fingerprint",
                    restls => "obfs-opts",
                    jls => "obfs-opts",
                );
            }
            P::Vmess(v) => {
                mapped!(v,
                    alter_id => "alterId",
                    aead => "vmess-aead",
                    global_padding => "global-padding",
                    authenticated_length => "authenticated-length",
                    packet_encoding => "packet-encoding",
                    tls_mirror => "tlsmirror-opts",
                    restls => "restls-opts",
                    jls => "jls-opts",
                    smux => "smux",
                );
                self.transport_options(v.transport.as_ref());
            }
            P::Vless(v) => {
                mapped!(v,
                    packet_encoding => "packet-encoding",
                    restls => "restls-opts",
                    jls => "jls-opts",
                    smux => "smux",
                );
                if let Some(r) = &v.reality {
                    mapped!(r, mldsa65_verify => "reality-mldsa65-verify", support_x25519mlkem768 => "reality-opts");
                }
                self.transport_options(v.transport.as_ref());
            }
            P::Trojan(t) => {
                mapped!(t,
                    ss => "ss-opts",
                    restls => "restls-opts",
                    jls => "jls-opts",
                    smux => "smux",
                );
                self.transport_options(t.transport.as_ref());
            }
            P::AnyTls(t) => {
                mapped!(t,
                    reuse => "reuse",
                    client_metadata => "client-metadata",
                    idle_session_check_interval_secs => "idle-session-check-interval",
                    idle_session_timeout_secs => "idle-session-timeout",
                    min_idle_session => "min-idle-session",
                    restls => "restls-opts",
                    jls => "jls-opts",
                );
            }
            P::Hysteria2(h) => {
                mapped!(h,
                    up => "up",
                    bbr_profile => "bbr-profile",
                    realm => "realm-opts",
                    handshake_timeout_secs => "handshake-timeout",
                );
                if let Some(Hysteria2Obfs::Gecko {
                    min_packet_size,
                    max_packet_size,
                    ..
                }) = &h.obfs
                    && (min_packet_size.is_some() || max_packet_size.is_some())
                    && !entry.parameters.contains(&"obfs-min-packet-size")
                {
                    self.parameter("gecko.packet_size", Support::Unverified);
                }
                if let Some(HopInterval::Range { min, max }) = h.port_hopping.as_ref().and_then(|p| p.interval_secs) {
                    if min > max {
                        self.parameter("port_hopping.interval_secs", Support::Unsupported);
                    } else if !entry.parameters.contains(&"hop-interval") {
                        self.parameter("port_hopping.interval_secs", Support::Unverified);
                    }
                }
            }
            P::Tuic(t) => tuic!(t),
            P::TuicV5(t) => tuic!(t),
            P::WireGuard(w) => {
                mapped!(w,
                    remote_dns_resolve => "remote-dns-resolve",
                    ip_stack => "ip-stack",
                    amnezia_wg => "amnezia-wg-option",
                    prefer_ipv6 => "prefer-ipv6",
                    listen_port => "listen-port",
                    allow_peer_access => "allow-peer-access",
                    peer_passthrough_ports => "peer-passthrough-ports",
                );
            }
            P::Tailscale(t) => {
                mapped!(t,
                    state_dir => "state-dir",
                    ephemeral => "ephemeral",
                    accept_routes => "accept-routes",
                    exit_node_allow_lan_access => "exit-node-allow-lan-access",
                    dns => "dns-server",
                    prefer_ipv6 => "prefer-ipv6",
                    mtu => "mtu",
                    listen_port => "listen-port",
                    allow_peer_access => "allow-peer-access",
                    peer_passthrough_ports => "peer-passthrough-ports",
                    auto_add_magic_dns_rule => "auto-add-magic-dns-rule",
                    magic_dns_short_name => "magic-dns-short-name",
                    derp_only => "derp-only",
                    idle_keepalive_secs => "idle-keepalive",
                    advertise_exit_node => "advertise-exit-node",
                    advertise_routes => "advertise-routes",
                );
            }
            P::SSH(s) => {
                mapped!(s,
                    idle_timeout_secs => "idle-timeout",
                    server_fingerprint => "server-fingerprint",
                    host_key => "host-key",
                    host_key_algorithms => "host-key-algorithms",
                );
            }
            P::Masque(m) => {
                mapped!(m,
                    port_hopping => "port-hopping",
                    ip => "ip",
                    ipv6 => "ipv6",
                    mtu => "mtu",
                    ip_stack => "ip-stack",
                    remote_dns_resolve => "remote-dns-resolve",
                    dns => "dns",
                    congestion_controller => "congestion-controller",
                    bbr_profile => "bbr-profile",
                    handshake_timeout_secs => "handshake-timeout",
                );
            }
            P::TrustTunnel(t) => {
                mapped!(t,
                    headers => "headers",
                    min_streams => "min-streams",
                    max_connections => "max-connections",
                    health_check => "health-check",
                    congestion_controller => "congestion-controller",
                    bbr_profile => "bbr-profile",
                );
                if t.client_random.is_some() && !entry.parameters.contains(&"client-random-auth-key") {
                    self.parameter("client_random", Support::Unverified);
                }
            }
            _ => (),
        }
    }

    fn transport_options(&mut self, transport: Option<&StreamTransport>) {
        use super::ClientType::*;
        use StreamTransport::*;
        let unknown = match (self.target.client, transport) {
            (Surge, Some(Ws(ws) | HttpUpgrade(ws))) => {
                ws.max_early_data.is_some() || ws.early_data_header_name.is_some() || ws.fast_open.is_some()
            }
            (Surge, Some(Grpc(g))) => {
                g.user_agent.is_some()
                    || g.ping_interval_secs.is_some()
                    || g.max_connections.is_some()
                    || g.max_streams.is_some()
                    || g.min_streams.is_some()
            }
            (Mihomo, Some(Grpc(g))) => g.authority.is_some() || g.mode.is_some(),
            (_, Some(XHttp(x))) => !x.extra.is_empty(),
            (_, Some(Mkcp(fields) | Mekya(fields))) => !fields.is_empty(),
            _ => false,
        };
        if unknown {
            self.parameter("transport.options", Support::Unverified);
        }
    }
}

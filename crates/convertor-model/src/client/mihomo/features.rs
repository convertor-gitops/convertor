use super::super::*;
use Support::Supported;
use Transport::{Grpc, H2, Http, Mekya, Mkcp, Tcp, Ws, XHttp};

pub(super) const SS: ShadowsocksFeatures = ShadowsocksFeatures {
    ciphers: Some(&[
        "aes-128-ctr",
        "aes-192-ctr",
        "aes-256-ctr",
        "aes-128-cfb",
        "aes-192-cfb",
        "aes-256-cfb",
        "aes-128-gcm",
        "aes-192-gcm",
        "aes-256-gcm",
        "aes-128-ccm",
        "aes-192-ccm",
        "aes-256-ccm",
        "aes-128-gcm-siv",
        "aes-256-gcm-siv",
        "chacha20-ietf",
        "chacha20",
        "xchacha20",
        "chacha20-ietf-poly1305",
        "xchacha20-ietf-poly1305",
        "chacha8-ietf-poly1305",
        "xchacha8-ietf-poly1305",
        "2022-blake3-aes-128-gcm",
        "2022-blake3-aes-256-gcm",
        "2022-blake3-chacha20-poly1305",
        "lea-128-gcm",
        "lea-192-gcm",
        "lea-256-gcm",
        "rabbit128-poly1305",
        "aegis-128l",
        "aegis-256",
        "aez-384",
        "deoxys-ii-256-128",
        "rc4-md5",
        "none",
    ]),
    plugins: &["obfs", "v2ray-plugin", "gost-plugin", "shadow-tls", "restls", "kcptun", "jls"],
    udp_over_tcp: Supported,
};

const fn snell(version: u8) -> SnellVersion {
    SnellVersion {
        version,
        udp: version >= 3,
        configurable_reuse: version >= 4,
        availability: &[],
        obfs: if version == 6 {
            &["shadow-tls", "restls", "jls"]
        } else {
            &["http", "tls", "shadow-tls", "restls", "jls"]
        },
    }
}

pub(super) const SNELL: SnellFeatures = SnellFeatures {
    default_version: None,
    versions: Some(&[snell(1), snell(2), snell(3), snell(4), snell(5), snell(6)]),
};
pub(super) const VMESS: StreamFeatures = StreamFeatures {
    transports: &[Tcp, Ws, Http, H2, Grpc, Mkcp, Mekya],
    reality: Supported,
    ciphers: Some(&["auto", "none", "zero", "aes-128-gcm", "chacha20-poly1305"]),
};
pub(super) const TROJAN: StreamFeatures = StreamFeatures {
    transports: &[Tcp, Ws, Grpc],
    reality: Supported,
    ciphers: None,
};
pub(super) const VLESS: VlessFeatures = VlessFeatures {
    combinations: None,
    transports: &[Tcp, Ws, Http, H2, Grpc, XHttp],
    reality: Supported,
    vision: Supported,
    encryption: Supported,
};

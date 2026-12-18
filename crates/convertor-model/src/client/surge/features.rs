use super::super::*;
use PlatformSupport as P;
use Support::{Supported, Unverified};
use Transport::{Grpc, HttpUpgrade, Tcp, Ws, XHttp};

pub(super) const SS: ShadowsocksFeatures = ShadowsocksFeatures {
    ciphers: Some(&[
        "2022-blake3-aes-128-gcm",
        "2022-blake3-aes-256-gcm",
        "aes-128-gcm",
        "aes-192-gcm",
        "aes-256-gcm",
        "chacha20-ietf-poly1305",
        "xchacha20-ietf-poly1305",
        "rc4",
        "rc4-md5",
        "aes-128-cfb",
        "aes-192-cfb",
        "aes-256-cfb",
        "aes-128-ctr",
        "aes-192-ctr",
        "aes-256-ctr",
        "salsa20",
        "chacha20",
        "chacha20-ietf",
        "none",
    ]),
    plugins: &["http", "tls", "shadow-tls"],
    udp_over_tcp: Unverified,
};

const fn snell(version: u8, obfs: &'static [&'static str]) -> SnellVersion {
    SnellVersion {
        version,
        obfs,
        udp: version >= 3,
        configurable_reuse: version >= 4,
        availability: &[],
    }
}

pub(super) const SNELL: SnellFeatures = SnellFeatures {
    default_version: Some(1),
    versions: Some(&[
        snell(1, &["http", "tls"]),
        snell(2, &["http", "tls"]),
        snell(3, &["http", "tls"]),
        snell(4, &["http"]),
        snell(5, &["http"]),
        SnellVersion {
            availability: &[P::ios(5, 20, 0), P::macos(6, 7, 0)],
            ..snell(6, &[])
        },
    ]),
};

pub(super) const VMESS: StreamFeatures = StreamFeatures {
    transports: &[Tcp, Ws, HttpUpgrade],
    reality: Unverified,
    ciphers: Some(&["aes-128-gcm", "chacha20-ietf-poly1305"]),
};
pub(super) const TROJAN: StreamFeatures = StreamFeatures {
    transports: &[Tcp, Ws, HttpUpgrade],
    reality: Unverified,
    ciphers: None,
};

const fn combination(transport: Transport, security: Security, vision: Vision) -> VlessCombination {
    VlessCombination {
        transport,
        security,
        vision,
    }
}

// https://manual.nssurge.com/policies/vless.html 的 Supported combinations。
// Vision 在 RAW 明文、WS、HTTPUpgrade 和 XHTTP 上需要额外启用 VLESS Encryption。
pub(super) const VLESS: VlessFeatures = VlessFeatures {
    transports: &[],
    reality: Supported,
    vision: Supported,
    encryption: Supported,
    combinations: Some(&[
        combination(Tcp, Security::None, Vision::RequiresEncryption),
        combination(Tcp, Security::Tls, Vision::Allowed),
        combination(Tcp, Security::Reality, Vision::Allowed),
        combination(Ws, Security::None, Vision::RequiresEncryption),
        combination(Ws, Security::Tls, Vision::RequiresEncryption),
        combination(HttpUpgrade, Security::None, Vision::RequiresEncryption),
        combination(HttpUpgrade, Security::Tls, Vision::RequiresEncryption),
        combination(Grpc, Security::Tls, Vision::Forbidden),
        combination(Grpc, Security::Reality, Vision::Forbidden),
        combination(XHttp, Security::None, Vision::RequiresEncryption),
        combination(XHttp, Security::Tls, Vision::RequiresEncryption),
        combination(XHttp, Security::Reality, Vision::RequiresEncryption),
    ]),
};

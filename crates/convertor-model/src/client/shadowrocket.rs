//! 仅采信 Shadow Launch 的 App Store 正式版记录与官网指向的公告频道。
//! 公告未给出完整原生字段表，故参数名保留为空。Tailscale 在 2.2.90 的说明中是全局隧道，
//! 不把它当作可以独立添加和导出的节点。

use super::*;
use DeliveryCapability as D;
use PlatformSupport as P;
use ProtocolFeatures as F;
use Support::{Supported, Unverified};

const APP_STORE: &str = "https://apps.apple.com/us/app/shadowrocket/id932747118";
pub(super) const PLATFORMS: &[Platform] = &[Platform::Ios, Platform::MacOs, Platform::TvOs, Platform::VisionOs];
const TYPES: &str = "https://t.me/s/ShadowrocketNews?before=377";
const RELEASES_24_30: &str = "https://t.me/s/ShadowrocketNews?before=421";
const RELEASES_33_35: &str = "https://t.me/s/ShadowrocketNews?before=442";
const RELEASE_81: &str = "https://t.me/s/ShadowrocketNews?before=1473";
const ANYTLS: &str = "https://t.me/s/ShadowrocketNews?before=939";
const TRANSPORT: &str = "https://t.me/s/ShadowrocketNews?before=719";
const MKCP: &str = "https://t.me/s/ShadowrocketNews?before=646";
const HY2_URI: &str = "https://t.me/s/ShadowrocketNews?after=565";
const SS_UDP: &str = "https://t.me/s/ShadowrocketNews?before=893";

// 外部订阅由项目 API 1 定义。正式记录提及节点 URL 解析，不等于其全部字段都能无损分享。
const NODE: D = D {
    profile: NodeRepresentation::ExternalSubscription,
    proxy_list: NodeRepresentation::Unverified,
};
const LINK: D = D {
    proxy_list: NodeRepresentation::ShareUri,
    ..NODE
};

const SS: ShadowsocksFeatures = ShadowsocksFeatures {
    ciphers: None,
    plugins: &[],
    udp_over_tcp: Supported,
};
// 正式版 2.2.46、2.2.54 和 App Store 更新记录分别确认了部分传输、REALITY 和 Encryption。
const VMESS: StreamFeatures = StreamFeatures {
    transports: &[Transport::Ws, Transport::H2, Transport::Grpc, Transport::Mkcp, Transport::XHttp],
    reality: Unverified,
    ciphers: None,
};
const TROJAN: StreamFeatures = StreamFeatures {
    transports: &[],
    reality: Supported,
    ciphers: None,
};
const VLESS: VlessFeatures = VlessFeatures {
    combinations: None,
    transports: &[Transport::Ws, Transport::H2, Transport::Grpc, Transport::Mkcp],
    reality: Supported,
    vision: Supported,
    encryption: Supported,
};

pub(super) const CAPABILITIES: &[ProtocolCapability] = &[
    ProtocolCapability::documented(F::Lua, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Http, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Https, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Http2, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Http3, None, &[], NODE, "https://t.me/s/ShadowrocketNews?before=1340").since(&[P::app(2, 2, 79)]),
    ProtocolCapability::documented(F::Socks5, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Socks5Tls, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::SS(SS), None, &[], NODE, SS_UDP)
        .udp(Supported)
        .references(&[TYPES]),
    ProtocolCapability::documented(F::SSR, None, &[], LINK, APP_STORE).references(&[TYPES]),
    ProtocolCapability::documented(
        F::Snell(SnellFeatures {
            versions: None,
            default_version: None,
        }),
        None,
        &[],
        NODE,
        TYPES,
    ),
    ProtocolCapability::documented(F::Vmess(VMESS), None, &[], NODE, TRANSPORT).references(&[TYPES, MKCP, APP_STORE]),
    ProtocolCapability::documented(F::Vless(VLESS), None, &[], LINK, RELEASES_24_30)
        .references(&[TYPES, MKCP, TRANSPORT, APP_STORE])
        .with_versions(&[
            FeatureVersion::new("flow", &[P::app(2, 2, 25)], RELEASES_24_30),
            FeatureVersion::new("reality", &[P::app(2, 2, 30)], RELEASES_24_30),
            FeatureVersion::new("encryption", &[P::app(2, 2, 78)], APP_STORE),
        ]),
    ProtocolCapability::documented(F::Trojan(TROJAN), None, &[], LINK, RELEASES_24_30).references(&[TYPES, TRANSPORT]),
    ProtocolCapability::documented(F::Hysteria, None, &[], LINK, APP_STORE).references(&[TYPES]),
    ProtocolCapability::documented(
        F::Hysteria2(Hysteria2Features {
            obfs: &[],
            port_hopping: Unverified,
        }),
        None,
        &[],
        LINK,
        RELEASES_33_35,
    )
    .since(&[P::app(2, 2, 35)])
    .references(&[HY2_URI]),
    ProtocolCapability::documented(
        F::Tuic(TuicFeatures::Unverified),
        None,
        &[],
        NODE,
        "https://t.me/s/ShadowrocketNews?after=380",
    )
    .since(&[P::app(2, 2, 12)]),
    ProtocolCapability::documented(F::TuicV5(TuicFeatures::Unverified), None, &[], NODE, RELEASES_33_35).since(&[P::app(2, 2, 33)]),
    ProtocolCapability::documented(
        F::AnyTls(AnyTlsFeatures {
            reality: Unverified,
            reuse: Unverified,
        }),
        None,
        &[],
        NODE,
        ANYTLS,
    )
    .since(&[P::app(2, 2, 64)]),
    ProtocolCapability::documented(
        F::WireGuard(WireGuardFeatures {
            multiple_peers: Unverified,
            keystore: &[],
        }),
        None,
        &[],
        NODE,
        RELEASES_24_30,
    )
    .since(&[P::app(2, 2, 25)]),
    ProtocolCapability::documented(F::SSH, None, &[], NODE, APP_STORE),
    ProtocolCapability::documented(
        F::Masque(MasqueFeatures {
            transports: &[MasqueTransport::H3, MasqueTransport::H2],
            custom_sni: Supported,
            custom_uri: Supported,
        }),
        None,
        &[],
        NODE,
        "https://t.me/s/ShadowrocketNews?before=1581",
    )
    .since(&[P::app(2, 2, 90)]),
    ProtocolCapability::documented(F::TrustTunnel, None, &[], NODE, RELEASE_81).since(&[P::app(2, 2, 81)]),
    ProtocolCapability::documented(F::Mieru, None, &[], NODE, RELEASE_81).since(&[P::app(2, 2, 81)]),
    ProtocolCapability::documented(F::Sudoku, None, &[], NODE, "https://t.me/s/ShadowrocketNews?before=1642").since(&[P::app(2, 2, 92)]),
    ProtocolCapability::documented(F::Juicity, None, &[], NODE, RELEASES_33_35).since(&[P::app(2, 2, 35)]),
    ProtocolCapability::documented(F::Brook, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::Relay, None, &[], NODE, TYPES),
    ProtocolCapability::documented(F::OpenConnect, None, &[], NODE, RELEASE_81).since(&[P::app(2, 2, 81)]),
];

pub(super) fn check(check: &mut compatibility::Check) {
    // 没有公开到字段级的订阅分享规格，不能把协议支持当成参数可完整分享。
    check.parameter("share_uri.parameters", Unverified);
}

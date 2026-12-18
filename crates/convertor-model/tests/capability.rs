use convertor_model::client::{
    ClientType::{self, Mihomo, Shadowrocket, Surge},
    DeliveryView, Diagnostic, ExportTarget, NodeRepresentation, Outcome, Platform, ProtocolFeatures, ProxyProtocolKind as Kind,
    SectionKind, Security, Support, Transport, Version,
};
use convertor_model::profile::{NativeBuiltinPolicy, PolicyRef, Proxy, ProxyProtocol};
use serde_json::{Value, from_value, json, to_value};
use std::collections::BTreeSet;

fn protocol(kind: Kind, mut fields: Value) -> Value {
    fields["kind"] = json!(kind);
    match kind {
        Kind::WireGuard => {
            fields["ip"] = json!("10.0.0.1");
            fields["peers"] = json!([{"endpoint":{"server":"192.0.2.8","port":51820},"public_key":"mock","allowed_ips":["0.0.0.0/0"]}]);
            if fields.get("private_key").is_none() {
                fields["private_key"] = json!({"inline":"mock"});
            }
        }
        Kind::Tailscale => {
            if fields.get("auth").is_none() {
                fields["auth"] = json!("interactive");
            }
        }
        _ => fields["endpoint"] = json!({"server":"192.0.2.8","port":443}),
    }
    if kind == Kind::Vless {
        fields["uuid"] = json!(uuid::Uuid::from_u128(1));
    }
    json!({"name":"A","protocol":fields})
}

fn node(kind: Kind, fields: Value) -> Proxy {
    from_value(protocol(kind, fields)).unwrap()
}

fn mac(version: Version) -> ExportTarget {
    ExportTarget {
        platform: Some(Platform::MacOs),
        version: Some(version),
        ..Surge.into()
    }
}

#[test]
fn every_declaration_is_unique_serializable_and_reversible() {
    let mut kinds = BTreeSet::new();
    for client in ClientType::ALL {
        let mut seen = BTreeSet::new();
        for entry in client.capabilities() {
            assert!(seen.insert(entry.kind()), "{client:?} {:?}", entry.kind());
            kinds.insert(entry.kind());
            assert_eq!(client.capability(entry.kind()), Some(entry));
            for source in std::iter::once(entry.source)
                .chain(entry.additional_sources.iter().copied())
                .chain(entry.feature_versions.iter().map(|gate| gate.source))
            {
                let url = url::Url::parse(source).unwrap();
                assert_eq!(url.scheme(), "https");
                match client {
                    Surge => assert_eq!(url.host_str(), Some("manual.nssurge.com")),
                    Mihomo => assert_eq!(url.host_str(), Some("wiki.metacubex.one")),
                    Shadowrocket => assert!(
                        source.starts_with("https://t.me/s/ShadowrocketNews?")
                            || source == "https://apps.apple.com/us/app/shadowrocket/id932747118"
                    ),
                }
            }
            assert_eq!(entry.parameters.len(), entry.parameters.iter().collect::<BTreeSet<_>>().len());
            assert_eq!(to_value(entry).unwrap()["features"]["protocol"], to_value(entry.kind()).unwrap());
        }
        assert!(!seen.is_empty());
        assert_eq!(seen, client.supported_protocols().collect());
    }
    for kind in kinds {
        let expected = ClientType::ALL.into_iter().filter(|c| c.supports(kind)).collect::<Vec<_>>();
        assert_eq!(kind.supported_clients().collect::<Vec<_>>(), expected);
    }
    for (kind, key) in [(Kind::SS, "ss"), (Kind::SSR, "ssr"), (Kind::SSH, "ssh")] {
        assert_eq!(to_value(kind).unwrap(), key);
        assert_eq!(from_value::<Kind>(json!(key)).unwrap(), kind);
    }
}

#[test]
fn builtin_actions_do_not_imply_proxy_support() {
    assert_eq!(
        PolicyRef::from_name(Shadowrocket, "TAILSCALE"),
        PolicyRef::Native(NativeBuiltinPolicy::Tailscale)
    );
    assert_eq!(Kind::Tailscale.supported_clients().collect::<Vec<_>>(), [Surge, Mihomo]);
    assert_eq!(
        node(Kind::Tailscale, json!({})).compatibility(Shadowrocket).outcome,
        Outcome::Unverified
    );
    assert_eq!(Kind::Snell.supported_clients().count(), 3);
    assert_eq!(Kind::SSR.supported_clients().collect::<Vec<_>>(), [Shadowrocket, Mihomo]);
}

#[test]
fn wireguard_and_tailscale_have_view_specific_dependencies() {
    for (kind, section) in [(Kind::WireGuard, SectionKind::WireGuard), (Kind::Tailscale, SectionKind::Tailscale)] {
        let surge = Surge.capability(kind).unwrap().delivery;
        assert_eq!(surge.profile, NodeRepresentation::Section(section));
        for view in [DeliveryView::ProxyList, DeliveryView::ProxySet] {
            assert_eq!(surge.representation(view), NodeRepresentation::RequiresSection(section));
            let result = node(kind, json!({})).compatibility(ExportTarget::new(Surge, view));
            assert!(result.diagnostics.contains(&Diagnostic::RequiresHostSection { section }));
            assert_eq!(
                Mihomo.capability(kind).unwrap().delivery.representation(view),
                NodeRepresentation::Inline
            );
        }
    }
    assert_eq!(
        Mihomo.capability(Kind::Tailscale).unwrap().delivery.profile,
        NodeRepresentation::Inline
    );
}

#[test]
fn surge_vless_matrix_is_not_a_cartesian_product() {
    let ProtocolFeatures::Vless(vless) = Surge.capability(Kind::Vless).unwrap().features else {
        panic!()
    };
    assert_eq!(
        vless.combination(Transport::Ws, Security::Reality, false, false),
        Support::Unsupported
    );
    assert_eq!(
        vless.combination(Transport::Grpc, Security::Reality, true, true),
        Support::Unsupported
    );
    assert_eq!(
        vless.combination(Transport::Grpc, Security::Reality, false, false),
        Support::Supported
    );
    assert_eq!(vless.combination(Transport::Ws, Security::Tls, true, false), Support::Unsupported);
    assert_eq!(vless.combination(Transport::Ws, Security::Tls, true, true), Support::Supported);
    let proxy = node(
        Kind::Vless,
        json!({"transport":{"ws":{}},"reality":{"public_key":"redacted"},"tls":{"sni":"example.com"}}),
    );
    assert!(proxy.compatibility(Surge).diagnostics.contains(&Diagnostic::Incompatible {
        field: "vless.combination"
    }));
    let ProtocolFeatures::Vless(mihomo) = Mihomo.capability(Kind::Vless).unwrap().features else {
        panic!()
    };
    assert_eq!(
        mihomo.combination(Transport::Ws, Security::Reality, false, false),
        Support::Unverified
    );
}

#[test]
fn platform_and_parameter_version_checks_are_independent() {
    let proxy = node(Kind::Vless, json!({"transport":{"grpc":{}},"tls":{"enabled":true}}));
    assert_eq!(proxy.compatibility(Surge).outcome, Outcome::Conditional);
    assert_eq!(proxy.compatibility(mac(Version(6, 11, 9))).outcome, Outcome::Unsupported);
    let target = mac(Version(6, 12, 0));
    assert_eq!(proxy.compatibility(target).outcome, Outcome::Supported);
    let ios = ExportTarget {
        platform: Some(Platform::Ios),
        version: Some(Version(6, 0, 0)),
        ..target
    };
    assert_eq!(proxy.compatibility(ios).outcome, Outcome::Supported);
    let proxy = node(
        Kind::Vless,
        json!({"reality":{"public_key":"mock","mldsa65_verify":"private-value"},"tls":{"sni":"example.com"}}),
    );
    let result = proxy.compatibility(target);
    assert!(result.diagnostics.contains(&Diagnostic::VersionTooOld {
        field: "reality-mldsa65-verify",
        minimum: Version(6, 13, 0)
    }));
    assert!(!serde_json::to_string(&result).unwrap().contains("private-value"));
}

#[test]
fn snell_capabilities_depend_on_the_client_and_protocol_version() {
    let proxy = node(Kind::Snell, json!({"version":4,"psk":"example","obfs":{"mode":"tls"}}));
    assert_eq!(proxy.compatibility(Surge).outcome, Outcome::Unsupported);
    assert_eq!(proxy.compatibility(Mihomo).outcome, Outcome::Supported);
    assert_eq!(proxy.compatibility(Shadowrocket).outcome, Outcome::Unverified);
    let proxy = node(Kind::Snell, json!({"version":6,"psk":"example","obfs":{"mode":"tls"}}));
    assert_eq!(proxy.compatibility(Mihomo).outcome, Outcome::Unsupported);
    let proxy = node(Kind::Snell, json!({"version":6,"psk":"example"}));
    assert_eq!(proxy.compatibility(mac(Version(6, 6, 0))).outcome, Outcome::Unsupported);
    let proxy = node(Kind::Snell, json!({"version":2,"psk":"example","outbound":{"udp":true}}));
    assert_eq!(proxy.compatibility(Surge).outcome, Outcome::Unsupported);
}

#[test]
fn unverified_fields_are_not_dropped_or_reported_as_supported() {
    let mut proxy = node(Kind::SS, json!({"cipher":"2022-blake3-chacha20-poly1305","password":"not-logged"}));
    assert_eq!(proxy.compatibility(Surge).outcome, Outcome::Unsupported);
    assert_eq!(proxy.compatibility(Mihomo).outcome, Outcome::Supported);
    let ProxyProtocol::SS(ss) = &mut proxy.protocol else {
        unreachable!()
    };
    ss.extra.insert("new-option".into(), json!("not-logged"));
    let original = proxy.clone();
    let result = proxy.compatibility(Mihomo);
    assert_eq!(result.outcome, Outcome::Unverified);
    assert_eq!(proxy, original);
    assert!(!serde_json::to_string(&result).unwrap().contains("not-logged"));
}

#[test]
fn tuic_v5_auth_and_anytls_reality_have_explicit_constraints() {
    let v5 = json!({"uuid":uuid::Uuid::from_u128(2),"password":"mock"});
    let proxy = node(Kind::TuicV5, v5.clone());
    assert_eq!(proxy.compatibility(Mihomo).outcome, Outcome::Supported);
    assert_eq!(proxy.compatibility(Surge).outcome, Outcome::Supported);
    for (kind, fields) in [
        (Kind::Tuic, json!({"token":null})),
        (Kind::Tuic, v5.clone()),
        (Kind::TuicV5, json!({})),
        (Kind::TuicV5, json!({"token":"mock","uuid":v5["uuid"],"password":"mock"})),
        (Kind::AnyTls, json!({"password":"mock","reality":{"public_key":"mock"}})),
    ] {
        assert!(from_value::<Proxy>(protocol(kind, fields)).is_err());
    }
}

#[test]
fn shadowrocket_subscription_is_independent_from_protocol_and_its_parameters() {
    let cap = Shadowrocket.capability(Kind::Vless).unwrap();
    assert_eq!(cap.delivery.profile, NodeRepresentation::ExternalSubscription);
    assert_eq!(cap.delivery.proxy_list, NodeRepresentation::ShareUri);
    let proxy = node(Kind::Vless, json!({"reality":{"public_key":"mock"}}));
    let result = proxy.compatibility(Shadowrocket);
    assert!(result.diagnostics.contains(&Diagnostic::RequiresSubscription));
    assert_eq!(result.outcome, Outcome::Unverified);
    let target = ExportTarget {
        version: Some(Version(2, 2, 29)),
        ..Shadowrocket.into()
    };
    assert_eq!(proxy.compatibility(target).outcome, Outcome::Unsupported);
}

#[test]
fn unlisted_platform_and_historical_version_are_not_guessed() {
    let proxy = node(Kind::Http, json!({}));
    assert_eq!(proxy.compatibility(Mihomo).outcome, Outcome::Supported);
    let linux = ExportTarget {
        platform: Some(Platform::Linux),
        ..Surge.into()
    };
    assert!(proxy.compatibility(linux).diagnostics.contains(&Diagnostic::PlatformUnverified));
    assert!(
        proxy
            .compatibility(mac(Version(1, 0, 0)))
            .diagnostics
            .contains(&Diagnostic::VersionUnverified)
    );
}

#[test]
fn surge_key_store_and_interactive_login_are_explicit_dependencies() {
    let wg = node(Kind::WireGuard, json!({"private_key":{"keystore":"key1"}}));
    let mut target = mac(Version(6, 12, 0));
    assert!(wg.compatibility(target).diagnostics.contains(&Diagnostic::VersionTooOld {
        field: "private-key-keystore-name",
        minimum: Version(6, 13, 0)
    }));
    target.version = Some(Version(6, 13, 0));
    target.view = DeliveryView::ProxySet;
    assert!(wg.compatibility(target).diagnostics.contains(&Diagnostic::RequiresHostSection {
        section: SectionKind::Keystore
    }));
    let interactive = node(Kind::Tailscale, json!({"auth":"interactive"}));
    assert!(interactive.compatibility(Surge).diagnostics.contains(&Diagnostic::RequiresLogin));
    let invalid = protocol(Kind::Tailscale, json!({"auth":"interactive","auth_key":"mock"}));
    assert!(from_value::<Proxy>(invalid).is_err());
    let ssh = node(Kind::SSH, json!({"auth":{"keystore":"key1"},"username":"demo"}));
    assert!(ssh.compatibility(Surge).diagnostics.contains(&Diagnostic::RequiresSection {
        section: SectionKind::Keystore
    }));
    let ssh = node(Kind::SSH, json!({"auth":{"password":"example"},"username":"demo"}));
    assert_eq!(ssh.compatibility(Surge).outcome, Outcome::Supported);
}

#[test]
fn masque_and_hysteria_restrictions_are_not_applied_to_other_clients() {
    let proxy = node(
        Kind::Masque,
        json!({"network":"h3-l4proxy","auth":{"key_pair":{"private_key":"mock","public_key":"mock"}},"outbound":{"udp":true}}),
    );
    assert!(
        proxy
            .compatibility(Mihomo)
            .diagnostics
            .contains(&Diagnostic::Incompatible { field: "masque.udp" })
    );
    let old = ExportTarget {
        version: Some(Version(2, 2, 89)),
        ..Shadowrocket.into()
    };
    assert!(proxy.compatibility(old).diagnostics.contains(&Diagnostic::VersionTooOld {
        field: "protocol",
        minimum: Version(2, 2, 90)
    }));
    let invalid = protocol(
        Kind::Hysteria2,
        json!({"password":"mock","obfs":{"gecko":{"password":"mock"},"salamander":"mock"}}),
    );
    assert!(from_value::<Proxy>(invalid).is_err());
    let hy2 = node(Kind::Hysteria2, json!({"password":"mock","obfs":{"gecko":{"password":"mock"}}}));
    assert_eq!(hy2.compatibility(mac(Version(6, 6, 0))).outcome, Outcome::Unsupported);
}

#[test]
fn test_url_and_relay_constraints_depend_on_protocol() {
    let mut wg = node(Kind::WireGuard, json!({}));
    wg.probe = Some(from_value(json!({"url":"https://probe.example"})).unwrap());
    assert_eq!(wg.compatibility(Surge).outcome, Outcome::Unsupported);
    let mut http = node(Kind::Http, json!({}));
    http.probe = wg.probe;
    assert_eq!(http.compatibility(Mihomo).outcome, Outcome::Unverified);
    assert!(
        http.compatibility(mac(Version(6, 9, 0)))
            .diagnostics
            .contains(&Diagnostic::VersionTooOld {
                field: "test_url",
                minimum: Version(6, 10, 0)
            })
    );
    let mut hy2 = node(Kind::Hysteria2, json!({"port_hopping":{"ports":"9001-9005"},"password":"example"}));

    hy2.relay = Some(convertor_model::profile::ProxyRelay::Named("entry".into()));
    assert!(
        hy2.compatibility(Surge)
            .diagnostics
            .contains(&Diagnostic::Incompatible { field: "relay" })
    );
}

#[test]
fn a_shared_snell_config_distinguishes_simple_obfs_and_shadow_tls() {
    let shadow = node(
        Kind::Snell,
        json!({"version":4,"psk":"mock","shadow_tls":{"version":3,"password":"mock","sni":"example.com"}}),
    );
    // 协议本身没有登记首发版本。Shadow TLS v3 的版本条件已满足，不能误判为 simple-obfs。
    assert_eq!(
        shadow.compatibility(mac(Version(6, 12, 0))).diagnostics,
        [Diagnostic::VersionUnverified]
    );
    assert_eq!(shadow.compatibility(mac(Version(5, 0, 2))).outcome, Outcome::Unsupported);
    assert_eq!(shadow.compatibility(Mihomo).outcome, Outcome::Supported);
    let missing_sni = node(
        Kind::Snell,
        json!({"version":4,"psk":"mock","shadow_tls":{"version":3,"password":"mock"}}),
    );
    assert!(
        missing_sni
            .compatibility(Surge)
            .diagnostics
            .contains(&Diagnostic::MissingParameter { field: "shadow-tls-sni" })
    );
    let id = node(Kind::Snell, json!({"version":6,"psk":"mock","user_key":"user-specific-value"}));
    assert_eq!(id.compatibility(Mihomo).outcome, Outcome::Supported);
    let result = id.compatibility(mac(Version(6, 12, 0)));
    assert_eq!(result.outcome, Outcome::Unverified);
    assert!(result.diagnostics.contains(&Diagnostic::Unverified { field: "user_key" }));
    assert!(!serde_json::to_string(&result).unwrap().contains("user-specific-value"));
}

#[test]
fn selecting_a_client_never_removes_other_clients_fields() {
    let example = node(Kind::Tuic, json!({"token":"example","heartbeat_interval_ms":5000}));
    let original = to_value(&example).unwrap();
    assert_eq!(example.compatibility(Mihomo).outcome, Outcome::Supported);
    assert_eq!(example.compatibility(Surge).outcome, Outcome::Unverified);
    assert_eq!(example.compatibility(Shadowrocket).outcome, Outcome::Unverified);
    assert_eq!(to_value(example).unwrap(), original);
    let hy2 = node(
        Kind::Hysteria2,
        json!({"password":"example","port_hopping":{"ports":"9300-9400","interval_secs":{"min":15,"max":30}}}),
    );
    assert_eq!(hy2.compatibility(Mihomo).outcome, Outcome::Supported);
    assert_eq!(hy2.compatibility(Surge).outcome, Outcome::Unverified);
}

#[test]
fn wireguard_models_peers_without_a_shared_remote_address() {
    let node: Proxy = from_value(json!({"name":"w","protocol":{
        "kind":"wireguard","ip":"10.0.0.1","private_key":{"inline":"demo"},
        "listen_port":51820,"peers":[{"public_key":"demo","allowed_ips":["10.0.0.2/32"]}]
    }}))
    .unwrap();
    assert_eq!(
        node.compatibility(mac(Version(6, 12, 0))).diagnostics,
        [
            Diagnostic::VersionUnverified,
            Diagnostic::RequiresSection {
                section: SectionKind::WireGuard
            }
        ]
    );
    assert!(
        node.compatibility(Mihomo)
            .diagnostics
            .contains(&Diagnostic::MissingParameter { field: "endpoint" })
    );
    let output = to_value(node).unwrap();
    assert!(output["protocol"].get("endpoint").is_none());
}

#[test]
fn documented_parameter_tables_match_the_client_catalogs() {
    // 对照表只保存原生字段名与模型路径的对应关系，能力事实仍来自客户端清单。
    let doc = include_str!("../../../docs/proxy-parameters.md");
    for (client, column) in [(Surge, 2), (Mihomo, 3)] {
        for entry in client.capabilities() {
            let kind = to_value(entry.kind()).unwrap();
            let key = kind.as_str().unwrap();
            let section = doc.split_once(&format!("### {key}\n")).unwrap().1.split("\n### ").next().unwrap();
            assert!(section.contains(entry.source), "{client:?}/{key}");
            let listed = section
                .lines()
                .filter(|line| line.starts_with("| `"))
                .flat_map(|row| row.split('|').nth(column).unwrap().trim().split('、'))
                .filter(|key| !key.is_empty())
                .collect::<BTreeSet<_>>();
            assert_eq!(listed, entry.parameters.iter().copied().collect(), "{client:?}/{key}");
        }
    }
}

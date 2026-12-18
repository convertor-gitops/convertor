use convertor_model::plan::Plan;
use convertor_model::profile::{
    ClientType, GroupOptions, HealthCheck, InlinePolicy, Profile, ProviderSource, Proxy, ProxyProtocol, ProxyProtocolKind as Kind,
    ProxyRelay, SectionEntry,
};
use serde_json::{Value, from_value, json, to_value};
use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use uuid::Uuid;

fn node() -> Value {
    json!({"name":"出口","protocol":{"kind":"vless","endpoint":{"server":"192.0.2.3","port":443},"uuid":Uuid::from_u128(1)}})
}

#[test]
fn protocol_keywords_are_closed_and_use_the_declared_spelling() {
    for (name, protocol) in [
        ("ss", Kind::SS),
        ("snell", Kind::Snell),
        ("h2-connect", Kind::H2Connect),
        ("socks5-tls", Kind::Socks5Tls),
        ("tuic-v5", Kind::TuicV5),
        ("hysteria2", Kind::Hysteria2),
        ("anytls", Kind::AnyTls),
        ("wireguard", Kind::WireGuard),
    ] {
        assert_eq!(from_value::<Kind>(json!(name)).unwrap(), protocol);
        assert_eq!(to_value(protocol).unwrap(), name);
    }
    let mut invalid = node();
    invalid["protocol"]["kind"] = json!("unknown-protocol");
    assert!(from_value::<Proxy>(invalid).is_err());
}

#[test]
fn server_accepts_hosts_without_resolving_or_rewriting_domains() {
    let ipv4: Proxy = from_value(node()).unwrap();
    let ProxyProtocol::Vless(v) = ipv4.protocol else { panic!() };
    assert_eq!(v.endpoint.server.as_host(), &url::Host::<String>::Ipv4(Ipv4Addr::new(192, 0, 2, 3)));
    let mut value = node();
    value["protocol"]["endpoint"]["server"] = json!("2001:db8::12");
    let ipv6: Proxy = from_value(value.clone()).unwrap();
    assert_eq!(to_value(ipv6).unwrap()["protocol"]["endpoint"]["server"], "2001:db8::12");
    for host in ["example.com", "HK.Example.Com.", "localhost", "例子.测试"] {
        value["protocol"]["endpoint"]["server"] = json!(host);
        let proxy: Proxy = from_value(value.clone()).unwrap();
        assert_eq!(to_value(proxy).unwrap()["protocol"]["endpoint"]["server"], host);
    }
    for invalid in [
        "user@host",
        "https://example.com",
        "example.com:443",
        "bad..example",
        "example.com/a",
        "127.1",
        "a b",
        "192.0.2.999",
        "[2001:db8::1]:443",
        "",
    ] {
        value["protocol"]["endpoint"]["server"] = json!(invalid);
        assert!(from_value::<Proxy>(value.clone()).is_err(), "{invalid}");
    }
}

#[test]
fn node_group_and_provider_probe_settings_keep_their_own_scope() {
    let mut value = node();
    value["probe"] = json!({"url":"https://node.example/probe"});
    let proxy: Proxy = from_value(value).unwrap();
    let group: GroupOptions = from_value(json!({"url":"https://group.example/probe"})).unwrap();
    let provider: HealthCheck = from_value(json!({"url":"https://provider.example/probe"})).unwrap();
    assert_eq!(to_value(proxy).unwrap()["probe"]["url"], "https://node.example/probe");
    assert_eq!(to_value(group).unwrap()["url"], "https://group.example/probe");
    assert_eq!(to_value(provider).unwrap()["url"], "https://provider.example/probe");
    assert!(from_value::<GroupOptions>(json!({"test_url":"https://node.example/probe"})).is_err());
    assert!(from_value::<HealthCheck>(json!({"url":"file:///tmp/test"})).is_err());
}

#[test]
fn relay_probe_and_protocol_extensions_survive_all_node_locations() {
    let value = json!({
        "name":"出口","relay":{"named":"入口组"},
        "probe":{"url":"https://probe.example/ok?k=a%2Fb","timeout_secs":4},
        "protocol":{
            "kind":"vless","endpoint":{"server":"2001:db8::3","port":443},
            "uuid":"990af601-bcc4-4074-b9d3-233cdf5a8922",
            "tls":{"enabled":true,"sni":"node.example","alpn":["h2","http/1.1"]},
            "outbound":{"udp":false},
            "transport":{"ws":{"path":"/websocket","headers":{"Host":["ws.example"]}}},
            "extra":{"unmapped":{"options":[1,2]}}
        }
    });
    let plan: Plan = from_value(json!({"custom_proxies":[value]})).unwrap();
    let proxy = &plan.custom_proxies[0];
    assert_eq!(proxy.protocol.kind(), Kind::Vless);
    assert_eq!(proxy.relay, Some(ProxyRelay::Named("入口组".into())));
    let probe = proxy.probe.as_ref().unwrap();
    assert_eq!(probe.url.as_ref().unwrap().as_str(), "https://probe.example/ok?k=a%2Fb");
    assert_eq!(probe.timeout_secs.unwrap().get(), 4);
    assert_eq!(proxy.protocol.outbound().unwrap().udp, Some(false));
    assert_eq!(proxy.protocol.extra()["unmapped"]["options"], json!([1, 2]));
    assert_eq!(to_value(proxy).unwrap(), value);
    let inline: ProviderSource<InlinePolicy<Proxy>> = from_value(json!({"type":"inline","payload":[value]})).unwrap();
    assert_eq!(inline.inline_payload().unwrap(), &[InlinePolicy::Definition(proxy.clone())]);
    let mut profile = Profile::default();
    profile.proxies.push(SectionEntry::Item(proxy.clone()));
    assert_eq!(from_value::<Profile>(to_value(&profile).unwrap()).unwrap(), profile);
    assert_eq!(from_value::<Plan>(to_value(&plan).unwrap()).unwrap(), plan);
}

#[test]
fn relay_uuid_is_distinct_from_authentication_and_invalid_fields_fail() {
    let id = Uuid::from_u128(42);
    let mut value = node();
    value["relay"] = json!({"uuid":id});
    let proxy: Proxy = from_value(value).unwrap();
    assert_eq!(proxy.relay, Some(ProxyRelay::Uuid(id)));
    assert!(matches!(proxy.protocol, ProxyProtocol::Vless(v) if v.uuid==Uuid::from_u128(1)));
    for (key, invalid) in [
        ("relay", json!({"uuid":"not-a-uuid"})),
        ("probe", json!({"url":"file:///tmp/test"})),
        ("probe", json!({"url":"https://example.com/\n[Rule]"})),
        ("probe", json!({"timeout_secs":0})),
        ("server", json!("192.0.2.1")),
        ("uuid", json!(id)),
    ] {
        let mut value = node();
        value[key] = invalid;
        assert!(from_value::<Proxy>(value).is_err(), "{key}");
    }
}

#[test]
fn every_declared_protocol_has_a_typed_example_and_round_trips() {
    let examples = include_str!("../../../docs/proxy-examples.json");
    let nodes: Vec<Proxy> = serde_json::from_str(examples).unwrap();
    assert_eq!(to_value(&nodes).unwrap(), serde_json::from_str::<Value>(examples).unwrap());
    let mut seen = BTreeSet::new();
    for node in nodes {
        let kind = node.protocol.kind();
        assert!(seen.insert(kind));
        let json = to_value(&node).unwrap();
        assert_eq!(json["protocol"]["kind"], to_value(kind).unwrap());
        assert_eq!(from_value::<Proxy>(json).unwrap(), node);
        for client in ClientType::ALL {
            let report = node.compatibility(client);
            assert_eq!(
                report
                    .diagnostics
                    .contains(&convertor_model::client::Diagnostic::ProtocolUnverified),
                !client.supports(kind),
                "{client:?} {kind:?}"
            );
        }
    }
    let declared = ClientType::ALL.into_iter().flat_map(|c| c.supported_protocols()).collect();
    assert_eq!(seen, declared);
}

#[test]
fn overlapping_native_names_have_one_canonical_model_spelling() {
    let value = json!({"kind":"trusttunnel", "endpoint":{"server":"192.0.2.2","port":443}, "username":"user", "password":"mock"});
    let protocol: ProxyProtocol = from_value(value).unwrap();
    assert_eq!(protocol.kind(), Kind::TrustTunnel);
    assert_eq!(to_value(protocol).unwrap()["kind"], "trust-tunnel");
    let old = json!({"name":"A","server":"192.0.2.2","port":443,"protocol":"socks5"});
    assert!(from_value::<Proxy>(old).is_err());
}

#[test]
fn endpoint_and_auth_are_protocol_specific() {
    let ep = json!({"server":"192.0.2.1","port":443});
    let peer = json!({"endpoint":ep,"public_key":"mock","allowed_ips":["0.0.0.0/0"]});
    for protocol in [
        json!({"kind":"vless","endpoint":ep}),
        json!({"kind":"tuic","endpoint":ep,"token":123}),
        json!({"kind":"tuic","endpoint":ep,"extra":{"token":"mock"}}),
        json!({"kind":"tuic-v5","endpoint":ep,"token":"test"}),
        json!({"kind":"snell","endpoint":ep,"psk":"test","cipher":"none"}),
        json!({"kind":"tailscale","auth":"interactive","endpoint":ep}),
        json!({"kind":"tailscale","auth":{"auth_key":"mock","interactive":true}}),
        json!({"kind":"wireguard","private_key":{"inline":"mock","keystore":"key"},"peers":[peer]}),
        json!({"kind":"wireguard","private_key":{"inline":"mock"},"peers":[peer],"endpoint":ep}),
    ] {
        assert!(from_value::<ProxyProtocol>(protocol.clone()).is_err(), "{protocol}");
    }
}

use convertor_model::client_profile::{ClientProfile, MihomoProfile};
use convertor_model::profile::{
    Entry, InlinePolicy, NativeBuiltinPolicy, PolicyRef, ProviderSource, ProxyProtocol, RuleCondition, RuleOption, RuleProvider,
};

const MOCK: &str = include_str!("../../convertor/test-assets/clash/mock_profile.yaml");
const CONVERSION: &str = include_str!("../../convertor/test-assets/clash/conversion_profile.yaml");

#[test]
fn comments_empty_collections_and_host_extensions_are_not_regenerated() {
    for input in [
        "",
        "# hello\n",
        "\u{feff}\n# abc\r\n  \r\n",
        "{}\r\n",
        "mixed-port: 0\nproxies: []\nproxy-groups: []\nrules: []\n",
        "port: 7890\nproxies:\nproxy-groups:\n# end\nrules:\n",
        "foo: null\nempty: # note\nname: 'a''b'\nlast: |\n  hello\n",
        "dns: &dns {enable: true, server: [\"1.1.1.1\", \"::1\"]}\nother: *dns\n",
        "proxy-groups:\n  - name: G\n    type: select\n    use: []\n    proxies: []  # empty\nrules: [\"MATCH,DIRECT\"]\n",
        "proxy-providers: {}\nrule-providers: {}\nrules: ['DOMAIN,example.org,DIRECT', 'MATCH,PASS'] # hi",
        "future: >-\n  folded\n  text\nunknown: {a: null,b: []}\n",
        "---\nmixed-port: 1080\n...\n",
    ] {
        roundtrip(input);
    }
}

#[test]
fn disabled_or_absent_inbound_does_not_appear_as_a_live_default_port() {
    for text in ["mode: rule\n", "mixed-port: 0\n", "mixed-port: '0'\n", "mixed-port:  # off\n"] {
        let mut p = roundtrip(text);
        assert!(p.general.is_none());
        p.general = MihomoProfile::default().general;
        let encoded = p.encode().unwrap();
        assert_eq!(encoded.matches("mixed-port:").count(), 1);
        assert_eq!(roundtrip(&encoded).general, p.general);
    }
}

#[test]
fn edits_can_grow_and_shrink_sequences_and_create_new_documents() {
    let doc = roundtrip(MOCK);
    let mut built = MihomoProfile::default();
    built.apply_profile(doc.to_profile()).unwrap();
    let content = built.encode().unwrap();
    assert_eq!(roundtrip(&content).to_profile(), doc.to_profile());
    for source in [
        "proxies: []\nproxy-groups: []\nrules: []\n",
        "proxies: # nodes\nproxy-providers:\nproxy-groups:\nrule-providers:\nrules:\n",
        "mode: rule\n",
        "rules:\n- MATCH,DIRECT\n",
        "rules:\n  - MATCH,DIRECT",
    ] {
        let mut changed = roundtrip(source);
        changed.apply_profile(doc.to_profile()).unwrap();
        let encoded = changed.encode().unwrap();
        MihomoProfile::decode(&encoded).unwrap_or_else(|e| panic!("growing {source:?} failed: {e}"));
        let mut restored = roundtrip(&encoded);
        assert_eq!(restored.to_profile(), changed.to_profile());
        restored.rules.clear();
        restored.proxies.clear();
        let shrunk = restored.encode().unwrap();
        MihomoProfile::decode(&shrunk).unwrap_or_else(|e| panic!("shrinking {source:?} failed: {e}"));
        let decoded = roundtrip(&shrunk);
        assert!(decoded.proxies.is_empty() && decoded.rules.is_empty());
    }
}

#[test]
fn names_with_numbers_utf8_and_escapes_are_typed_and_mutable() {
    let input = "proxies:\n  - {name: '日本', type: trojan, server: JP.example, port: '443', password: 'demo', udp: false}\n  - {name: '测试', type: vmess, server: example.org, port: 8443, uuid: aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa, alterId: 0, network: ws, ws-opts: {path: '/ws', headers: {Host: 'server.example'}}}\nrules:\n  - MATCH,REJECT\n";
    let mut doc = roundtrip(input);
    doc.proxies[0].name = "O'Brien".into();
    let actual = doc.encode().unwrap();
    equal(&input.replace("日本", "O''Brien"), &actual);
    assert_eq!(roundtrip(&actual).proxies, doc.proxies);
}

#[test]
fn invalid_input_reports_errors_without_disclosing_the_input() {
    for input in [
        "mixed-port: 7890\nmixed-port: 1080\n",
        "rules: [broken",
        "proxies: [ {type: trojan, password: secret} ]",
        "rules:\n- DOMAIN,secret",
    ] {
        let err = MihomoProfile::decode(input).unwrap_err();
        assert!(!format!("{err:?}").contains("secret"));
    }
}

#[test]
fn unknown_providers_and_payload_rows_remain_between_typed_entries() {
    let input = r#"proxy-providers:
  A:
    type: inline
    payload:
      - {name: local, type: socks5, server: localhost, port: 1080}
      - {name: exotic, type: x-plugin, opts: {mode: 1}}   # keep
  Future: {type: x-cloud, configuration: ['future']}
  B: {type: file, path: ./b.yaml}
rule-providers:
  C:
    type: http
    url: https://example.org/a
    behavior: classical
    payload: ['DOMAIN,a.test', 'DST-PORT,8080', 'DOMAIN,b.test']
  experimental: {type: inline, behavior: x-rules, payload: ['keep']}
"#;
    let mut doc = roundtrip(input);
    assert_eq!(doc.proxy_providers.len(), 2);
    assert_eq!(doc.rule_providers.len(), 1);
    let layout = doc.layout.as_ref().unwrap();
    assert_eq!(layout.unmodeled("proxy-providers")[0].0, 1);
    assert_eq!(layout.unmodeled("rule-providers")[0].0, 1);
    assert_eq!(layout.unmodeled_payload("proxy-providers", "A")[0].0, 1);
    assert_eq!(layout.unmodeled_payload("rule-providers", "C")[0].0, 1);
    let mut profile = doc.to_profile();
    let ProviderSource::Inline { payload } = &mut profile.proxy_providers[0].sources[0] else {
        panic!()
    };
    let InlinePolicy::Definition(proxy) = &mut payload[0] else {
        panic!()
    };
    proxy.name = "new-local".into();
    let RuleProvider::Classical(r) = &profile.rule_providers[0] else {
        panic!()
    };
    assert_eq!(r.sources[0].fallback().unwrap().len(), 2);
    doc.apply_profile(profile).unwrap();
    equal(&input.replace("name: local", "name: new-local"), &doc.encode().unwrap());
    doc.proxy_providers.reverse();
    let updated = roundtrip(&doc.encode().unwrap());
    assert_eq!(updated.to_profile(), doc.to_profile());
    assert_eq!(updated.layout.unwrap().unmodeled("proxy-providers").len(), 1);
}

#[test]
fn classical_payload_comments_do_not_become_yaml_rules() {
    let input = "rule-providers:\n  A: {type: inline, behavior: classical, payload: ['DOMAIN,a.test']}\n  B: {type: file, path: b.yaml, behavior: classical, payload: ['DOMAIN,b.test']}\n";
    let mut doc = roundtrip(input);
    let mut fat = doc.to_profile();
    for p in &mut fat.rule_providers {
        let RuleProvider::Classical(rules) = p else { panic!() };
        let (ProviderSource::Inline { payload }
        | ProviderSource::File {
            payload: Some(payload), ..
        }) = &mut rules.sources[0]
        else {
            panic!()
        };
        payload.insert(0, Entry::Comment("# heading".into()));
        payload.push(Entry::Comment(String::new()));
    }
    doc.apply_profile(fat).unwrap();
    equal(input, &doc.encode().unwrap());
}

#[test]
fn new_rules_protect_commas_and_comments() {
    let mut doc = MihomoProfile {
        rules: roundtrip("rules: ['MATCH,DIRECT']").rules,
        ..Default::default()
    };
    doc.rules[0].target = PolicyRef::Named("香港,01".into());
    doc.rules[0].comment = Some("# tail".into());
    assert_eq!(roundtrip(&doc.encode().unwrap()).rules, doc.rules);
}

#[test]
fn compact_wireguard_and_omitted_rule_behavior_keep_the_input_form() {
    roundtrip(
        "proxies:\n  - name: WG\n    type: wireguard\n    server: wg.example\n    port: 51820\n    private-key: example-private\n    public-key: example-public\n    ip: 10.0.0.1\nrule-providers:\n  video:\n    type: file\n    path: ./video.yaml\n",
    );
}

#[test]
fn anchored_defaults_are_preserved_with_local_overrides() {
    let input = "base: &defaults {type: trojan, server: host.example, port: 443, password: demo}\nproxies:\n  - <<: *defaults\n    name: A\n  - <<: *defaults\n    name: B\n    port: 8443\nrules:\n  - MATCH,A\n";
    let mut p = roundtrip(input);
    assert_eq!(p.proxies.len(), 2);
    let ProxyProtocol::Trojan(t) = &mut p.proxies[1].protocol else {
        panic!()
    };
    t.endpoint.port = 1234;
    let actual = p.encode().unwrap();
    equal(&input.replace("8443", "1234"), &actual);
    assert_eq!(roundtrip(&actual).to_profile(), p.to_profile());
}

#[test]
fn ordinary_strings_are_not_cached_and_edits_do_not_reformat_the_rule() {
    let source = "proxies:\n  - name: edge\n    type: trojan\n    server: node.example\n    port: 443\n    password: unique-pass\nrules:\n  - DOMAIN,video.example,edge # note\n  - MATCH,DIRECT\n";
    let mut p = roundtrip(source);
    let layout = serde_json::to_string(&p.layout).unwrap();
    for needle in ["unique-pass", "video.example", "node.example"] {
        assert!(!layout.contains(needle));
    }
    p.rules[0].target = PolicyRef::Named("新组".into());
    equal(&source.replace("video.example,edge", "video.example,新组"), &p.encode().unwrap());
}

#[test]
fn layout_handles_hosts_comments_and_unicode_in_both_yaml_styles() {
    for eol in ["\n", "\r\n"] {
        for tail in ["", "\n", "\r\n\r\n"] {
            for quote in ["", "'", "\""] {
                let text = [
                    "# 头",
                    "mixed-port: 7890  # keep",
                    "dns: {enable: true, hosts: ['a', '::1']}",
                    "proxies:",
                    "  - {name: '香港①', type: socks5, server: '2001:0db8::1', port: 1080}",
                    "  - {name: Other, type: x-private, unknown: [1,2]}",
                    "rules:",
                    "  # policy",
                    &format!("  - {quote}DOMAIN,example.org,香港①{quote}    # 注释"),
                    "  - MATCH,DIRECT",
                ]
                .join(eol)
                    + tail;
                let mut doc = roundtrip(&text);
                assert_eq!(doc.proxies.len(), 1);
                assert_eq!(doc.layout.as_ref().unwrap().unmodeled("proxies").len(), 1);
                doc.rules[0].target = PolicyRef::Named("日本②".into());
                let output = doc.encode().unwrap();
                equal(&text.replace("example.org,香港①", "example.org,日本②"), &output);
                assert_eq!(roundtrip(&output).rules, doc.rules);
            }
        }
    }
}

fn equal(expected: &str, actual: &str) {
    if expected != actual {
        let pos = expected
            .bytes()
            .zip(actual.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(expected.len().min(actual.len()));
        panic!(
            "first difference at byte {} (line {}), expected length {}, actual length {}",
            pos,
            expected.as_bytes()[..pos].iter().filter(|b| **b == b'\n').count() + 1,
            expected.len(),
            actual.len()
        );
    }
}
fn roundtrip(input: &str) -> MihomoProfile {
    let p = MihomoProfile::decode(input).unwrap();
    equal(input, &p.encode().unwrap());
    let json = serde_json::to_string(&ClientProfile::Mihomo(p.clone())).unwrap();
    let ClientProfile::Mihomo(restored) = serde_json::from_str(&json).unwrap() else {
        panic!()
    };
    assert_eq!(p, restored);
    equal(input, &restored.encode().unwrap());
    restored
}

#[test]
fn both_existing_mihomo_files_are_lossless_and_structured() {
    for source in [MOCK, CONVERSION] {
        let mut p = roundtrip(source);
        assert_eq!(p.proxies.len(), 39);
        assert!(p.layout.as_ref().unwrap().unmodeled("proxies").is_empty());
        assert!(p.layout.as_ref().unwrap().unmodeled("rules").is_empty());
        let ProxyProtocol::Trojan(t) = &p.proxies[0].protocol else {
            panic!()
        };
        assert_eq!(t.endpoint.port, 60010);
        assert_eq!(t.tls.as_ref().unwrap().sni.as_deref(), Some("g.alicdn.com"));
        assert_eq!(t.outbound.as_ref().unwrap().udp, Some(true));
        assert_eq!(p.proxy_groups.last().unwrap().members.len(), 39);
        assert_eq!(p.rules.last().unwrap().condition, RuleCondition::MatchAll);
        assert_eq!(p.extra["port"], 7890);
        p.apply_profile(p.to_profile()).unwrap();
        equal(source, &p.encode().unwrap());
    }
}

#[test]
fn a_literal_anonymous_provider_name_stays_a_mapping_key() {
    let input = "proxy-providers:\n  ANONYMOUS_PROVIDER: {type: inline, payload: [], name: custom}\nproxy-groups:\n  - {name: G, type: select, use: [ANONYMOUS_PROVIDER]}\nrule-providers:\n  ANONYMOUS_PROVIDER: {type: inline, behavior: domain, payload: ['+.example.org']}\nrules:\n  - RULE-SET,ANONYMOUS_PROVIDER,G\n";
    let mut doc = roundtrip(input);
    assert_eq!(doc.proxy_providers[0].name, doc.proxy_groups[0].providers[0]);
    assert_eq!(doc.proxy_providers[0].extra["name"], "custom");
    assert_eq!(doc.rule_providers[0].name(), "ANONYMOUS_PROVIDER");
    doc.apply_profile(doc.to_profile()).unwrap();
    equal(input, &doc.encode().unwrap());
}

#[test]
fn providers_are_typed_and_edited_in_place() {
    let mut p = roundtrip(MOCK);
    assert_eq!(p.proxy_providers.len(), 4);
    assert_eq!(p.rule_providers.len(), 5);
    let remote = &mut p.proxy_providers[0];
    assert_eq!(remote.name, "remote");
    assert_eq!(remote.extra["custom"]["enabled"], true);
    assert_eq!(remote.health_check.as_ref().unwrap().interval, Some(300));
    assert_eq!(remote.overrides.as_ref().unwrap().udp, Some(true));
    let ProviderSource::Http { interval, header, .. } = &mut remote.sources[0] else {
        panic!()
    };
    assert_eq!(header["User-Agent"], ["Mihomo"]);
    *interval = Some(1234);
    let ProviderSource::Inline { payload } = &p.proxy_providers[3].sources[0] else {
        panic!()
    };
    assert!(matches!(&payload[0],InlinePolicy::Definition(proxy) if proxy.name=="local-socks"));
    let RuleProvider::Classical(rules) = &p.rule_providers[2] else {
        panic!()
    };
    assert_eq!(
        rules.sources[0].inline_payload().unwrap()[1].item().unwrap().options,
        [RuleOption::NoResolve]
    );
    assert!(matches!(p.rule_providers[3], RuleProvider::Domain(_)));
    assert!(matches!(p.rule_providers[4], RuleProvider::IpCidr(_)));
    assert_eq!(p.proxy_groups[0].providers, ["remote", "local", "inline-nodes"]);
    let actual = p.encode().unwrap();
    equal(&MOCK.replacen("interval: 3600", "interval: 1234", 1), &actual);
    assert_eq!(roundtrip(&actual).to_profile(), p.to_profile());
}

#[test]
fn modifying_a_scalar_leaves_unrelated_yaml_untouched() {
    let mut p = roundtrip(MOCK);
    let mut fat = p.to_profile();
    let Entry::Item(proxy) = &mut fat.proxies[0] else { panic!() };
    let ProxyProtocol::Trojan(t) = &mut proxy.protocol else { panic!() };
    t.endpoint.port = 4444;
    let Entry::Item(group) = &mut fat.proxy_groups[0] else { panic!() };
    group.members[0] = PolicyRef::Native(NativeBuiltinPolicy::Pass);
    let Entry::Item(rule) = &mut fat.rules[0] else { panic!() };
    rule.target = PolicyRef::Named("新组".into());
    p.apply_profile(fat).unwrap();
    let expected = MOCK
        .replacen("port: 60010", "port: 4444", 1)
        .replace("proxies: [ DIRECT ]", "proxies: [ PASS ]")
        .replace("remote-rules,External", "remote-rules,新组");
    equal(&expected, &p.encode().unwrap());
    assert_eq!(roundtrip(&expected).to_profile(), p.to_profile());
}

#[test]
fn block_and_flow_yaml_keep_comments_unknown_sections_and_inline_rule_spacing() {
    let source = "\u{feff}# test\r\nmixed-port: 1080  # port\r\ndns:\n  enable: true\n  nameserver: [1.1.1.1, 'https://dns.example/dns-query']\nscript: |\n  中文\n  # hello\nproxies:\n- name: '香港'\n  type: ss\n  server: HK.example.com  # host\n  port: 443\n  cipher: aes-128-gcm\n  password: 'ab:#cd'\n  other: {abc: [1, false]}\nproxy-groups: [{name: G, type: select, proxies: [香港, DIRECT]}]\nrules:\n  - 'DOMAIN, example.com , G' # primary\n  - DST-PORT,12345,PROXY\n  - MATCH,DIRECT";
    let mut p = roundtrip(source);
    assert_eq!(p.general.as_ref().unwrap().mixed_port.get(), 1080);
    assert_eq!(p.proxies[0].protocol.extra()["other"]["abc"][1], false);
    assert_eq!(p.rules.len(), 2);
    p.rules[0].target = PolicyRef::Named("另一个组".into());
    let ProxyProtocol::SS(ss) = &mut p.proxies[0].protocol else {
        panic!()
    };
    ss.endpoint.server = "server.example".parse().unwrap();
    let expected = source.replace("HK.example.com", "server.example").replace(" , G'", " , 另一个组'");
    equal(&expected, &p.encode().unwrap());
}

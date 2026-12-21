use convertor_model::client_profile::{ClientProfile, SectionEntry, SurgeProfile};
use convertor_model::profile::{Entry, PolicyRef, ProviderSource, ProxyProtocol, RuleCondition, RuleOption};

const MOCK: &str = include_str!("../../convertor/test-assets/surge/mock_profile.conf");
const CONVERSION: &str = include_str!("../../convertor/test-assets/surge/conversion_profile.conf");

#[test]
fn mixed_ruleset_keeps_its_provider_between_rules_and_its_layout_in_surge() {
    use convertor_model::profile::RuleProvider;
    let input = "[Ruleset Streaming]\r\n# heading\r\nDOMAIN,a.example\n\t \n#!include video.dconf, https://cdn.example/rules.conf  ; include\nDOMAIN,b.example\n\n[Rule]\nRULE-SET,Streaming,DIRECT\nFINAL,REJECT";
    let mut doc = roundtrip(input);
    let mut fat = doc.to_profile();
    let wire = serde_json::to_string(&fat).unwrap();
    assert!(wire.contains("# heading") && !wire.contains("\"blank\""));
    fat = serde_json::from_str(&wire).unwrap();
    doc.apply_profile(fat.clone()).unwrap();
    assert_eq!(doc.encode().unwrap(), input);
    let RuleProvider::Classical(source) = &mut fat.rule_providers[0] else {
        panic!()
    };
    let ProviderSource::Inline { payload } = &mut source.sources[0] else {
        panic!()
    };
    let [
        Entry::Comment(heading),
        Entry::Item(_),
        Entry::Comment(space),
        Entry::Provider(p),
        Entry::Item(last),
        Entry::Comment(blank),
    ] = &mut payload[..]
    else {
        panic!()
    };
    assert_eq!(heading, "# heading");
    assert_eq!(space, "\t ");
    assert!(blank.is_empty());
    assert_eq!(p.comment.as_deref(), Some("; include"));
    assert!(matches!(p.sources[..], [ProviderSource::File { .. }, ProviderSource::Http { .. }]));
    last.condition = RuleCondition::Domain("new.example".into());
    doc.apply_profile(fat).unwrap();
    assert_eq!(doc.encode().unwrap(), input.replace("b.example", "new.example"));
}

#[test]
fn named_ruleset_layout_stays_with_its_name_when_reordered_or_removed() {
    let a = "[Ruleset A] # A\r\n# first\r\nDOMAIN,a.example\r\n";
    let b = "[Ruleset B]\n; second\nDST-PORT,23\nDOMAIN,b.example\n";
    let between = "[Host]\nlocalhost = 127.0.0.1\n";
    let mut doc = roundtrip(&format!("{a}{between}{b}"));
    let mut fat = doc.to_profile();
    fat.rule_providers.reverse();
    doc.apply_profile(fat.clone()).unwrap();
    assert_eq!(doc.encode().unwrap(), format!("{b}{between}{a}"));
    fat.rule_providers.remove(0);
    doc.apply_profile(fat.clone()).unwrap();
    let text = doc.encode().unwrap();
    assert_eq!(text, format!("{between}{a}"));
    assert_eq!(roundtrip(&text).to_profile(), fat);
}

#[test]
fn fat_profile_flows_through_the_document_without_absorbing_host_settings() {
    let mut doc = SurgeProfile::decode(MOCK).unwrap();
    let mut fat = doc.to_profile();
    assert_eq!(fat.rule_providers[0].name(), "Streaming");
    assert_eq!(fat.policy_index().direct_proxies("Local").unwrap()[0].name, "local-socks");
    if let Entry::Item(rule) = &mut fat.rules[1] {
        rule.target = PolicyRef::Named("重新分流".into());
    }
    doc.apply_profile(fat).unwrap();
    assert_eq!(
        doc.encode().unwrap(),
        MOCK.replace("manual.example,Local", "manual.example,重新分流")
    );
    let mixed = serde_json::from_str(include_str!("../../../docs/provider-example.json")).unwrap();
    let before = doc.clone();
    assert!(doc.apply_profile(mixed).is_err());
    assert_eq!(doc, before);
}

#[test]
fn standalone_generation_uses_current_structured_fields() {
    let mut fresh = SurgeProfile::new("https://example.org/sub").unwrap();
    let src = roundtrip("[Proxy]\nA=http,Example.COM,8080\n[Proxy Group]\nB=select,A\n[Rule]\nFINAL,B\n");
    fresh.apply_profile(src.to_profile()).unwrap();
    let actual = fresh.encode().unwrap();
    assert_eq!(
        actual,
        "#!MANAGED-CONFIG https://example.org/sub\n\n[General]\n[Proxy]\nA = http, Example.COM, 8080\n[Proxy Group]\nB = select, A\n[Rule]\nFINAL, B\n"
    );
    assert_eq!(roundtrip(&actual).to_profile(), src.to_profile());
}

#[test]
fn all_section_kinds_preserve_positional_providers() {
    for section in [
        "General",
        "Proxy",
        "Proxy Group",
        "Rule",
        "Ruleset Streaming",
        "Ruleset *",
        "WireGuard *",
        "Tailscale *",
        "MITM",
        "Host",
        "URL Rewrite",
        "Future",
    ] {
        let original = format!("[{section}]\r\n  #!include \"a,b.conf\", https://example.org/multi?x=1&y=2 // test\n");
        let profile = roundtrip(&original);
        assert!(
            !profile
                .layout
                .as_ref()
                .unwrap()
                .verbatim_lines()
                .any(|line| line.contains("include"))
        );
        assert!(serde_json::to_value(&profile).unwrap().to_string().contains("\"provider\""));
    }
}

#[test]
fn structured_protocol_lines_and_repeated_options() {
    let source = r#"[Proxy]
http = http, proxy.example, 8080, username=user, password=""
secure = https, 192.0.2.10, 443, sni=example.com, skip-cert-verify=false
h2 = h2-connect, example.org, 443, max-streams=32
socks = socks5, 2001:db8::a, 1080
sockstls = socks5-tls, example.org, 443, username=a, password=b
ss = ss, server.example, 1000, encrypt-method=aes-128-gcm, password="x, y", obfs=http, obfs-host=example.com
snell = snell, localhost, 1081, psk=secret, version=4
v = vmess, example.com, 443, username=aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa, ws=true, ws-path=/a
vl = vless, example.com, 443, username=bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb, tls=true
trojan = trojan, 代理.测试, 443, password="a\"b", underlying-proxy=socks, test-url=https://example.org/p, test-timeout=5
tuic = tuic, proxy.example, 443, token=secret
tuic5 = tuic-v5, proxy.example, 443, uuid=cccccccc-cccc-cccc-cccc-cccccccccccc, password=secret
hy2 = hysteria2, proxy.example, 443, password=secret, salamander-password=other
any = anytls, proxy.example, 443, password=secret, reuse=true
masque = masque, example.org, 443, username=u, password=p
trust = trust-tunnel, example.org, 443, username=u, password=p, h3=true
ssh = ssh, example.org, 22, username=u, password=p
ext = external, exec="/bin/example", args="a,b", args="--mode", local-port=9090, addresses=192.0.2.1, addresses=192.0.2.2
"#;
    let doc = roundtrip(source);
    assert_eq!(doc.proxies.iter().filter_map(SectionEntry::item).count(), 18);
    let ProxyProtocol::External(ext) = &doc.proxies.last().unwrap().item().unwrap().protocol else {
        panic!()
    };
    assert_eq!(ext.args.as_deref().unwrap(), ["a,b", "--mode"]);
}

#[test]
fn removing_and_adding_entries_never_replays_stale_values() {
    let mut doc = roundtrip("[Rule]\nDOMAIN,first.example,DIRECT\n[Future]\nx = y\n[Rule]\nFINAL,DIRECT");
    doc.rules.remove(0);
    let encoded = doc.encode().unwrap();
    assert!(!encoded.contains("first.example"));
    assert_eq!(roundtrip(&encoded).rules, doc.rules);
    doc.rules.push(SectionEntry::Comment("# extra".into()));
    let encoded = doc.encode().unwrap();
    assert_eq!(roundtrip(&encoded).rules, doc.rules);
}

fn roundtrip(expect: &str) -> SurgeProfile {
    let parsed = SurgeProfile::decode(expect).unwrap();
    let actual = parsed.encode().unwrap();
    assert_eq!(expect, actual);
    let json = serde_json::to_string(&ClientProfile::Surge(parsed.clone())).unwrap();
    let ClientProfile::Surge(restored) = serde_json::from_str(&json).unwrap() else {
        panic!()
    };
    assert_eq!(parsed, restored);
    assert_eq!(expect, restored.encode().unwrap());
    restored
}

#[test]
fn real_profiles_have_structured_nodes_and_ordered_rules() {
    for source in [MOCK, CONVERSION] {
        let doc = roundtrip(source);
        let header = doc.header.as_ref().unwrap();
        assert_eq!(header.interval, Some(259200));
        assert_eq!(header.strict, Some(true));
        assert!(doc.layout.as_ref().unwrap().verbatim_lines().all(|line| line.trim().is_empty()));
        assert_eq!(
            doc.proxies
                .iter()
                .filter_map(SectionEntry::item)
                .filter(|p| matches!(p.protocol, ProxyProtocol::Trojan(_)))
                .count(),
            39
        );
        let first = doc
            .proxies
            .iter()
            .filter_map(SectionEntry::item)
            .find(|p| matches!(p.protocol, ProxyProtocol::Trojan(_)))
            .unwrap();
        let ProxyProtocol::Trojan(t) = &first.protocol else { panic!() };
        assert!(matches!(t.endpoint.server.as_host(), url::Host::Domain(_)));
        assert_eq!(t.endpoint.port, 60010);
        assert_eq!(t.tls.as_ref().unwrap().sni.as_deref(), Some("g.alicdn.com"));
        assert_eq!(t.outbound.as_ref().unwrap().udp, Some(true));
        assert_eq!(
            doc.rules.iter().rev().find_map(SectionEntry::item).unwrap().condition,
            RuleCondition::MatchAll
        );
        assert!(doc.other_sections.iter().any(|s| s.name == "URL Rewrite"));
    }
}

#[test]
fn anonymous_includes_and_a_literal_ruleset_name_survive_the_same_document() {
    use convertor_model::profile::{ANONYMOUS_PROVIDER_NAME, RuleProvider};
    let input = "[General]\n#!include general.dconf\n[Proxy]\n#!include proxies.dconf\n[Proxy Group]\n#!include groups.dconf\n[Ruleset ANONYMOUS_PROVIDER]\n#!include streaming.dconf\n[Rule]\n#!include rules.dconf\nRULE-SET,ANONYMOUS_PROVIDER,DIRECT\nFINAL,REJECT\n";
    let mut doc = roundtrip(input);
    let fat = doc.to_profile();
    let RuleProvider::Classical(set) = &fat.rule_providers[0] else {
        panic!()
    };
    let Entry::Provider(nested) = &set.sources[0].inline_payload().unwrap()[0] else {
        panic!()
    };
    assert_eq!(nested.name, ANONYMOUS_PROVIDER_NAME);
    let wire = serde_json::to_value(&fat).unwrap();
    assert_eq!(wire["rule_providers"][0]["name"], "ANONYMOUS_PROVIDER");
    assert!(
        wire["rule_providers"][0]["sources"][0]["payload"][0]["provider"]
            .get("name")
            .is_none()
    );
    doc.apply_profile(serde_json::from_value(wire).unwrap()).unwrap();
    assert_eq!(doc.encode().unwrap(), input);
}

#[test]
fn real_providers_and_inline_rulesets_stay_in_place() {
    let doc = roundtrip(MOCK);
    let SectionEntry::Provider(p) = &doc.proxies[1] else { panic!() };
    assert!(matches!(&p.sources[..], [ProviderSource::File { .. }, ProviderSource::Http { .. }]));
    assert!(matches!(doc.proxy_groups[0], SectionEntry::Provider(_)));
    assert!(matches!(doc.rules[0], SectionEntry::Provider(_)));
    let external = doc.proxy_groups[1].item().unwrap();
    assert_eq!(external.policy_path.as_ref().unwrap().update_interval, Some(3600));
    assert_eq!(external.options.policy_regex_filter.as_deref(), Some("HK"));
    assert_eq!(doc.rule_providers[0].name, "Streaming");
    assert_eq!(doc.rule_providers[0].rules[2].item().unwrap().options, [RuleOption::NoResolve]);
}

#[test]
fn a_rule_set_has_no_target_and_can_be_reused_by_different_main_rules() {
    let source = "[Ruleset Video]\nDOMAIN,video.example\n[Rule]\nRULE-SET,Video,A\nRULE-SET,Video,B\nFINAL,DIRECT";
    let mut doc = roundtrip(source);
    assert_eq!(
        doc.rule_providers[0].rules[0].item().unwrap().condition,
        RuleCondition::Domain("video.example".into())
    );
    assert_eq!(doc.rules[0].item().unwrap().target.name(), "A");
    assert_eq!(doc.rules[1].item().unwrap().target.name(), "B");
    let SectionEntry::Item(rule) = &mut doc.rules[0] else { panic!() };
    rule.target = PolicyRef::Named("C".into());
    assert_eq!(doc.encode().unwrap(), source.replace("Video,A", "Video,C"));
}

#[test]
fn layout_keeps_trivia_without_a_shadow_copy_of_structured_credentials() {
    let doc = roundtrip(
        "#!MANAGED-CONFIG https://example.com/?token=secret-link interval=3600 strict=false\n[Proxy]\nA=trojan,host.example,443,password=secret-node\n[Rule]\nDOMAIN,video.example,A",
    );
    let layout = serde_json::to_string(&doc.layout).unwrap();
    for text in ["secret-link", "secret-node", "host.example", "video.example"] {
        assert!(!layout.contains(text));
    }
}

#[test]
fn changing_one_field_only_replaces_its_token_after_json() {
    let mut doc = roundtrip(MOCK);
    let SectionEntry::Item(socks) = &mut doc.proxies[2] else { panic!() };
    let ProxyProtocol::Socks5(s) = &mut socks.protocol else { panic!() };
    s.endpoint.server = "proxy.example".parse().unwrap();
    let SectionEntry::Item(group) = &mut doc.proxy_groups[2] else {
        panic!()
    };
    group.members[1] = PolicyRef::Named("其他,节点".into());
    let SectionEntry::Item(rule) = &mut doc.rules[1] else { panic!() };
    rule.target = PolicyRef::Named("未声明".into());
    let actual = doc.encode().unwrap();
    assert_eq!(
        actual,
        MOCK.replace("local-socks=socks5,127.0.0.1", "local-socks=socks5,proxy.example")
            .replace(
                "Local = select, local-socks, External",
                "Local = select, local-socks, \"其他,节点\""
            )
            .replace("DOMAIN,manual.example,Local", "DOMAIN,manual.example,未声明")
    );
    let edited = roundtrip(&actual);
    assert_eq!(edited.rules[1].item().unwrap().target.name(), "未声明");
}

#[test]
fn untouched_local_config_and_generic_sections_preserve_bytes() {
    let source = "\u{feff}# first\r\n[General]\r\n#!include \"a,b.conf\", b.conf ; keep\r\nx = 1 \n[User Future]\r\n  #!include https://assets.example/1, local.conf\n  arbitrary = \"untouched\"\r\n[Ruleset *]\n#!include more.conf\r\n[User Future]\nlast";
    let mut doc = roundtrip(source);
    assert!(doc.header.is_none());
    assert!(matches!(&doc.general.lines[0],SectionEntry::Provider(p) if p.sources.len()==2));
    assert_eq!(doc.other_sections.len(), 3);
    assert!(matches!(&doc.other_sections[0].lines[0],SectionEntry::Provider(p) if p.sources.len()==2));
    assert_eq!(doc.other_sections[1].name, "Ruleset *");
    doc.other_sections[2].lines[0] = SectionEntry::Item("changed".into());
    assert_eq!(doc.encode().unwrap(), source.replace("last", "changed"));
    for text in [
        "",
        "\n",
        "[General]",
        "[Rule]\nFINAL,DIRECT",
        "[Proxy]\n[Proxy]\n[Rule]\r\nFINAL,DIRECT\r\n",
    ] {
        roundtrip(text);
    }
}

#[test]
fn lexical_style_is_not_a_replacement_for_the_model() {
    let source = "[Proxy]\r\n  \"节点=1\"  =  TROJAN , [2001:0DB8::1], 00443 , tfo = TRUE, password=\"x, // y=1\", x-Foo = 17 ; note\r\n[Proxy Group]\nA = url-test,\"节点=1\",url=https://probe.example,interval=600\n[Rule]\nDOMAIN,x.example,A,no-resolve # test\nFINAL,DIRECT";
    let mut doc = roundtrip(source);
    let SectionEntry::Item(node) = &mut doc.proxies[0] else { panic!() };
    let ProxyProtocol::Trojan(t) = &mut node.protocol else { panic!() };
    assert_eq!(t.password, "x, // y=1");
    assert_eq!(t.extra["x-foo"], "17");
    t.password = "new,pass".into();
    t.endpoint.port = 80;
    assert_eq!(
        doc.encode().unwrap(),
        source.replace("00443", "80").replace("x, // y=1", "new,pass")
    );
}

#[test]
fn unsupported_syntax_does_not_disappear() {
    let doc = roundtrip("[Proxy]\nA = future, host, 123, option=true\n[Rule]\nNEW-RULE,x,y\nFINAL,still-unknown\n");
    assert_eq!(doc.layout.as_ref().unwrap().verbatim_lines().count(), 2);
    assert_eq!(doc.rules[0].item().unwrap().target.name(), "still-unknown");
}

#[test]
fn errors_do_not_expose_credentials_or_emit_injected_lines() {
    let error = SurgeProfile::decode("[Proxy]\nt=trojan,invalid:443,80,password=secret").unwrap_err();
    assert_eq!(error.line, 2);
    assert!(!format!("{error:?}").contains("secret"));
    let mut doc = roundtrip("[Rule]\nFINAL,DIRECT");
    let SectionEntry::Item(rule) = &mut doc.rules[0] else { panic!() };
    rule.target = PolicyRef::Named("A\nFINAL,REJECT".into());
    assert!(doc.encode().is_err());
}

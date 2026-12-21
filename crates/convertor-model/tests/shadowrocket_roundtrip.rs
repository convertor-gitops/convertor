use convertor_model::client_profile::{ClientProfile, ShadowrocketProfile};
use convertor_model::profile::{Entry, NativeBuiltinPolicy, PolicyRef, RuleCondition, RuleOption};
const EXAMPLE: &str = include_str!("fixtures/shadowrocket.conf");

#[test]
fn local_proxy_section_is_structured_but_not_added_to_new_remote_profiles() {
    use convertor_model::profile::ProxyProtocol;
    let input = "[Proxy]\r\n東京 = trojan,host.example,443,password=\"a, b\",peer=server.example,allowInsecure=1,udp=1   # local\r\nA=socks5,192.0.2.1,1080,user,pass\nSS=ss,ss.example,443,method=aes-128-gcm,password=p\n[Rule]\nFINAL,東京";
    let mut doc = roundtrip(input);
    assert_eq!(doc.local_proxies.len(), 3);
    let mut p = doc.to_profile();
    let Entry::Item(proxy) = &mut p.proxies[0] else { panic!() };
    let ProxyProtocol::Trojan(t) = &mut proxy.protocol else { panic!() };
    assert_eq!(t.password, "a, b");
    assert_eq!(t.tls.as_ref().unwrap().skip_cert_verify, Some(true));
    t.endpoint.port = 8443;
    let mut remote = ShadowrocketProfile::new("https://example.com/rules").unwrap();
    remote.apply_profile(p.clone()).unwrap();
    assert!(!remote.encode().unwrap().contains("[Proxy]"));
    doc.apply_profile(p).unwrap();
    assert_eq!(doc.encode().unwrap(), input.replacen("443", "8443", 1));
}

fn roundtrip(input: &str) -> ShadowrocketProfile {
    let p = ShadowrocketProfile::decode(input).unwrap();
    assert_eq!(p.encode().unwrap(), input);
    let json = serde_json::to_string(&ClientProfile::Shadowrocket(p.clone())).unwrap();
    let ClientProfile::Shadowrocket(restored) = serde_json::from_str(&json).unwrap() else {
        panic!()
    };
    assert_eq!(p, restored);
    assert_eq!(restored.encode().unwrap(), input);
    restored
}
#[test]
fn sections_and_native_policies_are_structured() {
    let mut p = roundtrip(EXAMPLE);
    assert_eq!(
        p.general.as_ref().unwrap().update_url.as_str(),
        "https://example.com/conf?id=abc#vr"
    );
    assert_eq!(p.proxy_groups.len(), 2);
    assert_eq!(p.proxy_groups[0].members[0], PolicyRef::Native(NativeBuiltinPolicy::Proxy));
    assert_eq!(p.proxy_groups[0].members[2].name(), "香港,01");
    assert_eq!(p.proxy_groups[1].options.policy_regex_filter.as_deref(), Some("香港"));
    assert_eq!(p.proxy_groups[1].options.interval, Some(300));
    assert_eq!(p.rules.len(), 4);
    assert_eq!(p.rules[1].target, PolicyRef::Native(NativeBuiltinPolicy::RejectDict));
    assert_eq!(p.rules[2].options, [RuleOption::NoResolve]);
    assert_eq!(p.rules[3].condition, RuleCondition::MatchAll);
    let mut fat = p.to_profile();
    p.apply_profile(fat.clone()).unwrap();
    assert_eq!(p.encode().unwrap(), EXAMPLE);
    assert_eq!(fat.proxy_groups[0], Entry::Comment("# 初始组".into()));
    let Entry::Item(group) = &mut fat.proxy_groups[1] else { panic!() };
    group.members[2] = PolicyRef::Named("东京,02".into());
    let Entry::Item(rule) = &mut fat.rules[0] else { panic!() };
    rule.target = PolicyRef::Named("另一个组".into());
    p.apply_profile(fat).unwrap();
    p.general.as_mut().unwrap().update_url = "https://b.example/abc?id=123".to_string().try_into().unwrap();
    let actual = p.encode().unwrap();
    assert_eq!(
        actual,
        EXAMPLE
            .replace("香港,01", "东京,02")
            .replace("video.example,媒体", "video.example,另一个组")
            .replace("https://example.com/conf?id=abc#vr", "https://b.example/abc?id=123")
    );
    assert_eq!(roundtrip(&actual).to_profile(), p.to_profile());
}

#[test]
fn local_conf_keeps_mixed_endings_unknown_sections_and_comments() {
    for marker in ["//", "#", ";"] {
        let text = format!(
            "\u{feff}# 名称\r\n[General]\n  # option\nupdate-url = \n[Rule]\r\n  DOMAIN,foo.example,PROXY\t{marker} 文本  \n\nGEOIP,CN,DIRECT\r\nUNSUPPORTED,x,y\nFINAL,DIRECT\n[Extension] {marker} 说明\r\n x = # unknown"
        );
        let mut doc = roundtrip(&text);
        assert!(doc.general.is_none());
        assert_eq!(doc.rules.len(), 3);
        doc.rules[0].target = PolicyRef::Named(format!("a\t{marker}b"));
        let encoded = doc.encode().unwrap();
        assert_eq!(encoded, text.replace("foo.example,PROXY", &format!("foo.example,\"a\t{marker}b\"")));
        assert_eq!(roundtrip(&encoded).rules, doc.rules);
    }
    for text in [
        "",
        "\n",
        "[Rule]\nFINAL,DIRECT",
        "[Host]\nfoo = bar\r\n",
        "[General]\nupdate-url=https://example.org/a,b?x=1\n",
    ] {
        roundtrip(text);
    }
}

#[test]
fn empty_update_url_is_filled_in_place_without_duplicating_the_setting() {
    let input = "[General]\r\nupdate-url =   ; keep\r\n[Rule]\r\nFINAL,DIRECT";
    let mut doc = roundtrip(input);
    doc.general = ShadowrocketProfile::new("https://example.org/update").unwrap().general;
    let output = doc.encode().unwrap();
    assert_eq!(output, input.replace("=   ;", "=https://example.org/update   ;"));
    assert_eq!(roundtrip(&output).general, doc.general);
    roundtrip("[General]\nupdate-url =\nupdate-url = https://example.org/update\n");
}

#[test]
fn new_documents_and_edited_lists_do_not_replay_the_input() {
    let mut p = ShadowrocketProfile::new("https://example.org/config").unwrap();
    p.apply_profile(roundtrip(EXAMPLE).to_profile()).unwrap();
    let text = p.encode().unwrap();
    assert!(!text.contains("[Proxy]"));
    let mut restored = roundtrip(&text);
    assert_eq!(restored.to_profile(), p.to_profile());
    let mut extra = restored.rules[0].clone();
    extra.condition = RuleCondition::Domain("new.example".into());
    restored.rules.insert(0, extra);
    restored.proxy_groups.pop();
    assert_eq!(roundtrip(&restored.encode().unwrap()).to_profile(), restored.to_profile());
}

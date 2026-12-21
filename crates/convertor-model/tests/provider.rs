use convertor_model::profile::{
    ANONYMOUS_PROVIDER_NAME, BuiltinPolicy, Entry, ExpectedStatus, InlinePolicy, PolicyRef, Profile, ProviderSource, ProxyEntry,
    ProxyGroupEntry, ResolveError, RuleCondition, RuleEntry, RuleOption, RuleProvider, RuleSetEntry,
};
use serde_json::{from_value, json, to_value};
use std::ptr;

fn example() -> Profile {
    serde_json::from_str(include_str!("../../../docs/provider-example.json")).unwrap()
}

#[test]
fn provider_example_preserves_named_and_positional_declarations() {
    let profile = example();
    assert_eq!(from_value::<Profile>(to_value(&profile).unwrap()).unwrap(), profile);
    assert_eq!(profile.proxy_providers.len(), 1);
    assert_eq!(profile.policy_providers.len(), 1);
    assert_eq!(profile.rule_providers.len(), 1);
}

#[test]
fn provider_names_default_only_when_omitted() {
    use convertor_model::client_profile::SurgeSectionProvider;
    use convertor_model::profile::{PolicyProvider, ProxyProvider, Rule, RuleSource};

    let anonymous = json!({"sources":[], "comment":"# shared"});
    let proxy: ProxyProvider = from_value(anonymous.clone()).unwrap();
    let group: PolicyProvider = from_value(anonymous.clone()).unwrap();
    let rules: RuleSource<Rule> = from_value(anonymous.clone()).unwrap();
    let section: SurgeSectionProvider = from_value(anonymous.clone()).unwrap();
    for name in [&proxy.name, &group.name, &rules.name, &section.name] {
        assert_eq!(name, ANONYMOUS_PROVIDER_NAME);
    }
    for value in [to_value(proxy), to_value(group), to_value(rules), to_value(section)] {
        assert_eq!(value.unwrap(), anonymous);
    }
    let explicit = json!({"name":"airport", "sources":[]});
    let proxy: ProxyProvider = from_value(explicit.clone()).unwrap();
    assert_eq!(to_value(proxy).unwrap(), explicit);
    assert!(from_value::<ProxyProvider>(json!({"name":null, "sources":[]})).is_err());
}

#[test]
fn only_positional_providers_default_to_anonymous_names() {
    let profile = example();
    let ProxyEntry::Provider(proxy) = &profile.proxies[1] else {
        panic!()
    };
    let ProxyGroupEntry::Provider(group) = &profile.proxy_groups[0] else {
        panic!()
    };
    let RuleEntry::Provider(rules) = &profile.rules[1] else { panic!() };
    assert_eq!(proxy.name, ANONYMOUS_PROVIDER_NAME);
    assert_eq!(group.name, ANONYMOUS_PROVIDER_NAME);
    assert_eq!(rules.name, ANONYMOUS_PROVIDER_NAME);
    assert_eq!(profile.proxy_providers[0].name, "airport-a");
    assert_eq!(profile.policy_providers[0].name, "备用组");
    assert_eq!(profile.rule_providers[0].name(), "private");

    let wire = to_value(&profile).unwrap();
    for (list, index) in [("proxies", 1), ("proxy_groups", 0), ("rules", 1)] {
        assert!(wire[list][index]["provider"].get("name").is_none());
    }
    for list in ["proxy_providers", "policy_providers", "rule_providers"] {
        let mut invalid = wire.clone();
        invalid[list][0].as_object_mut().unwrap().remove("name");
        assert!(from_value::<Profile>(invalid).is_err(), "{list}");
        let mut named = wire.clone();
        named[list][0]["name"] = json!(ANONYMOUS_PROVIDER_NAME);
        let decoded: Profile = from_value(named.clone()).unwrap();
        assert_eq!(to_value(decoded).unwrap(), named);
    }
}

#[test]
fn certificate_name_override_is_a_name_and_skip_verification_is_a_switch() {
    let wire = json!({"name-cert-verify":"edge.example", "skip-cert-verify":false});
    let options: convertor_model::profile::ProxyOverrides = from_value(wire.clone()).unwrap();
    assert_eq!(options.name_cert_verify.as_deref(), Some("edge.example"));
    assert_eq!(to_value(options).unwrap(), wire);
    assert!(from_value::<convertor_model::profile::ProxyOverrides>(json!({"name-cert-verify":true})).is_err());
}

#[test]
fn named_proxy_sources_use_native_field_names_and_keep_order_and_fallback() {
    let profile = example();
    let provider = &profile.proxy_providers[0];
    assert_eq!(provider.name, "airport-a");
    let [remote, local] = &provider.sources[..] else { panic!() };
    let ProviderSource::Http {
        url,
        path,
        interval,
        header,
        proxy,
        size_limit,
        ..
    } = remote
    else {
        panic!()
    };
    assert_eq!(url.as_str(), "https://example.com/sub");
    assert_eq!(path.as_deref(), Some("./cache/a.yaml"));
    assert_eq!(*interval, Some(3600));
    assert_eq!(*size_limit, Some(1048576));
    assert_eq!(header["X-Region"], ["HK", "JP"]);
    assert_eq!(*proxy, Some(PolicyRef::Builtin(BuiltinPolicy::Direct)));
    assert!(remote.inline_payload().is_none());
    assert_eq!(remote.fallback().unwrap(), &[InlinePolicy::Ref(PolicyRef::Named("入口".into()))]);
    assert!(local.fallback().is_none());
    assert_eq!(
        local.inline_payload().unwrap(),
        &[InlinePolicy::Ref(PolicyRef::Named("东京".into()))]
    );
    assert_eq!(
        provider.health_check.as_ref().unwrap().expected_status,
        Some(ExpectedStatus::Code(204))
    );
    assert_eq!(provider.overrides.as_ref().unwrap().udp, Some(false));
    let wire = to_value(provider).unwrap();
    assert_eq!(wire["sources"][0]["type"], "http");
    assert_eq!(wire["sources"][0]["payload"][0]["named"], "入口");
    assert_eq!(wire["sources"][1]["type"], "inline");
    assert_eq!(wire["health-check"]["expected-status"], 204);
    assert_eq!(wire["override"]["proxy-name"][0]["target"], "东京");
    assert_eq!(wire["exclude-type"], "ss|http");
    assert_eq!(to_value(&profile.proxy_groups[1]).unwrap()["item"]["use"], json!(["airport-a"]));
}

#[test]
fn positional_providers_can_borrow_inline_definitions_by_policy_reference() {
    let profile = example();
    let Entry::Provider(provider) = &profile.proxies[1] else { panic!() };
    assert!(matches!(&provider.sources[0], ProviderSource::File { path, .. } if path == "shared.dconf"));
    assert!(provider.sources[0].fallback().is_none());
    assert_eq!(provider.comment.as_deref(), Some("按原位置引入节点"));
    let inline = provider.sources[2].inline_payload().unwrap();
    let InlinePolicy::Definition(tokyo) = &inline[0] else { panic!() };
    let entry = profile.proxies[0].item().unwrap();
    let index = profile.policy_index();
    assert!(ptr::eq(inline[1].resolve(&index).unwrap().as_proxy().unwrap(), entry));
    assert!(ptr::eq(inline[0].resolve(&index).unwrap().as_proxy().unwrap(), tokyo));
    assert!(ptr::eq(
        profile
            .resolve_policy(&PolicyRef::Named("东京".into()))
            .unwrap()
            .as_proxy()
            .unwrap(),
        tokyo
    ));
    assert_eq!(index.direct_proxies("常用").unwrap(), [entry]);
    assert_eq!(index.flatten_proxies("常用").unwrap(), [tokyo, entry]);
    let fallback = profile.policy_providers[0].sources[0].fallback().unwrap();
    assert_eq!(fallback[0].resolve(&index).unwrap().as_group().unwrap().name, "地区");
}

#[test]
fn an_unselected_named_supply_and_a_fallback_do_not_define_nodes_in_the_main_section() {
    let proxy = json!({"name":"还未引入","protocol":{"kind":"socks5","endpoint":{"server":"192.0.2.1","port":1080}}});
    let profile: Profile = from_value(json!({
        "proxy_providers":[{"name":"A","sources":[{"type":"inline","payload":[proxy]}]}],
        "proxies":[{"provider":{"sources":[{"type":"file","path":"a.conf","payload":[proxy]}]}}]
    }))
    .unwrap();
    let reference = PolicyRef::Named("还未引入".into());
    assert_eq!(
        profile.policy_index().resolve_policy(&reference).unwrap_err(),
        ResolveError::Missing("还未引入".into())
    );
}

#[test]
fn rule_insertion_preserves_order_and_keeps_the_target_only_on_main_rules() {
    let p = example();
    let [
        Entry::Item(first),
        Entry::Provider(provider),
        Entry::Item(reference),
        Entry::Item(last),
    ] = &p.rules[..]
    else {
        panic!()
    };
    assert_eq!(first.condition, RuleCondition::Domain("local.example".into()));
    assert_eq!(provider.sources[1].inline_payload().unwrap()[0].target.name(), "常用");
    assert_eq!(reference.condition, RuleCondition::RuleSet("private".into()));
    assert_eq!(last.condition, RuleCondition::MatchAll);
    let RuleProvider::Classical(set) = &p.rule_providers[0] else {
        panic!()
    };
    assert_eq!(set.sources[0].fallback(), Some([].as_slice()));
    let RuleSetEntry::Item(item) = &set.sources[1].inline_payload().unwrap()[0] else {
        panic!()
    };
    assert_eq!(item.options, [RuleOption::NoResolve]);
    let mut wire = to_value(&p).unwrap();
    wire["rules"][1]["provider"]["sources"][1]["payload"][0]
        .as_object_mut()
        .unwrap()
        .remove("target");
    assert!(from_value::<Profile>(wire).is_err());
}

#[test]
fn domain_and_ipcidr_resources_keep_their_formats_and_each_sources_payload() {
    let document = json!({"rule_providers":[
        {"name":"domains","behavior":"domain","format":"text","sources":[
            {"type":"http","url":"https://example.com/list","payload":["+.backup.example"]},
            {"type":"inline","payload":["+.local.example"]}
        ]},
        {"name":"networks","behavior":"ipcidr","format":"mrs","path-in-bundle":"assets/networks.mrs",
            "sources":[{"type":"file","path":"./networks.mrs"}]}
    ]});
    let profile: Profile = from_value(document.clone()).unwrap();
    assert_eq!(to_value(&profile).unwrap()["rule_providers"], document["rule_providers"]);
    let RuleProvider::Domain(domains) = &profile.rule_providers[0] else {
        panic!()
    };
    assert_eq!(domains.sources[0].fallback().unwrap(), ["+.backup.example"]);
    assert_eq!(domains.sources[1].inline_payload().unwrap(), ["+.local.example"]);
    let RuleProvider::IpCidr(networks) = &profile.rule_providers[1] else {
        panic!()
    };
    assert_eq!(networks.path_in_bundle.as_deref(), Some("assets/networks.mrs"));
}

#[test]
fn an_inline_group_can_refer_to_itself_without_creating_a_rust_reference_cycle() {
    let profile: Profile = from_value(json!({"proxy_groups":[{"provider":{"sources":[
        {"type":"inline","payload":[{"name":"A","strategy":"select","members":[{"named":"A"}]}]}
    ]}}]}))
    .unwrap();
    let restored: Profile = from_value(to_value(profile).unwrap()).unwrap();
    assert_eq!(
        restored.policy_index().flatten_proxies("A"),
        Err(ResolveError::GroupCycle(vec!["A".into(), "A".into()]))
    );
}

#[test]
fn invalid_or_cross_section_sources_are_rejected() {
    for invalid in [
        json!({"type":"file"}),
        json!({"type":"http","url":"file:///etc/example"}),
        json!({"type":"inline"}),
        json!({"type":"inline","payload":[], "url":"https://example.com"}),
        json!({"type":"http","url":"https://example.com","fallback":[]}),
        json!({"type":"inline","payload":[{"name":"组","strategy":"select"}]}),
    ] {
        assert!(
            from_value::<Profile>(json!({"proxies":[{"provider":{"sources":[invalid]}}]})).is_err(),
            "{invalid}"
        );
    }
    assert!(from_value::<Profile>(json!({"proxy_providers":[{"sources":[]}]})).is_err());
    assert!(from_value::<Profile>(json!({"rules":[{"include":{"sources":[]}}]})).is_err());
}

#[test]
fn provider_fields_survive_serialization_and_show_up_in_debug() {
    let mut p = example();
    let provider = &mut p.proxy_providers[0];
    provider.age_secret_key = Some("test-key".into());
    let ProviderSource::Http { header, .. } = &mut provider.sources[0] else {
        panic!()
    };
    header.insert("Authorization".into(), vec!["test-token".into()]);
    let wire = to_value(&p).unwrap();
    assert_eq!(wire["proxy_providers"][0]["age-secret-key"], "test-key");
    assert_eq!(wire["proxy_providers"][0]["sources"][0]["header"]["Authorization"][0], "test-token");
    let restored: Profile = from_value(wire).unwrap();
    assert_eq!(restored, p);
    let debug = format!("{p:#?}");
    assert!(debug.contains("test-key"));
    assert!(debug.contains("test-token"));
}

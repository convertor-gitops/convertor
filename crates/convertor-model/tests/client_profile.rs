use convertor_model::client_profile::{
    ClientProfile, ClientProfileError, ClientType, MihomoProfile, SectionEntry, ShadowrocketProfile, SurgeHeader, SurgeProfile,
};
use convertor_model::profile::{Entry, PolicyRef};
use serde_json::{from_value, json, to_value};

const URL: &str = "https://example.com/config?plan=private-plan";

#[test]
fn the_same_business_entries_are_independent_of_client_layout() {
    let inputs = [
        (
            ClientType::Surge,
            "[Proxy]\n# node\nA=socks5,edge.example,1080\n\n[Proxy Group]\nG=select,A\n[Rule]\n; test\nFINAL,G\n",
        ),
        (
            ClientType::Shadowrocket,
            "[Proxy]\nA = socks5, edge.example, 1080\n[Proxy Group]\n// group\nG=select,A\n[Rule]\nFINAL,G",
        ),
        (
            ClientType::Mihomo,
            "proxies: [{name: A, type: socks5, server: edge.example, port: 1080}]\nproxy-groups: [{name: G, type: select, proxies: [A]}]\n# test\nrules: ['MATCH,G']\n",
        ),
    ];
    let expected = MihomoProfile::decode(inputs[2].1).unwrap().to_profile();
    for (client, input) in inputs {
        let mut doc = ClientProfile::decode(client, input).unwrap();
        let profile = doc.to_profile();
        let mut business = profile.clone();
        business.proxies.retain(|entry| !matches!(entry, Entry::Comment(_)));
        business.proxy_groups.retain(|entry| !matches!(entry, Entry::Comment(_)));
        business.rules.retain(|entry| !matches!(entry, Entry::Comment(_)));
        assert_eq!(business, expected);
        doc.apply_profile(profile).unwrap();
        assert_eq!(doc.encode().unwrap(), input);
    }
}

#[test]
fn ini_comments_can_be_inserted_edited_and_deleted_without_reformatting_rules() {
    for client in [ClientType::Surge, ClientType::Shadowrocket] {
        let input = "[General]\r\n# host\r\n[Rule]\r\n  ; first\n\t \r\nDOMAIN, example.org, DIRECT  // tail\nFINAL,REJECT";
        let mut doc = ClientProfile::decode(client, input).unwrap();
        let mut fat = doc.to_profile();
        assert_eq!(fat.rules[0], Entry::Comment("  ; first".into()));
        assert_eq!(fat.rules[1], Entry::Comment("\t ".into()));
        assert_eq!(fat.rules[2].item().unwrap().comment.as_deref(), Some("// tail"));
        assert_eq!(fat.rules.len(), 4);
        fat.rules[0] = Entry::Comment("# changed".into());
        fat.rules.remove(1);
        fat.rules.insert(2, Entry::Comment("说明".into()));
        doc.apply_profile(fat).unwrap();
        let expected = input
            .replace("  ; first\n\t \r\n", "# changed\n")
            .replace("FINAL,", "# 说明\r\nFINAL,");
        assert_eq!(doc.encode().unwrap(), expected);
        let mut doc = from_value::<ClientProfile>(to_value(doc).unwrap()).unwrap();
        doc.apply_profile(doc.to_profile()).unwrap();
        assert_eq!(doc.encode().unwrap(), expected);
        let mut fat = doc.to_profile();
        fat.rules.retain(|row| row.item().is_some());
        doc.apply_profile(fat).unwrap();
        assert_eq!(doc.encode().unwrap(), input.replace("  ; first\n\t \r\n", ""));
    }
}

#[test]
fn ini_comments_travel_between_clients_but_cannot_introduce_a_directive_or_rule() {
    let sr = ShadowrocketProfile::decode("[Proxy Group]\n# heading\nG=select,DIRECT\n\n[Rule]\n; rules\nFINAL,G").unwrap();
    let mut fat = sr.to_profile();
    assert_eq!(fat.proxy_groups[0], Entry::Comment("# heading".into()));
    assert_eq!(fat.proxy_groups[2], Entry::Comment(String::new()));
    fat.rules.insert(0, Entry::Comment("#!include other.conf".into()));
    fat.rules.push(Entry::Comment("FINAL,REJECT".into()));
    for client in [ClientType::Surge, ClientType::Shadowrocket] {
        let mut doc = ClientProfile::new(client, URL).unwrap();
        doc.apply_profile(fat.clone()).unwrap();
        let text = doc.encode().unwrap();
        assert!(text.contains("[Proxy Group]\n# heading\nG = select, DIRECT\n\n[Rule]"));
        assert!(text.contains("# #!include other.conf\n; rules\nFINAL, G\n# FINAL,REJECT"));
        let roundtrip = ClientProfile::decode(client, &text).unwrap().to_profile();
        assert_eq!(roundtrip.rules.iter().filter_map(Entry::item).count(), 1);
        assert!(!roundtrip.rules.iter().any(|row| matches!(row, Entry::Provider(_))));
        let mut multiline = fat.clone();
        multiline.rules.push(Entry::Comment("# title\nFINAL,DIRECT".into()));
        doc.apply_profile(multiline).unwrap();
        assert!(doc.encode().is_err());
    }
}

#[test]
fn surge_line_comments_do_not_prevent_converting_declarations_to_mihomo() {
    let source = "[Proxy]\n# note\nA=socks5,edge.example,1080  ; proxy\n\n[Proxy Group]\nG=select,A  // group\n[Rule]\nFINAL,G";
    let surge = SurgeProfile::decode(source).unwrap();
    let fat = surge.to_profile();
    assert_eq!(fat.proxies[0], Entry::Comment("# note".into()));
    assert_eq!(fat.proxies[1].item().unwrap().comment.as_deref(), Some("; proxy"));
    assert_eq!(fat.proxies[2], Entry::Comment(String::new()));
    assert_eq!(fat.proxy_groups[0].item().unwrap().comment.as_deref(), Some("// group"));
    let mut mihomo = MihomoProfile::default();
    mihomo.apply_profile(fat).unwrap();
    let output = mihomo.encode().unwrap();
    let converted = MihomoProfile::decode(&output).unwrap();
    assert_eq!(converted.proxies[0].name, "A");
    assert_eq!(converted.proxy_groups[0].members, [PolicyRef::Named("A".into())]);
    assert_eq!(converted.rules[0].target.name(), "G");
    assert_eq!(surge.encode().unwrap(), source);
}

#[test]
fn removing_a_declaration_keeps_unmodeled_rules_before_the_terminal_rule() {
    for client in ClientType::ALL {
        let (src, removed) = match client {
            ClientType::Surge | ClientType::Shadowrocket => (
                "[Rule]\nDOMAIN,remove.example,DIRECT\n# preserve\n\t\nDST-PORT,22,REJECT\nFINAL,DIRECT\n",
                "DOMAIN,remove.example,DIRECT\n",
            ),
            ClientType::Mihomo => (
                "rules:\n  - DOMAIN,remove.example,DIRECT\n  - DST-PORT,22,REJECT\n  - MATCH,DIRECT\n",
                "  - DOMAIN,remove.example,DIRECT\n",
            ),
        };
        let mut doc = ClientProfile::decode(client, src).unwrap();
        let mut profile = doc.to_profile();
        assert_eq!(profile.rules.iter().filter_map(Entry::item).count(), 2);
        profile.rules.remove(0);
        doc.apply_profile(profile).unwrap();
        assert_eq!(doc.encode().unwrap(), src.replace(removed, ""), "{client:?}");
    }
}

#[test]
fn client_errors_keep_the_codec_location_without_echoing_input() {
    for (client, input, expected) in [
        (
            ClientType::Surge,
            "#!MANAGED-CONFIG file:///private-plan",
            "Surge line 1: invalid managed URL",
        ),
        (
            ClientType::Shadowrocket,
            "[General]\nupdate-url = file:///private-plan",
            "Shadowrocket line 2: invalid update URL",
        ),
        (
            ClientType::Mihomo,
            "dns:\n  value: \"private-plan\\q\"",
            "Mihomo line 2: invalid YAML",
        ),
        (ClientType::Mihomo, "rules: ['DOMAIN,private-plan']", "missing rule target"),
    ] {
        let error = ClientProfile::decode(client, input).unwrap_err();
        let inner: &dyn std::error::Error = match (&error, client) {
            (ClientProfileError::Surge(e), ClientType::Surge) => e,
            (ClientProfileError::Mihomo(e), ClientType::Mihomo) => e,
            (ClientProfileError::Shadowrocket(e), ClientType::Shadowrocket) => e,
            _ => panic!("wrong error type for {client:?}"),
        };
        assert_eq!(inner.to_string(), expected);
        assert_eq!(error.to_string(), expected);
        assert!(!format!("{error:?}").contains("private-plan"));
    }
}

#[test]
fn applying_unassembled_providers_keeps_the_original_error_category() {
    let profile = from_value::<convertor_model::profile::Profile>(json!({
        "policy_providers": [{"name":"private-plan", "sources":[]}]
    }))
    .unwrap();
    for client in ClientType::ALL {
        let mut doc = ClientProfile::new(client, URL).unwrap();
        let error = doc.apply_profile(profile.clone()).unwrap_err();
        match client {
            ClientType::Mihomo => assert!(matches!(error, ClientProfileError::Mihomo(_))),
            ClientType::Surge | ClientType::Shadowrocket => assert!(matches!(error, ClientProfileError::Assembly(_))),
        }
        assert!(!error.to_string().contains("private-plan"));
    }
}

#[test]
fn original_text_survives_client_dispatch_fat_profile_and_json() {
    for (client, input) in [
        (
            ClientType::Surge,
            include_str!("../../convertor/test-assets/surge/mock_profile.conf"),
        ),
        (
            ClientType::Mihomo,
            include_str!("../../convertor/test-assets/clash/mock_profile.yaml"),
        ),
        (ClientType::Shadowrocket, include_str!("fixtures/shadowrocket.conf")),
    ] {
        let mut document = ClientProfile::decode(client, input).unwrap();
        assert_eq!(document.client_type(), client);
        let fat = document.to_profile();
        assert!(!fat.proxy_groups.is_empty());
        assert!(!fat.rules.is_empty());
        document.apply_profile(fat).unwrap();
        let restored: ClientProfile = from_value(to_value(document).unwrap()).unwrap();
        assert!(
            input.as_bytes() == restored.encode().unwrap().as_bytes(),
            "{client:?} changed the original document"
        );
    }
}

#[test]
fn each_client_owns_its_document_instead_of_a_nested_common_profile() {
    for client in ClientType::ALL {
        let document = ClientProfile::new(client, URL).unwrap();
        assert_eq!(document.client_type(), client);
        let mut wire = to_value(&document).unwrap();
        assert_eq!(wire["client"], json!(client));
        assert!(wire["document"].get("profile").is_none());
        assert_eq!(from_value::<ClientProfile>(wire.clone()).unwrap(), document);
        wire["document"]["profile"] = json!({});
        assert!(from_value::<ClientProfile>(wire).is_err());
    }
}

#[test]
fn each_client_writes_its_own_api_1_preamble() {
    let surge = ClientProfile::new(ClientType::Surge, URL).unwrap();
    let ClientProfile::Surge(SurgeProfile { header, rules, .. }) = &surge else {
        panic!()
    };
    assert_eq!(header.as_ref().unwrap().managed_config.as_str(), URL);
    assert!(rules.is_empty());
    assert_eq!(surge.encode_preamble(), format!("#!MANAGED-CONFIG {URL}\n\n[General]\n"));

    let sr = ClientProfile::new(ClientType::Shadowrocket, URL).unwrap();
    let ClientProfile::Shadowrocket(ShadowrocketProfile { general, .. }) = &sr else {
        panic!()
    };
    assert_eq!(general.as_ref().unwrap().update_url.as_str(), URL);
    assert_eq!(sr.encode_preamble(), format!("[General]\nupdate-url = {URL}\n"));
    assert!(to_value(&sr).unwrap()["document"].get("proxies").is_none());

    let mihomo = ClientProfile::new(ClientType::Mihomo, "").unwrap();
    let ClientProfile::Mihomo(MihomoProfile { general, .. }) = &mihomo else {
        panic!()
    };
    assert_eq!(general.as_ref().unwrap().mixed_port.get(), 7890);
    assert_eq!(mihomo.encode_preamble(), "mixed-port: 7890\n");
}

#[test]
fn only_managed_surge_serializes_a_header_and_only_the_document_selects_a_client() {
    for client in ClientType::ALL {
        let profile = ClientProfile::new(client, URL).unwrap();
        let wire = to_value(profile).unwrap();
        let document = &wire["document"];
        assert_eq!(document.get("header").is_some(), client == ClientType::Surge);
        assert!(document["general"].is_object());
        assert!(document["general"].get("client").is_none());
    }
    for profile in [
        ClientProfile::decode(ClientType::Surge, "[General]\n").unwrap(),
        ClientProfile::decode(ClientType::Shadowrocket, "[Rule]\nFINAL,DIRECT").unwrap(),
        ClientProfile::decode(ClientType::Mihomo, "mode: rule\n").unwrap(),
    ] {
        let wire = to_value(&profile).unwrap();
        assert!(wire["document"].get("header").is_none());
        assert_eq!(
            wire["document"].get("general").is_some(),
            profile.client_type() == ClientType::Surge
        );
        assert_eq!(from_value::<ClientProfile>(wire).unwrap(), profile);
    }
}

#[test]
fn client_variants_reject_foreign_sections_and_settings() {
    for (client, field, value) in [
        (ClientType::Surge, "general", json!({"mixed_port":7890})),
        (ClientType::Surge, "proxy-providers", json!([])),
        (ClientType::Shadowrocket, "proxies", json!([])),
        (ClientType::Shadowrocket, "header", json!({})),
        (ClientType::Mihomo, "header", json!({})),
        (ClientType::Shadowrocket, "header", json!({"managed_config":URL})),
        (ClientType::Mihomo, "header", json!({"managed_config":URL})),
        (ClientType::Mihomo, "general", json!({"update_url":URL})),
        (
            ClientType::Mihomo,
            "proxies",
            json!([{"provider":{"sources":[{"type":"file","path":"proxies.conf"}]}}]),
        ),
    ] {
        let mut wire = to_value(ClientProfile::new(client, URL).unwrap()).unwrap();
        wire["document"][field] = value;
        assert!(from_value::<ClientProfile>(wire).is_err(), "{client:?}.{field}");
    }
}

#[test]
fn independent_blocks_and_positional_providers_survive_their_own_client_documents() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../docs/provider-example.json")).unwrap();
    let surge: ClientProfile = from_value(json!({
        "client":"surge", "document":{
            "header":{"managed_config":URL}, "general":{},
            "proxies":source["proxies"], "proxy_groups":[source["proxy_groups"][0]],
            "rules":source["rules"],
            "rule_providers":[{"name":"private","rules":source["rule_providers"][0]["sources"][1]["payload"]}]
        }
    }))
    .unwrap();
    let ClientProfile::Surge(doc) = &surge else { panic!() };
    assert!(matches!(doc.proxies[1], SectionEntry::Provider(_)));
    assert!(matches!(doc.proxy_groups[0], SectionEntry::Provider(_)));
    assert!(matches!(doc.rules[1], SectionEntry::Provider(_)));
    assert_eq!(doc.rule_providers[0].name, "private");
    let wire = to_value(&surge).unwrap();
    assert_eq!(wire["document"]["rule_providers"][0]["name"], "private");
    assert!(wire["document"].get("rulesets").is_none());
    assert_eq!(from_value::<ClientProfile>(wire).unwrap(), surge);

    let mihomo: ClientProfile = from_value(json!({
        "client":"mihomo","document":{
            "general":{},
            "proxy-providers":source["proxy_providers"],"rule-providers":source["rule_providers"],
            "proxy-groups":[source["proxy_groups"][1]["item"]]
        }
    }))
    .unwrap();
    let ClientProfile::Mihomo(doc) = &mihomo else { panic!() };
    assert_eq!(doc.proxy_providers[0].name, doc.proxy_groups[0].providers[0]);
    assert_eq!(doc.rule_providers[0].name(), "private");
    assert_eq!(from_value::<ClientProfile>(to_value(&mihomo).unwrap()).unwrap(), mihomo);
}

#[test]
fn shadowrocket_keeps_named_policies_without_a_proxy_section() {
    let sr: ClientProfile = from_value(json!({
        "client":"shadowrocket","document":{
            "general":{"update_url":URL},
            "proxy_groups":[{"name":"常用","strategy":"select","members":[{"named":"入口"}]}],
            "rules":[{"condition":"match_all","target":{"named":"常用"}}]
        }
    }))
    .unwrap();
    let ClientProfile::Shadowrocket(doc) = &sr else { panic!() };
    assert_eq!(doc.proxy_groups[0].members, [PolicyRef::Named("入口".into())]);
    assert_eq!(doc.rules[0].target.name(), "常用");
}

#[test]
fn managed_surge_requires_a_valid_header() {
    assert!(from_value::<SurgeHeader>(json!({})).is_err());
    let invalid = format!("{URL}\n[Rule]");
    assert!(ClientProfile::new(ClientType::Surge, &invalid).is_err());
    assert!(from_value::<SurgeHeader>(json!({"managed_config":invalid})).is_err());
}

#[test]
fn surge_pretty_debug_shows_decoded_entries_instead_of_counts() {
    let profile = SurgeProfile::decode(
        "[Proxy]\n入口 = socks5, proxy.example, 1080\n[Proxy Group]\n常用 = select, 入口\n[Rule]\nFINAL,常用\n[Host]\nlocal.example = 127.0.0.1",
    )
    .unwrap();
    let debug = format!("{profile:#?}");
    for field in ["proxy.example", "入口", "常用", "MatchAll", "local.example", "SurgeLayout"] {
        assert!(debug.contains(field), "missing {field}");
    }
}

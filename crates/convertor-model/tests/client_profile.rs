use convertor_model::client_profile::{ClientProfile, ClientType, MihomoProfile, ShadowrocketProfile, SurgeHeader, SurgeProfile};
use convertor_model::profile::{PolicyRef, SectionEntry};
use serde_json::{from_value, json, to_value};

const URL: &str = "https://example.com/config?plan=private-plan";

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
            "rulesets":[{"name":"private","rules":source["rule_providers"][0]["sources"][1]["payload"]}]
        }
    }))
    .unwrap();
    let ClientProfile::Surge(doc) = &surge else { panic!() };
    assert!(matches!(doc.proxies[1], SectionEntry::Provider(_)));
    assert!(matches!(doc.proxy_groups[0], SectionEntry::Provider(_)));
    assert!(matches!(doc.rules[1], SectionEntry::Provider(_)));
    assert_eq!(doc.rulesets[0].name, "private");
    assert_eq!(from_value::<ClientProfile>(to_value(&surge).unwrap()).unwrap(), surge);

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
    assert_eq!(doc.rule_providers[0].name, "private");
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

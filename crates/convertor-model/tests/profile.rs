use convertor_model::profile::{BuiltinPolicy, ClientType, NativeBuiltinPolicy, PolicyRef, Profile, RuleOption};
use serde_json::{from_value, json, to_value};

fn example() -> Profile {
    serde_json::from_str(include_str!("../../../docs/profile-example.json")).unwrap()
}

#[test]
fn profile_example_keeps_the_document_fields_and_shows_entries_in_debug() {
    let profile = example();
    let wire = to_value(&profile).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 6);
    assert_eq!(wire["proxies"][1]["item"]["name"], "香港 01");
    assert_eq!(profile.rules[0].item().unwrap().options, [RuleOption::NoResolve]);
    assert_eq!(profile.rules[1].item().unwrap().target, PolicyRef::Named("媒体".into()));
    assert_eq!(
        profile.rules[2].item().unwrap().condition,
        convertor_model::profile::RuleCondition::MatchAll
    );
    assert!(format!("{profile:#?}").contains("香港 01"));
    assert_eq!(from_value::<Profile>(wire).unwrap(), profile);
}

#[test]
fn common_profile_has_no_host_settings_or_payload_wrappers() {
    let profile: Profile = from_value(json!({})).unwrap();
    assert_eq!(profile, Profile::default());
    assert_eq!(
        to_value(profile).unwrap(),
        json!({
            "proxies":[], "proxy_providers":[], "proxy_groups":[], "policy_providers":[], "rules":[], "rule_providers":[]
        })
    );
    for field in ["header", "general", "proxy_provider", "policy_provider", "rule_provider"] {
        assert!(from_value::<Profile>(json!({(field):{}})).is_err());
    }
}

#[test]
fn entry_comments_keep_single_lines_and_whitespace_in_all_ordered_lists() {
    let lines = json!([{"comment":"  # note"},{"comment":""},{"comment":" \t "}]);
    for list in ["proxies", "proxy_groups", "rules"] {
        let profile = from_value::<Profile>(json!({(list):lines})).unwrap();
        assert_eq!(to_value(profile).unwrap()[list], lines);
        assert!(from_value::<Profile>(json!({(list):[{"blank":"  "}]})).is_err());
    }
    let profile = from_value::<Profile>(json!({"rule_providers":[{
        "name":"A","behavior":"classical","sources":[{"type":"inline","payload":lines}]
    }]}))
    .unwrap();
    assert_eq!(to_value(profile).unwrap()["rule_providers"][0]["sources"][0]["payload"], lines);
}

#[test]
fn main_rules_require_a_target_but_never_require_a_matching_policy() {
    let mut wire = to_value(example()).unwrap();
    let mut row = json!({"condition":{"domain":"video.example"},"options":["extended-matching"]});
    wire["rules"] = json!([{"item":row}]);
    assert!(from_value::<Profile>(wire.clone()).is_err());
    wire["rule_providers"] = json!([{"name":"视频", "behavior":"classical", "sources":[{"type":"inline","payload":[{"item":row}]}]}]);
    row["target"] = json!({"named":"未声明的策略"});
    wire["rules"] = json!([{"item":row}]);
    let profile: Profile = from_value(wire.clone()).unwrap();
    assert_eq!(profile.rules[0].item().unwrap().target.name(), "未声明的策略");
    let mut with_null = wire.clone();
    with_null["rule_providers"][0]["sources"][0]["payload"][0]["item"]["target"] = json!(null);
    assert!(from_value::<Profile>(with_null).is_err());
    wire["rule_providers"][0]["sources"][0]["payload"][0]["item"] = row;
    assert!(from_value::<Profile>(wire).is_err());
}

#[test]
fn group_definitions_keep_their_members_in_declaration_order() {
    let profile = example();
    assert_eq!(profile.proxy_groups[0].item().unwrap().options.interval, Some(300));
    assert_eq!(
        profile.proxy_groups[1].item().unwrap().members,
        [
            PolicyRef::Named("媒体".into()),
            PolicyRef::Named("入口".into()),
            PolicyRef::Builtin(BuiltinPolicy::Direct),
        ]
    );
    let mut wire = to_value(&profile).unwrap();
    wire["proxy_groups"] = json!([{"item":{"named":"媒体"}}]);
    assert!(from_value::<Profile>(wire).is_err());
}

#[test]
fn builtins_are_classified_in_the_source_clients_namespace() {
    use ClientType::{Mihomo, Shadowrocket, Surge};
    for client in [Surge, Shadowrocket, Mihomo] {
        for (name, policy) in [
            ("DIRECT", BuiltinPolicy::Direct),
            ("REJECT", BuiltinPolicy::Reject),
            ("REJECT-DROP", BuiltinPolicy::RejectDrop),
        ] {
            assert_eq!(PolicyRef::from_name(client, name), PolicyRef::Builtin(policy));
            assert_eq!(to_value(policy).unwrap(), name);
        }
        assert_eq!(PolicyRef::from_name(client, "常用"), PolicyRef::Named("常用".into()));
    }
    for (client, name, policy) in [
        (Shadowrocket, "PROXY", NativeBuiltinPolicy::Proxy),
        (Shadowrocket, "REJECT-200", NativeBuiltinPolicy::Reject200),
        (Surge, "CELLULAR-ONLY", NativeBuiltinPolicy::CellularOnly),
        (Surge, "REJECT-TINYGIF", NativeBuiltinPolicy::RejectTinyGif),
        (Mihomo, "PASS-RULE", NativeBuiltinPolicy::PassRule),
    ] {
        assert_eq!(PolicyRef::from_name(client, name), PolicyRef::Native(policy));
        assert_eq!(to_value(policy).unwrap(), name);
        assert!(from_value::<BuiltinPolicy>(json!(name)).is_err());
    }
    assert_eq!(PolicyRef::from_name(Surge, "PROXY"), PolicyRef::Named("PROXY".into()));
    assert_eq!(PolicyRef::from_name(Shadowrocket, "PASS"), PolicyRef::Named("PASS".into()));
    assert_eq!(PolicyRef::from_name(Mihomo, "CELLULAR"), PolicyRef::Named("CELLULAR".into()));
}

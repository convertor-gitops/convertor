use convertor_model::plan::{
    AutomaticGroupingId, BuiltinPolicy, ClientType, ExcludeSelector, GroupDimension, GroupMember, GroupStrategy, NodeCondition, Plan,
    PolicyRef, PolicySelector, ProxySelector, RuleCondition, RuleMember, RuleOption, SelectedRule, SourceId, StringMatch, TagId,
    TagSelector, TaggedNodeCondition,
};
use convertor_model::profile;
use serde_json::{from_value, json, to_value};

#[test]
fn duplicate_client_links_must_not_overwrite_each_other() {
    let input = r#"{"sources":[{"id":1,"name":"A","links":{
        "surge":{"url":"https://a.example/one"},
        "surge":{"url":"https://a.example/two"}
    }}]}"#;
    assert!(serde_json::from_str::<Plan>(input).is_err());
}

#[test]
fn duplicate_policy_overrides_must_not_silently_change_routing() {
    let input = r#"{"rules":{"members":[{"select":{
        "selector":{"rule":{"source":1,"matcher":"subscription_host"}},
        "override_target":{"builtin":"DIRECT"},
        "override_target":{"builtin":"REJECT"}
    }}]}}"#;
    assert!(serde_json::from_str::<Plan>(input).is_err());
}

#[test]
fn source_only_plan_has_no_implicit_policy_or_provider() {
    let plan: Plan = from_value(json!({
        "sources": [{
            "id": 1, "name": "A",
            "links": {"surge": {"url": "https://a.example/sub"}}
        }]
    }))
    .unwrap();

    assert!(plan.automatic_groupings.is_empty());
    assert!(plan.groups.is_empty());
    assert!(plan.automatic_rule_sets.is_empty());
    assert!(plan.rules.members.is_empty());
    let encoded = to_value(&plan).unwrap();
    assert!(encoded["sources"][0].get("own_rules").is_none());
    for key in ["client", "fallback", "proxy_providers", "rule_providers"] {
        assert!(encoded.get(key).is_none());
        assert!(from_value::<Plan>(json!({(key): null})).is_err());
    }
    assert_eq!(from_value::<Plan>(encoded).unwrap(), plan);
}

#[test]
fn one_plan_round_trips_client_links_and_ordered_rules() {
    let plan: Plan = from_value(json!({
        "sources": [{
            "id": 7, "name": "A", "prefix": "A-",
            "links": {
                "surge": {"url": "https://a.example/surge"},
                "shadowrocket": {"url": "https://a.example/sr", "user_agent": "Example"},
                "mihomo": {
                    "url": "https://a.example/meta",
                    "query": [["group", "a"], ["group", "b"]],
                    "basic_auth": {"username": "user", "password": ""}
                }
            }
        }],
        "custom_proxies": [{"name":"自建", "protocol":{"kind":"ss","endpoint":{"server":"192.0.2.7","port":443},"cipher":"aes-128-gcm","password":"mock"}}],
        "tags": [{
            "id": 9, "name": "家宽",
            "selector": {"op":"atom", "args":{"field":"name", "test":{"op":"contains", "value":"家宽"}}}
        }],
        "automatic_groupings": [{
            "id":4, "scope":{"op":"all", "args":[]},
            "levels":[
                {"dimension":"region", "strategy":{"kind":"select"}},
                {"dimension":"source", "strategy":{"kind":"url_test", "url":"https://test.example", "interval":60, "tolerance":20}}
            ]
        }],
        "groups": [{
            "id":3, "name":"常用", "strategy":{"kind":"select"},
            "members":[
                {"policy":{"builtin":"DIRECT"}},
                {"select":{"proxies":{"op":"atom", "args":{"has_tag":9}}}},
                {"select":{"top_level_groups":4}},
                {"policy":{"named":"自建"}},
                {"select":{"flatten":"香港组"}}
            ]
        }],
        "rules": {"members":[
            {"rule":{"condition":{"domain_suffix":"example.com"}, "target":{"named":"常用"}}},
            {"rule":{"condition":"match_all", "target":{"builtin":"REJECT-DROP"}}}
        ]}
    }))
    .unwrap();

    let links = &plan.sources[0].links;
    assert_eq!(links.len(), 3);
    assert_eq!(links[&ClientType::Mihomo].query[1], ("group".into(), "b".into()));
    assert_eq!(links[&ClientType::Shadowrocket].user_agent.as_deref(), Some("Example"));
    let grouping = &plan.automatic_groupings[0];
    assert_eq!(grouping.id, AutomaticGroupingId(4));
    assert_eq!(grouping.levels[0].dimension, GroupDimension::Region);
    assert_eq!(grouping.levels[0].strategy, GroupStrategy::Select);
    assert_eq!(grouping.levels[1].dimension, GroupDimension::Source);
    assert!(matches!(grouping.levels[1].strategy, GroupStrategy::UrlTest { interval: 60, .. }));
    assert_eq!(
        plan.groups[0].members,
        [
            GroupMember::Policy(PolicyRef::Builtin(BuiltinPolicy::Direct)),
            GroupMember::Select(PolicySelector::Proxies(ProxySelector::Atom(TaggedNodeCondition::HasTag(TagId(9))))),
            GroupMember::Select(PolicySelector::TopLevelGroups(grouping.id)),
            GroupMember::Policy(PolicyRef::Named("自建".into())),
            GroupMember::Select(PolicySelector::Flatten("香港组".into())),
        ]
    );
    let [RuleMember::Rule(first), RuleMember::Rule(last)] = plan.rules.members.as_slice() else {
        panic!("expected two explicit rules");
    };
    assert_eq!(first.target, PolicyRef::Named("常用".into()));
    assert_eq!(last.condition, RuleCondition::MatchAll);
    assert_eq!(last.target, PolicyRef::Builtin(BuiltinPolicy::RejectDrop));
    let encoded = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<Plan>(&encoded).unwrap(), plan);
}

#[test]
fn rule_projection_preserves_targets_without_a_policy_snapshot() {
    let plan: Plan = from_value(json!({
        "rules": {"members":[
            {"rule":{"condition":{"domain_suffix":"example.com"}, "target":{"named":"新加坡组"},
                "options":["extended-matching"], "comment":"保留目标"}},
            {"rule":{"condition":"match_all", "target":{"builtin":"DIRECT"}}}
        ]}
    }))
    .unwrap();
    let rules = plan.select_rules(ClientType::Surge, &Default::default()).unwrap();
    let [SelectedRule::Rule(first), SelectedRule::Rule(last)] = rules.as_slice() else {
        panic!("expected both rules even without any policy declarations");
    };
    assert_eq!(first.condition, RuleCondition::DomainSuffix("example.com".into()));
    assert_eq!(first.target, Some(profile::PolicyRef::Named("新加坡组".into())));
    assert_eq!(first.options, [RuleOption::ExtendedMatching]);
    assert_eq!(first.comment.as_deref(), Some("保留目标"));
    assert_eq!(last.condition, RuleCondition::MatchAll);
    assert_eq!(last.target, Some(profile::PolicyRef::Builtin(BuiltinPolicy::Direct)));
}

#[test]
fn explicit_policies_and_member_selection_have_distinct_wire_formats() {
    let named = json!({"named":"香港组"});
    let select = json!({"top_level_groups":1});
    let policy = PolicyRef::Named("香港组".into());
    let member: RuleMember = from_value(json!({"rule":{"condition":"match_all","target":named}})).unwrap();
    assert!(matches!(member, RuleMember::Rule(rule) if rule.target == policy));
    assert_eq!(
        from_value::<GroupMember>(json!({"policy":named})).unwrap(),
        GroupMember::Policy(policy)
    );
    assert!(from_value::<GroupMember>(json!({"select":named})).is_err());
    assert!(from_value::<RuleMember>(json!({"rule":{"condition":"match_all"}})).is_err());
    for target in [select, json!({"group":1}), json!({"native":"pass"})] {
        assert!(from_value::<RuleMember>(json!({"rule":{"condition":"match_all","target":target}})).is_err());
        assert!(
            from_value::<RuleMember>(json!({"select":{
                "selector":{"rule":{"source":1,"matcher":"subscription_host"}}, "override_target":target
            }}))
            .is_err()
        );
    }
}

#[test]
fn tag_references_are_only_available_to_proxy_selectors() {
    let tag = json!({"op":"not", "args":{"op":"atom", "args":{"has_tag":1}}});
    assert!(from_value::<ProxySelector>(tag.clone()).is_ok());
    assert!(from_value::<TagSelector>(tag.clone()).is_err());
    assert!(from_value::<ExcludeSelector>(tag.clone()).is_err());
    assert!(from_value::<Plan>(json!({"tags":[{"id":1, "name":"循环", "selector":tag}]})).is_err());
    assert!(from_value::<Plan>(json!({"sources":[{"id":1, "name":"A", "links":{}, "exclude":tag}]})).is_err());
}

#[test]
fn source_exclusion_cannot_select_an_origin_even_inside_a_subtree() {
    for condition in [NodeCondition::Source(SourceId(7)), NodeCondition::IsCustom] {
        let selector = TagSelector::Not(Box::new(TagSelector::Any(vec![TagSelector::Atom(condition)])));
        let encoded = to_value(&selector).unwrap();
        assert_eq!(from_value::<TagSelector>(encoded.clone()).unwrap(), selector);
        assert!(from_value::<ExcludeSelector>(encoded.clone()).is_err());
        assert!(from_value::<Plan>(json!({"sources":[{"id":7, "name":"A", "links":{}, "exclude":encoded}]})).is_err());
    }
}

#[test]
fn name_and_derived_region_are_available_before_tagging() {
    let selector = TagSelector::Any(vec![
        TagSelector::Atom(NodeCondition::Region("HK".into())),
        TagSelector::Atom(NodeCondition::Name(StringMatch::Equals("自选 01".into()))),
        TagSelector::Atom(NodeCondition::Name(StringMatch::Equals("自选 02".into()))),
    ]);
    let encoded = to_value(&selector).unwrap();
    let exclude: ExcludeSelector = from_value(encoded.clone()).unwrap();
    assert_eq!(to_value(exclude).unwrap(), encoded);
    assert_eq!(from_value::<TagSelector>(encoded).unwrap(), selector);
}

#[test]
fn automatic_scope_and_member_selection_share_the_same_proxy_ast() {
    use NodeCondition::{IsCustom, Region, Source};
    use ProxySelector as S;
    use TaggedNodeCondition::{HasTag, Node};

    // （来源 A 且香港且家宽，或者自建）且不带实验标签。
    let selector = S::All(vec![
        S::Any(vec![
            S::All(vec![
                S::Atom(Node(Source(SourceId(1)))),
                S::Atom(Node(Region("HK".into()))),
                S::Atom(HasTag(TagId(2))),
            ]),
            S::Atom(Node(IsCustom)),
        ]),
        S::Not(Box::new(S::Atom(HasTag(TagId(3))))),
    ]);
    let plan: Plan = from_value(json!({
        "automatic_groupings":[{"id":2, "scope":selector, "levels":[{"dimension":"region", "strategy":{"kind":"select"}}]}],
        "groups":[{"id":1, "name":"常用", "strategy":{"kind":"select"}, "members":[{"select":{"proxies":selector}}]}]
    }))
    .unwrap();
    let encoded = to_value(plan).unwrap();
    assert_eq!(
        encoded["groups"][0]["members"][0]["select"]["proxies"],
        to_value(&selector).unwrap()
    );
    assert_eq!(encoded["automatic_groupings"][0]["scope"], to_value(&selector).unwrap());
}

#[test]
fn connection_and_runtime_properties_are_not_selector_fields() {
    for (field, test) in [
        ("protocol", json!({"op":"equals","value":"ss"})),
        ("server", json!({"op":"equals","value":"192.0.2.1"})),
        ("port", json!(443)),
        ("tls", json!(true)),
        ("udp", json!(true)),
        ("cipher", json!("aes-128-gcm")),
        ("latency", json!(12)),
        ("available", json!(true)),
    ] {
        let condition = json!({"field":field,"test":test});
        let atom = json!({"op":"atom","args":condition});
        assert!(from_value::<ExcludeSelector>(atom.clone()).is_err(), "{field}");
        assert!(from_value::<TagSelector>(atom).is_err(), "{field}");
        assert!(
            from_value::<ProxySelector>(json!({"op":"atom","args":{"node":condition}})).is_err(),
            "{field}"
        );
    }
}

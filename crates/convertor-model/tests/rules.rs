use convertor_model::plan::{
    AutomaticRuleSetId, BuiltinPolicy, ClientType, Plan, PolicyRef, RuleCondition, RuleMatch, RuleMember, RuleOption, RuleSelectionError,
    RuleSelector, RuleSetKey, RuleSetSelector, SelectedRule, SourceId,
};
use convertor_model::profile::{self, NativeBuiltinPolicy};
use serde_json::{from_value, json, to_value};
use std::collections::BTreeMap;

const A: SourceId = SourceId(7);
const B: SourceId = SourceId(2);

// 声明顺序与 ID 排序相反。A 的订阅主机随客户端变化。
fn plan() -> Plan {
    from_value(json!({
        "sources":[
            {"id":7,"name":"A","links":{
                "surge":{"url":"https://sub.a.example:8443/sub"},
                "mihomo":{"url":"https://meta.a.example/sub"}
            }},
            {"id":2,"name":"B","links":{"surge":{"url":"https://sub.b.example/sub"}}}
        ],
        "automatic_rule_sets":[
            {"id":10,"scope":"all","grouping":"merged","exclude":["subscription_host"]},
            {"id":20,"scope":{"only":[2,7]},"grouping":"per_source","exclude":["subscription_host"]}
        ]
    }))
    .unwrap()
}

fn upstream<'a>(a: &'a [profile::Rule], b: &'a [profile::Rule]) -> BTreeMap<SourceId, &'a [profile::Rule]> {
    BTreeMap::from([(A, a), (B, b)])
}

fn select(selector: RuleSelector, override_target: Option<PolicyRef>) -> RuleMember {
    RuleMember::Select { selector, override_target }
}

fn named(name: &str) -> profile::PolicyRef {
    profile::PolicyRef::Named(name.into())
}

#[test]
fn plan_and_profile_require_their_own_target_types() {
    use convertor_model::plan;
    let wire = json!({
        "condition":{"domain":"example.org"}, "target":{"named":"未声明"},
        "options":["src", "future=1", "src"], "comment":"保留"
    });
    let manual: plan::ExplicitRule = from_value(wire.clone()).unwrap();
    assert_eq!(to_value(RuleMember::Rule(manual.clone())).unwrap(), json!({"rule": wire}));
    let main: profile::Rule = manual.into();
    assert_eq!(to_value(&main).unwrap(), wire);
    let mut native = wire.clone();
    native["target"] = json!({"native":"CELLULAR"});
    assert!(from_value::<plan::ExplicitRule>(native.clone()).is_err());
    let upstream: profile::Rule = from_value(native).unwrap();
    assert_eq!(upstream.target, profile::PolicyRef::Native(NativeBuiltinPolicy::Cellular));

    let item = main.clone().into_rule_set_item().unwrap();
    let mut body = wire.clone();
    body.as_object_mut().unwrap().remove("target");
    assert_eq!(to_value(&item).unwrap(), body);
    assert_eq!(item.with_target(main.target.clone()), main);
    assert!(from_value::<plan::ExplicitRule>(body.clone()).is_err());
    assert!(from_value::<profile::Rule>(body.clone()).is_err());
    assert!(from_value::<profile::RuleSetItem>(wire).is_err());
    body["target"] = json!(null);
    assert!(from_value::<plan::ExplicitRule>(body.clone()).is_err());
    assert!(from_value::<profile::Rule>(body.clone()).is_err());
    assert!(from_value::<profile::RuleSetItem>(body).is_err());
}

#[test]
fn terminal_rules_are_excluded_from_rule_set_payloads() {
    let terminal: profile::Rule = from_value(json!({"condition":"match_all","target":{"builtin":"DIRECT"}})).unwrap();
    assert!(terminal.into_rule_set_item().is_none());
    assert!(from_value::<profile::RuleSetItem>(json!({"condition":"match_all"})).is_err());
    let invalid = profile::RuleSetItem {
        condition: RuleCondition::MatchAll,
        options: vec![],
        comment: None,
    };
    assert!(to_value(invalid).is_err());
}

#[test]
fn selected_rules_and_bucket_items_flow_directly_into_profile_and_clients() {
    use convertor_model::client_profile::{MihomoProfile, SurgeProfile};
    use profile::{Profile, ProviderSource, RuleEntry, RuleProvider, RuleSetEntry, RuleSetItem, RuleSource};

    let input =
        MihomoProfile::decode("rules:\n  - DOMAIN,meta.a.example,DIRECT\n  - IP-CIDR,192.0.2.0/24,Original,no-resolve\n  - MATCH,REJECT\n")
            .unwrap();
    let mut plan = plan();
    plan.rules.members = vec![
        select(
            RuleSelector::Rule {
                source: A,
                matcher: RuleMatch::SubscriptionHost,
            },
            None,
        ),
        select(
            RuleSelector::RuleSet(RuleSetSelector::All(AutomaticRuleSetId(10))),
            Some(PolicyRef::Named("目标组".into())),
        ),
        select(
            RuleSelector::Rule {
                source: A,
                matcher: RuleMatch::Exact(RuleCondition::MatchAll),
            },
            None,
        ),
    ];
    let snapshots = BTreeMap::from([(A, input.rules.as_slice())]);
    let mut selected = plan.select_rules(ClientType::Mihomo, &snapshots).unwrap().into_iter();
    let Some(SelectedRule::Rule(main)) = selected.next() else {
        panic!()
    };
    let Some(SelectedRule::RuleSet { target, payload, .. }) = selected.next() else {
        panic!()
    };
    assert!(selected.next().is_none());
    assert_eq!(main, input.rules[0]);
    assert_eq!(input.rules[1].target, named("Original"));
    assert_eq!(target, named("目标组"));
    let payload: Vec<RuleSetItem> = payload;
    assert_eq!(payload, [input.rules[1].clone().into_rule_set_item().unwrap()]);
    assert!(input.rules[2].clone().into_rule_set_item().is_none());

    // 资源名由交付端决定。主规则和无目标载荷都直接进入相应条目，不经过 JSON。
    let profile = Profile {
        rules: vec![
            RuleEntry::Item(main),
            RuleEntry::Item(profile::Rule {
                condition: RuleCondition::RuleSet("Video".into()),
                target,
                options: vec![],
                comment: None,
            }),
        ],
        rule_providers: vec![RuleProvider::Classical(RuleSource {
            name: "Video".into(),
            sources: vec![ProviderSource::Inline {
                payload: payload.into_iter().map(RuleSetEntry::Item).collect(),
            }],
            format: None,
            path_in_bundle: None,
            extra: Default::default(),
            comment: None,
        })],
        ..Default::default()
    };
    let mut mihomo = MihomoProfile::default();
    mihomo.apply_profile(profile.clone()).unwrap();
    let yaml = mihomo.encode().unwrap();
    assert!(yaml.contains("IP-CIDR,192.0.2.0/24,no-resolve"));
    assert!(yaml.contains("RULE-SET,Video,目标组"));
    assert_eq!(MihomoProfile::decode(&yaml).unwrap().to_profile(), profile);
    let mut surge = SurgeProfile::default();
    surge.apply_profile(profile.clone()).unwrap();
    let conf = surge.encode().unwrap();
    assert!(conf.contains("[Ruleset Video]\nIP-CIDR, 192.0.2.0/24, no-resolve\n"));
    assert!(conf.contains("RULE-SET, Video, 目标组"));
    assert_eq!(SurgeProfile::decode(&conf).unwrap().to_profile(), profile);
}

#[test]
fn documented_plan_round_trips_and_reproduces_the_rule_example() {
    let plan: Plan = serde_json::from_str(include_str!("../../../docs/plan-example.json")).unwrap();
    assert_eq!(from_value::<Plan>(to_value(&plan).unwrap()).unwrap(), plan);

    // 与 docs/plan.md 的「示例推演」使用相同的两个来源，无需访问网络。
    let a: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"sub.a.example"},"target":{"named":"入口"}},
        {"condition":{"domain":"a.example"},"target":{"named":"美国"}},
        {"condition":{"ip_cidr":"192.0.2.0/24"},"target":{"builtin":"DIRECT"},"options":["no-resolve"]}
    ]))
    .unwrap();
    let b: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"b.example"},"target":{"named":"美国"}},
        {"condition":{"ip_cidr":"198.51.100.0/24"},"target":{"builtin":"DIRECT"},"options":["no-resolve"]}
    ]))
    .unwrap();
    let sources = upstream(&a, &b);
    for client in ClientType::ALL {
        let output = plan.select_rules(client, &sources).unwrap();
        assert_eq!(output.len(), 6);
        assert!(matches!(&output[0], SelectedRule::Rule(rule) if rule.condition == RuleCondition::DomainSuffix("manual.example".into())));
        assert_eq!(output[1], SelectedRule::Rule(a[0].clone()));
        let SelectedRule::RuleSet { key, target, payload, .. } = &output[2] else {
            panic!("expected a reference to the source A bucket");
        };
        assert_eq!(key.source, Some(A));
        assert_eq!(target, &named("A-美国"));
        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].condition, a[1].condition);
        let mut flattened = b[0].clone();
        flattened.target = named("B-美国");
        assert_eq!(output[3], SelectedRule::Rule(flattened));
        let SelectedRule::RuleSet { key, target, payload, .. } = &output[4] else {
            panic!("expected the merged DIRECT bucket");
        };
        assert_eq!(key.source, None);
        assert_eq!(target, &profile::PolicyRef::Builtin(BuiltinPolicy::Direct));
        assert_eq!(payload.len(), 2);
        assert_eq!(payload[0].condition, a[2].condition);
        assert_eq!(payload[1].condition, b[1].condition);
        assert!(payload.iter().all(|rule| rule.options == [RuleOption::NoResolve]));
        assert!(payload.iter().all(|item| to_value(item).unwrap().get("target").is_none()));
        assert!(
            matches!(&output[5], SelectedRule::Rule(rule) if rule.condition == RuleCondition::MatchAll && rule.target == named("常用"))
        );
    }
}

#[test]
fn exact_and_subscription_matches_share_the_same_optional_override() {
    let mut plan = plan();
    let rules: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"sub.a.example"},"target":{"named":"上游入口"},"options":["extended-matching"],"comment":"原注释"},
        {"condition":{"domain":"meta.a.example"},"target":{"named":"另一个入口"}},
        {"condition":{"domain":"not-sub.a.example"},"target":{"builtin":"REJECT"}},
        {"condition":"match_all","target":{"builtin":"DIRECT"}}
    ]))
    .unwrap();
    let sources = upstream(&rules, &[]);
    for matcher in [RuleMatch::SubscriptionHost, RuleMatch::Exact(rules[0].condition.clone())] {
        let selector = RuleSelector::Rule { source: A, matcher };
        plan.rules.members = vec![
            select(selector.clone(), None),
            select(selector, Some(PolicyRef::Builtin(BuiltinPolicy::Reject))),
        ];
        let mut replaced = rules[0].clone();
        replaced.target = profile::PolicyRef::Builtin(BuiltinPolicy::Reject);
        assert_eq!(
            plan.select_rules(ClientType::Surge, &sources).unwrap(),
            [SelectedRule::Rule(rules[0].clone()), SelectedRule::Rule(replaced)]
        );
    }
    plan.rules.members = vec![select(
        RuleSelector::Rule {
            source: A,
            matcher: RuleMatch::SubscriptionHost,
        },
        None,
    )];
    assert_eq!(
        plan.select_rules(ClientType::Mihomo, &sources).unwrap(),
        [SelectedRule::Rule(rules[1].clone())]
    );
}

#[test]
fn same_named_buckets_can_be_merged_or_independently_retargeted() {
    let mut plan = plan();
    let a: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"a.example"},"target":{"named":"美国"},"comment":"A"},
        {"condition":{"domain":"sub.a.example"},"target":{"named":"美国"}},
        {"condition":"match_all","target":{"named":"美国"}}
    ]))
    .unwrap();
    let b: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"b.example"},"target":{"named":"美国"}}
    ]))
    .unwrap();
    plan.rules.members = from_value(json!([
        {"select":{"selector":{"rule_set":{"all":10}}}},
        {"select":{"selector":{"rule_set":{"one":{"from":20,"key":{"source":7,"policy":{"named":"美国"}}}}},
            "override_target":{"named":"机场A-美国"}}},
        {"rule":{"condition":{"rule_set":"手写集合"},"target":{"builtin":"DIRECT"}}},
        {"select":{"selector":{"rule_set":{"one":{"from":20,"key":{"source":2,"policy":{"named":"美国"}}}}},
            "override_target":{"named":"机场B-美国"}}}
    ]))
    .unwrap();
    let encoded = to_value(&plan).unwrap();
    assert!(encoded["rules"]["members"][0]["select"].get("override_target").is_none());
    assert_eq!(from_value::<Plan>(encoded).unwrap(), plan);
    let output = plan.select_rules(ClientType::Surge, &upstream(&a, &b)).unwrap();
    let [
        SelectedRule::RuleSet {
            from,
            key,
            target,
            payload,
        },
        SelectedRule::RuleSet {
            key: ka,
            target: ta,
            payload: pa,
            ..
        },
        SelectedRule::Rule(manual),
        SelectedRule::RuleSet {
            key: kb,
            target: tb,
            payload: pb,
            ..
        },
    ] = output.as_slice()
    else {
        panic!("expected merged and per-source rule sets around one manual rule")
    };
    assert_eq!(*from, AutomaticRuleSetId(10));
    assert_eq!(key.source, None);
    assert_eq!(*target, named("美国"));
    assert_eq!((ka.source, kb.source), (Some(A), Some(B)));
    assert_eq!(ka.policy, key.policy);
    assert_eq!(kb.policy, key.policy);
    assert_eq!(ta, &named("机场A-美国"));
    assert_eq!(tb, &named("机场B-美国"));
    assert_eq!(manual.condition, RuleCondition::RuleSet("手写集合".into()));
    assert_eq!(payload.len(), 2);
    assert_eq!(payload[0].condition, a[0].condition);
    assert_eq!(payload[1].condition, b[0].condition);
    assert_eq!(payload[0].comment.as_deref(), Some("A"));
    assert_eq!(payload[0].clone().with_target(target.clone()), a[0]);
    assert_eq!(payload[1].clone().with_target(target.clone()), b[0]);
    assert_eq!(pa, &payload[..1]);
    assert_eq!(pb, &payload[1..]);
}

#[test]
fn bucket_identity_uses_original_options_and_flatten_all_keeps_interleaving() {
    let mut plan = plan();
    let rules: Vec<profile::Rule> = from_value(json!([
        {"condition":{"ip_cidr":"192.0.2.0/24"},"target":{"named":"美国"},"options":["no-resolve","notification-text=test"]},
        {"condition":{"domain":"jp.example"},"target":{"named":"日本"}},
        {"condition":{"ip_cidr":"198.51.100.0/24"},"target":{"named":"美国"},"options":["notification-text=test","no-resolve","no-resolve"]},
        {"condition":{"ip_cidr":"203.0.113.0/24"},"target":{"named":"美国"},"options":["no-resolve"]},
        {"condition":"match_all","target":{"named":"美国"}}
    ]))
    .unwrap();
    let all = RuleSetSelector::All(AutomaticRuleSetId(10));
    let one = RuleSetSelector::One {
        from: AutomaticRuleSetId(10),
        key: RuleSetKey {
            source: None,
            policy: PolicyRef::Named("美国".into()),
            options: ["no-resolve".into()].into(),
        },
    };
    let destination = Some(PolicyRef::Named("新策略".into()));
    plan.rules.members = vec![
        select(RuleSelector::RuleSet(all.clone()), destination.clone()),
        select(RuleSelector::Flatten(all), None),
        select(RuleSelector::Flatten(one), destination),
    ];
    let output = plan.select_rules(ClientType::Surge, &upstream(&rules, &[])).unwrap();
    assert_eq!(output.len(), 8);
    for (index, count) in [2, 1, 1].into_iter().enumerate() {
        let SelectedRule::RuleSet { key, target, payload, .. } = &output[index] else {
            panic!()
        };
        assert_eq!(payload.len(), count);
        if index == 0 {
            assert_eq!(to_value(&key.options).unwrap(), json!(["no-resolve", "notification-text=test"]));
            assert_eq!(payload[0].options, rules[0].options);
            assert_eq!(payload[1].options, rules[2].options);
        }
        assert_eq!(target, &named("新策略"));
        assert_eq!(key.policy, PolicyRef::Named(if index == 1 { "日本" } else { "美国" }.into()));
    }
    for (row, original) in output[3..7].iter().zip(&rules) {
        assert_eq!(row, &SelectedRule::Rule(original.clone()));
    }
    let mut replaced = rules[3].clone();
    replaced.target = named("新策略");
    assert_eq!(output[7], SelectedRule::Rule(replaced));
}

#[test]
fn source_scope_and_exclusions_are_local_to_one_declaration() {
    let mut plan = plan();
    plan.automatic_rule_sets = from_value(json!([{
        "id":1, "scope":{"only":[7]}, "grouping":"per_source",
        "exclude":[{"exact":{"domain":"skip.example"}}]
    }]))
    .unwrap();
    let rules: Vec<profile::Rule> = from_value(json!([
        {"condition":{"domain":"skip.example"},"target":{"named":"A"}},
        {"condition":{"domain":"sub.a.example"},"target":{"native":"CELLULAR"}}
    ]))
    .unwrap();
    let all = RuleSetSelector::All(AutomaticRuleSetId(1));
    plan.rules.members = vec![
        select(RuleSelector::Flatten(all.clone()), None),
        select(RuleSelector::RuleSet(all), None),
    ];
    let output = plan.select_rules(ClientType::Surge, &upstream(&rules, &rules)).unwrap();
    assert_eq!(output[0], SelectedRule::Rule(rules[1].clone()));
    let [_, SelectedRule::RuleSet { key, target, .. }] = output.as_slice() else {
        panic!()
    };
    assert_eq!(target, &profile::PolicyRef::Native(NativeBuiltinPolicy::Cellular));
    assert_eq!(key.policy, PolicyRef::Named("CELLULAR".into()));
    assert!(key.options.is_empty());
}

#[test]
fn missing_input_is_distinct_from_an_empty_snapshot_and_invalid_keys_are_reported() {
    let mut plan = plan();
    assert!(plan.select_rules(ClientType::Surge, &BTreeMap::new()).unwrap().is_empty());
    plan.rules.members = vec![select(RuleSelector::RuleSet(RuleSetSelector::All(AutomaticRuleSetId(10))), None)];
    assert_eq!(
        plan.select_rules(ClientType::Surge, &BTreeMap::new()),
        Err(RuleSelectionError::MissingRules(A))
    );
    assert!(plan.select_rules(ClientType::Surge, &upstream(&[], &[])).unwrap().is_empty());
    plan.rules.members = from_value(json!([
        {"select":{"selector":{"flatten":{"one":{"from":20,"key":{"policy":{"named":"美国"}}}}}}}
    ]))
    .unwrap();
    assert_eq!(
        plan.select_rules(ClientType::Surge, &upstream(&[], &[])),
        Err(RuleSelectionError::InvalidBucketSource(AutomaticRuleSetId(20)))
    );
}

#[test]
fn one_per_source_bucket_is_independent_of_other_sources_and_recomputed_on_refresh() {
    let mut plan = plan();
    let selection = RuleSetSelector::One {
        from: AutomaticRuleSetId(20),
        key: RuleSetKey {
            source: Some(B),
            policy: PolicyRef::Named("美国".into()),
            options: ["no-resolve".into()].into(),
        },
    };
    plan.rules.members = vec![select(RuleSelector::Flatten(selection), None)];
    let before = to_value(&plan).unwrap();
    let rows: Vec<profile::Rule> = from_value(json!([
        {"condition":{"ip_cidr":"203.0.113.0/24"},"target":{"named":"美国"}},
        {"condition":{"ip_cidr":"192.0.2.0/24"},"target":{"named":"美国"},"options":["no-resolve"]}
    ]))
    .unwrap();
    let old = BTreeMap::from([(B, &rows[..1])]);
    let updated = BTreeMap::from([(B, rows.as_slice())]);
    assert!(plan.select_rules(ClientType::Surge, &old).unwrap().is_empty());
    assert_eq!(
        plan.select_rules(ClientType::Surge, &updated).unwrap(),
        [SelectedRule::Rule(rows[1].clone())]
    );
    assert_eq!(to_value(&plan).unwrap(), before);
}

#[test]
fn duplicate_and_dangling_declarations_are_reported_without_guessing_a_source() {
    let mut plan = plan();
    let id = AutomaticRuleSetId(42);
    plan.rules.members = vec![select(RuleSelector::RuleSet(RuleSetSelector::All(id)), None)];
    let resolve = |plan: &Plan| plan.select_rules(ClientType::Surge, &BTreeMap::new());
    assert_eq!(resolve(&plan), Err(RuleSelectionError::UnknownGrouping(id)));
    plan.automatic_rule_sets.push(plan.automatic_rule_sets[0].clone());
    assert_eq!(resolve(&plan), Err(RuleSelectionError::DuplicateGrouping(AutomaticRuleSetId(10))));
    plan.automatic_rule_sets.clear();
    plan.rules.members = vec![select(
        RuleSelector::Rule {
            source: SourceId(99),
            matcher: RuleMatch::SubscriptionHost,
        },
        None,
    )];
    assert_eq!(resolve(&plan), Err(RuleSelectionError::UnknownSource(SourceId(99))));
    plan.sources.push(plan.sources[0].clone());
    assert_eq!(resolve(&plan), Err(RuleSelectionError::DuplicateSource(A)));
}

#[test]
fn rule_options_keep_the_exact_wire_text_and_duplicates() {
    use RuleOption::*;
    let raw =
        r#"["src","no-resolve","extended-matching","pre-matching","dns-failed","No-Resolve","update-interval=003600","extra=a=b","src"]"#;
    let options: Vec<RuleOption> = serde_json::from_str(raw).unwrap();
    assert!(matches!(options.as_slice(),
        [Src, NoResolve, ExtendedMatching, PreMatching, DnsFailed, Other(case), Other(interval), Other(extra), Src]
        if case == "No-Resolve" && interval == "update-interval=003600" && extra == "extra=a=b"
    ));
    assert_eq!(serde_json::to_string(&options).unwrap(), raw);
    assert!(from_value::<RuleOption>(json!({"other":"custom"})).is_err());
}

#[test]
fn rule_option_keys_sort_and_deduplicate_by_wire_text() {
    use convertor_model::plan::RuleOptions;
    use std::collections::HashSet;
    let options = [
        RuleOption::Src,
        RuleOption::Other("a=1".into()),
        RuleOption::NoResolve,
        RuleOption::DnsFailed,
        RuleOption::Other("src".into()),
    ];
    let key: RuleOptions = options.iter().cloned().collect();
    let encoded = r#"["a=1","dns-failed","no-resolve","src"]"#;
    assert_eq!(serde_json::to_string(&key).unwrap(), encoded);
    assert_eq!(serde_json::from_str::<RuleOptions>(encoded).unwrap(), key);
    assert_eq!(HashSet::from(options).len(), key.len());
}

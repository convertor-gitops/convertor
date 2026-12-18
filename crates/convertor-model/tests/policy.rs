use convertor_model::plan;
use convertor_model::profile::{BuiltinPolicy, ClientType, NativeBuiltinPolicy, Policy, PolicyRef, Profile, ResolveError, SectionEntry};
use std::ptr;

fn example() -> Profile {
    serde_json::from_str(include_str!("../../../docs/profile-example.json")).unwrap()
}

fn item_mut<T, P>(entry: &mut SectionEntry<T, P>) -> &mut T {
    let SectionEntry::Item(value) = entry else {
        panic!("expected a directly declared item")
    };
    value
}

fn named(name: &str) -> PolicyRef {
    PolicyRef::Named(name.into())
}

#[test]
fn targets_and_members_borrow_the_same_definitions_without_copying_credentials() {
    let profile = example();
    let index = profile.policy_index();
    let target = &profile.rules[1].item().unwrap().target;
    let group = profile.proxy_groups[0].item().unwrap();
    let proxy = profile.proxies[1].item().unwrap();

    let policy: &dyn Policy = profile.resolve_policy(target).unwrap();
    assert_eq!(policy.name(), target.name());
    assert!(ptr::eq(policy.as_group().unwrap(), group));
    assert!(policy.as_proxy().is_none());
    let member = &group.members[0];
    let node = index.resolve_policy(member).unwrap();
    assert!(ptr::eq(node.as_proxy().unwrap(), proxy));
    assert!(node.as_group().is_none());
    assert_eq!(format!("{node:#?}"), format!("{proxy:#?}"));
    assert!(ptr::eq(profile.resolve_policy(member).unwrap().as_proxy().unwrap(), proxy));
    assert!(ptr::eq(index.resolve_policy(target).unwrap().as_group().unwrap(), group));
}

#[test]
fn builtins_and_explicit_names_keep_their_own_meanings() {
    let mut profile = example();
    item_mut(&mut profile.proxies[0]).name = "PROXY".into();
    let index = profile.policy_index();
    for (action, name) in [
        (BuiltinPolicy::Direct, "DIRECT"),
        (BuiltinPolicy::Reject, "REJECT"),
        (BuiltinPolicy::RejectDrop, "REJECT-DROP"),
    ] {
        let reference = PolicyRef::Builtin(action);
        assert_eq!(action.name(), name);
        assert_eq!(reference.name(), name);
        assert_eq!(profile.resolve_policy(&reference).unwrap().name(), name);
        assert_eq!(index.resolve_policy(&reference).unwrap().name(), name);
    }

    let native = PolicyRef::from_name(ClientType::Shadowrocket, "PROXY");
    assert_eq!(native, PolicyRef::Native(NativeBuiltinPolicy::Proxy));
    assert_eq!(profile.resolve_policy(&native).unwrap().name(), "PROXY");
    assert!(index.resolve_policy(&native).unwrap().as_proxy().is_none());
    let explicit = PolicyRef::from_name(ClientType::Surge, "PROXY");
    assert_eq!(explicit, named("PROXY"));
    assert!(index.resolve_policy(&explicit).unwrap().as_proxy().is_some());
}

#[test]
fn plan_references_keep_their_spelling_and_category_when_projected() {
    for (reference, expected) in [
        (
            plan::PolicyRef::Builtin(BuiltinPolicy::RejectDrop),
            PolicyRef::Builtin(BuiltinPolicy::RejectDrop),
        ),
        (plan::PolicyRef::Named("PASS".into()), named("PASS")),
        (plan::PolicyRef::Named("未定义".into()), named("未定义")),
    ] {
        assert_eq!(reference.name(), expected.name());
        assert_eq!(PolicyRef::from(reference), expected);
    }
}

#[test]
fn names_survive_renames_and_resolve_against_the_current_profile() {
    let mut profile = example();
    let target = &profile.rules[1].item().unwrap().target;
    assert!(profile.resolve_policy(target).unwrap().as_group().is_some());
    item_mut(&mut profile.proxy_groups[0]).name = "影视".into();

    let missing = ResolveError::Missing("媒体".into());
    assert_eq!(profile.resolve_policy(target).unwrap_err(), missing);
    assert_eq!(profile.policy_index().resolve_policy(target).unwrap_err(), missing);
    assert_eq!(target.name(), "媒体");
    let json = serde_json::to_value(&profile).unwrap();
    assert_eq!(json["rules"][1]["item"]["target"]["named"], "媒体");
    assert_eq!(serde_json::from_value::<Profile>(json).unwrap(), profile);

    item_mut(&mut profile.proxies[0]).name = "媒体".into();
    assert!(profile.policy_index().resolve_policy(target).unwrap().as_proxy().is_some());
}

#[test]
fn duplicate_names_are_ambiguous_only_when_queried() {
    for (nodes, groups) in [(2, 0), (0, 2), (1, 1)] {
        let mut profile = example();
        for proxy in profile.proxies.iter_mut().take(nodes).map(item_mut) {
            proxy.name = "冲突".into();
        }
        for group in profile.proxy_groups.iter_mut().take(groups).map(item_mut) {
            group.name = "冲突".into();
        }
        let index = profile.policy_index();
        let reference = named("冲突");
        let ambiguous = ResolveError::Ambiguous("冲突".into());
        assert_eq!(profile.resolve_policy(&reference).unwrap_err(), ambiguous);
        assert_eq!(index.resolve_policy(&reference).unwrap_err(), ambiguous);
        assert_eq!(index.direct_proxies("冲突").unwrap_err(), ambiguous);
        assert_eq!(
            index.resolve_policy(&profile.rules[0].item().unwrap().target).unwrap().name(),
            "DIRECT"
        );
    }
}

#[test]
fn direct_members_and_flattened_members_are_different_projections() {
    let profile = example();
    let index = profile.policy_index();
    let [SectionEntry::Item(entry), SectionEntry::Item(hk)] = profile.proxies.as_slice() else {
        panic!()
    };
    assert_eq!(index.direct_proxies("常用").unwrap(), [entry]);
    assert_eq!(index.flatten_proxies("常用").unwrap(), [hk, entry]);
    assert_eq!(index.direct_proxies("入口").unwrap_err(), ResolveError::NotGroup("入口".into()));
    assert_eq!(index.direct_proxies("不存在").unwrap_err(), ResolveError::Missing("不存在".into()));
}

#[test]
fn section_comments_and_external_sources_do_not_define_policies() {
    let mut profile = example();
    profile.proxies.insert(0, SectionEntry::Comment("入口".into()));
    profile.proxy_groups.insert(
        0,
        serde_json::from_value(serde_json::json!({
            "provider":{"sources":[{"type":"file","path":"媒体"}],"comment":"常用"}
        }))
        .unwrap(),
    );
    let entry = named("入口");
    let proxy = profile.resolve_policy(&entry).unwrap().as_proxy().unwrap();
    let index = profile.policy_index();
    assert_eq!(index.direct_proxies("常用").unwrap(), [proxy]);
    assert_eq!(index.flatten_proxies("常用").unwrap().len(), 2);
}

#[test]
fn direct_members_do_not_require_resolving_a_subgroups_contents() {
    let mut profile = example();
    item_mut(&mut profile.proxy_groups[0]).members = vec![named("已下线")];
    let index = profile.policy_index();
    assert_eq!(index.direct_proxies("常用").unwrap(), [profile.proxies[0].item().unwrap()]);
    assert_eq!(index.flatten_proxies("常用").unwrap_err(), ResolveError::Missing("已下线".into()));
}

#[test]
fn flatten_revisits_shared_children_and_reports_only_active_cycles() {
    let mut profile = example();
    item_mut(&mut profile.proxy_groups[1]).members = vec![named("媒体"), PolicyRef::Native(NativeBuiltinPolicy::Cellular), named("媒体")];
    let index = profile.policy_index();
    let hk = profile.proxies[1].item().unwrap();
    assert!(index.direct_proxies("常用").unwrap().is_empty());
    assert_eq!(index.flatten_proxies("常用").unwrap(), [hk, hk]);

    item_mut(&mut profile.proxy_groups[0]).members.push(named("常用"));
    let index = profile.policy_index();
    assert!(index.direct_proxies("常用").unwrap().is_empty());
    assert_eq!(
        index.flatten_proxies("常用").unwrap_err(),
        ResolveError::GroupCycle(vec!["常用".into(), "媒体".into(), "常用".into()])
    );
}

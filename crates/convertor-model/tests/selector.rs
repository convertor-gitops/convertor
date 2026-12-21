use convertor_model::plan::{
    ExcludeCondition, ExcludeSelector, NodeCondition, ProxySelector, Selector, SelectorInput, SourceId, StringMatch, TagId, TagSelector,
    TaggedNodeCondition,
};
use serde_json::{from_value, json, to_value};

fn input(name: &str) -> SelectorInput<'_> {
    SelectorInput {
        name,
        region: None,
        source: Some(SourceId(1)),
        tags: &[],
    }
}

#[test]
fn multiple_names_are_any_of_literal_equalities() {
    let json = json!({"op":"any","args":[
        {"op":"atom","args":{"field":"name","test":{"op":"equals","value":"HK [0.5x]"}}},
        {"op":"atom","args":{"field":"name","test":{"op":"equals","value":"东京,大阪"}}}
    ]});
    let selector: TagSelector = from_value(json.clone()).unwrap();
    let compiled = selector.compile().unwrap();
    for name in ["HK [0.5x]", "东京,大阪"] {
        assert!(compiled.matches(&input(name)));
    }
    for name in ["HK 0", "hk [0.5x]", "HK [0.5x] 01", "东京", "大阪"] {
        assert!(!compiled.matches(&input(name)));
    }
    assert_eq!(to_value(&selector).unwrap(), json);
    assert!(from_value::<StringMatch>(json!({"op":"one_of","value":["A","B"]})).is_err());
}

#[test]
fn boolean_grouping_survives_json_and_matches_the_truth_table() {
    use NodeCondition::{Region, Source};
    use ProxySelector as S;
    use TaggedNodeCondition::{HasTag, Node};

    // (A && (B || !C)) || (!A && C)
    let selector = S::Any(vec![
        S::All(vec![
            S::Atom(Node(Source(SourceId(1)))),
            S::Any(vec![
                S::Atom(Node(Region("HK".into()))),
                S::Not(Box::new(S::Atom(HasTag(TagId(7))))),
            ]),
        ]),
        S::All(vec![
            S::Not(Box::new(S::Atom(Node(Source(SourceId(1)))))),
            S::Atom(HasTag(TagId(7))),
        ]),
    ]);
    let restored: ProxySelector = from_value(to_value(&selector).unwrap()).unwrap();
    assert_eq!(restored, selector);
    let compiled = restored.compile().unwrap();
    for bits in 0..8 {
        let (a, b, c) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
        let node = SelectorInput {
            source: Some(SourceId(if a { 1 } else { 2 })),
            region: b.then_some("HK"),
            tags: if c { &[TagId(7)] } else { &[] },
            ..input("节点")
        };
        assert_eq!(compiled.matches(&node), (a && (b || !c)) || (!a && c), "input {bits:03b}");
    }
}

#[test]
fn empty_groups_and_short_circuit_have_boolean_semantics() {
    use Selector::{All, Any, Atom, Not};
    let never = |_: &bool| -> bool { panic!("reached a skipped branch") };
    assert!(All(vec![]).matches(&never));
    assert!(!Any(vec![]).matches(&never));
    assert!(Any(vec![All(vec![]), Atom(false)]).matches(&never));
    assert!(!All(vec![Any(vec![]), Atom(true)]).matches(&never));
    assert!(Not(Box::new(Not(Box::new(Atom(true))))).matches(&|value| *value));
}

#[test]
fn exclusion_and_tagging_share_name_and_derived_region_semantics() {
    let exclude = ExcludeSelector::All(vec![
        ExcludeSelector::Atom(ExcludeCondition::Region("HK".into())),
        ExcludeSelector::Atom(ExcludeCondition::Name(StringMatch::StartsWith("A-".into()))),
        ExcludeSelector::Atom(ExcludeCondition::Name(StringMatch::Contains("[HK]".into()))),
        ExcludeSelector::Atom(ExcludeCondition::Name(StringMatch::EndsWith("01".into()))),
    ]);
    let tag = TagSelector::All(vec![
        from_value(to_value(&exclude).unwrap()).unwrap(),
        TagSelector::Atom(NodeCondition::IsCustom),
    ]);
    let exclude = exclude.compile().unwrap();
    let tag = tag.compile().unwrap();
    let mut node = input("A-[HK]-01");
    assert!(!exclude.matches(&node));
    node.region = Some("HK");
    assert!(exclude.matches(&node));
    assert!(!tag.matches(&node));
    node.source = None;
    assert!(tag.matches(&node));
    for name in ["B-[HK]-01", "A-HK-01", "A-[HK]-02"] {
        node.name = name;
        assert!(!exclude.matches(&node));
        assert!(!tag.matches(&node));
    }
}

#[test]
fn regex_is_prepared_before_matching_even_in_short_circuited_branches() {
    let regex = |pattern: &str, case_insensitive| {
        TagSelector::Atom(NodeCondition::Name(StringMatch::Regex {
            pattern: pattern.into(),
            case_insensitive,
        }))
    };
    let selector = regex(r"^hk\s+\d+$", true);
    let compiled = selector.compile().unwrap();
    assert!(compiled.matches(&input("HK 01")));
    assert!(!compiled.matches(&input("HK 01 A")));
    assert!(!regex("hk", false).compile().unwrap().matches(&input("HK")));

    let invalid = TagSelector::Any(vec![TagSelector::All(vec![]), TagSelector::Not(Box::new(regex("private[", false)))]);
    let Err(error) = invalid.compile() else {
        panic!("invalid regex accepted")
    };
    assert_eq!(error.path, "/args/1/args");
    assert_eq!(error.to_string(), "invalid regular expression at selector/args/1/args");
    assert!(!error.to_string().contains("private"));
    let json = to_value(&invalid).unwrap();
    assert_eq!(json.pointer(&error.path).unwrap()["op"], "atom");
}

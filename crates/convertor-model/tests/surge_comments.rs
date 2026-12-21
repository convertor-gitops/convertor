//! Surge 原文注释和空白测试：直接往返、JSON 中转以及局部编辑都比较完整字符串。
use convertor_model::client_profile::{SectionEntry, SurgeProfile};
use convertor_model::profile::{Entry, PolicyRef, ProxyProtocol, RuleOption};

const MARKERS: [&str; 3] = ["#", ";", "//"];

fn roundtrip(input: &str) -> SurgeProfile {
    let doc = SurgeProfile::decode(input).unwrap();
    assert_eq!(doc.encode().unwrap(), input);
    let json = serde_json::to_string(&doc).unwrap();
    let restored: SurgeProfile = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.encode().unwrap(), input);
    restored
}

#[test]
fn comment_matrix_preserves_syntax_and_binds_comments_to_the_right_fields() {
    let mut cases = 0;
    for marker in MARKERS {
        for gap in [" ", "    ", "\t", "  \t "] {
            for eol in ["\n", "\r\n"] {
                for tail in ["", "\n", "\r\n", "\n\n", " \t\r\n\n"] {
                    check_comments(marker, gap, eol, tail);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 120);
}

fn check_comments(marker: &str, gap: &str, eol: &str, tail: &str) {
    let comment = format!("{marker} 中文 # text ; with \" and //   ");
    let mut input = [
        format!("#!MANAGED-CONFIG https://example.test/file?id=1#token interval=120{gap}{comment}"),
        format!("  {comment}"),
        String::new(),
        "\t  ".into(),
        String::new(),
        format!(" [General]{gap}{comment}"),
        format!("dns-server = system{gap}{comment}"),
        format!("  {comment}"),
        "[Proxy]".into(),
        format!("   {comment}"),
        "\t ".into(),
        format!(r#"n=trojan,example.org,443,password="a \" # ; // b"{gap}{comment}"#),
        format!("#!include https://cdn.example/test#foo, a.dconf{gap}{comment}"),
        "[Proxy Group]".into(),
        format!("组=select,n,DIRECT{gap}{comment}"),
        format!("[Ruleset A]{gap}{comment}"),
        format!("DOMAIN-KEYWORD,abc{gap}{comment}"),
        format!("[Other]{gap}{comment}"),
        format!("line = abc{gap}{comment}"),
        comment.clone(),
        "[Rule]".into(),
        format!("RULE-SET,https://example.org/abc#fragment,组{gap}{comment}"),
        format!("DOMAIN,a.example,组{gap}{comment}"),
        format!("FINAL,DIRECT{gap}{comment}"),
    ]
    .join(eol);
    input.push_str(tail);
    let mut doc = roundtrip(&input);
    let fat = doc.to_profile();
    assert_eq!(fat.proxies.len(), 4);
    assert_eq!(fat.proxies[0], Entry::Comment(format!("   {comment}")));
    assert_eq!(fat.proxies[1], Entry::Comment("\t ".into()));
    assert_eq!(fat.rules.iter().filter_map(Entry::item).count(), 3);
    if tail.ends_with("\n\n") {
        assert_eq!(fat.rules[3..], [Entry::Comment(String::new())]);
    } else {
        assert_eq!(fat.rules.len(), 3);
    }
    doc.apply_profile(fat).unwrap();
    assert_eq!(doc.encode().unwrap(), input);
    let header = doc.header.as_ref().unwrap();
    assert_eq!(header.managed_config.as_str(), "https://example.test/file?id=1#token");
    assert_eq!(header.comment.as_ref(), Some(&comment));
    assert_eq!(doc.proxies[0], SectionEntry::Comment(format!("   {comment}")));
    assert_eq!(doc.proxies[1], SectionEntry::Blank("\t ".into()));
    let proxy = doc.proxies[2].item().unwrap();
    assert_eq!(proxy.comment.as_ref(), Some(&comment));
    let ProxyProtocol::Trojan(trojan) = &proxy.protocol else { panic!() };
    assert_eq!(trojan.password, "a \" # ; // b");
    let SectionEntry::Provider(provider) = &doc.proxies[3] else {
        panic!()
    };
    assert_eq!(provider.comment.as_ref(), Some(&comment));
    assert_eq!(doc.proxy_groups[0].item().unwrap().comment.as_ref(), Some(&comment));
    assert_eq!(doc.rule_providers[0].rules[0].item().unwrap().comment.as_ref(), Some(&comment));
    assert_eq!(doc.rules[0].item().unwrap().comment.as_ref(), Some(&comment));
    let SectionEntry::Item(rule) = &mut doc.rules[1] else { panic!() };
    rule.target = PolicyRef::Named("新组".into());
    assert_eq!(doc.encode().unwrap(), input.replace("DOMAIN,a.example,组", "DOMAIN,a.example,新组"));
}

#[test]
fn markers_without_leading_whitespace_belong_to_the_value() {
    for suffix in ["#X", ";Y", "//Z"] {
        let doc = roundtrip(&format!("[Rule]\nDOMAIN,x.example,DIRECT{suffix}"));
        let rule = doc.rules[0].item().unwrap();
        assert!(rule.comment.is_none());
        assert_eq!(rule.target.name(), format!("DIRECT{suffix}"));
    }
}

#[test]
fn blank_lines_whitespace_and_eof_are_significant() {
    for text in [
        "\n\n",
        " \t  \r\n\r\n",
        "\u{feff}  // start\n\n  # abc\r\n\t; foo\n",
        "[Rule]\n\n\n  \n",
        "[Rule]\nFINAL,DIRECT\n\n\n",
        "[Rule]\nFINAL,DIRECT\n \t",
        "[Rule]\nFINAL,DIRECT\r\n\r\n",
    ] {
        roundtrip(text);
    }
}

#[test]
fn renaming_a_section_only_replaces_the_name_inside_the_brackets() {
    for marker in MARKERS {
        let input = format!("  [rUlEsEt \t A  ]   {marker} A [keep]  \r\nDOMAIN,x.example\n\t[ Other ]\t{marker} Other\nx = 1");
        let mut doc = roundtrip(&input);
        doc.rule_providers[0].name = "新名称".into();
        doc.other_sections[0].name = "other".into();
        let expected = input.replace(" A  ]", " 新名称  ]").replace("[ Other ]", "[ other ]");
        let actual = doc.encode().unwrap();
        assert_eq!(actual, expected);
        let restored = roundtrip(&actual);
        assert_eq!(restored.rule_providers[0].name, "新名称");
        assert_eq!(restored.other_sections[0].name, "other");
    }
}

#[test]
fn changing_the_number_of_rule_options_preserves_indent_commas_and_comment_gap() {
    for sep in [",", ", ", " ,\t"] {
        let input = format!("[Rule]\n  DOMAIN{sep}x.example{sep}DIRECT    ; 说明  \n");
        let mut doc = roundtrip(&input);
        let SectionEntry::Item(rule) = &mut doc.rules[0] else { panic!() };
        rule.options.push(RuleOption::NoResolve);
        let output = doc.encode().unwrap();
        assert_eq!(output, input.replace("DIRECT", &format!("DIRECT{sep}no-resolve")));
        let mut restored = roundtrip(&output);
        let SectionEntry::Item(rule) = &mut restored.rules[0] else {
            panic!()
        };
        rule.options.clear();
        assert_eq!(restored.encode().unwrap(), input);
    }
}

#[test]
fn newly_written_whitespace_before_markers_is_quoted_and_roundtrips() {
    for gap in ["\t", " \t", "\u{2003}", " "] {
        for marker in MARKERS {
            let input = "[Rule]\nDOMAIN,x.example,DIRECT    # real\n";
            let mut doc = roundtrip(input);
            let name = format!("node{gap}{marker}x");
            let SectionEntry::Item(rule) = &mut doc.rules[0] else { panic!() };
            rule.target = PolicyRef::Named(name.clone());
            let output = doc.encode().unwrap();
            assert_eq!(output, input.replace("DIRECT", &format!("\"{name}\"")));
            let restored = roundtrip(&output);
            let rule = restored.rules[0].item().unwrap();
            assert_eq!(rule.target.name(), name);
            assert_eq!(rule.comment.as_deref(), Some("# real"));
        }
    }
}

#[test]
fn group_members_and_named_options_preserve_unaffected_cells() {
    let input = "[Proxy Group]\r\n\tG  =  url-test, A, InTerVal = 0060, url = \"https://test.example\" \t // group  \r\n";
    let mut doc = roundtrip(input);
    let SectionEntry::Item(group) = &mut doc.proxy_groups[0] else {
        panic!()
    };
    group.members.push(PolicyRef::Named("B".into()));
    group.options.timeout = Some(10);
    let output = doc.encode().unwrap();
    assert_eq!(output, input.replace(", A,", ", A, B,").replace(" \t //", ", timeout = 10 \t //"));
    let mut edited = roundtrip(&output);
    let SectionEntry::Item(group) = &mut edited.proxy_groups[0] else {
        panic!()
    };
    group.options.interval = None;
    group.members.pop();
    assert_eq!(edited.encode().unwrap(), output.replace(", B, InTerVal = 0060", ""));
}

#[test]
fn new_options_do_not_consume_the_comment_gap_after_an_empty_value() {
    let input = "[Proxy]\n  n=http,example.org,80,password=   ; empty password\n";
    let mut doc = roundtrip(input);
    let SectionEntry::Item(node) = &mut doc.proxies[0] else { panic!() };
    let ProxyProtocol::Http(http) = &mut node.protocol else { panic!() };
    http.username = Some("user".into());
    let output = doc.encode().unwrap();
    assert_eq!(output, input.replace("password=", "password=,username=user"));
    assert_eq!(roundtrip(&output).proxies, doc.proxies);
}

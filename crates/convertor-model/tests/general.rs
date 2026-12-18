use convertor_model::client_profile::{MihomoGeneral, ShadowrocketGeneral, SurgeGeneral};
use serde_json::{from_value, json, to_value};

#[test]
fn surge_general_contains_only_the_section() {
    let general = SurgeGeneral::default();
    assert_eq!(general.encode(), "[General]\n");
    assert_eq!(to_value(&general).unwrap(), json!({}));
    assert!(from_value::<SurgeGeneral>(json!({"managed_config":"https://example.com"})).is_err());
}

#[test]
fn shadowrocket_update_url_is_inside_general() {
    let url = "https://example.com/config?client=shadowrocket&plan=a_B-0";
    let general = ShadowrocketGeneral::minimal(url).unwrap();
    assert_eq!(general.encode(), format!("[General]\nupdate-url = {url}\n"));
    assert_eq!(to_value(&general).unwrap(), json!({"update_url":url}));
}

#[test]
fn mihomo_needs_only_the_mixed_port() {
    let general = MihomoGeneral::default();
    assert_eq!(general.encode(), "mixed-port: 7890\n");
    assert_eq!(to_value(&general).unwrap(), json!({}));
    assert_eq!(from_value::<MihomoGeneral>(json!({})).unwrap(), general);
}

#[test]
fn mihomo_serializes_explicit_ports_and_rejects_disabled_inbound() {
    let value = json!({"mixed_port":1080});
    let general: MihomoGeneral = from_value(value.clone()).unwrap();
    assert_eq!(general.encode(), "mixed-port: 1080\n");
    assert_eq!(to_value(general).unwrap(), value);
    assert!(from_value::<MihomoGeneral>(json!({"mixed_port":0})).is_err());
}

#[test]
fn reject_incomplete_or_cross_client_general_settings() {
    assert!(from_value::<ShadowrocketGeneral>(json!({})).is_err());
    assert!(from_value::<SurgeGeneral>(json!({"update_url":"https://another.example"})).is_err());
    assert!(from_value::<ShadowrocketGeneral>(json!({"update_url":"https://example.com", "mixed_port":7890})).is_err());
    assert!(from_value::<MihomoGeneral>(json!({"update_url":"https://example.com"})).is_err());
}

#[test]
fn managed_links_must_be_single_line_http_urls() {
    for url in [
        "",
        "/config",
        "https:example.com",
        "https:///example.com",
        "file:///config",
        "https://example.com/\n[Rule]",
        "https://example.com/ interval=60",
    ] {
        assert!(ShadowrocketGeneral::minimal(url).is_err());
        assert!(from_value::<ShadowrocketGeneral>(json!({"update_url":url})).is_err());
    }
}

#[test]
fn debug_shows_the_configured_url_but_errors_do_not_echo_input() {
    let url = "https://example.com/config?plan=private-plan";
    let general = ShadowrocketGeneral::minimal(url).unwrap();
    assert!(format!("{general:?}").contains(url));
    let error = ShadowrocketGeneral::minimal(&format!("{url}\n")).unwrap_err();
    assert!(!error.to_string().contains("private-plan"));
}

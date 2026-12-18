//! Mihomo 具名供应的键是资源名称，type 和 payload 与其他参数处于同一层。
use super::{Object, Result, invalid, policy, proxy, read_value, write_value};
use crate::client_profile::entries::Native;
use crate::client_profile::ini::{Kind, Tokens};
use crate::profile::{NamedProvider, PolicyRef, Proxy, ProxyProvider, RuleProvider, RuleSetItem};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn keep_extra(map: &mut Object, known: &[&str]) {
    let mut extra = Object::new();
    map.retain(|k, v| {
        if known.contains(&k.as_str()) {
            true
        } else {
            extra.insert(k.clone(), v.clone());
            false
        }
    });
    if !extra.is_empty() {
        map.insert("extra".into(), Value::Object(extra));
    }
}
fn restore_extra(map: &mut Object) -> Result<()> {
    if let Some(Value::Object(extra)) = map.remove("extra") {
        for (key, value) in extra {
            if map.insert(key, value).is_some() {
                return Err(invalid("duplicate provider extension"));
            }
        }
    }
    Ok(())
}
fn ref_in(map: &mut Object, key: &str) -> Result<()> {
    if let Some(value) = map.get_mut(key) {
        *value = write_value(&policy(value)?)?;
    }
    Ok(())
}
fn ref_out(map: &mut Object, key: &str) -> Result<()> {
    if let Some(value) = map.get_mut(key) {
        let p: PolicyRef = read_value(value.take(), "invalid provider policy")?;
        *value = p.name().into();
    }
    Ok(())
}

fn decode_payload(source: &mut Object, behavior: Option<&str>, unknown: &mut Vec<(usize, Value)>) -> Result<()> {
    let Some(Value::Array(items)) = source.get_mut("payload") else {
        return Ok(());
    };
    if !matches!(behavior, None | Some("classical")) {
        return Ok(());
    }
    for (index, item) in std::mem::take(items).into_iter().enumerate() {
        let parsed = match behavior {
            None => proxy::decode(&item)?.map(|node| write_value(&node)).transpose()?,
            Some(_) => {
                let text = item.as_str().ok_or_else(|| invalid("expected a classical rule"))?;
                let tokens = Tokens::parse(text, Kind::Rule).map_err(invalid)?;
                RuleSetItem::read(&tokens.fields).map_err(invalid)?.map(|rule| json!({"item":rule}))
            }
        };
        match parsed {
            Some(v) => items.push(v),
            None => unknown.push((index, item)),
        }
    }
    Ok(())
}

fn encode_payload(source: &mut Object, behavior: Option<&str>) -> Result<()> {
    let Some(Value::Array(items)) = source.get_mut("payload") else {
        return Ok(());
    };
    for item in items {
        *item = match behavior {
            None => {
                let node: Proxy = read_value(item.take(), "resolve inline proxy references before encoding")?;
                proxy::encode(&node)?
            }
            Some("classical") => {
                let row: RuleSetItem = read_value(item["item"].take(), "expected a direct rule set item")?;
                let fields = row.fields().map_err(invalid)?;
                Value::String(fields.compact_rule())
            }
            _ => continue,
        };
    }
    Ok(())
}

const HEALTH: &[&str] = &["enable", "url", "interval", "lazy", "timeout", "expected-status"];
const OVERRIDES: &[&str] = &[
    "additional-prefix",
    "additional-suffix",
    "proxy-name",
    "tfo",
    "mptcp",
    "udp",
    "udp-over-tcp",
    "up",
    "down",
    "skip-cert-verify",
    "name-cert-verify",
    "dialer-proxy",
    "interface-name",
    "routing-mark",
    "ip-version",
    "override-expr",
];
const PROXY: &[&str] = &[
    "age-secret-key",
    "health-check",
    "override",
    "filter",
    "exclude-filter",
    "exclude-type",
    "sources",
];
const RULE: &[&str] = &["behavior", "format", "path-in-bundle", "sources"];

pub(super) fn decode<P: DeserializeOwned>(
    name: String,
    mut map: Object,
    is_rule: bool,
    unknown: &mut Vec<(usize, Value)>,
) -> Result<NamedProvider<P>> {
    let mut source = Object::new();
    let kind = map
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("missing provider type"))?;
    let keys: &[&str] = match kind {
        "http" => &["type", "url", "path", "interval", "size-limit", "header", "proxy", "payload"],
        "file" => &["type", "path", "interval", "payload"],
        "inline" => &["type", "payload"],
        _ => return Err(invalid("unknown provider type")),
    };
    for key in keys {
        if let Some(v) = map.remove(*key) {
            source.insert((*key).into(), v);
        }
    }
    ref_in(&mut source, "proxy")?;
    if let Some(Value::Object(headers)) = source.get_mut("header") {
        for value in headers.values_mut() {
            if value.is_string() {
                *value = Value::Array(vec![value.take()]);
            }
        }
    }
    if is_rule {
        map.entry("behavior").or_insert(json!("classical"));
    }
    decode_payload(&mut source, map.get("behavior").and_then(Value::as_str), unknown)?;
    if let Some(Value::Object(over)) = map.get_mut("override") {
        ref_in(over, "dialer-proxy")?;
        keep_extra(over, OVERRIDES);
    }
    if let Some(Value::Object(check)) = map.get_mut("health-check") {
        keep_extra(check, HEALTH);
    }
    if map.contains_key("sources") {
        return Err(invalid("reserved provider extension"));
    }
    map.insert("sources".into(), Value::Array(vec![Value::Object(source)]));
    keep_extra(&mut map, if is_rule { RULE } else { PROXY });
    Ok(NamedProvider {
        name,
        provider: read_value(Value::Object(map), "invalid provider declaration")?,
    })
}

fn encode<P: Serialize>(provider: &P) -> Result<Value> {
    let mut value = write_value(provider)?;
    let map = value.as_object_mut().ok_or_else(|| invalid("invalid provider"))?;
    let Some(Value::Array(mut sources)) = map.remove("sources") else {
        return Err(invalid("missing provider sources"));
    };
    let [Value::Object(source)] = &mut sources[..] else {
        return Err(invalid("Mihomo requires one source per named provider"));
    };
    ref_out(source, "proxy")?;
    restore_extra(source)?;
    encode_payload(source, map.get("behavior").and_then(Value::as_str))?;
    if let Some(Value::Object(over)) = map.get_mut("override") {
        ref_out(over, "dialer-proxy")?;
        restore_extra(over)?;
    }
    if let Some(Value::Object(check)) = map.get_mut("health-check") {
        restore_extra(check)?;
    }
    restore_extra(map)?;
    for (key, v) in std::mem::take(source) {
        if map.insert(key, v).is_some() {
            return Err(invalid("conflicting provider option"));
        }
    }
    Ok(value)
}

pub(super) fn proxies(items: &[NamedProvider<ProxyProvider>]) -> Result<Value> {
    named(items)
}
pub(super) fn rules(items: &[NamedProvider<RuleProvider>]) -> Result<Value> {
    named(items)
}
fn named<P: Serialize>(items: &[NamedProvider<P>]) -> Result<Value> {
    let mut map = Object::new();
    for entry in items {
        if map.insert(entry.name.clone(), encode(&entry.provider)?).is_some() {
            return Err(invalid("duplicate provider name"));
        }
    }
    Ok(Value::Object(map))
}

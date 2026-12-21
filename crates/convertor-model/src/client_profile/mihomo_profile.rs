mod general;
mod provider;
mod proxy;
mod yaml;

pub use general::MihomoGeneral;

use super::entries::{Native, main_rule};
use super::ini::{Kind, Style, Tokens};
use crate::profile::{ClientType, Entry, ExtraFields, PolicyRef, Profile, Proxy, ProxyGroup, ProxyProvider, Rule, RuleProvider};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Mihomo 文档。具名供应和直接定义分开保存，保持各自的声明顺序。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct MihomoProfile {
    /// 已启用的混合端口。缺省、空值和显式关闭时为 None，原始写法留在布局中。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general: Option<MihomoGeneral>,
    /// 直接声明的节点。
    #[serde(default)]
    pub proxies: Vec<Proxy>,
    /// 独立的 `proxy-providers`，通过组的 `use` 引用。
    #[serde(default, with = "crate::profile::named_providers")]
    pub proxy_providers: Vec<ProxyProvider>,
    /// 直接声明的策略组。
    #[serde(default)]
    pub proxy_groups: Vec<ProxyGroup>,
    /// 独立的 `rule-providers`，通过主规则的 `RULE-SET` 引用。
    #[serde(default, with = "crate::profile::named_providers")]
    pub rule_providers: Vec<RuleProvider>,
    /// 有目标的主规则，按匹配顺序排列。
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// 未参与编排的 YAML 顶层键（包括 DNS、TUN 和控制器设置）。
    #[serde(default, skip_serializing_if = "ExtraFields::is_empty")]
    pub extra: ExtraFields,
    /// 原生键序、标量排版、注释以及未识别条目的位置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<MihomoLayout>,
}

impl Default for MihomoProfile {
    fn default() -> Self {
        Self {
            general: Some(MihomoGeneral::default()),
            proxies: vec![],
            proxy_providers: vec![],
            proxy_groups: vec![],
            rule_providers: vec![],
            rules: vec![],
            extra: ExtraFields::default(),
            layout: None,
        }
    }
}

type Object = serde_json::Map<String, Value>;
type Result<T> = std::result::Result<T, MihomoCodecError>;

/// 原生 YAML 错误，错误内容不包含凭据、URL 或节点原文。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{prefix}{reason}", prefix = .line.map(|n| format!("Mihomo line {n}: ")).unwrap_or_default())]
pub struct MihomoCodecError {
    /// YAML 解析阶段可用的物理行号，从 1 开始。
    pub line: Option<usize>,
    /// 失败原因。
    pub reason: &'static str,
}

impl MihomoCodecError {
    fn at(line: usize, reason: &'static str) -> Self {
        Self { line: Some(line), reason }
    }
}

impl From<&'static str> for MihomoCodecError {
    fn from(reason: &'static str) -> Self {
        Self { line: None, reason }
    }
}

fn read_value<T: serde::de::DeserializeOwned>(value: Value, reason: &'static str) -> Result<T> {
    serde_json::from_value(value).map_err(|_| reason.into())
}
fn write_value<T: Serialize>(value: &T) -> Result<Value> {
    serde_json::to_value(value).map_err(|_| "unable to map model fields".into())
}
fn take_string(map: &mut Object, key: &str) -> Result<String> {
    match map.remove(key) {
        Some(Value::String(text)) => Ok(text),
        Some(Value::Number(number)) => Ok(number.to_string()),
        _ => Err("missing or invalid name".into()),
    }
}
fn policy(value: &Value) -> Result<PolicyRef> {
    Ok(PolicyRef::from_name(
        ClientType::Mihomo,
        value.as_str().ok_or("invalid policy reference")?,
    ))
}

/// 仅参与原生往返。不能识别的协议、组策略或规则仍留在原来的列表位置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MihomoLayout {
    document: yaml::Document,
    unknown: std::collections::BTreeMap<String, Vec<(usize, Value)>>,
    rule_styles: Vec<Style>,
}

impl MihomoLayout {
    fn remove_rule_slots(&mut self, removed: &[bool]) {
        let mut slots = removed.iter().copied();
        self.rule_styles.retain(|_| !slots.next().unwrap_or(false));
        // 原生索引含未识别规则，Fat Profile 的索引只计入已解析的声明。
        if let Some(entries) = self.unknown.get_mut("rules") {
            let mut skipped = 0;
            let mut slots = removed.iter().enumerate().peekable();
            for (unknown_before, (index, _)) in entries.iter_mut().enumerate() {
                while let Some((_, deleted)) = slots.next_if(|(i, _)| *i < index.saturating_sub(unknown_before)) {
                    skipped += usize::from(*deleted);
                }
                *index = index.saturating_sub(skipped);
            }
        }
    }

    /// 查看未参与编排的原生条目，索引对应原始列表或具名供应的声明顺序。
    pub fn unmodeled(&self, section: &str) -> &[(usize, Value)] {
        self.unknown.get(section).map_or(&[], Vec::as_slice)
    }

    /// 查看某份节点或规则供应中未建模的内联或备用条目。
    pub fn unmodeled_payload(&self, section: &str, name: &str) -> &[(usize, Value)] {
        self.unmodeled(&format!("{section}/{name}/payload"))
    }

    fn list<T>(&mut self, map: &mut Object, key: &str, mut read: impl FnMut(&Value) -> Result<Option<T>>) -> Result<Vec<T>> {
        let mut result = Vec::new();
        let Some(list) = map.remove(key) else { return Ok(result) };
        if list.is_null() {
            return Ok(result);
        }
        let Value::Array(list) = list else {
            return Err("expected a sequence".into());
        };
        for (index, row) in list.into_iter().enumerate() {
            match read(&row)? {
                Some(v) => result.push(v),
                None => self.unknown.entry(key.into()).or_default().push((index, row)),
            }
        }
        Ok(result)
    }

    fn named<T: serde::de::DeserializeOwned>(&mut self, map: &mut Object, key: &str, is_rule: bool) -> Result<Vec<T>> {
        let mut result = Vec::new();
        let Some(entries) = map.remove(key) else { return Ok(result) };
        if entries.is_null() {
            return Ok(result);
        }
        let Value::Object(mut entries) = entries else {
            return Err("expected a provider mapping".into());
        };
        for (index, name) in self.document.keys(key).into_iter().enumerate() {
            let Some(Value::Object(resource)) = entries.remove(&name) else {
                return Err("invalid provider".into());
            };
            let unsupported =
                |field: &str, known: &[&str]| resource.get(field).and_then(Value::as_str).is_some_and(|s| !known.contains(&s));
            if unsupported("type", &["http", "file", "inline"]) || is_rule && unsupported("behavior", &["classical", "domain", "ipcidr"]) {
                self.unknown.entry(key.into()).or_default().push((index, Value::Object(resource)));
                continue;
            }
            let mut unknown = vec![];
            let provider = provider::decode(&name, resource, is_rule, &mut unknown)?;
            if !unknown.is_empty() {
                self.unknown.insert(format!("{key}/{name}/payload"), unknown);
            }
            result.push(provider);
        }
        Ok(result)
    }

    fn restore_providers(&self, field: &str, value: &mut Value) -> Result<()> {
        let Some(map) = value.as_object_mut() else { return Ok(()) };
        for (name, provider) in map.iter_mut() {
            if let Some(Value::Array(payload)) = provider.get_mut("payload") {
                for (index, row) in self.unmodeled_payload(field, name) {
                    payload.insert((*index).min(payload.len()), row.clone());
                }
            }
        }
        let keys = self.document.keys(field);
        for (index, entry) in self.unmodeled(field) {
            let name = keys.get(*index).ok_or("invalid provider position")?;
            if map.insert(name.clone(), entry.clone()).is_some() {
                return Err("duplicate provider name".into());
            }
        }
        Ok(())
    }
}

fn read_rule(value: &Value) -> Result<Option<(Rule, Style)>> {
    let Some(text) = value.as_str() else { return Ok(None) };
    let tokens = Tokens::parse(text, Kind::Rule)?;
    let Some(rule) = main_rule(&tokens.fields, ClientType::Mihomo)? else {
        return Ok(None);
    };
    let style = tokens.style(&rule.fields()?)?;
    Ok(Some((rule, style)))
}

fn encode_rule(rule: &Rule, style: Option<&Style>) -> Result<Value> {
    let mut fields = rule.fields()?;
    if fields.args[0] == "FINAL" {
        fields.args[0] = "MATCH".into();
    }
    let text = if let Some(style) = style {
        fields.render(Some(style))
    } else {
        fields.compact_rule()
    };
    Ok(text.into())
}

impl MihomoProfile {
    /// 从原生 YAML 解析节点、策略组、具名供应、分流规则和入站端口。只处理传入的文本。
    pub fn decode(input: &str) -> Result<Self> {
        let (document, mut value) = yaml::parse(input)?;
        document.templates(&mut value, true)?;
        let mut layout = MihomoLayout {
            document,
            unknown: Default::default(),
            rule_styles: vec![],
        };
        let Value::Object(mut map) = value else {
            return Err("expected mapping".into());
        };
        let general = if let Some(port) = map.remove("mixed-port").filter(|v| !v.is_null()) {
            let port = port
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| port.to_string())
                .parse::<u16>()
                .map_err(|_| "invalid mixed-port")?;
            std::num::NonZeroU16::new(port).map(|mixed_port| MihomoGeneral { mixed_port })
        } else {
            None
        };
        let proxies = layout.list(&mut map, "proxies", proxy::decode)?;
        let proxy_groups = layout.list(&mut map, "proxy-groups", proxy::group)?;
        let proxy_providers = layout.named(&mut map, "proxy-providers", false)?;
        let rule_providers = layout.named(&mut map, "rule-providers", true)?;
        let (rules, styles) = layout.list(&mut map, "rules", read_rule)?.into_iter().unzip();
        layout.rule_styles = styles;
        let mut doc = Self {
            general,
            proxies,
            proxy_groups,
            proxy_providers,
            rule_providers,
            rules,
            extra: map.into_iter().collect(),
            layout: Some(layout),
        };
        let projected = doc.project()?;
        doc.layout.as_mut().unwrap().document.bind(&projected);
        Ok(doc)
    }

    fn project(&self) -> Result<Value> {
        let mut map: Object = self.extra.clone().into_iter().collect();
        let has = |key: &str| self.layout.as_ref().is_some_and(|l| l.document.contains(key));
        if let Some(general) = &self.general {
            map.insert("mixed-port".into(), json!(general.mixed_port));
        } else if has("mixed-port") {
            map.insert("mixed-port".into(), json!(0));
        }
        let mut insert = |key: &str, mut values: Vec<Value>| {
            if let Some(layout) = &self.layout {
                for (index, v) in layout.unmodeled(key) {
                    values.insert((*index).min(values.len()), v.clone());
                }
            }
            if !values.is_empty() || has(key) {
                map.insert(key.into(), Value::Array(values));
            }
        };
        insert("proxies", self.proxies.iter().map(proxy::encode).collect::<Result<_>>()?);
        insert(
            "proxy-groups",
            self.proxy_groups.iter().map(proxy::encode_group).collect::<Result<_>>()?,
        );
        insert(
            "rules",
            self.rules
                .iter()
                .enumerate()
                .map(|(i, r)| encode_rule(r, self.layout.as_ref().and_then(|l| l.rule_styles.get(i))))
                .collect::<Result<_>>()?,
        );
        if !self.proxy_providers.is_empty() || has("proxy-providers") {
            map.insert("proxy-providers".into(), provider::named(&self.proxy_providers, |p| &p.name)?);
        }
        if !self.rule_providers.is_empty() || has("rule-providers") {
            map.insert("rule-providers".into(), provider::named(&self.rule_providers, RuleProvider::name)?);
        }
        let mut projected = Value::Object(map);
        if let Some(layout) = &self.layout {
            for field in ["proxy-providers", "rule-providers"] {
                if let Some(providers) = projected.get_mut(field) {
                    layout.restore_providers(field, providers)?;
                }
            }
            layout.document.templates(&mut projected, false)?;
        }
        Ok(projected)
    }

    /// 从当前字段写回原生 YAML。对新建文档，使用按段排列的 YAML 与流式条目。
    pub fn encode(&self) -> Result<String> {
        let value = self.project()?;
        if let Some(layout) = &self.layout {
            // 新增或重排供应时按声明顺序写出，不能使用 JSON 对象的字典序。
            let mut ordered = std::collections::BTreeMap::new();
            for (field, mut names) in [
                (
                    "proxy-providers",
                    self.proxy_providers.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
                ),
                ("rule-providers", self.rule_providers.iter().map(RuleProvider::name).collect()),
            ] {
                let keys = layout.document.keys(field);
                for (index, _) in layout.unmodeled(field) {
                    if let Some(k) = keys.get(*index) {
                        names.insert((*index).min(names.len()), k);
                    }
                }
                if !names.is_empty() && names != keys {
                    let fields = names
                        .iter()
                        .map(|k| format!("{}: {}", json!(k), value[field][*k]))
                        .collect::<Vec<_>>();
                    ordered.insert(field, format!("{{{}}}", fields.join(", ")));
                }
            }
            return Ok(layout.document.write(&value, &ordered));
        }
        let mut out = String::new();
        for (k, v) in value.as_object().unwrap() {
            if matches!(k.as_str(), "proxy-providers" | "rule-providers") {
                out.push_str(&format!("{k}:\n"));
                let names = if k == "proxy-providers" {
                    self.proxy_providers.iter().map(|p| p.name.as_str()).collect::<Vec<_>>()
                } else {
                    self.rule_providers.iter().map(RuleProvider::name).collect()
                };
                for name in names {
                    out.push_str(&format!("  {}: {}\n", json!(name), v[name]));
                }
            } else {
                out.push_str(&format!(
                    "{}: {v}\n",
                    if k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                        k.clone()
                    } else {
                        json!(k).to_string()
                    }
                ));
            }
        }
        Ok(out)
    }

    /// 提取本次文档中 Convertor 参与编排的所有声明，不包含宿主设置。
    pub fn to_profile(&self) -> Profile {
        Profile {
            proxies: self.proxies.iter().cloned().map(Entry::Item).collect(),
            proxy_groups: self.proxy_groups.iter().cloned().map(Entry::Item).collect(),
            rules: self.rules.iter().cloned().map(Entry::Item).collect(),
            proxy_providers: self.proxy_providers.clone(),
            rule_providers: self.rule_providers.clone(),
            policy_providers: vec![],
        }
    }

    /// 写回已装配的声明，保留此文档的宿主信息和 YAML 注释。
    /// 来自其他格式的节点和组行尾注释没有对应的 YAML 字段。
    pub fn apply_profile(&mut self, profile: Profile) -> Result<()> {
        if !profile.policy_providers.is_empty() {
            return Err("assemble group providers before writing Mihomo".into());
        }
        let mut proxies = super::direct_items(profile.proxies)?;
        let mut proxy_groups = super::direct_items(profile.proxy_groups)?;
        let rules = super::direct_items(profile.rules)?;
        for node in &mut proxies {
            node.comment = None;
        }
        for group in &mut proxy_groups {
            group.comment = None;
        }
        if let Some(layout) = &mut self.layout
            && self.rules.len() > rules.len()
        {
            layout.remove_rule_slots(&super::removed_slots(self.rules.iter(), rules.iter()));
        }
        self.proxies = proxies;
        self.proxy_groups = proxy_groups;
        self.rules = rules;
        self.proxy_providers = profile.proxy_providers;
        self.rule_providers = profile.rule_providers;
        Ok(())
    }
}
impl std::str::FromStr for MihomoProfile {
    type Err = MihomoCodecError;
    fn from_str(input: &str) -> Result<Self> {
        Self::decode(input)
    }
}

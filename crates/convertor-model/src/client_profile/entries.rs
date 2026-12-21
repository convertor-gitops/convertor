//! 行式配置的节点、组和规则，以及 Mihomo YAML 中的规则标量。
use super::ini::{Fields, Kind, Result};
use crate::profile::*;
use std::collections::BTreeMap;

pub(super) fn resource(value: &str) -> Result<ExternalResource> {
    if value.is_empty() {
        return Err("missing resource");
    }
    if value.contains("://") {
        return Ok(ExternalResource::Http(
            value.to_owned().try_into().map_err(|_| "invalid resource URL")?,
        ));
    }
    Ok(ExternalResource::File(value.into()))
}

pub(super) fn resource_name(resource: &ExternalResource) -> &str {
    match resource {
        ExternalResource::Http(url) => url.as_str(),
        ExternalResource::File(path) => path,
    }
}

pub(super) trait Native: Sized {
    const KIND: Kind;
    /// 未建模的原生类型交给文档层按原位置保留。
    fn read(row: &Fields) -> Result<Option<Self>>;
    fn fields(&self) -> Result<Fields>;
}

// 类型名、匹配值及选项的拆装共用同一份映射。
macro_rules! rules {
    ($($key:literal => $variant:ident),+) => {
        fn condition(args:&[String])->Result<Option<(RuleCondition,usize)>>{
            let Some(name)=args.first() else {return Err("missing rule type")};
            Ok(match name.to_ascii_uppercase().as_str() {
                "FINAL"|"MATCH"=>Some((RuleCondition::MatchAll,1)),
                $($key=>Some((RuleCondition::$variant(args.get(1).filter(|v|!v.is_empty()).ok_or("missing rule value")?.clone()),2)),)+
                _=>None,
            })
        }
        fn rule_fields(condition:&RuleCondition,target:Option<&PolicyRef>,options:&[RuleOption],comment:&Option<String>)->Fields{
            let mut args=match condition {
                RuleCondition::MatchAll=>vec!["FINAL".to_owned()],
                $(RuleCondition::$variant(value)=>vec![$key.into(),value.clone()],)+
            };
            if let Some(target)=target {args.push(target.name().into());}
            args.extend(options.iter().map(|o|o.as_str().to_owned()));
            Fields::new(Kind::Rule,args,comment.clone())
        }
    }
}
rules!("DOMAIN"=>Domain,"DOMAIN-SUFFIX"=>DomainSuffix,"DOMAIN-KEYWORD"=>DomainKeyword,"IP-CIDR"=>IpCidr,
       "IP-CIDR6"=>IpCidr6,"GEOIP"=>GeoIp,"PROCESS-NAME"=>ProcessName,"USER-AGENT"=>UserAgent,"RULE-SET"=>RuleSet);

pub(super) fn main_rule(row: &Fields, client: ClientType) -> Result<Option<Rule>> {
    let Some((condition, i)) = condition(&row.args)? else {
        return Ok(None);
    };
    let policy = row.args.get(i).filter(|p| !p.is_empty()).ok_or("missing rule target")?;
    Ok(Some(Rule {
        condition,
        target: PolicyRef::from_name(client, policy),
        options: row.args[i + 1..].iter().cloned().map(Into::into).collect(),
        comment: row.comment.clone(),
    }))
}

impl Native for Rule {
    const KIND: Kind = Kind::Rule;
    fn read(row: &Fields) -> Result<Option<Self>> {
        main_rule(row, ClientType::Surge)
    }
    fn fields(&self) -> Result<Fields> {
        Ok(rule_fields(&self.condition, Some(&self.target), &self.options, &self.comment))
    }
}

impl Native for RuleSetItem {
    const KIND: Kind = Kind::Rule;
    fn read(row: &Fields) -> Result<Option<Self>> {
        let Some((condition, i)) = condition(&row.args)? else {
            return Ok(None);
        };
        condition.check_rule_set()?;
        Ok(Some(Self {
            condition,
            options: row.args[i..].iter().cloned().map(Into::into).collect(),
            comment: row.comment.clone(),
        }))
    }
    fn fields(&self) -> Result<Fields> {
        self.condition.check_rule_set()?;
        Ok(rule_fields(&self.condition, None, &self.options, &self.comment))
    }
}

pub(super) fn boolean(value: &str) -> Result<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err("invalid boolean option"),
    }
}

pub(super) fn extra(options: BTreeMap<String, String>) -> ExtraFields {
    options.into_iter().map(|(k, v)| (k, v.into())).collect()
}

pub(super) fn extra_fields(row: &mut Fields, fields: &ExtraFields) -> Result<()> {
    for (key, value) in fields {
        if !value.is_string() && !value.is_boolean() && !value.is_number() {
            return Err("non-scalar Surge extension");
        }
        if key.contains(['=', ','])
            || row
                .options
                .insert(key.clone(), value.as_str().map(str::to_owned).unwrap_or_else(|| value.to_string()))
                .is_some()
        {
            return Err("invalid or conflicting extension");
        }
    }
    Ok(())
}

pub(super) fn group(row: &Fields, client: ClientType) -> Result<Option<ProxyGroup>> {
    let [name, kind, members @ ..] = row.args.as_slice() else {
        return Err("missing group type");
    };
    let strategy = match kind.to_ascii_lowercase().as_str() {
        "select" => ProxyGroupType::Select,
        "url-test" => ProxyGroupType::UrlTest,
        "fallback" => ProxyGroupType::Fallback,
        "load-balance" => ProxyGroupType::LoadBalance,
        "smart" => ProxyGroupType::Smart,
        _ => return Ok(None),
    };
    let mut opts = row.options.clone();
    let mut options = GroupOptions::default();
    let mut policy_path = None;
    if let Some(path) = opts.remove("policy-path") {
        policy_path = Some(PolicyPath {
            resource: resource(&path)?,
            update_interval: opts
                .remove("update-interval")
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| "invalid update interval")?,
            external_policy_name_prefix: opts.remove("external-policy-name-prefix"),
            external_policy_modifier: opts.remove("external-policy-modifier"),
        });
    }
    for (key, slot) in [
        ("interval", &mut options.interval),
        ("timeout", &mut options.timeout),
        ("tolerance", &mut options.tolerance),
    ] {
        *slot = opts
            .remove(key)
            .map(|s| s.parse())
            .transpose()
            .map_err(|_| "invalid group parameter")?;
    }
    options.url = opts
        .remove("url")
        .map(|s| s.try_into())
        .transpose()
        .map_err(|_| "invalid probe URL")?;
    options.include_all_proxies = opts.remove("include-all-proxies").as_deref().map(boolean).transpose()?;
    options.include_other_group = opts
        .remove("include-other-group")
        .map(|s| s.split(',').map(|name| name.trim().to_owned()).collect())
        .unwrap_or_default();
    options.policy_regex_filter = opts.remove("policy-regex-filter");
    options.expected_status = opts.remove("expected-status");
    options.lazy = opts.remove("lazy").as_deref().map(boolean).transpose()?;
    options.extra = extra(opts);
    Ok(Some(ProxyGroup {
        name: name.clone(),
        strategy,
        members: members.iter().map(|m| PolicyRef::from_name(client, m)).collect(),
        providers: vec![],
        policy_path,
        options,
        comment: row.comment.clone(),
    }))
}

impl Native for ProxyGroup {
    const KIND: Kind = Kind::Assignment;
    fn read(row: &Fields) -> Result<Option<Self>> {
        group(row, ClientType::Surge)
    }
    fn fields(&self) -> Result<Fields> {
        let strategy = match self.strategy {
            ProxyGroupType::Select => "select",
            ProxyGroupType::UrlTest => "url-test",
            ProxyGroupType::Fallback => "fallback",
            ProxyGroupType::LoadBalance => "load-balance",
            ProxyGroupType::Smart => "smart",
        };
        let mut args = vec![self.name.clone(), strategy.into()];
        args.extend(self.members.iter().map(|m| m.name().to_owned()));
        let mut row = Fields::new(Self::KIND, args, self.comment.clone());
        let opts = &self.options;
        if !self.providers.is_empty()
            || opts.include_all_providers.is_some()
            || opts.filter.is_some()
            || opts.exclude_filter.is_some()
            || !opts.exclude_types.is_empty()
        {
            return Err("group contains options without a Surge representation");
        }
        row.option("url", opts.url.as_ref().map(|u| u.as_str()));
        row.option("interval", opts.interval);
        row.option("timeout", opts.timeout);
        row.option("tolerance", opts.tolerance);
        row.option("lazy", opts.lazy);
        row.option("expected-status", opts.expected_status.as_ref());
        row.option("policy-regex-filter", opts.policy_regex_filter.as_ref());
        row.option("include-all-proxies", opts.include_all_proxies);
        if !opts.include_other_group.is_empty() {
            row.option("include-other-group", Some(opts.include_other_group.join(",")));
        }
        if let Some(path) = &self.policy_path {
            row.option("policy-path", Some(resource_name(&path.resource)));
            row.option("update-interval", path.update_interval);
            row.option("external-policy-name-prefix", path.external_policy_name_prefix.as_ref());
            row.option("external-policy-modifier", path.external_policy_modifier.as_ref());
        }
        extra_fields(&mut row, &opts.extra)?;
        Ok(row)
    }
}

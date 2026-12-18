//! Shadowrocket 本地节点的参数别名及位置式认证。复用相同的 INI 节点连接参数。
use crate::client_profile::entries::Native;
use crate::client_profile::ini::{Fields, Result};
use crate::profile::Proxy;
use serde::{Deserialize, Serialize};

/// 仅保存原文使用的参数写法，认证数据由节点持有。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Form {
    positional_auth: bool,
    aliases: Vec<(String, String)>,
    tuic_uuid: bool,
}

fn rename(fields: &mut Fields, from: &str, to: &str) -> Result<bool> {
    if let Some(value) = fields.options.remove(from) {
        if fields.options.insert(to.into(), value).is_some() {
            return Err("conflicting proxy parameters");
        }
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn read(row: &Fields) -> Result<Option<(Proxy, Form)>> {
    let Some(kind) = row.args.get(1).map(|v| v.to_ascii_lowercase()) else {
        return Ok(None);
    };
    let mut fields = row.clone();
    let mut form = Form::default();
    if matches!(kind.as_str(), "http" | "https" | "socks5" | "socks5-tls") && fields.args.len() == 6 {
        for (name, value) in ["username", "password"].into_iter().zip(fields.args.drain(4..)) {
            if fields.options.insert(name.into(), value).is_some() {
                return Err("duplicate proxy credentials");
            }
        }
        form.positional_auth = true;
    }
    let mut aliases = vec![
        ("udp", "udp-relay"),
        ("peer", "sni"),
        ("allowinsecure", "skip-cert-verify"),
        ("skip-common-name-verify", "skip-cert-verify"),
    ];
    match kind.as_str() {
        "ss" => aliases.push(("method", "encrypt-method")),
        "snell" => aliases.push(("password", "psk")),
        "vmess" | "vless" => aliases.extend([("password", "username"), ("method", "encrypt-method")]),
        "hysteria2" => aliases.push(("auth", "password")),
        "tuic" if fields.options.contains_key("user") => {
            form.tuic_uuid = true;
            fields.args[1] = "tuic-v5".into();
            aliases.push(("user", "uuid"));
        }
        _ => {}
    }
    for (name, canonical) in aliases {
        if rename(&mut fields, name, canonical)? {
            form.aliases.push((name.into(), canonical.into()));
        }
    }
    Ok(Proxy::read(&fields)?.map(|node| (node, form)))
}

pub(super) fn write(node: &Proxy, form: &Form) -> Result<Fields> {
    let mut fields = node.fields()?;
    if form.positional_auth && fields.options.contains_key("username") && fields.options.contains_key("password") {
        for key in ["username", "password"] {
            fields.args.push(fields.options.remove(key).unwrap());
        }
    }
    for (native, canonical) in &form.aliases {
        rename(&mut fields, canonical, native)?;
    }
    if form.tuic_uuid && fields.args[1] == "tuic-v5" {
        fields.args[1] = "tuic".into();
    }
    Ok(fields)
}

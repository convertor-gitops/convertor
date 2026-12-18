//! Surge 节点行与共享协议结构之间的字段映射。其余标量选项按原键保存在 extra。
use super::entries::{Native, boolean, extra, extra_fields};
use super::syntax::{Fields, Kind, Result};
use crate::profile::{Proxy, ProxyProbe, ProxyRelay};
use serde_json::{Value, json};

#[derive(Clone, Copy)]
enum Format {
    Text,
    Flag,
    Number,
    List,
}

// 一份双向映射。路径以协议对象为根；由协议模型最终校验主机、UUID、数值范围和必填项。
fn bindings(kind: &str) -> Vec<(&'static str, &'static str, Format)> {
    use Format::*;
    let mut fields = vec![
        ("tfo", "outbound.tfo", Flag),
        ("mptcp", "outbound.mptcp", Flag),
        ("udp-relay", "outbound.udp", Flag),
        ("interface", "outbound.interface", Text),
        ("allow-other-interface", "outbound.allow_other_interface", Flag),
        ("dns-follow-interface", "outbound.dns_follow_interface", Flag),
        ("no-error-alert", "outbound.no_error_alert", Flag),
        ("hybrid", "outbound.hybrid", Text),
        ("tos", "outbound.tos", Number),
        ("ecn", "outbound.ecn", Text),
        ("block-quic", "outbound.block_quic", Text),
        ("ip-version", "outbound.ip_version", Text),
    ];
    if !matches!(kind, "ss" | "snell" | "ssh" | "external") {
        fields.extend([
            ("sni", "tls.sni", Text),
            ("skip-cert-verify", "tls.skip_cert_verify", Flag),
            ("server-cert-verify-name", "tls.verify_name", Text),
            ("server-cert-fingerprint", "tls.fingerprint", Text),
            ("alpn", "tls.alpn", List),
            ("tls", "tls.enabled", Flag),
        ]);
    }
    if matches!(
        kind,
        "http" | "https" | "h2-connect" | "socks5" | "socks5-tls" | "trust-tunnel" | "ssh"
    ) {
        fields.push(("username", "username", Text));
    }
    if matches!(
        kind,
        "http" | "https" | "h2-connect" | "socks5" | "socks5-tls" | "ss" | "trojan" | "tuic-v5" | "hysteria2" | "anytls" | "trust-tunnel"
    ) {
        fields.push(("password", "password", Text));
    }
    if matches!(kind, "ss" | "snell") {
        let (mode, host, uri) = if kind == "ss" {
            ("plugin.obfs.mode", "plugin.obfs.host", "plugin.obfs.uri")
        } else {
            ("obfs.mode", "obfs.host", "obfs.uri")
        };
        fields.extend([
            ("udp-port", "udp_port", Number),
            ("obfs", mode, Text),
            ("obfs-host", host, Text),
            ("obfs-uri", uri, Text),
        ]);
    }
    if matches!(kind, "ss" | "snell" | "trojan" | "anytls" | "vmess" | "vless") {
        fields.extend([
            ("shadow-tls-password", "shadow_tls.password", Text),
            ("shadow-tls-sni", "shadow_tls.sni", Text),
            ("shadow-tls-version", "shadow_tls.version", Number),
        ]);
    }
    if matches!(kind, "vmess" | "vless") {
        fields.push(("username", "uuid", Text));
    }
    if matches!(kind, "h2-connect" | "trust-tunnel") {
        fields.push(("max-streams", "max_streams", Number));
    }
    match kind {
        "external" => fields.extend([("exec", "exec", Text), ("local-port", "local_port", Number)]),
        "http" | "https" => fields.push(("always-use-connect", "always_use_connect", Flag)),
        "ss" => fields.push(("encrypt-method", "cipher", Text)),
        "snell" => fields.extend([
            ("psk", "psk", Text),
            ("version", "version", Number),
            ("reuse", "reuse", Flag),
            ("mode", "mode", Text),
        ]),
        "vmess" => fields.extend([("encrypt-method", "cipher", Text), ("vmess-aead", "aead", Flag)]),
        "vless" => fields.extend([
            ("flow", "flow", Text),
            ("encryption", "encryption", Text),
            ("reality-public-key", "reality.public_key", Text),
            ("reality-short-id", "reality.short_id", Text),
            ("reality-mldsa65-verify", "reality.mldsa65_verify", Text),
        ]),
        "tuic" => fields.push(("token", "token", Text)),
        "tuic-v5" => fields.push(("uuid", "uuid", Text)),
        "anytls" => fields.push(("reuse", "reuse", Flag)),
        "hysteria2" => fields.extend([
            ("download-bandwidth", "down", Text),
            ("salamander-password", "obfs.salamander", Text),
            ("gecko-password", "obfs.gecko.password", Text),
        ]),
        "ssh" => fields.extend([
            ("password", "auth.password", Text),
            ("private-key", "auth.private_key.key", Text),
            ("server-fingerprint", "server_fingerprint", Text),
            ("idle-timeout", "idle_timeout_secs", Number),
        ]),
        "trust-tunnel" => fields.extend([
            ("h3", "quic", Flag),
            ("min-streams", "min_streams", Number),
            ("max-connections", "max_connections", Number),
        ]),
        _ => {}
    }
    fields
}

fn set<'a>(mut node: &'a mut Value, path: &str) -> &'a mut Value {
    for step in path.split('.') {
        node = &mut node[step];
    }
    node
}

fn get<'a>(mut node: &'a Value, path: &str) -> Option<&'a Value> {
    for step in path.split('.') {
        node = node.get(step)?;
    }
    Some(node)
}

fn scalar(value: &Value) -> Result<String> {
    match value {
        Value::String(s) => Ok(s.clone()),
        Value::Bool(_) | Value::Number(_) => Ok(value.to_string()),
        _ => Err("invalid Surge scalar"),
    }
}

impl Native for Proxy {
    const KIND: Kind = Kind::Assignment;
    fn read(row: &Fields) -> Result<Option<Self>> {
        let [name, kind, rest @ ..] = row.args.as_slice() else {
            return Err("missing proxy type");
        };
        let kind = kind.to_ascii_lowercase();
        if !matches!(
            kind.as_str(),
            "http"
                | "external"
                | "https"
                | "h2-connect"
                | "socks5"
                | "socks5-tls"
                | "ss"
                | "snell"
                | "trojan"
                | "vmess"
                | "vless"
                | "tuic"
                | "tuic-v5"
                | "hysteria2"
                | "anytls"
                | "trust-tunnel"
                | "ssh"
                | "masque"
        ) {
            return Ok(None);
        }
        let mut data = json!({"kind":kind});
        if kind == "external" {
            if !rest.is_empty() {
                return Err("unexpected positional argument for external proxy");
            }
            for (key, values) in &row.repeated {
                data[key] = json!(values);
            }
        } else {
            let [host, port] = rest else {
                return Err("expected proxy host and port");
            };
            let port: u16 = port.parse().map_err(|_| "invalid proxy port")?;
            data["endpoint"] = json!({"server":host,"port":port});
        }
        let mut opts = row.options.clone();
        let relay = opts.remove("underlying-proxy").map(ProxyRelay::Named);
        let url = opts
            .remove("test-url")
            .map(|s| s.try_into())
            .transpose()
            .map_err(|_| "invalid test URL")?;
        let timeout_secs = opts
            .remove("test-timeout")
            .map(|s| s.parse())
            .transpose()
            .map_err(|_| "invalid test timeout")?;
        let probe = (url.is_some() || timeout_secs.is_some()).then_some(ProxyProbe {
            url,
            timeout_secs,
            udp: None,
        });
        for (key, path, format) in bindings(&kind) {
            let Some(value) = opts.remove(key) else { continue };
            *set(&mut data, path) = match format {
                Format::Text => Value::String(value),
                Format::Flag => Value::Bool(boolean(&value)?),
                Format::Number => Value::from(value.parse::<u64>().map_err(|_| "invalid numeric option")?),
                Format::List => Value::from(value.split(',').map(str::trim).collect::<Vec<_>>()),
            };
        }
        if matches!(kind.as_str(), "trojan" | "vmess" | "vless") && opts.get("ws").is_some_and(|s| boolean(s) == Ok(true)) {
            opts.remove("ws");
            let upgrade = opts.get("ws-http-upgrade").is_some_and(|s| boolean(s) == Ok(true));
            if upgrade {
                opts.remove("ws-http-upgrade");
            }
            let transport = if upgrade { "http_upgrade" } else { "ws" };
            data["transport"][transport] = json!({"path":opts.remove("ws-path")});
        }
        if kind == "masque" {
            data["auth"] = match (opts.remove("username"), opts.remove("password")) {
                (Some(user), Some(password)) => json!({"basic":{"username":user,"password":password}}),
                (None, None) => json!("anonymous"),
                _ => return Err("incomplete MASQUE credentials"),
            };
        }
        data["extra"] = Value::Object(extra(opts).into_iter().collect());
        let protocol = serde_json::from_value(data).map_err(|_| "invalid or incomplete proxy parameters")?;
        Ok(Some(Self {
            name: name.clone(),
            protocol,
            relay,
            probe,
            comment: row.comment.clone(),
        }))
    }

    fn fields(&self) -> Result<Fields> {
        let data = serde_json::to_value(&self.protocol).map_err(|_| "invalid proxy configuration")?;
        let kind = data["kind"].as_str().ok_or("missing proxy type")?;
        let mut row = Fields::new(Self::KIND, vec![self.name.clone(), kind.into()], self.comment.clone());
        if kind == "external" {
            for key in ["args", "addresses"] {
                if let Some(values) = data[key].as_array() {
                    row.repeated.insert(key.into(), values.iter().map(scalar).collect::<Result<_>>()?);
                }
            }
        } else {
            row.args.push(scalar(&data["endpoint"]["server"])?);
            row.args.push(scalar(&data["endpoint"]["port"])?);
        }
        for (key, path, format) in bindings(kind) {
            if let Some(value) = get(&data, path) {
                let literal = match format {
                    Format::List => value
                        .as_array()
                        .ok_or("expected list")?
                        .iter()
                        .map(scalar)
                        .collect::<Result<Vec<_>>>()?
                        .join(","),
                    _ => scalar(value)?,
                };
                row.option(key, Some(literal));
            }
        }
        if let Some(transport) = data.get("transport") {
            let upgrade = transport.get("http_upgrade");
            if let Some(ws) = upgrade.or_else(|| transport.get("ws")) {
                row.option("ws", Some(true));
                row.option("ws-path", ws.get("path").and_then(Value::as_str));
                row.option("ws-http-upgrade", upgrade.map(|_| true));
            }
        }
        if let Some(auth) = get(&data, "auth.basic") {
            row.option("username", auth.get("username").and_then(Value::as_str));
            row.option("password", auth.get("password").and_then(Value::as_str));
        }
        if let Some(ProxyRelay::Named(name)) = &self.relay {
            row.option("underlying-proxy", Some(name));
        }
        if let Some(probe) = &self.probe {
            row.option("test-url", probe.url.as_ref().map(|s| s.as_str()));
            row.option("test-timeout", probe.timeout_secs);
        }
        extra_fields(&mut row, self.protocol.extra())?;
        // 拒绝悄悄丢弃由其他客户端或调用者增加、当前编码器无法表达的协议字段。
        if Self::read(&row)?.as_ref() != Some(self) {
            return Err("proxy has no lossless Surge representation");
        }
        Ok(row)
    }
}

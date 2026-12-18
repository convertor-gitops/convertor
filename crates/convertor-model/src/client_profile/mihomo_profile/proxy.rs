//! 节点和组的原生键名与 Fat Profile 的双向映射。未解释的配置归入所属对象的 extra。
use super::{Object, Result, invalid, policy, read_value, take_string, write_value};
use crate::profile::{GroupOptions, Proxy, ProxyGroup, ProxyGroupType, ProxyRelay};
use serde_json::{Value, json};

fn bindings(kind: &str) -> Vec<(&'static str, &'static str)> {
    let mut keys = vec![
        ("udp", "outbound.udp"),
        ("tfo", "outbound.tfo"),
        ("mptcp", "outbound.mptcp"),
        ("ip-version", "outbound.ip_version"),
        ("interface-name", "outbound.interface"),
        ("routing-mark", "outbound.routing_mark"),
    ];
    if !matches!(
        kind,
        "easytier" | "zerotier" | "tailscale" | "wireguard" | "ss" | "ssr" | "snell" | "mieru" | "ssh" | "openvpn"
    ) {
        keys.extend([
            ("tls", "tls.enabled"),
            ("skip-cert-verify", "tls.skip_cert_verify"),
            ("name-cert-verify", "tls.verify_name"),
            ("alpn", "tls.alpn"),
            ("fingerprint", "tls.fingerprint"),
            ("client-fingerprint", "tls.client_fingerprint"),
        ]);
        keys.push((if matches!(kind, "vmess" | "vless") { "servername" } else { "sni" }, "tls.sni"));
    }
    match kind {
        "ss" => keys.extend([
            ("cipher", "cipher"),
            ("password", "password"),
            ("udp-over-tcp", "udp_over_tcp"),
            ("udp-over-tcp-version", "udp_over_tcp_version"),
            ("client-fingerprint", "client_fingerprint"),
        ]),
        "ssr" => keys.extend([
            ("cipher", "cipher"),
            ("password", "password"),
            ("obfs", "obfs"),
            ("protocol", "protocol"),
        ]),
        "http" | "https" | "socks5" | "socks5-tls" | "trust-tunnel" => keys.extend([("username", "username"), ("password", "password")]),
        "vmess" => keys.extend([
            ("uuid", "uuid"),
            ("alterId", "alter_id"),
            ("cipher", "cipher"),
            ("global-padding", "global_padding"),
            ("authenticated-length", "authenticated_length"),
            ("packet-encoding", "packet_encoding"),
        ]),
        "vless" => keys.extend([("uuid", "uuid"), ("flow", "flow"), ("packet-encoding", "packet_encoding")]),
        "snell" => keys.extend([
            ("psk", "psk"),
            ("version", "version"),
            ("userkey", "user_key"),
            ("reuse", "reuse"),
            ("mode", "mode"),
            ("obfs-opts", "obfs"),
        ]),
        "anytls" | "trojan" => keys.push(("password", "password")),
        "hysteria" => keys.extend([("auth-str", "auth_str"), ("up", "up"), ("down", "down")]),
        "hysteria2" => keys.extend([("password", "password"), ("up", "up"), ("down", "down")]),
        "tuic" => keys.push(("token", "token")),
        "tuic-v5" => keys.extend([("uuid", "uuid"), ("password", "password")]),
        "shadowquic" => keys.extend([("username", "username"), ("password", "password")]),
        "mieru" => keys.extend([
            ("username", "username"),
            ("password", "password"),
            ("transport", "transport"),
            ("multiplexing", "multiplexing"),
            ("handshake-mode", "handshake_mode"),
        ]),
        "sudoku" => keys.push(("key", "key")),
        "tailscale" => keys.extend([
            ("hostname", "hostname"),
            ("control-url", "control_url"),
            ("exit-node", "exit_node"),
            ("state-dir", "state_dir"),
            ("accept-routes", "accept_routes"),
            ("ephemeral", "ephemeral"),
            ("exit-node-allow-lan-access", "exit_node_allow_lan_access"),
        ]),
        "wireguard" => keys.extend([
            ("ip", "ip"),
            ("ipv6", "ipv6"),
            ("private-key", "private_key.inline"),
            ("mtu", "mtu"),
            ("dns", "dns"),
            ("remote-dns-resolve", "remote_dns_resolve"),
        ]),
        "ssh" => keys.extend([
            ("username", "username"),
            ("private-key", "auth.private_key.key"),
            ("private-key-passphrase", "auth.private_key.passphrase"),
            ("password", "auth.password"),
        ]),
        "easytier" => keys.push(("network-name", "network_name")),
        "zerotier" => keys.push(("network", "network")),
        "openvpn" => keys.extend([
            ("ca", "ca"),
            ("proto", "proto"),
            ("username", "auth.password.username"),
            ("password", "auth.password.password"),
            ("cert", "auth.certificate.cert"),
            ("key", "auth.certificate.key"),
        ]),
        _ => {}
    }
    keys
}

const PEER_FIELDS: [(&str, &str); 7] = [
    ("server", "endpoint.server"),
    ("port", "endpoint.port"),
    ("public-key", "public_key"),
    ("pre-shared-key", "pre_shared_key"),
    ("allowed-ips", "allowed_ips"),
    ("persistent-keepalive", "keepalive_secs"),
    ("reserved", "reserved"),
];

fn import(map: &mut Object, data: &mut Value, fields: &[(&str, &str)]) {
    for &(from, to) in fields {
        let Some(mut value) = map.remove(from) else { continue };
        if matches!(from, "password" | "psk" | "token" | "username" | "server" | "up" | "down") && (value.is_number() || value.is_boolean())
        {
            value = Value::String(value.to_string());
        }
        if matches!(from, "port" | "alterId" | "version")
            && let Some(number) = value.as_str().and_then(|s| s.parse::<u64>().ok())
        {
            value = number.into();
        }
        let mut item = &mut *data;
        for step in to.split('.') {
            item = &mut item[step];
        }
        *item = value;
    }
}

fn export(data: &Value, map: &mut Object, fields: &[(&str, &str)]) {
    for &(native, path) in fields {
        if let Some(value) = path.split('.').try_fold(data, |v, k| v.get(k)) {
            map.insert(native.to_owned(), value.clone());
        }
    }
}

fn read_peer(mut map: Object) -> Result<Value> {
    let mut peer = json!({});
    import(&mut map, &mut peer, &PEER_FIELDS);
    if !map.is_empty() {
        return Err(invalid("unsupported peer options"));
    }
    Ok(peer)
}

pub(super) fn decode(value: &Value) -> Result<Option<Proxy>> {
    let Some(mut map) = value.as_object().cloned() else {
        return Ok(None);
    };
    let Some(Value::String(ty)) = map.remove("type") else {
        return Ok(None);
    };
    let tls = map.get("tls") == Some(&Value::Bool(true));
    let kind = match ty.as_str() {
        "http" if tls => "https",
        "socks5" if tls => "socks5-tls",
        "tuic" if map.contains_key("uuid") => "tuic-v5",
        "trusttunnel" => "trust-tunnel",
        "http" | "socks5" | "ss" | "ssr" | "snell" | "vmess" | "vless" | "trojan" | "hysteria" | "hysteria2" | "anytls" | "tuic"
        | "shadowquic" | "ssh" | "masque" | "wireguard" | "tailscale" | "easytier" | "zerotier" | "openvpn" | "mieru" | "sudoku" => {
            ty.as_str()
        }
        _ => return Ok(None),
    };
    let name = take_string(&mut map, "name")?;
    let mut data = json!({"kind":kind});
    if matches!(kind, "http" | "https" | "trust-tunnel")
        && let Some(mut headers) = map.remove("headers")
    {
        normalize_headers(&mut headers);
        data["headers"] = headers;
    }
    let relay = map
        .remove("dialer-proxy")
        .map(|v| {
            v.as_str()
                .map(|s| ProxyRelay::Named(s.into()))
                .ok_or_else(|| invalid("invalid dialer-proxy"))
        })
        .transpose()?;
    match kind {
        "wireguard" => {
            if let Some(Value::Array(peers)) = map.remove("peers") {
                data["peers"] = Value::Array(
                    peers
                        .into_iter()
                        .map(|p| read_peer(p.as_object().cloned().ok_or_else(|| invalid("invalid peer"))?))
                        .collect::<Result<_>>()?,
                );
            } else {
                let mut peer = json!({});
                import(&mut map, &mut peer, &PEER_FIELDS);
                data["peers"] = json!([peer]);
            }
        }
        "tailscale" => data["auth"] = map.remove("auth-key").map_or(json!("interactive"), |v| json!({"auth_key":v})),
        "easytier" | "zerotier" => {}
        "mieru" => import(
            &mut map,
            &mut data,
            &[("server", "server"), ("port", "port.single"), ("port-range", "port.range")],
        ),
        _ => import(&mut map, &mut data, &[("server", "endpoint.server"), ("port", "endpoint.port")]),
    }
    if kind == "masque" {
        data["auth"] = if map.contains_key("username") {
            json!({"basic":{"username":map.remove("username"),"password":map.remove("password")}})
        } else if map.contains_key("private-key") {
            json!({"key_pair":{"private_key":map.remove("private-key"),"public_key":map.remove("public-key")}})
        } else {
            json!("anonymous")
        };
    }
    if matches!(kind, "vmess" | "vless" | "trojan") {
        if let Some(network) = map.get("network").and_then(Value::as_str).map(str::to_owned) {
            let mut transport = json!({});
            let key = format!("{network}-opts");
            if let Some(mut opts) = map.get(&key).and_then(Value::as_object).cloned() {
                if let Some(headers) = opts.get_mut("headers") {
                    normalize_headers(headers);
                }
                match network.as_str() {
                    "ws" => import(
                        &mut opts,
                        &mut transport,
                        &[
                            ("path", "path"),
                            ("headers", "headers"),
                            ("max-early-data", "max_early_data"),
                            ("early-data-header-name", "early_data_header_name"),
                        ],
                    ),
                    "grpc" => import(&mut opts, &mut transport, &[("grpc-service-name", "service_name")]),
                    _ => {}
                }
                if opts.is_empty() && matches!(network.as_str(), "ws" | "grpc") {
                    data["transport"] = json!({(network.clone()):transport});
                    map.remove("network");
                    map.remove(&key);
                }
            } else if network == "tcp" {
                data["transport"] = json!("tcp");
                map.remove("network");
            }
        }
        if let Some(opts) = map.get("reality-opts").and_then(Value::as_object)
            && opts
                .keys()
                .all(|k| matches!(k.as_str(), "public-key" | "short-id" | "mldsa65-verify"))
        {
            let mut reality = json!({});
            import(
                &mut opts.clone(),
                &mut reality,
                &[
                    ("public-key", "public_key"),
                    ("short-id", "short_id"),
                    ("mldsa65-verify", "mldsa65_verify"),
                ],
            );
            data["reality"] = reality;
            map.remove("reality-opts");
        }
    }
    if kind == "ss"
        && map.get("plugin").and_then(Value::as_str) == Some("obfs")
        && let Some(opts) = map.get("plugin-opts")
    {
        data["plugin"] = json!({"obfs":opts});
        map.remove("plugin");
        map.remove("plugin-opts");
    }
    import(&mut map, &mut data, &bindings(kind));
    data["extra"] = Value::Object(map);
    let protocol = read_value(data, "invalid proxy parameters")?;
    Ok(Some(Proxy {
        name,
        protocol,
        relay,
        probe: None,
        comment: None,
    }))
}

fn normalize_headers(headers: &mut Value) {
    if let Some(fields) = headers.as_object_mut() {
        for value in fields.values_mut() {
            if value.is_string() {
                *value = Value::Array(vec![value.take()]);
            }
        }
    }
}

pub(super) fn encode(proxy: &Proxy) -> Result<Value> {
    let data = write_value(&proxy.protocol)?;
    let kind = data["kind"].as_str().ok_or_else(|| invalid("missing proxy kind"))?;
    let mut map = data["extra"].as_object().cloned().unwrap_or_default();
    let ty = match kind {
        "https" => "http",
        "socks5-tls" => "socks5",
        "tuic-v5" => "tuic",
        "trust-tunnel" => "trusttunnel",
        _ => kind,
    };
    map.insert("type".into(), ty.into());
    map.insert("name".into(), proxy.name.clone().into());
    if let Some(headers) = data.get("headers") {
        map.insert("headers".into(), headers.clone());
    }
    if let Some(ProxyRelay::Named(v)) = &proxy.relay {
        map.insert("dialer-proxy".into(), v.clone().into());
    }
    if matches!(kind, "https" | "socks5-tls") {
        map.insert("tls".into(), true.into());
    }
    export(&data, &mut map, &[("server", "endpoint.server"), ("port", "endpoint.port")]);
    export(&data, &mut map, &bindings(kind));
    if kind == "wireguard" {
        let peers = data["peers"].as_array().ok_or_else(|| invalid("missing peers"))?;
        let peers: Vec<_> = peers
            .iter()
            .map(|p| {
                let mut peer = Object::new();
                export(p, &mut peer, &PEER_FIELDS);
                Value::Object(peer)
            })
            .collect();
        map.insert("peers".into(), Value::Array(peers));
    }
    if kind == "mieru" {
        export(
            &data,
            &mut map,
            &[("server", "server"), ("port", "port.single"), ("port-range", "port.range")],
        );
    }
    if kind == "tailscale" {
        export(&data, &mut map, &[("auth-key", "auth.auth_key")]);
    }
    if kind == "masque" {
        export(
            &data,
            &mut map,
            &[
                ("username", "auth.basic.username"),
                ("password", "auth.basic.password"),
                ("private-key", "auth.key_pair.private_key"),
                ("public-key", "auth.key_pair.public_key"),
            ],
        );
    }
    if let Some(obfs) = data.pointer("/plugin/obfs") {
        map.insert("plugin".into(), "obfs".into());
        map.insert("plugin-opts".into(), obfs.clone());
    }
    if let Some(transport) = data.get("transport") {
        if transport == "tcp" {
            map.insert("network".into(), "tcp".into());
        }
        for kind in ["ws", "grpc"] {
            if let Some(cfg) = transport.get(kind) {
                let mut opts = Object::new();
                export(
                    cfg,
                    &mut opts,
                    &[
                        ("path", "path"),
                        ("headers", "headers"),
                        ("max-early-data", "max_early_data"),
                        ("early-data-header-name", "early_data_header_name"),
                        ("grpc-service-name", "service_name"),
                    ],
                );
                map.insert("network".into(), kind.into());
                map.insert(format!("{kind}-opts"), Value::Object(opts));
            }
        }
    }
    if let Some(reality) = data.get("reality") {
        let mut opts = Object::new();
        export(
            reality,
            &mut opts,
            &[
                ("public-key", "public_key"),
                ("short-id", "short_id"),
                ("mldsa65-verify", "mldsa65_verify"),
            ],
        );
        map.insert("reality-opts".into(), Value::Object(opts));
    }
    let value = Value::Object(map);
    if decode(&value)?.as_ref() != Some(proxy) {
        return Err(invalid("proxy has fields without a lossless Mihomo representation"));
    }
    Ok(value)
}

pub(super) fn group(value: &Value) -> Result<Option<ProxyGroup>> {
    let Some(mut map) = value.as_object().cloned() else {
        return Ok(None);
    };
    let Some(ty) = map.remove("type") else { return Ok(None) };
    let Ok(strategy) = serde_json::from_value::<ProxyGroupType>(ty) else {
        return Ok(None);
    };
    let name = take_string(&mut map, "name")?;
    let mut members = vec![];
    if let Some(list) = map.remove("proxies") {
        for v in list.as_array().ok_or_else(|| invalid("expected list of policy names"))? {
            members.push(policy(v)?);
        }
    }
    let providers = map
        .remove("use")
        .map(|v| read_value(v, "invalid provider list"))
        .transpose()?
        .unwrap_or_default();
    let mut options = GroupOptions::default();
    let mut opts = json!({});
    import(&mut map, &mut opts, GROUP_KEYS);
    if let Some(v) = map.remove("exclude-type") {
        options.exclude_types = take_filter(v)?;
    }
    if let Some(v) = map.remove("expected-status") {
        options.expected_status = Some(if let Some(s) = v.as_str() { s.into() } else { v.to_string() });
    }
    let mut result: GroupOptions = read_value(opts, "invalid group options")?;
    result.expected_status = options.expected_status;
    result.exclude_types = options.exclude_types;
    result.extra = map.into_iter().collect();
    Ok(Some(ProxyGroup {
        name,
        strategy,
        members,
        providers,
        options: result,
        policy_path: None,
        comment: None,
    }))
}

fn take_filter(v: Value) -> Result<Vec<String>> {
    Ok(v.as_str()
        .ok_or_else(|| invalid("invalid exclude-type"))?
        .split('|')
        .map(str::to_owned)
        .collect())
}

const GROUP_KEYS: &[(&str, &str)] = &[
    ("url", "url"),
    ("lazy", "lazy"),
    ("filter", "filter"),
    ("interval", "interval"),
    ("tolerance", "tolerance"),
    ("timeout", "timeout"),
    ("include-all-proxies", "include_all_proxies"),
    ("include-all-providers", "include_all_providers"),
    ("exclude-filter", "exclude_filter"),
];

pub(super) fn encode_group(group: &ProxyGroup) -> Result<Value> {
    let mut map: Object = group.options.extra.clone().into_iter().collect();
    map.insert("type".into(), write_value(&group.strategy)?);
    map.insert("name".into(), group.name.clone().into());
    if !group.members.is_empty() {
        map.insert("proxies".into(), group.members.iter().map(|m| Value::from(m.name())).collect());
    }
    if !group.providers.is_empty() {
        map.insert("use".into(), write_value(&group.providers)?);
    }
    if !group.options.exclude_types.is_empty() {
        map.insert("exclude-type".into(), group.options.exclude_types.join("|").into());
    }
    if let Some(s) = &group.options.expected_status {
        map.insert("expected-status".into(), s.clone().into());
    }
    let options = write_value(&group.options)?;
    for (key, field) in GROUP_KEYS {
        if let Some(v) = options.get(field)
            && !v.is_null()
        {
            map.insert((*key).into(), v.clone());
        }
    }
    let value = Value::Object(map);
    if self::group(&value)?.as_ref() != Some(group) {
        return Err(invalid("group has fields without a lossless Mihomo representation"));
    }
    Ok(value)
}

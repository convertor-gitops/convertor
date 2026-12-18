use serde::{Deserialize, Serialize, Serializer};
use std::fmt;
use std::net::IpAddr;
use std::str::FromStr;

/// 代理远端的主机，不包含端口。沿用 url 的三种主机类型，配置中使用单个字符串。
/// 保留域名的拼写和大小写，不发起 DNS 查询。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(try_from = "String")]
pub struct Host(url::Host<String>);

impl Host {
    /// 借用域名、IPv4 或 IPv6 地址。
    pub fn as_host(&self) -> &url::Host<String> {
        &self.0
    }
}

impl From<IpAddr> for Host {
    fn from(ip: IpAddr) -> Self {
        Self(match ip {
            IpAddr::V4(v4) => url::Host::Ipv4(v4),
            IpAddr::V6(v6) => url::Host::Ipv6(v6),
        })
    }
}

impl TryFrom<String> for Host {
    type Error = InvalidHost;

    fn try_from(value: String) -> Result<Self, InvalidHost> {
        // server 与 port 分开保存，IPv6 无需 URL 中的方括号。
        if let Ok(ip) = value.parse::<IpAddr>() {
            return Ok(ip.into());
        }
        if value.starts_with('[') && value.ends_with(']') {
            return value[1..value.len() - 1]
                .parse()
                .map(|ip| Self(url::Host::Ipv6(ip)))
                .map_err(|_| InvalidHost);
        }
        // 不接受 URL 转义、缩写/进制 IPv4 或带路径、认证、端口的地址。
        if value.contains('%') || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(InvalidHost);
        }
        let Ok(url::Host::Domain(ascii)) = url::Host::parse(&value) else {
            return Err(InvalidHost);
        };
        let domain = ascii.strip_suffix('.').unwrap_or(&ascii);
        if domain.len() > 253
            || domain.split('.').any(|label| {
                label.is_empty()
                    || label.len() > 63
                    || label.starts_with('-')
                    || label.ends_with('-')
                    || !label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return Err(InvalidHost);
        }
        Ok(Self(url::Host::Domain(value)))
    }
}

impl FromStr for Host {
    type Err = InvalidHost;

    fn from_str(s: &str) -> Result<Self, InvalidHost> {
        s.to_owned().try_into()
    }
}

impl fmt::Display for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            url::Host::Ipv6(ip) => ip.fmt(f),
            host => host.fmt(f),
        }
    }
}

impl Serialize for Host {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// 输入不是独立的主机名或 IP 地址。错误信息不回显输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidHost;

impl fmt::Display for InvalidHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a hostname or IP address without a port")
    }
}

impl std::error::Error for InvalidHost {}

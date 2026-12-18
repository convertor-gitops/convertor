use serde::{Deserialize, Serialize, Serializer};
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

/// 单个规则参数。只识别标准拼写，其他参数保留完整原文。
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "String")]
pub enum RuleOption {
    /// 匹配时不主动触发 DNS 解析。
    NoResolve,
    /// 扩展匹配 TLS SNI、HTTP Host 等信息。
    ExtendedMatching,
    /// 提前进行规则匹配。
    PreMatching,
    /// DNS 解析失败时使用终结规则。
    DnsFailed,
    /// 匹配来源 IP。
    Src,
    /// 其他拼写、带值参数及尚未识别的参数。
    Other(String),
}

impl RuleOption {
    /// JSON 和客户端编码共用的参数文本。
    pub fn as_str(&self) -> &str {
        match self {
            Self::NoResolve => "no-resolve",
            Self::ExtendedMatching => "extended-matching",
            Self::PreMatching => "pre-matching",
            Self::DnsFailed => "dns-failed",
            Self::Src => "src",
            Self::Other(raw) => raw,
        }
    }
}

impl From<String> for RuleOption {
    fn from(raw: String) -> Self {
        match raw.as_str() {
            "no-resolve" => Self::NoResolve,
            "extended-matching" => Self::ExtendedMatching,
            "pre-matching" => Self::PreMatching,
            "dns-failed" => Self::DnsFailed,
            "src" => Self::Src,
            _ => Self::Other(raw),
        }
    }
}

impl From<&str> for RuleOption {
    fn from(raw: &str) -> Self {
        raw.to_owned().into()
    }
}

impl Serialize for RuleOption {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

// 桶键按参数文本排序、去重和哈希。即使手动构造 Other("src")，也与 Src 属于同一个桶。
impl PartialEq for RuleOption {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for RuleOption {}

impl Ord for RuleOption {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl PartialOrd for RuleOption {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for RuleOption {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

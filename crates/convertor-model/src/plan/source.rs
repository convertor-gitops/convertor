use super::{ClientType, ExcludeSelector};
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::marker::PhantomData;

/// 逻辑来源的稳定身份，不随名称和物理链接变化。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SourceId(pub u32);

/// 同一来源的各端入口共享一份预处理声明。规则编排通过 [`SourceId`] 选取来源。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// 供选择器引用的来源 ID。
    pub id: SourceId,
    /// 用户指定的来源名称。
    pub name: String,
    /// 每端至多一个入口。只取请求客户端对应的链接。
    #[serde(deserialize_with = "unique_map")]
    pub links: BTreeMap<ClientType, SourceLink>,
    /// 统一加在本源节点名称前的字符串。
    pub prefix: Option<String>,
    /// 在合并前按名称或名称推断的地区排除节点。
    pub exclude: Option<ExcludeSelector>,
}

/// 某个客户端的物理订阅入口。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceLink {
    /// 完整的上游 URL，保留原有查询串。
    pub url: String,
    /// 请求使用的 User-Agent，缺省时跟随目标客户端。
    pub user_agent: Option<String>,
    /// 额外查询参数，保留声明顺序和同名参数。
    #[serde(default)]
    pub query: Vec<(String, String)>,
    /// 仅供该入口取源使用的 HTTP Basic Auth 凭据。
    pub basic_auth: Option<BasicAuth>,
}

/// HTTP Basic Auth 凭据。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasicAuth {
    /// 用户名。
    pub username: String,
    /// 密码，允许显式空字符串。
    pub password: String,
}

// BTreeMap 的默认反序列化会覆盖重复键，读取链接时要检查原始条目。
fn unique_map<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
{
    struct UniqueMap<K, V>(PhantomData<(K, V)>);

    impl<'de, K: Deserialize<'de> + Ord, V: Deserialize<'de>> Visitor<'de> for UniqueMap<K, V> {
        type Value = BTreeMap<K, V>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a map with unique keys")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
            let mut map = BTreeMap::new();
            while let Some((key, value)) = entries.next_entry()? {
                if map.insert(key, value).is_some() {
                    return Err(A::Error::custom("duplicate key in source declaration"));
                }
            }
            Ok(map)
        }
    }

    deserializer.deserialize_map(UniqueMap(PhantomData))
}

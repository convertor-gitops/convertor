use serde::{Deserialize, Serialize};

/// 有序列表中的一项。列表的类型别名指定实体 `T` 与就地供应 `P` 的配对。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entry<T, P> {
    /// 直接定义一个节点、组或规则。
    Item(T),
    /// 在此位置引入一批同类内容。
    Provider(Box<P>),
    /// 一行独立注释，不含换行符。保留已有的缩进和注释符，空串或纯空白表示空行。
    /// 行尾备注由对应的实体或供应持有。
    Comment(String),
}

impl<T, P> Entry<T, P> {
    /// 借用直接定义的条目，不读取供应来源。
    pub fn item(&self) -> Option<&T> {
        match self {
            Self::Item(item) => Some(item),
            Self::Provider(_) | Self::Comment(_) => None,
        }
    }

    /// 修改直接定义的条目，不触碰供应声明和备用载荷。
    pub fn item_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Item(item) => Some(item),
            Self::Provider(_) | Self::Comment(_) => None,
        }
    }
}

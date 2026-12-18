use super::{InlinePolicy, Policy, PolicyRef, Profile, ProviderSource, Proxy, ProxyGroup, SectionEntry};
use std::collections::{HashMap, HashSet};
use std::fmt;

/// 访问实际策略定义时的错误。保留或输出策略名无需这一步。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// 当前配置中找不到该名称。
    Missing(String),
    /// 节点和组共享名称空间，同名定义无法唯一定位。
    Ambiguous(String),
    /// 需要策略组，但该名称指向代理节点。
    NotGroup(String),
    /// 递归平铺时遇到的环，首尾为同一组。
    GroupCycle(Vec<String>),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(f, "unknown policy {name:?}"),
            Self::Ambiguous(name) => write!(f, "ambiguous policy {name:?}"),
            Self::NotGroup(name) => write!(f, "policy {name:?} is not a group"),
            Self::GroupCycle(path) => write!(f, "policy group cycle: {}", path.join(" -> ")),
        }
    }
}

impl PolicyRef {
    // 内置动作由引用自身提供，只有 Named 需要在本次配置中查找。
    fn resolve_with<'a>(
        &'a self,
        lookup: impl FnOnce(&str) -> Result<&'a dyn Policy, ResolveError>,
    ) -> Result<&'a dyn Policy, ResolveError> {
        match self {
            Self::Builtin(action) => Ok(action),
            Self::Native(action) => Ok(action),
            Self::Named(name) => lookup(name),
        }
    }
}

// 只有区段内的直接定义和就地内联定义进入名称空间。具名资源需要显式使用，
// 外部来源的备用内容需要加载结果。重复引用同一个策略不会再次定义它。
fn definitions<T: Policy, P>(
    entries: &[SectionEntry<T, P>],
    sources: fn(&P) -> &[ProviderSource<InlinePolicy<T>>],
) -> impl Iterator<Item = &dyn Policy> {
    entries.iter().flat_map(move |entry| {
        let inputs = match entry {
            SectionEntry::Provider(provider) => sources(provider),
            _ => &[],
        };
        let inline = inputs
            .iter()
            .filter_map(ProviderSource::inline_payload)
            .flatten()
            .filter_map(|item| match item {
                InlinePolicy::Definition(value) => Some(value),
                InlinePolicy::Ref(_) => None,
            });
        entry.item().into_iter().chain(inline).map(|item| item as &dyn Policy)
    })
}

impl Profile {
    fn named_policies(&self) -> impl Iterator<Item = &dyn Policy> {
        definitions(&self.proxies, |provider| &provider.sources).chain(definitions(&self.proxy_groups, |provider| &provider.sources))
    }

    /// 按需解析一个引用，只借用实际对象，不展开组成员。批量查询可复用 [`Self::policy_index`]。
    pub fn resolve_policy<'a>(&'a self, reference: &'a PolicyRef) -> Result<&'a dyn Policy, ResolveError> {
        reference.resolve_with(|name| {
            let mut matches = self.named_policies().filter(|policy| policy.name() == name);
            let policy = matches.next().ok_or_else(|| ResolveError::Missing(name.into()))?;
            if matches.next().is_some() {
                return Err(ResolveError::Ambiguous(name.into()));
            }
            Ok(policy)
        })
    }

    /// 为本次只读访问建立名称索引。借用区段中的直接和内联定义，不加载外部依赖。
    pub fn policy_index(&self) -> PolicyIndex<'_> {
        let mut named = HashMap::with_capacity(self.proxies.len() + self.proxy_groups.len());
        for policy in self.named_policies() {
            named.entry(policy.name()).and_modify(|slot| *slot = None).or_insert(Some(policy));
        }
        PolicyIndex { named }
    }
}

/// 当前配置中节点和策略组的名称索引。重名只影响访问该名称的操作。
pub struct PolicyIndex<'p> {
    // 缺少键表示没有定义。存在键但值为 None 表示有多份定义。
    named: HashMap<&'p str, Option<&'p dyn Policy>>,
}

impl<'p> PolicyIndex<'p> {
    fn lookup(&self, name: &str) -> Result<&'p dyn Policy, ResolveError> {
        match self.named.get(name) {
            Some(Some(policy)) => Ok(*policy),
            Some(None) => Err(ResolveError::Ambiguous(name.into())),
            None => Err(ResolveError::Missing(name.into())),
        }
    }

    /// 与 [`Profile::resolve_policy`] 相同，复用已经建立的索引。
    pub fn resolve_policy<'a>(&self, reference: &'a PolicyRef) -> Result<&'a dyn Policy, ResolveError>
    where
        'p: 'a,
    {
        reference.resolve_with(|name| self.lookup(name))
    }

    fn group(&self, name: &str) -> Result<&'p ProxyGroup, ResolveError> {
        self.lookup(name)?.as_group().ok_or_else(|| ResolveError::NotGroup(name.into()))
    }

    /// 按 API 6 的语义只取直接节点。跳过内置动作和子组，纯聚合组返回空列表。
    pub fn direct_proxies(&self, group: &str) -> Result<Vec<&'p Proxy>, ResolveError> {
        let mut proxies = Vec::new();
        for member in &self.group(group)?.members {
            if let Some(proxy) = self.resolve_policy(member)?.as_proxy() {
                proxies.push(proxy);
            }
        }
        Ok(proxies)
    }

    /// 按 Flatten 的语义深度优先展开组，跳过内置动作，保留成员顺序和重复引用。
    pub fn flatten_proxies(&self, group: &str) -> Result<Vec<&'p Proxy>, ResolveError> {
        let root = self.group(group)?;
        let mut proxies = Vec::new();
        let mut stack = vec![(root.name(), root.members.iter())];
        // 只检查当前路径，共享的子组可以在不同位置重复展开。
        let mut active = HashSet::from([root.name()]);
        while let Some((group, members)) = stack.last_mut() {
            let Some(member) = members.next() else {
                active.remove(*group);
                stack.pop();
                continue;
            };
            let policy = self.resolve_policy(member)?;
            if let Some(proxy) = policy.as_proxy() {
                proxies.push(proxy);
            } else if let Some(child) = policy.as_group() {
                if !active.insert(child.name()) {
                    let mut cycle = stack
                        .iter()
                        .skip_while(|(name, _)| *name != child.name())
                        .map(|(name, _)| name.to_string())
                        .collect::<Vec<_>>();
                    cycle.push(child.name.clone());
                    return Err(ResolveError::GroupCycle(cycle));
                }
                stack.push((child.name(), child.members.iter()));
            }
        }
        Ok(proxies)
    }
}

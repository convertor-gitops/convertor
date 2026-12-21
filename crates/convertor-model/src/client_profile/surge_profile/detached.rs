//! Surge 分离配置的来源与各类供应声明之间的映射。
use super::entries::{resource, resource_name};
use super::syntax::{Fields, Kind, Result};
use super::{SurgeLine, SurgeSectionProvider};
use crate::profile::{ANONYMOUS_PROVIDER_NAME, ExternalResource, PolicyProvider, ProviderSource, ProxyProvider, RuleSource};

fn source<T>(resource: ExternalResource) -> ProviderSource<T> {
    match resource {
        ExternalResource::Http(url) => ProviderSource::Http {
            url,
            path: None,
            interval: None,
            proxy: None,
            header: Default::default(),
            size_limit: None,
            payload: None,
            extra: Default::default(),
        },
        ExternalResource::File(path) => ProviderSource::File {
            path,
            interval: None,
            payload: None,
            extra: Default::default(),
        },
    }
}

fn from_sources<T>(sources: &[ProviderSource<T>], comment: Option<String>) -> Result<Fields> {
    let args = sources
        .iter()
        .map(|s| match s {
            ProviderSource::Http { url, .. } => Ok(url.as_str().to_owned()),
            ProviderSource::File { path, .. } => Ok(path.clone()),
            ProviderSource::Inline { .. } => Err("inline content must be assembled before writing a detached section"),
        })
        .collect::<Result<_>>()?;
    Ok(Fields::new(Kind::Provider, args, comment))
}

/// 每个区段使用自身的供应类型，共用文件与 URL 的语法。
pub(super) trait Detached: Sized + PartialEq {
    fn build(sources: Vec<ExternalResource>, comment: Option<String>) -> Self;
    fn fields(&self) -> Result<Fields>;
    fn read(row: &Fields) -> Result<Self> {
        if row.args.is_empty() {
            return Err("empty detached section");
        }
        Ok(Self::build(
            row.args.iter().map(|arg| resource(arg)).collect::<Result<_>>()?,
            row.comment.clone(),
        ))
    }
}

impl Detached for ProxyProvider {
    fn build(sources: Vec<ExternalResource>, comment: Option<String>) -> Self {
        Self {
            name: ANONYMOUS_PROVIDER_NAME.into(),
            sources: sources.into_iter().map(source).collect(),
            comment,
            age_secret_key: None,
            health_check: None,
            filter: None,
            exclude_filter: None,
            exclude_type: None,
            overrides: None,
            extra: Default::default(),
        }
    }
    fn fields(&self) -> Result<Fields> {
        from_sources(&self.sources, self.comment.clone())
    }
}

impl Detached for PolicyProvider {
    fn build(sources: Vec<ExternalResource>, comment: Option<String>) -> Self {
        Self {
            name: ANONYMOUS_PROVIDER_NAME.into(),
            sources: sources.into_iter().map(source).collect(),
            comment,
            extra: Default::default(),
        }
    }
    fn fields(&self) -> Result<Fields> {
        from_sources(&self.sources, self.comment.clone())
    }
}

impl<T: PartialEq> Detached for RuleSource<T> {
    fn build(sources: Vec<ExternalResource>, comment: Option<String>) -> Self {
        Self {
            name: ANONYMOUS_PROVIDER_NAME.into(),
            sources: sources.into_iter().map(source).collect(),
            comment,
            format: None,
            path_in_bundle: None,
            extra: Default::default(),
        }
    }
    fn fields(&self) -> Result<Fields> {
        from_sources(&self.sources, self.comment.clone())
    }
}

impl Detached for SurgeSectionProvider {
    fn build(sources: Vec<ExternalResource>, comment: Option<String>) -> Self {
        Self {
            name: ANONYMOUS_PROVIDER_NAME.into(),
            sources,
            comment,
        }
    }
    fn fields(&self) -> Result<Fields> {
        Ok(Fields::new(
            Kind::Provider,
            self.sources.iter().map(|s| resource_name(s).to_owned()).collect(),
            self.comment.clone(),
        ))
    }
}

impl SurgeLine {
    pub(super) fn canonical(&self) -> String {
        match self {
            Self::Item(s) | Self::Comment(s) | Self::Blank(s) => s.clone(),
            Self::Provider(p) => p.fields().expect("generic detached sections only contain addresses").render(None),
        }
    }
}

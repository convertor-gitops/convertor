use super::detached::Detached;
use super::document::{Section, SurgeLayout};
use super::entries::Native;
use super::syntax::{Fields, Kind, Result, Style, Tokens, comment_line, is_comment};
use crate::profile::Entry;
use serde::{Deserialize, Serialize};

/// Surge 原生区段中的一行，保留可以独立编辑的注释和空白。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionEntry<T, P> {
    /// 直接声明或其余区段中的普通文本。
    Item(T),
    /// 一条 `#!include` 及其有序来源。
    Provider(Box<P>),
    /// 独立注释，保留缩进和注释符。
    Comment(String),
    /// 空行，保留空格和制表符。换行符由文档布局记录。
    Blank(String),
}

impl<T, P> SectionEntry<T, P> {
    /// 借用当前行的直接声明。
    pub fn item(&self) -> Option<&T> {
        match self {
            Self::Item(item) => Some(item),
            _ => None,
        }
    }
}

/// 逐行转换，空行和独立注释共享 Fat Profile 的 Comment 表达。
pub(super) fn entries<T: Clone, P: Clone>(rows: &[SectionEntry<T, P>]) -> Vec<Entry<T, P>> {
    rows.iter()
        .map(|row| match row {
            SectionEntry::Item(item) => Entry::Item(item.clone()),
            SectionEntry::Provider(provider) => Entry::Provider(provider.clone()),
            SectionEntry::Comment(text) | SectionEntry::Blank(text) => Entry::Comment(text.clone()),
        })
        .collect()
}

/// 列表已经包含全部独立注释。写回时替换原有行，原生布局只提供排版。
pub(super) fn apply_entries<T: PartialEq, P: PartialEq>(
    rows: &mut Vec<SectionEntry<T, P>>,
    updated: Vec<Entry<T, P>>,
    layout: &mut Option<SurgeLayout>,
    section: Section,
) {
    let incoming: Vec<_> = updated
        .into_iter()
        .map(|entry| match entry {
            Entry::Item(item) => SectionEntry::Item(item),
            Entry::Provider(provider) => SectionEntry::Provider(provider),
            Entry::Comment(text) if text.trim().is_empty() => SectionEntry::Blank(text),
            Entry::Comment(text) => SectionEntry::Comment(comment_line(text)),
        })
        .collect();
    if let Some(layout) = layout {
        let is_content = |row: &SectionEntry<T, P>| matches!(row, SectionEntry::Item(_) | SectionEntry::Provider(_));
        if !rows.iter().map(is_content).eq(incoming.iter().map(is_content)) {
            let before = rows.iter().filter(|row| is_content(row));
            let after = incoming.iter().filter(|row| is_content(row));
            let removed = crate::client_profile::removed_slots(before, after);
            layout.sync_entries(section, removed, incoming.iter().map(is_content));
        }
    }
    *rows = incoming;
}

pub(super) fn directive(line: &str, token: &str) -> bool {
    line.split_whitespace().next().is_some_and(|s| s.eq_ignore_ascii_case(token))
}

pub(super) fn decode<T: Native, P: Detached>(entries: &mut Vec<SectionEntry<T, P>>, line: &str) -> Result<Option<Style>> {
    let trimmed = line.trim_start();
    if directive(trimmed, "#!include") {
        let tokens = Tokens::parse(line, Kind::Provider)?;
        let p = P::read(&tokens.fields)?;
        let style = tokens.style(&p.fields()?)?;
        entries.push(SectionEntry::Provider(Box::new(p)));
        return Ok(Some(style));
    }
    // 其他 #! 指令属于原文档，不能在跨端写回时变成普通注释。
    if trimmed.starts_with("#!") {
        return Ok(None);
    }
    if trimmed.is_empty() {
        entries.push(SectionEntry::Blank(line.into()));
        return Ok(None);
    }
    if is_comment(trimmed) {
        entries.push(SectionEntry::Comment(line.into()));
        return Ok(None);
    }
    if T::KIND == Kind::Plain {
        let row = Fields::new(Kind::Plain, vec![line.into()], None);
        entries.push(SectionEntry::Item(T::read(&row)?.ok_or("invalid generic line")?));
        return Ok(None);
    }
    let tokens = Tokens::parse(line, T::KIND)?;
    let Some(value) = T::read(&tokens.fields)? else { return Ok(None) };
    let style = tokens.style(&value.fields()?)?;
    entries.push(SectionEntry::Item(value));
    Ok(Some(style))
}

pub(super) fn encode<T: Native, P: Detached>(entry: &SectionEntry<T, P>, style: Option<&Style>) -> Result<String> {
    match entry {
        SectionEntry::Comment(text) | SectionEntry::Blank(text) => Ok(text.clone()),
        SectionEntry::Item(item) => Ok(item.fields()?.render(style)),
        SectionEntry::Provider(provider) => {
            let fields = provider.fields()?;
            if &P::read(&fields)? != provider.as_ref() {
                return Err("detached section cannot express additional provider options");
            }
            Ok(fields.render(style))
        }
    }
}

impl Native for String {
    const KIND: Kind = Kind::Plain;
    fn read(row: &Fields) -> Result<Option<Self>> {
        Ok(row.args.first().cloned())
    }
    fn fields(&self) -> Result<Fields> {
        Ok(Fields::new(Kind::Plain, vec![self.clone()], None))
    }
}

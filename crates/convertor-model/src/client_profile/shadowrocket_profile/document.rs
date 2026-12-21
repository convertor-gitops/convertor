use super::{ShadowrocketGeneral, ShadowrocketProfile, proxy};
use crate::client::ClientType;
use crate::client_profile::entries::{Native, group, main_rule};
use crate::client_profile::ini::{Fields, Kind, Result as LineResult, Style, Tokens, comment_line, is_comment};
use crate::profile::Entry;
use serde::{Deserialize, Serialize};

/// 带物理行号的诊断，不回显更新 URL、规则或凭据。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Shadowrocket line {line}: {reason}")]
pub struct ShadowrocketCodecError {
    /// 从 1 开始的物理行号。
    pub line: usize,
    /// 错误原因。
    pub reason: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Section {
    General,
    Proxy,
    Group,
    Rule,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Row {
    Heading(Section, String),
    Update {
        key: String,
        comment: Option<String>,
        style: Style,
        blank: bool,
    },
    Group(Option<Style>),
    Proxy(Option<Style>, proxy::Form),
    Rule(Option<Style>),
    Other(String),
}

impl Row {
    fn comment(&self) -> Option<&str> {
        let Self::Other(text) = self else { return None };
        let line = text.trim_start();
        (line.is_empty() || (is_comment(line) && !line.starts_with("#!"))).then_some(text)
    }

    fn is_item(&self) -> bool {
        matches!(self, Self::Proxy(..) | Self::Group(_) | Self::Rule(_))
    }
}

// 原生列表只持有实体。None 表示一条实体行，Some 表示该位置的独立注释或空行。
pub(super) struct Update {
    lines: Vec<Option<String>>,
    removed: Vec<bool>,
}

impl Update {
    pub(super) fn prepare<T: PartialEq, P>(before: &[T], entries: Vec<Entry<T, P>>) -> LineResult<(Vec<T>, Self)> {
        let mut lines = Vec::with_capacity(entries.len());
        let mut items = Vec::with_capacity(entries.len());
        for entry in entries {
            match entry {
                Entry::Item(item) => {
                    items.push(item);
                    lines.push(None);
                }
                Entry::Comment(text) => lines.push(Some(comment_line(text))),
                Entry::Provider(_) => return Err("assemble positional providers before writing this client"),
            }
        }
        let removed = crate::client_profile::removed_slots(before.iter(), items.iter());
        Ok((items, Self { lines, removed }))
    }

    pub(super) fn has_comments(&self) -> bool {
        self.lines.iter().any(Option::is_some)
    }
}

/// 未建模内容按行保留，已解析的行只保存排版与原位置。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadowrocketLayout {
    bom: bool,
    rows: Vec<(Row, String)>,
}

impl ShadowrocketLayout {
    pub(super) fn new(general: bool, local: bool) -> Self {
        let mut layout = Self::default();
        if general {
            layout.rows.push((Row::Heading(Section::General, "[General]".into()), "\n".into()));
        }
        if local {
            layout.rows.push((Row::Heading(Section::Proxy, "[Proxy]".into()), "\n".into()));
        }
        layout
            .rows
            .push((Row::Heading(Section::Group, "[Proxy Group]".into()), "\n".into()));
        layout.rows.push((Row::Heading(Section::Rule, "[Rule]".into()), "\n".into()));
        layout
    }

    /// 按原始行位置更新注释。未识别的语句不消耗条目，也不会被当作注释覆盖。
    pub(super) fn apply(&mut self, section: Section, update: Update) {
        let (heading, fresh) = match section {
            Section::Proxy => ("[Proxy]", Row::Proxy(None, proxy::Form::default())),
            Section::Group => ("[Proxy Group]", Row::Group(None)),
            Section::Rule => ("[Rule]", Row::Rule(None)),
            _ => unreachable!(),
        };
        let eol = self
            .rows
            .iter()
            .find(|(_, e)| !e.is_empty())
            .map_or_else(|| "\n".into(), |(_, e)| e.clone());
        let mut pending = update.lines.into_iter().peekable();
        let mut removed = update.removed.into_iter();
        let mut active = false;
        let mut end = None;
        for (row, ending) in std::mem::take(&mut self.rows) {
            if let Row::Heading(current, _) = row {
                active = current == section;
            }
            if active {
                if row.comment().is_some() {
                    if let Some(Some(text)) = pending.next_if(Option::is_some) {
                        self.rows.push((Row::Other(text), ending));
                        end = Some(self.rows.len());
                    }
                    continue;
                }
                if row.is_item() {
                    if removed.next().unwrap_or(false) {
                        continue;
                    }
                    while let Some(Some(text)) = pending.next_if(Option::is_some) {
                        self.rows.push((Row::Other(text), eol.clone()));
                    }
                    if pending.next().is_none() {
                        continue;
                    }
                }
            }
            self.rows.push((row, ending));
            if active {
                end = Some(self.rows.len());
            }
        }
        if pending.peek().is_some() {
            let at = end.unwrap_or_else(|| {
                self.rows.push((Row::Heading(section, heading.into()), eol.clone()));
                self.rows.len()
            });
            self.rows.splice(
                at..at,
                pending.map(|line| (line.map_or_else(|| fresh.clone(), Row::Other), eol.clone())),
            );
        }
    }

    pub(super) fn has_proxy_section(&self) -> bool {
        self.rows.iter().any(|(r, _)| matches!(r, Row::Heading(Section::Proxy, _)))
    }
    /// 按原顺序借用区段标题、宿主行、注释及未建模语句。
    pub fn verbatim_lines(&self) -> impl Iterator<Item = &str> {
        self.rows.iter().filter_map(|(row, _)| match row {
            Row::Heading(_, s) | Row::Other(s) => Some(s.as_str()),
            _ => None,
        })
    }
}

fn heading(s: &str) -> Option<Section> {
    let (name, tail) = s.trim().strip_prefix('[')?.split_once(']')?;
    if !tail.trim().is_empty() && !is_comment(tail.trim_start()) {
        return None;
    }
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "general" => Section::General,
        "proxy" => Section::Proxy,
        "proxy group" => Section::Group,
        "rule" => Section::Rule,
        _ => Section::Other,
    })
}

impl ShadowrocketProfile {
    pub(super) fn entries<T: Clone, P>(&self, section: Section, items: &[T]) -> Vec<Entry<T, P>> {
        let mut entries = Vec::with_capacity(items.len());
        let mut items = items.iter().cloned().map(Entry::Item);
        let mut active = false;
        if let Some(layout) = &self.layout {
            for (row, _) in &layout.rows {
                if let Row::Heading(current, _) = row {
                    active = *current == section;
                } else if active && let Some(text) = row.comment() {
                    entries.push(Entry::Comment(text.to_owned()));
                } else if active
                    && row.is_item()
                    && let Some(item) = items.next()
                {
                    entries.push(item);
                }
            }
        }
        entries.extend(items);
        entries
    }

    fn read_row(&mut self, section: Section, line: &str) -> LineResult<Row> {
        if !line.trim().is_empty() && !is_comment(line.trim_start()) {
            match section {
                Section::General
                    if line
                        .split_once('=')
                        .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("update-url")) =>
                {
                    let tokens = Tokens::parse(line, Kind::Setting)?;
                    let [key, url] = tokens.fields.args.as_slice() else {
                        return Err("missing update URL");
                    };
                    let blank = url.is_empty();
                    if !blank {
                        if self.general.is_some() {
                            return Err("duplicate update URL");
                        }
                        self.general = Some(ShadowrocketGeneral::minimal(url).map_err(|_| "invalid update URL")?);
                    }
                    let key = key.clone();
                    let comment = tokens.fields.comment.clone();
                    let fields = tokens.fields.clone();
                    let style = tokens.style(&fields)?;
                    return Ok(Row::Update {
                        key,
                        comment,
                        style,
                        blank,
                    });
                }
                Section::Proxy => {
                    let tokens = Tokens::parse(line, Kind::Assignment)?;
                    if let Some((node, form)) = proxy::read(&tokens.fields)? {
                        let style = tokens.style(&proxy::write(&node, &form)?)?;
                        self.local_proxies.push(node);
                        return Ok(Row::Proxy(Some(style), form));
                    }
                }
                Section::Group => {
                    let tokens = Tokens::parse(line, Kind::Assignment)?;
                    if let Some(g) = group(&tokens.fields, ClientType::Shadowrocket)? {
                        let style = tokens.style(&g.fields()?)?;
                        self.proxy_groups.push(g);
                        return Ok(Row::Group(Some(style)));
                    }
                }
                Section::Rule => {
                    let tokens = Tokens::parse(line, Kind::Rule)?;
                    if let Some(rule) = main_rule(&tokens.fields, ClientType::Shadowrocket)? {
                        let style = tokens.style(&rule.fields()?)?;
                        self.rules.push(rule);
                        return Ok(Row::Rule(Some(style)));
                    }
                }
                _ => {}
            }
        }
        Ok(Row::Other(line.into()))
    }

    fn update_fields(&self, key: &str, comment: Option<String>) -> Fields {
        let url = self.general.as_ref().map_or("", |g| g.update_url.as_str());
        Fields::new(Kind::Setting, vec![key.into(), url.into()], comment)
    }

    /// 读取本地或远程 .conf，未设置更新地址时不会创建地址。
    pub fn decode(input: &str) -> Result<Self, ShadowrocketCodecError> {
        let mut doc = Self {
            general: None,
            local_proxies: vec![],
            proxy_groups: vec![],
            rules: vec![],
            layout: None,
        };
        let mut layout = ShadowrocketLayout {
            bom: input.starts_with('\u{feff}'),
            rows: vec![],
        };
        let mut section = Section::Other;
        for (i, raw) in input.strip_prefix('\u{feff}').unwrap_or(input).split_inclusive('\n').enumerate() {
            let line = raw.trim_end_matches('\n').trim_end_matches('\r');
            let row = if let Some(next) = heading(line) {
                section = next;
                Row::Heading(next, line.into())
            } else {
                doc.read_row(section, line)
                    .map_err(|reason| ShadowrocketCodecError { line: i + 1, reason })?
            };
            layout.rows.push((row, raw[line.len()..].into()));
        }
        doc.layout = Some(layout);
        Ok(doc)
    }

    /// 从当前字段生成原生文档，新增的组和规则附加在各自最后一个区段内。
    pub fn encode(&self) -> Result<String, ShadowrocketCodecError> {
        let rows = self.layout.as_ref().map_or(&[][..], |l| &l.rows[..]);
        let eol = rows.iter().find_map(|(_, e)| (!e.is_empty()).then_some(e.as_str())).unwrap_or("\n");
        let mut output = if self.layout.as_ref().is_some_and(|l| l.bom) {
            "\u{feff}".to_owned()
        } else {
            String::new()
        };
        let mut count = 0;
        let mut write = |line: LineResult<String>, end: &str| -> Result<(), ShadowrocketCodecError> {
            let err = |reason| ShadowrocketCodecError { line: count + 1, reason };
            let text = line.map_err(err)?;
            if text.contains(['\r', '\n']) || !matches!(end, "" | "\n" | "\r\n" | "\r") {
                return Err(err("invalid line break"));
            }
            if count > 0 && !output.ends_with(['\n', '\r']) {
                output.push_str(eol);
            }
            output.push_str(&text);
            output.push_str(end);
            count += 1;
            Ok(())
        };
        let mut groups = self.proxy_groups.iter();
        let mut proxies = self.local_proxies.iter();
        let mut rules = self.rules.iter();
        let update_slot = rows
            .iter()
            .position(|(r, _)| matches!(r, Row::Update { blank: false, .. }))
            .or_else(|| rows.iter().rposition(|(r, _)| matches!(r, Row::Update { .. })));
        let mut update = self.general.is_some() && update_slot.is_none();
        let mut ends = [None; 4];
        let mut current = None;
        for (i, (row, _)) in rows.iter().enumerate() {
            if let Row::Heading(section, _) = row {
                current = match section {
                    Section::General => Some(0),
                    Section::Group => Some(1),
                    Section::Rule => Some(2),
                    Section::Proxy => Some(3),
                    Section::Other => None,
                };
            }
            if let Some(slot) = current {
                ends[slot] = Some(i);
            }
        }
        let render = |fields: LineResult<Fields>, style: Option<&Style>| fields.map(|f| f.render(style));
        for (i, (row, end)) in rows.iter().enumerate() {
            match row {
                Row::Other(line) | Row::Heading(_, line) => write(Ok(line.clone()), end)?,
                Row::Proxy(style, form) => {
                    if let Some(p) = proxies.next() {
                        write(render(proxy::write(p, form), style.as_ref()), end)?;
                    }
                }
                Row::Update {
                    key,
                    comment,
                    style,
                    blank,
                } => {
                    if self.general.is_some() || *blank {
                        let f = if update_slot == Some(i) {
                            self.update_fields(key, comment.clone())
                        } else {
                            Fields::new(Kind::Setting, vec![key.clone(), String::new()], comment.clone())
                        };
                        write(Ok(f.render(Some(style))), end)?;
                    }
                }
                Row::Group(style) => {
                    if let Some(g) = groups.next() {
                        write(render(g.fields(), style.as_ref()), end)?;
                    }
                }
                Row::Rule(style) => {
                    if let Some(r) = rules.next() {
                        write(render(r.fields(), style.as_ref()), end)?;
                    }
                }
            }
            if ends[0] == Some(i) && update {
                write(Ok(self.update_fields("update-url", None).render(None)), eol)?;
                update = false;
            }
            if ends[3] == Some(i) {
                for p in proxies.by_ref() {
                    write(render(proxy::write(p, &proxy::Form::default()), None), eol)?;
                }
            }
            if ends[1] == Some(i) {
                for g in groups.by_ref() {
                    write(render(g.fields(), None), eol)?;
                }
            }
            if ends[2] == Some(i) {
                for r in rules.by_ref() {
                    write(render(r.fields(), None), eol)?;
                }
            }
        }
        if update {
            write(Ok("[General]".into()), eol)?;
            write(Ok(self.update_fields("update-url", None).render(None)), eol)?;
        }
        if proxies.len() != 0 {
            write(Ok("[Proxy]".into()), eol)?;
            for p in proxies {
                write(render(proxy::write(p, &proxy::Form::default()), None), eol)?;
            }
        }
        if groups.len() != 0 || self.layout.is_none() {
            write(Ok("[Proxy Group]".into()), eol)?;
            for g in groups {
                write(render(g.fields(), None), eol)?;
            }
        }
        if rules.len() != 0 || self.layout.is_none() {
            write(Ok("[Rule]".into()), eol)?;
            for r in rules {
                write(render(r.fields(), None), eol)?;
            }
        }
        Ok(output)
    }
}

impl std::str::FromStr for ShadowrocketProfile {
    type Err = ShadowrocketCodecError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::decode(input)
    }
}

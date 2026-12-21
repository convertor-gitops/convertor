//! 原生文档的区段顺序、换行与字段排版。已识别的声明仅在 SurgeProfile 中持有语义值。
use super::detached::Detached;
use super::entries::{Native, boolean};
use super::section::{self, directive};
use super::syntax::{Fields, Kind, Result as LineResult, Style, Tokens};
use super::{SectionEntry, SurgeHeader, SurgeLine, SurgeProfile, SurgeRuleSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 未参与编排的命名区段，例如 URL Rewrite 或模块扩展。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeSection {
    /// 方括号内的区段名称。
    pub name: String,
    /// 原始语句、注释及有序外部引用。
    pub lines: Vec<SurgeLine>,
}

/// 原生格式错误。只报告行号和原因，不回显凭据或订阅地址。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Surge line {line}: {reason}")]
pub struct SurgeCodecError {
    /// 解码时为原文物理行号，编码时为待写行号，从 1 开始。
    pub line: usize,
    /// 不含输入内容的错误说明。
    pub reason: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum End {
    Lf,
    CrLf,
    None,
}
impl End {
    fn split(line: &str) -> (&str, Self) {
        if let Some(body) = line.strip_suffix("\r\n") {
            (body, Self::CrLf)
        } else if let Some(body) = line.strip_suffix('\n') {
            (body, Self::Lf)
        } else {
            (line, Self::None)
        }
    }
    fn text(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::None => "",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) enum Section {
    Preamble,
    General,
    Proxy,
    Group,
    Rule,
    Ruleset(usize),
    Other(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Content {
    Header(Style),
    Entry(Option<Style>),
    // 普通序言、暂未建模的协议或规则只在这里保留原始语句。
    Verbatim(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Block {
    section: Section,
    heading: String,
    end: End,
    rows: Vec<(Content, End)>,
}

/// 只保存文档排版、区段位置和未解释的语句，随结构化文档一起序列化。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurgeLayout {
    bom: bool,
    blocks: Vec<Block>,
}

impl SurgeLayout {
    /// 规则集按名称匹配。只在具名区段之间调整排版，其他区段仍在原处。
    pub(super) fn align_rulesets(&mut self, origins: &[Option<usize>]) {
        let indices = self.blocks.iter().filter_map(|block| match block.section {
            Section::Ruleset(index) => Some(index),
            _ => None,
        });
        if indices.map(Some).eq(origins.iter().copied()) {
            return;
        }
        let end = Output::new(Some(self)).default_end;
        let retained: std::collections::HashSet<_> = origins.iter().flatten().copied().collect();
        let mut old = BTreeMap::new();
        let mut slots = Vec::new();
        for block in std::mem::take(&mut self.blocks) {
            if let Section::Ruleset(index) = block.section {
                if retained.contains(&index) {
                    slots.push(self.blocks.len());
                    old.insert(index, block);
                }
            } else {
                self.blocks.push(block);
            }
        }
        // 尚无对应布局的新增区段由 encode 在末尾生成。
        let Some(&last) = slots.last() else { return };
        let mut others = std::mem::take(&mut self.blocks).into_iter();
        let mut written = 0;
        for (index, origin) in origins.iter().enumerate() {
            let position = slots.get(index).copied().unwrap_or(last);
            self.blocks.extend(others.by_ref().take(position - written));
            written = position;
            let mut block = origin.and_then(|key| old.remove(&key)).unwrap_or_else(|| Block {
                section: Section::Ruleset(index),
                heading: String::new(),
                end,
                rows: vec![],
            });
            block.section = Section::Ruleset(index);
            self.blocks.push(block);
        }
        self.blocks.extend(others);
    }

    /// 注释增删不占用下一条实体的排版。未建模的原生语句不消耗 Entry。
    pub(super) fn sync_entries(&mut self, section: Section, removed: Vec<bool>, content: impl Iterator<Item = bool>) {
        let end = Output::new(Some(self)).default_end;
        let mut removed = removed.into_iter();
        let mut content = content.peekable();
        for block in self.blocks.iter_mut().filter(|block| block.section == section) {
            for row in std::mem::take(&mut block.rows) {
                match &row.0 {
                    Content::Entry(None) => {
                        if content.next_if_eq(&false).is_some() {
                            block.rows.push(row);
                        }
                    }
                    Content::Entry(Some(_)) => {
                        if removed.next().unwrap_or(false) {
                            continue;
                        }
                        while content.next_if_eq(&false).is_some() {
                            block.rows.push((Content::Entry(None), end));
                        }
                        if content.next().is_some() {
                            block.rows.push(row);
                        }
                    }
                    _ => block.rows.push(row),
                }
            }
        }
    }

    /// 位于序言或已知区段、当前模型没有解释的语句。
    pub fn verbatim_lines(&self) -> impl Iterator<Item = &str> {
        self.blocks.iter().flat_map(|b| &b.rows).filter_map(|(content, _)| match content {
            Content::Verbatim(line) => Some(line.as_str()),
            _ => None,
        })
    }
}

impl SurgeHeader {
    fn read(f: &Fields) -> LineResult<Self> {
        let [url] = f.args.as_slice() else {
            return Err("invalid managed URL");
        };
        let mut header = Self::new(url).map_err(|_| "invalid managed URL")?;
        let mut options = f.options.clone();
        header.interval = options
            .remove("interval")
            .map(|s| s.parse())
            .transpose()
            .map_err(|_| "invalid managed interval")?;
        header.strict = options.remove("strict").as_deref().map(boolean).transpose()?;
        header.extra = options;
        header.comment = f.comment.clone();
        Ok(header)
    }

    fn fields(&self) -> Fields {
        let mut row = Fields::new(Kind::Managed, vec![self.managed_config.as_str().into()], self.comment.clone());
        row.options = self.extra.clone();
        row.option("interval", self.interval);
        row.option("strict", self.strict);
        row
    }
}

fn parse_section<T: Native, P: Detached>(entries: &mut Vec<SectionEntry<T, P>>, line: &str) -> LineResult<Content> {
    let count = entries.len();
    let style = section::decode(entries, line)?;
    Ok(if count == entries.len() {
        Content::Verbatim(line.into())
    } else {
        Content::Entry(style)
    })
}

// 同时返回标题末尾的字节位置，改名时不改动括号内外的空白。
fn title(line: &str) -> Option<(&str, usize)> {
    let (head, tail) = line.split_once(']')?;
    let head = head.trim_end();
    let name = head.trim_start().strip_prefix('[')?.trim_start();
    let tail = tail.trim_start();
    (!name.is_empty() && (tail.is_empty() || super::syntax::is_comment(tail))).then_some((name, head.len()))
}

fn ruleset_name(title: &str) -> Option<&str> {
    let (keyword, rest) = title.split_once(char::is_whitespace)?;
    let name = rest.trim_start();
    (keyword.eq_ignore_ascii_case("ruleset") && name != "*").then_some(name)
}

impl Section {
    fn heading(self, name: &str, original: &str) -> String {
        if let Some((title, end)) = title(original) {
            // 只替换方括号里的可编辑名称。保留关键字、空白和右括号后的整段注释。
            let old = match self {
                Self::Ruleset(_) => ruleset_name(title).unwrap_or(title),
                Self::Other(_) => title,
                _ => return original.to_owned(),
            };
            let mut heading = original.to_owned();
            heading.replace_range(end - old.len()..end, name);
            return heading;
        }
        match self {
            Self::Ruleset(_) => format!("[Ruleset {name}]"),
            _ => format!("[{name}]"),
        }
    }
}

impl SurgeProfile {
    fn section(&mut self, name: &str) -> Section {
        match name.to_ascii_lowercase().as_str() {
            "general" => Section::General,
            "proxy" => Section::Proxy,
            "proxy group" => Section::Group,
            "rule" => Section::Rule,
            _ => {
                if let Some(name) = ruleset_name(name) {
                    let index = self.rule_providers.len();
                    self.rule_providers.push(SurgeRuleSet {
                        name: name.to_owned(),
                        rules: vec![],
                    });
                    Section::Ruleset(index)
                } else {
                    let index = self.other_sections.len();
                    self.other_sections.push(SurgeSection {
                        name: name.to_owned(),
                        lines: vec![],
                    });
                    Section::Other(index)
                }
            }
        }
    }

    fn read_line(&mut self, section: Section, line: &str) -> LineResult<Content> {
        match section {
            Section::Preamble if directive(line, "#!MANAGED-CONFIG") => {
                if self.header.is_some() {
                    return Err("duplicate managed header");
                }
                let tokens = Tokens::parse(line, Kind::Managed)?;
                let header = SurgeHeader::read(&tokens.fields)?;
                let style = tokens.style(&header.fields())?;
                self.header = Some(header);
                Ok(Content::Header(style))
            }
            Section::Preamble => Ok(Content::Verbatim(line.into())),
            Section::General => parse_section(&mut self.general.lines, line),
            Section::Proxy => parse_section(&mut self.proxies, line),
            Section::Group => parse_section(&mut self.proxy_groups, line),
            Section::Rule => parse_section(&mut self.rules, line),
            Section::Ruleset(i) => parse_section(&mut self.rule_providers[i].rules, line),
            Section::Other(i) => parse_section(&mut self.other_sections[i].lines, line),
        }
    }

    /// 只解析传入的配置。保留未托管文档、未识别区段和全部外部引用，不取源。
    pub fn decode(input: &str) -> Result<Self, SurgeCodecError> {
        let mut doc = Self::default();
        let mut layout = SurgeLayout {
            bom: input.starts_with('\u{feff}'),
            blocks: vec![],
        };
        let mut block = Block {
            section: Section::Preamble,
            heading: String::new(),
            end: End::None,
            rows: vec![],
        };
        for (i, raw) in input.strip_prefix('\u{feff}').unwrap_or(input).split_inclusive('\n').enumerate() {
            let (line, end) = End::split(raw);
            if let Some((name, _)) = title(line) {
                layout.blocks.push(block);
                block = Block {
                    section: doc.section(name),
                    heading: line.into(),
                    end,
                    rows: vec![],
                };
            } else {
                let content = doc
                    .read_line(block.section, line)
                    .map_err(|reason| SurgeCodecError { line: i + 1, reason })?;
                block.rows.push((content, end));
            }
        }
        layout.blocks.push(block);
        doc.layout = Some(layout);
        Ok(doc)
    }

    /// 用当前结构化字段重建文档。新建或追加的条目采用默认排版。
    pub fn encode(&self) -> Result<String, SurgeCodecError> {
        let blocks = self.layout.as_ref().map_or(&[][..], |layout| layout.blocks.as_slice());
        let mut out = Output::new(self.layout.as_ref());
        let mut cursors = BTreeMap::new();
        let mut last = BTreeMap::new();
        for (pos, block) in blocks.iter().enumerate() {
            last.insert(block.section, pos);
        }
        if let Some(header) = &self.header
            && !blocks.iter().flat_map(|b| &b.rows).any(|r| matches!(r.0, Content::Header(_)))
        {
            out.line(Ok(header.fields().render(None)), out.default_end)?;
            out.line(Ok(String::new()), out.default_end)?;
        }
        for (pos, block) in blocks.iter().enumerate() {
            let section = block.section;
            let Some((name, entries)) = self.contents(section) else { continue };
            if section != Section::Preamble {
                out.line(Ok(section.heading(&name, &block.heading)), block.end)?;
            }
            let cursor = cursors.entry(section).or_insert(0);
            for (content, end) in &block.rows {
                match content {
                    Content::Header(style) => {
                        if let Some(header) = &self.header {
                            out.line(Ok(header.fields().render(Some(style))), *end)?;
                        }
                    }
                    Content::Verbatim(line) => out.line(Ok(line.clone()), *end)?,
                    Content::Entry(style) => {
                        if let Some(row) = entries.row(*cursor, style.as_ref()) {
                            out.line(row, *end)?;
                        }
                        *cursor += 1;
                    }
                }
            }
            if last.get(&section) == Some(&pos) {
                out.remaining(entries, *cursor)?;
            }
        }
        let sections = [Section::General, Section::Proxy, Section::Group, Section::Rule]
            .into_iter()
            .chain((0..self.rule_providers.len()).map(Section::Ruleset))
            .chain((0..self.other_sections.len()).map(Section::Other));
        for section in sections {
            if last.contains_key(&section) {
                continue;
            }
            let Some((name, entries)) = self.contents(section) else { continue };
            if self.layout.is_some() && entries.is_empty() && !matches!(section, Section::Ruleset(_) | Section::Other(_)) {
                continue;
            }
            // 区段内的空行也会被解析成条目。只写用户给出的空行，避免新建文档
            // 经过一次编码再解码后多出 Blank("")。
            out.line(Ok(section.heading(&name, "")), out.default_end)?;
            out.remaining(entries, 0)?;
        }
        Ok(out.text)
    }

    fn contents(&self, section: Section) -> Option<(String, &dyn Rows)> {
        Some(match section {
            Section::Preamble => (String::new(), &Empty),
            Section::General => ("General".into(), &self.general.lines),
            Section::Proxy => ("Proxy".into(), &self.proxies),
            Section::Group => ("Proxy Group".into(), &self.proxy_groups),
            Section::Rule => ("Rule".into(), &self.rules),
            Section::Ruleset(i) => {
                let set = self.rule_providers.get(i)?;
                (set.name.clone(), &set.rules)
            }
            Section::Other(i) => {
                let other = self.other_sections.get(i)?;
                (other.name.clone(), &other.lines)
            }
        })
    }
}

trait Rows {
    fn row(&self, index: usize, style: Option<&Style>) -> Option<LineResult<String>>;
    fn is_empty(&self) -> bool;
}
struct Empty;
impl Rows for Empty {
    fn row(&self, _: usize, _: Option<&Style>) -> Option<LineResult<String>> {
        None
    }
    fn is_empty(&self) -> bool {
        true
    }
}
impl<T: Native, P: Detached> Rows for Vec<SectionEntry<T, P>> {
    fn row(&self, index: usize, style: Option<&Style>) -> Option<LineResult<String>> {
        self.get(index).map(|item| section::encode(item, style))
    }
    fn is_empty(&self) -> bool {
        self.is_empty()
    }
}

struct Output {
    text: String,
    count: usize,
    default_end: End,
}
impl Output {
    fn new(layout: Option<&SurgeLayout>) -> Self {
        let bom = layout.is_some_and(|l| l.bom);
        let default_end = layout
            .into_iter()
            .flat_map(|l| &l.blocks)
            .flat_map(|b| std::iter::once(b.end).chain(b.rows.iter().map(|r| r.1)))
            .find(|e| *e != End::None)
            .unwrap_or(End::Lf);
        Self {
            text: if bom { "\u{feff}".into() } else { String::new() },
            count: 0,
            default_end,
        }
    }
    fn line(&mut self, line: LineResult<String>, end: End) -> Result<(), SurgeCodecError> {
        let error = |reason| SurgeCodecError {
            line: self.count + 1,
            reason,
        };
        let line = line.map_err(error)?;
        if line.contains(['\r', '\n']) {
            return Err(error("embedded newline in field"));
        }
        if self.count > 0 && !self.text.ends_with('\n') {
            self.text.push_str(self.default_end.text());
        }
        self.text.push_str(&line);
        self.text.push_str(end.text());
        self.count += 1;
        Ok(())
    }
    fn remaining(&mut self, rows: &dyn Rows, mut cursor: usize) -> Result<(), SurgeCodecError> {
        while let Some(row) = rows.row(cursor, None) {
            self.line(row, self.default_end)?;
            cursor += 1;
        }
        Ok(())
    }
}

impl std::str::FromStr for SurgeProfile {
    type Err = SurgeCodecError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::decode(input)
    }
}

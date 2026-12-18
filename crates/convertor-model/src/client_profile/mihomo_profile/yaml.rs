//! yaml-rust2 负责语法和标量解码。根据事件位置拆出各字段的排版，
//! 只在标量的原生拼写不同于模型写法时保留例外。布局不持有整份 YAML。
use super::{MihomoCodecError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::str::Chars;
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Document {
    prefix: String,
    root: Style,
    suffix: String,
    eol: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Style {
    Scalar {
        quote: Option<char>,
        in_flow: bool,
        spelling: Option<(Value, String)>,
    },
    Collection {
        mapping: bool,
        flow: bool,
        indent: usize,
        children: Vec<Child>,
        tail: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Child {
    key: Option<String>,
    before: String,
    style: Style,
    /// 仅记录锚点编号。合并时查找定义，不在布局里复制节点参数。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    anchor: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alias: Option<usize>,
    // 例如显式 use: [] 与缺省 use 在模型中同为一个空列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    empty: Option<Value>,
}

struct Parsed {
    start: usize,
    end: usize,
    value: Value,
    style: Style,
}

impl Document {
    // 一次只展开已在顶层声明的模板，不递归跟随别名链。写回时仅输出本地覆盖。
    pub fn templates(&self, root: &mut Value, reading: bool) -> Result<()> {
        let Style::Collection { children, .. } = &self.root else {
            return Ok(());
        };
        let templates: std::collections::BTreeMap<_, _> = children
            .iter()
            .filter_map(|field| {
                let id = field.anchor?;
                let object = root.get(field.key.as_ref()?)?.as_object()?;
                Some((id, object.clone()))
            })
            .collect();
        let mut remaining = 16 * 1024 * 1024usize;
        for field in children {
            let Some(name) = field.key.as_deref() else { continue };
            if !matches!(name, "proxies" | "proxy-groups" | "proxy-providers" | "rule-providers") {
                continue;
            }
            let Style::Collection { children: entries, .. } = &field.style else {
                continue;
            };
            for (i, entry) in entries.iter().enumerate() {
                let Style::Collection { children: fields, .. } = &entry.style else {
                    continue;
                };
                let Some(items) = root.get_mut(name) else { continue };
                let item = match &entry.key {
                    Some(k) => items.get_mut(k),
                    None => items.get_mut(i),
                };
                let Some(map) = item.and_then(Value::as_object_mut) else { continue };
                let has = |key: &str| fields.iter().any(|c| c.key.as_deref() == Some(key));
                if !reading {
                    // 规则集可以省略 classical。WireGuard 单对端可直接写在节点上。
                    if name == "rule-providers" && !has("behavior") && map.get("behavior").and_then(Value::as_str) == Some("classical") {
                        map.remove("behavior");
                    }
                    if has("public-key")
                        && !has("peers")
                        && map.get("type").and_then(Value::as_str) == Some("wireguard")
                        && map.get("peers").and_then(Value::as_array).is_some_and(|a| a.len() == 1)
                        && let Some(Value::Array(peers)) = map.remove("peers")
                        && let Some(Value::Object(peer)) = peers.into_iter().next()
                    {
                        map.extend(peer);
                    }
                }
                let Some(id) = fields.iter().find(|c| c.key.as_deref() == Some("<<")).and_then(|c| c.alias) else {
                    continue;
                };
                let Some(template) = templates.get(&id) else { continue };
                for (key, v) in template {
                    if has(key) {
                        continue;
                    }
                    if reading {
                        remaining = remaining
                            .checked_sub(key.len() + v.to_string().len())
                            .ok_or_else(|| super::invalid("excessive YAML alias expansion"))?;
                        map.insert(key.clone(), v.clone());
                    } else if map.get(key) == Some(v) {
                        map.remove(key);
                    }
                }
            }
        }
        Ok(())
    }
    pub fn keys(&self, field: &str) -> Vec<String> {
        let Style::Collection { children, .. } = &self.root else {
            return vec![];
        };
        let Some(Style::Collection { children, .. }) = children.iter().find(|c| c.key.as_deref() == Some(field)).map(|c| &c.style) else {
            return vec![];
        };
        children.iter().filter_map(|c| c.key.clone()).collect()
    }
    pub fn contains(&self, field: &str) -> bool {
        matches!(&self.root,Style::Collection{children,..} if children.iter().any(|c|c.key.as_deref()==Some(field)))
    }
    pub fn bind(&mut self, value: &Value) {
        self.root.bind(value);
    }
    pub fn write(&self, value: &Value, replacements: &std::collections::BTreeMap<&str, String>) -> String {
        let mut out = self.prefix.clone();
        if !out.is_empty()
            && matches!(&self.root,Style::Collection{children,..} if children.is_empty())
            && value.as_object().is_some_and(|v| !v.is_empty())
            && !out.ends_with(['\n', '\u{feff}'])
        {
            out.push_str(&self.eol);
        }
        self.root.write(value, &self.eol, &mut out, Some(replacements));
        out.push_str(&self.suffix);
        out
    }
}

fn plain(s: &str) -> Value {
    match s {
        "" | "~" | "null" | "Null" | "NULL" => Value::Null,
        "true" | "True" | "TRUE" => true.into(),
        "false" | "False" | "FALSE" => false.into(),
        _ => s
            .parse::<serde_json::Number>()
            .map(Value::Number)
            .unwrap_or_else(|_| Value::String(s.into())),
    }
}

fn scalar(v: &Value, quote: Option<char>, in_flow: bool) -> String {
    let Value::String(s) = v else { return v.to_string() };
    if quote == Some('\'') && !s.chars().any(char::is_control) {
        return format!("'{}'", s.replace('\'', "''"));
    }
    let simple = !s.is_empty()
        && s.trim() == s
        && !s.chars().any(char::is_control)
        && !s.starts_with(['-', '!', '?', '@', '%', '&', '*', '\'', '"', '|', '>', '#', '\u{0060}'])
        && !s.starts_with(['[', '{', ']', '}', ','])
        && !s.ends_with(':')
        && !s.contains(": ")
        && !s.contains(" #")
        && !(in_flow && s.contains([',', '[', ']', '{', '}']))
        && plain(s).is_string();
    if quote.is_none() && simple { s.clone() } else { v.to_string() }
}

impl Style {
    // 用投影后的标量作比较基准，正常字段不留下原始值副本。
    fn bind(&mut self, value: &Value) {
        match self {
            Self::Scalar { quote, spelling, in_flow } => {
                if let Some((baseline, raw)) = spelling {
                    if scalar(value, *quote, *in_flow) == *raw {
                        *spelling = None
                    } else {
                        *baseline = value.clone()
                    }
                }
            }
            Self::Collection { children, .. } => {
                for (i, child) in children.iter_mut().enumerate() {
                    if let Some(v) = child.get(value, i) {
                        child.empty = None;
                        child.style.bind(v);
                    }
                }
            }
        }
    }
    fn write(&self, value: &Value, eol: &str, out: &mut String, replacements: Option<&std::collections::BTreeMap<&str, String>>) {
        let Self::Collection {
            mapping,
            flow,
            indent,
            children,
            tail,
        } = self
        else {
            if let Self::Scalar { quote, spelling, in_flow } = self {
                if let Some((original, raw)) = spelling
                    && original == value
                {
                    out.push_str(raw);
                } else {
                    out.push_str(&scalar(value, *quote, *in_flow));
                }
            }
            return;
        };
        if (*mapping && !value.is_object()) || (!*mapping && !value.is_array()) {
            out.push_str(&value.to_string());
            return;
        }
        if *flow {
            out.push(if *mapping { '{' } else { '[' });
        }
        let mut first = true;
        for (i, child) in children.iter().enumerate() {
            let Some(v) = child.get(value, i).or(child.empty.as_ref()) else {
                continue;
            };
            let mut before = child.before.as_str();
            if first && i > 0 {
                if *flow {
                    before = before.trim_start().strip_prefix(',').unwrap_or(before);
                } else {
                    before = before.trim_start();
                }
            }
            out.push_str(before);
            // 空的块值以冒号或横线结束，后来填入内容时必须补一个分隔空格。
            if let Self::Scalar {
                spelling: Some((baseline, raw)),
                ..
            } = &child.style
                && raw.is_empty()
                && baseline != v
                && before.ends_with([':', '-'])
            {
                out.push(' ');
            }
            if let Some(raw) = child.key.as_ref().and_then(|k| replacements?.get(k.as_str())) {
                out.push_str(raw);
            } else {
                child.style.write(v, eol, out, None);
            }
            first = false;
        }
        let mut append = |name: Option<&str>, v: &Value| {
            if !first {
                if *flow {
                    out.push_str(", ");
                } else {
                    out.push_str(eol);
                    out.extend(std::iter::repeat_n(' ', *indent));
                }
            }
            if let Some(key) = name {
                out.push_str(&scalar(&Value::String(key.into()), None, *flow));
                out.push_str(": ");
            } else if !flow {
                out.push_str("- ");
            }
            if let Some(raw) = name.and_then(|k| replacements?.get(k)) {
                out.push_str(raw);
            } else {
                out.push_str(&v.to_string());
            }
            first = false;
        };
        if let Some(map) = value.as_object() {
            for (key, v) in map {
                if !children.iter().any(|c| c.key.as_ref() == Some(key)) {
                    append(Some(key), v);
                }
            }
        } else if let Some(items) = value.as_array() {
            for v in items.iter().skip(children.len()) {
                append(None, v);
            }
        }
        if first && !flow && !children.is_empty() {
            // YAML 允许块序列的横线与父键齐头，空的流式 [] 则必须缩进。
            if !mapping && out.ends_with('\n') {
                out.push_str("  ");
            }
            out.push_str(if *mapping { "{}" } else { "[]" });
        }
        if first && *flow {
            out.push_str(tail.trim_start().strip_prefix(',').unwrap_or(tail));
        } else {
            out.push_str(tail);
        }
    }
}

impl Child {
    fn get<'v>(&self, value: &'v Value, i: usize) -> Option<&'v Value> {
        match &self.key {
            Some(key) => value.get(key),
            None => value.get(i),
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    parser: Parser<Chars<'a>>,
    // Marker 的列号以字符计，不能直接用来切带有中文或 emoji 的 UTF-8 字符串。
    lines: Vec<usize>,
}

impl<'a> Reader<'a> {
    fn at(&self, mark: Marker) -> usize {
        let Some(&line) = self.lines.get(mark.line() - 1) else {
            return self.text.len();
        };
        line + self.text[line..]
            .char_indices()
            .nth(mark.col())
            .map_or(self.text.len() - line, |(i, _)| i)
    }
    fn next(&mut self) -> Result<(Event, Marker)> {
        self.parser
            .next_token()
            .map_err(|e| MihomoCodecError::at(e.marker().line(), "invalid YAML"))
    }
    fn atom(&self, mark: Marker, text: String, style: TScalarStyle, in_flow: bool) -> Result<Parsed> {
        let mut start = self.at(mark);
        let quote = match style {
            TScalarStyle::SingleQuoted => Some('\''),
            TScalarStyle::DoubleQuoted => Some('"'),
            _ => None,
        };
        let end = if let Some(q) = quote {
            let mut iter = self.text[start..].char_indices().skip(1).peekable();
            loop {
                let Some((i, ch)) = iter.next() else {
                    return Err(MihomoCodecError::at(mark.line(), "unclosed YAML string"));
                };
                if q == '"' && ch == '\\' {
                    iter.next();
                    continue;
                }
                if ch == q {
                    if ch == '\'' && iter.peek().is_some_and(|(_, c)| *c == '\'') {
                        iter.next();
                        continue;
                    }
                    break start + i + 1;
                }
            }
        } else if matches!(style, TScalarStyle::Literal | TScalarStyle::Folded) {
            // 块标量的标记位于首个内容行，向前找到 | 或 >，保留缩进和折叠指令。
            let body = *self.lines.get(mark.line() - 1).unwrap_or(&self.text.len());
            let previous = self.text[..body].trim_end();
            let indicator = if style == TScalarStyle::Literal { '|' } else { '>' };
            start = previous
                .rfind(indicator)
                .ok_or_else(|| MihomoCodecError::at(mark.line(), "missing block indicator"))?;
            let mut end = body;
            for line in self.text[body..].split_inclusive('\n') {
                if !line.trim().is_empty() && line.len() - line.trim_start().len() < mark.col() {
                    break;
                }
                end += line.len();
            }
            self.text[..end].trim_end_matches(['\r', '\n']).len().max(start + 1)
        } else if self.text[start..].starts_with(&text) {
            start + text.len()
        } else {
            // 折行的普通标量：解析器已把行间空白折成一个空格。
            let mut n = start;
            for part in text.split_whitespace() {
                let s = self.text[n..].trim_start();
                if !s.starts_with(part) {
                    return Err(MihomoCodecError::at(mark.line(), "unsupported folded scalar"));
                }
                n = self.text.len() - s.len() + part.len();
            }
            n
        };
        let value = if style == TScalarStyle::Plain {
            plain(&text)
        } else {
            Value::String(text)
        };
        Ok(Parsed {
            start,
            end,
            value,
            style: Style::Scalar {
                in_flow,
                quote,
                spelling: Some((Value::Null, self.text[start..end].to_owned())),
            },
        })
    }
    fn node(&mut self, depth: usize, in_flow: bool) -> Result<Parsed> {
        let (event, mark) = self.next()?;
        let error = |reason| MihomoCodecError::at(mark.line(), reason);
        if depth > 100 {
            return Err(error("YAML nesting limit exceeded"));
        }
        let mapping = match event {
            Event::Scalar(text, style, ..) => return self.atom(mark, text, style, in_flow),
            Event::Alias(_) => {
                // 保留引用拼写，不递归展开外部锚点。
                let start = self.at(mark);
                let name = self.text[start..]
                    .split([',', ' ', '\n', '\r', '\t', '}', ']'])
                    .next()
                    .unwrap_or("");
                return Ok(Parsed {
                    start,
                    end: start + name.len(),
                    value: name.into(),
                    style: Style::Scalar {
                        in_flow,
                        quote: None,
                        spelling: Some((Value::Null, name.into())),
                    },
                });
            }
            Event::MappingStart(..) => true,
            Event::SequenceStart(..) => false,
            _ => return Err(error("expected a YAML node")),
        };
        let mut start = self.at(mark);
        let flow = self.text[start..].starts_with(if mapping { '{' } else { '[' });
        let mut children = Vec::new();
        let mut map = Map::new();
        let mut list = Vec::new();
        let mut cursor = start + usize::from(flow);
        let mut indent = mark.col();
        let tail = loop {
            let (next, loc) = self
                .parser
                .peek()
                .map_err(|e| MihomoCodecError::at(e.marker().line(), "invalid YAML"))?
                .clone();
            if matches!(next, Event::MappingEnd | Event::SequenceEnd) {
                self.next()?;
                if flow {
                    let end = self.at(loc) + 1;
                    let tail = self
                        .text
                        .get(cursor..end)
                        .ok_or_else(|| error("invalid flow collection range"))?
                        .to_owned();
                    cursor = end;
                    break tail;
                }
                break String::new();
            }
            let key = if mapping {
                let (Event::Scalar(key, ..), pos) = self.next()? else {
                    return Err(error("expected a scalar YAML key"));
                };
                if children.is_empty() && !flow {
                    start = self.at(pos);
                    indent = pos.col();
                    cursor = start;
                }
                if map.contains_key(&key) {
                    return Err(MihomoCodecError::at(pos.line(), "duplicate YAML key"));
                }
                Some(key)
            } else {
                None
            };
            let (anchor, alias) = match self.parser.peek().map_err(|_| error("invalid YAML"))?.0 {
                Event::Scalar(_, _, id, _) | Event::MappingStart(id, _) | Event::SequenceStart(id, _) if id != 0 => (Some(id), None),
                Event::Alias(id) => (None, Some(id)),
                _ => (None, None),
            };
            let mut item = self.node(depth + 1, flow)?;
            if !flow && !mapping && children.is_empty() {
                // 不缩进序列的起始标记可能正好是第一项本身。
                let line_start = self.text[..item.start].rfind('\n').map_or(0, |i| i + 1);
                let pre = &self.text[line_start..item.start];
                if let Some(hyphen) = pre.rfind('-')
                    && pre[hyphen + 1..].trim().is_empty()
                    && start > line_start + hyphen
                {
                    start = line_start + hyphen;
                    indent = hyphen;
                    cursor = start;
                }
            }
            if item.start == item.end && item.value.is_null() {
                let before = self.text.get(cursor..item.start).ok_or_else(|| error("invalid empty value"))?;
                item.start = cursor + before.find(if mapping { ':' } else { '-' }).map_or(before.len(), |i| i + 1);
                item.end = item.start;
            }
            let before = self
                .text
                .get(cursor..item.start)
                .ok_or_else(|| error("invalid YAML layout range"))?
                .to_owned();
            cursor = item.end;
            let empty = match &item.value {
                Value::Array(a) if a.is_empty() => Some(Value::Array(vec![])),
                Value::Object(m) if m.is_empty() => Some(Value::Object(Map::new())),
                Value::Null => Some(Value::Null),
                _ => None,
            };
            if let Some(k) = &key {
                map.insert(k.clone(), item.value);
            } else {
                list.push(item.value);
            }
            children.push(Child {
                anchor,
                alias,
                empty,
                key,
                before,
                style: item.style,
            });
        };
        Ok(Parsed {
            start,
            end: cursor,
            value: if mapping { Value::Object(map) } else { Value::Array(list) },
            style: Style::Collection {
                mapping,
                flow,
                indent,
                children,
                tail,
            },
        })
    }
}

pub(super) fn parse(input: &str) -> Result<(Document, Value)> {
    let text = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut reader = Reader {
        text,
        parser: Parser::new_from_str(text),
        lines: std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect(),
    };
    reader.next()?;
    let (event, mark) = reader.next()?;
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" }.to_owned();
    if event == Event::StreamEnd {
        return Ok((
            Document {
                prefix: input.into(),
                root: Style::Collection {
                    mapping: true,
                    flow: false,
                    indent: 0,
                    children: vec![],
                    tail: String::new(),
                },
                suffix: String::new(),
                eol,
            },
            Value::Object(Map::new()),
        ));
    }
    if event != Event::DocumentStart {
        return Err(MihomoCodecError::at(mark.line(), "missing YAML document"));
    }
    let parsed = reader.node(0, false)?;
    if !parsed.value.is_object() {
        return Err(MihomoCodecError::at(mark.line(), "expected a YAML mapping"));
    }
    if reader.next()?.0 != Event::DocumentEnd || reader.next()?.0 != Event::StreamEnd {
        return Err(MihomoCodecError::at(mark.line(), "expected a single YAML document"));
    }
    let layout = Document {
        prefix: input[..input.len() - text.len() + parsed.start].into(),
        root: parsed.style,
        suffix: text[parsed.end..].into(),
        eol,
    };
    Ok((layout, parsed.value))
}

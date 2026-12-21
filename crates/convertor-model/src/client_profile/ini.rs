//! 只为结构化行保留分隔符、引号和非规范拼写。字段值由当前模型提供。
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

pub(super) type Result<T> = std::result::Result<T, &'static str>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Kind {
    Plain,
    Setting,
    Assignment,
    Rule,
    Provider,
    Managed,
}

#[derive(Clone)]
pub(super) struct Fields {
    pub kind: Kind,
    pub args: Vec<String>,
    pub options: BTreeMap<String, String>,
    pub repeated: BTreeMap<String, Vec<String>>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Key {
    Arg(usize),
    Option(String),
    Repeated(String, usize),
    Comment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Cell {
    before: String,
    key: Key,
    quoted: bool,
    // 只在原拼写有别于标准写法时需要，例如 IPv6 展开形式、带前导零的端口。
    #[serde(skip_serializing_if = "Option::is_none")]
    spelling: Option<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Style {
    kind: Kind,
    cells: Vec<Cell>,
    tail: String,
}

fn unquote(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && matches!(chars.peek(), Some('"' | '\\')) {
            out.push(chars.next().unwrap());
        } else {
            out.push(ch);
        }
    }
    out
}

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn render_value(value: &str, key: &Key, quoted: bool, kind: Kind) -> String {
    if matches!(key, Key::Comment) {
        if is_comment(value) {
            return value.to_owned();
        }
        return format!("// {value}");
    }
    let needs_quotes = value.contains('"')
        || (kind != Kind::Managed && value.contains(','))
        || (kind == Kind::Managed && value.contains(char::is_whitespace))
        || value.trim() != value
        || (matches!(key, Key::Arg(_)) && kind == Kind::Assignment && value.contains('='))
        || value.match_indices(['#', ';', '/']).any(|(i, _)| starts_comment_at(value, i));
    if quoted || needs_quotes { quote(value) } else { value.to_owned() }
}

pub(super) fn is_comment(text: &str) -> bool {
    text.starts_with(['#', ';']) || text.starts_with("//")
}

/// 业务层可以直接给出注释正文。写回 INI 时保留原有标记，不让正文变成配置指令。
pub(super) fn comment_line(text: String) -> String {
    let body = text.trim_start();
    if body.is_empty() || (is_comment(body) && !body.starts_with("#!")) {
        text
    } else {
        format!("# {text}")
    }
}

// 解码和写出共用边界判断，避免值内的 Tab 等空白让后半段被误读成注释。
fn starts_comment_at(text: &str, index: usize) -> bool {
    (index == 0 || text[..index].ends_with(char::is_whitespace)) && is_comment(&text[index..])
}

impl Fields {
    pub fn new(kind: Kind, args: Vec<String>, comment: Option<String>) -> Self {
        Self {
            kind,
            args,
            options: BTreeMap::new(),
            repeated: BTreeMap::new(),
            comment,
        }
    }

    pub fn option(&mut self, key: &str, value: Option<impl ToString>) {
        if let Some(value) = value {
            self.options.insert(key.to_owned(), value.to_string());
        }
    }

    fn get(&self, key: &Key) -> Option<&str> {
        match key {
            Key::Arg(index) => self.args.get(*index).map(String::as_str),
            Key::Option(name) => self.options.get(name).map(String::as_str),
            Key::Repeated(name, i) => self.repeated.get(name)?.get(*i).map(String::as_str),
            Key::Comment => self.comment.as_deref(),
        }
    }

    fn len(&self) -> usize {
        self.args.len() + self.options.len() + self.repeated.values().map(Vec::len).sum::<usize>() + usize::from(self.comment.is_some())
    }

    /// YAML 中新建的规则标量沿用紧凑分隔符，字段引号和注释的边界与解码一致。
    pub fn compact_rule(&self) -> String {
        debug_assert_eq!(self.kind, Kind::Rule);
        let mut line = self
            .args
            .iter()
            .enumerate()
            .map(|(i, v)| render_value(v, &Key::Arg(i), false, self.kind))
            .collect::<Vec<_>>()
            .join(",");
        if let Some(comment) = &self.comment {
            line.push(' ');
            line.push_str(&render_value(comment, &Key::Comment, false, self.kind));
        }
        line
    }

    pub fn render(&self, style: Option<&Style>) -> String {
        if self.kind == Kind::Plain {
            return self.args[0].clone();
        }

        let style = style.filter(|s| s.kind == self.kind);
        let cells = style.map_or(&[][..], |s| &s.cells[..]);
        let mut line = match (style, self.kind) {
            (None, Kind::Provider) => "#!include ".to_owned(),
            (None, Kind::Managed) => "#!MANAGED-CONFIG ".to_owned(),
            _ => String::new(),
        };

        // 原有字段按原位置写出，删除只移除对应字段及它自己的分隔符。
        // 新位置参数紧跟最后一个位置参数，新键值对放到行末注释之前。
        let mut seen = BTreeSet::new();
        let mut comment_cell = None;
        let mut next_arg = 0;
        let mut args_end = line.len();
        for cell in cells {
            if cell.key == Key::Comment {
                comment_cell = Some(cell);
                continue;
            }
            let Some(value) = self.get(&cell.key) else { continue };
            cell.write(&mut line, value, self.kind);
            match cell.key {
                Key::Arg(i) => {
                    next_arg = i + 1;
                    args_end = line.len();
                }
                _ => {
                    seen.insert(&cell.key);
                }
            }
        }

        if next_arg < self.args.len() {
            let suffix = line.split_off(args_end);
            let separator = argument_separator(cells);
            for (i, arg) in self.args.iter().enumerate().skip(next_arg) {
                if i > 0 {
                    line.push_str(if matches!(self.kind, Kind::Assignment | Kind::Setting) && i == 1 {
                        " = "
                    } else {
                        separator
                    });
                }
                line.push_str(&render_value(arg, &Key::Arg(i), false, self.kind));
            }
            line.push_str(&suffix);
        }

        let mut add = |key: Key, name: &str, value: &str| {
            if seen.contains(&key) {
                return;
            }
            write_option_prefix(&mut line, cells, self.kind, name);
            line.push_str(&render_value(value, &key, false, self.kind));
        };
        for (key, value) in &self.options {
            add(Key::Option(key.clone()), key, value);
        }
        for (key, values) in &self.repeated {
            for (i, value) in values.iter().enumerate() {
                add(Key::Repeated(key.clone(), i), key, value);
            }
        }
        if let Some(comment) = &self.comment {
            if let Some(cell) = comment_cell {
                cell.write(&mut line, comment, self.kind);
            } else {
                line.push(' ');
                line.push_str(&render_value(comment, &Key::Comment, false, self.kind));
            }
        }
        if let Some(style) = style {
            line.push_str(&style.tail);
        }
        line
    }
}

impl Cell {
    fn write(&self, line: &mut String, value: &str, kind: Kind) {
        line.push_str(&self.before);
        if let Some((normal, original)) = &self.spelling
            && value == normal
        {
            line.push_str(original);
        } else {
            line.push_str(&render_value(value, &self.key, self.quoted, kind));
        }
    }
}

// 逗号与两侧空白一起复用。只有一个位置参数时也可从相邻键值对借用。
fn argument_separator(cells: &[Cell]) -> &str {
    if let Some(cell) = cells.iter().rev().find(|c| matches!(c.key, Key::Arg(_)) && c.before.contains(',')) {
        return &cell.before;
    }
    cells
        .iter()
        .find_map(|c| {
            let (separator, _) = option_prefix(c)?;
            separator.contains(',').then_some(separator)
        })
        .unwrap_or(", ")
}

// 键值对的 before 形如 ",  TiMeOut = "。剥离旧键名，分别取得 ",  " 和 " = "。
fn option_prefix(cell: &Cell) -> Option<(&str, &str)> {
    let (Key::Option(key) | Key::Repeated(key, _)) = &cell.key else {
        return None;
    };
    let lhs = cell.before.split_once('=')?.0.trim_end();
    let separator = lhs.get(..lhs.len().checked_sub(key.len())?)?;
    Some((separator, &cell.before[lhs.len()..]))
}

fn write_option_prefix(line: &mut String, cells: &[Cell], kind: Kind, name: &str) {
    let (separator, assignment) = cells
        .iter()
        .rev()
        .find_map(option_prefix)
        .unwrap_or_else(|| (if kind == Kind::Managed { " " } else { argument_separator(cells) }, "="));
    line.push_str(separator);
    line.push_str(name);
    line.push_str(assignment);
}

/// 扫描时保留各值的字节区间，解码结束后丢弃区间，只把排版写入布局。
pub(super) struct Tokens<'a> {
    line: &'a str,
    spans: Vec<(Key, Range<usize>, bool)>,
    pub fields: Fields,
}

impl<'a> Tokens<'a> {
    fn push(&mut self, range: Range<usize>, assignment: Option<usize>) -> Result<()> {
        let line = self.line;
        let (key, start) = if let Some(eq) = assignment {
            let key = line[range.start..eq].trim().to_ascii_lowercase();
            if key.is_empty() || self.fields.options.contains_key(&key) {
                return Err("empty or duplicate option");
            }
            if matches!(key.as_str(), "args" | "addresses") && self.fields.args.get(1).is_some_and(|v| v.eq_ignore_ascii_case("external")) {
                let index = self.fields.repeated.get(&key).map_or(0, Vec::len);
                (Key::Repeated(key, index), eq + 1)
            } else {
                (Key::Option(key), eq + 1)
            }
        } else {
            (Key::Arg(self.fields.args.len()), range.start)
        };
        // 空值后的空白属于下一个分隔符或行末注释，不能当成等号后的缩进。
        let raw = line[start..range.end].trim_end();
        let start = start + raw.len() - raw.trim_start().len();
        let raw = raw.trim_start();
        let quoted = raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"');
        let value = if quoted { unquote(&raw[1..raw.len() - 1]) } else { raw.to_owned() };
        match &key {
            Key::Arg(_) => self.fields.args.push(value),
            Key::Option(key) => {
                self.fields.options.insert(key.clone(), value);
            }
            Key::Repeated(key, _) => self.fields.repeated.entry(key.clone()).or_default().push(value),
            Key::Comment => unreachable!(),
        }
        self.spans.push((key, start..start + raw.len(), quoted));
        Ok(())
    }

    pub fn parse(line: &'a str, kind: Kind) -> Result<Self> {
        let mut tokens = Self {
            line,
            spans: vec![],
            fields: Fields::new(kind, vec![], None),
        };
        let mut start = line.len() - line.trim_start().len();
        start += match kind {
            Kind::Managed => "#!MANAGED-CONFIG".len(),
            Kind::Provider => "#!include".len(),
            _ => 0,
        };
        let mut quoted = false;
        let mut escaped = false;
        let mut assignment = None;
        let mut end = line.len();
        let offset = start;
        for (i, c) in line.char_indices().filter(|(i, _)| *i >= offset) {
            if escaped {
                escaped = false;
                continue;
            }
            if quoted && c == '\\' {
                escaped = true;
                continue;
            }
            if c == '"' {
                quoted = !quoted;
                continue;
            }
            if quoted {
                continue;
            }
            if matches!(c, '#' | ';' | '/') && starts_comment_at(line, i) {
                end = i;
                break;
            }
            let n = tokens.fields.args.len();
            if c == '=' && matches!(kind, Kind::Assignment | Kind::Setting) && n == 0 {
                tokens.push(start..i, None)?;
                start = i + 1;
            } else if c == '=' && ((kind == Kind::Assignment && n >= 2) || (kind == Kind::Managed && n >= 1)) {
                assignment.get_or_insert(i);
            } else if (!matches!(kind, Kind::Managed | Kind::Setting) && c == ',') || (kind == Kind::Managed && c.is_whitespace()) {
                if kind != Kind::Managed || !line[start..i].trim().is_empty() {
                    tokens.push(start..i, assignment.take())?;
                }
                start = i + c.len_utf8();
            }
        }
        if quoted {
            return Err("unterminated quoted value");
        }
        if kind != Kind::Managed || !line[start..end].trim().is_empty() {
            tokens.push(start..end, assignment)?;
        }
        if end < line.len() {
            tokens.fields.comment = Some(line[end..].to_owned());
            tokens.spans.push((Key::Comment, end..line.len(), false));
        }
        Ok(tokens)
    }

    pub fn style(self, canonical: &Fields) -> Result<Style> {
        let mut cursor = 0;
        let mut cells = Vec::with_capacity(self.spans.len());
        if canonical.len() != self.spans.len() {
            return Err("inconsistent field count");
        }
        for (key, span, quoted) in self.spans {
            let value = canonical.get(&key).ok_or("missing option in projection")?;
            let original = &self.line[span.clone()];
            let spelling = (original != render_value(value, &key, quoted, canonical.kind)).then(|| (value.to_owned(), original.to_owned()));
            cells.push(Cell {
                before: self.line[cursor..span.start].to_owned(),
                key,
                quoted,
                spelling,
            });
            cursor = span.end;
        }
        Ok(Style {
            kind: canonical.kind,
            cells,
            tail: self.line[cursor..].to_owned(),
        })
    }
}

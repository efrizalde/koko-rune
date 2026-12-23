//! YAML front matter for the Markdown preview (v1
//! `dock/frontMatter.ts` at 62b5248, #172/#1609): split a
//! leading `---` block, model its top-level entries as line
//! spans, and rewrite only the entry an edit touches.
//! Unedited entries keep their raw lines byte for byte —
//! comments, blank lines and quoting included.
//!
//! Editable entries are top-level scalars and lists of
//! scalars (block or flow). Nested maps, block scalars,
//! anchors/tags and multi-line plain scalars parse as
//! read-only entries: shown, never rewritten. Anything this
//! parser cannot model exactly makes the whole block
//! malformed (`None`), and the preview renders the source
//! as-is. Hand-rolled on purpose: the round-trip guarantee
//! needs the raw lines, which a YAML library would discard.

/// How a scalar was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarStyle {
    /// Bare text.
    Plain,
    /// `'...'`.
    Single,
    /// `"..."`.
    Double,
}

/// The YAML core-schema type a plain scalar reads as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarType {
    /// Text.
    Str,
    /// Int/float/inf/nan spelling.
    Number,
    /// `true`/`false` spelling.
    Boolean,
    /// `~`/`null`/empty.
    Null,
    /// ISO date/datetime spelling.
    Date,
}

/// One scalar value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scalar {
    /// The decoded value the editor shows and edits.
    pub value: String,
    /// Quoting style as written.
    pub style: ScalarStyle,
    /// Type the written form reads as.
    pub kind: ScalarType,
    /// Exact source token (quotes included), no comment.
    pub token: String,
    /// Trailing `# …` comment on the same line, if any.
    pub comment: Option<String>,
}

/// One list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// Comments/blank lines above the item; preserved.
    pub lead_raw: String,
    /// The item's own line(s), exactly as written.
    pub raw: String,
    /// Decoded scalar.
    pub scalar: Scalar,
    /// Block items: indentation before `-`. Flow: empty.
    pub indent: String,
}

/// Entry shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    /// `key: value`.
    Scalar(Scalar),
    /// Block or flow list of scalars.
    List {
        /// Items in order.
        items: Vec<ListItem>,
        /// Written `[a, b]` rather than `- a` lines.
        flow: bool,
    },
    /// Shown, never rewritten; payload is display text.
    Readonly(String),
}

/// One top-level property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Decoded key.
    pub key: String,
    /// Exact key token as written (quotes included).
    pub key_token: String,
    /// Comments/blank lines above the entry; preserved.
    pub lead_raw: String,
    /// The entry's own lines, exactly as written. Drafts
    /// reconcile against this text.
    pub raw: String,
    /// Scalar / list / read-only payload.
    pub kind: EntryKind,
}

/// A parsed front-matter document plus its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    /// Opening `---` line, ending included (BOM rides).
    pub open_raw: String,
    /// Closing `---`/`...` line, ending included.
    pub close_raw: String,
    /// Top-level entries in order.
    pub entries: Vec<Entry>,
    /// Comments/blank lines after the last entry.
    pub tail_raw: String,
    /// Everything after the closing line, exactly.
    pub body: String,
    /// Line ending new lines are written with.
    pub newline: String,
}

/// One properties-table edit (v1 `FmEdit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Set a scalar entry's value.
    SetScalar {
        /// Entry index.
        entry: usize,
        /// New value text.
        value: String,
    },
    /// Rename an entry's key.
    RenameKey {
        /// Entry index.
        entry: usize,
        /// New key text.
        key: String,
    },
    /// Set one list item.
    SetListItem {
        /// Entry index.
        entry: usize,
        /// Item index.
        item: usize,
        /// New value text.
        value: String,
    },
    /// Remove one list item.
    RemoveListItem {
        /// Entry index.
        entry: usize,
        /// Item index.
        item: usize,
    },
    /// Append a list item.
    AddListItem {
        /// Entry index.
        entry: usize,
        /// New value text.
        value: String,
    },
    /// Remove a whole entry.
    RemoveKey {
        /// Entry index.
        entry: usize,
    },
    /// Append a scalar entry.
    AddKey {
        /// New key text.
        key: String,
        /// New value text.
        value: String,
    },
}

// ------------------------------------------------------------- line spans

#[derive(Debug, Clone)]
struct Line {
    text: String,
    ending: String,
    raw: String,
}

fn split_lines(source: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, b) in source.bytes().enumerate() {
        if b != b'\n' {
            continue;
        }
        let crlf = i > start && source.as_bytes()[i - 1] == b'\r';
        let text_end = if crlf { i - 1 } else { i };
        lines.push(Line {
            text: source[start..text_end].to_owned(),
            ending: if crlf { "\r\n" } else { "\n" }.to_owned(),
            raw: source[start..=i].to_owned(),
        });
        start = i + 1;
    }
    if start < source.len() {
        lines.push(Line {
            text: source[start..].to_owned(),
            ending: String::new(),
            raw: source[start..].to_owned(),
        });
    }
    lines
}

fn is_blank(line: &Line) -> bool {
    line.text.chars().all(|c| c == ' ' || c == '\t')
}

fn is_comment(line: &Line) -> bool {
    line.text.trim_start_matches([' ', '\t']).starts_with('#')
}

fn indent_of(text: &str) -> usize {
    text.bytes().take_while(|b| *b == b' ').count()
}

fn raw_of(span: &[Line]) -> String {
    span.iter().map(|l| l.raw.as_str()).collect()
}

// --------------------------------------------------------------- scalars

fn is_bool(text: &str) -> bool {
    matches!(text, "true" | "True" | "TRUE" | "false" | "False" | "FALSE")
}

fn is_null(text: &str) -> bool {
    matches!(text, "~" | "null" | "Null" | "NULL")
}

fn is_int(text: &str) -> bool {
    let body = text.strip_prefix(['+', '-']).unwrap_or(text);
    if body == "0" {
        return true;
    }
    let mut chars = body.chars();
    matches!(chars.next(), Some('1'..='9')) && chars.all(|c| c.is_ascii_digit() || c == '_')
}

fn is_hex(text: &str) -> bool {
    text.strip_prefix("0x").is_some_and(|rest| {
        !rest.is_empty() && rest.chars().all(|c| c.is_ascii_hexdigit() || c == '_')
    })
}

fn is_oct(text: &str) -> bool {
    text.strip_prefix("0o").is_some_and(|rest| {
        !rest.is_empty() && rest.chars().all(|c| ('0'..='7').contains(&c) || c == '_')
    })
}

fn digits_underscores(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '_')
}

fn is_float(text: &str) -> bool {
    let body = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (mantissa, exp) = match body.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (body, None),
    };
    if let Some(exp) = exp {
        let exp = exp.strip_prefix(['+', '-']).unwrap_or(exp);
        if exp.is_empty() || !exp.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    match mantissa.split_once('.') {
        // `1.5`, `.5`, `1.` (v1 FLOAT), plus `1e5` (v1 EXP,
        // which needs the exponent).
        Some((whole, frac)) => {
            (whole.is_empty() || digits_underscores(whole))
                && (frac.is_empty() || digits_underscores(frac))
                && !(whole.is_empty() && frac.is_empty())
                && (exp.is_none() || !whole.is_empty())
        }
        None => exp.is_some() && digits_underscores(mantissa),
    }
}

fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    if !(b.len() >= 10
        && (0..4).all(digit)
        && b[4] == b'-'
        && (5..7).all(digit)
        && b[7] == b'-'
        && (8..10).all(digit))
    {
        return false;
    }
    if b.len() == 10 {
        return true;
    }
    // `[Tt ]HH:MM:SS(.fff)?([Zz]|[+-]HH(:?MM)?)?`
    if !matches!(b[10], b'T' | b't' | b' ') {
        return false;
    }
    let rest = &text[11..];
    let rb = rest.as_bytes();
    let rdigit = |i: usize| rb.get(i).is_some_and(u8::is_ascii_digit);
    if !(rb.len() >= 8
        && (0..2).all(rdigit)
        && rb[2] == b':'
        && (3..5).all(rdigit)
        && rb[5] == b':'
        && (6..8).all(rdigit))
    {
        return false;
    }
    let mut tail = &rest[8..];
    if let Some(frac) = tail.strip_prefix('.') {
        let n = frac.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return false;
        }
        tail = &frac[n..];
    }
    if tail.is_empty() || tail == "Z" || tail == "z" {
        return true;
    }
    let Some(zone) = tail.strip_prefix(['+', '-']) else {
        return false;
    };
    let zone = zone.replace(':', "");
    (zone.len() == 2 || zone.len() == 4) && zone.bytes().all(|b| b.is_ascii_digit())
}

/// The YAML core-schema type a plain scalar reads as.
pub fn plain_type(text: &str) -> ScalarType {
    if text.is_empty() || is_null(text) {
        ScalarType::Null
    } else if is_bool(text) {
        ScalarType::Boolean
    } else if is_int(text)
        || is_hex(text)
        || is_oct(text)
        || is_float(text)
        || matches!(
            text,
            ".inf"
                | ".Inf"
                | ".INF"
                | "+.inf"
                | "+.Inf"
                | "+.INF"
                | "-.inf"
                | "-.Inf"
                | "-.INF"
                | ".nan"
                | ".NaN"
                | ".NAN"
        )
    {
        ScalarType::Number
    } else if is_date(text) {
        ScalarType::Date
    } else {
        ScalarType::Str
    }
}

fn double_escape(c: char) -> Option<char> {
    Some(match c {
        '0' => '\0',
        'a' => '\u{7}',
        'b' => '\u{8}',
        't' | '\t' => '\t',
        'n' => '\n',
        'v' => '\u{b}',
        'f' => '\u{c}',
        'r' => '\r',
        'e' => '\u{1b}',
        ' ' => ' ',
        '"' => '"',
        '/' => '/',
        '\\' => '\\',
        'N' => '\u{85}',
        '_' => '\u{a0}',
        _ => return None,
    })
}

/// Parse a double-quoted token at `start`; decoded value +
/// offset past the closing quote.
fn parse_double(text: &str, start: usize) -> Option<(String, usize)> {
    let mut value = String::new();
    let mut chars = text[start + 1..].char_indices();
    while let Some((off, ch)) = chars.next() {
        let i = start + 1 + off;
        match ch {
            '"' => return Some((value, i + 1)),
            '\\' => {
                let (_, esc) = chars.next()?;
                if matches!(esc, 'x' | 'u' | 'U') {
                    let width = match esc {
                        'x' => 2,
                        'u' => 4,
                        _ => 8,
                    };
                    let hex: String = chars.by_ref().take(width).map(|(_, c)| c).collect();
                    if hex.len() != width || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                        return None;
                    }
                    value.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                } else {
                    value.push(double_escape(esc)?);
                }
            }
            _ => value.push(ch),
        }
    }
    None
}

/// Parse a single-quoted token at `start` (`''` escapes).
fn parse_single(text: &str, start: usize) -> Option<(String, usize)> {
    let mut value = String::new();
    let mut chars = text[start + 1..].char_indices().peekable();
    while let Some((off, ch)) = chars.next() {
        if ch == '\'' {
            if chars.peek().is_some_and(|(_, next)| *next == '\'') {
                chars.next();
                value.push('\'');
                continue;
            }
            return Some((value, start + 1 + off + 1));
        }
        value.push(ch);
    }
    None
}

/// Split `value # comment` (plain scalars only).
fn split_plain_comment(text: &str) -> (&str, Option<String>) {
    match text.find(" #") {
        Some(at) => (
            text[..at].trim_end(),
            Some(text[at + 1..].trim_end().to_owned()),
        ),
        None => (text.trim_end(), None),
    }
}

/// Parse one scalar token; `None` when it is not a simple
/// scalar (flow collection, anchor/tag/alias, block scalar,
/// mapping).
fn parse_scalar(raw: &str) -> Option<Scalar> {
    let text = raw.trim();
    if text.is_empty() {
        return Some(Scalar {
            value: String::new(),
            style: ScalarStyle::Plain,
            kind: ScalarType::Null,
            token: String::new(),
            comment: None,
        });
    }
    if text.starts_with('"') || text.starts_with('\'') {
        let double = text.starts_with('"');
        let (value, end) = if double {
            parse_double(text, 0)?
        } else {
            parse_single(text, 0)?
        };
        let rest = text[end..].trim();
        if !rest.is_empty() && !rest.starts_with('#') {
            return None;
        }
        return Some(Scalar {
            value,
            style: if double {
                ScalarStyle::Double
            } else {
                ScalarStyle::Single
            },
            kind: ScalarType::Str,
            token: text[..end].to_owned(),
            comment: (!rest.is_empty()).then(|| rest.to_owned()),
        });
    }
    let (token, comment) = split_plain_comment(text);
    if token.is_empty() {
        return Some(Scalar {
            value: String::new(),
            style: ScalarStyle::Plain,
            kind: ScalarType::Null,
            token: String::new(),
            comment,
        });
    }
    if token.starts_with([
        '&', '*', '!', '|', '>', '%', '@', '`', '[', ']', '{', '}', ',',
    ]) {
        return None;
    }
    if (token.starts_with(['-', '?', ':'])
        && (token.len() == 1 || token[1..].starts_with(char::is_whitespace)))
        || token.contains(": ")
        || token.ends_with(':')
        || token == "---"
        || token == "..."
    {
        return None;
    }
    Some(Scalar {
        value: token.to_owned(),
        style: ScalarStyle::Plain,
        kind: plain_type(token),
        token: token.to_owned(),
        comment,
    })
}

fn double_quote(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Whether plain writing would change what YAML reads back.
fn plain_unsafe(value: &str) -> bool {
    value.is_empty()
        || value != value.trim()
        || value
            .chars()
            .any(|c| matches!(c, '\n' | '\r' | '\t' | '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'))
        || value.starts_with(['&', '*', '!', '|', '>', '%', '@', '`', '[', ']', '{', '}', ',', '#'])
        || (value.starts_with(['-', '?', ':'])
            && (value.len() == 1 || value[1..].starts_with(char::is_whitespace)))
        || value.starts_with(['"', '\''])
        || value.contains(": ")
        || value.ends_with(':')
        || value.contains(" #")
        || value == "---"
        || value == "..."
}

fn yaml11_bool(value: &str) -> bool {
    matches!(
        value,
        "y" | "Y"
            | "yes"
            | "Yes"
            | "YES"
            | "n"
            | "N"
            | "no"
            | "No"
            | "NO"
            | "on"
            | "On"
            | "ON"
            | "off"
            | "Off"
            | "OFF"
    )
}

/// Write an edited value, preserving the original scalar's
/// type where the new text still parses as that type (v1
/// `quoteScalar`).
pub fn quote_scalar(value: &str, original: Option<&Scalar>) -> String {
    if let Some(original) = original {
        if original.style == ScalarStyle::Single && !value.contains(['\n', '\r']) {
            return format!("'{}'", value.replace('\'', "''"));
        }
        if original.style == ScalarStyle::Double {
            return double_quote(value);
        }
        if value.is_empty() && original.kind == ScalarType::Null {
            return if original.token.is_empty() {
                "~".to_owned()
            } else {
                original.token.clone()
            };
        }
    }
    if plain_unsafe(value) {
        return double_quote(value);
    }
    if original.is_some_and(|o| o.kind == ScalarType::Str) && yaml11_bool(value) {
        return double_quote(value);
    }
    let reads = plain_type(value);
    if original.is_some_and(|o| o.kind == reads) {
        return value.to_owned();
    }
    if original.is_some_and(|o| o.kind == ScalarType::Str) && reads != ScalarType::Str {
        return double_quote(value);
    }
    value.to_owned()
}

// ------------------------------------------------------------------ keys

/// Parse the key at the start of a top-level line:
/// (decoded key, token, colon offset).
fn parse_key(text: &str) -> Option<(String, String, usize)> {
    if text.starts_with('"') || text.starts_with('\'') {
        let (key, end) = if text.starts_with('"') {
            parse_double(text, 0)?
        } else {
            parse_single(text, 0)?
        };
        let mut i = end;
        while text[i..].starts_with(' ') {
            i += 1;
        }
        if !text[i..].starts_with(':') {
            return None;
        }
        let after = &text[i + 1..];
        if !after.is_empty() && !after.starts_with([' ', '\t']) {
            return None;
        }
        return Some((key, text[..end].to_owned(), i));
    }
    for (i, ch) in text.char_indices() {
        if ch == ':' {
            let after = &text[i + 1..];
            if after.is_empty() || after.starts_with([' ', '\t']) {
                let token = text[..i].trim_end();
                if token.is_empty()
                    || token.contains(" #")
                    || token.starts_with([
                        '&', '*', '!', '|', '>', '%', '@', '`', '[', ']', '{', '}', ',', '#',
                    ])
                    || (token.starts_with(['-', '?', ':'])
                        && (token.len() == 1 || token[1..].starts_with(char::is_whitespace)))
                {
                    return None;
                }
                return Some((token.to_owned(), token.to_owned(), i));
            }
        }
        if ch == '#' && i > 0 && text[..i].ends_with(' ') {
            return None;
        }
    }
    None
}

/// The key error for `key` against `doc`, or `None`.
pub fn validate_key(doc: &Doc, key: &str, exclude: Option<usize>) -> Option<String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Some("A key cannot be empty.".to_owned());
    }
    if key.contains(['\n', '\r']) {
        return Some("A key cannot contain a line break.".to_owned());
    }
    if doc
        .entries
        .iter()
        .enumerate()
        .any(|(i, entry)| Some(i) != exclude && entry.key == trimmed)
    {
        return Some(format!("\u{201c}{trimmed}\u{201d} is already a property."));
    }
    None
}

fn key_token_for(key: &str) -> String {
    let trimmed = key.trim();
    let boolish = matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "y" | "yes" | "n" | "no" | "true" | "false" | "on" | "off" | "null" | "~"
    );
    if plain_unsafe(trimmed) || boolish {
        double_quote(trimmed)
    } else {
        trimmed.to_owned()
    }
}

// -------------------------------------------------------------- splitting

fn is_open(text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    fence(text, "---")
}

fn is_close(text: &str) -> bool {
    fence(text, "---") || fence(text, "...")
}

fn fence(text: &str, mark: &str) -> bool {
    let Some(rest) = text.strip_prefix(mark) else {
        return false;
    };
    let rest = rest.trim_start_matches([' ', '\t']);
    rest.is_empty() || rest.starts_with('#')
}

/// Split a leading front-matter block off `source`; `None`
/// when there is none or it is malformed in a way this
/// parser cannot model exactly.
pub fn split(source: &str) -> Option<Doc> {
    let lines = split_lines(source);
    let first = lines.first()?;
    if !is_open(&first.text) {
        return None;
    }
    let close_at = (1..lines.len()).find(|i| is_close(&lines[*i].text))?;
    let inner = &lines[1..close_at];
    let (entries, tail_raw) = parse_entries(inner)?;
    let newline = if !first.ending.is_empty() {
        first.ending.clone()
    } else {
        inner
            .iter()
            .find(|l| !l.ending.is_empty())
            .map_or_else(|| "\n".to_owned(), |l| l.ending.clone())
    };
    Some(Doc {
        open_raw: first.raw.clone(),
        close_raw: lines[close_at].raw.clone(),
        entries,
        tail_raw,
        body: raw_of(&lines[close_at + 1..]),
        newline,
    })
}

/// Reassemble; with no edits this is the original source.
pub fn serialize(doc: &Doc) -> String {
    let mut out = doc.open_raw.clone();
    for entry in &doc.entries {
        out.push_str(&entry.lead_raw);
        out.push_str(&entry.raw);
    }
    out.push_str(&doc.tail_raw);
    out.push_str(&doc.close_raw);
    out.push_str(&doc.body);
    out
}

fn parse_entries(lines: &[Line]) -> Option<(Vec<Entry>, String)> {
    let mut entries = Vec::new();
    let mut lead: Vec<Line> = Vec::new();
    let mut base_indent: Option<usize> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        if is_blank(line) || is_comment(line) {
            lead.push(line.clone());
            i += 1;
            continue;
        }
        if line.text.starts_with('\t')
            || (line.text.starts_with(' ') && line.text.trim_start_matches(' ').starts_with('\t'))
        {
            return None;
        }
        let indent = indent_of(&line.text);
        let base = *base_indent.get_or_insert(indent);
        if indent != base {
            return None;
        }
        let text = &line.text[indent..];
        if text.starts_with("- ") || text == "-" || text.starts_with("? ") {
            if text.starts_with("? ") {
                // Explicit key: read-only entry.
                let mut span = vec![line.clone()];
                i += 1;
                while i < lines.len()
                    && (is_blank(&lines[i])
                        || is_comment(&lines[i])
                        || indent_of(&lines[i].text) > base)
                {
                    span.push(lines[i].clone());
                    i += 1;
                }
                let key = text
                    .strip_prefix("? ")
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                entries.push(Entry {
                    key: key.clone(),
                    key_token: key,
                    lead_raw: raw_of(&lead),
                    raw: raw_of(&span),
                    kind: EntryKind::Readonly(display_join(&span)),
                });
                lead = Vec::new();
                continue;
            }
            return None;
        }
        let (key, token, colon) = parse_key(text)?;
        let inline = text[colon + 1..].trim().to_owned();
        let head = vec![line.clone()];
        i += 1;
        // Following lines belonging to this entry: indented
        // past the key, list items at the key's own indent,
        // blank/comment lines between them (kept only when
        // more entry lines follow).
        let mut following: Vec<Line> = Vec::new();
        let mut pending: Vec<Line> = Vec::new();
        while i < lines.len() {
            let next = &lines[i];
            if is_blank(next) || is_comment(next) {
                pending.push(next.clone());
                i += 1;
                continue;
            }
            let next_indent = indent_of(&next.text);
            let next_text = &next.text[next_indent..];
            let is_item = next_indent >= base && (next_text.starts_with("- ") || next_text == "-");
            if next_indent > base || is_item {
                following.append(&mut pending);
                following.push(next.clone());
                i += 1;
                continue;
            }
            break;
        }
        let mut entry = build_entry(key, token, &inline, &head, &following);
        entry.lead_raw = raw_of(&lead);
        entries.push(entry);
        lead = pending;
    }
    Some((entries, raw_of(&lead)))
}

fn display_join(span: &[Line]) -> String {
    span.iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn build_entry(
    key: String,
    token: String,
    inline: &str,
    head: &[Line],
    following: &[Line],
) -> Entry {
    let span: Vec<Line> = head.iter().chain(following).cloned().collect();
    let raw = raw_of(&span);
    let readonly = |kind| Entry {
        key: key.clone(),
        key_token: token.clone(),
        lead_raw: String::new(),
        raw: raw.clone(),
        kind,
    };
    let display = {
        let joined = display_join(&span);
        let stripped = joined[token.len().min(joined.len())..]
            .trim_start_matches(':')
            .trim()
            .to_owned();
        if stripped.is_empty() {
            joined
        } else {
            stripped
        }
    };
    let content: Vec<&Line> = following
        .iter()
        .filter(|l| !is_blank(l) && !is_comment(l))
        .collect();

    if !inline.is_empty() && !inline.starts_with('#') {
        let block_scalar = {
            let rest = inline.strip_prefix(['|', '>']).map(|r| {
                r.trim_start_matches(['+', '-'])
                    .trim_start_matches(|c: char| c.is_ascii_digit())
                    .trim()
            });
            rest.is_some_and(|r| r.is_empty() || r.starts_with('#'))
        };
        if block_scalar || inline.starts_with(['&', '*', '!']) || inline.starts_with('{') {
            return readonly(EntryKind::Readonly(display));
        }
        if inline.starts_with('[') {
            let flow_text = std::iter::once(inline.to_owned())
                .chain(following.iter().map(|l| l.text.trim().to_owned()))
                .collect::<Vec<_>>()
                .join(" ");
            return match parse_flow_list(&flow_text) {
                Some(items) => readonly(EntryKind::List { items, flow: true }),
                None => readonly(EntryKind::Readonly(display)),
            };
        }
        return match parse_scalar(inline) {
            // A plain scalar continuing on following lines
            // is multi-line: read-only.
            Some(scalar) if content.is_empty() => readonly(EntryKind::Scalar(scalar)),
            _ => readonly(EntryKind::Readonly(display)),
        };
    }

    if content.is_empty() {
        return readonly(EntryKind::Scalar(Scalar {
            value: String::new(),
            style: ScalarStyle::Plain,
            kind: ScalarType::Null,
            token: String::new(),
            comment: inline.starts_with('#').then(|| inline.to_owned()),
        }));
    }
    let first = content[0];
    let first_indent = indent_of(&first.text);
    let first_text = &first.text[first_indent..];
    if first_text.starts_with("- ") || first_text == "-" {
        return match parse_block_list(following, first_indent) {
            Some(items) => readonly(EntryKind::List { items, flow: false }),
            None => readonly(EntryKind::Readonly(display)),
        };
    }
    readonly(EntryKind::Readonly(display))
}

/// Block list items (`- scalar`); `None` when any item is
/// not a simple scalar.
fn parse_block_list(following: &[Line], item_indent: usize) -> Option<Vec<ListItem>> {
    let mut items: Vec<ListItem> = Vec::new();
    let mut lead: Vec<Line> = Vec::new();
    for line in following {
        if is_blank(line) || is_comment(line) {
            lead.push(line.clone());
            continue;
        }
        let indent = indent_of(&line.text);
        let text = &line.text[indent..];
        if indent != item_indent || !(text.starts_with("- ") || text == "-") {
            return None;
        }
        let scalar = parse_scalar(if text == "-" { "" } else { &text[2..] })?;
        items.push(ListItem {
            lead_raw: raw_of(&lead),
            raw: line.raw.clone(),
            scalar,
            indent: line.text[..indent].to_owned(),
        });
        lead = Vec::new();
    }
    // Trailing blank/comment lines stay with the entry:
    // fold into the last item's raw.
    if !lead.is_empty()
        && let Some(last) = items.last_mut()
    {
        last.raw.push_str(&raw_of(&lead));
    }
    Some(items)
}

/// Flow list items (`[a, "b"]`); `None` when any item is
/// not a simple scalar.
fn parse_flow_list(text: &str) -> Option<Vec<ListItem>> {
    let mut depth = 0i32;
    let mut end = None;
    let mut chars = text.char_indices();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '"' | '\'' => {
                let (_, past) = if ch == '"' {
                    parse_double(text, i)?
                } else {
                    parse_single(text, i)?
                };
                // Skip the quoted span.
                for (j, _) in chars.by_ref() {
                    if j >= past - 1 {
                        break;
                    }
                }
            }
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end?;
    let rest = text[end + 1..].trim();
    if !rest.is_empty() && !rest.starts_with('#') {
        return None;
    }
    let inner = text[1..end].trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut nested = 0i32;
    let mut chars = inner.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '"' | '\'' => {
                let (_, past) = if ch == '"' {
                    parse_double(inner, i)?
                } else {
                    parse_single(inner, i)?
                };
                current.push_str(&inner[i..past]);
                while chars.peek().is_some_and(|(j, _)| *j < past) {
                    chars.next();
                }
            }
            '[' | '{' => {
                nested += 1;
                current.push(ch);
            }
            ']' | '}' => {
                nested -= 1;
                current.push(ch);
            }
            ',' if nested == 0 => {
                parts.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    parts.push(current);
    let mut items = Vec::new();
    for part in parts {
        let scalar = parse_scalar(&part)?;
        if scalar.token.is_empty() {
            return None;
        }
        items.push(ListItem {
            lead_raw: String::new(),
            raw: scalar.token.clone(),
            scalar,
            indent: String::new(),
        });
    }
    Some(items)
}

// ----------------------------------------------------------------- edits

fn with_comment(text: String, comment: Option<&str>) -> String {
    match comment {
        Some(comment) => format!("{text} {comment}"),
        None => text,
    }
}

fn scalar_line(doc: &Doc, entry: &Entry, scalar: &Scalar, value: &str) -> String {
    let written = if value.is_empty() && scalar.kind == ScalarType::Null && scalar.token.is_empty()
    {
        String::new()
    } else {
        quote_scalar(value, Some(scalar))
    };
    let head = if written.is_empty() {
        format!("{}:", entry.key_token)
    } else {
        format!("{}: {written}", entry.key_token)
    };
    with_comment(head, scalar.comment.as_deref()) + &doc.newline
}

fn entry_comment(entry: &Entry) -> Option<String> {
    let first = entry.raw.lines().next().unwrap_or_default();
    first
        .find(" #")
        .map(|at| first[at + 1..].trim_end().to_owned())
}

fn flow_line(doc: &Doc, entry: &Entry, tokens: &[String]) -> String {
    let comment = entry_comment(entry);
    with_comment(
        format!("{}: [{}]", entry.key_token, tokens.join(", ")),
        comment.as_deref(),
    ) + &doc.newline
}

fn block_item_line(doc: &Doc, item: &ListItem, value: &str) -> String {
    let written = quote_scalar(value, Some(&item.scalar));
    let head = if written.is_empty() {
        format!("{}-", item.indent)
    } else {
        format!("{}- {written}", item.indent)
    };
    with_comment(head, item.scalar.comment.as_deref()) + &doc.newline
}

/// A block list entry's first line(s): everything before
/// the first item's lead.
fn entry_head_raw(raw: &str, items: &[ListItem]) -> String {
    if let Some(first) = items.first() {
        let needle = format!("{}{}", first.lead_raw, first.raw);
        if let Some(at) = raw.find(&needle) {
            return raw[..at].to_owned();
        }
    }
    format!("{}\n", raw.lines().next().unwrap_or_default())
}

fn check_value(value: &str) -> Result<(), String> {
    if value.contains(['\n', '\r']) {
        Err("A value cannot contain a line break.".to_owned())
    } else {
        Ok(())
    }
}

/// Apply one edit, rewriting only the touched entry's
/// lines. Errors are inline-ready messages (v1
/// `applyEntryEdit`).
pub fn apply_edit(doc: &Doc, edit: &Edit) -> Result<String, String> {
    let mut next = doc.clone();
    match edit {
        Edit::SetScalar { entry, value } => {
            check_value(value)?;
            let target = next
                .entries
                .get_mut(*entry)
                .filter(|e| matches!(e.kind, EntryKind::Scalar(_)))
                .ok_or("That property cannot be edited here.")?;
            let EntryKind::Scalar(scalar) = target.kind.clone() else {
                return Err("That property cannot be edited here.".to_owned());
            };
            target.raw = scalar_line(doc, target, &scalar, value);
        }
        Edit::RenameKey { entry, key } => {
            if *entry >= next.entries.len() {
                return Err("That property is gone.".to_owned());
            }
            if let Some(error) = validate_key(doc, key, Some(*entry)) {
                return Err(error);
            }
            let token = key_token_for(key);
            let target = &mut next.entries[*entry];
            let mut lines = split_lines(&target.raw);
            let first = lines
                .first()
                .cloned()
                .ok_or("That property cannot be renamed here.")?;
            let indent = &first.text[..indent_of(&first.text)];
            let (_, old_token, _) = parse_key(&first.text[indent.len()..])
                .ok_or("That property cannot be renamed here.")?;
            let rest = &first.text[indent.len() + old_token.len()..];
            let text = format!("{indent}{token}{rest}");
            lines[0] = Line {
                raw: format!("{text}{}", first.ending),
                text,
                ending: first.ending,
            };
            target.raw = raw_of(&lines);
            target.key = key.trim().to_owned();
            target.key_token = token;
        }
        Edit::SetListItem { entry, item, value } => {
            check_value(value)?;
            let target = next
                .entries
                .get_mut(*entry)
                .ok_or("That item cannot be edited here.")?;
            let EntryKind::List { items, flow } = &mut target.kind else {
                return Err("That item cannot be edited here.".to_owned());
            };
            if *item >= items.len() {
                return Err("That item cannot be edited here.".to_owned());
            }
            if *flow {
                let tokens: Vec<String> = items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| {
                        if i == *item {
                            quote_scalar(value, Some(&it.scalar))
                        } else {
                            it.scalar.token.clone()
                        }
                    })
                    .collect();
                items[*item].scalar.value.clone_from(value);
                items[*item].scalar.token.clone_from(&tokens[*item]);
                target.raw = flow_line(doc, target, &tokens);
            } else {
                items[*item].raw = block_item_line(doc, &items[*item].clone(), value);
                let head = entry_head_raw(&target.raw, items);
                target.raw = head
                    + &items
                        .iter()
                        .map(|it| format!("{}{}", it.lead_raw, it.raw))
                        .collect::<String>();
            }
        }
        Edit::RemoveListItem { entry, item } => {
            let target = next.entries.get_mut(*entry).ok_or("That item is gone.")?;
            let EntryKind::List { items, flow } = &mut target.kind else {
                return Err("That item is gone.".to_owned());
            };
            if *item >= items.len() {
                return Err("That item is gone.".to_owned());
            }
            items.remove(*item);
            if items.is_empty() {
                *flow = true;
                target.raw = flow_line(doc, target, &[]);
            } else if *flow {
                let tokens: Vec<String> = items.iter().map(|it| it.scalar.token.clone()).collect();
                target.raw = flow_line(doc, target, &tokens);
            } else {
                let head = entry_head_raw(&target.raw, items);
                target.raw = head
                    + &items
                        .iter()
                        .map(|it| format!("{}{}", it.lead_raw, it.raw))
                        .collect::<String>();
            }
        }
        Edit::AddListItem { entry, value } => {
            check_value(value)?;
            let target = next
                .entries
                .get_mut(*entry)
                .ok_or("That property is not a list.")?;
            let EntryKind::List { items, flow } = &mut target.kind else {
                return Err("That property is not a list.".to_owned());
            };
            let token = quote_scalar(value, None);
            if *flow {
                let mut tokens: Vec<String> =
                    items.iter().map(|it| it.scalar.token.clone()).collect();
                tokens.push(token);
                target.raw = flow_line(doc, target, &tokens);
            } else {
                let indent = items
                    .last()
                    .map_or_else(|| "  ".to_owned(), |it| it.indent.clone());
                items.push(ListItem {
                    lead_raw: String::new(),
                    raw: format!("{indent}- {token}{}", doc.newline),
                    scalar: Scalar {
                        value: value.clone(),
                        style: ScalarStyle::Plain,
                        kind: plain_type(value),
                        token,
                        comment: None,
                    },
                    indent,
                });
                let head = entry_head_raw(&target.raw, items);
                target.raw = head
                    + &items
                        .iter()
                        .map(|it| format!("{}{}", it.lead_raw, it.raw))
                        .collect::<String>();
            }
        }
        Edit::RemoveKey { entry } => {
            if *entry >= next.entries.len() {
                return Err("That property is gone.".to_owned());
            }
            next.entries.remove(*entry);
        }
        Edit::AddKey { key, value } => {
            if let Some(error) = validate_key(doc, key, None) {
                return Err(error);
            }
            check_value(value)?;
            let token = key_token_for(key);
            let written = quote_scalar(value, None);
            next.entries.push(Entry {
                key: key.trim().to_owned(),
                key_token: token.clone(),
                lead_raw: String::new(),
                raw: format!("{token}: {written}{}", doc.newline),
                kind: EntryKind::Scalar(Scalar {
                    value: value.clone(),
                    style: ScalarStyle::Plain,
                    kind: plain_type(value),
                    token: written,
                    comment: None,
                }),
            });
        }
    }
    Ok(serialize(&next))
}

// ------------------------------------------------------------ folded panel

/// One or two properties cost less open than a fold hunt;
/// more start folded (v1 `frontMatterStartsOpen`, #1609).
pub fn starts_open(count: usize) -> bool {
    count <= 2
}

/// Folded header summary: status/type/created scalar values
/// in fixed order, truncated at 32 chars (v1
/// `frontMatterSummary`).
pub fn summary(doc: &Doc) -> String {
    let mut parts = Vec::new();
    for wanted in ["status", "type", "created"] {
        let Some(entry) = doc.entries.iter().find(|e| {
            e.key.eq_ignore_ascii_case(wanted)
                && matches!(&e.kind, EntryKind::Scalar(s) if !s.value.trim().is_empty())
        }) else {
            continue;
        };
        let EntryKind::Scalar(scalar) = &entry.kind else {
            continue;
        };
        let value = scalar.value.trim();
        let shown = if value.chars().count() > 32 {
            format!("{}\u{2026}", value.chars().take(32).collect::<String>())
        } else {
            value.to_owned()
        };
        parts.push(format!("{}: {shown}", entry.key));
    }
    parts.join(" \u{b7} ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "---\ntitle: Hello\nstatus: draft\ntags:\n  - rust\n  - ui # keep\ncreated: 2026-12-23\nnested:\n  a: 1\n---\n# Body\n\ntext\n";

    #[test]
    fn split_round_trips_byte_for_byte() {
        let doc = split(SRC).expect("parses");
        assert_eq!(doc.entries.len(), 5);
        assert_eq!(doc.body, "# Body\n\ntext\n");
        assert_eq!(serialize(&doc), SRC);
        assert!(!starts_open(doc.entries.len()));
        assert_eq!(summary(&doc), "status: draft \u{b7} created: 2026-12-23");
        assert!(starts_open(2));
        assert_eq!(split("# no front matter\n"), None);
        assert_eq!(split("---\ntitle: x\n"), None, "unclosed is malformed");
    }

    #[test]
    fn edits_rewrite_only_the_touched_entry() {
        let doc = split(SRC).expect("parses");
        let next = apply_edit(
            &doc,
            &Edit::SetScalar {
                entry: 1,
                value: "ready".into(),
            },
        )
        .expect("edits");
        assert!(next.contains("status: ready\n"));
        assert!(next.contains("- ui # keep\n"), "comments survive");
        assert!(next.ends_with("# Body\n\ntext\n"));

        let next = apply_edit(
            &doc,
            &Edit::SetListItem {
                entry: 2,
                item: 0,
                value: "true".into(),
            },
        )
        .expect("edits");
        assert!(
            next.contains("- \"true\"\n"),
            "string stays a string: {next}"
        );

        let next = apply_edit(
            &doc,
            &Edit::AddKey {
                key: "owner".into(),
                value: "grope".into(),
            },
        )
        .expect("adds");
        assert!(next.contains("owner: grope\n---\n"));
        assert_eq!(
            apply_edit(
                &doc,
                &Edit::AddKey {
                    key: "status".into(),
                    value: "x".into(),
                },
            ),
            Err("\u{201c}status\u{201d} is already a property.".to_owned())
        );
        // Read-only nested entry refuses scalar edits.
        assert!(
            apply_edit(
                &doc,
                &Edit::SetScalar {
                    entry: 4,
                    value: "x".into(),
                },
            )
            .is_err()
        );
    }

    #[test]
    fn flow_list_and_quoting() {
        let doc =
            split("---\ntags: [a, \"b c\"]\nempty:\nquoted: 'it''s'\n---\nbody").expect("parses");
        assert_eq!(
            serialize(&doc),
            "---\ntags: [a, \"b c\"]\nempty:\nquoted: 'it''s'\n---\nbody"
        );
        let next = apply_edit(&doc, &Edit::RemoveListItem { entry: 0, item: 0 }).expect("removes");
        assert!(next.contains("tags: [\"b c\"]\n"), "{next}");
        let next = apply_edit(
            &doc,
            &Edit::SetScalar {
                entry: 2,
                value: "yes".into(),
            },
        )
        .expect("edits");
        assert!(
            next.contains("quoted: 'yes'\n"),
            "single style kept: {next}"
        );
    }
}

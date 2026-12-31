//! Markdown preview outline + task checkboxes (v1
//! `dock/markdownOutline.ts` + `dock/taskList.ts` at
//! `49fe014`, recorded docs/owed-md-outline.md): headings a
//! reader sees at the top level, the document split into one
//! section per heading so the rail can scroll to a section's
//! own box, and the task lines a reader sees as checkboxes
//! with a toggle that rewrites exactly one marker character.
//!
//! Both are line scanners, not CommonMark parsers, like v1:
//! headings/tasks inside fenced code, block quotes,
//! `<details>`, HTML comments/blocks, and indented code are
//! not entries, because they do not render as document
//! headings or task items. Where the task scanner is unsure
//! (a deeply indented item after a blank line) it declines,
//! so a toggle can never rewrite a line that was not drawn
//! as a checkbox.

/// One outline heading (v1 `OutlineHeading`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    /// Position among all headings, stable for one revision.
    pub index: usize,
    /// 1-6.
    pub level: u8,
    /// Plain text, inline markup removed.
    pub text: String,
    /// First source line (the paragraph's first for setext).
    pub line: usize,
}

/// One document section (v1 `MarkdownSection`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Index of the heading that opens it; `None` is the
    /// preamble (always first, even when empty).
    pub heading: Option<usize>,
    /// The section's source, heading line included.
    pub text: String,
}

/// Leading spaces, capped: `Some(n)` when the line starts
/// with at most `max` spaces before `rest` begins.
fn indent_up_to(line: &str, max: usize) -> Option<(usize, &str)> {
    let spaces = line.bytes().take_while(|b| *b == b' ').count();
    if spaces > max {
        return None;
    }
    Some((spaces, &line[spaces..]))
}

/// A fence opener/closer line (v1 `FENCE`): up to 3 spaces,
/// 3+ backticks or tildes, then the info string.
fn fence_line(line: &str) -> Option<(char, usize, &str)> {
    let (_, rest) = indent_up_to(line, 3)?;
    let marker = rest.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let len = rest.bytes().take_while(|b| *b == marker as u8).count();
    if len < 3 {
        return None;
    }
    Some((marker, len, &rest[len..]))
}

/// Whether `line` opens a fence (a backtick fence's info
/// string may not itself contain a backtick).
fn fence_open(line: &str) -> Option<(char, usize)> {
    let (marker, len, info) = fence_line(line)?;
    if marker == '`' && info.contains('`') {
        return None;
    }
    Some((marker, len))
}

/// Whether `line` closes the open fence (same marker, at
/// least as long, nothing after it).
fn fence_close(line: &str, marker: char, len: usize) -> bool {
    fence_line(line).is_some_and(|(m, l, info)| m == marker && l >= len && info.trim().is_empty())
}

/// v1 `BLOCKQUOTE`: up to 3 spaces then `>`.
fn is_blockquote(line: &str) -> bool {
    indent_up_to(line, 3).is_some_and(|(_, rest)| rest.starts_with('>'))
}

/// v1 `LIST_ITEM`: up to 3 spaces, a bullet or ordered
/// marker, then a space/tab.
fn is_list_item(line: &str) -> bool {
    let Some((_, rest)) = indent_up_to(line, 3) else {
        return false;
    };
    let after = if rest.starts_with(['-', '*', '+']) {
        &rest[1..]
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return false;
        }
        let tail = &rest[digits..];
        if !tail.starts_with(['.', ')']) {
            return false;
        }
        &tail[1..]
    };
    after.starts_with([' ', '\t'])
}

/// v1 `THEMATIC_BREAK`: 3+ of `-`, `_`, or `*`, spaces
/// between allowed, nothing else.
fn is_thematic_break(line: &str) -> bool {
    let Some((_, rest)) = indent_up_to(line, 3) else {
        return false;
    };
    let mut marker: Option<char> = None;
    let mut count = 0;
    for ch in rest.chars() {
        match ch {
            ' ' | '\t' => {}
            '-' | '_' | '*' => {
                if marker.is_some_and(|m| m != ch) {
                    return false;
                }
                marker = Some(ch);
                count += 1;
            }
            _ => return false,
        }
    }
    count >= 3
}

/// v1 `DEFINITION`: `[label]:` at up to 3 spaces.
fn is_definition(line: &str) -> bool {
    let Some((_, rest)) = indent_up_to(line, 3) else {
        return false;
    };
    let Some(inner) = rest.strip_prefix('[') else {
        return false;
    };
    inner
        .find(']')
        .is_some_and(|end| end > 0 && inner[end + 1..].starts_with(':'))
}

/// v1 `TABLE_DELIMITER` (only consulted on lines holding a
/// `|`): pipes, spaces, colons, dashes, at least one dash.
fn is_table_delimiter(line: &str) -> bool {
    let Some((_, rest)) = indent_up_to(line, 3) else {
        return false;
    };
    rest.contains('-')
        && rest
            .chars()
            .all(|ch| matches!(ch, '|' | ' ' | '\t' | ':' | '-'))
}

/// An ATX heading line (v1 `ATX`): indent, level, raw text.
fn atx(line: &str) -> Option<(usize, u8, &str)> {
    let (indent, rest) = indent_up_to(line, 3)?;
    let hashes = rest.bytes().take_while(|b| *b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let tail = &rest[hashes..];
    if tail.trim_matches([' ', '\t']).is_empty() {
        return Some((indent, u8::try_from(hashes).unwrap_or(6), ""));
    }
    if !tail.starts_with([' ', '\t']) {
        return None;
    }
    Some((
        indent,
        u8::try_from(hashes).unwrap_or(6),
        tail.trim_start_matches([' ', '\t']),
    ))
}

/// A setext underline (v1 `SETEXT`): level 1 for `=`, 2
/// for `-`.
fn setext(line: &str) -> Option<u8> {
    let (_, rest) = indent_up_to(line, 3)?;
    let trimmed = rest.trim_end_matches([' ', '\t']);
    if !trimmed.is_empty() && trimmed.bytes().all(|b| b == b'=') {
        return Some(1);
    }
    if !trimmed.is_empty() && trimmed.bytes().all(|b| b == b'-') {
        return Some(2);
    }
    None
}

/// `<details` / `</details>` at the line's first non-space
/// (v1's case-insensitive tests): `Some(true)` opens,
/// `Some(false)` closes.
fn details_tag(trimmed: &str) -> Option<bool> {
    let lower = trimmed.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("<details")
        && rest.starts_with([' ', '\t', '\n', '\r', '>'])
    {
        return Some(true);
    }
    if let Some(rest) = lower.strip_prefix("</details")
        && rest.trim_start_matches([' ', '\t']).starts_with('>')
        && rest.trim_end_matches([' ', '\t']).ends_with('>')
        && rest
            .trim()
            .strip_suffix('>')
            .is_some_and(|inner| inner.trim().is_empty())
    {
        return Some(false);
    }
    None
}

/// Replace `[text](url)` / `![alt](url)` / `[text][ref]`
/// with their text (v1's first three inline rules, in
/// order: images, inline links, reference links).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkKind {
    /// `![alt](url)`.
    Image,
    /// `[text](url)`.
    Inline,
    /// `[text][ref]`.
    Reference,
}

fn strip_links(text: &str, kind: LinkKind) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = if kind == LinkKind::Image {
            if text[i..].starts_with("![") {
                Some(i + 1)
            } else {
                None
            }
        } else if bytes[i] == b'[' && (i == 0 || bytes[i - 1] != b'!') {
            Some(i)
        } else {
            None
        };
        let matched = start.and_then(|open| {
            let inner = &text[open + 1..];
            let close = inner.find(']')?;
            let label = &inner[..close];
            let tail = &inner[close + 1..];
            let tail_close = if kind == LinkKind::Reference {
                tail.strip_prefix('[')?.find(']')?
            } else {
                tail.strip_prefix('(')?.find(')')?
            };
            // `[label](url)`: open bracket, label, close
            // bracket, open paren/bracket, url, close.
            let end = open + 1 + close + 1 + 1 + tail_close + 1;
            Some((label.to_owned(), end))
        });
        match matched {
            Some((label, end)) => {
                out.push_str(&label);
                i = end;
            }
            None => {
                let ch = text[i..].chars().next().unwrap_or('\u{fffd}');
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    out
}

/// Replace `` `code` `` spans (a run of backticks, the
/// shortest contents, the same run) with their contents.
fn strip_code_spans(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            let ch = text[i..].chars().next().unwrap_or('\u{fffd}');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
        // Find the next run of exactly `run` backticks with
        // non-empty contents between (v1 `.+?`).
        let mut j = i + run;
        let mut close = None;
        while j < bytes.len() {
            if bytes[j] == b'`' {
                let len = bytes[j..].iter().take_while(|b| **b == b'`').count();
                if len == run && j > i + run {
                    close = Some(j);
                    break;
                }
                j += len;
            } else {
                j += 1;
            }
        }
        match close {
            Some(end) => {
                out.push_str(&text[i + run..end]);
                i = end + run;
            }
            None => {
                out.push_str(&text[i..i + run]);
                i += run;
            }
        }
    }
    out
}

/// Replace `open…close` emphasis pairs (shortest contents,
/// non-empty, contents may not hold the marker char when
/// `single` — v1 `\*([^*]+)\*`) with their contents.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PairBody {
    /// Any non-empty contents (`**…**`).
    Any,
    /// No marker inside (v1 `\*([^*]+)\*`).
    NoMarker,
}

fn strip_pairs(text: &str, open: &str, close: &str, body: PairBody) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let end = after
            .find(close)
            .filter(|end| *end > 0 && (body == PairBody::Any || !after[..*end].contains(open)));
        match end {
            Some(end) => {
                out.push_str(&rest[..at]);
                out.push_str(&after[..end]);
                rest = &after[end + close.len()..];
            }
            None => {
                out.push_str(&rest[..at + open.len()]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// v1 `\b_([^_]+)_\b`: underscore emphasis only at word
/// boundaries, so `snake_case` stays.
fn strip_underscore_emphasis(text: &str) -> String {
    let word = |ch: Option<char>| ch.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let (at, ch) = chars[i];
        let prev = if i == 0 { None } else { Some(chars[i - 1].1) };
        if ch == '_' && !word(prev) {
            // Opening boundary: the next char must be a word
            // char for `\b` to hold after the underscore.
            let close = (i + 1..chars.len()).find(|j| chars[*j].1 == '_');
            if let Some(j) = close.filter(|j| *j > i + 1) {
                let next = chars.get(j + 1).map(|(_, c)| *c);
                let before_close = chars[j - 1].1;
                if word(Some(before_close)) && !word(next) {
                    out.push_str(&text[chars[i + 1].0..chars[j].0]);
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(ch);
        let _ = at;
        i += 1;
    }
    out
}

/// Remove `<…>` tags (v1 `<[^>]+>`).
fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        match rest[at..].find('>').filter(|end| *end > 1) {
            Some(end) => {
                out.push_str(&rest[..at]);
                rest = &rest[at + end + 1..];
            }
            None => {
                out.push_str(&rest[..=at]);
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Decode backslash escapes of ASCII punctuation (v1's
/// set) and the named/numeric entities v1 decodes.
fn decode_escapes_entities(text: &str) -> String {
    const ESCAPABLE: &str = "\\`*{}\\[\\]()#+\\-.!_>~|";
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if chars.peek().is_some_and(|next| ESCAPABLE.contains(*next)) => {
                out.push(chars.next().unwrap_or('\\'));
            }
            '&' => {
                let rest: String = chars.clone().take(16).collect();
                let entity = rest.find(';').and_then(|end| {
                    let name = &rest[..end];
                    let decoded = match name {
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" => Some('\''),
                        "nbsp" => Some(' '),
                        // Out of range, surrogate, and null
                        // references are not characters: they
                        // stay as written (v1), never decode.
                        _ => name
                            .strip_prefix("#x")
                            .or_else(|| name.strip_prefix("#X"))
                            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                            .or_else(|| {
                                name.strip_prefix('#')
                                    .and_then(|dec| dec.parse::<u32>().ok())
                            })
                            .filter(|code| *code > 0)
                            .and_then(char::from_u32),
                    }?;
                    Some((decoded, end + 1))
                });
                match entity {
                    Some((decoded, len)) => {
                        out.push(decoded);
                        for _ in 0..len {
                            chars.next();
                        }
                    }
                    None => out.push('&'),
                }
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Inline markup removed for an outline label (v1
/// `inlineHeadingText`): links keep their text, images
/// their alt, code its contents.
pub fn inline_text(raw: &str) -> String {
    let mut text = strip_links(raw, LinkKind::Image);
    text = strip_links(&text, LinkKind::Inline);
    text = strip_links(&text, LinkKind::Reference);
    text = strip_code_spans(&text);
    text = strip_pairs(&text, "**", "**", PairBody::Any);
    text = strip_pairs(&text, "__", "__", PairBody::Any);
    text = strip_pairs(&text, "~~", "~~", PairBody::Any);
    text = strip_pairs(&text, "*", "*", PairBody::NoMarker);
    text = strip_underscore_emphasis(&text);
    text = strip_tags(&text);
    text = decode_escapes_entities(&text);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Headings and the sections they open (v1
/// `splitMarkdownSections`). The preamble section is always
/// first, even when empty.
pub fn split_sections(body: &str) -> (Vec<Heading>, Vec<Section>) {
    let lines: Vec<&str> = body
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let mut found: Vec<(u8, String, usize)> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut details = 0usize;
    let mut comment = false;
    // The current paragraph's first line, for a setext
    // underline to claim; None when the previous line
    // cannot be setext heading text.
    let mut paragraph: Option<usize> = None;
    let mut previous_blank = true;

    for (i, line) in lines.iter().enumerate() {
        if let Some((marker, len)) = fence {
            if fence_close(line, marker, len) {
                fence = None;
            }
            paragraph = None;
            previous_blank = false;
            continue;
        }
        if comment {
            if line.contains("-->") {
                comment = false;
            }
            paragraph = None;
            previous_blank = false;
            continue;
        }
        if line.trim().is_empty() {
            paragraph = None;
            previous_blank = true;
            continue;
        }
        if let Some(open) = fence_open(line) {
            fence = Some(open);
            paragraph = None;
            previous_blank = false;
            continue;
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("<!--") {
            if !rest.contains("-->") {
                comment = true;
            }
            paragraph = None;
            previous_blank = false;
            continue;
        }
        match details_tag(trimmed) {
            Some(true) => details += 1,
            Some(false) => details = details.saturating_sub(1),
            None => {}
        }
        if details > 0 || is_blockquote(line) {
            paragraph = None;
            previous_blank = false;
            continue;
        }
        if let Some(level) = setext(line)
            && let Some(start) = paragraph
        {
            found.push((level, inline_text(&lines[start..i].join(" ")), start));
            paragraph = None;
            previous_blank = false;
            continue;
        }
        if let Some((indent, level, raw)) = atx(line)
            && (indent == 0 || previous_blank)
        {
            // Closing hashes and a hashes-only body go.
            let raw = raw.trim_end_matches([' ', '\t']);
            let raw = match raw.rfind([' ', '\t']) {
                Some(at)
                    if !raw[at + 1..].is_empty() && raw[at + 1..].bytes().all(|b| b == b'#') =>
                {
                    &raw[..at]
                }
                _ => raw,
            };
            let raw = if !raw.is_empty() && raw.bytes().all(|b| b == b'#') {
                ""
            } else {
                raw
            };
            found.push((level, inline_text(raw), i));
            paragraph = None;
            previous_blank = false;
            continue;
        }
        if is_list_item(line)
            || is_thematic_break(line)
            || is_definition(line)
            || (line.contains('|') && is_table_delimiter(line))
            || line.starts_with("    ")
            || line.starts_with('\t')
            || trimmed.starts_with('<')
        {
            paragraph = None;
        } else if paragraph.is_none() {
            paragraph = Some(i);
        }
        previous_blank = false;
    }

    let headings: Vec<Heading> = found
        .into_iter()
        .enumerate()
        .map(|(index, (level, text, line))| Heading {
            index,
            level,
            text,
            line,
        })
        .collect();
    let mut sections = Vec::new();
    let mut start = 0;
    for heading in &headings {
        sections.push(Section {
            heading: if sections.is_empty() {
                None
            } else {
                Some(sections.len() - 1)
            },
            text: lines[start..heading.line].join("\n"),
        });
        start = heading.line;
    }
    sections.push(Section {
        heading: headings.len().checked_sub(1),
        text: lines[start..].join("\n"),
    });
    (headings, sections)
}

/// Whether the next heading is deeper, so this one can
/// collapse its subtree (v1 `headingHasChildren`).
pub fn has_children(headings: &[Heading], index: usize) -> bool {
    headings
        .get(index + 1)
        .is_some_and(|next| next.level > headings[index].level)
}

/// Heading indices the outline shows: at most `depth`
/// deep, with collapsed subtrees folded away (v1
/// `visibleHeadings`).
pub fn visible(headings: &[Heading], depth: u8, collapsed: &[usize]) -> Vec<usize> {
    let mut shown = Vec::new();
    let mut folded_at = u8::MAX;
    for heading in headings {
        if heading.level <= folded_at {
            folded_at = u8::MAX;
        }
        if folded_at != u8::MAX {
            continue;
        }
        if heading.level > depth {
            continue;
        }
        shown.push(heading.index);
        if collapsed.contains(&heading.index) {
            folded_at = heading.level;
        }
    }
    shown
}

/// Headings unfolding this entry would reveal: its subtree
/// within `depth`, keeping nested folds folded (v1
/// `hiddenHeadingCount`).
pub fn hidden_count(headings: &[Heading], index: usize, depth: u8, collapsed: &[usize]) -> usize {
    let Some(heading) = headings.get(index) else {
        return 0;
    };
    let mut count = 0;
    let mut folded_at = u8::MAX;
    for next in &headings[index + 1..] {
        if next.level <= heading.level {
            break;
        }
        if next.level <= folded_at {
            folded_at = u8::MAX;
        }
        if folded_at != u8::MAX {
            continue;
        }
        if next.level > depth {
            continue;
        }
        count += 1;
        if collapsed.contains(&next.index) {
            folded_at = next.level;
        }
    }
    count
}

/// Every heading with a subtree, for collapse-all (v1
/// `collapsibleHeadings`).
pub fn collapsible(headings: &[Heading]) -> Vec<usize> {
    headings
        .iter()
        .filter(|heading| has_children(headings, heading.index))
        .map(|heading| heading.index)
        .collect()
}

/// Outline roving keys (v1 `outlineMoveTarget`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKey {
    /// Arrow down.
    Down,
    /// Arrow up.
    Up,
    /// Home.
    Home,
    /// End.
    End,
}

/// Where an arrow, Home, or End key lands among the visible
/// entries; movement stops at the ends.
pub fn move_target(visible: &[usize], from: usize, key: MoveKey) -> Option<usize> {
    let at = visible.iter().position(|index| *index == from)?;
    let next = match key {
        MoveKey::Down => (at + 1).min(visible.len() - 1),
        MoveKey::Up => at.saturating_sub(1),
        MoveKey::Home => 0,
        MoveKey::End => visible.len() - 1,
    };
    visible.get(next).copied()
}

/// One task item a reader sees (v1 `TaskItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskItem {
    /// Whether the marker is `[x]` / `[X]`.
    pub checked: bool,
    /// Inline Markdown after the marker, exactly as written.
    pub label: String,
    /// Label with inline markup removed (accessible name).
    pub plain_label: String,
    /// Indentation width in columns (tabs expanded).
    pub indent: usize,
    /// The ordered marker as written (`3.`), or `None` for
    /// a bullet item.
    pub ordered: Option<String>,
    /// Source line of the item.
    pub line: usize,
}

/// A scanned task plus its marker's byte offset.
struct ScannedTask {
    item: TaskItem,
    marker: usize,
}

/// A piece of preview prose (v1 `TaskSegment`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Markdown between task lines.
    Markdown(String),
    /// One task line, drawn as a checkbox.
    Task(TaskItem),
}

/// Indentation width in columns, tabs advancing to the
/// next multiple of four.
fn indent_width(indent: &str) -> usize {
    let mut width = 0;
    for ch in indent.chars() {
        width += if ch == '\t' { 4 - (width % 4) } else { 1 };
    }
    width
}

/// v1 `HTML_BLOCK`: a block-level tag at up to 3 spaces.
fn is_html_block(line: &str) -> bool {
    const TAGS: &[&str] = &[
        "address",
        "article",
        "aside",
        "base",
        "basefont",
        "blockquote",
        "body",
        "caption",
        "center",
        "col",
        "colgroup",
        "dd",
        "details",
        "dialog",
        "dir",
        "div",
        "dl",
        "dt",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "frame",
        "frameset",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "header",
        "hr",
        "html",
        "iframe",
        "legend",
        "li",
        "link",
        "main",
        "menu",
        "menuitem",
        "nav",
        "noframes",
        "ol",
        "optgroup",
        "option",
        "p",
        "param",
        "search",
        "section",
        "summary",
        "table",
        "tbody",
        "td",
        "tfoot",
        "th",
        "thead",
        "title",
        "tr",
        "track",
        "ul",
    ];
    let Some((_, rest)) = indent_up_to(line, 3) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix('<') else {
        return false;
    };
    let rest = rest.strip_prefix('/').unwrap_or(rest);
    let lower = rest.to_ascii_lowercase();
    TAGS.iter().any(|tag| {
        lower
            .strip_prefix(tag)
            .is_some_and(|tail| tail.starts_with([' ', '\t', '\n', '\r', '/', '>']))
    })
}

/// A task line (v1 `TASK`): indent, marker, gap, `[ ]` /
/// `[x]`, optional label. Returns the pieces plus the
/// marker character's offset within the line.
fn task_line(line: &str) -> Option<(usize, String, bool, String, usize)> {
    let indent_len = line
        .bytes()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count();
    let rest = &line[indent_len..];
    let (marker, tail) = if rest.starts_with(['-', '*', '+']) {
        (&rest[..1], &rest[1..])
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let tail = &rest[digits..];
        if !tail.starts_with(['.', ')']) {
            return None;
        }
        (&rest[..digits + 1], &tail[1..])
    };
    let gap = tail
        .bytes()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count();
    if gap == 0 {
        return None;
    }
    let tail = &tail[gap..];
    let mut chars = tail.chars();
    if chars.next() != Some('[') {
        return None;
    }
    let state = chars.next()?;
    if !matches!(state, ' ' | 'x' | 'X') || chars.next() != Some(']') {
        return None;
    }
    let label = &tail[3..];
    let label = if label.is_empty() {
        String::new()
    } else if label.starts_with([' ', '\t']) {
        label.trim_start_matches([' ', '\t']).to_owned()
    } else {
        return None;
    };
    let marker_at = indent_len + marker.len() + gap + 1;
    Some((
        indent_width(&line[..indent_len]),
        marker.to_owned(),
        state != ' ',
        label,
        marker_at,
    ))
}

/// Every task item a reader sees at the top level of
/// `source`, in document order (v1 `scanTaskItems`).
fn scan_tasks(source: &str) -> Vec<ScannedTask> {
    let mut items = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut details = 0usize;
    let mut comment = false;
    let mut html_block = false;
    // The previous line was a list item or an indented
    // continuation of one, so a deeply indented item nests
    // inside it instead of reading as indented code.
    let mut in_list = false;
    let mut offset = 0;
    for (i, raw) in source.split('\n').enumerate() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let line_offset = offset;
        offset += raw.len() + 1;
        if let Some((marker, len)) = fence {
            if fence_close(line, marker, len) {
                fence = None;
            }
            in_list = false;
            continue;
        }
        if comment {
            if line.contains("-->") {
                comment = false;
            }
            in_list = false;
            continue;
        }
        if line.trim().is_empty() {
            html_block = false;
            in_list = false;
            continue;
        }
        if let Some(open) = fence_open(line) {
            fence = Some(open);
            in_list = false;
            continue;
        }
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("<!--") {
            if !rest.contains("-->") {
                comment = true;
            }
            in_list = false;
            continue;
        }
        match details_tag(trimmed) {
            Some(true) => details += 1,
            Some(false) => details = details.saturating_sub(1),
            None => {}
        }
        if details > 0 || is_blockquote(line) {
            in_list = false;
            continue;
        }
        if html_block {
            in_list = false;
            continue;
        }
        if is_html_block(line) {
            html_block = true;
            in_list = false;
            continue;
        }
        if let Some((indent, marker, checked, label, marker_at)) = task_line(line)
            && (indent <= 3 || in_list)
        {
            items.push(ScannedTask {
                item: TaskItem {
                    checked,
                    plain_label: inline_text(&label),
                    label,
                    indent,
                    ordered: if marker.starts_with(|c: char| c.is_ascii_digit()) {
                        Some(marker)
                    } else {
                        None
                    },
                    line: i,
                },
                marker: line_offset + marker_at,
            });
            in_list = true;
            continue;
        }
        // A list item, or an indented continuation line of
        // one, keeps nesting open; anything else at the
        // margin closes it.
        let continuation = line.starts_with("  ")
            || line.starts_with("\t\t")
            || line.starts_with(" \t")
            || line.starts_with("\t ");
        in_list = is_list_item_loose(line) || (in_list && continuation);
    }
    items
}

/// v1's task-scanner `LIST_ITEM` allows any indentation.
fn is_list_item_loose(line: &str) -> bool {
    let rest = line.trim_start_matches([' ', '\t']);
    if rest.starts_with(['-', '*', '+']) {
        return rest[1..].starts_with([' ', '\t']);
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || digits > 9 {
        return false;
    }
    let tail = &rest[digits..];
    tail.starts_with(['.', ')']) && tail[1..].starts_with([' ', '\t'])
}

/// How many task items the scanner finds in `source`
/// (the whole-body count section rendering must match).
pub fn task_count(source: &str) -> usize {
    scan_tasks(source).len()
}

/// `text` split into prose and task lines, in order (v1
/// `splitTaskSegments`). The items are the ones the scanner
/// finds in `text`, so a caller walking sections in
/// document order can number them against a whole-body
/// scan.
pub fn split_task_segments(text: &str) -> Vec<Segment> {
    let items = scan_tasks(text);
    if items.is_empty() {
        return vec![Segment::Markdown(text.to_owned())];
    }
    let mut segments = Vec::new();
    let mut prose: Vec<&str> = Vec::new();
    let mut next = 0;
    for (i, line) in text.split('\n').enumerate() {
        if next < items.len() && items[next].item.line == i {
            let joined = prose.join("\n");
            if !joined.trim().is_empty() {
                segments.push(Segment::Markdown(joined));
            }
            prose.clear();
            segments.push(Segment::Task(items[next].item.clone()));
            next += 1;
        } else {
            prose.push(line);
        }
    }
    let joined = prose.join("\n");
    if !joined.trim().is_empty() {
        segments.push(Segment::Markdown(joined));
    }
    segments
}

/// The state a toggle expects to find (v1 `expected`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    /// The box was drawn checked.
    Checked,
    /// The box was drawn unchecked.
    Unchecked,
}

/// The source with the `ordinal`-th task item (in
/// `source[body_offset..]`, so front matter above the body
/// is never scanned or rewritten) flipped, or `None` when
/// that item is gone or no longer in the expected state: a
/// stale preview must not toggle whatever now sits at that
/// position (v1 `toggleTask`). Only the marker character
/// changes; the rest of the buffer, line endings included,
/// is preserved exactly.
pub fn toggle_task(
    source: &str,
    body_offset: usize,
    ordinal: usize,
    expected: Expected,
) -> Option<String> {
    let body = source.get(body_offset..)?;
    let item = scan_tasks(body).into_iter().nth(ordinal)?;
    if item.item.checked != (expected == Expected::Checked) {
        return None;
    }
    let at = body_offset + item.marker;
    let mut next = String::with_capacity(source.len());
    next.push_str(&source[..at]);
    next.push(if item.item.checked { ' ' } else { 'x' });
    next.push_str(&source[at + 1..]);
    Some(next)
}

/// One image written inside a Markdown table cell (v1
/// `imageTableRows`, #2441): alt text and the resolved
/// source (reference definitions already applied).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableImage {
    /// Alt text as written.
    pub alt: String,
    /// Inline source, or the reference definition's target.
    pub source: String,
}

/// Whether a table-cell image source may preview (v1
/// `imageTableRows` gate): local paths and http(s) only —
/// blocked schemes (`javascript:`, `data:`, …) and video
/// files keep native rendering, i.e. no preview.
fn table_image_loadable(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    let path = lower.split(['?', '#']).next().unwrap_or("");
    if [".mp4", ".mov", ".webm", ".m4v"]
        .iter()
        .any(|ext| path.ends_with(ext))
    {
        return false;
    }
    match lower.split_once(':') {
        // A scheme is only a scheme before any `/`.
        Some((scheme, _)) if !scheme.contains('/') => scheme == "http" || scheme == "https",
        _ => !source.is_empty(),
    }
}

/// Reference definitions (`[label]: target`) in `source`,
/// label lowercased (v1 `collectReferenceDefinitions`).
fn reference_definitions(source: &str) -> Vec<(String, String)> {
    let mut defs = Vec::new();
    for line in source.lines() {
        let Some((_, rest)) = indent_up_to(line, 3) else {
            continue;
        };
        let Some(inner) = rest.strip_prefix('[') else {
            continue;
        };
        let Some(close) = inner.find(']') else {
            continue;
        };
        let Some(target) = inner[close + 1..].strip_prefix(':') else {
            continue;
        };
        let target = target.trim().trim_matches(['<', '>']);
        let target = target.split_whitespace().next().unwrap_or("");
        if close > 0 && !target.is_empty() {
            defs.push((inner[..close].to_ascii_lowercase(), target.to_owned()));
        }
    }
    defs
}

/// Images in one table row line, in cell order. Code spans
/// and escaped `\![…]` never count (v1 gate); a reference
/// image whose definition is missing is skipped.
fn row_table_images(line: &str, defs: &[(String, String)]) -> Vec<TableImage> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            // Skip the code span (same-length closing run).
            let run = bytes[i..].iter().take_while(|b| **b == b'`').count();
            let mut j = i + run;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let len = bytes[j..].iter().take_while(|b| **b == b'`').count();
                    j += len;
                    if len == run {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            i = j;
            continue;
        }
        if bytes[i] != b'!' || (i > 0 && bytes[i - 1] == b'\\') {
            i += 1;
            continue;
        }
        let Some(inner) = line[i + 1..].strip_prefix('[') else {
            i += 1;
            continue;
        };
        let Some(close) = inner.find(']') else {
            break;
        };
        let alt = &inner[..close];
        let tail = &inner[close + 1..];
        let parsed = if let Some(rest) = tail.strip_prefix('(') {
            rest.find(')').map(|end| {
                let raw = rest[..end].trim().trim_matches(['<', '>']);
                let source = raw.split_whitespace().next().unwrap_or("");
                (source.to_owned(), i + 1 + 1 + close + 1 + 1 + end + 1)
            })
        } else if let Some(rest) = tail.strip_prefix('[') {
            rest.find(']').and_then(|end| {
                let label = if end == 0 { alt } else { &rest[..end] };
                defs.iter()
                    .find(|(name, _)| name == &label.to_ascii_lowercase())
                    .map(|(_, source)| (source.clone(), i + 1 + 1 + close + 1 + 1 + end + 1))
            })
        } else {
            None
        };
        match parsed {
            Some((source, end)) => {
                if table_image_loadable(&source) {
                    out.push(TableImage {
                        alt: alt.to_owned(),
                        source,
                    });
                }
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

/// Every previewable image inside a Markdown table in
/// `source` (v1 #2441: PR tables preview their images).
/// Only rows of a real table count — a header line, its
/// delimiter, then body rows until a blank/non-row line;
/// fenced code is not a table. Images elsewhere in the
/// document are the prose renderer's business, not this.
pub fn table_images(source: &str) -> Vec<TableImage> {
    let defs = reference_definitions(source);
    let lines: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((marker, len)) = fence {
            if fence_close(line, marker, len) {
                fence = None;
            }
            i += 1;
            continue;
        }
        if let Some(open) = fence_open(line) {
            fence = Some(open);
            i += 1;
            continue;
        }
        let is_table = line.contains('|')
            && lines
                .get(i + 1)
                .is_some_and(|next| next.contains('|') && is_table_delimiter(next));
        if !is_table {
            i += 1;
            continue;
        }
        out.extend(row_table_images(line, &defs));
        i += 2; // header + delimiter
        while i < lines.len() && lines[i].contains('|') && !lines[i].trim().is_empty() {
            out.extend(row_table_images(lines[i], &defs));
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(body: &str) -> Vec<(u8, String)> {
        split_sections(body)
            .0
            .into_iter()
            .map(|h| (h.level, h.text))
            .collect()
    }

    #[test]
    fn atx_depths_closing_hashes_and_inline_markup() {
        let body = "# Title ##\ntext\n## **Bold** and `code`\n### [Link](https://example.com) ![Alt](a.png)\n###### Deep\n####### Not a heading\n#NoSpace";
        assert_eq!(
            outline(body),
            vec![
                (1, "Title".into()),
                (2, "Bold and code".into()),
                (3, "Link Alt".into()),
                (6, "Deep".into()),
            ]
        );
    }

    #[test]
    fn setext_claims_paragraph_thematic_breaks_do_not() {
        let body = "Intro paragraph\n\nMain title\n==========\n\nbody\n\nSection\n-------\n\n---\n\nafter the break";
        assert_eq!(
            outline(body),
            vec![(1, "Main title".into()), (2, "Section".into())]
        );
    }

    #[test]
    fn multiline_setext_joins_and_opens_at_first_line() {
        let (headings, sections) = split_sections("before\n\nLong title\nwraps here\n===\nbody");
        assert_eq!(
            headings,
            vec![Heading {
                index: 0,
                level: 1,
                text: "Long title wraps here".into(),
                line: 2,
            }]
        );
        assert_eq!(
            sections.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(),
            vec!["before\n", "Long title\nwraps here\n===\nbody"]
        );
    }

    #[test]
    fn hidden_headings_are_not_entries() {
        let body = "# Real\n\n```md\n# Fenced\n```\n\n~~~\n## Also fenced\n~~~~\n\n> # Quoted\n\n<details>\n# Hidden\n</details>\n\n<!--\n# Commented\n-->\n\n    # Indented code\n\n- item\n  # List continuation\n\n## Real too";
        assert_eq!(
            outline(body),
            vec![(1, "Real".into()), (2, "Real too".into())]
        );
    }

    #[test]
    fn table_delimiter_is_not_setext() {
        assert_eq!(
            outline("| a | b |\n| --- | --- |\n| 1 | 2 |\n\n# After"),
            vec![(1, "After".into())]
        );
    }

    #[test]
    fn sections_split_at_headings_preamble_first() {
        let (_, sections) = split_sections("intro\n\n# One\nfirst\n\n## Two\nsecond\n");
        assert_eq!(
            sections
                .iter()
                .map(|s| (s.heading, s.text.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (None, "intro\n"),
                (Some(0), "# One\nfirst\n"),
                (Some(1), "## Two\nsecond\n"),
            ]
        );
        let (headings, sections) = split_sections("just text\n");
        assert!(headings.is_empty());
        assert_eq!(
            sections,
            vec![Section {
                heading: None,
                text: "just text\n".into()
            }]
        );
    }

    #[test]
    fn depth_filter_and_collapsed_subtrees() {
        let (headings, _) = split_sections("# A\n## B\n### C\n## D\n# E\n## F");
        let texts = |depth: u8, collapsed: &[usize]| {
            visible(&headings, depth, collapsed)
                .into_iter()
                .map(|i| headings[i].text.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(6, &[]), vec!["A", "B", "C", "D", "E", "F"]);
        assert_eq!(texts(1, &[]), vec!["A", "E"]);
        assert_eq!(texts(2, &[]), vec!["A", "B", "D", "E", "F"]);
        assert_eq!(texts(6, &[0]), vec!["A", "E", "F"]);
        assert_eq!(texts(6, &[1]), vec!["A", "B", "D", "E", "F"]);
        assert!(has_children(&headings, 0));
        assert!(!has_children(&headings, 2));
        assert_eq!(collapsible(&headings), vec![0, 1, 4]);
    }

    #[test]
    fn inline_text_entities_and_escapes() {
        assert_eq!(
            inline_text("Fish &amp; Chips \\#1 &lt;tag&gt;"),
            "Fish & Chips #1 <tag>"
        );
        assert_eq!(
            inline_text("snake_case stays, _emphasis_ goes"),
            "snake_case stays, emphasis goes"
        );
        assert_eq!(inline_text("A &#X41; &#65;"), "A A A");
        // Out of range, surrogate, and null references
        // stay as written, never throw or decode.
        assert_eq!(
            inline_text("A &#x110000; &#1114112; &#xD800; &#0;"),
            "A &#x110000; &#1114112; &#xD800; &#0;"
        );
        let (headings, _) = split_sections("# A &#x110000; B");
        assert_eq!(headings[0].text, "A &#x110000; B");
    }

    #[test]
    fn hidden_count_within_depth_and_nested_folds() {
        let (headings, _) = split_sections("# A\n## B\n### C\n## D\n# E\n## F");
        assert_eq!(hidden_count(&headings, 0, 6, &[0]), 3);
        assert_eq!(hidden_count(&headings, 0, 2, &[0]), 2);
        assert_eq!(hidden_count(&headings, 0, 1, &[0]), 0);
        assert_eq!(hidden_count(&headings, 0, 6, &[0, 1]), 2);
        assert_eq!(hidden_count(&headings, 1, 6, &[1]), 1);
        assert_eq!(hidden_count(&headings, 2, 6, &[]), 0);
    }

    #[test]
    fn move_target_stops_at_ends() {
        let (headings, _) = split_sections("# A\n## B\n### C\n## D\n# E");
        let shown = visible(&headings, 6, &[1]);
        assert_eq!(shown, vec![0, 1, 3, 4]);
        assert_eq!(move_target(&shown, 0, MoveKey::Down), Some(1));
        assert_eq!(move_target(&shown, 1, MoveKey::Down), Some(3));
        assert_eq!(move_target(&shown, 3, MoveKey::Up), Some(1));
        assert_eq!(move_target(&shown, 0, MoveKey::Up), Some(0));
        assert_eq!(move_target(&shown, 4, MoveKey::Down), Some(4));
        assert_eq!(move_target(&shown, 3, MoveKey::Home), Some(0));
        assert_eq!(move_target(&shown, 3, MoveKey::End), Some(4));
        assert_eq!(move_target(&shown, 2, MoveKey::Down), None);
    }

    #[test]
    fn task_scan_skips_hidden_lines() {
        let body = "- [ ] one\n- [x] two\n\n```\n- [ ] fenced\n```\n\n> - [ ] quoted\n\n1. [ ] ordered\n  - [X] nested\n\n    - [ ] indented code after blank\n";
        let items: Vec<(bool, String)> = scan_tasks(body)
            .into_iter()
            .map(|t| (t.item.checked, t.item.label))
            .collect();
        assert_eq!(
            items,
            vec![
                (false, "one".into()),
                (true, "two".into()),
                (false, "ordered".into()),
                (true, "nested".into()),
            ]
        );
    }

    #[test]
    fn toggle_rewrites_one_marker_only() {
        let source = "---\ntitle: x\n---\n- [ ] a\r\n- [x] b\n";
        let offset = source.len() - "- [ ] a\r\n- [x] b\n".len();
        assert_eq!(
            toggle_task(source, offset, 0, Expected::Unchecked).as_deref(),
            Some("---\ntitle: x\n---\n- [x] a\r\n- [x] b\n")
        );
        assert_eq!(
            toggle_task(source, offset, 1, Expected::Checked).as_deref(),
            Some("---\ntitle: x\n---\n- [ ] a\r\n- [ ] b\n")
        );
        // Stale expectation and missing ordinal decline.
        assert_eq!(toggle_task(source, offset, 0, Expected::Checked), None);
        assert_eq!(toggle_task(source, offset, 9, Expected::Unchecked), None);
    }

    #[test]
    fn segments_split_prose_and_tasks() {
        let segments = split_task_segments("intro\n\n- [ ] a\n- [x] b\n\ntail");
        assert_eq!(segments.len(), 4);
        assert!(matches!(&segments[0], Segment::Markdown(text) if text == "intro\n"));
        assert!(matches!(&segments[1], Segment::Task(item) if item.label == "a" && !item.checked));
        assert!(matches!(&segments[2], Segment::Task(item) if item.label == "b" && item.checked));
        assert!(matches!(&segments[3], Segment::Markdown(text) if text == "\ntail"));
        assert_eq!(
            split_task_segments("no tasks"),
            vec![Segment::Markdown("no tasks".into())]
        );
    }

    #[test]
    fn table_images_preview_like_v1() {
        // v1 imageTable.test.ts (#2441): local + reference
        // images stay in their cells, in order.
        let body = "| Before | After |\n| --- | --- |\n\
                    | ![Old](shots/old.png) | ![New][shot] |\n\n\
                    [shot]: https://raw.githubusercontent.com/org/app/main/new.png";
        assert_eq!(
            table_images(body),
            vec![
                TableImage {
                    alt: "Old".into(),
                    source: "shots/old.png".into()
                },
                TableImage {
                    alt: "New".into(),
                    source: "https://raw.githubusercontent.com/org/app/main/new.png".into(),
                },
            ]
        );
        // Mixed cells keep every preview; ordinary, code,
        // escaped, blocked-scheme, video and missing-ref
        // cells preview nothing.
        let mixed = "| **Dark** | Left ![A](a.png) and ![B](b.png) |";
        assert_eq!(table_images(mixed).len(), 0, "no delimiter row, no table");
        // v1 imageTableRows maps [header, ...rows], so header
        // images preview too.
        let mixed = "| **Dark** | Left ![A](a.png) and ![B](b.png) |\n| --- | --- |";
        assert_eq!(
            table_images(mixed).len(),
            2,
            "header images preview like v1"
        );
        let mixed = "| H | H |\n| --- | --- |\n| **Dark** | Left ![A](a.png) and ![B](b.png) |";
        assert_eq!(table_images(mixed).len(), 2);
        for cell in [
            "Plain",
            "`![A](a.png)`",
            "\\![A](a.png)",
            "![A](javascript:alert)",
            "![A](clip.mp4)",
            "![A][missing]",
        ] {
            let body = format!("| H | Text |\n| --- | --- |\n| {cell} | Text |");
            assert!(table_images(&body).is_empty(), "{cell}");
        }
        // Outside a table / inside a fence: not table images.
        assert!(table_images("![A](a.png)").is_empty());
        assert!(table_images("```\n| H |\n| --- |\n| ![A](a.png) |\n```").is_empty());
    }
}

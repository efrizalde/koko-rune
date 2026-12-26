//! Read-only file previews beyond Markdown (v1
//! `dock/previewFiles.ts` at `8e4c057e`): delimited tables,
//! HTML reports and RTF documents, parsed as pure text with
//! hard bounds so a malformed or huge file fails with a
//! named limit instead of a blank pane. HTML is rebuilt as
//! inert text blocks (every attribute dropped, script/style/
//! embedded subtrees dropped whole) and RTF as styled
//! paragraphs (pictures, embedded objects, field
//! instructions and metadata dropped), so previewing cannot
//! execute, fetch or navigate. SVG stays owed: v1 draws it
//! through the transcript whitelist rasterizer, which Rune
//! does not have yet; the dock names that instead of
//! painting raw markup.

/// The preview a file path opens with (v1 `PreviewKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    /// `.md` / `.mdx` / `.markdown` (dock markdown preview).
    Markdown,
    /// `.csv` / `.tsv`.
    Table,
    /// `.svg` (paint owed, see module note).
    Svg,
    /// `.htm` / `.html`.
    Html,
    /// `.rtf`.
    Rtf,
}

/// v1 `previewKind`: the preview a path opens with, or
/// `None` when it opens as source.
pub fn preview_kind(path: &str) -> Option<PreviewKind> {
    let lower = path.to_ascii_lowercase();
    let has = |exts: &[&str]| exts.iter().any(|ext| lower.ends_with(ext));
    if has(&[".md", ".mdx", ".markdown"]) {
        Some(PreviewKind::Markdown)
    } else if has(&[".csv", ".tsv"]) {
        Some(PreviewKind::Table)
    } else if has(&[".svg"]) {
        Some(PreviewKind::Svg)
    } else if has(&[".htm", ".html"]) {
        Some(PreviewKind::Html)
    } else if has(&[".rtf"]) {
        Some(PreviewKind::Rtf)
    } else {
        None
    }
}

// --- table ---------------------------------------------------

/// Columns drawn at once; wider tables say so, rest in Raw.
pub const TABLE_COLUMN_CAP: usize = 32;
/// Rows drawn per page; sorting covers every parsed row.
pub const TABLE_PAGE_ROWS: usize = 100;
/// Parsed-row bound (the file read itself caps at 2 MB).
pub const TABLE_ROW_CAP: usize = 50_000;

/// One parsed CSV/TSV (v1 `TablePreview`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// Header names, padded/renamed (`Column N` when blank).
    pub header: Vec<String>,
    /// Body rows, padded to the drawn width.
    pub rows: Vec<Vec<String>>,
    /// Columns in the file, before the draw cap.
    pub columns: usize,
    /// Rows dropped past [`TABLE_ROW_CAP`].
    pub dropped_rows: usize,
}

/// Parse CSV/TSV: quoted fields with doubled quotes,
/// embedded delimiters/newlines, CRLF or LF, leading BOM.
/// First row is the header; ragged rows pad to the widest
/// row so no cell is silently lost (v1 `parseTable`).
pub fn parse_table(source: &str, path: &str) -> Result<Table, String> {
    let delimiter = if path.to_ascii_lowercase().ends_with(".tsv") {
        '\t'
    } else {
        ','
    };
    let text = source.strip_prefix('\u{feff}').unwrap_or(source);
    if text.trim().is_empty() {
        return Err("This table is empty. Switch to Raw to see the file.".into());
    }
    let chars: Vec<char> = text.chars().collect();
    let mut parsed: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut field_quoted = false;
    let mut dropped_rows = 0usize;
    let end_row = |row: &mut Vec<String>,
                   field: &mut String,
                   parsed: &mut Vec<Vec<String>>,
                   dropped: &mut usize| {
        row.push(std::mem::take(field));
        // Blank lines carry no data: a lone empty field is
        // spacing, not a record.
        if !(row.len() == 1 && row[0].is_empty()) {
            if parsed.len() <= TABLE_ROW_CAP {
                parsed.push(std::mem::take(row));
            } else {
                *dropped += 1;
                row.clear();
            }
        } else {
            row.clear();
        }
    };
    let mut at = 0;
    while at < chars.len() {
        let ch = chars[at];
        if quoted {
            if ch == '"' {
                if chars.get(at + 1) == Some(&'"') {
                    field.push('"');
                    at += 1;
                } else {
                    quoted = false;
                }
            } else {
                field.push(ch);
            }
            at += 1;
            continue;
        }
        match ch {
            '"' if field.is_empty() && !field_quoted => {
                quoted = true;
                field_quoted = true;
            }
            c if c == delimiter => {
                row.push(std::mem::take(&mut field));
                field_quoted = false;
            }
            '\r' | '\n' => {
                if ch == '\r' && chars.get(at + 1) == Some(&'\n') {
                    at += 1;
                }
                end_row(&mut row, &mut field, &mut parsed, &mut dropped_rows);
                field_quoted = false;
            }
            c => field.push(c),
        }
        at += 1;
    }
    if quoted {
        return Err(
            "A quoted field never closes, so this table cannot be previewed. \
             Switch to Raw to see the file."
                .into(),
        );
    }
    if !field.is_empty() || !row.is_empty() {
        end_row(&mut row, &mut field, &mut parsed, &mut dropped_rows);
    }
    if parsed.is_empty() {
        return Err("This table is empty. Switch to Raw to see the file.".into());
    }
    let columns = parsed.iter().map(Vec::len).max().unwrap_or(0);
    let width = columns.min(TABLE_COLUMN_CAP);
    let pad = |cells: &[String]| -> Vec<String> {
        (0..width)
            .map(|i| cells.get(i).cloned().unwrap_or_default())
            .collect()
    };
    let header = pad(&parsed[0])
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let name = name.trim();
            if name.is_empty() {
                format!("Column {}", i + 1)
            } else {
                name.to_owned()
            }
        })
        .collect();
    Ok(Table {
        header,
        rows: parsed[1..].iter().map(|cells| pad(cells)).collect(),
        columns,
        dropped_rows,
    })
}

/// v1 `NUMBER`: a plain decimal with optional sign/percent.
fn is_number(text: &str) -> bool {
    let text = text.strip_suffix('%').unwrap_or(text);
    let text = text
        .strip_prefix('+')
        .or_else(|| text.strip_prefix('-'))
        .unwrap_or(text);
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((m, e)) => (m, Some(e)),
        None => (text, None),
    };
    if let Some(e) = exponent {
        let e = e
            .strip_prefix('+')
            .or_else(|| e.strip_prefix('-'))
            .unwrap_or(e);
        if e.is_empty() || !e.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
    }
    let mut seen_digit = false;
    let mut seen_dot = false;
    for ch in mantissa.chars() {
        match ch {
            '0'..='9' => seen_digit = true,
            '.' if !seen_dot => seen_dot = true,
            _ => return false,
        }
    }
    seen_digit
}

/// Natural text order (v1 `localeCompare` numeric/base):
/// digit runs compare by value, letters case-insensitively.
fn natural_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (mut a, mut b) = (left.chars().peekable(), right.chars().peekable());
    loop {
        match (a.peek(), b.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(&x), Some(&y)) => {
                if x.is_ascii_digit() && y.is_ascii_digit() {
                    let run = |it: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                        let mut digits = String::new();
                        while it.peek().is_some_and(char::is_ascii_digit) {
                            digits.push(it.next().unwrap_or_default());
                        }
                        digits.trim_start_matches('0').to_owned()
                    };
                    let (dx, dy) = (run(&mut a), run(&mut b));
                    let ord = dx.len().cmp(&dy.len()).then_with(|| dx.cmp(&dy));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                } else {
                    let ord = x.to_lowercase().cmp(y.to_lowercase());
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    a.next();
                    b.next();
                }
            }
        }
    }
}

/// Sort direction for one table column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    /// Ascending.
    Asc,
    /// Descending.
    Desc,
}

/// Stable sort by one column: numbers numerically, text
/// naturally, empties last either way (v1 `sortTableRows`).
/// Returns row indices into `rows`.
pub fn sort_table_rows(rows: &[Vec<String>], column: usize, dir: SortDir) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    let cell = |index: usize| rows[index].get(column).map_or("", String::as_str).trim();
    order.sort_by(|&a, &b| {
        let (left, right) = (cell(a), cell(b));
        if left.is_empty() || right.is_empty() {
            return match (left.is_empty(), right.is_empty()) {
                (true, true) => a.cmp(&b),
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                (false, false) => std::cmp::Ordering::Equal,
            };
        }
        let compared = if is_number(left) && is_number(right) {
            let parse = |s: &str| {
                s.strip_suffix('%')
                    .unwrap_or(s)
                    .parse::<f64>()
                    .unwrap_or(0.0)
            };
            parse(left)
                .partial_cmp(&parse(right))
                .unwrap_or(std::cmp::Ordering::Equal)
        } else {
            natural_cmp(left, right)
        };
        if compared == std::cmp::Ordering::Equal {
            a.cmp(&b)
        } else if dir == SortDir::Asc {
            compared
        } else {
            compared.reverse()
        }
    });
    order
}

/// Rectangular cell selection (v1 `CellSelection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSelection {
    /// Anchor row (sorted-row index).
    pub anchor_row: usize,
    /// Anchor column.
    pub anchor_col: usize,
    /// Focus row.
    pub focus_row: usize,
    /// Focus column.
    pub focus_col: usize,
}

impl CellSelection {
    /// Inclusive bounds, whichever corner the anchor is in.
    pub fn bounds(self) -> (usize, usize, usize, usize) {
        (
            self.anchor_row.min(self.focus_row),
            self.anchor_row.max(self.focus_row),
            self.anchor_col.min(self.focus_col),
            self.anchor_col.max(self.focus_col),
        )
    }
}

/// Selected cells as TSV for spreadsheet paste; tabs/line
/// breaks flatten, formula-looking cells get a leading
/// apostrophe (v1 `selectedCellsTsv`). `rows` is the
/// display (sorted) order.
pub fn selected_cells_tsv(rows: &[Vec<String>], selection: CellSelection) -> String {
    let (first_row, last_row, first_col, last_col) = selection.bounds();
    let field = |cell: &str| {
        let mut text = String::with_capacity(cell.len());
        let mut flattened = false;
        for ch in cell.chars() {
            if matches!(ch, '\t' | '\r' | '\n') {
                if !flattened {
                    text.push(' ');
                    flattened = true;
                }
            } else {
                text.push(ch);
                flattened = false;
            }
        }
        let trimmed = text.trim_start();
        let formula = trimmed.starts_with(['=', '+', '@'])
            || (trimmed.starts_with('-') && !is_number(trimmed));
        if formula { format!("'{text}") } else { text }
    };
    (first_row..=last_row)
        .map(|r| {
            (first_col..=last_col)
                .map(|c| {
                    field(
                        rows.get(r)
                            .and_then(|cells| cells.get(c))
                            .map_or("", String::as_str),
                    )
                })
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// --- HTML ----------------------------------------------------

/// Blocks drawn at once; the rest stays in Source.
pub const HTML_BLOCK_CAP: usize = 2_000;
/// Rows drawn in one HTML table.
pub const HTML_TABLE_ROW_CAP: usize = 500;

/// One inert HTML block (v1 `HtmlBlock`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HtmlBlock {
    /// `h1`-`h6`.
    Heading {
        /// 1-6.
        level: u8,
        /// Collapsed text.
        text: String,
    },
    /// Paragraph text.
    Paragraph(String),
    /// Blockquote text.
    Quote(String),
    /// Preformatted text, whitespace kept.
    Pre(String),
    /// List item.
    Item {
        /// Collapsed text.
        text: String,
        /// `•` or `N.`.
        marker: String,
        /// List nesting depth.
        depth: usize,
    },
    /// Table rows (cells, header flag).
    Table(HtmlTableRows),
    /// Horizontal rule.
    Rule,
}

/// HTML table rows: (cells, header flag) per row.
pub type HtmlTableRows = Vec<(Vec<String>, bool)>;

/// Parsed HTML preview (v1 `HtmlParse` ok arm).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlPreview {
    /// Inert blocks.
    pub blocks: Vec<HtmlBlock>,
    /// Blocks/rows past a cap were dropped.
    pub truncated: bool,
}

const HTML_ENTITIES: &[(&str, &str)] = &[
    ("amp", "&"),
    ("lt", "<"),
    ("gt", ">"),
    ("quot", "\""),
    ("apos", "'"),
    ("nbsp", " "),
    ("copy", "©"),
    ("reg", "®"),
    ("trade", "™"),
    ("hellip", "…"),
    ("mdash", "—"),
    ("ndash", "–"),
    ("lsquo", "‘"),
    ("rsquo", "’"),
    ("ldquo", "“"),
    ("rdquo", "”"),
    ("laquo", "«"),
    ("raquo", "»"),
    ("times", "×"),
    ("divide", "÷"),
    ("plusmn", "±"),
    ("deg", "°"),
    ("micro", "µ"),
    ("para", "¶"),
    ("middot", "·"),
    ("bull", "•"),
    ("dagger", "†"),
    ("permil", "‰"),
    ("euro", "€"),
    ("pound", "£"),
    ("yen", "¥"),
    ("cent", "¢"),
    ("sect", "§"),
    ("iexcl", "¡"),
    ("iquest", "¿"),
    ("szlig", "ß"),
    ("agrave", "à"),
    ("aacute", "á"),
    ("acirc", "â"),
    ("atilde", "ã"),
    ("auml", "ä"),
    ("aring", "å"),
    ("aelig", "æ"),
    ("ccedil", "ç"),
    ("egrave", "è"),
    ("eacute", "é"),
    ("ecirc", "ê"),
    ("euml", "ë"),
    ("igrave", "ì"),
    ("iacute", "í"),
    ("icirc", "î"),
    ("iuml", "ï"),
    ("ntilde", "ñ"),
    ("ograve", "ò"),
    ("oacute", "ó"),
    ("ocirc", "ô"),
    ("otilde", "õ"),
    ("ouml", "ö"),
    ("oslash", "ø"),
    ("ugrave", "ù"),
    ("uacute", "ú"),
    ("ucirc", "û"),
    ("uuml", "ü"),
    ("yacute", "ý"),
    ("yuml", "ÿ"),
    ("check", "✓"),
    ("cross", "✗"),
    ("star", "★"),
    ("hearts", "♥"),
    ("spades", "♠"),
    ("clubs", "♣"),
    ("diams", "♦"),
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("lambda", "λ"),
    ("mu", "µ"),
    ("pi", "π"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("phi", "φ"),
    ("omega", "ω"),
    ("infin", "∞"),
    ("ne", "≠"),
    ("le", "≤"),
    ("ge", "≥"),
    ("approx", "≈"),
    ("minus", "−"),
    ("lowast", "∗"),
    ("radic", "√"),
    ("prop", "∝"),
    ("part", "∂"),
    ("int", "∫"),
    ("sum", "∑"),
    ("prod", "∏"),
    ("larr", "←"),
    ("uarr", "↑"),
    ("rarr", "→"),
    ("darr", "↓"),
    ("harr", "↔"),
    ("spadesuit", "♠"),
];

/// Decode entities in one pass (`&amp;lt;` stays `&lt;`);
/// unknown names stay literal (v1 `decodeEntities`).
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let body_end = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'));
        let decoded = body_end.and_then(|end| {
            if tail.as_bytes().get(end) != Some(&b';') || end == 0 {
                return None;
            }
            let body = &tail[..end];
            if let Some(num) = body.strip_prefix('#') {
                let code =
                    if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                        u32::from_str_radix(hex, 16).ok()?
                    } else {
                        num.parse::<u32>().ok()?
                    };
                if code == 0 || code > 0x10_ffff {
                    return None;
                }
                char::from_u32(code).map(|c| (c.to_string(), end + 2))
            } else {
                if body.len() < 2 || !body.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
                    return None;
                }
                HTML_ENTITIES
                    .iter()
                    .find(|(name, _)| *name == body || *name == body.to_ascii_lowercase())
                    .map(|(_, value)| ((*value).to_owned(), end + 2))
            }
        });
        match decoded {
            Some((value, consumed)) => {
                out.push_str(&value);
                rest = &rest[at + consumed..];
            }
            None => {
                out.push('&');
                rest = &rest[at + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Elements whose whole subtree is dropped.
const HTML_DROP: &[&str] = &[
    "script", "style", "iframe", "object", "applet", "svg", "math", "canvas", "video", "audio",
    "template", "select", "textarea", "map", "frameset", "frame",
];
/// Void elements with nothing to read (`img` handled apart).
const HTML_VOID: &[&str] = &[
    "input", "link", "meta", "base", "embed", "source", "track", "area", "col", "wbr", "param",
    "keygen", "menuitem",
];
const HTML_BLOCK_TAGS: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "main",
    "header",
    "footer",
    "nav",
    "aside",
    "figure",
    "figcaption",
    "address",
    "details",
    "summary",
    "fieldset",
    "legend",
    "form",
    "dt",
    "dd",
    "caption",
];

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    Heading,
    Paragraph,
    Quote,
    Pre,
    Item,
}

struct Current {
    kind: BlockKind,
    level: u8,
    marker: String,
    depth: usize,
    text: String,
}

/// Parse HTML into inert text blocks (v1 `parseHtmlPreview`):
/// no attribute survives except image alt text, links keep
/// only their words, script/style/embedded content drops
/// whole. Malformed markup still yields readable text.
pub fn parse_html_preview(source: &str) -> Result<HtmlPreview, String> {
    let mut blocks: Vec<HtmlBlock> = Vec::new();
    let mut truncated = false;
    let push = |blocks: &mut Vec<HtmlBlock>, truncated: &mut bool, block: HtmlBlock| {
        if blocks.len() >= HTML_BLOCK_CAP {
            *truncated = true;
        } else {
            blocks.push(block);
        }
    };
    let mut title = String::new();
    let mut in_title = false;
    let mut drop_stack: Vec<String> = Vec::new();
    let mut quote_depth = 0usize;
    let mut lists: Vec<(bool, usize)> = Vec::new();
    let mut current: Option<Current> = None;
    let mut table: Option<(HtmlTableRows, String)> = None;
    let mut row: Option<(Vec<String>, bool)> = None;
    let mut cell: Option<String> = None;
    let mut cell_header = false;

    macro_rules! flush {
        () => {
            if let Some(done) = current.take() {
                let text = if done.kind == BlockKind::Pre {
                    done.text.trim_matches('\n').to_owned()
                } else {
                    collapse(&done.text)
                };
                if !text.is_empty() {
                    let block = match done.kind {
                        BlockKind::Heading => HtmlBlock::Heading {
                            level: done.level,
                            text,
                        },
                        BlockKind::Item => HtmlBlock::Item {
                            text,
                            marker: done.marker,
                            depth: done.depth,
                        },
                        BlockKind::Quote => HtmlBlock::Quote(text),
                        BlockKind::Pre => HtmlBlock::Pre(text),
                        BlockKind::Paragraph => HtmlBlock::Paragraph(text),
                    };
                    push(&mut blocks, &mut truncated, block);
                }
            }
        };
    }
    macro_rules! flush_table {
        () => {
            if let Some((rows, caption)) = table.take() {
                row = None;
                cell = None;
                if !caption.is_empty() {
                    push(&mut blocks, &mut truncated, HtmlBlock::Paragraph(caption));
                }
                if !rows.is_empty() {
                    push(&mut blocks, &mut truncated, HtmlBlock::Table(rows));
                }
            }
        };
    }
    macro_rules! start_block {
        ($kind:expr, $level:expr, $marker:expr, $depth:expr) => {{
            flush!();
            current = Some(Current {
                kind: $kind,
                level: $level,
                marker: $marker,
                depth: $depth,
                text: String::new(),
            });
        }};
    }
    macro_rules! add_text {
        ($raw:expr) => {{
            let text = decode_entities($raw);
            if in_title {
                title.push_str(&text);
            } else if let Some(cell_text) = &mut cell {
                cell_text.push_str(&text);
            } else {
                if current.is_none() && !text.trim().is_empty() {
                    let kind = if quote_depth > 0 {
                        BlockKind::Quote
                    } else {
                        BlockKind::Paragraph
                    };
                    start_block!(kind, 0, String::new(), 0);
                }
                if let Some(cur) = &mut current {
                    cur.text.push_str(&text);
                }
            }
        }};
    }

    let bytes = source.as_bytes();
    let mut at = 0usize;
    while at < source.len() {
        let Some(open_rel) = source[at..].find('<') else {
            if drop_stack.is_empty() {
                add_text!(&source[at..]);
            }
            break;
        };
        let open = at + open_rel;
        if open > at && drop_stack.is_empty() {
            add_text!(&source[at..open]);
        }
        if source[open..].starts_with("<!--") {
            at = source[open + 4..]
                .find("-->")
                .map_or(source.len(), |end| open + 4 + end + 3);
            continue;
        }
        if source[open..].starts_with("<![CDATA[") {
            let end = source[open + 9..].find("]]>");
            if drop_stack.is_empty() {
                let stop = end.map_or(source.len(), |e| open + 9 + e);
                add_text!(&source[open + 9..stop]);
            }
            at = end.map_or(source.len(), |e| open + 9 + e + 3);
            continue;
        }
        // One tag, respecting quoted attribute values.
        let mut end = open + 1;
        let mut quote = 0u8;
        while end < source.len() {
            let ch = bytes[end];
            if quote != 0 {
                if ch == quote {
                    quote = 0;
                }
            } else if ch == b'"' || ch == b'\'' {
                quote = ch;
            } else if ch == b'>' {
                break;
            }
            end += 1;
        }
        if end >= source.len() {
            if drop_stack.is_empty() {
                add_text!(&source[open..]);
            }
            break;
        }
        let inside = &source[open + 1..end];
        at = end + 1;
        let inside_trim = inside.trim_start();
        let (closing, after_slash) = match inside_trim.strip_prefix('/') {
            Some(rest) => (true, rest.trim_start()),
            None => (false, inside_trim),
        };
        let name_len = after_slash
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(after_slash.len());
        if name_len == 0
            || !after_slash
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
        {
            continue;
        }
        let tag = after_slash[..name_len].to_ascii_lowercase();
        let self_closing = inside.trim_end().ends_with('/');

        if let Some(top) = drop_stack.last() {
            if !closing && &tag == top && !self_closing {
                drop_stack.push(tag);
            } else if closing && &tag == top {
                drop_stack.pop();
            }
            continue;
        }
        match tag.as_str() {
            "title" => in_title = !closing,
            "head" | "body" | "html" => flush!(),
            t if HTML_DROP.contains(&t) || HTML_VOID.contains(&t) => {
                if !closing && HTML_DROP.contains(&t) && !self_closing {
                    drop_stack.push(tag);
                }
            }
            "img" => {
                if !closing {
                    let alt = img_alt(inside);
                    let label = collapse(&decode_entities(&alt));
                    if label.is_empty() {
                        add_text!(" [Image] ");
                    } else {
                        add_text!(&format!(" [Image: {label}] "));
                    }
                }
            }
            "br" => {
                if current.as_ref().is_some_and(|c| c.kind == BlockKind::Pre) {
                    add_text!("\n");
                } else {
                    add_text!(" ");
                }
            }
            "hr" => {
                flush!();
                flush_table!();
                push(&mut blocks, &mut truncated, HtmlBlock::Rule);
            }
            "blockquote" => {
                flush!();
                quote_depth = if closing {
                    quote_depth.saturating_sub(1)
                } else {
                    quote_depth + 1
                };
            }
            "ul" | "ol" => {
                flush!();
                if closing {
                    lists.pop();
                } else {
                    lists.push((tag == "ol", 0));
                }
            }
            "li" => {
                if closing {
                    flush!();
                } else {
                    let marker = match lists.last_mut() {
                        Some((true, count)) => {
                            *count += 1;
                            format!("{count}.")
                        }
                        _ => "•".to_owned(),
                    };
                    let depth = lists.len().saturating_sub(1);
                    start_block!(BlockKind::Item, 0, marker, depth);
                }
            }
            "table" => {
                flush!();
                if closing {
                    flush_table!();
                } else {
                    flush_table!();
                    table = Some((Vec::new(), String::new()));
                }
            }
            "tr" | "td" | "th" | "caption" if table.is_some() => match tag.as_str() {
                "tr" => {
                    if let (Some(done), Some((rows, _))) = (row.take(), &mut table)
                        && !done.0.is_empty()
                    {
                        if rows.len() < HTML_TABLE_ROW_CAP {
                            rows.push(done);
                        } else {
                            truncated = true;
                        }
                    }
                    row = if closing {
                        None
                    } else {
                        Some((Vec::new(), false))
                    };
                    cell = None;
                }
                "caption" => {
                    if closing {
                        if let (Some(text), Some((_, caption))) = (cell.take(), &mut table) {
                            *caption = collapse(&text);
                        }
                    } else {
                        cell = Some(String::new());
                    }
                }
                _ if closing => {
                    if let (Some(text), Some((cells, header))) = (cell.take(), &mut row) {
                        if cells.len() < TABLE_COLUMN_CAP {
                            cells.push(collapse(&text));
                        }
                        if cell_header {
                            *header = true;
                        }
                    }
                }
                _ => {
                    if row.is_none() {
                        row = Some((Vec::new(), false));
                    }
                    cell = Some(String::new());
                    cell_header = tag == "th";
                }
            },
            t if t.len() == 2
                && t.starts_with('h')
                && t.as_bytes()[1].is_ascii_digit()
                && (b'1'..=b'6').contains(&t.as_bytes()[1]) =>
            {
                if closing {
                    flush!();
                } else {
                    start_block!(BlockKind::Heading, t.as_bytes()[1] - b'0', String::new(), 0);
                }
            }
            "pre" => {
                if closing {
                    flush!();
                } else {
                    start_block!(BlockKind::Pre, 0, String::new(), 0);
                }
            }
            t if HTML_BLOCK_TAGS.contains(&t) => {
                if closing {
                    flush!();
                } else {
                    let kind = if quote_depth > 0 {
                        BlockKind::Quote
                    } else {
                        BlockKind::Paragraph
                    };
                    start_block!(kind, 0, String::new(), 0);
                }
            }
            // Inline tags keep only their words.
            _ => {}
        }
    }
    flush!();
    flush_table!();
    let _ = (&row, &cell);

    let clean_title = collapse(&title);
    if !clean_title.is_empty()
        && !blocks
            .iter()
            .any(|b| matches!(b, HtmlBlock::Heading { level: 1, .. }))
    {
        blocks.insert(
            0,
            HtmlBlock::Heading {
                level: 1,
                text: clean_title,
            },
        );
        if blocks.len() > HTML_BLOCK_CAP {
            blocks.truncate(HTML_BLOCK_CAP);
            truncated = true;
        }
    }
    if blocks.is_empty() {
        return Err("No readable text was found in this HTML. Switch to Source to read it.".into());
    }
    Ok(HtmlPreview { blocks, truncated })
}

/// An `img` tag's alt attribute (the only attribute that
/// survives the HTML rebuild).
fn img_alt(inside: &str) -> String {
    let lower = inside.to_ascii_lowercase();
    let mut search = 0;
    while let Some(rel) = lower[search..].find("alt") {
        let at = search + rel;
        let before_ok = at == 0
            || !lower.as_bytes()[at - 1].is_ascii_alphanumeric()
                && lower.as_bytes()[at - 1] != b'-';
        let mut rest = inside[at + 3..].trim_start();
        if before_ok && rest.starts_with('=') {
            rest = rest[1..].trim_start();
            if let Some(quoted) = rest.strip_prefix('"') {
                return quoted.split('"').next().unwrap_or("").to_owned();
            }
            if let Some(quoted) = rest.strip_prefix('\'') {
                return quoted.split('\'').next().unwrap_or("").to_owned();
            }
            return rest
                .split(|c: char| c.is_whitespace() || c == '>')
                .next()
                .unwrap_or("")
                .to_owned();
        }
        search = at + 3;
    }
    String::new()
}

// --- RTF -----------------------------------------------------

/// Paragraphs drawn at once; the rest stays in Source.
pub const RTF_PARAGRAPH_CAP: usize = 2_000;
const RTF_CHAR_CAP: usize = 500_000;
const RTF_DEPTH_CAP: usize = 256;

/// One styled RTF run (v1 `RtfRun`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RtfRun {
    /// Run text.
    pub text: String,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underline.
    pub underline: bool,
    /// Strikethrough.
    pub strike: bool,
    /// Super/subscript, drawn smaller.
    pub small: bool,
}

/// Parsed RTF preview (v1 `RtfParse` ok arm).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtfPreview {
    /// Paragraphs of styled runs.
    pub paragraphs: Vec<Vec<RtfRun>>,
    /// Paragraph/char cap dropped the rest.
    pub truncated: bool,
}

/// Destinations whose whole group is dropped.
const RTF_SKIP: &[&str] = &[
    "fonttbl",
    "colortbl",
    "stylesheet",
    "info",
    "pict",
    "object",
    "objdata",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "footnote",
    "annotation",
    "listtable",
    "listoverridetable",
    "rsidtbl",
    "generator",
    "themedata",
    "colorschememapping",
    "latentstyles",
    "datastore",
    "xmlnstbl",
    "filetbl",
    "revtbl",
    "fldinst",
    "datafield",
    "nonesttables",
    "wgrffmtfilter",
    "mmathPr",
    "do",
    "background",
    "shpinst",
    "shptxt",
    "bkmkstart",
    "bkmkend",
    "panose",
    "falt",
    "fname",
];

fn rtf_char(word: &str) -> Option<&'static str> {
    Some(match word {
        "~" => "\u{a0}",
        "-" => "\u{ad}",
        "_" => "\u{2011}",
        "bullet" => "•",
        "emdash" => "—",
        "endash" => "–",
        "lquote" => "‘",
        "rquote" => "’",
        "ldblquote" => "“",
        "rdblquote" => "”",
        "tab" => "\t",
        "line" => "\n",
        "zwbo" => "\u{200b}",
        "zwnbo" => "\u{2060}",
        "zwj" => "\u{200d}",
        "zwnj" => "\u{200c}",
        _ => return None,
    })
}

#[derive(Clone, Copy, Default)]
struct RtfState {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    small: bool,
    vanish: bool,
    uc: usize,
}

struct RtfFrame {
    state: RtfState,
    skip: bool,
    fresh: bool,
}

/// Decode `\'xx` bytes. v1 uses the document codepage via
/// TextDecoder; Rune decodes UTF-8 (65001) and
/// windows-1252 (the default) exactly, other codepages as
/// latin-1 — named deviation, text stays readable.
fn decode_hex_bytes(bytes: &[u8], codepage: i64) -> String {
    if codepage == 65001 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    // windows-1252 printable range 0x80-0x9F.
    const CP1252: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}',
        'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|&b| {
            if (0x80..0xa0).contains(&b) && codepage == 1252 {
                CP1252[usize::from(b - 0x80)]
            } else {
                char::from(b)
            }
        })
        .collect()
}

/// Parse RTF into inert styled paragraphs (v1
/// `parseRtfPreview`): only text + basic styling survive,
/// hidden text stays hidden.
pub fn parse_rtf_preview(source: &str) -> Result<RtfPreview, String> {
    if !source.trim_start().starts_with("{\\rtf") {
        return Err("This file is not RTF. Switch to Source to read it.".into());
    }
    let mut paragraphs: Vec<Vec<RtfRun>> = Vec::new();
    let mut current: Vec<RtfRun> = Vec::new();
    let mut truncated = false;
    let mut chars = 0usize;
    let mut codepage: i64 = 1252;
    let mut hex_bytes: Vec<u8> = Vec::new();
    let mut skip_fallback = 0usize;
    let base = RtfState {
        uc: 1,
        ..RtfState::default()
    };
    let mut stack: Vec<RtfFrame> = vec![RtfFrame {
        state: base,
        skip: false,
        fresh: false,
    }];

    macro_rules! add_text {
        ($text:expr) => {{
            let text: &str = $text;
            let frame_state = stack.last().map(|f| (f.skip, f.state));
            if let Some((skip, state)) = frame_state
                && !text.is_empty()
                && !skip
                && !state.vanish
            {
                if chars >= RTF_CHAR_CAP {
                    truncated = true;
                } else {
                    let kept: String = text.chars().take(RTF_CHAR_CAP - chars).collect();
                    if kept.chars().count() < text.chars().count() {
                        truncated = true;
                    }
                    chars += kept.chars().count();
                    let s = state;
                    let run = RtfRun {
                        text: kept,
                        bold: s.bold,
                        italic: s.italic,
                        underline: s.underline,
                        strike: s.strike,
                        small: s.small,
                    };
                    match current.last_mut() {
                        Some(last)
                            if last.bold == run.bold
                                && last.italic == run.italic
                                && last.underline == run.underline
                                && last.strike == run.strike
                                && last.small == run.small =>
                        {
                            last.text.push_str(&run.text);
                        }
                        _ => current.push(run),
                    }
                }
            }
        }};
    }
    macro_rules! flush_hex {
        () => {
            if !hex_bytes.is_empty() {
                let text = decode_hex_bytes(&hex_bytes, codepage);
                hex_bytes.clear();
                add_text!(&text);
            }
        };
    }
    macro_rules! end_paragraph {
        () => {{
            flush_hex!();
            while current
                .first()
                .is_some_and(|run| run.text.trim_start_matches([' ', '\t']).is_empty())
            {
                current.remove(0);
            }
            if let Some(first) = current.first_mut() {
                first.text = first.text.trim_start_matches([' ', '\t']).to_owned();
            }
            if current.iter().any(|run| {
                !run.text.trim().is_empty() || run.text.contains(['\u{200b}', '\u{2060}'])
            }) {
                if paragraphs.len() >= RTF_PARAGRAPH_CAP {
                    truncated = true;
                } else {
                    paragraphs.push(std::mem::take(&mut current));
                }
            }
            current.clear();
        }};
    }

    let bytes = source.as_bytes();
    let mut at = 0usize;
    while at < source.len() {
        let ch = bytes[at];
        match ch {
            b'{' => {
                flush_hex!();
                let (state, skip) = stack
                    .last()
                    .map_or((base, false), |parent| (parent.state, parent.skip));
                let frame = RtfFrame {
                    state,
                    skip: skip || stack.len() > RTF_DEPTH_CAP,
                    fresh: true,
                };
                stack.push(frame);
                at += 1;
            }
            b'}' => {
                flush_hex!();
                if stack.len() > 1 {
                    stack.pop();
                }
                at += 1;
            }
            b'\r' | b'\n' => at += 1,
            b'\\' => {
                let next = bytes.get(at + 1).copied().unwrap_or(0);
                if next == b'\'' {
                    let hex = source.get(at + 2..at + 4).unwrap_or("");
                    at += 4;
                    if let Some(frame) = stack.last_mut() {
                        frame.fresh = false;
                    }
                    if skip_fallback > 0 {
                        skip_fallback -= 1;
                    } else if let Ok(byte) = u8::from_str_radix(hex, 16) {
                        hex_bytes.push(byte);
                    }
                    continue;
                }
                if !next.is_ascii_alphabetic() {
                    at += 2;
                    let was_fresh = stack.last().is_some_and(|f| f.fresh);
                    if let Some(frame) = stack.last_mut() {
                        frame.fresh = false;
                    }
                    flush_hex!();
                    match next {
                        b'*' => {
                            if was_fresh && let Some(frame) = stack.last_mut() {
                                frame.skip = true;
                            }
                        }
                        b'{' | b'}' | b'\\' => add_text!(&(next as char).to_string()),
                        b'\r' | b'\n' => {
                            if !stack.last().is_some_and(|f| f.skip) {
                                end_paragraph!();
                            }
                        }
                        _ => {
                            if let Some(text) = rtf_char(&(next as char).to_string()) {
                                add_text!(text);
                            }
                        }
                    }
                    continue;
                }
                let mut end = at + 1;
                while end < source.len() && bytes[end].is_ascii_alphabetic() {
                    end += 1;
                }
                let word = &source[at + 1..end];
                let mut arg: Option<i64> = None;
                let arg_text = &source[end..source.len().min(end + 12)];
                let digits = arg_text.strip_prefix('-').map_or(arg_text, |rest| rest);
                let digit_len = digits
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(digits.len());
                if digit_len > 0 {
                    let total = digit_len + usize::from(arg_text.starts_with('-'));
                    arg = arg_text[..total].parse().ok();
                    end += total;
                }
                if bytes.get(end) == Some(&b' ') {
                    end += 1;
                }
                at = end;
                let was_fresh = stack.last().is_some_and(|f| f.fresh);
                if let Some(frame) = stack.last_mut() {
                    frame.fresh = false;
                }
                if was_fresh && RTF_SKIP.contains(&word) {
                    if let Some(frame) = stack.last_mut() {
                        frame.skip = true;
                    }
                    continue;
                }
                if stack.last().is_some_and(|f| f.skip) {
                    continue;
                }
                if word == "bin" {
                    flush_hex!();
                    at = at.saturating_add(usize::try_from(arg.unwrap_or(0).max(0)).unwrap_or(0));
                    continue;
                }
                flush_hex!();
                let on = arg != Some(0);
                match word {
                    "par" | "sect" | "page" | "row" => end_paragraph!(),
                    "cell" => add_text!("\t"),
                    "b" | "i" | "ul" | "strike" | "v" => {
                        if let Some(frame) = stack.last_mut() {
                            match word {
                                "b" => frame.state.bold = on,
                                "i" => frame.state.italic = on,
                                "ul" => frame.state.underline = on,
                                "strike" => frame.state.strike = on,
                                _ => frame.state.vanish = on,
                            }
                        }
                    }
                    "ulnone" => {
                        if let Some(frame) = stack.last_mut() {
                            frame.state.underline = false;
                        }
                    }
                    "super" | "sub" => {
                        if let Some(frame) = stack.last_mut() {
                            frame.state.small = true;
                        }
                    }
                    "nosupersub" => {
                        if let Some(frame) = stack.last_mut() {
                            frame.state.small = false;
                        }
                    }
                    "plain" => {
                        if let Some(frame) = stack.last_mut() {
                            frame.state = RtfState {
                                uc: frame.state.uc,
                                ..base
                            };
                        }
                    }
                    "uc" => {
                        if let Some(frame) = stack.last_mut() {
                            frame.state.uc = usize::try_from(arg.unwrap_or(1).max(0)).unwrap_or(0);
                        }
                    }
                    "ansicpg" => {
                        if let Some(page) = arg.filter(|page| *page != 0) {
                            codepage = page;
                        }
                    }
                    "u" => {
                        if let Some(arg) = arg {
                            let code = if arg < 0 { arg + 65536 } else { arg };
                            if code > 0
                                && code <= 0xffff
                                && let Some(ch) = u32::try_from(code).ok().and_then(char::from_u32)
                            {
                                add_text!(&ch.to_string());
                            }
                            skip_fallback = stack.last().map_or(1, |frame| frame.state.uc);
                        }
                    }
                    _ => {
                        if let Some(text) = rtf_char(word) {
                            add_text!(text);
                        }
                    }
                }
            }
            _ => {
                let mut end = at;
                while end < source.len()
                    && !matches!(bytes[end], b'{' | b'}' | b'\\' | b'\r' | b'\n')
                {
                    end += 1;
                }
                let mut text = &source[at..end];
                at = end;
                if let Some(frame) = stack.last_mut() {
                    frame.fresh = false;
                }
                if skip_fallback > 0 {
                    let skipped = skip_fallback.min(text.chars().count());
                    skip_fallback -= skipped;
                    text = text
                        .char_indices()
                        .nth(skipped)
                        .map_or("", |(index, _)| &text[index..]);
                }
                flush_hex!();
                let owned = text.to_owned();
                add_text!(&owned);
            }
        }
    }
    end_paragraph!();
    let _ = chars;
    if paragraphs.is_empty() {
        return Err("No readable text was found in this RTF. Switch to Source to read it.".into());
    }
    Ok(RtfPreview {
        paragraphs,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows_of(rows: &[Vec<String>], order: &[usize]) -> Vec<Vec<String>> {
        order.iter().map(|&i| rows[i].clone()).collect()
    }

    #[test]
    fn preview_kinds() {
        assert_eq!(preview_kind("a.MD"), Some(PreviewKind::Markdown));
        assert_eq!(preview_kind("a.csv"), Some(PreviewKind::Table));
        assert_eq!(preview_kind("a.tsv"), Some(PreviewKind::Table));
        assert_eq!(preview_kind("a.svg"), Some(PreviewKind::Svg));
        assert_eq!(preview_kind("a.htm"), Some(PreviewKind::Html));
        assert_eq!(preview_kind("a.rtf"), Some(PreviewKind::Rtf));
        assert_eq!(preview_kind("a.rs"), None);
        assert_eq!(preview_kind("csv"), None);
    }

    #[test]
    fn csv_quoted() {
        let parsed = parse_table(
            "\u{feff}name,note,count\r\n\"Ada, A.\",\"said \"\"hi\"\"\nthen left\",3\r\nBo,,10\n",
            "data.csv",
        )
        .expect("parse");
        assert_eq!(parsed.header, ["name", "note", "count"]);
        assert_eq!(
            parsed.rows,
            [
                vec!["Ada, A.", "said \"hi\"\nthen left", "3"],
                vec!["Bo", "", "10"],
            ]
        );
        assert_eq!(parsed.columns, 3);
        assert_eq!(parsed.dropped_rows, 0);
    }

    #[test]
    fn tsv_ragged_and_errors() {
        let parsed = parse_table("a\tb\n1\n2\t3\t4\n", "data.tsv").expect("parse");
        assert_eq!(parsed.header, ["a", "b", "Column 3"]);
        assert_eq!(parsed.rows, [vec!["1", "", ""], vec!["2", "3", "4"]]);
        assert_eq!(
            parse_table("", "data.csv").expect_err("empty"),
            "This table is empty. Switch to Raw to see the file."
        );
        assert!(
            parse_table("a,b\n\"never closes,2\n", "data.csv")
                .expect_err("broken")
                .contains("quoted field never closes")
        );
        let head = (0..TABLE_COLUMN_CAP + 5)
            .map(|i| format!("c{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let wide = parse_table(&format!("{head}\n{head}\n"), "data.csv").expect("wide");
        assert_eq!(wide.header.len(), TABLE_COLUMN_CAP);
        assert_eq!(wide.columns, TABLE_COLUMN_CAP + 5);
    }

    #[test]
    fn sort_numeric_stable_empties_last() {
        let rows: Vec<Vec<String>> = [["10", "b"], ["2", "a"], ["", "c"], ["2", "d"], ["-1", "e"]]
            .iter()
            .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
            .collect();
        let asc = rows_of(&rows, &sort_table_rows(&rows, 0, SortDir::Asc));
        assert_eq!(
            asc.iter().map(|r| r[1].as_str()).collect::<Vec<_>>(),
            ["e", "a", "d", "b", "c"]
        );
        let desc = rows_of(&rows, &sort_table_rows(&rows, 0, SortDir::Desc));
        assert_eq!(
            desc.iter().map(|r| r[1].as_str()).collect::<Vec<_>>(),
            ["b", "a", "d", "e", "c"]
        );
        let natural: Vec<Vec<String>> = vec![vec!["item10".into()], vec!["item2".into()]];
        assert_eq!(
            rows_of(&natural, &sort_table_rows(&natural, 0, SortDir::Asc)),
            [vec!["item2"], vec!["item10"]]
        );
    }

    #[test]
    fn selection_tsv() {
        let rows: Vec<Vec<String>> = [["Ada", "3", "x"], ["Bo", "10", "y"], ["Cy", "2", "z"]]
            .iter()
            .map(|r| r.iter().map(|s| (*s).to_owned()).collect())
            .collect();
        let sel = |ar, ac, fr, fc| CellSelection {
            anchor_row: ar,
            anchor_col: ac,
            focus_row: fr,
            focus_col: fc,
        };
        assert_eq!(selected_cells_tsv(&rows, sel(0, 0, 1, 1)), "Ada\t3\nBo\t10");
        assert_eq!(selected_cells_tsv(&rows, sel(2, 2, 1, 1)), "10\ty\n2\tz");
        let hostile: Vec<Vec<String>> = vec![
            vec!["**bold**".into(), "a\tb\nc".into()],
            vec!["=SUM(A1:A2)".into(), "-5".into()],
            vec!["-2+3".into(), " @handle".into()],
        ];
        assert_eq!(
            selected_cells_tsv(&hostile, sel(0, 0, 2, 1)),
            "**bold**\ta b c\n'=SUM(A1:A2)\t-5\n'-2+3\t' @handle"
        );
    }

    #[test]
    fn html_blocks() {
        let parsed = parse_html_preview(
            "<!doctype html><html><head><title>Weekly report</title>\
             <style>body{color:red}</style></head><body>\
             <p>Sales &amp; costs rose 5%.</p><h2>Notes</h2>\
             <ul><li>First<li>Second <strong>point</strong></ul>\
             <ol><li>Alpha</li><li>Beta</li></ol>\
             <blockquote><p>Quoted words</p></blockquote>\
             <pre>line one\n  indented</pre>\
             <table><caption>Totals</caption><tr><th>Month</th><th>Total</th></tr>\
             <tr><td>May</td><td>10</td></tr></table></body></html>",
        )
        .expect("parse");
        assert!(!parsed.truncated);
        assert_eq!(
            parsed.blocks,
            [
                HtmlBlock::Heading {
                    level: 1,
                    text: "Weekly report".into()
                },
                HtmlBlock::Paragraph("Sales & costs rose 5%.".into()),
                HtmlBlock::Heading {
                    level: 2,
                    text: "Notes".into()
                },
                HtmlBlock::Item {
                    text: "First".into(),
                    marker: "•".into(),
                    depth: 0
                },
                HtmlBlock::Item {
                    text: "Second point".into(),
                    marker: "•".into(),
                    depth: 0
                },
                HtmlBlock::Item {
                    text: "Alpha".into(),
                    marker: "1.".into(),
                    depth: 0
                },
                HtmlBlock::Item {
                    text: "Beta".into(),
                    marker: "2.".into(),
                    depth: 0
                },
                HtmlBlock::Quote("Quoted words".into()),
                HtmlBlock::Pre("line one\n  indented".into()),
                HtmlBlock::Paragraph("Totals".into()),
                HtmlBlock::Table(vec![
                    (vec!["Month".into(), "Total".into()], true),
                    (vec!["May".into(), "10".into()], false),
                ]),
            ]
        );
    }

    #[test]
    fn html_hostile_inert() {
        let parsed = parse_html_preview(
            "<html><head><title>Report</title><script>alert('head')</script></head>\
             <body onload=\"alert(1)\"><h1>Safe heading</h1>\
             <p onclick=\"alert(2)\">Read <a href=\"javascript:alert(3)\">this link</a> and \
             <a href=\"https://example.invalid/track\">that one</a>.</p>\
             <img src=\"https://example.invalid/track.png\" onerror=\"alert(4)\" alt=\"sales chart\">\
             <iframe src=\"https://example.invalid/frame\"></iframe>\
             <form action=\"https://example.invalid/post\"><input name=\"secret\" value=\"hunter2\"></form>\
             <svg><script>alert(5)</script><text>vector words</text></svg>\
             <script>alert('body')</script><p>Last words.</p></body></html>",
        )
        .expect("parse");
        let text = format!("{:?}", parsed.blocks);
        for kept in [
            "Safe heading",
            "Read this link and that one.",
            "[Image: sales chart]",
            "Last words.",
        ] {
            assert!(text.contains(kept), "missing {kept}: {text}");
        }
        for dropped in [
            "alert",
            "example.invalid",
            "javascript:",
            "hunter2",
            "vector words",
        ] {
            assert!(!text.contains(dropped), "leaked {dropped}: {text}");
        }
        assert_eq!(
            parse_html_preview("<script>alert(1)</script>").expect_err("empty"),
            "No readable text was found in this HTML. Switch to Source to read it."
        );
        let entities = parse_html_preview("<p>Fish &amp;lt; Chips &#8212; 5 &lt; 6 &unknown;</p>")
            .expect("entities");
        assert_eq!(
            entities.blocks,
            [HtmlBlock::Paragraph(
                "Fish &lt; Chips — 5 < 6 &unknown;".into()
            )]
        );
        let huge = parse_html_preview(&"<p>row</p>".repeat(HTML_BLOCK_CAP + 5)).expect("huge");
        assert_eq!(huge.blocks.len(), HTML_BLOCK_CAP);
        assert!(huge.truncated);
    }

    #[test]
    fn rtf_styled_and_hostile() {
        let parsed = parse_rtf_preview(
            "{\\rtf1\\ansi   Hello \\b bold\\b0 plain.\\par   Second \\i line\\i0.}",
        )
        .expect("parse");
        assert!(!parsed.truncated);
        let run = |text: &str, bold: bool, italic: bool| RtfRun {
            text: text.into(),
            bold,
            italic,
            ..RtfRun::default()
        };
        assert_eq!(
            parsed.paragraphs,
            [
                vec![
                    run("Hello ", false, false),
                    run("bold", true, false),
                    run("plain.", false, false),
                ],
                vec![
                    run("Second ", false, false),
                    run("line", false, true),
                    run(".", false, false),
                ],
            ]
        );
        let hostile = parse_rtf_preview(
            "{\\rtf1 {\\*\\generator Evil} {\\pict\\pngblip 89504e47} \
             {\\object\\objemb{\\*\\objdata 0102}} \
             {\\field{\\*\\fldinst HYPERLINK \"https://example.com\"}{\\fldrslt Link text}} \
             \\v hidden\\v0 shown.\\par}",
        )
        .expect("hostile");
        let text: String = hostile
            .paragraphs
            .iter()
            .flatten()
            .map(|r| r.text.as_str())
            .collect();
        assert!(
            text.contains("Link text") && text.contains("shown."),
            "{text}"
        );
        for dropped in ["Evil", "89504e47", "example.com", "hidden"] {
            assert!(!text.contains(dropped), "leaked {dropped}: {text}");
        }
    }

    #[test]
    fn rtf_escapes_and_errors() {
        // windows-1252 hex + \u fallback skip + zero-width.
        let parsed =
            parse_rtf_preview("{\\rtf1\\ansi\\ansicpg1252 \\'93hi\\'94 \\u8212? a\\zwbo b\\par}")
                .expect("parse");
        let text: String = parsed
            .paragraphs
            .iter()
            .flatten()
            .map(|r| r.text.as_str())
            .collect();
        assert!(text.contains("“hi” — a\u{200b}b"), "{text:?}");
        assert_eq!(
            parse_rtf_preview("plain text").expect_err("not rtf"),
            "This file is not RTF. Switch to Source to read it."
        );
        assert!(
            parse_rtf_preview("{\\rtf1\\ansi}")
                .expect_err("empty")
                .contains("No readable text")
        );
        let unbalanced = parse_rtf_preview("{\\rtf1 Hello \\b bold").expect("unbalanced");
        let text: String = unbalanced
            .paragraphs
            .iter()
            .flatten()
            .map(|r| r.text.as_str())
            .collect();
        assert_eq!(text, "Hello bold");
        let huge = parse_rtf_preview(&format!(
            "{{\\rtf1 {}}}",
            "word\\par ".repeat(RTF_PARAGRAPH_CAP + 5)
        ))
        .expect("huge");
        assert_eq!(huge.paragraphs.len(), RTF_PARAGRAPH_CAP);
        assert!(huge.truncated);
    }
}

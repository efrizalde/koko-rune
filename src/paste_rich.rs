//! Rich paste into the composer (v1
//! `composer/pasteRich.ts` at `4dcaca7`): when the
//! clipboard carries an HTML flavor beside its
//! plain text, links (and the list structure
//! around them) come back as Markdown instead of
//! being silently dropped. The HTML is only
//! trusted when its text matches the plain flavor
//! line for line, allowing a list marker
//! (`1. `, `• `) at the start of a plain line
//! that the rich text itself does not carry:
//! copying apps write those markers into the
//! plain flavor, and matching against them used
//! to desync every link in the paste. A marker
//! the person actually typed as content is in the
//! rich text too, so it survives; anything that
//! does not line up pastes as plain text, exactly
//! as before.

enum Node {
    Text(String),
    El {
        tag: String,
        attrs: Vec<(String, String)>,
        children: Vec<Node>,
    },
}

impl Node {
    fn tag(&self) -> Option<&str> {
        match self {
            Node::Text(_) => None,
            Node::El { tag, .. } => Some(tag),
        }
    }

    fn attr(&self, name: &str) -> Option<&str> {
        match self {
            Node::Text(_) => None,
            Node::El { attrs, .. } => attrs
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str()),
        }
    }

    fn children(&self) -> &[Node] {
        match self {
            Node::Text(_) => &[],
            Node::El { children, .. } => children,
        }
    }
}

const VOID: &[&str] = &[
    "br", "hr", "img", "input", "meta", "link", "wbr", "col", "source",
];
const SKIP: &[&str] = &[
    "head", "style", "script", "title", "noscript", "svg", "template",
];
const BLOCK: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "main",
    "header",
    "footer",
    "blockquote",
    "pre",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "table",
    "tr",
    "figure",
    "figcaption",
    "address",
    "fieldset",
    "form",
];

const ENTITIES: &[(&str, &str)] = &[
    ("amp", "&"),
    ("lt", "<"),
    ("gt", ">"),
    ("quot", "\""),
    ("apos", "'"),
    ("nbsp", "\u{a0}"),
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
    ("bull", "•"),
    ("middot", "·"),
    ("laquo", "«"),
    ("raquo", "»"),
    ("deg", "°"),
    ("plusmn", "±"),
    ("times", "×"),
    ("divide", "÷"),
    ("frac12", "½"),
    ("frac14", "¼"),
    ("frac34", "¾"),
    ("sup1", "¹"),
    ("sup2", "²"),
    ("sup3", "³"),
    ("micro", "µ"),
    ("para", "¶"),
    ("sect", "§"),
    ("dagger", "†"),
    ("Dagger", "‡"),
    ("permil", "‰"),
    ("prime", "′"),
    ("Prime", "″"),
    ("euro", "€"),
    ("pound", "£"),
    ("yen", "¥"),
    ("cent", "¢"),
    ("curren", "¤"),
    ("brvbar", "¦"),
    ("uml", "¨"),
    ("ordf", "ª"),
    ("ordm", "º"),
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
    ("Agrave", "À"),
    ("Aacute", "Á"),
    ("Acirc", "Â"),
    ("Atilde", "Ã"),
    ("Auml", "Ä"),
    ("Aring", "Å"),
    ("AElig", "Æ"),
    ("Ccedil", "Ç"),
    ("Egrave", "È"),
    ("Eacute", "É"),
    ("Ecirc", "Ê"),
    ("Euml", "Ë"),
    ("Igrave", "Ì"),
    ("Iacute", "Í"),
    ("Icirc", "Î"),
    ("Iuml", "Ï"),
    ("Ntilde", "Ñ"),
    ("Ograve", "Ò"),
    ("Oacute", "Ó"),
    ("Ocirc", "Ô"),
    ("Otilde", "Õ"),
    ("Ouml", "Ö"),
    ("Oslash", "Ø"),
    ("Ugrave", "Ù"),
    ("Uacute", "Ú"),
    ("Ucirc", "Û"),
    ("Uuml", "Ü"),
    ("Yacute", "Ý"),
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("pi", "π"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("phi", "φ"),
    ("omega", "ω"),
    ("Alpha", "Α"),
    ("Beta", "Β"),
    ("Gamma", "Γ"),
    ("Delta", "Δ"),
    ("Lambda", "Λ"),
    ("Pi", "Π"),
    ("Sigma", "Σ"),
    ("Phi", "Φ"),
    ("Omega", "Ω"),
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
    ("check", "✓"),
    ("cross", "✗"),
    ("star", "★"),
    ("hearts", "♥"),
    ("spades", "♠"),
    ("clubs", "♣"),
    ("diams", "♦"),
];

fn decode_entities(text: &str) -> String {
    // v1: /&(#x?[0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]+);/g
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at + 1..];
        let Some(semi) = tail.find(';') else {
            out.push('&');
            rest = tail;
            continue;
        };
        let body = &tail[..semi];
        let decoded = decode_entity(body);
        match decoded {
            Some(value) => {
                out.push_str(&value);
                rest = &tail[semi + 1..];
            }
            None => {
                // Not an entity shape (or an unknown
                // name): v1's replace leaves the whole
                // match standing; a non-match leaves
                // the `&` and rescans after it.
                if entity_shape(body) {
                    out.push('&');
                    out.push_str(body);
                    out.push(';');
                    rest = &tail[semi + 1..];
                } else {
                    out.push('&');
                    rest = tail;
                }
            }
        }
    }
    out.push_str(rest);
    out
}

/// The body between `&` and `;` has v1's entity
/// shape (`#x?…` numeric, or a name of 2+ chars).
fn entity_shape(body: &str) -> bool {
    if let Some(numeric) = body.strip_prefix('#') {
        let digits = numeric.strip_prefix('x').unwrap_or(numeric);
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit())
    } else {
        body.len() >= 2
            && body.bytes().next().is_some_and(|b| b.is_ascii_alphabetic())
            && body.bytes().all(|b| b.is_ascii_alphanumeric())
    }
}

fn decode_entity(body: &str) -> Option<String> {
    if !entity_shape(body) {
        return None;
    }
    if let Some(numeric) = body.strip_prefix('#') {
        // v1 parseInt: hex after `x`, else the
        // leading decimal run of the hex-digit body.
        let code = if let Some(hex) = numeric.strip_prefix('x') {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            let decimal: String = numeric.chars().take_while(char::is_ascii_digit).collect();
            decimal.parse().ok()?
        };
        // A lone surrogate has no Rust char; v1
        // keeps it as one, here the literal entity
        // stands instead.
        if code == 0 || code > 0x10_ffff {
            return None;
        }
        return char::from_u32(code).map(String::from);
    }
    ENTITIES
        .iter()
        .find(|(name, _)| *name == body)
        .map(|(_, value)| (*value).to_owned())
}

/// A small tolerant HTML tree: clipboard flavors
/// are fragments, often with unclosed items and
/// app-specific wrappers (v1 `parseHtml`).
fn parse_html(html: &str) -> Node {
    // Word and friends wrap the fragment in
    // conditional comments; drop every comment
    // first.
    let mut source = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find("<!--") {
        source.push_str(&rest[..at]);
        let tail = &rest[at + 4..];
        match tail.find("-->") {
            Some(end) => rest = &tail[end + 3..],
            None => {
                rest = "";
                break;
            }
        }
    }
    source.push_str(rest);

    let root = Node::El {
        tag: "#root".to_owned(),
        attrs: Vec::new(),
        children: Vec::new(),
    };
    let mut stack: Vec<Node> = vec![root];
    let push_child = |stack: &mut Vec<Node>, node: Node| {
        if let Some(Node::El { children, .. }) = stack.last_mut() {
            children.push(node);
        }
    };
    let close_top = |stack: &mut Vec<Node>| {
        if stack.len() > 1
            && let Some(node) = stack.pop()
            && let Some(Node::El { children, .. }) = stack.last_mut()
        {
            children.push(node);
        }
    };

    let mut rest = source.as_str();
    while !rest.is_empty() {
        if !rest.starts_with('<') {
            let end = rest.find('<').unwrap_or(rest.len());
            let text = decode_entities(&rest[..end]);
            push_child(&mut stack, Node::Text(text));
            rest = &rest[end..];
            continue;
        }
        let Some(tag) = scan_tag(rest) else {
            push_child(&mut stack, Node::Text("<".to_owned()));
            rest = &rest[1..];
            continue;
        };
        rest = &rest[tag.consumed..];
        if tag.closing {
            // Close the nearest matching open
            // element, and anything left open
            // inside it.
            if let Some(at) = stack
                .iter()
                .rposition(|node| node.tag() == Some(tag.name.as_str()))
                .filter(|at| *at > 0)
            {
                while stack.len() > at {
                    close_top(&mut stack);
                }
            }
            continue;
        }
        // A new item or paragraph implicitly closes
        // the previous one.
        let top = stack.last().and_then(Node::tag).map(str::to_owned);
        if (tag.name == "li" && top.as_deref() == Some("li"))
            || (tag.name == "p" && top.as_deref() == Some("p"))
        {
            close_top(&mut stack);
        }
        let node = Node::El {
            tag: tag.name.clone(),
            attrs: tag.attrs,
            children: Vec::new(),
        };
        if VOID.contains(&tag.name.as_str()) || tag.self_close {
            push_child(&mut stack, node);
        } else {
            stack.push(node);
        }
    }
    while stack.len() > 1 {
        close_top(&mut stack);
    }
    stack.pop().unwrap_or(Node::Text(String::new()))
}

struct Tag {
    closing: bool,
    name: String,
    attrs: Vec<(String, String)>,
    self_close: bool,
    consumed: usize,
}

/// One tag at the head of `rest` (v1's token
/// regex): `<name attrs>`, `</name>`, `<name/>`;
/// `None` when the `<` is literal text.
fn scan_tag(rest: &str) -> Option<Tag> {
    let bytes = rest.as_bytes();
    let mut at = 1;
    let closing = bytes.get(at) == Some(&b'/');
    if closing {
        at += 1;
    }
    if !bytes.get(at).is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    let name_start = at;
    while bytes
        .get(at)
        .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b':' || *b == b'-')
    {
        at += 1;
    }
    let name = rest[name_start..at].to_ascii_lowercase();
    // Attrs run to the closing `>`, quoted spans
    // included whole.
    let attrs_start = at;
    let mut quote: Option<u8> = None;
    while at < bytes.len() {
        match (quote, bytes[at]) {
            (Some(open), byte) if byte == open => quote = None,
            (None, b'"' | b'\'') => quote = Some(bytes[at]),
            (None, b'>') => break,
            _ => {}
        }
        at += 1;
    }
    if at >= bytes.len() {
        return None;
    }
    let mut raw_attrs = &rest[attrs_start..at];
    let self_close = raw_attrs.ends_with('/');
    if self_close {
        raw_attrs = &raw_attrs[..raw_attrs.len() - 1];
    }
    Some(Tag {
        closing,
        name,
        attrs: scan_attrs(raw_attrs),
        self_close,
        consumed: at + 1,
    })
}

/// Attrs of one tag (v1's attr regex): names
/// lowercased, values entity-decoded, a bare
/// name carrying the empty value.
fn scan_attrs(raw: &str) -> Vec<(String, String)> {
    let bytes = raw.as_bytes();
    let mut attrs = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if !(bytes[at].is_ascii_alphabetic() || bytes[at] == b'_' || bytes[at] == b':') {
            at += 1;
            continue;
        }
        let start = at;
        while at < bytes.len()
            && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'-' | b'_' | b':' | b'.'))
        {
            at += 1;
        }
        let name = raw[start..at].to_ascii_lowercase();
        let mut probe = at;
        while probe < bytes.len() && bytes[probe].is_ascii_whitespace() {
            probe += 1;
        }
        let mut value = String::new();
        if bytes.get(probe) == Some(&b'=') {
            probe += 1;
            while probe < bytes.len() && bytes[probe].is_ascii_whitespace() {
                probe += 1;
            }
            match bytes.get(probe) {
                Some(quote @ (b'"' | b'\'')) => {
                    let open = *quote;
                    probe += 1;
                    let value_start = probe;
                    while probe < bytes.len() && bytes[probe] != open {
                        probe += 1;
                    }
                    value = decode_entities(&raw[value_start..probe]);
                    probe = (probe + 1).min(bytes.len());
                }
                _ => {
                    let value_start = probe;
                    while probe < bytes.len()
                        && !bytes[probe].is_ascii_whitespace()
                        && !matches!(bytes[probe], b'"' | b'\'' | b'`' | b'=' | b'<' | b'>')
                    {
                        probe += 1;
                    }
                    value = decode_entities(&raw[value_start..probe]);
                }
            }
            at = probe;
        }
        attrs.push((name, value));
    }
    attrs
}

struct Line {
    md: String,
    plain: String,
    /// A list item: the plain flavor may carry
    /// its marker.
    list: bool,
    /// A heading or quote: the plain flavor may
    /// carry its Markdown prefix.
    prefix: Option<String>,
}

impl Line {
    fn new(md: String, plain: String) -> Self {
        Self {
            md,
            plain,
            list: false,
            prefix: None,
        }
    }
}

fn markdown_link(label: &str, href: &str) -> Option<String> {
    let target = href.trim();
    let lower = target.to_ascii_lowercase();
    if !(lower.starts_with("http:")
        || lower.starts_with("https:")
        || lower.starts_with("mailto:")
        || lower.starts_with("tel:"))
    {
        return None;
    }
    let text = label.trim();
    if text.is_empty() {
        return None;
    }
    if text == target {
        return Some(target.to_owned());
    }
    let destination = if target
        .chars()
        .any(|c| c.is_whitespace() || c == '(' || c == ')')
    {
        format!("<{}>", target.replace('<', "%3C").replace('>', "%3E"))
    } else {
        target.to_owned()
    };
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(ch, '\\' | '[' | ']') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    Some(format!("[{escaped}]({destination})"))
}

/// Inline content as Markdown and as the plain
/// text a copying app would write for it.
fn inline(nodes: &[&Node], links: &mut usize) -> (String, String) {
    let mut md = String::new();
    let mut plain = String::new();
    for node in nodes {
        match node {
            Node::Text(text) => {
                let collapsed = collapse_inline_ws(text);
                md.push_str(&collapsed);
                plain.push_str(&collapsed);
            }
            Node::El { tag, .. } => {
                if SKIP.contains(&tag.as_str()) {
                    continue;
                }
                if tag == "br" {
                    md.push('\n');
                    plain.push('\n');
                    continue;
                }
                if tag == "img" {
                    if let Some(alt) = node.attr("alt").map(str::trim).filter(|a| !a.is_empty()) {
                        md.push_str(alt);
                        plain.push_str(alt);
                    }
                    continue;
                }
                if tag == "input" {
                    continue;
                }
                let children: Vec<&Node> = node.children().iter().collect();
                let (inner_md, inner_plain) = inline(&children, links);
                let trimmed = inner_md.trim();
                match tag.as_str() {
                    "a" => {
                        let label = collapse_ws_runs(&inner_plain);
                        let link = node
                            .attr("href")
                            .and_then(|href| markdown_link(&label, href));
                        match link {
                            Some(link) => {
                                *links += 1;
                                md.push_str(&link);
                                plain.push_str(&inner_plain);
                            }
                            None => {
                                md.push_str(&inner_md);
                                plain.push_str(&inner_plain);
                            }
                        }
                    }
                    "strong" | "b" if !trimmed.is_empty() => {
                        md.push_str("**");
                        md.push_str(trimmed);
                        md.push_str("**");
                        plain.push_str(&inner_plain);
                    }
                    "em" | "i" if !trimmed.is_empty() => {
                        md.push('*');
                        md.push_str(trimmed);
                        md.push('*');
                        plain.push_str(&inner_plain);
                    }
                    "del" | "s" | "strike" if !trimmed.is_empty() => {
                        md.push_str("~~");
                        md.push_str(trimmed);
                        md.push_str("~~");
                        plain.push_str(&inner_plain);
                    }
                    "code" if !trimmed.is_empty() => {
                        if inner_plain.contains('`') {
                            md.push_str("`` ");
                            md.push_str(trimmed);
                            md.push_str(" ``");
                        } else {
                            md.push('`');
                            md.push_str(trimmed);
                            md.push('`');
                        }
                        plain.push_str(&inner_plain);
                    }
                    _ => {
                        md.push_str(&inner_md);
                        plain.push_str(&inner_plain);
                    }
                }
            }
        }
    }
    (md, plain)
}

/// v1 inline text: runs of `[ \t\r\n\f]` read as
/// one space.
fn collapse_inline_ws(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for ch in text.chars() {
        if matches!(ch, ' ' | '\t' | '\r' | '\n' | '\u{c}') {
            if !in_run {
                out.push(' ');
                in_run = true;
            }
        } else {
            out.push(ch);
            in_run = false;
        }
    }
    out
}

/// v1 link label: `\s+` runs read as one space.
fn collapse_ws_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !in_run {
                out.push(' ');
                in_run = true;
            }
        } else {
            out.push(ch);
            in_run = false;
        }
    }
    out
}

/// Split inline content on its line breaks into
/// trimmed lines, dropping empty edges.
fn split_lines(md: &str, plain: &str) -> Vec<(String, String)> {
    let plain_lines: Vec<&str> = plain.split('\n').collect();
    let mut lines: Vec<(String, String)> = md
        .split('\n')
        .enumerate()
        .map(|(i, line)| {
            (
                line.trim().to_owned(),
                plain_lines.get(i).map_or("", |p| p.trim()).to_owned(),
            )
        })
        .collect();
    while lines
        .first()
        .is_some_and(|(md, plain)| md.is_empty() && plain.is_empty())
    {
        lines.remove(0);
    }
    while lines
        .last()
        .is_some_and(|(md, plain)| md.is_empty() && plain.is_empty())
    {
        lines.pop();
    }
    lines
}

fn render_list(node: &Node, depth: usize, links: &mut usize) -> Vec<Line> {
    let ordered = node.tag() == Some("ol");
    let mut number: i64 = if ordered {
        node.attr("start")
            .and_then(|start| start.parse().ok())
            .filter(|start| *start != 0)
            .unwrap_or(1)
    } else {
        0
    };
    let mut lines = Vec::new();
    for child in node.children() {
        if child.tag() != Some("li") {
            continue;
        }
        if ordered && let Some(value) = child.attr("value").and_then(|v| v.parse::<i64>().ok()) {
            number = value;
        }
        let checkbox = child
            .children()
            .iter()
            .find(|c| c.tag() == Some("input") && c.attr("type") == Some("checkbox"));
        let marker = match checkbox {
            Some(box_) => format!(
                "- [{}] ",
                if box_.attr("checked").is_some() {
                    "x"
                } else {
                    " "
                }
            ),
            None if ordered => format!("{number}. "),
            None => "- ".to_owned(),
        };
        if ordered {
            number += 1;
        }
        lines.extend(render_item(child, depth, &marker, links));
    }
    lines
}

fn render_item(item: &Node, depth: usize, marker: &str, links: &mut usize) -> Vec<Line> {
    let indent = "   ".repeat(depth);
    let mut lines: Vec<Line> = Vec::new();
    let mut started = false;
    let mut push_inline =
        |nodes: &[&Node], lines: &mut Vec<Line>, started: &mut bool, links: &mut usize| {
            let (md, plain) = inline(nodes, links);
            for (md, plain) in split_lines(&md, &plain) {
                if !*started {
                    lines.push(Line {
                        md: format!("{indent}{marker}{md}"),
                        plain,
                        list: true,
                        prefix: None,
                    });
                    *started = true;
                } else {
                    lines.push(Line::new(format!("{indent}   {md}"), plain));
                }
            }
        };
    let mut pending: Vec<&Node> = Vec::new();
    for child in item.children() {
        match child.tag() {
            Some("ul" | "ol") => {
                if !pending.is_empty() {
                    push_inline(&pending, &mut lines, &mut started, links);
                    pending.clear();
                }
                if !started {
                    lines.push(Line {
                        md: format!("{indent}{marker}").trim_end().to_owned(),
                        plain: String::new(),
                        list: true,
                        prefix: None,
                    });
                    started = true;
                }
                lines.extend(render_list(child, depth + 1, links));
            }
            Some(tag) if BLOCK.contains(&tag) => {
                if !pending.is_empty() {
                    push_inline(&pending, &mut lines, &mut started, links);
                    pending.clear();
                }
                let children: Vec<&Node> = child.children().iter().collect();
                push_inline(&children, &mut lines, &mut started, links);
            }
            _ => pending.push(child),
        }
    }
    if !pending.is_empty() {
        push_inline(&pending, &mut lines, &mut started, links);
    }
    if !started {
        lines.push(Line {
            md: format!("{indent}{marker}").trim_end().to_owned(),
            plain: String::new(),
            list: true,
            prefix: None,
        });
    }
    lines
}

/// The fragment as Markdown lines (blank line
/// between blocks), or `None` when it holds a
/// shape this does not convert.
fn render(root: &Node) -> Option<Vec<Line>> {
    let mut links = 0;
    let mut blocks: Vec<Vec<Line>> = Vec::new();
    let mut pending: Vec<&Node> = Vec::new();
    let mut unsupported = false;
    walk(
        root.children(),
        &mut blocks,
        &mut pending,
        &mut links,
        &mut unsupported,
    );
    flush(&mut blocks, &mut pending, &mut links);
    if unsupported || links == 0 || blocks.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    for (i, block) in blocks.into_iter().enumerate() {
        if i > 0 {
            lines.push(Line::new(String::new(), String::new()));
        }
        lines.extend(block);
    }
    Some(lines)
}

fn flush(blocks: &mut Vec<Vec<Line>>, pending: &mut Vec<&Node>, links: &mut usize) {
    if pending.is_empty() {
        return;
    }
    let (md, plain) = inline(pending, links);
    let lines: Vec<Line> = split_lines(&md, &plain)
        .into_iter()
        .map(|(md, plain)| Line::new(md, plain))
        .collect();
    if !lines.is_empty() {
        blocks.push(lines);
    }
    pending.clear();
}

fn walk<'a>(
    nodes: &'a [Node],
    blocks: &mut Vec<Vec<Line>>,
    pending: &mut Vec<&'a Node>,
    links: &mut usize,
    unsupported: &mut bool,
) {
    for child in nodes {
        let Some(tag) = child.tag() else {
            pending.push(child);
            continue;
        };
        if SKIP.contains(&tag) || tag == "meta" || tag == "link" {
            continue;
        }
        match tag {
            "table" => *unsupported = true,
            "ul" | "ol" => {
                flush(blocks, pending, links);
                let lines = render_list(child, 0, links);
                if !lines.is_empty() {
                    blocks.push(lines);
                }
            }
            "li" => {
                flush(blocks, pending, links);
                blocks.push(render_item(child, 0, "- ", links));
            }
            "hr" => {
                flush(blocks, pending, links);
                blocks.push(vec![Line::new("---".to_owned(), String::new())]);
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                flush(blocks, pending, links);
                let level = tag[1..].parse::<usize>().unwrap_or(1);
                let prefix = format!("{} ", "#".repeat(level));
                let children: Vec<&Node> = child.children().iter().collect();
                let (md, plain) = inline(&children, links);
                let lines: Vec<Line> = split_lines(&md, &plain)
                    .into_iter()
                    .map(|(md, plain)| Line {
                        md: format!("{prefix}{md}"),
                        plain,
                        list: false,
                        prefix: Some(prefix.clone()),
                    })
                    .collect();
                if !lines.is_empty() {
                    blocks.push(lines);
                }
            }
            "blockquote" => {
                flush(blocks, pending, links);
                let before = blocks.len();
                walk(child.children(), blocks, pending, links, unsupported);
                flush(blocks, pending, links);
                for block in &mut blocks[before..] {
                    for line in block.iter_mut() {
                        line.md = format!("> {}", line.md);
                        line.prefix = Some("> ".to_owned());
                    }
                }
            }
            _ if BLOCK.contains(&tag) => {
                flush(blocks, pending, links);
                walk(child.children(), blocks, pending, links, unsupported);
                flush(blocks, pending, links);
            }
            // A wrapper some apps put around the
            // whole fragment (`<b id="docs-internal-…">`)
            // holds blocks, not inline text.
            _ if child.children().iter().any(|c| {
                c.tag()
                    .is_some_and(|t| BLOCK.contains(&t) || matches!(t, "ul" | "ol" | "li"))
            }) =>
            {
                walk(child.children(), blocks, pending, links, unsupported);
            }
            _ => pending.push(child),
        }
    }
}

fn normalize(line: &str) -> String {
    let spaced = line.replace('\u{a0}', " ");
    let mut out = String::with_capacity(spaced.len());
    let mut in_run = false;
    for ch in spaced.chars() {
        if ch == ' ' || ch == '\t' {
            if !in_run {
                out.push(' ');
                in_run = true;
            }
        } else {
            out.push(ch);
            in_run = false;
        }
    }
    out.trim().to_owned()
}

/// The marker a copying app may write before a
/// list item in the plain flavor (v1
/// `PLAIN_MARKER`): stripped once, with the
/// whitespace that follows it.
fn strip_plain_marker(line: &str) -> &str {
    let trimmed = line.trim_start();
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    let rest = if (1..=9).contains(&digits) && trimmed[digits..].starts_with(['.', ')']) {
        &trimmed[digits + 1..]
    } else if trimmed.starts_with(['-', '•', '·', '▪', '◦', '*', '+', '–', '—']) {
        &trimmed[trimmed.chars().next().map_or(0, char::len_utf8)..]
    } else {
        return line;
    };
    strip_marker_space(rest).unwrap_or(line)
}

/// v1 `PLAIN_CHECKBOX`, likewise.
fn strip_plain_checkbox(line: &str) -> &str {
    let trimmed = line.trim_start();
    let rest = if trimmed.starts_with(['☐', '☑', '☒', '✓', '✔']) {
        &trimmed[trimmed.chars().next().map_or(0, char::len_utf8)..]
    } else if trimmed.starts_with('[')
        && trimmed[1..].starts_with([' ', 'x', 'X'])
        && trimmed[2..].starts_with(']')
    {
        &trimmed[3..]
    } else {
        return line;
    };
    strip_marker_space(rest).unwrap_or(line)
}

/// The `\s+` a marker must be followed by.
fn strip_marker_space(rest: &str) -> Option<&str> {
    let stripped = rest.trim_start();
    (stripped.len() < rest.len()).then_some(stripped)
}

fn matches(plain: &str, lines: &[Line]) -> bool {
    let plain_lines: Vec<String> = plain
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(normalize)
        .filter(|line| !line.is_empty())
        .collect();
    let rich_lines: Vec<&Line> = lines
        .iter()
        .filter(|line| !line.md.is_empty() || !line.plain.is_empty())
        .collect();
    if plain_lines.len() != rich_lines.len() {
        return false;
    }
    rich_lines
        .iter()
        .zip(&plain_lines)
        .all(|(line, candidate)| {
            let rich = normalize(&line.plain);
            if *candidate == rich {
                return true;
            }
            // The plain flavor carries the list marker
            // the rich text does not. Only that one
            // marker is skipped: a number or bullet
            // typed as content is in the rich text, so
            // it still has to be there after the skip.
            if line.list && normalize(strip_plain_checkbox(strip_plain_marker(candidate))) == rich {
                return true;
            }
            if let Some(prefix) = &line.prefix {
                let head = prefix.trim();
                if let Some(rest) = candidate.strip_prefix(head)
                    && normalize(rest) == rich
                {
                    return true;
                }
            }
            false
        })
}

/// v1's anchor precheck: /<a\s[^>]*href\s*=/i.
fn has_anchor_href(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut at = 0;
    while let Some(found) = lower[at..].find("<a") {
        let start = at + found + 2;
        if bytes.get(start).is_some_and(|b| b.is_ascii_whitespace()) {
            let tag_end = lower[start..]
                .find('>')
                .map_or(lower.len(), |end| start + end);
            let mut probe = start;
            while let Some(found) = lower[probe..tag_end].find("href") {
                let after = probe + found + 4;
                let mut eq = after;
                while eq < tag_end && bytes[eq].is_ascii_whitespace() {
                    eq += 1;
                }
                if bytes.get(eq) == Some(&b'=') {
                    return true;
                }
                probe = after;
            }
        }
        at = start;
    }
    false
}

/// The paste as Markdown with its links
/// restored, or `None` to paste the plain text
/// unchanged (no HTML flavor, no links, or the
/// two flavors disagree).
pub fn restore_pasted_links(plain: &str, html: Option<&str>) -> Option<String> {
    let html = html?;
    // v1 bounds JS string lengths (UTF-16 units).
    if plain.is_empty()
        || plain.chars().map(char::len_utf16).sum::<usize>() > 256 * 1024
        || html.chars().map(char::len_utf16).sum::<usize>() > 1024 * 1024
    {
        return None;
    }
    if !has_anchor_href(html) {
        return None;
    }
    let lines = render(&parse_html(html))?;
    if !matches(plain, &lines) {
        return None;
    }
    let markdown = lines
        .iter()
        .map(|line| line.md.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();
    if markdown.is_empty() || markdown == plain.trim() {
        return None;
    }
    Some(if plain.ends_with('\n') {
        format!("{markdown}\n")
    } else {
        markdown
    })
}

#[cfg(test)]
mod tests {
    use super::restore_pasted_links;

    // v1 `pasteRich.test.ts` cases, verbatim.
    #[test]
    fn numbered_list_keeps_links() {
        let plain = "1. Read the guide\n2. Ship it\n\nDetails are in the notes.";
        let html = "<ol><li>Read <a href=\"https://example.com/guide\">the guide</a></li><li>Ship it</li></ol><p>Details are in <a href=\"https://example.com/notes\">the notes</a>.</p>";
        assert_eq!(
            restore_pasted_links(plain, Some(html)).as_deref(),
            Some(
                "1. Read [the guide](https://example.com/guide)\n2. Ship it\n\nDetails are in [the notes](https://example.com/notes)."
            )
        );
    }

    #[test]
    fn bulleted_list_keeps_links() {
        let plain = "• Read the guide\n• Ship it\n\nDetails are in the notes.";
        let html = "<ul><li>Read <a href=\"https://example.com/guide\">the guide</a></li><li>Ship it</li></ul><p>Details are in <a href=\"https://example.com/notes\">the notes</a>.</p>";
        assert_eq!(
            restore_pasted_links(plain, Some(html)).as_deref(),
            Some(
                "- Read [the guide](https://example.com/guide)\n- Ship it\n\nDetails are in [the notes](https://example.com/notes)."
            )
        );
    }

    #[test]
    fn markers_not_doubled_and_missing_restored() {
        let html = "<ul><li>See <a href=\"https://example.com\">this</a></li></ul>";
        assert_eq!(
            restore_pasted_links("- See this", Some(html)).as_deref(),
            Some("- See [this](https://example.com)")
        );
        assert_eq!(
            restore_pasted_links("See this", Some(html)).as_deref(),
            Some("- See [this](https://example.com)")
        );
    }

    #[test]
    fn typed_number_not_eaten_as_marker() {
        let html =
            "<ol><li>1. first, see <a href=\"https://example.com\">this</a></li><li>done</li></ol>";
        assert_eq!(
            restore_pasted_links("1. 1. first, see this\n2. done", Some(html)).as_deref(),
            Some("1. 1. first, see [this](https://example.com)\n2. done")
        );
        assert_eq!(
            restore_pasted_links("1. first, see this\ndone", Some(html)).as_deref(),
            Some("1. 1. first, see [this](https://example.com)\n2. done")
        );
    }

    #[test]
    fn typed_bullet_not_eaten_as_marker() {
        let html = "<ul><li>• starred, see <a href=\"https://example.com\">this</a></li></ul>";
        assert_eq!(
            restore_pasted_links("• • starred, see this", Some(html)).as_deref(),
            Some("- • starred, see [this](https://example.com)")
        );
    }

    #[test]
    fn paste_without_lists_restores_links() {
        assert_eq!(
            restore_pasted_links(
                "Read the guide today.",
                Some("<p>Read <a href=\"https://example.com/guide\">the guide</a> today.</p>")
            )
            .as_deref(),
            Some("Read [the guide](https://example.com/guide) today.")
        );
    }

    #[test]
    fn plain_only_and_linkless_unchanged() {
        assert_eq!(restore_pasted_links("1. Read the guide", None), None);
        assert_eq!(
            restore_pasted_links(
                "1. Read the guide",
                Some("<ol><li>Read the guide</li></ol>")
            ),
            None
        );
        assert_eq!(
            restore_pasted_links("", Some("<p><a href=\"https://example.com\">x</a></p>")),
            None
        );
    }

    #[test]
    fn disagreeing_flavors_paste_plain() {
        let html = "<ol><li>Read <a href=\"https://example.com/guide\">the guide</a></li></ol><p>Other words.</p>";
        assert_eq!(
            restore_pasted_links("1. Read the guide\n\nDifferent words.", Some(html)),
            None
        );
        assert_eq!(
            restore_pasted_links("Something else entirely", Some(html)),
            None
        );
    }

    #[test]
    fn nested_lists_and_start_keep_structure() {
        let plain = "3. Outer\n   • Inner link\n4. Next";
        let html = "<ol start=\"3\"><li>Outer<ul><li>Inner <a href=\"https://example.com\">link</a></li></ul></li><li>Next</li></ol>";
        assert_eq!(
            restore_pasted_links(plain, Some(html)).as_deref(),
            Some("3. Outer\n   - Inner [link](https://example.com)\n4. Next")
        );
    }

    #[test]
    fn unsafe_targets_stay_plain() {
        assert_eq!(
            restore_pasted_links(
                "Click here",
                Some("<p>Click <a href=\"javascript:alert(1)\">here</a></p>")
            ),
            None
        );
        assert_eq!(
            restore_pasted_links(
                "Mail me",
                Some("<p>Mail <a href=\"mailto:ada@example.com\">me</a></p>")
            )
            .as_deref(),
            Some("Mail [me](mailto:ada@example.com)")
        );
    }

    #[test]
    fn entities_and_wrapped_markup_read_as_text() {
        let plain = "1. Fish & chips\n\nSee the menu";
        let html = "<meta charset=\"utf-8\"><b id=\"docs-internal-guid-x\"><ol><li><span>Fish &amp; chips</span></li></ol><p>See <a href=\"https://example.com/menu?a=1&amp;b=2\">the menu</a></p></b>";
        assert_eq!(
            restore_pasted_links(plain, Some(html)).as_deref(),
            Some("1. Fish & chips\n\nSee [the menu](https://example.com/menu?a=1&b=2)")
        );
    }
}

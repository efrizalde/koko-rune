//! Tagging Pals in regular threads, composer side
//! (v1 `fcd3d08` #2266: `composer/Completion.tsx`
//! Pal arm, `composer/store.ts`, `token-icons.ts`,
//! client `pals.ts`/`userInput.ts`/`composerTokens.ts`,
//! protocol `parse_pal_mention_path`): typing `@` in
//! a regular thread on a daemon advertising
//! `threads.pal_mentions.v1` lists that machine's
//! active Pals (Pals first, `@pal:`/`@pals:` narrows),
//! a pick inserts the `@"Name"` token and records the
//! structured reference beside the draft, and Send
//! carries the `mention` part (`koko://pal/<id>`)
//! plus the `pal_mentions` field, direct even while
//! the primary agent runs. Plain `@Name` text never
//! extracts. The transcript consultation row/popover
//! is the sibling lane's surface.
//!
//! Named deltas: the `@` list carries Pals only (the
//! other mention kinds have no Rune list yet, as with
//! skills), picked tokens paint as a chip row above
//! the editor plus the token text in the draft (no
//! inline chip editor here, skill-token precedent),
//! and references persist in their own app-root file
//! beside the draft text rather than inside it.

use serde_json::Value;

/// Daemon feature gating Pal tagging (v1
/// `FEATURE_THREAD_PAL_MENTIONS`).
pub const FEATURE: &str = "threads.pal_mentions.v1";

/// Mention path prefix (v1 `PAL_MENTION_PREFIX`).
pub const PREFIX: &str = "koko://pal/";

/// Filter chips in order (v1 `MENTION_KINDS`):
/// Pals first after All.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "inline token paint wires this next")
)]
pub const MENTION_KINDS: [&str; 9] = [
    "pal", "thread", "note", "task", "file", "folder", "project", "model", "plugin",
];

/// Chip label for a filter kind (v1
/// `MENTION_FILTER_LABEL`).
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "inline token paint wires this next")
)]
pub fn filter_label(kind: &str) -> &'static str {
    match kind {
        "all" => "All",
        "pal" => "Pals",
        "thread" => "Threads",
        "note" => "Notes",
        "task" => "Tasks",
        "file" => "Files",
        "folder" => "Folders",
        "project" => "Projects",
        "model" => "Models",
        "plugin" => "Plugins",
        _ => "",
    }
}

/// Rows a kind lists (v1 `MENTION_KIND_LIMIT`).
pub const KIND_LIMIT: usize = 20;

/// Recently mentioned Pals kept (v1
/// `MAX_RECENT_MENTIONS`).
pub const MAX_RECENT: usize = 20;

/// Whether the daemon supports tagging Pals in
/// regular threads (v1 `supportsThreadPalMentions`).
#[must_use]
pub fn supports(features: &[String]) -> bool {
    features.iter().any(|feature| feature == FEATURE)
}

/// The mention path for a Pal id (v1
/// `palMentionPath`).
#[must_use]
pub fn pal_mention_path(id: &str) -> String {
    format!("{PREFIX}{id}")
}

/// Parse a Pal mention path into its id, validated
/// as a UUID (protocol `parse_pal_mention_path`:
/// exact `koko://pal/` prefix, then a UUID — a
/// trailing slash, another scheme, or a non-UUID
/// tail is no mention). The id returns in
/// canonical hyphenated lowercase, as the protocol
/// `Uuid` prints.
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "inline token paint wires this next")
)]
pub fn parse_pal_mention_path(path: &str) -> Option<String> {
    let id = path.strip_prefix(PREFIX)?;
    canonical_uuid(id)
}

/// A UUID in hyphenated or simple form, canonical
/// hyphenated lowercase; anything else is `None`
/// (the forms `Uuid::parse_str` takes on the wire
/// here; braced/URN spellings never ride a mention
/// path, so they stay unparsed).
fn canonical_uuid(id: &str) -> Option<String> {
    let hex: String = if id.len() == 36 {
        let mut out = String::with_capacity(32);
        for (at, ch) in id.char_indices() {
            if matches!(at, 8 | 13 | 18 | 23) {
                if ch != '-' {
                    return None;
                }
            } else if ch.is_ascii_hexdigit() {
                out.push(ch.to_ascii_lowercase());
            } else {
                return None;
            }
        }
        out
    } else if id.len() == 32 && id.chars().all(|ch| ch.is_ascii_hexdigit()) {
        id.to_ascii_lowercase()
    } else {
        return None;
    };
    Some(format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    ))
}

/// Client-side mention parse (v1 `parseKokoMention`
/// Pal arm): any non-empty id after the prefix,
/// trimmed; the `koko://` scheme reads
/// case-insensitively. Extraction uses this, the
/// send field then keeps only UUID-valid ids so a
/// malformed pick can never fail the whole send.
fn parse_client_pal_id(path: &str) -> Option<String> {
    let normalized = if path.len() >= 7 && path[..7].eq_ignore_ascii_case("koko://") {
        format!("koko://{}", &path[7..])
    } else {
        path.to_owned()
    };
    let id = normalized.strip_prefix(PREFIX)?.trim();
    (!id.is_empty()).then(|| id.to_owned())
}

/// One structured Pal mention (v1
/// `ThreadPalMention`): the `pal_mentions` send
/// field's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub pal_id: String,
    pub display_name: String,
}

impl Mention {
    /// Wire row for `pal_mentions`.
    #[must_use]
    pub fn json(&self) -> Value {
        serde_json::json!({
            "pal_id": self.pal_id,
            "display_name": self.display_name,
        })
    }
}

/// v1 `mentionLabel`: whitespace collapsed, trimmed,
/// fallback when empty.
fn mention_label(value: &str, fallback: &str) -> String {
    let label = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if label.is_empty() {
        fallback.to_owned()
    } else {
        label
    }
}

/// The mention part for a Pal (v1 `palMentionPart`):
/// the chip reads as the Pal's name.
#[must_use]
pub fn pal_mention_part(id: &str, name: &str) -> Value {
    let label = mention_label(name, "Pal");
    serde_json::json!({
        "type": "mention",
        "name": label,
        "path": pal_mention_path(id),
        "display_name": label,
    })
}

/// Extract structured Pal mentions from content
/// parts, deduplicated by `pal_id` in
/// first-appearance order (v1 `extractPalMentions`).
/// Plain text `@Name` is never extracted.
#[must_use]
pub fn extract_pal_mentions(parts: &[Value]) -> Vec<Mention> {
    let mut out: Vec<Mention> = Vec::new();
    for part in parts {
        if part.get("type").and_then(Value::as_str) != Some("mention") {
            continue;
        }
        let Some(pal_id) = part
            .get("path")
            .and_then(Value::as_str)
            .and_then(parse_client_pal_id)
        else {
            continue;
        };
        if out.iter().any(|held| held.pal_id == pal_id) {
            continue;
        }
        let display_name = part
            .get("display_name")
            .and_then(Value::as_str)
            .or_else(|| part.get("name").and_then(Value::as_str))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("Pal")
            .to_owned();
        out.push(Mention {
            pal_id,
            display_name,
        });
    }
    out
}

/// The mentions a send may carry: extracted, then
/// UUID-validated (protocol `parse_pal_mention_path`
/// over each part's path), so the `pal_mentions`
/// field always deserializes on the daemon.
#[must_use]
pub fn sendable_mentions(parts: &[Value]) -> Vec<Mention> {
    extract_pal_mentions(parts)
        .into_iter()
        .filter_map(|mention| {
            canonical_uuid(&mention.pal_id).map(|pal_id| Mention {
                pal_id,
                display_name: mention.display_name,
            })
        })
        .collect()
}

/// A picked Pal mention in a draft: the `@"Name"`
/// token standing in the text and the wire part it
/// sends as (v1 `ComposerMentionReference`, Pal arm).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub token: String,
    pub pal_id: String,
    pub name: String,
}

impl Reference {
    /// The wire mention part.
    #[must_use]
    pub fn part(&self) -> Value {
        pal_mention_part(&self.pal_id, &self.name)
    }
}

/// `@"Code Reviewer"`: display text only; the part
/// carries the path on the wire (v1
/// `formatMentionReference`, JSON-quoted label).
#[must_use]
pub fn format_token(name: &str) -> String {
    let label = mention_label(name, "Untitled");
    let quoted = serde_json::to_string(&label).unwrap_or_else(|_| format!("\"{label}\""));
    format!("@{quoted}")
}

/// Pick a reference for a Pal (v1
/// `createComposerMentionReference`): reuse the
/// token of an earlier pick of the same Pal, and
/// never reuse a token that already stands for
/// another Pal (a same-named second Pal reads
/// `@"Name (2)"`).
#[must_use]
pub fn create_reference(id: &str, name: &str, existing: &[Reference]) -> Reference {
    if let Some(previous) = existing.iter().find(|held| held.pal_id == id) {
        return previous.clone();
    }
    let label = mention_label(name, "Pal");
    let mut token = format_token(&label);
    let mut index = 2;
    while existing.iter().any(|held| held.token == token) {
        token = format_token(&format!("{label} ({index})"));
        index += 1;
    }
    Reference {
        token,
        pal_id: id.to_owned(),
        name: label,
    }
}

/// Inline token kind for a mention path (v1
/// `mentionTokenKind` Pal arm; other kinds have no
/// Rune token yet and read as the plugin fallback).
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "inline token paint wires this next")
)]
pub fn token_kind(path: &str) -> &'static str {
    if parse_client_pal_id(path).is_some() {
        "pal"
    } else {
        "plugin"
    }
}

/// Token icon kind (v1 `tokenIcon` Pal arm: the
/// spark glyph).
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "inline token paint wires this next")
)]
pub fn token_icon_kind(kind: &str) -> &str {
    match kind {
        "pal" => "spark",
        other => other,
    }
}

/// The label an inline token paints (v1
/// `inlineTokenLabel` Pal arm): the quoted token
/// unwraps to the Pal's name.
#[must_use]
pub fn inline_token_label(kind: &str, text: &str) -> String {
    let body = text.strip_prefix('@').unwrap_or(text);
    if kind == "pal"
        && body.starts_with('"')
        && let Ok(label) = serde_json::from_str::<String>(body)
    {
        return label;
    }
    body.to_owned()
}

/// Fenced code ranges in draft text (v1
/// `fencedCodeRanges`, the common shape): a line
/// opening with up to three spaces then a run of
/// 3+ backticks/tildes; the closing fence carries
/// no info string. Tokens inside stay literal.
fn fenced_ranges(value: &str) -> Vec<(usize, usize)> {
    if !value.contains("```") && !value.contains("~~~") {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut open: Option<(usize, char, usize)> = None;
    let mut at = 0;
    loop {
        let line_end = value[at..].find('\n').map_or(value.len(), |off| at + off);
        let line = value[at..line_end]
            .strip_suffix('\r')
            .unwrap_or(&value[at..line_end]);
        let trimmed = line.strip_prefix("   ").unwrap_or(line);
        let trimmed = trimmed
            .strip_prefix("  ")
            .or_else(|| trimmed.strip_prefix(' '))
            .unwrap_or(trimmed);
        let fence = ['`', '~'].into_iter().find_map(|mark| {
            let run = trimmed.chars().take_while(|ch| *ch == mark).count();
            (run >= 3).then_some((mark, run, &trimmed[run..]))
        });
        if let Some((mark, run, info)) = fence {
            match open {
                Some((start, open_mark, open_run)) => {
                    if mark == open_mark && run >= open_run && info.trim().is_empty() {
                        ranges.push((start, at + line.len()));
                        open = None;
                    }
                }
                None => {
                    if mark == '~' || !info.contains('`') {
                        open = Some((at, mark, run));
                    }
                }
            }
        }
        if line_end >= value.len() {
            break;
        }
        at = line_end + 1;
    }
    if let Some((start, _, _)) = open {
        ranges.push((start, value.len()));
    }
    ranges
}

/// What may stand before a token (v1 `TOKEN_BEFORE`):
/// start, whitespace, full-width punctuation, an
/// opening bracket or a quote.
fn token_before(text: &str, at: usize) -> bool {
    at == 0
        || text[..at].chars().next_back().is_some_and(|ch| {
            ch.is_whitespace()
                || "，。．、；：？！｡､([{（［｛【「『《〈〔〖〘〚｟\"'“‘".contains(ch)
        })
}

/// What may end a token (v1 `TOKEN_AFTER`):
/// whitespace, sentence punctuation, a closing
/// bracket or quote, or the end.
fn token_after(text: &str, at: usize) -> bool {
    at >= text.len()
        || text[at..].chars().next().is_some_and(|ch| {
            ch.is_whitespace()
                || ",.;:!?，。．、；：？！｡､)]}）］｝】」』》〉〕〗〙〛｠\"'”’".contains(ch)
        })
}

/// Token occurrences in `text` that send as parts:
/// boundary-checked, outside fenced code, a token
/// two different picks share stays plain text (v1
/// `structuredTokens` mention arm).
fn token_hits(text: &str, references: &[Reference]) -> Vec<(usize, usize, Reference)> {
    let fences = fenced_ranges(text);
    let mut hits = Vec::new();
    for reference in references {
        let shared = references
            .iter()
            .any(|other| other.token == reference.token && other.pal_id != reference.pal_id);
        if shared || reference.token.is_empty() {
            continue;
        }
        for (at, _) in text.match_indices(&reference.token) {
            let end = at + reference.token.len();
            if token_before(text, at)
                && token_after(text, end)
                && !fences
                    .iter()
                    .any(|(start, stop)| at < *stop && end > *start)
            {
                hits.push((at, end, reference.clone()));
            }
        }
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut kept: Vec<(usize, usize, Reference)> = Vec::new();
    for hit in hits {
        if kept.last().is_none_or(|last| hit.0 >= last.1) {
            kept.push(hit);
        }
    }
    kept
}

/// Turn picked Pal tokens into wire parts in place
/// (v1 `buildStructuredTextParts` mention arm):
/// text runs and mention parts in order, adjacent
/// text merged. No token standing = one text part
/// (or none for empty text).
#[must_use]
pub fn structured_parts(text: &str, references: &[Reference]) -> Vec<Value> {
    let value = text.trim();
    if value.is_empty() {
        return Vec::new();
    }
    let hits = token_hits(value, references);
    if hits.is_empty() {
        return vec![serde_json::json!({ "type": "text", "text": value })];
    }
    let mut parts: Vec<Value> = Vec::new();
    fn push_text(parts: &mut Vec<Value>, run: &str) {
        if run.is_empty() {
            return;
        }
        if let Some(last) = parts.last_mut()
            && last.get("type").and_then(Value::as_str) == Some("text")
            && let Some(held) = last.get("text").and_then(Value::as_str).map(str::to_owned)
        {
            last["text"] = Value::String(format!("{held}{run}"));
            return;
        }
        parts.push(serde_json::json!({ "type": "text", "text": run }));
    }
    let mut last = 0;
    for (start, end, reference) in hits {
        push_text(&mut parts, &value[last..start]);
        parts.push(reference.part());
        last = end;
    }
    push_text(&mut parts, &value[last..]);
    parts
}

/// References whose token still stands in the draft
/// (the chip row's active picks; a deleted token
/// drops its chip and its mention).
#[must_use]
pub fn active_references(text: &str, references: &[Reference]) -> Vec<Reference> {
    let hits = token_hits(text, references);
    let mut out: Vec<Reference> = Vec::new();
    for (_, _, reference) in hits {
        if !out.iter().any(|held| held.pal_id == reference.pal_id) {
            out.push(reference);
        }
    }
    out
}

/// The `@` trigger at the caret (v1
/// `mentionAtCaret`): `@` must begin a token, so an
/// email never opens the picker; spaces stay in the
/// query only while `continuation` names this same
/// `@` (the picker was already open there and a
/// multi-word name is being typed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub start: usize,
    pub query: String,
}

impl Trigger {
    /// Dismissal identity (v1 `menuKey`).
    #[must_use]
    pub fn menu_key(&self) -> String {
        format!("@{}", self.start)
    }
}

const FULLWIDTH: &str = "，。．、；：？！｡､";
const TRIGGER_BEFORE: &str = "，。．、；：？！｡､([{（［｛【「『《〈〔〖〘〚｟";

#[must_use]
pub fn mention_at_caret(text: &str, caret: usize, continuation: Option<usize>) -> Option<Trigger> {
    let mut caret = caret.min(text.len());
    while caret > 0 && !text.is_char_boundary(caret) {
        caret -= 1;
    }
    let before = &text[..caret];
    let at = before.rfind('@')?;
    if at > 0 {
        let prev = before[..at].chars().next_back()?;
        if !prev.is_whitespace() && !TRIGGER_BEFORE.contains(prev) {
            return None;
        }
    }
    let query = &before[at + 1..];
    let query_ends = query
        .chars()
        .any(|ch| ch.is_whitespace() || FULLWIDTH.contains(ch));
    if !query_ends {
        return Some(Trigger {
            start: at,
            query: query.to_owned(),
        });
    }
    // Spaced continuation: single spaces between
    // words, one trailing space, no sigils inside.
    let spaced = continuation == Some(at)
        && !query.starts_with(char::is_whitespace)
        && !query.contains("  ")
        && query
            .chars()
            .all(|ch| !matches!(ch, '$' | '@' | '#') && !FULLWIDTH.contains(ch));
    spaced.then(|| Trigger {
        start: at,
        query: query.to_owned(),
    })
}

/// The open picker's spaced-query continuation
/// (v1 `MentionContinuation`, #2437): the `@` that
/// opened it, the end of its active query, and the
/// draft snapshot both were recorded against.
/// Byte offsets here, UTF-16 units in v1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuation {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// Carry an open picker's continuation across one
/// edit inside its query or caret movement within
/// `[start + 1, end]` (v1
/// `advanceMentionContinuation`): moving the caret
/// past the query into existing prose, editing
/// outside the query, or touching the `@` itself
/// ends it, so an old `@` never swallows later
/// words.
#[must_use]
pub fn advance_continuation(
    prev: Option<&Continuation>,
    text: &str,
    caret: usize,
) -> Option<Continuation> {
    let prev = prev?;
    let mut at = caret.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    if text == prev.text {
        return (at > prev.start && at <= prev.end).then(|| prev.clone());
    }
    let mut edit_start = 0;
    for ((held_at, held), (_, next)) in prev.text.char_indices().zip(text.char_indices()) {
        if held != next {
            break;
        }
        edit_start = held_at + held.len_utf8();
    }
    let mut suffix = 0;
    for ((held_at, held), (next_at, next)) in prev
        .text
        .char_indices()
        .rev()
        .zip(text.char_indices().rev())
    {
        if held != next || held_at < edit_start || next_at < edit_start {
            break;
        }
        suffix += held.len_utf8();
    }
    let old_end = prev.text.len() - suffix;
    if edit_start <= prev.start || old_end > prev.end {
        return None;
    }
    let end = prev.end + text.len() - prev.text.len();
    if at <= prev.start || at > end {
        return None;
    }
    Some(Continuation {
        start: prev.start,
        end,
        text: text.to_owned(),
    })
}

/// A spaced query that matched nothing is dead:
/// the picker closes at once instead of searching
/// every word typed after it (v1
/// `deadSpacedMention`, #2437; cb24643 unmounts it
/// without the exit animation). v1 also requires
/// not-loading and not-attachments-only; the Rune
/// Pal list is local (never loading) and carries
/// no attachment rows, so neither arm exists here.
#[must_use]
pub fn dead_spaced_mention(query: &str, term: &str, items: usize) -> bool {
    query.ends_with(' ') && !term.is_empty() && items == 0
}

/// A typed `@pal:`/`@pals:` prefix (v1
/// `parseMentionQuery` Pal arm): the kind and the
/// term after it; any other query searches as-is.
/// Other kinds' prefixes parse too, so `@note:x`
/// never lists Pals for "note:x".
#[must_use]
pub fn parse_query(query: &str) -> (Option<&'static str>, String) {
    let prefix_len = query
        .chars()
        .take_while(|ch| ch.is_ascii_alphabetic())
        .map(char::len_utf8)
        .sum::<usize>();
    if prefix_len > 0 && query[prefix_len..].starts_with(':') {
        let word = query[..prefix_len].to_ascii_lowercase();
        let kind = match word.as_str() {
            "pal" | "pals" => Some("pal"),
            "thread" | "threads" => Some("thread"),
            "note" | "notes" => Some("note"),
            "task" | "tasks" => Some("task"),
            "file" | "files" => Some("file"),
            "folder" | "folders" => Some("folder"),
            "project" | "projects" => Some("project"),
            "model" | "models" => Some("model"),
            "plugin" | "plugins" => Some("plugin"),
            _ => None,
        };
        if let Some(kind) = kind {
            return (Some(kind), query[prefix_len + 1..].trim().to_owned());
        }
    }
    (None, query.trim().to_owned())
}

/// One Pal as the picker ranks it (the fields v1
/// `rankMentionPals` reads).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub active: bool,
    pub hidden: bool,
    pub pinned: bool,
    pub last_activity_at: String,
}

fn in_order(haystack: &str, needle: &str) -> bool {
    let mut chars = haystack.chars();
    needle
        .chars()
        .all(|want| chars.by_ref().any(|ch| ch == want))
}

fn word_start(haystack: &str, needle: &str) -> bool {
    let mut from = 0;
    while let Some(offset) = haystack[from..].find(needle) {
        let hit = from + offset;
        if hit == 0
            || haystack[..hit]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_whitespace() || matches!(ch, '-' | '_' | '/'))
        {
            return true;
        }
        from = hit + needle.len().max(1);
    }
    false
}

/// Match score, lower better (v1
/// `mentionMatchScore`): name exact 0, prefix 1,
/// word-start 2, substring 4, in-order 10;
/// description word-start 3, substring 5.
fn match_score(pal: &PalRow, query: &str) -> Option<u32> {
    if query.is_empty() {
        return Some(0);
    }
    let name = pal.name.to_lowercase();
    let desc = pal.description.to_lowercase();
    let mut best = if name == query {
        Some(0)
    } else if name.starts_with(query) {
        Some(1)
    } else if word_start(&name, query) {
        Some(2)
    } else if name.contains(query) {
        Some(4)
    } else if in_order(&name, query) {
        Some(10)
    } else {
        None
    };
    if !desc.is_empty() {
        let desc_score = if word_start(&desc, query) {
            Some(3)
        } else if desc.contains(query) {
            Some(5)
        } else {
            None
        };
        if let Some(score) = desc_score
            && best.is_none_or(|held| score < held)
        {
            best = Some(score);
        }
    }
    best
}

/// Rank active Pals for the `@` picker (v1
/// `rankMentionPals`): hidden Pals stay out until a
/// query names them, ties break by recency, pinned,
/// latest activity, then name.
#[must_use]
pub fn rank_pals(pals: &[PalRow], query: &str, recent_ids: &[String], limit: usize) -> Vec<PalRow> {
    let query = query.trim().to_lowercase();
    if limit == 0 {
        return Vec::new();
    }
    let mut scored: Vec<(u32, usize, PalRow)> = pals
        .iter()
        .filter(|pal| pal.active && !(pal.hidden && query.is_empty()))
        .filter_map(|pal| {
            match_score(pal, &query).map(|score| {
                let recent = recent_ids
                    .iter()
                    .position(|id| id == &pal.id)
                    .unwrap_or(usize::MAX);
                (score, recent, pal.clone())
            })
        })
        .collect();
    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(b.2.pinned.cmp(&a.2.pinned))
            .then(b.2.last_activity_at.cmp(&a.2.last_activity_at))
            .then_with(|| a.2.name.to_lowercase().cmp(&b.2.name.to_lowercase()))
    });
    scored.truncate(limit);
    scored.into_iter().map(|(_, _, pal)| pal).collect()
}

/// Record ids as recently mentioned, MRU first,
/// capped (v1 `recordPalMentions`). True when the
/// list changed.
pub fn record_recent(recent: &mut Vec<String>, ids: &[String]) -> bool {
    if ids.is_empty() {
        return false;
    }
    let mut next: Vec<String> = Vec::new();
    for id in ids.iter().chain(recent.iter()) {
        if !id.is_empty() && !next.contains(id) {
            next.push(id.clone());
        }
    }
    next.truncate(MAX_RECENT);
    if next == *recent {
        return false;
    }
    *recent = next;
    true
}

/// Composer-side Pal mention state: references by
/// draft key (`thread:<id>` / `free`, the drafts
/// keys), the recent-mention MRU, the dismissed
/// trigger, the highlight, and the `@` a spaced
/// query continues from.
#[derive(Debug, Default)]
pub struct Composer {
    pub refs: Vec<(String, Vec<Reference>)>,
    pub recent: Vec<String>,
    /// Recent list read from disk (live only; seeded
    /// scenes never read or write the real file).
    pub recent_loaded: bool,
    /// References read from disk (live only).
    pub refs_loaded: bool,
    pub dismissed: Option<String>,
    pub sel_sig: String,
    pub sel_index: usize,
    /// The open picker's spaced-query continuation,
    /// so a multi-word query keeps it open only
    /// while the caret and edits stay inside it
    /// (v1 `mentionContinuation`, #2437).
    pub continuation: Option<Continuation>,
    /// Picks waiting for their thread's composer to
    /// show (v1 `waitingChips`): (thread id, pal id,
    /// name), applied by poll when it does.
    pub waiting: Vec<(String, String, String)>,
}

impl Composer {
    /// References held for one draft key.
    #[must_use]
    pub fn refs_for(&self, key: &str) -> &[Reference] {
        self.refs
            .iter()
            .find(|(held, _)| held == key)
            .map_or(&[], |(_, refs)| refs.as_slice())
    }

    /// Hold a pick under its draft key, replacing an
    /// earlier pick of the same Pal (v1
    /// `setMentionRefs` filter-then-push).
    pub fn hold(&mut self, key: &str, reference: Reference) {
        if !self.refs.iter().any(|(held, _)| held == key) {
            self.refs.push((key.to_owned(), Vec::new()));
        }
        let Some((_, entry)) = self.refs.iter_mut().find(|(held, _)| held == key) else {
            return;
        };
        entry.retain(|held| held.pal_id != reference.pal_id);
        entry.push(reference);
    }

    /// Highlighted row for a list signature.
    #[must_use]
    pub fn index(&self, sig: &str, len: usize) -> usize {
        if len == 0 {
            0
        } else if self.sel_sig == sig {
            self.sel_index.min(len - 1)
        } else {
            0
        }
    }
}

/// Recent-mentions file (v1 localStorage
/// `koko.pals.recent_mentions`; ours in the app
/// root, pals-order precedent).
fn recent_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("pal-recent-mentions.json")
}

/// v1 `loadRecentMentions`: a JSON array of ids,
/// anything else reads as none, capped.
fn load_recent_at(path: &std::path::Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    let mut ids: Vec<String> = value
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    ids.truncate(MAX_RECENT);
    ids
}

/// Tmp file + rename, best effort (v1 `save`).
fn save_recent_at(path: &std::path::Path, recent: &[String]) {
    if let Some(parent) = path.parent() {
        drop(std::fs::create_dir_all(parent));
    }
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, serde_json::json!(recent).to_string()).is_ok() {
        drop(std::fs::rename(&tmp, path));
    }
}

impl Composer {
    /// Load the MRU once, live only.
    pub fn load_recent(&mut self) {
        if !self.recent_loaded {
            self.recent_loaded = true;
            let loaded = load_recent_at(&recent_path());
            if self.recent.is_empty() {
                self.recent = loaded;
            }
        }
    }

    /// Persist the MRU after a record, live only.
    pub fn save_recent(&self) {
        if self.recent_loaded {
            save_recent_at(&recent_path(), &self.recent);
        }
    }
}

/// References file: draft key → picked references,
/// so a token in a restored draft still sends as
/// its mention part after a restart.
fn refs_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("pal-mention-refs.json")
}

fn refs_json(refs: &[(String, Vec<Reference>)]) -> Value {
    Value::Array(
        refs.iter()
            .filter(|(_, held)| !held.is_empty())
            .map(|(key, held)| {
                serde_json::json!({
                    "key": key,
                    "refs": held.iter().map(|reference| serde_json::json!({
                        "token": reference.token,
                        "pal_id": reference.pal_id,
                        "name": reference.name,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

fn parse_refs(value: &Value) -> Vec<(String, Vec<Reference>)> {
    let mut out = Vec::new();
    for row in value.as_array().into_iter().flatten() {
        let Some(key) = row
            .get("key")
            .and_then(Value::as_str)
            .filter(|k| !k.is_empty())
        else {
            continue;
        };
        let refs: Vec<Reference> = row
            .get("refs")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|held| {
                        let token = held.get("token").and_then(Value::as_str)?;
                        let pal_id = held.get("pal_id").and_then(Value::as_str)?;
                        let name = held.get("name").and_then(Value::as_str)?;
                        (!token.is_empty() && !pal_id.is_empty()).then(|| Reference {
                            token: token.to_owned(),
                            pal_id: pal_id.to_owned(),
                            name: name.to_owned(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !refs.is_empty() {
            out.push((key.to_owned(), refs));
        }
    }
    out
}

impl Composer {
    /// Load references once, live only; picks made
    /// before the load keep their draft keys.
    pub fn load_refs(&mut self) {
        if self.refs_loaded {
            return;
        }
        self.refs_loaded = true;
        let Ok(text) = std::fs::read_to_string(refs_path()) else {
            return;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            return;
        };
        for (key, refs) in parse_refs(&value) {
            if !self.refs.iter().any(|(held, _)| held == &key) {
                self.refs.push((key, refs));
            }
        }
    }

    /// Persist references after a pick, live only.
    pub fn save_refs(&self) {
        if !self.refs_loaded {
            return;
        }
        let path = refs_path();
        if let Some(parent) = path.parent() {
            drop(std::fs::create_dir_all(parent));
        }
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, refs_json(&self.refs).to_string()).is_ok() {
            drop(std::fs::rename(&tmp, &path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pal(id: &str, name: &str, description: &str) -> PalRow {
        PalRow {
            id: id.to_owned(),
            name: name.to_owned(),
            description: description.to_owned(),
            active: true,
            hidden: false,
            pinned: false,
            last_activity_at: "2026-10-25T10:00:00.000Z".to_owned(),
        }
    }

    // v1 palMentions.test.ts: picker defines Pals
    // first after All, @pal:/@pals: prefixes.
    #[test]
    fn picker_kinds_and_prefixes() {
        assert_eq!(MENTION_KINDS[0], "pal");
        assert_eq!(filter_label("pal"), "Pals");
        assert_eq!(parse_query("pal:rev"), (Some("pal"), "rev".to_owned()));
        assert_eq!(parse_query("pals:plan"), (Some("pal"), "plan".to_owned()));
        assert_eq!(parse_query("note:x"), (Some("note"), "x".to_owned()));
        assert_eq!(parse_query("rev"), (None, "rev".to_owned()));
    }

    // v1 palMentions.test.ts: token helpers
    // recognize Pal mentions, unwrap quoted labels.
    #[test]
    fn token_helpers_recognize_pal_mentions() {
        let part = pal_mention_part("pal-1", "Code Reviewer");
        assert_eq!(part["path"], "koko://pal/pal-1");
        assert_eq!(
            parse_client_pal_id("koko://pal/pal-1").as_deref(),
            Some("pal-1")
        );
        assert_eq!(token_kind("koko://pal/pal-1"), "pal");
        let reference = create_reference("pal-1", "Code Reviewer", &[]);
        assert_eq!(inline_token_label("pal", &reference.token), "Code Reviewer");
        assert_eq!(token_icon_kind("pal"), "spark");
        // A same-named second Pal never shares a token.
        let second = create_reference("pal-2", "Code Reviewer", std::slice::from_ref(&reference));
        assert_eq!(second.token, "@\"Code Reviewer (2)\"");
        assert_eq!(
            create_reference("pal-1", "Renamed", std::slice::from_ref(&reference)),
            reference
        );
    }

    // Protocol mention_tests: prefix + UUID
    // validation.
    #[test]
    fn parse_pal_mention_path_validates_prefix_and_uuid() {
        let id = "01950000-0000-7000-8000-000000000042";
        assert_eq!(
            parse_pal_mention_path(&pal_mention_path(id)).as_deref(),
            Some(id)
        );
        assert_eq!(
            parse_pal_mention_path(&format!("koko://pal/{id}")).as_deref(),
            Some(id)
        );
        assert_eq!(parse_pal_mention_path(&format!("koko://pal/{id}/")), None);
        assert_eq!(parse_pal_mention_path("koko://pal/not-a-uuid"), None);
        assert_eq!(parse_pal_mention_path("koko://pal/"), None);
        assert_eq!(parse_pal_mention_path(&format!("https://pal/{id}")), None);
        assert_eq!(parse_pal_mention_path(id), None);
    }

    // v1 palMentions.test.ts: capability gating and
    // MRU ranking.
    #[test]
    fn capability_gating_and_mru_ranking() {
        assert!(!supports(&[]));
        assert!(supports(&[FEATURE.to_owned()]));

        let a = pal("p-a", "Alpha Reviewer", "Reviews code");
        let b = pal("p-b", "Beta Reviewer", "Reviews code");
        let mut inactive = pal("p-c", "Charlie Reviewer", "Reviews code");
        inactive.active = false;
        let mut hidden = pal("p-d", "Delta Reviewer", "Reviews code");
        hidden.hidden = true;
        let pals = vec![a, b, inactive, hidden];
        let recent = vec!["p-b".to_owned()];
        let ids = |rows: Vec<PalRow>| rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>();
        // Without a query, hidden and paused stay
        // out; the recent Pal ranks first on ties.
        assert_eq!(
            ids(rank_pals(&pals, "", &recent, KIND_LIMIT)),
            ["p-b", "p-a"]
        );
        // Equal match score boosts the recent Pal;
        // the hidden Pal joins once named.
        assert_eq!(
            ids(rank_pals(&pals, "reviewer", &recent, KIND_LIMIT)),
            ["p-b", "p-a", "p-d"]
        );
    }

    // v1 palMentions.test.ts: structured extraction
    // includes picked Pals, ignores plain @Name.
    #[test]
    fn structured_extraction_includes_picked_ignores_plain() {
        let reference = create_reference("p-1", "Reviewer", &[]);
        let text = format!("Ask {} and ignore @Reviewer", reference.token);
        let parts = structured_parts(&text, &[reference]);
        assert_eq!(
            extract_pal_mentions(&parts),
            [Mention {
                pal_id: "p-1".to_owned(),
                display_name: "Reviewer".to_owned(),
            }]
        );
        assert!(extract_pal_mentions(&structured_parts("Plain @Reviewer only", &[])).is_empty());
        // A token inside fenced code stays literal.
        let reference = create_reference("p-1", "Reviewer", &[]);
        let fenced = format!("```\n{}\n```", reference.token);
        assert!(extract_pal_mentions(&structured_parts(&fenced, &[reference])).is_empty());
        // The send field keeps only UUID-valid ids.
        assert!(sendable_mentions(&parts).is_empty());
        let uuid = "01950000-0000-7000-8000-000000000042";
        let reference = create_reference(uuid, "Reviewer", &[]);
        let parts = structured_parts(&format!("{} review", reference.token), &[reference]);
        assert_eq!(sendable_mentions(&parts)[0].pal_id, uuid);
    }

    #[test]
    fn trigger_rules_match_v1() {
        assert_eq!(
            mention_at_caret("hi @rev", 7, None),
            Some(Trigger {
                start: 3,
                query: "rev".to_owned(),
            })
        );
        assert_eq!(mention_at_caret("mail a@b", 8, None), None);
        // Spaced names continue only from the open @.
        assert_eq!(mention_at_caret("@Code Rev", 9, None), None);
        assert_eq!(
            mention_at_caret("@Code Rev", 9, Some(0)).map(|t| t.query),
            Some("Code Rev".to_owned())
        );
        assert_eq!(mention_at_caret("@Code  Rev", 10, Some(0)), None);
    }

    // v1 composerMentions.test.ts
    // advanceMentionContinuation (#2437): multi-word
    // edits inside the query carry it; caret or edit
    // leaving the query ends it.
    #[test]
    fn continuation_advances_inside_query_only() {
        let start = Continuation {
            start: 4,
            end: 8,
            text: "see @Rel".to_owned(),
        };
        let typed = advance_continuation(Some(&start), "see @Release", 12).expect("typed");
        assert_eq!(
            typed,
            Continuation {
                start: 4,
                end: 12,
                text: "see @Release".to_owned(),
            }
        );
        let spaced = advance_continuation(Some(&typed), "see @Release ", 13).expect("spaced");
        let multi =
            advance_continuation(Some(&spaced), "see @Release notes", 18).expect("multi-word");
        assert_eq!(multi.end, 18);
        // Inserting a word mid-query and backspacing
        // both stay alive.
        let mid = advance_continuation(Some(&multi), "see @Release draft notes", 18)
            .expect("mid-query edit");
        assert_eq!(mid.end, 24);
        let back = advance_continuation(Some(&spaced), "see @Release", 12).expect("backspace");
        assert_eq!(back.end, 12);
        // Caret past the query into prose, or onto /
        // before the `@`, closes it.
        let sentence = Continuation {
            start: 0,
            end: 4,
            text: "@foo what can you learn".to_owned(),
        };
        assert_eq!(
            advance_continuation(Some(&sentence), &sentence.text, 4),
            Some(sentence.clone())
        );
        assert_eq!(
            advance_continuation(Some(&sentence), &sentence.text, 5),
            None
        );
        assert_eq!(
            advance_continuation(Some(&sentence), &sentence.text, sentence.text.len()),
            None
        );
        assert_eq!(advance_continuation(Some(&multi), &multi.text, 4), None);
        assert_eq!(advance_continuation(Some(&multi), &multi.text, 2), None);
        // Editing before the `@`, after `end`, or
        // deleting the `@` closes it.
        assert_eq!(
            advance_continuation(Some(&sentence), "hey @foo what can you learn", 8),
            None
        );
        assert_eq!(
            advance_continuation(Some(&sentence), "@foo what can you learn!", 4),
            None
        );
        assert_eq!(advance_continuation(Some(&start), "see Rel", 7), None);
        // A caret past the text clamps, not drops.
        assert_eq!(
            advance_continuation(Some(&spaced), "see @Release", 13).map(|held| held.end),
            Some(12)
        );
        assert_eq!(advance_continuation(None, "@Release", 8), None);
    }

    // v1 `deadSpacedMention` (#2437) + cb24643: a
    // trailing space after a term with no matches
    // closes at once; matches, no term, or no
    // trailing space keep the picker up.
    #[test]
    fn dead_spaced_mention_closes_only_on_empty_term_space() {
        assert!(dead_spaced_mention("zzz ", "zzz", 0));
        assert!(dead_spaced_mention("pal:zzz ", "zzz", 0));
        assert!(!dead_spaced_mention("zzz ", "zzz", 2));
        assert!(!dead_spaced_mention("zzz", "zzz", 0));
        assert!(!dead_spaced_mention("pal: ", "", 0));
        assert!(!dead_spaced_mention("", "", 0));
    }

    #[test]
    fn recent_mru_caps_and_dedupes() {
        let mut recent = Vec::new();
        assert!(record_recent(&mut recent, &["a".into(), "b".into()]));
        assert_eq!(recent, ["a", "b"]);
        assert!(record_recent(&mut recent, &["b".into()]));
        assert_eq!(recent, ["b", "a"]);
        assert!(!record_recent(&mut recent, &["b".into()]));
        let many: Vec<String> = (0..25).map(|i| format!("p{i}")).collect();
        record_recent(&mut recent, &many);
        assert_eq!(recent.len(), MAX_RECENT);
        assert_eq!(recent[0], "p0");
    }
}

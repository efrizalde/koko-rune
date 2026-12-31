//! Terminal citation chips (v1 #104,
//! `composer/quotes.ts` + `secretCatcher.ts` at
//! `49fe014`): a terminal selection staged in the
//! thread's draft as a chip with the explain/fix ask
//! preset as its comment. Nothing is sent and nothing
//! runs; on send the chip serializes ahead of the
//! user's words, attributed and blockquoted, so the
//! selection cannot pass as a fresh instruction.
//! A selection that looks like it holds a secret is
//! held back until the person says so
//! (`crate::secret`). Staged chips persist with
//! their thread's draft across restarts (v1
//! `composer/drafts.ts`: citation chips ride the
//! stored draft), in own-KokoRune
//! `composer-quotes.json`; seeded scenes never
//! read or write it.

/// The longest selection a chip keeps (v1
/// `MAX_QUOTE_CHARS`, counted in UTF-16 units as
/// v1's JS strings count).
pub const MAX_QUOTE_CHARS: usize = 4000;
/// Chips one draft may hold (v1 `MAX_QUOTES`).
pub const MAX_QUOTES: usize = 8;

/// What the person wants from the selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Explain this output.
    Explain,
    /// Suggest a corrected command.
    Fix,
}

impl Intent {
    /// The ask preset staged as the chip's comment
    /// (v1 `TERMINAL_ASK`), editable before sending.
    pub fn ask(self) -> &'static str {
        match self {
            Self::Explain => {
                "Explain this terminal output: what happened, and what I should do next."
            }
            Self::Fix => {
                "Suggest a corrected command for this. Reply with the single corrected command in a ```sh fenced block, then a one-line reason. I will insert it at my prompt, review it, and run it myself; do not run anything."
            }
        }
    }

    /// Toast verb (v1 `stageAsk`).
    pub fn verb(self) -> &'static str {
        match self {
            Self::Explain => "Explain",
            Self::Fix => "Fix",
        }
    }
}

/// Where a chip's words came from (v1 `Quote`):
/// a terminal selection, or an assistant message
/// (the Pal Heartbeat Reply, 44e1640 #2447).
/// File/side quotes are not ported surfaces yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Source {
    /// Terminal selection (v1 `terminal` source).
    #[default]
    Terminal,
    /// Assistant message (v1 `role: 'assistant'`).
    Message,
}

/// One staged selection (v1 `Quote`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalQuote {
    /// Chip identity (composer-local).
    pub id: u64,
    /// Thread whose draft holds the chip.
    pub thread_id: String,
    /// The selection, trimmed and capped.
    pub text: String,
    /// The selection ran past the cap and was cut.
    pub truncated: bool,
    /// The user's words about the quote (the ask
    /// preset until edited); sent after it, outside
    /// the blockquote.
    pub comment: String,
    /// Explain or fix.
    pub intent: Intent,
    /// Where it ran.
    pub cwd: String,
    /// Last recorded command in that terminal
    /// (masked display form), when history has one.
    pub command: Option<String>,
    /// That command's exit code, when known.
    pub exit_code: Option<i32>,
    /// UTF-16 units cut by the cap; 0 when it fit.
    pub omitted: usize,
    /// Chip face expanded to the full selection
    /// (v1 QuoteChip local state).
    pub expanded: bool,
    /// Terminal or assistant-message source.
    pub source: Source,
    /// Source message id (v1 `Quote.id` for a
    /// message quote; empty for terminal chips).
    /// Re-quoting the same message merges (v1
    /// `mergeQuote` same-id leg).
    pub source_id: String,
}

/// UTF-16 length, v1's `String.length`.
fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Text cut at the cap, whole characters only
/// (v1 `capQuoteChars`): a character straddling
/// the cap is left out whole, then trailing
/// whitespace goes.
fn cap_chars(text: &str) -> String {
    if utf16_len(text) <= MAX_QUOTE_CHARS {
        return text.to_owned();
    }
    let mut units = 0;
    let mut end = 0;
    for (at, ch) in text.char_indices() {
        if units + ch.len_utf16() > MAX_QUOTE_CHARS {
            break;
        }
        units += ch.len_utf16();
        end = at + ch.len_utf8();
    }
    text[..end].trim_end().to_owned()
}

/// A terminal selection as a chip (v1
/// `makeTerminalQuote`): capped with the omitted
/// count kept, ask preset as the comment. A blank
/// selection makes no chip.
pub fn make_terminal_quote(
    id: u64,
    thread_id: String,
    intent: Intent,
    cwd: String,
    command: Option<String>,
    exit_code: Option<i32>,
    selected: &str,
) -> Option<TerminalQuote> {
    let trimmed = selected.trim();
    if trimmed.is_empty() {
        return None;
    }
    let text = cap_chars(trimmed);
    if text.is_empty() {
        return None;
    }
    let truncated = utf16_len(trimmed) > MAX_QUOTE_CHARS;
    Some(TerminalQuote {
        id,
        thread_id,
        omitted: if truncated {
            utf16_len(trimmed) - utf16_len(&text)
        } else {
            0
        },
        text,
        truncated,
        comment: intent.ask().to_owned(),
        intent,
        cwd,
        command,
        exit_code,
        expanded: false,
        source: Source::Terminal,
        source_id: String::new(),
    })
}

/// An assistant message as a chip (v1 `makeQuote`
/// with `role: 'assistant'`, sourceSeq 0 — the
/// Heartbeat Reply): trimmed, capped, no preset
/// comment. A blank message makes no chip.
pub fn make_message_quote(
    id: u64,
    source_id: String,
    thread_id: String,
    selected: &str,
) -> Option<TerminalQuote> {
    let trimmed = selected.trim();
    if trimmed.is_empty() {
        return None;
    }
    let text = cap_chars(trimmed);
    if text.is_empty() {
        return None;
    }
    Some(TerminalQuote {
        id,
        thread_id,
        truncated: utf16_len(trimmed) > MAX_QUOTE_CHARS,
        text,
        comment: String::new(),
        intent: Intent::Explain,
        cwd: String::new(),
        command: None,
        exit_code: None,
        omitted: 0,
        expanded: false,
        source: Source::Message,
        source_id,
    })
}

impl TerminalQuote {
    /// The chip's source line (v1 `quoteSourceLabel`
    /// terminal leg).
    pub fn source_label(&self) -> String {
        let whose = match (self.source, self.exit_code) {
            (Source::Message, _) => "Assistant reply".to_owned(),
            (Source::Terminal, Some(code)) => format!("Terminal · exit {code}"),
            (Source::Terminal, None) => "Terminal".to_owned(),
        };
        if self.truncated {
            format!("{whose} · truncated")
        } else {
            whose
        }
    }

    /// The chip's one-line face (v1 `quotePreview`):
    /// first non-blank line, clipped at 64.
    pub fn preview(&self) -> String {
        quote_preview(&self.text, 64)
    }

    /// The expanded meta line (v1 QuoteChip):
    /// cwd · command · exit · omitted, blanks out.
    pub fn meta(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.cwd.is_empty() {
            parts.push(self.cwd.clone());
        }
        if let Some(command) = &self.command {
            parts.push(command.clone());
        }
        if let Some(code) = self.exit_code {
            parts.push(format!("exit {code}"));
        }
        if self.omitted > 0 {
            parts.push(format!("{} characters omitted", self.omitted));
        }
        parts.join(" · ")
    }

    /// The chip as it is sent (v1 `serializeQuote`
    /// terminal leg): context lines, the selection
    /// blockquoted, then the comment in the user's
    /// own voice.
    pub fn serialize(&self) -> String {
        if self.source == Source::Message {
            // v1 `serializeQuote` assistant leg.
            let head = if self.truncated {
                "Quoting part of the assistant's earlier reply (selection truncated):"
            } else {
                "Quoting the assistant's earlier reply:"
            };
            let mut parts: Vec<String> = vec![head.to_owned()];
            for line in self.text.split('\n') {
                parts.push(format!("> {line}"));
            }
            if !self.comment.trim().is_empty() {
                parts.push(String::new());
                parts.push(self.comment.trim().to_owned());
            }
            return parts.join("\n");
        }
        let mut parts: Vec<String> = vec![
            "Terminal output I selected:".to_owned(),
            format!("Working directory: {}", self.cwd),
        ];
        if let Some(command) = &self.command {
            parts.push(format!("Last recorded command in that terminal: {command}"));
        }
        if let Some(code) = self.exit_code {
            parts.push(format!("Exit code: {code}"));
        }
        if self.omitted > 0 {
            parts.push(format!(
                "Selection truncated: {} characters omitted.",
                self.omitted
            ));
        }
        parts.push(String::new());
        for line in self.text.split('\n') {
            parts.push(format!("> {line}"));
        }
        if !self.comment.trim().is_empty() {
            parts.push(String::new());
            parts.push(self.comment.trim().to_owned());
        }
        parts.join("\n")
    }
}

/// A quote's one-line face (v1 `quotePreview`):
/// first non-blank line, clipped at `width`
/// UTF-16 units with an ellipsis.
pub fn quote_preview(text: &str, width: usize) -> String {
    let line = text
        .lines()
        .find(|part| !part.trim().is_empty())
        .map_or("", str::trim);
    if utf16_len(line) > width {
        let mut units = 0;
        let mut end = 0;
        for (at, ch) in line.char_indices() {
            if units + ch.len_utf16() > width - 1 {
                break;
            }
            units += ch.len_utf16();
            end = at + ch.len_utf8();
        }
        format!("{}…", &line[..end])
    } else {
        line.to_owned()
    }
}

/// The wire text quotes contribute, ahead of the
/// user's own words (v1 `quoteParts`).
pub fn serialize_all(quotes: &[&TerminalQuote]) -> String {
    quotes
        .iter()
        .map(|quote| quote.serialize())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Chips read back at live startup, with the
/// corrupt-file outcome named like the stash
/// file's (v1 `shell/persist.ts` `readStateFile`).
#[derive(Debug, Default)]
pub struct PersistedQuotes {
    /// Staged chips, draft order per thread.
    pub quotes: Vec<TerminalQuote>,
    /// One startup notice for an unreadable file.
    pub notice: Option<String>,
    /// The file could not be moved aside: saves
    /// refuse rather than write over it.
    pub blocked: bool,
}

/// The persisted document: every staged chip,
/// same row shape the stash file uses.
pub fn quotes_json(quotes: &[TerminalQuote]) -> serde_json::Value {
    serde_json::Value::Array(quotes.iter().map(crate::stash::quote_json).collect())
}

/// Chips from a persisted document: malformed
/// rows, blank thread/text and duplicate ids
/// are skipped, and one thread keeps at most
/// `MAX_QUOTES` (v1 `mergeQuote` bound).
pub fn parse_quotes(value: &serde_json::Value) -> Vec<TerminalQuote> {
    let mut quotes: Vec<TerminalQuote> = Vec::new();
    for row in value.as_array().into_iter().flatten() {
        let Some(quote) = crate::stash::parse_quote(row) else {
            continue;
        };
        if quote.thread_id.is_empty()
            || quote.text.trim().is_empty()
            || quotes.iter().any(|held| held.id == quote.id)
            || quotes
                .iter()
                .filter(|held| held.thread_id == quote.thread_id)
                .count()
                >= MAX_QUOTES
        {
            continue;
        }
        quotes.push(quote);
    }
    quotes
}

fn quotes_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("composer-quotes.json")
}

/// Load staged chips live-only. A missing file
/// is a first launch; an unreadable one is
/// preserved under a dated name and reads as
/// empty, or blocks saves when it cannot move.
pub fn load_persisted() -> PersistedQuotes {
    load_from_at(&quotes_path(), crate::daemon::now_unix())
}

fn load_from_at(path: &std::path::Path, at_unix: i64) -> PersistedQuotes {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return PersistedQuotes::default();
        }
        Err(_) => return preserve_unreadable(path, at_unix),
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) if value.is_array() => PersistedQuotes {
            quotes: parse_quotes(&value),
            ..PersistedQuotes::default()
        },
        _ => preserve_unreadable(path, at_unix),
    }
}

fn preserve_unreadable(path: &std::path::Path, at_unix: i64) -> PersistedQuotes {
    let preserved = crate::stash::preserved_path(path, at_unix);
    if std::fs::rename(path, &preserved).is_err() {
        return PersistedQuotes {
            blocked: true,
            notice: Some(
                "Saved quote chips could not be read \u{2014} the saved quotes file was \
                 unreadable and could not be moved aside, so it was left untouched. \
                 Chips staged now are kept for this session only."
                    .to_owned(),
            ),
            ..PersistedQuotes::default()
        };
    }
    crate::stash::prune_preserved(path);
    PersistedQuotes {
        notice: Some(format!(
            "Saved quote chips could not be read \u{2014} the saved quotes file was \
             unreadable, so it was kept as {}. New chips will save normally.",
            preserved.display()
        )),
        ..PersistedQuotes::default()
    }
}

/// Persist staged chips; temp file + rename so
/// a crash mid-write keeps the old file.
pub fn save_persisted(quotes: &[TerminalQuote]) -> Result<(), String> {
    save_to(&quotes_path(), quotes)
}

fn save_to(path: &std::path::Path, quotes: &[TerminalQuote]) -> Result<(), String> {
    let root = path.parent().ok_or("no app data directory")?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, quotes_json(quotes).to_string()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_quote_serializes_like_v1() {
        let quote = make_terminal_quote(
            1,
            "thread-1".into(),
            Intent::Explain,
            "/work/app".into(),
            Some("bun test".into()),
            Some(1),
            "error: boom\n  at x",
        )
        .expect("chip");
        assert_eq!(quote.source_label(), "Terminal · exit 1");
        assert_eq!(
            quote.serialize(),
            [
                "Terminal output I selected:",
                "Working directory: /work/app",
                "Last recorded command in that terminal: bun test",
                "Exit code: 1",
                "",
                "> error: boom",
                ">   at x",
                "",
                "Explain this terminal output: what happened, and what I should do next.",
            ]
            .join("\n")
        );
    }

    #[test]
    fn message_quote_serializes_like_v1() {
        // v1 Heartbeat Reply: makeQuote(id, text,
        // thread, 0) then serializeQuote assistant leg.
        let quote = make_message_quote(
            3,
            "hb-1".into(),
            "thread-riri".into(),
            "  Pick one task.\nBreak it down.  ",
        )
        .expect("chip");
        assert_eq!(quote.source_label(), "Assistant reply");
        assert_eq!(quote.source_id, "hb-1");
        assert_eq!(
            quote.serialize(),
            "Quoting the assistant's earlier reply:\n> Pick one task.\n> Break it down."
        );
        assert!(make_message_quote(4, "hb-2".into(), "t".into(), "  ").is_none());
        let back = parse_quotes(&quotes_json(std::slice::from_ref(&quote)));
        assert_eq!(back, vec![quote]);
    }

    #[test]
    fn oversized_selection_caps_and_names_omitted() {
        let quote = make_terminal_quote(
            1,
            "t".into(),
            Intent::Fix,
            "/w".into(),
            None,
            None,
            &"y".repeat(MAX_QUOTE_CHARS + 250),
        )
        .expect("chip");
        assert!(quote.truncated);
        assert_eq!(quote.omitted, 250);
        assert!(
            quote
                .serialize()
                .contains("Selection truncated: 250 characters omitted.")
        );
        assert!(quote.comment.contains("```sh"));
        assert!(quote.comment.contains("do not run anything"));
        assert_eq!(quote.source_label(), "Terminal · truncated");
    }

    #[test]
    fn blank_selection_and_unknown_exit() {
        assert!(
            make_terminal_quote(
                1,
                "t".into(),
                Intent::Explain,
                "/w".into(),
                None,
                None,
                "  \n ",
            )
            .is_none()
        );
        let quote = make_terminal_quote(
            1,
            "t".into(),
            Intent::Explain,
            "/w".into(),
            None,
            None,
            "hi",
        )
        .expect("chip");
        assert!(!quote.serialize().contains("Exit code"));
    }

    #[test]
    fn cap_never_cuts_a_character_in_half() {
        let selected = format!("{}\u{1F600}tail", "x".repeat(MAX_QUOTE_CHARS - 1));
        let quote = make_terminal_quote(
            1,
            "t".into(),
            Intent::Fix,
            "/w".into(),
            None,
            None,
            &selected,
        )
        .expect("chip");
        assert!(quote.truncated);
        assert_eq!(utf16_len(&quote.text), MAX_QUOTE_CHARS - 1);
        assert_eq!(quote.omitted, 6);
    }

    #[test]
    fn persisted_quotes_round_trip_and_bound() {
        let mut quote = make_terminal_quote(
            7,
            "thread-1".into(),
            Intent::Fix,
            "/w".into(),
            Some("make".into()),
            Some(2),
            "boom",
        )
        .expect("chip");
        quote.comment = "why?".into();
        let back = parse_quotes(&quotes_json(std::slice::from_ref(&quote)));
        assert_eq!(back, vec![quote]);
        // Duplicate ids, blank rows and a ninth chip
        // on one thread never read back.
        let mut rows = quotes_json(&back).as_array().expect("rows").clone();
        rows.push(rows[0].clone());
        rows.push(serde_json::json!({"id": 99, "thread_id": "", "text": "x"}));
        for id in 10..19 {
            rows.push(serde_json::json!({"id": id, "thread_id": "thread-1", "text": "x"}));
        }
        let bounded = parse_quotes(&serde_json::Value::Array(rows));
        assert_eq!(bounded.len(), MAX_QUOTES);
        assert_eq!(bounded[0].comment, "why?");
    }

    #[test]
    fn corrupt_quotes_file_is_preserved_not_replaced() {
        let dir = std::env::temp_dir().join(format!("koko-rune-quotes-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("composer-quotes.json");
        std::fs::write(&path, "not json").expect("write");
        let loaded = load_from_at(&path, 1_700_000_000);
        assert!(loaded.quotes.is_empty() && !loaded.blocked);
        assert!(loaded.notice.is_some_and(|n| n.contains("kept as")));
        assert!(!path.exists(), "moved aside, not overwritten");
        // A fresh save then loads back.
        let quote =
            make_terminal_quote(1, "t".into(), Intent::Explain, "/w".into(), None, None, "x")
                .expect("chip");
        save_to(&path, std::slice::from_ref(&quote)).expect("save");
        assert_eq!(load_from_at(&path, 1_700_000_000).quotes, vec![quote]);
        drop(std::fs::remove_dir_all(&dir));
    }
}

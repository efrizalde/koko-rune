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
//! (`crate::secret`).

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

/// One staged terminal selection (v1 `Quote` with a
/// `terminal` source; message/file quotes are not
/// ported surfaces yet).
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
    })
}

impl TerminalQuote {
    /// The chip's source line (v1 `quoteSourceLabel`
    /// terminal leg).
    pub fn source_label(&self) -> String {
        let whose = match self.exit_code {
            Some(code) => format!("Terminal · exit {code}"),
            None => "Terminal".to_owned(),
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
}

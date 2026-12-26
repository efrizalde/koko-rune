//! The file editor's find math (v1 `dock/fileFind.ts` at
//! `7d6028d`): match options, replace expansion, and go to
//! line parsing. Pure functions over the buffer text; the
//! dock owns the bar, the selection, and applying edits.
//!
//! Offsets are byte offsets into the buffer (Rune
//! `TextEdit` anchor/focus), where v1's are UTF-16 units;
//! both are internal to their editor. Whole word is a
//! boundary check around each match (the `regex` crate has
//! no lookaround): a rejected match advances one char and
//! the search retries, so a match starting inside a
//! rejected one is still found, as v1's lookbehind does.

/// Match options (v1 `FindOptions`), all off by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
}

/// One match (v1 `FileMatch`): byte span plus capture
/// groups (`None` for a group that did not participate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMatch {
    pub start: usize,
    pub end: usize,
    pub groups: Vec<Option<String>>,
}

/// Cap on painted matches (v1 `MAX_MATCHES`).
pub const MAX_MATCHES: usize = 10_000;

/// A word char for whole-word boundaries (v1
/// `[\p{L}\p{N}_]`; `is_alphanumeric` is the same union
/// plus letter numbers, close enough at a boundary).
fn word_char(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn bounded(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(word_char) && !after.is_some_and(word_char)
}

/// Every match of `query` in `text`, capped at `cap`. An
/// invalid pattern returns no matches and a short error to
/// show, never a silent empty result. Zero-width matches
/// advance by one char so patterns like `x*` cannot loop.
pub fn find_matches(
    text: &str,
    query: &str,
    options: FindOptions,
    cap: usize,
) -> (Vec<FileMatch>, Option<&'static str>) {
    if query.is_empty() {
        return (Vec::new(), None);
    }
    let source = if options.regex {
        query.to_owned()
    } else {
        regex::escape(query)
    };
    let pattern = match regex::RegexBuilder::new(&source)
        .case_insensitive(!options.case_sensitive)
        .build()
    {
        Ok(pattern) => pattern,
        Err(_) => return (Vec::new(), Some("Bad pattern")),
    };
    let mut matches = Vec::new();
    let mut at = 0;
    while matches.len() < cap && at <= text.len() {
        let Some(caps) = pattern.captures_at(text, at) else {
            break;
        };
        let Some(hit) = caps.get(0) else { break };
        let (start, end) = (hit.start(), hit.end());
        if options.whole_word && !bounded(text, start, end) {
            // Retry from inside the rejected match.
            at = start + text[start..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        matches.push(FileMatch {
            start,
            end,
            groups: (1..caps.len())
                .map(|i| caps.get(i).map(|group| group.as_str().to_owned()))
                .collect(),
        });
        at = if end > start {
            end
        } else {
            end + text[end..].chars().next().map_or(1, char::len_utf8)
        };
    }
    (matches, None)
}

/// The text one match becomes. Regex mode expands `$1` to
/// `$99`, `$&` (the match), and `$$` (a literal dollar).
pub fn expand_replacement(
    replacement: &str,
    matched: &FileMatch,
    text: &str,
    options: FindOptions,
) -> String {
    if !options.regex {
        return replacement.to_owned();
    }
    let mut out = String::new();
    let mut rest = replacement;
    while let Some(dollar) = rest.find('$') {
        out.push_str(&rest[..dollar]);
        let tail = &rest[dollar + 1..];
        let digits: String = tail
            .chars()
            .take_while(char::is_ascii_digit)
            .take(2)
            .collect();
        if let Some(stripped) = tail.strip_prefix('$') {
            out.push('$');
            rest = stripped;
        } else if let Some(stripped) = tail.strip_prefix('&') {
            out.push_str(&text[matched.start..matched.end]);
            rest = stripped;
        } else if !digits.is_empty() {
            let number: usize = digits.parse().unwrap_or(0);
            // `$0` is past no group in v1's indexing and
            // expands to nothing.
            match number.checked_sub(1).map(|index| matched.groups.get(index)) {
                Some(Some(Some(group))) => out.push_str(group),
                // A group that exists but did not
                // participate expands to nothing; a
                // reference past the last group stays
                // literal (v1).
                Some(Some(None)) | None => {}
                Some(None) => {
                    out.push('$');
                    out.push_str(&digits);
                }
            }
            rest = &tail[digits.len()..];
        } else {
            out.push('$');
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

/// The whole buffer with every match replaced, and how
/// many there were. Uncapped: replace all means all.
pub fn replace_all_text(
    text: &str,
    query: &str,
    replacement: &str,
    options: FindOptions,
) -> (String, usize, Option<&'static str>) {
    let (matches, error) = find_matches(text, query, options, usize::MAX);
    if error.is_some() || matches.is_empty() {
        return (text.to_owned(), 0, error);
    }
    let mut out = String::new();
    let mut at = 0;
    for matched in &matches {
        out.push_str(&text[at..matched.start]);
        out.push_str(&expand_replacement(replacement, matched, text, options));
        at = matched.end;
    }
    out.push_str(&text[at..]);
    (out, matches.len(), None)
}

/// A go to line entry: `42`, `42:7`, `+5` or `-3` from
/// the current line, or `50%` through the file. Anything
/// else, or a line outside the file, names the valid range
/// instead of guessing. Returns (line, column), 1-based.
pub fn parse_go_to_line(
    input: &str,
    total_lines: usize,
    current_line: usize,
) -> Result<(usize, usize), String> {
    let range = format!("Line 1 to {total_lines}");
    let entry = input.trim();
    if let Some(percent) = entry.strip_suffix('%')
        && !percent.is_empty()
        && percent.chars().all(|ch| ch.is_ascii_digit() || ch == '.')
        && !percent.starts_with('.')
        && !percent.ends_with('.')
        && percent.matches('.').count() <= 1
    {
        // Milli-percent integer math (v1 float share):
        // line = round(share / 100 * total).
        let (whole, frac) = percent.split_once('.').unwrap_or((percent, ""));
        let Ok(whole) = whole.parse::<u128>() else {
            return Err(range);
        };
        let frac_milli: u128 = format!("{frac:0<3}")
            .chars()
            .take(3)
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let milli = whole * 1000 + frac_milli;
        if milli > 100_000 {
            return Err(range);
        }
        let line = (milli * u128::try_from(total_lines).unwrap_or(u128::MAX) + 50_000) / 100_000;
        let line = usize::try_from(line).unwrap_or(usize::MAX);
        return Ok((line.clamp(1, total_lines.max(1)), 1));
    }
    if let Some(rest) = entry.strip_prefix(['+', '-'])
        && !rest.is_empty()
        && rest.chars().all(|ch| ch.is_ascii_digit())
    {
        let line = rest.parse::<usize>().ok().and_then(|delta| {
            if entry.starts_with('-') {
                current_line.checked_sub(delta)
            } else {
                current_line.checked_add(delta)
            }
        });
        return match line {
            Some(line) if line >= 1 && line <= total_lines => Ok((line, 1)),
            _ => Err(range),
        };
    }
    let (line_text, column_text) = match entry.split_once(':') {
        Some((line, column)) => (line, Some(column)),
        None => (entry, None),
    };
    let digits = |text: &str| {
        (!text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit()))
            .then(|| text.parse::<usize>().ok())
            .flatten()
    };
    let Some(line) = digits(line_text) else {
        return Err(range);
    };
    let column = match column_text {
        Some(text) => match digits(text) {
            Some(column) => column,
            None => return Err(range),
        },
        None => 1,
    };
    if line >= 1 && line <= total_lines && column >= 1 {
        Ok((line, column))
    } else {
        Err(range)
    }
}

/// The byte offset of a 1-based line and column (column in
/// chars), clamped to the line's end.
pub fn offset_of_line(text: &str, line: usize, column: usize) -> usize {
    let mut at = 0;
    for _ in 1..line {
        match text[at..].find('\n') {
            Some(next) => at += next + 1,
            None => return text.len(),
        }
    }
    let end = text[at..].find('\n').map_or(text.len(), |next| at + next);
    let mut offset = at;
    for ch in text[at..end].chars().take(column.saturating_sub(1)) {
        offset += ch.len_utf8();
    }
    offset.min(end)
}

/// The caret's 1-based line (v1 `lineOf`).
pub fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].matches('\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: FindOptions = FindOptions {
        case_sensitive: false,
        whole_word: false,
        regex: false,
    };

    // v1 fileFind.test.ts, case for case.
    #[test]
    fn case_whole_word_and_regex_options_combine() {
        let text = "Cat cat scatter CAT";
        assert_eq!(find_matches(text, "cat", PLAIN, MAX_MATCHES).0.len(), 4);
        let sensitive = FindOptions {
            case_sensitive: true,
            ..PLAIN
        };
        let starts: Vec<usize> = find_matches(text, "cat", sensitive, MAX_MATCHES)
            .0
            .iter()
            .map(|m| m.start)
            .collect();
        assert_eq!(starts, [4, 9]);
        let word = FindOptions {
            whole_word: true,
            ..PLAIN
        };
        assert_eq!(find_matches(text, "cat", word, MAX_MATCHES).0.len(), 3);
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        assert_eq!(find_matches(text, "c.t", regex, MAX_MATCHES).0.len(), 4);
        let all = FindOptions {
            case_sensitive: true,
            whole_word: true,
            regex: true,
        };
        assert_eq!(
            find_matches("a1 b22", r"[a-z](\d+)", all, MAX_MATCHES)
                .0
                .len(),
            2
        );
    }

    #[test]
    fn invalid_pattern_says_so_and_zero_width_terminates() {
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        assert_eq!(
            find_matches("abc", "(", regex, MAX_MATCHES),
            (Vec::new(), Some("Bad pattern"))
        );
        assert_eq!(find_matches("ab", "x*", regex, MAX_MATCHES).0.len(), 3);
        assert_eq!(find_matches("aaaa", "aa", PLAIN, 1).0.len(), 1);
        assert_eq!(
            find_matches("abc", "", PLAIN, MAX_MATCHES),
            (Vec::new(), None)
        );
    }

    #[test]
    fn replace_all_expands_capture_references_only_in_regex_mode() {
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        assert_eq!(
            replace_all_text("foo1 foo2", r"foo(\d)", "bar$1", regex),
            ("bar1 bar2".to_owned(), 2, None)
        );
        assert_eq!(replace_all_text("a a", "a", "$1", PLAIN).0, "$1 $1");
        let matched = find_matches("key=val", r"(\w+)=(\w+)", regex, MAX_MATCHES).0[0].clone();
        assert_eq!(
            expand_replacement("$2:$1 $$ $&", &matched, "key=val", regex),
            "val:key $ key=val"
        );
        // Past the last group stays literal; a group that
        // did not participate expands to nothing.
        let matched = find_matches("a", "(a)(b)?", regex, MAX_MATCHES).0[0].clone();
        assert_eq!(
            expand_replacement("[$2][$9]", &matched, "a", regex),
            "[][$9]"
        );
    }

    #[test]
    fn go_to_line_accepts_line_column_relative_and_percent() {
        assert_eq!(parse_go_to_line("42", 100, 10), Ok((42, 1)));
        assert_eq!(parse_go_to_line("42:7", 100, 10), Ok((42, 7)));
        assert_eq!(parse_go_to_line("+5", 100, 10), Ok((15, 1)));
        assert_eq!(parse_go_to_line("-3", 100, 10), Ok((7, 1)));
        assert_eq!(parse_go_to_line("50%", 100, 10), Ok((50, 1)));
        assert_eq!(parse_go_to_line("0%", 100, 10), Ok((1, 1)));
    }

    #[test]
    fn go_to_line_rejects_out_of_range_with_the_valid_range() {
        for entry in ["0", "101", "-20", "+200", "101%", "abc", ""] {
            assert_eq!(
                parse_go_to_line(entry, 100, 10),
                Err("Line 1 to 100".to_owned()),
                "{entry}"
            );
        }
    }

    #[test]
    fn line_and_column_becomes_a_clamped_offset() {
        assert_eq!(offset_of_line("ab\ncde\nf", 2, 2), 4);
        assert_eq!(offset_of_line("ab\ncde\nf", 2, 99), 6);
        assert_eq!(offset_of_line("ab\ncde\nf", 3, 1), 7);
        assert_eq!(line_of("ab\ncde\nf", 4), 2);
    }
}

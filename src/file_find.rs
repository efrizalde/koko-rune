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
//! When only the trailing boundary fails, v1's lookahead
//! backtracks into the pattern for another match at the
//! same start (`cat|catx` whole-word matches `catx`, lazy
//! `a+?` matches `aa`); that retry appends the boundary
//! as a consuming suffix group and lets the engine's
//! leftmost-first preference pick the same alternative.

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
/// `[\p{L}\p{N}_]`).
fn word_char(ch: char) -> bool {
    use rune_unicode::GeneralCategory as GC;
    ch == '_'
        || matches!(
            rune_unicode::general_category(ch),
            GC::UppercaseLetter
                | GC::LowercaseLetter
                | GC::TitlecaseLetter
                | GC::ModifierLetter
                | GC::OtherLetter
                | GC::DecimalNumber
                | GC::LetterNumber
                | GC::OtherNumber
        )
}

fn bounded(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(word_char) && !after.is_some_and(word_char)
}

/// The JS `\s` set (WhiteSpace + LineTerminator), as
/// character-class content. Rust's `\s` is Unicode
/// White_Space instead: it adds U+0085 and drops U+FEFF.
const JS_SPACE: &str = "\\t\\n\\x0B\\x0C\\r \\u{a0}\\u{1680}\\u{2000}-\\u{200a}\\u{2028}\\u{2029}\\u{202f}\\u{205f}\\u{3000}\\u{feff}";

/// A script value in JS's exact spelling: `Latn`,
/// `Old_Italic`, `SignWriting`. Rust's loose matching
/// also takes `greek`/`GREEK`; JS throws.
fn js_script_value(value: &str) -> bool {
    value.chars().any(|ch| ch.is_ascii_lowercase())
        && value.split('_').all(|segment| {
            segment.starts_with(|ch: char| ch.is_ascii_uppercase())
                && segment.chars().all(|ch| ch.is_ascii_alphanumeric())
        })
}

/// The `rune-unicode` script a JS script value names, by
/// long name (`Old_Italic`) or ISO 15924 tag (`Latn`,
/// `Zzzz` for `Unknown`): the enum's variant names are
/// the JS long names without underscores. `None` for a
/// spelling JS rejects or a name neither side knows.
fn js_script(value: &str) -> Option<rune_unicode::Script> {
    if !js_script_value(value) {
        return None;
    }
    let long = value.replace('_', "").to_ascii_lowercase();
    (0..rune_unicode::Script::COUNT)
        .filter_map(|raw| u8::try_from(raw).ok())
        .map(rune_unicode::Script::from_u8)
        .find(|script| {
            value.as_bytes() == script.iso15924_tag().as_slice()
                || format!("{script:?}").to_ascii_lowercase() == long
        })
}

/// The general categories a JS category value names (long,
/// short, and the `cntrl`/`digit`/`punct`/`Combining_Mark`
/// aliases JS accepts), as a bitmask over
/// `GeneralCategory` discriminants. A lone name that is
/// not a category (a script alone, `\p{Greek}`) is Rust,
/// not JS, and returns `None` here.
fn category_mask(name: &str) -> Option<u32> {
    use rune_unicode::GeneralCategory as GC;
    let bit = |category: GC| 1u32 << u32::from(category as u8);
    Some(match name {
        "C" | "Other" => {
            bit(GC::Control)
                | bit(GC::Format)
                | bit(GC::Unassigned)
                | bit(GC::PrivateUse)
                | bit(GC::Surrogate)
        }
        "Cc" | "Control" | "cntrl" => bit(GC::Control),
        "Cf" | "Format" => bit(GC::Format),
        "Cn" | "Unassigned" => bit(GC::Unassigned),
        "Co" | "Private_Use" => bit(GC::PrivateUse),
        "Cs" | "Surrogate" => bit(GC::Surrogate),
        "L" | "Letter" => {
            bit(GC::UppercaseLetter)
                | bit(GC::LowercaseLetter)
                | bit(GC::TitlecaseLetter)
                | bit(GC::ModifierLetter)
                | bit(GC::OtherLetter)
        }
        "LC" | "Cased_Letter" => {
            bit(GC::UppercaseLetter) | bit(GC::LowercaseLetter) | bit(GC::TitlecaseLetter)
        }
        "Ll" | "Lowercase_Letter" => bit(GC::LowercaseLetter),
        "Lm" | "Modifier_Letter" => bit(GC::ModifierLetter),
        "Lo" | "Other_Letter" => bit(GC::OtherLetter),
        "Lt" | "Titlecase_Letter" => bit(GC::TitlecaseLetter),
        "Lu" | "Uppercase_Letter" => bit(GC::UppercaseLetter),
        "M" | "Mark" | "Combining_Mark" => {
            bit(GC::NonspacingMark) | bit(GC::SpacingMark) | bit(GC::EnclosingMark)
        }
        "Mc" | "Spacing_Mark" => bit(GC::SpacingMark),
        "Me" | "Enclosing_Mark" => bit(GC::EnclosingMark),
        "Mn" | "Nonspacing_Mark" => bit(GC::NonspacingMark),
        "N" | "Number" => bit(GC::DecimalNumber) | bit(GC::LetterNumber) | bit(GC::OtherNumber),
        "Nd" | "Decimal_Number" | "digit" => bit(GC::DecimalNumber),
        "Nl" | "Letter_Number" => bit(GC::LetterNumber),
        "No" | "Other_Number" => bit(GC::OtherNumber),
        "P" | "Punctuation" | "punct" => {
            bit(GC::ConnectorPunctuation)
                | bit(GC::DashPunctuation)
                | bit(GC::OpenPunctuation)
                | bit(GC::ClosePunctuation)
                | bit(GC::InitialPunctuation)
                | bit(GC::FinalPunctuation)
                | bit(GC::OtherPunctuation)
        }
        "Pc" | "Connector_Punctuation" => bit(GC::ConnectorPunctuation),
        "Pd" | "Dash_Punctuation" => bit(GC::DashPunctuation),
        "Pe" | "Close_Punctuation" => bit(GC::ClosePunctuation),
        "Pf" | "Final_Punctuation" => bit(GC::FinalPunctuation),
        "Pi" | "Initial_Punctuation" => bit(GC::InitialPunctuation),
        "Po" | "Other_Punctuation" => bit(GC::OtherPunctuation),
        "Ps" | "Open_Punctuation" => bit(GC::OpenPunctuation),
        "S" | "Symbol" => {
            bit(GC::MathSymbol)
                | bit(GC::CurrencySymbol)
                | bit(GC::ModifierSymbol)
                | bit(GC::OtherSymbol)
        }
        "Sc" | "Currency_Symbol" => bit(GC::CurrencySymbol),
        "Sk" | "Modifier_Symbol" => bit(GC::ModifierSymbol),
        "Sm" | "Math_Symbol" => bit(GC::MathSymbol),
        "So" | "Other_Symbol" => bit(GC::OtherSymbol),
        "Z" | "Separator" => {
            bit(GC::SpaceSeparator) | bit(GC::LineSeparator) | bit(GC::ParagraphSeparator)
        }
        "Zl" | "Line_Separator" => bit(GC::LineSeparator),
        "Zp" | "Paragraph_Separator" => bit(GC::ParagraphSeparator),
        "Zs" | "Space_Separator" => bit(GC::SpaceSeparator),
        _ => return None,
    })
}

/// The exact predicate for a JS binary property name (or
/// its alias) that `rune-unicode` or `std` can answer.
/// `None` for a name JS rejects (loose spelling,
/// `\p{IsAlphabetic}`) and for the JS names with no exact
/// predicate here (`Case_Ignorable`, `Dash`, `Math`,
/// `Changes_When_NFKC_Casefolded`, …), which stay
/// `Bad pattern` rather than matching approximately.
fn binary_predicate(name: &str) -> Option<fn(char) -> bool> {
    Some(match name {
        "ASCII" => |ch: char| ch.is_ascii(),
        "Alphabetic" | "Alpha" => char::is_alphabetic,
        "Any" => |_| true,
        "Assigned" => {
            |ch| rune_unicode::general_category(ch) != rune_unicode::GeneralCategory::Unassigned
        }
        "Bidi_Control" | "Bidi_C" => |ch| {
            matches!(
                ch,
                '\u{61c}'
                    | '\u{200e}'
                    | '\u{200f}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}'
            )
        },
        "Bidi_Mirrored" | "Bidi_M" => rune_unicode::is_bidi_mirrored,
        "Cased" => |ch: char| {
            ch.is_lowercase()
                || ch.is_uppercase()
                || rune_unicode::general_category(ch)
                    == rune_unicode::GeneralCategory::TitlecaseLetter
        },
        "Changes_When_Lowercased" | "CWL" => |ch: char| !ch.to_lowercase().eq(std::iter::once(ch)),
        "Changes_When_Uppercased" | "CWU" => |ch: char| !ch.to_uppercase().eq(std::iter::once(ch)),
        "Emoji" => rune_unicode::is_emoji,
        "Emoji_Modifier" | "EMod" => rune_unicode::is_emoji_modifier,
        "Emoji_Modifier_Base" | "EBase" => rune_unicode::is_emoji_modifier_base,
        "Emoji_Presentation" | "EPres" => rune_unicode::is_emoji_presentation,
        "Extended_Pictographic" | "ExtPict" => rune_unicode::is_extended_pictographic,
        "Hex_Digit" | "Hex" => |ch| {
            matches!(
                ch,
                '0'..='9'
                    | 'a'..='f'
                    | 'A'..='F'
                    | '\u{ff10}'..='\u{ff19}'
                    | '\u{ff21}'..='\u{ff26}'
                    | '\u{ff41}'..='\u{ff46}'
            )
        },
        "ASCII_Hex_Digit" | "AHex" => |ch: char| ch.is_ascii_hexdigit(),
        "ID_Continue" | "IDC" => rune_unicode::is_id_continue,
        "ID_Start" | "IDS" => rune_unicode::is_id_start,
        "Join_Control" | "Join_C" => |ch| matches!(ch, '\u{200c}' | '\u{200d}'),
        "Lowercase" | "Lower" => char::is_lowercase,
        "Noncharacter_Code_Point" | "NChar" => |ch: char| {
            let cp = u32::from(ch);
            (0xfdd0..=0xfdef).contains(&cp) || cp & 0xfffe == 0xfffe
        },
        "Pattern_White_Space" | "Pat_WS" => |ch| {
            matches!(
                ch,
                '\u{9}'
                    ..='\u{d}'
                        | '\u{20}'
                        | '\u{85}'
                        | '\u{200e}'
                        | '\u{200f}'
                        | '\u{2028}'
                        | '\u{2029}'
            )
        },
        "Regional_Indicator" | "RI" => rune_unicode::is_regional_indicator,
        "Uppercase" | "Upper" => char::is_uppercase,
        "Variation_Selector" | "VS" => rune_unicode::is_variation_selector,
        "White_Space" | "WSpace" => char::is_whitespace,
        "XID_Continue" | "XIDC" => rune_unicode::is_xid_continue,
        "XID_Start" | "XIDS" => rune_unicode::is_xid_start,
        _ => return None,
    })
}

/// A character class matching exactly the chars
/// `contains` accepts (or, when `negated`, rejects),
/// as explicit ranges. This `regex` build has no
/// `unicode-gencat`/`unicode-bool`/`unicode-script`
/// tables (only `unicode-perl`/`unicode-case`), so a
/// verbatim `\p{…}` never compiles; expanding the
/// property from `rune-unicode`'s tables (already a
/// dependency) is what makes JS property escapes match
/// at all. Surrogate code points are never included:
/// no `char` is one, so `Cs` expands to the empty
/// class and `\P{Cs}` to every char.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn property_class(negated: bool, contains: impl Fn(char) -> bool) -> String {
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    let mut start: Option<u32> = None;
    let mut prev = 0;
    for cp in 0..=0x10_ffff_u32 {
        if char::from_u32(cp).is_some_and(|ch| contains(ch) != negated) {
            if start.is_none() {
                start = Some(cp);
            }
            prev = cp;
        } else if let Some(first) = start.take() {
            ranges.push((first, prev));
        }
    }
    if let Some(first) = start {
        ranges.push((first, prev));
    }
    if ranges.is_empty() {
        return "[^\\x00-\\u{10ffff}]".to_owned();
    }
    // Ranges touching both sides of the surrogate gap
    // merge into one range spanning it: written as two
    // ranges ending at U+D7FF and starting at U+E000,
    // this `regex` build's class negation (a user
    // `[^\p{…}]`) drops U+E000 from the excluded set.
    let mut out = String::from("[");
    let mut index = 0;
    while index < ranges.len() {
        let (first, mut last) = ranges[index];
        if last == 0xd7ff
            && let Some(&(next_first, next_last)) = ranges.get(index + 1)
            && next_first == 0xe000
        {
            last = next_last;
            index += 1;
        }
        if first == last {
            out.push_str(&format!("\\u{{{first:x}}}"));
        } else {
            out.push_str(&format!("\\u{{{first:x}}}-\\u{{{last:x}}}"));
        }
        index += 1;
    }
    out.push(']');
    out
}

/// The whole-word trailing-boundary class (`[^\p{L}\p{N}_]`
/// in v1), expanded once per process: whole-word search
/// is common and the expansion scans every code point.
fn boundary_class() -> &'static str {
    static CLASS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CLASS.get_or_init(|| property_class(false, |ch| !word_char(ch)))
}

/// One JS property escape (`\p{content}`, or `\P{…}`
/// when `negated`) as Rust source, or `None` for a name
/// JS rejects that Rust would accept: loose spelling
/// (`\p{ascii}`, `\p{Letter }`, `\p{gc = L}`), a
/// script alone, `\p{Age=3.0}`, `\p{IsAlphabetic}`, a
/// non-JS key, an unknown script value. The class is
/// expanded to explicit ranges (see `property_class`),
/// which also covers the JS names Rust lacks: `Cs`
/// never matches a `char`, and `sc`/`scx` `Unknown`
/// (`Zzzz`) is the unassigned-plus-private-use script
/// `rune-unicode` reports for those code points.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn js_property(content: &str, negated: bool) -> Option<String> {
    let category = |mask: u32| {
        property_class(negated, |ch| {
            mask & (1u32 << u32::from(rune_unicode::general_category(ch) as u8)) != 0
        })
    };
    if let Some((key, value)) = content.split_once('=') {
        return match key {
            "gc" | "General_Category" => category_mask(value).map(category),
            "sc" | "Script" => js_script(value)
                .map(|script| property_class(negated, |ch| rune_unicode::script(ch) == script)),
            "scx" | "Script_Extensions" => js_script(value).map(|script| {
                property_class(negated, |ch| rune_unicode::has_script_extension(ch, script))
            }),
            _ => None,
        };
    }
    if let Some(mask) = category_mask(content) {
        Some(category(mask))
    } else {
        binary_predicate(content).map(|predicate| property_class(negated, predicate))
    }
}

/// Rewrite a user pattern from JS RegExp (v1
/// `new RegExp(source, "gu…")`) to the Rust `regex`
/// dialect, where the two disagree on match semantics:
/// `\d`/`\w` are ASCII in JS, Unicode in Rust; `\s` is
/// the JS set above; `\b`/`\B` are ASCII boundaries;
/// `.` excludes every JS line terminator, not just
/// `\n`; `$` (no `m` flag in v1) is end-of-text only,
/// where Rust also matches before a trailing `\n`;
/// `[]` is JS's empty class and `[^]` its any-char
/// class; `\cX` is a control escape. `None` is a
/// pattern JS rejects under the `u` flag that the
/// rewrite would otherwise accept: a range touching
/// a class escape, a Rust-only escape (`\a`, `\z`,
/// `\-` outside a class, `\pL`, …), a Rust-only group
/// (`(?i)`, `(?P<name>)`), or a lone `]`/`}`. The
/// other direction too: `\/` is a JS identity escape
/// Rust rejects, `[` inside a class is a JS literal
/// (not Rust's nested/POSIX class), and `&&` inside a
/// class is two literal `&`s, not Rust intersection.
/// Property-escape names follow JS too (see
/// `js_property`). Lookaround, backreferences, and
/// other JS-only
/// syntax still fail to compile here and surface as
/// `Bad pattern`, as before.
fn js_pattern(query: &str) -> Option<String> {
    let mut out = String::with_capacity(query.len());
    let mut chars = query.chars().peekable();
    let mut in_class = false;
    // Just after `[` or `[^`: a `-` there is a literal.
    let mut class_first = false;
    // The last class item was a rewritten `\d`-style
    // escape, or a non-leading `-`: a range touching
    // either side of a class escape is a JS error.
    let mut prev_class_escape = false;
    let mut prev_range_dash = false;
    // The last class item was an unescaped `&`, or the
    // scan is inside a `{…}` quantifier (so its `}` is
    // not a lone one).
    let mut prev_amp = false;
    let mut in_quantifier = false;
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let Some(esc) = chars.next() else {
                    out.push('\\');
                    break;
                };
                let class_escape = matches!(esc, 'd' | 'D' | 'w' | 'W' | 's' | 'S' | 'p' | 'P');
                if in_class && class_escape && prev_range_dash {
                    return None;
                }
                // JS `u`-flag identity escapes are the
                // syntax characters plus `/` (and `-`
                // inside a class); the named escapes are
                // the letters below (`\B`, `\k`, and
                // digit backreferences only outside a
                // class). Anything else — Rust's `\a`,
                // `\e`, `\z`, `\A`, `\h`, … — is a JS
                // error. `\0` takes no digit after it,
                // `\p`/`\P` need `{…}` (Rust's `\pL` is
                // not JS), and `\x` takes two hex digits
                // (not Rust's `\x{…}`).
                let named = if in_class {
                    "dDswWSbfnrtv0cxupP"
                } else {
                    "dDswWSbBfnrtv0cxupPk123456789"
                };
                let syntax = "^$\\.*+?()[]{}|/";
                if !named.contains(esc) && !syntax.contains(esc) && !(in_class && esc == '-') {
                    return None;
                }
                if (esc == '0' && chars.peek().is_some_and(char::is_ascii_digit))
                    || (matches!(esc, 'p' | 'P') && chars.peek() != Some(&'{'))
                    || (esc == 'x' && chars.peek() == Some(&'{'))
                {
                    return None;
                }
                match (esc, in_class) {
                    ('d', false) => out.push_str("[0-9]"),
                    ('D', false) => out.push_str("[^0-9]"),
                    ('w', false) => out.push_str("[A-Za-z0-9_]"),
                    ('W', false) => out.push_str("[^A-Za-z0-9_]"),
                    ('s', false) => out.push_str(&format!("[{JS_SPACE}]")),
                    ('S', false) => out.push_str(&format!("[^{JS_SPACE}]")),
                    ('d', true) => out.push_str("0-9"),
                    ('D', true) => out.push_str("[^0-9]"),
                    ('w', true) => out.push_str("A-Za-z0-9_"),
                    ('W', true) => out.push_str("[^A-Za-z0-9_]"),
                    ('s', true) => out.push_str(JS_SPACE),
                    ('S', true) => out.push_str(&format!("[^{JS_SPACE}]")),
                    ('b', false) => out.push_str("(?-u:\\b)"),
                    ('B', false) => out.push_str("(?-u:\\B)"),
                    ('c', _) if chars.peek().is_some_and(char::is_ascii_alphabetic) => {
                        let letter = chars.next().unwrap_or('A');
                        out.push_str(&format!("\\x{:02X}", u32::from(letter) % 32));
                    }
                    // JS identity escape Rust rejects.
                    ('/', _) => out.push('/'),
                    ('p' | 'P', _) => {
                        chars.next(); // the `{` checked above
                        let mut content = String::new();
                        loop {
                            match chars.next() {
                                Some('}') => break,
                                Some(ch) => content.push(ch),
                                None => return None,
                            }
                        }
                        out.push_str(&js_property(&content, esc == 'P')?);
                    }
                    _ => {
                        out.push('\\');
                        out.push(esc);
                    }
                }
                prev_class_escape = in_class && class_escape;
                prev_range_dash = false;
                prev_amp = false;
                class_first = false;
            }
            '[' if !in_class => {
                // `[]` / `[^]`: JS closes the class at
                // once; Rust would read on for a `]`.
                let mut look = chars.clone();
                match (look.next(), look.next()) {
                    (Some(']'), _) => {
                        chars.next();
                        out.push_str("[^\\x00-\\u{10ffff}]");
                    }
                    (Some('^'), Some(']')) => {
                        chars.next();
                        chars.next();
                        out.push_str("[\\x00-\\u{10ffff}]");
                    }
                    _ => {
                        out.push('[');
                        in_class = true;
                        class_first = true;
                        prev_class_escape = false;
                        prev_range_dash = false;
                    }
                }
            }
            ']' if in_class => {
                out.push(']');
                in_class = false;
            }
            '-' if in_class => {
                if prev_class_escape && chars.peek() != Some(&']') {
                    return None;
                }
                prev_range_dash = !class_first && chars.peek() != Some(&']');
                prev_class_escape = false;
                prev_amp = false;
                class_first = false;
                out.push('-');
            }
            // `[` inside a class is a JS literal, not
            // Rust's nested/POSIX class (`[[:alpha:]`
            // is the set `[`, `:`, `a`, … in JS).
            '[' if in_class => {
                out.push_str("\\[");
                prev_class_escape = false;
                prev_range_dash = false;
                prev_amp = false;
                class_first = false;
            }
            // `&&` inside a class is two literal `&`s
            // in JS, Rust's set intersection otherwise.
            '&' if in_class => {
                out.push_str(if prev_amp { "\\&" } else { "&" });
                prev_amp = !prev_amp;
                prev_class_escape = false;
                prev_range_dash = false;
                class_first = false;
            }
            // JS groups: `(?:`, `(?=`, `(?!`, `(?<…`.
            // Rust's `(?i)`, `(?i:…)`, `(?P<name>)` are
            // JS errors. A JS named group rewrites to
            // Rust's `(?P<name>` spelling, the one this
            // `regex` build accepts; lookbehind
            // `(?<=`/`(?<!` passes through and still
            // fails to compile.
            '(' if !in_class => {
                let mut look = chars.clone();
                let second = look.next();
                let third = look.next();
                if second == Some('?') && !matches!(third, Some(':' | '=' | '!' | '<')) {
                    return None;
                }
                if second == Some('?')
                    && third == Some('<')
                    && !matches!(look.next(), Some('=' | '!'))
                {
                    chars.next();
                    chars.next();
                    out.push_str("(?P<");
                } else {
                    out.push('(');
                }
            }
            // Lone `]`/`}` are JS errors under `u`;
            // Rust reads both as literals.
            ']' if !in_class => return None,
            '{' if !in_class => {
                in_quantifier = true;
                out.push('{');
            }
            '}' if !in_class => {
                if !in_quantifier {
                    return None;
                }
                in_quantifier = false;
                out.push('}');
            }
            '.' if !in_class => out.push_str("[^\\n\\r\\u{2028}\\u{2029}]"),
            '$' if !in_class => out.push_str("\\z"),
            _ => {
                // `[^` keeps the leading-`-` position.
                if !(in_class && class_first && ch == '^') {
                    class_first = false;
                }
                prev_class_escape = false;
                prev_range_dash = false;
                prev_amp = false;
                out.push(ch);
            }
        }
    }
    Some(out)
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
        match js_pattern(query) {
            Some(source) => source,
            None => return (Vec::new(), Some("Bad pattern")),
        }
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
    // Compiled on the first trailing-boundary rejection;
    // the inner `None` is a build that failed (the suffix
    // is valid whenever the pattern itself compiled).
    let mut bounded_pattern: Option<Option<regex::Regex>> = None;
    while matches.len() < cap && at <= text.len() {
        let Some(caps) = pattern.captures_at(text, at) else {
            break;
        };
        let Some(hit) = caps.get(0) else { break };
        let (start, end) = (hit.start(), hit.end());
        if options.whole_word && !bounded(text, start, end) {
            // Only the trailing boundary failed: v1's
            // lookahead backtracks for another match at
            // this start. The suffix group consumes the
            // boundary char (or is empty at end of text),
            // so the match proper ends where it starts;
            // a leftmost hit starting later means no
            // alternative at this start satisfies it.
            let before = text[..start].chars().next_back();
            if !before.is_some_and(word_char) {
                let bounded_pattern = bounded_pattern.get_or_insert_with(|| {
                    regex::RegexBuilder::new(&format!(r"(?:{source})({}|\z)", boundary_class()))
                        .case_insensitive(!options.case_sensitive)
                        .build()
                        .ok()
                });
                if let Some(retry) = bounded_pattern
                    .as_ref()
                    .and_then(|pattern| pattern.captures_at(text, start))
                    && retry.get(0).is_some_and(|hit| hit.start() == start)
                    && let Some(boundary) = retry.get(retry.len() - 1)
                {
                    let end = boundary.start();
                    matches.push(FileMatch {
                        start,
                        end,
                        groups: (1..caps.len())
                            .map(|i| retry.get(i).map(|group| group.as_str().to_owned()))
                            .collect(),
                    });
                    at = if end > start {
                        end
                    } else {
                        end + text[end..].chars().next().map_or(1, char::len_utf8)
                    };
                    continue;
                }
            }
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
            match number.checked_sub(1).map(|index| matched.groups.get(index)) {
                Some(Some(Some(group))) => out.push_str(group),
                // A group that exists but did not
                // participate expands to nothing.
                Some(Some(None)) => {}
                // `$0` names no group (`$&` is the whole
                // match), so it stays literal like a
                // reference past the last group instead
                // of vanishing (v1 2f5f43a).
                Some(None) | None => {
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
    fn whole_word_regex_backtracks_like_v1_lookahead() {
        // v1 wraps the source in lookbehind/lookahead, so
        // a trailing-boundary failure backtracks into the
        // pattern instead of rejecting the start outright.
        let word_regex = FindOptions {
            whole_word: true,
            regex: true,
            ..PLAIN
        };
        let spans = |text: &str, query: &str| {
            find_matches(text, query, word_regex, MAX_MATCHES)
                .0
                .iter()
                .map(|m| (m.start, m.end))
                .collect::<Vec<_>>()
        };
        assert_eq!(spans("catx cat", "cat|catx"), [(0, 4), (5, 8)]);
        assert_eq!(spans("aa bb", "a+?"), [(0, 2)]);
        assert_eq!(spans("foo-barx foo", "foo-bar|foo"), [(0, 3), (9, 12)]);
        // No alternative satisfies the boundary: `\w+`
        // cannot stop before `é`, and starts inside the
        // word fail the leading boundary.
        assert_eq!(spans("caf\u{e9} x", r"\w+"), [(6, 7)]);
        // Capture groups ride the retried match.
        let matched = find_matches("catx", "(cat)|(catx)", word_regex, MAX_MATCHES).0;
        assert_eq!(matched[0].groups, [None, Some("catx".to_owned())]);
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
    fn regex_mode_speaks_js_not_rust_regex() {
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        let count = |text: &str, query: &str| find_matches(text, query, regex, MAX_MATCHES).0.len();
        // JS \d and \w are ASCII; Rust's are Unicode.
        assert_eq!(count("a1 \u{663}", r"\d"), 1);
        assert_eq!(count("a_ \u{e9}", r"\w"), 2);
        assert_eq!(count("a1", r"[\d]"), 1);
        assert_eq!(count("a1", r"[^\D]"), 1);
        // JS \s takes U+FEFF, not U+0085 (Rust White_Space).
        assert_eq!(count("\u{feff}\u{85} ", r"\s"), 2);
        // JS \b is an ASCII boundary: é is a non-word
        // char, so foo after it starts at a boundary.
        assert_eq!(count("\u{e9}foo", r"\bfoo\b"), 1);
        // JS . excludes every line terminator.
        assert_eq!(count("a\rb", "a.b"), 0);
        assert_eq!(count("a\u{2028}b", "a.b"), 0);
        assert_eq!(count("axb", "a.b"), 1);
        // JS $ without m is end-of-text only.
        assert_eq!(count("foo\n", "foo$"), 0);
        assert_eq!(count("foo", "foo$"), 1);
        // JS [] never matches; [^] matches any char.
        assert_eq!(count("a]b", "[]"), 0);
        assert_eq!(count("a\nb", "[^]"), 3);
        // JS \cX control escape.
        assert_eq!(count("a\u{1}b", r"\cA"), 1);
        // A range touching a class escape is a JS error
        // under the u flag, not digits-through-z.
        assert_eq!(
            find_matches("5", r"[\d-z]", regex, MAX_MATCHES),
            (Vec::new(), Some("Bad pattern"))
        );
        // Plain mode is untouched: the query is literal.
        assert_eq!(find_matches(r"a\d", r"\d", PLAIN, MAX_MATCHES).0.len(), 1);
    }

    #[test]
    fn regex_mode_validity_matches_js_u_flag() {
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        let count = |text: &str, query: &str| find_matches(text, query, regex, MAX_MATCHES).0.len();
        // JS identity escape Rust rejects; `\-` is
        // class-only in JS.
        assert_eq!(count("a/b", r"a\/b"), 1);
        assert_eq!(count("-", r"[\-]"), 1);
        // `[` in a class is a JS literal set member,
        // not a POSIX class; `&&` is two literal `&`s,
        // not Rust set intersection.
        assert_eq!(count("[a:x", "[[:alpha:]"), 3);
        assert_eq!(count("&ab", "[a&&b]"), 3);
        // JS groups and property escapes still work.
        assert_eq!(count("a", "(?:a)"), 1);
        assert_eq!(count("a", "(?<n>a)"), 1);
        assert_eq!(count("a1", r"\p{L}"), 1);
        assert_eq!(count("aa", "a{2}"), 1);
        // Rust-only syntax is a JS `Bad pattern`, not
        // a match: escapes, inline flags, `(?P<…>)`,
        // `\pL`, `\x{…}`, `\0` before a digit, lone
        // `]`/`}`, and class-only misuse.
        for query in [
            r"\a",
            r"\e",
            r"\Afoo",
            r"foo\z",
            r"\-",
            r"\ ",
            r"(?i)foo",
            r"(?s).",
            r"(?P<n>a)",
            r"\pL",
            r"\x{41}",
            r"\01",
            "[[:alpha:]]",
            "a]",
            "a}",
            r"[\B]",
            r"[\1]",
        ] {
            assert_eq!(
                find_matches("a", query, regex, MAX_MATCHES),
                (Vec::new(), Some("Bad pattern")),
                "{query}"
            );
        }
    }

    #[test]
    fn regex_mode_property_names_match_js() {
        let regex = FindOptions {
            regex: true,
            ..PLAIN
        };
        let count = |text: &str, query: &str| find_matches(text, query, regex, MAX_MATCHES).0.len();
        // JS names still match, in and out of a class.
        assert_eq!(count("a1", r"\p{L}"), 1);
        assert_eq!(count("a1", r"\p{Letter}"), 1);
        assert_eq!(count("a1", r"\p{gc=L}"), 1);
        assert_eq!(count("a1", r"\p{General_Category=Letter}"), 1);
        assert_eq!(count("\u{3b1}a", r"\p{sc=Greek}"), 1);
        assert_eq!(count("\u{3b1}a", r"\p{Script=Latin}"), 1);
        assert_eq!(count("a1", r"[\p{Alphabetic}]"), 1);
        assert_eq!(count("\u{1f600}a", r"\p{Emoji}"), 1);
        assert_eq!(count("\u{1}1", r"\p{cntrl}"), 1);
        assert_eq!(count("\u{1}1", r"\p{digit}"), 1);
        // `Cs` and `sc=Unknown` are JS-valid names Rust
        // lacks; both rewrite to exact equivalents
        // (Unknown is unassigned plus private use).
        assert_eq!(
            find_matches("ab", r"\p{Cs}", regex, MAX_MATCHES),
            (Vec::new(), None)
        );
        assert_eq!(count("ab", r"\P{Cs}"), 2);
        assert_eq!(count("ab", r"[\p{Cs}a]"), 1);
        assert_eq!(count("ab", r"\p{gc=Surrogate}"), 0);
        assert_eq!(count("a\u{e000}\u{378}", r"\p{sc=Unknown}"), 2);
        assert_eq!(count("a\u{e000}\u{378}", r"\P{sc=Zzzz}"), 1);
        assert_eq!(count("a\u{e000}\u{378}", r"[\p{scx=Unknown}]"), 2);
        assert_eq!(count("a\u{e000}\u{378}", r"[^\p{sc=Unknown}]"), 1);
        assert_eq!(count("a\u{e000}\u{378}", r"[\P{sc=Unknown}]"), 1);
        assert_eq!(count("ab", r"[^\p{Cs}]"), 2);
        assert_eq!(count("ab", r"[\P{Cs}]"), 2);
        // Rust-only property names are a JS `Bad
        // pattern`, not a match: a script alone, loose
        // spelling, `Age`, `Is…`, a non-JS key.
        for query in [
            r"\p{Greek}",
            r"\p{Latin}",
            r"\p{Common}",
            r"[\p{Greek}]",
            r"\p{IsAlphabetic}",
            r"\p{ascii}",
            r"\p{LETTER}",
            r"\p{Letter }",
            r"\p{gc = L}",
            r"\p{gc=letter}",
            r"\p{gc=Greek}",
            r"\p{sc=greek}",
            r"\p{sc=GREEK}",
            r"\p{General-Category=Letter}",
            r"\p{Age=3.0}",
            r"\p{Age:3.0}",
            r"\p{blk=Basic_Latin}",
        ] {
            assert_eq!(
                find_matches("a", query, regex, MAX_MATCHES),
                (Vec::new(), Some("Bad pattern")),
                "{query}"
            );
        }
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
        // `$0`/`$00` name no group and stay literal,
        // like a reference past the last group (v1
        // 2f5f43a); `$&` is the whole match.
        assert_eq!(
            expand_replacement("[$0][$00][$&]", &matched, "a", regex),
            "[$0][$00][a]"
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

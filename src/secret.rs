//! Pasted-secret catcher (v1
//! `composer/secretCatcher.ts` at `49fe014`):
//! prefix rules decide (a known prefix at a word
//! boundary with the length real keys have);
//! entropy is only a second signal, for a long
//! value right after `KEY=`, `TOKEN:` and the
//! like. Nothing here keeps or logs a value:
//! matches return to the caller, which holds them
//! in memory until the person chooses. Not
//! flagged on purpose: git SHAs, UUIDs, paths,
//! plain URLs, test keys and documentation
//! placeholders. The terminal explain/fix hold
//! (`crate::rest`) is the current caller; the
//! composer paste catcher is not ported yet.

/// One secret-looking run: byte range + provider
/// label for the hold bar. The value itself is
/// never kept or logged beyond the caller's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretMatch {
    /// Byte start of the run (assignment included).
    pub start: usize,
    /// Byte end of the run.
    pub end: usize,
    /// "Anthropic", "GitHub", …; "a key" when only
    /// entropy decided, "a private key" / "a JWT" /
    /// "a service URL" for those shapes.
    pub provider: &'static str,
}

fn is_key_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// v1's boundary lookbehind: a rule never matches
/// inside a longer word (`-`/`_` count as word
/// characters in keys).
fn at_boundary(bytes: &[u8], at: usize) -> bool {
    at == 0 || !is_key_char(bytes[at - 1])
}

/// Length of the run of `allowed` bytes from `at`.
fn run_len(bytes: &[u8], at: usize, allowed: impl Fn(u8) -> bool) -> usize {
    bytes[at..].iter().take_while(|b| allowed(**b)).count()
}

/// One prefix rule (v1 `RULES`): literal prefix
/// pieces, then a charset run of at least `min`.
struct Rule {
    provider: &'static str,
    /// Alternative literal prefixes, longest first
    /// where one contains another.
    prefixes: &'static [&'static str],
    /// Charset of the run after the prefix.
    charset: Charset,
    min: usize,
    /// Exact run length (AWS/Google), with the byte
    /// after required outside `after_not`.
    exact: Option<usize>,
}

#[derive(Clone, Copy)]
enum Charset {
    Key,
    Alnum,
    UpperDigit,
    Slack,
}

impl Charset {
    fn allows(self, byte: u8) -> bool {
        match self {
            Self::Key => is_key_char(byte),
            Self::Alnum => byte.is_ascii_alphanumeric(),
            Self::UpperDigit => byte.is_ascii_uppercase() || byte.is_ascii_digit(),
            Self::Slack => byte.is_ascii_alphanumeric() || byte == b'-',
        }
    }
}

/// v1 `RULES`, more specific prefixes first (an
/// Anthropic key also starts with `sk-`).
const RULES: &[Rule] = &[
    Rule {
        provider: "Anthropic",
        prefixes: &["sk-ant-"],
        charset: Charset::Key,
        min: 80,
        exact: None,
    },
    Rule {
        provider: "OpenAI",
        prefixes: &["sk-proj-", "sk-svcacct-", "sk-admin-", "sk-"],
        charset: Charset::Key,
        min: 40,
        exact: None,
    },
    Rule {
        provider: "GitHub",
        prefixes: &["ghp_", "gho_", "ghu_", "ghs_", "ghr_"],
        charset: Charset::Alnum,
        min: 36,
        exact: None,
    },
    Rule {
        provider: "GitHub",
        prefixes: &["github_pat_"],
        charset: Charset::Key,
        min: 60,
        exact: None,
    },
    Rule {
        provider: "AWS",
        prefixes: &["AKIA", "ASIA"],
        charset: Charset::UpperDigit,
        min: 16,
        exact: Some(16),
    },
    Rule {
        provider: "Slack",
        prefixes: &["xoxb-", "xoxa-", "xoxp-", "xoxr-", "xoxs-"],
        charset: Charset::Slack,
        min: 10,
        exact: None,
    },
    Rule {
        provider: "GitLab",
        prefixes: &["glpat-"],
        charset: Charset::Key,
        min: 20,
        exact: None,
    },
    Rule {
        provider: "Stripe",
        prefixes: &["sk_live_"],
        charset: Charset::Alnum,
        min: 24,
        exact: None,
    },
    Rule {
        provider: "Stripe",
        prefixes: &["rk_live_"],
        charset: Charset::Alnum,
        min: 24,
        exact: None,
    },
    Rule {
        provider: "Google",
        prefixes: &["AIza"],
        charset: Charset::Key,
        min: 35,
        exact: Some(35),
    },
];

/// v1 `TEST_KEY`: test/publishable keys are not
/// secrets.
fn is_test_key(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["sk_test_", "pk_test_", "pk_live_", "rk_test_", "sk-test"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

/// Shannon entropy in bits per character (v1).
#[expect(
    clippy::cast_precision_loss,
    reason = "character counts in a selection"
)]
fn entropy(text: &str) -> f64 {
    if text.is_empty() {
        return 0.0;
    }
    let mut counts = [0_usize; 256];
    for byte in text.bytes() {
        counts[usize::from(byte)] += 1;
    }
    let len = text.chars().count() as f64;
    counts
        .iter()
        .filter(|count| **count > 0)
        .map(|count| {
            let p = *count as f64 / len;
            -p * p.log2()
        })
        .sum()
}

/// A long value that looks random (v1
/// `looksRandom`): hex above 3 bits/char, anything
/// else above 4. Paths, URLs, SHAs and UUIDs never
/// are.
fn looks_random(value: &str) -> bool {
    let hex = value.bytes().all(|b| b.is_ascii_hexdigit());
    if hex && (value.len() == 40 || value.len() == 64) {
        return false;
    }
    if is_uuid(value) || is_test_key(value) {
        return false;
    }
    if has_scheme(value) || value.starts_with(['~', '.', '\\']) {
        return false;
    }
    if value.contains('/') && !is_base64(value) {
        return false;
    }
    entropy(value) >= if hex { 3.0 } else { 4.0 }
}

fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    value.len() == 36
        && [8, 13, 18, 23].iter().all(|at| bytes[*at] == b'-')
        && bytes
            .iter()
            .enumerate()
            .all(|(at, b)| [8, 13, 18, 23].contains(&at) || b.is_ascii_hexdigit())
}

fn has_scheme(value: &str) -> bool {
    let Some((scheme, _)) = value.split_once("://") else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

fn is_base64(value: &str) -> bool {
    let body = value.trim_end_matches('=');
    value.len() - body.len() <= 2
        && !body.is_empty()
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
}

/// Documentation placeholder passwords are not
/// secrets (v1 `PLACEHOLDER_PASSWORD`; the exact
/// list is approximated here — the common spellings
/// plus template shapes).
fn is_placeholder_password(password: &str) -> bool {
    let lower = password.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "password"
            | "passwd"
            | "pass"
            | "changeme"
            | "change-me"
            | "example"
            | "placeholder"
            | "redacted"
            | "secret"
            | "your-password"
            | "your_password"
            | "xxx"
            | "xxxx"
            | "123456"
            | "12345678"
            | "letmein"
            | "admin"
            | "root"
            | "test"
            | "demo"
            | "sample"
            | "default"
            | "none"
            | "null"
            | "todo"
    ) || lower.starts_with("your-")
        || lower.starts_with("your_")
        || (lower.starts_with('<') && lower.ends_with('>'))
        || (lower.starts_with("${") && lower.ends_with('}'))
        || (lower.starts_with("{{") && lower.ends_with("}}"))
        || lower.chars().all(|c| c == 'x' || c == '*')
}

/// The `NAME=` right before `at`, where it starts
/// (v1 `assignmentBefore`): the left side has to
/// look like a variable name, so prose ("here it
/// is: …") is not an assignment.
fn assignment_before(text: &str, at: usize) -> Option<usize> {
    let lead_start = text[..at]
        .char_indices()
        .rev()
        .nth(199)
        .map_or(0, |(i, _)| i);
    let lead = &text[lead_start..at];
    // (?:^|[\s;,])((?:export\s+)?NAME\s*[=:]\s*["']?)$
    let trimmed = lead.trim_end_matches(['"', '\'']);
    let trimmed = trimmed.trim_end();
    let body = trimmed.strip_suffix(['=', ':'])?;
    let body = body.trim_end();
    let name_start = body
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
        .map_or(0, |i| {
            i + body[i..].chars().next().map_or(1, char::len_utf8)
        });
    let name = &body[name_start..];
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let separator = trimmed[body.len()..].chars().next()?;
    let looks_like_name = name.contains(['_', '.', '-'])
        || [
            "key",
            "token",
            "secret",
            "passw",
            "credential",
            "auth",
            "api",
        ]
        .iter()
        .any(|word| name.to_ascii_lowercase().contains(word))
        || (separator == '='
            && name.len() >= 3
            && name
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()));
    if !looks_like_name {
        return None;
    }
    // The assignment starts at `export` when present,
    // and only at a word edge (start or [\s;,]).
    let mut start = name_start;
    let before = body[..name_start].trim_end();
    if let Some(export_at) = before.to_ascii_lowercase().rfind("export")
        && before[export_at + 6..].trim().is_empty()
        && (export_at == 0
            || before[..export_at].ends_with(|c: char| c.is_whitespace() || c == ';' || c == ','))
    {
        start = export_at;
    }
    if start > 0 && !body[..start].ends_with(|c: char| c.is_whitespace() || c == ';' || c == ',') {
        return None;
    }
    Some(lead_start + start)
}

/// Every secret-looking run in `text`, in text
/// order (v1 `findSecrets`): overlapping readings
/// of one run count once, earliest then longest.
pub fn find_secrets(text: &str) -> Vec<SecretMatch> {
    let bytes = text.as_bytes();
    let mut found: Vec<SecretMatch> = Vec::new();
    let add = |found: &mut Vec<SecretMatch>,
               index: usize,
               len: usize,
               provider: &'static str,
               assignment: Option<Option<usize>>| {
        // assignment: None = look it up, Some(None) =
        // never (PEM), Some(Some(at)) = known start.
        let start_at = match assignment {
            None => assignment_before(text, index),
            Some(known) => known,
        };
        let start = start_at.unwrap_or(index);
        let mut end = index + len;
        if start_at.is_some()
            && index > 0
            && matches!(bytes[index - 1], b'"' | b'\'')
            && bytes.get(end) == Some(&bytes[index - 1])
        {
            end += 1;
        }
        found.push(SecretMatch {
            start,
            end,
            provider,
        });
    };

    for rule in RULES {
        for prefix in rule.prefixes {
            let mut from = 0;
            while let Some(hit) = text[from..].find(prefix) {
                let at = from + hit;
                from = at + 1;
                if !at_boundary(bytes, at) {
                    continue;
                }
                // OpenAI's bare `sk-` never reads an
                // Anthropic key (v1 negative lookahead).
                if *prefix == "sk-" && text[at..].starts_with("sk-ant-") {
                    continue;
                }
                let run_at = at + prefix.len();
                let run = run_len(bytes, run_at, |b| rule.charset.allows(b));
                let matched = match rule.exact {
                    Some(exact) => {
                        run >= exact && bytes.get(run_at + exact).is_none_or(|b| !is_key_char(*b))
                    }
                    None => run >= rule.min,
                };
                if !matched {
                    continue;
                }
                let len = prefix.len() + rule.exact.unwrap_or(run);
                if is_test_key(&text[at..at + len]) {
                    continue;
                }
                add(&mut found, at, len, rule.provider, None);
            }
        }
    }

    // PEM private key block, through its END line
    // (or to the end of a short paste).
    let mut from = 0;
    while let Some(hit) = text[from..].find("-----BEGIN ") {
        let at = from + hit;
        from = at + 1;
        let Some(head_end) = text[at..].find("PRIVATE KEY-----") else {
            continue;
        };
        let head = &text[at + 11..at + head_end];
        if !head.bytes().all(|b| b.is_ascii_uppercase() || b == b' ') {
            continue;
        }
        let body_at = at + head_end + "PRIVATE KEY-----".len();
        let end = match text[body_at..].find("-----END ") {
            Some(end_hit) => {
                let end_at = body_at + end_hit;
                match text[end_at..].find("PRIVATE KEY-----") {
                    Some(tail) => end_at + tail + "PRIVATE KEY-----".len(),
                    None => text.len(),
                }
            }
            None => text.len(),
        };
        let len = text[at..end].trim_end().len();
        add(&mut found, at, len, "a private key", Some(None));
    }

    // Long JWTs only (v1: at least 100 chars).
    let mut from = 0;
    while let Some(hit) = text[from..].find("eyJ") {
        let at = from + hit;
        from = at + 1;
        if !at_boundary(bytes, at) {
            continue;
        }
        let mut parts = 0;
        let mut cursor = at;
        loop {
            let run = run_len(bytes, cursor, is_key_char);
            if run < if parts < 2 { 13 } else { 10 }
                || parts < 2 && !text[cursor..].starts_with("eyJ")
            {
                break;
            }
            parts += 1;
            cursor += run;
            if parts == 3 || bytes.get(cursor) != Some(&b'.') {
                break;
            }
            cursor += 1;
        }
        if parts == 3 && cursor - at >= 100 {
            add(&mut found, at, cursor - at, "a JWT", None);
        }
    }

    // scheme://user:password@host
    let mut from = 0;
    while let Some(hit) = text[from..].find("://") {
        let scheme_end = from + hit;
        from = scheme_end + 3;
        let scheme_start = text[..scheme_end]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-')))
            .map_or(0, |i| i + 1);
        let scheme = &text[scheme_start..scheme_end];
        if scheme.is_empty()
            || !scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            || (scheme_start > 0
                && text[..scheme_start].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        {
            continue;
        }
        let rest = &text[scheme_end + 3..];
        let Some(colon) = rest.find(':') else {
            continue;
        };
        let user = &rest[..colon];
        if user.is_empty()
            || user
                .bytes()
                .any(|b| b.is_ascii_whitespace() || b == b'/' || b == b'@')
        {
            continue;
        }
        let after = &rest[colon + 1..];
        let Some(at_sign) = after.find('@') else {
            continue;
        };
        let password = &after[..at_sign];
        if password.is_empty()
            || password
                .bytes()
                .any(|b| b.is_ascii_whitespace() || b == b'/')
        {
            continue;
        }
        let tail = &after[at_sign + 1..];
        let tail_len = tail.find(|c: char| c.is_whitespace()).unwrap_or(tail.len());
        if tail_len == 0 || is_placeholder_password(password) {
            continue;
        }
        let len = scheme_end + 3 - scheme_start + colon + 1 + at_sign + 1 + tail_len;
        add(&mut found, scheme_start, len, "a service URL", None);
    }

    // NAME_KEY=value with a random-looking value:
    // entropy is only a second signal, right after
    // a key-like name.
    for (at, _) in text.match_indices(['=', ':']) {
        // Walk back over the name.
        let before = &text[..at];
        let name_end = before.trim_end().len();
        let name_start = before[..name_end]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(0, |i| i + 1);
        let name = &before[name_start..name_end];
        let upper = name.to_ascii_uppercase();
        let key_like = ["KEY", "TOKEN", "SECRET", "PASSWORD", "PASSWD", "CREDENTIAL"]
            .iter()
            .any(|word| upper.ends_with(word) || upper.ends_with(&format!("{word}S")));
        if !key_like
            || name.is_empty()
            || !name.starts_with(|c: char| c.is_ascii_alphabetic())
            || (name_start > 0
                && text[..name_start].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        {
            continue;
        }
        // Optional `export ` before the name.
        let mut start = name_start;
        let lead = text[..name_start].trim_end();
        if lead.to_ascii_lowercase().ends_with("export")
            && (lead.len() == 6
                || !lead[..lead.len() - 6]
                    .ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        {
            start = lead.len() - 6;
        }
        let after = text[at + 1..].trim_start();
        let value_at = text.len() - after.len();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'');
        let value_text = if quote.is_some() { &after[1..] } else { after };
        let value_len = value_text
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .unwrap_or(value_text.len());
        let value = &value_text[..value_len];
        if value_len < 32 || !looks_random(value) {
            continue;
        }
        let value_start = value_at + usize::from(quote.is_some());
        add(
            &mut found,
            value_start,
            value_len,
            "a key",
            Some(Some(start)),
        );
    }

    found.sort_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
    let mut accepted: Vec<SecretMatch> = Vec::new();
    for hit in found {
        if accepted.last().is_some_and(|last| hit.start < last.end) {
            continue;
        }
        accepted.push(hit);
    }
    accepted
}

/// The first secret in `text`, if any (v1
/// `findSecret`).
pub fn find_secret(text: &str) -> Option<SecretMatch> {
    find_secrets(text).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v1 test `rand`: fake keys built from
    /// characters so no scanner mistakes this file
    /// for a leak.
    fn rand(length: usize, seed: u32) -> String {
        let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
            .chars()
            .collect();
        let mut x = seed;
        let mut out = String::new();
        for _ in 0..length {
            x = (x.wrapping_mul(1_103_515_245).wrapping_add(12_345)) & 0x7fff_ffff;
            out.push(alphabet[((x >> 8) as usize) % alphabet.len()]);
        }
        out
    }

    #[test]
    fn prefix_rules_name_the_provider() {
        let cases: Vec<(&str, String)> = vec![
            ("Anthropic", format!("sk-ant-api03-{}", rand(88, 7))),
            ("OpenAI", format!("sk-proj-{}", rand(48, 3))),
            ("GitHub", format!("ghp_{}", rand(36, 5))),
            (
                "GitHub",
                format!("github_pat_{}_{}", rand(22, 9), rand(59, 11)),
            ),
            ("Slack", format!("xoxb-{}-{}", rand(12, 2), rand(24, 4))),
            ("GitLab", format!("glpat-{}", rand(20, 6))),
            ("Stripe", format!("sk_live_{}", rand(30, 8))),
            ("Stripe", format!("rk_live_{}", rand(30, 8))),
            ("Google", format!("AIza{}", rand(35, 12))),
            ("AWS", format!("AKIA{}", "IOSFODNN7EXAMPLE")),
        ];
        for (provider, key) in cases {
            let text = format!("here it is: {key} thanks");
            let hit = find_secret(&text).expect("secret");
            assert_eq!(hit.provider, provider, "{key}");
            assert_eq!(&text[hit.start..hit.end], key);
        }
    }

    #[test]
    fn private_key_jwt_and_url_shapes() {
        let block = format!(
            "-----BEGIN OPENSSH PRIVATE KEY-----\n{}\n{}\n-----END OPENSSH PRIVATE KEY-----",
            rand(60, 7),
            rand(60, 2)
        );
        let hit = find_secret(&format!("use this\n{block}\nplease")).expect("pem");
        assert_eq!(hit.provider, "a private key");
        let jwt = format!("eyJ{}.eyJ{}.{}", rand(40, 7), rand(60, 2), rand(43, 3));
        assert_eq!(find_secret(&jwt).expect("jwt").provider, "a JWT");
        let short = format!("eyJ{}.eyJ{}.{}", rand(12, 7), rand(12, 2), rand(12, 3));
        assert!(find_secret(&short).is_none());
        let url = format!("postgres://app:{}@db.internal:5432/main", rand(20, 7));
        assert_eq!(find_secret(&url).expect("url").provider, "a service URL");
        assert!(find_secret("postgres://user:password@localhost:5432/main").is_none());
        assert!(find_secret("https://example.com/docs?x=1").is_none());
    }

    #[test]
    fn assignment_entropy_and_non_secrets() {
        let value = rand(40, 21);
        let hit = find_secret(&format!("ACME_API_TOKEN={value}")).expect("assignment");
        assert_eq!(hit.provider, "a key");
        assert_eq!(hit.start, 0);
        assert!(find_secret(&format!("some random text {value}")).is_none());
        assert!(find_secret("ACME_API_TOKEN=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").is_none());
        for text in [
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
            "COMMIT_SHA_KEY=4b825dc642cb6eb9a060e54bf8d69288fbee4904",
            "REQUEST_KEY=123e4567-e89b-12d3-a456-426614174000",
            "KEY_FILE=/Users/mymac/projects/ade/apps/gpuix/src/composer/key.pem",
            "please use the existing helper in the composer folder for this",
            "sk-learn is a library",
        ] {
            assert!(find_secret(text).is_none(), "{text}");
        }
        let test_key = format!("sk_test_{}", rand(30, 7));
        assert!(find_secret(&test_key).is_none());
        let github = format!("ghp_{}", rand(36, 5));
        assert!(find_secret(&format!("x{github}")).is_none());
    }
}

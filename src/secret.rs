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
//! placeholders. Callers: the terminal explain/fix
//! hold (`crate::rest`) and the composer paste
//! catcher (docs/secret-catch-r38.md).

/// One secret-looking run (v1 `SecretMatch`): byte
/// range to replace, the value itself (without a
/// `NAME=` prefix or quotes), provider label, and
/// the variable name to store it under. The value
/// is held in memory only and never Debug-printed
/// or logged.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretMatch {
    /// Byte start of the run (assignment included).
    pub start: usize,
    /// Byte end of the run.
    pub end: usize,
    /// The secret itself.
    pub value: String,
    /// "Anthropic", "GitHub", …; "a key" when only
    /// entropy decided, "a private key" / "a JWT" /
    /// "a service URL" for those shapes.
    pub provider: &'static str,
    /// Valid env name (`^[A-Z_][A-Z0-9_]*$`).
    pub name: String,
}

impl std::fmt::Debug for SecretMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretMatch")
            .field("start", &self.start)
            .field("end", &self.end)
            .field("value", &"<redacted>")
            .field("provider", &self.provider)
            .field("name", &self.name)
            .finish()
    }
}

/// Fewer inserted characters than this are never a
/// pasted secret (v1 `MIN_INSERT`).
pub const MIN_INSERT: usize = 16;

/// A valid variable name from anything name-like
/// (v1 `toEnvName`): `apiKey` → `API_KEY`,
/// `my-token` → `MY_TOKEN`. `None` when nothing is
/// left or it runs past 128 chars.
#[must_use]
pub fn to_env_name(raw: &str) -> Option<String> {
    let mut spaced = String::new();
    let mut prev: Option<char> = None;
    for c in raw.chars() {
        if prev.is_some_and(|p| {
            (p.is_ascii_lowercase() || p.is_ascii_digit()) && c.is_ascii_uppercase()
        }) {
            spaced.push('_');
        }
        spaced.push(c);
        prev = Some(c);
    }
    let mut name = String::new();
    for c in spaced.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            name.push(c.to_ascii_uppercase());
        } else if !name.ends_with('_') {
            name.push('_');
        }
    }
    let name = name.trim_matches('_').to_owned();
    if name.is_empty() || name.len() > 128 {
        return None;
    }
    Some(if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{name}")
    } else {
        name
    })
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
    /// Default env name (v1 `RULES[].name`).
    name: &'static str,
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
        name: "ANTHROPIC_API_KEY",
        prefixes: &["sk-ant-"],
        charset: Charset::Key,
        min: 80,
        exact: None,
    },
    Rule {
        provider: "OpenAI",
        name: "OPENAI_API_KEY",
        prefixes: &["sk-proj-", "sk-svcacct-", "sk-admin-", "sk-"],
        charset: Charset::Key,
        min: 40,
        exact: None,
    },
    Rule {
        provider: "GitHub",
        name: "GITHUB_TOKEN",
        prefixes: &["ghp_", "gho_", "ghu_", "ghs_", "ghr_"],
        charset: Charset::Alnum,
        min: 36,
        exact: None,
    },
    Rule {
        provider: "GitHub",
        name: "GITHUB_TOKEN",
        prefixes: &["github_pat_"],
        charset: Charset::Key,
        min: 60,
        exact: None,
    },
    Rule {
        provider: "AWS",
        name: "AWS_ACCESS_KEY_ID",
        prefixes: &["AKIA", "ASIA"],
        charset: Charset::UpperDigit,
        min: 16,
        exact: Some(16),
    },
    Rule {
        provider: "Slack",
        name: "SLACK_BOT_TOKEN",
        prefixes: &["xoxb-", "xoxa-", "xoxp-", "xoxr-", "xoxs-"],
        charset: Charset::Slack,
        min: 10,
        exact: None,
    },
    Rule {
        provider: "GitLab",
        name: "GITLAB_TOKEN",
        prefixes: &["glpat-"],
        charset: Charset::Key,
        min: 20,
        exact: None,
    },
    Rule {
        provider: "Stripe",
        name: "STRIPE_SECRET_KEY",
        prefixes: &["sk_live_"],
        charset: Charset::Alnum,
        min: 24,
        exact: None,
    },
    Rule {
        provider: "Stripe",
        name: "STRIPE_RESTRICTED_KEY",
        prefixes: &["rk_live_"],
        charset: Charset::Alnum,
        min: 24,
        exact: None,
    },
    Rule {
        provider: "Google",
        name: "GOOGLE_API_KEY",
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
/// and the name it suggests (v1
/// `assignmentBefore`): the left side has to look
/// like a variable name, so prose ("here it is:
/// …") is not an assignment. A generic left side
/// (`key=…`) suggests nothing, so the prefix's own
/// name wins.
fn assignment_before(text: &str, at: usize) -> Option<(usize, Option<String>)> {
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
    let suggested = to_env_name(name).filter(|n| {
        !matches!(
            n.as_str(),
            "KEY"
                | "API_KEY"
                | "APIKEY"
                | "TOKEN"
                | "SECRET"
                | "PASSWORD"
                | "PASSWD"
                | "CREDENTIAL"
                | "CREDENTIALS"
        )
    });
    Some((lead_start + start, suggested))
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
               name: &str,
               assignment: Option<Option<(usize, Option<String>)>>| {
        // assignment: None = look it up, Some(None) =
        // never (PEM), Some(Some(..)) = known.
        let found_assignment = match assignment {
            None => assignment_before(text, index),
            Some(known) => known,
        };
        let start = found_assignment.as_ref().map_or(index, |(at, _)| *at);
        let mut end = index + len;
        if found_assignment.is_some()
            && index > 0
            && matches!(bytes[index - 1], b'"' | b'\'')
            && bytes.get(end) == Some(&bytes[index - 1])
        {
            end += 1;
        }
        let name = found_assignment
            .and_then(|(_, suggested)| suggested)
            .unwrap_or_else(|| name.to_owned());
        found.push(SecretMatch {
            start,
            end,
            value: text[index..index + len].to_owned(),
            provider,
            name,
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
                add(&mut found, at, len, rule.provider, rule.name, None);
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
        add(
            &mut found,
            at,
            len,
            "a private key",
            "PRIVATE_KEY",
            Some(None),
        );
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
            add(&mut found, at, cursor - at, "a JWT", "JWT", None);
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
        let lower = scheme.to_ascii_lowercase();
        let name = if [
            "postgres",
            "postgresql",
            "mysql",
            "mongodb",
            "redis",
            "amqp",
        ]
        .contains(&lower.as_str())
        {
            "DATABASE_URL"
        } else {
            "SERVICE_URL"
        };
        add(&mut found, scheme_start, len, "a service URL", name, None);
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
        let name = to_env_name(name).unwrap_or_else(|| "API_KEY".to_owned());
        add(
            &mut found,
            value_start,
            value_len,
            "a key",
            &name.clone(),
            Some(Some((start, Some(name)))),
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

/// What `next` inserted compared to `previous`
/// (v1 `insertedRange`): common prefix/suffix are
/// kept, the rest is the insert. A replacement
/// counts; `None` when nothing new is there (a
/// deletion, or no change). Byte range in `next`,
/// widened to char boundaries.
#[must_use]
pub fn inserted_range(previous: &str, next: &str) -> Option<(usize, usize)> {
    if next.starts_with(previous) {
        return (next.len() > previous.len()).then_some((previous.len(), next.len()));
    }
    if previous.starts_with(next) {
        return None;
    }
    let (prev, nxt) = (previous.as_bytes(), next.as_bytes());
    let max = prev.len().min(nxt.len());
    let mut start = 0;
    while start < max && prev[start] == nxt[start] {
        start += 1;
    }
    let mut tail = 0;
    while tail < max - start && prev[prev.len() - 1 - tail] == nxt[nxt.len() - 1 - tail] {
        tail += 1;
    }
    let mut end = next.len() - tail;
    if end <= start {
        return None;
    }
    while start > 0 && !next.is_char_boundary(start) {
        start -= 1;
    }
    while end < next.len() && !next.is_char_boundary(end) {
        end += 1;
    }
    Some((start, end))
}

/// Every recognized key in one insert (v1
/// `scanInsertedSecrets`): a paste of two keys
/// holds both. Inserts under `MIN_INSERT`
/// characters are never scanned.
#[must_use]
pub fn scan_inserted(text: &str, range: Option<(usize, usize)>) -> Vec<SecretMatch> {
    let Some((from, to)) = range else {
        return Vec::new();
    };
    if text[from..to].chars().count() < MIN_INSERT {
        return Vec::new();
    }
    find_secrets(text)
        .into_iter()
        .filter(|hit| {
            // The value (not just the assignment)
            // overlaps the inserted run (v1).
            let value_at = hit.start + hit.end.saturating_sub(hit.value.len());
            value_at < to && hit.end > from
        })
        .collect()
}

/// The hits newly held next to the keys already
/// waiting (v1 `newHeldSecrets`): a value kept as
/// text is not flagged again, a run already held
/// is not held twice, and a suggested name another
/// held key carries gets a `_2`, `_3`… suffix.
#[must_use]
pub fn new_held(held: &[SecretMatch], hits: Vec<SecretMatch>, kept: &[String]) -> Vec<SecretMatch> {
    let mut names: Vec<String> = held.iter().map(|hit| hit.name.clone()).collect();
    let mut fresh: Vec<SecretMatch> = Vec::new();
    for mut hit in hits {
        if kept.iter().any(|value| value == &hit.value) {
            continue;
        }
        if held.iter().chain(&fresh).any(|other| {
            other.value == hit.value && other.start == hit.start && other.end == hit.end
        }) {
            continue;
        }
        if names.contains(&hit.name) {
            let base: String = hit.name.chars().take(124).collect();
            let mut n = 2;
            while names.contains(&format!("{base}_{n}")) {
                n += 1;
            }
            hit.name = format!("{base}_{n}");
        }
        names.push(hit.name.clone());
        fresh.push(hit);
    }
    fresh
}

/// Where each held key sits in `text` now, aligned
/// with `held` (v1 `relocateHeldSecrets`): `None`
/// for a key deleted or edited into something
/// else, so resolving one never releases another.
/// Identical values pair with the nearest
/// occurrence.
#[must_use]
pub fn relocate(held: &[SecretMatch], text: &str) -> Vec<Option<SecretMatch>> {
    let occurrences = find_secrets(text);
    let mut used = vec![false; occurrences.len()];
    held.iter()
        .map(|hit| {
            let mut best: Option<usize> = None;
            for (i, occ) in occurrences.iter().enumerate() {
                if used[i] || occ.value != hit.value {
                    continue;
                }
                if best.is_none_or(|b| {
                    occ.start.abs_diff(hit.start) < occurrences[b].start.abs_diff(hit.start)
                }) {
                    best = Some(i);
                }
            }
            let at = best?;
            used[at] = true;
            let found = &occurrences[at];
            Some(SecretMatch {
                start: found.start,
                end: found.end,
                ..hit.clone()
            })
        })
        .collect()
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
    #[test]
    fn names_values_and_insert_scan() {
        // v1 secretCatcher.test.ts: provider default
        // names, assignment name wins, generic LHS
        // falls back, value excludes NAME=/quotes.
        let key = format!("sk-proj-{}", rand(48, 3));
        let hit = find_secret(&key).expect("bare");
        assert_eq!(hit.name, "OPENAI_API_KEY");
        assert_eq!(hit.value, key);
        let hit = find_secret(&format!("MY_TOKEN=\"{key}\"")).expect("assigned");
        assert_eq!(hit.name, "MY_TOKEN");
        assert_eq!(hit.value, key);
        assert_eq!(hit.start, 0);
        let hit = find_secret(&format!("api_key={key}")).expect("generic");
        assert_eq!(hit.name, "OPENAI_API_KEY");
        assert_eq!(to_env_name("apiKey").as_deref(), Some("API_KEY"));
        assert_eq!(to_env_name("my-token").as_deref(), Some("MY_TOKEN"));
        assert_eq!(to_env_name("9lives").as_deref(), Some("_9LIVES"));
        assert_eq!(to_env_name("---"), None);
        // Insert scan: only the inserted run, both
        // keys, short inserts never scanned.
        let other = format!("ghp_{}", rand(36, 5));
        let next = format!("hi {key} and {other} bye");
        let range = inserted_range("hi  bye", &next);
        let hits = scan_inserted(&next, range);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[1].name, "GITHUB_TOKEN");
        assert!(scan_inserted(&next, Some((0, 4))).is_empty());
        assert_eq!(inserted_range("abc", "abc"), None);
        assert_eq!(inserted_range("abcdef", "abc"), None);
        assert_eq!(inserted_range("abc", "abXc"), Some((2, 3)));
        // Kept values and already-held runs are not
        // re-held; name collisions suffix.
        let kept = vec![key.clone()];
        assert_eq!(new_held(&[], hits.clone(), &kept).len(), 1);
        assert!(new_held(&hits, hits.clone(), &[]).is_empty());
        let dupe = scan_inserted(&format!("{key} {key}"), Some((0, key.len() * 2 + 1)));
        let fresh = new_held(&[], dupe, &[]);
        assert_eq!(fresh.len(), 2);
        assert_eq!(fresh[1].name, "OPENAI_API_KEY_2");
        // Relocate: edited-away drops, shifted stays.
        let moved = relocate(&hits, &format!("xx {next}"));
        assert_eq!(moved[0].as_ref().map(|h| h.start), Some(hits[0].start + 3));
        let gone = relocate(&hits, "nothing here");
        assert!(gone.iter().all(Option::is_none));
        // The value never Debug-prints.
        assert!(!format!("{:?}", hits[0]).contains(&key));
    }
}

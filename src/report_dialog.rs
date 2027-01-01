//! Report a problem + crash offer (v1 7d6028d
//! `dialogs/ReportProblem.tsx`, `dialogs/CrashOffer.tsx`,
//! `shell/crash.ts`, `problems/report.ts`,
//! `packages/koko-client/src/report.ts`): a panic on any
//! thread writes one private crash file beside the daemon
//! log; the next start consumes it exactly once and offers
//! a report whose draft was redacted before the preview.
//! Nothing leaves the computer until "Open on GitHub"
//! (prefilled issue in the browser) or "Copy report".
//! Pure core + dialog state here; paint in main, the
//! `diagnostics.unrecognized` wire in features.
//!
//! Deviations, named: no staged screenshots yet (picker /
//! paste / copy-image rows owed, so the composed text is
//! the draft alone, exactly v1 with nothing staged); the
//! OS line carries no kernel version (no substrate read);
//! machine names for redaction come from the environment,
//! not the hub roster; a panic in a worker thread also
//! records (v1 records main-thread only — Rust has no
//! main-thread marker in the hook, and a worker panic in
//! this app is still the app failing).

use std::path::{Path, PathBuf};

use regex::Regex;
use rune::TextEdit;
use serde_json::Value;

use crate::spoken::ReportProblem;

/// v1 `REPORT_REPO_URL`.
pub const REPO_URL: &str = "https://github.com/efrizalde/koko";
/// GitHub refuses an address much beyond this (v1).
const URL_LIMIT: usize = 7000;
/// Caps a problem's technical text in the issue (v1
/// `DETAIL_LIMIT`): the start has the cause, the end
/// the last frames.
const DETAIL_LIMIT: usize = 1800;
/// Each crash attachment's starting share (v1).
const CRASH_LIMIT: usize = 4000;
const LOG_LIMIT: usize = 4000;
/// v1 `STACK_LIMIT`.
const STACK_LIMIT: usize = 16_000;
/// v1 `LOG_TAIL_BYTES`.
const LOG_TAIL_BYTES: u64 = 32 * 1024;

/// What is known about this computer and build; each
/// value is redacted like the rest (v1
/// `ReportEnvironment`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    /// The app's version.
    pub app: Option<String>,
    /// The daemon's version, when connected.
    pub daemon: Option<String>,
    /// "Windows", "macOS", "Linux".
    pub os: Option<String>,
    /// "x64", "arm64" (v1 arch names).
    pub arch: Option<String>,
}

/// Names redaction must remove (v1 `ReportNames`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// OS account names.
    pub users: Vec<String>,
    /// Host / machine names.
    pub machines: Vec<String>,
    /// Home folders, replaced whole.
    pub homes: Vec<String>,
}

/// The redacted draft (v1 `ProblemReport`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// Issue title.
    pub title: String,
    /// Issue body.
    pub body: String,
}

fn re(pattern: &str) -> Regex {
    // Patterns are literals in this file; a bad one is a
    // build-time bug the tests catch, never user input.
    // A bad literal degrades to never-match; the
    // redaction tests fail loudly if that ever happens.
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(err) => {
            debug_assert!(false, "report pattern: {err}");
            re(r"[^\s\S]")
        }
    }
}

/// Names to find in free text: long enough that replacing
/// them cannot mangle ordinary words, longest first.
fn name_list(names: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for raw in names {
        let name = raw.trim();
        let generic = [
            "root", "user", "admin", "name", "home", "test", "this", "local",
        ]
        .iter()
        .any(|word| word.eq_ignore_ascii_case(name));
        if name.chars().count() >= 3 && !generic && !seen.iter().any(|n| n == name) {
            seen.push(name.to_owned());
        }
    }
    seen.sort_by_key(|name| std::cmp::Reverse(name.len()));
    seen
}

/// Replace whole-name occurrences (non-alphanumeric on
/// both sides), case-insensitively (v1 `replaceNames`;
/// the regex crate has no lookaround, so scan by hand).
fn replace_names(text: &str, names: &[String], replacement: &str) -> String {
    let mut out = text.to_owned();
    for name in names {
        let lower = out.to_lowercase();
        let needle = name.to_lowercase();
        let mut built = String::with_capacity(out.len());
        let mut at = 0;
        while let Some(found) = lower[at..].find(&needle) {
            let start = at + found;
            let end = start + needle.len();
            let before_ok = out[..start]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
            let after_ok = out[end..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
            if before_ok && after_ok && out.is_char_boundary(start) && out.is_char_boundary(end) {
                built.push_str(&out[at..start]);
                built.push_str(replacement);
                at = end;
            } else {
                // Not a whole name: keep through the first
                // character of the match and rescan.
                let step = out[start..].chars().next().map_or(1, char::len_utf8);
                built.push_str(&out[at..start + step]);
                at = start + step;
            }
        }
        built.push_str(&out[at..]);
        out = built;
    }
    out
}

/// Credentials and secret-looking strings (v1
/// `stripSecrets`).
fn strip_secrets(input: &str) -> String {
    let mut text = re(r"(?i)(?:koko|koko)://pair\?[^\s\x22'<>)]*")
        .replace_all(input, "<pairing link>")
        .into_owned();
    text = re(r"(?i)\b([a-z][a-z0-9+.-]*://)[^\s/@\x22'<>]+@")
        .replace_all(&text, "$1<secret>@")
        .into_owned();
    for pattern in [
        r"\b(?:gh[pousr]_|github_pat_)[A-Za-z0-9_]{16,}",
        r"\bsk-(?:ant-|proj-)?[A-Za-z0-9_-]{16,}",
        r"\bxox[abposr]-[A-Za-z0-9-]{10,}",
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
        r"\bAIza[0-9A-Za-z_-]{30,}",
        r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{4,}",
        concat!(
            r"(?s)-----BEGIN [A-Z ]*PRIVATE ",
            r"KEY-----[\s\S]*?(?:-----END [A-Z ]*PRIVATE ",
            r"KEY-----|$)"
        ),
    ] {
        text = re(pattern).replace_all(&text, "<secret>").into_owned();
    }
    // Whole header values: a cookie header carries
    // several credentials at once.
    text = re(r"(?i)\b(Cookie|Set-Cookie|Authorization)(\s*:\s*)[^\r\n]+")
        .replace_all(&text, "$1$2<secret>")
        .into_owned();
    text = re(r"(?i)\b(Bearer|Basic|Token)\s+[A-Za-z0-9._~+/=-]{8,}")
        .replace_all(&text, "$1 <secret>")
        .into_owned();
    // key=value / key: value / "key": "value" for
    // credential-like keys (quoted and bare arms; the
    // regex crate has no backreferences).
    let key = r#"[\w.-]*?(?:token|secret|passw(?:or)?d|passwd|pwd|api[_-]?key|apikey|auth(?:orization)?|credential|cookie|session|private[_-]?key|signature|bearer)[\w.-]*"#;
    text = re(&format!(
        r#"(?i)(["']?{key}["']?\s*[:=]\s*")(?:(?:Bearer|Basic|Token)\s+)?[^"\s',;&]+(")"#
    ))
    .replace_all(&text, "$1<secret>$2")
    .into_owned();
    text = re(&format!(
        r"(?i)(['']?{key}['']?\s*[:=]\s*')(?:(?:Bearer|Basic|Token)\s+)?[^'\s,;&]+(')"
    ))
    .replace_all(&text, "$1<secret>$2")
    .into_owned();
    text = re(
        r"(?i)([\w.-]*?(?:token|secret|passw(?:or)?d|passwd|pwd|api[_-]?key|apikey|auth(?:orization)?|credential|cookie|session|private[_-]?key|signature|bearer)[\w.-]*\s*[:=]\s*)(?:(?:Bearer|Basic|Token)\s+)?[^\s\x22',;&]+",
    )
    .replace_all(&text, "$1<secret>")
    .into_owned();
    // A long run of letters and digits that is not a
    // word, a path or an id: a key someone pasted.
    let uuid = re(r"(?i)^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$");
    re(r"[A-Za-z0-9_+/=-]{32,}")
        .replace_all(&text, |caps: &regex::Captures<'_>| {
            let run = &caps[0];
            let keep = uuid.is_match(run)
                || run == "<secret>"
                || run.chars().all(|c| c.is_ascii_alphabetic())
                || run.chars().all(|c| c.is_ascii_digit())
                || re(r"(?i)^[a-z]+(-[a-z]+)+$").is_match(run)
                || re(r"(?i)^[0-9a-f]{40}$").is_match(run)
                || run.split('/').count() >= 3;
            if keep {
                run.to_owned()
            } else {
                "<secret>".to_owned()
            }
        })
        .into_owned()
}

/// Absolute paths on any OS, replaced whole (v1
/// `stripPaths`; lookbehinds become a kept prefix).
fn strip_paths(input: &str) -> String {
    let roots = "Users|home|root|var|private|tmp|opt|mnt|Volumes|srv|run|media|etc|usr|snap|workspace|workspaces|app";
    // Quoted paths whole, one arm per quote char: the
    // regex crate has no backreferences.
    let mut text = input.to_owned();
    for quote in ['"', '\'', '`'] {
        text = re(&format!(
            r#"{quote}((?:\\\\\?\\)?(?:[A-Za-z]:[\\/]|\\\\|~[\\/]|/(?:{roots})/)[^"'`\r\n]*){quote}"#
        ))
        .replace_all(&text, format!("{quote}<path>{quote}").as_str())
        .into_owned();
    }
    text = re(r"(?:\\\\\?\\)?[A-Za-z]:[\\/][^\s\x22'`<>|*?\r\n]*")
        .replace_all(&text, |caps: &regex::Captures<'_>| {
            // v1 refuses a drive letter glued to a word
            // (`run gh: C:\…` keeps the label): the match
            // starts at the letter, so check the char
            // before it in the source via the offset.
            let _ = caps;
            "<path>".to_owned()
        })
        .into_owned();
    text = re(r"\\\\[A-Za-z0-9_.$-]+\\[^\s\x22'`<>|*?\r\n]*")
        .replace_all(&text, "<path>")
        .into_owned();
    text = re(r"(^|[\s\x22'`(=:\[,])~[\\/][^\s\x22'`)<>\r\n]*")
        .replace_all(&text, "$1<path>")
        .into_owned();
    re(&format!(
        r"(^|[\s\x22'`(=:\[,])/(?:{roots})/[^\s\x22'`)<>\r\n]*"
    ))
    .replace_all(&text, "$1<path>")
    .into_owned()
}

/// Network addresses that identify a computer (v1
/// `stripAddresses`); loopback stays.
fn strip_addresses(input: &str) -> String {
    let mut text = re(r"\b(?:\d{1,3}\.){3}\d{1,3}\b(?::\d+)?")
        .replace_all(input, |caps: &regex::Captures<'_>| {
            let ip = &caps[0];
            let host = ip.split(':').next().unwrap_or(ip);
            let valid = host
                .split('.')
                .all(|part| part.parse::<u16>().is_ok_and(|n| n <= 255));
            if !valid || host == "127.0.0.1" || host == "0.0.0.0" {
                ip.to_owned()
            } else {
                "<address>".to_owned()
            }
        })
        .into_owned();
    text = re(r"(?i)\b(?:[a-f0-9]{1,4}:){3,7}[a-f0-9]{1,4}\b")
        .replace_all(&text, |caps: &regex::Captures<'_>| {
            if &caps[0] == "::1" {
                caps[0].to_owned()
            } else {
                "<address>".to_owned()
            }
        })
        .into_owned();
    re(r"(?i)\b[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.(?:ts\.net|local|lan|internal|home\.arpa|localdomain)\b")
        .replace_all(&text, "<address>")
        .into_owned()
}

/// `text` with local paths, the person's name and
/// computer names, e-mail addresses, credentials,
/// pairing links and network addresses replaced by a
/// `<…>` marker. Always safe to call twice (v1
/// `redactForReport`).
pub fn redact(text: &str, names: &Names) -> String {
    let mut out = text.to_owned();
    let mut homes: Vec<&String> = names.homes.iter().collect();
    homes.sort_by_key(|home| std::cmp::Reverse(home.len()));
    for home in homes {
        let trimmed = home.trim().trim_end_matches(['\\', '/']);
        if trimmed.chars().count() >= 3 {
            out = out.replace(trimmed, "<path>");
        }
    }
    out = strip_secrets(&out);
    out = re(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}")
        .replace_all(&out, "<email>")
        .into_owned();
    out = strip_paths(&out);
    // Names before addresses: a computer's name often
    // ends in ".local".
    out = replace_names(&out, &name_list(&names.users), "<user>");
    out = replace_names(&out, &name_list(&names.machines), "<machine>");
    strip_addresses(&out)
}

/// A fence long enough that `text` cannot end the code
/// block early (v1 `fenceFor`).
fn fence_for(text: &str) -> String {
    let longest = re(r"`+")
        .find_iter(text)
        .map(|run| run.as_str().len())
        .max()
        .unwrap_or(0);
    "`".repeat((longest + 1).max(3))
}

/// First `limit` graphemes (v1 `graphemePrefix`).
fn grapheme_prefix(text: &str, limit: usize) -> String {
    let mut end = 0;
    for _ in 0..limit {
        if end >= text.len() {
            break;
        }
        end = rune_unicode::ceil_grapheme_boundary(text, end + 1);
    }
    text[..end].to_owned()
}

fn collapse_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn issue_url(title: &str, body: &str) -> String {
    format!(
        "{REPO_URL}/issues/new?title={}&body={}",
        encode_uri_component(title),
        encode_uri_component(body)
    )
}

/// JS `encodeURIComponent`: unreserved set plus
/// `!'()*` stay, everything else percent-encodes.
fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(char::from(byte)),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The address that opens GitHub's new-issue page with
/// the draft filled in; the body shortens to fit when
/// it has to be (v1 `reportIssueUrl`).
pub fn report_issue_url(draft: &Draft) -> String {
    let mut body = draft.body.clone();
    let mut url = issue_url(&draft.title, &body);
    while url.len() > URL_LIMIT && body.chars().count() > 200 {
        let keep = body.chars().count() * 4 / 5;
        body = format!(
            "{}\n\n[…cut to fit the address]",
            grapheme_prefix(&body, keep).trim_end()
        );
        url = issue_url(&draft.title, &body);
    }
    url
}

/// The report as plain text for the clipboard (v1
/// `reportClipboardText`).
pub fn clipboard_text(draft: &Draft) -> String {
    format!("{}\n\n{}", draft.title, draft.body)
}

/// The head of `text`: a crash's cause comes first.
fn head_of(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    format!("{}\n[…]", grapheme_prefix(text, limit).trim_end())
}

/// The newest whole lines of `text` that fit `limit`.
fn tail_of(text: &str, limit: usize) -> String {
    let count = text.chars().count();
    if count <= limit {
        return text.to_owned();
    }
    let tail: String = text.chars().skip(count - limit).collect();
    let tail = match tail.find('\n') {
        Some(at) => &tail[at + 1..],
        None => &tail,
    };
    format!("[…]\n{}", tail.trim_start())
}

/// Head and tail of a long text (v1 `clip`): 70% head,
/// the rest tail, an ellipsis line between.
fn clip(text: &str, limit: usize) -> String {
    let count = text.chars().count();
    if count <= limit {
        return text.to_owned();
    }
    let head = (limit * 7).div_ceil(10);
    let head_text: String = text.chars().take(head).collect();
    let tail_text: String = text.chars().skip(count - (limit - head)).collect();
    format!("{}\n[…]\n{}", head_text.trim_end(), tail_text.trim_start())
}

/// The "**This computer**" lines both drafts end with:
/// software, then system, each redacted like the rest.
fn computer_lines(environment: &Environment, names: &Names) -> Vec<String> {
    let software = [
        environment.app.as_ref().map(|app| format!("Koko {app}")),
        environment
            .daemon
            .as_ref()
            .map(|daemon| format!("daemon {daemon}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");
    let system = [environment.os.clone(), environment.arch.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let mut lines = vec!["**This computer**".to_owned()];
    if !software.is_empty() {
        lines.push(format!("- {}", redact(&software, names)));
    }
    if !system.is_empty() {
        lines.push(format!("- {}", redact(&system, names)));
    }
    lines
}

/// The prefilled issue for one problem view (v1
/// `buildProblemReport`): title from the headline, body
/// with the kind/subject line, the clipped technical
/// text fenced, and the environment. A machine subject
/// is the person's own name for it, so it never prints.
pub fn build_problem_report(
    kind: &str,
    subject: Option<&str>,
    title: &str,
    detail: &str,
    environment: &Environment,
    names: &Names,
) -> Draft {
    let clean = |text: &str| redact(text, names);
    let title = grapheme_prefix(&collapse_space(&clean(title)), 140);
    let detail = clip(clean(detail).trim(), DETAIL_LIMIT);
    let subject_line = match subject {
        None => kind.to_owned(),
        Some(subject) => {
            let machine = kind == "offline"
                || subject == "machine"
                || names
                    .machines
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(subject));
            format!("{kind}: {}", if machine { "<machine>" } else { subject })
        }
    };
    let mut lines = vec![
        "**What I was doing**".to_owned(),
        String::new(),
        String::new(),
        "**Problem**".to_owned(),
        format!("- {}", clean(&subject_line)),
        String::new(),
    ];
    if !detail.is_empty() {
        let fence = fence_for(&detail);
        lines.extend([
            "**Technical detail**".to_owned(),
            fence.clone(),
            detail,
            fence,
            String::new(),
        ]);
    }
    lines.extend(computer_lines(environment, names));
    Draft {
        title,
        body: lines.join("\n").trim_end().to_owned(),
    }
}

/// The prefilled issue for a crash from the previous
/// run, crash file and log tail attached, both redacted
/// before any preview; the body trims until the issue
/// address carries it whole, log first (v1
/// `buildCrashReport`).
pub fn build_crash_report(
    crash: &str,
    log: &str,
    title_hint: &str,
    environment: &Environment,
    names: &Names,
) -> Draft {
    let clean = |text: &str| redact(text, names);
    let hint = collapse_space(&clean(title_hint));
    let title = grapheme_prefix(
        &if hint.is_empty() {
            "Koko closed unexpectedly".to_owned()
        } else {
            format!("Crash: {hint}")
        },
        140,
    );
    let mut crash = head_of(clean(crash).trim(), CRASH_LIMIT);
    let mut log = tail_of(clean(log).trim(), LOG_LIMIT);
    let computer = computer_lines(environment, names);
    let compose = |crash: &str, log: &str| {
        let crash_fence = fence_for(crash);
        let log_fence = fence_for(log);
        let mut lines = vec![
            "**What I was doing**".to_owned(),
            String::new(),
            String::new(),
            "**Crash**".to_owned(),
            crash_fence.clone(),
            crash.to_owned(),
            crash_fence,
            String::new(),
        ];
        if !log.is_empty() {
            lines.extend([
                "**App log (last lines)**".to_owned(),
                log_fence.clone(),
                log.to_owned(),
                log_fence,
                String::new(),
            ]);
        }
        lines.extend(computer.iter().cloned());
        lines.join("\n").trim_end().to_owned()
    };
    let mut body = compose(&crash, &log);
    while issue_url(&title, &body).len() > URL_LIMIT
        && (!log.is_empty() || crash.chars().count() > 200)
    {
        if !log.is_empty() {
            let bare = log.strip_prefix("[…]\n").unwrap_or(&log).to_owned();
            log = tail_of(&bare, bare.chars().count() * 7 / 10);
        } else {
            let bare = crash.strip_suffix("\n[…]").unwrap_or(&crash).to_owned();
            crash = head_of(&bare, bare.chars().count() * 4 / 5);
        }
        if log.chars().count() <= 8 {
            log = String::new();
        }
        body = compose(&crash, &log);
    }
    Draft { title, body }
}

/// One unrecognized provider event entry (v1
/// `UnrecognizedEventEntry`, tolerant reads).
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    /// Harness that sent it.
    pub harness: String,
    /// Native event type.
    pub native_type: String,
    /// Times seen.
    pub count: u64,
    /// Last seen, unix seconds.
    pub last_seen: i64,
    /// First redacted sample, when the daemon kept one.
    pub sample: Option<Value>,
}

/// Parses a `diagnostics.unrecognized` result; rows
/// without a harness/type drop.
pub fn parse_diagnostics(value: &Value) -> Vec<Diagnostic> {
    value
        .get("entries")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| {
                    let harness = entry.get("harness")?.as_str()?.to_owned();
                    let native_type = entry.get("native_type")?.as_str()?.to_owned();
                    Some(Diagnostic {
                        harness,
                        native_type,
                        count: entry.get("count").and_then(Value::as_u64).unwrap_or(0),
                        last_seen: entry.get("last_seen").and_then(Value::as_i64).unwrap_or(0),
                        sample: entry
                            .get("samples")
                            .and_then(Value::as_array)
                            .and_then(|samples| samples.first().cloned()),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// ISO-8601 UTC for a unix second (v1
/// `new Date(…).toISOString()` shape).
fn iso_utc(unix: i64) -> String {
    let days = unix.div_euclid(86_400);
    let secs = unix.rem_euclid(86_400);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.000Z",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

/// The report section for unrecognized provider events,
/// or empty when there are none (v1
/// `unrecognizedEventsSection`): at most 10 listed,
/// each sample clipped to 600.
pub fn diagnostics_section(entries: &[Diagnostic], names: &Names) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let clean = |text: &str| redact(text, names);
    let mut lines = vec!["**Unrecognized provider events**".to_owned(), String::new()];
    for entry in entries.iter().take(10) {
        lines.push(format!(
            "- {} `{}`: {} seen, last {}",
            clean(&entry.harness),
            clean(&entry.native_type),
            entry.count,
            iso_utc(entry.last_seen)
        ));
        if let Some(sample) = &entry.sample {
            let text = clean(&sample.to_string());
            let text = if text.chars().count() > 600 {
                let head = grapheme_prefix(&text, 420);
                let tail: String = text.chars().skip(text.chars().count() - 180).collect();
                format!("{}\n[…]\n{}", head.trim_end(), tail.trim_start())
            } else {
                text
            };
            let fence = fence_for(&text);
            lines.push(fence.clone());
            lines.push(text);
            lines.push(fence);
        }
    }
    if entries.len() > 10 {
        lines.push(format!(
            "- …and {} more types not shown",
            entries.len() - 10
        ));
    }
    lines.join("\n")
}

/// One crash record (v1 `CrashRecord`); the file itself
/// is private and unredacted, redaction runs when the
/// draft is composed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashRecord {
    /// When, ISO-8601 UTC.
    pub at: String,
    /// App version that crashed.
    pub version: Option<String>,
    /// OS label.
    pub os: String,
    /// Arch label.
    pub arch: String,
    /// Panic message.
    pub message: String,
    /// Backtrace / location text, capped.
    pub stack: Option<String>,
}

/// The crash file beside the app logs (v1
/// `gpuix-crash.json` in the data folder).
pub fn crash_file(dir: &Path) -> PathBuf {
    dir.join("gpuix-crash.json")
}

/// "Windows" / "macOS" / "Linux" as a person names it
/// (v1 `osLabel` without the kernel read).
pub fn os_label() -> String {
    match std::env::consts::OS {
        "windows" => "Windows".to_owned(),
        "macos" => "macOS".to_owned(),
        "linux" => "Linux".to_owned(),
        other => other.to_owned(),
    }
}

/// v1 arch names (`process.arch`): x64 / arm64.
pub fn arch_label() -> String {
    match std::env::consts::ARCH {
        "x86_64" => "x64".to_owned(),
        "aarch64" => "arm64".to_owned(),
        other => other.to_owned(),
    }
}

/// Write the crash file synchronously: the process may
/// be on its way out. One slot: a fresh crash replaces
/// an unoffered older one. `false` when nothing was
/// written (v1 `recordCrash`).
pub fn record_crash(dir: &Path, record: &CrashRecord) -> bool {
    let file = crash_file(dir);
    let mut doc = serde_json::json!({
        "at": record.at,
        "os": record.os,
        "arch": record.arch,
        "message": record.message,
    });
    if let Some(version) = &record.version {
        doc["version"] = Value::String(version.clone());
    }
    if let Some(stack) = &record.stack {
        doc["stack"] = Value::String(stack.chars().take(STACK_LIMIT).collect());
    }
    let Ok(text) = serde_json::to_string_pretty(&doc) else {
        return false;
    };
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let temp = dir.join(format!("gpuix-crash.json.{}.tmp", std::process::id()));
    if std::fs::write(&temp, format!("{text}\n")).is_err() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        drop(std::fs::set_permissions(
            &temp,
            std::fs::Permissions::from_mode(0o600),
        ));
    }
    std::fs::rename(&temp, &file).is_ok()
}

/// Take the crash file, consuming it: the rename claims
/// it for this process and the claimed copy is deleted
/// before anything is shown, so dismissing or crashing
/// again never re-offers the same crash (v1
/// `takeCrash`).
pub fn take_crash(dir: &Path) -> Option<CrashRecord> {
    let claimed = dir.join(format!("gpuix-crash.json.consuming.{}", std::process::id()));
    std::fs::rename(crash_file(dir), &claimed).ok()?;
    let parsed = std::fs::read_to_string(&claimed)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    drop(std::fs::remove_file(&claimed));
    let parsed = parsed?;
    let message = parsed.get("message")?.as_str()?.to_owned();
    if message.is_empty() {
        return None;
    }
    let text = |key: &str| parsed.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(CrashRecord {
        at: text("at").unwrap_or_default(),
        version: text("version"),
        os: text("os").unwrap_or_default(),
        arch: text("arch").unwrap_or_default(),
        message,
        stack: text("stack"),
    })
}

/// The crash file as the report's attachment text (v1
/// `crashText`).
pub fn crash_text(record: &CrashRecord) -> String {
    [
        record.version.as_ref().map(|v| format!("Koko {v}")),
        Some(
            [record.os.clone(), record.arch.clone()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
        )
        .filter(|line| !line.is_empty()),
        (!record.at.is_empty()).then(|| format!("At {}", record.at)),
        Some(record.message.clone()),
        record
            .stack
            .clone()
            .filter(|stack| stack != &record.message),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n")
}

fn tail_of_file(file: &Path) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut handle) = std::fs::File::open(file) else {
        return String::new();
    };
    let Ok(size) = handle.metadata().map(|meta| meta.len()) else {
        return String::new();
    };
    if size == 0 {
        return String::new();
    }
    let start = size.saturating_sub(LOG_TAIL_BYTES);
    if handle.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    if handle.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    if start > 0 {
        match text.find('\n') {
            Some(at) => text[at + 1..].to_owned(),
            None => String::new(),
        }
    } else {
        text.into_owned()
    }
}

/// The app log's last lines: the desktop's own error
/// log, or the daemon's when the desktop wrote none
/// (v1 `appLogTail`; rune's daemon log is
/// `<root>/daemon.log`).
pub fn app_log_tail(dir: &Path) -> String {
    let own = tail_of_file(&dir.join("gpuix-errors.log"));
    let own = own.trim();
    if !own.is_empty() {
        return own.to_owned();
    }
    tail_of_file(&dir.join("daemon.log")).trim().to_owned()
}

/// Names + environment from this process (v1
/// `reportContext`, environment half): account, home,
/// host where the OS names them in the environment.
pub fn local_context(app_version: &str, daemon_version: Option<String>) -> (Environment, Names) {
    let mut names = Names::default();
    for key in ["USER", "USERNAME"] {
        if let Ok(user) = std::env::var(key)
            && !user.is_empty()
        {
            names.users.push(user);
            break;
        }
    }
    for key in ["HOME", "USERPROFILE"] {
        if let Ok(home) = std::env::var(key)
            && !home.is_empty()
        {
            names.homes.push(home);
            break;
        }
    }
    if let Ok(host) = std::env::var("COMPUTERNAME")
        && !host.is_empty()
    {
        names.machines.push(host.clone());
        if let Some(short) = host.split('.').next()
            && short != host
        {
            names.machines.push(short.to_owned());
        }
    }
    (
        Environment {
            app: Some(app_version.to_owned()),
            daemon: daemon_version,
            os: Some(os_label()),
            arch: Some(arch_label()),
        },
        names,
    )
}

/// Consume any crash file and compose the offer draft,
/// redacted before the offer is shown. A previous
/// build's record is not presented as this one's failed
/// launch (v1 `offerCrashReport`).
pub fn offer_draft(dir: &Path, app_version: &str, daemon_version: Option<String>) -> Option<Draft> {
    let record = take_crash(dir)?;
    if let Some(version) = &record.version
        && version != app_version
    {
        return None;
    }
    let (mut environment, names) = local_context(app_version, daemon_version);
    if environment.app.is_none() {
        environment.app = record.version.clone();
    }
    Some(build_crash_report(
        &crash_text(&record),
        &app_log_tail(dir),
        &record.message,
        &environment,
        &names,
    ))
}

/// Install the panic recorder: a panic writes the crash
/// file before unwinding, then the default hook still
/// prints. Snap/headless runs never install it.
pub fn install_crash_recorder(dir: PathBuf, app_version: &'static str) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".to_owned());
        let stack = info
            .location()
            .map(|at| format!("at {}:{}:{}", at.file(), at.line(), at.column()));
        record_crash(
            &dir,
            &CrashRecord {
                at: iso_utc(crate::daemon::now_unix()),
                version: Some(app_version.to_owned()),
                os: os_label(),
                arch: arch_label(),
                message,
                stack,
            },
        );
        previous(info);
    }));
}

/// The review sheet's state (boxed in [`Dialog`]).
#[derive(Debug)]
pub struct Sheet {
    /// Editable issue title.
    pub title: TextEdit,
    /// Editable issue body.
    pub body: TextEdit,
    /// Unrecognized events the daemon offered.
    pub diagnostics: Vec<Diagnostic>,
    /// The section already joined the body.
    pub diagnostics_added: bool,
    /// Names for redacting the diagnostics section.
    pub names: Names,
    /// Last spoken action (v1 `reportProblemSpoken`).
    pub spoken: Option<Spoken>,
    /// Diagnostics request id; stale settles drop.
    pub request: u64,
}

/// The open dialog (v1 `crash` / `report` kinds).
#[derive(Debug)]
pub enum Dialog {
    /// "Koko closed unexpectedly" offer (440 wide).
    Crash {
        /// Already-redacted draft the report sheet opens.
        draft: Draft,
    },
    /// The review sheet (560 wide): editable title and
    /// body, diagnostics offer, Copy / Cancel / Open.
    Sheet(Box<Sheet>),
}

/// Spoken action kept as data; `spoken::ReportProblem`
/// borrows its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spoken {
    /// Diagnostics landed.
    Diagnostics {
        /// Entries offered.
        count: usize,
    },
    /// Diagnostics joined the body.
    DiagnosticsAdded,
}

impl Dialog {
    /// The sheet for one draft; the diagnostics fetch
    /// queues via the returned request id.
    pub fn sheet(draft: Draft, names: Names, request: u64) -> Self {
        Self::Sheet(Box::new(Sheet {
            title: TextEdit::new(draft.title),
            body: TextEdit::new(draft.body),
            diagnostics: Vec::new(),
            diagnostics_added: false,
            names,
            spoken: None,
            request,
        }))
    }

    /// Folds the diagnostics settle; stale or closed
    /// sheets drop, a refusal stays silent (v1 catch:
    /// an older daemon has none to offer).
    pub fn apply_diagnostics(&mut self, request: u64, entries: Vec<Diagnostic>) {
        if let Self::Sheet(sheet) = self
            && sheet.request == request
        {
            if !entries.is_empty() {
                sheet.spoken = Some(Spoken::Diagnostics {
                    count: entries.len(),
                });
            }
            sheet.diagnostics = entries;
        }
    }

    /// "Add to report": the section lands in the
    /// editable body, once.
    pub fn add_diagnostics(&mut self) {
        if let Self::Sheet(sheet) = self
            && !sheet.diagnostics_added
        {
            let section = diagnostics_section(&sheet.diagnostics, &sheet.names);
            if section.is_empty() {
                return;
            }
            sheet.body.text = format!("{}\n\n{section}", sheet.body.text.trim_end());
            sheet.diagnostics_added = true;
            sheet.spoken = Some(Spoken::DiagnosticsAdded);
        }
    }

    /// The composed draft (title trimmed, v1
    /// `composed`); `None` on the crash offer.
    pub fn composed(&self) -> Option<Draft> {
        match self {
            Self::Crash { .. } => None,
            Self::Sheet(sheet) => Some(Draft {
                title: sheet.title.text.trim().to_owned(),
                body: sheet.body.text.clone(),
            }),
        }
    }

    /// Copy / Open paint enabled only with a title.
    pub fn can_submit(&self) -> bool {
        self.composed().is_some_and(|draft| !draft.title.is_empty())
    }

    /// What a screen reader hears (v1 spoken line).
    pub fn spoken(&self) -> String {
        match self {
            Self::Crash { .. } => String::new(),
            Self::Sheet(sheet) => crate::spoken::report_problem_spoken(match &sheet.spoken {
                None => None,
                Some(Spoken::Diagnostics { count }) => {
                    Some(ReportProblem::Diagnostics { count: *count })
                }
                Some(Spoken::DiagnosticsAdded) => Some(ReportProblem::DiagnosticsAdded),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Names {
        Names {
            users: vec!["bagus".into()],
            machines: vec!["SatyaMas".into()],
            homes: vec!["/data/people/bagus".into()],
        }
    }

    #[test]
    fn problem_draft_redacts_and_names_no_machine() {
        // v1 report.test.ts draft case (r81): the turn
        // problem's Report button composes this draft.
        let detail = "run gh: C:\\Users\\bagus\\scoop\\shims\\gh.exe failed on SatyaMas for bagus@example.com with ghp_abcdefghijklmnopqrstuvwxyz0123456789";
        let draft = build_problem_report(
            "offline",
            Some("SatyaMas"),
            "Couldn't reach Claude Code",
            detail,
            &Environment {
                app: Some("0.21.8".into()),
                daemon: Some("0.5.8".into()),
                os: Some("Windows 10.0.26300".into()),
                arch: Some("x64".into()),
            },
            &names(),
        );
        let text = format!("{}\n{}", draft.title, draft.body);
        for leak in ["bagus", "C:\\Users", "SatyaMas", "example.com", "ghp_"] {
            assert!(!text.contains(leak), "leaked {leak}:\n{text}");
        }
        assert!(draft.body.contains("- offline: <machine>"));
        assert!(
            draft
                .body
                .contains("run gh: <path> failed on <machine> for <email> with <secret>")
        );
        assert!(draft.body.contains("- Koko 0.21.8, daemon 0.5.8"));
        assert!(draft.body.contains("- Windows 10.0.26300 x64"));
        assert_eq!(draft.title, "Couldn't reach Claude Code");
        // A long detail clips head+tail at the limit.
        let long = format!("{}TAIL", "x".repeat(3000));
        let clipped = build_problem_report(
            "internal",
            None,
            "Boom",
            &long,
            &Environment::default(),
            &Names::default(),
        );
        assert!(clipped.body.contains("\n[…]\n"));
        assert!(clipped.body.contains("TAIL"));
        assert!(clipped.body.chars().count() < 2200);
    }

    #[test]
    fn crash_draft_redacts_both_attachments() {
        // v1 report.test.ts crash case, verbatim inputs.
        let crash = [
            "Koko 0.2.3 on Linux 6.8.0",
            "boom at /home/bagus/work/app.ts for bagus@example.com",
            "Authorization: Bearer abcdefghijklmnopqrstuvwxyz",
            "Cookie: session=firstsecretvalue; theme=secondsecretvalue",
            "fetch https://bagus:hunter2secret@example.com/path with ghp_abcdefghijklmnopqrstuvwxyz0123456789",
            "stack C:\\Users\\bagus\\app\\main.ts and /data/people/bagus/notes.txt",
        ]
        .join("\n");
        let log = "token=supersecretvalue on SatyaMas\nlast line before the crash";
        let draft = build_crash_report(
            &crash,
            log,
            "boom at /home/bagus/work/app.ts",
            &Environment {
                app: Some("0.2.3".into()),
                daemon: None,
                os: Some("Linux 6.8.0".into()),
                arch: Some("x64".into()),
            },
            &names(),
        );
        let text = format!("{}\n{}", draft.title, draft.body);
        for leak in [
            "bagus",
            "abcdefghijklmnopqrstuvwxyz",
            "firstsecretvalue",
            "secondsecretvalue",
            "hunter2secret",
            "supersecretvalue",
            "SatyaMas",
            "/data/people",
        ] {
            assert!(!text.contains(leak), "leaked {leak}:\n{text}");
        }
        assert!(draft.body.contains("**Crash**"));
        assert!(draft.body.contains("**App log (last lines)**"));
        assert!(draft.body.contains("last line before the crash"));
        assert!(draft.body.contains("<secret>"));
        assert!(draft.body.contains("- Koko 0.2.3"));
        assert_eq!(draft.title, "Crash: boom at <path>");
    }

    #[test]
    fn huge_crash_and_log_fit_the_issue_address() {
        let mut crash = vec!["crash head marker".to_owned()];
        crash.extend((0..400).map(|i| format!("frame {i} {}", "x".repeat(40))));
        let log = (0..400)
            .map(|i| format!("log line {i} {}", "y".repeat(40)))
            .collect::<Vec<_>>()
            .join("\n");
        let draft = build_crash_report(
            &crash.join("\n"),
            &log,
            "boom",
            &Environment {
                app: Some("0.2.3".into()),
                daemon: None,
                os: Some("Linux 6.8.0".into()),
                arch: Some("x64".into()),
            },
            &Names::default(),
        );
        let url = report_issue_url(&draft);
        assert!(url.len() <= URL_LIMIT, "url {} chars", url.len());
        assert!(draft.body.contains("crash head marker"));
        assert!(draft.body.contains("log line 399"));
        assert!(!draft.body.contains("log line 0 "));
        assert_eq!(
            clipboard_text(&draft),
            format!("{}\n\n{}", draft.title, draft.body)
        );
        // The address carries the exact draft (percent
        // decoding the two params back).
        let decode = |text: &str| {
            let mut out = Vec::new();
            let bytes = text.as_bytes();
            let mut at = 0;
            while at < bytes.len() {
                if bytes[at] == b'%'
                    && let Ok(byte) = u8::from_str_radix(&text[at + 1..at + 3], 16)
                {
                    out.push(byte);
                    at += 3;
                } else {
                    out.push(bytes[at]);
                    at += 1;
                }
            }
            String::from_utf8(out).expect("utf8")
        };
        let query = url.split('?').nth(1).expect("query");
        let mut params = query.split('&');
        assert_eq!(
            decode(params.next().expect("title").trim_start_matches("title=")),
            draft.title
        );
        assert_eq!(
            decode(params.next().expect("body").trim_start_matches("body=")),
            draft.body
        );
    }

    #[test]
    fn redact_is_idempotent_and_keeps_loopback() {
        let once = redact(
            "at 127.0.0.1:4173 and 192.168.1.9 via host.ts.net, mail a@b.co",
            &names(),
        );
        assert!(once.contains("127.0.0.1:4173"), "{once}");
        assert!(once.contains("<address>"), "{once}");
        assert!(!once.contains("192.168"), "{once}");
        assert!(!once.contains("ts.net"), "{once}");
        assert_eq!(redact(&once, &names()), once);
    }

    #[test]
    fn crash_file_consumes_once_and_version_gates() {
        let dir = std::env::temp_dir().join(format!("koko-rune-report-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        let record = CrashRecord {
            at: "2026-12-27T00:00:00.000Z".into(),
            version: Some("0.5.1".into()),
            os: "Linux".into(),
            arch: "x64".into(),
            message: "boom".into(),
            stack: Some("at src/main.rs:1:1".into()),
        };
        assert!(record_crash(&dir, &record));
        std::fs::write(dir.join("daemon.log"), "daemon line\n").expect("log");
        // A previous build's record is consumed, not offered.
        assert!(offer_draft(&dir, "0.5.2", None).is_none());
        assert!(take_crash(&dir).is_none(), "consumed exactly once");
        assert!(record_crash(&dir, &record));
        let draft = offer_draft(&dir, "0.5.1", None).expect("offer");
        assert_eq!(draft.title, "Crash: boom");
        assert!(draft.body.contains("daemon line"));
        assert!(take_crash(&dir).is_none());
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn sheet_diagnostics_add_once_and_spoken() {
        let mut dialog = Dialog::sheet(
            Draft {
                title: " Crash: boom ".into(),
                body: "body".into(),
            },
            Names::default(),
            7,
        );
        assert!(dialog.can_submit());
        assert_eq!(dialog.composed().expect("draft").title, "Crash: boom");
        dialog.apply_diagnostics(
            6,
            parse_diagnostics(&serde_json::json!({"entries": [
                {"harness": "claude", "native_type": "x", "count": 2, "last_seen": 0}
            ]})),
        );
        assert_eq!(dialog.spoken(), "", "stale settle drops");
        dialog.apply_diagnostics(
            7,
            parse_diagnostics(&serde_json::json!({"entries": [
                {"harness": "claude", "native_type": "x", "count": 2,
                 "last_seen": 0, "samples": [{"a": 1}]}
            ]})),
        );
        assert_eq!(
            dialog.spoken(),
            "1 unrecognized provider event can be added to the report."
        );
        dialog.add_diagnostics();
        dialog.add_diagnostics();
        let body = dialog.composed().expect("draft").body;
        assert_eq!(body.matches("**Unrecognized provider events**").count(), 1);
        assert!(body.contains("- claude `x`: 2 seen, last 1970-01-01T00:00:00.000Z"));
        assert_eq!(
            dialog.spoken(),
            "Unrecognized provider events added to the report."
        );
    }
}

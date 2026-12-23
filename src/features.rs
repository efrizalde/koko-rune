//! Lane C missing features (v1 8e4c057/12f9ba8): pair dialog,
//! usage page, `/btw` asides, thread goal, prompt links,
//! migrate thread, notifications quiet-hours. Pure cores +
//! state here; paint lives in main/settings, wire in daemon.
//! Recorded from v1 `apps/gpuix/src/{aside, dialogs/Goal,
//! nav/{Migrate,migrate}, settings/{Notifications,
//! PairedDevices}, environments/Dialogs, usage/UsagePage,
//! pulls/{follow,followModel}, transcript/promptLinkOpen}`
//! and `packages/koko-client/src/promptLinks.ts` at 12f9ba8.
//! Every mutation is a live daemon call or a named local
//! preference write; nothing here fakes a success.

use rune::TextEdit;
use serde_json::{Value, json};

/// Longest goal the daemon accepts, in characters (v1
/// `MAX_THREAD_GOAL_CHARS`).
pub const MAX_GOAL_CHARS: usize = 2000;
/// Prompt-link text cap (v1 `PROMPT_LINK_MAX`).
pub const PROMPT_LINK_MAX: usize = 8000;
/// Aside cards a thread keeps; oldest goes first (v1).
pub const MAX_ASIDES: usize = 3;

// ---------------------------------------------------------------- /btw

/// `/btw <question>` as typed: the question (empty for a bare
/// `/btw`), or `None` for any other text. A `/btw` repeated
/// right after the first on the same line counts as one
/// command; later or next-line mentions stay (v1 parseAside).
pub fn parse_aside(text: &str) -> Option<String> {
    let mut rest = text.trim().strip_prefix("/btw")?;
    // The command word must end here: whitespace or end.
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        // A repeated /btw only collapses when separated by
        // same-line whitespace (never across a newline).
        if rest.len() > trimmed.len()
            && !rest[..rest.len() - trimmed.len()].contains('\n')
            && let Some(after) = trimmed.strip_prefix("/btw")
            && (after.is_empty() || after.starts_with(char::is_whitespace))
        {
            rest = after;
            continue;
        }
        break;
    }
    Some(rest.trim().to_owned())
}

/// One `/btw` card above the composer (window memory only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aside {
    /// Card id (`aside-N`).
    pub id: u64,
    /// Thread the question was asked from.
    pub thread_id: String,
    /// Question as typed.
    pub question: String,
    /// Asking / answered / failed, with its payload.
    pub state: AsideState,
}

/// Aside card settle state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsideState {
    /// `threads.aside` in flight.
    Asking,
    /// Helper-model answer (markdown), and whether a turn
    /// was still running when the transcript was read.
    Answered { answer: String, running: bool },
    /// The daemon's error line.
    Failed(String),
}

// ---------------------------------------------------------------- goal

/// A thread's persistent goal (`threads.goal.*`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Goal {
    /// Goal text.
    pub text: String,
    /// Stored but withheld from the agent until resumed.
    pub paused: bool,
    /// Optimistic-concurrency revision.
    pub revision: i64,
}

/// Parses a `ThreadGoal` (or null) result.
pub fn parse_goal(value: &Value) -> Option<Goal> {
    let text = value.get("text")?.as_str()?.to_owned();
    Some(Goal {
        text,
        paused: value
            .get("paused")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        revision: value.get("revision").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// `/goal …` composer command: bare opens the editor (v1
/// slash-goal edit shows the current goal, #1568), text sets
/// it directly. `None` = not a goal command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoalCommand {
    /// Open the editor seeded with the current goal.
    Edit,
    /// Set this goal text (trimmed, non-empty).
    Set(String),
}

/// Parses `/goal` / `/goal <text>` as typed.
pub fn parse_goal_command(text: &str) -> Option<GoalCommand> {
    let rest = text.trim().strip_prefix("/goal")?;
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim();
    if rest.is_empty() {
        Some(GoalCommand::Edit)
    } else {
        Some(GoalCommand::Set(rest.to_owned()))
    }
}

// ---------------------------------------------------------------- prompt links

/// A parsed `koko://prompt?…` link (v1 `PromptLink`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptLink {
    /// Prefill text (invisible characters stripped, capped).
    pub text: String,
    /// Project hint (`repo` param).
    pub repo: Option<String>,
    /// Provider kind hint.
    pub provider: Option<String>,
    /// Model hint.
    pub model: Option<String>,
    /// Pull-request reference appended to the draft.
    pub pull_request: Option<String>,
    /// Invisible characters removed from the prompt.
    pub removed_invisible: usize,
}

/// Zero-width, bidi-control, BOM, soft-hyphen and tag
/// characters (v1 INVISIBLE): tag characters can spell a
/// whole hidden instruction, so they never reach a draft.
fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{00ad}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
        | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{e0001}'
        | '\u{e0020}'..='\u{e007f}')
}

/// Strips invisible characters, caps length, counts removals.
pub fn clean_link_prompt(raw: &str) -> (String, usize) {
    let removed = raw.chars().filter(|c| is_invisible(*c)).count();
    let text: String = raw
        .chars()
        .filter(|c| !is_invisible(*c))
        .take(PROMPT_LINK_MAX)
        .collect();
    (text, removed)
}

fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| (b as char).to_digit(16);
                match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    (Some(hi), Some(lo)) => {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "two hex digits fit a byte"
                        )]
                        out.push((hi * 16 + lo) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::new();
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Parses a prompt link, or `None` when it is not one or
/// names an unknown host (v1 `parsePromptLink`). A link only
/// prefills; permission/branch/worktree params are ignored.
pub fn parse_prompt_link(href: &str) -> Option<PromptLink> {
    let mut value = href.trim();
    if value.starts_with('<') && value.ends_with('>') && value.len() > 1 {
        value = &value[1..value.len() - 1];
    }
    let rest = value.strip_prefix("koko://")?;
    let (host_path, query) = match rest.split_once('?') {
        Some((head, query)) => (head, query),
        None => (rest, ""),
    };
    if host_path != "prompt" && host_path != "prompt/" {
        return None;
    }
    let param = |name: &str| -> Option<String> {
        query.split('&').find_map(|pair| {
            let (key, val) = pair.split_once('=')?;
            (percent_decode(key) == name).then(|| percent_decode(val))
        })
    };
    let clean = |name: &str, max: usize| -> Option<String> {
        let raw = param(name)?;
        let text: String = raw
            .chars()
            .filter(|c| !is_invisible(*c))
            .collect::<String>()
            .trim()
            .chars()
            .take(max)
            .collect();
        (!text.is_empty()).then_some(text)
    };
    let (text, removed_invisible) = clean_link_prompt(&param("text").unwrap_or_default());
    if text.trim().is_empty() {
        return None;
    }
    Some(PromptLink {
        text,
        repo: clean("repo", 256),
        provider: clean("provider", 64),
        model: clean("model", 128),
        pull_request: clean("pr", 256),
        removed_invisible,
    })
}

/// Builds a shareable prompt link; invisible characters are
/// stripped before sharing (v1 `promptLinkHref`).
pub fn prompt_link_href(text: &str, repo: Option<&str>) -> String {
    let (text, _) = clean_link_prompt(text);
    let mut href = format!("koko://prompt?text={}", percent_encode(&text));
    if let Some(repo) = repo.filter(|r| !r.trim().is_empty()) {
        href.push_str(&format!("&repo={}", percent_encode(repo.trim())));
    }
    href
}

// ---------------------------------------------------------------- migrate

/// Middle-truncates a project path to `max` chars (v1
/// `migrationPathLabel`, 48) so shared prefixes still differ.
pub fn migration_path_label(path: &str) -> String {
    const MAX: usize = 48;
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= MAX {
        return path.to_owned();
    }
    let keep = MAX - 1;
    let head = keep / 2;
    let tail = keep - head;
    let head: String = chars[..head].iter().collect();
    let tail: String = chars[chars.len() - tail..].iter().collect();
    format!("{head}…{tail}")
}

/// The first message of a migrated thread (v1
/// `migrationSeed`, verbatim framing).
pub fn migration_seed(
    from_name: Option<&str>,
    from_path: &str,
    to_name: &str,
    to_path: &str,
    transcript: &str,
) -> String {
    let was = match from_name {
        Some(name) => format!("{name} (`{from_path}`)"),
        None => format!("`{from_path}`"),
    };
    [
        format!(
            "This conversation was started in the wrong project: {was}. It now continues in {to_name} (`{to_path}`); your working directory belongs to that project."
        ),
        "Files, paths and commands in the transcript below refer to the old folder. Work only in this project from now on, and check anything the earlier turns assumed about the code against this one before relying on it.".to_owned(),
        "Do not redo work that still applies here. If the last request is already done, ask what to do next.".to_owned(),
        String::new(),
        "Transcript so far:".to_owned(),
        String::new(),
        if transcript.is_empty() {
            "(no messages yet)".to_owned()
        } else {
            transcript.to_owned()
        },
    ]
    .join("\n")
}

/// Plain-text transcript for a migrate/handoff seed (v1
/// `transcriptText` over the folded turns).
pub fn transcript_text(turns: &[crate::transcript::Turn]) -> String {
    let mut lines = Vec::new();
    for turn in turns {
        if !turn.user.trim().is_empty() {
            lines.push(format!("User:\n{}", turn.user.trim()));
        }
        for tool in &turn.tools {
            lines.push(format!("Tool {}", tool.label));
        }
        if !turn.assistant.trim().is_empty() {
            lines.push(format!("Assistant:\n{}", turn.assistant.trim()));
        }
    }
    lines.join("\n\n")
}

// ---------------------------------------------------------------- notifications

/// Followed-PR event kinds (v1 `FOLLOW_EVENT_KINDS` order
/// in the settings pane is checks/verdict/…; storage order
/// is the model order below).
pub const FOLLOW_KINDS: [(&str, &str); 7] = [
    ("checks", "Check failures"),
    ("verdict", "Reviews"),
    ("comments", "Comments"),
    ("conflict", "Conflicts"),
    ("ready", "Ready to merge"),
    ("merged", "Merged"),
    ("closed", "Closed"),
];

/// Quiet hours for followed notices, local whole hours.
/// Off by default, 22:00–07:00 (v1 `readQuietHours`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuietHours {
    /// Window enabled.
    pub enabled: bool,
    /// Start hour 0–23.
    pub start: u8,
    /// End hour 0–23.
    pub end: u8,
}

impl Default for QuietHours {
    fn default() -> Self {
        Self {
            enabled: false,
            start: 22,
            end: 7,
        }
    }
}

impl QuietHours {
    /// Whether `hour` (local) falls in the window. A window
    /// may run past midnight; equal start/end is no window,
    /// never a full day (v1 `inQuietHours`).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "consumed by the pull-follow poller, owed; model + tests land with the prefs"
        )
    )]
    pub fn contains(&self, hour: u8) -> bool {
        if !self.enabled || self.start == self.end {
            return false;
        }
        if self.start < self.end {
            hour >= self.start && hour < self.end
        } else {
            hour >= self.start || hour < self.end
        }
    }
}

/// Local notification preferences (v1 pulls/follow.ts keys
/// `pulls.autoFollow`, `pulls.followEvents`,
/// `pulls.quietHours`): device-local, never daemon state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifyPrefs {
    /// Follow new pull requests opened from a thread.
    pub auto_follow: bool,
    /// Per-event notice switches, `FOLLOW_KINDS` order.
    pub events: [bool; 7],
    /// Quiet-hours window.
    pub quiet: QuietHours,
}

impl Default for NotifyPrefs {
    fn default() -> Self {
        Self {
            auto_follow: true,
            events: [true; 7],
            quiet: QuietHours::default(),
        }
    }
}

impl NotifyPrefs {
    /// Parses the stored JSON document tolerantly (v1
    /// readers: anything unrecognised takes the default,
    /// event kinds are on unless explicitly off).
    pub fn parse(value: &Value) -> Self {
        let hour = |key: &str, fallback: u8| {
            value
                .pointer(&format!("/quiet/{key}"))
                .and_then(Value::as_u64)
                .filter(|h| *h <= 23)
                .map_or(fallback, |h| u8::try_from(h).unwrap_or(fallback))
        };
        let mut events = [true; 7];
        for (i, (kind, _)) in FOLLOW_KINDS.iter().enumerate() {
            if value.pointer(&format!("/events/{kind}")) == Some(&Value::Bool(false)) {
                events[i] = false;
            }
        }
        Self {
            auto_follow: value.get("auto_follow") != Some(&Value::Bool(false)),
            events,
            quiet: QuietHours {
                enabled: value.pointer("/quiet/enabled") == Some(&Value::Bool(true)),
                start: hour("start", 22),
                end: hour("end", 7),
            },
        }
    }

    /// The stored JSON document.
    pub fn to_json(&self) -> Value {
        let events: serde_json::Map<String, Value> = FOLLOW_KINDS
            .iter()
            .zip(self.events)
            .map(|((kind, _), on)| ((*kind).to_owned(), Value::Bool(on)))
            .collect();
        json!({
            "auto_follow": self.auto_follow,
            "events": events,
            "quiet": {
                "enabled": self.quiet.enabled,
                "start": self.quiet.start,
                "end": self.quiet.end,
            },
        })
    }

    /// Loads from `<app root>/notify-prefs.json`; a missing
    /// or unreadable file is the defaults, never an error
    /// surface (v1 persist load).
    pub fn load() -> Self {
        let path = crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("notify-prefs.json"));
        let Some(path) = path else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    /// Persists; failure is returned so the pane can name it
    /// instead of pretending the preference stuck.
    pub fn save(&self) -> Result<(), String> {
        let root = crate::bundle::data_dir()
            .parent()
            .map(std::path::Path::to_path_buf)
            .ok_or_else(|| "no app data directory".to_owned())?;
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        std::fs::write(root.join("notify-prefs.json"), self.to_json().to_string())
            .map_err(|e| e.to_string())
    }
}

// ---------------------------------------------------------------- usage

/// One `usage.summary` row (v1 `UsageRow` subset painted).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageRow {
    /// Group key (provider/model/day/…).
    pub key: String,
    /// Turns counted.
    pub turns: u64,
    /// Input tokens.
    pub input: u64,
    /// Output tokens.
    pub output: u64,
    /// Cached tokens (cache read + write).
    pub cached: u64,
    /// Cost in USD.
    pub cost_usd: f64,
    /// Cache savings in USD, when reported (#1430).
    pub cache_saved_usd: Option<f64>,
    /// Some cost was estimated, not reported.
    pub estimated: bool,
}

/// Parsed `usage.summary` result.
#[derive(Debug, Clone, PartialEq)]
pub struct UsageSummary {
    /// Group rows, daemon order.
    pub rows: Vec<UsageRow>,
    /// Total row.
    pub total: UsageRow,
    /// Turns this build cannot read (totals may be low).
    pub unreadable_turns: u64,
}

fn usage_row(value: &Value) -> UsageRow {
    let usage = value.get("usage").cloned().unwrap_or(Value::Null);
    let count = |v: &Value, key: &str| v.get(key).and_then(Value::as_u64).unwrap_or(0);
    UsageRow {
        key: value
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        turns: count(value, "turns"),
        input: count(&usage, "input_tokens"),
        output: count(&usage, "output_tokens"),
        cached: count(&usage, "cache_read_tokens") + count(&usage, "cache_write_tokens"),
        cost_usd: value.get("cost_usd").and_then(Value::as_f64).unwrap_or(0.0),
        cache_saved_usd: value.get("cache_saved_usd").and_then(Value::as_f64),
        estimated: value
            .get("cost_estimated")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

/// Parses a `usage.summary` result; `None` when the shape
/// is not one (the page names that instead of painting 0s).
pub fn parse_usage(value: &Value) -> Option<UsageSummary> {
    let rows = value.get("rows")?.as_array()?;
    let total = value.get("total")?;
    Some(UsageSummary {
        rows: rows.iter().map(usage_row).collect(),
        total: usage_row(total),
        unreadable_turns: value
            .get("unreadable_turns")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

/// Compact token count (v1 `tokens`): 950, 12.4K, 3.1M.
pub fn format_tokens(n: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "display rounding only")]
    let f = n as f64;
    if n < 1000 {
        n.to_string()
    } else if n < 1_000_000 {
        format!("{:.1}K", f / 1000.0).replace(".0K", "K")
    } else {
        format!("{:.1}M", f / 1_000_000.0).replace(".0M", "M")
    }
}

/// USD amount (v1 `usd`): cents under $100, whole above.
pub fn format_usd(v: f64) -> String {
    if v.abs() < 100.0 {
        format!("${v:.2}")
    } else {
        format!("${v:.0}")
    }
}

/// Usage periods (v1 PERIODS): label + days back (`None` =
/// all time, no `since`).
pub const USAGE_PERIODS: [(&str, Option<i64>); 4] = [
    ("Last 24 hours", Some(1)),
    ("Last 7 days", Some(7)),
    ("Last 30 days", Some(30)),
    ("All time", None),
];

/// Usage groupings (v1 GROUPS).
pub const USAGE_GROUPS: [(&str, &str); 4] = [
    ("provider", "Agent"),
    ("model", "Model"),
    ("project", "Project"),
    ("day", "Day"),
];

/// RFC3339 UTC instant `days` before `now_unix` (the
/// `since` bound; date math without a calendar crate).
pub fn since_rfc3339(now_unix: i64, days: i64) -> String {
    let secs = now_unix - days * 86_400;
    let (days_since_epoch, day_secs) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days_since_epoch + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        day_secs / 3600,
        (day_secs % 3600) / 60,
        day_secs % 60
    )
}

// ---------------------------------------------------------------- pair dialog

/// Pairing roles (v1 ROLES, `ClientRole::scopes` hints).
pub const PAIR_ROLES: [(&str, &str, &str); 4] = [
    (
        "viewer",
        "Viewer",
        "Read-only: it can follow threads and machines but not change them.",
    ),
    (
        "agent",
        "Agent",
        "Runs threads and their tools and reviews changes. No terminal, accounts or network admin.",
    ),
    (
        "operator",
        "Operator",
        "Everything an agent can do, plus direct terminal access.",
    ),
    (
        "admin",
        "Admin",
        "Full control, including terminals, accounts and network administration.",
    ),
];

/// Token expiry choices (v1 EXPIRY): label + seconds.
pub const PAIR_EXPIRY: [(&str, Option<u64>); 5] = [
    ("Never", None),
    ("In 1 hour", Some(3600)),
    ("In 24 hours", Some(86_400)),
    ("In 7 days", Some(604_800)),
    ("In 30 days", Some(2_592_000)),
];

/// Whether a role needs the elevated-access approval.
pub fn elevated_role(role: &str) -> bool {
    matches!(role, "operator" | "admin")
}

/// A minted pairing invitation (`access.pairing.create`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    /// Six-digit single-use code.
    pub code: String,
    /// Expiry instant, wire RFC3339.
    pub expires_at: String,
    /// Endpoints the other device can reach.
    pub endpoints: Vec<String>,
    /// The device waits for approval after claiming.
    pub require_approval: bool,
}

/// Parses a `PairingCreateResult`.
pub fn parse_invitation(value: &Value) -> Option<Invitation> {
    Some(Invitation {
        code: value.get("code")?.as_str()?.to_owned(),
        expires_at: value
            .get("expires_at")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        endpoints: value
            .get("endpoints")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        require_approval: value
            .get("require_approval")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// Whether an endpoint is loopback (v1
/// `isLoopbackAddress`): a QR/link to it reaches nothing.
pub fn is_loopback_address(address: &str) -> bool {
    let host = address
        .split("://")
        .nth(1)
        .unwrap_or(address)
        .split(['/', ':', '?', '#'])
        .next()
        .unwrap_or_default()
        .trim_matches(['[', ']'])
        .to_lowercase();
    host == "localhost" || host.ends_with(".localhost") || host == "::1" || host.starts_with("127.")
}

/// The address another device should use: first
/// non-loopback endpoint, else empty (v1
/// `suggestedAddress` without exposure detail).
pub fn suggested_address(endpoints: &[String]) -> String {
    endpoints
        .iter()
        .find(|url| !is_loopback_address(url))
        .cloned()
        .unwrap_or_default()
}

// ---------------------------------------------------------------- wire calls

/// One lane-C daemon call. Settled via
/// `daemon::Event::Feature`; offline settles named in poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// `threads.aside {thread_id, question}` (`/btw`).
    Aside {
        /// Card id to settle.
        card: u64,
        /// Thread asked from.
        thread_id: String,
        /// Question.
        question: String,
    },
    /// `threads.goal.get {thread_id}`.
    GoalGet {
        /// Thread whose goal loads.
        thread_id: String,
    },
    /// `threads.goal.set {thread_id, text, paused?,
    /// expected_revision}`.
    GoalSet {
        /// Thread whose goal saves.
        thread_id: String,
        /// Goal text.
        text: String,
        /// Pause/resume when `Some`.
        paused: Option<bool>,
        /// Revision the edit was based on.
        expected_revision: i64,
    },
    /// `threads.goal.clear {thread_id, expected_revision}`.
    GoalClear {
        /// Thread whose goal clears.
        thread_id: String,
        /// Revision the clear was based on.
        expected_revision: i64,
    },
    /// `usage.summary {since?, group_by, pooled,
    /// split_by_provider, api_equivalent}`.
    Usage {
        /// Period index into `USAGE_PERIODS`.
        period: usize,
        /// Group index into `USAGE_GROUPS`.
        group: usize,
        /// `since` bound, omitted for all time.
        since: Option<String>,
    },
    /// Migrate: `threads.create` in the target project
    /// seeded with the conversation, then optionally
    /// `threads.archive` the original (v1 migrateThread).
    Migrate {
        /// Original thread id.
        thread_id: String,
        /// Target project id.
        project_id: String,
        /// Provider kind of the original thread.
        provider_kind: String,
        /// Provider instance.
        provider_instance: String,
        /// Model selector, when picked.
        model: Option<String>,
        /// Effort wire value, when picked.
        effort: Option<String>,
        /// Permission mode wire word.
        permission_mode: String,
        /// Original title.
        title: String,
        /// Seed message (migration framing + transcript).
        seed: String,
        /// Archive the original after creation.
        archive: bool,
    },
}

impl Call {
    /// Wire method + params for the single-call variants;
    /// migrate is two calls sequenced by the client loop.
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::Aside {
                thread_id,
                question,
                ..
            } => (
                "threads.aside",
                json!({ "thread_id": thread_id, "question": question }),
            ),
            Self::GoalGet { thread_id } => ("threads.goal.get", json!({ "thread_id": thread_id })),
            Self::GoalSet {
                thread_id,
                text,
                paused,
                expected_revision,
            } => {
                let mut params = json!({
                    "thread_id": thread_id,
                    "text": text,
                    "expected_revision": expected_revision,
                });
                if let (Some(paused), Some(obj)) = (paused, params.as_object_mut()) {
                    obj.insert("paused".into(), json!(paused));
                }
                ("threads.goal.set", params)
            }
            Self::GoalClear {
                thread_id,
                expected_revision,
            } => (
                "threads.goal.clear",
                json!({ "thread_id": thread_id, "expected_revision": expected_revision }),
            ),
            Self::Usage { group, since, .. } => {
                let mut params = json!({
                    "group_by": USAGE_GROUPS[(*group).min(USAGE_GROUPS.len() - 1)].0,
                    "pooled": true,
                    "split_by_provider": true,
                    "api_equivalent": true,
                });
                if let (Some(since), Some(obj)) = (since, params.as_object_mut()) {
                    obj.insert("since".into(), json!(since));
                }
                ("usage.summary", params)
            }
            Self::Migrate { .. } => ("threads.create", self.migrate_create_params()),
        }
    }

    /// `threads.create` params for a migrate (v1 shape:
    /// unset optionals omitted, never null).
    pub fn migrate_create_params(&self) -> Value {
        let Self::Migrate {
            project_id,
            provider_kind,
            provider_instance,
            model,
            effort,
            permission_mode,
            title,
            seed,
            ..
        } = self
        else {
            return Value::Null;
        };
        let mut params = json!({
            "project_id": project_id,
            "provider": { "kind": provider_kind, "instance": provider_instance },
            "permission_mode": permission_mode,
            "message": { "parts": [{ "type": "text", "text": seed }] },
        });
        if let Some(obj) = params.as_object_mut() {
            if let Some(model) = model {
                obj.insert("model".into(), json!(model));
            }
            if let Some(effort) = effort {
                obj.insert("effort".into(), json!(effort));
            }
            if !title.trim().is_empty() {
                obj.insert("title".into(), json!(title));
            }
        }
        params
    }
}

// ---------------------------------------------------------------- state

/// Lane-C UI state (one slot on `State`).
#[derive(Debug)]
pub struct Features {
    /// `/btw` cards, oldest first (all threads; paint
    /// filters to the open one).
    pub asides: Vec<Aside>,
    /// Next aside card id.
    pub next_aside: u64,
    /// Open thread's goal; `None` = none/unknown.
    pub goal: Option<Goal>,
    /// Thread `goal` belongs to.
    pub goal_thread: String,
    /// Goal editor open (dialog).
    pub goal_open: bool,
    /// Goal editor draft.
    pub goal_draft: TextEdit,
    /// Goal editor busy (a goal call in flight).
    pub goal_busy: bool,
    /// Goal editor error line.
    pub goal_error: Option<String>,
    /// Goal loaded for the editor (save gate).
    pub goal_loaded: bool,
    /// Usage page data; `None` = not loaded yet.
    pub usage: Option<UsageSummary>,
    /// Usage load in flight.
    pub usage_loading: bool,
    /// Usage error line (last data stays painted, v1).
    pub usage_error: Option<String>,
    /// Selected period / group indices.
    pub usage_period: usize,
    /// Selected group index.
    pub usage_group: usize,
    /// Usage fetch requested for the current selection.
    pub usage_requested: bool,
    /// Migrate dialog open.
    pub migrate_open: bool,
    /// Migrate project search.
    pub migrate_query: TextEdit,
    /// Archive-the-original checkbox (ticked by default).
    pub migrate_archive: bool,
    /// Project id a migrate is in flight to.
    pub migrate_busy: Option<String>,
    /// Migrate error line.
    pub migrate_error: Option<String>,
    /// Queued calls for poll to drain.
    pub outbox: Vec<Call>,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            asides: Vec::new(),
            next_aside: 1,
            goal: None,
            goal_thread: String::new(),
            goal_open: false,
            goal_draft: TextEdit::default(),
            goal_busy: false,
            goal_error: None,
            goal_loaded: false,
            usage: None,
            usage_loading: false,
            usage_error: None,
            usage_period: 2, // Last 30 days (v1 default period)
            usage_group: 0,
            usage_requested: false,
            migrate_open: false,
            migrate_query: TextEdit::default(),
            migrate_archive: true,
            migrate_busy: None,
            migrate_error: None,
            outbox: Vec::new(),
        }
    }
}

impl Features {
    /// Cards for one thread, oldest first.
    pub fn asides_of(&self, thread_id: &str) -> Vec<&Aside> {
        self.asides
            .iter()
            .filter(|a| a.thread_id == thread_id)
            .collect()
    }

    /// Queues a `/btw` card (cap `MAX_ASIDES` per thread,
    /// oldest dropped) and its daemon call.
    pub fn ask_aside(&mut self, thread_id: &str, question: String) {
        let mine = self
            .asides
            .iter()
            .filter(|a| a.thread_id == thread_id)
            .count();
        if mine >= MAX_ASIDES
            && let Some(pos) = self.asides.iter().position(|a| a.thread_id == thread_id)
        {
            self.asides.remove(pos);
        }
        let card = self.next_aside;
        self.next_aside += 1;
        self.asides.push(Aside {
            id: card,
            thread_id: thread_id.to_owned(),
            question: question.clone(),
            state: AsideState::Asking,
        });
        self.outbox.push(Call::Aside {
            card,
            thread_id: thread_id.to_owned(),
            question,
        });
    }

    /// Folds one settled call. Errors land named on their
    /// surface; a dismissed aside's late answer is dropped.
    /// Returns a notice line when one should paint (migrate).
    pub fn apply(&mut self, call: &Call, result: Result<Value, String>) -> Option<String> {
        match (call, result) {
            (Call::Aside { card, .. }, Ok(value)) => {
                if let Some(aside) = self.asides.iter_mut().find(|a| a.id == *card) {
                    aside.state = AsideState::Answered {
                        answer: value
                            .get("answer")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        running: value
                            .get("running")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    };
                }
                None
            }
            (Call::Aside { card, .. }, Err(reason)) => {
                if let Some(aside) = self.asides.iter_mut().find(|a| a.id == *card) {
                    aside.state = AsideState::Failed(reason);
                }
                None
            }
            (Call::GoalGet { thread_id }, Ok(value)) => {
                self.goal = parse_goal(&value);
                self.goal_thread.clone_from(thread_id);
                self.goal_loaded = true;
                if self.goal_open {
                    self.goal_draft =
                        TextEdit::new(self.goal.as_ref().map_or("", |g| g.text.as_str()));
                }
                None
            }
            (Call::GoalGet { .. }, Err(reason)) => {
                self.goal_loaded = true;
                self.goal_error = Some(format!("Couldn't load the goal. {reason}"));
                None
            }
            (Call::GoalSet { thread_id, .. }, Ok(value)) => {
                self.goal = parse_goal(&value);
                self.goal_thread.clone_from(thread_id);
                self.goal_busy = false;
                self.goal_open = false;
                self.goal_error = None;
                None
            }
            (Call::GoalClear { thread_id, .. }, Ok(_)) => {
                self.goal = None;
                self.goal_thread.clone_from(thread_id);
                self.goal_busy = false;
                self.goal_open = false;
                self.goal_error = None;
                None
            }
            (Call::GoalSet { .. }, Err(reason)) => {
                self.goal_busy = false;
                self.goal_error = Some(format!("Couldn't save the goal. {reason}"));
                None
            }
            (Call::GoalClear { .. }, Err(reason)) => {
                self.goal_busy = false;
                self.goal_error = Some(format!("Couldn't clear the goal. {reason}"));
                None
            }
            (Call::Usage { .. }, Ok(value)) => {
                self.usage_loading = false;
                match parse_usage(&value) {
                    Some(summary) => {
                        self.usage = Some(summary);
                        self.usage_error = None;
                    }
                    None => {
                        self.usage_error = Some(
                            "The daemon answered usage in a shape this build cannot read."
                                .to_owned(),
                        );
                    }
                }
                None
            }
            (Call::Usage { .. }, Err(reason)) => {
                self.usage_loading = false;
                self.usage_error = Some(format!("Couldn't load usage. {reason}"));
                None
            }
            (Call::Migrate { .. }, Ok(value)) => {
                self.migrate_busy = None;
                self.migrate_open = false;
                self.migrate_error = None;
                // Archive refusal is named, never buried: the
                // new thread runs either way (v1).
                match value.get("archive_error").and_then(Value::as_str) {
                    Some(reason) => Some(format!(
                        "Migrated. The original thread was not archived: {reason}"
                    )),
                    None => Some("Migrated to the new project.".to_owned()),
                }
            }
            (Call::Migrate { .. }, Err(reason)) => {
                self.migrate_busy = None;
                self.migrate_error = Some(format!("Couldn't migrate the thread. {reason}"));
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aside_parse_matches_v1() {
        assert_eq!(parse_aside("/btw why?").as_deref(), Some("why?"));
        assert_eq!(parse_aside("/btw").as_deref(), Some(""));
        assert_eq!(parse_aside("  /btw /btw why?").as_deref(), Some("why?"));
        assert_eq!(parse_aside("/btwfoo"), None);
        assert_eq!(parse_aside("say /btw why"), None);
        // Next-line repeat stays part of the question.
        assert_eq!(parse_aside("/btw\n/btw why").as_deref(), Some("/btw why"));
    }

    #[test]
    fn goal_command_parse() {
        assert_eq!(parse_goal_command("/goal"), Some(GoalCommand::Edit));
        assert_eq!(
            parse_goal_command("/goal ship it"),
            Some(GoalCommand::Set("ship it".into()))
        );
        assert_eq!(parse_goal_command("/goals"), None);
        assert_eq!(parse_goal_command("goal"), None);
    }

    #[test]
    fn prompt_link_round_trip_and_cleaning() {
        let href = prompt_link_href("fix the \u{200b}bug & test", Some("koko"));
        let link = parse_prompt_link(&href).expect("parses");
        assert_eq!(link.text, "fix the bug & test");
        assert_eq!(link.repo.as_deref(), Some("koko"));
        // Tag characters spelling hidden text are stripped+counted.
        let evil = "koko://prompt?text=hi%F3%A0%81%A1there&permission=full";
        let link = parse_prompt_link(evil).expect("parses");
        assert_eq!(link.text, "hithere");
        assert_eq!(link.removed_invisible, 1);
        assert_eq!(parse_prompt_link("koko://thread?text=x"), None);
        assert_eq!(parse_prompt_link("koko://prompt?text=%20"), None);
        assert_eq!(parse_prompt_link("https://example.com/?text=x"), None);
    }

    #[test]
    fn migrate_seed_and_path_label() {
        let seed = migration_seed(Some("old"), "/a/old", "new", "/b/new", "User:\nhi");
        assert!(seed.contains("old (`/a/old`)"));
        assert!(seed.contains("continues in new (`/b/new`)"));
        assert!(seed.ends_with("User:\nhi"));
        assert!(migration_seed(None, "/a", "n", "/b", "").ends_with("(no messages yet)"));
        assert_eq!(migration_path_label("/short"), "/short");
        let long = migration_path_label(&format!("/{}", "x".repeat(80)));
        assert_eq!(long.chars().count(), 48);
        assert!(long.contains('…'));
    }

    #[test]
    fn quiet_hours_window_wraps_midnight() {
        let quiet = QuietHours {
            enabled: true,
            start: 22,
            end: 7,
        };
        assert!(quiet.contains(23) && quiet.contains(3));
        assert!(!quiet.contains(12) && !quiet.contains(7));
        assert!(!QuietHours::default().contains(23), "off by default");
        let equal = QuietHours {
            enabled: true,
            start: 7,
            end: 7,
        };
        assert!(!equal.contains(7), "equal is no window");
    }

    #[test]
    fn notify_prefs_tolerant_parse_and_round_trip() {
        let prefs = NotifyPrefs::parse(&json!({
            "auto_follow": false,
            "events": { "merged": false, "bogus": false },
            "quiet": { "enabled": true, "start": 23, "end": 99 },
        }));
        assert!(!prefs.auto_follow);
        assert!(!prefs.events[5], "merged off");
        assert!(prefs.events[0], "checks default on");
        assert_eq!(prefs.quiet.start, 23);
        assert_eq!(prefs.quiet.end, 7, "out-of-range hour falls back");
        assert_eq!(NotifyPrefs::parse(&prefs.to_json()), prefs);
    }

    #[test]
    fn usage_parse_and_format() {
        let summary = parse_usage(&json!({
            "rows": [{
                "key": "claude-code", "turns": 12,
                "usage": { "input_tokens": 1500, "output_tokens": 950,
                           "cache_read_tokens": 2000, "cache_write_tokens": 500 },
                "cost_usd": 3.456, "cache_saved_usd": 1.2, "cost_estimated": true,
            }],
            "total": { "key": "", "turns": 12, "usage": {}, "cost_usd": 3.456 },
            "unreadable_turns": 2,
        }))
        .expect("parses");
        assert_eq!(summary.rows[0].cached, 2500);
        assert_eq!(summary.unreadable_turns, 2);
        assert_eq!(parse_usage(&json!({})), None);
        assert_eq!(format_tokens(950), "950");
        assert_eq!(format_tokens(12_400), "12.4K");
        assert_eq!(format_tokens(3_000_000), "3M");
        assert_eq!(format_usd(3.456), "$3.46");
        assert_eq!(format_usd(123.4), "$123");
    }

    #[test]
    fn since_rfc3339_known_instants() {
        // 2026-12-23T00:00:00Z = 1797984000.
        assert_eq!(since_rfc3339(1_797_984_000, 0), "2026-12-23T00:00:00Z");
        assert_eq!(since_rfc3339(1_797_984_000, 30), "2026-11-23T00:00:00Z");
        assert_eq!(since_rfc3339(0, 1), "1969-12-31T00:00:00Z");
    }

    #[test]
    fn pair_invitation_and_address() {
        let inv = parse_invitation(&json!({
            "code": "123456", "expires_at": "2026-12-23T15:00:00Z",
            "endpoints": ["ws://127.0.0.1:4173/ws", "wss://mini.ts.net/ws"],
            "require_approval": true,
        }))
        .expect("parses");
        assert_eq!(suggested_address(&inv.endpoints), "wss://mini.ts.net/ws");
        assert!(is_loopback_address("http://localhost:4173"));
        assert!(!is_loopback_address("https://mini.ts.net"));
        assert!(elevated_role("operator") && !elevated_role("agent"));
    }

    #[test]
    fn aside_cap_and_settle() {
        let mut f = Features::default();
        for i in 0..4 {
            f.ask_aside("t1", format!("q{i}"));
        }
        assert_eq!(f.asides_of("t1").len(), MAX_ASIDES);
        assert_eq!(f.asides_of("t1")[0].question, "q1", "oldest dropped");
        let call = f.outbox.pop().expect("queued");
        f.apply(
            &call,
            Ok(json!({ "answer": "because", "through_seq": 9, "running": true })),
        );
        let last = f.asides_of("t1").pop().expect("card");
        assert!(matches!(
            last.state,
            AsideState::Answered { running: true, .. }
        ));
    }

    #[test]
    fn call_rpc_shapes() {
        let (method, params) = Call::GoalSet {
            thread_id: "t".into(),
            text: "ship".into(),
            paused: Some(true),
            expected_revision: 3,
        }
        .rpc();
        assert_eq!(method, "threads.goal.set");
        assert_eq!(params["paused"], json!(true));
        assert_eq!(params["expected_revision"], json!(3));
        let (method, params) = Call::Usage {
            period: 3,
            group: 1,
            since: None,
        }
        .rpc();
        assert_eq!(method, "usage.summary");
        assert_eq!(params["group_by"], json!("model"));
        assert!(params.get("since").is_none(), "all time omits since");
    }
}

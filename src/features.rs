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
    /// Master `notifications` setting (daemon document,
    /// not persisted here): gates follow announcements.
    /// Callers fold the live value in before `apply`.
    pub master: bool,
}

impl Default for NotifyPrefs {
    fn default() -> Self {
        Self {
            auto_follow: true,
            events: [true; 7],
            quiet: QuietHours::default(),
            master: false,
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
            master: false,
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

// ---------------------------------------------------------------- limits
//
// v1 usage Limits tab at 62b5248: `usage.limits {cached,
// all_accounts, pooled}` (+ `refresh` on Refresh, v1
// askLimits) with `providers.accounts.list` for card
// titles, re-asked cached on `usage.limits.changed`.
// Labels/pace/fill/stale port `packages/koko-client/src/
// {limitLabel,limitPace,limitFill}.ts` + `shared/lib/
// providerUsage.ts`. Pooled + redeem dialogs landed
// round8 (docs/usage-dialogs-r8.md). Owed, named in
// docs/usage-limits.md: tracked-providers menu, forecast,
// pricing/quota dialogs, fill/tab persistence.

/// One plan window (v1 `ProviderUsage.limits[]`).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitWindow {
    /// Provider's window name.
    pub name: String,
    /// Percent used as reported (may be non-finite).
    pub used_percent: f64,
    /// Window length in minutes, when known.
    pub window_minutes: Option<i64>,
    /// Reset instant, unix seconds, when read as a time.
    pub resets_at: Option<i64>,
    /// Harness's own reset words when unreadable as a time.
    pub resets_text: Option<String>,
}

/// One provider/account entry (v1 `ProviderLimits`).
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderLimits {
    /// Provider kind.
    pub provider: String,
    /// Plan windows, daemon order.
    pub limits: Vec<LimitWindow>,
    /// When observed (ISO), when reported.
    pub updated_at: Option<String>,
    /// Plan name, when reported.
    pub plan: Option<String>,
    /// Why the last live read left values as they were.
    pub stale: Option<String>,
    /// Reading source (`stored` = last daemon run, stale).
    pub source: Option<String>,
    /// Throttled: next read may run at (ISO).
    pub retry_at: Option<String>,
    /// Per-account instance; unset on the global default.
    pub instance: Option<String>,
    /// `<kind>:<email>` across machines, when known.
    pub account_key: Option<String>,
    /// Owning machine name (unpooled entries).
    pub machine_name: Option<String>,
    /// Machines pooled into this entry, freshest first.
    pub pooled_from: Vec<String>,
    /// Banked reset credits (available, redeemable).
    pub reset_credits: Option<(u64, bool)>,
}

/// Account summary subset painting a card header
/// (v1 `AccountSummary` via `providers.accounts.list`).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitAccount {
    /// `<kind>:<email>` key, when known.
    pub key: Option<String>,
    /// Provider kind.
    pub kind: String,
    /// Account instance.
    pub instance: Option<String>,
    /// Display name.
    pub name: String,
    /// Identity plan, when reported.
    pub plan: Option<String>,
    /// The default account of its kind.
    pub is_default: bool,
}

/// One machine's part in a pooled answer.
#[derive(Debug, Clone, PartialEq)]
pub struct MachineUsage {
    /// Machine name.
    pub name: String,
    /// Last reading (ISO), when known.
    pub updated_at: Option<String>,
    /// Reading is stale.
    pub stale: bool,
}

/// Health of one configured quota source.
#[derive(Debug, Clone, PartialEq)]
pub struct QuotaSource {
    /// Source id.
    pub id: String,
    /// Source name.
    pub name: String,
    /// Provider kind it feeds.
    pub provider: String,
    /// Last read succeeded.
    pub ok: bool,
    /// Failure line, when not ok.
    pub error: Option<String>,
    /// Last read (ISO), when known.
    pub updated_at: Option<String>,
}

/// Parsed `usage.limits` (+ injected account summaries).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsageLimits {
    /// Global per-provider entries.
    pub providers: Vec<ProviderLimits>,
    /// Per-account (pooled) entries.
    pub accounts: Vec<ProviderLimits>,
    /// Account summaries for card titles.
    pub summaries: Vec<LimitAccount>,
    /// Machines in the pooled answer.
    pub machines: Vec<MachineUsage>,
    /// Configured quota sources.
    pub quota_sources: Vec<QuotaSource>,
    /// Providers with a live read in flight.
    pub refreshing: Vec<String>,
}

/// One painted card: entry + its account, when matched.
#[derive(Debug, Clone, Copy)]
pub struct LimitCard<'a> {
    /// The limits entry.
    pub entry: &'a ProviderLimits,
    /// Matched account summary.
    pub account: Option<&'a LimitAccount>,
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_provider_limits(value: &Value) -> Option<ProviderLimits> {
    let provider = opt_str(value, "provider")?;
    let limits = value
        .get("limits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| LimitWindow {
                    name: opt_str(row, "name").unwrap_or_default(),
                    used_percent: row
                        .get("used_percent")
                        .and_then(Value::as_f64)
                        .unwrap_or(f64::NAN),
                    window_minutes: row.get("window_minutes").and_then(Value::as_i64),
                    resets_at: row.get("resets_at").and_then(Value::as_i64),
                    resets_text: opt_str(row, "resets_text"),
                })
                .collect()
        })
        .unwrap_or_default();
    Some(ProviderLimits {
        provider,
        limits,
        updated_at: opt_str(value, "updated_at"),
        plan: opt_str(value, "plan"),
        stale: opt_str(value, "stale"),
        source: opt_str(value, "source"),
        retry_at: opt_str(value, "retry_at"),
        instance: opt_str(value, "instance"),
        account_key: opt_str(value, "account_key"),
        machine_name: opt_str(value, "machine_name"),
        pooled_from: value
            .get("pooled_from")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        reset_credits: value.get("reset_credits").and_then(|c| {
            Some((
                c.get("available")?.as_u64()?,
                c.get("redeemable")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ))
        }),
    })
}

/// Parses a `usage.limits` result; `None` when `providers`
/// is not an array (named, never painted as no limits).
pub fn parse_limits(value: &Value) -> Option<UsageLimits> {
    let providers = value.get("providers")?.as_array()?;
    let entries = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_array)
            .map(|rows| rows.iter().filter_map(parse_provider_limits).collect())
            .unwrap_or_default()
    };
    Some(UsageLimits {
        providers: providers.iter().filter_map(parse_provider_limits).collect(),
        accounts: entries("accounts"),
        summaries: value
            .get("account_summaries")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| {
                        Some(LimitAccount {
                            key: opt_str(row, "key"),
                            kind: row
                                .pointer("/provider/kind")
                                .and_then(Value::as_str)
                                .map(str::to_owned)?,
                            instance: row
                                .pointer("/provider/instance")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                            name: opt_str(row, "name").unwrap_or_default(),
                            plan: row
                                .pointer("/identity/plan")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                            is_default: row
                                .get("is_default")
                                .and_then(Value::as_bool)
                                .unwrap_or(false),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default(),
        machines: value
            .get("machines")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| MachineUsage {
                        name: opt_str(row, "name").unwrap_or_default(),
                        updated_at: opt_str(row, "updated_at"),
                        stale: row.get("stale").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        quota_sources: value
            .get("quota_sources")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .map(|row| QuotaSource {
                        id: opt_str(row, "id").unwrap_or_default(),
                        name: opt_str(row, "name").unwrap_or_default(),
                        provider: opt_str(row, "provider").unwrap_or_default(),
                        ok: row.get("ok").and_then(Value::as_bool).unwrap_or(false),
                        error: opt_str(row, "error"),
                        updated_at: opt_str(row, "updated_at"),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        refreshing: value
            .get("refreshing")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    })
}

impl UsageLimits {
    fn account_for(&self, entry: &ProviderLimits) -> Option<&LimitAccount> {
        self.summaries
            .iter()
            .find(|a| a.key.is_some() && a.key == entry.account_key)
            .or_else(|| {
                self.summaries
                    .iter()
                    .find(|a| a.kind == entry.provider && a.instance == entry.instance)
            })
    }

    /// v1 groups: per provider kind in first-seen order,
    /// pooled account cards when present, else the global
    /// entry; entries without windows never paint a card.
    pub fn groups(&self) -> Vec<(String, Vec<LimitCard<'_>>)> {
        let mut kinds: Vec<String> = Vec::new();
        for entry in self.providers.iter().chain(&self.accounts) {
            if !kinds.contains(&entry.provider) {
                kinds.push(entry.provider.clone());
            }
        }
        kinds
            .into_iter()
            .filter_map(|kind| {
                let pooled: Vec<LimitCard<'_>> = self
                    .accounts
                    .iter()
                    .filter(|e| e.provider == kind && !e.limits.is_empty())
                    .map(|entry| LimitCard {
                        entry,
                        account: self.account_for(entry),
                    })
                    .collect();
                let cards = if pooled.is_empty() {
                    self.providers
                        .iter()
                        .find(|e| e.provider == kind && !e.limits.is_empty())
                        .map(|entry| {
                            vec![LimitCard {
                                entry,
                                account: self.summaries.iter().find(|a| a.kind == kind),
                            }]
                        })
                        .unwrap_or_default()
                } else {
                    pooled
                };
                (!cards.is_empty()).then_some((kind, cards))
            })
            .collect()
    }

    /// Newest `updated_at` across entries (ISO sorts).
    pub fn newest_updated(&self) -> Option<&str> {
        self.providers
            .iter()
            .chain(&self.accounts)
            .filter_map(|e| e.updated_at.as_deref())
            .max()
    }
}

/// Card title (v1 LimitCard): account name, else the
/// account-key suffix, else "CLI account".
pub fn limit_card_title(card: LimitCard<'_>) -> String {
    if let Some(account) = card.account.filter(|a| !a.name.is_empty()) {
        return account.name.clone();
    }
    card.entry
        .account_key
        .as_deref()
        .and_then(|key| key.split_once(':').map(|(_, rest)| rest.to_owned()))
        .unwrap_or_else(|| "CLI account".to_owned())
}

/// Provider display name (v1 `PROVIDER_NAMES`).
pub fn provider_name(kind: &str) -> &str {
    match kind {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "cursor" => "Cursor",
        "opencode" => "OpenCode",
        "pi" => "pi",
        "omp" => "Oh My Pi",
        "antigravity" => "Antigravity",
        "grok-build" => "Grok Build",
        other => other,
    }
}

const PRIMARY_SESSION: [&str; 8] = [
    "five_hour",
    "five hour",
    "5-hour",
    "5 hour",
    "5h",
    "current session",
    "session",
    "primary",
];
const PRIMARY_WEEKLY: [&str; 10] = [
    "seven_day",
    "seven day",
    "7-day",
    "7 day",
    "weekly",
    "week",
    "this week",
    "current week",
    "current week (all models)",
    "secondary",
];
const KNOWN_MODELS: [&str; 4] = ["opus", "sonnet", "haiku", "fable"];

fn title_words(words: &str) -> String {
    words
        .split_whitespace()
        .map(|word| {
            if word.eq_ignore_ascii_case("oauth") {
                "OAuth".to_owned()
            } else {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().collect::<String>() + chars.as_str()
                })
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// "Opus" from "Opus this week" / "Current week (Opus)" /
/// "weekly Opus" (v1 modelWeeklyName).
fn model_weekly_name(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    if let Some(inner) = lower
        .strip_prefix("current week (")
        .and_then(|rest| rest.strip_suffix(')'))
        && inner.trim() != "all models"
    {
        return Some(title_words(inner.trim()));
    }
    if let Some(head) = lower.strip_suffix(" this week") {
        let head = head.strip_suffix(" only").unwrap_or(head);
        if !head.trim().is_empty() {
            return Some(title_words(head.trim()));
        }
    }
    let words: Vec<&str> = lower.split_whitespace().collect();
    if words.len() == 2 && KNOWN_MODELS.contains(&words[0]) && words[1] == "weekly" {
        return Some(title_words(words[0]));
    }
    if words.len() == 2 && words[0] == "weekly" && KNOWN_MODELS.contains(&words[1]) {
        return Some(title_words(words[1]));
    }
    None
}

fn window_duration(minutes: Option<i64>) -> Option<String> {
    let minutes = minutes.filter(|m| *m > 0)?;
    if minutes == 10_080 {
        return Some("Weekly".to_owned());
    }
    if minutes > 1440 && minutes % 1440 == 0 {
        return Some(format!("{}d", minutes / 1440));
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    Some(if hours == 0 {
        format!("{rest}m")
    } else if rest == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {rest}m")
    })
}

/// Plain window label (v1 limitLabel, display form):
/// primary allowances read 5h/Weekly, a model weekly is
/// the model alone, machine ids name their scope first,
/// custom labels stay untouched.
pub fn limit_label(window: &LimitWindow) -> String {
    let name = window.name.trim();
    let lower = name.to_lowercase();
    if let Some(cut) = name.rfind(" · ") {
        let (family, suffix) = (name[..cut].trim(), name[cut + 5..].trim());
        let suffix_lower = suffix.to_lowercase();
        if !PRIMARY_WEEKLY.contains(&suffix_lower.as_str())
            && !PRIMARY_SESSION.contains(&suffix_lower.as_str())
        {
            return name.to_owned();
        }
        let label = window_duration(window.window_minutes).unwrap_or_else(|| {
            if PRIMARY_WEEKLY.contains(&suffix_lower.as_str()) {
                "Weekly".into()
            } else {
                "5h".into()
            }
        });
        return if label == "Weekly" {
            family.to_owned()
        } else {
            format!("{family} · {label}")
        };
    }
    if let Some(model) = model_weekly_name(name) {
        return model;
    }
    if lower == "daily" {
        return window_duration(window.window_minutes).unwrap_or_else(|| name.to_owned());
    }
    if name.is_empty() || PRIMARY_SESSION.contains(&lower.as_str()) {
        if lower == "primary" && window.window_minutes == Some(10_080) {
            return "Weekly".to_owned();
        }
        return window_duration(window.window_minutes).unwrap_or_else(|| "5h".to_owned());
    }
    if PRIMARY_WEEKLY.contains(&lower.as_str()) {
        if lower == "secondary" && window.window_minutes != Some(10_080) {
            // Bare "Secondary" only means Weekly with its window.
            return window_duration(window.window_minutes).unwrap_or_else(|| "Weekly".into());
        }
        return "Weekly".to_owned();
    }
    // Machine ids: snake/kebab/camel naming a window.
    let machine = (name.contains('_') || name.contains('-'))
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        || (name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && name.chars().any(|c| c.is_ascii_uppercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric()));
    if machine {
        let mut spaced = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() && !spaced.is_empty() {
                spaced.push(' ');
            }
            spaced.push(if c == '_' || c == '-' { ' ' } else { c });
        }
        let words: Vec<String> = spaced.split_whitespace().map(str::to_lowercase).collect();
        let joined = words.join(" ");
        for (forms, word) in [
            (vec!["five hour", "5 hour", "session"], "session"),
            (vec!["seven day", "7 day", "weekly", "week"], "weekly"),
            (vec!["monthly", "month"], "monthly"),
        ] {
            if let Some(form) = forms.iter().find(|f| joined.contains(**f)) {
                let replaced = joined.replacen(form, " ", 1);
                let rest: Vec<&str> = replaced
                    .split_whitespace()
                    .filter(|w| *w != "included" && *w != "only")
                    .collect();
                if rest.is_empty() {
                    return match word {
                        "session" if !words.iter().any(|w| w == "session") => "5h".into(),
                        "session" => "Session".into(),
                        "weekly" => "Weekly".into(),
                        _ => "Monthly".into(),
                    };
                }
                if word == "weekly" && rest.len() == 1 && KNOWN_MODELS.contains(&rest[0]) {
                    return title_words(rest[0]);
                }
                if word == "monthly" && words.first().map(String::as_str) == Some("monthly") {
                    return title_words(&joined);
                }
                let label = window_duration(window.window_minutes).unwrap_or_else(|| match word {
                    "session" => "5h".into(),
                    "weekly" => "Weekly".into(),
                    _ => "Monthly".into(),
                });
                return format!("{} {}", title_words(&rest.join(" ")), label.to_lowercase());
            }
        }
        return title_words(&joined);
    }
    name.to_owned()
}

/// Percent used, or `None` when unknown: not reported, or
/// the window reset since it was read (v1 limitUsed).
pub fn limit_used(window: &LimitWindow, now_unix: i64) -> Option<f64> {
    if window.resets_at.is_some_and(|at| at <= now_unix) {
        return None;
    }
    window
        .used_percent
        .is_finite()
        .then(|| window.used_percent.clamp(0.0, 100.0))
}

/// "38% used · 62% left", or why there is no number.
pub fn limit_usage_label(window: &LimitWindow, now_unix: i64) -> String {
    match limit_used(window, now_unix) {
        #[expect(clippy::cast_possible_truncation, reason = "percent 0..=100")]
        Some(used) => {
            let rounded = used.round() as i64;
            format!("{rounded}% used · {}% left", 100 - rounded)
        }
        None if window.resets_at.is_some_and(|at| at <= now_unix) => {
            "Not read since reset".to_owned()
        }
        None => "Unavailable".to_owned(),
    }
}

/// Which half of a rail ring a window paints (v1 593bf23):
/// 5h above the logo, Weekly below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailHalf {
    /// Top arc (5h, 40% of the drawable circumference).
    Top,
    /// Bottom arc (Weekly, 60%).
    Bottom,
}

/// One rail-ring window: half, spoken label, tightest used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RailWindow {
    /// Arc half; `None` = one full ring (other quotas).
    pub half: Option<RailHalf>,
    /// "5h" / "Weekly" / "" for the full ring.
    pub label: &'static str,
    /// Tightest valid used percent in the group.
    pub used: Option<f64>,
}

/// Window-only label (v1 `windowLabel`): reported duration
/// first (300m reads 5h, a week reads Weekly), then the
/// name forms; bare primary/secondary/session keep their
/// name, so they never join a rail half without a length.
pub fn window_label(window: &LimitWindow) -> String {
    if let Some(label) = window_duration(window.window_minutes) {
        return label;
    }
    let name = window.name.trim();
    let lower = name.to_lowercase();
    if ["primary", "secondary", "session", "current session"].contains(&lower.as_str()) {
        return name.to_owned();
    }
    if PRIMARY_SESSION.contains(&lower.as_str()) {
        return "5h".to_owned();
    }
    if PRIMARY_WEEKLY.contains(&lower.as_str()) || model_weekly_name(name).is_some() {
        return "Weekly".to_owned();
    }
    if let Some(cut) = name.rfind(" \u{b7} ") {
        return window_label(&LimitWindow {
            name: name[cut + 4..].to_owned(),
            used_percent: f64::NAN,
            window_minutes: None,
            resets_at: None,
            resets_text: None,
        });
    }
    // Machine ids naming a window (v1 splitWindow).
    let machine = (name.contains('_') || name.contains('-'))
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        || (name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && name.chars().any(|c| c.is_ascii_uppercase())
            && name.chars().all(|c| c.is_ascii_alphanumeric()));
    if machine {
        let mut spaced = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() && !spaced.is_empty() {
                spaced.push(' ');
            }
            spaced.push(if c == '_' || c == '-' { ' ' } else { c });
        }
        let words: Vec<String> = spaced.split_whitespace().map(str::to_lowercase).collect();
        let joined = words.join(" ");
        for (forms, word) in [
            (vec!["five hour", "5 hour", "session"], "session"),
            (vec!["seven day", "7 day", "weekly", "week"], "weekly"),
            (vec!["monthly", "month"], "monthly"),
        ] {
            if forms.iter().any(|f| {
                joined
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .windows(f.split_whitespace().count())
                    .any(|w| w.join(" ") == *f)
            }) {
                return match word {
                    "session" if !words.iter().any(|w| w == "session") => "5h".into(),
                    "session" => "Session".into(),
                    "weekly" => "Weekly".into(),
                    _ => "Monthly".into(),
                };
            }
        }
        return title_words(&joined);
    }
    if name.is_empty() {
        "Usage limit".to_owned()
    } else {
        name.to_owned()
    }
}

/// Tightest (closest to running out) valid used percent
/// (v1 `bindingLimit`).
pub fn binding_used(limits: &[LimitWindow], now_unix: i64) -> Option<f64> {
    limits
        .iter()
        .filter_map(|w| limit_used(w, now_unix))
        .reduce(f64::max)
}

/// Rail windows for one entry (v1 `railWindows`, 593bf23):
/// split 5h/Weekly when either exists, else one full ring
/// for other quotas.
pub fn rail_windows(entry: &ProviderLimits, now_unix: i64) -> Vec<RailWindow> {
    let session: Vec<LimitWindow> = entry
        .limits
        .iter()
        .filter(|w| window_label(w) == "5h")
        .cloned()
        .collect();
    let weekly: Vec<LimitWindow> = entry
        .limits
        .iter()
        .filter(|w| window_label(w) == "Weekly")
        .cloned()
        .collect();
    if session.is_empty() && weekly.is_empty() {
        return vec![RailWindow {
            half: None,
            label: "",
            used: binding_used(&entry.limits, now_unix),
        }];
    }
    vec![
        RailWindow {
            half: Some(RailHalf::Top),
            label: "5h",
            used: binding_used(&session, now_unix),
        },
        RailWindow {
            half: Some(RailHalf::Bottom),
            label: "Weekly",
            used: binding_used(&weekly, now_unix),
        },
    ]
}

/// Values possibly out of date (v1 `limitsStale`): a stale
/// reason, stored from the last run, no/old timestamp
/// (>10 min). Stale rings dim, never hide.
pub fn limits_stale(entry: &ProviderLimits, now_unix: i64) -> bool {
    if entry.stale.is_some() || entry.source.as_deref() == Some("stored") {
        return true;
    }
    match entry.updated_at.as_deref().and_then(parse_iso_unix) {
        Some(at) => now_unix - at > 600,
        None => true,
    }
}

/// "38 percent used, 62 percent left" (v1
/// `limitScreenReaderText`).
pub fn limit_screen_reader_text(used: f64) -> String {
    #[expect(clippy::cast_possible_truncation, reason = "percent 0..=100")]
    let rounded = used.clamp(0.0, 100.0).round() as i64;
    format!("{rounded} percent used, {} percent left", 100 - rounded)
}

/// SVG path for one ring arc (v1 `ringArc` at 2986c5c):
/// 24 box, radius 10.25, stroke 2. A half leaves room for
/// round caps + a gap each side and splits the drawable
/// circumference 40% (5h, centred at top) / 60% (Weekly,
/// centred at bottom); weekly fills past 180 degrees take
/// the large-arc flag. Full ring starts at 12 o'clock.
pub fn ring_arc_path(half: Option<RailHalf>, fraction: f64) -> String {
    let f = fraction.clamp(0.0, 1.0);
    let (size, radius, stroke) = (24.0_f64, 10.25_f64, 2.0_f64);
    let c = size / 2.0;
    let point = |a: f64| format!("{:.3} {:.3}", c + radius * a.sin(), c - radius * a.cos());
    match half {
        Some(half) => {
            let available = 2.0 * std::f64::consts::PI - 4.0 * stroke / radius;
            let span = available * if half == RailHalf::Top { 0.4 } else { 0.6 };
            let start = (if half == RailHalf::Top {
                0.0
            } else {
                std::f64::consts::PI
            }) - span / 2.0;
            let sweep = f * span;
            format!(
                "M {} A {radius} {radius} 0 {} 1 {}",
                point(start),
                u8::from(sweep > std::f64::consts::PI),
                point(start + sweep)
            )
        }
        None if f >= 0.9999 => format!(
            "M {} A {radius} {radius} 0 1 1 {} A {radius} {radius} 0 1 1 {}",
            point(0.0),
            point(std::f64::consts::PI),
            point(0.0)
        ),
        None => format!(
            "M {} A {radius} {radius} 0 {} 1 {}",
            point(0.0),
            u8::from(f > 0.5),
            point(f * 2.0 * std::f64::consts::PI)
        ),
    }
}

/// Which share a limit bar fills by (v1 LimitFillMode;
/// desktop default Remaining).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LimitFill {
    /// Fill by share remaining.
    #[default]
    Remaining,
    /// Fill by share used.
    Used,
}

/// Bar fill 0..=100 for the picked direction.
pub fn limit_fill_percent(used: f64, fill: LimitFill) -> f64 {
    let clamped = used.clamp(0.0, 100.0);
    match fill {
        LimitFill::Used => clamped,
        LimitFill::Remaining => 100.0 - clamped,
    }
}

/// Tone near a limit (v1 limitTone): warning at 75% used,
/// critical at 90%.
pub fn limit_tone(used: f64) -> &'static str {
    if used >= 90.0 {
        "critical"
    } else if used >= 75.0 {
        "warning"
    } else {
        "normal"
    }
}

/// Even-pace mark (v1 limitPace): share of the window
/// still to come, its label, and whether spending runs
/// out before reset. Skips the first 5% of a window.
pub fn limit_pace(window: &LimitWindow, now_unix: i64) -> Option<(f64, String, bool)> {
    let used = limit_used(window, now_unix)?;
    let window_secs = window.window_minutes.filter(|m| *m > 0)? * 60;
    let remaining = window.resets_at? - now_unix;
    if remaining <= 0 || remaining > window_secs {
        return None;
    }
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    let elapsed = 1.0 - remaining as f64 / window_secs as f64;
    if elapsed < 0.05 {
        return None;
    }
    let even_left = (1.0 - elapsed) * 100.0;
    if used >= 100.0 {
        return Some((even_left, "Limit reached".to_owned(), true));
    }
    #[expect(clippy::cast_possible_truncation, reason = "percent points")]
    let reserve = (elapsed * 100.0 - used).round() as i64;
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    let secs_to_full = if used > 0.0 {
        (100.0 - used) / (used / (elapsed * window_secs as f64))
    } else {
        f64::INFINITY
    };
    #[expect(clippy::cast_precision_loss, reason = "pace display math")]
    if secs_to_full < remaining as f64 {
        let minutes = (secs_to_full / 60.0).round().max(1.0);
        #[expect(clippy::cast_possible_truncation, reason = "display minutes")]
        let minutes = minutes as i64;
        let span = if minutes < 60 {
            format!("{minutes}m")
        } else if minutes < 24 * 60 {
            format!("{}h {}m", minutes / 60, minutes % 60)
        } else {
            format!("{}d {}h", minutes / 1440, (minutes % 1440) / 60)
        };
        return Some((even_left, format!("Runs out in {span}"), true));
    }
    Some((
        even_left,
        if reserve > 0 {
            format!("{reserve}% in reserve")
        } else {
            "On pace".to_owned()
        },
        false,
    ))
}

/// Reset line (v1 resetLabel): relative within a day,
/// else a UTC date (v1 paints local time; no tz database
/// here, so UTC is spelled), else the harness's words.
pub fn limit_reset_label(window: &LimitWindow, now_unix: i64) -> Option<String> {
    if let Some(at) = window.resets_at {
        if at <= now_unix {
            return Some("Reset since last update".to_owned());
        }
        let minutes = (at - now_unix + 30) / 60;
        if minutes <= 0 {
            return Some("Resets now".to_owned());
        }
        if minutes < 60 {
            return Some(format!("Resets in {minutes}m"));
        }
        if minutes < 24 * 60 {
            return Some(format!("Resets in {}h {}m", minutes / 60, minutes % 60));
        }
        let stamp = since_rfc3339(at, 0);
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let month: usize = stamp[5..7].parse().unwrap_or(1);
        return Some(format!(
            "Resets {} {} {}, {} UTC",
            MONTHS[(month - 1).min(11)],
            stamp[8..10].trim_start_matches('0'),
            &stamp[11..16],
            &stamp[..4]
        ));
    }
    window
        .resets_text
        .as_ref()
        .map(|text| format!("Resets {text}"))
}

/// Days from civil date (inverse of `since_rfc3339`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Parses an ISO instant to unix seconds; `None` when the
/// shape is not one this build reads.
pub fn parse_iso_unix(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' {
        return None;
    }
    let num = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    let mut secs = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s;
    let tail = &text[19..];
    let tail = tail.strip_prefix('.').map_or(tail, |frac| {
        let digits = frac.chars().take_while(char::is_ascii_digit).count();
        &frac[digits..]
    });
    if tail.is_empty() || tail == "Z" {
        return Some(secs);
    }
    let (sign, offset) = match tail.strip_prefix('+') {
        Some(rest) => (1, rest),
        None => (-1, tail.strip_prefix('-')?),
    };
    let (oh, om) = offset.split_once(':')?;
    secs -= sign * (oh.parse::<i64>().ok()? * 3600 + om.parse::<i64>().ok()? * 60);
    Some(secs)
}

/// Age of a reading (v1 updatedAgo): "just now",
/// "4 min ago", "3 h ago", "2 days ago".
pub fn updated_ago(updated_at: Option<&str>, now_unix: i64) -> Option<String> {
    let at = parse_iso_unix(updated_at?)?;
    let minutes = (now_unix - at) / 60;
    Some(if minutes < 1 {
        "just now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} min ago")
    } else if minutes < 48 * 60 {
        format!("{} h ago", minutes / 60)
    } else {
        format!("{} days ago", minutes / 1440)
    })
}

/// Why values are not current (v1 staleCaption); `None`
/// while reads succeed.
pub fn stale_caption(entry: &ProviderLimits, now_unix: i64) -> Option<String> {
    let name = provider_name(&entry.provider);
    let reason = match entry.stale.as_deref()? {
        "login_refresh" => format!("Waiting for {name} to refresh its sign-in."),
        "throttled" => match entry
            .retry_at
            .as_deref()
            .and_then(parse_iso_unix)
            .filter(|at| *at > now_unix)
        {
            Some(at) => format!(
                "Couldn’t read the latest limits. Next check at {} UTC.",
                &since_rfc3339(at, 0)[11..16]
            ),
            None => "Couldn’t read the latest limits.".to_owned(),
        },
        "unavailable" => "Couldn’t read the latest limits.".to_owned(),
        "signed_out" => format!("Sign in to {name} to update limits."),
        "from_last_run" => "From the last time Koko ran.".to_owned(),
        "network_edge" => {
            "Temporarily blocked by the network. Your login is fine; showing the last limits."
                .to_owned()
        }
        _ => return None,
    };
    Some(match updated_ago(entry.updated_at.as_deref(), now_unix) {
        Some(ago) => format!("Last updated {ago}. {reason}"),
        None => reason,
    })
}

// ---------------------------------------------------------------- queued follow-ups
//
// v1 composer tray queued section (ComposerTray.tsx at
// 141fec4, incl. 8f381e6 Steer at rest): `queue.list`
// rows for the open thread, hold from `holds`, blocked
// reasons from `blocked`. Subagent/task/helper tray
// sections are pre-existing owed surfaces, not this lane.

/// One queued follow-up (v1 `QueuedMessage`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedItem {
    /// Message id.
    pub id: String,
    /// Owning thread.
    pub thread_id: String,
    /// `UserMessage` JSON, verbatim for steer/update.
    pub message: String,
    /// Paused on its own (dispatch skips it).
    pub paused: bool,
    /// Held reason from `queue.list` `blocked`.
    pub blocked_reason: Option<String>,
}

/// Whole-queue pause (v1 `QueueHold`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueHold {
    /// Turn whose settlement paused the queue.
    pub turn_id: String,
    /// stopped / failed / usage_limit.
    pub reason: String,
}

/// Agents whose running turn accepts steering (v1
/// `STEERABLE`); others only queue.
pub fn can_steer(kind: &str) -> bool {
    matches!(
        kind,
        "claude-code" | "codex" | "cursor" | "pi" | "omp" | "antigravity"
    )
}

/// "3 queued" / "3 queued \u{b7} 1 paused" / "3 queued
/// \u{b7} paused" (v1 `queuedSummary`).
pub fn queued_summary(count: usize, paused: usize, hold: Option<&QueueHold>) -> String {
    if count > 0 && (hold.is_some() || paused >= count) {
        format!("{count} queued \u{b7} paused")
    } else if paused > 0 {
        format!("{count} queued \u{b7} {paused} paused")
    } else {
        format!("{count} queued")
    }
}

/// Short hold label (v1 `queueHoldLabel`).
pub fn queue_hold_label(reason: &str) -> &'static str {
    match reason {
        "stopped" => "Paused \u{b7} turn stopped",
        "failed" => "Paused \u{b7} turn failed",
        "usage_limit" => "Paused \u{b7} usage limit",
        _ => "Paused",
    }
}

/// Row preview (v1 `queuedPreview`, prompt arm): words,
/// else part labels, else Image/N images, else the
/// generic line. Returns (text, image_count, images_only).
/// Structured update/result messages paint their text
/// parts here; the structured summary is owed.
pub fn queued_preview(message_json: &str) -> (String, usize, bool) {
    let value: Value = serde_json::from_str(message_json).unwrap_or(Value::Null);
    let parts = value
        .get("parts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut images = 0_usize;
    let mut words: Vec<&str> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for part in &parts {
        match part.get("type").and_then(Value::as_str).unwrap_or("") {
            "text" => {
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    words.push(text);
                }
            }
            "image" => images += 1,
            "attachment" => {
                let media = part.get("media_type").and_then(Value::as_str).unwrap_or("");
                if media.starts_with("image/") {
                    images += 1;
                } else if let Some(name) = part.get("name").and_then(Value::as_str) {
                    labels.push(name.to_owned());
                }
            }
            "file_mention" => {
                if let Some(path) = part.get("path").and_then(Value::as_str) {
                    labels.push(format!("@{path}"));
                }
            }
            "skill" => {
                if let Some(name) = part.get("name").and_then(Value::as_str) {
                    labels.push(format!("${name}"));
                }
            }
            "mention" => {
                if let Some(name) = part
                    .get("display_name")
                    .or_else(|| part.get("name"))
                    .and_then(Value::as_str)
                {
                    labels.push(format!("@{name}"));
                }
            }
            "thread_reference" => {
                if let Some(title) = part.get("title").and_then(Value::as_str) {
                    labels.push(format!("@{title}"));
                }
            }
            "pull_request_reference" => {
                let number = part.get("number").and_then(Value::as_u64).unwrap_or(0);
                let title = part.get("title").and_then(Value::as_str).unwrap_or("");
                labels.push(format!("#{number} {title}"));
            }
            _ => {}
        }
    }
    let text = words.join(" ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !text.is_empty() {
        return (text, images, false);
    }
    if !labels.is_empty() {
        return (labels.join(" "), images, false);
    }
    if images > 0 {
        return (
            if images == 1 {
                "Image".to_owned()
            } else {
                format!("{images} images")
            },
            images,
            true,
        );
    }
    ("Queued follow-up".to_owned(), 0, false)
}

/// Plain text of a queued message when it is text-only
/// (the editable shape here); `None` otherwise.
pub fn queued_text(message_json: &str) -> Option<String> {
    let value: Value = serde_json::from_str(message_json).ok()?;
    let parts = value.get("parts")?.as_array()?;
    if parts
        .iter()
        .any(|p| p.get("type").and_then(Value::as_str) != Some("text"))
    {
        return None;
    }
    Some(
        parts
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// Parses `queue.list` for one thread: (rows, hold).
pub fn parse_queue(value: &Value, thread_id: &str) -> (Vec<QueuedItem>, Option<QueueHold>) {
    let blocked: Vec<(String, String)> = value
        .get("blocked")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some((
                        opt_str(row, "message_id")?,
                        opt_str(row, "reason").unwrap_or_default(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let rows = value
        .get("messages")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| opt_str(row, "thread_id").as_deref() == Some(thread_id))
                .filter_map(|row| {
                    let id = opt_str(row, "id")?;
                    Some(QueuedItem {
                        blocked_reason: blocked
                            .iter()
                            .find(|(mid, _)| *mid == id)
                            .map(|(_, reason)| reason.clone()),
                        id,
                        thread_id: thread_id.to_owned(),
                        message: row
                            .get("message")
                            .map_or_else(|| "{}".to_owned(), Value::to_string),
                        paused: row.get("paused").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let hold = value
        .get("holds")
        .and_then(Value::as_array)
        .and_then(|holds| {
            holds
                .iter()
                .find(|h| opt_str(h, "thread_id").as_deref() == Some(thread_id))
        })
        .map(|h| QueueHold {
            turn_id: opt_str(h, "turn_id").unwrap_or_default(),
            reason: opt_str(h, "reason").unwrap_or_default(),
        });
    (rows, hold)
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
    /// `usage.limits {cached, all_accounts, pooled,
    /// refresh?}` (+ accounts list sequenced by the client).
    Limits {
        /// Re-read every provider now (v1 Refresh).
        refresh: bool,
    },
    /// `usage.reset_credit.redeem {provider:{kind,instance},
    /// window, confirm:true}` (v1 RedeemDialog; spends one
    /// banked credit, cannot be undone).
    RedeemReset {
        /// Provider kind of the card.
        provider: String,
        /// Account instance (`default` when unset, v1).
        instance: String,
        /// Window name chosen in the dialog.
        window: String,
    },
    /// `queue.list {thread_id}` for the open thread.
    QueueList {
        /// Thread whose queue loads.
        thread_id: String,
    },
    /// `queue.remove {thread_id, id}`.
    QueueRemove {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
    },
    /// `queue.move {thread_id, id, anchor_id}`.
    QueueMove {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Neighbor it crosses.
        anchor_id: String,
    },
    /// `queue.merge {thread_id, id, into_id}`.
    QueueMerge {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Previous follow-up it folds into.
        into_id: String,
    },
    /// `queue.set_paused {thread_id, id, paused}`.
    QueueSetPaused {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// New paused state.
        paused: bool,
    },
    /// `queue.resume {thread_id, turn_id}`.
    QueueResume {
        /// Owning thread.
        thread_id: String,
        /// Hold acknowledgement key.
        turn_id: String,
    },
    /// `queue.update` one edited follow-up in place.
    QueueUpdate {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// Replacement `UserMessage` JSON.
        message: String,
    },
    /// Steer one queued follow-up now: `queue.remove`
    /// then `threads.steer`, sequenced by the client
    /// (v1 `steerQueued`).
    QueueSteer {
        /// Owning thread.
        thread_id: String,
        /// Queued message id.
        id: String,
        /// `UserMessage` JSON to steer with.
        message: String,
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
    /// `github.pr.detail {project_id, number, repo?}` —
    /// one pull-follow poller read (v1 `prCall`).
    PullDetail {
        /// Followed target the read settles.
        target: crate::pull_follow::Target,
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
            Self::Limits { refresh } => {
                let mut params = json!({
                    "cached": true,
                    "all_accounts": true,
                    "pooled": true,
                });
                if *refresh && let Some(obj) = params.as_object_mut() {
                    obj.insert("refresh".into(), json!(true));
                }
                ("usage.limits", params)
            }
            Self::RedeemReset {
                provider,
                instance,
                window,
            } => (
                "usage.reset_credit.redeem",
                json!({
                    "provider": { "kind": provider, "instance": instance },
                    "window": window,
                    "confirm": true,
                }),
            ),
            Self::QueueList { thread_id } => ("queue.list", json!({ "thread_id": thread_id })),
            Self::QueueRemove { thread_id, id } => {
                ("queue.remove", json!({ "thread_id": thread_id, "id": id }))
            }
            Self::QueueMove {
                thread_id,
                id,
                anchor_id,
            } => (
                "queue.move",
                json!({ "thread_id": thread_id, "id": id, "anchor_id": anchor_id }),
            ),
            Self::QueueMerge {
                thread_id,
                id,
                into_id,
            } => (
                "queue.merge",
                json!({ "thread_id": thread_id, "id": id, "into_id": into_id }),
            ),
            Self::QueueSetPaused {
                thread_id,
                id,
                paused,
            } => (
                "queue.set_paused",
                json!({ "thread_id": thread_id, "id": id, "paused": paused }),
            ),
            Self::QueueResume { thread_id, turn_id } => (
                "queue.resume",
                json!({ "thread_id": thread_id, "turn_id": turn_id }),
            ),
            Self::QueueUpdate {
                thread_id,
                id,
                message,
            } => (
                "queue.update",
                json!({
                    "id": id,
                    "thread_id": thread_id,
                    "message": serde_json::from_str::<Value>(message)
                        .unwrap_or_else(|_| json!({ "parts": [] })),
                }),
            ),
            Self::QueueSteer { thread_id, id, .. } => {
                ("queue.remove", json!({ "thread_id": thread_id, "id": id }))
            }
            Self::Migrate { .. } => ("threads.create", self.migrate_create_params()),
            Self::PullDetail { target } => {
                let mut params = json!({
                    "project_id": target.project_id,
                    "number": target.number,
                });
                if let (Some(repo), Some(obj)) = (&target.repo, params.as_object_mut()) {
                    obj.insert("repo".into(), json!(repo));
                }
                ("github.pr.detail", params)
            }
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

/// Open usage dialog (v1 `PooledDialogs.tsx` at 49fe014):
/// the card entry is snapshotted at open, as v1 holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum UsageDialog {
    /// Where a pooled card's numbers came from.
    Pooled {
        /// Card entry at open.
        entry: ProviderLimits,
        /// Account display name (v1 dialogName).
        account_name: String,
    },
    /// Spend one banked reset credit (confirm first).
    Redeem {
        /// Card entry at open.
        entry: ProviderLimits,
        /// Account display name (v1 dialogName).
        account_name: String,
        /// Chosen window name (v1: first window default).
        window: String,
        /// Redeem call in flight; close is refused (v1).
        busy: bool,
        /// Provider answer verbatim, or the failure line.
        answer: Option<String>,
        /// Answer is a failure (red, retry offered, v1).
        failed: bool,
    },
}

impl UsageDialog {
    /// Redeem windows: `(name, label)` per v1 — the wire
    /// name, falling back to the painted label when unnamed.
    pub fn redeem_windows(entry: &ProviderLimits) -> Vec<(String, String)> {
        entry
            .limits
            .iter()
            .map(|window| {
                let label = limit_label(window);
                let name = if window.name.trim().is_empty() {
                    label.clone()
                } else {
                    window.name.clone()
                };
                (name, label)
            })
            .collect()
    }
}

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
    /// Limits tab selected (v1 TABS; default Usage).
    pub limits_tab: bool,
    /// Limits page data; `None` = not loaded yet.
    pub limits: Option<UsageLimits>,
    /// Limits load in flight.
    pub limits_loading: bool,
    /// Limits error line (last cards stay painted).
    pub limits_error: Option<String>,
    /// Limits fetch requested for this tab entry.
    pub limits_requested: bool,
    /// Bar fill direction (default remaining, v1).
    pub limits_fill: LimitFill,
    /// Open pooled/redeem dialog, when one is up.
    pub usage_dialog: Option<UsageDialog>,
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
    /// Queued follow-ups of `queued_thread`.
    pub queued: Vec<QueuedItem>,
    /// Thread `queued` belongs to.
    pub queued_thread: String,
    /// Whole-queue hold, when the daemon reports one.
    pub queued_hold: Option<QueueHold>,
    /// Queue fetch requested for the open thread.
    pub queue_requested: bool,
    /// Last queue action failure, named above the tray.
    pub queue_error: Option<String>,
    /// Reader's tray open choice; `None` = v1 default
    /// (open while <= 7 rows).
    pub tray_open: Option<bool>,
    /// Hovered queued row (actions reveal).
    pub queue_hover: Option<String>,
    /// Keyboard-focused queued row (actions reveal).
    pub queue_focus: Option<String>,
    /// Queued follow-up being edited in the composer.
    pub queued_editing: Option<String>,
    /// Daemon carries `queue.pause.v1`.
    pub queue_pause_supported: bool,
    /// Pull-follow poller (records + schedule).
    pub follow: crate::pull_follow::Follow,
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
            limits_tab: false,
            limits: None,
            limits_loading: false,
            limits_error: None,
            limits_requested: false,
            limits_fill: LimitFill::Remaining,
            usage_dialog: None,
            migrate_open: false,
            migrate_query: TextEdit::default(),
            migrate_archive: true,
            migrate_busy: None,
            migrate_error: None,
            queued: Vec::new(),
            queued_thread: String::new(),
            queued_hold: None,
            queue_requested: false,
            queue_error: None,
            tray_open: None,
            queue_hover: None,
            queue_focus: None,
            queued_editing: None,
            queue_pause_supported: false,
            follow: crate::pull_follow::Follow::default(),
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
    /// Returns an announcement when one should paint
    /// (migrate, pull-follow). `prefs` (incl. master) gates
    /// followed notices (per-event switches + master
    /// setting, v1); pull-follow announcements also carry
    /// the OS-notification fields (src/notify.rs).
    pub fn apply(
        &mut self,
        call: &Call,
        result: Result<Value, String>,
        prefs: &NotifyPrefs,
    ) -> Option<crate::notify::Announce> {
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
            (Call::Limits { .. }, Ok(value)) => {
                self.limits_loading = false;
                match parse_limits(&value) {
                    Some(limits) => {
                        self.limits = Some(limits);
                        self.limits_error = None;
                    }
                    None => {
                        self.limits_error = Some(
                            "The daemon answered limits in a shape this build cannot read."
                                .to_owned(),
                        );
                    }
                }
                None
            }
            (Call::Limits { .. }, Err(reason)) => {
                self.limits_loading = false;
                self.limits_error = Some(format!("Couldn't load limits. {reason}"));
                None
            }
            (Call::RedeemReset { .. }, Ok(value)) => {
                // Provider's answer verbatim (v1); a missing
                // message is named, never faked as success copy.
                let message = value
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        "The daemon answered the redeem without a message.".to_owned()
                    });
                if let Some(UsageDialog::Redeem {
                    busy,
                    answer,
                    failed,
                    ..
                }) = &mut self.usage_dialog
                {
                    *busy = false;
                    *answer = Some(message);
                    *failed = false;
                }
                // v1 onDone = refreshAll: re-read limits so
                // the spent credit / reset window paints true.
                self.limits_loading = true;
                self.outbox.push(Call::Limits { refresh: true });
                None
            }
            (Call::RedeemReset { .. }, Err(reason)) => {
                if let Some(UsageDialog::Redeem {
                    busy,
                    answer,
                    failed,
                    ..
                }) = &mut self.usage_dialog
                {
                    *busy = false;
                    *answer = Some(reason);
                    *failed = true;
                }
                None
            }
            (Call::QueueList { thread_id }, Ok(value)) => {
                if *thread_id == self.queued_thread {
                    let (rows, hold) = parse_queue(&value, thread_id);
                    self.queued = rows;
                    self.queued_hold = hold;
                }
                None
            }
            (Call::QueueList { .. }, Err(_)) => {
                // Older daemons have no queue (v1 loadQueue
                // catch): rows stay as painted, no error line.
                None
            }
            (
                Call::QueueRemove { .. }
                | Call::QueueMove { .. }
                | Call::QueueMerge { .. }
                | Call::QueueSetPaused { .. }
                | Call::QueueResume { .. }
                | Call::QueueUpdate { .. }
                | Call::QueueSteer { .. },
                Ok(_),
            ) => {
                self.queue_error = None;
                // Re-read either way: the tray shows the
                // daemon's truth, never the optimistic guess.
                self.queue_requested = false;
                None
            }
            (Call::QueueSteer { .. }, Err(reason)) => {
                self.queue_error = Some(format!(
                    "Couldn\u{2019}t steer with this follow-up. If the turn just ended it was already sent; otherwise try again. {reason}"
                ));
                self.queue_requested = false;
                None
            }
            (
                Call::QueueRemove { .. }
                | Call::QueueMove { .. }
                | Call::QueueMerge { .. }
                | Call::QueueSetPaused { .. }
                | Call::QueueResume { .. }
                | Call::QueueUpdate { .. },
                Err(reason),
            ) => {
                self.queue_error = Some(format!("Queue update failed. {reason}"));
                self.queue_requested = false;
                None
            }
            (Call::Migrate { .. }, Ok(value)) => {
                self.migrate_busy = None;
                self.migrate_open = false;
                self.migrate_error = None;
                // Archive refusal is named, never buried: the
                // new thread runs either way (v1).
                match value.get("archive_error").and_then(Value::as_str) {
                    Some(reason) => Some(crate::notify::Announce::plain(format!(
                        "Migrated. The original thread was not archived: {reason}"
                    ))),
                    None => Some(crate::notify::Announce::plain(
                        "Migrated to the new project.".to_owned(),
                    )),
                }
            }
            (Call::Migrate { .. }, Err(reason)) => {
                self.migrate_busy = None;
                self.migrate_error = Some(format!("Couldn't migrate the thread. {reason}"));
                None
            }
            (Call::PullDetail { target }, result) => {
                let notice = self
                    .follow
                    .apply(prefs, target, result, crate::daemon::now_unix());
                // Master gate (v1 announce): followed notices
                // ride the same `notifications` setting.
                notice.filter(|_| prefs.master)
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
            &NotifyPrefs::default(),
        );
        let last = f.asides_of("t1").pop().expect("card");
        assert!(matches!(
            last.state,
            AsideState::Answered { running: true, .. }
        ));
    }

    #[test]
    fn queue_parse_preview_summary_and_steer_gate() {
        let value = json!({
            "messages": [
                { "id": "a", "thread_id": "t1", "message": { "parts": [
                    { "type": "text", "text": "first  follow-up" } ] } },
                { "id": "b", "thread_id": "t1", "paused": true, "message": { "parts": [
                    { "type": "image", "media_type": "image/png", "data": "x" } ] } },
                { "id": "c", "thread_id": "other", "message": { "parts": [] } },
            ],
            "blocked": [{ "message_id": "a", "reason": "model cannot see images" }],
            "holds": [{ "thread_id": "t1", "turn_id": "turn9", "reason": "stopped" }],
        });
        let (rows, hold) = parse_queue(&value, "t1");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].blocked_reason.as_deref(),
            Some("model cannot see images")
        );
        assert!(rows[1].paused);
        assert_eq!(hold.as_ref().map(|h| h.turn_id.as_str()), Some("turn9"));
        assert_eq!(queue_hold_label("stopped"), "Paused \u{b7} turn stopped");
        assert_eq!(
            queued_preview(&rows[0].message),
            ("first follow-up".to_owned(), 0, false)
        );
        assert_eq!(
            queued_preview(&rows[1].message),
            ("Image".to_owned(), 1, true)
        );
        assert_eq!(
            queued_text(&rows[0].message).as_deref(),
            Some("first  follow-up")
        );
        assert_eq!(queued_text(&rows[1].message), None);
        assert_eq!(queued_summary(3, 0, None), "3 queued");
        assert_eq!(queued_summary(3, 1, None), "3 queued \u{b7} 1 paused");
        assert_eq!(queued_summary(3, 3, None), "3 queued \u{b7} paused");
        assert_eq!(
            queued_summary(2, 0, hold.as_ref()),
            "2 queued \u{b7} paused"
        );
        assert!(can_steer("claude-code"));
        assert!(!can_steer("opencode"));
        assert!(!can_steer("grok-build"));
        // Wire shapes (v1 store.ts).
        let (method, params) = Call::QueueMove {
            thread_id: "t1".into(),
            id: "b".into(),
            anchor_id: "a".into(),
        }
        .rpc();
        assert_eq!(method, "queue.move");
        assert_eq!(params["anchor_id"], "a");
        let (method, _) = Call::QueueSteer {
            thread_id: "t1".into(),
            id: "a".into(),
            message: "{}".into(),
        }
        .rpc();
        assert_eq!(method, "queue.remove", "steer leaves queue first");
    }

    #[test]
    fn rail_windows_split_5h_weekly_and_ring_arcs() {
        let now = 1_800_000_000;
        let win = |name: &str, used: f64, minutes: Option<i64>| LimitWindow {
            name: name.into(),
            used_percent: used,
            window_minutes: minutes,
            resets_at: None,
            resets_text: None,
        };
        let entry = ProviderLimits {
            provider: "claude-code".into(),
            limits: vec![
                win("five_hour", 30.0, Some(300)),
                win("Opus this week", 80.0, None),
                win("seven_day", 55.0, Some(10_080)),
                win("monthly", 99.0, Some(43_200)),
            ],
            updated_at: Some("2026-12-23T00:00:00Z".into()),
            plan: None,
            stale: None,
            source: None,
            retry_at: None,
            instance: None,
            account_key: None,
            machine_name: None,
            pooled_from: Vec::new(),
            reset_credits: None,
        };
        let windows = rail_windows(&entry, now);
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].label, "5h");
        assert_eq!(windows[0].used, Some(30.0));
        // Weekly takes the tightest weekly reading (Opus).
        assert_eq!(windows[1].label, "Weekly");
        assert_eq!(windows[1].used, Some(80.0));
        // Other quotas alone keep one full ring.
        let other = ProviderLimits {
            limits: vec![win("monthly", 40.0, Some(43_200))],
            ..entry
        };
        let windows = rail_windows(&other, now);
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].half, None);
        assert_eq!(windows[0].used, Some(40.0));
        // Bare primary without a length is not a 5h window.
        assert_eq!(window_label(&win("primary", 1.0, None)), "primary");
        assert_eq!(window_label(&win("primary", 1.0, Some(300))), "5h");
        // Arc geometry: 5h track is the shorter top arc,
        // weekly the longer bottom one; full weekly fill
        // past 180 degrees uses the large-arc flag.
        let top = ring_arc_path(Some(RailHalf::Top), 1.0);
        let bottom = ring_arc_path(Some(RailHalf::Bottom), 1.0);
        assert!(top.starts_with("M 2.863 7.356"), "{top}");
        assert!(bottom.contains(" 0 1 1 "), "{bottom}");
        assert!(ring_arc_path(None, 1.0).matches('A').count() == 2);
        assert_eq!(
            limit_screen_reader_text(38.4),
            "38 percent used, 62 percent left"
        );
    }

    #[test]
    fn limits_parse_groups_labels_pace_stale() {
        let limits = parse_limits(&json!({
            "providers": [{ "provider": "codex", "plan": "Pro",
                "limits": [{ "name": "primary", "used_percent": 38.0,
                             "window_minutes": 300, "resets_at": 1_800_000_000 }] }],
            "accounts": [{ "provider": "claude-code", "instance": "work",
                "account_key": "claude-code:a@example.com",
                "pooled_from": ["m1", "m2"], "reset_credits": { "available": 1 },
                "updated_at": "2026-12-23T00:00:00Z", "stale": "signed_out",
                "limits": [
                    { "name": "five_hour", "used_percent": 80.0,
                      "window_minutes": 300, "resets_at": 1_800_000_000 },
                    { "name": "seven_day_opus", "used_percent": 10.0,
                      "window_minutes": 10080, "resets_at": 1_800_100_000 },
                    { "name": "Cursor meters", "used_percent": 150.0,
                      "window_minutes": null, "resets_at": null,
                      "resets_text": "Jan 1" }] }],
            "account_summaries": [{ "key": "claude-code:a@example.com",
                "provider": { "kind": "claude-code", "instance": "work" },
                "name": "Work", "is_default": true,
                "identity": { "plan": "Max" } }],
            "machines": [{ "name": "desk", "stale": false },
                         { "name": "lap", "stale": true,
                           "updated_at": "2026-12-22T00:00:00Z" }],
            "quota_sources": [{ "id": "q1", "name": "Mine",
                "provider": "codex", "ok": false, "error": "boom" }],
            "refreshing": ["codex"],
        }))
        .expect("parses");
        assert_eq!(parse_limits(&json!({})), None);
        let groups = limits.groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, "codex", "provider order first-seen");
        assert_eq!(groups[1].1.len(), 1, "pooled account card");
        assert_eq!(limit_card_title(groups[1].1[0]), "Work");
        assert_eq!(limits.newest_updated(), Some("2026-12-23T00:00:00Z"));
        let windows = &groups[1].1[0].entry.limits;
        assert_eq!(limit_label(&windows[0]), "5h");
        assert_eq!(limit_label(&windows[1]), "Opus");
        assert_eq!(
            limit_label(&windows[2]),
            "Cursor meters",
            "custom untouched"
        );
        assert_eq!(limit_label(&groups[0].1[0].entry.limits[0]), "5h");
        let now = 1_800_000_000 - 150 * 60; // half the 5h window gone
        assert_eq!(limit_usage_label(&windows[0], now), "80% used · 20% left");
        assert_eq!(limit_fill_percent(80.0, LimitFill::Remaining), 20.0);
        assert_eq!(limit_fill_percent(80.0, LimitFill::Used), 80.0);
        assert_eq!(limit_tone(80.0), "warning");
        let (even_left, pace, short) = limit_pace(&windows[0], now).expect("pace");
        assert!((even_left - 50.0).abs() < 0.01);
        assert!(short && pace.starts_with("Runs out in"), "{pace}");
        assert_eq!(
            limit_reset_label(&windows[0], now).as_deref(),
            Some("Resets in 2h 30m")
        );
        assert_eq!(
            limit_reset_label(&windows[2], now).as_deref(),
            Some("Resets Jan 1")
        );
        // Reset since reading: number unknown, named.
        assert_eq!(
            limit_usage_label(&windows[0], 1_800_000_001),
            "Not read since reset"
        );
        let caption = stale_caption(groups[1].1[0].entry, now).expect("stale");
        assert!(caption.contains("Sign in to Claude Code"), "{caption}");
        assert_eq!(
            parse_iso_unix("2026-12-23T09:00:00+09:00"),
            parse_iso_unix("2026-12-23T00:00:00Z")
        );
        assert_eq!(
            updated_ago(Some("2026-12-23T00:00:00Z"), 1_797_984_000 + 4 * 60).as_deref(),
            Some("4 min ago")
        );
        let (method, params) = Call::Limits { refresh: true }.rpc();
        assert_eq!(method, "usage.limits");
        assert_eq!(
            params,
            json!({ "cached": true, "all_accounts": true,
                    "pooled": true, "refresh": true })
        );
        let (_, params) = Call::Limits { refresh: false }.rpc();
        assert!(params.get("refresh").is_none(), "cached entry read");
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

    #[test]
    fn redeem_dialog_rpc_and_settle() {
        let (method, params) = Call::RedeemReset {
            provider: "codex".into(),
            instance: "default".into(),
            window: "primary".into(),
        }
        .rpc();
        assert_eq!(method, "usage.reset_credit.redeem");
        assert_eq!(
            params,
            json!({ "provider": { "kind": "codex", "instance": "default" },
                    "window": "primary", "confirm": true })
        );
        // Unnamed windows redeem by their painted label (v1).
        let entry = parse_provider_limits(&json!({
            "provider": "codex",
            "limits": [{ "used_percent": 90.0, "window_minutes": 300 },
                       { "name": "weekly", "used_percent": 10.0,
                         "window_minutes": 10080 }],
            "reset_credits": { "available": 2, "redeemable": true },
        }))
        .expect("entry");
        assert_eq!(
            UsageDialog::redeem_windows(&entry),
            [
                ("5h".to_owned(), "5h".to_owned()),
                ("weekly".to_owned(), "Weekly".to_owned())
            ]
        );
        let mut f = Features {
            usage_dialog: Some(UsageDialog::Redeem {
                entry,
                account_name: "Work".into(),
                window: "primary".into(),
                busy: true,
                answer: None,
                failed: false,
            }),
            ..Features::default()
        };
        let call = Call::RedeemReset {
            provider: "codex".into(),
            instance: "default".into(),
            window: "primary".into(),
        };
        // Failure: verbatim line, retry stays offered, no
        // limits re-read queued.
        f.apply(
            &call,
            Err("no credits left".into()),
            &NotifyPrefs::default(),
        );
        assert!(f.outbox.is_empty());
        assert!(matches!(
            &f.usage_dialog,
            Some(UsageDialog::Redeem { busy: false, failed: true, answer: Some(a), .. })
                if a == "no credits left"
        ));
        // Success: answer verbatim + limits re-read (v1
        // onDone = refreshAll).
        f.apply(
            &call,
            Ok(json!({ "message": "Reset applied." })),
            &NotifyPrefs::default(),
        );
        assert!(matches!(
            &f.usage_dialog,
            Some(UsageDialog::Redeem { busy: false, failed: false, answer: Some(a), .. })
                if a == "Reset applied."
        ));
        assert_eq!(f.outbox, [Call::Limits { refresh: true }]);
    }
}

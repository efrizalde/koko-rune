//! Pal detail pane (v1 `9f61367` `pals/PalDetailPane.tsx`
//! and `pals/palDetailHelpers.ts`): the dock content for a
//! Pal thread (v1 `dock/Dock.tsx`: a Pal thread's dock is
//! this pane, never the thread dock). Editorial header
//! (rounded-square portrait, status, model strip),
//! Work/Safety/Mind/Device tabs: delegated child threads
//! (`threads.list {parent_thread_id}`, v1
//! `useChildThreads`) + routines matched to the Pal's
//! threads, the approvals ledger from the open
//! transcript's pending + historical approval entries,
//! voice/soul/memory/chat-apps/teammates, and live
//! computer use over the settings document +
//! `computer.status`.
//!
//! Before this lane the details toggle opened the
//! ordinary coding dock (Changes/Explorer/…) inside a
//! Pal chat and none of the four tabs existed.

use rune::{Color, El, Icon, LiveRegion, ScrollSpec, col, el, icon, row};
use serde_json::Value;

use crate::pals_rpc::{PalChannel, PalChannelStatus, PalLifecycleAction, PalStatus};
use crate::pals_settings::Page;
use crate::pals_ui::{Mark, Pal};
use crate::pin_spoken::{PinIdentity, PinSpoken};
use crate::settings::On;
use crate::{State, Tokens, font, glyph, label};

static GEAR: Icon = glyph(
    "pal-detail-gear",
    r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.7"/>"#,
);
static CLOSE: Icon = glyph(
    "pal-detail-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static PENCIL: Icon = glyph(
    "pal-detail-pencil",
    r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4.2 1.2L5 16Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m14.5 6.5 3 3" fill="none" stroke="currentColor" stroke-width="1.9"/>"#,
);
static CHEV_R: Icon = glyph(
    "pal-detail-chev-r",
    r#"<path d="m9 5 7 7-7 7" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CHEV_D: Icon = glyph(
    "pal-detail-chev-d",
    r#"<path d="m5 9 7 7 7-7" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static SHIELD: Icon = glyph(
    "pal-detail-shield",
    r#"<path d="M12 3l7 2.5V11c0 4.6-3 8.1-7 10-4-1.9-7-5.4-7-10V5.5Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m9 11.5 2.2 2.2L15.5 9.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static COMPUTER: Icon = glyph(
    "pal-detail-computer",
    r#"<rect x="3" y="4" width="18" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M9 20h6M12 16v4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static BROWSER: Icon = glyph(
    "pal-detail-browser",
    r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M3 9h18" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="6.2" cy="6.5" r="0.9" fill="currentColor"/><circle cx="9.4" cy="6.5" r="0.9" fill="currentColor"/>"#,
);
static ALERT: Icon = glyph(
    "pal-detail-alert",
    r#"<path d="M12 4 2.8 20h18.4Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M12 10v4.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17.2" r="1" fill="currentColor"/>"#,
);
static MONITORING: Icon = glyph(
    "pal-detail-monitoring",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M12 7.5V12l3 2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FAILED: Icon = glyph(
    "pal-detail-failed",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="m9 9 6 6M15 9l-6 6" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static CHECK_CIRCLE: Icon = glyph(
    "pal-detail-check",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="m8.5 12.5 2.5 2.5 4.5-5.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

static PIN_FILLED: Icon = glyph(
    "pal-detail-pin-filled",
    r#"<path d="M12 17v5M9 3h6l1 7 3 3H5l3-3 1-7Z" fill="currentColor" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/>"#,
);

/// v1 `PalDetailTab`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Work,
    Safety,
    Mind,
    Device,
}

impl Tab {
    fn id(self) -> &'static str {
        match self {
            Self::Work => "activity",
            Self::Safety => "approvals",
            Self::Mind => "identity",
            Self::Device => "computer",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Work => "Work",
            Self::Safety => "Safety",
            Self::Mind => "Mind",
            Self::Device => "Device",
        }
    }
}

/// What a pane press asks the shell owner to do (thread/
/// schedule/settings navigation lives in `main`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    OpenThread(String),
    OpenSchedule(String),
    AllSchedules,
    ComputerSettings,
    BrowserSettings,
    Settings {
        pal_id: String,
        page: Page,
    },
    /// Jump to a pinned message (v1 `requestPinJump`):
    /// the pin's whole identity, landed by message id.
    JumpPin {
        thread_id: String,
        target: crate::transcript::MessageJump,
    },
    /// Unpin one message (v1 `useUnpin`).
    UnpinPin {
        thread_id: String,
        message_id: String,
    },
}

/// One pinned message (v1 `MessagePin`): preview captured
/// at pin time; `reverted` marks a pin whose turn was
/// rewound away (kept, never dropped).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessagePin {
    pub message_id: String,
    pub turn_id: String,
    pub seq: i64,
    /// `user` or `assistant`.
    pub role: String,
    pub preview: String,
    pub pinned_at: String,
    pub reverted: bool,
}

/// Parse one wire pin; a row without a message id drops.
pub fn parse_pin(row: &Value) -> Option<MessagePin> {
    let text = |key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let message_id = text("message_id");
    if message_id.is_empty() {
        return None;
    }
    Some(MessagePin {
        message_id,
        turn_id: text("turn_id"),
        seq: row.get("seq").and_then(Value::as_i64).unwrap_or(0),
        role: text("role"),
        preview: text("preview"),
        pinned_at: text("pinned_at"),
        reverted: row
            .get("reverted")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// v1 `sortMessagePins`: transcript order, pin time
/// breaks ties.
pub fn sort_pins(pins: &mut [MessagePin]) {
    pins.sort_by(|a, b| {
        a.seq
            .cmp(&b.seq)
            .then_with(|| a.pinned_at.cmp(&b.pinned_at))
    });
}

/// `threads.get` pins fold (absent on older daemons and
/// transcript-only pages = empty).
pub fn parse_pins(result: &Value) -> Vec<MessagePin> {
    let mut pins: Vec<MessagePin> = result
        .get("pins")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(parse_pin).collect())
        .unwrap_or_default();
    sort_pins(&mut pins);
    pins
}

/// v1 `applyMessagePinEvent`: fold one
/// `message_pin_updated` event into the held list.
pub fn apply_pin_event(
    pins: &mut Vec<MessagePin>,
    message_id: &str,
    pinned: On,
    pin: Option<MessagePin>,
) {
    if pinned == On::No {
        pins.retain(|held| held.message_id != message_id);
        return;
    }
    let Some(pin) = pin else { return };
    pins.retain(|held| held.message_id != message_id);
    pins.push(pin);
    sort_pins(pins);
}

/// One delegated/background child thread (v1 `Thread`
/// subset the Work tab paints).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildThread {
    pub id: String,
    pub title: String,
    pub status: String,
    pub provider_kind: String,
    pub created_at: String,
    pub updated_at: String,
    /// A delegation (kept even when also a subagent,
    /// v1 `!!th.delegation || !th.subagent`).
    pub delegation: bool,
    pub subagent: bool,
}

impl ChildThread {
    fn running(&self) -> bool {
        self.status == "running" || self.status == "awaiting-approval"
    }
}

/// `threads.list {parent_thread_id}` answer fold.
pub fn parse_children(result: &Value) -> Vec<ChildThread> {
    let text = |row: &Value, key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    result
        .get("threads")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter(|row| !text(row, "id").is_empty())
                .map(|row| ChildThread {
                    id: text(row, "id"),
                    title: text(row, "title"),
                    status: text(row, "status"),
                    provider_kind: row
                        .get("provider")
                        .and_then(|p| p.get("kind"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    created_at: text(row, "created_at"),
                    updated_at: text(row, "updated_at"),
                    delegation: row.get("delegation").is_some_and(|v| !v.is_null()),
                    subagent: row.get("subagent").is_some_and(|v| !v.is_null()),
                })
                .filter(|th| th.status != "archived" && (th.delegation || !th.subagent))
                .collect()
        })
        .unwrap_or_default()
}

/// v1 `PalApprovalCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Web,
    Command,
    Computer,
    File,
    Schedule,
    General,
}

impl Category {
    fn tag(self) -> &'static str {
        match self {
            Self::Web => "WEB",
            Self::Command => "CMD",
            Self::Computer => "APP",
            Self::File => "FILE",
            Self::Schedule => "SCHED",
            Self::General => "PERM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Pending,
    Allowed,
    Denied,
}

/// v1 `PalApprovalItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: Category,
    pub outcome: String,
    pub tone: Tone,
    pub pending: bool,
    pub at: String,
    pub tool_name: String,
}

/// v1 `classifyApproval`.
fn classify(tool_name: &str, summary: &str) -> (Category, String) {
    let lower = tool_name.to_lowercase();
    let sum_lower = summary.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if has(&["computer", "desktop", "screen", "click"]) {
        return (Category::Computer, "Computer access".into());
    }
    if has(&["web", "fetch", "http", "browser"])
        || sum_lower.contains("https://")
        || sum_lower.contains("http://")
    {
        return (Category::Web, "Web access".into());
    }
    if has(&["schedule"]) {
        return (Category::Schedule, "Schedule proposal".into());
    }
    if has(&["bash", "shell", "command", "terminal", "exec"]) {
        return (Category::Command, "Run command".into());
    }
    if has(&["edit", "write", "patch", "file", "delete"]) {
        return (Category::File, "File changes".into());
    }
    // v1: strip `mcp__<server>__` / `koko_`, spaces for
    // separators, sentence-case head.
    let mut clean = tool_name;
    if let Some(rest) = clean.strip_prefix("mcp__")
        && let Some(at) = rest.find("__")
    {
        clean = &rest[at + 2..];
    }
    let clean = clean.strip_prefix("koko_").unwrap_or(clean);
    let clean = clean.replace(['_', '-'], " ");
    let clean = clean.trim();
    let titled = if clean.is_empty() {
        "Permission request".to_owned()
    } else {
        let mut chars = clean.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => clean.to_owned(),
        }
    };
    (Category::General, titled)
}

/// v1 `approvalDescription`.
fn approval_description(req: &Value) -> String {
    let summary = req
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim();
    if !summary.is_empty() {
        return summary.to_owned();
    }
    if let Some(input) = req.get("input").filter(|v| v.is_object()) {
        for key in [
            "reason",
            "command",
            "url",
            "app",
            "description",
            "path",
            "prompt",
        ] {
            if let Some(value) = input
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
            {
                return value.to_owned();
            }
        }
    }
    req.get("tool_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn approval_item(req: &Value, outcome: &str, tone: Tone, pending: On, at: &str) -> ApprovalItem {
    let tool_name = req
        .get("tool_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let summary = req
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let (category, title) = classify(&tool_name, summary);
    ApprovalItem {
        id: req
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        title,
        description: approval_description(req),
        category,
        outcome: outcome.to_owned(),
        tone,
        pending: pending == On::Yes,
        at: at.to_owned(),
        tool_name,
    }
}

/// v1 `extractPalApprovals`: pending first, then
/// historical approval transcript entries, deduplicated
/// by id, newest first inside each half. `entries` are
/// the raw `threads.get` transcript rows (role
/// `approval` carries `approval`/`decision`/`auto`).
pub fn approvals_from(pending: &[Value], entries: &[Value]) -> Vec<ApprovalItem> {
    let mut items: Vec<ApprovalItem> = Vec::new();
    for req in pending {
        let at = req
            .get("created_at")
            .and_then(Value::as_str)
            .unwrap_or_default();
        items.push(approval_item(
            req,
            "Waiting for approval",
            Tone::Pending,
            On::Yes,
            at,
        ));
    }
    for entry in entries {
        if entry.get("role").and_then(Value::as_str) != Some("approval") {
            continue;
        }
        let Some(req) = entry.get("approval") else {
            continue;
        };
        let id = req.get("id").and_then(Value::as_str).unwrap_or_default();
        if id.is_empty() || items.iter().any(|item| item.id == id) {
            continue;
        }
        let decision = entry
            .get("decision")
            .filter(|d| !d.is_null())
            .and_then(|d| d.get("decision"))
            .and_then(Value::as_str);
        let auto = entry.get("auto").and_then(Value::as_bool).unwrap_or(false);
        let (outcome, tone) = match (decision, auto) {
            (None, _) => ("Waiting for approval", Tone::Pending),
            (Some(_), true) => ("Auto-approved", Tone::Allowed),
            (Some("allow_once"), _) => ("Allowed once", Tone::Allowed),
            (Some("allow_always"), _) => ("Always allowed", Tone::Allowed),
            (Some("submit"), _) => ("Approved", Tone::Allowed),
            (Some("deny"), _) => ("Denied", Tone::Denied),
            (Some(_), _) => ("Waiting for approval", Tone::Pending),
        };
        let created = req
            .get("created_at")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let at = if created.is_empty() {
            entry.get("at").and_then(Value::as_str).unwrap_or_default()
        } else {
            created
        };
        items.push(approval_item(
            req,
            outcome,
            tone,
            decision.is_none().into(),
            at,
        ));
    }
    items.sort_by(|a, b| b.pending.cmp(&a.pending).then_with(|| b.at.cmp(&a.at)));
    items
}

// ---- time (v1 palDetailHelpers formatters, local) ----

/// RFC3339 stamp to unix seconds; `None` unparseable.
/// Offsets are honoured (daemon writes UTC `Z`).
pub fn parse_iso_unix(iso: &str) -> Option<i64> {
    let num = |range: std::ops::Range<usize>| iso.get(range)?.parse::<i64>().ok();
    let (year, month, day, hour, minute) = (
        num(0..4)?,
        num(5..7)?,
        num(8..10)?,
        num(11..13)?,
        num(14..16)?,
    );
    let second = num(17..19).unwrap_or(0);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    // Days from civil (Howard Hinnant).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let mut secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    // Trailing offset `+HH:MM` / `-HH:MM` after the time.
    if let Some(tail) = iso.get(19..) {
        let tail = tail.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
        if let Some(sign) = tail.chars().next().filter(|c| *c == '+' || *c == '-') {
            let parts: Vec<&str> = tail[1..].split(':').collect();
            if parts.len() == 2
                && let (Ok(oh), Ok(om)) = (parts[0].parse::<i64>(), parts[1].parse::<i64>())
            {
                let offset = oh * 3600 + om * 60;
                secs += if sign == '+' { -offset } else { offset };
            }
        }
    }
    Some(secs)
}

struct Local {
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
}

fn local_of(unix: i64) -> Local {
    let at = rune::LocalTime::at(unix.saturating_mul(1000));
    Local {
        year: i64::from(at.year),
        month: i64::from(at.month),
        day: i64::from(at.day),
        hour: i64::from(at.hour),
        minute: i64::from(at.minute),
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn short_date(local: &Local) -> String {
    let month = MONTHS[usize::try_from(local.month - 1).unwrap_or(0).min(11)];
    format!("{month} {}", local.day)
}

fn same_day(a: &Local, b: &Local) -> bool {
    a.year == b.year && a.month == b.month && a.day == b.day
}

/// v1 `formatActivityTime`: `17:17` today, else `Dec 19`.
pub fn format_activity_time(iso: &str, now_unix: i64) -> String {
    let Some(at) = parse_iso_unix(iso) else {
        return String::new();
    };
    let (local, now) = (local_of(at), local_of(now_unix));
    if same_day(&local, &now) {
        format!("{:02}:{:02}", local.hour, local.minute)
    } else {
        short_date(&local)
    }
}

/// v1 `formatRelativeAgo`.
pub fn format_relative_ago(iso: &str, now_unix: i64) -> String {
    let Some(at) = parse_iso_unix(iso) else {
        return String::new();
    };
    let diff = (now_unix - at).max(0);
    if diff < 60 {
        return "Just now".into();
    }
    if diff < 3600 {
        return format!("{}m ago", diff / 60);
    }
    if diff < 86_400 {
        return format!("{}h ago", diff / 3600);
    }
    if diff < 14 * 86_400 {
        return format!("{}d ago", diff / 86_400);
    }
    short_date(&local_of(at))
}

/// v1 `formatStudioDate`: `12.20.26`.
pub fn format_studio_date(iso: &str) -> String {
    let Some(at) = parse_iso_unix(iso) else {
        return "\u{2014}".into();
    };
    let local = local_of(at);
    format!(
        "{:02}.{:02}.{:02}",
        local.month,
        local.day,
        local.year.rem_euclid(100)
    )
}

/// v1 `whenLabel` (schedules/format.ts).
pub fn when_label(iso: &str, now_unix: i64) -> String {
    let Some(at) = parse_iso_unix(iso) else {
        return String::new();
    };
    let (local, now) = (local_of(at), local_of(now_unix));
    let (hour12, suffix) = match local.hour {
        0 => (12, "AM"),
        1..=11 => (local.hour, "AM"),
        12 => (12, "PM"),
        h => (h - 12, "PM"),
    };
    let time = format!("{hour12}:{:02} {suffix}", local.minute);
    if same_day(&local, &now) {
        return format!("Today {time}");
    }
    if same_day(&local, &local_of(now_unix + 86_400)) {
        return format!("Tomorrow {time}");
    }
    #[expect(clippy::cast_precision_loss, reason = "day count is tiny")]
    let days = (at - now_unix) as f64 / 86_400.0;
    if days > 0.0 && days < 6.0 {
        // Weekday from the local civil date (days-from-
        // civil; 1970-01-01 was a Thursday).
        let y = if local.month <= 2 {
            local.year - 1
        } else {
            local.year
        };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (local.month + 9) % 12;
        let doy = (153 * mp + 2) / 5 + local.day - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let civil = era * 146_097 + doe - 719_468;
        let weekday = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
            [usize::try_from((civil + 4).rem_euclid(7)).unwrap_or(0)];
        return format!("{weekday} {time}");
    }
    format!("{} {time}", short_date(&local))
}

/// One Work activity bucket (v1 `ActivityBucket`).
pub struct Bucket<'a> {
    pub id: &'static str,
    pub label: &'static str,
    pub items: Vec<&'a ChildThread>,
}

/// v1 `groupActivityThreads`.
pub fn group_activity<'a>(threads: &'a [ChildThread], now_unix: i64) -> Vec<Bucket<'a>> {
    let rank = |status: &str| match status {
        "awaiting-approval" => 0,
        "running" => 1,
        "failed" => 2,
        _ => 3,
    };
    let mut sorted: Vec<&ChildThread> = threads.iter().collect();
    sorted.sort_by(|a, b| {
        rank(&a.status).cmp(&rank(&b.status)).then_with(|| {
            let stamp = |th: &ChildThread| {
                if th.updated_at.is_empty() {
                    th.created_at.clone()
                } else {
                    th.updated_at.clone()
                }
            };
            stamp(b).cmp(&stamp(a))
        })
    });
    let now = local_of(now_unix);
    let yesterday = local_of(now_unix - 86_400);
    let (mut active, mut today, mut yest, mut earlier) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for th in sorted {
        if th.running() {
            active.push(th);
            continue;
        }
        let stamp = if th.updated_at.is_empty() {
            &th.created_at
        } else {
            &th.updated_at
        };
        match parse_iso_unix(stamp).map(local_of) {
            Some(local) if same_day(&local, &now) => today.push(th),
            Some(local) if same_day(&local, &yesterday) => yest.push(th),
            _ => earlier.push(th),
        }
    }
    let mut buckets = Vec::new();
    for (id, label, items) in [
        ("active", "Active now", active),
        ("today", "Today", today),
        ("yesterday", "Yesterday", yest),
        ("earlier", "Earlier", earlier),
    ] {
        if !items.is_empty() {
            buckets.push(Bucket { id, label, items });
        }
    }
    buckets
}

/// v1 `matchPalSchedules` over the held schedule rows
/// (raw JSON carries `thread_id`).
pub fn match_schedules<'a>(
    schedules: &'a [crate::settings::ScheduleRow],
    pal: &Pal,
) -> Vec<&'a crate::settings::ScheduleRow> {
    let mut thread_ids: Vec<&str> = pal.thread_ids.iter().map(String::as_str).collect();
    if let Some(canonical) = &pal.canonical_thread_id
        && !thread_ids.contains(&canonical.as_str())
    {
        thread_ids.push(canonical);
    }
    if thread_ids.is_empty() {
        return Vec::new();
    }
    schedules
        .iter()
        .filter(|row| {
            serde_json::from_str::<Value>(&row.raw)
                .ok()
                .and_then(|raw| {
                    raw.get("thread_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .is_some_and(|thread_id| thread_ids.contains(&thread_id.as_str()))
        })
        .collect()
}

/// v1 channels `statusChip`.
pub fn channel_chip(channel: &PalChannel) -> (&'static str, Tone) {
    if !channel.enabled {
        return ("Off", Tone::Denied);
    }
    match channel.status {
        PalChannelStatus::Connected => ("Connected", Tone::Allowed),
        PalChannelStatus::Connecting => ("Connecting", Tone::Pending),
        PalChannelStatus::Error => ("Problem", Tone::Denied),
        _ => ("Stopped", Tone::Pending),
    }
}

/// A pin/mention jump waiting for its transcript (v1
/// `requestPinJump` + `usePinJumpLanding`): land when
/// the message is loaded; when it is not, prove
/// absence before calling the source gone. v1 pages
/// older history to the start, then toasts `Source
/// gone…`; this app loads whole history in one
/// `threads.get`, so the proof is one fresh snapshot
/// fetched after the jump was asked for — a snapshot
/// already on screen may predate the message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinJump {
    /// Thread the message lives in.
    pub thread_id: String,
    /// The message identity (v1 `JumpTarget`).
    pub target: crate::transcript::MessageJump,
    /// Composer takes the keyboard on arrival (v1
    /// `jumpToMention`'s `focusThreadComposer`; a pin
    /// press does not). Consumed by the first tick on
    /// the thread, landed or not, as v1 focuses in a
    /// microtask before the landing settles.
    pub focus_composer: ComposerFocus,
    /// The post-jump refetch has been queued; cleared
    /// `snapshot_seen` when it was, so a snapshot seen
    /// after it is the fresh proof.
    refetch_queued: bool,
    /// A transcript snapshot for the thread landed
    /// since the refetch was queued.
    snapshot_seen: bool,
}

/// Whether a jump hands the keyboard to the composer
/// on arrival (v1 `focusThreadComposer`, mention jumps
/// only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComposerFocus {
    /// Take the keyboard (mention jump, first tick).
    Take,
    /// Leave focus where it is (pin press; consumed).
    Leave,
}

/// Whether a daemon can still answer a jump's fresh
/// snapshot refetch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpDaemon {
    /// Connected; absence needs the fresh proof.
    Reachable,
    /// Seeded/offline; the loaded transcript is the
    /// whole of it, so absence needs no proof.
    Offline,
}

/// What one tick does with a [`PinJump`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinJumpStep {
    /// Another thread is open; drop the jump.
    Drop,
    /// The message is loaded; reveal its row.
    Land,
    /// Absence is proven; say the source is gone.
    Gone,
    /// Still proving absence; queue the fresh snapshot
    /// when `refetch`, then keep polling.
    Wait { refetch: bool },
}

impl PinJump {
    /// A jump just asked for (v1 `requestPinJump`).
    #[must_use]
    pub fn new(
        thread_id: String,
        target: crate::transcript::MessageJump,
        focus_composer: ComposerFocus,
    ) -> Self {
        Self {
            thread_id,
            target,
            focus_composer,
            refetch_queued: false,
            snapshot_seen: false,
        }
    }

    /// One tick's verdict over the loaded transcript:
    /// land when the message is in it, prove absence
    /// against a fresh snapshot while a daemon can
    /// answer one, else call the source gone.
    #[must_use]
    pub fn step(
        &self,
        open_thread: &str,
        turns: &[crate::transcript::Turn],
        daemon: JumpDaemon,
    ) -> PinJumpStep {
        if self.thread_id != open_thread {
            PinJumpStep::Drop
        } else if crate::transcript::message_jump_key(turns, &self.target).is_some() {
            PinJumpStep::Land
        } else if daemon == JumpDaemon::Offline || (self.refetch_queued && self.snapshot_seen) {
            PinJumpStep::Gone
        } else {
            PinJumpStep::Wait {
                refetch: !self.refetch_queued,
            }
        }
    }

    /// The fresh snapshot was queued: only a snapshot
    /// landing after this counts as the proof.
    pub fn queue_refetch(&mut self) {
        self.refetch_queued = true;
        self.snapshot_seen = false;
    }

    /// A transcript snapshot for `thread_id` landed.
    pub fn note_snapshot(&mut self, thread_id: &str) {
        if self.thread_id == thread_id {
            self.snapshot_seen = true;
        }
    }
}

/// Pane state (v1 component state, keyed by Pal: a
/// different Pal remounts — tab/collapses reset).
#[derive(Default)]
pub struct Detail {
    pub tab: Tab,
    pal_id: String,
    memory_open: bool,
    routines_collapsed: bool,
    collapsed: Vec<&'static str>,
    expanded: Vec<String>,
    /// Delegated children of the canonical thread.
    pub children: Vec<ChildThread>,
    children_for: String,
    children_at: f64,
    children_loading: bool,
    /// `threads.list {parent_thread_id}` queued for poll.
    pub children_outbox: Vec<String>,
    /// Chat-app connections (every Pal; filtered here).
    pub channels: Vec<PalChannel>,
    channels_loaded: bool,
    channels_loading: bool,
    /// Approvals ledger for the open thread.
    pub approvals: Vec<ApprovalItem>,
    approvals_thread: String,
    /// Pinned messages of the open thread (v1
    /// `useThreadPins`, Work tab `PinnedSection`).
    pub pins: Vec<MessagePin>,
    pins_thread: String,
    pins_collapsed: bool,
    pins_all: bool,
    /// Message ids with an unpin in flight (v1 `busy`:
    /// clears only when the call fails; the daemon
    /// event removes the row on success).
    pub unpin_busy: Vec<String>,
    /// Message pin spoken store (v1
    /// `messagePinSpoken.ts`): busy/result lines for
    /// the unpin press, claimed by this list's
    /// announcer (`pin_spoken` module).
    pub pin_spoken: PinSpoken,
    /// Unpin presses in flight: message, thread, and
    /// the spoken attempt settling them.
    unpin_attempts: Vec<(String, String, u64)>,
    /// Announcers retained past their row (v1
    /// `PinnedMessages` retained, last 8): unpinning
    /// the last message replaces the list with the
    /// empty line, and the result still has to speak.
    pin_retained: Vec<String>,
    /// A pin/mention jump waiting for its transcript
    /// (v1 `requestPinJump`).
    pub pin_jump: Option<PinJump>,
    computer_asked_for: Option<bool>,
    pub action: Option<Action>,
}

impl Detail {
    /// Poll ensure while the pane is up for `pal`:
    /// children re-read when stale (v1 5s), channels
    /// read once, memory lists on the Mind tab,
    /// `computer.status` on mount + enabled flips.
    /// Returns true when a read was queued.
    pub fn ensure(
        &mut self,
        pals_ui: &mut crate::pals_ui::PalsUi,
        settings: &mut crate::settings::Settings,
        pal: &Pal,
        now: f64,
    ) -> bool {
        let mut queued = false;
        if self.pal_id != pal.id {
            *self = Self {
                pal_id: pal.id.clone(),
                channels: std::mem::take(&mut self.channels),
                channels_loaded: self.channels_loaded,
                approvals: std::mem::take(&mut self.approvals),
                approvals_thread: std::mem::take(&mut self.approvals_thread),
                pins: std::mem::take(&mut self.pins),
                pins_thread: std::mem::take(&mut self.pins_thread),
                unpin_busy: std::mem::take(&mut self.unpin_busy),
                pin_spoken: std::mem::take(&mut self.pin_spoken),
                unpin_attempts: std::mem::take(&mut self.unpin_attempts),
                pin_retained: std::mem::take(&mut self.pin_retained),
                // A jump asked for just before the pane
                // remounts still lands (v1's jump store
                // lives outside the pane).
                pin_jump: std::mem::take(&mut self.pin_jump),
                ..Self::default()
            };
        }
        if let Some(parent) = &pal.canonical_thread_id
            && !self.children_loading
            && (self.children_for != *parent || now - self.children_at > 5.0)
        {
            self.children_loading = true;
            self.children_at = now;
            self.children_outbox.push(parent.clone());
            queued = true;
        }
        if !self.channels_loaded && !self.channels_loading {
            self.channels_loading = true;
            pals_ui.queue(crate::pals_rpc::PalAction::ChannelsList { pal_id: None });
            queued = true;
        }
        if self.tab == Tab::Mind {
            for call in settings.memory.open_pal(&pal.id) {
                settings.queue_call(crate::settings::Call::Memory(call));
                queued = true;
            }
        }
        let enabled = crate::settings::computer_use_doc(settings.doc.as_ref()).enabled;
        if self.computer_asked_for != Some(enabled) {
            self.computer_asked_for = Some(enabled);
            settings.queue_call(crate::settings::Call::ComputerStatus);
            queued = true;
        }
        queued
    }

    /// Children answer settle (stale parents drop).
    pub fn apply_children(&mut self, parent_id: &str, result: Result<Vec<ChildThread>, String>) {
        self.children_loading = false;
        if let Ok(children) = result {
            self.children_for = parent_id.to_owned();
            self.children = children;
        }
    }

    /// Channels list settle; a refusal keeps the last
    /// rows and does not re-ask until the pane remounts
    /// (v1 feed keeps the last list on failure).
    pub fn apply_channels(&mut self, result: Result<Vec<PalChannel>, String>) {
        self.channels_loading = false;
        self.channels_loaded = true;
        if let Ok(channels) = result {
            self.channels = channels;
        }
    }

    /// `pals.channels.changed`: re-read (v1 feed).
    pub fn channels_changed(&mut self, pals_ui: &mut crate::pals_ui::PalsUi) {
        if self.channels_loaded && !self.channels_loading {
            self.channels_loading = true;
            pals_ui.queue(crate::pals_rpc::PalAction::ChannelsList { pal_id: None });
        }
    }

    /// Transcript approvals fold for the open thread.
    pub fn apply_approvals(&mut self, thread_id: &str, approvals: Vec<ApprovalItem>) {
        self.approvals_thread = thread_id.to_owned();
        self.approvals = approvals;
    }

    /// `threads.get` pins fold for the open thread.
    pub fn apply_pins(&mut self, thread_id: &str, pins: Vec<MessagePin>) {
        self.pins_thread = thread_id.to_owned();
        self.pins = pins;
        // Rows the daemon no longer lists are settled.
        let held: Vec<&str> = self
            .pins
            .iter()
            .map(|pin| pin.message_id.as_str())
            .collect();
        self.unpin_busy.retain(|id| held.contains(&id.as_str()));
    }

    /// One `message_pin_updated` event fold; events for
    /// another thread drop (the next `threads.get`
    /// re-seeds when it opens).
    pub fn apply_pin_event(
        &mut self,
        thread_id: &str,
        message_id: &str,
        pinned: On,
        pin: Option<MessagePin>,
    ) {
        if self.pins_thread != thread_id {
            return;
        }
        apply_pin_event(&mut self.pins, message_id, pinned, pin);
        if pinned == On::No {
            self.unpin_busy.retain(|id| id != message_id);
        }
    }

    fn pins_for(&self, thread_id: &str) -> &[MessagePin] {
        if self.pins_thread == thread_id {
            &self.pins
        } else {
            &[]
        }
    }

    /// An unpin press (v1 `useUnpin` + the spoken
    /// busy claim): `false` when the same change is
    /// already in flight, so a second press sends
    /// nothing again. The busy line is claimed and
    /// delivered by this list's announcer; the row is
    /// retained so the result speaks even when it
    /// leaves the list.
    pub fn begin_unpin(&mut self, thread_id: &str, message_id: &str) -> bool {
        if self.unpin_busy.iter().any(|id| id == message_id) {
            return false;
        }
        let identity = PinIdentity::new("local", thread_id, message_id);
        let Some(attempt) = self.pin_spoken.offer_busy(&identity, On::No) else {
            return false;
        };
        self.pin_spoken.claim(&identity, PIN_ANNOUNCER);
        self.pin_spoken.deliver(&identity, attempt, PIN_ANNOUNCER);
        self.unpin_busy.push(message_id.to_owned());
        self.unpin_attempts
            .push((message_id.to_owned(), thread_id.to_owned(), attempt));
        self.pin_retained.retain(|id| id != message_id);
        self.pin_retained.push(message_id.to_owned());
        if self.pin_retained.len() > 8 {
            self.pin_retained.remove(0);
        }
        true
    }

    /// An unpin settled: success removes the row (the
    /// daemon event would too) and offers the spoken
    /// result; failure clears busy so the press can
    /// retry and forgets the busy line — its toast
    /// speaks instead (v1 `useUnpin`).
    pub fn unpin_settled(&mut self, message_id: &str, ok: On) {
        self.unpin_busy.retain(|id| id != message_id);
        if let Some(at) = self
            .unpin_attempts
            .iter()
            .position(|(id, _, _)| id == message_id)
        {
            let (_, thread_id, attempt) = self.unpin_attempts.remove(at);
            let identity = PinIdentity::new("local", &thread_id, message_id);
            if ok == On::Yes {
                if self.pin_spoken.offer_result(&identity, attempt) {
                    self.pin_spoken.claim(&identity, PIN_ANNOUNCER);
                    self.pin_spoken.deliver(&identity, attempt, PIN_ANNOUNCER);
                }
            } else {
                self.pin_spoken.forget_busy(&identity, attempt);
            }
        }
        if ok == On::Yes {
            self.pins.retain(|pin| pin.message_id != message_id);
        }
    }

    fn approvals_for(&self, thread_id: &str) -> &[ApprovalItem] {
        if self.approvals_thread == thread_id {
            &self.approvals
        } else {
            &[]
        }
    }

    /// Seeded detail scenes: Work data over the seeded
    /// chat (children/routines/approvals/channels).
    pub fn seeded(tab: Tab) -> Self {
        let child = |id: &str, title: &str, status: &str, at: &str| ChildThread {
            id: id.into(),
            title: title.into(),
            status: status.into(),
            provider_kind: "claude-code".into(),
            created_at: at.into(),
            updated_at: at.into(),
            delegation: true,
            subagent: false,
        };
        Self {
            tab,
            pal_id: "riri".into(),
            children: vec![
                child(
                    "seed-child-1",
                    "Audit the release checklist",
                    "running",
                    "2026-12-26T07:40:00Z",
                ),
                child(
                    "seed-child-2",
                    "Draft the 0.5.0 announcement",
                    "idle",
                    "2026-12-26T06:15:00Z",
                ),
                child(
                    "seed-child-3",
                    "Compare onboarding copy",
                    "failed",
                    "2026-12-25T15:02:00Z",
                ),
            ],
            children_for: "seed-thread".into(),
            children_at: f64::MAX,
            channels_loaded: true,
            approvals: approvals_from(
                &[serde_json::json!({
                    "id": "seed-approval-1",
                    "tool_name": "koko_computer_act",
                    "summary": "Click Export button in Figma",
                    "input": {"app": "Figma"},
                    "created_at": "2026-12-26T07:44:00Z",
                })],
                &[serde_json::json!({
                    "role": "approval",
                    "approval": {
                        "id": "seed-approval-2",
                        "tool_name": "web_fetch",
                        "summary": "Fetch release assets from GitHub",
                        "input": {"url": "https://github.com/efrizalde/koko"},
                        "created_at": "2026-12-26T05:30:00Z",
                    },
                    "decision": {"decision": "allow_once"},
                })],
            ),
            approvals_thread: "seed-thread".into(),
            pins_thread: "seed-thread".into(),
            computer_asked_for: Some(true),
            ..Self::default()
        }
    }
}

fn amber(t: Tokens) -> Color {
    Color::srgb(if t.dark { 0x00DF_BD7C } else { 0x0085_6014 })
}

fn positive(t: Tokens) -> Color {
    Color::srgb(if t.dark { 0x0040_C977 } else { 0x0000_8A38 })
}

fn secondary(t: Tokens) -> Color {
    t.dim(0.68)
}

fn tertiary(t: Tokens) -> Color {
    t.dim(0.5)
}

fn hairline(t: Tokens, inset: On) -> El {
    let line = el()
        .h(1.0)
        .fill(t.wash(if t.dark { 0.085 } else { 0.08 }))
        .shrink();
    if inset == On::Yes {
        line.mx(16.0)
    } else {
        line
    }
}

fn mono(text: &str, size: f32, weight: f32, color: Color) -> El {
    label(text, size, weight, color).font(font(size, weight).mono())
}

fn section_header(
    title: &str,
    count: Option<usize>,
    collapsible: Option<(&'static str, bool)>,
    action: Option<El>,
    t: Tokens,
) -> El {
    let mut left = row().items_center().gap(6.0).shrink();
    if let Some((_, collapsed)) = collapsible {
        left = left.child(icon(if collapsed { &CHEV_R } else { &CHEV_D }, 11.0).color(tertiary(t)));
    }
    left = left.child(label(title, 11.5, 600.0, secondary(t)).font(font(11.5, 600.0).lh(16.0)));
    if let Some(count) = count.filter(|count| *count > 0) {
        left = left.child(mono(&count.to_string(), 11.0, 400.0, tertiary(t)));
    }
    let left = if let Some((key, _)) = collapsible {
        row()
            .key(format!("pal-detail-section-{key}"))
            .role("button")
            .label(title.to_owned())
            .items_center()
            .grow(1.0)
            .shrink()
            .on_press(move |s: &mut State| {
                if key == "routines" {
                    s.pals_detail.routines_collapsed = !s.pals_detail.routines_collapsed;
                } else if key == "pins" {
                    s.pals_detail.pins_collapsed = !s.pals_detail.pins_collapsed;
                } else if let Some(at) = s.pals_detail.collapsed.iter().position(|id| *id == key) {
                    s.pals_detail.collapsed.remove(at);
                } else {
                    s.pals_detail.collapsed.push(key);
                }
            })
            .child(left)
    } else {
        row().items_center().grow(1.0).shrink().child(left)
    };
    let mut head = row()
        .items_center()
        .justify_between()
        .gap(8.0)
        .pt(2.0)
        .pb(2.0)
        .child(left);
    if let Some(action) = action {
        head = head.child(action);
    }
    head
}

fn quiet_action(
    key: &str,
    words: &str,
    glyph: Option<&'static Icon>,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let mut out = row()
        .key(key.to_owned())
        .role("button")
        .label(words.to_owned())
        .items_center()
        .gap(4.0)
        .px(6.0)
        .h(22.0)
        .radius(6.0)
        .hover(t.wash(0.037))
        .shrink()
        .on_press(on_press);
    if let Some(glyph) = glyph {
        out = out.child(icon(glyph, 11.5).color(secondary(t)));
    }
    out.child(label(words, 11.5, 500.0, secondary(t)))
}

fn icon_button(
    key: &str,
    glyph: &'static Icon,
    words: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    el().key(key.to_owned())
        .role("button")
        .label(words.to_owned())
        .size(28.0, 28.0)
        .radius(7.0)
        .center()
        .hover(t.wash(0.037))
        .shrink()
        .on_press(on_press)
        .child(icon(glyph, 15.0).color(t.dim(0.72)))
}

/// Rounded-square portrait (v1 `PalAvatar size=54
/// radius=13 ring`): the shared avatar paint, preset
/// portrait included, ring geometry per v1 tiers.
fn portrait(pal: &Pal, size: f32, radius: f32, ring: Mark, t: Tokens) -> El {
    crate::pals_ui::avatar_sized(pal, size, radius, Some(ring), t)
}

/// The pane (v1 `PalDetailPane`): header + tabs +
/// scrolling tab body, at dock width.
pub fn view(s: &State, pal: &Pal, mark: Mark, thread_id: &str, t: Tokens) -> El {
    let detail = &s.pals_detail;
    let full = s.pals_ui.details.iter().find(|row| row.id == pal.id);
    let name = pal.display_name().to_owned();
    let tagline = {
        let description = pal.description.trim();
        if description.is_empty() {
            "Companion workspace".to_owned()
        } else {
            description.to_owned()
        }
    };
    let paused = pal.status == PalStatus::Paused;
    let connected = s.conn == crate::daemon::Conn::Connected;
    let (status_text, status_color) = if paused {
        ("Paused", t.dim(0.45))
    } else if mark == Mark::Working {
        ("Working", t.accent_fg())
    } else if mark == Mark::Waiting {
        ("Needs approval", amber(t))
    } else if mark == Mark::Error {
        ("Attention", t.red)
    } else if connected {
        ("Ready", positive(t))
    } else {
        ("Offline", t.dim(0.45))
    };
    let approvals = detail.approvals_for(thread_id);
    let pending_count = approvals.iter().filter(|item| item.pending).count();
    let running_count = detail.children.iter().filter(|th| th.running()).count();
    let computer = crate::settings::computer_use(s);
    let computer_ready = computer.enabled
        && s.settings
            .computer
            .as_ref()
            .is_none_or(|status| status.ready);

    let pal_id = pal.id.clone();
    let settings_id = pal.id.clone();
    let profile_id = pal.id.clone();
    let model_id = pal.id.clone();
    let mut pane = col()
        .key("pal-detail-pane")
        .w(crate::dock::WIDTH)
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.6, 0.6, 0.6, 0.0], t.dim(0.10))
        .clip_rounded(12.0)
        .child(
            row()
                .items_center()
                .justify_between()
                .h(38.0)
                .px(8.0)
                .shrink()
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(icon_button(
                            "pal-detail-settings",
                            &GEAR,
                            "Pal settings",
                            t,
                            move |s: &mut State| {
                                s.pals_detail.action = Some(Action::Settings {
                                    pal_id: settings_id.clone(),
                                    page: Page::Profile,
                                });
                            },
                        ))
                        .child(mono("PAL \u{b7} v0.1", 10.5, 500.0, tertiary(t))),
                )
                .child(icon_button(
                    "pal-detail-close",
                    &CLOSE,
                    "Close Pal details",
                    t,
                    |s: &mut State| {
                        s.dock.open = false;
                    },
                )),
        )
        .child(
            col()
                .key("pal-detail-identity")
                .px(16.0)
                .pt(6.0)
                .pb(12.0)
                .gap(10.0)
                .shrink()
                .child(
                    row()
                        .items_center()
                        .gap(12.0)
                        .child(
                            el().key("pal-detail-edit-avatar")
                                .role("button")
                                .label(format!("Edit {name} profile"))
                                .shrink()
                                .on_press(move |s: &mut State| {
                                    s.pals_detail.action = Some(Action::Settings {
                                        pal_id: profile_id.clone(),
                                        page: Page::Profile,
                                    });
                                })
                                .child(portrait(pal, 54.0, 13.0, mark, t))
                                .child(
                                    el().size(20.0, 20.0)
                                        .radius(6.0)
                                        .center()
                                        .border(1.0, t.wash(if t.dark { 0.16 } else { 0.14 }))
                                        .fill(if t.dark {
                                            Color::srgb(0x0020_2020)
                                        } else {
                                            Color::WHITE
                                        })
                                        .child(icon(&PENCIL, 10.5).color(secondary(t)))
                                        .absolute(41.0, 41.0),
                                ),
                        )
                        .child(
                            col()
                                .gap(3.0)
                                .grow(1.0)
                                .shrink()
                                .child(
                                    row()
                                        .items_center()
                                        .justify_between()
                                        .gap(8.0)
                                        .child(
                                            label(&name, 18.0, 650.0, t.text)
                                                .font(font(18.0, 650.0).lh(22.0))
                                                .truncate()
                                                .shrink(),
                                        )
                                        .child(
                                            row()
                                                .key("pal-detail-status")
                                                .items_center()
                                                .gap(5.0)
                                                .shrink()
                                                .child(
                                                    el().size(6.0, 6.0)
                                                        .radius(3.0)
                                                        .fill(status_color),
                                                )
                                                .child(label(
                                                    status_text,
                                                    11.5,
                                                    500.0,
                                                    status_color,
                                                )),
                                        ),
                                )
                                .child(
                                    label(&tagline, 12.0, 400.0, secondary(t))
                                        .font(font(12.0, 400.0).lh(16.0))
                                        .truncate(),
                                ),
                        ),
                )
                .child(model_strip(s, pal, full, &model_id, t)),
        )
        .child(tabs(
            detail.tab,
            running_count,
            pending_count,
            computer_ready.into(),
            t,
        ));
    let _ = pal_id;
    let body = match detail.tab {
        Tab::Work => work_tab(s, pal, thread_id, t),
        Tab::Safety => safety_tab(s, pal, approvals, t),
        Tab::Mind => mind_tab(s, pal, full, t),
        Tab::Device => device_tab(s, pal, full, t),
    };
    pane = pane.child(
        body.pt(14.0)
            .pb(24.0)
            .scroll(ScrollSpec::default())
            .shrink()
            .min_h(0.0),
    );
    pane
}

fn model_strip(
    s: &State,
    pal: &Pal,
    full: Option<&crate::pals_rpc::Pal>,
    pal_id: &str,
    t: Tokens,
) -> El {
    let chosen = pal.model_ready;
    let model_text = if chosen {
        pal.model_label.clone()
    } else {
        "Computer default".to_owned()
    };
    let amber = amber(t);
    let mut strip = row()
        .key("pal-detail-model-chip")
        .role("button")
        .label(format!("Model: {model_text}. Activate to change model."))
        .items_center()
        .justify_between()
        .gap(8.0)
        .h(30.0)
        .pl(10.0)
        .pr(8.0)
        .radius(8.0)
        .border(
            1.0,
            if chosen {
                t.wash(if t.dark { 0.085 } else { 0.08 })
            } else {
                amber.alpha(0.5)
            },
        )
        .fill(if chosen {
            t.wash(if t.dark { 0.035 } else { 0.025 })
        } else {
            amber.alpha(if t.dark { 0.12 } else { 0.08 })
        })
        .hover(t.wash(if t.dark { 0.065 } else { 0.045 }));
    let id = pal_id.to_owned();
    strip = strip.on_press(move |s: &mut State| {
        s.pals_detail.action = Some(Action::Settings {
            pal_id: id.clone(),
            page: Page::Model,
        });
    });
    let mut left = row().items_center().gap(7.0).grow(1.0).shrink();
    if chosen
        && let Some(kind) = full
            .and_then(|pal| pal.profile.capabilities.model.provider.as_ref())
            .map(|provider| provider.kind.as_str())
        && !kind.is_empty()
    {
        left = left.child(crate::settings::provider_mark(kind, 12.0, t));
    }
    let _ = s;
    strip
        .child(left.child(if chosen {
            mono(&model_text, 11.5, 500.0, t.text).truncate()
        } else {
            label(&model_text, 11.5, 500.0, amber).truncate()
        }))
        .child(icon(&CHEV_R, 12.0).color(tertiary(t)))
}

fn tabs(active: Tab, running: usize, pending: usize, computer_ready: On, t: Tokens) -> El {
    let mut strip = row()
        .key("pal-detail-tabs")
        .role("tablist")
        .items_stretch()
        .px(16.0)
        .gap(18.0)
        .h(34.0)
        .shrink()
        .border_sides(
            [0.0, 0.0, 1.0, 0.0],
            t.wash(if t.dark { 0.09 } else { 0.085 }),
        );
    for tab in [Tab::Work, Tab::Safety, Tab::Mind, Tab::Device] {
        let is_active = tab == active;
        let count = match tab {
            Tab::Work => running,
            Tab::Safety => pending,
            _ => 0,
        };
        let mut item = row()
            .key(format!("pal-detail-tab-{}", tab.id()))
            .role("tab")
            .label(tab.label().to_owned())
            .a11y_selected(is_active)
            .items_center()
            .gap(5.0)
            .px(2.0)
            .radius(4.0)
            .hover(t.wash(0.037))
            .on_press(move |s: &mut State| {
                s.pals_detail.tab = tab;
            })
            .child(label(
                tab.label(),
                12.5,
                if is_active { 600.0 } else { 500.0 },
                if is_active { t.text } else { secondary(t) },
            ));
        if count > 0 {
            item = item.child(mono(
                &count.to_string(),
                10.5,
                600.0,
                if tab == Tab::Safety {
                    amber(t)
                } else if t.dark {
                    t.accent_fg()
                } else {
                    t.text
                },
            ));
        }
        if tab == Tab::Device && computer_ready == On::Yes {
            item = item.child(el().size(5.0, 5.0).radius(3.0).fill(positive(t)));
        }
        if is_active {
            // v1 2px underline on the strip's bottom edge.
            item = item.border_sides([0.0, 0.0, 2.0, 0.0], t.accent_fg());
        }
        strip = strip.child(item);
    }
    strip
}

/// v1 `PINS_SHOWN`.
const PINS_SHOWN: usize = 4;

/// This list's announcer instance in the pin spoken
/// store (v1 `MessagePinAnnouncer` in the pinned
/// list; one mounted list in Rune today).
const PIN_ANNOUNCER: &str = "pal-detail-pins";

/// Pinned messages in the Work tab (v1 `PinnedSection`,
/// #1911 — replaces the old message rail): newest
/// first, four shown, the rest on demand; a row jumps
/// to its message, the filled pin unpins.
fn pinned_section(s: &State, pal: &Pal, thread_id: &str, t: Tokens) -> El {
    let detail = &s.pals_detail;
    let pins = detail.pins_for(thread_id);
    let now = crate::daemon::now_unix();
    let newest: Vec<&MessagePin> = pins.iter().rev().collect();
    let extra = newest.len().saturating_sub(PINS_SHOWN);
    let action = (extra > 0 && !detail.pins_collapsed).then(|| {
        quiet_action(
            "pal-detail-pins-all",
            &if detail.pins_all {
                "Show less".to_owned()
            } else {
                format!("Show {extra} more")
            },
            None,
            t,
            |s: &mut State| {
                s.pals_detail.pins_all = !s.pals_detail.pins_all;
            },
        )
    });
    let mut section = col()
        .key("pal-detail-pins")
        .px(16.0)
        .gap(6.0)
        .child(section_header(
            "Pinned",
            Some(pins.len()),
            (!pins.is_empty()).then_some(("pins", detail.pins_collapsed)),
            action,
            t,
        ));
    // Announcers outlive their row (v1
    // `MessagePinAnnouncer` + retained): one polite
    // live region per pinned or just-unpinned
    // message, zero-size so geometry is unchanged.
    let mut announcing: Vec<&str> = pins.iter().map(|pin| pin.message_id.as_str()).collect();
    for id in &detail.pin_retained {
        if !announcing.contains(&id.as_str()) {
            announcing.push(id.as_str());
        }
    }
    for message_id in announcing {
        let identity = PinIdentity::new("local", thread_id, message_id);
        section = section.child(
            el().key(format!("message-pin-announcer-{message_id}"))
                .role("status")
                .live_region(LiveRegion::Polite)
                .label(detail.pin_spoken.spoken_for(&identity, PIN_ANNOUNCER))
                .size(0.0, 0.0),
        );
    }
    if pins.is_empty() {
        section = section.child(
            label(
                "Pin a message to find it here later.",
                12.0,
                400.0,
                secondary(t),
            )
            .font(font(12.0, 400.0).lh(17.0))
            .wrap()
            .py(2.0),
        );
    } else if !detail.pins_collapsed {
        let shown = if detail.pins_all {
            newest.len()
        } else {
            PINS_SHOWN.min(newest.len())
        };
        let mut rows = col();
        for (index, pin) in newest.iter().take(shown).enumerate() {
            let author = if pin.role == "user" {
                "You".to_owned()
            } else if pal.name.is_empty() {
                "Untitled Pal".to_owned()
            } else {
                pal.name.clone()
            };
            let author = if pin.reverted {
                format!("{author} \u{b7} Reverted")
            } else {
                author
            };
            let ago = format_relative_ago(&pin.pinned_at, now);
            let busy = detail.unpin_busy.contains(&pin.message_id);
            let jump_thread = thread_id.to_owned();
            let jump_target = crate::transcript::MessageJump {
                message_id: pin.message_id.clone(),
                turn_id: pin.turn_id.clone(),
                seq: pin.seq,
                role: pin.role.clone(),
            };
            let unpin_thread = thread_id.to_owned();
            let unpin_id = pin.message_id.clone();
            let mut row_el = row()
                .items_start()
                .gap(4.0)
                .opacity(if pin.reverted { 0.7 } else { 1.0 })
                .child(
                    col()
                        .key(format!("pal-detail-pin-{}", pin.message_id))
                        .role("button")
                        .label(format!("Go to pinned message: {}", pin.preview))
                        .gap(2.0)
                        .grow(1.0)
                        .shrink()
                        .py(9.0)
                        .px(4.0)
                        .radius(6.0)
                        .hover(t.wash(0.037))
                        .on_press(move |s: &mut State| {
                            s.pals_detail.action = Some(Action::JumpPin {
                                thread_id: jump_thread.clone(),
                                target: jump_target.clone(),
                            });
                        })
                        .child(
                            label(&pin.preview, 13.0, 400.0, t.text)
                                .font(font(13.0, 400.0).lh(18.0))
                                .wrap()
                                .max_h(36.0),
                        )
                        .child(
                            row()
                                .items_center()
                                .justify_between()
                                .gap(8.0)
                                .child(
                                    label(&author, 11.5, 400.0, secondary(t))
                                        .truncate()
                                        .grow(1.0)
                                        .shrink(),
                                )
                                .child(mono(&ago, 11.0, 400.0, tertiary(t))),
                        ),
                )
                .child(
                    el().pt(7.0).shrink().child(
                        icon_button(
                            &format!("pal-detail-unpin-{}", pin.message_id),
                            &PIN_FILLED,
                            "Unpin message",
                            t,
                            move |s: &mut State| {
                                if !s.pals_detail.begin_unpin(&unpin_thread, &unpin_id) {
                                    return;
                                }
                                s.pals_detail.action = Some(Action::UnpinPin {
                                    thread_id: unpin_thread.clone(),
                                    message_id: unpin_id.clone(),
                                });
                            },
                        )
                        .opacity(if busy { 0.5 } else { 1.0 }),
                    ),
                );
            if index > 0 {
                row_el = row_el.border_sides(
                    [1.0, 0.0, 0.0, 0.0],
                    t.wash(if t.dark { 0.065 } else { 0.06 }),
                );
            }
            rows = rows.child(row_el);
        }
        section = section.child(rows);
    }
    section
}

fn work_tab(s: &State, pal: &Pal, thread_id: &str, t: Tokens) -> El {
    let detail = &s.pals_detail;
    let now = crate::daemon::now_unix();
    let schedules = match_schedules(&s.settings.schedules, pal);
    let running = detail.children.iter().filter(|th| th.running()).count();
    let mut metrics = row().mx(16.0).py(10.0).border_sides(
        [1.0, 0.0, 1.0, 0.0],
        t.wash(if t.dark { 0.085 } else { 0.08 }),
    );
    for (index, (words, value, accent)) in [
        ("Active", running, running > 0),
        ("Routines", schedules.len(), false),
        ("Tasks", detail.children.len(), false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cell = col()
            .gap(2.0)
            .grow(1.0)
            .shrink()
            .pl(if index == 0 { 2.0 } else { 12.0 })
            .child(mono(
                &value.to_string(),
                16.0,
                600.0,
                if accent && t.dark {
                    t.accent_fg()
                } else {
                    t.text
                },
            ))
            .child(label(words, 11.0, 400.0, secondary(t)));
        if index > 0 {
            cell = cell.border_sides(
                [0.0, 0.0, 0.0, 1.0],
                t.wash(if t.dark { 0.085 } else { 0.08 }),
            );
        }
        metrics = metrics.child(cell);
    }

    let mut routines = col().px(16.0).gap(6.0).child(section_header(
        "Routines",
        Some(schedules.len()),
        Some(("routines", detail.routines_collapsed)),
        Some(quiet_action(
            "pal-detail-all-schedules",
            if s.settings.schedules.is_empty() {
                "Schedules"
            } else {
                "All schedules"
            },
            None,
            t,
            |s: &mut State| {
                s.pals_detail.action = Some(Action::AllSchedules);
            },
        )),
        t,
    ));
    if !detail.routines_collapsed {
        if schedules.is_empty() {
            routines = routines.child(
                label(
                    &format!(
                        "No recurring routines linked to {}.",
                        if pal.name.is_empty() {
                            "this Pal"
                        } else {
                            &pal.name
                        }
                    ),
                    12.0,
                    400.0,
                    secondary(t),
                )
                .font(font(12.0, 400.0).lh(17.0))
                .wrap()
                .py(2.0),
            );
        } else {
            let mut rows = col();
            for (index, schedule) in schedules.iter().take(4).enumerate() {
                let paused = !schedule.enabled;
                let next = if paused {
                    "Paused".to_owned()
                } else if !schedule.next_run_at.is_empty() {
                    when_label(&schedule.next_run_at, now)
                } else {
                    "Active".to_owned()
                };
                let cadence = serde_json::from_str::<Value>(&schedule.raw)
                    .ok()
                    .and_then(|raw| raw.get("timing").cloned())
                    .map_or_else(String::new, |timing| crate::settings::timing_short(&timing));
                let id = schedule.id.clone();
                let mut row_el = row()
                    .key(format!("pal-detail-schedule-{}", schedule.id))
                    .role("button")
                    .label(schedule.name.clone())
                    .gap(10.0)
                    .py(9.0)
                    .px(4.0)
                    .radius(6.0)
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        s.pals_detail.action = Some(Action::OpenSchedule(id.clone()));
                    })
                    .child(
                        el().w(2.0)
                            .radius(1.0)
                            .fill(if paused { amber(t) } else { t.accent_fg() })
                            .shrink(),
                    )
                    .child(
                        col()
                            .gap(2.0)
                            .grow(1.0)
                            .shrink()
                            .child(
                                label(
                                    if schedule.name.is_empty() {
                                        "Scheduled task"
                                    } else {
                                        &schedule.name
                                    },
                                    13.0,
                                    500.0,
                                    t.text,
                                )
                                .truncate(),
                            )
                            .child(
                                row()
                                    .items_center()
                                    .justify_between()
                                    .gap(8.0)
                                    .child(label(&cadence, 11.5, 400.0, tertiary(t)).truncate())
                                    .child(mono(
                                        &next,
                                        11.0,
                                        400.0,
                                        if paused { amber(t) } else { secondary(t) },
                                    )),
                            ),
                    );
                if index > 0 {
                    row_el = row_el.border_sides(
                        [1.0, 0.0, 0.0, 0.0],
                        t.wash(if t.dark { 0.065 } else { 0.06 }),
                    );
                }
                rows = rows.child(row_el);
            }
            routines = routines.child(rows);
        }
    }

    let buckets = group_activity(&detail.children, now);
    let mut activity = col().px(16.0).gap(14.0);
    if buckets.is_empty() {
        activity = activity.child(
            col()
                .gap(4.0)
                .child(section_header("Tasks", None, None, None, t))
                .child(
                    label(
                        &format!(
                            "Delegated runs started by {} appear here.",
                            if pal.name.is_empty() {
                                "this Pal"
                            } else {
                                &pal.name
                            }
                        ),
                        12.0,
                        400.0,
                        secondary(t),
                    )
                    .font(font(12.0, 400.0).lh(17.0))
                    .wrap(),
                ),
        );
    } else {
        for bucket in buckets {
            let collapsed = detail.collapsed.contains(&bucket.id);
            let mut section = col().gap(4.0).child(section_header(
                bucket.label,
                Some(bucket.items.len()),
                Some((bucket.id, collapsed)),
                None,
                t,
            ));
            if !collapsed {
                let mut rows = col();
                for (index, th) in bucket.items.iter().enumerate() {
                    let waiting = th.status == "awaiting-approval";
                    let running = th.status == "running";
                    let failed = th.status == "failed";
                    let (glyph, color, subtitle) = if waiting {
                        (&SHIELD, amber(t), "Needs approval")
                    } else if running {
                        (&MONITORING, t.accent_fg(), "Running")
                    } else if failed {
                        (&FAILED, t.red, "Failed")
                    } else {
                        (&CHECK_CIRCLE, positive(t), "Done")
                    };
                    let stamp = format_activity_time(
                        if th.updated_at.is_empty() {
                            &th.created_at
                        } else {
                            &th.updated_at
                        },
                        now,
                    );
                    let id = th.id.clone();
                    let mut row_el = row()
                        .key(format!("pal-detail-task-{}", th.id))
                        .role("button")
                        .label(if th.title.is_empty() {
                            "Background task".to_owned()
                        } else {
                            th.title.clone()
                        })
                        .gap(10.0)
                        .py(9.0)
                        .px(4.0)
                        .radius(6.0)
                        .hover(t.wash(0.037))
                        .on_press(move |s: &mut State| {
                            s.pals_detail.action = Some(Action::OpenThread(id.clone()));
                        })
                        .child(el().pt(2.0).shrink().child(icon(glyph, 14.0).color(color)))
                        .child(
                            col()
                                .gap(2.0)
                                .grow(1.0)
                                .shrink()
                                .child(
                                    row()
                                        .items_center()
                                        .justify_between()
                                        .gap(8.0)
                                        .child(
                                            label(
                                                if th.title.is_empty() {
                                                    "Background task"
                                                } else {
                                                    &th.title
                                                },
                                                13.0,
                                                500.0,
                                                t.text,
                                            )
                                            .truncate()
                                            .grow(1.0)
                                            .shrink(),
                                        )
                                        .child(if stamp.is_empty() {
                                            el().size(0.0, 0.0)
                                        } else {
                                            mono(&stamp, 11.0, 400.0, tertiary(t))
                                        }),
                                )
                                .child(
                                    row()
                                        .items_center()
                                        .gap(5.0)
                                        .child(crate::settings::provider_mark(
                                            &th.provider_kind,
                                            11.0,
                                            t,
                                        ))
                                        .child(label(
                                            subtitle,
                                            11.5,
                                            400.0,
                                            if waiting { amber(t) } else { secondary(t) },
                                        )),
                                ),
                        );
                    if index > 0 {
                        row_el = row_el.border_sides(
                            [1.0, 0.0, 0.0, 0.0],
                            t.wash(if t.dark { 0.065 } else { 0.06 }),
                        );
                    }
                    rows = rows.child(row_el);
                }
                section = section.child(rows);
            }
            activity = activity.child(section);
        }
    }

    col()
        .key("pal-detail-tab-panel-activity")
        .gap(16.0)
        .child(metrics)
        .child(pinned_section(s, pal, thread_id, t))
        .child(hairline(t, On::Yes))
        .child(routines)
        .child(hairline(t, On::Yes))
        .child(activity)
}

fn control_row(
    key: &str,
    title: &str,
    description: &str,
    on: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .items_center()
        .justify_between()
        .gap(12.0)
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .shrink()
                .child(label(title, 13.0, 500.0, t.text))
                .child(label(description, 11.5, 400.0, secondary(t)).wrap()),
        )
        .child(crate::settings::switch(key, on, t, on_press))
}

fn safety_tab(s: &State, pal: &Pal, approvals: &[ApprovalItem], t: Tokens) -> El {
    let detail = &s.pals_detail;
    let now = crate::daemon::now_unix();
    let paused = pal.status == PalStatus::Paused;
    let pal_id = pal.id.clone();
    let controls = col()
        .key("pal-detail-controls")
        .px(16.0)
        .child(
            control_row(
                "pal-detail-technical-toggle",
                "Technical steps",
                "Show tool calls and reasoning inline",
                s.pals_ui.show_technical_steps.into(),
                t,
                |s: &mut State| {
                    s.pals_ui.show_technical_steps = !s.pals_ui.show_technical_steps;
                },
            )
            .pt(2.0)
            .pb(11.0),
        )
        .child(hairline(t, On::No))
        .child(
            control_row(
                "pal-detail-pause-toggle",
                "Pause Pal",
                "Hold proactive replies and routines",
                paused.into(),
                t,
                move |s: &mut State| {
                    s.pals_ui.queue(crate::pals_rpc::PalAction::Lifecycle {
                        pal_id: pal_id.clone(),
                        action: if paused {
                            PalLifecycleAction::Resume
                        } else {
                            PalLifecycleAction::Pause
                        },
                    });
                },
            )
            .pt(11.0)
            .pb(2.0),
        );

    let mut ledger = col().px(16.0).gap(6.0).child(section_header(
        "Approvals log",
        Some(approvals.len()),
        None,
        None,
        t,
    ));
    if approvals.is_empty() {
        ledger = ledger.child(
            label(
                &format!(
                    "Permission requests from {} appear here.",
                    if pal.name.is_empty() {
                        "this Pal"
                    } else {
                        &pal.name
                    }
                ),
                12.0,
                400.0,
                secondary(t),
            )
            .font(font(12.0, 400.0).lh(17.0))
            .wrap()
            .pt(2.0),
        );
    } else {
        let mut rows = col();
        for (index, item) in approvals.iter().enumerate() {
            let open = detail.expanded.contains(&item.id);
            let ago = format_relative_ago(&item.at, now);
            let dot = match item.tone {
                Tone::Pending => amber(t),
                Tone::Denied => t.red,
                Tone::Allowed => positive(t),
            };
            let id = item.id.clone();
            let description = label(&item.description, 12.0, 400.0, secondary(t))
                .font(font(12.0, 400.0).lh(17.0))
                .wrap();
            let description = if open {
                description
            } else {
                // v1 lineClamp 2; max height clips the rest.
                description.max_h(34.0)
            };
            let mut row_el = col()
                .key(format!("pal-detail-approval-{}", item.id))
                .role("button")
                .label(item.title.clone())
                .a11y_selected(open)
                .gap(4.0)
                .py(10.0)
                .px(4.0)
                .radius(6.0)
                .fill(if item.pending {
                    amber(t).alpha(if t.dark { 0.08 } else { 0.06 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    if let Some(at) = s
                        .pals_detail
                        .expanded
                        .iter()
                        .position(|open_id| *open_id == id)
                    {
                        s.pals_detail.expanded.remove(at);
                    } else {
                        s.pals_detail.expanded.push(id.clone());
                    }
                })
                .child(
                    row()
                        .items_center()
                        .justify_between()
                        .gap(8.0)
                        .child(
                            row()
                                .items_center()
                                .gap(6.0)
                                .grow(1.0)
                                .shrink()
                                .child(
                                    mono(item.category.tag(), 10.0, 600.0, tertiary(t))
                                        .px(5.0)
                                        .py(1.0)
                                        .radius(4.0)
                                        .fill(t.wash(if t.dark { 0.07 } else { 0.055 })),
                                )
                                .child(label(&item.title, 13.0, 550.0, t.text).truncate().shrink()),
                        )
                        .child(if ago.is_empty() {
                            el().size(0.0, 0.0)
                        } else {
                            mono(&ago, 11.0, 400.0, tertiary(t))
                        }),
                )
                .child(description)
                .child(
                    row()
                        .items_center()
                        .justify_between()
                        .gap(6.0)
                        .pt(1.0)
                        .child(
                            row()
                                .items_center()
                                .gap(5.0)
                                .child(el().size(5.0, 5.0).radius(3.0).fill(dot))
                                .child(label(
                                    &item.outcome,
                                    11.5,
                                    400.0,
                                    if item.pending { amber(t) } else { tertiary(t) },
                                )),
                        )
                        .child(icon(if open { &CHEV_D } else { &CHEV_R }, 11.0).color(tertiary(t))),
                );
            if index > 0 {
                row_el = row_el.border_sides(
                    [1.0, 0.0, 0.0, 0.0],
                    t.wash(if t.dark { 0.065 } else { 0.06 }),
                );
            }
            rows = rows.child(row_el);
        }
        ledger = ledger.child(rows);
    }

    col()
        .key("pal-detail-tab-panel-approvals")
        .gap(16.0)
        .child(controls)
        .child(hairline(t, On::Yes))
        .child(ledger)
}

fn mind_tab(s: &State, pal: &Pal, full: Option<&crate::pals_rpc::Pal>, t: Tokens) -> El {
    let detail = &s.pals_detail;
    let name = pal.display_name().to_owned();
    let voice = full
        .map(|pal| pal.profile.soul.trim().to_owned())
        .filter(|soul| !soul.is_empty())
        .or_else(|| {
            let description = pal.description.trim();
            (!description.is_empty()).then(|| description.to_owned())
        })
        .unwrap_or_else(|| {
            "No instructions written yet. Define tone and working habits in settings.".into()
        });
    let memory_on = full.is_none_or(|pal| pal.profile.capabilities.memory);
    let memory = &s.settings.memory.pal;
    let memory_here = memory.scope == crate::pals_memory::Scope::Pal(pal.id.clone());
    let memory_count = if memory_here { memory.entries.len() } else { 0 };
    let latest_memory = if memory_here {
        memory
            .entries
            .first()
            .map(|entry| entry.updated_at.as_str())
            .unwrap_or_else(|| full.map_or("", |pal| pal.updated_at.as_str()))
    } else {
        full.map_or("", |pal| pal.updated_at.as_str())
    };
    let channels: Vec<&PalChannel> = detail
        .channels
        .iter()
        .filter(|channel| channel.pal_id == pal.id)
        .collect();
    let teammates: Vec<&Pal> = s
        .pals_ui
        .pals
        .iter()
        .filter(|peer| peer.id != pal.id && !peer.hidden)
        .collect();

    let edit_id = pal.id.clone();
    let soul_id = pal.id.clone();
    let manage_id = pal.id.clone();
    let apps_id = pal.id.clone();
    let mut body = col()
        .key("pal-detail-tab-panel-identity")
        .gap(16.0)
        .child(
            col()
                .key("pal-detail-vibe-card")
                .px(16.0)
                .gap(8.0)
                .child(section_header(
                    "Voice & instructions",
                    None,
                    None,
                    Some(quiet_action(
                        "pal-detail-edit-vibe",
                        "Edit",
                        Some(&PENCIL),
                        t,
                        move |s: &mut State| {
                            s.pals_detail.action = Some(Action::Settings {
                                pal_id: edit_id.clone(),
                                page: Page::Personality,
                            });
                        },
                    )),
                    t,
                ))
                .child(
                    col()
                        .pl(12.0)
                        .py(2.0)
                        .border_sides([0.0, 0.0, 0.0, 2.0], t.accent_fg())
                        .child(
                            label(&voice, 13.0, 400.0, t.text)
                                .font(font(13.0, 400.0).lh(20.0))
                                .wrap()
                                .max_h(100.0),
                        ),
                ),
        )
        .child(
            row()
                .mx(16.0)
                .radius(10.0)
                .border(1.0, t.wash(if t.dark { 0.095 } else { 0.09 }))
                .fill(t.wash(if t.dark { 0.03 } else { 0.02 }))
                .clip_rounded(10.0)
                .child(
                    col()
                        .key("pal-detail-soul-tile")
                        .role("button")
                        .label("Edit Soul instructions")
                        .gap(4.0)
                        .grow(1.0)
                        .shrink()
                        .padding(12.0)
                        .hover(t.wash(0.037))
                        .on_press(move |s: &mut State| {
                            s.pals_detail.action = Some(Action::Settings {
                                pal_id: soul_id.clone(),
                                page: Page::Personality,
                            });
                        })
                        .child(mono("SOUL", 10.5, 600.0, tertiary(t)))
                        .child(mono(
                            &format!("rev {}", full.map_or(0, |pal| pal.version)),
                            14.0,
                            600.0,
                            t.text,
                        ))
                        .child(
                            label(
                                &format_studio_date(full.map_or("", |pal| pal.updated_at.as_str())),
                                11.5,
                                400.0,
                                secondary(t),
                            )
                            .truncate(),
                        ),
                )
                .child(
                    el().w(1.0)
                        .fill(t.wash(if t.dark { 0.09 } else { 0.085 }))
                        .shrink(),
                )
                .child(
                    col()
                        .key("pal-detail-memory-tile")
                        .role("button")
                        .label(if detail.memory_open {
                            "Hide saved memories"
                        } else {
                            "Inspect saved memories"
                        })
                        .a11y_selected(detail.memory_open)
                        .gap(4.0)
                        .grow(1.0)
                        .shrink()
                        .padding(12.0)
                        .fill(if detail.memory_open {
                            t.accent_fg().alpha(if t.dark { 0.1 } else { 0.08 })
                        } else {
                            Color::TRANSPARENT
                        })
                        .hover(t.wash(0.037))
                        .on_press(|s: &mut State| {
                            s.pals_detail.memory_open = !s.pals_detail.memory_open;
                        })
                        .child(
                            row()
                                .items_center()
                                .justify_between()
                                .gap(4.0)
                                .child(mono(
                                    "MEMORY",
                                    10.5,
                                    600.0,
                                    if detail.memory_open && t.dark {
                                        t.accent_fg()
                                    } else if detail.memory_open {
                                        t.text
                                    } else {
                                        tertiary(t)
                                    },
                                ))
                                .child(
                                    icon(if detail.memory_open { &CHEV_D } else { &CHEV_R }, 11.0)
                                        .color(tertiary(t)),
                                ),
                        )
                        .child(mono(
                            &if memory_on {
                                format!(
                                    "{memory_count} {}",
                                    if memory_count == 1 { "item" } else { "items" }
                                )
                            } else {
                                "Paused".to_owned()
                            },
                            14.0,
                            600.0,
                            t.text,
                        ))
                        .child(
                            label(
                                &if detail.memory_open {
                                    "Showing below".to_owned()
                                } else {
                                    format_studio_date(latest_memory)
                                },
                                11.5,
                                400.0,
                                secondary(t),
                            )
                            .truncate(),
                        ),
                ),
        );
    if detail.memory_open {
        body = body.child(
            col()
                .key("pal-detail-memory-card")
                .mx(16.0)
                .padding(12.0)
                .gap(10.0)
                .radius(10.0)
                .border(1.0, t.wash(if t.dark { 0.1 } else { 0.09 }))
                .fill(if t.dark {
                    Color::srgb(0x001B_1B1C)
                } else {
                    Color::WHITE
                })
                .child(section_header(
                    "Saved memories",
                    Some(memory_count),
                    None,
                    Some(quiet_action(
                        "pal-detail-memory-settings",
                        "Manage",
                        None,
                        t,
                        move |s: &mut State| {
                            s.pals_detail.action = Some(Action::Settings {
                                pal_id: manage_id.clone(),
                                page: Page::Memory,
                            });
                        },
                    )),
                    t,
                ))
                .child(crate::pals_memory::saved_memories(
                    s,
                    t,
                    crate::pals_memory::Slot::Pal,
                    &format!("Notes {name} saves about you appear here."),
                )),
        );
    }
    body = body.child(hairline(t, On::Yes));
    let mut apps = col()
        .key("pal-detail-channels-card")
        .px(16.0)
        .gap(6.0)
        .child(section_header(
            "Chat apps",
            None,
            None,
            Some(quiet_action(
                "pal-detail-connect-apps",
                if channels.is_empty() {
                    "Connect"
                } else {
                    "Manage"
                },
                None,
                t,
                move |s: &mut State| {
                    s.pals_detail.action = Some(Action::Settings {
                        pal_id: apps_id.clone(),
                        page: Page::ChatApps,
                    });
                },
            )),
            t,
        ));
    if channels.is_empty() {
        apps = apps.child(
            label(
                "Connect Telegram, Discord, or Slack in settings.",
                12.0,
                400.0,
                secondary(t),
            )
            .wrap(),
        );
    } else {
        let mut rows = col();
        for (index, channel) in channels.iter().enumerate() {
            let (words, tone) = channel_chip(channel);
            let dot = match tone {
                Tone::Allowed => positive(t),
                Tone::Pending => {
                    if channel.enabled && channel.status == PalChannelStatus::Connecting {
                        t.accent_fg()
                    } else {
                        amber(t)
                    }
                }
                Tone::Denied => {
                    if channel.enabled {
                        t.red
                    } else {
                        t.dim(0.34)
                    }
                }
            };
            let mut row_el = row()
                .items_center()
                .justify_between()
                .gap(8.0)
                .py(7.0)
                .child(
                    row()
                        .items_center()
                        .gap(7.0)
                        .shrink()
                        .child(el().size(6.0, 6.0).radius(3.0).fill(dot).shrink())
                        .child(label(channel.provider.label(), 13.0, 500.0, t.text).truncate()),
                )
                .child(mono(words, 11.5, 400.0, secondary(t)));
            if index > 0 {
                row_el = row_el.border_sides(
                    [1.0, 0.0, 0.0, 0.0],
                    t.wash(if t.dark { 0.065 } else { 0.06 }),
                );
            }
            rows = rows.child(row_el);
        }
        apps = apps.child(rows);
    }
    body = body.child(apps);
    if !teammates.is_empty() {
        let mut chips = row().gap(6.0).flex_wrap();
        for peer in teammates.iter().take(6) {
            let id = peer.id.clone();
            chips = chips.child(
                row()
                    .key(format!("pal-detail-peer-{}", peer.id))
                    .role("button")
                    .label(peer.display_name().to_owned())
                    .items_center()
                    .gap(6.0)
                    .pl(4.0)
                    .pr(8.0)
                    .h(28.0)
                    .radius(8.0)
                    .border(1.0, t.wash(if t.dark { 0.085 } else { 0.08 }))
                    .fill(t.wash(if t.dark { 0.03 } else { 0.02 }))
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        s.pals_ui.selected_pal = Some(id.clone());
                        s.pals_ui.selected_group = None;
                        s.pals_ui.intent = Some(crate::pals_ui::Intent::OpenPal(id.clone()));
                    })
                    .child(portrait(peer, 18.0, 5.0, Mark::None, t))
                    .child(
                        label(
                            if peer.name.is_empty() {
                                "Pal"
                            } else {
                                &peer.name
                            },
                            12.0,
                            500.0,
                            t.text,
                        )
                        .truncate()
                        .max_w(84.0),
                    ),
            );
        }
        body = body.child(hairline(t, On::Yes)).child(
            col()
                .key("pal-detail-teammates")
                .px(16.0)
                .gap(8.0)
                .child(section_header("Switch Pal", None, None, None, t))
                .child(chips),
        );
    }
    body
}

fn device_tab(s: &State, pal: &Pal, full: Option<&crate::pals_rpc::Pal>, t: Tokens) -> El {
    let computer = crate::settings::computer_use(s);
    let status = s.settings.computer.as_ref();
    let ready = computer.enabled && status.is_none_or(|status| status.ready);
    let needs_setup = computer.enabled && status.is_some_and(|status| !status.ready);
    let (status_label, status_tint) = if !computer.enabled {
        ("OFF", tertiary(t))
    } else if ready {
        ("READY", positive(t))
    } else {
        ("SETUP", amber(t))
    };
    let driver = crate::computer_rpc::active_driver_name(status, computer.driver.as_deref());
    let foreground = if computer.foreground == "never" {
        "Never take cursor"
    } else {
        "Ask before cursor"
    };
    let mut card = col()
        .key("pal-detail-computer-card")
        .radius(11.0)
        .border(1.0, t.wash(if t.dark { 0.1 } else { 0.095 }))
        .fill(if t.dark {
            Color::srgb(0x001C_1C1D)
        } else {
            Color::WHITE
        })
        .clip_rounded(11.0)
        .child(el().h(2.0).fill(if computer.enabled {
            status_tint
        } else {
            t.wash(if t.dark { 0.08 } else { 0.06 })
        }));
    let mut inner = col()
        .padding(14.0)
        .gap(12.0)
        .child(
            row()
                .items_center()
                .justify_between()
                .gap(10.0)
                .child(
                    row()
                        .items_center()
                        .gap(9.0)
                        .grow(1.0)
                        .shrink()
                        .child(
                            icon(&COMPUTER, 16.0).color(if computer.enabled {
                                status_tint
                            } else {
                                secondary(t)
                            }),
                        )
                        .child(label("Computer use", 14.0, 600.0, t.text))
                        .child(mono(status_label, 10.0, 600.0, status_tint)),
                )
                .child(crate::settings::switch(
                    "pal-detail-computer-toggle",
                    computer.enabled.into(),
                    t,
                    move |s: &mut State| {
                        if !crate::settings::patch_computer_enabled(
                            s,
                            (!crate::settings::computer_use(s).enabled).into(),
                        ) {
                            s.rest.notice = Some(
                                "Not connected to kokod \u{2014} computer use was not changed."
                                    .into(),
                            );
                        }
                    },
                )),
        )
        .child(
            label(
                "Read app windows, click, and type on this machine. Each app asks your approval first.",
                12.5,
                400.0,
                secondary(t),
            )
            .font(font(12.5, 400.0).lh(18.0))
            .wrap(),
        )
        .child(
            row()
                .items_center()
                .justify_between()
                .gap(8.0)
                .py(8.0)
                .border_sides(
                    [1.0, 0.0, 1.0, 0.0],
                    t.wash(if t.dark { 0.075 } else { 0.07 }),
                )
                .child(mono(driver, 11.0, 400.0, tertiary(t)))
                .child(mono(foreground, 11.0, 400.0, secondary(t))),
        );
    if needs_setup {
        inner = inner.child(
            row()
                .items_center()
                .gap(7.0)
                .child(icon(&ALERT, 13.0).color(amber(t)))
                .child(
                    label(
                        "Finish driver setup in Computer settings.",
                        12.0,
                        400.0,
                        amber(t),
                    )
                    .wrap()
                    .grow(1.0),
                ),
        );
    }
    let mut allowed = col()
        .gap(6.0)
        .child(mono("ALLOWED APPS", 10.5, 600.0, tertiary(t)));
    if computer.always_allowed_apps.is_empty() {
        allowed = allowed.child(
            label(
                "None yet. Choose \u{201c}Always allow\u{201d} when a Pal asks to use an app.",
                12.0,
                400.0,
                secondary(t),
            )
            .wrap(),
        );
    } else {
        let mut chips = row().gap(6.0).flex_wrap();
        for app in &computer.always_allowed_apps {
            let removed = app.clone();
            chips = chips.child(
                row()
                    .key(format!("pal-detail-allowed-app-{app}"))
                    .items_center()
                    .gap(5.0)
                    .pl(8.0)
                    .pr(4.0)
                    .h(24.0)
                    .radius(7.0)
                    .fill(t.wash(0.055))
                    .child(label(app, 12.0, 500.0, t.text))
                    .child(
                        el().key(format!("pal-detail-allowed-remove-{app}"))
                            .role("button")
                            .label(format!("Stop allowing {app}"))
                            .size(16.0, 16.0)
                            .radius(4.0)
                            .center()
                            .hover(t.wash(0.07))
                            .on_press(move |s: &mut State| {
                                if !crate::settings::patch_computer_allowed(
                                    s,
                                    &removed,
                                ) {
                                    s.rest.notice = Some(
                                        "Not connected to kokod \u{2014} the app list was not changed."
                                            .into(),
                                    );
                                }
                            })
                            .child(icon(&CLOSE, 9.0).color(secondary(t))),
                    ),
            );
        }
        allowed = allowed.child(chips);
    }
    inner = inner.child(allowed).child(
        row()
            .key("pal-detail-open-computer-settings")
            .role("button")
            .label("Open Computer settings")
            .h(30.0)
            .items_center()
            .justify_center()
            .px(12.0)
            .radius(8.0)
            .border(1.0, t.wash(0.1))
            .fill(t.wash(0.03))
            .hover(t.wash(0.055))
            .on_press(|s: &mut State| {
                s.pals_detail.action = Some(Action::ComputerSettings);
            })
            .child(label("Open Computer settings", 12.5, 500.0, t.text)),
    );
    card = card.child(inner);

    let browser_use = crate::settings::browser_use_doc(s.settings.doc.as_ref());
    let browser_tint = if browser_use.enabled {
        positive(t)
    } else {
        tertiary(t)
    };
    let mut browser_inner = col()
        .padding(14.0)
        .gap(12.0)
        .child(
            row()
                .items_center()
                .justify_between()
                .gap(10.0)
                .child(
                    row()
                        .items_center()
                        .gap(9.0)
                        .grow(1.0)
                        .shrink()
                        .child(icon(&BROWSER, 16.0).color(if browser_use.enabled {
                            browser_tint
                        } else {
                            secondary(t)
                        }))
                        .child(label("Browser use", 14.0, 600.0, t.text))
                        .child(mono(
                            if browser_use.enabled { "ON" } else { "OFF" },
                            10.0,
                            600.0,
                            browser_tint,
                        )),
                )
                .child(crate::settings::switch(
                    "pal-detail-browser-toggle",
                    browser_use.enabled.into(),
                    t,
                    move |s: &mut State| {
                        let on = crate::settings::browser_use_doc(s.settings.doc.as_ref()).enabled;
                        if !crate::settings::patch_browser_enabled(s, (!on).into()) {
                            s.rest.notice = Some(
                                "Not connected to kokod \u{2014} browser use was not changed."
                                    .into(),
                            );
                        }
                    },
                )),
        )
        .child(
            label(
                "Open web pages, read them, and click and type in them, in a private browser for each chat.",
                12.5,
                400.0,
                secondary(t),
            )
            .font(font(12.5, 400.0).lh(18.0))
            .wrap(),
        );
    if browser_use.enabled
        && let Some(full) = full
    {
        let pal_name = pal.display_name().to_owned();
        let pal_id = full.id.clone();
        let version = full.version;
        let caps = full.profile.capabilities.clone();
        let browser_on = caps.browser;
        browser_inner = browser_inner.child(
            row()
                .items_center()
                .justify_between()
                .gap(10.0)
                .py(8.0)
                .border_sides(
                    [1.0, 0.0, 1.0, 0.0],
                    t.wash(if t.dark { 0.075 } else { 0.07 }),
                )
                .child(
                    label(&format!("{pal_name} can use it"), 12.5, 400.0, t.text)
                        .grow(1.0)
                        .shrink(),
                )
                .child(crate::settings::switch(
                    "pal-detail-pal-browser-toggle",
                    browser_on.into(),
                    t,
                    move |s: &mut State| {
                        let mut caps = caps.clone();
                        caps.browser = !caps.browser;
                        s.pals_ui.queue(crate::pals_rpc::PalAction::Update(Box::new(
                            crate::pals_rpc::UpdatePal {
                                pal_id: pal_id.clone(),
                                expected_version: version,
                                capabilities: Some(caps),
                                ..crate::pals_rpc::UpdatePal::default()
                            },
                        )));
                    },
                )),
        );
    }
    let mut allowed_sites = col()
        .gap(6.0)
        .child(mono("ALLOWED SITES", 10.5, 600.0, tertiary(t)));
    if browser_use.allowed_sites.is_empty() {
        allowed_sites = allowed_sites.child(
            label(
                "None yet. Choose \u{201c}Always allow\u{201d} when a Pal asks to open a site.",
                12.0,
                400.0,
                secondary(t),
            )
            .wrap(),
        );
    } else {
        let mut chips = row().gap(6.0).flex_wrap();
        for site in &browser_use.allowed_sites {
            let removed = site.clone();
            chips = chips.child(
                row()
                    .key(format!("pal-detail-allowed-site-{site}"))
                    .items_center()
                    .gap(5.0)
                    .pl(8.0)
                    .pr(4.0)
                    .h(24.0)
                    .radius(7.0)
                    .fill(t.wash(0.055))
                    .child(label(site, 12.0, 500.0, t.text))
                    .child(
                        el().key(format!("pal-detail-allowed-site-remove-{site}"))
                            .role("button")
                            .label(format!("Stop allowing {site}"))
                            .size(16.0, 16.0)
                            .radius(4.0)
                            .center()
                            .hover(t.wash(0.07))
                            .on_press(move |s: &mut State| {
                                if !crate::settings::patch_browser_allowed(s, &removed) {
                                    s.rest.notice = Some(
                                        "Not connected to kokod \u{2014} the site list was not changed."
                                            .into(),
                                    );
                                }
                            })
                            .child(icon(&CLOSE, 9.0).color(secondary(t))),
                    ),
            );
        }
        allowed_sites = allowed_sites.child(chips);
    }
    browser_inner = browser_inner.child(allowed_sites).child(
        row()
            .key("pal-detail-open-browser-settings")
            .role("button")
            .label("Open Browser use settings")
            .h(30.0)
            .items_center()
            .justify_center()
            .px(12.0)
            .radius(8.0)
            .border(1.0, t.wash(0.1))
            .fill(t.wash(0.03))
            .hover(t.wash(0.055))
            .on_press(|s: &mut State| {
                s.pals_detail.action = Some(Action::BrowserSettings);
            })
            .child(label("Open Browser use settings", 12.5, 500.0, t.text)),
    );
    let browser = col()
        .key("pal-detail-browser-card")
        .radius(11.0)
        .border(1.0, t.wash(if t.dark { 0.1 } else { 0.095 }))
        .fill(if t.dark {
            Color::srgb(0x001C_1C1D)
        } else {
            Color::WHITE
        })
        .clip_rounded(11.0)
        .child(el().h(2.0).fill(if browser_use.enabled {
            browser_tint
        } else {
            t.wash(if t.dark { 0.08 } else { 0.06 })
        }))
        .child(browser_inner);

    col()
        .key("pal-detail-tab-panel-computer")
        .px(16.0)
        .gap(14.0)
        .child(card)
        .child(browser)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn child(id: &str, status: &str, at: &str) -> ChildThread {
        ChildThread {
            id: id.into(),
            title: format!("Task {id}"),
            status: status.into(),
            provider_kind: "claude-code".into(),
            created_at: at.into(),
            updated_at: at.into(),
            delegation: true,
            subagent: false,
        }
    }

    #[test]
    fn pin_jump_proves_absence_before_source_gone() {
        // v1 usePinJumpLanding: land when loaded; page
        // to the start before the `Source gone…` toast.
        // Here the proof is one snapshot fetched after
        // the jump: a snapshot already on screen (seen
        // before the refetch) never proves absence.
        let mut jump = PinJump::new(
            "group-1".into(),
            crate::transcript::MessageJump {
                message_id: "m1".into(),
                turn_id: "t1".into(),
                seq: 5,
                role: "assistant".into(),
            },
            ComposerFocus::Take,
        );
        assert_eq!(jump.focus_composer, ComposerFocus::Take);
        let loaded = [crate::transcript::Turn {
            assistant_id: "m1".into(),
            assistant: "answer".into(),
            ..crate::transcript::Turn::default()
        }];
        let absent: &[crate::transcript::Turn] = &[];
        assert_eq!(
            jump.step("other", &loaded, JumpDaemon::Reachable),
            PinJumpStep::Drop
        );
        assert_eq!(
            jump.step("group-1", &loaded, JumpDaemon::Reachable),
            PinJumpStep::Land
        );
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Reachable),
            PinJumpStep::Wait { refetch: true }
        );
        jump.note_snapshot("group-1");
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Reachable),
            PinJumpStep::Wait { refetch: true },
            "pre-jump snapshot proves nothing"
        );
        jump.queue_refetch();
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Reachable),
            PinJumpStep::Wait { refetch: false }
        );
        jump.note_snapshot("other");
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Reachable),
            PinJumpStep::Wait { refetch: false },
            "another thread's snapshot proves nothing"
        );
        jump.note_snapshot("group-1");
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Reachable),
            PinJumpStep::Gone
        );
        assert_eq!(
            jump.step("group-1", absent, JumpDaemon::Offline),
            PinJumpStep::Gone,
            "offline, the loaded transcript is all of it"
        );
    }

    #[test]
    fn formats_relative_and_studio_dates() {
        // v1 palDetailHelpers.test.ts cases (midday UTC
        // stamps; studio date reads the local civil day).
        let now = parse_iso_unix("2026-12-20T17:30:00Z").unwrap_or(0);
        assert_eq!(format_relative_ago("2026-12-20T17:29:40Z", now), "Just now");
        assert_eq!(format_relative_ago("2026-12-20T17:15:00Z", now), "15m ago");
        assert_eq!(format_relative_ago("2026-12-20T13:30:00Z", now), "4h ago");
        assert_eq!(format_relative_ago("2026-12-18T17:30:00Z", now), "2d ago");
        assert_eq!(format_relative_ago("", now), "");
        assert_eq!(format_studio_date(""), "\u{2014}");
        assert_eq!(format_studio_date("not a date"), "\u{2014}");
        let studio = format_studio_date("2026-12-20T12:00:00Z");
        assert!(studio.ends_with(".26"), "{studio}");
        assert_eq!(format_activity_time("", now), "");
        assert!(!format_activity_time("2026-12-20T17:17:00Z", now).is_empty());
        // Offset stamps parse to the same instant.
        assert_eq!(
            parse_iso_unix("2026-12-20T20:30:00+03:00"),
            parse_iso_unix("2026-12-20T17:30:00Z")
        );
    }

    #[test]
    fn groups_activity_into_buckets() {
        // Stamps relative to now so local-day buckets
        // hold in any time zone.
        let now = crate::daemon::now_unix();
        let stamp = |offset: i64| crate::daemon::rfc3339_utc(now + offset);
        let threads = vec![
            child("old", "idle", &stamp(-5 * 86_400)),
            child("yest", "idle", &stamp(-86_400)),
            child("today", "idle", &stamp(0)),
            child("run", "running", &stamp(-60)),
            child("wait", "awaiting-approval", &stamp(-30)),
        ];
        let buckets = group_activity(&threads, now);
        let ids: Vec<&str> = buckets.iter().map(|bucket| bucket.id).collect();
        assert_eq!(ids, ["active", "today", "yesterday", "earlier"]);
        let active: Vec<&str> = buckets[0].items.iter().map(|th| th.id.as_str()).collect();
        assert_eq!(active, ["wait", "run"]);
    }

    #[test]
    fn extracts_approvals_pending_first() {
        // v1 palDetailHelpers.test.ts approval case.
        let pending = vec![json!({
            "id": "app-1", "tool_name": "koko_computer_act",
            "summary": "Click Export button in Figma",
            "input": {"app": "Figma"},
            "created_at": "2026-12-20T17:28:00Z",
        })];
        let entries = vec![
            json!({"role": "approval", "approval": pending[0].clone(), "decision": null}),
            json!({"role": "approval", "approval": {
                "id": "app-2", "tool_name": "web_fetch",
                "summary": "Fetch release assets from GitHub",
                "input": {"url": "https://github.com/efrizalde/koko"},
                "created_at": "2026-12-20T13:00:00Z",
            }, "decision": {"decision": "allow_once"}}),
            json!({"role": "approval", "approval": {
                "id": "app-3", "tool_name": "Bash",
                "summary": "bash: rm -rf dist",
                "input": {"command": "rm -rf dist"},
                "created_at": "2026-12-19T12:00:00Z",
            }, "decision": {"decision": "deny"}}),
            json!({"role": "user", "id": "u1"}),
        ];
        let list = approvals_from(&pending, &entries);
        let got: Vec<(&str, Category, &str, bool)> = list
            .iter()
            .map(|item| {
                (
                    item.id.as_str(),
                    item.category,
                    item.outcome.as_str(),
                    item.pending,
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                ("app-1", Category::Computer, "Waiting for approval", true),
                ("app-2", Category::Web, "Allowed once", false),
                ("app-3", Category::Command, "Denied", false),
            ]
        );
        // Description falls back to input fields, then tool.
        let bare = approvals_from(
            &[
                json!({"id": "a", "tool_name": "mcp__srv__do_thing", "summary": "",
                      "input": {"reason": "because"}, "created_at": ""}),
            ],
            &[],
        );
        assert_eq!(bare[0].description, "because");
        assert_eq!(bare[0].title, "Do thing");
    }

    #[test]
    fn children_fold_drops_archived_and_plain_subagents() {
        let result = json!({"threads": [
            {"id": "a", "title": "Delegated", "status": "running",
             "provider": {"kind": "codex"}, "delegation": {"x": 1},
             "subagent": {"y": 2}, "created_at": "2026-12-20T00:00:00Z",
             "updated_at": "2026-12-20T01:00:00Z"},
            {"id": "b", "title": "Sub", "status": "idle", "subagent": {"y": 2}},
            {"id": "c", "title": "Gone", "status": "archived", "delegation": {"x": 1}},
            {"id": "d", "title": "Plain", "status": "idle"},
        ]});
        let children = parse_children(&result);
        let ids: Vec<&str> = children.iter().map(|th| th.id.as_str()).collect();
        assert_eq!(ids, ["a", "d"]);
        assert_eq!(children[0].provider_kind, "codex");
    }

    #[test]
    fn schedule_match_and_channel_chip() {
        let pal = Pal {
            id: "riri".into(),
            name: "Riri".into(),
            avatar: crate::pals_ui::Avatar::Initial,
            hue: None,
            pinned: false,
            hidden: false,
            status: PalStatus::Active,
            mark: Mark::None,
            created_at: String::new(),
            last_activity_at: String::new(),
            description: String::new(),
            built_in: false,
            canonical_thread_id: Some("t-riri".into()),
            thread_ids: vec!["t-riri".into(), "t-riri-2".into()],
            attention_blocked: false,
            attention_message: String::new(),
            has_attention: false,
            model_ready: true,
            model_label: String::new(),
            draft: String::new(),
            heartbeat: None,
        };
        let row = |id: &str, thread_id: &str| crate::settings::ScheduleRow {
            id: id.into(),
            name: id.into(),
            line: String::new(),
            enabled: true,
            project_id: String::new(),
            raw: json!({"id": id, "thread_id": thread_id}).to_string(),
            last_run_key: String::new(),
            next_run_at: String::new(),
        };
        let schedules = vec![
            row("s1", "t-riri"),
            row("s2", "t-other"),
            row("s3", "t-riri-2"),
        ];
        let matched: Vec<&str> = match_schedules(&schedules, &pal)
            .iter()
            .map(|row| row.id.as_str())
            .collect();
        assert_eq!(matched, ["s1", "s3"]);
    }
    #[test]
    fn pins_fold_sort_event_and_unpin() {
        // v1 messagePins + PinnedSection: transcript
        // order held, newest first painted (rev), four
        // shown before "Show N more".
        let pin = |n: i64| {
            json!({"message_id": format!("m{n}"), "turn_id": format!("t{n}"),
                   "seq": n, "role": "assistant", "preview": format!("Pin {n}"),
                   "pinned_at": "2026-12-20T09:00:00Z"})
        };
        let result = json!({"pins": [pin(3), pin(1), pin(6), pin(2), pin(5), pin(4),
                                     {"preview": "no id drops"}]});
        let pins = parse_pins(&result);
        let ids: Vec<&str> = pins.iter().map(|pin| pin.message_id.as_str()).collect();
        assert_eq!(ids, ["m1", "m2", "m3", "m4", "m5", "m6"]);
        let newest: Vec<&str> = pins
            .iter()
            .rev()
            .take(PINS_SHOWN)
            .map(|pin| pin.message_id.as_str())
            .collect();
        assert_eq!(newest, ["m6", "m5", "m4", "m3"]);
        assert!(parse_pins(&json!({})).is_empty(), "older daemon: no pins");

        let mut detail = Detail::default();
        detail.apply_pins("thread", pins);
        assert_eq!(detail.pins_for("thread").len(), 6);
        assert!(detail.pins_for("other").is_empty());
        // Event for another thread drops; unpin event
        // removes + clears busy; re-pin folds in order.
        detail.unpin_busy.push("m6".into());
        detail.apply_pin_event("other", "m6", On::No, None);
        assert_eq!(detail.pins.len(), 6);
        detail.apply_pin_event("thread", "m6", On::No, None);
        assert_eq!(detail.pins.len(), 5);
        assert!(detail.unpin_busy.is_empty());
        detail.apply_pin_event("thread", "m6", On::Yes, parse_pin(&pin(6)));
        assert_eq!(
            detail.pins.last().map(|pin| pin.message_id.as_str()),
            Some("m6")
        );
        // Failed unpin keeps the row and clears busy.
        detail.unpin_busy.push("m1".into());
        detail.unpin_settled("m1", On::No);
        assert_eq!(detail.pins.len(), 6);
        assert!(detail.unpin_busy.is_empty());
        detail.unpin_settled("m1", On::Yes);
        assert_eq!(detail.pins.len(), 5);

        // Spoken unpin (v1 messagePinSpoken): the
        // press claims busy, a second press sends
        // nothing, failure forgets the line for its
        // toast, success speaks the result past the
        // row leaving.
        let identity = PinIdentity::new("local", "thread", "m2");
        assert!(detail.begin_unpin("thread", "m2"));
        assert!(!detail.begin_unpin("thread", "m2"), "press claimed");
        assert_eq!(
            detail.pin_spoken.spoken_for(&identity, PIN_ANNOUNCER),
            "Unpinning message."
        );
        detail.unpin_settled("m2", On::No);
        assert_eq!(detail.pin_spoken.spoken_for(&identity, PIN_ANNOUNCER), "");
        assert!(detail.begin_unpin("thread", "m2"), "retry after failure");
        detail.unpin_settled("m2", On::Yes);
        assert_eq!(
            detail.pin_spoken.spoken_for(&identity, PIN_ANNOUNCER),
            "Message unpinned."
        );
        assert!(detail.pin_retained.iter().any(|id| id == "m2"));
    }
}

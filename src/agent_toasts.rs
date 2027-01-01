//! Agent event toasts (v1 `shell/agentToasts.ts`, owed in
//! docs/notify-single.md): a turn that finishes or fails, an
//! agent that needs an approval or an answer, or a waiting
//! thread going again, while the reader is not looking at
//! that thread. Finished/failed/resumed toasts last 6s;
//! approval/question toasts stay until answered, resolved
//! elsewhere, or the reader opens that thread. The OS
//! notification posts only while the window is unfocused
//! (v1 `announce`); the in-app toast is skipped when the
//! thread is already on screen.
//!
//! Rules carried from v1: top-level threads this window
//! knows only, nothing for events predating this window,
//! one announcement per event seq per thread, the done
//! toast once per turn, nothing when the daemon
//! `notifications` setting is off, and
//! `notifications_needs_you_only` skips only plain finishes
//! (v1 `agentNoticeModel.ts`). A done announcement quotes
//! the settled turn's last reply (first meaningful line,
//! Markdown stripped, credential shapes scrubbed, v1
//! `notificationQuote.ts`/`doneQuote.ts`); reply text
//! landing a moment after settle is waited for up to 3s,
//! and a newer turn or an archive supersedes it.
//!
//! A delegated child's approval/question is announced on
//! its root thread under the child's name (v1 `rootOf`;
//! the children map is fed from `threads.list` rows), and
//! a summoned card (visual/pick/login/prompt/permission/
//! secret/provision) says what it waits for in v1
//! `waitingLine`'s words, under that same name. Koko's
//! own idle compactions stay silent (v1
//! `IdleCompactionTurns`): their notice row says it.

use std::collections::HashMap;

use serde_json::Value;

/// v1 `DONE_MS`: finished/failed toasts last 6s.
pub const TOAST_SECS: f64 = 6.0;
/// v1 `DONE_REPLY_WAIT_MS`: done quote waits 3s for reply.
pub const DONE_WAIT_SECS: f64 = 3.0;
/// v1 toast stack: newest three visible.
pub const VISIBLE: usize = 3;
/// Generic done body (v1 `DONE_GENERIC_BODY`).
pub const DONE_GENERIC_BODY: &str = "Finished working";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Done,
    Failed,
    Blocked,
    Resumed,
}

/// Notification switches (v1 `AgentNoticePrefs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prefs {
    /// Daemon `notifications` master switch.
    pub enabled: bool,
    /// Daemon `notifications_needs_you_only` switch.
    pub needs_you_only: bool,
}

impl Kind {
    /// v1 `agentNoticeAllowed`: master off silences all;
    /// needs-you-only skips only a plain finish.
    pub fn allowed(self, prefs: Prefs) -> bool {
        prefs.enabled && !(prefs.needs_you_only && self == Kind::Done)
    }
}

/// Caller-resolved gates for one event fold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    /// Top-level thread this window knows.
    pub known: bool,
    /// Prefs allow this kind to announce.
    pub allowed: bool,
}

/// One child thread row (v1 nav `children`): title for
/// the waiting line, parent for the root walk, and
/// whether it is a delegated agent at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child {
    pub title: String,
    pub parent_thread_id: Option<String>,
    pub delegation: bool,
}

/// Child threads by id (v1 nav `children`).
pub type Children = HashMap<String, Child>;

/// The top-level thread a delegated agent works for
/// (v1 `rootOf`): `(root id, child name)`, walking
/// parents through the children map (depth-capped at
/// 8) until a top-level thread is named. `None` for a
/// thread that is not a delegated agent, a parentless
/// chain, or a root this window does not know.
pub fn root_of(
    children: &Children,
    is_top_level: &dyn Fn(&str) -> bool,
    thread_id: &str,
) -> Option<(String, String)> {
    let child = children.get(thread_id)?;
    if !child.delegation {
        return None;
    }
    let name = if child.title.is_empty() {
        "An agent".to_owned()
    } else {
        child.title.clone()
    };
    let mut cursor = child;
    for _ in 0..8 {
        let parent = cursor.parent_thread_id.as_deref()?;
        if is_top_level(parent) {
            return Some((parent.to_owned(), name));
        }
        cursor = children.get(parent)?;
    }
    None
}

/// One parsed daemon thread event this lane cares about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Raw {
    Notice {
        kind: Kind,
        thread_id: String,
        seq: i64,
        at_unix: Option<i64>,
        turn_id: String,
        terminal_message_id: Option<String>,
        approval_id: Option<String>,
        /// Body before the done-quote step (done carries the
        /// generic line until its reply quote lands).
        body: String,
    },
    Reply {
        thread_id: String,
        message_id: String,
        text: String,
        seq: i64,
    },
    TurnStarted {
        thread_id: String,
        seq: i64,
    },
    Archived {
        thread_id: String,
    },
    Resolved {
        thread_id: String,
        approval_id: String,
    },
    /// Koko's idle compaction of a thread (v1
    /// `IdleCompactionTurns`): `started` remembers the
    /// turn so its end announces nothing; a completion
    /// that never becomes a notice (quiet, interrupted)
    /// still forgets it, exactly as v1 `silent` does.
    IdleCompaction {
        turn_id: String,
        started: bool,
    },
}

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// A summoned card's waiting line (v1 `waitingLine` over
/// the koko-client card decoders): the card asks for
/// something — a choice, a pick, a sign-in, a password, a
/// permission, a secret, a provision — and only a real
/// approval says "Needs approval". `None` when the
/// approval is no summoned card (wrong tool, or input
/// the v1 decoder rejects), so it falls through.
fn summoned_line(approval: &Value, agent: &str) -> Option<String> {
    let input = approval.get("input").filter(|v| v.is_object())?;
    let text = |key: &str| s(input, key);
    let maybe = |key: &str| {
        let value = text(key);
        (!value.is_empty()).then_some(value)
    };
    Some(match s(approval, "tool_name").as_str() {
        // `visualAnswerInput`: both ids named strings.
        "koko_visual_answer" => {
            input.get("visual_id")?.as_str()?;
            let title = input.get("title")?.as_str()?;
            format!("{agent} is waiting for your choice in “{title}”")
        }
        // `pickRequestInput`: a known pick kind.
        "koko_request_pick" => {
            let kind = text("kind");
            if ![
                "preview_element",
                "visual_element",
                "file",
                "folder",
                "image",
                "window",
            ]
            .contains(&kind.as_str())
            {
                return None;
            }
            let prompt = text("prompt");
            if prompt.is_empty() {
                format!("{agent} is waiting for you to point to something")
            } else {
                format!("{agent} is waiting for you to point: {prompt}")
            }
        }
        // `loginRequestInput`: a CLI named; service falls
        // back to it.
        "koko_request_login" => {
            let cli = maybe("cli")?;
            let service = maybe("service").unwrap_or(cli);
            format!("{agent} is waiting for you to sign in to {service}")
        }
        // `promptRequestInput` + `passwordPurpose` (a
        // confirm is always the host-key trust) +
        // `promptWant`.
        "koko_askpass" => {
            let host = maybe("host");
            let named = text("purpose");
            let purpose = if input.get("confirm").and_then(Value::as_bool) == Some(true) {
                "ssh_host_key"
            } else if [
                "sudo",
                "ssh_passphrase",
                "ssh_host_key",
                "git_username",
                "git_password",
                "web_password",
                "web_code",
            ]
            .contains(&named.as_str())
            {
                named.as_str()
            } else {
                "other"
            };
            let want = match purpose {
                "sudo" => "your Mac password".to_owned(),
                "ssh_passphrase" => "your SSH key passphrase".to_owned(),
                "ssh_host_key" => {
                    format!("you to trust {}", host.as_deref().unwrap_or("a server"))
                }
                "git_username" | "git_password" => format!(
                    "you to sign in to {}",
                    host.as_deref().unwrap_or("the git server")
                ),
                "web_password" => {
                    format!("your password for {}", host.as_deref().unwrap_or("a page"))
                }
                "web_code" => {
                    format!("your code for {}", host.as_deref().unwrap_or("a page"))
                }
                _ => "an answer to a command’s prompt".to_owned(),
            };
            format!("{agent} is waiting for {want}")
        }
        // `permissionRequestInput` + `permissionPane`
        // verb (unknown panes read as words).
        "koko_request_permission" => {
            let pane = maybe("pane")?;
            let app = maybe("app").unwrap_or_else(|| "This app".into());
            let verb = match pane.as_str() {
                "camera" => "use the camera".to_owned(),
                "microphone" => "use the microphone".to_owned(),
                "screen_recording" => "record the screen".to_owned(),
                "accessibility" => "control your Mac".to_owned(),
                "local_network" => "find devices on your network".to_owned(),
                "full_disk_access" => "read all your files".to_owned(),
                "notifications" => "send notifications".to_owned(),
                "location" => "use your location".to_owned(),
                other => format!("use {}", other.replace('_', " ")),
            };
            format!("{agent} is waiting for you to let {app} {verb}")
        }
        // `secretRequestInput`: env key named, label
        // falls back to it. The value never rides here.
        "koko_request_secret" => {
            let env_key = maybe("env_key")?;
            let label = maybe("label").unwrap_or(env_key);
            format!("{agent} is waiting for {label}")
        }
        // `provisionCardInput`: a plan naming its project
        // (and, to say the line, its target).
        "koko_project_provision" => {
            let plan = input.get("plan").filter(|v| v.is_object())?;
            let project = plan.get("project_name")?.as_str()?;
            let target = plan.pointer("/target/name")?.as_str()?;
            format!("{agent} is waiting for you to add {project} to {target}")
        }
        _ => return None,
    })
}

/// Approval/question body (v1 `waitingLine`/`questionLine`):
/// a summoned card says what it waits for, a question
/// names itself, a real approval says "Needs approval:
/// …". `agent` is the harness short name — or a delegated
/// child's own name, so its card speaks under it.
fn blocked_body(event: &Value, agent: &str) -> String {
    let approval = event.get("approval").cloned().unwrap_or(Value::Null);
    let summary = s(&approval, "summary");
    let tool = s(&approval, "tool_name");
    // v1: `approval_requested` reads `waitingLine`
    // (summoned first); `user_input_requested` is always
    // the question line.
    if s(event, "kind") != "user_input_requested"
        && let Some(line) = summoned_line(&approval, agent)
    {
        return line;
    }
    if s(event, "kind") == "user_input_requested"
        || [
            "AskUserQuestion",
            "request_user_input",
            "opencode_question",
            "cursor_ask_question",
            "mcp_elicitation",
            "ui_select",
            "ui_confirm",
            "ui_input",
            "ui_editor",
        ]
        .contains(&tool.as_str())
    {
        let asked = approval
            .pointer("/questions/0/question")
            .and_then(Value::as_str)
            .map(|q| {
                q.trim()
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            })
            .filter(|q| !q.is_empty());
        let text = match asked {
            Some(q) if q.chars().count() > 120 => {
                format!("{}…", q.chars().take(119).collect::<String>())
            }
            Some(q) => q,
            None if !summary.trim().is_empty()
                && summary.trim() != tool
                && summary.trim() != "Answer the agent's questions" =>
            {
                summary.trim().to_owned()
            }
            None => String::new(),
        };
        if text.is_empty() {
            format!("{agent} is waiting for your answers")
        } else {
            format!("{agent} is waiting for your answer: {text}")
        }
    } else {
        // v1 prints the summary verbatim, untrimmed, and
        // never substitutes the tool name for an empty one.
        format!("Needs approval: {summary}")
    }
}

/// What a failed-turn toast says (v1 `failureLine`): the
/// `describeTurnFailure` headline when the daemon named a
/// cause (a usage limit reads "Claude Code reached its
/// usage limit", never the raw provider error), else the
/// agent's own text.
fn failure_line(event: &Value, provider_kind: &str) -> String {
    let word = |v: &Value, key: &str| {
        v.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    let problem =
        event
            .get("problem")
            .filter(|p| p.is_object())
            .map(|p| crate::transcript::TurnProblem {
                kind: word(p, "kind").unwrap_or_default(),
                subject: word(p, "subject"),
                title: word(p, "title"),
                hint: word(p, "hint"),
                detail: word(p, "detail"),
                // Toast paints the headline only.
                action: None,
            });
    match problem {
        Some(problem) => {
            crate::transcript::TurnFailure {
                error: s(event, "error"),
                problem: Some(problem),
            }
            .view(provider_kind)
            .0
        }
        None => format!("Failed: {}", s(event, "error")),
    }
}

/// Parse one daemon `event` payload; `None` for kinds this
/// lane does not announce or track. `agent` names the
/// harness for waiting lines and `provider_kind` is its
/// wire kind for failure headlines (both resolved by the
/// caller once the thread is known; unknown threads pass
/// "The agent"/"" and are dropped before delivery).
pub fn parse(event: &Value, agent: &str, provider_kind: &str) -> Option<Raw> {
    let kind = s(event, "kind");
    let thread_id = s(event, "thread_id");
    if thread_id.is_empty() {
        return None;
    }
    let seq = event.get("seq").and_then(Value::as_i64).unwrap_or(0);
    match kind.as_str() {
        "assistant_message_completed" => {
            // Root replies only (v1 origin check).
            if event.pointer("/origin/kind").and_then(Value::as_str) != Some("root") {
                return None;
            }
            Some(Raw::Reply {
                thread_id,
                message_id: s(event, "message_id"),
                text: s(event, "text"),
                seq,
            })
        }
        "turn_started" => Some(Raw::TurnStarted { thread_id, seq }),
        "thread_archived" => Some(Raw::Archived { thread_id }),
        "approval_resolved" => Some(Raw::Resolved {
            thread_id,
            approval_id: s(event, "approval_id"),
        }),
        "idle_compaction_started" => Some(Raw::IdleCompaction {
            turn_id: s(event, "turn_id"),
            started: true,
        }),
        "turn_failed"
        | "approval_requested"
        | "user_input_requested"
        | "turn_completed"
        | "account_wait_ended" => {
            let (kind, body) = match kind.as_str() {
                "turn_failed" => (Kind::Failed, failure_line(event, provider_kind)),
                "approval_requested" => (Kind::Blocked, blocked_body(event, agent)),
                "user_input_requested" => (Kind::Blocked, blocked_body(event, agent)),
                "turn_completed" => {
                    if s(event, "stop_reason") != "completed"
                        || event.get("quiet").and_then(Value::as_bool) == Some(true)
                    {
                        return Some(Raw::IdleCompaction {
                            turn_id: s(event, "turn_id"),
                            started: false,
                        });
                    }
                    (Kind::Done, DONE_GENERIC_BODY.to_owned())
                }
                _ => {
                    if event.get("cancelled").and_then(Value::as_bool) == Some(true) {
                        return None;
                    }
                    (Kind::Resumed, s(event, "text"))
                }
            };
            Some(Raw::Notice {
                kind,
                thread_id,
                seq,
                at_unix: crate::features::parse_iso_unix(&s(event, "at")),
                turn_id: s(event, "turn_id"),
                terminal_message_id: {
                    let id = s(event, "terminal_message_id");
                    (!id.is_empty()).then_some(id)
                },
                approval_id: if kind == Kind::Blocked {
                    let id = event
                        .pointer("/approval/id")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    (!id.is_empty()).then(|| id.to_owned())
                } else {
                    None
                },
                body,
            })
        }
        _ => None,
    }
}

/// First meaningful line of a Markdown reply as plain text,
/// cut to 140 chars (v1 `firstLineQuote`, char-counted
/// here where v1 counts graphemes). `None` when nothing
/// readable remains (empty, code only, rules only).
pub fn first_line_quote(markdown: &str) -> Option<String> {
    let mut fence: Option<(char, usize)> = None;
    for raw in markdown.lines() {
        let trimmed = raw.trim_start();
        let indent = raw.len() - trimmed.len();
        if let Some((mark, width)) = fence {
            let run = trimmed.chars().take_while(|c| *c == mark).count();
            if run >= width && trimmed[run..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        if indent <= 3 {
            for mark in ['`', '~'] {
                let run = trimmed.chars().take_while(|c| *c == mark).count();
                if run >= 3 {
                    fence = Some((mark, run));
                }
            }
            if fence.is_some() {
                continue;
            }
        }
        let Some(block) = block_text(trimmed) else {
            continue;
        };
        let line = inline_text(&block)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if line.is_empty() {
            continue;
        }
        return Some(truncate_quote(&scrub_secrets(&line), 140));
    }
    None
}

fn block_text(line: &str) -> Option<String> {
    let mut text = line;
    loop {
        let before = text;
        text = text.trim_start();
        if let Some(rest) = text.strip_prefix('>') {
            text = rest;
        }
        if before == text {
            break;
        }
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    let rule = |mark: char| compact.chars().count() >= 3 && compact.chars().all(|c| c == mark);
    if rule('-') || rule('*') || rule('_') || rule('=') {
        return None;
    }
    if compact.contains('-') && compact.chars().all(|c| c == '|' || c == '-' || c == ':') {
        return None;
    }
    let hashes = text.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&hashes)
        && text[hashes..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ' || c == '\t')
    {
        text = text[hashes..].trim_end_matches(['#', ' ']);
    }
    text = text.trim_start();
    for bullet in ["- ", "* ", "+ "] {
        if let Some(rest) = text.strip_prefix(bullet) {
            text = rest;
            break;
        }
    }
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    if (1..=9).contains(&digits)
        && (text[digits..].starts_with(". ") || text[digits..].starts_with(") "))
    {
        text = &text[digits + 2..];
    }
    text = text.trim_start();
    for task in ["[ ] ", "[x] ", "[X] "] {
        if let Some(rest) = text.strip_prefix(task) {
            text = rest;
            break;
        }
    }
    Some(text.to_owned())
}

fn inline_text(line: &str) -> String {
    let mut text = line.replace('|', " ");
    // Links/images keep their label; code spans keep content.
    for _ in 0..4 {
        let next = strip_link(&text);
        if next == text {
            break;
        }
        text = next;
    }
    text = text.replace("``", "").replace('`', "");
    for mark in ["**", "__", "~~", "*"] {
        text = text.replace(mark, "");
    }
    // HTML tags go, their text stays.
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<'
            && chars
                .peek()
                .is_some_and(|n| n.is_ascii_alphabetic() || *n == '/')
        {
            for n in chars.by_ref() {
                if n == '>' {
                    break;
                }
            }
        } else if c == '\\' {
            if let Some(n) = chars.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn strip_link(text: &str) -> String {
    let Some(open) = text.find('[') else {
        return text.to_owned();
    };
    let Some(close_rel) = text[open..].find("](") else {
        return text.to_owned();
    };
    let label = &text[open + 1..open + close_rel];
    let rest = &text[open + close_rel + 2..];
    let Some(end) = rest.find(')') else {
        return text.to_owned();
    };
    let start = if open > 0 && text.as_bytes()[open - 1] == b'!' {
        open - 1
    } else {
        open
    };
    format!("{}{label}{}", &text[..start], &rest[end + 1..])
}

/// Well-known credential shapes replaced with "…" before a
/// quote reaches a toast/OS notification (v1
/// `scrubSecrets`, same narrow prefixes).
fn scrub_secrets(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_inclusive(char::is_whitespace) {
        let core = word.trim();
        let secret = ["sk-", "ghp_", "github_pat_", "AKIA", "xox", "AIza"]
            .iter()
            .any(|prefix| {
                core.starts_with(prefix)
                    && core.len() >= prefix.len() + 12
                    && core
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            });
        if secret {
            out.push_str(&word.replace(core, "…"));
        } else {
            out.push_str(word);
        }
    }
    out
}

fn truncate_quote(text: &str, cap: usize) -> String {
    if text.chars().count() <= cap {
        return text.to_owned();
    }
    let head: String = text.chars().take(cap).collect();
    // Last sentence end in the second half wins, no ellipsis.
    let bytes: Vec<char> = head.chars().collect();
    let mut sentence = None;
    for (i, ch) in bytes.iter().enumerate() {
        if !matches!(ch, '.' | '!' | '?' | '…') {
            continue;
        }
        if *ch == '.'
            && i > 0
            && bytes[i - 1].is_ascii_digit()
            && bytes.get(i + 1).is_some_and(char::is_ascii_digit)
        {
            continue;
        }
        let next = bytes.get(i + 1);
        if next.is_none_or(|n| matches!(n, ' ' | '"' | '\'' | ')' | ']')) {
            sentence = Some(i + 1);
        }
    }
    if let Some(end) = sentence
        && end * 2 >= cap
    {
        return bytes[..end]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_owned();
    }
    let cut = match head.rfind(' ') {
        Some(space) if head[..space].chars().count() * 2 >= cap => &head[..space],
        _ => &head,
    };
    format!("{}…", cut.trim_end_matches([' ', ',', ';', ':', '—', '-']))
}

/// One visible toast card.
#[derive(Debug, Clone, PartialEq)]
pub struct Toast {
    pub id: String,
    pub thread_id: String,
    pub title: String,
    pub body: String,
    pub kind: Kind,
    pub approval_id: Option<String>,
    /// Seconds left; `None` stays until dismissed (blocked).
    pub remaining: Option<f64>,
}

/// A done announcement waiting for its reply text.
#[derive(Debug, Clone, PartialEq)]
struct PendingDone {
    thread_id: String,
    seq: i64,
    turn_id: String,
    terminal_message_id: Option<String>,
    turn_start_seq: i64,
    remaining: f64,
}

/// What the caller should deliver now: title is resolved by
/// the caller (thread list), body is final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub kind: Kind,
    pub thread_id: String,
    /// Root thread a delegated child's blocked notice is
    /// titled/viewed under (v1 `rootOf`); `None` for a
    /// top-level thread's own notice. The caller stamps
    /// it; `thread_id` stays the child's (toast open,
    /// OS group and resolution all key on it in v1).
    pub root_thread_id: Option<String>,
    pub seq: i64,
    pub approval_id: Option<String>,
    pub body: String,
}

#[derive(Debug, Default)]
pub struct Toasts {
    /// Window start (unix secs); earlier events never announce.
    pub started_unix: i64,
    announced: HashMap<String, i64>,
    finished: HashMap<String, String>,
    last_reply: HashMap<String, (String, String, i64)>,
    turn_start_seq: HashMap<String, i64>,
    pending: Vec<PendingDone>,
    /// Idle-compaction turns awaiting their end, oldest
    /// first (v1 `IdleCompactionTurns`, capped at 64).
    idle_turns: Vec<String>,
    pub visible: Vec<Toast>,
    /// Pointer over a painted card (v1 `hovered`): the
    /// whole stack's timers pause, remaining preserved.
    pub hovered: bool,
}

impl Toasts {
    /// This turn is a remembered idle compaction (v1
    /// `IdleCompactionTurns`): its end is not news, so
    /// the caller leaves no unread mark for it either
    /// (v1 `nav/live.ts` runs the same check before its
    /// unread fold). Asked before `apply`, which
    /// forgets the turn as it silences the notice.
    pub fn idle_turn(&self, turn_id: &str) -> bool {
        !turn_id.is_empty() && self.idle_turns.iter().any(|t| t == turn_id)
    }

    /// Fold one raw event. `known` = top-level thread this
    /// window knows; `allowed` = prefs gate for its kind.
    /// Returns deliveries to paint/post now (done may wait).
    pub fn apply(&mut self, raw: Raw, gate: Gate) -> Vec<Delivery> {
        match raw {
            Raw::Reply {
                thread_id,
                message_id,
                text,
                seq,
            } => {
                self.last_reply
                    .insert(thread_id.clone(), (message_id.clone(), text.clone(), seq));
                let Some(at) = self.pending.iter().position(|p| {
                    p.thread_id == thread_id
                        && match &p.terminal_message_id {
                            Some(id) => *id == message_id,
                            None => seq > p.turn_start_seq,
                        }
                }) else {
                    return Vec::new();
                };
                let pending = self.pending.remove(at);
                vec![Delivery {
                    kind: Kind::Done,
                    thread_id,
                    root_thread_id: None,
                    seq: pending.seq,
                    approval_id: None,
                    body: first_line_quote(&text).unwrap_or_else(|| DONE_GENERIC_BODY.into()),
                }]
            }
            Raw::TurnStarted { thread_id, seq } => {
                self.turn_start_seq.insert(thread_id.clone(), seq);
                self.pending.retain(|p| p.thread_id != thread_id);
                Vec::new()
            }
            Raw::Archived { thread_id } => {
                self.pending.retain(|p| p.thread_id != thread_id);
                Vec::new()
            }
            Raw::Resolved {
                thread_id,
                approval_id,
            } => {
                self.visible.retain(|t| {
                    !(t.thread_id == thread_id
                        && t.approval_id.as_deref() == Some(approval_id.as_str()))
                });
                self.clear_hover_if_empty();
                Vec::new()
            }
            Raw::IdleCompaction { turn_id, started } => {
                if started {
                    if !turn_id.is_empty() && !self.idle_turns.contains(&turn_id) {
                        self.idle_turns.push(turn_id);
                        if self.idle_turns.len() > 64 {
                            self.idle_turns.remove(0);
                        }
                    }
                } else {
                    self.idle_turns.retain(|t| t != &turn_id);
                }
                Vec::new()
            }
            Raw::Notice {
                kind,
                thread_id,
                seq,
                at_unix,
                turn_id,
                terminal_message_id,
                approval_id,
                body,
            } => {
                // An idle compaction's end is not news (v1
                // `silent`, before every other gate): no
                // toast, and the turn is forgotten either way.
                if matches!(kind, Kind::Done | Kind::Failed)
                    && let Some(at) = self.idle_turns.iter().position(|t| t == &turn_id)
                {
                    self.idle_turns.remove(at);
                    return Vec::new();
                }
                if !gate.known || !gate.allowed {
                    return Vec::new();
                }
                if at_unix.is_some_and(|at| at < self.started_unix) {
                    return Vec::new();
                }
                if seq <= *self.announced.get(&thread_id).unwrap_or(&0) {
                    return Vec::new();
                }
                self.announced.insert(thread_id.clone(), seq);
                if kind == Kind::Done {
                    if !turn_id.is_empty() && self.finished.get(&thread_id) == Some(&turn_id) {
                        return Vec::new();
                    }
                    if !turn_id.is_empty() {
                        self.finished.insert(thread_id.clone(), turn_id.clone());
                    }
                    let turn_start_seq = *self.turn_start_seq.get(&thread_id).unwrap_or(&-1);
                    let seen = self
                        .last_reply
                        .get(&thread_id)
                        .and_then(|(id, text, rseq)| {
                            let matches = match &terminal_message_id {
                                Some(want) => want == id,
                                None => *rseq > turn_start_seq,
                            };
                            matches.then(|| text.clone())
                        });
                    if let Some(text) = seen {
                        return vec![Delivery {
                            kind,
                            thread_id,
                            root_thread_id: None,
                            seq,
                            approval_id: None,
                            body: first_line_quote(&text)
                                .unwrap_or_else(|| DONE_GENERIC_BODY.into()),
                        }];
                    }
                    self.pending.retain(|p| p.thread_id != thread_id);
                    self.pending.push(PendingDone {
                        thread_id,
                        seq,
                        turn_id,
                        terminal_message_id,
                        turn_start_seq,
                        remaining: DONE_WAIT_SECS,
                    });
                    return Vec::new();
                }
                vec![Delivery {
                    kind,
                    thread_id,
                    root_thread_id: None,
                    seq,
                    approval_id,
                    body,
                }]
            }
        }
    }

    /// Paint one delivery as a toast (caller already gated
    /// viewing/focus for the OS post). Same-id replaces.
    pub fn show(&mut self, delivery: &Delivery, title: String) {
        let id = match &delivery.approval_id {
            Some(approval) => format!("agent-input:{approval}"),
            None => format!("agent:{}:{}", delivery.thread_id, delivery.seq),
        };
        self.visible.retain(|t| t.id != id);
        self.visible.push(Toast {
            id,
            thread_id: delivery.thread_id.clone(),
            title,
            body: delivery.body.clone(),
            kind: delivery.kind,
            approval_id: delivery.approval_id.clone(),
            remaining: (delivery.kind != Kind::Blocked).then_some(TOAST_SECS),
        });
    }

    /// Paint one terminal notice as a toast (v1
    /// `toast(title, {description, duration: 6000,
    /// action: Open terminal})`): same stack, 6s.
    /// `thread_id` is the Open target's thread; the
    /// terminal id rides the toast id.
    pub fn show_terminal(&mut self, notice: &crate::terminal::Notice, seq: u64) {
        let id = format!("terminal:{}:{seq}", notice.terminal_id);
        self.visible.retain(|t| t.id != id);
        self.visible.push(Toast {
            id,
            thread_id: notice.thread_id.clone().unwrap_or_default(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            kind: Kind::Done,
            approval_id: None,
            remaining: Some(TOAST_SECS),
        });
    }

    /// Paint one snooze-deadline reminder (v1
    /// `toast("Snooze ended: {title}", {duration:
    /// 8000, action: Open})`): same stack, 8s, the
    /// wake marker rides the toast id so one snooze
    /// paints at most once. No body line, like v1.
    pub fn show_snooze_wake(&mut self, thread_id: &str, title: &str, woke_at: &str) {
        let id = format!("snooze-woke:{thread_id}:{woke_at}");
        self.visible.retain(|t| t.id != id);
        self.visible.push(Toast {
            id,
            thread_id: thread_id.to_owned(),
            title: format!(
                "Snooze ended: {}",
                if title.trim().is_empty() {
                    "Untitled"
                } else {
                    title
                }
            ),
            body: String::new(),
            kind: Kind::Done,
            approval_id: None,
            remaining: Some(8.0),
        });
    }

    pub fn dismiss(&mut self, id: &str) {
        self.visible.retain(|t| t.id != id);
        self.clear_hover_if_empty();
    }

    /// v1 `remove`: an empty stack is not hovered, so a
    /// toast arriving under a still pointer ages until
    /// its card reports the enter.
    fn clear_hover_if_empty(&mut self) {
        if self.visible.is_empty() {
            self.hovered = false;
        }
    }

    /// Reader opened the thread: its waiting toasts go
    /// (v1 clearViewed). Returns whether any were up.
    pub fn viewed(&mut self, thread_id: &str) -> bool {
        let before = self.visible.len();
        self.visible
            .retain(|t| !(t.thread_id == thread_id && t.kind == Kind::Blocked));
        self.clear_hover_if_empty();
        self.visible.len() != before
    }

    /// Advance timers by `dt` frame seconds; expired done
    /// waits deliver the generic body. Returns deliveries.
    /// Painted-toast timers run only for the newest
    /// [`VISIBLE`] while the window is visible and the
    /// stack is not hovered (v1 `reconcile`:
    /// `paused = hovered || hidden`, unshown toasts keep
    /// their full duration, remaining preserved across
    /// the pause); the done-quote wait is not a painted
    /// toast and always runs.
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn tick(&mut self, dt: f64, window_visible: bool) -> Vec<Delivery> {
        if dt <= 0.0 {
            return Vec::new();
        }
        if window_visible && !self.hovered {
            let shown_from = self.visible.len().saturating_sub(VISIBLE);
            for toast in &mut self.visible[shown_from..] {
                if let Some(left) = &mut toast.remaining {
                    *left -= dt;
                }
            }
        }
        self.visible
            .retain(|t| t.remaining.is_none_or(|left| left > 0.0));
        self.clear_hover_if_empty();
        let mut out = Vec::new();
        let mut keep = Vec::new();
        for mut pending in std::mem::take(&mut self.pending) {
            pending.remaining -= dt;
            if pending.remaining <= 0.0 {
                out.push(Delivery {
                    kind: Kind::Done,
                    thread_id: pending.thread_id,
                    root_thread_id: None,
                    seq: pending.seq,
                    approval_id: None,
                    body: DONE_GENERIC_BODY.into(),
                });
            } else {
                keep.push(pending);
            }
        }
        self.pending = keep;
        out
    }

    pub fn needs_tick(&self) -> bool {
        !self.pending.is_empty() || self.visible.iter().any(|t| t.remaining.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn notice(kind: Kind, seq: i64) -> Raw {
        Raw::Notice {
            kind,
            thread_id: "t1".into(),
            seq,
            at_unix: Some(2_000),
            turn_id: "turn1".into(),
            terminal_message_id: None,
            approval_id: None,
            body: "body".into(),
        }
    }

    #[test]
    fn prefs_gate_matches_v1() {
        assert!(!Kind::Done.allowed(Prefs {
            enabled: false,
            needs_you_only: false
        }));
        assert!(!Kind::Blocked.allowed(Prefs {
            enabled: false,
            needs_you_only: false
        }));
        assert!(!Kind::Done.allowed(Prefs {
            enabled: true,
            needs_you_only: true
        }));
        assert!(Kind::Failed.allowed(Prefs {
            enabled: true,
            needs_you_only: true
        }));
        assert!(Kind::Blocked.allowed(Prefs {
            enabled: true,
            needs_you_only: true
        }));
        assert!(Kind::Resumed.allowed(Prefs {
            enabled: true,
            needs_you_only: true
        }));
        assert!(Kind::Done.allowed(Prefs {
            enabled: true,
            needs_you_only: false
        }));
    }

    #[test]
    fn replay_and_unknown_and_old_events_never_announce() {
        let mut toasts = Toasts {
            started_unix: 1_000,
            ..Toasts::default()
        };
        assert_eq!(
            toasts
                .apply(
                    notice(Kind::Failed, 5),
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .len(),
            1
        );
        // Same/older seq: replay.
        assert!(
            toasts
                .apply(
                    notice(Kind::Failed, 5),
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        assert!(
            toasts
                .apply(
                    notice(Kind::Failed, 4),
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        // Unknown (child) thread.
        assert!(
            toasts
                .apply(
                    notice(Kind::Failed, 6),
                    Gate {
                        known: false,
                        allowed: true
                    }
                )
                .is_empty()
        );
        // Predates the window.
        let mut old = notice(Kind::Failed, 7);
        if let Raw::Notice { at_unix, .. } = &mut old {
            *at_unix = Some(500);
        }
        assert!(
            toasts
                .apply(
                    old,
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
    }

    #[test]
    fn done_quotes_reply_once_per_turn_and_waits_for_late_text() {
        let mut toasts = Toasts {
            started_unix: 1_000,
            ..Toasts::default()
        };
        toasts.apply(
            Raw::TurnStarted {
                thread_id: "t1".into(),
                seq: 1,
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        // Reply before settle: quoted at once.
        toasts.apply(
            Raw::Reply {
                thread_id: "t1".into(),
                message_id: "m1".into(),
                text: "## Fixed the **login** bug.\nDetails follow.".into(),
                seq: 2,
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        let out = toasts.apply(
            notice(Kind::Done, 3),
            Gate {
                known: true,
                allowed: true,
            },
        );
        assert_eq!(out[0].body, "Fixed the login bug.");
        // Same turn again (new seq): once per turn.
        assert!(
            toasts
                .apply(
                    notice(Kind::Done, 4),
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        // Next turn, reply lands after settle: waits, then quotes.
        toasts.apply(
            Raw::TurnStarted {
                thread_id: "t1".into(),
                seq: 5,
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        let mut done = notice(Kind::Done, 6);
        if let Raw::Notice { turn_id, .. } = &mut done {
            *turn_id = "turn2".into();
        }
        assert!(
            toasts
                .apply(
                    done,
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        let out = toasts.apply(
            Raw::Reply {
                thread_id: "t1".into(),
                message_id: "m2".into(),
                text: "- Shipped it".into(),
                seq: 7,
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        assert_eq!(out[0].body, "Shipped it");
    }

    #[test]
    fn done_wait_expires_generic_and_new_turn_supersedes() {
        let mut toasts = Toasts {
            started_unix: 1_000,
            ..Toasts::default()
        };
        assert!(
            toasts
                .apply(
                    notice(Kind::Done, 1),
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        assert!(toasts.tick(2.0, true).is_empty());
        let out = toasts.tick(1.5, true);
        assert_eq!(out[0].body, DONE_GENERIC_BODY);
        // Superseded by a newer turn: nothing ever delivers.
        let mut done = notice(Kind::Done, 2);
        if let Raw::Notice { turn_id, .. } = &mut done {
            *turn_id = "turn2".into();
        }
        assert!(
            toasts
                .apply(
                    done,
                    Gate {
                        known: true,
                        allowed: true
                    }
                )
                .is_empty()
        );
        toasts.apply(
            Raw::TurnStarted {
                thread_id: "t1".into(),
                seq: 3,
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        assert!(toasts.tick(10.0, true).is_empty());
    }

    #[test]
    fn blocked_toast_stays_until_resolved_or_viewed() {
        let mut toasts = Toasts::default();
        let delivery = Delivery {
            kind: Kind::Blocked,
            thread_id: "t1".into(),
            root_thread_id: None,
            seq: 1,
            approval_id: Some("a1".into()),
            body: "Needs approval: run tests".into(),
        };
        toasts.show(&delivery, "Fix login".into());
        toasts.tick(60.0, true);
        assert_eq!(toasts.visible.len(), 1, "blocked never times out");
        toasts.apply(
            Raw::Resolved {
                thread_id: "t1".into(),
                approval_id: "a1".into(),
            },
            Gate {
                known: true,
                allowed: true,
            },
        );
        assert!(toasts.visible.is_empty());
        toasts.show(&delivery, "Fix login".into());
        assert!(toasts.viewed("t1"));
        assert!(toasts.visible.is_empty());
        // Timed toast expires at 6s.
        let done = Delivery {
            kind: Kind::Done,
            approval_id: None,
            ..delivery
        };
        toasts.show(&done, "Fix login".into());
        toasts.tick(5.0, true);
        assert_eq!(toasts.visible.len(), 1);
        toasts.tick(1.5, true);
        assert!(toasts.visible.is_empty());
    }

    #[test]
    fn toast_timers_pause_hidden_and_unshown() {
        let mut toasts = Toasts::default();
        let notice = crate::terminal::Notice {
            terminal_id: "term-1".into(),
            thread_id: Some("t1".into()),
            title: "Terminal".into(),
            body: "Command finished.".into(),
        };
        for seq in 1..=4 {
            toasts.show_terminal(&notice, seq);
        }
        // Hidden window: nothing ages (v1 reconcile).
        toasts.tick(60.0, false);
        assert_eq!(toasts.visible.len(), 4);
        // Visible: only the newest three shown age out;
        // the unshown oldest keeps its full duration.
        toasts.tick(6.5, true);
        assert_eq!(toasts.visible.len(), 1);
        assert_eq!(toasts.visible[0].id, "terminal:term-1:1");
        toasts.tick(6.5, true);
        assert!(toasts.visible.is_empty());
    }

    #[test]
    fn toast_timers_pause_while_stack_hovered() {
        let mut toasts = Toasts::default();
        let notice = crate::terminal::Notice {
            terminal_id: "term-1".into(),
            thread_id: Some("t1".into()),
            title: "Terminal".into(),
            body: "Command finished.".into(),
        };
        toasts.show_terminal(&notice, 1);
        // Ages 4s, then the pointer lands: remaining is
        // preserved however long the hover lasts (v1
        // reconcile `paused = hovered || hidden`).
        toasts.tick(4.0, true);
        toasts.hovered = true;
        toasts.tick(60.0, true);
        assert_eq!(toasts.visible.len(), 1);
        // Leaving resumes from the preserved 2s, not 6s.
        toasts.hovered = false;
        toasts.tick(1.5, true);
        assert_eq!(toasts.visible.len(), 1);
        toasts.tick(1.0, true);
        assert!(toasts.visible.is_empty());
        // An emptied stack drops the hover (v1 remove),
        // so the next toast is not born paused.
        toasts.show_terminal(&notice, 2);
        toasts.hovered = true;
        let id = toasts.visible[0].id.clone();
        toasts.dismiss(&id);
        assert!(!toasts.hovered);
    }

    #[test]
    fn root_of_walks_delegated_parents_to_top_level() {
        let child = |title: &str, parent: Option<&str>, delegation: bool| Child {
            title: title.into(),
            parent_thread_id: parent.map(str::to_owned),
            delegation,
        };
        let children: Children = [
            // Delegated grandchild under a delegated child.
            ("gc".into(), child("Parser audit", Some("c"), true)),
            ("c".into(), child("Coordinator", Some("root"), true)),
            // Native subagent: never announced (v1 check).
            ("sub".into(), child("Explore", Some("root"), false)),
            // Delegated but parentless / root unknown.
            ("orphan".into(), child("", None, true)),
            ("lost".into(), child("Lost", Some("gone"), true)),
            // Untitled delegated child of the root.
            ("anon".into(), child("", Some("root"), true)),
        ]
        .into_iter()
        .collect();
        let top = |id: &str| id == "root";
        assert_eq!(
            root_of(&children, &top, "gc"),
            Some(("root".into(), "Parser audit".into()))
        );
        assert_eq!(
            root_of(&children, &top, "anon"),
            Some(("root".into(), "An agent".into()))
        );
        assert_eq!(root_of(&children, &top, "sub"), None);
        assert_eq!(root_of(&children, &top, "orphan"), None);
        assert_eq!(root_of(&children, &top, "lost"), None);
        assert_eq!(root_of(&children, &top, "root"), None);
    }

    #[test]
    fn parse_kinds_and_bodies() {
        let failed = parse(
            &json!({"kind":"turn_failed","thread_id":"t1","seq":1,"error":"boom"}),
            "Claude",
            "claude-code",
        )
        .unwrap();
        assert!(
            matches!(failed, Raw::Notice { kind: Kind::Failed, ref body, .. } if body == "Failed: boom")
        );
        // A named cause headlines in v1's words, not the
        // raw provider error (v1 `failureLine`).
        let limited = parse(
            &json!({"kind":"turn_failed","thread_id":"t1","seq":9,
                    "error":"Claude AI usage limit reached|1767225600",
                    "problem":{"kind":"permission","subject":"rate_limit",
                               "hint":"Your limit resets at 2026-11-22 11:00 UTC. Switch to another account or model, or send your message again then."}}),
            "Claude", "claude-code",
        )
        .unwrap();
        assert!(
            matches!(limited, Raw::Notice { kind: Kind::Failed, ref body, .. }
            if body == "Claude Code reached its usage limit")
        );
        let approval = parse(
            &json!({"kind":"approval_requested","thread_id":"t1","seq":2,
                    "approval":{"id":"a1","tool_name":"Bash","summary":"Run cargo test"}}),
            "Claude",
            "claude-code",
        )
        .unwrap();
        assert!(
            matches!(approval, Raw::Notice { kind: Kind::Blocked, ref body, ref approval_id, .. }
            if body == "Needs approval: Run cargo test" && approval_id.as_deref() == Some("a1"))
        );
        let question = parse(
            &json!({"kind":"user_input_requested","thread_id":"t1","seq":3,
                    "approval":{"id":"a2","tool_name":"AskUserQuestion","summary":"AskUserQuestion",
                                "questions":[{"question":"Which port?\nMore"}]}}),
            "Claude",
            "claude-code",
        )
        .unwrap();
        assert!(matches!(question, Raw::Notice { ref body, .. }
            if body == "Claude is waiting for your answer: Which port?"));
        // Quiet / non-completed / cancelled never announce.
        // A quiet/interrupted completion is no notice, but
        // still folds so an idle-compaction turn is
        // forgotten (v1 `silent`).
        for event in [
            json!({"kind":"turn_completed","thread_id":"t1","turn_id":"x","stop_reason":"completed","quiet":true}),
            json!({"kind":"turn_completed","thread_id":"t1","turn_id":"x","stop_reason":"interrupted"}),
        ] {
            assert!(matches!(
                parse(&event, "Claude", "claude-code"),
                Some(Raw::IdleCompaction { started: false, .. })
            ));
        }
        assert!(
            parse(
                &json!({"kind":"account_wait_ended","thread_id":"t1","cancelled":true,"text":"x"}),
                "Claude",
                "claude-code"
            )
            .is_none()
        );
        let resumed = parse(
            &json!({"kind":"account_wait_ended","thread_id":"t1","seq":4,"text":"Limit reset, going again"}),
            "Claude", "claude-code",
        )
        .unwrap();
        assert!(matches!(
            resumed,
            Raw::Notice {
                kind: Kind::Resumed,
                ..
            }
        ));
        // Non-root reply ignored.
        assert!(parse(&json!({"kind":"assistant_message_completed","thread_id":"t1","origin":{"kind":"child"},"text":"hi"}), "Claude", "claude-code").is_none());
    }

    #[test]
    fn summoned_cards_say_what_they_wait_for() {
        // v1 `waitingLine.test.ts` fixtures verbatim, plus
        // the provision arm its test omits.
        let body = |tool: &str, input: Value, agent: &str| {
            let event = json!({"kind":"approval_requested","thread_id":"t1","seq":1,
                "approval":{"id":"a","tool_name":tool,"summary":"summary","input":input}});
            match parse(&event, agent, "") {
                Some(Raw::Notice { body, .. }) => body,
                other => panic!("no notice: {other:?}"),
            }
        };
        assert_eq!(
            body(
                "koko_visual_answer",
                json!({"visual_id":"v","title":"Pick a layout"}),
                "Claude"
            ),
            "Claude is waiting for your choice in “Pick a layout”"
        );
        assert_eq!(
            body(
                "koko_request_pick",
                json!({"kind":"preview_element","prompt":"Which button should I make larger?"}),
                "Claude"
            ),
            "Claude is waiting for you to point: Which button should I make larger?"
        );
        assert_eq!(
            body(
                "koko_request_pick",
                json!({"kind":"window","prompt":""}),
                "Claude"
            ),
            "Claude is waiting for you to point to something"
        );
        assert_eq!(
            body(
                "koko_request_login",
                json!({"cli":"gh","service":"GitHub"}),
                "Codex"
            ),
            "Codex is waiting for you to sign in to GitHub"
        );
        assert_eq!(
            body(
                "koko_askpass",
                json!({"purpose":"sudo","prompt":"Password:"}),
                "Claude"
            ),
            "Claude is waiting for your Mac password"
        );
        assert_eq!(
            body(
                "koko_askpass",
                json!({"purpose":"ssh_host_key","confirm":true,"host":"example.dev","secret":false}),
                "Claude"
            ),
            "Claude is waiting for you to trust example.dev"
        );
        assert_eq!(
            body(
                "koko_request_permission",
                json!({"pane":"camera","app":"Photo Booth"}),
                "Claude"
            ),
            "Claude is waiting for you to let Photo Booth use the camera"
        );
        assert_eq!(
            body(
                "koko_request_secret",
                json!({"env_key":"STRIPE_KEY","label":"Stripe key"}),
                "Claude"
            ),
            "Claude is waiting for Stripe key"
        );
        assert_eq!(
            body(
                "koko_project_provision",
                json!({"plan":{"project_name":"koko","target":{"name":"fedora"}}}),
                "Claude"
            ),
            "Claude is waiting for you to add koko to fedora"
        );
        // A delegated child's card speaks under the
        // child's name (the caller passes it as `agent`).
        assert_eq!(
            body(
                "koko_request_secret",
                json!({"env_key":"STRIPE_KEY"}),
                "Parser audit"
            ),
            "Parser audit is waiting for STRIPE_KEY"
        );
        // Input a v1 decoder rejects falls through to the
        // approval summary, never a half-named card.
        assert_eq!(
            body("koko_request_login", json!({"service":"GitHub"}), "Claude"),
            "Needs approval: summary"
        );
        assert_eq!(
            body("koko_request_pick", json!({"kind":"bogus"}), "Claude"),
            "Needs approval: summary"
        );
        // A question tool arriving as an approval reads
        // the question line (v1 `isUserInput`).
        assert_eq!(
            body("request_user_input", json!({}), "Claude"),
            "Claude is waiting for your answer: summary"
        );
    }

    #[test]
    fn idle_compaction_turns_stay_silent() {
        let gate = Gate {
            known: true,
            allowed: true,
        };
        let mut toasts = Toasts {
            started_unix: 1_000,
            ..Toasts::default()
        };
        let started = parse(
            &json!({"kind":"idle_compaction_started","thread_id":"t1","seq":1,"turn_id":"turn1"}),
            "Claude",
            "claude-code",
        )
        .unwrap();
        assert!(toasts.apply(started, gate).is_empty());
        // Its completion announces nothing — no done wait
        // either — even though the turn is not `quiet`.
        assert!(toasts.apply(notice(Kind::Done, 2), gate).is_empty());
        assert!(!toasts.needs_tick());
        // Forgotten once ended: a later turn reusing the id
        // announces as usual (here, its failure).
        assert_eq!(toasts.apply(notice(Kind::Failed, 3), gate).len(), 1);
        // A failed idle compaction is silent too, and the
        // silence lands before the prefs/known gates, so
        // the turn is still forgotten.
        let mut toasts = Toasts {
            started_unix: 1_000,
            ..Toasts::default()
        };
        toasts.apply(
            Raw::IdleCompaction {
                turn_id: "turn1".into(),
                started: true,
            },
            gate,
        );
        assert!(
            toasts
                .apply(
                    notice(Kind::Failed, 2),
                    Gate {
                        known: false,
                        allowed: false
                    }
                )
                .is_empty()
        );
        assert_eq!(toasts.apply(notice(Kind::Failed, 3), gate).len(), 1);
        // The plain-approval line is the summary verbatim:
        // untrimmed, and empty stays empty (no tool name).
        for summary in ["  Run cargo test  ", ""] {
            let approval = parse(
                &json!({"kind":"approval_requested","thread_id":"t1","seq":2,
                        "approval":{"id":"a1","tool_name":"Bash","summary":summary}}),
                "Claude",
                "claude-code",
            )
            .unwrap();
            assert!(matches!(approval, Raw::Notice { ref body, .. }
                if body == &format!("Needs approval: {summary}")));
        }
    }

    #[test]
    fn quote_strips_markdown_and_scrubs_secrets() {
        assert_eq!(first_line_quote("```\ncode only\n```").as_deref(), None);
        assert_eq!(
            first_line_quote("> - [x] Done [link](https://x.test) `now`").as_deref(),
            Some("Done link now")
        );
        assert_eq!(
            first_line_quote("Key sk-1234567890abcdefghij leaked").as_deref(),
            Some("Key … leaked")
        );
        let long = format!("{} tail", "word ".repeat(60));
        let quote = first_line_quote(&long).unwrap();
        assert!(quote.chars().count() <= 141 && quote.ends_with('…'));
    }
}

//! R2 transcript: v1 turns (user bubble, assistant markdown,
//! work/tool fold, diffs, hover footer) over the seeded fixture
//! and daemon `threads.get` entries.
//!
//! Geometry measured off the koko-v2 parity transcript refs
//! (rich-top/mid/bottom, work-expanded, 1280x820): centred
//! 735px column, user bubble px12 py9 r12 right-aligned, assistant
//! prose 14/23, turn pitch 135 for two-line answers, footer
//! (copy/fork/time) under each assistant turn, user footer as
//! a hover overlay at the bubble's lower right, composer box
//! h106 r16. Markdown is parsed here (headings, lists, quote,
//! table, fenced code/diff, inline code/bold/italic/strike/
//! link runs) into Rune rich-text spans; no kit Markdown, so
//! metrics stay v1's.

use rune::{
    Align, Color, El, Icon, IntersectionSpec, ScrollSpec, Span, TextHighlight, col, el, icon, rich,
    row, text,
};

use crate::rest::plain_sentence;
use crate::search_rpc::{FIND_BAR_CLEARANCE, FindTarget, find_ranges};
use crate::{State, Tokens, font, glyph, hue, label};

// Footer glyphs measured off the rich-bottom refs: blue
// retry, slate/blue copy docs, green fork nodes, pink
// bookmark outline, saturated diagonal pin, ~11px ink.
static COPY: Icon = glyph(
    "copy",
    r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1"/><path d="M15.5 8.5v-2a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
// Copied flash (v1 `T.check`, tick-02): green check
// swapping in for the copy glyph for 1.4s.
static CHECK: Icon = glyph(
    "check",
    r#"<path d="M5.252 12.7 10.2 18.63 18.748 5.37" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
// Notice row alert triangle (v1 rows.tsx `T.alert`
// in a 20px box, glyph 16).
static ALERT: Icon = glyph(
    "notice-alert",
    r#"<path d="M12 3.5 22 20H2Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17.2" r="1.1" fill="currentColor"/>"#,
);
static PIN_DIAG: Icon = glyph(
    "pin-diag",
    r#"<path d="M15.5 2.5 21.5 8.5l-2.8 1.2-4.6 4.6-3.4.4-.4-3.4 4.6-4.6Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m10.3 14.7-5.8 5.8" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static BRANCH_Y: Icon = glyph(
    "branch-y",
    r#"<circle cx="6" cy="5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="18" cy="5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M6 7.6c0 4 6 3.4 6 7.4v4M18 7.6c0 4-6 3.4-6 7.4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static EDIT_SQ: Icon = glyph(
    "edit-sq",
    r#"<path d="M12 20h9" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#,
);
static FORK: Icon = glyph(
    "fork",
    r#"<circle cx="18" cy="5" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="6" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="18" cy="19" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="m8.6 10.6 6.8-4.2M8.6 13.4l6.8 4.2" stroke="currentColor" stroke-width="1.9"/>"#,
);
// Last-turn-only regenerate (rich-bottom footer 4 carries a
// sixth icon; earlier footers carry five).
static REGEN: Icon = glyph(
    "regen",
    r#"<path d="M20.5 12a8.5 8.5 0 0 1-14.9 5.7M3.5 12a8.5 8.5 0 0 1 14.9-5.7M18.6 2.8v3.9h-3.9M5.4 21.2v-3.9h3.9" fill="none" stroke="currentColor" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static WRENCH: Icon = glyph(
    "wrench",
    r#"<path d="M14.7 6.3a4.2 4.2 0 0 0-5.6 5L3 17.4V21h3.6l6.1-6.1a4.2 4.2 0 0 0 5-5.6l-2.9 2.9-2.4-.6-.6-2.4Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"#,
);
static WRAP_ICON: Icon = glyph(
    "wrap",
    r#"<path d="M4 6h13M4 11h16M4 16h10" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><path d="m17 13.5 3 2.5-3 2.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static FILE_ICON: Icon = glyph(
    "file",
    r##"<path d="M6 3h8l4 4v14H6Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M14 3v4h4" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/>"##,
);
static EXTERNAL: Icon = glyph(
    "external",
    r#"<path d="M14 4h6v6M20 4l-9 9" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 13.5V19a1.5 1.5 0 0 1-1.5 1.5h-12A1.5 1.5 0 0 1 4 19V7A1.5 1.5 0 0 1 5.5 5.5H11" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static ARROW_DOWN: Icon = glyph(
    "arrow-down",
    r#"<path d="M12 4v16m0 0 6-6m-6 6-6-6" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static DOTS_H: Icon = glyph(
    "dots-h",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
);
static UNDO_ARROW: Icon = glyph(
    "undo-arrow",
    r#"<path d="M9 14 4 9l5-5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#,
);
static TERM: Icon = glyph(
    "term",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="currentColor" fill-opacity="0.3" stroke="currentColor" stroke-width="2.1"/><path d="m7 9 3 3-3 3M12.5 15.5H17" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// One tool/work member inside a Worked fold.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolCall {
    /// Row label, e.g. "Edited src/orders.rs" / "Ran cargo test".
    pub label: String,
    /// True for command rows (terminal glyph), false for edits.
    pub command: bool,
    /// Unified-diff body for edit rows, when the daemon sent one.
    pub diff: Option<String>,
    /// Raw tool name as the daemon projected it ("Bash", "Grep").
    pub name: String,
    /// Raw tool input as JSON text (live-work naming reads it).
    pub input: String,
    /// Settled (v1 `complete`); false = still in flight.
    pub complete: bool,
    /// Settled in error (v1 `is_error`).
    pub is_error: bool,
    /// The call never returned a result (v1 `result_unknown`,
    /// ec7d774): the agent exited, the daemon stopped, or the
    /// turn ended first, so whether it ran is unknown. Painted
    /// muted with a "Result unknown" mark, never failed red.
    pub result_unknown: bool,
    /// Daemon call id (v1 `call.id`); empty when unknown.
    pub id: String,
    /// Launching call id (v1 `call.parent_id`); empty = root.
    pub parent_id: String,
    /// Raw tool output as JSON text (v1 `block.output`);
    /// empty when the projection carried none. Edit line
    /// counts read the diff a result reports (93f0ef2).
    pub output: String,
}

/// The daemon's structured cause for a failed turn or an
/// error notice (v1 `Problem` subset the turn row paints;
/// 4dcaca7 `name_limit_reset` writes the reset time into
/// `hint` for a `permission`/`rate_limit` problem).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TurnProblem {
    /// Problem kind wire word (permission, signed_out, …).
    pub kind: String,
    /// What the problem is about (`rate_limit`, a tool, …).
    pub subject: Option<String>,
    /// Daemon-worded headline, when it sent one.
    pub title: Option<String>,
    /// What to do about it; a limit hint names the reset
    /// time first ("Your limit resets at … UTC. …").
    pub hint: Option<String>,
    /// Technical text, detail only, never the headline.
    pub detail: Option<String>,
    /// Daemon-named fix (v1 `problem.action` id +
    /// label), when it sent one. The ACP arm paints
    /// it verbatim; only `retry` runs here yet.
    pub action: Option<(String, String)>,
}

/// One failed turn (v1 `TurnFailure`): the raw error plus
/// the daemon problem when it named one. Carried by the
/// `turn_summary` entry (`error`/`problem`) and by an
/// error `notice` row (`text`/`problem`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TurnFailure {
    /// Raw failure text (v1 `error`).
    pub error: String,
    /// Structured cause, when the daemon sent one.
    pub problem: Option<TurnProblem>,
}

/// A problem-row fix this app can run (v1 action ids
/// `sign_in` / `use_another_account` / `choose_model` /
/// `retry`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemFix {
    /// Account sheet signing the thread's own account
    /// in again (Settings > Accounts where v1 lands
    /// there instead).
    SignIn,
    /// Add-account sheet for the thread's agent.
    AnotherAccount,
    /// The composer's model picker.
    ChooseModel,
    /// Resend the failed turn's exact user parts as a
    /// new message (v1 `retry`, labelled Try again).
    TryAgain,
    /// The same resend beside an update fix this app
    /// cannot run yet (v1 `retry` labelled Check
    /// again; it leads while Update agent paints none).
    CheckAgain,
}

impl ProblemFix {
    /// Button words (v1 action labels).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SignIn => "Sign in",
            Self::AnotherAccount => "Use another account",
            Self::ChooseModel => "Choose another model",
            Self::TryAgain => "Try again",
            Self::CheckAgain => "Check again",
        }
    }
}

/// Harness kind to the tool word problems name as
/// their subject (v1 `providerTool`).
fn tool_of(provider_kind: &str) -> &str {
    match provider_kind {
        "claude-code" => "claude",
        "grok-build" => "grok",
        other => other,
    }
}

/// Whether v1 `providerOf` knows this agent (the nine
/// native kinds; `acp` and unknown kinds map to no
/// provider). Gates Use another account
/// (`useAnotherAccount.available`) and decides whether
/// Sign in opens the account sheet or lands in
/// Settings > Accounts.
fn known_agent(provider_kind: &str) -> bool {
    matches!(
        provider_kind,
        "claude-code"
            | "codex"
            | "opencode"
            | "pi"
            | "omp"
            | "cursor"
            | "antigravity"
            | "grok-build"
            | "muse"
    )
}

/// Use-another-account only where v1 knows the agent.
fn account_fix(provider_kind: &str) -> Option<ProblemFix> {
    known_agent(provider_kind).then_some(ProblemFix::AnotherAccount)
}

/// Whether v1's generic fold (`describeProblem`) reaches
/// its `internal` arm for this problem: kind `internal`
/// and no daemon-worded subject arm ahead of the switch
/// (`login_borrow`, `group_member`, `login_request`,
/// `file_not_responding`, the Antigravity sign-in and
/// agent-update subjects keep the daemon's words and
/// their own actions). The turn view then overrides the
/// copy with the stopped line and paints `retry`.
fn generic_internal(problem: &TurnProblem) -> bool {
    problem.kind == "internal"
        && !matches!(
            problem.subject.as_deref(),
            Some(
                "login_borrow"
                    | "group_member"
                    | "login_request"
                    | "file_not_responding"
                    | "antigravity_login"
                    | "antigravity_shared_login"
                    | "agent_update_failed"
                    | "agent_update_timed_out"
                    | "agent_update_running"
                    | "agent_update_disabled"
            )
        )
}

/// Whether v1's daemon-worded subject arms ahead of
/// `describeProblem`'s kind switch paint `retry` as
/// the primary fix: a group member that could not be
/// added, a file that did not answer, and an agent
/// update refusal always do; a sign-in card's failed
/// step only when the daemon named `retry` itself.
/// The other subject arms (`login_borrow`, the
/// Antigravity sign-ins) paint no resend here. Their
/// `copy_detail` secondary is filtered beside the
/// details disclosure, as v1.
fn subject_retry(problem: &TurnProblem) -> bool {
    match problem.subject.as_deref() {
        Some(
            "group_member"
            | "file_not_responding"
            | "agent_update_failed"
            | "agent_update_timed_out"
            | "agent_update_running"
            | "agent_update_disabled",
        ) => true,
        Some("login_request") => problem.action.as_ref().is_some_and(|(id, _)| id == "retry"),
        _ => false,
    }
}

impl TurnFailure {
    /// Decode `error`/`problem` off one transcript entry;
    /// `error_key` is `error` on a summary, `text` on a
    /// notice. `None` when the entry names no failure.
    fn parse(entry: &serde_json::Value, error_key: &str) -> Option<Self> {
        let word = |value: &serde_json::Value, key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        };
        let error = word(entry, error_key).unwrap_or_default();
        let problem = entry
            .get("problem")
            .filter(|p| p.is_object())
            .map(|p| TurnProblem {
                kind: word(p, "kind").unwrap_or_default(),
                subject: word(p, "subject"),
                title: word(p, "title"),
                hint: word(p, "hint"),
                // Verbatim, presence kept: v1's detail is
                // `problem.detail ?? error`, so an empty
                // detail suppresses the error fallback
                // instead of naming it (r80).
                detail: p
                    .get("detail")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
                action: p
                    .get("action")
                    .filter(|a| a.is_object())
                    .and_then(|a| Some((word(a, "id")?, word(a, "label").unwrap_or_default()))),
            });
        (!error.is_empty() || problem.is_some()).then_some(Self { error, problem })
    }

    /// Technical text behind the row's Show details
    /// disclosure (v1 `ProblemView.detail`:
    /// `problem.detail ?? error`, and no problem at all
    /// still names the error via `TurnTextProblem`).
    /// Empty is no disclosure (v1 `detail || undefined`).
    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        let detail = match &self.problem {
            Some(problem) => problem.detail.as_deref().unwrap_or(&self.error),
            None => &self.error,
        };
        (!detail.is_empty()).then_some(detail)
    }

    /// The fix buttons this failure can run here, as
    /// (primary, secondary) (v1 `describeTurnFailure`
    /// action/secondary through `problems/props.ts`:
    /// an action that cannot run is left out and the
    /// second one then leads). Update agent stays out
    /// until an update sheet exists, so its Check
    /// again secondary leads;
    /// those arms paint no button rather than a wrong
    /// one. `read_only` is a subagent thread (v1 drops
    /// choose-model there); `can_resend` is the failed
    /// turn's exact user parts being stored (v1 passes
    /// `retry` only when `parts?.length`).
    #[must_use]
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "v1-shaped flag parameter; an enum would only rename it"
    )]
    pub fn fixes(
        &self,
        provider_kind: &str,
        read_only: bool,
        can_resend: bool,
    ) -> (Option<ProblemFix>, Option<ProblemFix>) {
        let Some(problem) = self.problem.as_ref() else {
            return (None, None);
        };
        let tool = tool_of(provider_kind);
        let subject = problem.subject.as_deref();
        // ACP arm first, as v1: a daemon-titled ACP
        // problem paints its named action, or `retry`
        // when it named none — never the native arms
        // below. Only `retry` runs here; another named
        // action paints no button rather than a wrong
        // one (its copyDetail secondary is filtered
        // beside the details disclosure, as v1).
        if tool == "acp" && problem.title.is_some() {
            let retry = can_resend && problem.action.as_ref().is_none_or(|(id, _)| id == "retry");
            return (retry.then_some(ProblemFix::TryAgain), None);
        }
        if problem.kind == "signed_out" && subject == Some(tool) {
            // Sign in always paints (v1 `signIn.available`);
            // its press falls back to Settings > Accounts
            // for Antigravity's own login and unknown kinds.
            (Some(ProblemFix::SignIn), account_fix(provider_kind))
        } else if problem.kind == "permission" && subject == Some("rate_limit") {
            (account_fix(provider_kind), None)
        } else if problem.kind == "not_found" && subject == Some(tool) && !read_only {
            (Some(ProblemFix::ChooseModel), None)
        } else if problem.kind == "offline"
            && matches!(subject, Some("network" | "network_edge"))
            && can_resend
        {
            (Some(ProblemFix::TryAgain), None)
        } else if problem.kind == "update_needed" && subject == Some(tool) && can_resend {
            // Primary is Update agent (no sheet here);
            // the Check again resend leads in its place.
            (None, Some(ProblemFix::CheckAgain))
        } else if subject_retry(problem) && can_resend {
            // v1 daemon-worded subject arms: `retry`
            // primary resends the exact parts; without
            // stored parts it paints none, as v1.
            (Some(ProblemFix::TryAgain), None)
        } else if generic_internal(problem) && can_resend {
            // v1 generic fold: `internal` paints `retry`
            // primary; its `copy_detail` secondary is
            // filtered beside the details disclosure.
            (Some(ProblemFix::TryAgain), None)
        } else {
            (None, None)
        }
    }

    /// Button words for one fix of this failure: a
    /// daemon-named `retry` keeps its own label only
    /// where v1 passes `problem.action.label` through
    /// — the titled ACP arm, `group_member` ("Copy it
    /// (850 MB)") and `login_request`; every other
    /// fix, the generic `internal` retry included,
    /// wears its v1 label.
    #[must_use]
    pub fn fix_label(&self, fix: ProblemFix, provider_kind: &str) -> &str {
        if fix == ProblemFix::TryAgain
            && let Some(problem) = &self.problem
            && ((tool_of(provider_kind) == "acp" && problem.title.is_some())
                || matches!(
                    problem.subject.as_deref(),
                    Some("group_member" | "login_request")
                ))
            && let Some((id, label)) = &problem.action
            && id == "retry"
            && !label.is_empty()
        {
            return label;
        }
        fix.label()
    }

    /// Headline + body for the turn's problem row (v1
    /// `describeTurnFailure` copy arms, desktop wording).
    /// `provider_kind` is the thread's harness kind.
    #[must_use]
    pub fn view(&self, provider_kind: &str) -> (String, String) {
        let tool = tool_of(provider_kind);
        let label = match tool {
            "claude" => "Claude Code",
            "codex" => "Codex",
            "opencode" => "OpenCode",
            "cursor" | "cursor-agent" => "Cursor",
            "antigravity" | "agy" => "Antigravity",
            "grok" => "Grok Build",
            "muse" => "Muse Code",
            "pi" => "Pi",
            "omp" => "Oh My Pi",
            "acp" => "The ACP agent",
            other if !other.is_empty() => other,
            _ => "The agent",
        };
        let Some(problem) = &self.problem else {
            return (
                format!("{label} stopped before it could answer"),
                "Send your message again. If it keeps happening, copy the details and report them."
                    .to_owned(),
            );
        };
        let subject = problem.subject.as_deref();
        // An ACP agent is one of many behind one harness:
        // the daemon words its problems with its own name.
        if tool == "acp"
            && let Some(title) = &problem.title
        {
            return (
                title.clone(),
                problem
                    .hint
                    .clone()
                    .unwrap_or_else(|| "Send your message again.".to_owned()),
            );
        }
        match (problem.kind.as_str(), subject) {
            ("signed_out", Some(subject)) if subject == tool => (
                format!("{label} is signed out"),
                "Sign in, then send your message again.".to_owned(),
            ),
            // 4dcaca7: the hint's first sentence names the
            // reset time; it leads the body verbatim.
            ("permission", Some("rate_limit")) => {
                let reset = problem.hint.as_deref().and_then(|hint| {
                    hint.strip_prefix("Your limit resets ")
                        .and_then(|rest| rest.split_once(". "))
                        .map(|(when, _)| format!("Your limit resets {when}."))
                });
                let action = "Wait for the limit to reset, or use another account or model, then send your message again.";
                (
                    format!("{label} reached its usage limit"),
                    reset.map_or_else(
                        || action.to_owned(),
                        |reset| format!("{reset} {action}"),
                    ),
                )
            }
            ("invalid_input", Some("request_too_large")) => (
                "The request was too large".to_owned(),
                "Send a follow-up and Koko will continue this thread without resending the oversized attachments.".to_owned(),
            ),
            ("offline", Some("network_edge")) => (
                format!("{label} was temporarily blocked by the network"),
                "This is a temporary network block, not a login problem: your login is fine. Send a message to continue.".to_owned(),
            ),
            ("offline", Some("network")) => (
                format!("Couldn't reach {label}"),
                "Check the connection, then send your message again.".to_owned(),
            ),
            ("update_needed", Some(subject)) if subject == tool => (
                problem
                    .title
                    .clone()
                    .unwrap_or_else(|| format!("Update {label}")),
                problem.hint.clone().unwrap_or_else(|| {
                    format!(
                        "The installed {label} is older than Koko needs. Update it, then send your message again."
                    )
                }),
            ),
            ("not_found", Some(subject)) if subject == tool => (
                format!("{label} couldn't use this model"),
                "Choose another model, then send your message again.".to_owned(),
            ),
            // v1 generic fold: whatever subject arm
            // `describeProblem` took, a kind-`internal`
            // problem's copy is overridden with the
            // stopped line and resend body (its action
            // still paints; the daemon's words and the
            // error stay in Details).
            _ if problem.kind == "internal" => (
                format!("{label} stopped before it could answer"),
                "Send your message again. If it keeps happening, copy the details and report them."
                    .to_owned(),
            ),
            // Daemon-worded subject arms ahead of v1's
            // kind switch: the daemon names the thing
            // that failed, its hint paints only when it
            // already reads as a plain sentence, and
            // each arm keeps its own fallback words.
            (_, Some("group_member")) => (
                problem
                    .title
                    .clone()
                    .unwrap_or_else(|| "Couldn't add a repository to this group".to_owned()),
                problem
                    .hint
                    .as_deref()
                    .and_then(plain_sentence)
                    .unwrap_or_else(|| {
                        "Try again. If it keeps happening, copy the details and report them."
                            .to_owned()
                    }),
            ),
            (_, Some("file_not_responding")) => (
                problem
                    .title
                    .clone()
                    .unwrap_or_else(|| "That file isn't responding".to_owned()),
                problem
                    .hint
                    .as_deref()
                    .and_then(plain_sentence)
                    .unwrap_or_else(|| {
                        "It may be on a stalled mount or still downloading. Try again in a moment."
                            .to_owned()
                    }),
            ),
            (_, Some("login_request")) => (
                problem
                    .title
                    .clone()
                    .unwrap_or_else(|| "Couldn't send your message".to_owned()),
                problem
                    .hint
                    .as_deref()
                    .and_then(plain_sentence)
                    .or_else(|| plain_sentence(&self.error))
                    .unwrap_or_else(|| "Try again, or sign in from a terminal.".to_owned()),
            ),
            (
                _,
                Some(
                    "agent_update_failed"
                    | "agent_update_timed_out"
                    | "agent_update_running"
                    | "agent_update_disabled",
                ),
            ) => (
                problem
                    .title
                    .clone()
                    .unwrap_or_else(|| "Couldn't send your message".to_owned()),
                problem
                    .hint
                    .as_deref()
                    .and_then(plain_sentence)
                    .or_else(|| plain_sentence(&self.error))
                    .unwrap_or_else(|| "Try again.".to_owned()),
            ),
            // v1 falls to `describeProblem` here; until that
            // fold lands the daemon's own words paint, else
            // the generic stopped line (never raw error as
            // headline).
            _ => match (&problem.title, &problem.hint) {
                (Some(title), hint) => (
                    title.clone(),
                    hint.clone()
                        .unwrap_or_else(|| "Send your message again.".to_owned()),
                ),
                (None, Some(hint)) => (
                    format!("{label} stopped before it could answer"),
                    hint.clone(),
                ),
                (None, None) => (
                    format!("{label} stopped before it could answer"),
                    "Send your message again. If it keeps happening, copy the details and report them."
                        .to_owned(),
                ),
            },
        }
    }
}

/// One conversation turn: user bubble + assistant body.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Turn {
    /// User prompt text (markdown-lite: plain).
    pub user: String,
    /// The prompt as sent, tokens inline (v1
    /// `partsToDraft` text): `@path`, `$skill`,
    /// `@"label"`, `#42` rebuilt from the parts
    /// the bubble text drops. Prompt recall
    /// walks this; empty on seeded/continuation
    /// turns and attachment-only prompts.
    pub prompt: String,
    /// The user message's exact wire parts (v1
    /// `group.user.message.parts`): a failed turn's
    /// Try again resends these verbatim as a new
    /// message. Empty on seeded/continuation turns.
    pub user_parts: Vec<serde_json::Value>,
    /// User footer clock, e.g. "9:15 AM" (hover overlay).
    pub user_at: String,
    /// Assistant markdown body.
    pub assistant: String,
    /// Assistant footer clock.
    pub at: String,
    /// Work fold label ("Worked for 18s"); empty = no fold.
    pub worked: String,
    /// Fold summary ("Edited 1 file · ran 1 command").
    pub work_summary: String,
    /// Tool members shown when the fold is open.
    pub tools: Vec<ToolCall>,
    /// Fold open state (seeded scenes / press toggles).
    pub work_open: bool,
    /// Date separator above the turn ("Yesterday · Tuesday, Dec 8, 2026").
    pub date: String,
    /// User attachment thumbnail label (seeded screenshot tile).
    pub attachment: bool,
    /// Thread-diff edited-files card under the body (dock refs:
    /// v1 attaches the threads.diff card to the last turns).
    pub edited_card: bool,
    /// Daemon event seq of the user row (find jump target
    /// identity); 0 when unknown (seeded scenes).
    pub user_seq: i64,
    /// Daemon event seq of the assistant row; 0 unknown.
    pub assistant_seq: i64,
    /// Daemon message id of the user entry (steer matching).
    pub id: String,
    /// Daemon message id of the assistant entry (v1
    /// answer `messageId`): the pin/mention jump's exact
    /// landing identity. Empty until an answer lands.
    pub assistant_id: String,
    /// Daemon turn id from the assistant entry; empty until
    /// one lands. A steer names the running one
    /// (`expected_turn_id`, v1 `runningTurnId`).
    pub turn_id: String,
    /// Agent accepted this user message into the running
    /// turn (#1587): "Steered" label above the bubble.
    pub steered: bool,
    /// Interaction mode this turn ran in (#111, wire
    /// `interaction_mode` on the user entry / `turn_started`);
    /// "plan"/"debug" name themselves in the user footer,
    /// default/absent/unknown paints nothing (v1 bubble.tsx).
    pub interaction_mode: String,
    /// Latest plan/todo list this turn touched (#1590).
    pub plan: Vec<PlanStep>,
    /// A segment is still streaming (assistant `complete:
    /// false`); only the latest turn may paint it live
    /// (v1 cf90a56).
    pub running: bool,
    /// Turn summary seen (v1 `end`); a resumed older segment
    /// can lack it after a newer turn takes over.
    pub end: bool,
    /// Turn ended in error; never paints working indicators.
    pub failed: bool,
    /// Why the turn failed (v1 turn_end `error`/`problem`
    /// from the `turn_summary`, or an error `notice` row
    /// when the summary named none); paints the problem
    /// row under the answer, reset time included.
    pub failure: Option<TurnFailure>,
    /// Turn start, epoch ms (v1 `startedAt` else user `at`);
    /// 0 when the wire carried no parseable stamp.
    pub started_ms: i64,
    /// Newest block stamp, epoch ms (v1 `lastActivityAt`);
    /// 0 unknown. Silence is measured from here.
    pub last_ms: i64,
    /// Turn summary `stop_reason: interrupted` (v1 paints
    /// "Stopped." under the answer).
    pub stopped: bool,
    /// Work after a settled segment of the same turn (v1
    /// `continuation`, segment > 0): a late report with its
    /// own fold. Idle, it never paints as running (93f0ef2).
    pub continuation: bool,
    /// Structured Pal mentions this prompt carried (v1
    /// `pal_mentions`): (pal id, display name).
    pub pal_mentions: Vec<(String, String)>,
    /// Pal consultations attached to this turn (v1
    /// `group.consultations`, fcd3d08).
    pub consultations: Vec<crate::pal_consult::Consultation>,
    /// Provider retry row still standing (v1
    /// `provider_retry` notice, 4dcaca7): the
    /// latest attempt's words. Clears on the
    /// first root output after it or a clean
    /// turn end; a failed turn keeps it beside
    /// the failure. Empty = no row.
    pub retry_notice: String,
    /// Turn the retry row belongs to; output
    /// in another turn never clears it.
    pub retry_turn_id: String,
    /// When the daemon recorded the retry notice,
    /// epoch ms (v1 block `at`); 0 unparseable, so
    /// no countdown is invented from it.
    pub retry_at_ms: i64,
    /// Reported wait before the next attempt
    /// (v1 `retry_delay_ms` under `api_retry` or
    /// `retry`); `None` when the harness reported
    /// no delay, so the settled words stand.
    pub retry_delay_ms: Option<i64>,
    /// Reported attempt / cap (v1 `attempt` /
    /// `max_retries`), for the gained suffix when
    /// the words state no wait of their own.
    pub retry_attempt: Option<i64>,
    /// Reported attempt cap (v1 `max_retries`).
    pub retry_max: Option<i64>,
    /// Last retry line the poll tick saw painted;
    /// the tick reports a change when the live
    /// countdown moves to its next second.
    pub retry_shown: String,
}

/// One running-turn checklist step (#1590).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    /// Step text (active form while running, when given).
    pub label: String,
    /// completed / in_progress / pending (v1 todo words).
    pub status: PlanStatus,
}

/// Checklist step state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStatus {
    /// Done.
    Done,
    /// The current step.
    Active,
    /// Not started.
    Pending,
}

/// Which seeded slice a scene paints (scroll framing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Slice {
    /// Rich tail (8e4c057 rich-bottom refs): previous card
    /// tail + footer, then the last turn with its card.
    #[default]
    Tail,
    /// Rich head (rich-top refs): date, worked fold, markdown.
    Top,
    /// Work-expanded refs: quote, attachment, open fold, code.
    Work,
    /// Live daemon thread: every turn, no seed framing.
    Live,
    /// Dock-open framing (dock refs): bottom-anchored in the
    /// narrowed column — previous card tail, then the last turn
    /// whole with its edited-files card.
    Dock,
    /// Palette-ref framing: same bottom-anchored tail at
    /// full column width behind the command palette —
    /// previous card rows 0..4 headerless, then the last
    /// turn whole.
    Palette,
}

fn turn(user: &str, assistant: &str, user_at: &str, at: &str) -> Turn {
    Turn {
        user: user.to_owned(),
        assistant: assistant.to_owned(),
        user_at: user_at.to_owned(),
        at: at.to_owned(),
        ..Turn::default()
    }
}

/// The koko-v2 transcript seed (fakedaemon `transcript()`):
/// five turns; the tail scene frames the last four plus the
/// first turn's footer, exactly like rich-bottom.
#[must_use]
pub fn seed_tail() -> Vec<Turn> {
    vec![
        turn(
            "What about the rollout order?",
            "Start with the nullable column, then the compare-and-swap, and only then the backfill, so every step can be rolled back on its own if the numbers move.",
            "9:11 AM",
            "9:12 AM",
        ),
        turn(
            "Can we ship the column without the code change?",
            "Yes. The column is nullable and unused until the compare-and-swap lands, so the migration can go out first and bake for a day. That also gives the backfill time to finish on the large tenant tables.",
            "9:12 AM",
            "9:13 AM",
        ),
        turn(
            "How long does the backfill take?",
            "About 11 minutes for 2.1M rows at 500 rows per batch with the 50 ms pause. Without the pause it finishes in 3 minutes but holds row locks long enough to spike checkout latency, so keep the pause.",
            "9:13 AM",
            "9:14 AM",
        ),
        turn(
            "Should the webhook return 200 on a lost CAS?",
            "Yes — a lost compare-and-swap means the order is already in a terminal state, which is a successful delivery from the provider's perspective. Returning 5xx would trigger retries that can never succeed.",
            "9:15 AM",
            "9:15 AM",
        ),
        turn(
            "What about metrics?",
            "Added a counter `orders_cas_conflict_total` labelled by writer. If it stays near zero after rollout, the race is gone; a spike would mean a writer we missed.",
            "9:15 AM",
            "9:16 AM",
        ),
    ]
}

/// Rich head turn (rich-top refs): heading, inline runs, list,
/// table, fenced code — the markdown surface in one turn.
#[must_use]
pub fn seed_top() -> Vec<Turn> {
    let mut t = turn(
        "Fix the flaky checkout test and explain the root cause.",
        "## Root cause\n\nThe checkout test is **flaky** because `reserveStock` races the *payment webhook*: both write `order.status`, and the last writer wins. When the webhook lands first, the reservation overwrites `paid` with `reserved`, so the assertion on `paid` fails roughly one run in five.\n\nKey observations:\n\n- The race needs the webhook to arrive within ~40 ms of the reservation\n- `order.status` has no version column, so neither write can detect the conflict\n- Retries mask it in CI, which is why it only shows up locally\n\n| Writer | Field | Guard |\n| --- | --- | --- |\n| `reserveStock` | `status = reserved` | none |\n| webhook | `status = paid` | signature check |\n\nThe fix is a compare-and-swap on a new `version` column:\n\n```typescript\nexport async function reserveStock(orderId: string): Promise<boolean> {\n  const order = await orders.findById(orderId)\n  const updated = await orders.update(\n    { id: orderId, version: order.version },\n    { status: 'reserved', version: order.version + 1 },\n  )\n  return updated === 1\n}\n```",
        "9:58 AM",
        "10:00 AM",
    );
    t.date = "Yesterday · Tuesday, Dec 8, 2026".to_owned();
    t.worked = "Worked for 18s".to_owned();
    t.work_summary = "Edited 1 file · ran 1 command".to_owned();
    t.tools = seed_tools();
    vec![t]
}

/// Seeded RTL prose scene (v1 9f61367 #1875): a Latin-led
/// mostly-Arabic paragraph and a Hebrew paragraph lay out
/// right-to-left, the mostly-English paragraph naming an
/// Arabic term stays left-to-right, and inline code inside
/// Arabic prose does not flip it. No v1 ref exists for this
/// scene yet; it is the regression snap, not a parity claim.
#[must_use]
pub fn seed_rtl() -> Vec<Turn> {
    vec![turn(
        "Explain React in Arabic and Hebrew.",
        "React هو مكتبة لبناء واجهات المستخدم التفاعلية، وتساعد على تقسيم الواجهة إلى مكوّنات صغيرة يمكن إعادة استخدامها في أكثر من مكان.\n\nהאם כדאי להשתמש ב React כאן? כן, כאשר הממשק משתנה לעיתים קרובות והמצב משותף לכמה חלקים של המסך.\n\nThe word مرحبا means hello in Arabic, and this paragraph stays left to right because most of its words are English.\n\nهل تريد تشغيل `npm run build --workspace=desktop` الآن أم ننتظر حتى تنتهي المراجعة؟",
        "9:58 AM",
        "10:00 AM",
    )]
}

fn seed_tools() -> Vec<ToolCall> {
    vec![
        ToolCall {
            label: "Edited src/orders.ts".to_owned(),
            command: false,
            diff: Some(
                "-  await orders.update({ id: orderId }, { status: 'reserved' })\n+  await orders.update(\n+    { id: orderId, version: order.version },\n+    { status: 'reserved', version: order.version + 1 },\n+  )"
                    .to_owned(),
            ),
            name: "Edit".to_owned(),
            input: r#"{"file_path":"src/orders.ts"}"#.to_owned(),
            complete: true,
            ..ToolCall::default()
        },
        ToolCall {
            label: "Ran cargo test checkout".to_owned(),
            command: true,
            diff: None,
            name: "Bash".to_owned(),
            input: r#"{"command":"cargo test checkout"}"#.to_owned(),
            complete: true,
            ..ToolCall::default()
        },
    ]
}

/// Work-expanded slice (work-expanded / rich-mid refs): quote
/// with link, user attachment tile, open work fold, code block.
#[must_use]
pub fn seed_work() -> Vec<Turn> {
    let mut first = turn(
        "",
        "> Note: the webhook handler needs the same treatment, otherwise it can still clobber a reservation that landed first. See [the migration notes](https://example.invalid/migration) for the backfill plan.\n\nI also added a regression test that forces the interleaving with a barrier, so this stays fixed.",
        "",
        "10:00 AM",
    );
    first.user.clear();
    let mut second = turn(
        "Here is the failing screenshot from CI. Can you apply the fix?",
        "Here is the longer version of the migration, with the backfill batched so it does not lock the table:\n\n```rust\npub async fn backfill_versions(pool: &PgPool) -> Result<u64, sqlx::Error> {\n    let mut total = 0u64;\n    loop {\n        let updated = sqlx::query(\n            \"UPDATE orders SET version = 1 WHERE id IN (SELECT id FROM orders WHERE version IS NULL LIMIT 500)\",\n        )\n        .execute(pool)\n        .await?;\n        total += updated.rows_affected();\n        if updated.rows_affected() == 0 {\n            break;\n        }\n    }\n    Ok(total)\n}\n```",
        "10:01 AM",
        "10:02 AM",
    );
    second.attachment = true;
    second.worked = "Worked for 26s".to_owned();
    second.work_summary = "Edited 1 file · ran 1 command".to_owned();
    second.tools = seed_tools();
    second.work_open = true;
    vec![first, second]
}

/// Seeded steered turn (#1587): a regular prompt, then a
/// steered follow-up the agent took into the running turn.
#[must_use]
pub fn seed_steered() -> Vec<Turn> {
    let mut turns = vec![
        turn(
            "Fix the flaky checkout test.",
            "On it — tracing the race between `reserveStock` and the payment webhook first.",
            "9:58 AM",
            "9:58 AM",
        ),
        turn(
            "Also cover the retry path while you are in there.",
            "Added: the retry path gets the same compare-and-swap guard and a barrier test.",
            "9:59 AM",
            "10:00 AM",
        ),
    ];
    turns[1].steered = true;
    turns
}

/// Seeded running turn with a 5-step plan, 2 done (#1590).
#[must_use]
pub fn seed_checklist() -> Vec<Turn> {
    let mut t = turn(
        "Fix the flaky checkout test and explain the root cause.",
        "Found it: `reserveStock` races the payment webhook on `order.status`. Writing the compare-and-swap fix now.",
        "9:58 AM",
        "9:59 AM",
    );
    t.running = true;
    t.plan = [
        ("Reproduce the flaky checkout test", PlanStatus::Done),
        ("Trace the reservation / webhook race", PlanStatus::Done),
        (
            "Add the version column compare-and-swap",
            PlanStatus::Active,
        ),
        ("Cover the retry path", PlanStatus::Pending),
        ("Run the checkout suite", PlanStatus::Pending),
    ]
    .into_iter()
    .map(|(label, status)| PlanStep {
        label: label.to_owned(),
        status,
    })
    .collect();
    vec![t]
}

/// The checklist to paint above the composer (#1590): the
/// latest turn's plan, only when it has 2+ steps and the
/// turn has touched it (a done or active step exists).
#[must_use]
pub fn active_plan(turns: &[Turn]) -> Option<&[PlanStep]> {
    let plan = &turns.last()?.plan;
    (plan.len() >= 2 && plan.iter().any(|step| step.status != PlanStatus::Pending))
        .then_some(plan.as_slice())
}

/// Shared plan parser (#1590, thread details reuse it):
/// a tool call's input as a step list. Claude `TodoWrite`
/// (`todos: [{content, status, activeForm}]`), Codex
/// `update_plan` (`plan: [{step, status}]`), and markdown
/// checklists in assistant text (`- [x] …`). Anything else
/// is no plan, never a guessed one.
#[must_use]
pub fn parse_plan(name: &str, input: &serde_json::Value) -> Option<Vec<PlanStep>> {
    let rows = match name {
        "TodoWrite" | "todo_write" => input.get("todos")?.as_array()?,
        "update_plan" => input.get("plan")?.as_array()?,
        _ => return None,
    };
    let steps: Vec<PlanStep> = rows
        .iter()
        .filter_map(|row| {
            let status = match row.get("status").and_then(serde_json::Value::as_str) {
                Some("completed" | "done") => PlanStatus::Done,
                Some("in_progress" | "active") => PlanStatus::Active,
                _ => PlanStatus::Pending,
            };
            let label = if status == PlanStatus::Active {
                row.get("activeForm")
                    .or_else(|| row.get("content"))
                    .or_else(|| row.get("step"))
            } else {
                row.get("content").or_else(|| row.get("step"))
            }
            .and_then(serde_json::Value::as_str)?
            .trim();
            (!label.is_empty()).then(|| PlanStep {
                label: label.to_owned(),
                status,
            })
        })
        .collect();
    (steps.len() >= 2).then_some(steps)
}

/// Markdown checklist fallback: `- [x]` / `- [ ]` lines,
/// first open step is the current one.
fn parse_checklist_text(text: &str) -> Option<Vec<PlanStep>> {
    let mut steps = Vec::new();
    let mut active_taken = false;
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line
            .strip_prefix("- [")
            .or_else(|| line.strip_prefix("* ["))
        else {
            continue;
        };
        let Some((mark, label)) = rest.split_once("] ") else {
            continue;
        };
        let label = label.trim();
        if label.is_empty() {
            continue;
        }
        let status = if mark.eq_ignore_ascii_case("x") {
            PlanStatus::Done
        } else if active_taken {
            PlanStatus::Pending
        } else {
            active_taken = true;
            PlanStatus::Active
        };
        steps.push(PlanStep {
            label: label.to_owned(),
            status,
        });
    }
    (steps.len() >= 2).then_some(steps)
}

// ------------------------------------------------------------ markdown

/// v1 `transcriptMarkdownStyle` (62b5248, 3f2a802):
/// `listIndent: 2.5 * textSize` = 35 at 14px text,
/// `listMarkerGap: 5` — the marker wraps inside the
/// 30px indent-minus-gap box, item text starts at 35.
/// Shared by ordered and unordered lists.
const LIST_INDENT: f32 = 2.5 * 14.0;
const LIST_MARKER_GAP: f32 = 5.0;

/// Table column alignment (v1 `TableAlignment`): the
/// delimiter row's colons; no colon is the default left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Para(String),
    /// ATX or setext heading: level 1-6 and its inline
    /// source. v1 sizes h1..h6 off the 14px chat text
    /// (`HEADING_SCALE` in `transcript/markdown.tsx`,
    /// `headingSizes` in `native/markdown.ts`).
    Heading {
        level: u8,
        text: String,
    },
    /// Items; `start` is the first ordered number, `None`
    /// for a bullet list. Later source numbers are dropped:
    /// v1's native renderer renumbers from the start.
    List {
        start: Option<u32>,
        items: Vec<String>,
    },
    Quote(String),
    Code {
        lang: String,
        body: String,
    },
    Table {
        rows: Vec<Vec<String>>,
        /// Per-column alignment from the delimiter row
        /// (v1 `tableCopy.ts` `delimiterAlignments`);
        /// same length as every row.
        aligns: Vec<TableAlign>,
    },
    /// Closed top-level `<details>` disclosure (v1
    /// `specialFences.ts` details block): summary words,
    /// inner markdown body, `open` attribute default.
    Details {
        summary: String,
        body: String,
        open: bool,
    },
    Rule,
}

/// One list item line: a `-`/`+`/`*` bullet (`None`
/// start) or `N.`/`N)` ordered (1-9 digits), as v1's
/// `STRUCTURAL_LINE` (`[-+*](?:[ \t]|$)` /
/// `\d{1,9}[.)](?:[ \t]|$)`) admits: a space/tab or
/// end of line after the marker, so `+ item`, a tab
/// separator, and an empty `-` item all lift. Returns
/// the start number, the marker byte (bullet char or
/// ordered delimiter — changing it starts a new list,
/// CommonMark), and the item text.
fn list_item(line: &str) -> Option<(Option<u32>, u8, &str)> {
    let bytes = line.as_bytes();
    if matches!(bytes.first(), Some(b'-' | b'+' | b'*'))
        && bytes.get(1).is_none_or(|b| matches!(b, b' ' | b'\t'))
    {
        return Some((None, bytes[0], line[1..].trim()));
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits)
        && matches!(bytes.get(digits), Some(b'.' | b')'))
        && bytes
            .get(digits + 1)
            .is_none_or(|b| matches!(b, b' ' | b'\t'))
    {
        // 1-9 digits always fit a u32.
        return Some((
            line[..digits].parse().ok(),
            bytes[digits],
            line[digits + 1..].trim(),
        ));
    }
    None
}

/// One ATX heading line (CommonMark, as v1's native GFM
/// reads it): 1-6 `#`, then a space/tab or end of line,
/// with an optional closing run of `#`s stripped.
/// `#5 bolt` and `####### x` stay prose.
fn atx_heading(line: &str) -> Option<(u8, &str)> {
    let level = line.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    let mut text = rest.trim();
    // Closing sequence: a trailing `#` run preceded by a
    // space (or the whole text) is not part of the words.
    let closing = text.bytes().rev().take_while(|b| *b == b'#').count();
    if closing > 0 {
        let before = &text[..text.len() - closing];
        if before.is_empty() || before.ends_with([' ', '\t']) {
            text = before.trim_end();
        }
    }
    // 1-6 always fits a u8.
    u8::try_from(level).ok().map(|level| (level, text))
}

/// A setext heading underline (v1 `markdown.tsx` at
/// 4dcaca7: `/^ {0,3}(?:=+|-+)[ \t]*$/` marks the line
/// above a setext heading, which native markdown then
/// sizes like the ATX levels): `=`s are level 1, `-`s
/// level 2. Only an underline under paragraph text
/// counts; the caller checks that, so a lone `---`
/// stays a thematic break.
fn setext_level(line: &str) -> Option<u8> {
    let indent = line.bytes().take_while(|b| *b == b' ').count();
    if indent > 3 {
        return None;
    }
    let marks = line[indent..].trim_end_matches([' ', '\t']);
    if !marks.is_empty() && marks.bytes().all(|b| b == b'=') {
        Some(1)
    } else if !marks.is_empty() && marks.bytes().all(|b| b == b'-') {
        Some(2)
    } else {
        None
    }
}

/// A thematic break (v1 `THEMATIC_BREAK` in
/// `dock/markdownOutline.ts` at 4dcaca7, and what
/// native GFM paints as `hr`): up to 3 leading
/// spaces, then 3+ of one `-`/`_`/`*` marker, spaces
/// or tabs between allowed, nothing else. Beats a
/// list item (`- - -` is a rule, not a nested item);
/// a `---` under paragraph text never reaches here,
/// the setext branch claims it first.
fn thematic_break(line: &str) -> bool {
    let indent = line.bytes().take_while(|b| *b == b' ').count();
    if indent > 3 {
        return false;
    }
    let mut marker = 0u8;
    let mut count = 0usize;
    for byte in line[indent..].bytes() {
        match byte {
            // Spaces/tabs only between or after markers;
            // a leading tab is indent, not a break.
            b' ' | b'\t' if count > 0 => {}
            b'-' | b'_' | b'*' if marker == 0 || marker == byte => {
                marker = byte;
                count += 1;
            }
            _ => return false,
        }
    }
    count >= 3
}

/// Heading font size for a level: v1 `HEADING_SCALE`
/// (`.chat-markdown h1..h6`, in em) over the 14px chat
/// text; line height is the size at 1.25
/// (`headingLineHeights` in `native/markdown.ts`).
fn heading_size(level: u8) -> f32 {
    const SCALE: [f32; 6] = [1.75, 1.55, 1.35, 1.2, 1.1, 1.0];
    SCALE[usize::from(level.clamp(1, 6) - 1)] * 14.0
}

/// Block-level markdown subset v1 transcripts use. Unknown
/// lines stay prose; nothing is dropped.
fn parse_blocks(md: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<String> = Vec::new();
    // v1 `strippingHtmlTags`: an unclosed mid-line
    // details/div drops its tags (and later lines')
    // so streamed text stays visible until the close.
    let mut stripping_html_tags = false;
    let flush = |para: &mut Vec<String>, blocks: &mut Vec<Block>| {
        if !para.is_empty() {
            blocks.push(Block::Para(para.join(" ")));
            para.clear();
        }
    };
    let lines: Vec<&str> = md.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        i += 1;
        if let Some((marker, len, info)) = fence_open(line) {
            // v1 fence (FENCE_RE / FENCE_LINE): 3+
            // backticks or tildes, up to 3 leading
            // spaces; the closer is the same marker at
            // least as long, alone on its line, so a
            // ```` fence can hold ``` examples and a
            // ```rust line inside the body stays code.
            // Body lines shed up to the opener's indent.
            flush(&mut para, &mut blocks);
            let indent = line.bytes().take_while(|b| *b == b' ').count();
            let mut body = Vec::new();
            while i < lines.len() {
                let next = lines[i];
                i += 1;
                if let Some((close, close_len, rest)) = fence_marker(next)
                    && close == marker
                    && close_len >= len
                    && rest.trim().is_empty()
                {
                    break;
                }
                let shed = next.bytes().take_while(|b| *b == b' ').count().min(indent);
                body.push(&next[shed..]);
            }
            blocks.push(Block::Code {
                lang: info.trim().to_owned(),
                body: body.join("\n"),
            });
        } else if let Some((tag, index, tag_end)) = mid_line_html_open(line) {
            // A `<details>`/`<div>` opened mid-line (v1
            // `midLineHtmlOpen` in `splitSpecialBlocks`):
            // a closed details lifts like a line-start
            // one, a closed div unwraps to its inner
            // markdown, an unclosed one drops its tags
            // so the text already arrived stays visible.
            match details_close(&lines, i - 1, tag) {
                None => {
                    stripping_html_tags = true;
                    para.push(strip_html_block_tags(line));
                }
                Some((close_line, tag_start, inline_end)) => {
                    let before = &line[..index];
                    let raw_inner = if close_line == i - 1 {
                        line[tag_end..tag_start].to_owned()
                    } else {
                        let mut parts = vec![line[tag_end..].to_owned()];
                        parts.extend(lines[i..close_line].iter().map(|l| (*l).to_owned()));
                        parts.push(lines[close_line][..tag_start].to_owned());
                        parts.join("\n")
                    };
                    let tail = &lines[close_line][inline_end..];
                    if tag == b"details" {
                        if !before.trim().is_empty() {
                            para.push(before.trim_end().to_owned());
                        }
                        flush(&mut para, &mut blocks);
                        let (summary, body) = parse_details_inner(&raw_inner);
                        blocks.push(Block::Details {
                            summary,
                            body,
                            open: details_is_open(&line[index + "<details".len()..tag_end - 1]),
                        });
                        if !tail.trim().is_empty() {
                            para.push(tail.trim().to_owned());
                        }
                    } else {
                        // The unwrapped text rejoins the
                        // prose segment it opened in, so
                        // inner markdown blocks still lift
                        // without splitting the paragraph
                        // before it.
                        let mut segment = para.join("\n");
                        if !segment.is_empty() {
                            segment.push('\n');
                        }
                        para.clear();
                        segment.push_str(&format!("{before}{raw_inner}{tail}"));
                        blocks.extend(parse_blocks(&segment));
                    }
                    i = close_line + 1;
                }
            }
        } else if stripping_html_tags && has_html_block_tag(line) {
            para.push(strip_html_block_tags(line));
        } else if let Some((attrs, tag_end)) = details_open_tag(line)
            && let Some((close_line, tag_start, inline_end)) =
                details_close(&lines, i - 1, b"details")
        {
            // Closed top-level `<details>` (v1
            // `splitSpecialBlocks`): lift the disclosure;
            // an unclosed one stays prose below so
            // streaming text renders until it closes.
            flush(&mut para, &mut blocks);
            let raw_inner = if close_line == i - 1 {
                line[tag_end..tag_start].to_owned()
            } else {
                let mut parts = vec![line[tag_end..].to_owned()];
                parts.extend(lines[i..close_line].iter().map(|l| (*l).to_owned()));
                parts.push(lines[close_line][..tag_start].to_owned());
                parts.join("\n")
            };
            let (summary, body) = parse_details_inner(&raw_inner);
            blocks.push(Block::Details {
                summary,
                body,
                open: details_is_open(attrs),
            });
            let tail = lines[close_line][inline_end..].trim();
            if !tail.is_empty() {
                blocks.extend(parse_blocks(tail));
            }
            i = close_line + 1;
        } else if !para.is_empty()
            && let Some(level) = setext_level(line)
        {
            // Setext underline: the paragraph above is
            // the heading (multi-line joins like prose),
            // so `Title\n---` is an h2, not prose + rule.
            blocks.push(Block::Heading {
                level,
                text: para.join(" "),
            });
            para.clear();
        } else if trimmed.is_empty() {
            flush(&mut para, &mut blocks);
        } else if let Some((level, head)) = atx_heading(trimmed) {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Heading {
                level,
                text: head.to_owned(),
            });
        } else if thematic_break(line) {
            flush(&mut para, &mut blocks);
            blocks.push(Block::Rule);
        } else if let Some(quote) = trimmed.strip_prefix("> ") {
            flush(&mut para, &mut blocks);
            let mut text = quote.to_owned();
            while i < lines.len() {
                match lines[i].trim().strip_prefix("> ") {
                    Some(more) => {
                        text.push(' ');
                        text.push_str(more);
                        i += 1;
                    }
                    None => break,
                }
            }
            blocks.push(Block::Quote(text));
        } else if let Some((start, marker, first)) = list_item(trimmed)
            // CommonMark: an ordered list only interrupts a
            // paragraph when it starts at 1 ("…in 2026. Next"
            // style lines stay prose).
            && (para.is_empty() || start.is_none_or(|n| n == 1))
        {
            flush(&mut para, &mut blocks);
            let mut items = vec![first.to_owned()];
            while i < lines.len() {
                match list_item(lines[i].trim()) {
                    // Same marker continues the list; a
                    // changed bullet/delimiter (or bullet
                    // after numbers) is a new block, parsed
                    // on the next pass. A thematic break
                    // ends the list (`- - -` after an item
                    // is a rule).
                    Some((_, next_marker, item))
                        if next_marker == marker && !thematic_break(lines[i]) =>
                    {
                        items.push(item.to_owned());
                        i += 1;
                    }
                    _ => break,
                }
            }
            blocks.push(Block::List { start, items });
        } else if trimmed.starts_with('|') {
            flush(&mut para, &mut blocks);
            let mut raw = vec![split_table_row(trimmed)];
            while i < lines.len() {
                let next = lines[i].trim();
                if next.starts_with('|') {
                    raw.push(split_table_row(next));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(table_block(raw));
        } else {
            para.push(trimmed.to_owned());
        }
    }
    flush(&mut para, &mut blocks);
    blocks
}

/// A line-start `<details …>` open tag (v1
/// `DETAILS_OPEN_RE`: up to 3 leading spaces,
/// case-insensitive): its attribute text and the byte
/// index just past `>`.
fn details_open_tag(line: &str) -> Option<(&str, usize)> {
    let indent = line.bytes().take_while(|b| *b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let lower = rest.as_bytes().to_ascii_lowercase();
    if !lower.starts_with(b"<details") {
        return None;
    }
    let after = &rest["<details".len()..];
    // v1 requires whitespace before attributes or the
    // bare `>`; `<detailsx>` is another tag.
    if !(after.starts_with('>') || after.starts_with(char::is_whitespace)) {
        return None;
    }
    let end = after.find('>')?;
    Some((&after[..end], indent + "<details".len() + end + 1))
}

/// The `open` attribute (v1's `\bopen(?:\s*=\s*…)?\b`
/// over the attribute text): a word-boundary `open`,
/// valued or bare.
fn details_is_open(attrs: &str) -> bool {
    let lower = attrs.as_bytes().to_ascii_lowercase();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    lower.windows(4).enumerate().any(|(at, w)| {
        w == b"open"
            && (at == 0 || !word(lower[at - 1]))
            && lower.get(at + 4).is_none_or(|b| !word(*b))
    })
}

/// A `<details>`/`<div>` opened mid-line (v1
/// `midLineHtmlOpen`): prose before it, not escaped,
/// outside a code span. Returns the tag name, its
/// byte index, and the index past `>`. Only the
/// first such tag on the line is considered, as v1.
fn mid_line_html_open(line: &str) -> Option<(&'static [u8], usize, usize)> {
    let lower = line.as_bytes().to_ascii_lowercase();
    let mut at = 0;
    let (tag, index, tag_end) = loop {
        let rel = lower[at..].iter().position(|b| *b == b'<')?;
        let start = at + rel;
        let found = [b"details".as_slice(), b"div".as_slice()]
            .into_iter()
            .find(|name| {
                lower[start + 1..].starts_with(name)
                    && lower
                        .get(start + 1 + name.len())
                        .is_some_and(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
            });
        match found {
            Some(name) => {
                let gt = lower[start..].iter().position(|b| *b == b'>')? + start;
                break (name, start, gt + 1);
            }
            None => at = start + 1,
        }
    };
    if index == 0 || line[..index].trim().is_empty() || line.as_bytes()[index - 1] == b'\\' {
        return None;
    }
    // An odd run of backticks before the tag means it
    // sits inside a code span; escaped ticks don't count.
    let mut ticks = 0usize;
    let mut bytes = line[..index].bytes().peekable();
    while let Some(b) = bytes.next() {
        match b {
            b'\\' if bytes.peek() == Some(&b'`') => {
                let _ = bytes.next();
            }
            b'`' => ticks += 1,
            _ => {}
        }
    }
    ticks.is_multiple_of(2).then_some((tag, index, tag_end))
}

/// Whether the line carries a details/div/summary tag
/// (v1's `strippingHtmlTags` continuation check).
fn has_html_block_tag(line: &str) -> bool {
    let lower = line.as_bytes().to_ascii_lowercase();
    [
        b"<details".as_slice(),
        b"<div".as_slice(),
        b"<summary".as_slice(),
    ]
    .into_iter()
    .any(|tag| find_tag(&lower, tag, 0).is_some())
        || [
            b"</details".as_slice(),
            b"</div".as_slice(),
            b"</summary".as_slice(),
        ]
        .into_iter()
        .any(|tag| find_tag(&lower, tag, 0).is_some())
}

/// The line with details/div/summary tags removed (v1
/// `stripHtmlBlockTags`): a summary close reads as
/// `: ` so its words stay a label for what follows.
fn strip_html_block_tags(line: &str) -> String {
    let lower = line.as_bytes().to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while at < line.len() {
        let Some(rel) = lower[at..].iter().position(|b| *b == b'<') else {
            break;
        };
        let start = at + rel;
        let rest = &lower[start..];
        let name = [
            b"</summary".as_slice(),
            b"</details".as_slice(),
            b"</div".as_slice(),
            b"<summary".as_slice(),
            b"<details".as_slice(),
            b"<div".as_slice(),
        ]
        .into_iter()
        .find(|name| {
            rest.starts_with(name)
                && rest
                    .get(name.len())
                    .is_some_and(|b| !(b.is_ascii_alphanumeric() || *b == b'_'))
        });
        let Some(name) = name else {
            out.push_str(&line[at..=start]);
            at = start + 1;
            continue;
        };
        let Some(gt) = rest.iter().position(|b| *b == b'>') else {
            break;
        };
        out.push_str(&line[at..start]);
        if name == b"</summary" && rest[name.len()..gt].iter().all(u8::is_ascii_whitespace) {
            out.push_str(": ");
        }
        at = start + gt + 1;
    }
    out.push_str(&line[at..]);
    out
}

/// Find the close tag closing the `tag` block opened
/// at `start` (v1 `findDetailsClose`/`detailsLine`):
/// nested same tags deepen, literal tags inside
/// fenced examples are ignored. Returns the close
/// line, the tag's byte start in it, and the index
/// past `>`.
fn details_close(lines: &[&str], start: usize, name: &[u8]) -> Option<(usize, usize, usize)> {
    let mut depth = 0usize;
    let mut fence: Option<(u8, usize)> = None;
    for (i, line) in lines.iter().enumerate().skip(start) {
        if let Some((marker, len, rest)) = fence_marker(line) {
            match fence {
                Some((open_marker, open_len)) => {
                    if marker == open_marker && len >= open_len && rest.trim().is_empty() {
                        fence = None;
                    }
                    continue;
                }
                None => {
                    if !(marker == b'`' && rest.contains('`')) {
                        fence = Some((marker, len));
                        continue;
                    }
                }
            }
        } else if fence.is_some() {
            continue;
        }
        let lower = line.as_bytes().to_ascii_lowercase();
        let mut at = 0;
        while at < lower.len() {
            let Some(rel) = lower[at..].iter().position(|b| *b == b'<') else {
                break;
            };
            let tag = at + rel;
            let closing = lower[tag..].starts_with(b"</")
                && lower
                    .get(tag + 2..)
                    .is_some_and(|rest| rest.starts_with(name));
            let opening = lower[tag + 1..].starts_with(name);
            if !closing && !opening {
                at = tag + 1;
                continue;
            }
            let name_end = tag + if closing { 2 } else { 1 } + name.len();
            // `\b` after the tag name, then up to `>`.
            if lower
                .get(name_end)
                .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
            {
                at = tag + 1;
                continue;
            }
            let Some(gt) = lower[name_end..].iter().position(|b| *b == b'>') else {
                break;
            };
            let inline_end = name_end + gt + 1;
            if closing {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((i, tag, inline_end));
                }
            } else {
                depth += 1;
            }
            at = inline_end;
        }
    }
    None
}

/// A fence marker line (v1 `FENCE_RE`): up to 3 leading
/// spaces, then 3+ backticks or tildes; marker byte,
/// run length, and the info text after it.
fn fence_marker(line: &str) -> Option<(u8, usize, &str)> {
    let indent = line.bytes().take_while(|b| *b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let marker = *rest.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let len = rest.bytes().take_while(|b| *b == marker).count();
    (len >= 3).then_some((marker, len, &rest[len..]))
}

/// A fence opener: a marker line whose info string
/// may not hold a backtick on a backtick fence (that
/// is an inline code span, v1 `FENCE_LINE`); tilde
/// info may hold backticks.
fn fence_open(line: &str) -> Option<(u8, usize, &str)> {
    let (marker, len, info) = fence_marker(line)?;
    (!(marker == b'`' && info.contains('`'))).then_some((marker, len, info))
}

/// Summary + body of a details block (v1
/// `parseDetailsInner`): the first `<summary>` names
/// it (tags stripped, entities decoded one pass,
/// whitespace collapsed, empty reads "Details"), the
/// rest is the body with blank edge lines trimmed.
fn parse_details_inner(raw: &str) -> (String, String) {
    let lower = raw.as_bytes().to_ascii_lowercase();
    let summary_tag = find_tag(&lower, b"<summary", 0).and_then(|start| {
        let gt = lower[start..].iter().position(|b| *b == b'>')? + start;
        let close = find_tag(&lower, b"</summary", gt + 1)?;
        let close_gt = lower[close..].iter().position(|b| *b == b'>')? + close;
        Some((start, gt + 1, close, close_gt + 1))
    });
    let Some((start, inner_start, inner_end, end)) = summary_tag else {
        return ("Details".to_owned(), trim_blank_edges(raw));
    };
    let summary = clean_summary(&raw[inner_start..inner_end]);
    let body = trim_blank_edges(&format!("{}\n{}", &raw[..start], &raw[end..]));
    (summary, body)
}

/// Byte index of an HTML tag open in ASCII-lowered
/// bytes, with a word boundary after the tag name.
fn find_tag(lower: &[u8], tag: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    while at + tag.len() <= lower.len() {
        let rel = lower[at..].windows(tag.len()).position(|w| w == tag)?;
        let start = at + rel;
        let after = lower.get(start + tag.len());
        if after.is_none_or(|b| !(b.is_ascii_alphanumeric() || *b == b'_')) {
            return Some(start);
        }
        at = start + 1;
    }
    None
}

/// v1 `cleanSummary`: tags become spaces, the five
/// named entities decode in one pass (an escaped
/// entity stays text), whitespace collapses.
fn clean_summary(raw: &str) -> String {
    let mut plain = String::new();
    let mut rest = raw;
    while let Some(open) = rest.find('<') {
        plain.push_str(&rest[..open]);
        match rest[open..].find('>') {
            Some(close) => {
                plain.push(' ');
                rest = &rest[open + close + 1..];
            }
            None => {
                rest = &rest[open..];
                break;
            }
        }
    }
    plain.push_str(rest);
    let mut decoded = String::new();
    let mut rest = plain.as_str();
    while let Some(amp) = rest.find('&') {
        decoded.push_str(&rest[..amp]);
        let tail = &rest[amp..];
        let entity = ["&amp;", "&quot;", "&#39;", "&lt;", "&gt;"]
            .iter()
            .find(|e| tail.len() >= e.len() && tail[..e.len()].eq_ignore_ascii_case(e));
        match entity {
            Some(e) => {
                decoded.push(match *e {
                    "&amp;" => '&',
                    "&quot;" => '"',
                    "&#39;" => '\'',
                    "&lt;" => '<',
                    _ => '>',
                });
                rest = &tail[e.len()..];
            }
            None => {
                decoded.push('&');
                rest = &tail[1..];
            }
        }
    }
    decoded.push_str(rest);
    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        "Details".to_owned()
    } else {
        collapsed
    }
}

/// v1 `trimBlankEdgeLines`.
fn trim_blank_edges(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| !l.trim().is_empty());
    let Some(start) = start else {
        return String::new();
    };
    let end = lines
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .unwrap_or(start);
    lines[start..=end].join("\n")
}

/// Split a table row on unescaped pipes (v1
/// `splitTableRow`): `\|` is a literal pipe in the
/// cell, the empty ends a leading/trailing pipe makes
/// drop, cells trim. Pipes inside code spans still
/// split, as in GFM.
fn split_table_row(line: &str) -> Vec<String> {
    let mut cells: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            cell.push('|');
            chars.next();
        } else if ch == '|' {
            cells.push(std::mem::take(&mut cell));
        } else {
            cell.push(ch);
        }
    }
    cells.push(cell);
    if cells.len() > 1 && cells[0].trim().is_empty() {
        cells.remove(0);
    }
    if cells.len() > 1 && cells[cells.len() - 1].trim().is_empty() {
        cells.pop();
    }
    cells.iter().map(|c| c.trim().to_owned()).collect()
}

/// A delimiter row's alignments (v1
/// `delimiterAlignments`): every cell `:?-+:?` and the
/// count matching the header, else not a delimiter.
fn delimiter_aligns(cells: &[String], width: usize) -> Option<Vec<TableAlign>> {
    if cells.len() != width {
        return None;
    }
    let mut aligns = Vec::with_capacity(width);
    for cell in cells {
        let dashes = cell.trim_matches(':');
        if dashes.is_empty() || !dashes.bytes().all(|b| b == b'-') {
            return None;
        }
        aligns.push(
            if cell.len() > 1 && cell.starts_with(':') && cell.ends_with(':') {
                TableAlign::Center
            } else if cell.ends_with(':') {
                TableAlign::Right
            } else {
                TableAlign::Left
            },
        );
    }
    Some(aligns)
}

/// Raw pipe rows into a table block: a delimiter second
/// row sets the alignments and drops out (a body row
/// holding `---` is data, never dropped); body rows pad
/// to the header width, extra cells drop (v1 `tableAt`).
/// No delimiter keeps every row, padded to the widest.
fn table_block(mut raw: Vec<Vec<String>>) -> Block {
    let aligns = if raw.len() > 1 {
        delimiter_aligns(&raw[1], raw[0].len())
    } else {
        None
    };
    let (width, aligns) = match aligns {
        Some(aligns) => {
            raw.remove(1);
            (raw[0].len(), aligns)
        }
        None => {
            let width = raw.iter().map(Vec::len).max().unwrap_or(0);
            (width, vec![TableAlign::Left; width])
        }
    };
    for row in &mut raw {
        row.resize(width, String::new());
    }
    Block::Table { rows: raw, aligns }
}

/// Inline runs: `code`, **bold**, *italic*, ~~strike~~,
/// [label](url). Returns plain text + spans + strike ranges.
fn parse_inline(src: &str, t: Tokens) -> (String, Vec<Span>, Vec<(usize, usize)>) {
    let mut out = String::new();
    let mut spans = Vec::new();
    let mut strikes = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < src.len() {
        let rest = &src[i..];
        let (marker, kind) = if rest.starts_with("**") {
            ("**", 0)
        } else if rest.starts_with("~~") {
            ("~~", 1)
        } else if rest.starts_with('`') {
            ("`", 2)
        } else if rest.starts_with('*') || rest.starts_with('_') {
            (&rest[..1], 3)
        } else if rest.starts_with('[') {
            ("[", 4)
        } else {
            ("", 9)
        };
        if kind == 9 {
            let ch_len = rest.chars().next().map_or(1, char::len_utf8);
            out.push_str(&rest[..ch_len]);
            i += ch_len;
            continue;
        }
        if kind == 4 {
            if let Some(close) = rest.find("](")
                && let Some(end) = rest[close..].find(')')
            {
                let label_text = &rest[1..close];
                let start = out.len();
                out.push_str(label_text);
                spans.push(
                    Span::new(start, out.len())
                        .weight(600.0)
                        .underline(t.dim(0.45)),
                );
                i += close + end + 1;
                continue;
            }
            out.push('[');
            i += 1;
            continue;
        }
        let after = i + marker.len();
        if let Some(rel) = src[after..].find(marker) {
            let inner = &src[after..after + rel];
            if inner.is_empty() || (kind == 3 && (inner.starts_with(' ') || inner.ends_with(' '))) {
                out.push_str(marker);
                i = after;
                continue;
            }
            let start = out.len();
            out.push_str(inner);
            let end = out.len();
            match kind {
                0 => spans.push(Span::new(start, end).weight(700.0)),
                1 => strikes.push((start, end)),
                // v1 inline code is CODE.size 13 on 14px
                // prose (`inlineCodeSizeRatio` 13/14,
                // `inlineCodePaddingX` 5.6 in
                // native/markdown.ts at 4dcaca7), not
                // prose-sized mono: at 14 the chip ran
                // ~15px wide on the rich-bottom ref line.
                2 => spans.push(Span::new(start, end).mono().size(13.0).bg(t.code_bg, 5.6)),
                _ => spans.push(Span::new(start, end).italic()),
            }
            i = after + rel + marker.len();
        } else {
            out.push_str(marker);
            i = after;
            let _ = bytes;
        }
    }
    (out, spans, strikes)
}

/// Key of the active find match's highlight, the scroll
/// target a jump reveals (v1 registers the marked element
/// for the same job, `find/mark.ts`).
pub const FIND_ACTIVE_KEY: &str = "find-active";

/// What the transcript paints for an open find session
/// (v1 `find/mark.ts`): the searched query washes every
/// match quietly, and the one active match — the
/// `active`-th rendered occurrence in this turn, when the
/// jump target lands here — paints stronger and keyed
/// [`FIND_ACTIVE_KEY`] for scroll reveal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindMark {
    /// The searched query (v1 `session.searched`).
    pub query: String,
    /// The active match, when a jump target is known.
    pub target: Option<FindTarget>,
    /// Local fold fallback when no target is known: the
    /// `find_index`-th rendered occurrence in transcript
    /// order paints active ([`view`] sets this from the
    /// find bar's index; exact once every daemon hit is a
    /// loaded message match, approximate with tool/
    /// reasoning/unloaded hits — the target seam is exact).
    pub local_index: Option<usize>,
}

/// Per-turn find painting state: counts rendered matches
/// in tree order so the active occurrence is exact within
/// the turn's prose/code/table/diff/user text. Chrome
/// (footers, fold labels, edited card) never counts.
#[derive(Debug, Clone)]
struct FindPaint {
    query: String,
    active: Option<usize>,
    seen: usize,
    /// Fences this paint opened for the active match
    /// (v1 `expandCode`), by content key: a jump
    /// writes them to reader state
    /// ([`persist_expand_code`]) so the fence stays
    /// open after stepping past it, until Show less.
    expand_keys: Vec<String>,
    /// Collapsed diffs this paint uncollapsed for the
    /// active match, likewise written by a jump.
    uncollapse_keys: Vec<String>,
}

impl FindPaint {
    fn new(query: &str, active: Option<usize>) -> Option<Self> {
        (!query.is_empty()).then(|| Self {
            query: query.to_owned(),
            active,
            seen: 0,
            expand_keys: Vec::new(),
            uncollapse_keys: Vec::new(),
        })
    }

    /// Matches in `text` counted as the fence body
    /// paints them, line by line, so a query spanning
    /// a newline counts nowhere, as on screen.
    fn line_matches(&self, text: &str) -> usize {
        text.lines()
            .map(|line| find_ranges(line, &self.query).len())
            .sum()
    }

    /// Whether the active match sits in `hidden`, the
    /// part of a fence past its shown first chunk (or
    /// the whole body of a collapsed diff): v1
    /// `useFindJump` opens that fence first
    /// (`expandCode`: expanded, not collapsed), so the
    /// match exists to reveal instead of the jump
    /// landing on a `CodeMore` footer.
    fn active_in_hidden(&self, shown: &str, hidden: &str) -> bool {
        let Some(active) = self.active else {
            return false;
        };
        let start = self.seen + self.line_matches(shown);
        (start..start + self.line_matches(hidden)).contains(&active)
    }

    /// Count `hidden`'s matches without painting
    /// them, so matches after a folded fence keep
    /// their occurrence numbers (the active index is
    /// counted over the whole answer, hidden lines
    /// included).
    fn skip_hidden(&mut self, hidden: &str) {
        self.seen += self.line_matches(hidden);
    }

    /// Wash + active highlights for one rendered text.
    fn highlights(&mut self, text: &str) -> Vec<TextHighlight> {
        find_ranges(text, &self.query)
            .into_iter()
            .map(|(start, end)| {
                let at = self.seen;
                self.seen += 1;
                if self.active == Some(at) {
                    // Active match: stronger amber + ring so
                    // it reads at a glance over the wash.
                    TextHighlight::new(start..end, hue(0x00FF_9800).alpha(0.55))
                        .ring(hue(0x00E6_5100).alpha(0.9), 1.0)
                        .key(FIND_ACTIVE_KEY)
                } else {
                    TextHighlight::new(start..end, hue(0x00FF_D54F).alpha(0.38))
                }
            })
            .collect()
    }
}

/// Apply `find`'s highlights for `text` to `el`.
fn paint_find(el: El, text: &str, find: &mut Option<FindPaint>) -> El {
    match find {
        Some(paint) => el.text_highlights(paint.highlights(text)),
        None => el,
    }
}

// ------------------------------------------------------------ RTL prose

/// v1 `majorityDirection` (packages/koko-client
/// textDirection.ts at 9f61367, #1875): a prose block takes
/// the direction of most of its strong letters, so mostly
/// Arabic/Hebrew prose aligns right even when it opens with
/// an English term, and one English sentence inside it does
/// not flip the rest. Fenced/inline code, display math,
/// link targets, and URLs do not count; they stay
/// left-to-right either way. No letters, or an even split,
/// decides nothing (false: the surrounding LTR stands).
fn majority_rtl(text: &str) -> bool {
    let prose = strip_fenced_code(text);
    let prose = strip_span(&prose, "$$", "$$");
    let prose = strip_span(&prose, "`", "`");
    let prose = strip_link_targets(&prose);
    let prose = strip_urls(&prose);
    let (mut rtl, mut ltr) = (0u32, 0u32);
    for ch in prose.chars() {
        match strong_direction(ch as u32) {
            Some(true) => rtl += 1,
            Some(false) => ltr += 1,
            None => {}
        }
    }
    rtl > ltr
}

/// v1 `stripFencedCode`: a fence opens with 3+ backticks or
/// tildes (backtick fences carry no backtick in the info
/// string) and closes with at least as many of the same
/// marker alone on a line; unclosed runs to the end.
fn strip_fenced_code(text: &str) -> String {
    let mut kept = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    for line in text.lines() {
        // Up to three leading spaces, as v1's fence regex.
        let indent = line.bytes().take_while(|b| *b == b' ').count().min(3);
        let trimmed = &line[indent..];
        let marker = trimmed.as_bytes().first().copied();
        let run = marker.map_or(0, |m| trimmed.bytes().take_while(|b| *b == m).count());
        let is_fence = matches!(marker, Some(b'`' | b'~')) && run >= 3;
        if let Some((open, len)) = fence {
            if is_fence && marker == Some(open) && run >= len && trimmed[run..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        if is_fence && !(marker == Some(b'`') && trimmed[run..].contains('`')) {
            fence = marker.map(|m| (m, run));
            continue;
        }
        kept.push(line);
    }
    kept.join("\n")
}

/// Remove `open`…`close` spans (v1's `$$…$$` and `` `…` ``
/// regexes); an unclosed opener is left as prose.
fn strip_span(text: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find(close) else { break };
        out.push_str(&rest[..at]);
        out.push(' ');
        rest = &after[end + close.len()..];
    }
    out.push_str(rest);
    out
}

/// v1 `](url)` -> `]`: link targets do not count, labels do.
fn strip_link_targets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let Some(end) = after.find(')') else { break };
        out.push_str(&rest[..at + 1]);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// v1 `https?://\S+` removal.
fn strip_urls(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let at = [rest.find("http://"), rest.find("https://")]
            .into_iter()
            .flatten()
            .min();
        let Some(at) = at else { break };
        out.push_str(&rest[..at]);
        out.push(' ');
        let tail = &rest[at..];
        let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Strong-letter direction by v1's script ranges: `Some(true)`
/// right-to-left (Hebrew, Arabic + supplements/presentation
/// forms, Syriac, Thaana, NKo, Samaritan, Mandaic, Adlam,
/// Old South/North Arabian), `Some(false)` left-to-right,
/// `None` weak/neutral (digits incl. Arabic-Indic, marks,
/// punctuation, emoji). Explicit LRM/RLM are not counted by
/// v1's majority rule either.
fn strong_direction(code: u32) -> Option<bool> {
    const RTL: &[(u32, u32)] = &[
        (0x05d0, 0x05ea),
        (0x05f0, 0x05f2),
        (0x0620, 0x064a),
        (0x066e, 0x06d3),
        (0x06d5, 0x06dc),
        (0x06e5, 0x06e6),
        (0x06ee, 0x06fc),
        (0x06ff, 0x06ff),
        (0x0700, 0x074a),
        (0x0750, 0x077f),
        (0x0780, 0x07b1),
        (0x07ca, 0x07ea),
        (0x0800, 0x083e),
        (0x0840, 0x085b),
        (0x0860, 0x086a),
        (0x0870, 0x088e),
        (0x08a0, 0x08ff),
        (0x10a60, 0x10a9f),
        (0x10ac0, 0x10aff),
        (0xfb1d, 0xfb4f),
        (0xfb50, 0xfdff),
        (0xfe70, 0xfeff),
        (0x1e900, 0x1e95f),
        (0x1ee00, 0x1eeff),
    ];
    const LTR: &[(u32, u32)] = &[
        (0x0041, 0x005a),
        (0x0061, 0x007a),
        (0x00c0, 0x024f),
        (0x0250, 0x02af),
        (0x0370, 0x052f),
        (0x0531, 0x058f),
        (0x0900, 0x167f),
        (0x1681, 0x180d),
        (0x1810, 0x1fff),
        (0x3040, 0x30ff),
        (0x3100, 0x31ff),
        (0x3400, 0x9fff),
        (0xa000, 0xafff),
        (0xac00, 0xd7af),
        (0xf900, 0xfaff),
        (0xff21, 0xff3a),
        (0xff41, 0xff5a),
        (0x10400, 0x104ff),
        (0x11000, 0x11fff),
        (0x16a00, 0x16fff),
        (0x20000, 0x2fa1f),
    ];
    // Weak digits inside/near the RTL blocks never decide.
    if matches!(code, 0x30..=0x39 | 0x660..=0x669 | 0x6f0..=0x6f9
        | 0x7c0..=0x7c9 | 0x8e0..=0x8e1 | 0xff10..=0xff19)
    {
        return None;
    }
    if RTL.iter().any(|(lo, hi)| (lo..=hi).contains(&&code)) {
        return Some(true);
    }
    LTR.iter()
        .any(|(lo, hi)| (lo..=hi).contains(&&code))
        .then_some(false)
}

/// Rich prose element at v1 metrics (14/23, selectable).
fn prose(src: &str, t: Tokens, size: f32, color: Color, find: &mut Option<FindPaint>) -> El {
    let (plain, spans, strikes) = parse_inline(src, t);
    let mut el = paint_find(rich(plain.clone(), spans), &plain, find)
        .font(font(size, 400.0).lh(23.0))
        .color(color)
        .wrap()
        .selectable(true);
    // v1 #1875: unclamped prose follows most of its words —
    // mostly Arabic/Hebrew aligns to the right edge of its
    // own box; LTR/undecided gets no added style, and the
    // column around it never flips.
    if majority_rtl(src) {
        el = el.align(Align::End);
    }
    for (start, end) in strikes {
        el = el.strike(start, end, None);
    }
    el
}

/// Row-state key for a code fence (v1 `useRowState`
/// keyed by the fence's content): language + body
/// lengths and a content hash, so the same fence
/// keeps its wrap choice across remounts and a
/// different fence never inherits it.
fn code_key(lang: &str, body: &str) -> String {
    content_key("code", lang, body)
}

/// v1 `lineChunks` (markdown.tsx at 4dcaca7): pieces
/// of at most 32 lines or 8192 UTF-16 units
/// (`TOOL_RESULT_LINE_LIMIT`/`_CHAR_LIMIT`); a piece
/// ends after its 32nd newline when that newline is
/// inside the char bound, else at the bound, never
/// splitting a surrogate pair. Empty text is one
/// empty piece, as v1.
fn line_chunks(text: &str) -> Vec<&str> {
    const LINE_LIMIT: usize = 32;
    const CHAR_LIMIT: usize = 8192;
    // Byte offset per UTF-16 unit index; a surrogate
    // pair's second unit maps to the char's start, so
    // v1's `end++` past a high surrogate lands on the
    // byte after the whole char.
    let mut byte_at: Vec<usize> = Vec::with_capacity(text.len() + 1);
    let mut newlines: Vec<usize> = Vec::new();
    let mut unit = 0usize;
    for (byte, ch) in text.char_indices() {
        if ch == '\n' {
            newlines.push(unit);
        }
        for _ in 0..ch.len_utf16() {
            byte_at.push(byte);
            unit += 1;
        }
    }
    byte_at.push(text.len());
    let total = unit;
    let mut chunks = Vec::new();
    let mut start = 0usize;
    let mut next_newline = 0usize;
    while start < total {
        let mut end = total.min(start + CHAR_LIMIT);
        let mut lines = 1usize;
        while next_newline < newlines.len() && newlines[next_newline] < end {
            if lines == LINE_LIMIT {
                end = newlines[next_newline] + 1;
            }
            lines += 1;
            next_newline += 1;
        }
        // v1: a high surrogate at the cut extends it by
        // one unit so the pair stays in this piece.
        if end < total && end > start {
            let last_byte = byte_at[end - 1];
            if text[last_byte..]
                .chars()
                .next()
                .is_some_and(|ch| ch.len_utf16() == 2)
                && byte_at[end] == last_byte
            {
                end += 1;
                if next_newline < newlines.len() && newlines[next_newline] == end - 1 {
                    next_newline += 1;
                }
            }
        }
        chunks.push(&text[byte_at[start]..byte_at[end]]);
        start = end;
    }
    if chunks.is_empty() {
        chunks.push("");
    }
    chunks
}

/// v1 `codeMoreLabel`: a char-bound cut through one
/// line reads "Show remaining code"; a line-bound
/// preview counts the hidden lines.
fn code_more_label(text: &str, preview: &str) -> String {
    if !preview.ends_with('\n') {
        return "Show remaining code".to_owned();
    }
    let mut lines = usize::from(!text.ends_with('\n'));
    let mut rest = &text[preview.len()..];
    while let Some(at) = rest.find('\n') {
        lines += 1;
        rest = &rest[at + 1..];
    }
    format!(
        "Show {lines} more {}",
        if lines == 1 { "line" } else { "lines" }
    )
}

/// How wide a code ghost button paints: the header
/// toggle hugs its words, the `CodeMore` footer
/// button stretches (v1 `CodeMore`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CodeGhostWidth {
    Inline,
    Stretch,
}

/// v1 kit Button ghost sm: h24, px8, radius 8,
/// 12/500 ghost ink, ghost hover/press ink washes
/// (0.06 / 0.09 in kit/controls.ts at 4dcaca7).
fn code_ghost_button(
    key: &'static str,
    text: String,
    t: Tokens,
    width: CodeGhostWidth,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let button = row()
        .key(key)
        .role("button")
        .label(text.clone())
        .h(24.0)
        .items_center()
        .justify_center()
        .px(8.0)
        .radius(8.0)
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09))
        .on_press(on_press)
        .child(label(&text, 12.0, 500.0, t.dim(0.68)));
    let button = if width == CodeGhostWidth::Stretch {
        button.w_full()
    } else {
        button
    };
    // v1 kit Button keyboard stop: Tab reaches it,
    // Enter/Space press, focusVisible ring.
    crate::kit_keyboard_stop(button, t, true, false)
}

/// Whether a code header icon button is toggled on
/// (v1 `IconButton` `active`: accent tint, and hover/
/// press keep that tint instead of the ghost wash).
#[derive(Clone, Copy, PartialEq, Eq)]
enum CodeIconState {
    Rest,
    Active,
}

/// v1 kit `IconButton` size sm (kit/IconButton.tsx +
/// kit/controls.ts at 4dcaca7): a 24px square hit
/// box, radius 8, glyph centred, ghost hover/press
/// washes at rest.
fn code_icon_button(t: Tokens, state: CodeIconState) -> El {
    let button = row()
        .size(24.0, 24.0)
        .radius(8.0)
        .items_center()
        .justify_center()
        .role("button");
    if state == CodeIconState::Active {
        // `selected` accent tint: 0.16 dark / 0.11 light.
        button.fill(t.accent().alpha(if t.dark { 0.16 } else { 0.11 }))
    } else {
        button.hover(t.wash(0.06)).press_fill(t.wash(0.09))
    }
}

/// Copy-flash stamps, keyed per copy button: epoch
/// ms of the press and how long its check holds
/// (v1 `CopyAction` 1.4s, problem `useDetails` 1.5s).
/// Absent or older than the hold = copy glyph.
pub(crate) type CopiedAt = std::collections::HashMap<String, (i64, i64)>;

/// v1 `CopyAction`: the green check holds 1.4s.
const COPIED_FLASH_MS: i64 = 1400;

/// v1 `useDetails` (kit/Problem.tsx): the problem
/// detail copy check holds 1.5s.
const PROBLEM_COPIED_MS: i64 = 1500;

fn copied_fresh(at: i64, now: i64, hold_ms: i64) -> bool {
    (0..hold_ms).contains(&(now - at))
}

fn is_copied(copied: Option<&CopiedAt>, key: &str) -> bool {
    copied
        .and_then(|state| state.get(key))
        .is_some_and(|(at, hold)| copied_fresh(*at, epoch_now_ms(), *hold))
}

/// Poll tick for the copy flash (v1's reset timer):
/// drop expired stamps, report whether paint changed.
pub(crate) fn copied_tick(s: &mut State) -> bool {
    let now = epoch_now_ms();
    let before = s.copied_at.len();
    s.copied_at
        .retain(|_, (at, hold)| copied_fresh(*at, now, *hold));
    s.copied_at.len() != before
}

/// Whether a copy flash is still standing, so the
/// poll keeps running until it expires.
pub(crate) fn copied_pending(s: &State) -> bool {
    !s.copied_at.is_empty()
}

// ------------------------------------------------------------ retry countdown

/// A reported wait longer than this is not a
/// countdown a person watches (v1
/// `MAX_COUNTDOWN_MS`, retryNotice.ts at 4dcaca7).
const RETRY_MAX_COUNTDOWN_MS: i64 = 60 * 60 * 1000;

/// Milliseconds until the next attempt (v1
/// `retryRemainingMs`): clamped to the reported
/// delay so clock skew between daemon and client
/// never shows a negative or absurd wait. `None`
/// when there is nothing to count down: no
/// reported delay, a delay too long to watch, an
/// unparseable stamp, or a turn no longer running.
fn retry_remaining_ms(turn: &Turn, now_ms: Option<i64>) -> Option<i64> {
    let now_ms = now_ms?;
    if turn.retry_at_ms == 0 {
        return None;
    }
    let delay = turn.retry_delay_ms?;
    if delay > RETRY_MAX_COUNTDOWN_MS {
        return None;
    }
    Some(delay.min((turn.retry_at_ms + delay - now_ms).max(0)))
}

/// The reason on one clipped line (v1 `oneLine`):
/// first line, whitespace collapsed, cut at 180
/// graphemes with an ellipsis so a long provider
/// error never pushes the thread around and the
/// cut never splits a cluster.
fn retry_one_line(text: &str) -> String {
    let line: String = text
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if crate::text::exceeds_graphemes(&line, 180) {
        format!("{}\u{2026}", crate::text::grapheme_prefix(&line, 179))
    } else {
        line
    }
}

/// The stated wait in the daemon's words, as a byte
/// range (v1's `/\b[Rr]etrying (?:now|in under a
/// second|in \d+ (?:s|min))\b/`): the countdown
/// rewrites this span in place and keeps the rest
/// of the sentence, attempt included.
fn retry_stated_wait(text: &str) -> Option<std::ops::Range<usize>> {
    let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    for (at, _) in text.match_indices("etrying ") {
        if at == 0 {
            continue;
        }
        let start = at - 1;
        if !matches!(text.as_bytes()[start], b'R' | b'r')
            || (start > 0 && word(text.as_bytes()[start - 1]))
        {
            continue;
        }
        let rest = &text[at + "etrying ".len()..];
        let tail = if let Some(after) = rest.strip_prefix("now") {
            rest.len() - after.len()
        } else if let Some(after) = rest.strip_prefix("in under a second") {
            rest.len() - after.len()
        } else if let Some(after) = rest.strip_prefix("in ") {
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            let unit = &after[digits..];
            if digits == 0 || !(unit.starts_with(" s") || unit.starts_with(" min")) {
                continue;
            }
            rest.len() - unit.len() + if unit.starts_with(" min") { 4 } else { 2 }
        } else {
            continue;
        };
        let end = at + "etrying ".len() + tail;
        if end == text.len() || !word(text.as_bytes()[end]) {
            return Some(start..end);
        }
    }
    None
}

/// The notice line at `now_ms` (`None` once the
/// turn settles; v1 `retryNoticeText`): counting
/// down while live,
/// retrying now once due, settled text after. A
/// delay with no stated wait gains one, with its
/// attempt; an attempt with no delay never
/// invents a wait.
fn retry_notice_text(turn: &Turn, now_ms: Option<i64>) -> String {
    let text = retry_one_line(&turn.retry_notice);
    let Some(remaining) = retry_remaining_ms(turn, now_ms) else {
        return text;
    };
    let wait = if remaining <= 0 {
        "now".to_owned()
    } else if remaining <= 59_000 {
        format!("in {} s", (remaining + 999) / 1000)
    } else {
        format!("in {} min", (remaining + 59_999) / 60_000)
    };
    if let Some(stated) = retry_stated_wait(&text) {
        let verb = &text[stated.start..stated.start + 1];
        return format!(
            "{}{verb}etrying {wait}{}",
            &text[..stated.start],
            &text[stated.end..]
        );
    }
    let suffix = match turn.retry_attempt {
        Some(attempt) => {
            let of = match turn.retry_max {
                Some(max) if max >= attempt => format!(" of {max}"),
                _ => String::new(),
            };
            format!("Retrying {wait} (attempt {attempt}{of}).")
        }
        None => format!("Retrying {wait}."),
    };
    if text.is_empty() {
        suffix
    } else {
        format!("{text} {suffix}")
    }
}

/// Whether the selected thread's turn `idx` paints
/// live, for the retry row and its poll tick.
fn retry_live(s: &State, idx: usize) -> bool {
    let thread = if s
        .thread_at(s.selected)
        .is_some_and(|th| th.status == crate::Status::Running)
    {
        ThreadRun::Running
    } else {
        ThreadRun::Settled
    };
    turn_is_live(&s.transcript, idx, thread)
        && !s
            .transcript
            .get(idx)
            .is_some_and(crate::pal_consult::pal_only_turn)
}

/// Poll tick for the retry countdown (v1
/// `useLoaderSecond` while a wait stands): report
/// whether any live row's line moved to its next
/// second, so the poll repaints it once a second
/// instead of leaving the daemon's settled words.
pub(crate) fn retry_tick(s: &mut State) -> bool {
    let now = epoch_now_ms();
    let mut changed = false;
    for idx in 0..s.transcript.len() {
        if s.transcript[idx].retry_notice.is_empty() {
            continue;
        }
        let live = retry_live(s, idx);
        let line = retry_notice_text(&s.transcript[idx], live.then_some(now));
        if s.transcript[idx].retry_shown != line {
            s.transcript[idx].retry_shown = line;
            changed = true;
        }
    }
    changed
}

/// Whether a retry wait is still counting down, so
/// the poll keeps running until it comes due.
pub(crate) fn retry_pending(s: &State) -> bool {
    let now = epoch_now_ms();
    s.transcript.iter().enumerate().any(|(idx, turn)| {
        !turn.retry_notice.is_empty()
            && retry_remaining_ms(turn, retry_live(s, idx).then_some(now))
                .is_some_and(|left| left > 0)
    })
}

/// A code-header copy button (v1 `CopyAction code`):
/// pressing copies and swaps the glyph to a green
/// check labelled Copied for 1.4s.
fn code_copy_button(
    key: String,
    label: &str,
    body: &str,
    t: Tokens,
    copied: Option<&CopiedAt>,
) -> El {
    let flashed = is_copied(copied, &key);
    let body = body.to_owned();
    crate::kit_keyboard_stop(
        code_icon_button(t, CodeIconState::Rest)
            .label(if flashed { "Copied" } else { label })
            .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.copied_at
                    .insert(key.clone(), (epoch_now_ms(), COPIED_FLASH_MS));
                tx.copy(body.clone());
            })
            .child(
                icon(if flashed { &CHECK } else { &COPY }, 13.5).color(if flashed {
                    t.green
                } else {
                    t.dim(0.58)
                }),
            ),
        t,
        true,
        false,
    )
}

/// A fence's stored reader toggle (v1 `useRowState`):
/// `None` when the reader never pressed it (or no
/// state is carried), so the caller paints its
/// surface default.
fn stored_toggle(state: Option<&CodeWrap>, key: &str) -> Option<bool> {
    state.and_then(|state| state.get(key)).copied()
}

fn code_block(
    lang: &str,
    body: &str,
    t: Tokens,
    find: &mut Option<FindPaint>,
    wrap_state: Option<&CodeWrap>,
    expanded_state: Option<&CodeWrap>,
    copied: Option<&CopiedAt>,
) -> El {
    // v1 Transcript.tsx at 4dcaca7: desktop code
    // starts unwrapped; the header toggle flips the
    // fence's row state and the body soft-wraps
    // (`CodeChunk` `softWrap`), in preview surfaces
    // too (shared reader state, r86).
    let key = code_key(lang, body);
    let wrap = stored_toggle(wrap_state, &key).unwrap_or(false);
    // v1 Transcript.tsx at 4dcaca7: a fence longer
    // than one `lineChunks` piece paints only the
    // first piece until the reader expands it (header
    // Show more/less, footer `CodeMore`), in preview
    // surfaces too (shared reader state, r86).
    let chunks = line_chunks(body);
    let chunked = chunks.len() > 1 && expanded_state.is_some();
    let stored_expanded = stored_toggle(expanded_state, &key).unwrap_or(false);
    // v1 `expandCode`: a find jump whose active match
    // sits past the first chunk opens the fence, so
    // the match paints (keyed for the reveal) instead
    // of hiding behind `CodeMore`. The jump also
    // writes the opening to reader state
    // ([`persist_expand_code`], recording the key
    // here), so it stays open until Show less, as
    // v1's row-state write does.
    let hidden: &str = if chunked {
        &body[chunks[0].len()..]
    } else {
        ""
    };
    let find_opens = chunked
        && find
            .as_ref()
            .is_some_and(|paint| paint.active_in_hidden(chunks[0], hidden));
    if find_opens && let Some(paint) = find.as_mut() {
        paint.expand_keys.push(key.clone());
    }
    let expanded = stored_expanded || find_opens;
    let shown: &str = if chunked && !expanded {
        chunks[0]
    } else {
        body
    };
    // v1 `CodeHeader` wrap toggle: IconButton sm,
    // glyph 13, active while wrapped.
    let mut wrap_button = code_icon_button(
        t,
        if wrap {
            CodeIconState::Active
        } else {
            CodeIconState::Rest
        },
    )
    .label(if wrap {
        "Disable line wrap"
    } else {
        "Wrap lines"
    })
    .child(icon(&WRAP_ICON, 13.0).color(if wrap { t.accent_fg() } else { t.dim(0.58) }));
    let wrap_enabled = wrap_state.is_some();
    if wrap_enabled {
        let wrap_key = key.clone();
        wrap_button = wrap_button.on_press(move |s: &mut State| {
            s.code_wrap.insert(wrap_key.clone(), !wrap);
        });
    }
    // v1 kit IconButton keyboard stop; no press
    // means no Tab stop (kit `tabIndex={-1}`
    // without onClick).
    let wrap_button = crate::kit_keyboard_stop(wrap_button, t, wrap_enabled, false);
    // v1 kit.tsx `codeBar` (4dcaca7): min-height
    // 38, pl12 pr8 py5, gap6, borderLight rule
    // under; language 12/18 weight 500
    // textSecondary mono, truncated.
    let mut header = row()
        .key("code-header")
        .h(38.0)
        .items_center()
        .gap(6.0)
        .pl(12.0)
        .pr(8.0)
        .child(
            label(lang, 12.0, 500.0, t.dim(0.58))
                .font(font(12.0, 500.0).mono().lh(18.0))
                .truncate(),
        )
        .child(el().grow(1.0));
    if chunked {
        // v1 `CodeHeader` expand toggle, before wrap.
        let expand_key = key.clone();
        header = header.child(code_ghost_button(
            "code-expand",
            if expanded { "Show less" } else { "Show more" }.to_owned(),
            t,
            CodeGhostWidth::Inline,
            move |s: &mut State| {
                s.code_expanded.insert(expand_key.clone(), !expanded);
            },
        ));
    }
    let header = header.child(wrap_button).child(code_copy_button(
        format!("copy:{key}"),
        "Copy code",
        body,
        t,
        copied,
    ));
    let mut lines: Vec<El> = Vec::new();
    for line in shown.lines() {
        let (plain, spans) = highlight(line, t);
        let line_el = rich(plain.clone(), spans)
            .font(font(13.0, 400.0).mono().lh(20.0))
            .color(t.text);
        // Wrapped lines soft-wrap; unwrapped lines
        // truncate (v1 scrolls them horizontally in
        // the native code node, still owed here).
        let line_el = if wrap {
            line_el.wrap()
        } else {
            line_el.truncate()
        };
        lines.push(paint_find(line_el, &plain, find));
    }
    let mut body_el = col().key("code-body").px(12.0).pb(12.0);
    for line in lines {
        body_el = body_el.child(line);
    }
    if chunked && !expanded {
        // Hidden matches still count, or every later
        // match in the turn paints one occurrence off.
        if let Some(paint) = find.as_mut() {
            paint.skip_hidden(hidden);
        }
    }
    let mut shell = col()
        .key("code-block")
        .w_full()
        // CODE.radius 12 (4dcaca7, was 10.4) on the
        // unified shell: 1px borderLight rim over the
        // codeSurface well, corners clipped.
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .clip_rounded(crate::output_view::CARD_RADIUS)
        .fill(t.code_bg)
        .child(header)
        .child(el().h(1.0).w_full().fill(t.border_light()))
        .child(body_el);
    if chunked && !expanded {
        // v1 `CodeMore`: borderLight rule over a
        // padding-4 row holding the stretch ghost
        // button that expands the fence.
        let more_key = key;
        shell = shell
            .child(el().h(1.0).w_full().fill(t.border_light()))
            .child(col().key("code-more").padding(4.0).child(code_ghost_button(
                "code-more-button",
                code_more_label(body, chunks[0]),
                t,
                CodeGhostWidth::Stretch,
                move |s: &mut State| {
                    s.code_expanded.insert(more_key.clone(), true);
                },
            )));
    }
    shell
}

/// A `suggestion` fence tag (v1 `specialFences.ts`
/// `parseSuggestionTag` at 4dcaca7): the first
/// whitespace token, case-insensitive, is `suggestion`
/// or `suggestion:<range>`; anything else is not a
/// suggestion. Outer `None` = ordinary fence, inner =
/// the range as written (`None` when absent/empty).
fn suggestion_range(lang: &str) -> Option<Option<String>> {
    let first = lang.split_whitespace().next().unwrap_or("");
    let lower = first.to_lowercase();
    if lower == "suggestion" {
        return Some(None);
    }
    lower.strip_prefix("suggestion:")?;
    // The prefix is ASCII, so its byte length slices
    // the original token at the same place, keeping
    // the range's own casing.
    let range = first["suggestion:".len()..].trim();
    Some((!range.is_empty()).then(|| range.to_owned()))
}

/// v1 `SuggestionBlock` header words: the range in
/// parentheses when the tag carried one.
fn suggestion_title(range: Option<&str>) -> String {
    match range {
        Some(range) => format!("Suggested change ({range})"),
        None => "Suggested change".to_owned(),
    }
}

/// v1 `SuggestionBlock` body lines: every source line
/// prefixed `+ `, an empty body still one `+ ` line.
fn suggestion_lines(body: &str) -> Vec<String> {
    if body.is_empty() {
        return vec!["+ ".to_owned()];
    }
    body.lines().map(|line| format!("+ {line}")).collect()
}

/// A `suggestion` fence (v1 `SuggestionBlock`,
/// markdown.tsx at 4dcaca7): the code shell and
/// `codeBar` header naming the suggested change (no
/// wrap toggle), copy takes the raw code without the
/// `+ ` prefixes, and the body sits on the diff-add
/// tint (`diffTint`: green at 0.16 dark / 0.12 light)
/// with green ink (`diffRunTheme`), soft-wrapped.
fn suggestion_block(
    range: Option<&str>,
    body: &str,
    t: Tokens,
    find: &mut Option<FindPaint>,
    copied: Option<&CopiedAt>,
) -> El {
    let header = row()
        .key("code-header")
        .h(38.0)
        .items_center()
        .gap(6.0)
        .pl(12.0)
        .pr(8.0)
        .child(
            label(&suggestion_title(range), 12.0, 500.0, t.dim(0.58))
                .font(font(12.0, 500.0).mono().lh(18.0))
                .truncate(),
        )
        .child(el().grow(1.0))
        .child(code_copy_button(
            content_key("copy-suggestion", range.unwrap_or(""), body),
            "Copy code",
            body,
            t,
            copied,
        ));
    let mut body_el = col()
        .key("suggestion-body")
        .px(9.6)
        .pt(6.0)
        .pb(8.0)
        .fill(t.green.alpha(if t.dark { 0.16 } else { 0.12 }));
    for line in suggestion_lines(body) {
        let (plain, spans) = highlight(&line, t);
        body_el = body_el.child(paint_find(
            rich(plain.clone(), spans)
                .font(font(13.0, 400.0).mono().lh(21.125))
                .color(t.green)
                .wrap(),
            &plain,
            find,
        ));
    }
    col()
        .key("suggestion-block")
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .clip_rounded(crate::output_view::CARD_RADIUS)
        .fill(t.code_bg)
        .child(header)
        .child(el().h(1.0).w_full().fill(t.border_light()))
        .child(body_el)
}

/// Fence tint slots (keyword, string, fn-name,
/// type/number): v1's markdown theme is the same
/// githubSyntax Primer slots as the editor
/// (docs/aa-mono-r47.md), so dark gets the Primer
/// dark slots and a color theme its syntax slots,
/// contrast-floored like the dock editor. Light
/// keeps the hues the seeded light fences measured.
fn fence_palette(t: Tokens) -> (Color, Color, Color, Color) {
    if let Some(syn) = t.syntax {
        let floor = |c: u32| {
            hue(crate::theme::ensure_contrast(
                c,
                if t.dark { 0x15_1515 } else { 0xF1_F0EA },
                3.0,
            ))
        };
        (
            floor(syn.keyword),
            floor(syn.string),
            floor(syn.func),
            floor(syn.constant),
        )
    } else if t.dark {
        (
            hue(0x00FF_7B72),
            hue(0x00A5_D6FF),
            hue(0x00D2_A8FF),
            hue(0x0079_C0FF),
        )
    } else {
        (
            hue(0x00D7_3A49),
            hue(0x0003_26A5),
            hue(0x006F_42C1),
            hue(0x0000_5CC5),
        )
    }
}

/// Tiny syntax tint (keyword/string/number/fn-name), v1 hues.
fn highlight(line: &str, t: Tokens) -> (String, Vec<Span>) {
    let (keyword, string, func, constant) = fence_palette(t);
    const KEYWORDS: &[&str] = &[
        "export", "async", "function", "const", "let", "mut", "return", "await", "pub", "fn",
        "loop", "if", "break", "struct", "impl", "for", "in", "match", "new", "true", "false",
    ];
    let mut spans = Vec::new();
    let mut i = 0;
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    while i < chars.len() {
        let (pos, ch) = chars[i];
        if ch == '\'' || ch == '"' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].1 != ch {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0 + 1
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(string));
            i = j + 1;
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let mut j = i;
            while j < chars.len() && (chars[j].1.is_ascii_alphanumeric() || chars[j].1 == '_') {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            let word = &line[pos..end];
            let next = line[end..].trim_start();
            if KEYWORDS.contains(&word) {
                spans.push(Span::new(pos, end).color(keyword));
            } else if next.starts_with('(') {
                spans.push(Span::new(pos, end).color(func));
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                spans.push(Span::new(pos, end).color(constant));
            }
            i = j;
        } else if ch.is_ascii_digit() {
            let mut j = i;
            while j < chars.len() && (chars[j].1.is_ascii_alphanumeric() || chars[j].1 == '.') {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(constant));
            i = j;
        } else {
            i += 1;
        }
    }
    (line.to_owned(), spans)
}

/// The fence tags that mean a diff (v1
/// `isDiffLanguage`, diffFence.ts at 4dcaca7): the
/// first whitespace token, case-insensitive, is
/// `diff` or `patch`.
fn is_diff_language(lang: &str) -> bool {
    let tag = lang.split_whitespace().next().unwrap_or("");
    tag.eq_ignore_ascii_case("diff") || tag.eq_ignore_ascii_case("patch")
}

/// What a diff fence's header names (v1
/// `patchSummary`, patchInfo.ts at 4dcaca7).
struct PatchSummary {
    added: usize,
    removed: usize,
    name: String,
    directory: String,
}

/// v1 `patchSummary`: `+`/`-` line counts with the
/// paired `--- `/`+++ ` file headers excluded, and
/// the one file the patch touches (its basename and
/// directory), `N files` for several, `Patch` when
/// no header names one. A `/dev/null` side names
/// the other side's path; `a/`/`b/` prefixes and
/// tab-separated stamps drop.
fn patch_summary(text: &str) -> PatchSummary {
    let mut paths: Vec<String> = Vec::new();
    let mut added = 0usize;
    let mut removed = 0usize;
    let mut previous = "";
    for line in text.split('\n') {
        if line.starts_with('-') {
            removed += 1;
        } else if line.starts_with('+') {
            if line.starts_with("+++ ") && previous.starts_with("--- ") {
                removed -= 1;
                let next = header_path(line);
                let file = if next == "/dev/null" {
                    header_path(previous)
                } else {
                    next
                };
                let file = file
                    .strip_prefix("a/")
                    .or_else(|| file.strip_prefix("b/"))
                    .unwrap_or(file)
                    .to_owned();
                if !paths.contains(&file) {
                    paths.push(file);
                }
            } else {
                added += 1;
            }
        }
        previous = line;
    }
    let path = if paths.len() == 1 {
        paths[0].as_str()
    } else {
        ""
    };
    let (directory, base) = match path.rfind('/') {
        Some(slash) => (&path[..slash], &path[slash + 1..]),
        None => ("", path),
    };
    PatchSummary {
        added,
        removed,
        name: if paths.len() > 1 {
            format!("{} files", paths.len())
        } else if base.is_empty() {
            "Patch".to_owned()
        } else {
            base.to_owned()
        },
        directory: directory.to_owned(),
    }
}

/// The path a `--- `/`+++ ` header line names: past
/// the four-char marker, before any tab stamp, a
/// trailing carriage return dropped.
fn header_path(line: &str) -> &str {
    let rest = line[4..].strip_suffix('\r').unwrap_or(&line[4..]);
    rest.split('\t').next().unwrap_or(rest)
}

/// One diff line by what it is (v1 `DiffKind`,
/// diffFence.ts at 4dcaca7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DiffKind {
    Add,
    Del,
    Hunk,
    Plain,
}

/// v1 `HEADER_LINES`: the git metadata lines above
/// a hunk read as hunk (muted), not as removals.
fn diff_header_line(line: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "diff ",
        "new file mode",
        "deleted file mode",
        "old mode",
        "new mode",
        "similarity index",
        "dissimilarity index",
        "rename from ",
        "rename to ",
        "copy from ",
        "copy to ",
        "Binary files ",
        "\\ ",
    ];
    PREFIXES.iter().any(|prefix| line.starts_with(prefix))
        || line.strip_prefix("index ").is_some_and(|rest| {
            rest.starts_with(|c: char| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        })
}

/// v1 `diffKinds`: `@@` headers and git metadata
/// are hunk; `--- `/`+++ ` are headers only as a
/// pair (an unpaired `--- comment` stays a
/// removal); context stays plain.
fn diff_kind(line: &str, previous: Option<&str>, next: Option<&str>) -> DiffKind {
    if line.starts_with("@@")
        || diff_header_line(line)
        || (line.starts_with("--- ") && next.is_some_and(|next| next.starts_with("+++ ")))
        || (line.starts_with("+++ ")
            && previous.is_some_and(|previous| previous.starts_with("--- ")))
    {
        DiffKind::Hunk
    } else if line.starts_with('+') {
        DiffKind::Add
    } else if line.starts_with('-') {
        DiffKind::Del
    } else {
        DiffKind::Plain
    }
}

/// A diff row with its old/new line numbers (v1
/// `patchLines` / `numberedToolRows` row,
/// patchInfo.ts at 4dcaca7). `sign` is the provider
/// form's `+`/`-`/` ` marker, `gap` an excerpt break
/// between provider rows; both stay unset on a
/// patch row, whose text is the whole line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct DiffRow<'a> {
    kind: DiffKind,
    text: &'a str,
    before: Option<i64>,
    after: Option<i64>,
    gap: bool,
    sign: Option<char>,
}

/// The `@@ -a[,n] +b[,n] @@` cursor a hunk header
/// opens, when the line is one.
fn hunk_cursor(line: &str) -> Option<(i64, i64)> {
    fn number(rest: &str) -> Option<(i64, &str)> {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 {
            return None;
        }
        let (value, tail) = rest.split_at(digits);
        let tail = match tail.strip_prefix(',') {
            Some(count) => number(count).map(|(_, tail)| tail)?,
            None => tail,
        };
        Some((value.parse().ok()?, tail))
    }
    let (before, rest) = number(line.strip_prefix("@@ -")?)?;
    let (after, rest) = number(rest.strip_prefix(" +")?)?;
    rest.starts_with(" @@").then_some((before, after))
}

/// v1 `patchLines` (no start cursor: the shown
/// text is painted whole or as the first chunk, so
/// one pass numbers it): a hunk header opens the
/// old/new cursors, other metadata closes them
/// (the `\ No newline` marker keeps them), and
/// each numbered row takes the old number unless
/// added, the new unless removed.
fn patch_rows<'a>(lines: &[&'a str]) -> Vec<DiffRow<'a>> {
    let mut cursor: Option<(i64, i64)> = None;
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let kind = diff_kind(
                line,
                index.checked_sub(1).map(|at| lines[at]),
                lines.get(index + 1).copied(),
            );
            if let Some(opened) = hunk_cursor(line) {
                cursor = Some(opened);
            } else if kind == DiffKind::Hunk && !line.starts_with("\\ ") {
                cursor = None;
            }
            let (mut before, mut after) = (None, None);
            if kind != DiffKind::Hunk
                && let Some((old, new)) = &mut cursor
            {
                if kind != DiffKind::Add {
                    before = Some(*old);
                    *old += 1;
                }
                if kind != DiffKind::Del {
                    after = Some(*new);
                    *new += 1;
                }
            }
            DiffRow {
                kind,
                text: line,
                before,
                after,
                gap: false,
                sign: None,
            }
        })
        .collect()
}

/// v1 `numberedToolRows` (patchInfo.ts at 4dcaca7):
/// the provider (OMP) tool-diff form, every line
/// `+123|text` / `-123|text` / ` 123|text` or a
/// `diff ` file line; anything else is not this
/// form (`None`, the caller paints a patch).
/// Context and removals carry the old number,
/// additions the new; a context row's new number is
/// derived per excerpt: the excerpt base offset
/// (new minus old at its start) is anchored by its
/// first addition after a known old line, an
/// unanchored excerpt reads as if nothing before it
/// changed the count, and a jump in old numbers (or
/// a `diff ` line) starts a new excerpt, the jump
/// painting as a gap. The missing side is never
/// inferred beyond that.
fn numbered_tool_rows<'a>(lines: &[&'a str]) -> Option<Vec<DiffRow<'a>>> {
    // Segment state between gaps: net change so far,
    // the old cursor, and the excerpt base offset
    // once an addition anchors it. `segment` is the
    // row index the open excerpt starts at.
    struct Segment {
        start: usize,
        net: i64,
        last_old: Option<i64>,
        base: Option<i64>,
    }
    fn flush(rows: &mut [DiffRow<'_>], segment: &mut Segment) {
        // Unanchored excerpts read as if nothing
        // before them changed the count.
        let offset = segment.base.unwrap_or(0);
        let mut running = 0i64;
        for row in &mut rows[segment.start..] {
            match row.kind {
                DiffKind::Plain => {
                    row.after = row.before.map(|before| before + offset + running);
                }
                DiffKind::Add => running += 1,
                DiffKind::Del => running -= 1,
                DiffKind::Hunk => {}
            }
        }
        segment.start = rows.len();
        segment.net = 0;
        segment.last_old = None;
        segment.base = None;
    }
    let mut rows: Vec<DiffRow<'a>> = Vec::with_capacity(lines.len());
    let mut segment = Segment {
        start: 0,
        net: 0,
        last_old: None,
        base: None,
    };
    for line in lines {
        if line.starts_with("diff ") {
            flush(&mut rows, &mut segment);
            rows.push(DiffRow {
                kind: DiffKind::Hunk,
                text: line,
                before: None,
                after: None,
                gap: false,
                sign: None,
            });
            segment.start = rows.len();
            continue;
        }
        let sign = line
            .chars()
            .next()
            .filter(|c| matches!(c, '+' | '-' | ' '))?;
        let rest = &line[sign.len_utf8()..];
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 {
            return None;
        }
        let (number, text) = rest.split_at(digits);
        let text = text.strip_prefix('|')?;
        let n: i64 = number.parse().ok()?;
        let kind = match sign {
            '+' => DiffKind::Add,
            '-' => DiffKind::Del,
            _ => DiffKind::Plain,
        };
        let gap = sign != '+' && segment.last_old.is_some_and(|last| n > last + 1);
        if gap {
            flush(&mut rows, &mut segment);
        }
        if sign == '+' {
            // The addition sits before old line
            // last_old + 1 at new line n, which pins
            // the excerpt base offset for every
            // context row around it.
            if segment.base.is_none()
                && let Some(last) = segment.last_old
            {
                segment.base = Some(n - (last + 1) - segment.net);
            }
            segment.net += 1;
        } else {
            if sign == '-' {
                segment.net -= 1;
            }
            segment.last_old = Some(n);
        }
        rows.push(DiffRow {
            kind,
            text,
            before: (sign != '+').then_some(n),
            after: (sign == '+').then_some(n),
            gap,
            sign: Some(sign),
        });
    }
    flush(&mut rows, &mut segment);
    Some(rows)
}

/// A `diff`/`patch` fence (v1 `DiffFence` +
/// `InlineDiffHeader`, markdown.tsx / InlineDiff.tsx
/// at 4dcaca7): the code shell under a header naming
/// the file (chevron collapse toggle, file glyph,
/// name, directory), the `+N`/`−N` counts, a wrap
/// toggle that starts on, and Copy diff. A fence
/// longer than one `line_chunks` piece paints only
/// the first until expanded (footer `CodeMore`,
/// header Show less once expanded), and collapsing
/// leaves the header alone. Reader state is keyed
/// by content in the shared wrap/expanded maps plus
//// the collapse map, shared with preview surfaces
/// (r86). The body is v1
/// `DiffChunk` (DiffChunk.tsx): 13/21.125 mono rows
/// at pl9.6/pr9.6, added/removed rows on the
/// green/red tint (0.16 dark / 0.12 light) with
/// matching ink and a 2px left edge (pl7.6), hunk
/// rows muted, context plain, and the old/new
/// number gutters (two 35px right-aligned 11px
/// mono columns, gap5, pr10) while the fence is
/// at most 96 rows and some row is numbered; past
/// that v1 batches unnumbered runs, so the gutter
/// drops. A tool diff (`numbered_tool`, v1 rows.tsx
/// `numberedDiff`) first tries the provider form
/// (`numbered_tool_rows`): the `+123|` prefix moves
/// to a sign column beside digit-sized number
/// columns (7px per digit, at least 14, pr5), an
/// excerpt gap paints a 1px rule (mt4/mb4), and the
/// gutter never drops for length. Not ported here,
/// named not faked: the full-patch dialog behind
/// v1's expand button.
#[expect(
    clippy::too_many_arguments,
    clippy::fn_params_excessive_bools,
    reason = "reader state maps plus the tool flag; bundling them hides the call sites"
)]
fn diff_block(
    lang: &str,
    diff: &str,
    t: Tokens,
    find: &mut Option<FindPaint>,
    wrap_state: Option<&CodeWrap>,
    expanded_state: Option<&CodeWrap>,
    collapsed_state: Option<&CodeWrap>,
    numbered_tool: bool,
    copied: Option<&CopiedAt>,
) -> El {
    let key = code_key(lang, diff);
    // v1 DiffFence: wrap starts on, expanded and
    // collapsed start off.
    let wrap = stored_toggle(wrap_state, &key).unwrap_or(true);
    let chunks = line_chunks(diff);
    let chunked = chunks.len() > 1 && expanded_state.is_some();
    let stored_expanded = stored_toggle(expanded_state, &key).unwrap_or(false);
    let stored_collapsed = stored_toggle(collapsed_state, &key).unwrap_or(false);
    // v1 `expandCode`, as on a code fence: a find
    // jump into the hidden chunk — or anywhere in a
    // collapsed diff, whose header row is all that
    // exists — opens it expanded and uncollapsed.
    let hidden: &str = if stored_collapsed {
        diff
    } else if chunked {
        &diff[chunks[0].len()..]
    } else {
        ""
    };
    let find_opens = (stored_collapsed || (chunked && !stored_expanded))
        && find.as_ref().is_some_and(|paint| {
            paint.active_in_hidden(if stored_collapsed { "" } else { chunks[0] }, hidden)
        });
    if find_opens && let Some(paint) = find.as_mut() {
        // Recorded for the jump's reader-state write
        // ([`persist_expand_code`]): expanded, and no
        // longer collapsed, as v1 `expandCode` writes.
        paint.expand_keys.push(key.clone());
        paint.uncollapse_keys.push(key.clone());
    }
    let expanded = stored_expanded || find_opens;
    let collapsed = stored_collapsed && !find_opens;
    let summary = patch_summary(diff);
    // v1 InlineDiffHeader over codeBar with pl6: the
    // toggle row grows (gap8, pl6, min-height 32,
    // radius 6, hover wash), then counts, Show less,
    // wrap, copy at gap6.
    let chevron: &'static Icon = if collapsed {
        &crate::CHEV_R
    } else {
        &crate::CHEV_D
    };
    let mut toggle = row()
        .key("diff-toggle")
        .role("button")
        .label(format!(
            "{} {}",
            if collapsed { "Expand" } else { "Collapse" },
            summary.name
        ))
        .grow(1.0)
        .shrink()
        .min_h(32.0)
        .items_center()
        .gap(8.0)
        .pl(6.0)
        .radius(6.0)
        .hover(t.wash(0.06))
        .child(icon(chevron, 13.0).color(t.dim(0.58)))
        .child(icon(&FILE_ICON, 15.0).color(t.accent_fg()))
        .child(label(&summary.name, 13.0, 500.0, t.text).truncate());
    if !summary.directory.is_empty() {
        toggle = toggle.child(
            label(&summary.directory, 12.0, 400.0, t.dim(0.45))
                .truncate()
                .shrink(),
        );
    }
    let toggle_enabled = collapsed_state.is_some();
    if toggle_enabled {
        let collapse_key = key.clone();
        toggle = toggle.on_press(move |s: &mut State| {
            s.diff_collapsed.insert(collapse_key.clone(), !collapsed);
        });
    }
    let toggle = crate::kit_keyboard_stop(toggle, t, toggle_enabled, false);
    let mut header = row()
        .key("code-header")
        .h(38.0)
        .items_center()
        .gap(6.0)
        .pl(6.0)
        .pr(8.0)
        .child(toggle)
        .child(label(&format!("+{}", summary.added), 12.0, 400.0, t.green))
        .child(label(
            &format!("\u{2212}{}", summary.removed),
            12.0,
            400.0,
            t.red,
        ));
    if expanded && !collapsed && chunked {
        let expand_key = key.clone();
        header = header.child(code_ghost_button(
            "code-expand",
            "Show less".to_owned(),
            t,
            CodeGhostWidth::Inline,
            move |s: &mut State| {
                s.code_expanded.insert(expand_key.clone(), false);
            },
        ));
    }
    if !collapsed {
        let mut wrap_button = code_icon_button(
            t,
            if wrap {
                CodeIconState::Active
            } else {
                CodeIconState::Rest
            },
        )
        .label(if wrap {
            "Disable line wrap"
        } else {
            "Wrap lines"
        })
        .child(icon(&WRAP_ICON, 13.0).color(if wrap {
            t.accent_fg()
        } else {
            t.dim(0.58)
        }));
        let wrap_enabled = wrap_state.is_some();
        if wrap_enabled {
            let wrap_key = key.clone();
            wrap_button = wrap_button.on_press(move |s: &mut State| {
                s.code_wrap.insert(wrap_key.clone(), !wrap);
            });
        }
        header = header.child(crate::kit_keyboard_stop(
            wrap_button,
            t,
            wrap_enabled,
            false,
        ));
    }
    let header = header.child(code_copy_button(
        format!("copy-diff:{key}"),
        "Copy diff",
        diff,
        t,
        copied,
    ));
    // Unified shell (feac857): radius 12, 1px
    // borderLight rim, codeSurface well (was r8, no rim).
    let mut block = col()
        .key("diff")
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .clip_rounded(crate::output_view::CARD_RADIUS)
        .fill(t.code_bg)
        .child(header);
    if collapsed {
        // The whole body's matches count unpainted,
        // as a folded code fence's hidden chunk does.
        if let Some(paint) = find.as_mut() {
            paint.skip_hidden(hidden);
        }
        return block;
    }
    block = block.child(el().h(1.0).w_full().fill(t.border_light()));
    let shown: &str = if chunked && !expanded {
        chunks[0]
    } else {
        diff
    };
    // v1 DiffChunk: pt8, pb8 on the last piece (a
    // chunked preview is not last, so its body ends
    // flush over the CodeMore rule).
    let lines: Vec<&str> = if shown.is_empty() {
        vec![""]
    } else {
        shown.lines().collect()
    };
    // v1 DiffChunk: a numbered tool diff tries the
    // provider rows first and keeps their gutter at
    // any length; a patch keeps its gutter only at
    // most 96 rows with some row numbered.
    let provider = numbered_tool.then(|| numbered_tool_rows(&lines)).flatten();
    let single = provider.is_some();
    let rows = provider.unwrap_or_else(|| patch_rows(&lines));
    let numbered = single
        || (rows.len() <= 96
            && rows
                .iter()
                .any(|row| row.before.is_some() || row.after.is_some()));
    // v1: 7px per monospace digit, sized once for
    // the whole excerpt, at least 14.
    #[expect(
        clippy::cast_precision_loss,
        reason = "digit count is tiny; f32 paint precision is enough"
    )]
    let number_width = if single {
        rows.iter()
            .flat_map(|row| [row.before, row.after])
            .flatten()
            .map(|number| number.to_string().len() as f32 * 7.0)
            .fold(14.0f32, f32::max)
    } else {
        35.0
    };
    let mut body_el =
        col()
            .key("diff-body")
            .pt(8.0)
            .pb(if chunked && !expanded { 0.0 } else { 8.0 });
    for diff_row in &rows {
        let line = diff_row.text;
        // v1 diffTint/diffInk: tinted rows carry the
        // ink-coloured 2px left edge inside pl7.6.
        let (fill, color) = match diff_row.kind {
            DiffKind::Add => (t.green.alpha(if t.dark { 0.16 } else { 0.12 }), t.green),
            DiffKind::Del => (t.red.alpha(if t.dark { 0.16 } else { 0.12 }), t.red),
            DiffKind::Hunk => (Color::TRANSPARENT, t.muted(1.0)),
            DiffKind::Plain => (Color::TRANSPARENT, t.text),
        };
        let tinted = matches!(diff_row.kind, DiffKind::Add | DiffKind::Del);
        let line_el = paint_find(
            text(if line.is_empty() {
                " ".to_owned()
            } else {
                line.to_owned()
            })
            .font(font(13.0, 400.0).mono().lh(21.125))
            .color(color),
            line,
            find,
        );
        // Wrapped lines soft-wrap and the row grows;
        // unwrapped lines truncate (v1 scrolls them
        // horizontally in the native code node,
        // still owed here).
        let line_el = if wrap {
            line_el.wrap().grow(1.0).shrink()
        } else {
            line_el.truncate().grow(1.0).shrink()
        };
        let mut row_el = row()
            .items_start()
            .pl(if tinted { 7.6 } else { 9.6 })
            .pr(9.6)
            .fill(fill)
            .border_sides([0.0, 0.0, 0.0, if tinted { 2.0 } else { 0.0 }], color);
        if numbered && (diff_row.before.is_some() || diff_row.after.is_some()) {
            let mut gutter = row().gap(5.0).pr(if single { 5.0 } else { 10.0 }).shrink();
            for number in [diff_row.before, diff_row.after] {
                gutter = gutter.child(
                    col().w(number_width).items_end().child(
                        label(
                            &number.map(|value| value.to_string()).unwrap_or_default(),
                            11.0,
                            400.0,
                            t.dim(0.58),
                        )
                        .font(font(11.0, 400.0).mono().lh(22.0)),
                    ),
                );
            }
            if let Some(marker) = diff_row.sign {
                // v1 sign column: 8px centred, 12px
                // mono, diff ink or textSecondary.
                let sign = match marker {
                    '+' => "+",
                    '-' => "\u{2212}",
                    _ => " ",
                };
                gutter = gutter.child(
                    col().w(8.0).items_center().child(
                        label(sign, 12.0, 400.0, if tinted { color } else { t.dim(0.58) })
                            .font(font(12.0, 400.0).mono().lh(22.0)),
                    ),
                );
            }
            row_el = row_el.child(gutter);
        }
        if single && diff_row.gap {
            body_el = body_el.child(el().h(1.0).w_full().mt(4.0).mb(4.0).fill(t.border_light()));
        }
        body_el = body_el.child(row_el.child(line_el));
    }
    block = block.child(body_el);
    if chunked && !expanded {
        if let Some(paint) = find.as_mut() {
            paint.skip_hidden(hidden);
        }
        // v1 `CodeMore`, as on a code fence.
        let more_key = key;
        block = block
            .child(el().h(1.0).w_full().fill(t.border_light()))
            .child(col().key("code-more").padding(4.0).child(code_ghost_button(
                "code-more-button",
                code_more_label(diff, chunks[0]),
                t,
                CodeGhostWidth::Stretch,
                move |s: &mut State| {
                    s.code_expanded.insert(more_key.clone(), true);
                },
            )));
    }
    block
}

fn table(
    rows: &[Vec<String>],
    aligns: &[TableAlign],
    t: Tokens,
    find: &mut Option<FindPaint>,
) -> El {
    let mut block = col()
        .key("table")
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .clip_rounded(crate::output_view::CARD_RADIUS);
    for (ri, cells) in rows.iter().enumerate() {
        let mut row_el = row().h(37.0).items_center();
        if ri == 0 {
            row_el = row_el.fill(t.code_bg);
        }
        for (ci, cell) in cells.iter().enumerate() {
            let (plain, spans, _) = parse_inline(cell, t);
            let mut cell_el = paint_find(rich(plain.clone(), spans), &plain, find)
                .font(font(14.0, if ri == 0 { 600.0 } else { 400.0 }).lh(23.0))
                .color(t.text)
                .truncate();
            if ci + 1 < cells.len() {
                cell_el = cell_el.grow(1.0).shrink();
            }
            // Delimiter alignment paints in the cell:
            // centre/right cells pad both sides and sit
            // at their edge; left keeps the seeded pl12.
            let align = aligns.get(ci).copied().unwrap_or(TableAlign::Left);
            let mut cell_col = col().grow(1.0).h_full().justify_center().pl(12.0);
            cell_col = match align {
                TableAlign::Left => cell_col,
                TableAlign::Center => cell_col.pr(12.0).items_center(),
                TableAlign::Right => cell_col.pr(12.0).items_end(),
            };
            row_el = row_el.child(
                cell_col
                    .border_sides(
                        [0.0, 0.0, 0.0, if ci == 0 { 0.0 } else { 1.0 }],
                        t.border_light(),
                    )
                    .child(cell_el),
            );
        }
        if ri > 0 {
            row_el = row_el.border_sides([1.0, 0.0, 0.0, 0.0], t.border_light());
        }
        block = block.child(row_el);
    }
    block
}

/// Markdown document body for the dock file preview
/// (v1 `MarkdownPreview` rows, GAP 10): same block subset
/// as transcript prose, no find painting.
pub(crate) fn markdown_el(key: &str, src: &str, t: Tokens, reader: &ReaderState<'_>) -> El {
    let mut body = col().key(key.to_owned()).gap(10.0).w_full();
    let mut find = None;
    for block in parse_blocks(src) {
        // v1 renders the same `DetailsBlock` and code
        // fences in preview surfaces (dock file/PR
        // markdown, Pal consult) as in the transcript,
        // so every reader toggle presses there too —
        // details, code wrap, chunk expand, diff
        // collapse — and a code copy flashes its check
        // there, all on the shared reader state keyed
        // by content (docs/transcript-r86.md).
        body = body.child(block_el(
            &block,
            t,
            &mut find,
            Some(reader.details),
            Some(reader.wrap),
            Some(reader.expanded),
            Some(reader.diff_collapsed),
            Some(reader.copied),
        ));
    }
    body
}

/// Reader toggles for `<details>` blocks, keyed by
/// content (v1 `useRowState` `${key}:open`): absent
/// means the block's `open` attribute default.
pub(crate) type DetailsOpen = std::collections::HashMap<String, bool>;

/// Reader wrap toggles for code fences, keyed by
/// content (v1 `useRowState` `${key}:wrap`): absent
/// means unwrapped, the desktop default.
pub(crate) type CodeWrap = std::collections::HashMap<String, bool>;

/// The shared reader state every markdown surface
/// paints from (v1 `useRowState` maps plus the copy
/// flash stamps), bundled so preview surfaces thread
/// it whole instead of map by map.
pub(crate) struct ReaderState<'a> {
    pub(crate) details: &'a DetailsOpen,
    pub(crate) wrap: &'a CodeWrap,
    pub(crate) expanded: &'a CodeWrap,
    pub(crate) diff_collapsed: &'a CodeWrap,
    pub(crate) copied: &'a CopiedAt,
}

#[expect(
    clippy::too_many_arguments,
    reason = "v1 paint inputs; a struct would only rename them"
)]
fn block_el(
    block: &Block,
    t: Tokens,
    find: &mut Option<FindPaint>,
    details: Option<&DetailsOpen>,
    code_wrap: Option<&CodeWrap>,
    code_expanded: Option<&CodeWrap>,
    diff_collapsed: Option<&CodeWrap>,
    copied: Option<&CopiedAt>,
) -> El {
    match block {
        Block::Para(src) => prose(src, t, 14.0, t.text, find),
        Block::Heading { level, text: src } => {
            let (plain, spans, _) = parse_inline(src, t);
            let size = heading_size(*level);
            paint_find(
                rich(plain.clone(), spans)
                    .font(font(size, 700.0).lh(size * 1.25))
                    .color(t.text)
                    .wrap(),
                &plain,
                find,
            )
        }
        Block::List { start, items } => {
            // v1 listItemGap 4; marker right-aligned in the
            // indent-minus-gap box so 9./10./100. share one
            // right edge 5px from the text (3f2a802), and
            // bullets sit in the same column.
            let mut list = col().gap(4.0);
            let mut number = *start;
            for item in items {
                let marker = match number {
                    Some(n) => {
                        number = Some(n.saturating_add(1));
                        format!("{n}.")
                    }
                    None => "•".to_owned(),
                };
                list = list.child(
                    row()
                        .items_start()
                        .child(
                            row()
                                .w(LIST_INDENT)
                                .pr(LIST_MARKER_GAP)
                                .justify_end()
                                .child(label(&marker, 14.0, 400.0, t.text)),
                        )
                        .child(prose(item, t, 14.0, t.text, find).grow(1.0).shrink()),
                );
            }
            list
        }
        Block::Quote(src) => row()
            .items_stretch()
            .child(el().w(2.0).fill(t.wash(0.18)))
            .child(el().w(14.0))
            .child(prose(src, t, 14.0, t.dim(0.78), find).grow(1.0).shrink()),
        Block::Code { lang, body } => {
            if let Some(range) = suggestion_range(lang) {
                suggestion_block(range.as_deref(), body, t, find, copied)
            } else if is_diff_language(lang) {
                diff_block(
                    lang,
                    body,
                    t,
                    find,
                    code_wrap,
                    code_expanded,
                    diff_collapsed,
                    false,
                    copied,
                )
            } else {
                code_block(lang, body, t, find, code_wrap, code_expanded, copied)
            }
        }
        Block::Table { rows, aligns } => table(rows, aligns, t, find),
        Block::Details {
            summary,
            body,
            open,
        } => details_block(
            summary,
            body,
            *open,
            t,
            find,
            details,
            code_wrap,
            code_expanded,
            diff_collapsed,
            copied,
        ),
        Block::Rule => el().h(1.0).w_full().fill(t.border_light()),
    }
}

/// Content row-state key: kind, head/body lengths,
/// and an FNV-1a hash of both (v1 `contentHash`).
fn content_key(kind: &str, head: &str, body: &str) -> String {
    let mut hash = 0x811c_9dc5u32;
    for byte in head.bytes().chain([0]).chain(body.bytes()) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    format!("{kind}:{}:{}:{hash:x}", head.len(), body.len())
}

/// Row-state key for a details block (v1 `DetailsBlock`
/// key: summary/body lengths + content hash).
fn details_key(summary: &str, body: &str) -> String {
    content_key("details", summary, body)
}

/// Whether a details block paints open: the reader's
/// stored toggle wins over the `open` attribute
/// default, on every surface carrying the state.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn details_expanded(details: Option<&DetailsOpen>, key: &str, open: bool) -> bool {
    details
        .and_then(|state| state.get(key))
        .copied()
        .unwrap_or(open)
}

/// A `<details>` disclosure (v1 `DetailsBlock`,
/// markdown.tsx at 4dcaca7): CODE-radius shell,
/// borderLight rim, ink 0.025 well; toggle row pl10
/// pr12 py7 gap6, 14px muted chevron, summary 14/500
/// full ink; open body pl/pr12 pt2 pb10 re-parsed as
/// markdown at the 10.4 block margin. Pressing the
/// toggle flips the reader state; every surface
/// carries one now (transcript and previews alike).
#[expect(
    clippy::fn_params_excessive_bools,
    clippy::too_many_arguments,
    reason = "v1-shaped flag and paint inputs; a struct would only rename them"
)]
fn details_block(
    summary: &str,
    body: &str,
    open: bool,
    t: Tokens,
    find: &mut Option<FindPaint>,
    details: Option<&DetailsOpen>,
    code_wrap: Option<&CodeWrap>,
    code_expanded: Option<&CodeWrap>,
    diff_collapsed: Option<&CodeWrap>,
    copied: Option<&CopiedAt>,
) -> El {
    let key = details_key(summary, body);
    let expanded = details_expanded(details, &key, open);
    let chevron: &'static Icon = if expanded {
        &crate::CHEV_D
    } else {
        &crate::CHEV_R
    };
    let mut toggle = row()
        .key("details-toggle")
        .role("button")
        .label(summary.to_owned())
        .items_center()
        .gap(6.0)
        .pl(10.0)
        .pr(12.0)
        .pt(7.0)
        .pb(7.0)
        .child(icon(chevron, 14.0).color(t.muted(1.0)))
        .child(
            label(summary, 14.0, 500.0, t.text)
                .font(font(14.0, 500.0).lh(23.0))
                .wrap()
                .grow(1.0)
                .shrink(),
        );
    let toggle_enabled = details.is_some();
    if toggle_enabled {
        toggle = toggle.on_press(move |s: &mut State| {
            s.details_open.insert(key.clone(), !expanded);
        });
    }
    // v1 disclosure is a native keyboard stop:
    // Tab reaches it, Enter/Space flip it, ring on
    // keyboard focus, in previews as in transcript.
    let toggle = crate::kit_keyboard_stop(toggle, t, toggle_enabled, false);
    let mut shell = col()
        .key("details-block")
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .fill(t.wash(0.025))
        .child(toggle);
    if expanded && !body.is_empty() {
        let mut inner = col()
            .key("details-body")
            .gap(10.4)
            .pl(12.0)
            .pr(12.0)
            .pt(2.0)
            .pb(10.0);
        for block in parse_blocks(body) {
            inner = inner.child(block_el(
                &block,
                t,
                find,
                details,
                code_wrap,
                code_expanded,
                diff_collapsed,
                copied,
            ));
        }
        shell = shell.child(inner);
    }
    shell
}

// ------------------------------------------------------------ turns

/// Whether a footer is the last turn's (extra regenerate
/// icon in v1) or an earlier turn's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FooterKind {
    Earlier,
    Last,
}

/// Footer copy action (v1 `CopyAction`): the glyph
/// keeps its seeded 13px box; pressing copies the
/// turn's words through the clipboard.
fn copy_button(
    key: &str,
    copy_text: &str,
    label: &str,
    t: Tokens,
    copied: Option<&CopiedAt>,
) -> El {
    let flashed = is_copied(copied, key);
    let key = key.to_owned();
    let copy_text = copy_text.to_owned();
    el().size(13.0, 13.0)
        .role("button")
        .label(if flashed { "Copied" } else { label }.to_owned())
        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.copied_at
                .insert(key.clone(), (epoch_now_ms(), COPIED_FLASH_MS));
            tx.copy(copy_text.clone());
        })
        .child(
            icon(if flashed { &CHECK } else { &COPY }, 13.0).color(if flashed {
                t.green
            } else {
                t.dim(if t.dark { 0.66 } else { 0.58 })
            }),
        )
}

fn footer(
    at: &str,
    t: Tokens,
    key: &str,
    kind: FooterKind,
    copy_text: &str,
    copied: Option<&CopiedAt>,
) -> El {
    // 8e4c057 refs: footer glyphs are muted ink, 32px pitch.
    // v1 Turn.tsx 4dcaca7: marginTop 6 (was 2).
    let mut row = row()
        .key(key.to_owned())
        .h(24.0)
        .pt(6.0)
        .items_center()
        .gap(19.0)
        .child(icon(&BRANCH_Y, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })));
    if kind == FooterKind::Last {
        row = row.child(icon(&REGEN, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })));
    }
    row.child(copy_button(key, copy_text, "Copy message", t, copied))
        .child(icon(&FORK, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })))
        .child(icon(&EDIT_SQ, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })))
        .child(icon(&PIN_DIAG, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })))
        // v1 Turn.tsx 4dcaca7: clock in
        // textSecondary behind a borderLight
        // divider (marginLeft 6, paddingLeft 10).
        .child(el().w(1.0).h(14.0).fill(t.border_light()).ml(-13.0))
        .child(label(at, 12.5, 400.0, t.dim(0.58)).ml(-9.0))
}

/// v1 UserBubble footer marker (#111): Plan/Debug name
/// themselves before the clock; default/absent/unknown
/// paints nothing.
fn interaction_marker(mode: &str) -> Option<&'static str> {
    match mode.trim() {
        "plan" => Some("Plan"),
        "debug" => Some("Debug"),
        _ => None,
    }
}

/// User hover footer: mode marker + time + copy/fork,
/// absolute overlay so it never shifts the turn pitch
/// (v1 behaviour; v1's footer is in-flow at opacity 0
/// until hover, same visibility).
fn user_footer(at: &str, mode: &str, t: Tokens, copy_text: &str, copied: Option<&CopiedAt>) -> El {
    let mut footer = row().key("user-footer").h(20.0).items_center().gap(10.0);
    if let Some(marker) = interaction_marker(mode) {
        // v1: Label color t.link (= --color-text-accent),
        // META size 12, weight 500, before the clock.
        footer = footer.child(label(marker, 12.0, 500.0, t.accent_fg()));
    }
    footer
        // v1 bubble.tsx 4dcaca7: clock reads
        // textSecondary, not muted at 0.45.
        .child(label(at, 12.5, 400.0, t.dim(0.58)))
        .child(copy_button(
            &content_key("copy-user", at, copy_text),
            copy_text,
            "Copy your message",
            t,
            copied,
        ))
        .child(icon(&FORK, 13.0).color(t.dim(if t.dark { 0.66 } else { 0.58 })))
}

fn attachment_tile(t: Tokens) -> El {
    // Seeded CI screenshot tile (64x64 cover in v1; the seed
    // image is striped bars, drawn as bands, no asset needed).
    let bands: [(u32, f32); 5] = [
        (0x002B_2B3A, 10.0),
        (0x00C8_E6A0, 8.0),
        (0x003B_82F6, 8.0),
        (0x00E5_3B3B, 8.0),
        (0x002B_2B3A, 30.0),
    ];
    let mut tile = col()
        .key("attachment")
        .size(64.0, 64.0)
        .radius(crate::output_view::CARD_RADIUS)
        .clip_rounded(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light());
    for (color, h) in bands {
        tile = tile.child(el().h(h).w_full().fill(hue(color)));
    }
    tile.child(
        el().absolute(10.0, 42.0)
            .size(30.0, 6.0)
            .radius(3.0)
            .fill(Color::WHITE),
    )
}

/// Work-fold row glyph: terminal for commands, the
/// registry mark when the label names a known file
/// ("Edited src/orders.ts", v1 WorkRun file chip
/// identity), else the generic file glyph.
fn tool_icon(tool: &ToolCall, t: Tokens) -> El {
    if tool.command {
        return icon(&TERM, 13.0).color(t.dim(0.58));
    }
    if let Some(path) = tool.label.rsplit(' ').next()
        && crate::file_icons::path_looks_like_known_file(path)
    {
        let (glyph, color) = crate::file_icons::paint_for_path(path, t);
        return icon(glyph, 13.0).color(color);
    }
    icon(&FILE_ICON, 13.0).color(t.dim(0.58))
}

/// Preview bounds (v1 `TOOL_RESULT_LINE_LIMIT` /
/// `TOOL_RESULT_CHAR_LIMIT`): the card mounts at most
/// 32 lines and 8192 chars; the rest is one press away
/// in the viewer, copy still gets the full string.
const RESULT_PREVIEW_LINES: usize = 32;
const RESULT_PREVIEW_CHARS: usize = 8192;

/// The tool result card body (see member_rows): header
/// bar, bounded mono preview, hidden-more footer.
fn tool_result_card(tool: &ToolCall, output: String, t: Tokens, copied: Option<&CopiedAt>) -> El {
    let trimmed = output.trim_end_matches('\n');
    let total_lines = trimmed.lines().count();
    let mut preview: String = trimmed
        .lines()
        .take(RESULT_PREVIEW_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    if preview.chars().count() > RESULT_PREVIEW_CHARS {
        preview = preview.chars().take(RESULT_PREVIEW_CHARS).collect();
    }
    let hidden = total_lines.saturating_sub(RESULT_PREVIEW_LINES);
    let expand_output = output.clone();
    let copy_output = output.clone();
    let copy_key = format!("tool-result-copy-{}", tool.id);
    let flashed = is_copied(copied, &copy_key);
    let mut card = col()
        .key(format!("tool-result-{}", tool.id))
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, t.border_light())
        .fill(t.code_bg)
        .clip_rounded(crate::output_view::CARD_RADIUS)
        .child(
            crate::output_view::code_bar(t)
                .child(icon(tool_icon_glyph(tool), 14.0).color(t.dim(0.58)))
                .child(
                    label("Tool output", 12.0, 600.0, t.text)
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                )
                .child(
                    el().key(copy_key.clone())
                        .role("button")
                        .label(if flashed { "Copied" } else { "Copy output" })
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                            s.copied_at
                                .insert(copy_key.clone(), (epoch_now_ms(), COPIED_FLASH_MS));
                            tx.copy(copy_output.clone());
                        })
                        .child(
                            icon(
                                if flashed {
                                    &CHECK
                                } else {
                                    &crate::output_view::COPY_GLYPH
                                },
                                14.0,
                            )
                            .color(if flashed {
                                t.green
                            } else {
                                t.dim(0.68)
                            }),
                        ),
                )
                .child(
                    el().key(format!("tool-result-expand-{}", tool.id))
                        .role("button")
                        .label("Expand output")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(move |s: &mut State| {
                            s.output_view = Some(crate::output_view::Viewer::new(
                                "Tool output",
                                expand_output.clone(),
                            ));
                        })
                        .child(icon(&crate::output_view::EXPAND_GLYPH, 14.0).color(t.dim(0.68))),
                ),
        )
        .child(
            text(preview)
                .font(
                    font(crate::output_view::CODE_SIZE, 400.0)
                        .mono()
                        .lh(crate::output_view::CODE_LINE),
                )
                .color(if tool.is_error && !tool.result_unknown {
                    t.red
                } else {
                    t.text
                })
                .wrap()
                .selectable(true)
                .px(12.0)
                .pt(10.0)
                .pb(if hidden > 0 { 4.0 } else { 10.0 }),
        );
    if hidden > 0 || output.len() > RESULT_PREVIEW_CHARS {
        card = card.child(
            row()
                .key(format!("tool-result-more-{}", tool.id))
                .role("button")
                .label("Show full tool output")
                .items_center()
                .gap(6.0)
                .px(12.0)
                .pt(8.0)
                .pb(10.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], t.border_light())
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    s.output_view = Some(crate::output_view::Viewer::new(
                        "Tool output",
                        output.clone(),
                    ));
                })
                .child(icon(&crate::output_view::EXPAND_GLYPH, 12.0).color(t.dim(0.68)))
                .child(label("Show full output", 12.0, 400.0, t.dim(0.68))),
        );
    }
    card
}

/// Header glyph for the result card: terminal for
/// command rows, file otherwise (v1 preview glyphs
/// narrow further by preview kind, not ported yet).
fn tool_icon_glyph(tool: &ToolCall) -> &'static Icon {
    if tool.command { &TERM } else { &FILE_ICON }
}

/// Member rows under a fold/run, nested by the work
/// hierarchy: provider-owned calls sit under the call that
/// launched them (v1 `buildWorkHierarchy`), unknown or
/// cyclic parents stay at the root so work never hides.
/// Settled members keep their daemon label (seeded snap);
/// live members read as tense-aware activity lines.
fn member_rows(
    tools: &[ToolCall],
    t: Tokens,
    find: &mut Option<FindPaint>,
    tense: Tense,
    copied: Option<&CopiedAt>,
) -> El {
    struct Ctx<'a> {
        tools: &'a [ToolCall],
        children: &'a std::collections::HashMap<String, Vec<usize>>,
        t: Tokens,
        tense: Tense,
        copied: Option<&'a CopiedAt>,
    }
    fn walk(at: usize, depth: usize, ctx: &Ctx<'_>, find: &mut Option<FindPaint>, out: El) -> El {
        let tool = &ctx.tools[at];
        #[expect(
            clippy::cast_precision_loss,
            reason = "nesting depth is a handful of levels; f32 paint precision is enough"
        )]
        let indent = 19.0 + depth as f32 * 22.0;
        // A result-unknown call keeps the plain verb (v1
        // 2156f0e): never "Failed to …", in either tense.
        let text = if ctx.tense == Tense::Live || tool.result_unknown {
            member_label(tool)
        } else {
            tool.label.clone()
        };
        let mut line = row().h(24.0).items_center().gap(8.0).pl(indent);
        // A read of an image opens the viewer on
        // press (v1 file chip); other rows stay
        // plain, seeded paint unchanged.
        if let Some(read) = image_read(tool) {
            let name = read
                .path
                .rsplit(['\\', '/'])
                .next()
                .filter(|name| !name.is_empty())
                .unwrap_or("Image")
                .to_owned();
            line = line
                .key(format!("image-read-{}", tool.id))
                .role("button")
                .label(format!("Open {name}"))
                .hover(ctx.t.wash(0.037))
                .radius(6.0)
                .on_press(move |s: &mut State| {
                    crate::open_image_read(s, read.clone());
                });
        }
        let mut line = line.child(tool_icon(tool, ctx.t)).child(
            label(
                &text,
                13.5,
                400.0,
                if tool.is_error && !tool.result_unknown {
                    ctx.t.red
                } else {
                    ctx.t.dim(0.78)
                },
            )
            .shrink()
            .truncate(),
        );
        if !tool.is_error
            && let Some((additions, deletions)) = tool_line_counts(tool)
            && (additions > 0 || deletions > 0)
        {
            // Edit line counts (v1 WorkRun, 93f0ef2): added /
            // deleted ink at 12px, zero side omitted.
            let mut counts = row().gap(4.0);
            if additions > 0 {
                counts = counts.child(label(&format!("+{additions}"), 12.0, 400.0, ctx.t.green));
            }
            if deletions > 0 {
                counts = counts.child(label(
                    &format!("\u{2212}{deletions}"),
                    12.0,
                    400.0,
                    ctx.t.red,
                ));
            }
            line = line.child(counts);
        }
        if tool.result_unknown {
            // Non-shrinking trailing mark (v1 2156f0e): a long
            // command truncates, the mark never ellipsizes away.
            line = line.child(label("Result unknown", 12.0, 400.0, ctx.t.dim(0.68)));
        }
        let mut out = out.child(line);
        // A standalone git diff/show paints its native
        // diff body here too (fa16153 #2326).
        let git_diff;
        let (diff, numbered_tool) = match &tool.diff {
            Some(diff) => (Some(diff.as_str()), true),
            None => {
                git_diff = git_diff_preview(tool);
                (git_diff.as_deref(), false)
            }
        };
        if let Some(diff) = diff {
            out = out.child(col().pl(indent).pb(4.0).child(diff_block(
                "diff",
                diff,
                ctx.t,
                find,
                None,
                None,
                None,
                numbered_tool,
                ctx.copied,
            )));
        }
        // Tool result card (v1 rows.tsx ToolResult on
        // the unified shell, feac857): codeBar header
        // with copy + expand, a 32-line / 8192-char
        // preview, and the Show-full-output footer when
        // more is hidden. Expand/footer open the
        // OutputView. A diff body already paints above,
        // so the card only carries non-diff output;
        // structured previews (ToolPreviewBody) are not
        // ported yet (docs/chat-cards-r67.md).
        if diff.is_none()
            && let Some(output) = output_text(&parse_input(&tool.output), 0)
                .map(|text| strip_ansi(&text))
                .filter(|text| !text.trim().is_empty())
        {
            out = out.child(
                col()
                    .pl(indent)
                    .pb(4.0)
                    .child(tool_result_card(tool, output, ctx.t, ctx.copied)),
            );
        }
        if let Some(kids) = ctx.children.get(&tool.id) {
            for &kid in kids {
                out = walk(kid, depth + 1, ctx, find, out);
            }
        }
        out
    }
    let (roots, children) = work_hierarchy(tools);
    let ctx = Ctx {
        tools,
        children: &children,
        t,
        tense,
        copied,
    };
    let mut out = col().gap(2.0);
    for at in roots {
        out = walk(at, 0, &ctx, find, out);
    }
    out
}

/// v1 `MatrixLoader` orbit: 4x4 dots (2px, 2px gaps, corners
/// hidden), ring delays order x cycle/8, inner four together,
/// rest 22% pulsing to full at 15% and back by 45% of the
/// 1200ms cycle. `phase_ms` is the frame clock; the header
/// passes alpha 0.7 like v1 `WorkingHeader`.
fn orbit_loader(phase_ms: f64, t: Tokens) -> El {
    const RING: [usize; 8] = [1, 2, 7, 11, 14, 13, 8, 4];
    let mut grid = col().key("orbit-loader").gap(2.0);
    for r in 0..4 {
        let mut line = row().gap(2.0);
        for c in 0..4 {
            let i = r * 4 + c;
            let alpha = if [0, 3, 12, 15].contains(&i) {
                0.0
            } else {
                let delay = RING.iter().position(|&dot| dot == i).map_or(0.0, |order| {
                    #[expect(
                        clippy::cast_precision_loss,
                        reason = "ring order is 0..8; f64 paint precision is enough"
                    )]
                    let order = order as f64;
                    order * 150.0
                });
                0.7 * orbit_opacity(phase_ms - delay)
            };
            #[expect(
                clippy::cast_possible_truncation,
                reason = "dot alpha in [0, 0.7]; f32 paint precision is enough"
            )]
            let dot = el().size(2.0, 2.0).radius(0.5).fill(t.dim(alpha as f32));
            line = line.child(dot);
        }
        grid = grid.child(line);
    }
    grid
}

/// Live turn header (v1 `WorkingHeader`): orbit loader,
/// "Working for {elapsed}" ticking once a second, and —
/// when nothing has arrived for a minute and nothing is
/// running — the silence notice with its Stop button
/// (`threads.interrupt`, "Stopping…" until it settles).
fn working_header(turn: &Turn, idx: usize, s: &State, t: Tokens) -> El {
    let now_ms = if s.live_epoch_ms > 0 {
        s.live_epoch_ms
    } else {
        epoch_now_ms()
    };
    let elapsed = if turn.started_ms > 0 {
        now_ms - turn.started_ms
    } else {
        0
    };
    let head = format!("Working for {}", clock_duration(elapsed));
    let status = match live_work_label(turn) {
        Some(live) => format!("{head} · {live}"),
        None => head.clone(),
    };
    let silence = if has_live_work(turn) {
        None
    } else {
        let last = if turn.last_ms > 0 {
            turn.last_ms
        } else {
            turn.started_ms
        };
        // No parseable stamp: v1 `lastActivityAt` falls back
        // to now, so the notice never fires on unknown time.
        if last > 0 {
            silence_notice(now_ms - last, agent_name(&crate::agent_kind(s, s.agent)))
        } else {
            None
        }
    };
    let mut header = row()
        .key(format!("work-live-{idx}"))
        .role("status")
        .label(status)
        .h(28.0)
        .items_center()
        .gap(8.0)
        .child(
            row()
                .w(16.0)
                .justify_center()
                .child(orbit_loader(s.orbit_ms, t)),
        )
        .child(label(&head, 14.0, 400.0, t.dim(0.68)));
    if let Some(silence) = silence {
        let stopping = s.stopping;
        header = header
            .child(label(&format!("· {silence}"), 14.0, 400.0, t.dim(0.68)))
            .child(
                row()
                    .key("silence-stop")
                    .role("button")
                    .label(if stopping { "Stopping…" } else { "Stop" })
                    .h(22.0)
                    .items_center()
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        if s.stopping {
                            return;
                        }
                        let thread_id = crate::current_thread_id(s);
                        if thread_id.is_empty() {
                            s.send_error = Some("No open thread to stop.".to_owned());
                            return;
                        }
                        let sent = s.client.as_ref().is_some_and(|client| {
                            client
                                .commands
                                .send(crate::daemon::Command::Interrupt { thread_id })
                                .is_ok()
                        });
                        if sent {
                            s.stopping = true;
                            s.send_error = None;
                        } else {
                            s.send_error =
                                Some("Not connected to kokod — stop not sent.".to_owned());
                        }
                    })
                    .child(label(
                        if stopping { "Stopping…" } else { "Stop" },
                        13.0,
                        500.0,
                        t.dim(if stopping { 0.45 } else { 0.78 }),
                    )),
            );
    }
    header
}

/// The live run row under the header (v1 `WorkRunRow`):
/// settled phrases, the live tail, failures apart; opens
/// to the member rows. With no calls yet and nothing in
/// flight, v1 paints its "Thinking" row instead.
fn live_work(turn: &Turn, idx: usize, s: &State, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let mut col_el = col()
        .key(format!("live-work-{idx}"))
        .w_full()
        .child(working_header(turn, idx, s, t));
    if turn.tools.is_empty() {
        if !has_live_work(turn) {
            col_el = col_el.child(
                row()
                    .key(format!("thinking-{idx}"))
                    .h(24.0)
                    .items_center()
                    .mt(6.0)
                    .child(label("Thinking", 14.0, 400.0, t.dim(0.68))),
            );
        }
        return col_el;
    }
    let summary = run_summary(
        &turn.tools,
        if has_live_work(turn) {
            RunWait::Settled
        } else {
            RunWait::Waiting
        },
    );
    let chevron: &'static Icon = if turn.work_open {
        &crate::CHEV_D
    } else {
        &crate::CHEV_R
    };
    let mut line = row()
        .key(format!("work-run-{idx}"))
        .role("button")
        .label(summary_text(&summary))
        .h(26.0)
        .items_center()
        .gap(6.0)
        .mt(4.0)
        .hover(t.wash(0.037))
        .radius(6.0)
        .on_press(move |s: &mut State| {
            if let Some(turn) = s.transcript.get_mut(idx) {
                turn.work_open = !turn.work_open;
            }
        })
        .child(
            row()
                .w(16.0)
                .justify_center()
                .child(icon(chevron, 12.0).color(t.dim(0.45))),
        );
    if !summary.label.is_empty() {
        // Unified disclosure tone (feac857 WorkRun):
        // open reads full text ink, closed secondary.
        line = line.child(label(
            &summary.label,
            13.0,
            400.0,
            if turn.work_open { t.text } else { t.dim(0.68) },
        ));
    }
    if let Some(live) = &summary.live {
        if !summary.label.is_empty() {
            line = line.child(label("·", 13.0, 400.0, t.dim(0.45)));
        }
        line = line.child(label(live, 13.0, 400.0, t.dim(0.68)).shrink().truncate());
    }
    if let Some(failed) = &summary.failed {
        if !summary.label.is_empty() || summary.live.is_some() {
            line = line.child(label("·", 13.0, 400.0, t.dim(0.45)));
        }
        line = line.child(label(failed, 13.0, 400.0, t.red));
    }
    if let Some(unknown) = &summary.unknown {
        if !summary.label.is_empty() || summary.live.is_some() || summary.failed.is_some() {
            line = line.child(label("·", 13.0, 400.0, t.dim(0.45)));
        }
        line = line.child(label(unknown, 13.0, 400.0, t.dim(0.68)));
    }
    col_el = col_el.child(line);
    if turn.work_open {
        col_el = col_el.child(col().pl(6.0).pt(2.0).child(member_rows(
            &turn.tools,
            t,
            find,
            Tense::Live,
            Some(&s.copied_at),
        )));
    }
    col_el
}

fn work_fold(
    turn: &Turn,
    idx: usize,
    t: Tokens,
    find: &mut Option<FindPaint>,
    copied: Option<&CopiedAt>,
) -> El {
    let chevron: &'static Icon = if turn.work_open {
        &crate::CHEV_D
    } else {
        &crate::CHEV_R
    };
    // Settled without a summary (older segment, end marker
    // missing): the summary names the fold, not "Working".
    let head = if turn.worked.is_empty() {
        work_summary(&turn.tools)
    } else {
        turn.worked.clone()
    };
    let mut fold = col().key(format!("work-{idx}")).w_full().child(
        row()
            .key(format!("work-head-{idx}"))
            .role("button")
            .label(head.clone())
            .h(28.0)
            .items_center()
            .gap(8.0)
            .hover(t.wash(0.037))
            .radius(6.0)
            .on_press(move |s: &mut State| {
                if let Some(turn) = s.transcript.get_mut(idx) {
                    turn.work_open = !turn.work_open;
                }
            })
            .child(icon(&WRENCH, 13.0).color(t.dim(0.58)))
            .child(label(
                &head,
                14.0,
                if turn.work_open { 600.0 } else { 400.0 },
                if turn.work_open { t.text } else { t.dim(0.68) },
            ))
            .child(el().grow(1.0))
            .child(icon(chevron, 12.0).color(t.dim(0.45))),
    );
    if turn.work_open {
        let mut members = col().pl(6.0).gap(2.0).child(
            row()
                .h(24.0)
                .items_center()
                .gap(8.0)
                .child(icon(&crate::CHEV_R, 11.0).color(t.dim(if t.dark { 0.38 } else { 0.32 })))
                .child(label(&turn.work_summary, 13.5, 400.0, t.dim(0.68))),
        );
        members = members.child(member_rows(&turn.tools, t, find, Tense::Settled, copied));
        fold = fold.child(members);
    }
    fold.child(el().h(1.0).w_full().fill(t.border_light()).mt(6.0))
}

/// Whether the edited-files card paints its header band or
/// is the previous turn's card with the header scrolled off
/// (the 4dcaca7 refs keep all four file rows either way).
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditedHead {
    Full,
    ScrolledOff,
}

/// Edited-files card (v1 turn diff card): header + one row per
/// file in the seeded thread diff. `rows` selects a slice for
/// the scrolled-off previous card.
/// The full column (rich-bottom/palette refs) paints full
/// file names with the diff stats trailing; the dock column
/// truncates. Glyphs are muted ink (8e4c057 refs).
fn edited_card(t: Tokens, rows: std::ops::Range<usize>, slice: Slice, head: EditedHead) -> El {
    let header = head == EditedHead::Full;
    let wide = matches!(slice, Slice::Palette | Slice::Tail);
    // (wide name, dock-truncated name, adds, dels, generated)
    // Narrow (dock column) name: v1 truncates the
    // directory, keeps the basename whole (62b5248 refs).
    const FILES: [(&str, &str, &str, &str, &str, bool); 4] = [
        (
            "src/payments/webhook.rs",
            "src/p… ",
            "webhook.rs",
            "+42",
            "-18",
            false,
        ),
        (
            "src/payments/retry.rs",
            "src/payme… ",
            "retry.rs",
            "+87",
            "-0",
            false,
        ),
        (
            "tests/webhook_retry.rs",
            "t…",
            "webhook_retry.rs",
            "+64",
            "-6",
            false,
        ),
        ("Cargo.lock", "Cargo.l… ", "generated", "+12", "-12", true),
    ];
    let mut card = col()
        .key(if header {
            "edited-card"
        } else {
            "edited-card-prev"
        })
        .w_full()
        .radius(crate::output_view::CARD_RADIUS)
        // Ref card interior is the content surface; only
        // the hairline border/divider paint. Unified
        // shell (feac857): the edge is borderLight in
        // both variants, no dark-alpha discount.
        .fill(Color::TRANSPARENT)
        .border(1.0, t.border_light());
    if header {
        card = card.child(
            row()
                .h(59.0)
                .items_center()
                .gap(8.0)
                .pl(15.0)
                // pr19: chevron ink x1129-1136 in the
                // 49fe014 refs (pr10 painted x1138+).
                .pr(19.0)
                // Header band fill: 237 light / 23 dark
                // on the 241/21 content surface.
                .fill(t.wash(if t.dark { 0.009 } else { 0.018 }))
                .child(icon(&FILE_ICON, 16.0).color(t.dim(0.68)))
                .child(
                    col()
                        .grow(1.0)
                        .gap(1.0)
                        .child(label("Edited 4 files", 13.5, 600.0, t.text))
                        .child(
                            row()
                                .gap(6.0)
                                .child(label("+205", 12.5, 600.0, t.green))
                                .child(label("−36", 12.5, 600.0, t.red)),
                        ),
                )
                .child(label(
                    "Undo",
                    13.0,
                    400.0,
                    t.dim(if t.dark { 0.60 } else { 0.50 }),
                ))
                .child(icon(&UNDO_ARROW, 13.0).color(t.dim(0.55)))
                .child(
                    row()
                        // Ref pill x575-631 y389-412 in
                        // the dock frames (h24); px9
                        // painted x576-637 with ink
                        // x586-628 y394-403 vs ref ink
                        // x584-623 y396-404. px7 + label
                        // mt1 lands the left edge and ink
                        // start; the wider text advance
                        // keeps ~2px on the right.
                        .h(24.0)
                        .items_center()
                        .px(7.0)
                        .radius(8.0)
                        .fill(t.wash(if t.dark { 0.078 } else { 0.05 }))
                        .child(label("Review", 13.0, 400.0, t.text).mt(1.0)),
                )
                .child(icon(&crate::CHEV_D, 12.0).color(t.dim(0.55))),
        );
        // Header divider is darker than row dividers:
        // 224 light / 28 dark in the 49fe014 refs.
        card = card.child(
            el().h(1.0)
                .w_full()
                .fill(t.wash(if t.dark { 0.032 } else { 0.077 })),
        );
    }
    let last = rows.end - 1;
    for (at, (wide_name, narrow_dir, narrow_base, adds, dels, generated)) in
        FILES.iter().enumerate().take(rows.end).skip(rows.start)
    {
        if at > rows.start {
            card =
                card.child(
                    el().h(1.0)
                        .w_full()
                        .fill(t.wash(if t.dark { 0.026 } else { 0.057 })),
                );
        }
        let mut row_ = row()
            .h(if at == last || (at == rows.start && !header) {
                45.0
            } else {
                44.0
            })
            .items_center()
            .gap(10.0)
            .pl(14.0)
            // pr19: stats/icon cluster ink x1041-1141
            // in the 8b581ff ref; pr12 painted x1049+.
            .pr(19.0)
            .child(icon(&crate::CHEV_R, 11.0).color(t.dim(if t.dark { 0.38 } else { 0.32 })))
            .child({
                // Registry mark + colour at 16px
                // (00aa03d EditedFiles row).
                let (glyph, color) = crate::file_icons::paint_for_path(wide_name, t);
                icon(glyph, 16.0).color(color)
            });
        if wide {
            // v1 dims the directory, filename stays ink;
            // generated pill sits with the name.
            let (dir, base) = match wide_name.rfind('/') {
                Some(i) => (&wide_name[..=i], &wide_name[i + 1..]),
                None => ("", *wide_name),
            };
            row_ = row_.child(
                row()
                    .shrink()
                    .child(label(dir, 13.5, 400.0, t.dim(0.38)).truncate())
                    .child(label(base, 13.5, 400.0, t.text).truncate()),
            );
            if *generated {
                // Pill in the 49fe014 ref: x558-616 y164-179,
                // code_bg fill, 10px dim(0.38) word (04b022b core).
                row_ = row_.child(
                    row()
                        .items_center()
                        .h(16.0)
                        .px(7.0)
                        .ml(-2.0)
                        .radius(8.0)
                        .fill(t.code_bg)
                        .child(label("generated", 10.0, 400.0, t.dim(0.38))),
                );
            }
            row_ = row_.child(el().grow(1.0));
        } else {
            row_ = row_.child(
                row()
                    .child(label(narrow_dir, 13.5, 400.0, t.dim(0.38)).truncate())
                    .child(
                        label(
                            narrow_base,
                            13.5,
                            400.0,
                            if *generated { t.dim(0.55) } else { t.text },
                        )
                        .truncate(),
                    ),
            );
        }
        row_ = row_
            .child(el().grow(1.0))
            .child(label(adds, 12.5, 600.0, t.green))
            .child(label(dels, 12.5, 600.0, t.red))
            .child(icon(&EXTERNAL, 13.0).color(t.dim(if t.dark { 0.50 } else { 0.42 })))
            .child(icon(&DOTS_H, 13.0).color(t.dim(if t.dark { 0.50 } else { 0.42 })));
        card = card.child(row_);
    }
    card
}

/// Which kit Button variant a fix paints (v1
/// `variant={primary ? 'secondary' : 'primary'}`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum FixVariant {
    Primary,
    Secondary,
}

/// One problem-row fix button (v1 `ProblemRow` flush:
/// kit Button sm, primary variant for the lead fix,
/// secondary beside it). `provider`/`instance` are the
/// thread's own (v1 `thread.provider`).
/// The thread a problem fix acts on: its provider,
/// account instance, id, and the failed turn's exact
/// user parts for a resend.
#[derive(Clone)]
struct FixTarget {
    provider: String,
    instance: String,
    thread_id: String,
    parts: Vec<serde_json::Value>,
}

fn problem_fix_button(
    idx: usize,
    fix: ProblemFix,
    words: &str,
    variant: FixVariant,
    target: FixTarget,
    t: Tokens,
) -> El {
    let FixTarget {
        provider,
        instance,
        thread_id,
        parts,
    } = target;
    let button = row()
        .key(format!(
            "turn-problem-{}-{idx}",
            if variant == FixVariant::Primary {
                "fix"
            } else {
                "fix-secondary"
            }
        ))
        .role("button")
        .label(words.to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0);
    let button = if variant == FixVariant::Primary {
        // Kit Button sm primary (Direction C): accent
        // tint, hover step, 12/600 accent ink.
        button
            .fill(t.accent().alpha(if t.dark { 0.16 } else { 0.11 }))
            .hover(t.accent().alpha(if t.dark { 0.21 } else { 0.16 }))
    } else {
        // Kit Button sm secondary: wash fill, 12/500.
        button
            .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
            .hover(t.wash(0.09))
    };
    button
        .on_press(move |s: &mut State| match fix {
            ProblemFix::SignIn => {
                // v1 `signIn.run`: the account sheet signs
                // this instance in again (no instance adds
                // an account); Antigravity's own login and
                // unknown kinds land in Settings > Accounts.
                let instance = (!instance.is_empty()).then(|| instance.clone());
                if known_agent(&provider)
                    && !(provider == "antigravity" && instance.as_deref() == Some("default"))
                {
                    let target = instance.as_deref().map(|instance| {
                        crate::features::account_display_name(Some(instance), None)
                    });
                    s.features
                        .open_account_sheet(Some(provider.clone()), instance, false, target);
                } else {
                    s.settings.open = true;
                    s.settings.tab = crate::settings::ACCOUNTS_TAB;
                    if provider == "antigravity" {
                        s.settings.account_sel = 3;
                    }
                }
            }
            ProblemFix::AnotherAccount => {
                s.features
                    .open_account_sheet(Some(provider.clone()), None, false, None);
            }
            ProblemFix::ChooseModel => {
                s.picker_agent = s.agent;
                s.picker_open = true;
                s.perm_open = false;
                s.interaction_open = false;
            }
            ProblemFix::TryAgain | ProblemFix::CheckAgain => {
                // v1 `resend`: the same parts as a new
                // message, fire-and-forget (a refusal is
                // swallowed there; the settle here is
                // named Resend so it never clears the
                // composer's draft or busy state).
                if thread_id.is_empty() || parts.is_empty() {
                    return;
                }
                let req = crate::daemon::SendRequest {
                    thread_id: Some(thread_id.clone()),
                    project_id: None,
                    provider_kind: String::new(),
                    provider_instance: String::new(),
                    model: None,
                    effort: None,
                    permission_mode: None,
                    interaction_mode: None,
                    text: String::new(),
                    structured_parts: parts.clone(),
                    pal_mentions: Vec::new(),
                    attachments: Vec::new(),
                    delivery: crate::daemon::Delivery::Resend,
                    message_id: String::new(),
                    expected_turn_id: None,
                };
                let sent = s.client.as_ref().is_some_and(|client| {
                    client
                        .commands
                        .send(crate::daemon::Command::Send(Box::new(req)))
                        .is_ok()
                });
                if sent {
                    s.send_order.push_back(crate::daemon::Delivery::Resend);
                }
            }
        })
        .child(if variant == FixVariant::Primary {
            label(words, 12.0, 600.0, t.accent_fg())
        } else {
            label(words, 12.0, 500.0, t.text)
        })
}

fn turn_el(turn: &Turn, idx: usize, s: &State, t: Tokens, find: &mut Option<FindPaint>) -> El {
    let mut col_el = col().key(format!("turn-{idx}")).w_full();
    // Reading position for find's first jump (v1
    // `setFindReadingPosition`): live turns report
    // viewport intersection, topmost visible wins.
    // Seeded slices stay handler-free for parity.
    let reading_seq = if turn.user_seq > 0 {
        turn.user_seq
    } else {
        turn.assistant_seq
    };
    if s.slice == Slice::Live && reading_seq > 0 {
        let thread = s.open_thread.clone();
        col_el = col_el.on_intersection(
            IntersectionSpec::new(),
            move |s: &mut State, entry: rune::IntersectionEntry, tx: &mut rune::Tx| {
                s.rest
                    .note_turn_visible(&thread, reading_seq, entry.is_intersecting);
                tx.live_only();
            },
        );
    }
    if !turn.date.is_empty() {
        col_el = col_el.child(
            row()
                .key("date-sep")
                .h(28.0)
                .items_center()
                // WavyLine (feac857): row gap 16 -> 12,
                // rules borderLight.
                .gap(12.0)
                .child(el().grow(1.0).h(1.0).fill(t.border_light()))
                .child(label(&turn.date, 12.5, 400.0, t.dim(0.45)))
                .child(el().grow(1.0).h(1.0).fill(t.border_light())),
        );
    }
    if turn.attachment {
        col_el = col_el.child(row().justify_end().pb(8.0).child(attachment_tile(t)));
    }
    if turn.steered && !turn.user.is_empty() {
        col_el = col_el.child(
            row()
                .key(format!("steered-{idx}"))
                .justify_end()
                .pb(4.0)
                .pr(2.0)
                .child(label("Steered", 12.0, 500.0, t.dim(0.52))),
        );
    }
    if !turn.user.is_empty() {
        // Your message color (#2328): a picked tint
        // paints solid, converged so the ink reads on
        // it; no pick keeps the theme bubble fill.
        let bubble_fill = match s.settings.own_bubble_effective() {
            Some(hex) => hue(crate::theme::converge_own_bubble_fill(hex, t.ink_rgb)),
            None => t.bubble,
        };
        let hovered = s.hover_turn == Some(idx);
        let mut bubble_row = row()
            .key(format!("user-{idx}"))
            .justify_end()
            .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                s.hover_turn = if hovered { Some(idx) } else { None };
            })
            .child(
                row()
                    .max_w(560.0)
                    // v1 bubble.tsx 4dcaca7: px12 py9,
                    // radius 12, 1px borderLight rim
                    // (was px13 py8 r14, no border).
                    .min_h(39.0)
                    .items_center()
                    .px(12.0)
                    .py(9.0)
                    .radius(12.0)
                    .border(1.0, t.border_light())
                    .fill(bubble_fill)
                    .child(paint_find(
                        text(turn.user.clone())
                            .font(font(14.0, 400.0).lh(21.0))
                            .color(t.text)
                            .wrap(),
                        &turn.user.clone(),
                        find,
                    )),
            );
        if hovered
            && (!turn.user_at.is_empty() || interaction_marker(&turn.interaction_mode).is_some())
        {
            // Overlay below-right of the bubble, over the next
            // turn's first line, like the rich-bottom ref.
            bubble_row = bubble_row.child(
                user_footer(
                    &turn.user_at,
                    &turn.interaction_mode,
                    t,
                    &turn.user,
                    Some(&s.copied_at),
                )
                .absolute(548.0, 42.0),
            );
        }
        col_el = col_el.child(bubble_row);
    }
    // Working indicators only on the latest turn (cf90a56):
    // older segments settle into the fold even when their
    // end marker is missing, never as live work. The retry
    // row counts down on the same liveness (v1 rows.tsx
    // `running`).
    let live = retry_live(s, idx);
    if !turn.retry_notice.is_empty() {
        // Provider retry row (v1 rows.tsx notice
        // arm): alert glyph in a 20px box, muted
        // words on one clipped line, py4 gap8. While
        // the turn runs the stated wait counts down
        // each second (v1 `retryNoticeText`); settled
        // history keeps the daemon's words.
        let line = retry_notice_text(turn, live.then_some(epoch_now_ms()));
        col_el = col_el.child(
            row()
                .key(format!("retry-notice-{idx}"))
                .items_start()
                .gap(8.0)
                .py(4.0)
                .child(
                    el().size(20.0, 24.0)
                        .center()
                        .child(icon(&ALERT, 16.0).color(t.muted(1.0))),
                )
                .child(
                    label(&line, 14.0, 400.0, t.muted(1.0))
                        .font(font(14.0, 400.0).lh(24.0))
                        .truncate()
                        .grow(1.0),
                ),
        );
    }
    if live {
        col_el = col_el
            .child(el().h(14.0))
            .child(live_work(turn, idx, s, t, find));
    } else if !turn.worked.is_empty() || !turn.tools.is_empty() {
        col_el =
            col_el
                .child(el().h(14.0))
                .child(work_fold(turn, idx, t, find, Some(&s.copied_at)));
    }
    let blocks = parse_blocks(&turn.assistant);
    // Slice framing: palette/find/projects refs share
    // the rich-bottom background exactly (prev card
    // bottom 214, card 401..640 in reference-2f5f43a),
    // so Palette frames as Tail. The dock column sits
    // its own geometry (prev card bottom 168, card
    // top 401).
    let body_pt = if turn.assistant.is_empty() && !turn.consultations.is_empty() {
        // Pal-only turn: the consultation row carries
        // its own top padding under the bubble.
        2.0
    } else if live {
        // The answer follows the live work (v1 live-work
        // padding-bottom 8); no bubble-to-body seed pitch.
        if turn.assistant.is_empty() { 0.0 } else { 12.0 }
    } else if turn.user.is_empty() {
        16.0
    } else if matches!(s.slice, Slice::Tail | Slice::Palette | Slice::Dock) {
        45.0
    } else {
        44.0
    };
    let mut body = col().key(format!("assistant-{idx}")).gap(14.0).pt(body_pt);
    for block in &blocks {
        body = body.child(block_el(
            block,
            t,
            find,
            Some(&s.details_open),
            Some(&s.code_wrap),
            Some(&s.code_expanded),
            Some(&s.diff_collapsed),
            Some(&s.copied_at),
        ));
    }
    col_el = col_el.child(body);
    // Pal consultations under the answer (v1 Turn:
    // visuals, pages, apps, then consultations).
    for consultation in &turn.consultations {
        col_el = col_el.child(crate::pal_consult::row_el(s, consultation, t));
    }
    // Pal reply receipts under the answer (v1
    // TurnFooterPre: receipts first, then Stopped /
    // edited-files / footer); nothing outside Pal
    // threads or before the turn ends.
    if let Some(receipts) = crate::pals_receipts::view(s, t, turn, idx) {
        col_el = col_el.child(receipts);
    }
    if turn.stopped && !live {
        // v1 TurnFooterPre: an interrupted turn says so
        // under its answer, above the edited-files card.
        col_el = col_el.child(row().key(format!("stopped-{idx}")).pt(4.0).child(label(
            "Stopped.",
            14.0,
            400.0,
            t.dim(0.68),
        )));
    }
    if turn.failed
        && !live
        && let Some(failure) = &turn.failure
    {
        // v1 `TurnProblem`: the failed turn's problem row
        // under the answer (flush ProblemRow geometry as
        // pals_memory's card); a limit body leads with
        // the reset time the daemon named (4dcaca7).
        let thread = s.thread_at(s.selected);
        let provider = thread.map_or("", |th| th.provider_kind.as_str());
        let instance = thread.map_or("", |th| th.provider_instance.as_str());
        let read_only = thread.is_some_and(|th| th.subagent);
        let thread_id = thread.map_or("", |th| th.id.as_str()).to_owned();
        let (title, body) = failure.view(provider);
        let fixes = failure.fixes(
            provider,
            read_only,
            !turn.user_parts.is_empty() && !thread_id.is_empty(),
        );
        let provider = provider.to_owned();
        let instance = instance.to_owned();
        let mut card = col()
            .key(format!("turn-problem-{idx}"))
            .gap(6.0)
            // Unified shell (feac857): padding 12,
            // codeSurface well, 1px borderLight rim
            // (was padding 14, settings card, wash).
            .padding(12.0)
            .radius(crate::output_view::CARD_RADIUS)
            .fill(t.code_bg)
            .border(1.0, t.border_light())
            .child(label(&title, 13.0, 600.0, t.text))
            .child(label(&body, 13.0, 400.0, t.dim(0.75)).wrap());
        // Fixes + Show details on one row (v1 ProblemRow
        // flush: primary fix, secondary fix, then the
        // ghost toggle; r80/r82/r83). No detail, no
        // toggle. Open state rides `details_open` keyed
        // by content, like markdown details blocks.
        let detail = failure.detail();
        let detail_key = detail.map(|detail| content_key("turn-problem", &failure.error, detail));
        let open = detail_key
            .as_ref()
            .and_then(|key| s.details_open.get(key).copied())
            .unwrap_or(false);
        if fixes.0.is_some() || fixes.1.is_some() || detail.is_some() {
            let mut actions = row().items_center().gap(6.0);
            // A lone secondary leads as primary (v1
            // `variant={primary ? 'secondary' : 'primary'}`).
            let lead = fixes.0.or(fixes.1);
            let second = fixes.0.and(fixes.1);
            let target = FixTarget {
                provider,
                instance,
                thread_id,
                parts: turn.user_parts.clone(),
            };
            if let Some(fix) = lead {
                actions = actions.child(problem_fix_button(
                    idx,
                    fix,
                    failure.fix_label(fix, &target.provider),
                    FixVariant::Primary,
                    target.clone(),
                    t,
                ));
            }
            if let Some(fix) = second {
                actions = actions.child(problem_fix_button(
                    idx,
                    fix,
                    failure.fix_label(fix, &target.provider),
                    FixVariant::Secondary,
                    target,
                    t,
                ));
            }
            if let Some(key) = detail_key {
                actions = actions.child(
                    row()
                        .key(format!("turn-problem-details-{idx}"))
                        .role("button")
                        .label(if open { "Hide details" } else { "Show details" }.to_owned())
                        .items_center()
                        .gap(4.0)
                        .px(8.0)
                        .py(4.0)
                        .radius(6.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.details_open.insert(key.clone(), !open);
                        })
                        .child(label(
                            if open { "Hide details" } else { "Show details" },
                            12.5,
                            500.0,
                            t.dim(0.75),
                        ))
                        .child(
                            icon(if open { &crate::CHEV_D } else { &crate::CHEV_R }, 11.0)
                                .color(t.dim(0.75)),
                        ),
                );
            }
            card = card.child(actions);
        }
        if let Some(detail) = detail
            && open
        {
            let copy_text = detail.to_owned();
            // v1 `useDetails`: pressing copy flips
            // the glyph to a check labelled Copied
            // for 1.5s (r81 owed; the timed repaint
            // landed with the other copy buttons).
            let copy_key = content_key("turn-problem-copy", &failure.error, detail);
            let flashed = is_copied(Some(&s.copied_at), &copy_key);
            // Report a problem inside the box (v1
            // `onReport`, r81): ghost button under the
            // detail, mt4 ml-4; the press composes the
            // redacted draft from this view and opens
            // the review sheet. Nothing leaves until
            // the sheet confirms.
            let report_kind = failure
                .problem
                .as_ref()
                .map(|problem| problem.kind.clone())
                .filter(|kind| !kind.is_empty())
                .unwrap_or_else(|| "internal".to_owned());
            let report_subject = failure
                .problem
                .as_ref()
                .and_then(|problem| problem.subject.clone());
            let report_title = title;
            let report_detail = detail.to_owned();
            let daemon_version =
                (!s.settings.daemon_version.is_empty()).then(|| s.settings.daemon_version.clone());
            card = card.child(
                col()
                    .key(format!("turn-problem-detail-{idx}"))
                    .pl(10.0)
                    .pr(4.0)
                    .py(8.0)
                    .radius(8.0)
                    .border(1.0, t.border_light())
                    .fill(t.wash(0.025))
                    .child(
                        row()
                            .gap(4.0)
                            .child(
                                label(detail, 12.0, 400.0, t.dim(0.8))
                                    .font(font(12.0, 400.0).mono().lh(18.0))
                                    .wrap()
                                    .grow(1.0)
                                    .shrink(),
                            )
                            .child(
                                el().size(24.0, 24.0)
                                    .role("button")
                                    .label(
                                        if flashed { "Copied" } else { "Copy details" }.to_owned(),
                                    )
                                    .radius(6.0)
                                    .hover(t.wash(0.05))
                                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                                        s.copied_at.insert(
                                            copy_key.clone(),
                                            (epoch_now_ms(), PROBLEM_COPIED_MS),
                                        );
                                        tx.copy(copy_text.clone());
                                    })
                                    // v1 IconButton sm: 14px glyph,
                                    // iconSecondary in both states
                                    // (no green, unlike CopyAction).
                                    .child(
                                        icon(if flashed { &CHECK } else { &COPY }, 14.0)
                                            .color(t.dim(0.66)),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .key(format!("turn-problem-report-{idx}"))
                            .role("button")
                            .label("Report a problem".to_owned())
                            .items_center()
                            .mt(4.0)
                            .ml(-4.0)
                            .px(8.0)
                            .py(4.0)
                            .radius(6.0)
                            .hover(t.wash(0.05))
                            .on_press(move |s: &mut State| {
                                let (environment, names) = crate::report_dialog::local_context(
                                    crate::whats_new::APP_VERSION,
                                    daemon_version.clone(),
                                );
                                let draft = crate::report_dialog::build_problem_report(
                                    &report_kind,
                                    report_subject.as_deref(),
                                    &report_title,
                                    &report_detail,
                                    &environment,
                                    &names,
                                );
                                s.features.open_problem_report(draft, names);
                            })
                            .child(label("Report a problem", 12.5, 500.0, t.dim(0.75))),
                    ),
            );
        }
        col_el = col_el.child(card);
    }
    if turn.edited_card {
        // Card top 401 in every framing; the dock
        // column's narrower body wraps taller to match.
        let gap = 8.0;
        col_el = col_el
            .child(el().h(gap))
            .child(edited_card(t, 0..4, s.slice, EditedHead::Full));
    }
    if !turn.at.is_empty() {
        col_el = col_el
            .child(el().h(match s.slice {
                Slice::Palette | Slice::Tail => 6.0,
                _ => 2.0,
            }))
            .child(footer(
                &turn.at,
                t,
                &format!("footer-{idx}"),
                if idx + 1 == s.transcript.len() {
                    FooterKind::Last
                } else {
                    FooterKind::Earlier
                },
                &turn.assistant,
                Some(&s.copied_at),
            ));
    }
    col_el
}

/// Prompt-rail ticks left of the column (v1 minimap dashes:
/// 1px tall, widths 7/11/16/11/7, active full ink, rest 0.6).
fn prompt_rail(t: Tokens) -> El {
    let mut rail = col().key("prompt-rail").gap(13.0);
    for (i, w) in [7.0, 11.0, 16.0, 11.0, 7.0].into_iter().enumerate() {
        rail = rail.child(
            el().size(w, 1.0)
                .fill(t.dim(if i == 2 { 1.0 } else { 0.6 })),
        );
    }
    rail.absolute(21.0, 300.0)
}

/// Which turn holds `target`'s row (v1 `turnHolds` over
/// this app's turn model: user/assistant seq; work and
/// visuals fold into the assistant row here).
pub fn turn_index_for_target(turns: &[Turn], target: &FindTarget) -> Option<usize> {
    if target.seq == 0 {
        return None;
    }
    turns
        .iter()
        .position(|turn| turn.user_seq == target.seq || turn.assistant_seq == target.seq)
}

/// Whether older history remains to page in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "older-history paging is daemon/main work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub enum EarlierHistory {
    /// An older page can still be loaded.
    Available,
    /// Everything is already loaded.
    Exhausted,
}

/// Whether `target`'s block is not loaded yet but an
/// older page can still bring it (v1 `needsOlderPage`):
/// everything from the oldest loaded row on is here, so a
/// missing row past it is one the transcript does not show.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "older-history paging is daemon/main work (parallel lane); core landed first, docs/search-r5.md"
    )
)]
pub fn needs_older_page(turns: &[Turn], target: &FindTarget, earlier: EarlierHistory) -> bool {
    if earlier == EarlierHistory::Exhausted || turn_index_for_target(turns, target).is_some() {
        return false;
    }
    let oldest = turns
        .iter()
        .flat_map(|turn| [turn.user_seq, turn.assistant_seq])
        .filter(|seq| *seq > 0)
        .min();
    oldest.is_none_or(|oldest| oldest > target.seq)
}

/// Where a find jump lands the active match's midpoint,
/// in points below the transcript viewport's top (v1
/// `useFindJump` placement): the match's 24pt slice sits
/// a third of the way down the space below the find bar
/// — `desired = FIND_BAR_CLEARANCE + max(0, (height -
/// FIND_BAR_CLEARANCE) / 3 - 24)` for the slice top, so
/// its midpoint is 12 further. A viewport too short for
/// the third keeps the slice just below the bar.
pub fn find_placement_center_y(viewport_h: f32) -> f32 {
    FIND_BAR_CLEARANCE + ((viewport_h - FIND_BAR_CLEARANCE) / 3.0 - 24.0).max(0.0) + 12.0
}

/// Whether the active match already sits in view (v1
/// `useFindJump` unless-visible): wholly below the find
/// bar's clearance and above the viewport's bottom —
/// the composer sits outside the transcript viewport,
/// so its bottom is v1's above-the-composer edge. A
/// match taller than that band is never already in
/// view; it places third-down like any other.
pub fn find_already_in_view(top: f32, bottom: f32, viewport_h: f32) -> bool {
    viewport_h > 0.0 && top >= FIND_BAR_CLEARANCE && bottom <= viewport_h
}

/// Which jump a queued reveal belongs to, so a stale
/// post-layout read (the reader stepped again, or
/// closed the bar, before it landed) scrolls nothing:
/// the exact daemon target, generation included, or
/// the seeded local fold's index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindReveal {
    Target(FindTarget),
    Local(usize),
}

impl FindReveal {
    fn is_current(&self, mark: Option<&FindMark>) -> bool {
        let Some(mark) = mark else {
            return false;
        };
        match self {
            Self::Target(target) => mark.target.as_ref() == Some(target),
            Self::Local(index) => mark.target.is_none() && mark.local_index == Some(*index),
        }
    }
}

/// What one post-layout read of the active mark asks
/// the transcript to do (v1 `useFindJump` placement).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindScroll {
    /// Already in view, or revealed with no mark to
    /// place from: hold still.
    Stay,
    /// Place the mark a third down below the bar.
    Place,
    /// Reveal the target's row at the viewport top,
    /// then place from the mark it mounts.
    RevealRow,
}

/// Which read of the active mark is deciding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindPhase {
    /// First read, target row known.
    First,
    /// First read, no row known (the seeded local
    /// fold): the mark places unconditionally.
    Local,
    /// Read after the row reveal.
    Revealed,
}

/// Decide a find jump's scroll from the active mark's
/// post-layout bounds (`None`: unmounted/elided, or no
/// mark paints at all — Markdown hid the match, its
/// result still loading). Before the row reveal, a
/// mark already in view holds still and anything else
/// reveals the row first, as v1 does (`scrollToItem`
/// to the row top, then place from the marked
/// element's bounds). After the reveal, a mark that
/// reports places third-down even if the reveal put
/// it in view (v1 places on its first attempt
/// regardless), and one that still does not report
/// stays at the row top — v1's "a block with no text
/// to mark stays at the top of the viewport".
fn find_scroll(mark: Option<(f32, f32)>, viewport_h: f32, phase: FindPhase) -> FindScroll {
    match phase {
        FindPhase::Revealed => {
            if mark.is_some() {
                FindScroll::Place
            } else {
                FindScroll::Stay
            }
        }
        FindPhase::First | FindPhase::Local => {
            if mark.is_some_and(|(top, bottom)| find_already_in_view(top, bottom, viewport_h)) {
                FindScroll::Stay
            } else if phase == FindPhase::First {
                FindScroll::RevealRow
            } else {
                FindScroll::Place
            }
        }
    }
}

/// Reveal the active find match in the transcript scroll
/// viewport (v1 `useFindJump` placement): a match
/// already in view below the bar scrolls nothing;
/// otherwise its row (`row`, v1 `findRowIndex`'s row)
/// is revealed at the viewport top and, once the
/// marked element reports bounds, placed a third down
/// below the bar ([`find_placement_center_y`]) via
/// Rune's anchored highlight placement, instant as
/// v1's `scrollToItem` placement is. A target whose
/// block paints no mark (Markdown hid the match, its
/// result still loading) stays at the row top, as in
/// v1, instead of asking for a highlight key that
/// never exists. Rune has no unless-visible anchored
/// placement, so with a known viewport the active
/// highlight's post-layout geometry is read first
/// (`read_highlights_after_layout`: the frame that
/// paints the new active match, fold opened, measures
/// it) and the reveal/placement is queued from there,
/// a frame later than v1's. Until the transcript has
/// reported its viewport height the read's own
/// viewport rect supplies it, so a jump before the
/// first scroll report still reveals its row when no
/// mark paints instead of asking for a highlight key
/// that never exists; only the row-less seeded local
/// fold keeps the centre-unless-visible stand-in
/// there, having no row to reveal.
pub fn scroll_to_active(
    tx: &mut rune::Tx,
    viewport_h: f32,
    reveal: FindReveal,
    row: Option<String>,
) {
    if viewport_h <= 0.0 && row.is_none() {
        tx.scroll_center_unless_visible_in("transcript-scroll", FIND_ACTIVE_KEY);
        return;
    }
    tx.read_highlights_after_layout(
        "transcript-scroll",
        [FIND_ACTIVE_KEY],
        move |s: &mut State, batch, tx| {
            if !reveal.is_current(s.rest.find_mark().as_ref()) {
                tx.live_only();
                return;
            }
            let height = batch
                .viewport_rect
                .map_or(viewport_h, |rect| rect[3])
                .max(0.0);
            let mark = batch
                .highlights
                .first()
                .and_then(Option::as_ref)
                .map(|highlight| (highlight.top(), highlight.bottom()));
            let phase = if row.is_some() {
                FindPhase::First
            } else {
                FindPhase::Local
            };
            match find_scroll(mark, height, phase) {
                FindScroll::Stay => tx.live_only(),
                FindScroll::Place => {
                    tx.scroll_key_center_at(FIND_ACTIVE_KEY, find_placement_center_y(height));
                }
                FindScroll::RevealRow => {
                    let Some(row) = row else {
                        tx.live_only();
                        return;
                    };
                    tx.scroll_key_to(row, 0.0);
                    tx.read_highlights_after_layout(
                        "transcript-scroll",
                        [FIND_ACTIVE_KEY],
                        move |s: &mut State, batch, tx| {
                            if !reveal.is_current(s.rest.find_mark().as_ref()) {
                                tx.live_only();
                                return;
                            }
                            let height =
                                batch.viewport_rect.map_or(height, |rect| rect[3]).max(0.0);
                            let mark = batch
                                .highlights
                                .first()
                                .and_then(Option::as_ref)
                                .map(|highlight| (highlight.top(), highlight.bottom()));
                            match find_scroll(mark, height, FindPhase::Revealed) {
                                FindScroll::Place => tx.scroll_key_center_at(
                                    FIND_ACTIVE_KEY,
                                    find_placement_center_y(height),
                                ),
                                FindScroll::Stay | FindScroll::RevealRow => tx.live_only(),
                            }
                        },
                    );
                }
            }
        },
    );
}

/// One pin/mention jump target (v1 `JumpTarget`, a
/// `MessagePin`'s identity fields): a pinned message or
/// an `@you` mention, landed by the same request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MessageJump {
    /// The message itself (v1 `message_id`).
    pub message_id: String,
    /// The turn holding it (v1 `turn_id`).
    pub turn_id: String,
    /// Event sequence of the message (v1 `seq`).
    pub seq: i64,
    /// `assistant` answer or `user` row (v1 `role`).
    pub role: String,
}

/// The transcript row key a jump lands on (v1
/// `pinRowIndex`, exact): a target naming a message
/// lands only on the turn holding that message (prompt
/// or answer id, v1 `turnHoldsPin`; a mid-turn user
/// entry folds to its own turn here, so its id is a
/// prompt id) — a surviving turn or a matching seq
/// never stands in for a deleted message, which is
/// what lets the caller call the source gone. Seq is
/// the lookup only for a target naming no message (a
/// saved excerpt). An answer lands on its body row,
/// not the turn's main row (the prompt and work above
/// it); anything else lands on the main row. `None`
/// when no loaded turn holds it.
pub fn message_jump_key(turns: &[Turn], target: &MessageJump) -> Option<String> {
    let idx = if target.message_id.is_empty() {
        (target.seq != 0).then(|| {
            turns
                .iter()
                .position(|turn| turn.user_seq == target.seq || turn.assistant_seq == target.seq)
        })??
    } else {
        turns.iter().position(|turn| {
            turn.id == target.message_id || turn.assistant_id == target.message_id
        })?
    };
    let turn = &turns[idx];
    let answer = target.role == "assistant"
        || (target.message_id.is_empty() && turn.assistant_seq == target.seq);
    Some(if answer && !turn.assistant.is_empty() {
        format!("assistant-{idx}")
    } else {
        format!("turn-{idx}")
    })
}

/// Jump to a pinned/mentioning message (v1
/// `requestPinJump` landing): reveals its row in the
/// transcript scroll. False when no loaded turn holds
/// it; the caller proves absence against a fresh full
/// snapshot before calling the source gone (this app
/// loads whole history, so there is no older page to
/// walk as v1 `pageInTarget` does).
pub fn jump_to_message(tx: &mut rune::Tx, turns: &[Turn], target: &MessageJump) -> bool {
    let Some(key) = message_jump_key(turns, target) else {
        return false;
    };
    tx.scroll_center_unless_visible_in("transcript-scroll", key);
    true
}

/// Jump to `target` (v1 `selectFind`/`stepFind` landing):
/// a fold holding it opens at once, only that fold
/// (`find/mark.ts`), then the active match reveals.
/// Returns false when the target's turn is not loaded —
/// the caller pages older history in first
/// ([`needs_older_page`], bounded by `MAX_FIND_PAGES`)
/// and retries, as v1 `pageInTarget` does. A date-only
/// search (`searched` empty) paints no wash and registers
/// no mark in v1 (`findWash`/`useFindMark` read the
/// searched query), so its jump is the row reveal alone:
/// the turn's main row at the viewport top
/// (`useFindJump`'s `scrollToItem(index + lead, 0)`, with
/// no mark bounds to place third-down from).
pub fn jump_to_target(
    tx: &mut rune::Tx,
    turns: &mut [Turn],
    target: &FindTarget,
    searched: &str,
    viewport_h: f32,
) -> bool {
    let Some(idx) = turn_index_for_target(turns, target) else {
        return false;
    };
    if target.part != "message"
        && let Some(turn) = turns.get_mut(idx)
    {
        turn.work_open = true;
    }
    if searched.is_empty() {
        tx.scroll_key_to(format!("turn-{idx}"), 0.0);
    } else {
        // The row v1 reveals before placing (its
        // `findRowIndex`): an answer match's answer row,
        // else the turn's main row. A keyword target
        // whose block paints no mark stays there.
        let turn = &turns[idx];
        let row = if target.seq == turn.assistant_seq
            && target.part == "message"
            && !turn.assistant.is_empty()
        {
            format!("assistant-{idx}")
        } else {
            format!("turn-{idx}")
        };
        scroll_to_active(
            tx,
            viewport_h,
            FindReveal::Target(target.clone()),
            Some(row),
        );
    }
    true
}

/// Write a find jump's fence opening to reader state
/// (v1 `useFindJump` calling `expandCode` before
/// placing, `find/useFindJump.ts` at 4dcaca7): the
/// fence holding the active match in its hidden chunk
/// — or a collapsed diff holding it anywhere — opens
/// `expanded: true, collapsed: false` in the shared
/// row state, so it stays open after stepping past
/// the match or closing find, until Show less. Paint
/// alone derives the opening from the active match
/// (r81), which folded it back; this persists it.
/// Which fence opens is read off a dry paint of the
/// target turn with the jump's mark, so the match
/// counting is paint's own, never a second count
/// that could drift from it. Call after
/// [`jump_to_target`] lands (its work fold is open,
/// as the revealing paint counts it).
pub fn persist_expand_code(s: &mut State, target: &FindTarget, query: &str) {
    let Some(idx) = turn_index_for_target(&s.transcript, target) else {
        return;
    };
    let mark = FindMark {
        query: query.to_owned(),
        target: Some(target.clone()),
        local_index: None,
    };
    let active = active_by_turn(s, Some(&mark)).get(idx).copied().flatten();
    let mut paint = FindPaint::new(query, active);
    let _dry = turn_el(&s.transcript[idx], idx, s, Tokens::of(s.mode), &mut paint);
    let Some(paint) = paint else {
        return;
    };
    for key in paint.expand_keys {
        s.code_expanded.insert(key, true);
    }
    for key in paint.uncollapse_keys {
        s.diff_collapsed.insert(key, false);
    }
}

/// Active occurrence per turn index for `mark`, in
/// transcript order (see [`FindMark`]).
fn active_by_turn(s: &State, mark: Option<&FindMark>) -> Vec<Option<usize>> {
    let mut active = vec![None; s.transcript.len()];
    let Some(mark) = mark else {
        return active;
    };
    if let Some(target) = &mark.target {
        if let Some(idx) = turn_index_for_target(&s.transcript, target) {
            let turn = &s.transcript[idx];
            // Rendered order is user bubble, work, answer:
            // a target past the user row counts its matches
            // first.
            let base = if target.seq == turn.user_seq && target.part == "message" {
                0
            } else {
                find_ranges(&turn.user, &mark.query).len()
            };
            active[idx] = Some(base + target.occurrence);
        }
        return active;
    }
    if let Some(local) = mark.local_index {
        let mut seen = 0;
        for (idx, turn) in s.transcript.iter().enumerate() {
            let count = find_ranges(&turn.user, &mark.query).len()
                + find_ranges(&turn.assistant, &mark.query).len();
            if local < seen + count {
                active[idx] = Some(local - seen);
                break;
            }
            seen += count;
        }
    }
    active
}

/// Running-turn checklist strip directly above the composer
/// (#1590): closed = progress ring + current step + done
/// count; open = every step (scrolls past ~7 rows). Press
/// toggles. An approval/question card takes its place, and
/// it leaves when the turn ends (plan only folds live).
fn checklist_strip(s: &State, t: Tokens) -> Option<El> {
    if s.settings.requests_open && !s.settings.requests.is_empty() {
        return None;
    }
    let plan = active_plan(&s.transcript)?;
    let done = plan.iter().filter(|x| x.status == PlanStatus::Done).count();
    let current = plan
        .iter()
        .find(|x| x.status == PlanStatus::Active)
        .or_else(|| plan.iter().find(|x| x.status == PlanStatus::Pending))
        .map_or("", |x| x.label.as_str());
    // Progress ring: dim track circle, filled disc scaled by
    // the done fraction inside it.
    let frac = f32::from(u16::try_from(done).unwrap_or(u16::MAX))
        / f32::from(u16::try_from(plan.len()).unwrap_or(u16::MAX));
    let disc = 4.0 + 8.0 * frac;
    let ring = el()
        .size(18.0, 18.0)
        .radius(9.0)
        .border(2.0, t.dim(0.25))
        .center()
        .child(
            el().size(disc, disc)
                .radius(disc / 2.0)
                .fill(hue(0x000E_9F8A)),
        );
    let head = row()
        .key("checklist-head")
        .role("button")
        .label(format!("Checklist {done}/{}", plan.len()))
        .h(36.0)
        .w_full()
        .items_center()
        .gap(9.0)
        .px(14.0)
        .hover(t.wash(0.037))
        .on_press(|s: &mut State| s.checklist_open = !s.checklist_open)
        .child(ring)
        .child(
            label(current, 13.5, 500.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(label(
            &format!("{done}/{}", plan.len()),
            13.0,
            500.0,
            t.dim(0.58),
        ))
        .child(
            icon(
                if s.checklist_open {
                    &crate::CHEV_D
                } else {
                    &crate::CHEV_R
                },
                12.0,
            )
            .color(t.dim(0.45)),
        );
    let mut strip = col()
        .key("checklist")
        .w_full()
        .mb(8.0)
        .radius(14.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
        .child(head);
    if s.checklist_open {
        let mut rows = col().key("checklist-rows").pb(6.0);
        for (i, step) in plan.iter().enumerate() {
            let (glyph, color) = match step.status {
                PlanStatus::Done => ("\u{2713}", hue(0x000E_9F8A)),
                PlanStatus::Active => ("\u{25cf}", hue(0x000E_9F8A)),
                PlanStatus::Pending => ("\u{25cb}", t.dim(0.4)),
            };
            rows = rows.child(
                row()
                    .key(format!("checklist-step-{i}"))
                    .h(28.0)
                    .items_center()
                    .gap(9.0)
                    .px(14.0)
                    .child(
                        el().size(18.0, 18.0)
                            .center()
                            .child(label(glyph, 12.0, 600.0, color)),
                    )
                    .child(
                        label(
                            &step.label,
                            13.5,
                            if step.status == PlanStatus::Active {
                                600.0
                            } else {
                                400.0
                            },
                            match step.status {
                                PlanStatus::Done => t.dim(0.52),
                                PlanStatus::Active => t.text,
                                PlanStatus::Pending => t.dim(0.72),
                            },
                        )
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                    ),
            );
        }
        strip = strip.child(rows.scroll(ScrollSpec::default()).max_h(202.0));
    }
    Some(strip)
}

/// Transcript scroll column + composer, replacing the empty
/// placeholder once a thread is open / seeded. An open
/// find bar paints its wash + active match from
/// `Rest::find_mark` (settled searched query + exact
/// target live; typed query + index in the seeded local
/// fold); [`view_with_find`] takes an explicit mark.
pub fn view(s: &State, t: Tokens) -> El {
    let mark = s.rest.find_mark();
    view_with_find(s, t, mark.as_ref())
}

/// [`view`] with an explicit find mark (v1 session
/// `searched` + `target`): the wash and the exact active
/// match paint; pair with [`jump_to_target`] on
/// select/step for the scroll reveal.
pub fn view_with_find(s: &State, t: Tokens, mark: Option<&FindMark>) -> El {
    let active = active_by_turn(s, mark);
    let paint = |idx: usize| {
        mark.and_then(|mark| FindPaint::new(&mark.query, active.get(idx).copied().flatten()))
    };
    // With the dock open the content card narrows to 426 at
    // 1280 wide and v1's column narrows to 312 centred in it
    // (dock refs: text/composer edges at 364/676).
    let column_w = if s.dock.open || s.rest.terminal_open || s.rest.panes.len() == 2 {
        312.0
    } else {
        // 736: card/composer borders land x422 and x1157.
        736.0
    };
    let mut column = col().key("transcript-column").w(column_w);
    match s.slice {
        Slice::Tail => {
            // Rich-bottom framing (measured on the
            // reference-2f5f43a frames, 0-based rows):
            // bottom-anchored tail — the previous turn's
            // edited-files card with its header scrolled
            // off but all four file rows showing (row
            // dividers 79/124/169, bottom 214; the first
            // row's top clips under the titlebar), its
            // 9:15 footer, then the last turn whole
            // (edited card top 401, bottom 640) with empty
            // space to the composer. mt(-13) sat every
            // horizontal rule in the column exactly 1px
            // high against the refs (r95 measure: centre
            // bad 38774 -> 25549 light under a +1 shift).
            column = column
                .child(edited_card(t, 0..4, Slice::Tail, EditedHead::ScrolledOff).mt(-12.0))
                .child(el().h(8.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-tail-prev",
                    FooterKind::Earlier,
                    s.transcript
                        .get(s.transcript.len().saturating_sub(2))
                        .map_or("", |turn| turn.assistant.as_str()),
                    Some(&s.copied_at),
                ))
                .child(el().h(16.0));
            if let Some(turn) = s.transcript.last() {
                let idx = s.transcript.len() - 1;
                column = column.child(turn_el(turn, idx, s, t, &mut paint(idx)));
            }
        }
        Slice::Dock => {
            // Bottom-anchored: previous turn's card tail +
            // footer, then the last turn whole.
            // Dock/terminal refs (reference-2f5f43a,
            // 0-based rows): prev card rows 1..4, first
            // row top clipped under the titlebar,
            // dividers 78/123, bottom 168; the narrower
            // body wraps one line taller, so the tail
            // card still lands at top 401 like Tail.
            // mt(-14) sat the column 1px high (r95).
            column = column
                .child(edited_card(t, 1..4, Slice::Dock, EditedHead::ScrolledOff).mt(-13.0))
                .child(el().h(10.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-dock-prev",
                    FooterKind::Earlier,
                    s.transcript
                        .get(s.transcript.len().saturating_sub(2))
                        .map_or("", |turn| turn.assistant.as_str()),
                    Some(&s.copied_at),
                ))
                .child(el().h(14.0));
            if let Some(turn) = s.transcript.last() {
                let last = s.transcript.len() - 1;
                column = column.child(turn_el(turn, 4, s, t, &mut paint(last)));
            }
        }
        Slice::Palette => {
            // Palette/find/projects refs: same background
            // as rich-bottom, Tail framing (mt -12, r95).
            column = column
                .child(edited_card(t, 0..4, Slice::Palette, EditedHead::ScrolledOff).mt(-12.0))
                .child(el().h(8.0))
                .child(footer(
                    "9:15 AM",
                    t,
                    "footer-palette-prev",
                    FooterKind::Earlier,
                    s.transcript
                        .get(s.transcript.len().saturating_sub(2))
                        .map_or("", |turn| turn.assistant.as_str()),
                    Some(&s.copied_at),
                ))
                .child(el().h(16.0));
            if let Some(turn) = s.transcript.last() {
                let last = s.transcript.len() - 1;
                column = column.child(turn_el(turn, 4, s, t, &mut paint(last)));
            }
        }
        Slice::Top | Slice::Work | Slice::Live => {
            if s.slice == Slice::Top {
                column = column.child(el().h(24.0));
            }
            // Pal chat keeps the floating header clear
            // (v1 transcript top 124 for a Pal thread).
            if s.slice == Slice::Live && s.pals_ui.pal_for_thread(&s.open_thread).is_some() {
                column = column.child(el().h(124.0));
            }
            for (i, turn) in s.transcript.iter().enumerate() {
                if i > 0 {
                    column = column.child(el().h(14.0));
                }
                column = column.child(turn_el(turn, i, s, t, &mut paint(i)));
            }
        }
    }
    // Heartbeat check-in in-flow at the tail (44e1640
    // #2447): last row of the scroll column, before
    // the bottom space — never floating over messages
    // or stacked on the composer. Live only; seeded
    // slices keep their framed parity geometry.
    if s.slice == Slice::Live
        && let Some(card) = crate::heartbeat_card_el(s, t)
    {
        column = column.child(card);
    }
    column = column.child(el().h(24.0));
    // items_start: without it the row stretches the column
    // to the viewport height (cross-axis stretch), Rune
    // reads scroll overflow from the direct child's bottom
    // edge, so the range is 0 and the wheel goes nowhere
    // (Grope device report 2026-12-25: chat unscrollable).
    // Live threads stick to the bottom like v1; seeded
    // slices keep their framed offset for parity snaps.
    let spec = if s.slice == Slice::Live {
        ScrollSpec::stick_bottom()
    } else {
        ScrollSpec::default()
    };
    let mut scroll = row()
        .key("transcript-scroll")
        .grow(1.0)
        .min_h(0.0)
        .justify_center()
        .items_start()
        .child(column)
        .scroll(spec)
        .scroll_margin(FIND_BAR_CLEARANCE);
    if s.slice == Slice::Live {
        // Find's saved reader position / moved flag (v1
        // `useFindJump` + `noteScroll`); bookkeeping
        // only, live-only so scrolling never commits.
        // Seeded slices stay handler-free for parity.
        scroll = scroll.on_scroll_offset_state(
            |s: &mut State, pos: rune::ScrollPos, tx: &mut rune::Tx| {
                let thread = s.open_thread.clone();
                s.rest.note_transcript_scroll(&thread, pos);
                tx.live_only();
            },
        );
        // v1 `atTail`: any scroll up off the tail shows
        // the scroll-to-bottom button; the report flips
        // state only on the crossing, so free scrolling
        // itself never rebuilds the view.
        scroll = scroll.on_scroll_tail_gap_if(1.0, |s: &mut State, scrolled_up: bool| {
            let thread = s.open_thread.clone();
            let gap = if scrolled_up {
                crate::rest::TailGap::ScrolledUp
            } else {
                crate::rest::TailGap::AtTail
            };
            s.rest.note_transcript_tail_gap(&thread, gap)
        });
    }
    let mut outer = col()
        .key("transcript")
        .grow(1.0)
        .min_h(0.0)
        .child(scroll)
        .child(
            row()
                .key("thread-composer-row")
                .justify_center()
                .pb(18.0)
                .child({
                    let mut stack = col().w(column_w);
                    if let Some(strip) = checklist_strip(s, t) {
                        stack = stack.child(strip);
                    }
                    if let Some(desk) = crate::pal_desk(s, t) {
                        stack = stack.child(desk);
                    }
                    // Requests stack on the composer over the
                    // transcript (v1 ThreadPage/ThreadRequests);
                    // a hidden card folds to its bar here.
                    stack = stack.child(crate::settings::requests_view(s, t, column_w));
                    stack.child(crate::composer(s, t))
                }),
        )
        .child(prompt_rail(t));
    if s.slice == Slice::Live && s.rest.transcript_scrolled_up(&s.open_thread) {
        // v1 `ScrollToBottom`: 32px round elevated pill,
        // centred, floating above the composer (overlay
        // + 24 in v1; the composer row here is ~124 tall
        // in flow, so the pill's top sits 180 above the
        // column bottom). Press glides to the tail and
        // re-attaches stick-bottom follow.
        outer = outer.child(
            el().key("scroll-to-bottom")
                .role("button")
                .label("Scroll to bottom")
                .size(32.0, 32.0)
                .center()
                .radius(16.0)
                .fill(t.popover)
                .border(1.0, t.card_edge())
                .shadow(
                    2.0,
                    8.0,
                    Color::BLACK.alpha(if t.dark { 0.4 } else { 0.12 }),
                )
                .hover(t.wash(0.037))
                .on_press(|_: &mut State, tx: &mut rune::Tx| {
                    tx.scroll_to_bottom("transcript-scroll");
                })
                .child(icon(&ARROW_DOWN, 14.0).color(t.text))
                .absolute_frac(0.5, 1.0)
                .ml(-16.0)
                .mt(-180.0),
        );
    }
    outer
}

// ------------------------------------------------------------ live work
//
// v1 12f9ba8 transcript items, ported from the shared client
// (`packages/koko-client/src/toolActivity.ts` + `workRun.ts`,
// eb888ba) and the desktop turn rule (cf90a56). Only the
// naming/selection slice the live row needs: kinds, verbs,
// time/nice wrapper stripping, search glob/scope, and the
// queued read/search yield. Settled summary phrases stay the
// existing work fold's.

/// Whether turn `idx` paints working indicators (cf90a56,
/// 93f0ef2):
/// only the latest turn, even when an older segment's end
/// marker is missing after a newer turn took over. A long
/// live turn can start before the loaded page, so its user
/// message (and with it `running`) may be missing; the
/// thread's status still says it is live. A continuation
/// segment with no second end is a late report: readable,
/// but the idle agent is not working, so only thread
/// status makes it live.
/// Thread-level run state feeding `turn_is_live`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadRun {
    /// Thread status says a turn is running.
    Running,
    /// Thread is idle/settled.
    Settled,
}

#[must_use]
pub fn turn_is_live(turns: &[Turn], idx: usize, thread: ThreadRun) -> bool {
    let Some(turn) = turns.get(idx) else {
        return false;
    };
    !turn.failed
        && idx + 1 == turns.len()
        && !turn.end
        && (thread == ThreadRun::Running || (turn.running && !turn.continuation))
}

/// Tense an activity line reads in (v1 `complete`):
/// present in flight, past once settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tense {
    Live,
    Settled,
}

impl Tense {
    fn complete(self) -> bool {
        self == Self::Settled
    }
}

/// Whether a call settled in error, for label arms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Ok,
    Error,
}

impl Outcome {
    fn is_error(self) -> bool {
        self == Self::Error
    }
}

/// Which changed-paths arm a call gets (v1 `edit` flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChangedFor {
    Edit,
    Other,
}

/// What kind of work a tool call is, for live naming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivityKind {
    Command,
    Read,
    Search,
    List,
    Write,
    Edit,
    Delete,
    Move,
    Fetch,
    Delegate,
    Plan,
    Image,
    Other,
}

/// One activity line (v1 `ToolActivityLine`): tense-aware
/// verb + detail. `image` marks a read of an image file:
/// kind stays Read, the summary counts it apart.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Activity {
    kind: ActivityKind,
    verb: &'static str,
    detail: String,
    image: bool,
}

impl Activity {
    fn new(kind: ActivityKind, detail: String, tense: Tense) -> Self {
        Self {
            kind,
            verb: activity_verb(kind, tense),
            detail,
            image: false,
        }
    }

    fn text(&self) -> String {
        // An empty verb means the detail is the whole label
        // (agent-item/orchestration/preview rows, v1 `line`
        // with a full label and no detail split).
        if self.verb.is_empty() {
            self.detail.clone()
        } else if self.detail.is_empty() {
            self.verb.to_owned()
        } else {
            format!("{} {}", self.verb, self.detail)
        }
    }

    fn labelled(kind: ActivityKind, label: String) -> Self {
        Self {
            kind,
            verb: "",
            detail: label,
            image: false,
        }
    }
}

/// v1 `activityVerb`: past once settled, present in flight.
fn activity_verb(kind: ActivityKind, tense: Tense) -> &'static str {
    match (kind, tense.complete()) {
        (ActivityKind::Command, true) => "Ran",
        (ActivityKind::Command, false) => "Running",
        (ActivityKind::Read, true) => "Read",
        (ActivityKind::Read, false) => "Reading",
        (ActivityKind::Search, true) => "Searched",
        (ActivityKind::Search, false) => "Searching",
        (ActivityKind::List, true) => "Listed",
        (ActivityKind::List, false) => "Listing",
        (ActivityKind::Write, true) => "Wrote",
        (ActivityKind::Write, false) => "Writing",
        (ActivityKind::Edit, true) => "Edited",
        (ActivityKind::Edit, false) => "Editing",
        (ActivityKind::Delete, true) => "Deleted",
        (ActivityKind::Delete, false) => "Deleting",
        (ActivityKind::Move, true) => "Moved",
        (ActivityKind::Move, false) => "Moving",
        (ActivityKind::Fetch, true) => "Fetched",
        (ActivityKind::Fetch, false) => "Fetching",
        (ActivityKind::Delegate, true) => "Delegated",
        (ActivityKind::Delegate, false) => "Delegating",
        (ActivityKind::Plan, true) => "Updated the plan",
        (ActivityKind::Plan, false) => "Updating the plan",
        (ActivityKind::Image, true) => "Viewed",
        (ActivityKind::Image, false) => "Viewing",
        (ActivityKind::Other, true) => "Used",
        (ActivityKind::Other, false) => "Using",
    }
}

/// A raster image path (v1 `isImagePath`; svg opens as text).
fn is_image_path(path: &str) -> bool {
    let name = basename(path);
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && ["png", "jpg", "jpeg", "gif", "webp"]
            .iter()
            .any(|known| ext.eq_ignore_ascii_case(known))
}

/// A read row (v1 `readLine`): an image path says so.
fn read_activity(detail: String, tense: Tense, path: &str) -> Activity {
    let complete = tense.complete();
    if is_image_path(path) {
        Activity {
            kind: ActivityKind::Read,
            verb: if complete {
                "Read image"
            } else {
                "Reading image"
            },
            detail,
            image: true,
        }
    } else {
        Activity::new(ActivityKind::Read, detail, tense)
    }
}

fn title_case_words(value: &str) -> String {
    value
        .split([' ', '\t', ':', '_', '/', '-'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// v1 `humanizeToolName`: a provider namespace is context,
/// its transport spelling is not.
fn humanize_tool_name(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if lower == "web__run" {
        return "Web search".to_owned();
    }
    let namespaced: Vec<&str> = name.split("__").filter(|p| !p.is_empty()).collect();
    let slash: Vec<&str> = if lower.starts_with("mcp:") {
        name[4..].split('/').filter(|p| !p.is_empty()).collect()
    } else {
        Vec::new()
    };
    let parts = if namespaced.len() > 1 {
        namespaced
    } else {
        slash
    };
    if parts.len() > 1 {
        let tool = title_case_words(parts[parts.len() - 1]);
        if lower.contains("github") {
            return format!("GitHub · {tool}");
        }
        if lower.contains("browser") || lower.contains("playwright") {
            return format!("Browser · {tool}");
        }
        let server_raw = parts[parts.len() - 2];
        let server = title_case_words(if server_raw.starts_with("codex") {
            "apps"
        } else {
            server_raw
        });
        return format!("{server} · {tool}");
    }
    let titled = title_case_words(name);
    if titled.is_empty() {
        "Tool".to_owned()
    } else {
        titled
    }
}

/// ACP `locations: [{path, line}]` paths (v1 `locationPaths`).
fn location_paths(input: &serde_json::Value) -> Vec<String> {
    input
        .get("locations")
        .and_then(serde_json::Value::as_array)
        .map(|locations| {
            locations
                .iter()
                .filter_map(|loc| loc.get("path").and_then(serde_json::Value::as_str))
                .filter(|path| !path.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Paths a `changes: [{path}]` input names (v1
/// `changedFilePaths`).
fn changed_file_paths(input: &serde_json::Value) -> Vec<String> {
    input
        .get("changes")
        .and_then(serde_json::Value::as_array)
        .map(|changes| {
            changes
                .iter()
                .filter_map(|change| {
                    ["path", "file_path", "filePath"]
                        .iter()
                        .find_map(|key| change.get(key).and_then(serde_json::Value::as_str))
                })
                .filter(|path| !path.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Full multi-line text under a key (v1 `inputText`): a
/// string as-is (trimmed), or a string list joined by
/// newlines. Unlike `input_string`, no first-line cut —
/// patch headers live past line one.
fn input_text(input: &serde_json::Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| match input.get(key) {
        Some(serde_json::Value::String(text)) if !text.trim().is_empty() => {
            Some(text.trim().to_owned())
        }
        Some(serde_json::Value::Array(parts)) => {
            let lines: Vec<&str> = parts
                .iter()
                .map(serde_json::Value::as_str)
                .collect::<Option<Vec<_>>>()?;
            let joined = lines.join("\n");
            (!joined.trim().is_empty()).then(|| joined.trim().to_owned())
        }
        _ => None,
    })
}

/// Paths a patch text names (v1 `patchPaths`): OMP
/// hashline headers (`[path#ab12]`, optionally after
/// `*** Begin Patch`) name the file even when an edit
/// failed before producing a result; so do the
/// `*** Add/Update/Delete/Edit File:` headers. Any other
/// text names nothing.
fn patch_paths(input: &serde_json::Value) -> Vec<String> {
    let Some(text) = input_text(input, &["input", "patch", "patchText", "patch_text"]) else {
        return Vec::new();
    };
    let hashline = text.starts_with('[')
        || (text.starts_with("*** Begin Patch")
            && text["*** Begin Patch".len()..]
                .trim_start_matches([' ', '\t', '\r', '\n'])
                .starts_with('['));
    if !hashline && !text.starts_with("*** ") {
        return Vec::new();
    }
    let mut paths: Vec<String> = Vec::new();
    for line in text.lines() {
        let raw = if hashline {
            line.strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .map(str::trim)
        } else {
            ["Add", "Update", "Delete", "Edit"].iter().find_map(|verb| {
                line.strip_prefix(&format!("*** {verb} File:"))
                    .map(str::trim)
            })
        };
        let Some(raw) = raw.filter(|path| !path.is_empty()) else {
            continue;
        };
        // Hashline tags carry a 4-hex content hash; either
        // spelling may be quoted.
        let untagged = if hashline {
            match raw.rsplit_once('#') {
                Some((path, tag))
                    if tag.len() == 4 && tag.chars().all(|c| c.is_ascii_hexdigit()) =>
                {
                    path
                }
                _ => raw,
            }
        } else {
            raw
        };
        let path = untagged
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .or_else(|| {
                untagged
                    .strip_prefix('\'')
                    .and_then(|rest| rest.strip_suffix('\''))
            })
            .unwrap_or(untagged);
        if !path.is_empty() && !paths.iter().any(|seen| seen == path) {
            paths.push(path.to_owned());
        }
    }
    paths
}

/// Changed paths (v1 `changedPaths`): `changes[]` first,
/// else ACP locations; an edit naming neither a location
/// nor a direct path falls back to its patch headers.
fn changed_paths(input: &serde_json::Value, arm: ChangedFor) -> Vec<String> {
    let paths = changed_file_paths(input);
    if !paths.is_empty() {
        return paths;
    }
    let locations = location_paths(input);
    if !locations.is_empty()
        || arm == ChangedFor::Other
        || input_string(input, &["file_path", "filePath", "path"]).is_some()
    {
        return locations;
    }
    patch_paths(input)
}

/// Web-search query (v1 `inputQuery`): direct keys, then
/// `search_query`/`image_query` entry lists.
fn input_query(input: &serde_json::Value) -> Option<String> {
    if let Some(query) = input_string(input, &["query", "q", "pattern"]) {
        return Some(query);
    }
    for key in ["search_query", "image_query"] {
        if let Some(entries) = input.get(key).and_then(serde_json::Value::as_array) {
            for entry in entries {
                if let Some(query) = input_string(entry, &["q", "query"]) {
                    return Some(query);
                }
            }
        }
    }
    None
}

/// A harness title that already names the work (v1
/// `titleLine`): "Reading src/a.ts", "Ran bun test", …
fn title_activity(title: Option<&str>, tense: Tense) -> Option<Activity> {
    let title = title?;
    let (word, rest) = match title.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (title, ""),
    };
    let word = word.to_ascii_lowercase();
    let kind = if word.starts_with("read") {
        ActivityKind::Read
    } else if word.starts_with("search") {
        ActivityKind::Search
    } else if word.starts_with("list") {
        ActivityKind::List
    } else if word == "running" || word == "ran" {
        ActivityKind::Command
    } else if word.starts_with("edit") {
        ActivityKind::Edit
    } else if word == "writing" || word == "wrote" {
        ActivityKind::Write
    } else if word.starts_with("fetch") {
        ActivityKind::Fetch
    } else if word.starts_with("delegat") {
        ActivityKind::Delegate
    } else if word == "viewing" || word == "viewed" {
        ActivityKind::Image
    } else {
        return None;
    };
    if kind == ActivityKind::Read {
        // A title may already say "image": keep the path.
        if let Some(path) = rest.strip_prefix("image ").map(str::trim)
            && is_image_path(path)
        {
            return Some(read_activity(path.to_owned(), tense, path));
        }
        return Some(read_activity(rest.to_owned(), tense, rest));
    }
    if kind == ActivityKind::Image && is_image_path(rest) {
        return Some(read_activity(rest.to_owned(), tense, rest));
    }
    Some(Activity::new(kind, rest.to_owned(), tense))
}

fn normalized(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Tool name leaf: `mcp__fs__read_file` / `fs.read` -> normalized leaf.
fn tool_leaf(name: &str) -> String {
    let leaf = name
        .rsplit(['_', '.', ':', '/'])
        .find(|part| !part.is_empty())
        .unwrap_or(name);
    // `read_file` splits to `file`; keep the joined form when
    // the separator is a single underscore inside the name.
    if name.contains("__") || name.contains(['.', ':', '/']) {
        normalized(leaf)
    } else {
        normalized(name)
    }
}

fn compact_text(value: &str) -> String {
    let one_line = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if one_line.chars().count() > 120 {
        let cut: String = one_line.chars().take(119).collect();
        format!("{}…", cut.trim_end())
    } else {
        one_line
    }
}

fn compact_path(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    if value == "." {
        return "current directory".to_owned();
    }
    if value == ".." {
        return "parent directory".to_owned();
    }
    let clean = value
        .strip_prefix("file://")
        .unwrap_or(value)
        .trim_end_matches(['\\', '/']);
    let parts: Vec<&str> = clean.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    match parts.len() {
        0 => clean.to_owned(),
        1 | 2 => parts.join("/"),
        _ => format!("…/{}", parts[parts.len() - 2..].join("/")),
    }
}

fn basename(path: &str) -> &str {
    let clean = path.trim_end_matches(['\\', '/']);
    clean.rsplit(['\\', '/']).next().unwrap_or(clean)
}

/// A file's row name; every skill's file is `SKILL.md`, which
/// names nothing, so it keeps its folder (workRun fileLabel).
fn file_label(path: &str) -> String {
    let name = basename(path);
    if !name.eq_ignore_ascii_case("skill.md") {
        return name.to_owned();
    }
    let parent = path
        .trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .nth(1)
        .unwrap_or("");
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

fn input_string(input: &serde_json::Value, keys: &[&str]) -> Option<String> {
    // v1 inputRecords also unwraps nested record carriers;
    // the daemon projection carries the input object itself.
    let record = match input {
        serde_json::Value::Object(_) => Some(input),
        serde_json::Value::String(text) => {
            // Parsed by caller into a Value when possible.
            let _ = text;
            None
        }
        _ => None,
    }?;
    keys.iter().find_map(|key| {
        record
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    })
}

fn parse_input(input: &str) -> serde_json::Value {
    serde_json::from_str(input).unwrap_or(serde_json::Value::Null)
}

// --- shell spans (quote-aware tokens with offsets) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpanKind {
    Bare,
    Single,
    Double,
    Ansi,
}

#[derive(Debug, Clone)]
struct SpanPart {
    kind: SpanKind,
    raw: String,
}

#[derive(Debug, Clone)]
struct ShellSpan {
    start: usize,
    end: usize,
    parts: Vec<SpanPart>,
    value: String,
}

fn unquote_part(part: &SpanPart) -> String {
    match part.kind {
        SpanKind::Single => part.raw.clone(),
        SpanKind::Double => {
            let mut out = String::new();
            let mut chars = part.raw.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    match chars.next() {
                        Some(next @ ('$' | '"' | '\\' | '`')) => out.push(next),
                        Some('\n') => {}
                        Some(next) => {
                            out.push('\\');
                            out.push(next);
                        }
                        None => out.push('\\'),
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
        SpanKind::Ansi => part
            .raw
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\'", "'")
            .replace("\\\\", "\\"),
        SpanKind::Bare => {
            let mut out = String::new();
            let mut chars = part.raw.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        out.push(next);
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
    }
}

/// Quote-aware tokens with byte offsets; `None` when a quote
/// never closes (v1 shellSpans).
fn shell_spans(value: &str) -> Option<Vec<ShellSpan>> {
    let bytes = value.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let mut parts = Vec::new();
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            if bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'\'') {
                let close = scan_quoted(value, i + 2, b'\'')?;
                parts.push(SpanPart {
                    kind: SpanKind::Ansi,
                    raw: value[i + 2..close].to_owned(),
                });
                i = close + 1;
            } else if bytes[i] == b'\'' {
                let close = value[i + 1..].find('\'').map(|at| i + 1 + at)?;
                parts.push(SpanPart {
                    kind: SpanKind::Single,
                    raw: value[i + 1..close].to_owned(),
                });
                i = close + 1;
            } else if bytes[i] == b'"' {
                let close = scan_quoted(value, i + 1, b'"')?;
                parts.push(SpanPart {
                    kind: SpanKind::Double,
                    raw: value[i + 1..close].to_owned(),
                });
                i = close + 1;
            } else {
                let bare_start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    if bytes[i] == b'\\' {
                        i = (i + 2).min(bytes.len());
                        continue;
                    }
                    if bytes[i] == b'\''
                        || bytes[i] == b'"'
                        || (bytes[i] == b'$' && bytes.get(i + 1) == Some(&b'\''))
                    {
                        break;
                    }
                    i += 1;
                }
                parts.push(SpanPart {
                    kind: SpanKind::Bare,
                    raw: value[bare_start..i].to_owned(),
                });
            }
        }
        let text = parts.iter().map(unquote_part).collect();
        spans.push(ShellSpan {
            start,
            end: i.min(bytes.len()),
            parts,
            value: text,
        });
    }
    Some(spans)
}

fn scan_quoted(value: &str, from: usize, quote: u8) -> Option<usize> {
    let bytes = value.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == quote {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn shell_tokens(value: &str) -> Vec<String> {
    shell_spans(value).map_or_else(
        || value.split_whitespace().map(str::to_owned).collect(),
        |spans| spans.into_iter().map(|span| span.value).collect(),
    )
}

fn executable(value: &str) -> String {
    basename(value).to_ascii_lowercase()
}

/// Short-option cluster of a `-abc` token, or `None`.
fn span_cluster(span: &ShellSpan) -> Option<String> {
    let first = span.parts.first()?;
    if first.kind != SpanKind::Bare || first.raw.starts_with("--") || !first.raw.starts_with('-') {
        return None;
    }
    Some(first.raw[1..].to_owned())
}

/// What follows `bare_chars_used` chars of a token's bare head, unquoted.
fn attached_after(span: &ShellSpan, bare_chars_used: usize) -> String {
    let Some(first) = span.parts.first() else {
        return String::new();
    };
    let rest = if first.raw.len() > bare_chars_used {
        unquote_part(&SpanPart {
            kind: SpanKind::Bare,
            raw: first.raw[bare_chars_used..].to_owned(),
        })
    } else {
        String::new()
    };
    rest + &span.parts[1..].iter().map(unquote_part).collect::<String>()
}

fn is_redirect_operator(raw: &str) -> bool {
    let rest = raw.trim_start_matches(|c: char| c.is_ascii_digit());
    matches!(rest, ">" | ">>" | "<" | "<<" | "<<-" | "&>" | "&>>")
}

fn is_redirect_attached(raw: &str) -> bool {
    let rest = raw.trim_start_matches(|c: char| c.is_ascii_digit());
    [">>", ">", "<<-", "<<", "<", "&>>", "&>", ">&", "<&"]
        .iter()
        .any(|op| rest.starts_with(op))
}

fn is_env_assignment(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    for c in chars {
        if c == '=' {
            return true;
        }
        if !c.is_ascii_alphanumeric() && c != '_' {
            return false;
        }
    }
    false
}

fn is_signed_int(value: &str) -> bool {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Offset where the program after a `time`/`nice` prefix
/// starts, or `None` to keep today's label. Conservative:
/// only the option shapes below are recognized, anything
/// else bails whole (eb888ba wrapperProgramOffset).
fn wrapper_program_offset(segment: &str) -> Option<usize> {
    let spans = shell_spans(segment)?;
    if spans.is_empty() {
        return None;
    }
    let mut i = 0;
    let mut saw_wrapper = false;
    while i < spans.len() {
        let tool = executable(&spans[i].value);
        if tool != "time" && tool != "nice" {
            break;
        }
        saw_wrapper = true;
        let mut j = i + 1;
        let mut options_ended = false;
        let mut program: Option<usize> = None;
        while j < spans.len() {
            let span = &spans[j];
            let raw = &segment[span.start..span.end];
            let value = &span.value;
            if !options_ended && is_redirect_operator(raw) {
                j += 2;
                continue;
            }
            if !options_ended && is_redirect_attached(raw) && raw.len() > 1 {
                j += 1;
                continue;
            }
            if options_ended {
                program = Some(j);
                break;
            }
            if is_env_assignment(value) {
                return None;
            }
            let quoted = raw.starts_with('\'') || raw.starts_with('"') || raw.starts_with("$'");
            if quoted {
                if value.starts_with(['-', '+']) {
                    return None;
                }
                program = Some(j);
                break;
            }
            if raw == "--" {
                options_ended = true;
                j += 1;
                continue;
            }
            if tool == "nice" && is_signed_int(raw) && raw.starts_with(['+', '-']) {
                j += 1;
                continue;
            }
            if let Some(long) = raw.strip_prefix("--") {
                let (name, attached) = match long.split_once('=') {
                    Some((name, attached)) => (name, Some(attached)),
                    None => (long, None),
                };
                let boolean_longs: &[&str] = if tool == "time" {
                    &["portability", "verbose", "append"]
                } else {
                    &[]
                };
                let value_longs: &[&str] = if tool == "time" {
                    &["format", "output"]
                } else {
                    &["adjustment"]
                };
                if boolean_longs.contains(&name) && attached.is_none() {
                    j += 1;
                    continue;
                }
                if value_longs.contains(&name) {
                    let val = attached
                        .map(str::to_owned)
                        .or_else(|| spans.get(j + 1).map(|next| next.value.clone()))?;
                    if val.is_empty() {
                        return None;
                    }
                    if tool == "nice" && !is_signed_int(&val) {
                        return None;
                    }
                    j += if attached.is_none() { 2 } else { 1 };
                    continue;
                }
                return None;
            }
            if let Some(cluster) = span_cluster(span).filter(|cluster| !cluster.is_empty()) {
                if tool == "nice" {
                    if !cluster.starts_with('n') {
                        return None;
                    }
                    let attached = attached_after(span, 2);
                    let val = if attached.is_empty() {
                        spans.get(j + 1).map(|next| next.value.clone())?
                    } else {
                        attached.clone()
                    };
                    if !is_signed_int(&val) {
                        return None;
                    }
                    j += if attached.is_empty() { 2 } else { 1 };
                    continue;
                }
                let mut consumed_next = false;
                let mut ok = true;
                for (k, letter) in cluster.char_indices() {
                    if "pval".contains(letter) {
                        continue;
                    }
                    if letter == 'f' || letter == 'o' {
                        let attached = attached_after(span, k + 2);
                        let val = if attached.is_empty() {
                            spans.get(j + 1).map(|next| next.value.clone())
                        } else {
                            Some(attached.clone())
                        };
                        match val {
                            Some(val) if !val.is_empty() => {
                                consumed_next = attached.is_empty();
                            }
                            _ => ok = false,
                        }
                        break;
                    }
                    ok = false;
                    break;
                }
                if !ok {
                    return None;
                }
                j += if consumed_next { 2 } else { 1 };
                continue;
            }
            if raw.starts_with(['-', '+']) {
                return None;
            }
            program = Some(j);
            break;
        }
        let program = program.filter(|at| *at < spans.len())?;
        i = program;
    }
    saw_wrapper.then(|| spans[i].start)
}

/// A segment with its `time`/`nice` prefix removed, or itself.
fn strip_wrapper(segment: &str) -> String {
    let trimmed = segment.trim_start();
    wrapper_program_offset(trimmed)
        .map_or_else(|| segment.to_owned(), |offset| trimmed[offset..].to_owned())
}

/// Tokens naming the work: wrappers interleaved so either
/// order works (`time sudo x`, `sudo time x`).
fn meaningful_command_tokens(segment: &str) -> Vec<String> {
    let mut rest = segment.trim().to_owned();
    for _ in 0..8 {
        if let Some(offset) = wrapper_program_offset(&rest) {
            rest = rest[offset..].to_owned();
            continue;
        }
        let Some(spans) = shell_spans(&rest) else {
            break;
        };
        let tokens: Vec<String> = spans.iter().map(|span| span.value.clone()).collect();
        let tool = executable(tokens.first().map_or("", String::as_str));
        let drop = |rest: &str, spans: &[ShellSpan], count: usize| -> Option<String> {
            if count >= spans.len() {
                Some(String::new())
            } else {
                Some(rest[spans[count].start..].to_owned())
            }
        };
        let next = if tool == "rtk" || tool == "sudo" {
            drop(&rest, &spans, 1)
        } else if tool == "command" {
            // A `-v`/`-V` lookup names itself.
            let lookup = tokens.get(1).is_some_and(|arg| {
                arg.starts_with('-')
                    && arg.len() > 1
                    && arg[1..].chars().all(|c| "pvV".contains(c))
                    && arg.contains(['v', 'V'])
            });
            if lookup {
                break;
            }
            drop(&rest, &spans, 1)
        } else if tool == "timeout" {
            let duration = tokens.get(1).is_some_and(|arg| {
                let digits = arg.trim_end_matches(['s', 'm', 'h', 'd']);
                !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
            });
            drop(&rest, &spans, if duration { 2 } else { 1 })
        } else if tool == "env" {
            let mut count = 1;
            while tokens
                .get(count)
                .is_some_and(|arg| arg.starts_with('-') || is_env_assignment(arg))
            {
                count += 1;
            }
            drop(&rest, &spans, count)
        } else {
            break;
        };
        match next {
            Some(next) if !next.is_empty() => rest = next,
            _ => break,
        }
    }
    shell_tokens(&rest)
}

fn positional_args(args: &[String]) -> Vec<String> {
    let mut positional = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if is_redirect_operator(arg) {
            i += 2;
            continue;
        }
        if is_redirect_attached(arg) && arg.len() > 1 {
            i += 1;
            continue;
        }
        if !arg.is_empty() && !arg.starts_with('-') {
            positional.push(arg.clone());
        }
        i += 1;
    }
    positional
}

/// First `-g`/`--glob` pattern in search args, with glob
/// flags removed so their values are not operands.
fn search_glob(args: &[String]) -> (Option<String>, Vec<String>) {
    let mut rest = Vec::new();
    let mut glob = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let value = if arg == "-g" || arg == "--glob" {
            i += 1;
            args.get(i).cloned()
        } else if let Some(value) = arg.strip_prefix("--glob=") {
            Some(value.to_owned())
        } else if arg.starts_with("-g") && arg.len() > 2 {
            Some(arg[2..].to_owned())
        } else {
            rest.push(arg.clone());
            i += 1;
            continue;
        };
        if glob.is_none()
            && let Some(value) = value
        {
            let clean = value
                .strip_prefix('\'')
                .and_then(|v| v.strip_suffix('\''))
                .or_else(|| value.strip_prefix('"').and_then(|v| v.strip_suffix('"')))
                .unwrap_or(&value);
            if !clean.is_empty() && !clean.starts_with('!') {
                glob = Some(clean.to_owned());
            }
        }
        i += 1;
    }
    (glob, rest)
}

/// Shell segments split on `;`, `|`, `&&`, `||`, newline,
/// outside quotes (heredoc bodies stay with their command).
fn shell_segments(value: &str) -> Vec<String> {
    let bytes = value.as_bytes();
    let mut segments = Vec::new();
    let mut start = 0;
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < bytes.len() {
        match quote {
            Some(b'\'') => {
                if bytes[i] == b'\'' {
                    quote = None;
                }
            }
            Some(q) => {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == q {
                    quote = None;
                }
            }
            None => {
                if bytes[i] == b'\\' {
                    i += 1;
                } else if bytes[i] == b'\'' || bytes[i] == b'"' {
                    quote = Some(bytes[i]);
                } else if bytes[i] == b';' || bytes[i] == b'\n' || bytes[i] == b'|' {
                    let segment = value[start..i].trim();
                    if !segment.is_empty() {
                        segments.push(segment.to_owned());
                    }
                    if bytes[i] == b'|' && bytes.get(i + 1) == Some(&b'|') {
                        i += 1;
                    }
                    start = i + 1;
                } else if bytes[i] == b'&' && bytes.get(i + 1) == Some(&b'&') {
                    let segment = value[start..i].trim();
                    if !segment.is_empty() {
                        segments.push(segment.to_owned());
                    }
                    i += 1;
                    start = i + 1;
                }
            }
        }
        i += 1;
    }
    let segment = value[start..].trim();
    if !segment.is_empty() {
        segments.push(segment.to_owned());
    }
    segments
}

fn search_detail(query: Option<&str>, path: &str) -> String {
    match (query, path.is_empty()) {
        (Some(query), false) => format!("for {query} in {path}"),
        (Some(query), true) => format!("for {query}"),
        (None, false) => format!("in {path}"),
        (None, true) => String::new(),
    }
}

/// One standalone command, leading dir-change hops stripped
/// (v1 `singleShellCommand`, fa16153 #2326): composition,
/// redirection, substitution or an open quote means the
/// output cannot be tied to one command, so `None`.
/// Lookup guards (`command -v x && x …`) are not stripped
/// here yet; those stay plain commands.
fn single_shell_command(command: &str) -> Option<String> {
    const DIR_CHANGE: [&str; 6] = [
        "cd",
        "chdir",
        "pushd",
        "set-location",
        "push-location",
        "sl",
    ];
    let mut rest = command.trim().to_owned();
    for _ in 0..4 {
        let segments = shell_segments(&rest);
        if segments.len() < 2 {
            break;
        }
        let head_tool = executable(
            meaningful_command_tokens(&segments[0])
                .first()
                .map_or("", String::as_str),
        );
        let head_tool = head_tool.strip_suffix(".exe").unwrap_or(&head_tool);
        if !DIR_CHANGE.contains(&head_tool) {
            break;
        }
        // Re-join the tail; the composition scan below still
        // refuses a second real command hiding in it.
        rest = segments[1..].join(" && ");
    }
    if rest.is_empty() || has_shell_composition(&rest) {
        return None;
    }
    Some(rest)
}

/// Quote-aware composition scan (v1 `hasShellComposition`).
fn has_shell_composition(command: &str) -> bool {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Quote {
        None,
        Single,
        Double,
        Ansi,
    }
    let bytes = command.as_bytes();
    let mut quote = Quote::None;
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i];
        match quote {
            Quote::Single => {
                if ch == b'\'' {
                    quote = Quote::None;
                }
            }
            Quote::Double => {
                if ch == b'\\' {
                    i += 1;
                } else if ch == b'`' || (ch == b'$' && bytes.get(i + 1) == Some(&b'(')) {
                    return true;
                } else if ch == b'"' {
                    quote = Quote::None;
                }
            }
            Quote::Ansi => {
                if ch == b'\\' {
                    i += 1;
                } else if ch == b'\'' {
                    quote = Quote::None;
                }
            }
            Quote::None => {
                if ch == b'\\' {
                    i += 1;
                } else if ch == b'$' && bytes.get(i + 1) == Some(&b'\'') {
                    quote = Quote::Ansi;
                    i += 1;
                } else if ch == b'\'' {
                    quote = Quote::Single;
                } else if ch == b'"' {
                    quote = Quote::Double;
                } else if matches!(ch, b';' | b'&' | b'|' | b'\n' | b'\r' | b'<' | b'>' | b'`')
                    || (ch == b'$' && bytes.get(i + 1) == Some(&b'('))
                {
                    return true;
                }
            }
        }
        i += 1;
    }
    quote != Quote::None
}

/// Git subcommand + args after global options (v1
/// `gitSubcommandArgs`): an unknown global option is not a
/// recognized git invocation at all.
fn git_subcommand_args(tokens: &[String]) -> Option<(String, Vec<String>)> {
    const VALUE_LONGS: [&str; 6] = [
        "--git-dir",
        "--work-tree",
        "--namespace",
        "--config-env",
        "--super-prefix",
        "--exec-path",
    ];
    const BOOL_LONGS: [&str; 10] = [
        "--paginate",
        "--no-pager",
        "--bare",
        "--no-replace-objects",
        "--literal-pathspecs",
        "--glob-pathspecs",
        "--noglob-pathspecs",
        "--icase-pathspecs",
        "--no-optional-locks",
        "--no-lazy-fetch",
    ];
    let head = executable(tokens.first().map_or("", String::as_str));
    if head.strip_suffix(".exe").unwrap_or(&head) != "git" {
        return None;
    }
    let mut i = 1;
    while i < tokens.len() {
        let arg = &tokens[i];
        if arg == "-C" || arg == "-c" {
            i += 2;
            if i > tokens.len() {
                return None;
            }
            continue;
        }
        if (arg.starts_with("-C") || arg.starts_with("-c")) && arg.len() > 2 {
            i += 1;
            continue;
        }
        if arg == "-p" || arg == "-P" {
            i += 1;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, has_value) = match long.split_once('=') {
                Some((name, _)) => (format!("--{name}"), true),
                None => (arg.clone(), false),
            };
            if VALUE_LONGS.contains(&name.as_str()) {
                i += if has_value { 1 } else { 2 };
                if i > tokens.len() {
                    return None;
                }
                continue;
            }
            if BOOL_LONGS.contains(&name.as_str()) && !has_value {
                i += 1;
                continue;
            }
            return None;
        }
        if arg.starts_with('-') {
            return None;
        }
        return Some((arg.clone(), tokens[i + 1..].to_vec()));
    }
    None
}

/// The recognized standalone git invocation in a command
/// (v1 `singleShellCommand` + `gitSubcommandArgs` over the
/// meaningful tokens, wrappers stripped).
fn git_command(command: &str) -> Option<(String, Vec<String>)> {
    let single = single_shell_command(command)?;
    git_subcommand_args(&meaningful_command_tokens(&single))
}

/// File inside a single `git show <rev>:<path>` / index
/// stage read (v1 `gitShowBlobPath`), else `None`.
fn git_show_blob_path(args: &[String]) -> Option<String> {
    if args.len() != 1 {
        return None;
    }
    let spec = &args[0];
    if spec.is_empty() || spec.starts_with('-') {
        return None;
    }
    let lower = spec.to_ascii_lowercase();
    if lower.contains("://")
        || (spec.len() > 2
            && spec.as_bytes()[0].is_ascii_alphabetic()
            && spec.as_bytes()[1] == b':'
            && matches!(spec.as_bytes()[2], b'\\' | b'/'))
    {
        return None;
    }
    let clean = |path: &str| -> Option<String> {
        if path.is_empty() || path.starts_with('/') || path.ends_with('/') {
            return None;
        }
        Some(path.strip_prefix("./").unwrap_or(path).to_owned())
    };
    if let Some(rest) = spec.strip_prefix(':') {
        // `:<path>` or `:[0-3]:<path>`.
        let path = match rest.split_once(':') {
            Some((stage, path))
                if stage.len() == 1 && matches!(stage.as_bytes()[0], b'0'..=b'3') =>
            {
                path
            }
            _ => rest,
        };
        return clean(path);
    }
    let (revision, path) = spec.split_once(':')?;
    if revision.is_empty()
        || revision.contains("..")
        || !revision.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(b, b'.' | b'_' | b'/' | b'@' | b'~' | b'^' | b'+' | b'-')
        })
    {
        return None;
    }
    clean(path)
}

/// Query + scope of a `git grep` (v1 `gitGrepTarget`):
/// `-e`/`--regexp` wins, value flags never become the
/// query, the last pathspec is the scope.
fn git_grep_target(args: &[String]) -> (Option<String>, Option<String>) {
    const VALUE_FLAGS: [&str; 13] = [
        "-e",
        "--regexp",
        "-f",
        "-A",
        "-B",
        "-C",
        "-m",
        "--max-count",
        "--max-depth",
        "--threads",
        "-O",
        "--open-files-in-pager",
        "--parent-basename",
    ];
    let mut query: Option<String> = None;
    let mut before_sep: Vec<String> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "--" {
            paths.extend(args[i + 1..].iter().cloned());
            break;
        }
        if arg == "-e" || arg == "--regexp" {
            if query.is_none() {
                query.clone_from(&args.get(i + 1).cloned());
            }
            i += 2;
            continue;
        }
        if let Some(value) = arg.strip_prefix("-e").filter(|v| !v.is_empty()) {
            if query.is_none() {
                query = Some(value.to_owned());
            }
            i += 1;
            continue;
        }
        if let Some(value) = arg.strip_prefix("--regexp=") {
            if query.is_none() {
                query = Some(value.to_owned());
            }
            i += 1;
            continue;
        }
        if VALUE_FLAGS.contains(&arg.as_str()) {
            i += 2;
            continue;
        }
        if arg.starts_with('-') {
            i += 1;
            continue;
        }
        if query.is_none() {
            query = Some(arg.clone());
        } else {
            before_sep.push(arg.clone());
        }
        i += 1;
    }
    let scope = paths.last().cloned().or_else(|| before_sep.last().cloned());
    (query, scope)
}

/// Whether a `git ls-files`/`ls-tree` lists plain paths,
/// and the path it names (v1 `gitListTarget`): stage/tree
/// forms stay terminal output, so `None` = rejected.
fn git_list_target(subcommand: &str, args: &[String]) -> Option<Option<String>> {
    let dash_dash = args.iter().position(|arg| arg == "--");
    let (before, after): (&[String], &[String]) = match dash_dash {
        Some(at) => (&args[..at], &args[at + 1..]),
        None => (args, &[]),
    };
    if subcommand == "ls-files" {
        const REJECTED: [&str; 7] = ["-s", "--stage", "-t", "-v", "--debug", "--eol", "-z"];
        for arg in before {
            if REJECTED.contains(&arg.as_str()) || arg == "--format" || arg.starts_with("--format=")
            {
                return None;
            }
            if arg.starts_with('-')
                && !arg.starts_with("--")
                && arg[1..]
                    .bytes()
                    .any(|b| matches!(b, b's' | b't' | b'v' | b'z'))
            {
                return None;
            }
        }
        let path = after
            .first()
            .or_else(|| before.iter().find(|arg| !arg.starts_with('-')))
            .cloned();
        return Some(path);
    }
    let mut name_only = false;
    let mut positional: Vec<&String> = Vec::new();
    for arg in before {
        if arg == "--name-only" {
            name_only = true;
            continue;
        }
        if arg == "-z" || arg == "--format" || arg.starts_with("--format=") {
            return None;
        }
        if arg.starts_with('-') && !arg.starts_with("--") && arg[1..].contains('z') {
            return None;
        }
        if arg.starts_with('-') {
            continue;
        }
        positional.push(arg);
    }
    if !name_only {
        return None;
    }
    let treeish_path = positional
        .first()
        .and_then(|treeish| treeish.split_once(':').map(|(_, path)| path.to_owned()));
    let path = after
        .first()
        .cloned()
        .or_else(|| positional.get(1).map(|path| (*path).clone()))
        .or(treeish_path)
        .filter(|path| !path.is_empty());
    Some(path)
}

/// Live line for a shell command (v1 commandLine, present tense).
fn command_activity(raw_command: &str, tense: Tense) -> Activity {
    let complete = tense.complete();
    let segments = shell_segments(raw_command);
    let segment = segments
        .iter()
        .find(|candidate| {
            let tool = executable(
                meaningful_command_tokens(candidate)
                    .first()
                    .map_or("", String::as_str),
            );
            tool != "cd" && tool != "pushd"
        })
        .cloned()
        .unwrap_or_else(|| raw_command.to_owned());
    let tokens = meaningful_command_tokens(&segment);
    let tool = executable(tokens.first().map_or("", String::as_str));
    let args: Vec<String> = tokens.iter().skip(1).cloned().collect();
    let positional = positional_args(&args);
    if ["cat", "nl", "head", "tail", "sed", "less", "more"].contains(&tool.as_str()) {
        let detail = positional
            .last()
            .map(|path| compact_path(path))
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| "a file".to_owned());
        let path = positional.last().map_or("", String::as_str);
        return read_activity(detail, tense, path);
    }
    if ["rg", "grep", "ag", "ack"].contains(&tool.as_str()) {
        let (glob, rest) = search_glob(&args);
        let operands = positional_args(&rest);
        let query = operands.first().map(String::as_str);
        let path = if operands.len() > 1 {
            compact_path(operands.last().map_or("", String::as_str))
        } else {
            glob.unwrap_or_default()
        };
        return Activity::new(ActivityKind::Search, search_detail(query, &path), tense);
    }
    if tool == "find" || tool == "fd" {
        let name_at = args
            .iter()
            .position(|arg| arg == "-name" || arg == "-iname");
        let query = name_at
            .and_then(|at| args.get(at + 1))
            .map(String::as_str)
            .or_else(|| {
                if tool == "fd" {
                    positional.first().map(String::as_str)
                } else {
                    None
                }
            });
        let path = compact_path(if tool == "find" {
            positional.first().map_or("", String::as_str)
        } else {
            positional.get(1).map_or("", String::as_str)
        });
        return Activity::new(ActivityKind::Search, search_detail(query, &path), tense);
    }
    if tool == "ls" {
        let detail = positional
            .last()
            .map(|path| compact_path(path))
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| "current directory".to_owned());
        return Activity::new(ActivityKind::List, detail, tense);
    }
    // Git inspection routes to its native kind only as one
    // standalone command (v1 fa16153 #2326): chained,
    // redirected or mutating git stays a plain command row.
    if tool.strip_suffix(".exe").unwrap_or(&tool) == "git" {
        let meaningful = segments
            .iter()
            .filter(|candidate| {
                let head = executable(
                    meaningful_command_tokens(candidate)
                        .first()
                        .map_or("", String::as_str),
                );
                let head = head.strip_suffix(".exe").unwrap_or(&head);
                ![
                    "cd",
                    "chdir",
                    "pushd",
                    "set-location",
                    "push-location",
                    "sl",
                ]
                .contains(&head)
            })
            .count();
        if meaningful == 1
            && let Some((subcommand, git_args)) = git_command(raw_command)
        {
            let read = |verb: &'static str, detail: &str| Activity {
                kind: ActivityKind::Read,
                verb,
                detail: detail.to_owned(),
                image: false,
            };
            match subcommand.as_str() {
                "status" => {
                    return read(
                        if complete { "Checked" } else { "Checking" },
                        "repository status",
                    );
                }
                "diff" => {
                    return read(if complete { "Reviewed" } else { "Reviewing" }, "changes");
                }
                "log" => return Activity::new(ActivityKind::Read, "Git history".to_owned(), tense),
                "show" => {
                    if let Some(blob) = git_show_blob_path(&git_args) {
                        return read_activity(compact_path(&blob), tense, &blob);
                    }
                    return Activity::new(ActivityKind::Read, "Git history".to_owned(), tense);
                }
                "grep" => {
                    let (query, scope) = git_grep_target(&git_args);
                    let path = scope.as_deref().map_or(String::new(), compact_path);
                    return Activity::new(
                        ActivityKind::Search,
                        search_detail(query.as_deref(), &path),
                        tense,
                    );
                }
                "ls-files" | "ls-tree" => {
                    if let Some(path) = git_list_target(&subcommand, &git_args) {
                        let detail = path
                            .as_deref()
                            .map(compact_path)
                            .filter(|path| !path.is_empty())
                            .unwrap_or_else(|| "repository files".to_owned());
                        return Activity::new(ActivityKind::List, detail, tense);
                    }
                }
                _ => {}
            }
        }
    }
    Activity::new(
        ActivityKind::Command,
        compact_text(&strip_wrapper(&segment)),
        tense,
    )
}

/// The `koko_<tool>` a call ran under any harness spelling
/// (v1 agentItemTools/orchestrationTools/previewTool
/// patterns): the name, lowercased, ends with
/// `koko_<tool>` at a non-alphanumeric boundary.
fn koko_tool<'a>(name: &str, tools: &[&'a str]) -> Option<&'a str> {
    let lower = name.to_ascii_lowercase();
    tools.iter().copied().find(|tool| {
        let suffix = format!("koko_{tool}");
        lower.strip_suffix(&suffix).is_some_and(|head| {
            head.chars()
                .last()
                .is_none_or(|c| !c.is_ascii_alphanumeric())
        })
    })
}

const AGENT_ITEM_TOOLS: [&str; 10] = [
    "notes_search",
    "note_read",
    "tasks_list",
    "task_read",
    "note_create",
    "note_append",
    "note_update",
    "task_create",
    "task_update",
    "task_claim",
];

const ORCHESTRATION_TOOLS: [&str; 8] = [
    "agent_delegate",
    "agent_status",
    "agent_wait",
    "agent_cancel",
    "agent_capabilities",
    "thread_interrupt",
    "thread_rename",
    "thread_send",
];

/// A quoted title for a row label (v1 `quoted`): one
/// line, clipped, curly quotes; empty when nothing named.
fn quoted_label(title: &str, max: usize) -> String {
    let clean = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        return String::new();
    }
    let clipped: String = clean.chars().take(max).collect();
    format!("\u{201c}{clipped}\u{201d}")
}

/// What an agent-item result names (v1
/// `parseAgentItemResult`, the label arms): a note title,
/// a task key, and how many more tasks one claim took.
/// The daemon's JSON rides whatever envelope the harness
/// put around it (MCP content text, nested result), so
/// walk the same keys v1 `findToolJson` walks.
fn agent_item_result(output: &str) -> (String, String, usize) {
    fn visit(value: &serde_json::Value, depth: usize) -> Option<(String, String, usize)> {
        if depth > 6 {
            return None;
        }
        match value {
            serde_json::Value::String(text) => {
                let text = text.trim();
                if !text.starts_with('{') || text.len() > 512 * 1024 {
                    return None;
                }
                visit(&serde_json::from_str(text).ok()?, depth + 1)
            }
            serde_json::Value::Array(items) => items.iter().find_map(|item| visit(item, depth + 1)),
            serde_json::Value::Object(fields) => {
                let kind = fields
                    .get("kind")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                let id = fields
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                if !id.is_empty() && (kind == "note" || kind == "task") {
                    let title = if kind == "note" {
                        fields
                            .get("title")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_owned()
                    } else {
                        String::new()
                    };
                    let key = if kind == "task" {
                        fields
                            .get("key")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or("")
                            .to_owned()
                    } else {
                        String::new()
                    };
                    let more = fields
                        .get("claimed")
                        .and_then(serde_json::Value::as_array)
                        .map_or(0, |claimed| claimed.len().saturating_sub(1));
                    return Some((title, key, more));
                }
                [
                    "structuredContent",
                    "structured",
                    "result",
                    "content",
                    "contentItems",
                    "_koko_content",
                    "output",
                    "text",
                ]
                .iter()
                .find_map(|key| fields.get(*key).and_then(|v| visit(v, depth + 1)))
            }
            _ => None,
        }
    }
    visit(&parse_input(output), 0).unwrap_or_default()
}

/// A task key the agent passed (`ADE-14`), not an id or
/// link (v1 `inputTaskKey`).
fn input_task_key(input: &serde_json::Value) -> String {
    let task = input
        .get("task")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim();
    let valid = task.split_once('-').is_some_and(|(head, tail)| {
        !head.is_empty()
            && head.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && head.chars().all(|c| c.is_ascii_alphanumeric())
            && !tail.is_empty()
            && tail.chars().all(|c| c.is_ascii_digit())
    });
    if valid {
        task.to_ascii_uppercase()
    } else {
        String::new()
    }
}

/// One agent-item row's label (v1 `agentItemLabel`).
fn agent_item_label(
    tool: &str,
    call: &ToolCall,
    input: &serde_json::Value,
    tense: Tense,
    outcome: Outcome,
) -> String {
    let complete = tense.complete();
    let is_error = outcome.is_error();
    let (note_title, result_key, more) = agent_item_result(&call.output);
    let mut key = if result_key.is_empty() {
        input_task_key(input)
    } else {
        result_key
    };
    if more > 0 {
        key = format!("{key} +{more}");
    }
    let note_title = quoted_label(&note_title, 60);
    let query = input
        .get("query")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim();
    if is_error {
        return match tool {
            "notes_search" => "Failed to search notes".to_owned(),
            "note_read" => "Failed to read a note".to_owned(),
            "tasks_list" => "Failed to list tasks".to_owned(),
            "task_read" if !key.is_empty() => format!("Failed to read {key}"),
            "task_read" => "Failed to read a task".to_owned(),
            "note_create" => "Failed to create a note".to_owned(),
            "note_append" => "Failed to add to a note".to_owned(),
            "note_update" => "Failed to update a note".to_owned(),
            "task_create" => "Failed to create a task".to_owned(),
            "task_update" if !key.is_empty() => format!("Failed to update {key}"),
            "task_update" => "Failed to update a task".to_owned(),
            "task_claim" if !key.is_empty() => format!("Failed to claim {key}"),
            _ => "Failed to claim a task".to_owned(),
        };
    }
    match tool {
        "notes_search" => {
            let verb = if complete { "Searched" } else { "Searching" };
            if query.is_empty() {
                format!("{verb} notes")
            } else {
                format!("{verb} notes for {}", quoted_label(query, 60))
            }
        }
        "note_read" if complete && !note_title.is_empty() => format!("Read note {note_title}"),
        "note_read" if complete => "Read a note".to_owned(),
        "note_read" => "Reading a note".to_owned(),
        "tasks_list" if complete => "Listed tasks".to_owned(),
        "tasks_list" => "Listing tasks".to_owned(),
        "task_read" if complete && !key.is_empty() => format!("Read task {key}"),
        "task_read" if complete => "Read a task".to_owned(),
        "task_read" if !key.is_empty() => format!("Reading task {key}"),
        "task_read" => "Reading a task".to_owned(),
        "note_create" if complete => "Created note".to_owned(),
        "note_create" => "Creating a note".to_owned(),
        "note_append" if complete => "Added to note".to_owned(),
        "note_append" => "Adding to a note".to_owned(),
        "note_update" if complete => "Updated note".to_owned(),
        "note_update" => "Updating a note".to_owned(),
        "task_create" if complete => "Created task".to_owned(),
        "task_create" => "Creating a task".to_owned(),
        "task_update" if complete && !key.is_empty() => format!("Updated task {key}"),
        "task_update" if complete => "Updated a task".to_owned(),
        "task_update" if !key.is_empty() => format!("Updating task {key}"),
        "task_update" => "Updating a task".to_owned(),
        "task_claim" if complete && !key.is_empty() => format!("Claimed {key}"),
        "task_claim" if complete => "Claimed a task".to_owned(),
        "task_claim" if !key.is_empty() => format!("Claiming {key}"),
        _ => "Claiming a task".to_owned(),
    }
}

/// One orchestration row's label (v1 `orchestrationLabel`;
/// delegate/send have richer rows in v1, this is the
/// one-line arm `toolLine` uses).
fn orchestration_label(tool: &str, tense: Tense, outcome: Outcome) -> &'static str {
    let complete = tense.complete();
    if outcome.is_error() {
        return match tool {
            "agent_delegate" => "Unable to delegate",
            "agent_status" => "Unable to check delegated agents",
            "agent_wait" => "Unable to wait for delegated agents",
            "agent_cancel" => "Unable to stop a delegated agent",
            "agent_capabilities" => "Unable to list agents",
            "thread_interrupt" => "Unable to stop a thread",
            "thread_rename" => "Unable to rename a thread",
            _ => "Unable to send a message",
        };
    }
    match (tool, complete) {
        ("agent_delegate", true) => "Delegated an agent",
        ("agent_delegate", false) => "Delegating an agent",
        ("agent_status", true) => "Checked delegated agents",
        ("agent_status", false) => "Checking delegated agents",
        ("agent_wait", true) => "Waited for delegated agents",
        ("agent_wait", false) => "Waiting for delegated agents",
        ("agent_cancel", true) => "Stopped a delegated agent",
        ("agent_cancel", false) => "Stopping a delegated agent",
        ("agent_capabilities", true) => "Listed available agents",
        ("agent_capabilities", false) => "Listing available agents",
        ("thread_interrupt", true) => "Stopped a thread",
        ("thread_interrupt", false) => "Stopping a thread",
        ("thread_rename", true) => "Renamed a thread",
        ("thread_rename", false) => "Renaming a thread",
        (_, true) => "Sent a message",
        (_, false) => "Sending a message",
    }
}

/// One preview-open row's label (v1 `previewToolLabel`):
/// "Opened preview · mockup.html" — title, else file
/// name, else host.
fn preview_label(input: &serde_json::Value, tense: Tense, outcome: Outcome) -> String {
    let complete = tense.complete();
    if outcome.is_error() {
        return "Unable to open preview".to_owned();
    }
    let verb = if complete { "Opened" } else { "Opening" };
    let target = input
        .get("target")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim();
    if target.is_empty() {
        return format!("{verb} preview");
    }
    let title = input
        .get("title")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .trim();
    let name = if !title.is_empty() {
        title.to_owned()
    } else if target.to_ascii_lowercase().starts_with("http://")
        || target.to_ascii_lowercase().starts_with("https://")
    {
        target
            .split("://")
            .nth(1)
            .unwrap_or(target)
            .split(['/', '?', '#', ':'])
            .next()
            .unwrap_or(target)
            .to_owned()
    } else {
        let clean = target
            .split(['?', '#'])
            .next()
            .unwrap_or(target)
            .trim_end_matches('/');
        clean.rsplit('/').next().unwrap_or(target).to_owned()
    };
    format!("{verb} preview \u{b7} {name}")
}

/// Koko's own tool name without its transport spelling
/// (v1 `nativeName`): `mcp__koko__koko_git`, `mcp_koko_…`,
/// `koko.koko_git` and bare `koko_git` all name `git`; anything
/// else (digits, a lookalike prefix) names nothing.
fn native_name(name: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    let rest = ["mcp__koko__", "mcp_koko_", "koko.", "koko/"]
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
        .unwrap_or(&lower);
    let native = rest.strip_prefix("koko_")?;
    let valid = !native.is_empty()
        && native
            .split('_')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase()));
    valid.then(|| native.to_owned())
}

/// Tense-aware labels for Koko's own tools (v1
/// `nativeActions`): (native name, live, settled). The
/// secret-request entry is not ported: its copy could not
/// be read verbatim this lane, so that row keeps the
/// humanized fallback rather than a guessed label.
const NATIVE_ACTIONS: &[(&str, &str, &str)] = &[
    ("html_preview", "Previewing HTML", "Previewed HTML"),
    ("html_publish", "Publishing visual", "Published visual"),
    (
        "workspace_diff",
        "Checking workspace changes",
        "Checked workspace changes",
    ),
    ("project_map", "Reading project map", "Read project map"),
    ("list_terminals", "Listing terminals", "Listed terminals"),
    (
        "read_terminal",
        "Reading terminal output",
        "Read terminal output",
    ),
    (
        "runtime_tasks",
        "Checking background tasks",
        "Checked background tasks",
    ),
    (
        "thread_context",
        "Reading thread context",
        "Read thread context",
    ),
    ("thread_read", "Reading conversation", "Read conversation"),
    ("threads_search", "Searching threads", "Searched threads"),
    (
        "thread_snooze",
        "Updating thread reminder",
        "Updated thread reminder",
    ),
    ("ask_user", "Asking a question", "Asked a question"),
    (
        "pending_questions",
        "Checking agent questions",
        "Checked agent questions",
    ),
    (
        "answer_question",
        "Responding to agent",
        "Responded to agent",
    ),
    ("request_login", "Requesting sign-in", "Requested sign-in"),
    (
        "request_permission",
        "Requesting permission",
        "Requested permission",
    ),
    (
        "request_pick",
        "Requesting a selection",
        "Requested a selection",
    ),
    (
        "schedule_propose",
        "Proposing schedule",
        "Proposed schedule",
    ),
    (
        "coordinator_propose_brief",
        "Proposing project brief",
        "Proposed project brief",
    ),
    (
        "coordinator_propose_settings",
        "Proposing project settings",
        "Proposed project settings",
    ),
    (
        "coordinator_propose_note_changes",
        "Proposing note changes",
        "Proposed note changes",
    ),
    ("git", "Running Git", "Ran Git"),
    ("machines", "Checking machines", "Checked machines"),
    (
        "project_add_to_machine",
        "Requesting project setup",
        "Requested project setup",
    ),
    ("computer_note", "Saving an app note", "Saved an app note"),
    ("computer_apps", "Checking windows", "Checked windows"),
    ("computer_observe", "Reading app window", "Read app window"),
    (
        "computer_screenshot",
        "Taking screenshot",
        "Took screenshot",
    ),
    (
        "computer_help",
        "Reading computer use help",
        "Read computer use help",
    ),
    ("computer_act", "Using computer", "Used computer"),
];

/// Whether a call drove the user's computer (v1
/// `toolSurface` name arm + result `_meta` kind): the
/// summary counts those apart.
fn is_computer_call(call: &ToolCall) -> bool {
    let lower = call.name.to_ascii_lowercase();
    let named = lower.contains("computer_use")
        || lower.contains("computer use")
        || lower.contains("computer-use")
        || lower.contains("koko_computer_")
        || lower.split([':', '/', '_']).any(|part| part == "cua");
    if named {
        return true;
    }
    let output = parse_input(&call.output);
    let meta = output
        .get("result")
        .and_then(|result| result.get("_meta"))
        .or_else(|| output.get("_meta"));
    meta.and_then(|meta| meta.get("codex/toolSurface"))
        .and_then(|surface| surface.get("kind"))
        .and_then(serde_json::Value::as_str)
        == Some("computerUse")
}

/// Activity line for one tool call (v1 `toolLine`,
/// tense by `complete`).
fn tool_activity(call: &ToolCall, tense: Tense) -> Activity {
    tool_activity_state(call, tense, Outcome::Ok)
}

fn tool_activity_state(call: &ToolCall, tense: Tense, outcome: Outcome) -> Activity {
    let complete = tense.complete();
    let input = parse_input(&call.input);
    // Koko's own tools name themselves first (v1 order):
    // notes/tasks, orchestration, preview-open.
    if let Some(tool) = koko_tool(&call.name, &AGENT_ITEM_TOOLS) {
        return Activity::labelled(
            ActivityKind::Other,
            agent_item_label(tool, call, &input, tense, outcome),
        );
    }
    if let Some(tool) = koko_tool(&call.name, &ORCHESTRATION_TOOLS) {
        return Activity::labelled(
            ActivityKind::Delegate,
            orchestration_label(tool, tense, outcome).to_owned(),
        );
    }
    if koko_tool(&call.name, &["preview_open"]).is_some() {
        return Activity::labelled(ActivityKind::Other, preview_label(&input, tense, outcome));
    }
    // Koko's own remaining tools (v1 `nativeName` +
    // `nativeActions`, same order): read/list keep their
    // kinds, the rest are labelled rows naming their
    // title/path/section/query/app detail when given.
    if let Some(native) = native_name(&call.name) {
        if native == "read_file" {
            let path = input_string(&input, &["path"]).unwrap_or_default();
            return read_activity(path.clone(), tense, &path);
        }
        if native == "list_files" {
            let detail = input_string(&input, &["path"]).unwrap_or_else(|| ".".to_owned());
            return Activity::new(ActivityKind::List, detail, tense);
        }
        if let Some((_, live, settled)) = NATIVE_ACTIONS.iter().find(|(name, _, _)| *name == native)
        {
            return Activity {
                kind: ActivityKind::Other,
                verb: if complete { settled } else { live },
                detail: input_string(&input, &["title", "path", "section", "query", "app"])
                    .unwrap_or_default(),
                image: false,
            };
        }
    }
    let tool = normalized(&call.name);
    let leaf = tool_leaf(&call.name);
    let namespaced = call.name.contains("__") || call.name.starts_with("mcp:");
    let readable = if namespaced {
        humanize_tool_name(&call.name)
    } else {
        String::new()
    };
    let matches = |set: &[&str]| set.contains(&tool.as_str()) || set.contains(&leaf.as_str());
    let path_of = |keys: &[&str]| input_string(&input, keys);
    // Command tools first (web search also spells `run`).
    if !matches(&["websearch", "searchweb", "webrun"])
        && (matches(&[
            "bash",
            "shell",
            "execute",
            "exec",
            "run",
            "command",
            "commandexecution",
        ]) || leaf == "execcommand")
    {
        if let Some(command) = path_of(&[
            "command",
            "cmd",
            "commandLine",
            "command_line",
            "CommandLine",
        ]) {
            return command_activity(&command, tense);
        }
        if let Some(titled) = title_activity(path_of(&["title"]).as_deref(), tense) {
            return titled;
        }
        let title = path_of(&["title"]).unwrap_or_default();
        let target = ["run", "execute", "command", "terminal"]
            .iter()
            .find_map(|word| {
                title.to_ascii_lowercase().strip_prefix(word).map(|rest| {
                    title[title.len() - rest.len()..]
                        .trim_start_matches([':', ' ', '-'])
                        .trim()
                        .to_owned()
                })
            })
            .unwrap_or(title);
        let detail = if normalized(&target) == "terminal" {
            String::new()
        } else {
            target
        };
        return Activity::new(ActivityKind::Command, detail, tense);
    }
    if matches(&["read", "readfile", "viewfile", "openfile"])
        || leaf.starts_with("read")
        || leaf.starts_with("getfile")
        || leaf.starts_with("viewfile")
    {
        let path = path_of(&["file_path", "filePath", "path"])
            .or_else(|| location_paths(&input).into_iter().next());
        let title = title_activity(path_of(&["title"]).as_deref(), tense);
        if let Some(title) = &title
            && title.image
            && path.is_none()
        {
            return title.clone();
        }
        let detail = path
            .as_deref()
            .map(compact_path)
            .filter(|path| !path.is_empty())
            .or_else(|| title.map(|title| title.detail))
            .unwrap_or(readable);
        return read_activity(detail, tense, path.as_deref().unwrap_or(""));
    }
    if tool == "delete"
        || leaf.starts_with("deletefile")
        || leaf.starts_with("removefile")
        || leaf.starts_with("unlink")
    {
        let paths: Vec<String> = changed_paths(&input, ChangedFor::Other)
            .iter()
            .map(|path| compact_path(path))
            .collect();
        let detail = if paths.is_empty() {
            path_of(&["file_path", "filePath", "path"])
                .map(|path| compact_path(&path))
                .filter(|path| !path.is_empty())
                .unwrap_or(readable)
        } else {
            paths.join(", ")
        };
        return Activity::new(ActivityKind::Delete, detail, tense);
    }
    if tool == "move"
        || tool == "rename"
        || leaf.starts_with("move")
        || leaf.starts_with("renamefile")
    {
        let destination = path_of(&[
            "destination",
            "dest",
            "target_path",
            "targetPath",
            "new_path",
            "newPath",
            "to",
        ]);
        let source = path_of(&["file_path", "filePath", "path", "source", "from"])
            .or_else(|| location_paths(&input).into_iter().next());
        let detail = match (source, destination) {
            (Some(source), Some(destination)) => {
                format!("{} → {}", compact_path(&source), compact_path(&destination))
            }
            (Some(path), None) | (None, Some(path)) => compact_path(&path),
            (None, None) => readable,
        };
        return Activity::new(ActivityKind::Move, detail, tense);
    }
    if matches(&["write", "writefile", "createfile"])
        || ((leaf.starts_with("write") || leaf.starts_with("createfile"))
            && (path_of(&["file_path", "filePath", "path"]).is_some()
                || !location_paths(&input).is_empty()))
    {
        let detail = path_of(&["file_path", "filePath", "path"])
            .or_else(|| location_paths(&input).into_iter().next())
            .map(|path| compact_path(&path))
            .filter(|path| !path.is_empty())
            .unwrap_or(readable);
        return Activity::new(ActivityKind::Write, detail, tense);
    }
    if matches(&[
        "edit",
        "editfile",
        "multiedit",
        "applypatch",
        "strreplaceeditor",
        "searchreplace",
        "patch",
        "filechange",
    ]) || leaf.starts_with("edit")
        || leaf.starts_with("updatefile")
        || leaf.starts_with("applypatch")
    {
        let paths: Vec<String> = changed_paths(&input, ChangedFor::Edit)
            .iter()
            .map(|path| compact_path(path))
            .collect();
        let detail = if paths.is_empty() {
            path_of(&["file_path", "filePath", "path"])
                .map(|path| compact_path(&path))
                .filter(|path| !path.is_empty())
                .unwrap_or(readable)
        } else {
            paths.join(", ")
        };
        return Activity::new(ActivityKind::Edit, detail, tense);
    }
    if matches(&["websearch", "searchweb", "webrun"]) {
        let detail = match input_query(&input) {
            Some(query) => format!("the web for {query}"),
            None => "the web".to_owned(),
        };
        return Activity::new(ActivityKind::Search, detail, tense);
    }
    if matches(&["grep", "glob", "search", "ripgrep", "find", "findfiles"])
        || leaf.starts_with("search")
        || leaf.starts_with("find")
    {
        let query = path_of(&["pattern", "query"]);
        // A folder wins over the file pattern; with no folder
        // the pattern names the scope (eb888ba).
        let path = path_of(&["path", "directory", "cwd"])
            .map(|path| compact_path(&path))
            .filter(|path| !path.is_empty())
            .or_else(|| path_of(&["glob", "include"]))
            .unwrap_or_default();
        let scope = if path.contains('*') {
            path
        } else {
            basename(&path).to_owned()
        };
        let detail = if call.name.to_ascii_lowercase().contains("github")
            && let Some(query) = &query
        {
            format!("GitHub for {query}")
        } else {
            search_detail(query.as_deref(), &scope)
        };
        let detail = if detail.is_empty() { readable } else { detail };
        return Activity::new(ActivityKind::Search, detail, tense);
    }
    if matches(&["list", "listfiles", "ls"]) || leaf.starts_with("list") {
        let detail = path_of(&["path", "directory", "cwd"])
            .map(|path| compact_path(&path))
            .filter(|path| !path.is_empty())
            .unwrap_or_else(|| {
                if readable.is_empty() {
                    "current directory".to_owned()
                } else {
                    readable.clone()
                }
            });
        return Activity::new(ActivityKind::List, detail, tense);
    }
    if matches(&["webfetch", "fetch", "urlfetch", "httpfetch"]) {
        let detail = path_of(&["url", "uri", "query"]).unwrap_or_default();
        return Activity::new(ActivityKind::Fetch, detail, tense);
    }
    if matches(&[
        "task",
        "agent",
        "subagent",
        "delegate",
        "spawnagent",
        "sendmessagetoagent",
        "followuptask",
        "waitagent",
        "listagents",
    ]) {
        let detail = path_of(&["description", "prompt", "title"]).unwrap_or_default();
        return Activity::new(ActivityKind::Delegate, detail, tense);
    }
    if matches(&[
        "todowrite",
        "todo",
        "plan",
        "updateplan",
        "taskcreate",
        "taskupdate",
    ]) {
        return Activity::new(ActivityKind::Plan, String::new(), tense);
    }
    if matches(&["imageview", "viewimage"]) {
        let path = path_of(&["path", "file_path", "filePath"])
            .or_else(|| location_paths(&input).into_iter().next());
        if let Some(path) = path {
            let mut activity = read_activity(compact_path(&path), tense, &path);
            activity.image = true;
            activity.verb = if complete {
                "Read image"
            } else {
                "Reading image"
            };
            return activity;
        }
        let title = path_of(&["title"]);
        return Activity {
            kind: ActivityKind::Read,
            verb: if title.is_some() {
                if complete {
                    "Read image"
                } else {
                    "Reading image"
                }
            } else if complete {
                "Read"
            } else {
                "Reading"
            },
            detail: match title {
                Some(title) if is_image_path(&title) => compact_path(&title),
                Some(title) => title,
                None => "an image".to_owned(),
            },
            image: true,
        };
    }
    if matches(&["imagegeneration", "generateimage", "imagegen"]) || leaf == "imagegen" {
        let detail = path_of(&["path", "file_path", "filePath", "title"])
            .unwrap_or_else(|| "an image".to_owned());
        return Activity::new(ActivityKind::Image, detail, tense);
    }
    if ["skill", "useskill", "loadskill"]
        .iter()
        .any(|known| *known == tool || *known == leaf)
        && let Some(skill) = path_of(&["skill", "skill_name", "skillName", "name"])
    {
        return Activity {
            kind: ActivityKind::Other,
            verb: if complete {
                "Used skill"
            } else {
                "Using skill"
            },
            detail: skill,
            image: false,
        };
    }
    if let Some(titled) = title_activity(path_of(&["title"]).as_deref(), tense) {
        return titled;
    }
    if let Some(command) = path_of(&[
        "command",
        "cmd",
        "commandLine",
        "command_line",
        "CommandLine",
    ]) {
        return command_activity(&command, tense);
    }
    let detail = path_of(&["title", "query", "path", "file_path", "filePath"]).unwrap_or_default();
    let label = humanize_tool_name(&call.name);
    let detail = if namespaced && !detail.is_empty() {
        format!("{label} — {}", compact_text(&detail))
    } else if detail.is_empty() {
        label
    } else {
        detail
    };
    Activity::new(ActivityKind::Other, detail, tense)
}

/// Lines an edit or write adds/removes (v1 `toolLineCounts`,
/// `toolDiff.ts` at 93f0ef2): from the diff its result
/// reports, else from its input. `None` when neither says.
/// Only the outermost input record that says counts, since
/// providers can nest a copy of the same edit.
fn tool_line_counts(call: &ToolCall) -> Option<(usize, usize)> {
    let kind = tool_activity(call, Tense::Settled).kind;
    if kind != ActivityKind::Edit && kind != ActivityKind::Write {
        return None;
    }
    let output = parse_input(&call.output);
    let result = as_record(&output);
    if result
        .and_then(|r| r.get("truncated"))
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        if let Some(counts) = result.and_then(|r| change_counts(r.get("changes"))) {
            return Some(counts);
        }
        if let Some(diff) = tool_output_diff(&output).or_else(|| result_diff(&output)) {
            return Some(diff_counts(&diff));
        }
    }
    for fields in input_records(&parse_input(&call.input)) {
        if let Some(counts) = input_counts(&fields, kind) {
            return Some(counts);
        }
    }
    None
}

type Fields = serde_json::Map<String, serde_json::Value>;

fn as_record(value: &serde_json::Value) -> Option<&Fields> {
    value.as_object()
}

/// v1 `asRecord`: an object, or a JSON-object string.
fn as_record_value(value: &serde_json::Value) -> Option<serde_json::Value> {
    match value {
        serde_json::Value::Object(_) => Some(value.clone()),
        serde_json::Value::String(text) if text.trim_start().starts_with('{') => {
            serde_json::from_str::<serde_json::Value>(text)
                .ok()
                .filter(serde_json::Value::is_object)
        }
        _ => None,
    }
}

/// An input and the records providers nest it in (`raw`,
/// `input`, `arguments`, ...), outermost first (v1
/// `inputRecords`, depth capped at 4).
fn input_records(input: &serde_json::Value) -> Vec<Fields> {
    const NESTED: [&str; 10] = [
        "raw",
        "raw_input",
        "rawInput",
        "input",
        "arguments",
        "args",
        "params",
        "item",
        "data",
        "call",
    ];
    let Some(root) = as_record_value(input) else {
        return Vec::new();
    };
    let mut records = Vec::new();
    let mut queue = vec![(root, 0usize)];
    while !queue.is_empty() {
        let (current, depth) = queue.remove(0);
        let Some(fields) = current.as_object() else {
            continue;
        };
        records.push(fields.clone());
        if depth >= 4 {
            continue;
        }
        for key in NESTED {
            if let Some(nested) = fields.get(key).and_then(as_record_value) {
                queue.push((nested, depth + 1));
            }
        }
    }
    records
}

fn field_str<'a>(fields: &'a Fields, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| fields.get(*key).and_then(serde_json::Value::as_str))
}

fn diff_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// Lines both sides keep are neither added nor removed:
/// unchanged edges, then a longest common subsequence.
fn replaced_counts(before: &[&str], after: &[&str]) -> (usize, usize) {
    let mut start = 0;
    while start < before.len() && start < after.len() && before[start] == after[start] {
        start += 1;
    }
    let mut end = 0;
    while end < before.len() - start
        && end < after.len() - start
        && before[before.len() - 1 - end] == after[after.len() - 1 - end]
    {
        end += 1;
    }
    let kept = start
        + end
        + shared_lines(
            &before[start..before.len() - end],
            &after[start..after.len() - end],
        );
    (after.len() - kept, before.len() - kept)
}

/// Lines two texts keep in common (LCS); 0 past 250,000
/// comparisons, so a huge edit counts whole.
fn shared_lines(before: &[&str], after: &[&str]) -> usize {
    if before.is_empty() || after.is_empty() || before.len() * after.len() > 250_000 {
        return 0;
    }
    let mut previous = vec![0usize; after.len() + 1];
    for line in before {
        let mut row = vec![0usize; after.len() + 1];
        for (j, other) in after.iter().enumerate() {
            row[j + 1] = if line == other {
                previous[j] + 1
            } else {
                previous[j + 1].max(row[j])
            };
        }
        previous = row;
    }
    previous[after.len()]
}

// Some providers report a replaced span whole (every old
// line, then every new line), so each run of removed and
// added lines is compared, not just tallied.
fn diff_counts(diff: &str) -> (usize, usize) {
    let rows = diff_lines(diff);
    let (mut additions, mut deletions) = (0usize, 0usize);
    let (mut removed, mut added): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
    let mut flush = |removed: &mut Vec<&str>, added: &mut Vec<&str>| {
        if !removed.is_empty() || !added.is_empty() {
            let (a, d) = replaced_counts(removed, added);
            additions += a;
            deletions += d;
            removed.clear();
            added.clear();
        }
    };
    let mut i = 0;
    while i < rows.len() {
        let row = rows[i];
        // A file header, not a removed "-- " line and an
        // added "++ " one.
        if row.starts_with("--- ")
            && rows.get(i + 1).is_some_and(|r| r.starts_with("+++ "))
            && rows.get(i + 2).is_some_and(|r| r.starts_with("@@"))
        {
            flush(&mut removed, &mut added);
            i += 2;
        } else if let Some(line) = row.strip_prefix('-') {
            if !added.is_empty() {
                flush(&mut removed, &mut added);
            }
            removed.push(line);
        } else if let Some(line) = row.strip_prefix('+') {
            added.push(line);
        } else {
            flush(&mut removed, &mut added);
        }
        i += 1;
    }
    flush(&mut removed, &mut added);
    (additions, deletions)
}

/// Codex `changes`: a diff per updated file, but the bare
/// content of a new or deleted one.
fn change_counts(changes: Option<&serde_json::Value>) -> Option<(usize, usize)> {
    let mut total: Option<(usize, usize)> = None;
    for item in changes
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let Some(change) = as_record(item) else {
            continue;
        };
        let diff = ["diff", "unified_diff", "patch"]
            .iter()
            .find_map(|key| change.get(*key));
        let kind = change
            .get("kind")
            .and_then(as_record)
            .and_then(|k| k.get("type"))
            .and_then(serde_json::Value::as_str);
        let whole = matches!(kind, Some("add" | "delete"));
        let counts = match diff.and_then(serde_json::Value::as_str) {
            Some(text)
                if !whole
                    || text.starts_with("diff --git ")
                    || text.starts_with("@@ ")
                    || (text.starts_with("--- ")
                        && text.lines().nth(1).is_some_and(|l| l.starts_with("+++ "))) =>
            {
                diff_counts(text)
            }
            _ => {
                let content = diff
                    .and_then(serde_json::Value::as_str)
                    .or_else(|| change.get("content").and_then(serde_json::Value::as_str));
                let Some(content) = content else {
                    continue;
                };
                let size = diff_lines(content).len();
                if kind == Some("delete") {
                    (0, size)
                } else {
                    (size, 0)
                }
            }
        };
        let entry = total.get_or_insert((0, 0));
        entry.0 += counts.0;
        entry.1 += counts.1;
    }
    total
}

// OMP names the lines it replaces (`PUT 3.=5:`), inserts
// at (`PUT >3:`) or cuts (`CUT 3.=5`), then lists only
// the new ones. None when an operation doesn't say how
// many lines it covers: a whole block, a paste, a removal.
fn hashline_counts(text: &str) -> Option<(usize, usize)> {
    let (mut additions, mut deletions) = (0usize, 0usize);
    for row in diff_lines(text) {
        if row.starts_with('+') {
            additions += 1;
        } else if ["PUT", "CUT", "REM"].iter().any(|op| {
            row.strip_prefix(op)
                .is_some_and(|rest| rest.starts_with([' ', '\t']))
        }) {
            if let Some(span) = hashline_range(row) {
                deletions += span;
            } else if !is_hashline_insert(row) {
                return None;
            }
        }
    }
    (additions > 0 || deletions > 0).then_some((additions, deletions))
}

fn hashline_range(row: &str) -> Option<usize> {
    // `PUT a.=b:` or `CUT a.=b` with optional ` @anchor`.
    let rest = row
        .strip_prefix("PUT ")
        .map(|r| r.strip_suffix(':').unwrap_or(r))
        .or_else(|| {
            row.strip_prefix("CUT ")
                .map(|r| r.split_once(" @").map_or(r.trim_end(), |(head, _)| head))
        })?;
    let (from, to) = rest.trim_end().split_once(".=")?;
    let from: usize = from.parse().ok()?;
    let to: usize = to.parse().ok()?;
    Some(to + 1 - from)
}

fn is_hashline_insert(row: &str) -> bool {
    // `PUT >3:` / `PUT <3:` / `PUT >$:` / `PUT <$:`.
    let Some(rest) = row.strip_prefix("PUT ") else {
        return false;
    };
    let Some(rest) = rest.strip_prefix(['<', '>']) else {
        return false;
    };
    let Some(rest) = rest.strip_suffix(':') else {
        return false;
    };
    rest == "$" || (!rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

fn replaced_text(fields: &Fields) -> Option<(&str, &str)> {
    let before = field_str(
        fields,
        &[
            "old_string",
            "oldString",
            "oldText",
            "TargetContent",
            "target_content",
            "Target",
        ],
    )?;
    let after = field_str(
        fields,
        &[
            "new_string",
            "newString",
            "newText",
            "ReplacementContent",
            "replacement_content",
            "Replacement",
        ],
    )?;
    Some((before, after))
}

fn edit_list(fields: &Fields) -> Vec<Fields> {
    ["edits", "Edits", "ReplacementChunks", "replacement_chunks"]
        .iter()
        .find_map(|key| fields.get(*key))
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| as_record(item).cloned().unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

fn replace_all(fields: &Fields) -> bool {
    ["replace_all", "replaceAll"]
        .iter()
        .any(|key| fields.get(*key).and_then(serde_json::Value::as_bool) == Some(true))
}

fn input_counts(fields: &Fields, kind: ActivityKind) -> Option<(usize, usize)> {
    if let Some(counts) = change_counts(fields.get("changes")) {
        return Some(counts);
    }
    // OMP's `input` can also hold `@@` anchors followed by
    // unsigned lines: only its result can count those.
    let input = field_str(fields, &["input"]).unwrap_or_default();
    let hashline = match input.strip_prefix("*** Begin Patch") {
        Some(rest) if rest.starts_with(char::is_whitespace) => rest.trim_start(),
        Some(_) => "",
        None => input,
    };
    if hashline.starts_with('[') {
        return hashline_counts(input);
    }
    if input.starts_with("*** Begin Patch") || input.starts_with("diff --git ") {
        return Some(diff_counts(input));
    }
    for key in ["patchText", "patch_text", "patch", "diff"] {
        if let Some(text) = field_str(fields, &[key])
            && text.lines().any(|line| {
                line.starts_with("*** Begin Patch")
                    || line.starts_with("diff --git ")
                    || line.starts_with("@@")
                    || line.starts_with(['-', '+'])
            })
        {
            return Some(diff_counts(text));
        }
    }
    let edits = edit_list(fields);
    // How many matches a replace-all changed is only known
    // from its result.
    if replace_all(fields) || edits.iter().any(replace_all) {
        return None;
    }
    if !edits.is_empty() {
        let mut total = (0usize, 0usize);
        for edit in &edits {
            let (before, after) = replaced_text(edit)?;
            let (a, d) = replaced_counts(&diff_lines(before), &diff_lines(after));
            total.0 += a;
            total.1 += d;
        }
        return Some(total);
    }
    if kind == ActivityKind::Write
        && let Some(content) = field_str(fields, &["content", "CodeContent", "Content", "fileText"])
    {
        return Some((diff_lines(content).len(), 0));
    }
    let (before, after) = replaced_text(fields)?;
    Some(replaced_counts(&diff_lines(before), &diff_lines(after)))
}

/// The replaced span as a diff, unchanged edges dropped.
fn replacement(before: &str, after: &str) -> Option<String> {
    let (mut a, mut b) = (diff_lines(before), diff_lines(after));
    let mut start = 0;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    while a.len() > start && b.len() > start && a.last() == b.last() {
        a.pop();
        b.pop();
    }
    let rows: Vec<String> = a[start..]
        .iter()
        .map(|line| format!("-{line}"))
        .chain(b[start..].iter().map(|line| format!("+{line}")))
        .collect();
    (!rows.is_empty()).then(|| rows.join("\n"))
}

fn snippet(fields: &Fields) -> Option<String> {
    let (before, after) = replaced_text(fields)?;
    replacement(before, after)
}

fn structured_patch(value: Option<&serde_json::Value>) -> Option<String> {
    let mut hunks = Vec::new();
    for item in value
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let hunk = as_record(item)?;
        let lines = hunk.get("lines").and_then(serde_json::Value::as_array)?;
        if lines.is_empty() || !lines.iter().all(serde_json::Value::is_string) {
            return None;
        }
        let header = match (
            hunk.get("oldStart").and_then(serde_json::Value::as_i64),
            hunk.get("oldLines").and_then(serde_json::Value::as_i64),
            hunk.get("newStart").and_then(serde_json::Value::as_i64),
            hunk.get("newLines").and_then(serde_json::Value::as_i64),
        ) {
            (Some(a), Some(b), Some(c), Some(d)) => format!("@@ -{a},{b} +{c},{d} @@"),
            _ => "@@".to_owned(),
        };
        let body: Vec<&str> = lines.iter().filter_map(serde_json::Value::as_str).collect();
        hunks.push(format!("{header}\n{}", body.join("\n")));
    }
    (!hunks.is_empty()).then(|| hunks.join("\n"))
}

fn file_patch(file: &Fields) -> Option<String> {
    if let Some(diff) = field_str(file, &["diff", "patch", "diffString"])
        && !diff.trim().is_empty()
    {
        return Some(diff.to_owned());
    }
    match field_str(file, &["op"]) {
        Some("delete") => {
            if let Some(old) = field_str(file, &["oldText"]) {
                return replacement(old, "");
            }
        }
        Some("create") => {
            if let Some(new) = field_str(file, &["newText"]) {
                return replacement("", new);
            }
        }
        _ => {}
    }
    if let Some(new) = field_str(file, &["new"]) {
        return replacement(field_str(file, &["old"]).unwrap_or_default(), new);
    }
    snippet(file)
}

fn file_patches(files: Option<&serde_json::Value>) -> Option<String> {
    let mut patches = Vec::new();
    for value in files
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let file = as_record(value).cloned().unwrap_or_default();
        let patch = file_patch(&file)?;
        let path = field_str(&file, &["path", "filePath"]).unwrap_or_default();
        let title = match field_str(&file, &["sourcePath"]) {
            Some(source) if !source.is_empty() => format!("{source} \u{2192} {path}"),
            _ => path.to_owned(),
        };
        patches.push(if !title.is_empty() && !patch.starts_with("diff --git ") {
            format!("diff {title}\n{patch}")
        } else {
            patch
        });
    }
    (!patches.is_empty()).then(|| patches.join("\n"))
}

/// The diff a result reports, in any provider's shape
/// (v1 `resultDiff`).
fn result_diff(output: &serde_json::Value) -> Option<String> {
    let result = as_record(output)?;
    let details = result.get("details").and_then(as_record);
    let metadata = result.get("metadata").and_then(as_record);
    let structured = result.get("structured").and_then(as_record);
    structured_patch(structured.and_then(|s| s.get("structuredPatch")))
        .or_else(|| file_patches(details.and_then(|d| d.get("perFileResults"))))
        .or_else(|| details.and_then(file_patch))
        .or_else(|| file_patches(metadata.and_then(|m| m.get("files"))))
        .or_else(|| metadata.and_then(file_patch))
        .or_else(|| file_patches(result.get("diffs")))
        .or_else(|| result.get("value").and_then(as_record).and_then(file_patch))
        .or_else(|| structured.and_then(snippet))
}

/// A result's own diff field / completed Codex changes
/// (v1 `toolOutputDiff`).
fn tool_output_diff(output: &serde_json::Value) -> Option<String> {
    let result = as_record(output)?;
    if let Some(diff) = field_str(result, &["diff"])
        && !diff.trim().is_empty()
    {
        return Some(diff.to_owned());
    }
    if field_str(result, &["status"]) != Some("completed") {
        return None;
    }
    let changes = result
        .get("changes")
        .and_then(serde_json::Value::as_array)?;
    let mut patches = Vec::new();
    for change in changes {
        // Keep the original result visible if a file would
        // be lost from the preview.
        let entry = as_record(change)?;
        let path = field_str(entry, &["path"]).filter(|p| !p.trim().is_empty())?;
        let diff = field_str(entry, &["diff"])?;
        let kind = entry.get("kind").and_then(as_record);
        let path = match kind.and_then(|k| field_str(k, &["move_path", "movePath"])) {
            Some(moved) if !moved.is_empty() => format!("{path} \u{2192} {moved}"),
            _ => path.to_owned(),
        };
        let patch = diff
            .replace("\r\n", "\n")
            .strip_suffix('\n')
            .unwrap_or(diff)
            .to_owned();
        let label = match kind.and_then(|k| field_str(k, &["type"])) {
            Some("add") => " (new)",
            Some("delete") => " (deleted)",
            _ => "",
        };
        patches.push(if patch.starts_with("diff --git ") {
            patch
        } else {
            format!("diff {path}{label}\n{patch}")
        });
    }
    (!patches.is_empty()).then(|| patches.join("\n"))
}

/// Plain text of a tool result (v1 `textOf` subset):
/// stdout/stderr first, then the usual carriers, image
/// blocks never. Depth-bounded like v1.
fn output_text(value: &serde_json::Value, depth: usize) -> Option<String> {
    if depth > 6 {
        return None;
    }
    match value {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Array(items) => {
            let parts: Vec<String> = items
                .iter()
                .filter_map(|item| output_text(item, depth + 1))
                .filter(|part| !part.is_empty())
                .collect();
            (!parts.is_empty()).then(|| parts.join("\n"))
        }
        serde_json::Value::Object(record) => {
            if matches!(
                record.get("type").and_then(serde_json::Value::as_str),
                Some("image" | "imageGeneration")
            ) {
                return None;
            }
            let stream = |key: &str| {
                record
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .filter(|text| !text.trim().is_empty())
                    .map(str::to_owned)
            };
            let (stdout, stderr) = (stream("stdout"), stream("stderr"));
            if stdout.is_some() || stderr.is_some() {
                return Some(
                    [stdout, stderr]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
            [
                "aggregated_output",
                "aggregatedOutput",
                "structuredContent",
                "output",
                "content",
                "text",
                "result",
                "value",
                "raw",
                "message",
                "error",
            ]
            .iter()
            .find_map(|key| {
                record
                    .get(*key)
                    .and_then(|next| output_text(next, depth + 1))
            })
        }
        _ => None,
    }
}

/// ANSI escapes out (v1 `stripAnsi` for preview text):
/// CSI/OSC sequences and lone ESC pairs.
fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\u{1b}' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for next in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&next) {
                        break;
                    }
                }
            }
            Some(']') => {
                let mut prev = '\0';
                for next in chars.by_ref() {
                    if next == '\u{7}' || (prev == '\u{1b}' && next == '\\') {
                        break;
                    }
                    prev = next;
                }
            }
            _ => {}
        }
    }
    out
}

/// Whether output reads as a unified diff (v1
/// `looksLikeUnifiedDiff`): a diff/hunk header with no
/// git error line before it.
fn looks_like_unified_diff(text: &str) -> bool {
    let lines: Vec<&str> = text.split('\n').collect();
    let first = lines.iter().enumerate().position(|(at, line)| {
        line.starts_with("diff --git ")
            || (line.starts_with("--- ")
                && lines
                    .get(at + 1)
                    .is_some_and(|next| next.starts_with("+++ ")))
            || (line.starts_with("@@ -")
                && line[4..].split_once(" +").is_some_and(|(before, after)| {
                    let count = |part: &str| {
                        let digits = part.split(',').next().unwrap_or("");
                        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                    };
                    count(before)
                        && after
                            .split(" @@")
                            .next()
                            .is_some_and(|after| count(after.trim_end()))
                }))
    });
    let Some(first) = first else {
        return false;
    };
    !lines[..first].iter().any(|line| {
        let lower = line.to_ascii_lowercase();
        lower.starts_with("fatal:") || lower.starts_with("error:")
    })
}

/// Native diff body for a standalone `git diff` / commit
/// `git show` (v1 fa16153 #2326 `commandPreview`): the
/// open work fold paints it with `diff_block` instead of
/// monochrome terminal text. Blob reads, grep and file
/// listings route by label only for now — their preview
/// bodies need the row-expansion state Rune lacks.
/// Errors, chained commands and non-diff output stay out.
fn git_diff_preview(call: &ToolCall) -> Option<String> {
    if !call.complete || call.is_error || call.result_unknown {
        return None;
    }
    let input = parse_input(&call.input);
    let command = input_string(
        &input,
        &[
            "command",
            "cmd",
            "commandLine",
            "command_line",
            "CommandLine",
        ],
    )?;
    let (subcommand, git_args) = git_command(&command)?;
    if subcommand == "show" && git_show_blob_path(&git_args).is_some() {
        return None;
    }
    if subcommand != "diff" && subcommand != "show" {
        return None;
    }
    let output = parse_input(&call.output);
    let raw = output_text(&output, 0)?;
    // Antigravity's command envelope (v1
    // `unwrapCommandEnvelope`): a nonzero exit is a
    // failure, never a diff preview.
    let text = if let Some(rest) = raw.strip_prefix("Command exited with code ") {
        let (code, body) = rest.split_once('.')?;
        if code.trim() != "0" {
            return None;
        }
        body.trim_start_matches(['\r', '\n'])
            .strip_prefix("Command output:")
            .map_or("", |body| body.trim_start_matches(['\r', '\n']))
            .to_owned()
    } else {
        raw
    };
    let clean = strip_ansi(&text).replace("\r\n", "\n");
    looks_like_unified_diff(&clean).then_some(clean)
}

/// The live tail naming the running work (eb888ba): the
/// newest call in flight, except a queued read/search gives
/// way to other work in flight so a slow command is named
/// while it runs. `None` when nothing is in flight.
#[must_use]
pub fn live_work_label(turn: &Turn) -> Option<String> {
    let newest = turn.tools.iter().rev().find(|call| !call.complete)?;
    let mut call = newest;
    let kind = tool_activity(call, Tense::Live).kind;
    if matches!(kind, ActivityKind::Read | ActivityKind::Search) {
        for other in turn.tools.iter().rev() {
            if other.complete || std::ptr::eq(other, newest) {
                continue;
            }
            let other_kind = tool_activity(other, Tense::Live).kind;
            if !matches!(other_kind, ActivityKind::Read | ActivityKind::Search) {
                call = other;
                break;
            }
        }
    }
    Some(live_action(call))
}

/// What a call acted on (v1 `toolTarget`, the arms the run
/// summary names): files, the command, or the query+scope.
enum ToolTarget {
    Files(Vec<String>),
    Command(String),
    Query { query: String, scope: String },
}

fn tool_target(call: &ToolCall, activity: &Activity) -> Option<ToolTarget> {
    let input = parse_input(&call.input);
    let command = input_string(
        &input,
        &[
            "command",
            "cmd",
            "commandLine",
            "command_line",
            "CommandLine",
        ],
    );
    match activity.kind {
        ActivityKind::Read
        | ActivityKind::Edit
        | ActivityKind::Write
        | ActivityKind::Delete
        | ActivityKind::Move => {
            let changed = changed_paths(
                &input,
                if activity.kind == ActivityKind::Edit {
                    ChangedFor::Edit
                } else {
                    ChangedFor::Other
                },
            );
            if !changed.is_empty() {
                return Some(ToolTarget::Files(changed));
            }
            if let Some(direct) =
                input_string(&input, &["file_path", "filePath", "path", "source", "from"])
                    .or_else(|| location_paths(&input).into_iter().next())
            {
                return Some(ToolTarget::Files(vec![direct]));
            }
            // Shell read: the operand path (`cat src/a.ts`),
            // or the blob a standalone `git show` read.
            let command = command?;
            if activity.kind == ActivityKind::Read
                && let Some((subcommand, git_args)) = git_command(&command)
                && subcommand == "show"
                && let Some(blob) = git_show_blob_path(&git_args)
            {
                return Some(ToolTarget::Files(vec![blob]));
            }
            let segments = shell_segments(&command);
            let segment = segments.iter().find(|candidate| {
                let tool = executable(
                    meaningful_command_tokens(candidate)
                        .first()
                        .map_or("", String::as_str),
                );
                tool != "cd" && tool != "pushd"
            })?;
            let tokens = meaningful_command_tokens(segment);
            let tool = executable(tokens.first().map_or("", String::as_str));
            if !["cat", "nl", "head", "tail", "sed", "less", "more"].contains(&tool.as_str()) {
                return None;
            }
            let args: Vec<String> = tokens.iter().skip(1).cloned().collect();
            positional_args(&args)
                .last()
                .map(|path| ToolTarget::Files(vec![path.clone()]))
        }
        ActivityKind::Command => {
            // The activity detail already names the wrapped
            // program (`time bun test` -> `bun test`).
            if activity.detail.is_empty() {
                None
            } else {
                Some(ToolTarget::Command(activity.detail.clone()))
            }
        }
        ActivityKind::Search => {
            if ["websearch", "searchweb", "webrun"].contains(&normalized(&call.name).as_str()) {
                return input_query(&input).map(|query| ToolTarget::Query {
                    query,
                    scope: "the web".to_owned(),
                });
            }
            if let Some(query) = input_string(&input, &["pattern", "query"]) {
                let scope = input_string(&input, &["path", "directory", "cwd"])
                    .or_else(|| input_string(&input, &["glob", "include"]))
                    .unwrap_or_default();
                return Some(ToolTarget::Query { query, scope });
            }
            let command = command?;
            let segments = shell_segments(&command);
            let segment = segments.iter().find(|candidate| {
                let tool = executable(
                    meaningful_command_tokens(candidate)
                        .first()
                        .map_or("", String::as_str),
                );
                tool != "cd" && tool != "pushd"
            })?;
            let tokens = meaningful_command_tokens(segment);
            let tool = executable(tokens.first().map_or("", String::as_str));
            let args: Vec<String> = tokens.iter().skip(1).cloned().collect();
            // Standalone `git grep` names its query+scope.
            if let Some((subcommand, git_args)) = git_command(&command)
                && subcommand == "grep"
            {
                let (query, scope) = git_grep_target(&git_args);
                return query.map(|query| ToolTarget::Query {
                    query,
                    scope: scope.unwrap_or_default(),
                });
            }
            if ["rg", "grep", "ag", "ack"].contains(&tool.as_str()) {
                let (glob, rest) = search_glob(&args);
                let operands = positional_args(&rest);
                let query = operands.first()?.clone();
                let scope = if operands.len() > 1 {
                    operands.last().cloned().unwrap_or_default()
                } else {
                    glob.unwrap_or_default()
                };
                return Some(ToolTarget::Query { query, scope });
            }
            let name_at = args
                .iter()
                .position(|arg| arg == "-name" || arg == "-iname");
            let query = name_at
                .and_then(|at| args.get(at + 1))
                .cloned()
                .or_else(|| {
                    if tool == "fd" {
                        positional_args(&args).first().cloned()
                    } else {
                        None
                    }
                })?;
            Some(ToolTarget::Query {
                query,
                scope: String::new(),
            })
        }
        _ => None,
    }
}

/// A call's action with its target (v1 workRun `action`),
/// cut to `max` chars so a summary stays one line.
fn call_action(call: &ToolCall, tense: Tense, max: usize) -> Option<String> {
    let activity = tool_activity(call, tense);
    let cut = |text: &str| {
        if text.chars().count() > max {
            let head: String = text.chars().take(max - 1).collect();
            format!("{}…", head.trim_end())
        } else {
            text.to_owned()
        }
    };
    match tool_target(call, &activity)? {
        ToolTarget::Files(paths) => {
            let first = paths.first()?;
            let more = if paths.len() > 1 {
                format!(" and {} more", paths.len() - 1)
            } else {
                String::new()
            };
            Some(format!("{} {}{more}", activity.verb, file_label(first)))
        }
        ToolTarget::Command(command) => Some(format!("{} {}", activity.verb, cut(&command))),
        ToolTarget::Query { query, scope } => {
            let scope = if scope.is_empty() || scope == "the web" {
                String::new()
            } else if scope.contains('*') {
                scope
            } else {
                basename(&scope).to_owned()
            };
            let tail = if scope.is_empty() {
                String::new()
            } else {
                format!(" in {}", cut(&scope))
            };
            Some(format!("{} for {}{tail}", activity.verb, cut(&query)))
        }
    }
}

/// The call in flight, present tense (v1 `liveAction`).
fn live_action(call: &ToolCall) -> String {
    if let Some(named) = call_action(call, Tense::Live, usize::MAX) {
        return named;
    }
    tool_activity(call, Tense::Live).text()
}

/// Settled summary phrases (v1 `toolSummaryPhrases`):
/// counted by category in importance order, reads/edits by
/// distinct file; computer, agent-item and orchestration
/// calls count in their own categories.
fn summary_phrases(tools: &[&ToolCall]) -> Vec<String> {
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    enum Category {
        Edit,
        Command,
        Read,
        ImageRead,
        Search,
        Agent,
        Computer,
        Item,
        ItemWrite,
        Tool,
    }
    let mut counts: std::collections::BTreeMap<Category, usize> = std::collections::BTreeMap::new();
    let mut file_keys: std::collections::BTreeMap<Category, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for call in tools {
        let activity = tool_activity(call, Tense::Settled);
        // v1 order: computer surface, then agent-item,
        // then orchestration as a plain tool.
        let category = if is_computer_call(call) {
            Category::Computer
        } else if let Some(tool) = koko_tool(&call.name, &AGENT_ITEM_TOOLS) {
            if tool.ends_with("_create")
                || tool.ends_with("_append")
                || tool.ends_with("_update")
                || tool.ends_with("_claim")
            {
                Category::ItemWrite
            } else if tool == "notes_search" || tool == "tasks_list" {
                Category::Search
            } else {
                Category::Item
            }
        } else if koko_tool(&call.name, &ORCHESTRATION_TOOLS).is_some() {
            Category::Tool
        } else if activity.image {
            Category::ImageRead
        } else {
            match activity.kind {
                ActivityKind::Command => Category::Command,
                ActivityKind::Edit
                | ActivityKind::Write
                | ActivityKind::Delete
                | ActivityKind::Move => Category::Edit,
                ActivityKind::Read => Category::Read,
                ActivityKind::Search | ActivityKind::List | ActivityKind::Fetch => Category::Search,
                ActivityKind::Delegate => Category::Agent,
                _ => Category::Tool,
            }
        };
        if matches!(
            category,
            Category::Read | Category::ImageRead | Category::Edit
        ) {
            let input = parse_input(&call.input);
            let mut keys = changed_paths(
                &input,
                if activity.kind == ActivityKind::Edit {
                    ChangedFor::Edit
                } else {
                    ChangedFor::Other
                },
            );
            if keys.is_empty()
                && let Some(direct) = input_string(&input, &["file_path", "filePath", "path"])
            {
                keys.push(direct);
            }
            if keys.is_empty() {
                let detail = activity.detail.trim();
                if !detail.is_empty() && detail != "a file" && detail != "an image" {
                    keys = detail
                        .split(", ")
                        .filter(|key| !key.is_empty())
                        .map(str::to_owned)
                        .collect();
                }
            }
            if !keys.is_empty() {
                file_keys.entry(category).or_default().extend(keys);
                continue;
            }
        }
        *counts.entry(category).or_default() += 1;
    }
    for (category, paths) in file_keys {
        *counts.entry(category).or_default() += paths.len();
    }
    let phrase = |category: Category, count: usize| {
        let plural = |one: &str| {
            if count == 1 {
                one.to_owned()
            } else {
                format!("{one}s")
            }
        };
        match category {
            Category::Command => {
                format!("ran {count} {}", plural("command"))
            }
            Category::Edit => format!("edited {count} {}", plural("file")),
            Category::Read => format!("read {count} {}", plural("file")),
            Category::ImageRead => {
                format!("read {count} {}", plural("image"))
            }
            Category::Search => {
                format!("searched {count} {}", plural("time"))
            }
            Category::Agent => {
                format!("delegated {count} {}", plural("task"))
            }
            Category::Computer => {
                format!("used your computer {count} {}", plural("time"))
            }
            Category::Item => {
                if count == 1 {
                    "read 1 note or task".to_owned()
                } else {
                    format!("read {count} notes and tasks")
                }
            }
            Category::ItemWrite => {
                if count == 1 {
                    "changed 1 note or task".to_owned()
                } else {
                    format!("changed {count} notes and tasks")
                }
            }
            Category::Tool => format!("used {count} {}", plural("tool")),
        }
    };
    // BTreeMap order is the enum order = v1 SUMMARY_ORDER.
    counts
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(category, count)| phrase(category, count))
        .collect()
}

/// "Edited 2 files · ran 3 commands" (v1
/// `joinSummaryPhrases`): only the first letter lifted.
fn join_summary_phrases(phrases: &[String]) -> String {
    if phrases.is_empty() {
        return "Used tools".to_owned();
    }
    let text = phrases.join(" · ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => text,
    }
}

/// One run's summary (v1 `runSummary` over tool blocks;
/// runtime-task/thought blocks are not in this fold yet).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunSummary {
    /// Settled work, sentence case; empty while nothing
    /// has finished yet.
    pub label: String,
    /// What is happening now: lower case after a label.
    pub live: Option<String>,
    /// "1 failed" / "1 call failed", counted apart.
    pub failed: Option<String>,
    /// "1 result unknown": calls that never returned.
    pub unknown: Option<String>,
}

fn summary_text(summary: &RunSummary) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if !summary.label.is_empty() {
        parts.push(&summary.label);
    }
    if let Some(live) = &summary.live {
        parts.push(live);
    }
    if let Some(failed) = &summary.failed {
        parts.push(failed);
    }
    if let Some(unknown) = &summary.unknown {
        parts.push(unknown);
    }
    parts.join(" · ")
}

/// Whether the live tail reads "thinking" when nothing
/// is in flight (v1 `waiting`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunWait {
    /// Live turn, newest run, nothing in flight.
    Waiting,
    /// Settled, or work still in flight names itself.
    Settled,
}

/// Summary of a turn's calls: settled counted (a sole
/// repeated action names itself), the newest in flight is
/// the live tail — a queued read/search yields to other
/// work — failures apart. `waiting`: live turn, nothing
/// in flight, tail reads "thinking".
#[must_use]
pub fn run_summary(tools: &[ToolCall], waiting: RunWait) -> RunSummary {
    let settled: Vec<&ToolCall> = tools
        .iter()
        .filter(|call| call.complete && !call.is_error && !call.result_unknown)
        .collect();
    // Result-unknown counts apart from failures (v1 ec7d774):
    // a call that never returned is not a confirmed failure.
    let unknown = tools.iter().filter(|call| call.result_unknown).count();
    let failed = tools
        .iter()
        .filter(|call| call.is_error && !call.result_unknown)
        .count();
    let mut live: Option<String> = None;
    if let Some(newest) = tools.iter().rev().find(|call| !call.complete) {
        let mut call = newest;
        let kind = tool_activity(call, Tense::Live).kind;
        if matches!(kind, ActivityKind::Read | ActivityKind::Search) {
            for other in tools.iter().rev() {
                if other.complete || std::ptr::eq(other, newest) {
                    continue;
                }
                let other_kind = tool_activity(other, Tense::Live).kind;
                if !matches!(other_kind, ActivityKind::Read | ActivityKind::Search) {
                    call = other;
                    break;
                }
            }
        }
        live = Some(live_action(call));
    }
    if live.is_none() && waiting == RunWait::Waiting {
        live = Some("Thinking".to_owned());
    }
    // Settled calls that all did one thing name it in past
    // tense; a count only reads well from two.
    let sole = settled.first().and_then(|first| {
        let action = call_action(first, Tense::Settled, 48)?;
        settled
            .iter()
            .all(|call| call_action(call, Tense::Settled, 48).as_deref() == Some(&action))
            .then_some(action)
    });
    let phrases = match sole {
        Some(action) => vec![action],
        None => summary_phrases(&settled),
    };
    let label = if phrases.is_empty() {
        if live.is_none() && failed == 0 && unknown == 0 && !tools.is_empty() {
            "Used tools".to_owned()
        } else {
            String::new()
        }
    } else {
        join_summary_phrases(&phrases)
    };
    let live = live.map(|live| {
        let mut chars = live.chars();
        match chars.next() {
            Some(first) if !label.is_empty() => {
                first.to_ascii_lowercase().to_string() + chars.as_str()
            }
            Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
            None => live,
        }
    });
    let failed = if failed == 0 {
        None
    } else if !label.is_empty() || live.is_some() {
        Some(format!("{failed} failed"))
    } else {
        Some(format!(
            "{failed} {} failed",
            if failed == 1 { "call" } else { "calls" }
        ))
    };
    RunSummary {
        label,
        live,
        failed,
        unknown: (unknown > 0).then(|| format!("{unknown} result unknown")),
    }
}

/// Work hierarchy (v1 `buildWorkHierarchy`, tool blocks):
/// root indices in order + children by parent call id.
/// Unknown/self/cyclic parents stay at the root.
fn work_hierarchy(
    tools: &[ToolCall],
) -> (Vec<usize>, std::collections::HashMap<String, Vec<usize>>) {
    let ids: std::collections::HashSet<&str> = tools.iter().map(|call| call.id.as_str()).collect();
    let parent_of: std::collections::HashMap<&str, &str> = tools
        .iter()
        .filter(|call| {
            !call.parent_id.is_empty()
                && call.parent_id != call.id
                && ids.contains(call.parent_id.as_str())
        })
        .map(|call| (call.id.as_str(), call.parent_id.as_str()))
        .collect();
    let mut roots = Vec::new();
    let mut children: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    for (at, call) in tools.iter().enumerate() {
        // Cycle walk: revisiting an ancestor roots the call.
        let mut seen: std::collections::HashSet<&str> =
            std::collections::HashSet::from([call.id.as_str()]);
        let mut ancestor = parent_of.get(call.id.as_str()).copied();
        while let Some(id) = ancestor {
            if !seen.insert(id) {
                break;
            }
            ancestor = parent_of.get(id).copied();
        }
        let cyclic = ancestor.is_some();
        match parent_of.get(call.id.as_str()) {
            Some(parent) if !cyclic => {
                children.entry((*parent).to_owned()).or_default().push(at);
            }
            _ => roots.push(at),
        }
    }
    (roots, children)
}

/// Whether anything in the turn is visibly in flight (v1
/// `hasLiveWork`, tool/assistant arms): an incomplete call,
/// or streaming answer text. Runtime tasks and undecided
/// approvals are not in this fold yet.
#[must_use]
pub fn has_live_work(turn: &Turn) -> bool {
    turn.tools.iter().any(|call| !call.complete)
        || (turn.running && !turn.assistant.trim().is_empty())
}

/// A live member row's words (v1 `memberVerb`): tense by
/// state, "Failed to …" for the kinds that name it.
fn member_label(call: &ToolCall) -> String {
    let activity = tool_activity_state(
        call,
        if call.complete {
            Tense::Settled
        } else {
            Tense::Live
        },
        if call.is_error && !call.result_unknown {
            Outcome::Error
        } else {
            Outcome::Ok
        },
    );
    if call.is_error && !call.result_unknown {
        let failed = match activity.kind {
            ActivityKind::Read => Some("Failed to read"),
            ActivityKind::Edit => Some("Failed to edit"),
            ActivityKind::Write => Some("Failed to write"),
            ActivityKind::Command => Some("Failed to run"),
            ActivityKind::Search => Some("Failed to search for"),
            _ => None,
        };
        if let Some(verb) = failed {
            // Search detail already carries its "for".
            let detail = activity
                .detail
                .strip_prefix("for ")
                .unwrap_or(&activity.detail);
            return if detail.is_empty() {
                verb.to_owned()
            } else {
                format!("{verb} {detail}")
            };
        }
    }
    activity.text()
}

/// The saved picture a read result carries (v1
/// `ThreadImagePreview` result arm): stored bytes
/// outside the event log, or inline base64. A Read
/// can outlive its temporary file, so the viewer
/// opens this before asking the daemon for `path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResultImage {
    /// `koko://asset/<hash>` (v1 `mediaSource`).
    Asset(String),
    /// Decoded inline bytes (data URL / base64 part).
    Inline(Vec<u8>),
}

/// A read-of-image member row the viewer can open
/// (v1 WorkRun `FileChip` + `resultImage`): the file
/// as named, plus the one saved result picture when
/// the call settled clean with exactly one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImageRead {
    /// Path as the call named it (daemon image route).
    pub path: String,
    /// Saved result picture, when v1 would use it.
    pub result: Option<ResultImage>,
}

/// Viewer target for one member row, or `None` when
/// the row is not a read of an image (v1: only the
/// image file chip opens the viewer; a failed read
/// still opens by path, its result never counts).
pub(crate) fn image_read(call: &ToolCall) -> Option<ImageRead> {
    let tense = if call.complete {
        Tense::Settled
    } else {
        Tense::Live
    };
    if !tool_activity(call, tense).image {
        return None;
    }
    let input = parse_input(&call.input);
    let path = input_string(&input, &["file_path", "filePath", "path"])
        .or_else(|| location_paths(&input).into_iter().next())
        .or_else(|| input_string(&input, &["title"]).filter(|title| is_image_path(title)))
        .unwrap_or_default();
    let result = if call.is_error {
        None
    } else {
        let sources = response_images(&parse_input(&call.output));
        match sources.as_slice() {
            [only] => classify_result_image(only),
            _ => None,
        }
    };
    if path.is_empty() && result.is_none() {
        return None;
    }
    Some(ImageRead { path, result })
}

/// v1 `imageSource` arms the viewer can paint
/// without a fetch by path: asset and inline.
fn classify_result_image(source: &str) -> Option<ResultImage> {
    if let Some(id) = source.strip_prefix("koko://asset/")
        && !id.is_empty()
        && id.len() <= 80
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Some(ResultImage::Asset(id.to_owned()));
    }
    let rest = source.strip_prefix("data:image/")?;
    let (mime, data) = rest.split_once(";base64,")?;
    if !["png", "jpg", "jpeg", "gif", "webp", "avif"]
        .iter()
        .any(|known| mime.eq_ignore_ascii_case(known))
    {
        return None;
    }
    crate::terminal::base64_decode(data.trim())
        .filter(|bytes| !bytes.is_empty())
        .map(ResultImage::Inline)
}

/// Image mime words v1 `responseImages` accepts.
fn image_mime(value: &str) -> bool {
    value
        .to_ascii_lowercase()
        .strip_prefix("image/")
        .is_some_and(|sub| ["png", "jpg", "jpeg", "gif", "webp", "avif"].contains(&sub))
}

/// Stored-bytes reference (v1 `mediaRef`): the sole
/// `koko_media` key, 64-hex hash, image mime.
fn media_ref_source(value: &serde_json::Value) -> Option<String> {
    let record = value.as_object()?;
    if record.len() != 1 {
        return None;
    }
    let media = record.get("koko_media")?.as_object()?;
    let hash = media.get("hash")?.as_str()?;
    let mime = media.get("mime")?.as_str()?;
    (hash.len() == 64
        && hash
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        && image_mime(mime))
    .then(|| format!("koko://asset/{hash}"))
}

/// Pictures a tool result carries (v1
/// `responseImages`, source strings deduped, depth
/// and count bounded as v1; the Codex
/// `contentItems`/`previewImage` transport unwrap
/// is not ported yet).
fn response_images(output: &serde_json::Value) -> Vec<String> {
    fn visit(value: &serde_json::Value, depth: usize, found: &mut Vec<String>) {
        if depth > 10 || found.len() >= 32 {
            return;
        }
        match value {
            serde_json::Value::Array(items) => {
                for item in items {
                    visit(item, depth + 1, found);
                }
            }
            serde_json::Value::Object(record) => {
                let raw = record
                    .get("source")
                    .and_then(serde_json::Value::as_object)
                    .unwrap_or(record);
                fn text<'a>(fields: &'a Fields, key: &str) -> Option<&'a str> {
                    fields.get(key).and_then(serde_json::Value::as_str)
                }
                let mime = text(raw, "mimeType")
                    .or_else(|| text(raw, "media_type"))
                    .or_else(|| text(raw, "mime"))
                    .unwrap_or_default();
                let stored = [
                    raw.get("data"),
                    raw.get("base64"),
                    record.get("result"),
                    raw.get("url"),
                    record.get("image_url"),
                ]
                .into_iter()
                .flatten()
                .find_map(media_ref_source);
                let kind = text(record, "type").unwrap_or_default();
                let source = if let Some(stored) = stored {
                    Some(stored)
                } else if kind == "image"
                    && let Some(data) = text(raw, "data")
                    && image_mime(mime)
                {
                    Some(format!("data:{mime};base64,{data}"))
                } else if image_mime(mime)
                    && let Some(url) = text(raw, "url")
                {
                    Some(url.to_owned())
                } else if let Some(data) = text(raw, "base64")
                    && let Some(kind) = text(raw, "type")
                    && image_mime(kind)
                {
                    // Claude's Read repeats the picture as
                    // `file: { base64, type }`; same bytes,
                    // same source, shown once.
                    Some(format!("data:{kind};base64,{data}"))
                } else if kind == "image"
                    && text(raw, "type") == Some("url")
                    && let Some(url) = text(raw, "url")
                {
                    Some(url.to_owned())
                } else if kind == "imageGeneration"
                    && let Some(result) = text(record, "result")
                {
                    let format = match text(record, "outputFormat") {
                        Some("jpeg") => "jpeg",
                        Some("webp") => "webp",
                        _ => "png",
                    };
                    Some(format!("data:image/{format};base64,{result}"))
                } else if (kind == "imageView" || kind == "imageGeneration")
                    && let Some(path) = text(record, "path")
                {
                    Some(path.to_owned())
                } else {
                    None
                };
                if let Some(source) = source
                    && !found.contains(&source)
                {
                    found.push(source);
                }
                if media_ref_source(value).is_some() {
                    return;
                }
                for (key, child) in record {
                    if !["data", "result", "base64"].contains(&key.as_str())
                        || child.is_object()
                        || child.is_array()
                    {
                        visit(child, depth + 1, found);
                    }
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    visit(output, 0, &mut found);
    found
}

/// v1 `clockDuration`: "18s", "1m 12s", "2m", "1h 5m", "1h".
#[must_use]
pub fn clock_duration(ms: i64) -> String {
    let secs = (ms.max(0) + 500) / 1000;
    if secs < 60 {
        return format!("{secs}s");
    }
    let mins = secs / 60;
    let rest = secs % 60;
    if mins < 60 {
        return if rest > 0 {
            format!("{mins}m {rest}s")
        } else {
            format!("{mins}m")
        };
    }
    let hours = mins / 60;
    let rest = mins % 60;
    if rest > 0 {
        format!("{hours}h {rest}m")
    } else {
        format!("{hours}h")
    }
}

/// How long an agent may stay silent before the transcript
/// says so (v1 `SILENCE_AFTER_MS`).
pub const SILENCE_AFTER_MS: i64 = 60_000;

/// "No response from Claude for 72 s" / "… for 3 min", or
/// `None` while the silence is still short (v1
/// `silenceNotice`).
#[must_use]
pub fn silence_notice(silent_ms: i64, agent: &str) -> Option<String> {
    if silent_ms < SILENCE_AFTER_MS {
        return None;
    }
    let secs = silent_ms / 1000;
    let text = if secs < 120 {
        format!("{secs} s")
    } else {
        format!("{} min", secs / 60)
    };
    Some(format!("No response from {agent} for {text}"))
}

/// The harness's name in card copy (v1 `agentName`).
#[must_use]
pub fn agent_name(kind: &str) -> &'static str {
    match kind {
        "claude-code" => "Claude",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "pi" | "omp" => "Pi",
        "cursor" => "Cursor",
        "grok-build" => "Grok",
        "muse" => "Muse",
        _ => "the agent",
    }
}

/// CSS ease-in-out, cubic-bezier(0.42, 0, 0.58, 1) (v1
/// MatrixLoader `easeInOut`, same bisection).
fn ease_in_out(x: f64) -> f64 {
    let bez = |t: f64, a: f64, b: f64| {
        3.0 * a * t * (1.0 - t).powi(2) + 3.0 * b * t * t * (1.0 - t) + t.powi(3)
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..20 {
        let mid = f64::midpoint(lo, hi);
        if bez(mid, 0.42, 0.58) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bez(f64::midpoint(lo, hi), 0.0, 1.0)
}

/// Orbit dot opacity at a phase in the 1200ms cycle (v1
/// `pulseOpacity`): rest 22%, full at 15%, rest by 45%.
fn orbit_opacity(phase_ms: f64) -> f64 {
    const REST: f64 = 0.22;
    let phase = phase_ms.rem_euclid(1200.0) / 1200.0;
    if phase < 0.15 {
        REST + (1.0 - REST) * ease_in_out(phase / 0.15)
    } else if phase < 0.45 {
        1.0 - (1.0 - REST) * ease_in_out((phase - 0.15) / 0.3)
    } else {
        REST
    }
}

/// Epoch ms now; the header's fallback before the first
/// poll tick stamps `State::live_epoch_ms`.
fn epoch_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
}

/// Header clock for a row that starts now (live Pal
/// consultation): the reader's local hour/minute, v1
/// `clockTime(new Date())`.
#[must_use]
pub fn clock_now() -> String {
    let local = rune::LocalTime::at(epoch_now_ms());
    let (hour12, suffix) = match local.hour {
        0 => (12, "AM"),
        1..=11 => (local.hour, "AM"),
        12 => (12, "PM"),
        hour => (hour - 12, "PM"),
    };
    format!("{hour12}:{:02} {suffix}", local.minute)
}

// ------------------------------------------------------------ daemon fold

/// Whitespace-collapsed chip label (v1
/// `formatMentionReference`/`threadReferenceLabel`).
fn chip_label(raw: &str, fallback: &str) -> String {
    let label = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if label.is_empty() {
        fallback.to_owned()
    } else {
        label
    }
}

/// One user part as recall text (v1 `partsToDraft`
/// text half): text as-is, chips as their tokens
/// (`@path`, `$name`, `@"label"`, `#42`), a
/// second repository's `#42` as `#42 · repo` and
/// a repeated label from another target as
/// `@"label (2)"`, so a token never silently
/// retargets. `seen` holds (identity, token) for
/// the prompt being rebuilt; the same target
/// reuses its token. Attachments, images, media
/// and system rows contribute no text.
fn prompt_token(part: &serde_json::Value, seen: &mut Vec<(String, String)>) -> String {
    let field = |name: &str| {
        part.get(name)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
    };
    let quoted = |label: &str| {
        format!(
            "@{}",
            serde_json::to_string(label).unwrap_or_else(|_| "\"\"".to_owned())
        )
    };
    let unique = |seen: &mut Vec<(String, String)>, identity: String, label: String| {
        if let Some((_, token)) = seen.iter().find(|(id, _)| *id == identity) {
            return token.clone();
        }
        let mut token = quoted(&label);
        let mut index = 2;
        while seen.iter().any(|(_, used)| *used == token) {
            token = quoted(&format!("{label} ({index})"));
            index += 1;
        }
        seen.push((identity, token.clone()));
        token
    };
    match part.get("type").and_then(serde_json::Value::as_str) {
        Some("text") => field("text").to_owned(),
        Some("file_mention") => format!("@{}", field("path")),
        Some("skill") => format!("${}", field("name")),
        Some("mention") => {
            let label = chip_label(
                if field("display_name").is_empty() {
                    field("name")
                } else {
                    field("display_name")
                },
                "Untitled",
            );
            unique(seen, format!("mention:{}", field("path")), label)
        }
        Some("thread_reference") => {
            let label = chip_label(field("title"), "Untitled thread");
            unique(seen, format!("thread:{}", field("thread_id")), label)
        }
        Some("pull_request_reference") => {
            let number = part
                .get("number")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0);
            let identity = format!("pull:{}/{}#{number}", field("owner"), field("repo"));
            if let Some((_, token)) = seen.iter().find(|(id, _)| *id == identity) {
                return token.clone();
            }
            let mut token = format!("#{number}");
            if seen.iter().any(|(_, used)| *used == token) {
                let repo = chip_label(field("repo"), "");
                token = format!("#{number} \u{00b7} {repo}");
                let mut index = 2;
                while seen.iter().any(|(_, used)| *used == token) {
                    token = format!("#{number} \u{00b7} {repo} ({index})");
                    index += 1;
                }
            }
            seen.push((identity, token.clone()));
            token
        }
        _ => String::new(),
    }
}

/// A positive integer field, as v1 `positiveInt`:
/// only a whole number above zero counts.
#[expect(
    clippy::cast_possible_truncation,
    reason = "range-checked to a positive whole number well inside i64"
)]
fn retry_positive_int(value: Option<&serde_json::Value>) -> Option<i64> {
    let number = value?.as_f64()?;
    (number.fract() == 0.0 && number > 0.0 && number <= 9.0e15).then_some(number as i64)
}

/// The countdown fields a retry notice carries
/// (v1 `retryFields`): Claude Code's ride under
/// `api_retry`, a daemon-written retry's under
/// `retry`, either way the harness's own names;
/// the outer record is the fallback. Only fields
/// actually reported are used.
#[expect(
    clippy::cast_possible_truncation,
    reason = "delay clamped to 9e15 ms, well inside i64"
)]
fn retry_fields(data: Option<&serde_json::Value>) -> (Option<i64>, Option<i64>, Option<i64>) {
    fn record(value: Option<&serde_json::Value>) -> Option<&serde_json::Value> {
        value.filter(|v| v.is_object())
    }
    let inner = record(data.and_then(|d| d.get("api_retry")))
        .or_else(|| record(data.and_then(|d| d.get("retry"))))
        .or_else(|| record(data));
    let delay = inner
        .and_then(|d| d.get("retry_delay_ms"))
        .and_then(serde_json::Value::as_f64)
        .filter(|delay| delay.is_finite() && *delay >= 0.0)
        .map(|delay| delay.round().min(9.0e15) as i64);
    (
        delay,
        retry_positive_int(inner.and_then(|d| d.get("attempt"))),
        retry_positive_int(inner.and_then(|d| d.get("max_retries"))),
    )
}

/// Clear a turn's whole retry row, countdown
/// fields included, so no stale wait outlives it.
fn clear_retry(turn: &mut Turn) {
    turn.retry_notice.clear();
    turn.retry_turn_id.clear();
    turn.retry_at_ms = 0;
    turn.retry_delay_ms = None;
    turn.retry_attempt = None;
    turn.retry_max = None;
    turn.retry_shown.clear();
}

/// Drop a turn's provider retry row once the retry
/// has landed (v1 `clearRetryNotices`, 4dcaca7):
/// root output in the row's own turn clears it,
/// output in another turn or from a subagent
/// never does. An unattributed entry (no turn id
/// on either side) counts as the same turn, as
/// the fold has only the last turn to attach to.
fn clear_retry_notice(turns: &mut [Turn], entry: &serde_json::Value) {
    let root = entry
        .get("origin")
        .and_then(|origin| origin.get("kind"))
        .and_then(serde_json::Value::as_str)
        .is_none_or(|kind| kind == "root");
    if !root {
        return;
    }
    let turn_id = entry
        .get("turn_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let last = turns.len().saturating_sub(1);
    for (idx, turn) in turns.iter_mut().enumerate() {
        if !turn.retry_notice.is_empty()
            && (turn.retry_turn_id == turn_id
                || (turn_id.is_empty() && idx == last)
                || (turn.retry_turn_id.is_empty() && idx == last))
        {
            clear_retry(turn);
        }
    }
}

/// Folds `threads.get` transcript entries (fakedaemon/v1
/// shapes: user message parts, assistant text/parts,
/// turn_summary) into turns. Unknown roles/parts are skipped,
/// never fatal; tool parts become work members.
#[must_use]
pub fn fold_entries(entries: &[serde_json::Value]) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    for entry in entries {
        let role = entry.get("role").and_then(serde_json::Value::as_str);
        let at_raw = entry.get("at").and_then(serde_json::Value::as_str);
        let at = clock(at_raw);
        let at_ms = at_raw.map_or(0, epoch_ms);
        // Find jump identity (v1 `FindTarget.seq`).
        let seq = entry
            .get("seq")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        match role {
            Some("user") => {
                let mut text = String::new();
                let mut prompt = String::new();
                let mut prompt_seen: Vec<(String, String)> = Vec::new();
                let mut attachment = false;
                let mut user_parts: Vec<serde_json::Value> = Vec::new();
                if let Some(parts) = entry
                    .get("message")
                    .and_then(|m| m.get("parts"))
                    .and_then(serde_json::Value::as_array)
                {
                    user_parts.clone_from(parts);
                    for part in parts {
                        // Recall text (v1 `partsToDraft`):
                        // chips rebuild as their tokens,
                        // parts Koko added itself
                        // (system rows, forwarded or
                        // delegated results) stay out.
                        prompt.push_str(&prompt_token(part, &mut prompt_seen));
                        match part.get("type").and_then(serde_json::Value::as_str) {
                            Some("text") => {
                                if let Some(s) =
                                    part.get("text").and_then(serde_json::Value::as_str)
                                {
                                    if !text.is_empty() {
                                        text.push('\n');
                                    }
                                    text.push_str(s);
                                }
                            }
                            Some("image") => attachment = true,
                            _ => {}
                        }
                    }
                }
                turns.push(Turn {
                    user: text,
                    prompt,
                    user_parts,
                    user_at: at,
                    attachment,
                    user_seq: seq,
                    id: entry
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    // Projection flag when the daemon carries
                    // one; the live `message_steered` event is
                    // the other source (State::steered_ids).
                    steered: entry
                        .get("steered")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    // #111: the mode this turn ran in (v1
                    // entryToBlock interactionMode); absent
                    // on pre-#111 entries reads default.
                    interaction_mode: entry
                        .get("interaction_mode")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    pal_mentions: crate::pal_consult::mentions_of(entry),
                    started_ms: at_ms,
                    last_ms: at_ms,
                    ..Turn::default()
                });
            }
            Some("assistant") => {
                // First root output after a retry row
                // means the retry landed (4dcaca7).
                clear_retry_notice(&mut turns, entry);
                if turns
                    .last()
                    .is_none_or(|t| !t.assistant.is_empty() || t.end)
                {
                    // Response after a settled segment is a
                    // continuation (late report), not a rewrite
                    // of the settled answer (93f0ef2).
                    let continuation = turns.last().is_some_and(|t| t.end);
                    turns.push(Turn {
                        continuation,
                        ..Turn::default()
                    });
                }
                let Some(turn) = turns.last_mut() else {
                    continue;
                };
                if turn.turn_id.is_empty()
                    && let Some(turn_id) = entry.get("turn_id").and_then(serde_json::Value::as_str)
                {
                    turn.turn_id = turn_id.to_owned();
                }
                if turn.assistant_seq == 0 {
                    turn.assistant_seq = seq;
                }
                // The latest assistant entry is the answer
                // a pin/mention names (v1 answer
                // `messageId` = entry `id`).
                if let Some(id) = entry
                    .get("id")
                    .and_then(serde_json::Value::as_str)
                    .filter(|id| !id.is_empty())
                {
                    turn.assistant_id = id.to_owned();
                }
                if turn.started_ms == 0 {
                    turn.started_ms = at_ms;
                }
                turn.last_ms = turn.last_ms.max(at_ms);
                if let Some(text) = entry.get("text").and_then(serde_json::Value::as_str) {
                    turn.assistant = text.to_owned();
                    if let Some(plan) = parse_checklist_text(text) {
                        turn.plan = plan;
                    }
                }
                if let Some(parts) = entry.get("parts").and_then(serde_json::Value::as_array) {
                    for part in parts {
                        match part.get("type").and_then(serde_json::Value::as_str) {
                            Some("text") => {
                                if let Some(s) =
                                    part.get("text").and_then(serde_json::Value::as_str)
                                {
                                    if !turn.assistant.is_empty() {
                                        turn.assistant.push_str("\n\n");
                                    }
                                    turn.assistant.push_str(s);
                                }
                            }
                            Some("tool_call" | "tool") => {
                                if let (Some(name), Some(input)) = (
                                    part.get("name").and_then(serde_json::Value::as_str),
                                    part.get("input"),
                                ) && let Some(plan) = parse_plan(name, input)
                                {
                                    turn.plan = plan;
                                }
                                let name = part
                                    .get("title")
                                    .or_else(|| part.get("name"))
                                    .and_then(serde_json::Value::as_str)
                                    .unwrap_or("Tool call");
                                turn.tools.push(ToolCall {
                                    label: name.to_owned(),
                                    command: part.get("kind").and_then(serde_json::Value::as_str)
                                        == Some("command"),
                                    diff: part
                                        .get("diff")
                                        .and_then(serde_json::Value::as_str)
                                        .map(str::to_owned),
                                    name: part
                                        .get("name")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    input: part
                                        .get("input")
                                        .map(serde_json::Value::to_string)
                                        .unwrap_or_default(),
                                    complete: part
                                        .get("complete")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(true),
                                    is_error: part
                                        .get("is_error")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(false),
                                    result_unknown: part
                                        .get("result_unknown")
                                        .and_then(serde_json::Value::as_bool)
                                        .unwrap_or(false),
                                    id: part
                                        .get("id")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    parent_id: part
                                        .get("parent_id")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or_default()
                                        .to_owned(),
                                    output: part
                                        .get("output")
                                        .map(serde_json::Value::to_string)
                                        .unwrap_or_default(),
                                });
                            }
                            _ => {}
                        }
                    }
                }
                // Segment still streaming = running; only the
                // latest turn paints it live (cf90a56).
                turn.running = entry
                    .get("complete")
                    .and_then(serde_json::Value::as_bool)
                    .is_some_and(|complete| !complete);
                turn.at = at;
            }
            Some("tool_call") => {
                clear_retry_notice(&mut turns, entry);
                // Real v1 projection: {role:"tool_call",
                // call:{id,name,input}} as its own entry.
                if turns.is_empty() || turns.last().is_some_and(|t| t.end) {
                    let continuation = turns.last().is_some_and(|t| t.end);
                    turns.push(Turn {
                        continuation,
                        ..Turn::default()
                    });
                }
                let Some(turn) = turns.last_mut() else {
                    continue;
                };
                if turn.started_ms == 0 {
                    turn.started_ms = at_ms;
                }
                turn.last_ms = turn.last_ms.max(at_ms);
                let call = entry.get("call").unwrap_or(&serde_json::Value::Null);
                let name = call
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("Tool call");
                if let Some(input) = call.get("input")
                    && let Some(plan) = parse_plan(name, input)
                {
                    turn.plan = plan;
                }
                turn.tools.push(ToolCall {
                    label: name.to_owned(),
                    command: matches!(name, "Bash" | "bash" | "exec" | "shell"),
                    diff: None,
                    name: name.to_owned(),
                    input: call
                        .get("input")
                        .map(serde_json::Value::to_string)
                        .unwrap_or_default(),
                    complete: entry
                        .get("complete")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(true),
                    is_error: entry
                        .get("is_error")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    // Absent on ordinary results and older
                    // daemons; a later real result replaces
                    // the mark in the next projection fold.
                    result_unknown: entry
                        .get("result_unknown")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    id: call
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    parent_id: call
                        .get("parent_id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    output: entry
                        .get("output")
                        .map(serde_json::Value::to_string)
                        .unwrap_or_default(),
                });
            }
            Some("notice") => {
                // Provider retry row (v1 notice block
                // `data.kind == "provider_retry"`):
                // repeats merge into the standing row
                // showing the latest attempt (the
                // projection merges consecutive ones;
                // a page boundary can split them, so
                // the fold merges again). Other
                // notice kinds keep their existing
                // Rune handling (dropped here).
                let kind = entry
                    .pointer("/data/kind")
                    .and_then(serde_json::Value::as_str);
                if kind == Some("provider_retry")
                    && let Some(text) = entry.get("text").and_then(serde_json::Value::as_str)
                    && !text.is_empty()
                {
                    if turns.is_empty() {
                        turns.push(Turn::default());
                    }
                    if let Some(turn) = turns.last_mut() {
                        turn.retry_notice = text.to_owned();
                        turn.retry_at_ms = at_ms;
                        (turn.retry_delay_ms, turn.retry_attempt, turn.retry_max) =
                            retry_fields(entry.get("data"));
                        turn.retry_shown.clear();
                        turn.retry_turn_id = entry
                            .get("turn_id")
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                            .to_owned();
                        turn.last_ms = turn.last_ms.max(at_ms);
                    }
                }
                // An error notice carries its problem (v1
                // notice block); it only names the failure
                // when no summary does, so a retry notice
                // that later lands never paints stale —
                // the row paints only on a failed turn.
                if entry.get("level").and_then(serde_json::Value::as_str) == Some("error")
                    && let Some(turn) = turns.last_mut()
                    && turn.failure.is_none()
                {
                    turn.failure = TurnFailure::parse(entry, "text");
                }
            }
            Some("pal_consultation") => {
                // fcd3d08: a tagged Pal's answer rides the
                // turn whose prompt named it.
                let consultation = crate::pal_consult::from_entry(entry, &at);
                crate::pal_consult::attach(&mut turns, consultation);
            }
            Some("turn_summary") => {
                if let Some(turn) = turns.last_mut() {
                    turn.end = true;
                    turn.running = false;
                    let stop = entry.get("stop_reason").and_then(serde_json::Value::as_str);
                    turn.failed = stop == Some("error");
                    // A clean turn end clears the retry
                    // row; a failed turn keeps it beside
                    // the failure (4dcaca7).
                    if !turn.failed {
                        clear_retry(turn);
                    }
                    if turn.failed
                        && let Some(failure) = TurnFailure::parse(entry, "error")
                    {
                        turn.failure = Some(failure);
                    }
                    turn.stopped = stop == Some("interrupted");
                    turn.last_ms = turn.last_ms.max(at_ms);
                    if !turn.tools.is_empty() {
                        let duration = entry
                            .get("duration_ms")
                            .and_then(serde_json::Value::as_i64)
                            .unwrap_or(0);
                        turn.worked = format!("Worked for {}", clock_duration(duration));
                        turn.work_summary = work_summary(&turn.tools);
                    }
                }
            }
            _ => {}
        }
    }
    turns
}

fn work_summary(tools: &[ToolCall]) -> String {
    // Named calls read as the v1 run summary (sole action,
    // distinct-file phrases); title-only parts keep the
    // counted fallback their shape can support.
    if tools.iter().all(|tool| !tool.name.is_empty()) {
        let summary = run_summary(tools, RunWait::Settled);
        // The unknown segment rides the settled summary too
        // (v1 collapsed work line), even with no settled label.
        let text = match (&summary.label, &summary.unknown) {
            (label, Some(unknown)) if !label.is_empty() => format!("{label} · {unknown}"),
            (_, Some(unknown)) => unknown.clone(),
            (label, None) => label.clone(),
        };
        if !text.is_empty() {
            return text;
        }
    }
    let edits = tools.iter().filter(|t| !t.command).count();
    let commands = tools.iter().filter(|t| t.command).count();
    let mut parts = Vec::new();
    if edits > 0 {
        parts.push(format!(
            "Edited {edits} file{}",
            if edits == 1 { "" } else { "s" }
        ));
    }
    if commands > 0 {
        parts.push(format!(
            "ran {commands} command{}",
            if commands == 1 { "" } else { "s" }
        ));
    }
    parts.join(" · ")
}

/// ISO-8601 stamp -> epoch ms (v1 `Date.parse` for the
/// shapes the daemon sends: `YYYY-MM-DDTHH:MM:SS(.fff)?`
/// with `Z` or a `±HH:MM` offset). 0 when unparseable, so
/// elapsed/silence read as unknown, never invented.
fn epoch_ms(at: &str) -> i64 {
    let Some((date, time)) = at.split_once('T') else {
        return 0;
    };
    let mut date_parts = date.split('-');
    let (Some(year), Some(month), Some(day)) = (
        date_parts.next().and_then(|v| v.parse::<i64>().ok()),
        date_parts.next().and_then(|v| v.parse::<i64>().ok()),
        date_parts.next().and_then(|v| v.parse::<i64>().ok()),
    ) else {
        return 0;
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 0;
    }
    // Offset suffix: Z, or ±HH:MM after the seconds.
    let (time, offset_ms) = if let Some(time) = time.strip_suffix('Z') {
        (time, 0)
    } else if let Some(at) = time.rfind(['+', '-']) {
        let (time, offset) = time.split_at(at);
        let sign = if offset.starts_with('-') { -1 } else { 1 };
        let mut parts = offset[1..].split(':');
        let hours = parts.next().and_then(|v| v.parse::<i64>().ok());
        let mins = parts.next().and_then(|v| v.parse::<i64>().ok());
        match (hours, mins) {
            (Some(hours), Some(mins)) => (time, sign * (hours * 60 + mins) * 60_000),
            _ => return 0,
        }
    } else {
        (time, 0)
    };
    let (time, frac_ms) = match time.split_once('.') {
        Some((time, frac)) => {
            let digits: String = frac.chars().take_while(char::is_ascii_digit).collect();
            let ms = format!("{digits:0<3}")
                .get(..3)
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            (time, ms)
        }
        None => (time, 0),
    };
    let mut time_parts = time.split(':');
    let (Some(hour), Some(min), Some(sec)) = (
        time_parts.next().and_then(|v| v.parse::<i64>().ok()),
        time_parts.next().and_then(|v| v.parse::<i64>().ok()),
        time_parts.next().and_then(|v| v.parse::<i64>().ok()),
    ) else {
        return 0;
    };
    if hour > 23 || min > 59 || sec > 60 {
        return 0;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    ((days * 24 + hour) * 60 + min) * 60_000 + sec * 1000 + frac_ms - offset_ms
}

/// ISO timestamp -> footer clock (v1 `clockTime`):
/// the instant on the reader's clock, hour numeric +
/// 2-digit minute. The OS zone (DST included) comes
/// from Rune's `LocalTime`; seeded scene turns carry
/// their clock words as literals, so snaps do not
/// move. Unparseable paints empty, as v1's NaN guard.
fn clock(at: Option<&str>) -> String {
    let Some(at) = at else {
        return String::new();
    };
    let secs = epoch_ms(at) / 1000;
    let offset = rune::LocalTime::at(secs.saturating_mul(1000)).offset;
    clock_at(Some(at), offset)
}

/// [`clock`] at a fixed offset east of UTC, for tests
/// that pin a zone instead of reading the host's.
fn clock_at(at: Option<&str>, offset: i32) -> String {
    let Some(at) = at else {
        return String::new();
    };
    // Shape + range guard: `epoch_ms` folds anything
    // unreadable to 0, which must paint empty, not
    // the epoch's clock.
    let bytes = at.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T' {
        return String::new();
    }
    let num = |range: std::ops::Range<usize>| {
        at.get(range)
            .filter(|part| part.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|part| part.parse::<i64>().ok())
    };
    let (Some(month), Some(day), Some(hour), Some(minute)) =
        (num(5..7), num(8..10), num(11..13), num(14..16))
    else {
        return String::new();
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return String::new();
    }
    let secs = epoch_ms(at) / 1000;
    let local = rune::LocalTime::at_offset(secs.saturating_mul(1000), offset);
    let (hour12, suffix) = match local.hour {
        0 => (12, "AM"),
        1..=11 => (local.hour, "AM"),
        12 => (12, "PM"),
        hour => (hour - 12, "PM"),
    };
    format!("{hour12}:{:02} {suffix}", local.minute)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inline_runs_parse_code_bold_italic_link_strike() {
        let t = Tokens::of(crate::Mode::Light);
        let (plain, spans, strikes) =
            parse_inline("a `code` **bold** *it* ~~gone~~ [notes](https://x)", t);
        assert_eq!(plain, "a code bold it gone notes");
        assert_eq!(spans.len(), 4);
        assert!(spans[0].mono);
        // v1 CODE.size / inlineCodePaddingX at 4dcaca7.
        assert_eq!(spans[0].size, Some(13.0));
        assert_eq!(spans[0].bg_pad, 5.6);
        assert_eq!(spans[1].weight, Some(700.0));
        assert!(spans[2].italic);
        assert!(spans[3].underline.is_some());
        assert_eq!(strikes.len(), 1);
    }

    #[test]
    fn fence_palette_follows_theme_like_v1() {
        // Light keeps the measured seeded-fence hues;
        // dark takes the Primer dark slots instead of
        // painting light hues on the dark code bg.
        assert_eq!(
            fence_palette(Tokens::of(crate::Mode::Light)),
            (
                hue(0x00D7_3A49),
                hue(0x0003_26A5),
                hue(0x006F_42C1),
                hue(0x0000_5CC5)
            )
        );
        assert_eq!(
            fence_palette(Tokens::of(crate::Mode::Dark)),
            (
                hue(0x00FF_7B72),
                hue(0x00A5_D6FF),
                hue(0x00D2_A8FF),
                hue(0x0079_C0FF)
            )
        );
    }

    #[test]
    fn majority_rtl_follows_most_words_like_v1() {
        // v1 textDirection.test.ts at 9f61367, verbatim cases:
        // opens with an English term, mostly Arabic/Hebrew.
        assert!(majority_rtl(
            "React هو مكتبة لبناء واجهات المستخدم التفاعلية"
        ));
        assert!(majority_rtl("האם כדאי להשתמש ב React כאן"));
        assert!(majority_rtl("مرحبا بالعالم\n\n"));
        assert!(majority_rtl("שלום עולם\n"));
        // Mostly English with an Arabic term: LTR, as today.
        assert!(!majority_rtl("The word مرحبا means hello in Arabic"));
        assert!(!majority_rtl("Ship it on Friday"));
        // Code, URLs, link targets, display math do not count.
        assert!(majority_rtl(
            "هل تريد تشغيل `npm run build --workspace=desktop` الآن"
        ));
        assert!(majority_rtl(
            "ראה https://example.com/some/long/english/path בבקשה"
        ));
        assert!(majority_rtl("[הקישור](https://example.com/english) כאן"));
        assert!(majority_rtl("مرحبا بالعالم $$\\frac{english}{words}$$ الآن"));
        // Fenced code does not count, either direction; a
        // tilde fence and an unclosed fence still fence.
        let code = "const message = buildTheWholeEnglishSentence();\nreturn message;";
        assert!(majority_rtl(&format!(
            "مرحبا بالعالم\n\n```ts\n{code}\n```"
        )));
        assert!(majority_rtl(&format!(
            "שלום עולם\n\n~~~text some english words here\n{code}\n~~~"
        )));
        assert!(majority_rtl(&format!("مرحبا بالعالم\n\n```\n{code}")));
        assert!(!majority_rtl(
            "Ship it on Friday\n\n```\nمرحبا بالعالم مرحبا بالعالم\n```"
        ));
        // No letters, or an even split, decides nothing.
        assert!(!majority_rtl(""));
        assert!(!majority_rtl("123 · 2026-12-21"));
        assert!(!majority_rtl("ab אב"));
        assert!(!majority_rtl(&format!("```\n{code}\n```")));
    }

    #[test]
    fn seed_rtl_paragraphs_classify_arabic_hebrew_latin() {
        let turns = seed_rtl();
        let paras: Vec<bool> = turns[0].assistant.split("\n\n").map(majority_rtl).collect();
        assert_eq!(paras, [true, true, false, true]);
    }

    #[test]
    fn blocks_parse_heading_list_table_code_quote() {
        let blocks = parse_blocks(
            "## Head\n\npara\n\n- one\n- two\n\n> quoted\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```",
        );
        assert_eq!(blocks.len(), 6);
        assert!(matches!(
            blocks[0],
            Block::Heading { level: 2, ref text } if text == "Head"
        ));
        assert!(matches!(blocks[2], Block::List { start: None, ref items } if items.len() == 2));
        assert!(matches!(blocks[4], Block::Table { ref rows, .. } if rows.len() == 2));
        assert!(matches!(blocks[5], Block::Code { ref lang, .. } if lang == "rust"));
    }

    #[test]
    fn fences_lift_like_v1() {
        // Tilde fences lift like backtick ones (they
        // used to paint as joined prose).
        let blocks = parse_blocks("~~~rust\nfn main() {}\n~~~");
        assert!(matches!(
            blocks[..],
            [Block::Code { ref lang, ref body }]
                if lang == "rust" && body == "fn main() {}"
        ));
        // A longer opener holds shorter fence lines,
        // and an info-carrying line never closes.
        let blocks = parse_blocks("````md\n```rust\nx\n```\n````\n\nafter");
        assert!(matches!(
            blocks[..],
            [Block::Code { ref lang, ref body }, Block::Para(ref tail)]
                if lang == "md" && body == "```rust\nx\n```" && tail == "after"
        ));
        // Backtick in the info string is inline code,
        // not a fence swallowing the rest.
        let blocks = parse_blocks("```code``` inline\n\nnext");
        assert!(matches!(blocks[..], [Block::Para(_), Block::Para(_)]));
        // Tilde info may hold backticks; the body sheds
        // the opener's indent; unclosed runs to the end.
        let blocks = parse_blocks("  ~~~a `b`\n  x\n   y");
        assert!(matches!(
            blocks[..],
            [Block::Code { ref lang, ref body }]
                if lang == "a `b`" && body == "x\n y"
        ));
        // Four leading spaces is no fence opener.
        let blocks = parse_blocks("    ```rust\nx");
        assert!(matches!(blocks[..], [Block::Para(_)]));
    }

    #[test]
    fn heading_levels_size_like_v1() {
        // Every ATX level lifts (### used to paint its
        // hashes as prose), closing hashes strip, and
        // non-headings stay prose.
        let blocks = parse_blocks(
            "# One\n\n### Three ##\n\n###### Six\n\n#5 bolt\n\n####### seven\n\nC# notes",
        );
        assert!(matches!(
            blocks[..],
            [
                Block::Heading { level: 1, ref text },
                Block::Heading { level: 3, .. },
                Block::Heading { level: 6, .. },
                Block::Para(_),
                Block::Para(_),
                Block::Para(_),
            ] if text == "One"
        ));
        assert_eq!(atx_heading("### Three ##"), Some((3, "Three")));
        assert_eq!(atx_heading("#"), Some((1, "")));
        assert_eq!(atx_heading("## C#"), Some((2, "C#")));
        // v1 HEADING_SCALE over the 14px chat text.
        for (level, want) in [24.5, 21.7, 18.9, 16.8, 15.4, 14.0].into_iter().enumerate() {
            let level = u8::try_from(level + 1).expect("1-6 fits");
            assert!((heading_size(level) - want).abs() < 0.01, "h{level}");
        }
    }

    #[test]
    fn setext_headings_lift_like_v1() {
        // `=` underlines level 1, `-` level 2 (even a
        // multi-line title); a lone `---` with no
        // paragraph above stays a rule, a lone `===`
        // stays prose, and a 4-space indent is no
        // underline (v1 allows at most 3).
        let blocks = parse_blocks("Title\n===\n\nSub\ntitle\n---\n\n---\n\n===\n\nDeep\n    ===");
        assert!(matches!(
            blocks[..],
            [
                Block::Heading { level: 1, ref text },
                Block::Heading {
                    level: 2,
                    text: ref sub,
                },
                Block::Rule,
                Block::Para(ref lone),
                Block::Para(ref deep),
            ] if text == "Title"
                && sub == "Sub title"
                && lone == "==="
                && deep == "Deep ==="
        ));
        assert_eq!(setext_level("  --  "), Some(2));
        assert_eq!(setext_level("- -"), None);
    }

    #[test]
    fn thematic_breaks_lift_like_v1() {
        // v1 THEMATIC_BREAK: 3+ of one marker, spaces
        // between, up to 3 leading spaces — `___`,
        // `- - -`, `* * *`, `----` are rules, not prose
        // or list items; two markers, mixed markers, or
        // a 4-space indent stay prose, and a spaced
        // break under paragraph text interrupts it
        // instead of claiming it as a setext heading.
        let blocks = parse_blocks(
            "___\n\n- - -\n\n* * *\n\n----\n\n--\n\n-*- \n\n    ---\n\nwords\n- - -\n\n- item\n- - -",
        );
        assert!(matches!(
            blocks[..],
            [
                Block::Rule,
                Block::Rule,
                Block::Rule,
                Block::Rule,
                Block::Para(_),
                Block::Para(_),
                Block::Para(_),
                Block::Para(ref words),
                Block::Rule,
                Block::List { ref items, .. },
                Block::Rule,
            ] if words == "words" && items == &["item"]
        ));
        assert!(thematic_break("  _ _ _  "));
        assert!(!thematic_break("___x"));
        assert!(!thematic_break("\t---"));
    }

    #[test]
    fn table_aligns_escaped_pipes_and_padding() {
        // Delimiter colons set alignment, `\|` stays in
        // its cell, short rows pad and extra cells drop.
        let blocks = parse_blocks(
            "| Name | Mid | Num |\n| :--- | :---: | ---: |\n| a \\| b | x | 1 | extra |\n| y |",
        );
        assert!(matches!(
            blocks[..],
            [Block::Table { ref rows, ref aligns }]
                if aligns == &[TableAlign::Left, TableAlign::Center, TableAlign::Right]
                    && rows == &[
                        vec!["Name", "Mid", "Num"],
                        vec!["a | b", "x", "1"],
                        vec!["y", "", ""],
                    ]
        ));
        // A body row holding `---` is data, and a
        // delimiter-shaped row past second place stays.
        let blocks = parse_blocks("| A | B |\n| --- | --- |\n| --- | z |");
        assert!(matches!(
            blocks[..],
            [Block::Table { ref rows, .. }] if rows.len() == 2 && rows[1][0] == "---"
        ));
        // No delimiter: every row kept, padded to widest.
        let blocks = parse_blocks("| A | B | C |\n| 1 | 2 |");
        assert!(matches!(
            blocks[..],
            [Block::Table { ref rows, ref aligns }]
                if rows[1].len() == 3 && aligns.iter().all(|a| *a == TableAlign::Left)
        ));
    }

    #[test]
    fn suggestion_fence_tag_title_and_lines() {
        // v1 parseSuggestionTag: first token only,
        // case-insensitive, range kept as written.
        assert_eq!(suggestion_range("suggestion"), Some(None));
        assert_eq!(
            suggestion_range("Suggestion:12-14 extra"),
            Some(Some("12-14".to_owned()))
        );
        assert_eq!(suggestion_range("suggestion:"), Some(None));
        assert_eq!(suggestion_range("suggestionx"), None);
        assert_eq!(suggestion_range("rust"), None);
        assert_eq!(suggestion_title(None), "Suggested change");
        assert_eq!(suggestion_title(Some("12-14")), "Suggested change (12-14)");
        assert_eq!(suggestion_lines("a\n\nb"), ["+ a", "+ ", "+ b"]);
        assert_eq!(suggestion_lines(""), ["+ "]);
        // The fence reaches block parsing with its tag.
        let blocks = parse_blocks("```suggestion:3-5\nnew line\n```");
        assert!(matches!(
            blocks[..],
            [Block::Code { ref lang, ref body }]
                if lang == "suggestion:3-5" && body == "new line"
        ));
    }

    #[test]
    fn details_blocks_parse_summary_body_and_open() {
        // Closed by default; summary tags strip and
        // entities decode one pass, body re-parses.
        let blocks = parse_blocks(
            "before\n\n<details>\n<summary>Why <b>this</b> &amp;quot;works&quot;</summary>\n\nBody *text*.\n\n</details>\n\nafter",
        );
        assert!(matches!(
            blocks[..],
            [
                Block::Para(_),
                Block::Details {
                    ref summary,
                    ref body,
                    open: false
                },
                Block::Para(_)
            ] if summary == "Why this &quot;works\"" && body == "Body *text*."
        ));
        // `open` attribute, no summary reads "Details",
        // same-line close, tail stays prose.
        let blocks = parse_blocks("<details open><summary></summary>inner</details> tail");
        assert!(matches!(
            blocks[..],
            [
                Block::Details {
                    ref summary,
                    ref body,
                    open: true
                },
                Block::Para(ref tail)
            ] if summary == "Details" && body == "inner" && tail == "tail"
        ));
        // Nested details deepen; a literal close inside
        // a fence does not end the block.
        let blocks = parse_blocks(
            "<details>\n<summary>Outer</summary>\n<details><summary>Inner</summary>x</details>\n```\n</details>\n```\n</details>",
        );
        assert!(matches!(
            blocks[..],
            [Block::Details { ref body, .. }]
                if body.contains("<summary>Inner</summary>") && body.contains("```")
        ));
        // Unclosed stays prose (streaming), and a
        // lookalike tag is not a disclosure.
        let blocks = parse_blocks("<details>\n<summary>Later</summary>\nstill typing");
        assert!(blocks.iter().all(|b| matches!(b, Block::Para(_))));
        assert!(details_open_tag("<detailsx>").is_none());
        assert!(details_open_tag("    <details>").is_none());
        assert!(!details_is_open(" data-opened=\"1\""));
        assert!(details_is_open(" open=\"\""));
    }

    #[test]
    fn preview_details_toggle_shares_reader_state() {
        // Preview surfaces (dock markdown, PR bodies, Pal
        // consult) render through `markdown_el` with the
        // shared reader state, so a stored toggle wins
        // over the `open` default there exactly as in
        // the transcript (v1 same `DetailsBlock`).
        let src = "<details>\n<summary>More</summary>\n\nHidden body.\n\n</details>";
        let key = details_key("More", "Hidden body.");
        let mut state = DetailsOpen::new();
        assert!(!details_expanded(Some(&state), &key, false));
        state.insert(key.clone(), true);
        assert!(details_expanded(Some(&state), &key, false));
        state.insert(key, false);
        assert!(!details_expanded(
            Some(&state),
            &details_key("More", "Hidden body."),
            true
        ));
        // The preview entry point builds with that state
        // (closed, open-default, and reader-opened).
        let t = Tokens::of(crate::Mode::Light);
        let (wrap, expanded, collapsed, copied) = (
            CodeWrap::new(),
            CodeWrap::new(),
            CodeWrap::new(),
            CopiedAt::new(),
        );
        let _ = markdown_el(
            "preview",
            src,
            t,
            &ReaderState {
                details: &state,
                wrap: &wrap,
                expanded: &expanded,
                diff_collapsed: &collapsed,
                copied: &copied,
            },
        );
        state.insert(details_key("More", "Hidden body."), true);
        let _ = markdown_el(
            "preview",
            src,
            t,
            &ReaderState {
                details: &state,
                wrap: &wrap,
                expanded: &expanded,
                diff_collapsed: &collapsed,
                copied: &copied,
            },
        );
    }

    #[test]
    fn preview_copy_flash_shares_reader_state() {
        // Preview surfaces render through `markdown_el`
        // with the shared copy-flash stamps, so a code
        // fence copied there paints its green check for
        // the hold and then the copy glyph again (v1
        // `CopyAction`, same fence as the transcript).
        // The press already stamped the shared state;
        // before r85 preview paint never read it.
        let src = "```rust\nlet x = 1;\n```";
        let key = format!("copy:{}", code_key("rust", "let x = 1;"));
        let mut copied = CopiedAt::new();
        assert!(!is_copied(Some(&copied), &key));
        copied.insert(key.clone(), (epoch_now_ms(), COPIED_FLASH_MS));
        assert!(is_copied(Some(&copied), &key));
        assert!(!is_copied(Some(&copied), "copy:other"));
        // The preview entry point builds flashed and
        // at rest; an expired stamp reads unflashed.
        let t = Tokens::of(crate::Mode::Light);
        let (details, wrap, expanded, collapsed) = (
            DetailsOpen::new(),
            CodeWrap::new(),
            CodeWrap::new(),
            CodeWrap::new(),
        );
        let reader = ReaderState {
            details: &details,
            wrap: &wrap,
            expanded: &expanded,
            diff_collapsed: &collapsed,
            copied: &copied,
        };
        let _ = markdown_el("preview", src, t, &reader);
        copied.insert(
            key.clone(),
            (epoch_now_ms() - COPIED_FLASH_MS, COPIED_FLASH_MS),
        );
        assert!(!is_copied(Some(&copied), &key));
        let reader = ReaderState {
            details: &details,
            wrap: &wrap,
            expanded: &expanded,
            diff_collapsed: &collapsed,
            copied: &copied,
        };
        let _ = markdown_el("preview", src, t, &reader);
    }

    #[test]
    fn preview_code_wrap_expand_shares_reader_state() {
        // Preview surfaces render through `markdown_el`
        // with the shared wrap/expanded/collapse maps,
        // so a long fence chunks there (Show more/less,
        // footer `CodeMore`) and its wrap + diff
        // collapse toggles press, on the same content
        // key as the transcript (v1 same code fence).
        // Before r86 preview carried no such state:
        // the whole fence painted, toggles inert.
        let body: String = (1..=40)
            .map(|n| format!("let x{n} = {n};"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(line_chunks(&body).len() > 1);
        let key = code_key("rust", &body);
        let (mut wrap, mut expanded, mut collapsed) =
            (CodeWrap::new(), CodeWrap::new(), CodeWrap::new());
        // At rest: code unwrapped + unexpanded, diff
        // wrapped + open (the surface defaults).
        assert_eq!(stored_toggle(Some(&wrap), &key), None);
        assert_eq!(stored_toggle(Some(&expanded), &key), None);
        assert!(stored_toggle(Some(&wrap), &key).unwrap_or(true));
        assert_eq!(stored_toggle(Some(&collapsed), &key), None);
        assert_eq!(stored_toggle(None, &key), None);
        wrap.insert(key.clone(), true);
        expanded.insert(key.clone(), true);
        collapsed.insert(key.clone(), true);
        assert_eq!(stored_toggle(Some(&wrap), &key), Some(true));
        assert_eq!(stored_toggle(Some(&expanded), &key), Some(true));
        assert_eq!(stored_toggle(Some(&collapsed), &key), Some(true));
        assert_eq!(stored_toggle(Some(&wrap), "code:other"), None);
        // The preview entry point builds chunked at
        // rest, wrapped + expanded once stored, and
        // with a collapsed diff fence.
        let t = Tokens::of(crate::Mode::Light);
        let (details, copied) = (DetailsOpen::new(), CopiedAt::new());
        let (empty_wrap, empty_expanded, empty_collapsed) =
            (CodeWrap::new(), CodeWrap::new(), CodeWrap::new());
        let src = format!("```rust\n{body}\n```");
        let _ = markdown_el(
            "preview",
            &src,
            t,
            &ReaderState {
                details: &details,
                wrap: &empty_wrap,
                expanded: &empty_expanded,
                diff_collapsed: &empty_collapsed,
                copied: &copied,
            },
        );
        let _ = markdown_el(
            "preview",
            &src,
            t,
            &ReaderState {
                details: &details,
                wrap: &wrap,
                expanded: &expanded,
                diff_collapsed: &collapsed,
                copied: &copied,
            },
        );
        collapsed.insert(code_key("diff", &body), true);
        let diff = format!("```diff\n{body}\n```");
        let _ = markdown_el(
            "preview",
            &diff,
            t,
            &ReaderState {
                details: &details,
                wrap: &wrap,
                expanded: &expanded,
                diff_collapsed: &collapsed,
                copied: &copied,
            },
        );
    }

    #[test]
    fn mid_line_details_and_div_follow_v1() {
        // Prose before a closed details lifts it; the
        // prose before and the tail after stay prose.
        let blocks =
            parse_blocks("intro <details open><summary>More</summary>hidden</details> outro");
        assert!(matches!(
            blocks[..],
            [
                Block::Para(ref before),
                Block::Details {
                    ref summary,
                    ref body,
                    open: true
                },
                Block::Para(ref tail)
            ] if before == "intro" && summary == "More" && body == "hidden" && tail == "outro"
        ));
        // Multi-line mid-line details: inner lines and
        // the close line's head are the body.
        let blocks = parse_blocks("see <details>\n<summary>S</summary>\nbody\n</details> done");
        assert!(matches!(
            blocks[..],
            [
                Block::Para(_),
                Block::Details { ref body, .. },
                Block::Para(ref tail)
            ] if body == "body" && tail == "done"
        ));
        // A closed div unwraps into the prose segment,
        // inner markdown included, nested divs deepen.
        let blocks = parse_blocks("intro <div>\n\n- one\n- two\n\n</div>");
        assert!(matches!(
            blocks[..],
            [Block::Para(ref before), Block::List { ref items, .. }]
                if before == "intro" && items.len() == 2
        ));
        let blocks = parse_blocks("a <div>x <div>y</div> z</div> b");
        assert!(matches!(
            blocks[..],
            [Block::Para(ref text)] if text == "a x y z b"
        ));
        // Unclosed mid-line (streaming): tags drop, a
        // summary close reads as its label colon, and
        // later tag lines strip too. The nested open
        // keeps it unclosed past the later close tag,
        // as v1 `detailsLine` depth counting has it;
        // without it the block is closed and lifts.
        let blocks = parse_blocks(
            "intro <details><summary>More</summary>still\n<details>typing </details> on",
        );
        assert!(matches!(
            blocks[..],
            [Block::Para(ref text)]
                if text == "intro More: still typing  on"
        ));
        // Inside a code span or escaped, no lift.
        let blocks = parse_blocks("use `<details>` here");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        let blocks = parse_blocks("escaped \\<details><summary>S</summary>x</details>");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        assert!(mid_line_html_open("<details>at start").is_none());
        assert!(mid_line_html_open("  <details>indented").is_none());
    }

    #[test]
    fn copied_flash_holds_1400ms() {
        // v1 `CopyAction`: check from the press until
        // 1.4s, copy glyph before and after. The
        // problem detail copy (`useDetails`) holds its
        // check 1.5s, past where CopyAction reverts.
        assert!(copied_fresh(1_000, 1_000, COPIED_FLASH_MS));
        assert!(copied_fresh(1_000, 2_399, COPIED_FLASH_MS));
        assert!(!copied_fresh(1_000, 2_400, COPIED_FLASH_MS));
        assert!(!copied_fresh(1_000, 999, COPIED_FLASH_MS));
        assert!(copied_fresh(1_000, 2_499, PROBLEM_COPIED_MS));
        assert!(!copied_fresh(1_000, 2_500, PROBLEM_COPIED_MS));
    }

    #[test]
    fn code_wrap_key_follows_v1() {
        // Same fence, same row-state key across
        // remounts; language or body changes make a
        // different fence, and a details key never
        // collides with a code key.
        assert_eq!(
            code_key("rust", "fn main() {}"),
            code_key("rust", "fn main() {}")
        );
        assert_ne!(code_key("rust", "x"), code_key("go", "x"));
        assert_ne!(code_key("rust", "x"), code_key("rust", "y"));
        assert_ne!(code_key("rust", "x"), details_key("rust", "x"));
    }

    #[test]
    fn diff_fence_tag_and_patch_summary_follow_v1() {
        // v1 isDiffLanguage: first token, any case.
        assert!(is_diff_language("diff"));
        assert!(is_diff_language("Patch"));
        assert!(is_diff_language("diff linenos"));
        assert!(!is_diff_language("diffx"));
        assert!(!is_diff_language(""));
        // One file: paired headers excluded from the
        // counts, a/ b/ prefixes dropped, name and
        // directory split.
        let one = patch_summary(
            "diff --git a/src/orders.ts b/src/orders.ts\n\
             --- a/src/orders.ts\n+++ b/src/orders.ts\n\
             @@ -1,2 +1,2 @@\n-old\n+new\n same\n",
        );
        assert_eq!((one.added, one.removed), (1, 1));
        assert_eq!(one.name, "orders.ts");
        assert_eq!(one.directory, "src");
        // A deletion names the --- side, tab stamp
        // dropped; an unpaired --- stays a removal.
        let gone = patch_summary("--- a/old.txt\t2026-01-01\n+++ /dev/null\n--- comment\n");
        assert_eq!((gone.added, gone.removed), (0, 1));
        assert_eq!(gone.name, "old.txt");
        assert_eq!(gone.directory, "");
        // Several files, and no header at all.
        let many = patch_summary("--- a/x.rs\n+++ b/x.rs\n--- a/y.rs\n+++ b/y.rs\n+z\n");
        assert_eq!(many.name, "2 files");
        assert_eq!(many.directory, "");
        let bare = patch_summary("+a\n-b\n-c\n");
        assert_eq!((bare.added, bare.removed), (1, 2));
        assert_eq!(bare.name, "Patch");
    }

    #[test]
    fn diff_rows_kinds_and_gutters_follow_v1() {
        // Git metadata and the paired headers are
        // hunk; the hunk header opens both cursors,
        // context takes both numbers, a removal only
        // the old, an addition only the new.
        let patch = [
            "diff --git a/x.rs b/x.rs",
            "index 1234abc..5678def 100644",
            "--- a/x.rs",
            "+++ b/x.rs",
            "@@ -10,3 +20,3 @@ fn main()",
            " same",
            "-old",
            "+new",
            "\\ No newline at end of file",
            " tail",
        ];
        let rows = patch_rows(&patch);
        let kinds: Vec<DiffKind> = rows.iter().map(|row| row.kind).collect();
        assert_eq!(
            kinds,
            [
                DiffKind::Hunk,
                DiffKind::Hunk,
                DiffKind::Hunk,
                DiffKind::Hunk,
                DiffKind::Hunk,
                DiffKind::Plain,
                DiffKind::Del,
                DiffKind::Add,
                DiffKind::Hunk,
                DiffKind::Plain,
            ]
        );
        let numbers: Vec<(Option<i64>, Option<i64>)> =
            rows.iter().map(|row| (row.before, row.after)).collect();
        assert_eq!(
            numbers[5..],
            [
                (Some(10), Some(20)),
                (Some(11), None),
                (None, Some(21)),
                (None, None),
                (Some(12), Some(22)),
            ]
        );
        // An unpaired --- stays a removal, metadata
        // after a hunk closes the cursors, and a
        // bare +/- fence is unnumbered.
        let rows = patch_rows(&["@@ -1 +1 @@", "-a", "diff --git a/y b/y", " b", "--- note"]);
        assert_eq!(rows[1].before, Some(1));
        assert_eq!(
            rows[3],
            DiffRow {
                kind: DiffKind::Plain,
                text: " b",
                before: None,
                after: None,
                gap: false,
                sign: None,
            }
        );
        assert_eq!(rows[4].kind, DiffKind::Del);
        assert_eq!(hunk_cursor("@@ -3,0 +4 @@"), Some((3, 4)));
        assert_eq!(hunk_cursor("@@ nope @@"), None);
    }

    #[test]
    fn numbered_tool_rows_follow_v1() {
        // v1 patchInfo.test: provider numbers move to
        // the gutter, table pipes in the text survive,
        // a gap starts an unanchored excerpt, and a
        // context row after an addition carries both
        // numbers.
        let rows = numbered_tool_rows(&[
            "diff a.md",
            " 30|# Title",
            " 49|",
            "-50|old",
            "+50|",
            "+51|| A | B |",
            " 51|next",
        ])
        .expect("provider form");
        type DiffRow<'a> = (DiffKind, Option<i64>, Option<i64>, bool, &'a str);
        let got: Vec<DiffRow<'_>> = rows
            .iter()
            .map(|row| (row.kind, row.before, row.after, row.gap, row.text))
            .collect();
        assert_eq!(
            got,
            [
                (DiffKind::Hunk, None, None, false, "diff a.md"),
                (DiffKind::Plain, Some(30), Some(30), false, "# Title"),
                (DiffKind::Plain, Some(49), Some(49), true, ""),
                (DiffKind::Del, Some(50), None, false, "old"),
                (DiffKind::Add, None, Some(50), false, ""),
                (DiffKind::Add, None, Some(51), false, "| A | B |"),
                (DiffKind::Plain, Some(51), Some(52), false, "next"),
            ]
        );
        // Insertions anchor the excerpt: context 50
        // reads 50/53, a later jump gaps, and a file
        // line resets without a gap.
        let rows = numbered_tool_rows(&[
            " 49|a",
            "+50|b",
            "+51|c",
            "+52|d",
            " 50|e",
            "-51|f",
            "+54|g",
            " 52|h",
            " 70|i",
            "diff b.md",
            " 99|j",
        ])
        .expect("provider form");
        let numbers: Vec<(Option<i64>, Option<i64>)> =
            rows.iter().map(|row| (row.before, row.after)).collect();
        assert_eq!(
            numbers,
            [
                (Some(49), Some(49)),
                (None, Some(50)),
                (None, Some(51)),
                (None, Some(52)),
                (Some(50), Some(53)),
                (Some(51), None),
                (None, Some(54)),
                (Some(52), Some(55)),
                (Some(70), Some(70)),
                (None, None),
                (Some(99), Some(99)),
            ]
        );
        assert_eq!(
            rows.iter()
                .filter(|row| row.gap)
                .map(|row| row.before)
                .collect::<Vec<_>>(),
            [Some(70)]
        );
        // Not the provider form: a unified patch and
        // a bare addition both fall back.
        assert_eq!(
            numbered_tool_rows(&["@@ -1 +1 @@", "-1|old", "+1|new"]),
            None
        );
        assert_eq!(numbered_tool_rows(&["+1|value", "+normal"]), None);
    }

    #[test]
    fn line_chunks_and_code_more_label_follow_v1() {
        // Short fence: one piece, empty too.
        assert_eq!(line_chunks("a\nb"), ["a\nb"]);
        assert_eq!(line_chunks(""), [""]);
        // 40 lines: first piece is 32 lines, the
        // footer counts the 8 hidden ones.
        let body: String = (1..=40).map(|n| format!("line {n}\n")).collect();
        let chunks = line_chunks(&body);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].lines().count(), 32);
        assert_eq!(chunks.concat(), body);
        assert_eq!(code_more_label(&body, chunks[0]), "Show 8 more lines");
        // Exactly 32 lines stays one piece; the 33rd
        // line hides behind "Show 1 more line".
        let body32: String = (1..=32).map(|n| format!("line {n}\n")).collect();
        assert_eq!(line_chunks(&body32).len(), 1);
        let body33 = format!("{body32}last\n");
        let chunks = line_chunks(&body33);
        assert_eq!(code_more_label(&body33, chunks[0]), "Show 1 more line");
        // One line past the char bound cuts mid-line:
        // "Show remaining code", pieces rejoin exactly,
        // and a surrogate pair at the cut is not split.
        let long = "x".repeat(8191) + "\u{1f600}" + &"y".repeat(100);
        let chunks = line_chunks(&long);
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].ends_with('\u{1f600}'));
        assert_eq!(chunks.concat(), long);
        assert_eq!(code_more_label(&long, chunks[0]), "Show remaining code");
    }

    #[test]
    fn ordered_lists_parse_numbers_and_wide_indent() {
        // 9/10/100 keep their numbers (v1 3f2a802: three
        // digits + period fit the marker box on one line).
        let blocks = parse_blocks("9. nine\n10. ten\n100. hundred");
        assert!(matches!(
            blocks[..],
            [Block::List {
                start: Some(9),
                ref items
            }] if items == &["nine", "ten", "hundred"]
        ));
        // Start is honoured, `)` delimiter works, and a
        // bullet after numbers starts its own block.
        let blocks = parse_blocks("3) three\n4) four\n\n- bullet");
        assert!(matches!(
            blocks[..],
            [
                Block::List { start: Some(3), .. },
                Block::List { start: None, .. }
            ]
        ));
        // Non-1 ordered lines do not interrupt a paragraph;
        // 1. does. Ten digits is not a marker.
        let blocks = parse_blocks("shipped in 2026\n2. not a list");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        let blocks = parse_blocks("steps:\n1. first\n2. second");
        assert!(matches!(
            blocks[..],
            [Block::Para(_), Block::List { start: Some(1), .. }]
        ));
        let blocks = parse_blocks("1234567890. too many digits");
        assert!(matches!(blocks[..], [Block::Para(_)]));
        // Marker column pinned to v1: indent 2.5*14, gap 5.
        assert_eq!(LIST_INDENT, 35.0);
        assert_eq!(LIST_MARKER_GAP, 5.0);
    }

    #[test]
    fn bullet_markers_lift_like_v1() {
        // `+` bullets, tab separators, and empty items
        // lift (v1 `STRUCTURAL_LINE` admits all three
        // markers with `[ \t]` or end of line).
        let blocks = parse_blocks("+ one\n+\ttwo\n+");
        assert!(matches!(
            blocks[..],
            [Block::List {
                start: None,
                ref items
            }] if items == &["one", "two", ""]
        ));
        let blocks = parse_blocks("1.\n2. two");
        assert!(matches!(
            blocks[..],
            [Block::List {
                start: Some(1),
                ref items
            }] if items == &["", "two"]
        ));
        // Changing the bullet marker or the ordered
        // delimiter starts a new list (CommonMark), so
        // the second list keeps its own start number.
        let blocks = parse_blocks("- a\n+ b\n* c");
        assert!(matches!(
            blocks[..],
            [
                Block::List { start: None, .. },
                Block::List { start: None, .. },
                Block::List { start: None, .. }
            ]
        ));
        let blocks = parse_blocks("1. a\n2) b\n3) c");
        assert!(matches!(
            blocks[..],
            [
                Block::List {
                    start: Some(1),
                    ..
                },
                Block::List {
                    start: Some(2),
                    ref items
                }
            ] if items == &["b", "c"]
        ));
        // No separator, no item: `-foo`/`+foo`/`1.foo`
        // stay prose.
        let blocks = parse_blocks("-foo\n\n+foo\n\n1.foo");
        assert!(matches!(
            blocks[..],
            [Block::Para(_), Block::Para(_), Block::Para(_)]
        ));
    }

    #[test]
    fn fold_entries_builds_turns_with_tools() {
        let entries = vec![
            json!({"role":"user","at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"hi"}]}}),
            json!({"role":"assistant","at":"2026-12-09T09:16:00Z",
                   "parts":[{"type":"tool_call","title":"Edited a.rs","diff":"-x\n+y"},
                            {"type":"text","text":"done `x`"}]}),
            json!({"role":"turn_summary","duration_ms":18000}),
            json!({"role":"mystery"}),
        ];
        let turns = fold_entries(&entries);
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user, "hi");
        // Footer clocks paint the reader's zone (v1
        // clockTime); the fold wires the stamp through
        // `clock`, whose conversion is pinned below.
        assert_eq!(turns[0].user_at, clock(Some("2026-12-09T09:15:00Z")));
        assert_eq!(turns[0].at, clock(Some("2026-12-09T09:16:00Z")));
        assert_eq!(clock_at(Some("2026-12-09T09:15:00Z"), 0), "9:15 AM");
        assert_eq!(clock_at(Some("2026-12-09T09:15:00Z"), 9 * 3600), "6:15 PM");
        assert_eq!(clock_at(Some("2026-12-09T09:15:00+09:00"), 0), "12:15 AM");
        assert_eq!(clock_at(Some("junk"), 0), "");
        assert_eq!(clock_at(Some("2026-13-09T09:15:00Z"), 0), "");
        assert_eq!(clock_at(None, 0), "");
        assert_eq!(turns[0].worked, "Worked for 18s");
        assert_eq!(turns[0].work_summary, "Edited 1 file");
        assert_eq!(turns[0].tools.len(), 1);
    }

    #[test]
    fn fold_entries_records_find_seqs() {
        let entries = vec![
            json!({"role":"user","seq":41,"at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"swap?"}]}}),
            json!({"role":"assistant","seq":42,"at":"2026-12-09T09:16:00Z",
                   "text":"the swap"}),
        ];
        let turns = fold_entries(&entries);
        assert_eq!((turns[0].user_seq, turns[0].assistant_seq), (41, 42));
    }

    #[test]
    fn fold_retry_notice_clears_on_recovery_keeps_on_failure() {
        // v1 retryNotices.test (4dcaca7): a
        // recovered retry clears live and on
        // reload, a failed turn keeps its row,
        // output in another turn does not clear
        // it, repeats merge to the latest attempt.
        let user = json!({"role":"user","turn_id":"turn-1",
            "at":"2026-12-17T00:00:00Z",
            "message":{"parts":[{"type":"text","text":"hi"}]}});
        let notice = |text: &str| {
            json!({"role":"notice","turn_id":"turn-1","seq":2,
                "at":"2026-12-17T00:00:00Z","level":"warning",
                "text":text,
                "data":{"kind":"provider_retry","key":"rate_limit"}})
        };
        let row = "Rate limited. Retrying in 13 s (attempt 1 of 10).";
        // Standing while the turn waits; repeats
        // merge to the latest attempt.
        let turns = fold_entries(&[
            user.clone(),
            notice("Retrying in 1 s (attempt 1 of 10)."),
            notice(row),
        ]);
        assert_eq!(turns[0].retry_notice, row);
        // First root assistant output clears it.
        let turns = fold_entries(&[
            user.clone(),
            notice(row),
            json!({"role":"assistant","turn_id":"turn-1","seq":3,
                "at":"2026-12-17T00:00:01Z","text":"Back."}),
        ]);
        assert_eq!(turns[0].retry_notice, "");
        assert_eq!(turns[0].assistant, "Back.");
        // A root tool call clears it too.
        let turns = fold_entries(&[
            user.clone(),
            notice(row),
            json!({"role":"tool_call","turn_id":"turn-1","seq":3,
                "at":"2026-12-17T00:00:01Z",
                "call":{"id":"c1","name":"Bash","input":{}}}),
        ]);
        assert_eq!(turns[0].retry_notice, "");
        // Clean turn end clears; failed keeps.
        let turns = fold_entries(&[
            user.clone(),
            notice(row),
            json!({"role":"turn_summary","duration_ms":1000}),
        ]);
        assert_eq!(turns[0].retry_notice, "");
        let turns = fold_entries(&[
            user.clone(),
            notice(row),
            json!({"role":"turn_summary","duration_ms":1000,
                "stop_reason":"error"}),
        ]);
        assert_eq!(turns[0].retry_notice, row);
        assert!(turns[0].failed);
        // Output in another turn does not clear
        // this turn's row.
        let turns = fold_entries(&[
            user.clone(),
            notice(row),
            json!({"role":"user","turn_id":"turn-2",
                "at":"2026-12-17T00:01:00Z",
                "message":{"parts":[{"type":"text","text":"again"}]}}),
            json!({"role":"assistant","turn_id":"turn-2","seq":5,
                "at":"2026-12-17T00:01:01Z","text":"Other."}),
        ]);
        assert_eq!(turns[0].retry_notice, row);
        // Subagent output does not clear it.
        let turns = fold_entries(&[
            user,
            notice(row),
            json!({"role":"assistant","turn_id":"turn-1","seq":3,
                "origin":{"kind":"subagent"},
                "at":"2026-12-17T00:00:01Z","text":"child"}),
        ]);
        assert_eq!(turns[0].retry_notice, row);
    }

    #[test]
    fn retry_countdown_counts_down_then_reads_now() {
        // v1 retryNotice.test (4dcaca7): a reported
        // wait counts down each second in place, then
        // reads retrying now; settled history and an
        // absurd delay keep the daemon's words, clock
        // skew clamps to the reported delay.
        let start = 1_700_000_000_000;
        let turn = Turn {
            retry_notice:
                "Claude Code's request was rate limited. Retrying in 13 s (attempt 3 of 10)."
                    .to_owned(),
            retry_at_ms: start,
            retry_delay_ms: Some(12_400),
            retry_attempt: Some(3),
            retry_max: Some(10),
            ..Turn::default()
        };
        assert!(
            retry_notice_text(&turn, Some(start)).contains("Retrying in 13 s (attempt 3 of 10).")
        );
        assert!(
            retry_notice_text(&turn, Some(start + 5_000))
                .contains("Retrying in 8 s (attempt 3 of 10).")
        );
        assert!(
            retry_notice_text(&turn, Some(start + 12_400))
                .contains("Retrying now (attempt 3 of 10).")
        );
        assert_eq!(retry_remaining_ms(&turn, Some(start + 12_400)), Some(0));
        assert_eq!(
            retry_remaining_ms(&turn, Some(start - 60_000)),
            Some(12_400)
        );
        assert_eq!(retry_remaining_ms(&turn, None), None);
        assert_eq!(retry_notice_text(&turn, None), turn.retry_notice);
        let absurd = Turn {
            retry_delay_ms: Some(999_999_999),
            ..turn.clone()
        };
        assert_eq!(retry_remaining_ms(&absurd, Some(start)), None);
        assert_eq!(retry_notice_text(&absurd, Some(start)), absurd.retry_notice);
        // A wait just under a minute reads in minutes.
        let minute = Turn {
            retry_delay_ms: Some(59_500),
            ..turn.clone()
        };
        assert!(retry_notice_text(&minute, Some(start)).contains("Retrying in 1 min"));
        let under = Turn {
            retry_delay_ms: Some(59_000),
            ..turn
        };
        assert!(retry_notice_text(&under, Some(start)).contains("Retrying in 59 s"));
    }

    #[test]
    fn retry_countdown_gains_a_wait_and_clips_one_line() {
        // v1 retryNotice.test (4dcaca7): a delay with
        // no stated wait gains one with its attempt; a
        // bare retry looks exactly as written; the
        // reason is one grapheme-clipped line.
        let start = 1_700_000_000_000;
        let turn = Turn {
            retry_notice: "Temporary network block.".to_owned(),
            retry_at_ms: start,
            retry_delay_ms: Some(30_000),
            retry_attempt: Some(1),
            retry_max: Some(3),
            ..Turn::default()
        };
        assert_eq!(
            retry_notice_text(&turn, Some(start + 10_000)),
            "Temporary network block. Retrying in 20 s (attempt 1 of 3)."
        );
        let bare = Turn {
            retry_notice: "retrying (provider error)".to_owned(),
            retry_at_ms: start,
            ..Turn::default()
        };
        assert_eq!(
            retry_notice_text(&bare, Some(start + 5_000)),
            "retrying (provider error)"
        );
        let woman = "\u{1F469}\u{200D}\u{1F4BB}";
        let long = Turn {
            retry_notice: format!("{}{woman}{}\nsecond line", "a".repeat(178), "b".repeat(20)),
            retry_at_ms: start,
            ..Turn::default()
        };
        assert_eq!(
            retry_notice_text(&long, Some(start)),
            format!("{}{woman}\u{2026}", "a".repeat(178))
        );
    }

    #[test]
    fn fold_retry_notice_carries_countdown_fields() {
        // v1 `retryFields`: Claude Code's fields ride
        // under `api_retry`, a daemon retry's under
        // `retry`; only reported fields are used.
        let user = json!({"role":"user","turn_id":"turn-1",
            "at":"2026-12-17T00:00:00Z",
            "message":{"parts":[{"type":"text","text":"hi"}]}});
        let notice = |data: serde_json::Value| {
            json!({"role":"notice","turn_id":"turn-1","seq":2,
                "at":"2026-12-17T00:00:00Z","level":"warning",
                "text":"Retrying in 13 s (attempt 2 of 5): 529 overloaded",
                "data":data})
        };
        let turns = fold_entries(&[
            user.clone(),
            notice(json!({"kind":"provider_retry","key":"529 overloaded",
                "retry":{"attempt":2,"max_retries":5,"retry_delay_ms":12400}})),
        ]);
        assert_eq!(turns[0].retry_delay_ms, Some(12_400));
        assert_eq!(turns[0].retry_attempt, Some(2));
        assert_eq!(turns[0].retry_max, Some(5));
        assert!(turns[0].retry_at_ms > 0);
        let turns = fold_entries(&[
            user,
            notice(json!({"kind":"provider_retry","key":"rate_limit",
                "api_retry":{"attempt":3,"max_retries":10,"retry_delay_ms":12400}})),
        ]);
        assert_eq!(turns[0].retry_attempt, Some(3));
        // A non-integer attempt and a negative delay
        // report nothing.
        assert_eq!(
            retry_fields(Some(&json!({"attempt":1.5,"retry_delay_ms":-5}))),
            (None, None, None)
        );
    }

    #[test]
    fn fold_entries_carries_interaction_mode_marker() {
        // #111 v1 entryToBlock: user entry interaction_mode
        // rides the turn; Plan/Debug name themselves in the
        // footer, default/absent/unknown paint nothing.
        let user = |mode: Option<&str>| {
            let mut entry = json!({"role":"user","at":"2026-12-09T09:15:00Z",
                "message":{"parts":[{"type":"text","text":"hi"}]}});
            if let Some(mode) = mode {
                entry["interaction_mode"] = json!(mode);
            }
            entry
        };
        let turns = fold_entries(&[
            user(Some("plan")),
            user(Some("debug")),
            user(Some("default")),
            user(None),
            user(Some("yolo")),
        ]);
        let markers: Vec<Option<&str>> = turns
            .iter()
            .map(|turn| interaction_marker(&turn.interaction_mode))
            .collect();
        assert_eq!(markers, [Some("Plan"), Some("Debug"), None, None, None]);
    }

    #[test]
    fn fold_rebuilds_prompt_tokens_for_recall() {
        // v1 partsToDraft text: chips return as
        // tokens, system rows stay out, a second
        // repo's #42 and a repeated label from
        // another target disambiguate instead of
        // silently retargeting.
        let turns = fold_entries(&[json!({"role":"user","id":"m1",
        "at":"2026-12-09T09:15:00Z","message":{"parts":[
            {"type":"system_row","kind":"schedule","text":"Scheduled"},
            {"type":"text","text":"fix "},
            {"type":"file_mention","path":"src/app.ts"},
            {"type":"text","text":" with "},
            {"type":"skill","name":"review","path":"/skills/review"},
            {"type":"text","text":" for "},
            {"type":"mention","name":"login-task","path":"tasks/login","display_name":"Fix login"},
            {"type":"text","text":" see "},
            {"type":"thread_reference","thread_id":"a","title":"Plan"},
            {"type":"text","text":" and "},
            {"type":"thread_reference","thread_id":"b","title":"Plan"},
            {"type":"text","text":" review "},
            {"type":"pull_request_reference","owner":"acme","repo":"app","number":42},
            {"type":"text","text":" with "},
            {"type":"pull_request_reference","owner":"acme","repo":"web","number":42},
            {"type":"attachment","asset_id":"a1","name":"log.txt","media_type":"text/plain","size":3}
        ]}})]);
        assert_eq!(
            turns[0].prompt,
            "fix @src/app.ts with $review for @\"Fix login\" see @\"Plan\" and @\"Plan (2)\" review #42 with #42 \u{00b7} web"
        );
        // Attachment-only prompt rebuilds to no
        // text: recall history skips it (v1).
        let turns = fold_entries(&[json!({"role":"user","id":"m2",
        "at":"2026-12-09T09:15:00Z","message":{"parts":[
            {"type":"attachment","asset_id":"a1","name":"log.txt","media_type":"text/plain","size":3}
        ]}})]);
        assert_eq!(turns[0].prompt, "");
    }

    fn target(seq: i64, part: &str, occurrence: usize) -> FindTarget {
        FindTarget {
            seq,
            item_id: None,
            part: part.to_owned(),
            occurrence,
            generation: 1,
        }
    }

    #[test]
    fn message_jump_lands_by_identity_like_v1() {
        // v1 pinJump.test: a pinned prompt lands on its
        // turn row, a pinned answer on its first piece,
        // an unloaded pin has no row; seq alone still
        // lands (saved-excerpt shape), answer seq on the
        // answer row. Seq here deliberately disagrees
        // with identity: the message id wins, and a
        // gone message never lands on its surviving
        // turn or seq (v1 `pin('gone')` is -1 even with
        // the turn present).
        let turns = fold_entries(&[
            json!({"role":"user","id":"u1","seq":3,
                "at":"2026-12-09T09:15:00Z",
                "message":{"parts":[{"type":"text","text":"hi"}]}}),
            json!({"role":"assistant","id":"a1","turn_id":"t1","seq":5,
                "at":"2026-12-09T09:16:00Z","text":"answer"}),
            json!({"role":"user","id":"u2","seq":7,
                "at":"2026-12-09T09:17:00Z",
                "message":{"parts":[{"type":"text","text":"again"}]}}),
        ]);
        assert_eq!(turns[0].assistant_id, "a1", "answer identity folds");
        let jump = |message_id: &str, turn_id: &str, seq: i64, role: &str| MessageJump {
            message_id: message_id.to_owned(),
            turn_id: turn_id.to_owned(),
            seq,
            role: role.to_owned(),
        };
        assert_eq!(
            message_jump_key(&turns, &jump("u1", "t1", 99, "user")).as_deref(),
            Some("turn-0")
        );
        assert_eq!(
            message_jump_key(&turns, &jump("a1", "t1", 99, "assistant")).as_deref(),
            Some("assistant-0")
        );
        assert_eq!(
            message_jump_key(&turns, &jump("u2", "t2", 99, "user")).as_deref(),
            Some("turn-1")
        );
        // A gone message has no row: its surviving turn
        // and its seq do not stand in for it.
        assert_eq!(
            message_jump_key(&turns, &jump("gone", "t1", 5, "assistant")),
            None
        );
        assert_eq!(
            message_jump_key(&turns, &jump("gone", "tx", 99, "user")),
            None
        );
        assert_eq!(
            message_jump_key(&turns, &jump("", "", 3, "")).as_deref(),
            Some("turn-0")
        );
        assert_eq!(
            message_jump_key(&turns, &jump("", "", 5, "")).as_deref(),
            Some("assistant-0")
        );
        assert_eq!(message_jump_key(&turns, &jump("", "", 99, "")), None);
    }

    #[test]
    fn jump_opens_fold_and_needs_older_page_like_v1() {
        let mut turns = vec![
            Turn {
                user_seq: 10,
                assistant_seq: 11,
                ..Turn::default()
            },
            Turn {
                user_seq: 20,
                assistant_seq: 21,
                ..Turn::default()
            },
        ];
        assert_eq!(
            turn_index_for_target(&turns, &target(21, "message", 0)),
            Some(1)
        );
        assert_eq!(
            turn_index_for_target(&turns, &target(0, "message", 0)),
            None
        );
        let mut tx = rune::Tx::default();
        assert!(jump_to_target(
            &mut tx,
            &mut turns,
            &target(21, "tool_output", 0),
            "swap",
            600.0
        ));
        assert!(turns[1].work_open, "fold holding the match opens");
        assert!(!turns[0].work_open, "only that fold");
        assert!(!jump_to_target(
            &mut tx,
            &mut turns,
            &target(5, "message", 0),
            "swap",
            600.0
        ));
        // A date-only target has no wash or mark to place
        // from (v1 `findWash`/`useFindMark`): the jump
        // still scrolls, revealing the turn's main row at
        // the viewport top instead of asking for highlight
        // geometry that never paints.
        let mut tx = rune::Tx::default();
        assert!(jump_to_target(
            &mut tx,
            &mut turns,
            &target(21, "message", 0),
            "",
            600.0
        ));
        assert!(tx.scroll_asked(), "date-only jump scrolls to its row");
        // Third-down placement (v1 useFindJump): slice top
        // 56 + (600 - 56) / 3 - 24, midpoint 12 further; a
        // short viewport keeps it just below the bar.
        assert!((find_placement_center_y(600.0) - 225.333_33).abs() < 0.001);
        assert_eq!(find_placement_center_y(100.0), 68.0);
        assert_eq!(find_placement_center_y(56.0), 68.0);
        // Already in view (v1 unless-visible): wholly
        // below the 56 bar clearance and above the
        // viewport bottom scrolls nothing; under the bar,
        // past the bottom, taller than the band, or an
        // unknown viewport all place.
        assert!(find_already_in_view(56.0, 80.0, 600.0));
        assert!(find_already_in_view(300.0, 600.0, 600.0));
        assert!(!find_already_in_view(55.0, 80.0, 600.0));
        assert!(!find_already_in_view(580.0, 604.0, 600.0));
        assert!(!find_already_in_view(-24.0, 0.0, 600.0));
        assert!(!find_already_in_view(56.0, 700.0, 600.0));
        assert!(!find_already_in_view(56.0, 80.0, 0.0));
        // A queued reveal only scrolls for its own jump:
        // stepped-again, closed-bar, and local/target
        // mismatches are stale.
        let mark = FindMark {
            query: "x".to_owned(),
            target: Some(target(21, "message", 0)),
            local_index: None,
        };
        assert!(FindReveal::Target(target(21, "message", 0)).is_current(Some(&mark)));
        let mut stepped = target(21, "message", 0);
        stepped.generation = 2;
        assert!(!FindReveal::Target(stepped).is_current(Some(&mark)));
        assert!(!FindReveal::Target(target(21, "message", 0)).is_current(None));
        assert!(!FindReveal::Local(0).is_current(Some(&mark)));
        let local = FindMark {
            query: "x".to_owned(),
            target: None,
            local_index: Some(2),
        };
        assert!(FindReveal::Local(2).is_current(Some(&local)));
        assert!(!FindReveal::Local(3).is_current(Some(&local)));
        // Reveal-then-place (v1 useFindJump): a mark in
        // view holds still; off-view or unreported with
        // a known row reveals the row first; no row
        // (seeded local fold) places as before. After
        // the reveal a reporting mark places third-down
        // even in view, and a block painting no mark
        // (Markdown hid it, still loading) stays at the
        // row top instead of scrolling nothing.
        assert_eq!(
            find_scroll(Some((100.0, 124.0)), 600.0, FindPhase::First),
            FindScroll::Stay
        );
        assert_eq!(
            find_scroll(Some((700.0, 724.0)), 600.0, FindPhase::First),
            FindScroll::RevealRow
        );
        assert_eq!(
            find_scroll(None, 600.0, FindPhase::First),
            FindScroll::RevealRow
        );
        assert_eq!(
            find_scroll(None, 600.0, FindPhase::Local),
            FindScroll::Place
        );
        assert_eq!(
            find_scroll(Some((100.0, 124.0)), 600.0, FindPhase::Revealed),
            FindScroll::Place
        );
        assert_eq!(
            find_scroll(None, 600.0, FindPhase::Revealed),
            FindScroll::Stay
        );
        // Before the transcript reports a viewport
        // height (no scroll report yet) the post-layout
        // read supplies it; with neither, a known row
        // still reveals first — a no-mark target lands
        // at its row top as in v1 instead of asking for
        // the missing highlight key and scrolling
        // nothing — and a mark cannot be proven in
        // view, so it reveals before placing too.
        assert_eq!(
            find_scroll(None, 0.0, FindPhase::First),
            FindScroll::RevealRow
        );
        assert_eq!(
            find_scroll(Some((100.0, 124.0)), 0.0, FindPhase::First),
            FindScroll::RevealRow
        );
        let mut tx = rune::Tx::default();
        assert!(jump_to_target(
            &mut tx,
            &mut turns,
            &target(21, "message", 0),
            "swap",
            0.0
        ));
        // Older page only when the row is missing and older
        // than everything loaded.
        assert!(needs_older_page(
            &turns,
            &target(5, "message", 0),
            EarlierHistory::Available
        ));
        assert!(!needs_older_page(
            &turns,
            &target(5, "message", 0),
            EarlierHistory::Exhausted
        ));
        assert!(!needs_older_page(
            &turns,
            &target(15, "message", 0),
            EarlierHistory::Available
        ));
        assert!(!needs_older_page(
            &turns,
            &target(21, "message", 0),
            EarlierHistory::Available
        ));
    }

    #[test]
    fn find_paint_washes_all_and_keys_active() {
        let mut paint = FindPaint::new("swap", Some(1)).unwrap();
        let first = paint.highlights("swap here");
        let second = paint.highlights("and swap swap");
        assert_eq!(first.len(), 1);
        assert!(first[0].key.is_none(), "wash is unkeyed");
        assert_eq!(second.len(), 2);
        assert!(second[0].key.is_some(), "active match keyed for reveal");
        assert!(second[1].key.is_none());
        assert_ne!(first[0].bg, second[0].bg, "active paints stronger");
        assert!(FindPaint::new("", Some(0)).is_none());
    }

    #[test]
    fn find_active_in_hidden_chunk_opens_fence_and_skips_count() {
        // One match shown, two hidden: only the hidden
        // occurrences open the fence (v1 `expandCode`).
        let shown = "swap one\nplain\n";
        let hidden = "swap two\nswap three\n";
        for (active, opens) in [(0, false), (1, true), (2, true), (3, false)] {
            let paint = FindPaint::new("swap", Some(active)).unwrap();
            assert_eq!(
                paint.active_in_hidden(shown, hidden),
                opens,
                "active {active}"
            );
        }
        // No active match (wash only) never opens it.
        let paint = FindPaint::new("swap", None).unwrap();
        assert!(!paint.active_in_hidden(shown, hidden));
        // A collapsed diff hides its whole body: the
        // first match already opens it.
        let paint = FindPaint::new("swap", Some(0)).unwrap();
        assert!(paint.active_in_hidden("", hidden));
        // Matches before the fence offset the window.
        let mut paint = FindPaint::new("swap", Some(2)).unwrap();
        let _ = paint.highlights("swap before");
        assert!(paint.active_in_hidden(shown, hidden));
        // Skipping the hidden chunk keeps later
        // occurrences numbered over the whole answer:
        // shown 1 + hidden 2, so the next match is #3.
        let mut paint = FindPaint::new("swap", Some(3)).unwrap();
        let _ = paint.highlights("swap one");
        paint.skip_hidden(hidden);
        let next = paint.highlights("swap after");
        assert!(next[0].key.is_some(), "later active match still keyed");
    }

    #[test]
    fn active_by_turn_target_and_local_fold() {
        let s = State {
            transcript: vec![
                Turn {
                    user: "swap?".into(),
                    assistant: "swap swap".into(),
                    user_seq: 10,
                    assistant_seq: 11,
                    ..Turn::default()
                },
                Turn {
                    user: "again".into(),
                    assistant: "swap".into(),
                    user_seq: 20,
                    assistant_seq: 21,
                    ..Turn::default()
                },
            ],
            ..State::default()
        };
        // Target: second match in turn 0's answer counts the
        // user bubble's match first (rendered order).
        let mark = FindMark {
            query: "swap".into(),
            target: Some(target(11, "message", 1)),
            local_index: None,
        };
        assert_eq!(active_by_turn(&s, Some(&mark)), [Some(2), None]);
        // Local fold: 4th occurrence overall is turn 1's.
        let mark = FindMark {
            query: "swap".into(),
            target: None,
            local_index: Some(3),
        };
        assert_eq!(active_by_turn(&s, Some(&mark)), [None, Some(0)]);
        assert_eq!(active_by_turn(&s, None), [None, None]);
    }

    #[test]
    fn find_jump_persists_expand_code_like_v1() {
        // A fence past one chunk, the only match hidden
        // in its second piece: the jump writes the
        // opening to reader state (v1 `expandCode`), so
        // the fence stays open until Show less instead
        // of folding back when find steps past it.
        let body: String = (1..=40)
            .map(|n| {
                if n == 40 {
                    "swap here".to_owned()
                } else {
                    format!("line {n}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut s = State {
            transcript: vec![Turn {
                user: "look".into(),
                assistant: format!("```rust\n{body}\n```"),
                user_seq: 10,
                assistant_seq: 11,
                ..Turn::default()
            }],
            ..State::default()
        };
        persist_expand_code(&mut s, &target(11, "message", 0), "swap");
        assert_eq!(
            s.code_expanded.get(&code_key("rust", &body)),
            Some(&true),
            "hidden-chunk fence opens in reader state"
        );
        // A match in the shown first chunk opens
        // nothing: no reader-state write.
        let shown = body.replacen("line 1", "swap first", 1);
        s.transcript[0].assistant = format!("```rust\n{shown}\n```");
        s.code_expanded.clear();
        persist_expand_code(&mut s, &target(11, "message", 0), "swap");
        assert!(s.code_expanded.is_empty(), "shown match writes nothing");
        // A collapsed diff holding the match anywhere
        // opens expanded and uncollapsed, both written.
        let diff = "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-swap old\n+swap new";
        s.transcript[0].assistant = format!("```diff\n{diff}\n```");
        s.diff_collapsed.insert(code_key("diff", diff), true);
        persist_expand_code(&mut s, &target(11, "message", 0), "swap");
        assert_eq!(
            s.diff_collapsed.get(&code_key("diff", diff)),
            Some(&false),
            "collapsed diff uncollapses in reader state"
        );
        assert_eq!(
            s.code_expanded.get(&code_key("diff", diff)),
            Some(&true),
            "collapsed diff expands in reader state"
        );
        // An unloaded target writes nothing.
        s.code_expanded.clear();
        persist_expand_code(&mut s, &target(99, "message", 0), "swap");
        assert!(s.code_expanded.is_empty(), "unloaded target is a no-op");
    }

    #[test]
    fn plan_parser_todos_update_plan_and_checklist() {
        let todos = json!({"todos":[
            {"content":"Reproduce","status":"completed"},
            {"content":"Fix it","status":"in_progress","activeForm":"Fixing it"},
            {"content":"Verify","status":"pending"}]});
        let plan = parse_plan("TodoWrite", &todos).expect("todos parse");
        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].status, PlanStatus::Done);
        assert_eq!(plan[1].label, "Fixing it");
        let codex = json!({"plan":[
            {"step":"One","status":"completed"},
            {"step":"Two","status":"in_progress"}]});
        assert_eq!(parse_plan("update_plan", &codex).map(|p| p.len()), Some(2));
        assert!(parse_plan("Bash", &todos).is_none());
        assert!(parse_plan("TodoWrite", &json!({"todos":[]})).is_none());
        // Fold: tool_call entry + steered user entry.
        let turns = fold_entries(&[
            json!({"role":"user","id":"m1","steered":true,
                   "message":{"parts":[{"type":"text","text":"also this"}]}}),
            json!({"role":"tool_call","call":{"name":"TodoWrite","input":todos}}),
        ]);
        assert!(turns[0].steered);
        assert_eq!(turns[0].id, "m1");
        assert_eq!(active_plan(&turns).map(<[PlanStep]>::len), Some(3));
        // Untouched / single-step plans never paint.
        let mut seed = seed_checklist();
        assert_eq!(active_plan(&seed).map(<[PlanStep]>::len), Some(5));
        seed[0]
            .plan
            .iter_mut()
            .for_each(|x| x.status = PlanStatus::Pending);
        assert!(active_plan(&seed).is_none());
    }

    fn live_call(name: &str, input: serde_json::Value) -> ToolCall {
        ToolCall {
            label: name.to_owned(),
            name: name.to_owned(),
            input: input.to_string(),
            complete: false,
            ..ToolCall::default()
        }
    }

    fn live_label(calls: Vec<ToolCall>) -> Option<String> {
        live_work_label(&Turn {
            tools: calls,
            ..Turn::default()
        })
    }

    #[test]
    fn wrapped_commands_name_the_wrapped_program() {
        // v1 eb888ba cases.
        for command in [
            "time bun test",
            "time -p bun test",
            "time --verbose bun test",
            "time -f '%e seconds' bun test",
            "time --format=%e bun test",
            "time -o timing.txt bun test",
            "time >timing.txt bun test",
            "time 2> timing.txt bun test",
            "/usr/bin/time bun test",
            "nice bun test",
            "nice -n 5 bun test",
            "nice -n5 bun test",
            "nice --adjustment=-5 bun test",
            "nice -5 bun test",
            "time nice -n 5 bun test",
            "nice time -p bun test",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some("Running bun test".to_owned()),
                "{command}"
            );
        }
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time sudo bun test"})
            )]),
            Some("Running sudo bun test".to_owned())
        );
        // Kind follows the program: a timed read/search is
        // one. The live tail names the file (v1 liveAction
        // fileLabel); the activity line keeps the path
        // (v1 toolLine detail "src/a.ts").
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time cat src/a.ts"})
            )]),
            Some("Reading a.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "sudo time cat src/a.ts"})
            )]),
            Some("Reading a.ts".to_owned())
        );
        assert_eq!(
            tool_activity(
                &live_call("Bash", json!({"command": "time cat src/a.ts"})),
                Tense::Live
            )
            .text(),
            "Reading src/a.ts"
        );
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "time git status"})
            )]),
            Some("Checking repository status".to_owned())
        );
    }

    #[test]
    fn unrecognized_wrapper_keeps_todays_label() {
        for command in [
            "time",
            "time -p",
            "time --bogus bun test",
            "time -f",
            "time FOO=bar bun test",
            "nice",
            "nice -n soon bun test",
            "nice --bogus bun test",
            "time nice --bogus bun test",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some(format!("Running {command}")),
                "{command}"
            );
        }
    }

    #[test]
    fn search_pattern_names_scope_without_folder() {
        assert_eq!(
            live_label(vec![live_call(
                "Grep",
                json!({"pattern": "useFresh", "glob": "**/*.ts"})
            )]),
            Some("Searching for useFresh in **/*.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "grep",
                json!({"pattern": "useFresh", "include": "*.ts"})
            )]),
            Some("Searching for useFresh in *.ts".to_owned())
        );
        // A folder wins over the pattern.
        assert_eq!(
            live_label(vec![live_call(
                "Grep",
                json!({"pattern": "useFresh", "path": "src", "glob": "*.ts"})
            )]),
            Some("Searching for useFresh in src".to_owned())
        );
        for command in [
            "rg -g '*.ts' useFresh",
            "rg -g'*.ts' useFresh",
            "rg --glob '*.ts' useFresh",
            "rg --glob=*.ts useFresh",
        ] {
            assert_eq!(
                live_label(vec![live_call("Bash", json!({"command": command}))]),
                Some("Searching for useFresh in *.ts".to_owned()),
                "{command}"
            );
        }
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "rg -g '*.ts' useFresh src"})
            )]),
            Some("Searching for useFresh in src".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call("Bash", json!({"command": "rg useFresh"}))]),
            Some("Searching for useFresh".to_owned())
        );
    }

    #[test]
    fn git_inspection_routes_to_native_kinds() {
        // fa16153 #2326: standalone git inspection names
        // its native kind; global options ride along.
        for (command, want) in [
            ("git -C repo --no-pager diff", "Reviewing changes"),
            ("cd repo && git diff HEAD", "Reviewing changes"),
            ("git show HEAD:src/a.ts", "Reading src/a.ts"),
            ("git show :src/a.ts", "Reading src/a.ts"),
            ("git grep -n needle -- src", "Searching for needle in src"),
            ("git grep -e needle src", "Searching for needle in src"),
            ("git ls-files src", "Listing src"),
            ("git ls-tree --name-only HEAD src", "Listing src"),
            ("git ls-files", "Listing repository files"),
        ] {
            assert_eq!(
                tool_activity(
                    &live_call("Bash", json!({ "command": command })),
                    Tense::Live
                )
                .text(),
                want,
                "{command}"
            );
        }
        // Chained, redirected, tree/stage and mutating
        // forms stay plain command rows.
        for command in [
            "git diff | head -20",
            "git diff > out.patch",
            "git diff && git status",
            "git ls-tree HEAD",
            "git ls-files -s",
            "git commit -m x",
            "git --bogus diff",
        ] {
            assert_eq!(
                tool_activity(
                    &live_call("Bash", json!({ "command": command })),
                    Tense::Live
                )
                .kind,
                ActivityKind::Command,
                "{command}"
            );
        }
        // Targets follow: blob = file, grep = query+scope.
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "git show HEAD:src/a.ts"})
            )]),
            Some("Reading a.ts".to_owned())
        );
        assert_eq!(
            live_label(vec![live_call(
                "Bash",
                json!({"command": "git grep needle -- src"})
            )]),
            Some("Searching for needle in src".to_owned())
        );
    }

    #[test]
    fn git_diff_output_previews_as_diff() {
        let settled = |command: &str, output: serde_json::Value| ToolCall {
            complete: true,
            output: output.to_string(),
            ..live_call("Bash", json!({ "command": command }))
        };
        let diff = "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-old\n+new\n";
        assert_eq!(
            git_diff_preview(&settled("git diff", json!(diff))).as_deref(),
            Some(diff)
        );
        assert_eq!(
            git_diff_preview(&settled(
                "git show HEAD",
                json!({"stdout": format!("commit abc\n\n{diff}")})
            ))
            .map(|text| text.contains("diff --git")),
            Some(true)
        );
        // Blob reads, errors, chains and plain text are
        // not diff previews.
        assert_eq!(
            git_diff_preview(&settled("git show HEAD:a.rs", json!(diff))),
            None
        );
        assert_eq!(
            git_diff_preview(&settled(
                "git diff",
                json!("fatal: not a git repository\ndiff --git a/a b/a\n")
            )),
            None
        );
        assert_eq!(
            git_diff_preview(&settled("git diff | head", json!(diff))),
            None
        );
        assert_eq!(
            git_diff_preview(&settled("git diff", json!("no changes"))),
            None
        );
        let mut failed = settled("git diff", json!(diff));
        failed.is_error = true;
        assert_eq!(git_diff_preview(&failed), None);
    }

    #[test]
    fn queued_read_or_search_gives_way_to_other_work() {
        let bash = || live_call("Bash", json!({"command": "bun test"}));
        let read = || live_call("Read", json!({"file_path": "/w/a.ts"}));
        let grep = || live_call("Grep", json!({"pattern": "x"}));
        assert_eq!(
            live_label(vec![bash(), read()]),
            Some("Running bun test".to_owned())
        );
        assert_eq!(
            live_label(vec![bash(), grep()]),
            Some("Running bun test".to_owned())
        );
        assert_eq!(live_label(vec![read()]), Some("Reading a.ts".to_owned()));
        assert_eq!(live_label(vec![grep()]), Some("Searching for x".to_owned()));
        assert_eq!(
            live_label(vec![read(), grep()]),
            Some("Searching for x".to_owned())
        );
        assert_eq!(
            live_label(vec![
                live_call("Edit", json!({"file_path": "/w/a.ts"})),
                live_call("Read", json!({"file_path": "/w/b.ts"})),
                grep(),
            ]),
            Some("Editing a.ts".to_owned())
        );
        // Settled work is not in flight.
        let mut settled = bash();
        settled.complete = true;
        assert_eq!(
            live_label(vec![settled, read()]),
            Some("Reading a.ts".to_owned())
        );
        assert_eq!(live_label(vec![]), None);
    }

    #[test]
    fn working_indicators_only_on_latest_turn() {
        // Older segment missing its end marker settles (cf90a56).
        let turns = fold_entries(&[
            json!({"role":"user","message":{"parts":[{"type":"text","text":"one"}]}}),
            json!({"role":"assistant","text":"working","complete":false}),
            json!({"role":"tool_call","complete":false,
                   "call":{"name":"Bash","input":{"command":"bun test"}}}),
            json!({"role":"user","message":{"parts":[{"type":"text","text":"two"}]}}),
            json!({"role":"assistant","text":"done","complete":true}),
            json!({"role":"turn_summary","stop_reason":"completed","duration_ms":1000}),
        ]);
        assert_eq!(turns.len(), 2);
        assert!(turns[0].running && !turns[0].end);
        assert!(
            !turn_is_live(&turns, 0, ThreadRun::Running),
            "older turn settles"
        );
        assert!(
            !turn_is_live(&turns, 1, ThreadRun::Running),
            "ended latest turn"
        );
        // Latest turn live via segment or thread status.
        let mut live = turns;
        live[1].end = false;
        live[1].running = true;
        assert!(turn_is_live(&live, 1, ThreadRun::Settled));
        live[1].running = false;
        assert!(
            turn_is_live(&live, 1, ThreadRun::Running),
            "thread status names it"
        );
        assert!(!turn_is_live(&live, 1, ThreadRun::Settled));
        live[1].failed = true;
        assert!(
            !turn_is_live(&live, 1, ThreadRun::Running),
            "failed never works"
        );
    }

    #[test]
    fn edit_line_counts_match_v1_93f0ef2() {
        // v1 tool-activity.test.mjs at 93f0ef2, ported whole:
        // every provider's edits count, from the result's
        // diff or else the input.
        let counts = |name: &str, input: serde_json::Value, output: serde_json::Value| {
            let call = ToolCall {
                name: name.to_owned(),
                input: input.to_string(),
                output: if output.is_null() {
                    String::new()
                } else {
                    output.to_string()
                },
                complete: true,
                ..ToolCall::default()
            };
            tool_line_counts(&call)
        };
        let text = json!([{"type": "text", "text": "updated"}]);
        let claude =
            json!({"file_path": "a", "old_string": "x", "new_string": "y", "replace_all": true});
        let patch_text = "*** Begin Patch\n*** Update File: a\n@@\n-x\n+y\n*** Add File: b\n+p\n+q\n*** End Patch";
        let cases = vec![
            (
                "shared lines skipped",
                Some((2, 1)),
                "Edit",
                json!({"file_path": "a", "old_string": "a\nb\nc", "new_string": "a\nB\nc\nd"}),
                json!(null),
            ),
            (
                "nested arguments",
                Some((2, 1)),
                "Edit",
                json!({"input": {"arguments": {"file_path": "a", "old_string": "old", "new_string": "new\nline"}}}),
                json!(null),
            ),
            (
                "multiedit",
                Some((3, 1)),
                "MultiEdit",
                json!({"file_path": "a", "edits": [{"old_string": "x", "new_string": "y"}, {"old_string": "", "new_string": "z\nw"}]}),
                json!(null),
            ),
            (
                "write content",
                Some((2, 0)),
                "Write",
                json!({"file_path": "a", "content": "one\ntwo\n"}),
                json!(null),
            ),
            (
                "apply_patch changes diff",
                Some((2, 1)),
                "apply_patch",
                json!({"changes": [{"path": "a", "diff": "--- a\n+++ a\n@@\n-old\n+new\n+more\n ctx"}]}),
                json!(null),
            ),
            (
                "read has no counts",
                None,
                "Read",
                json!({"file_path": "a"}),
                json!(null),
            ),
            (
                "Claude replace-all from result",
                Some((2, 2)),
                "Edit",
                claude.clone(),
                json!({"structured": {"structuredPatch": [{"lines": ["-x", "+y"]}, {"lines": [" k", "-x", "+y"]}]}}),
            ),
            (
                "Claude replace-all unknown",
                None,
                "Edit",
                claude,
                json!("updated"),
            ),
            (
                "Claude overwriting",
                Some((1, 1)),
                "Write",
                json!({"file_path": "a", "content": "a\nb\nc"}),
                json!({"structured": {"structuredPatch": [{"lines": [" a", "-x", "+b", " c"]}]}}),
            ),
            (
                "Codex update+add+delete",
                Some((3, 3)),
                "apply_patch",
                json!({"changes": [
                    {"path": "a", "kind": {"type": "update"}, "diff": "@@ -1 +1 @@\n-x\n+y"},
                    {"path": "b", "kind": {"type": "add"}, "diff": "- item\nplain\n"},
                    {"path": "c", "kind": {"type": "delete"}, "diff": "gone\n+ too\n"},
                ]}),
                json!(null),
            ),
            (
                "OpenCode result metadata",
                Some((1, 2)),
                "edit",
                json!({"filePath": "a", "oldString": "x", "newString": "y"}),
                json!({"metadata": {"diff": "@@\n-x\n-x\n+y"}}),
            ),
            (
                "OpenCode patch text",
                Some((3, 1)),
                "apply_patch",
                json!({"patchText": patch_text}),
                json!(null),
            ),
            (
                "Pi",
                Some((2, 1)),
                "edit",
                json!({"path": "a", "edits": [{"oldText": "x", "newText": "y"}, {"oldText": "k", "newText": "k\nz"}]}),
                json!({"content": text}),
            ),
            (
                "OMP result diff",
                Some((1, 1)),
                "edit",
                json!({"input": "[a#1A2B]\nPUT 3.=9:\n+y"}),
                json!({"content": text, "details": {"diff": " 2|k\n-3|x\n+3|y"}}),
            ),
            (
                "OMP line ranges",
                Some((4, 5)),
                "edit",
                json!({"input": "*** Begin Patch\n[a#1A2B]\nPUT 3.=5:\n+y\n+- z\nPUT >8:\n+n\nPUT <2:\n+\nCUT 11.=12\n*** End Patch"}),
                text.clone(),
            ),
            (
                "OMP whole block unknown",
                None,
                "edit",
                json!({"input": "[a#1A2B]\nPUT 3*:\n+y"}),
                text,
            ),
            (
                "OMP anchored unknown",
                None,
                "edit",
                json!({"input": "@@:a\nk\ny"}),
                json!(null),
            ),
            (
                "Antigravity",
                Some((2, 1)),
                "Edit",
                json!({"file_path": "a", "raw": {"Path": "a", "Target": "x\n", "Replacement": "y\nz\n"}}),
                json!("updated"),
            ),
            (
                "Antigravity several edits",
                Some((2, 2)),
                "Edit",
                json!({"file_path": "a", "raw": {"Edits": [{"Target": "x", "Replacement": "y"}, {"Target": "p", "Replacement": "q"}]}}),
                json!("updated"),
            ),
            (
                "Antigravity span whole",
                Some((1, 0)),
                "Edit",
                json!({"file_path": "a", "raw": {}}),
                json!({"diff": "-a\n-b\n+a\n+n\n+b"}),
            ),
            (
                "Antigravity new file",
                Some((2, 0)),
                "Write",
                json!({"file_path": "a", "raw": {"Path": "a", "Content": "x\ny\n"}}),
                json!("created"),
            ),
            (
                "Cursor ACP snapshots",
                Some((2, 1)),
                "edit",
                json!({"title": "Edit", "raw": null}),
                json!({"diffs": [{"path": "a", "old": "k\nx\nm\nz", "new": "k\ny\nm\nn\nz"}]}),
            ),
            (
                "Cursor SDK result diff",
                Some((1, 1)),
                "edit",
                json!({"path": "a"}),
                json!({"status": "success", "value": {"diffString": "--- a\n+++ a\n@@ -1 +1 @@\n-x\n+y"}}),
            ),
            (
                "Cursor SDK new file",
                Some((2, 0)),
                "write",
                json!({"path": "a", "fileText": "x\ny"}),
                json!({"status": "success", "value": {"linesCreated": 2}}),
            ),
            (
                "Grok search_replace",
                Some((2, 1)),
                "search_replace",
                json!({"title": "Edit a", "raw": {"file_path": "a", "old_string": "x", "new_string": "y\nz"}}),
                json!(null),
            ),
            (
                "nested copy counts once",
                Some((2, 1)),
                "edit",
                json!({"old_string": "x", "new_string": "y\nz", "raw": {"old_string": "x", "new_string": "y\nz"}}),
                json!(null),
            ),
            (
                "truncated falls back",
                Some((1, 1)),
                "Edit",
                json!({"file_path": "a", "old_string": "x", "new_string": "y"}),
                json!({"truncated": true, "diff": "-x"}),
            ),
            (
                "header-lookalike lines",
                Some((1, 1)),
                "edit",
                json!({}),
                json!({"diff": "@@ -1 +1 @@\n--- note\n+++ note 2"}),
            ),
        ];
        for (label, expected, name, input, output) in cases {
            assert_eq!(counts(name, input, output), expected, "{label}");
        }
        // Grok's search_replace is an edit, not a search.
        let grok = ToolCall {
            name: "search_replace".to_owned(),
            input: json!({"title": "Edit a", "raw": {"file_path": "src/a.ts", "old_string": "x", "new_string": "y"}})
                .to_string(),
            complete: true,
            ..ToolCall::default()
        };
        let activity = tool_activity(&grok, Tense::Settled);
        assert_eq!(activity.kind, ActivityKind::Edit);
        assert_eq!(activity.verb, "Edited");
    }

    #[test]
    fn late_report_continuation_is_not_live_while_idle() {
        // 93f0ef2: work after a settled segment, no second
        // turn end — readable, not running while idle.
        let turns = fold_entries(&[
            json!({"role":"user","message":{"parts":[{"type":"text","text":"one"}]}}),
            json!({"role":"assistant","text":"done","complete":true}),
            json!({"role":"turn_summary","stop_reason":"completed","duration_ms":1000}),
            json!({"role":"tool_call","complete":true,
                   "call":{"name":"Bash","input":{"command":"bun test"}}}),
            json!({"role":"assistant","text":"late report","complete":false}),
        ]);
        assert_eq!(turns.len(), 2);
        assert!(turns[0].end && !turns[0].continuation);
        assert!(turns[1].continuation && !turns[1].end);
        assert_eq!(turns[1].assistant, "late report");
        assert_eq!(turns[1].tools.len(), 1);
        assert!(
            !turn_is_live(&turns, 1, ThreadRun::Settled),
            "idle late report does not paint working"
        );
        assert!(
            turn_is_live(&turns, 1, ThreadRun::Running),
            "thread running still names it live"
        );
    }

    #[test]
    fn clock_silence_and_agent_names_match_v1() {
        assert_eq!(clock_duration(0), "0s");
        assert_eq!(clock_duration(18_400), "18s");
        assert_eq!(clock_duration(72_000), "1m 12s");
        assert_eq!(clock_duration(120_000), "2m");
        assert_eq!(clock_duration(3_900_000), "1h 5m");
        assert_eq!(clock_duration(3_600_000), "1h");
        assert_eq!(clock_duration(-5), "0s");
        assert_eq!(silence_notice(59_999, "Claude"), None);
        assert_eq!(
            silence_notice(72_000, "Claude").as_deref(),
            Some("No response from Claude for 72 s")
        );
        assert_eq!(
            silence_notice(180_000, "Codex").as_deref(),
            Some("No response from Codex for 3 min")
        );
        assert_eq!(agent_name("claude-code"), "Claude");
        assert_eq!(agent_name("omp"), "Pi");
        assert_eq!(agent_name("antigravity"), "the agent");
        // Orbit pulse: rest, full at 15%, rest by 45%.
        assert!((orbit_opacity(0.0) - 0.22).abs() < 1e-9);
        assert!((orbit_opacity(180.0) - 1.0).abs() < 1e-9);
        assert!((orbit_opacity(540.0) - 0.22).abs() < 1e-9);
        assert!((orbit_opacity(1200.0) - 0.22).abs() < 1e-9);
    }

    fn settled_call(name: &str, input: serde_json::Value) -> ToolCall {
        ToolCall {
            complete: true,
            ..live_call(name, input)
        }
    }

    #[test]
    fn run_summary_phrases_sole_live_and_failed() {
        // Distinct files, importance order, live tail lower.
        let tools = vec![
            settled_call("Read", json!({"file_path": "/w/a.ts"})),
            settled_call("Read", json!({"file_path": "/w/a.ts"})),
            settled_call("Edit", json!({"file_path": "/w/b.ts"})),
            settled_call("Bash", json!({"command": "bun test"})),
            live_call("Grep", json!({"pattern": "x"})),
        ];
        let summary = run_summary(&tools, RunWait::Settled);
        assert_eq!(summary.label, "Edited 1 file · ran 1 command · read 1 file");
        assert_eq!(summary.live.as_deref(), Some("searching for x"));
        assert_eq!(summary.failed, None);
        // Sole repeated action names itself, past tense.
        let tools = vec![
            settled_call("Read", json!({"file_path": "/w/a.ts"})),
            settled_call("Read", json!({"file_path": "/w/a.ts"})),
        ];
        assert_eq!(run_summary(&tools, RunWait::Settled).label, "Read a.ts");
        // Failures apart; alone they name the call.
        let mut failed = settled_call("Bash", json!({"command": "bun test"}));
        failed.is_error = true;
        let summary = run_summary(std::slice::from_ref(&failed), RunWait::Settled);
        assert_eq!(summary.label, "");
        assert_eq!(summary.failed.as_deref(), Some("1 call failed"));
        let tools = vec![settled_call("Bash", json!({"command": "bun test"})), failed];
        let summary = run_summary(&tools, RunWait::Settled);
        assert_eq!(summary.label, "Ran bun test");
        assert_eq!(summary.failed.as_deref(), Some("1 failed"));
        // Waiting tail, and image reads counted apart.
        let tools = vec![settled_call("Read", json!({"file_path": "/w/shot.png"}))];
        let summary = run_summary(&tools, RunWait::Waiting);
        assert_eq!(summary.label, "Read image shot.png");
        assert_eq!(summary.live.as_deref(), Some("thinking"));
    }

    #[test]
    fn koko_tool_labels_and_summary_categories_match_v1() {
        // Agent items under any harness spelling, tense +
        // error + result-named title/key (v1 agentItemLabel).
        let label = |call: &ToolCall| member_label(call);
        let mut note = settled_call("mcp__koko__koko_note_read", json!({"note": "n1"}));
        note.output = json!({"content": [{"type": "text", "text":
            "{\"kind\":\"note\",\"id\":\"n1\",\"title\":\"Release  plan\"}"}]})
        .to_string();
        assert_eq!(label(&note), "Read note \u{201c}Release plan\u{201d}");
        assert_eq!(
            label(&live_call("koko_notes_search", json!({"query": "scroll"}))),
            "Searching notes for \u{201c}scroll\u{201d}"
        );
        let mut claim = settled_call("koko_task_claim", json!({"task": "ade-14"}));
        claim.output =
            json!({"kind": "task", "id": "t1", "key": "ADE-14", "claimed": [{}, {}, {}]})
                .to_string();
        assert_eq!(label(&claim), "Claimed ADE-14 +2");
        let mut failed = settled_call("koko_task_update", json!({"task": "ADE-9"}));
        failed.is_error = true;
        assert_eq!(label(&failed), "Failed to update ADE-9");
        // A lookalike suffix at no boundary is not Koko's.
        assert_ne!(
            label(&settled_call("xkoko_task_claim", json!({}))),
            "Claimed a task"
        );
        // Orchestration + preview-open one-liners.
        assert_eq!(
            label(&live_call("mcp__koko__koko_agent_wait", json!({}))),
            "Waiting for delegated agents"
        );
        let mut rename = settled_call("koko_thread_rename", json!({}));
        rename.is_error = true;
        assert_eq!(label(&rename), "Unable to rename a thread");
        assert_eq!(
            label(&settled_call(
                "koko_preview_open",
                json!({"target": "docs/mockup.html?v=2"})
            )),
            "Opened preview \u{b7} mockup.html"
        );
        assert_eq!(
            label(&live_call(
                "koko_preview_open",
                json!({"target": "https://example.com:8443/x"})
            )),
            "Opening preview \u{b7} example.com"
        );
        // Summary categories: items read/changed apart,
        // orchestration a plain tool, computer its own.
        let tools = vec![
            settled_call("koko_note_read", json!({})),
            settled_call("koko_task_read", json!({})),
            settled_call("koko_task_create", json!({})),
            settled_call("koko_notes_search", json!({"query": "x"})),
            settled_call("koko_agent_status", json!({})),
            settled_call("mcp__cua__click", json!({})),
        ];
        assert_eq!(
            run_summary(&tools, RunWait::Settled).label,
            "Searched 1 time \u{b7} used your computer 1 time \u{b7} read 2 notes and tasks \u{b7} changed 1 note or task \u{b7} used 1 tool"
        );
        // Grouped image reads: distinct images, repeats once.
        let tools = vec![
            settled_call("Read", json!({"file_path": "/w/a.png"})),
            settled_call("Read", json!({"file_path": "/w/b.jpg"})),
            settled_call("Read", json!({"file_path": "/w/a.png"})),
            settled_call("Read", json!({"file_path": "/w/c.ts"})),
        ];
        assert_eq!(
            run_summary(&tools, RunWait::Settled).label,
            "Read 1 file \u{b7} read 2 images"
        );
    }

    #[test]
    fn native_koko_tool_labels_match_v1() {
        // v1 nativeName + nativeActions: tense-aware
        // labels under every transport spelling, detail
        // from title/path/section/query/app.
        let label = |call: &ToolCall| member_label(call);
        assert_eq!(
            label(&live_call("koko_computer_apps", json!({}))),
            "Checking windows"
        );
        assert_eq!(
            label(&settled_call("mcp__koko__koko_computer_observe", json!({}))),
            "Read app window"
        );
        assert_eq!(
            label(&settled_call(
                "koko_html_preview",
                json!({"title": "mockup.html", "path": "docs/mockup.html"})
            )),
            "Previewed HTML mockup.html"
        );
        assert_eq!(label(&live_call("koko.koko_git", json!({}))), "Running Git");
        assert_eq!(
            label(&settled_call(
                "mcp_koko_koko_threads_search",
                json!({"query": "scroll"})
            )),
            "Searched threads scroll"
        );
        // Native read/list keep their kinds and raw path;
        // an unnamed list names "." like v1.
        assert_eq!(
            label(&settled_call(
                "koko_read_file",
                json!({"path": "/w/shots/a.png"})
            )),
            "Read image /w/shots/a.png"
        );
        assert_eq!(label(&live_call("koko_list_files", json!({}))), "Listing .");
        // Lookalikes and unknown native names fall through
        // to the humanized row, never a native label.
        assert_ne!(
            label(&settled_call("xkoko_computer_apps", json!({}))),
            "Checked windows"
        );
        assert_ne!(
            label(&settled_call("koko_computer_apps2", json!({}))),
            "Checked windows"
        );
        assert_ne!(
            label(&settled_call("koko_wobble", json!({}))),
            "Checked windows"
        );
    }

    #[test]
    fn patch_header_paths_name_failed_edits() {
        // v1 patchPaths: hashline + *** File headers, only
        // for an edit naming no location/direct path.
        let hashline = settled_call(
            "edit",
            json!({"input": "*** Begin Patch\n[src/a.ts#1a2b]\n@@\n-x\n+y\n[src/b.ts]\n@@\n-p\n+q"}),
        );
        assert_eq!(member_label(&hashline), "Edited src/a.ts, src/b.ts");
        let star = settled_call(
            "apply_patch",
            json!({"patch": "*** Begin Patch\n*** Update File: src/c.ts\n@@\n-x\n+y\n*** Add File: \"src/new.ts\"\n+z\n*** End Patch"}),
        );
        assert_eq!(member_label(&star), "Edited src/c.ts, src/new.ts");
        // Summary counts the patch files, distinct.
        let tools = vec![hashline, star];
        assert_eq!(
            run_summary(&tools, RunWait::Settled).label,
            "Edited 4 files"
        );
        // A direct path wins over patch headers; plain text
        // and non-edit calls name nothing from a patch.
        let direct = settled_call(
            "edit",
            json!({"file_path": "src/direct.ts", "input": "[src/other.ts#abcd]\n@@\n-x"}),
        );
        assert_eq!(member_label(&direct), "Edited src/direct.ts");
        assert!(patch_paths(&json!({"input": "just [brackets] in prose"})).is_empty());
        assert_eq!(
            changed_paths(&json!({"input": "[src/a.ts#abcd]"}), ChangedFor::Other),
            Vec::<String>::new()
        );
    }

    #[test]
    fn image_read_opens_only_image_reads_with_saved_result() {
        // Plain read: path as named, no result.
        let plain = settled_call("Read", json!({"file_path": "/w/shots/a.png"}));
        let read = image_read(&plain).expect("image read");
        assert_eq!(read.path, "/w/shots/a.png");
        assert_eq!(read.result, None);
        // Non-image read and edits never open.
        assert!(image_read(&settled_call("Read", json!({"file_path": "/w/a.ts"}))).is_none());
        assert!(image_read(&settled_call("Edit", json!({"file_path": "/w/a.png"}))).is_none());
        // Claude result repeats the picture inline
        // (file.base64 + type, deduped with the part).
        let mut inline = plain.clone();
        inline.output = json!({"content": [
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "aGk="}},
            {"type": "image", "file": {"base64": "aGk=", "type": "image/png"}}
        ]}).to_string();
        assert_eq!(
            image_read(&inline).expect("inline").result,
            Some(ResultImage::Inline(b"hi".to_vec()))
        );
        // Stored bytes stand as koko_media (#298).
        let hash = "a".repeat(64);
        let mut stored = plain.clone();
        stored.output = json!({"content": [
            {"type": "image", "source": {"type": "base64", "media_type": "image/png",
             "data": {"koko_media": {"hash": hash, "mime": "image/png", "size": 3}}}}
        ]})
        .to_string();
        assert_eq!(
            image_read(&stored).expect("stored").result,
            Some(ResultImage::Asset("a".repeat(64)))
        );
        // Two distinct pictures: no single result
        // image (v1 screenshots.length === 1 gate);
        // a failed read keeps the path, drops result.
        let mut two = plain;
        two.output = json!({"content": [
            {"type": "image", "source": {"media_type": "image/png", "data": "aGk="}},
            {"type": "image", "source": {"media_type": "image/png", "data": "aG8="}}
        ]})
        .to_string();
        assert_eq!(image_read(&two).expect("two").result, None);
        let mut failed = inline;
        failed.is_error = true;
        let read = image_read(&failed).expect("failed still opens by path");
        assert_eq!(read.result, None);
    }

    #[test]
    fn result_unknown_counts_apart_and_keeps_plain_verb() {
        // v1 ec7d774/e02b0ad/2156f0e: unknown is not failed.
        let mut unknown = settled_call("Bash", json!({ "command": "x" }));
        unknown.is_error = true;
        unknown.result_unknown = true;
        let tools = vec![settled_call("Read", json!({ "file_path": "a" })), unknown];
        let summary = run_summary(&tools, RunWait::Settled);
        assert_eq!(summary.label, "Read a");
        assert_eq!(summary.failed, None);
        assert_eq!(summary.unknown.as_deref(), Some("1 result unknown"));
        assert_eq!(summary_text(&summary), "Read a · 1 result unknown");
        assert_eq!(work_summary(&tools), "Read a · 1 result unknown");
        // Alone: no "Used tools" label, the mark names itself.
        let summary = run_summary(&tools[1..], RunWait::Settled);
        assert_eq!(summary.label, "");
        assert_eq!(summary.unknown.as_deref(), Some("1 result unknown"));
        // Plain verb, never "Failed to …".
        assert_eq!(member_label(&tools[1]), "Ran x");
        // Fold: projection mark seeds; absent means false, so a
        // later real result clears it on the next fold.
        let turns = fold_entries(&[
            json!({"role":"user","at":"2026-12-23T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"hi"}]}}),
            json!({"role":"tool_call","at":"2026-12-23T09:16:00Z","complete":true,
                   "is_error":true,"result_unknown":true,
                   "call":{"id":"c1","name":"Bash","input":{"command":"x"}}}),
            json!({"role":"tool_call","at":"2026-12-23T09:16:30Z","complete":true,
                   "is_error":false,
                   "call":{"id":"c2","name":"Read","input":{"file_path":"a"}}}),
        ]);
        assert!(turns[0].tools[0].result_unknown);
        assert!(!turns[0].tools[1].result_unknown);
    }

    #[test]
    fn tool_activity_rest_of_kinds_and_tense() {
        let text = |name: &str, input: serde_json::Value, tense: Tense| {
            tool_activity(&live_call(name, input), tense).text()
        };
        assert_eq!(
            text("ListFiles", json!({"path": "src"}), Tense::Live),
            "Listing src"
        );
        assert_eq!(
            text("WebFetch", json!({"url": "https://x.dev"}), Tense::Settled),
            "Fetched https://x.dev"
        );
        assert_eq!(
            text("Task", json!({"description": "audit"}), Tense::Live),
            "Delegating audit"
        );
        assert_eq!(
            text("DeleteFile", json!({"path": "a.ts"}), Tense::Settled),
            "Deleted a.ts"
        );
        assert_eq!(
            text(
                "Move",
                json!({"path": "a.ts", "destination": "b.ts"}),
                Tense::Live
            ),
            "Moving a.ts → b.ts"
        );
        assert_eq!(text("ImageGen", json!({}), Tense::Live), "Viewing an image");
        assert_eq!(
            text("Skill", json!({"skill": "review"}), Tense::Settled),
            "Used skill review"
        );
        assert_eq!(
            text("TodoWrite", json!({}), Tense::Settled),
            "Updated the plan"
        );
        // Title lines and humanized namespaces (v1 titleLine).
        assert_eq!(
            text(
                "mcp__fs__thing",
                json!({"title": "Reading src/a.ts"}),
                Tense::Live
            ),
            "Reading src/a.ts"
        );
        assert_eq!(
            text("mcp__github__list_prs", json!({}), Tense::Live),
            "Using GitHub · List Prs"
        );
        // Past tense once settled.
        assert_eq!(
            text("Bash", json!({"command": "bun test"}), Tense::Settled),
            "Ran bun test"
        );
        assert_eq!(
            member_label(&ToolCall {
                is_error: true,
                complete: true,
                ..live_call("Read", json!({"file_path": "/w/a.ts"}))
            }),
            "Failed to read w/a.ts"
        );
    }

    #[test]
    fn hierarchy_nests_children_and_roots_cycles() {
        let call = |id: &str, parent: &str| ToolCall {
            id: id.to_owned(),
            parent_id: parent.to_owned(),
            complete: true,
            ..ToolCall::default()
        };
        let tools = vec![
            call("a", ""),
            call("b", "a"),
            call("c", "b"),
            call("d", "missing"),
            call("e", "f"),
            call("f", "e"),
            call("g", "g"),
        ];
        let (roots, children) = work_hierarchy(&tools);
        assert_eq!(roots, vec![0, 3, 4, 5, 6]);
        assert_eq!(children["a"], vec![1]);
        assert_eq!(children["b"], vec![2]);
    }

    #[test]
    fn fold_records_live_stamps_stopped_and_parents() {
        let turns = fold_entries(&[
            json!({"role":"user","at":"2026-12-09T09:15:00.500Z",
                   "message":{"parts":[{"type":"text","text":"hi"}]}}),
            json!({"role":"tool_call","at":"2026-12-09T09:16:00Z","complete":true,
                   "call":{"id":"c1","name":"Task","input":{}}}),
            json!({"role":"tool_call","at":"2026-12-09T09:16:30+00:00","complete":true,
                   "call":{"id":"c2","parent_id":"c1","name":"Read",
                           "input":{"file_path":"a.ts"}}}),
            json!({"role":"turn_summary","at":"2026-12-09T09:17:00Z",
                   "stop_reason":"interrupted","duration_ms":90000}),
        ]);
        let turn = &turns[0];
        assert!(turn.stopped && turn.end && !turn.failed);
        assert_eq!(turn.worked, "Worked for 1m 30s");
        assert_eq!(turn.last_ms - turn.started_ms, 119_500);
        assert_eq!(turn.tools[1].parent_id, "c1");
        // Offset stamps land on the same instant as Z.
        assert_eq!(
            epoch_ms("2026-12-09T16:15:00+07:00"),
            epoch_ms("2026-12-09T09:15:00Z")
        );
        assert_eq!(epoch_ms("not a stamp"), 0);
        assert!(!has_live_work(turn));
        let mut live = turn.clone();
        live.tools[0].complete = false;
        assert!(has_live_work(&live));
    }

    #[test]
    fn fold_names_the_limit_reset_time_in_the_thread() {
        // 4dcaca7: a limit failure's problem hint names
        // the reset; the summary carries error + problem
        // and the row body leads with that sentence (v1
        // describeTurnFailure rate_limit arm).
        let problem = json!({"kind":"permission","subject":"rate_limit",
            "hint":"Your limit resets at 2026-11-22 11:00 UTC. Switch to another account or model, or send your message again then.",
            "detail":"429","retryable":true});
        let turns = fold_entries(&[
            json!({"role":"user","at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"go"}]}}),
            json!({"role":"notice","at":"2026-12-09T09:16:00Z","level":"error",
                   "text":"429","problem":problem}),
            json!({"role":"turn_summary","at":"2026-12-09T09:16:05Z",
                   "stop_reason":"error","duration_ms":5000,
                   "error":"429","problem":problem}),
        ]);
        let turn = &turns[0];
        assert!(turn.failed && turn.end);
        let failure = turn.failure.as_ref().expect("failure decoded");
        assert_eq!(failure.error, "429");
        let (title, body) = failure.view("antigravity");
        assert_eq!(title, "Antigravity reached its usage limit");
        assert_eq!(
            body,
            "Your limit resets at 2026-11-22 11:00 UTC. Wait for the limit to reset, or use another account or model, then send your message again."
        );
        // No reset named: the generic wait line only, the
        // short default pause is never displayed as one.
        let untimed = TurnFailure {
            error: "429".to_owned(),
            problem: Some(TurnProblem {
                kind: "permission".to_owned(),
                subject: Some("rate_limit".to_owned()),
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            untimed.view("codex"),
            (
                "Codex reached its usage limit".to_owned(),
                "Wait for the limit to reset, or use another account or model, then send your message again.".to_owned(),
            )
        );
        // Show details text (r80): the problem's detail
        // verbatim, else the error; an empty detail
        // suppresses the fallback (v1 `??`), and no
        // problem still names the error.
        assert_eq!(failure.detail(), Some("429"));
        let named = TurnFailure::parse(
            &json!({"error":"boom","problem":{"kind":"internal",
                "detail":"  stack line  "}}),
            "error",
        )
        .expect("failure decoded");
        assert_eq!(named.detail(), Some("  stack line  "));
        let empty = TurnFailure::parse(
            &json!({"error":"boom","problem":{"kind":"internal",
                "detail":""}}),
            "error",
        )
        .expect("failure decoded");
        assert_eq!(empty.detail(), None);
        let bare = TurnFailure::parse(&json!({"error":"boom"}), "error").expect("failure decoded");
        assert_eq!(bare.detail(), Some("boom"));
        // A retry notice that lands: turn settles clean,
        // failure stays decoded but never paints (paint
        // gates on `failed`).
        let turns = fold_entries(&[
            json!({"role":"user","at":"2026-12-09T09:15:00Z",
                   "message":{"parts":[{"type":"text","text":"go"}]}}),
            json!({"role":"notice","at":"2026-12-09T09:16:00Z","level":"error",
                   "text":"429","problem":problem}),
            json!({"role":"turn_summary","at":"2026-12-09T09:17:00Z",
                   "stop_reason":"completed","duration_ms":60000}),
        ]);
        assert!(!turns[0].failed);
    }

    #[test]
    fn problem_fix_arms_match_runnable_v1_actions() {
        let failure = |kind: &str, subject: &str| TurnFailure {
            error: "boom".to_owned(),
            problem: Some(TurnProblem {
                kind: kind.to_owned(),
                subject: Some(subject.to_owned()),
                ..TurnProblem::default()
            }),
        };
        // Signed out leads with Sign in and offers
        // another account beside it (v1 primary +
        // secondary); rate limit offers the account
        // sheet alone. A known agent without sign-in
        // (pi) still gets both (v1 `providerOf`); an
        // unknown kind keeps Sign in only, landing in
        // Settings > Accounts on press.
        assert_eq!(
            failure("signed_out", "claude").fixes("claude-code", false, true),
            (Some(ProblemFix::SignIn), Some(ProblemFix::AnotherAccount))
        );
        assert_eq!(
            failure("signed_out", "pi").fixes("pi", false, true),
            (Some(ProblemFix::SignIn), Some(ProblemFix::AnotherAccount))
        );
        assert_eq!(
            failure("signed_out", "acp").fixes("acp", false, true),
            (Some(ProblemFix::SignIn), None)
        );
        assert_eq!(
            failure("permission", "rate_limit").fixes("claude-code", false, true),
            (Some(ProblemFix::AnotherAccount), None)
        );
        assert_eq!(
            failure("permission", "rate_limit").fixes("acp", false, true),
            (None, None)
        );
        // A signed-out subject naming another tool is
        // not this thread's fix.
        assert_eq!(
            failure("signed_out", "codex").fixes("claude-code", false, true),
            (None, None)
        );
        // Model fix opens the picker, never on a
        // subagent (read-only) thread.
        assert_eq!(
            failure("not_found", "codex").fixes("codex", false, true),
            (Some(ProblemFix::ChooseModel), None)
        );
        assert_eq!(
            failure("not_found", "codex").fixes("codex", true, true),
            (None, None)
        );
        // Offline resends the exact parts (Try again);
        // update-needed's Check again leads while
        // Update agent cannot run. Without stored
        // parts neither paints (v1 `parts?.length`).
        assert_eq!(
            failure("offline", "network").fixes("codex", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(
            failure("offline", "network_edge").fixes("codex", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(
            failure("offline", "network").fixes("codex", false, false),
            (None, None)
        );
        assert_eq!(
            failure("update_needed", "codex").fixes("codex", false, true),
            (None, Some(ProblemFix::CheckAgain))
        );
        assert_eq!(
            failure("update_needed", "codex").fixes("codex", false, false),
            (None, None)
        );
        assert_eq!(
            failure("update_needed", "claude").fixes("codex", false, true),
            (None, None)
        );
        // Generic fold `internal` arm: Try again primary
        // when the parts are stored, none without them;
        // a daemon-worded subject ahead of v1's switch
        // keeps its own arm, so no generic retry paints.
        assert_eq!(
            failure("internal", "codex").fixes("codex", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(
            failure("internal", "codex").fixes("codex", false, false),
            (None, None)
        );
        assert_eq!(
            failure("internal", "antigravity_login").fixes("antigravity", false, true),
            (None, None)
        );
        // Its copy overrides the daemon's title/hint, and
        // its retry wears the fixed v1 label even when
        // the daemon named one (only ACP keeps its own).
        let internal = TurnFailure {
            error: "boom".to_owned(),
            problem: Some(TurnProblem {
                kind: "internal".to_owned(),
                title: Some("Daemon words".to_owned()),
                hint: Some("Daemon hint.".to_owned()),
                action: Some(("retry".to_owned(), "Run it again".to_owned())),
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            internal.view("codex"),
            (
                "Codex stopped before it could answer".to_owned(),
                "Send your message again. If it keeps happening, copy the details and report them."
                    .to_owned()
            )
        );
        assert_eq!(
            internal.fix_label(ProblemFix::TryAgain, "codex"),
            "Try again"
        );
        // Daemon-worded subject arms (v1 `copyFor`
        // ahead of the kind switch): group member,
        // file-not-responding and agent-update refusals
        // paint `retry` primary; a sign-in card paints
        // it only when the daemon named `retry`. No
        // stored parts paints none, as v1.
        for subject in [
            "group_member",
            "file_not_responding",
            "agent_update_failed",
            "agent_update_timed_out",
            "agent_update_running",
            "agent_update_disabled",
        ] {
            assert_eq!(
                failure("conflict", subject).fixes("codex", false, true),
                (Some(ProblemFix::TryAgain), None),
                "{subject}"
            );
            assert_eq!(
                failure("conflict", subject).fixes("codex", false, false),
                (None, None),
                "{subject}"
            );
        }
        assert_eq!(
            failure("conflict", "login_request").fixes("codex", false, true),
            (None, None)
        );
        // The daemon's `retry` label survives only on
        // the group-member and sign-in-card arms.
        let group = TurnFailure {
            error: "boom".to_owned(),
            problem: Some(TurnProblem {
                kind: "conflict".to_owned(),
                subject: Some("group_member".to_owned()),
                title: Some("Couldn't clone the repository".to_owned()),
                hint: Some("RpcCallError: clone failed".to_owned()),
                action: Some(("retry".to_owned(), "Copy it (850 MB)".to_owned())),
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            group.fix_label(ProblemFix::TryAgain, "codex"),
            "Copy it (850 MB)"
        );
        // Its jargon hint never paints; the arm's own
        // fallback body does, under the daemon title.
        assert_eq!(
            group.view("codex"),
            (
                "Couldn't clone the repository".to_owned(),
                "Try again. If it keeps happening, copy the details and report them.".to_owned()
            )
        );
        let card = TurnFailure {
            error: "The sign-in code expired".to_owned(),
            problem: Some(TurnProblem {
                kind: "conflict".to_owned(),
                subject: Some("login_request".to_owned()),
                action: Some(("retry".to_owned(), "Send a new code".to_owned())),
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            card.fixes("codex", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(
            card.fix_label(ProblemFix::TryAgain, "codex"),
            "Send a new code"
        );
        // No daemon title/hint: the arm's fallback
        // title, and the plain error as its body.
        assert_eq!(
            card.view("codex"),
            (
                "Couldn't send your message".to_owned(),
                "The sign-in code expired.".to_owned()
            )
        );
        // Subject-arm fallbacks with nothing daemon-
        // worded at all.
        assert_eq!(
            failure("conflict", "file_not_responding").view("codex"),
            (
                "That file isn't responding".to_owned(),
                "It may be on a stalled mount or still downloading. Try again in a moment."
                    .to_owned()
            )
        );
        assert_eq!(
            failure("conflict", "agent_update_running").view("codex"),
            (
                "Couldn't send your message".to_owned(),
                "Try again.".to_owned()
            )
        );
        // Kind `internal` keeps the subject arm's
        // button but v1 overrides its copy with the
        // stopped line, daemon words or not.
        let updating = TurnFailure {
            error: "boom".to_owned(),
            problem: Some(TurnProblem {
                kind: "internal".to_owned(),
                subject: Some("agent_update_failed".to_owned()),
                title: Some("Couldn't update Codex".to_owned()),
                hint: Some("The update failed.".to_owned()),
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            updating.fixes("codex", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(
            updating.view("codex"),
            (
                "Codex stopped before it could answer".to_owned(),
                "Send your message again. If it keeps happening, copy the details and report them."
                    .to_owned()
            )
        );
        assert_eq!(
            TurnFailure::default().fixes("codex", false, true),
            (None, None)
        );
        // ACP arm (v1 first, daemon-titled): no named
        // action resends as Try again; a named `retry`
        // keeps the daemon's label; another named
        // action paints none here; no stored parts
        // paints none. It outranks the native arms,
        // so a titled ACP signed_out never paints
        // Sign in.
        let acp = |action: Option<(String, String)>| TurnFailure {
            error: "boom".to_owned(),
            problem: Some(TurnProblem {
                kind: "signed_out".to_owned(),
                subject: Some("acp".to_owned()),
                title: Some("Agent stopped".to_owned()),
                action,
                ..TurnProblem::default()
            }),
        };
        assert_eq!(
            acp(None).fixes("acp", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(acp(None).fixes("acp", false, false), (None, None));
        let named = acp(Some(("retry".to_owned(), "Run it again".to_owned())));
        assert_eq!(
            named.fixes("acp", false, true),
            (Some(ProblemFix::TryAgain), None)
        );
        assert_eq!(named.fix_label(ProblemFix::TryAgain, "acp"), "Run it again");
        assert_eq!(
            acp(Some(("sign_in".to_owned(), "Sign in".to_owned()))).fixes("acp", false, true),
            (None, None)
        );
        // The wire action decodes off the entry.
        let parsed = TurnFailure::parse(
            &json!({"error":"boom","problem":{"kind":"internal",
                "title":"Agent stopped",
                "action":{"id":"retry","label":"Run it again"}}}),
            "error",
        )
        .expect("failure decoded");
        assert_eq!(
            parsed.problem.expect("problem").action,
            Some(("retry".to_owned(), "Run it again".to_owned()))
        );
        assert_eq!(ProblemFix::SignIn.label(), "Sign in");
        assert_eq!(ProblemFix::AnotherAccount.label(), "Use another account");
        assert_eq!(ProblemFix::ChooseModel.label(), "Choose another model");
        // The fold keeps the user parts verbatim for
        // the resend, attachment parts included.
        let turns = fold_entries(&[json!({"role":"user",
            "message":{"parts":[
                {"type":"attachment","asset_id":"a1"},
                {"type":"text","text":"again"}]}})]);
        assert_eq!(
            turns[0].user_parts,
            vec![
                json!({"type":"attachment","asset_id":"a1"}),
                json!({"type":"text","text":"again"}),
            ]
        );
        assert_eq!(ProblemFix::TryAgain.label(), "Try again");
        assert_eq!(ProblemFix::CheckAgain.label(), "Check again");
    }

    #[test]
    fn seed_tail_matches_fakedaemon_fixture() {
        let seed = seed_tail();
        assert_eq!(seed.len(), 5);
        assert_eq!(seed[4].at, "9:16 AM");
        assert!(seed[4].assistant.contains("`orders_cas_conflict_total`"));
    }
}

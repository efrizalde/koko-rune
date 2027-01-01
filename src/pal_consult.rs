//! Pal consultations in regular threads (v1 fcd3d08,
//! PR #2266): transcript `PalConsultationRow`, the
//! `pal_consultation_*` / `pal_mention_sent` event fold,
//! and the header participant stack + popover
//! (`ThreadParticipantsPopover`).
//!
//! A Pal tagged in a regular thread answers in place:
//! calm full-width prose behind a 2px left rule, never a
//! chat bubble. The daemon projection (`threads.get`
//! role `pal_consultation`) and the live events fold
//! into the same [`Consultation`] on the turn that
//! carried the mention; the header stack deduplicates
//! contributors in first-participation order (v1
//! `threadPalParticipants`).

use rune::{Color, El, Icon, col, el, icon, row};
use serde_json::Value;

use crate::pals_rpc::PalAvatar;
use crate::transcript::Turn;
use crate::{State, Tokens, glyph, label};

// Row glyphs (v1 transcript `T` + nav `N` + action
// `A`): alert triangle, check, hammer, rotate-ccw,
// copy docs, settings gear, thread-actions dots.
static ALERT: Icon = glyph(
    "pal-alert",
    r#"<path d="M12 3.5 22 20H2Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17.2" r="1.1" fill="currentColor"/>"#,
);
static CHECK: Icon = glyph(
    "pal-check",
    r#"<path d="m4.5 12.5 5 5L19.5 7" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static HAMMER: Icon = glyph(
    "pal-hammer",
    r#"<path d="m14.5 4.5 5 5M12 7l5 5-8.5 8.5a2.1 2.1 0 0 1-3-3Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M13.5 3.5c2 .3 3.7 1.3 5 3l-2.5 2.5-5-5Z" fill="currentColor" fill-opacity="0.45" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#,
);
static ROTATE_CCW: Icon = glyph(
    "pal-rotate-ccw",
    r#"<path d="M4 5v5h5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.6 15a8 8 0 1 0-.6-5L4 10" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static COPY_DOCS: Icon = glyph(
    "pal-copy",
    r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2"/><path d="M15.5 8.5v-2a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static GEAR: Icon = glyph(
    "pal-gear",
    r#"<circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.5 5.5l2.1 2.1M16.4 16.4l2.1 2.1M18.5 5.5l-2.1 2.1M7.6 16.4l-2.1 2.1" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static DOTS: Icon = glyph(
    "pal-dots",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
);

/// Consultation lifecycle (v1 `PalConsultationStatus`;
/// the wire default is `running`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    /// The lane is still answering.
    #[default]
    Running,
    /// Settled with a reply.
    Completed,
    /// Stopped before it finished; partial text stands.
    Stopped,
    /// Could not respond; `error` names why.
    Failed,
}

impl Status {
    fn parse(wire: &str) -> Self {
        match wire {
            "completed" => Self::Completed,
            "stopped" => Self::Stopped,
            "failed" => Self::Failed,
            _ => Self::Running,
        }
    }
}

/// One tool the lane used (v1
/// `PalConsultationToolActivity`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolActivity {
    /// Daemon activity id; delta upserts key on it.
    pub id: String,
    /// Tool name as projected ("Read", "Search").
    pub name: String,
    /// One-line detail ("src/auth/session.ts").
    pub summary: String,
    /// Settled; false = still in flight.
    pub completed: bool,
    /// Settled in error.
    pub is_error: bool,
}

impl ToolActivity {
    fn parse(value: &Value) -> Self {
        Self {
            id: str_field(value, "id").to_owned(),
            name: str_field(value, "name").to_owned(),
            summary: str_field(value, "summary").to_owned(),
            completed: value
                .get("completed")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            is_error: value
                .get("is_error")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }
}

/// One Pal's answer inside a regular thread (v1
/// `PalConsultationBlock`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Consultation {
    /// Consultation id (the entry/event identity).
    pub id: String,
    /// User message that tagged the Pal.
    pub source_message_id: String,
    /// The Pal consulted.
    pub pal_id: String,
    /// Snapshot name at consult time; the live Pal's
    /// name wins when it still exists.
    pub pal_name: String,
    /// Snapshot avatar; `None` paints the hue initial.
    pub pal_avatar: Option<PalAvatar>,
    /// Snapshot hue for the initial disc.
    pub pal_hue: Option<u32>,
    /// The lane thread the answer ran in.
    pub lane_thread_id: String,
    /// Reply markdown (streaming while running).
    pub text: String,
    /// Lifecycle state.
    pub status: Status,
    /// Failure line when `Failed`.
    pub error: Option<String>,
    /// Wall time once settled, when the daemon sent it.
    pub duration_ms: Option<i64>,
    /// Tool activity, in arrival order.
    pub tools: Vec<ToolActivity>,
    /// Header clock ("2:10 PM"); empty when unparseable.
    pub at: String,
    /// Raw ISO stamp; participant `lastAt` ordering.
    pub at_raw: String,
    /// Daemon event seq; 0 when unknown.
    pub seq: i64,
}

impl Consultation {
    /// Display name: live Pal first, then the snapshot,
    /// then plain "Pal" (v1 `displayName`).
    fn display_name<'a>(&'a self, live: Option<&'a crate::pals_ui::Pal>) -> &'a str {
        if let Some(pal) = live
            && !pal.name.is_empty()
        {
            return &pal.name;
        }
        if self.pal_name.is_empty() {
            "Pal"
        } else {
            &self.pal_name
        }
    }

    /// The tool still in flight, newest first (v1
    /// `lastActiveTool`): its summary is the live status.
    fn active_tool(&self) -> Option<&ToolActivity> {
        self.tools.iter().rev().find(|tool| !tool.completed)
    }

    /// Spoken row summary (v1 `statusAnnouncement`).
    fn announcement(&self, name: &str) -> String {
        match self.status {
            Status::Running => match self.active_tool() {
                Some(tool) if !tool.summary.is_empty() => {
                    format!("{name}, working: {}", tool.summary)
                }
                _ => format!("{name}, working"),
            },
            Status::Failed => match &self.error {
                Some(error) if !error.is_empty() => {
                    format!("{name}, could not respond: {error}")
                }
                _ => format!("{name}, could not respond"),
            },
            Status::Stopped => format!("{name}, stopped"),
            Status::Completed => format!("{name}, replied"),
        }
    }
}

/// One contributor in the header stack (v1
/// `ThreadPalParticipant`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    /// The Pal.
    pub pal_id: String,
    /// Latest snapshot name.
    pub pal_name: String,
    /// Latest snapshot avatar.
    pub pal_avatar: Option<PalAvatar>,
    /// Latest snapshot hue.
    pub pal_hue: Option<u32>,
    /// Newest consultation stamp (ISO, lexicographic).
    pub last_at: String,
    /// Any consultation still running.
    pub active: bool,
    /// Consultations contributed.
    pub count: usize,
}

/// Row-local UI state that must survive transcript
/// refetches (v1 row state + menu/popover opens).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ui {
    /// Consultations whose tool panel is expanded.
    pub tools_open: Vec<String>,
    /// Consultation whose action menu is open.
    pub menu_for: Option<String>,
    /// Header participants popover open on this thread
    /// id; keyed so a thread switch never inherits it.
    pub participants_open: Option<String>,
    /// Stop sent, awaiting settle ("Stopping…").
    pub stopping: Vec<String>,
    /// Retry sent, awaiting settle ("Retrying…").
    pub retrying: Vec<String>,
    /// Icon under the pointer, for the v1 hover pose
    /// (`threadActions` pop, `settings` gear turn,
    /// `regenerate` spin, `copyMessage` nudge).
    pub hover_icon: Option<String>,
    /// Mention inserts queued for the composer lane:
    /// (pal id, name, reply-to consultation). The draft
    /// already carries the `@Name` text; the composer
    /// chip/send wiring consumes this queue.
    pub pending_mentions: Vec<(String, String, Option<String>)>,
}

impl Ui {
    fn toggle_tools(&mut self, id: &str) {
        if let Some(at) = self.tools_open.iter().position(|open| open == id) {
            self.tools_open.remove(at);
        } else {
            self.tools_open.push(id.to_owned());
        }
    }
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn opt_str(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn parse_tools(value: Option<&Value>) -> Vec<ToolActivity> {
    value
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(ToolActivity::parse).collect())
        .unwrap_or_default()
}

fn parse_avatar(value: &Value) -> Option<PalAvatar> {
    value
        .get("pal_avatar")
        .filter(|avatar| !avatar.is_null())
        .map(|avatar| PalAvatar::parse(Some(avatar)))
}

fn parse_hue(value: &Value) -> Option<u32> {
    value
        .get("pal_hue")
        .and_then(Value::as_u64)
        .and_then(|hue| u32::try_from(hue).ok())
}

/// Decode one `threads.get` entry (role
/// `pal_consultation`); `clock` is the header stamp the
/// transcript fold already rendered.
#[must_use]
pub fn from_entry(entry: &Value, clock: &str) -> Consultation {
    Consultation {
        id: str_field(entry, "id").to_owned(),
        source_message_id: str_field(entry, "source_message_id").to_owned(),
        pal_id: str_field(entry, "pal_id").to_owned(),
        pal_name: str_field(entry, "pal_name").to_owned(),
        pal_avatar: parse_avatar(entry),
        pal_hue: parse_hue(entry),
        lane_thread_id: str_field(entry, "lane_thread_id").to_owned(),
        text: str_field(entry, "text").to_owned(),
        status: Status::parse(str_field(entry, "status")),
        error: opt_str(entry, "error"),
        duration_ms: entry.get("duration_ms").and_then(Value::as_i64),
        tools: parse_tools(entry.get("tools")),
        at: clock.to_owned(),
        at_raw: str_field(entry, "at").to_owned(),
        seq: entry.get("seq").and_then(Value::as_i64).unwrap_or(0),
    }
}

/// Structured mentions on a user entry/event (v1
/// `pal_mentions`): (pal id, display name) pairs.
#[must_use]
pub fn mentions_of(value: &Value) -> Vec<(String, String)> {
    value
        .get("pal_mentions")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = str_field(row, "pal_id");
                    (!id.is_empty())
                        .then(|| (id.to_owned(), str_field(row, "display_name").to_owned()))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Attach a consultation to its turn: the turn whose
/// user message tagged the Pal, else the latest turn,
/// else a fresh turn of its own. A second copy of the
/// same id replaces the first (refetch reconcile).
pub fn attach(turns: &mut Vec<Turn>, consultation: Consultation) {
    for turn in turns.iter_mut() {
        if let Some(slot) = turn
            .consultations
            .iter_mut()
            .find(|held| held.id == consultation.id)
        {
            *slot = consultation;
            return;
        }
    }
    let at = turns
        .iter()
        .rposition(|turn| {
            !consultation.source_message_id.is_empty() && turn.id == consultation.source_message_id
        })
        .or_else(|| turns.len().checked_sub(1));
    match at {
        Some(at) => turns[at].consultations.push(consultation),
        None => {
            let mut turn = Turn::default();
            turn.consultations.push(consultation);
            turns.push(turn);
        }
    }
}

fn find_mut<'a>(turns: &'a mut [Turn], id: &str) -> Option<&'a mut Consultation> {
    turns
        .iter_mut()
        .flat_map(|turn| turn.consultations.iter_mut())
        .find(|held| held.id == id)
}

/// Fold one live thread event (v1 `applyEvent` Pal
/// arms). Returns true when the event was a Pal
/// consultation/mention kind, handled or already held.
/// `clock` renders the started row's header stamp.
pub fn apply_event(turns: &mut Vec<Turn>, event: &Value, clock: &str) -> bool {
    match str_field(event, "kind") {
        "pal_mention_sent" => {
            let message_id = str_field(event, "message_id");
            if !turns.iter().any(|turn| turn.id == message_id) {
                let text = event
                    .pointer("/message/parts")
                    .and_then(Value::as_array)
                    .map(|parts| {
                        parts
                            .iter()
                            .filter_map(|part| part.get("text").and_then(Value::as_str))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                turns.push(Turn {
                    user: text,
                    user_at: clock.to_owned(),
                    id: message_id.to_owned(),
                    user_seq: event.get("seq").and_then(Value::as_i64).unwrap_or(0),
                    pal_mentions: mentions_of(event),
                    ..Turn::default()
                });
            }
            true
        }
        "pal_consultation_started" => {
            let id = str_field(event, "consultation_id");
            if find_mut(turns, id).is_none() {
                attach(
                    turns,
                    Consultation {
                        id: id.to_owned(),
                        source_message_id: str_field(event, "source_message_id").to_owned(),
                        pal_id: str_field(event, "pal_id").to_owned(),
                        pal_name: str_field(event, "pal_name").to_owned(),
                        pal_avatar: parse_avatar(event),
                        pal_hue: parse_hue(event),
                        lane_thread_id: str_field(event, "lane_thread_id").to_owned(),
                        at: clock.to_owned(),
                        at_raw: str_field(event, "at").to_owned(),
                        seq: event.get("seq").and_then(Value::as_i64).unwrap_or(0),
                        ..Consultation::default()
                    },
                );
            }
            true
        }
        "pal_consultation_delta" => {
            if let Some(held) = find_mut(turns, str_field(event, "consultation_id")) {
                if let Some(delta) = event.get("text_delta").and_then(Value::as_str) {
                    held.text.push_str(delta);
                }
                if let Some(tool) = event.get("tool_activity").filter(|tool| !tool.is_null()) {
                    let tool = ToolActivity::parse(tool);
                    match held.tools.iter_mut().find(|held| held.id == tool.id) {
                        Some(slot) => *slot = tool,
                        None => held.tools.push(tool),
                    }
                }
            }
            true
        }
        "pal_consultation_completed" => {
            if let Some(held) = find_mut(turns, str_field(event, "consultation_id")) {
                held.status = Status::parse(str_field(event, "status"));
                let text = str_field(event, "text");
                // A stopped lane with no final text keeps
                // what streamed (v1 completed fold).
                if !(held.status == Status::Stopped && text.is_empty()) {
                    held.text = text.to_owned();
                }
                held.error = opt_str(event, "error");
                held.duration_ms = event.get("duration_ms").and_then(Value::as_i64);
                let tools = parse_tools(event.get("tools"));
                if !tools.is_empty() {
                    held.tools = tools;
                }
            }
            true
        }
        _ => false,
    }
}

/// Contributors deduplicated by Pal in
/// first-participation order (v1
/// `threadPalParticipants`).
#[must_use]
pub fn participants(turns: &[Turn]) -> Vec<Participant> {
    let mut out: Vec<Participant> = Vec::new();
    for consultation in turns.iter().flat_map(|turn| &turn.consultations) {
        match out
            .iter_mut()
            .find(|held| held.pal_id == consultation.pal_id)
        {
            None => out.push(Participant {
                pal_id: consultation.pal_id.clone(),
                pal_name: consultation.pal_name.clone(),
                pal_avatar: consultation.pal_avatar.clone(),
                pal_hue: consultation.pal_hue,
                last_at: consultation.at_raw.clone(),
                active: consultation.status == Status::Running,
                count: 1,
            }),
            Some(held) => {
                if !consultation.pal_name.is_empty() {
                    held.pal_name.clone_from(&consultation.pal_name);
                }
                held.pal_avatar.clone_from(&consultation.pal_avatar);
                held.pal_hue = consultation.pal_hue;
                if consultation.at_raw >= held.last_at {
                    held.last_at.clone_from(&consultation.at_raw);
                }
                held.active = held.active || consultation.status == Status::Running;
                held.count += 1;
            }
        }
    }
    out
}

/// Any consultation still running (composer Stop
/// routing, v1 `activePalConsultations`).
#[must_use]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "composer Stop routing wires this next")
)]
pub fn any_running(turns: &[Turn]) -> bool {
    turns
        .iter()
        .flat_map(|turn| &turn.consultations)
        .any(|held| held.status == Status::Running)
}

/// A turn that only tagged Pals: no primary-agent work,
/// so it never paints the working header (v1 pal-only
/// turn rule).
#[must_use]
pub fn pal_only_turn(turn: &Turn) -> bool {
    (!turn.pal_mentions.is_empty() || !turn.consultations.is_empty())
        && !turn.continuation
        && turn.assistant.is_empty()
        && turn.tools.is_empty()
}

fn tool_summary(count: usize) -> String {
    if count == 1 {
        "Used 1 tool".to_owned()
    } else {
        format!("Used {count} tools")
    }
}

/// Avatar at `size`: the live Pal when it still exists,
/// else the consultation snapshot (v1 `PalAvatar` /
/// `PalAvatarView` split).
fn avatar_el(
    s: &State,
    pal_id: &str,
    name: &str,
    avatar: Option<&PalAvatar>,
    hue: Option<u32>,
    size: f32,
    t: Tokens,
) -> El {
    if let Some(pal) = s.pals_ui.pals.iter().find(|pal| pal.id == pal_id) {
        return crate::pals_ui::avatar(pal, size, None, t);
    }
    let snapshot = avatar.cloned().unwrap_or(PalAvatar::Unknown {
        kind: String::new(),
    });
    crate::pals_ui::avatar_for(
        name,
        pal_id,
        &snapshot,
        hue,
        crate::settings::On::No,
        size,
        None,
        t,
    )
}

/// Ghost small button (v1 kit `Button variant=ghost
/// size=sm`); `secondary` fills and rims it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn text_button(
    key: String,
    text: &str,
    spoken: String,
    secondary: bool,
    disabled: bool,
    t: Tokens,
) -> El {
    let mut button = row()
        .key(key)
        .role("button")
        .label(spoken)
        .h(26.0)
        .items_center()
        .px(8.0)
        .radius(7.0)
        .hover(t.wash(0.037));
    if secondary {
        button = button.fill(t.wash(0.06)).border(1.0, t.wash(0.08));
    }
    if disabled {
        button = button.opacity(0.55);
    }
    button.child(label(text, 13.0, 500.0, t.dim(0.78)))
}

/// One consultation row (v1 `PalConsultationRow`):
/// header, expandable tools, full-width prose, failed /
/// stopped lines, settled action row.
#[must_use]
pub fn row_el(s: &State, consultation: &Consultation, t: Tokens) -> El {
    let live = s
        .pals_ui
        .pals
        .iter()
        .find(|pal| pal.id == consultation.pal_id);
    let name = consultation.display_name(live).to_owned();
    let running = consultation.status == Status::Running;
    let failed = consultation.status == Status::Failed;
    let stopped = consultation.status == Status::Stopped;
    // Unified card shell (feac857 PalConsultationRow):
    // padding 12, 1px border, radius 12; the settled
    // edge is borderLight, failed/running keep their
    // tinted edge. The old 2px left rule is gone.
    let rule = if failed {
        t.red.alpha(0.55)
    } else if running {
        t.accent().alpha(0.65)
    } else {
        t.border_light()
    };
    let mut out = col()
        .key(format!("pal-consultation:{}", consultation.id))
        .role("article")
        .label(consultation.announcement(&name))
        .w_full()
        .gap(6.0)
        .padding(12.0)
        .radius(crate::output_view::CARD_RADIUS)
        .border(1.0, rule);

    // Header: avatar (details press when the Pal lives),
    // name, Pal chip, clock, live status + Stop.
    let mut avatar = el()
        .key(format!("pal-consultation-avatar:{}", consultation.id))
        .child(avatar_el(
            s,
            &consultation.pal_id,
            &name,
            consultation.pal_avatar.as_ref(),
            consultation.pal_hue,
            22.0,
            t,
        ));
    if live.is_some() {
        let pal_id = consultation.pal_id.clone();
        avatar = avatar
            .role("button")
            .label(format!("Open {name} details"))
            .on_press(move |s: &mut State| {
                s.pals_ui.intent = Some(crate::pals_ui::Intent::OpenSettings(pal_id.clone()));
            });
    }
    let mut header = row()
        .items_center()
        .gap(8.0)
        .child(avatar)
        .child(
            label(&name, 14.0, 600.0, t.text)
                .font(crate::font(14.0, 600.0).lh(18.0))
                .shrink()
                .truncate(),
        )
        // The Pal pill is a plain 12px secondary label
        // now (feac857), no chip fill.
        .child(label("Pal", 12.0, 400.0, t.dim(0.68)));
    if !consultation.at.is_empty() {
        header = header.child(label(&consultation.at, 12.0, 400.0, t.muted(0.55)));
    }
    if running {
        let status = consultation
            .active_tool()
            .map(|tool| tool.summary.as_str())
            .filter(|summary| !summary.is_empty())
            .unwrap_or("Working…")
            .to_owned();
        let stopping = s.pal_consult.stopping.contains(&consultation.id);
        let id = consultation.id.clone();
        // Working glyph: accent disc breathing on the
        // frame clock (v1 `WorkingGlyph` 14px accent).
        #[expect(
            clippy::cast_possible_truncation,
            reason = "pulse alpha in [0.45, 1]; f32 paint precision is enough"
        )]
        let pulse = (0.725 + 0.275 * (s.orbit_ms / 450.0).sin()) as f32;
        header = header
            .child(
                el().size(14.0, 14.0).center().child(
                    el().size(7.0, 7.0)
                        .radius(3.5)
                        .fill(t.accent().alpha(pulse)),
                ),
            )
            .child(
                label(&status, 12.0, 400.0, t.muted(0.8))
                    .key(format!("pal-consultation-status:{}", consultation.id))
                    .shrink()
                    .truncate(),
            )
            .child(el().grow(1.0))
            .child(
                text_button(
                    format!("pal-consultation-stop:{}", consultation.id),
                    if stopping { "Stopping…" } else { "Stop" },
                    format!("Stop {name}"),
                    false,
                    stopping,
                    t,
                )
                .on_press(move |s: &mut State| stop(s, &id)),
            );
    }
    out = out.child(header);

    // Expandable tool activity.
    if !consultation.tools.is_empty() {
        let open = s.pal_consult.tools_open.contains(&consultation.id);
        let id = consultation.id.clone();
        let summary = tool_summary(consultation.tools.len());
        let mut tools = col().gap(2.0).child(
            row()
                .key(format!("pal-consultation-tools-toggle:{}", consultation.id))
                .role("button")
                .label(summary.clone())
                .items_center()
                .gap(6.0)
                .py(2.0)
                .on_press(move |s: &mut State| s.pal_consult.toggle_tools(&id))
                .child(label(&summary, 12.0, 400.0, t.muted(0.72)))
                .child(
                    icon(if open { &crate::CHEV_D } else { &crate::CHEV_R }, 12.0)
                        .color(t.muted(0.65)),
                ),
        );
        if open {
            let mut panel = col()
                .key(format!("pal-consultation-tools-panel:{}", consultation.id))
                .gap(4.0)
                .pl(10.0)
                .pt(2.0)
                .pb(4.0)
                .border_sides([0.0, 0.0, 0.0, 1.0], t.wash(0.10));
            for tool in &consultation.tools {
                let (glyph, color) = if tool.is_error {
                    (&ALERT, t.red)
                } else if tool.completed {
                    (&CHECK, t.green)
                } else {
                    (&HAMMER, t.muted(0.6))
                };
                let mut line = row()
                    .key(format!("pal-consultation-tool:{}", tool.id))
                    .items_center()
                    .gap(6.0)
                    .child(icon(glyph, 12.0).color(color))
                    .child(label(&tool.name, 12.0, 500.0, t.text));
                if !tool.summary.is_empty() {
                    line = line.child(
                        label(&tool.summary, 12.0, 400.0, t.muted(0.75))
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    );
                }
                panel = panel.child(line);
            }
            tools = tools.child(panel);
        }
        out = out.child(tools);
    }

    // Full-width reading prose, never a bubble.
    if !consultation.text.trim().is_empty() {
        out = out.child(
            crate::transcript::markdown_el(
                &format!("pal-consultation-body:{}", consultation.id),
                &consultation.text,
                t,
                &crate::transcript::ReaderState {
                    details: &s.details_open,
                    wrap: &s.code_wrap,
                    expanded: &s.code_expanded,
                    diff_collapsed: &s.diff_collapsed,
                    copied: &s.copied_at,
                },
            )
            .w_full(),
        );
    }

    let retrying = s.pal_consult.retrying.contains(&consultation.id);
    if failed {
        let id = consultation.id.clone();
        out = out.child(
            row()
                .key(format!("pal-consultation-error:{}", consultation.id))
                .role("alert")
                .items_center()
                .gap(8.0)
                .pt(2.0)
                .child(icon(&ALERT, 13.0).color(t.red))
                .child(
                    label(
                        consultation
                            .error
                            .as_deref()
                            .filter(|error| !error.is_empty())
                            .unwrap_or("This Pal could not respond."),
                        12.0,
                        400.0,
                        t.red,
                    )
                    .shrink()
                    .truncate(),
                )
                .child(
                    text_button(
                        format!("pal-consultation-retry:{}", consultation.id),
                        if retrying { "Retrying…" } else { "Retry" },
                        format!("Retry {name}"),
                        true,
                        retrying,
                        t,
                    )
                    .on_press(move |s: &mut State| retry(s, &id)),
                ),
        );
    }
    if stopped {
        let id = consultation.id.clone();
        out = out.child(
            row()
                .key(format!("pal-consultation-stopped:{}", consultation.id))
                .items_center()
                .gap(8.0)
                .pt(2.0)
                .child(label("Stopped", 12.0, 400.0, t.muted(0.72)))
                .child(
                    text_button(
                        format!("pal-consultation-retry:{}", consultation.id),
                        if retrying { "Retrying…" } else { "Retry" },
                        format!("Retry {name}"),
                        false,
                        retrying,
                        t,
                    )
                    .on_press(move |s: &mut State| retry(s, &id)),
                ),
        );
    }

    // Settled action row: Reply, Copy, overflow menu.
    if !running {
        out = out.child(action_row(s, consultation, &name, live.is_some(), t));
    }
    out
}

/// Hover pose for a row icon (v1 `ICON_POSES`):
/// threadActions pop, settings gear turn, regenerate
/// spin-ccw, copyMessage diagonal nudge. Reduced motion
/// rests (the transform simply never applies).
fn posed(s: &State, key: &str, glyph: &'static Icon, size: f32, color: Color) -> El {
    let mut el = icon(glyph, size).color(color);
    if s.reduced_motion || s.pal_consult.hover_icon.as_deref() != Some(key) {
        return el;
    }
    let pose = key.rsplit(':').next().unwrap_or_default();
    el = match pose {
        "settings" => el.rotate(45.0_f32.to_radians()).scale(1.08),
        "regenerate" => el.rotate(-180.0_f32.to_radians()).scale(1.05),
        "copy" => el.offset(1.5, -1.5).scale(1.06),
        _ => el.scale(1.12),
    };
    el.scale_motion(rune::Anim::new(rune::Curve::tween(
        0.15,
        rune::Easing::cubic(0.0, 0.0, 0.58, 1.0),
    )))
    .rotate_motion(rune::Anim::new(rune::Curve::tween(
        0.15,
        rune::Easing::cubic(0.0, 0.0, 0.58, 1.0),
    )))
    .offset_motion(rune::Anim::new(rune::Curve::tween(
        0.15,
        rune::Easing::cubic(0.0, 0.0, 0.58, 1.0),
    )))
}

fn hover_track(key: String) -> impl Fn(&mut State, bool, &mut rune::Tx) {
    move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
        if hovered {
            s.pal_consult.hover_icon = Some(key.clone());
        } else if s.pal_consult.hover_icon.as_deref() == Some(key.as_str()) {
            s.pal_consult.hover_icon = None;
        }
    }
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn action_row(s: &State, consultation: &Consultation, name: &str, live: bool, t: Tokens) -> El {
    let id = consultation.id.clone();
    let reply_name = name.to_owned();
    let reply_pal = consultation.pal_id.clone();
    let mut actions = row().items_center().gap(4.0).mt(2.0).ml(-6.0).child(
        text_button(
            format!("pal-consultation-reply:{}", consultation.id),
            "Reply",
            format!("Reply to {name}"),
            false,
            false,
            t,
        )
        .on_press(move |s: &mut State| {
            insert_mention(s, &reply_pal, &reply_name, Some(id.clone()));
        }),
    );
    if !consultation.text.trim().is_empty() {
        let text = consultation.text.clone();
        let key = format!("pal-consultation-copy:{}:copy", consultation.id);
        actions = actions.child(
            el().key(format!("pal-consultation-copy:{}", consultation.id))
                .role("button")
                .label(format!("Copy {name} reply"))
                .size(26.0, 26.0)
                .radius(7.0)
                .center()
                .hover(t.wash(0.037))
                .on_hover_change(hover_track(key.clone()))
                .on_press(move |s: &mut State| copy_reply(s, &text))
                .child(posed(s, &key, &COPY_DOCS, 13.5, t.muted(1.0))),
        );
    }
    let menu_open = s.pal_consult.menu_for.as_deref() == Some(consultation.id.as_str());
    let menu_id = consultation.id.clone();
    let key = format!("pal-consultation-menu:{}:threadActions", consultation.id);
    actions = actions.child(
        el().key(format!("pal-consultation-menu:{}", consultation.id))
            .role("button")
            .label(format!("More actions for {name}"))
            .size(26.0, 26.0)
            .radius(7.0)
            .center()
            .hover(t.wash(0.037))
            .fill(if menu_open {
                t.wash(0.06)
            } else {
                Color::TRANSPARENT
            })
            .on_hover_change(hover_track(key.clone()))
            .on_press(move |s: &mut State| {
                s.pal_consult.menu_for =
                    if s.pal_consult.menu_for.as_deref() == Some(menu_id.as_str()) {
                        None
                    } else {
                        Some(menu_id.clone())
                    };
            })
            .child(posed(s, &key, &DOTS, 13.5, t.muted(1.0))),
    );
    let mut out = col().child(actions);
    if menu_open {
        out = out.child(menu_el(s, consultation, live, t));
    }
    out
}

/// Overflow menu (v1 Menu minWidth 176): View Pal
/// details, Retry (completed only), Copy.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn menu_el(s: &State, consultation: &Consultation, live: bool, t: Tokens) -> El {
    let mut menu = col()
        .key(format!("pal-consultation-menu-panel:{}", consultation.id))
        .w(176.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    if live {
        let pal_id = consultation.pal_id.clone();
        let key = format!("pal-consultation-details:{}:settings", consultation.id);
        menu = menu
            .child(
                menu_row(
                    s,
                    format!("pal-consultation-details:{}", consultation.id),
                    &key,
                    &GEAR,
                    "View Pal details",
                    false,
                    t,
                )
                .on_press(move |s: &mut State| {
                    s.pal_consult.menu_for = None;
                    s.pals_ui.intent = Some(crate::pals_ui::Intent::OpenSettings(pal_id.clone()));
                }),
            )
            .child(el().h(1.0).mx(6.0).my(4.0).fill(t.wash(0.08)));
    }
    if consultation.status == Status::Completed {
        let id = consultation.id.clone();
        let retrying = s.pal_consult.retrying.contains(&consultation.id);
        let key = format!("pal-consultation-menu-retry:{}:regenerate", consultation.id);
        menu = menu.child(
            menu_row(
                s,
                format!("pal-consultation-menu-retry:{}", consultation.id),
                &key,
                &ROTATE_CCW,
                if retrying { "Retrying…" } else { "Retry" },
                retrying,
                t,
            )
            .on_press(move |s: &mut State| {
                s.pal_consult.menu_for = None;
                retry(s, &id);
            }),
        );
    }
    let text = consultation.text.clone();
    let empty = text.trim().is_empty();
    let key = format!("pal-consultation-menu-copy:{}:copy", consultation.id);
    menu.child(
        menu_row(
            s,
            format!("pal-consultation-menu-copy:{}", consultation.id),
            &key,
            &COPY_DOCS,
            "Copy",
            empty,
            t,
        )
        .on_press(move |s: &mut State| {
            s.pal_consult.menu_for = None;
            if !empty {
                copy_reply(s, &text);
            }
        }),
    )
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
fn menu_row(
    s: &State,
    key: String,
    pose_key: &str,
    glyph: &'static Icon,
    text: &str,
    disabled: bool,
    t: Tokens,
) -> El {
    let mut row = row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(8.0)
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.037))
        .on_hover_change(hover_track(pose_key.to_owned()))
        .child(posed(s, pose_key, glyph, 13.5, t.muted(1.0)))
        .child(label(text, 13.0, 400.0, t.text));
    if disabled {
        row = row.opacity(0.45);
    }
    row
}

fn copy_reply(s: &mut State, text: &str) {
    if let Err(reason) = crate::copy_file::write_clipboard_text(text) {
        s.rest.notice = Some(format!("Copy failed · {reason}"));
    }
}

/// Mention insert (v1 `requestInsertPalMention`): the
/// draft gains `@Name ` and the structured pick queues
/// for the composer lane's chip + `pal_mentions` send.
pub fn insert_mention(s: &mut State, pal_id: &str, name: &str, reply_to: Option<String>) {
    if !s.draft.text.is_empty() && !s.draft.text.ends_with(char::is_whitespace) {
        s.draft.text.push(' ');
    }
    s.draft.text.push('@');
    s.draft.text.push_str(name);
    s.draft.text.push(' ');
    s.pal_consult
        .pending_mentions
        .push((pal_id.to_owned(), name.to_owned(), reply_to));
    s.pal_consult.participants_open = None;
}

fn stop(s: &mut State, id: &str) {
    if s.pal_consult.stopping.iter().any(|held| held == id) {
        return;
    }
    let thread_id = crate::current_thread_id(s);
    let sent = !thread_id.is_empty()
        && s.client.as_ref().is_some_and(|client| {
            client
                .commands
                .send(crate::daemon::Command::PalConsultation {
                    thread_id,
                    consultation_id: id.to_owned(),
                    retry: false,
                })
                .is_ok()
        });
    if sent {
        s.pal_consult.stopping.push(id.to_owned());
    } else {
        s.rest.notice = Some("Not connected to kokod — stop not sent.".to_owned());
    }
}

fn retry(s: &mut State, id: &str) {
    if s.pal_consult.retrying.iter().any(|held| held == id) {
        return;
    }
    let thread_id = crate::current_thread_id(s);
    let sent = !thread_id.is_empty()
        && s.client.as_ref().is_some_and(|client| {
            client
                .commands
                .send(crate::daemon::Command::PalConsultation {
                    thread_id,
                    consultation_id: id.to_owned(),
                    retry: true,
                })
                .is_ok()
        });
    if sent {
        s.pal_consult.retrying.push(id.to_owned());
    } else {
        s.rest.notice = Some("Not connected to kokod — retry not sent.".to_owned());
    }
}

/// Stop/retry settle: clear the busy mark; a refusal
/// names itself (v1 `toastProblem`).
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "v1-shaped flag parameter; an enum would only rename it"
)]
pub fn settled(s: &mut State, id: &str, retry: bool, result: &Result<(), String>) {
    let busy = if retry {
        &mut s.pal_consult.retrying
    } else {
        &mut s.pal_consult.stopping
    };
    busy.retain(|held| held != id);
    if let Err(reason) = result {
        s.rest.notice = Some(format!(
            "{} failed · {reason}",
            if retry { "Retry" } else { "Stop" }
        ));
    }
}

/// Header participant stack (v1 trigger): up to three
/// overlapping 18px avatars in 21px ringed slots
/// stepping 15, then a `+N` disc. `None` when no Pal
/// has contributed.
#[must_use]
pub fn stack_el(s: &State, t: Tokens) -> Option<El> {
    // Regular threads only: never the new-chat surface
    // (stale transcript) or a subagent child (v1 hides
    // the stack there; Pal/group have their own chrome).
    if s.new_chat
        || s.thread_at(s.selected)
            .is_some_and(|thread| thread.subagent)
    {
        return None;
    }
    let held = participants(&s.transcript);
    if held.is_empty() {
        return None;
    }
    let visible = held.len().min(3);
    let extra = held.len() - visible;
    let slots = visible + usize::from(extra > 0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "slot count is at most 4; f32 paint precision is enough"
    )]
    let width = (slots - 1) as f32 * 15.0 + 21.0;
    let summary = if held.len() == 1 {
        "1 Pal in this thread".to_owned()
    } else {
        format!("{} Pals in this thread", held.len())
    };
    let mut stack = el().key("thread-participants-stack").size(width, 21.0);
    for (index, participant) in held.iter().take(visible).enumerate() {
        let name = if participant.pal_name.is_empty() {
            "Pal"
        } else {
            &participant.pal_name
        };
        #[expect(
            clippy::cast_precision_loss,
            reason = "slot index is at most 2; f32 paint precision is enough"
        )]
        let left = index as f32 * 15.0;
        stack = stack.child(
            el().key(format!("thread-participant-avatar:{}", participant.pal_id))
                .size(21.0, 21.0)
                .radius(10.5)
                .border(1.5, t.frame)
                .center()
                .child(avatar_el(
                    s,
                    &participant.pal_id,
                    name,
                    participant.pal_avatar.as_ref(),
                    participant.pal_hue,
                    18.0,
                    t,
                ))
                .absolute(left, 0.0),
        );
    }
    if extra > 0 {
        #[expect(
            clippy::cast_precision_loss,
            reason = "slot index is at most 3; f32 paint precision is enough"
        )]
        let left = visible as f32 * 15.0;
        stack = stack.child(
            row()
                .key("thread-participants-extra")
                .h(21.0)
                .min_w(21.0)
                .items_center()
                .justify_center()
                .px(4.0)
                .radius(10.5)
                .fill(t.wash(0.08))
                .border(1.5, t.frame)
                .child(label(&format!("+{extra}"), 10.0, 600.0, t.text))
                .absolute(left, 0.0),
        );
    }
    Some(
        row()
            .key("thread-participants-trigger")
            .role("button")
            .label(summary)
            .h(26.0)
            .items_center()
            .px(4.0)
            .radius(13.0)
            .hover(t.wash(0.037))
            .on_press(|s: &mut State| {
                let thread_id = crate::current_thread_id(s);
                s.pal_consult.participants_open =
                    if s.pal_consult.participants_open.as_deref() == Some(thread_id.as_str()) {
                        None
                    } else {
                        Some(thread_id)
                    };
            })
            .child(stack),
    )
}

/// Participants popover (v1 Menu minWidth 280, align
/// end): primary agent row, separator, contributor
/// rows with Mention / Details.
#[must_use]
pub fn popover_el(s: &State, t: Tokens) -> Option<El> {
    if s.pal_consult.participants_open.as_deref() != Some(crate::current_thread_id(s).as_str()) {
        return None;
    }
    let held = participants(&s.transcript);
    if held.is_empty() {
        return None;
    }
    let thread = s.thread_at(s.selected);
    let provider = thread.map_or("", |thread| thread.provider_kind.as_str());
    let primary = crate::AGENT_KINDS
        .iter()
        .position(|kind| *kind == provider)
        .map_or(provider, |at| crate::AGENTS[at]);
    let model = thread.map_or("", |thread| thread.model.as_str());
    let agent = crate::AGENT_KINDS
        .iter()
        .position(|kind| *kind == provider)
        .unwrap_or(s.agent);
    let mut panel = col()
        .key("thread-participants-popover")
        .w(280.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    let primary_row = row()
        .key("thread-participant-primary")
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .child(crate::agent_mark_sized(agent, t, 16.0))
        .child(
            col()
                .grow(1.0)
                .shrink()
                .child(
                    label(primary, 13.0, 500.0, t.text)
                        .font(crate::font(13.0, 500.0).lh(17.0))
                        .truncate(),
                )
                .child(if model.is_empty() {
                    el().size(0.0, 0.0)
                } else {
                    label(model, 11.0, 400.0, t.muted(0.7))
                        .font(crate::font(11.0, 400.0).lh(14.0))
                        .truncate()
                }),
        )
        .child(
            row()
                .h(18.0)
                .items_center()
                .px(6.0)
                .radius(9.0)
                .fill(t.wash(0.06))
                .child(label("Primary", 11.0, 500.0, t.muted(0.8))),
        );
    panel = panel
        .child(primary_row)
        .child(el().h(1.0).mx(6.0).my(4.0).fill(t.wash(0.08)));
    for participant in &held {
        let live = s
            .pals_ui
            .pals
            .iter()
            .find(|pal| pal.id == participant.pal_id);
        let name = match live {
            Some(pal) if !pal.name.is_empty() => pal.name.clone(),
            _ if !participant.pal_name.is_empty() => participant.pal_name.clone(),
            _ => "Pal".to_owned(),
        };
        let subtitle = match live {
            Some(pal) if !pal.description.is_empty() => pal.description.clone(),
            Some(_) => "Pal".to_owned(),
            None => "Deleted".to_owned(),
        };
        let mut avatar = el().child(avatar_el(
            s,
            &participant.pal_id,
            &name,
            participant.pal_avatar.as_ref(),
            participant.pal_hue,
            22.0,
            t,
        ));
        if participant.active {
            avatar = avatar.child(
                el().key(format!("thread-participant-active:{}", participant.pal_id))
                    .size(7.0, 7.0)
                    .radius(3.5)
                    .fill(t.accent())
                    .border(1.0, t.popover)
                    .absolute(16.0, 16.0),
            );
        }
        let mention_id = participant.pal_id.clone();
        let mention_name = name.clone();
        let mut actions = row().items_center().gap(2.0).child(
            text_button(
                format!("thread-participant-mention:{}", participant.pal_id),
                "Mention",
                format!("Mention {name}"),
                false,
                false,
                t,
            )
            .on_press(move |s: &mut State| {
                insert_mention(s, &mention_id, &mention_name, None);
            }),
        );
        if live.is_some() {
            let pal_id = participant.pal_id.clone();
            actions = actions.child(
                text_button(
                    format!("thread-participant-details:{}", participant.pal_id),
                    "Details",
                    format!("Open {name} details"),
                    false,
                    false,
                    t,
                )
                .on_press(move |s: &mut State| {
                    s.pal_consult.participants_open = None;
                    s.pals_ui.intent = Some(crate::pals_ui::Intent::OpenSettings(pal_id.clone()));
                }),
            );
        }
        panel = panel.child(
            row()
                .key(format!("thread-participant-pal:{}", participant.pal_id))
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .pr(6.0)
                .py(6.0)
                .child(avatar)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(
                            label(&name, 13.0, 500.0, t.text)
                                .font(crate::font(13.0, 500.0).lh(17.0))
                                .truncate(),
                        )
                        .child(
                            label(
                                &subtitle,
                                11.0,
                                400.0,
                                t.muted(if live.is_some() { 0.72 } else { 0.55 }),
                            )
                            .font(crate::font(11.0, 400.0).lh(14.0))
                            .truncate(),
                        ),
                )
                .child(actions),
        );
    }
    // Align end under the right header cluster: the
    // stack sits left of Hand off, so the panel's right
    // edge lands ~196px in from the window edge.
    Some(panel.absolute_frac(1.0, 0.0).ml(-476.0).mt(40.0))
}

/// Seeded scene turns (v1 pal-consultations fixture):
/// completed with tools, then streaming + failed in
/// one turn — three participants for the header stack.
#[must_use]
pub fn seed_turns() -> Vec<Turn> {
    let consultation = |id: &str,
                        pal_id: &str,
                        name: &str,
                        hue: u32,
                        status: Status,
                        text: &str,
                        tools: Vec<ToolActivity>| Consultation {
        id: id.to_owned(),
        source_message_id: String::new(),
        pal_id: pal_id.to_owned(),
        pal_name: name.to_owned(),
        pal_avatar: None,
        pal_hue: Some(hue),
        lane_thread_id: format!("lane-{id}"),
        text: text.to_owned(),
        status,
        error: None,
        duration_ms: None,
        tools,
        at: "2:10 PM".to_owned(),
        at_raw: "2026-10-25T14:10:00Z".to_owned(),
        seq: 0,
    };
    let tool = |id: &str, name: &str, summary: &str, completed: bool| ToolActivity {
        id: id.to_owned(),
        name: name.to_owned(),
        summary: summary.to_owned(),
        completed,
        is_error: false,
    };
    let mut first = Turn {
        user: "@Reviewer can you check the session expiry guard?".to_owned(),
        user_at: "2:09 PM".to_owned(),
        id: "u-1".to_owned(),
        pal_mentions: vec![("pal-reviewer".to_owned(), "Reviewer".to_owned())],
        ..Turn::default()
    };
    let mut completed = consultation(
        "c-1",
        "pal-reviewer",
        "Reviewer",
        210,
        Status::Completed,
        "The refresh guard looks solid. One edge case: if `expiresAt` is missing on a legacy token, `parseExpiry` returns `0` and forces an immediate sign-out.\n\nConsider treating a missing value as unknown instead of expired.",
        vec![
            tool("t-1", "Read", "src/auth/session.ts", true),
            tool("t-2", "Search", "parseExpiry", true),
        ],
    );
    completed.source_message_id = "u-1".to_owned();
    completed.duration_ms = Some(2400);
    first.consultations.push(completed);
    let mut second = Turn {
        user: "@Planner @Writer plan the rollout and draft the note.".to_owned(),
        user_at: "2:10 PM".to_owned(),
        id: "u-2".to_owned(),
        pal_mentions: vec![
            ("pal-planner".to_owned(), "Planner".to_owned()),
            ("pal-writer".to_owned(), "Writer".to_owned()),
        ],
        ..Turn::default()
    };
    let mut streaming = consultation(
        "c-2",
        "pal-planner",
        "Planner",
        145,
        Status::Running,
        "1. Keep legacy tokens valid during the migration window.\n2. Log a single structured warning when `expiresAt` is absent.",
        vec![tool(
            "t-3",
            "Search",
            "Checking session middleware callers",
            false,
        )],
    );
    streaming.source_message_id = "u-2".to_owned();
    let mut failed = consultation(
        "c-3",
        "pal-writer",
        "Writer",
        35,
        Status::Failed,
        "",
        Vec::new(),
    );
    failed.source_message_id = "u-2".to_owned();
    failed.error = Some("This Pal has no model selected yet.".to_owned());
    second.consultations = vec![streaming, failed];
    vec![first, second]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn entry_decodes_snapshot_tools_and_status() {
        let held = from_entry(
            &json!({
                "role": "pal_consultation", "id": "c-1",
                "source_message_id": "u-1", "turn_id": "t-1",
                "at": "2026-10-25T14:10:00Z", "seq": 7,
                "pal_id": "pal-1", "pal_name": "Reviewer",
                "pal_avatar": {"kind": "emoji", "emoji": "🦊"},
                "pal_hue": 24, "lane_thread_id": "lane-1",
                "text": "Looks good.", "status": "completed",
                "duration_ms": 123,
                "tools": [{"id": "t1", "name": "Read",
                           "summary": "README.md", "completed": true}]
            }),
            "2:10 PM",
        );
        assert_eq!(held.status, Status::Completed);
        assert_eq!(held.pal_hue, Some(24));
        assert_eq!(held.duration_ms, Some(123));
        assert_eq!(held.tools.len(), 1);
        assert!(held.tools[0].completed);
        assert!(!held.tools[0].is_error);
        assert_eq!(held.at, "2:10 PM");
        assert_eq!(held.announcement("Reviewer"), "Reviewer, replied");
    }

    #[test]
    fn events_fold_started_delta_completed() {
        let mut turns = vec![Turn {
            user: "@Riri check this".to_owned(),
            id: "u-1".to_owned(),
            ..Turn::default()
        }];
        assert!(apply_event(
            &mut turns,
            &json!({"kind": "pal_consultation_started",
                    "consultation_id": "c-1", "source_message_id": "u-1",
                    "pal_id": "pal-1", "pal_name": "Riri",
                    "lane_thread_id": "lane-1", "seq": 2}),
            "2:10 PM",
        ));
        // A replayed started never duplicates the row.
        assert!(apply_event(
            &mut turns,
            &json!({"kind": "pal_consultation_started",
                    "consultation_id": "c-1", "source_message_id": "u-1",
                    "pal_id": "pal-1", "pal_name": "Riri",
                    "lane_thread_id": "lane-1"}),
            "2:10 PM",
        ));
        assert_eq!(turns[0].consultations.len(), 1);
        assert!(any_running(&turns));
        assert!(apply_event(
            &mut turns,
            &json!({"kind": "pal_consultation_delta",
                    "consultation_id": "c-1", "pal_id": "pal-1",
                    "text_delta": "Checking ",
                    "tool_activity": {"id": "t1", "name": "Read",
                                      "summary": "README.md"}}),
            "",
        ));
        assert!(apply_event(
            &mut turns,
            &json!({"kind": "pal_consultation_delta",
                    "consultation_id": "c-1", "pal_id": "pal-1",
                    "text_delta": "the guard.",
                    "tool_activity": {"id": "t1", "name": "Read",
                                      "summary": "README.md",
                                      "completed": true}}),
            "",
        ));
        let held = &turns[0].consultations[0];
        assert_eq!(held.text, "Checking the guard.");
        assert_eq!(held.tools.len(), 1, "tool upserts by id");
        assert!(held.tools[0].completed);
        assert!(apply_event(
            &mut turns,
            &json!({"kind": "pal_consultation_completed",
                    "consultation_id": "c-1", "pal_id": "pal-1",
                    "status": "stopped", "text": ""}),
            "",
        ));
        let held = &turns[0].consultations[0];
        assert_eq!(held.status, Status::Stopped);
        assert_eq!(held.text, "Checking the guard.", "stopped keeps partial");
        assert!(!any_running(&turns));
        assert!(!apply_event(
            &mut turns,
            &json!({"kind": "turn_started"}),
            ""
        ));
    }

    #[test]
    fn mention_sent_adds_user_turn_once() {
        let mut turns = Vec::new();
        let event = json!({"kind": "pal_mention_sent", "message_id": "u-9",
            "message": {"parts": [{"type": "text", "text": "@Riri hi"}]},
            "pal_mentions": [{"pal_id": "pal-1", "display_name": "Riri"}],
            "seq": 3});
        assert!(apply_event(&mut turns, &event, "2:10 PM"));
        assert!(apply_event(&mut turns, &event, "2:10 PM"));
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].pal_mentions, [("pal-1".into(), "Riri".into())]);
        assert!(pal_only_turn(&turns[0]));
    }

    #[test]
    fn participants_dedupe_first_order_with_active_and_count() {
        let mut turns = seed_turns();
        // Reviewer consults again, still running.
        let mut again = turns[0].consultations[0].clone();
        again.id = "c-4".to_owned();
        again.status = Status::Running;
        again.at_raw = "2026-10-25T15:00:00Z".to_owned();
        turns[1].consultations.push(again);
        let held = participants(&turns);
        assert_eq!(held.len(), 3);
        assert_eq!(held[0].pal_id, "pal-reviewer");
        assert_eq!(held[0].count, 2);
        assert!(held[0].active);
        assert_eq!(held[0].last_at, "2026-10-25T15:00:00Z");
        assert_eq!(held[1].pal_id, "pal-planner");
        assert!(held[1].active);
        assert_eq!(held[2].pal_id, "pal-writer");
        assert!(!held[2].active);
    }

    #[test]
    fn seed_scene_carries_three_states() {
        let turns = seed_turns();
        assert_eq!(turns.len(), 2);
        assert_eq!(turns[0].consultations[0].status, Status::Completed);
        assert_eq!(turns[1].consultations[0].status, Status::Running);
        assert_eq!(turns[1].consultations[1].status, Status::Failed);
        assert!(pal_only_turn(&turns[0]));
        assert_eq!(tool_summary(1), "Used 1 tool");
        assert_eq!(tool_summary(2), "Used 2 tools");
        assert_eq!(
            turns[1].consultations[0].announcement("Planner"),
            "Planner, working: Checking session middleware callers"
        );
    }
}

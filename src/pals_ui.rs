//! Pals sidebar shell (v1 `6b5042c` v0.5.0, #248 §1/§3):
//! `pals/PalsSection.tsx` + `pals/GroupsSection.tsx` +
//! `pals/PalAvatar.tsx` mounted in `Sidebar.tsx` between
//! the New chat / Resume actions and the Projects section
//! label. Responsive 4-column card grid (pinned first by
//! creation, then by last activity; 8 cards before "Show
//! more"), state-ringed avatar + name per card, hidden Pals
//! behind the section options, Groups area under the grid
//! (stacked member avatars, talking dot, empty line).
//!
//! Feed + intents wired (r37): on connect/reconnect the
//! shell queues `pals.list` + `pals.groups.list` (v1
//! re-reads on reconnect), `pals.changed` /
//! `pals.groups.changed` re-read their lists (queued
//! reads coalesce, v1's 60ms window approximated), and a
//! method-not-found answer hides the section with no
//! error shown (`supported = false`), exactly like v1
//! (`supported !== true` renders null), so pre-Pals
//! scenes and an older daemon keep the old sidebar.
//! Card press runs `pals.open {pal_id}` and opens the
//! canonical thread it answers; New Pal opens the
//! create dialog (`src/pals_create.rs`, r38); presses
//! whose surface is not built yet and any press
//! with no daemon behind it (seeded scenes) settle
//! as a named refusal notice, never a faked
//! surface. Settings/detail
//! surfaces, working/unread marks from
//! thread state, and the multi-computer filter land
//! in their own lanes. Card drag reorder (r49, v1
//! `palReorder.tsx`): 6px threshold, lifted ghost,
//! drop-target card, drop commits the saved order,
//! Escape/cancel keeps it, the release press never
//! opens the Pal. Card menu (r39): right-click,
//! Shift+F10 / Menu key, or the hover corner overflow
//! open v1 `PalMenu` (200 wide) — Open, Move up/down
//! (local `pals-order.json`, v1 `palOrder.ts`), Pin,
//! Hide, Duplicate (never built-in), Settings,
//! Export\u{2026}, separator, Delete\u{2026} with the
//! v1 confirm dialog; the title-bar actions Delete
//! asks the same dialog. Move-to-computer stays with
//! the multi-computer lane (no member facts here).
//! canonical thread it answers. Groups (r38): the New
//! group dialog (`pals/CreateGroup.tsx`: name, member
//! picker one-to-six in pick order, who-answers radio)
//! creates via `pals.groups.create` and opens the new
//! group; a group row press is the group-chat entry
//! (`openGroup`): it selects the row, queues the newest
//! `pals.groups.messages` page into the held timeline
//! (merged by `seq`, v1 `mergeMessages`), and
//! `pals.groups.changed` re-reads the list plus, for
//! the open group, the messages after the last held
//! `seq` (a deletion drops the group and closes it).
//! Set-up Pal (r48): "Set up Pals…" opens the
//! onboarding dialog (`crate::pals_onboarding`);
//! offline it refuses named. Any press with no
//! daemon behind it (seeded scenes) settles as a
//! named refusal notice, never a faked surface.
//! Transfer (r39, `crate::pals_transfer`):
//! export/import/inspect/install/update/move dialogs
//! plus the multi-computer filter — another computer's
//! Pals read over the daemon relay (`pals.list` per
//! online member, re-read on its `pals.changed`),
//! New Pal / Import target the selected computer, and
//! a remote Pal's menu exports/moves it from there.
//! Opening a remote Pal runs `pals.open` there; its
//! conversation paint is the multi-machine chat lane
//! (named in the notice, never faked locally).
//! Card menu (r39): move/pin/hide/duplicate/
//! settings/export/delete; Export opens the
//! transfer export dialog above (one dialog).
//! Group settings (r41): the inset 600 sheet (v1
//! `GroupSettings` + `ConversationSettings`) — name,
//! member picker (standing/model kept), answering
//! switches, who-answers + first-answers radios,
//! organizer select, Keep talking / Run plan steps
//! toggles, group instructions with counter, delete
//! confirm, Save footer (Saved / refusal line) —
//! saves whole via `pals.groups.update`; opened from
//! the group row menu, the chat title actions, or
//! `openGroup(id, 'settings')`. The organizer select
//! cycles on press (kit Select precedent here).
//! Preset portraits are the bundled v1 assets
//! (`crate::pals_portraits`); an unknown preset id
//! paints v1's own fallback, the hue initial disc
//! (`oklch(0.62 0.12 hue)`).

use rune::{
    Color, El, Icon, Key, ScrollSpec, Shape, TextEdit, auto_grow, canvas_with, col, el, icon, row,
    text_input,
};
use serde_json::Value;

use crate::dock::Link;
use crate::pals_create::CreateForm;
use crate::pals_rpc::{
    CreateGroup, HeartbeatAction, HeartbeatMessage, PAL_GROUP_KEEP_TALKING_MAX_ROUNDS,
    PAL_GROUP_MAX_MEMBERS, PAL_GROUP_MIN_MEMBERS, PAL_GROUP_NAME_MAX_CHARS,
    PAL_GROUP_PROMPT_MAX_CHARS, PalAction, PalAttentionReason, PalAvatar, PalGroup,
    PalGroupAttachment, PalGroupAuthor, PalGroupMember, PalGroupMemberStatus, PalGroupMessage,
    PalGroupMessageKind, PalGroupPlan, PalGroupReplyMode, PalGroupSpeakingMode, PalGroupsChanged,
    PalHeartbeat, PalLifecycleAction, PalModel, PalOutcome, PalPreset, PalStatus, UpdateGroup,
};
use crate::pals_transfer::{
    ComputerChoice, ComputerPals, Dialog as TransferDialog, InspectBusy, MachineFacts, PendingSave,
    TransferPal, TransferUi,
};
use crate::settings::{On, select, switch};
use crate::{State, Tokens, font, glyph, label};

static PLUS: Icon = glyph(
    "pals-plus",
    r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
);
static CHECK: Icon = glyph(
    "pals-check",
    r#"<path d="M5.252 12.7 10.2 18.63 18.748 5.37" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CLOSE: Icon = glyph(
    "pals-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static DOTS: Icon = glyph(
    "pals-dots",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
);

static CHEV_D: Icon = glyph(
    "pals-chev-d",
    r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CHEV_R: Icon = glyph(
    "pals-chev-r",
    r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static HOURGLASS: Icon = glyph(
    "pals-hourglass",
    r#"<path d="M5 2.5 H19M5 21.5 H19" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M7 2.5 V6 C7 9 9.5 10.2 12 12 C14.5 13.8 17 15 17 18 V21.5M17 2.5 V6 C17 9 14.5 10.2 12 12 C9.5 13.8 7 15 7 18 V21.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static ALERT: Icon = glyph(
    "pals-alert",
    r#"<path d="M7.76 3.51 A1.75 1.75 0 0 1 9 3 L15 3 A1.75 1.75 0 0 1 16.24 3.51 L20.49 7.76 A1.75 1.75 0 0 1 21 9 L21 15 A1.75 1.75 0 0 1 20.49 16.24 L16.24 20.49 A1.75 1.75 0 0 1 15 21 L9 21 A1.75 1.75 0 0 1 7.76 20.49 L3.51 16.24 A1.75 1.75 0 0 1 3 15 L3 9 A1.75 1.75 0 0 1 3.51 7.76 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 9 L15 15M15 9 L9 15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
);
static WORKING: Icon = glyph(
    "pals-working",
    r#"<path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#,
);

static ARROW_UP: Icon = glyph(
    "pals-arrow-up",
    r#"<path d="M12 19V5M6 11l6-6 6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static ARROW_DOWN: Icon = glyph(
    "pals-arrow-down",
    r#"<path d="M12 5v14M6 13l6 6 6-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static PIN: Icon = glyph(
    "pals-pin",
    r#"<path d="M15.5 2.5 21.5 8.5l-2.8 1.2-4.6 4.6-3.4.4-.4-3.4 4.6-4.6Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m10.3 14.7-5.8 5.8" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static PIN_FILLED: Icon = glyph(
    "pals-pin-filled",
    r#"<path d="M15.5 2.5 21.5 8.5l-2.8 1.2-4.6 4.6-3.4.4-.4-3.4 4.6-4.6Z" fill="currentColor" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m10.3 14.7-5.8 5.8" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static EYE: Icon = glyph(
    "pals-eye",
    r#"<path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7-9.5-7-9.5-7Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.9"/>"#,
);
static EYE_OFF: Icon = glyph(
    "pals-eye-off",
    r#"<path d="M4 4l16 16M9.9 5.2A9.4 9.4 0 0 1 12 5c6 0 9.5 7 9.5 7a17.6 17.6 0 0 1-2.7 3.4M6 7.5A16.9 16.9 0 0 0 2.5 12S6 19 12 19c1.2 0 2.3-.3 3.3-.7" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static COPY: Icon = glyph(
    "pals-copy",
    r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M15.5 8.5v-2a2 2 0 0 0-2-2h-7a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static EXPORT: Icon = glyph(
    "pals-export",
    r#"<path d="M12 15V4m0 0L8 8m4-4 4 4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 15v3.5A1.5 1.5 0 0 0 5.5 20h13A1.5 1.5 0 0 0 20 18.5V15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
);
static TRASH: Icon = glyph(
    "pals-trash",
    r#"<path d="M4 7h16M9.5 7V4.8A.8.8 0 0 1 10.3 4h3.4a.8.8 0 0 1 .8.8V7m3 0-.8 12.2a1.8 1.8 0 0 1-1.8 1.8H9.1a1.8 1.8 0 0 1-1.8-1.8L6.5 7" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// v1 `palHeartbeatMark` (icons/meanings.ts): open
/// heart outline around a pulse, stroke 1.9.
static HEARTBEAT_MARK: Icon = glyph(
    "pals-heartbeat-mark",
    r#"<path d="M2.5 9C2 3.3 8 1 12 5.9C16 1 22 3.3 21.5 9M5 15.5L10.6 20.5Q12 21.7 13.4 20.5L19 15.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M1.5 12.3H8L10.4 8.7L13 15.7L15.3 12.3H22.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
/// v1 menu `N.clock` (clock-01).
static CLOCK: Icon = glyph(
    "pals-clock",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 7v5l3.5 2" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

const COLS: usize = 4;
/// Cards shown before "Show more" (2 rows of 4).
const CARD_LIMIT: usize = COLS * 2;
/// v1 `sidebar/rows.tsx` INSET + `sidebar/marks.tsx`
/// rowIndent(0) / iconGap.
const INSET: f32 = 6.0;
const ROW_INDENT: f32 = 8.0;
const ICON_GAP: f32 = 4.0;

/// A Pal's one mark (v1 `palMark` precedence: waiting,
/// error, working, unread, paused, none), read from its
/// threads' live state by the feed lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mark {
    Waiting,
    Error,
    Working,
    Unread,
    Paused,
    #[default]
    None,
}

impl Mark {
    /// v1 `PAL_MARK_LABEL`.
    fn words(self) -> &'static str {
        match self {
            Self::Waiting => "Waiting for you",
            Self::Error => "Needs attention",
            Self::Working => "Working",
            Self::Unread => "Unread",
            Self::Paused => "Paused",
            Self::None => "",
        }
    }
}

/// v1 `PalAvatar`: emoji on a quiet disc, a bundled
/// preset portrait, an uploaded image, or the hue
/// initial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Avatar {
    Emoji(String),
    Preset(String),
    /// Uploaded picture at this revision; its bytes
    /// ride `pals.avatar.get` once per revision
    /// (`crate::pals_portraits`), painting the hue
    /// initial until they land — except the built-in
    /// Pal, whose instant fallback is Riri's bundled
    /// portrait (v1 `PalAvatar`).
    Image(u32),
    /// Unknown avatar kind: hue initial disc.
    Initial,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pal {
    pub id: String,
    pub name: String,
    pub avatar: Avatar,
    pub hue: Option<i32>,
    pub pinned: bool,
    pub hidden: bool,
    /// Life status; the member picker lists every Pal
    /// except deleting/archived (v1 `MemberPicker`).
    pub status: PalStatus,
    pub mark: Mark,
    /// ISO stamps; ordering is lexicographic like v1.
    pub created_at: String,
    pub last_activity_at: String,
    /// Self-introduction (empty-chat hero intro).
    pub description: String,
    /// The built-in first Pal (starter/welcome copy).
    pub built_in: bool,
    /// Its one continuous conversation, when opened.
    pub canonical_thread_id: Option<String>,
    /// Every thread this Pal owns (canonical + side):
    /// kept out of the ordinary chat lists (v1
    /// `palThreadIds` / `palForThread`).
    pub thread_ids: Vec<String>,
    /// Attention is the blocked reason (waiting mark).
    pub attention_blocked: bool,
    /// Attention message, when the daemon named one.
    pub attention_message: String,
    /// An attention is raised at all (error mark).
    pub has_attention: bool,
    /// Explicit provider + model chosen (v1
    /// `hasExplicitPalModel`); without one the Pal runs
    /// on the computer default (9f61367) — no send gate.
    pub model_ready: bool,
    /// Model label for the welcome chip (`model ·
    /// effort`, v1 `palModelLabel` minus catalog name).
    pub model_label: String,
    /// Unsent composer draft for its canonical thread
    /// (v1 per-thread composer drafts).
    pub draft: String,
    /// Heartbeat state as last read (v1 `pal.heartbeat`);
    /// the in-flow check-in card reads its message.
    pub heartbeat: Option<PalHeartbeat>,
}

/// Live thread state feeding `palMark` (v1
/// `PalMarkInput` minus status/attention).
#[derive(Debug, Clone, Copy, Default)]
pub struct LiveState {
    /// Waiting on an approval or question.
    pub waiting: bool,
    /// A turn is running.
    pub working: bool,
    /// An unread reply.
    pub unread: bool,
}

impl Pal {
    /// Display name (v1 falls back to Untitled Pal).
    pub fn display_name(&self) -> &str {
        if self.name.is_empty() {
            "Untitled Pal"
        } else {
            &self.name
        }
    }

    /// Owns `thread_id` (canonical or side thread).
    pub fn owns_thread(&self, thread_id: &str) -> bool {
        !thread_id.is_empty()
            && (self.canonical_thread_id.as_deref() == Some(thread_id)
                || self.thread_ids.iter().any(|id| id == thread_id))
    }

    /// v1 `heartbeatCard` on the folded card: the
    /// waiting suggestion, only for an active Pal in
    /// its canonical chat with heartbeat on and the
    /// message left in that chat.
    pub fn heartbeat_message(&self, thread_id: &str) -> Option<&HeartbeatMessage> {
        let heartbeat = self.heartbeat.as_ref()?;
        let message = heartbeat.message.as_ref()?;
        (self.status == PalStatus::Active
            && self.canonical_thread_id.as_deref() == Some(thread_id)
            && heartbeat.enabled
            && message.thread_id == thread_id)
            .then_some(message)
    }

    /// v1 `palMark` precedence from live thread state.
    /// A waiting heartbeat suggestion counts unread on
    /// an active Pal (v1 `usePalMark`/`usePalsMark`:
    /// `status === 'active' && !!heartbeat?.message`),
    /// so the card, folded section and header all say
    /// so even when no thread is unread.
    pub fn effective_mark(&self, live: LiveState) -> Mark {
        let LiveState {
            waiting,
            working,
            unread,
        } = live;
        let unread = unread
            || (self.status == PalStatus::Active
                && self
                    .heartbeat
                    .as_ref()
                    .is_some_and(|heartbeat| heartbeat.message.is_some()));
        if waiting || self.attention_blocked {
            Mark::Waiting
        } else if self.status == PalStatus::Error || self.has_attention {
            Mark::Error
        } else if working {
            Mark::Working
        } else if unread {
            Mark::Unread
        } else if self.status == PalStatus::Paused {
            Mark::Paused
        } else {
            Mark::None
        }
    }

    /// v1 `palStatusLine` for the chat header.
    pub fn status_line(&self, mark: Mark) -> String {
        if mark == Mark::Error && !self.attention_message.is_empty() {
            return self.attention_message.clone();
        }
        if mark != Mark::None {
            return mark.words().to_owned();
        }
        if self.status == PalStatus::Archived {
            "Archived".to_owned()
        } else {
            String::new()
        }
    }

    /// Empty-chat starter prompts (v1 `starterPrompts`).
    pub fn starter_prompts(&self) -> [String; 3] {
        if self.built_in {
            [
                "What can we tackle today?".into(),
                "Remember how I like to work".into(),
                "Help me plan my next task".into(),
            ]
        } else {
            [
                format!(
                    "Introduce yourself, {}",
                    if self.name.is_empty() {
                        "Pal"
                    } else {
                        &self.name
                    }
                ),
                "Help me plan what comes next".into(),
                "Remember my preferences".into(),
            ]
        }
    }

    /// Post-model-pick welcome (v1 `proactiveWelcomeCopy`).
    pub fn welcome_copy(&self, model_label: &str) -> String {
        let name = if self.name.is_empty() {
            "your Pal"
        } else {
            &self.name
        };
        if self.built_in {
            return format!(
                "Hey! I'm {name} \u{2014} all set on {model_label}. Toss me whatever is on your plate: a bug, a quick question, or something you want me to remember."
            );
        }
        let intro = self.description.trim();
        if intro.is_empty() {
            format!(
                "Hi, I'm {name} \u{2014} ready to go on {model_label}. What's on your mind today?"
            )
        } else {
            format!(
                "Hi, I'm {name} \u{2014} ready on {model_label}. {intro} What should we start with?"
            )
        }
    }
}

/// One group member in answering order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub pal_id: String,
    /// Active members answer; inactive stay listed.
    pub active: bool,
    /// Per-group model override, carried through a
    /// settings save untouched (v1 members pass whole).
    pub model: Option<PalModel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// Members in answering order.
    pub members: Vec<Member>,
    /// Who answers an unmentioned message.
    pub reply_mode: PalGroupReplyMode,
    /// How a broadcast round's first circle runs.
    pub speaking_mode: PalGroupSpeakingMode,
    /// Rules every Pal follows in this group.
    pub group_prompt: String,
    /// Pal who splits work into a plan, when set.
    pub organizer_pal_id: Option<String>,
    /// Pals go on by themselves after a round.
    pub keep_talking: bool,
    /// A plan's next step starts by itself.
    pub auto_continue_plan: bool,
    /// A round is running (the talking dot).
    pub talking: bool,
    /// Pals whose turn is running now (status line).
    pub speaking: Vec<String>,
    /// Their conversation threads, same order.
    pub speaking_threads: Vec<String>,
    /// Organizer deciding whether to split work.
    pub planning: Option<String>,
    /// Keep-talking round number (0 = user-started).
    pub auto_round: u32,
    /// The proposed/running/waiting plan, when one is.
    pub plan: Option<PalGroupPlan>,
    /// Newest message (continue gate before a page).
    pub last_message: Option<Box<PalGroupMessage>>,
}

/// The New group form (v1 `CreateGroupForm` state).
#[derive(Debug, Default)]
pub struct GroupCreateForm {
    pub name: TextEdit,
    /// Picked Pal ids, in pick (= answering) order.
    pub picked: Vec<String>,
    pub reply_mode: PalGroupReplyMode,
    /// Create pressed once: field problems paint.
    pub attempted: bool,
    /// Presses that landed on problems (v1 `attempt`):
    /// the announcer remounts per press so the same
    /// problems speak again.
    pub attempt: u32,
    /// `pals.groups.create` in flight.
    pub busy: bool,
    /// Group name pinned at the Create press for the
    /// spoken line (v1 `creating`); `Some` while busy.
    pub creating: Option<String>,
    /// The daemon's refusal line, in the footer.
    pub error: Option<String>,
}

impl GroupCreateForm {
    /// v1 `groupDraftProblems`, verbatim words.
    pub fn problems(&self) -> (Option<String>, Option<String>) {
        draft_problems(&self.name.text, self.picked.len())
    }

    /// v1 `MemberPicker.toggle`: unpick, or pick while
    /// under the six-Pal cap (order kept).
    pub fn toggle(&mut self, pal_id: &str) {
        if let Some(at) = self.picked.iter().position(|id| id == pal_id) {
            self.picked.remove(at);
        } else if self.picked.len() < PAL_GROUP_MAX_MEMBERS {
            self.picked.push(pal_id.to_owned());
        }
    }
}

/// The Group settings sheet form (v1 `GroupSettings`
/// and `ConversationSettings` state): seeded from the
/// group on open, saved whole via `pals.groups.update`
/// (v1 Save sends every field; the sheet stays up with
/// a Saved line, edits clear it).
#[derive(Debug)]
pub struct GroupSettingsForm {
    pub group_id: String,
    pub name: TextEdit,
    /// Members in answering order, standing kept.
    pub members: Vec<Member>,
    pub reply_mode: PalGroupReplyMode,
    pub speaking_mode: PalGroupSpeakingMode,
    pub prompt: TextEdit,
    /// Organizer Pal id; `None` = No organizer.
    pub organizer: Option<String>,
    pub keep_talking: bool,
    pub auto_continue_plan: bool,
    /// `pals.groups.update` in flight.
    pub busy: bool,
    /// The daemon's refusal line, in the footer.
    pub error: Option<String>,
    /// Last save landed (v1 "Saved" footer line).
    pub saved: bool,
    /// Opener element key focus returns to when the
    /// sheet closes (v1 Sheet `useReturnFocus`);
    /// `None` for seeded/direct opens with no opener.
    pub return_to: Option<String>,
}

impl GroupSettingsForm {
    /// Scratch for an edit landing after close; the
    /// sheet paints nothing for an unknown group and
    /// the next open replaces it (drawer precedent).
    fn scratch() -> Self {
        Self {
            group_id: String::new(),
            name: TextEdit::default(),
            members: Vec::new(),
            reply_mode: PalGroupReplyMode::All,
            speaking_mode: PalGroupSpeakingMode::Auto,
            prompt: TextEdit::default(),
            organizer: None,
            keep_talking: false,
            auto_continue_plan: false,
            busy: false,
            error: None,
            saved: false,
            return_to: None,
        }
    }

    fn open(group: &Group) -> Self {
        Self {
            group_id: group.id.clone(),
            name: TextEdit::new(&group.name),
            members: group.members.clone(),
            reply_mode: group.reply_mode.clone(),
            speaking_mode: group.speaking_mode.clone(),
            prompt: TextEdit::new(&group.group_prompt),
            organizer: group.organizer_pal_id.clone(),
            keep_talking: group.keep_talking,
            auto_continue_plan: group.auto_continue_plan,
            busy: false,
            error: None,
            saved: false,
            return_to: None,
        }
    }

    /// v1 `groupDraftProblems`, verbatim words (the
    /// settings sheet paints them without an attempt).
    pub fn problems(&self) -> (Option<String>, Option<String>) {
        draft_problems(&self.name.text, self.members.len())
    }

    /// v1 `promptOver`.
    pub fn prompt_over(&self) -> bool {
        self.prompt.text.chars().count() > PAL_GROUP_PROMPT_MAX_CHARS
    }

    /// v1 `pickMembers`: picked ids in pick order,
    /// standing/model kept for members already in.
    pub fn toggle_member(&mut self, pal_id: &str) {
        self.saved = false;
        if let Some(at) = self.members.iter().position(|m| m.pal_id == pal_id) {
            self.members.remove(at);
        } else if self.members.len() < PAL_GROUP_MAX_MEMBERS {
            self.members.push(Member {
                pal_id: pal_id.to_owned(),
                active: true,
                model: None,
            });
        }
    }

    /// v1 `setActive`.
    pub fn set_active(&mut self, pal_id: &str, active: On) {
        self.saved = false;
        for member in &mut self.members {
            if member.pal_id == pal_id {
                member.active = active == On::Yes;
            }
        }
    }

    /// Organizer select press: cycle No organizer ->
    /// each listed member (kit Select precedent here;
    /// a non-member organizer reads No organizer, v1).
    pub fn cycle_organizer(&mut self, listed: &[String]) {
        self.saved = false;
        let current = self
            .organizer
            .as_ref()
            .filter(|id| listed.contains(id))
            .cloned();
        self.organizer = match current {
            None => listed.first().cloned(),
            Some(id) => {
                let at = listed.iter().position(|next| next == &id).unwrap_or(0);
                listed.get(at + 1).cloned()
            }
        };
    }
}

/// v1 `groupDraftProblems` shared by create + settings.
fn draft_problems(name: &str, members: usize) -> (Option<String>, Option<String>) {
    let name = name.trim();
    let name_problem = if name.is_empty() {
        Some("Add a name".to_owned())
    } else if name.chars().count() > PAL_GROUP_NAME_MAX_CHARS {
        Some(format!(
            "Keep it under {PAL_GROUP_NAME_MAX_CHARS} characters"
        ))
    } else {
        None
    };
    let members_problem = if members < PAL_GROUP_MIN_MEMBERS {
        Some("Pick at least one Pal".to_owned())
    } else if members > PAL_GROUP_MAX_MEMBERS {
        Some(format!("Pick up to {PAL_GROUP_MAX_MEMBERS} Pals"))
    } else {
        None
    };
    (name_problem, members_problem)
}

/// One delegated background task on a Pal's desk (v1
/// `PalDeskStrip` row): a child thread of the Pal's
/// canonical thread, running or awaiting approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskTask {
    /// Child thread id (press opens it, v1 `openThread`).
    pub id: String,
    /// Thread title; empty paints "Background task".
    pub title: String,
    /// Harness kind for the provider mark.
    pub provider_kind: String,
    /// Parent thread (wire `parent_thread_id`).
    pub parent_thread_id: Option<String>,
    /// Delegated task: desk-visible even as a subagent.
    pub delegation: bool,
    /// Native subagent: desk-hidden unless delegated.
    pub subagent: bool,
    /// A turn is running.
    pub running: bool,
    /// Waiting on approval (`awaiting-approval`).
    pub waiting: bool,
}

impl DeskTask {
    /// Fold one `threads.list` row (live feed or the
    /// desk children read).
    pub fn from_row(row: &crate::daemon::ThreadRow) -> Self {
        Self {
            id: row.id.clone(),
            title: row.title.clone(),
            provider_kind: row.provider_kind.clone(),
            parent_thread_id: row.parent_thread_id.clone(),
            delegation: row.delegation,
            subagent: row.subagent,
            running: row.running,
            waiting: row.pending,
        }
    }

    /// v1 desk filter: delegated (or not a native
    /// subagent) and running / awaiting approval.
    fn active(&self) -> bool {
        (self.delegation || !self.subagent) && (self.running || self.waiting)
    }
}

/// What a shell press asks the owning lane to do; the
/// shell never fakes the surface behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    OpenPal(String),
    /// Card menu Settings: open the settings drawer.
    OpenSettings(String),
    /// Heartbeat More menu: settings drawer on its
    /// Heartbeat page (v1 `openPalSettings(id,
    /// 'heartbeat')`, 44e1640 #2447).
    OpenHeartbeatSettings(String),
    NewPal,
    SetUpPals,
    ImportPal,
    OpenGroup(String),
    NewGroup,
    /// Card/actions menu Delete\u{2026}: ask the v1
    /// confirm dialog (`askDeletePal`).
    DeletePal(String),
    /// Desk row press: open that background thread
    /// (v1 `openThread`).
    OpenDeskThread(String),
    /// Another computer's Pal row: open it there
    /// (v1 `openRemotePal`).
    OpenRemotePal {
        /// Computer it lives on.
        machine_id: String,
        /// Pal id there.
        pal_id: String,
    },
    /// Card menu Export\u{2026} (`askExportPal`).
    ExportPal(String),
    /// Group row menu Settings: v1
    /// `openGroup(id, 'settings')`.
    OpenGroupSettings(String),
    /// Group row menu Delete\u{2026}: ask the v1
    /// confirm dialog (`askDeleteGroup`).
    DeleteGroup(String),
    /// Group composer paperclip (v1 `attach`): pick
    /// files, upload each, hold them as chips.
    AttachGroupFiles,
}

/// Open card menu (v1 `PalMenu`): the Pal plus the
/// anchor in section coordinates (right-click point,
/// or below the card for overflow / Shift+F10).
#[derive(Debug, Clone, PartialEq)]
pub struct CardMenu {
    pub pal_id: String,
    pub x: f32,
    pub y: f32,
    /// Keyboard-active item index (v1 menu active row).
    pub active: Option<usize>,
}

/// One card-menu row (v1 `PalMenuItems` order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    Open,
    MoveUp,
    MoveDown,
    Pin,
    Hide,
    Duplicate,
    Settings,
    Export,
    Delete,
}

impl MenuItem {
    /// v1 testId suffix (`pal-menu-{id}`).
    fn key(self) -> &'static str {
        match self {
            Self::Open => "pal-menu-open",
            Self::MoveUp => "pal-menu-move-up",
            Self::MoveDown => "pal-menu-move-down",
            Self::Pin => "pal-menu-pin",
            Self::Hide => "pal-menu-hide",
            Self::Duplicate => "pal-menu-duplicate",
            Self::Settings => "pal-menu-settings",
            Self::Export => "pal-menu-export",
            Self::Delete => "pal-menu-delete",
        }
    }
}

/// Open group row menu (v1 `pal-group-menu`, 190
/// wide): the group plus the anchor in section
/// coordinates (right-click point, or below the row
/// for overflow / Shift+F10).
#[derive(Debug, Clone, PartialEq)]
pub struct GroupMenu {
    pub group_id: String,
    pub x: f32,
    pub y: f32,
    /// Keyboard-active item index (v1 menu active row).
    pub active: Option<usize>,
}

/// One group-menu row (v1 `GroupRow` menu order).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupMenuItem {
    Open,
    Settings,
    Delete,
}

impl GroupMenuItem {
    /// v1 testId (`pal-group-menu-{id}`).
    fn key(self) -> &'static str {
        match self {
            Self::Open => "pal-group-menu-open",
            Self::Settings => "pal-group-menu-settings",
            Self::Delete => "pal-group-menu-delete",
        }
    }
}

/// Delete-group confirm state (v1 `DeleteGroupDialog`):
/// Cancel is the safe press, a refusal keeps the
/// dialog up and toasts the daemon's line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupDeleteForm {
    pub group_id: String,
    pub name: String,
    pub busy: bool,
    /// Opener key focus returns to on close (v1
    /// AlertDialog `useReturnFocus`).
    pub return_to: Option<String>,
}

/// Delete confirm state (v1 `DeletePalDialog`): keep
/// defaults on, Cancel is the safe press, a refusal
/// keeps the dialog up with the daemon's line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteForm {
    pub pal_id: String,
    pub name: String,
    pub built_in: bool,
    pub keep_threads: bool,
    pub busy: bool,
    pub error: Option<String>,
    /// Opener key focus returns to on close (v1
    /// AlertDialog `useReturnFocus`).
    pub return_to: Option<String>,
}

/// Card drag reorder state (v1 `palReorder.tsx`
/// `PendingDrag`/`PalDrag`): pending until the 6px
/// threshold, then active with a target slot; the
/// order itself only changes on drop.
#[derive(Debug, Clone, PartialEq)]
pub struct CardDrag {
    pub pal_id: String,
    /// All card ids at press (v1 `allIds`), shown or
    /// past the fold; slots only cover the shown ones.
    ids: Vec<String>,
    from: usize,
    to: usize,
    shown: usize,
    /// Pointer travel since the press (ghost offset).
    dx: f32,
    dy: f32,
    active: bool,
}

/// How a card drag ended (v1 `release(commit)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragEnd {
    Commit,
    Cancel,
}

/// Which Heartbeat card action is in flight (v1
/// `busy: 'explore' | 'later' | 'dismiss' | 'less'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartbeatBusy {
    Explore,
    Later,
    Dismiss,
    Less,
}

#[derive(Debug, Default)]
pub struct PalsUi {
    /// `None` until the daemon answers; only `Some(true)`
    /// paints (v1 `supported !== true` renders null).
    pub supported: Option<bool>,
    pub groups_supported: Option<bool>,
    /// Folded sidebar sections (v1 9f61367
    /// `palSectionsCollapsed`): header toggle,
    /// persisted live in `pal-sections.json`.
    pub pals_collapsed: bool,
    pub groups_collapsed: bool,
    /// Sections file read (live only; seeded scenes
    /// never read or write the real file).
    pub sections_loaded: bool,
    pub pals: Vec<Pal>,
    /// Create presets from `pals.list` (v1 store).
    pub presets: Vec<PalPreset>,
    /// Full daemon Pals behind the cards (profile for
    /// the settings drawer; the card row is a fold).
    pub details: Vec<crate::pals_rpc::Pal>,
    pub groups: Vec<Group>,
    /// New Pal dialog open (`src/pals_create.rs`).
    pub create_open: bool,
    /// Pals onboarding dialog, while open
    /// (`src/pals_onboarding.rs`).
    pub onboarding: Option<Box<crate::pals_onboarding::Form>>,
    /// Onboarding finished through "Set up chat
    /// apps": this Pal's drawer opens on Chat apps
    /// once its `pals.open` settles (v1).
    pub onboarding_apps: Option<String>,
    /// Create form state, reset on each open.
    pub create: Box<CreateForm>,
    pub expanded: bool,
    pub show_hidden: bool,
    pub options_open: bool,
    /// Open card menu, if any.
    pub card_menu: Option<CardMenu>,
    /// Open group row menu, if any.
    pub group_menu: Option<GroupMenu>,
    /// Group row under the pointer (overflow shows).
    pub hover_group: Option<String>,
    /// Group row with keyboard focus (overflow shows).
    pub focused_group: Option<String>,
    /// Delete-group confirm dialog, if asking.
    pub deleting_group: Option<GroupDeleteForm>,
    /// Section origin in window coordinates (layout),
    /// so the menu panel can paint at root over the
    /// sections below instead of under them.
    pub section_origin: (f32, f32),
    /// Card under the pointer (corner overflow shows).
    pub hover_pal: Option<String>,
    /// Card with keyboard focus (overflow shows, v1).
    pub focused_pal: Option<String>,
    /// Saved local card order (v1 `palOrder.ts`,
    /// `pals-order.json` in our app root).
    pub order: Vec<String>,
    /// Order file read (live only; seeded scenes
    /// never read or write the real file).
    pub order_loaded: bool,
    /// Card drag reorder in flight, if any.
    pub card_drag: Option<CardDrag>,
    /// Pal whose release press a finished drag eats
    /// (v1 `consumePalDrag`, one press only).
    suppress_card_press: Option<String>,
    /// Delete confirm dialog, if asking.
    pub deleting: Option<DeleteForm>,
    /// Pal whose canonical thread is open (selected card).
    pub selected_pal: Option<String>,
    pub selected_group: Option<String>,
    /// Group chat shown in the main stage (v1
    /// `GroupsUi.open`); its timeline is held below for
    /// the chat surface lane to paint.
    pub open_group: Option<String>,
    /// Open group's messages, oldest first by `seq`.
    pub timeline: Vec<PalGroupMessage>,
    /// Older messages exist before the first held.
    pub timeline_has_more: bool,
    /// A newest/older page read is in flight.
    pub timeline_loading: bool,
    /// Group composer draft (v1 `GroupComposer` text).
    pub group_draft: TextEdit,
    /// Mentions picked in the composer (id, name).
    pub group_picked: Vec<(String, String)>,
    /// Files uploaded for the next group message
    /// (v1 `GroupComposer` attachments), chip order.
    pub group_attachments: Vec<PalGroupAttachment>,
    /// A picked batch is uploading (v1 `uploading`):
    /// attach + send wait, the line says Attaching\u{2026}
    pub group_uploading: bool,
    /// `pals.groups.send` in flight.
    pub group_send_busy: bool,
    /// Composer error line (send refusal).
    pub group_error: Option<String>,
    /// Send idempotency counter (fresh after success).
    pub group_client_seq: u64,
    /// Title-bar group actions menu open.
    pub group_actions_open: bool,
    /// New group dialog open (v1 `GroupsUi.creating`).
    pub creating_group: bool,
    /// New group form; reset on each open.
    pub create_group: GroupCreateForm,
    /// Group settings sheet (v1 `GroupsUi.settings`),
    /// seeded on open; `None` while closed.
    pub group_settings: Option<Box<GroupSettingsForm>>,
    /// Opener key for the New group dialog: focus
    /// returns there when it closes (v1 Dialog
    /// `useReturnFocus`); set by the opener press.
    pub create_group_return: Option<String>,
    /// Pending sheet opener from a group-menu Settings
    /// pick, consumed when the intent opens the sheet
    /// (the pick itself only records the intent).
    pub group_settings_return: Option<String>,
    /// Pending delete-confirm opener from a card/
    /// group-menu Delete pick, consumed when the
    /// intent asks (the pick records intent only).
    pub delete_return: Option<String>,
    pub intent: Option<Intent>,
    /// Daemon calls queued for `poll` to drain.
    pub outbox: Vec<PalAction>,
    /// Pal whose `pals.open` is in flight (busy guard;
    /// a refusal rolls its selection back).
    opening: Option<String>,
    /// Pal thread ids a turn is running on (list feed;
    /// v1 marks read thread live state).
    pub running_threads: Vec<String>,
    /// Pal thread ids waiting on the user.
    pub waiting_threads: Vec<String>,
    /// Chat shows raw technical steps (v1 toggle, off).
    pub show_technical_steps: bool,
    /// Title-bar Pal actions menu open.
    pub actions_open: bool,
    /// Model just became ready while its hero was up:
    /// (pal id, model label) for the welcome + starters.
    pub welcome: Option<(String, String)>,
    /// Starter prompt pressed on the empty hero; the
    /// owner sends it into the canonical thread.
    pub starter: Option<String>,
    /// Heartbeat card action in flight (v1 card
    /// `busy` state, 44e1640 #2447): one shared guard
    /// across Reply/Explore/Later/More/Dismiss.
    pub heartbeat_busy: Option<HeartbeatBusy>,
    /// Heartbeat More menu open (v1 `Menu`).
    pub heartbeat_more_open: bool,
    /// Reply pressed: (message id, text, thread id)
    /// for the owner to stage as a quote chip (v1
    /// `insertQuoteIntoComposer`).
    pub heartbeat_reply: Option<(String, String, String)>,
    /// Explore pressed: (pal id, revision, message
    /// id, text, thread id) for the owner to send
    /// through the normal chat, then dismiss (v1
    /// `sendToThread` + `changeHeartbeat` dismiss).
    pub heartbeat_explore: Option<(String, u64, String, String, String)>,
    /// Explore sent, its dismiss still owed once the
    /// send settles: (pal id, revision, message id).
    pub heartbeat_explore_dismiss: Option<(String, u64, String)>,
    /// Send settles ahead of the explore send in
    /// submission order, to skip before dismissing.
    pub heartbeat_explore_wait: usize,
    /// Desk children from `threads.list
    /// {parent_thread_id}` (v1 `useChildThreads` cache).
    pub desk_fetched: Vec<DeskTask>,
    /// Canonical thread `desk_fetched` belongs to.
    pub desk_parent: String,
    /// Child rows from the live thread list feed
    /// (v1 `threads` / nav children merge source).
    pub desk_live: Vec<DeskTask>,
    /// Desk list expanded (v1 pill toggle; resets when
    /// nothing is active).
    pub desk_expanded: bool,
    /// A desk children read is in flight.
    pub desk_in_flight: bool,
    /// Poll clock of the last settled desk read; v1
    /// refetches a copy older than 5s on mount.
    pub desk_fetched_at: f64,
    /// Parent of the last desk read attempt; a failed
    /// read waits out the same 5s before retrying.
    pub desk_attempt: String,
    /// Pill dot pulse phase (v1 1.4s interval).
    pub desk_pulse_on: bool,
    /// Poll clock of the last pulse flip.
    pub desk_pulse_at: f64,
    /// Open transfer dialog + pending save (r39).
    pub transfer: Box<TransferUi>,
    /// Other computers' Pals (v1 `useRemotePalsFeed`):
    /// one entry per online non-local member the feed
    /// follows, `pals: None` while unread/unsupported.
    pub remotes: Vec<ComputerPals>,
    /// Full daemon Pals behind the remote rows (name /
    /// version / built-in for export + move), by
    /// machine id.
    pub remote_details: Vec<(String, Vec<crate::pals_rpc::Pal>)>,
    /// Computer whose Pals the sidebar lists; `None`
    /// is this computer (v1 `selected`).
    pub selected_computer: Option<String>,
    /// Computer filter menu open.
    pub computer_menu_open: bool,
    /// Remote Pal row menu open: (machine, pal id).
    pub remote_menu: Option<(String, String)>,
    /// Every member with what a move needs to know
    /// (synced from the machines feed in poll).
    pub machine_facts: Vec<MachineFacts>,
    /// This computer's member id, once known.
    pub local_machine_id: Option<String>,
    /// This computer's name (v1 `useLocalComputerName`
    /// fallback "This computer" when empty).
    pub local_computer_name: String,
    /// Remote daemon features by machine id, learned
    /// on relay connect (`daemon.info`).
    pub machine_features: Vec<(String, Vec<String>)>,
    /// Daemon calls queued for other computers, drained
    /// by poll over the relay.
    pub remote_outbox: Vec<(String, PalAction)>,
    /// Machines the remote feed currently follows
    /// (online non-local members); a change re-reads.
    remote_feed_ids: Vec<String>,
    /// Computer the open create dialog targets
    /// (`None` = this computer).
    create_machine: Option<String>,
    /// Remote Pal whose `pals.open` is in flight.
    opening_remote: Option<(String, String)>,
}

/// What a settled intent/call asks the shell owner to
/// do (notice paint / thread open live in `main`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Named refusal/failure line (v1 toast text).
    Notice(String),
    /// `pals.open` answered: open this canonical
    /// thread as the Pal's conversation.
    OpenThread {
        /// Pal that was opened.
        pal_id: String,
        /// Its canonical thread id.
        thread_id: String,
    },
    /// Group chat entry (v1 `openGroup`): show the
    /// group in the main stage; the owner drops any
    /// settings page over it.
    OpenGroup {
        /// Group that was opened.
        group_id: String,
    },
    /// Open the Pal settings drawer for this Pal.
    OpenSettings(String),
    /// Open the Pal settings drawer on Heartbeat.
    OpenHeartbeatSettings(String),
    /// Onboarding chat-apps finish: the Pal opened,
    /// its settings drawer opens on Chat apps (v1
    /// `openPal` then `openPalSettings(id,
    /// 'chat-apps')`).
    OpenThreadChatApps {
        /// Pal that was opened.
        pal_id: String,
        /// Its canonical thread id.
        thread_id: String,
    },
    /// Group row menu Settings (v1
    /// `openGroup(id, 'settings')`): show the group
    /// with its settings sheet up (seeded here).
    OpenGroupSettings {
        /// Group that was opened.
        group_id: String,
    },
    /// Desk row press: open the background thread as
    /// an ordinary conversation (v1 `openThread`).
    OpenDeskThread {
        /// Background thread id.
        thread_id: String,
    },
    /// Import Pal…: show the file picker, then inspect
    /// the pick for this computer (`None` = this one).
    /// Only poll can show it (it owns the `Tx`).
    ImportPal {
        /// Computer the package installs on.
        machine_id: Option<String>,
    },
    /// Group composer paperclip: show the file
    /// picker, then upload the picks in order (v1
    /// `attach` + `uploadGroupFiles`). Only poll can
    /// show it (it owns the `Tx`).
    AttachGroupFiles,
    /// A Pal opened on another computer: its
    /// conversation lives there (multi-machine chat
    /// lane); the owner selects that computer and
    /// names it, never paints a local thread for it.
    OpenRemoteThread {
        /// Computer it lives on.
        machine_id: String,
        /// Pal that was opened.
        pal_id: String,
        /// Its canonical thread id there.
        thread_id: String,
    },
}

/// The daemon error code is lost on the call path
/// (message string only), so v1's `isMethodNotFound`
/// matches on the message text (pals_memory pattern).
fn is_unsupported(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("method not found") || lower.contains("-32601")
}

impl PalsUi {
    /// The Pal a thread belongs to (v1 `palForThread`).
    pub fn pal_for_thread(&self, thread_id: &str) -> Option<&Pal> {
        self.pals.iter().find(|pal| pal.owns_thread(thread_id))
    }

    /// The Pal a thread belongs to here or on another
    /// computer (v1 `useThreadPalAvatar` lookup: local
    /// first, then each remote feed).
    pub fn thread_pal(&self, thread_id: &str) -> Option<&Pal> {
        self.pal_for_thread(thread_id).or_else(|| {
            self.remotes
                .iter()
                .filter_map(|remote| remote.pals.as_deref())
                .flatten()
                .find(|pal| pal.owns_thread(thread_id))
        })
    }

    /// Every Pal-owned thread id (list filtering),
    /// this computer's and every other computer's
    /// (v1 `palThreadIds` + `remotePalThreadIds`).
    pub fn pal_thread_ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        let remote_pals = self
            .remotes
            .iter()
            .filter_map(|remote| remote.pals.as_deref())
            .flatten();
        for pal in self.pals.iter().chain(remote_pals) {
            if let Some(id) = &pal.canonical_thread_id {
                ids.push(id.clone());
            }
            ids.extend(pal.thread_ids.iter().cloned());
        }
        ids
    }

    /// Live mark for one Pal from the list feed.
    pub fn mark_of(&self, pal: &Pal) -> Mark {
        let has = |ids: &[String]| {
            pal.canonical_thread_id
                .iter()
                .chain(pal.thread_ids.iter())
                .any(|id| ids.contains(id))
        };
        pal.effective_mark(LiveState {
            waiting: has(&self.waiting_threads),
            working: has(&self.running_threads),
            unread: false,
        })
    }

    /// Refresh card marks after the list feed moves.
    pub fn refresh_marks(&mut self) {
        let marks: Vec<Mark> = self.pals.iter().map(|pal| self.mark_of(pal)).collect();
        for (pal, mark) in self.pals.iter_mut().zip(marks) {
            pal.mark = mark;
        }
    }

    /// Active desk tasks for `parent` (v1 merge: the
    /// fetched children in read order, live list rows
    /// replacing their fetched copy in place and
    /// live-only children appended; then the delegated
    /// running/waiting filter).
    pub fn desk_active(&self, parent: &str) -> Vec<DeskTask> {
        if parent.is_empty() {
            return Vec::new();
        }
        let mut merged: Vec<DeskTask> = Vec::new();
        if self.desk_parent == parent {
            merged.extend(self.desk_fetched.iter().cloned());
        }
        for task in &self.desk_live {
            if task.parent_thread_id.as_deref() != Some(parent) {
                continue;
            }
            if let Some(at) = merged.iter().position(|held| held.id == task.id) {
                merged[at] = task.clone();
            } else {
                merged.push(task.clone());
            }
        }
        merged.retain(DeskTask::active);
        merged
    }

    /// Whether the desk children read is owed for
    /// `parent` at poll clock `now` (v1: on mount when
    /// the cached copy is older than 5s; one in flight).
    /// Marks the read in flight when owed.
    pub fn desk_want(&mut self, parent: &str, now: f64) -> bool {
        if parent.is_empty() || self.desk_in_flight {
            return false;
        }
        if self.desk_attempt == parent && now - self.desk_fetched_at < 5.0 {
            return false;
        }
        self.desk_attempt = parent.to_owned();
        self.desk_fetched_at = now;
        self.desk_in_flight = true;
        true
    }

    /// Settle the desk children read; a failure keeps
    /// the last rows silently (v1 `catch(() => {})`).
    pub fn apply_desk(
        &mut self,
        parent: &str,
        result: Result<Vec<crate::daemon::ThreadRow>, String>,
    ) {
        self.desk_in_flight = false;
        if let Ok(rows) = result {
            self.desk_parent = parent.to_owned();
            self.desk_fetched = rows.iter().map(DeskTask::from_row).collect();
        }
        self.desk_collapse_if_idle();
    }

    /// Fold the live thread list's child rows (the
    /// desk's second source; a status change lands
    /// here without waiting for the children read).
    pub fn fold_desk_live(&mut self, rows: &[crate::daemon::ThreadRow]) {
        self.desk_live = rows
            .iter()
            .filter(|row| row.parent_thread_id.is_some())
            .map(DeskTask::from_row)
            .collect();
        self.desk_collapse_if_idle();
    }

    /// v1: the list collapses when nothing is active.
    fn desk_collapse_if_idle(&mut self) {
        let idle = !self.desk_parent.is_empty() && self.desk_active(&self.desk_parent).is_empty();
        if idle {
            self.desk_expanded = false;
        }
    }

    /// Fold one daemon Pal in place (v1 `put`): the
    /// screen changes before the re-read lands. Draft
    /// and a just-ready model transition survive.
    fn put(&mut self, folded: Pal) {
        self.want_avatars(std::slice::from_ref(&folded), None);
        if let Some(at) = self.pals.iter().position(|pal| pal.id == folded.id) {
            let old = &self.pals[at];
            if !old.model_ready && folded.model_ready {
                self.welcome = Some((folded.id.clone(), folded.model_label.clone()));
            }
            let draft = old.draft.clone();
            self.pals[at] = Pal { draft, ..folded };
        } else {
            self.pals.push(folded);
        }
        self.refresh_marks();
    }

    /// Queue one daemon call; list re-reads coalesce
    /// while one is already queued (v1 60ms window).
    pub fn queue(&mut self, action: PalAction) {
        let coalesces = matches!(action, PalAction::List | PalAction::GroupsList);
        if coalesces && self.outbox.contains(&action) {
            return;
        }
        self.outbox.push(action);
    }

    /// Queue one call for another computer (relay);
    /// its list re-reads coalesce like the local ones.
    pub fn queue_remote(&mut self, machine_id: &str, action: PalAction) {
        if action == PalAction::List
            && self
                .remote_outbox
                .iter()
                .any(|(machine, queued)| machine == machine_id && *queued == action)
        {
            return;
        }
        self.remote_outbox.push((machine_id.to_owned(), action));
    }

    /// Queue on the computer a Pal/package lives on
    /// (`None` = this computer, v1 `clientOfComputer`).
    fn queue_on(&mut self, machine_id: Option<&str>, action: PalAction) {
        match machine_id {
            Some(machine) if Some(machine) != self.local_machine_id.as_deref() => {
                self.queue_remote(machine, action);
            }
            _ => self.queue(action),
        }
    }

    /// Queue `pals.avatar.get` for every listed Pal
    /// whose uploaded picture is not decoded yet
    /// (v1 `usePalAvatarFile` per card; claim dedupes
    /// in-flight/decoded revisions).
    fn want_avatars(&mut self, pals: &[Pal], machine_id: Option<&str>) {
        for (pal_id, revision) in avatar_wants(pals) {
            if crate::pals_portraits::claim_uploaded(&pal_id, revision) {
                self.queue_on(machine_id, PalAction::AvatarGet { pal_id, revision });
            }
        }
    }

    /// This computer's display name (v1 fallback).
    pub fn local_name(&self) -> &str {
        if self.local_computer_name.is_empty() {
            "This computer"
        } else {
            &self.local_computer_name
        }
    }

    /// The computer filter's choices (v1
    /// `computerChoices` over the held lists).
    pub fn choices(&self) -> Vec<ComputerChoice> {
        crate::pals_transfer::computer_choices(
            self.local_name(),
            &self.pals,
            &self.remotes,
            self.selected_computer.as_deref(),
        )
    }

    /// The selected choice (this computer when the
    /// selected one is no longer offered).
    pub fn choice(&self) -> ComputerChoice {
        let choices = self.choices();
        crate::pals_transfer::selected_choice(&choices, self.selected_computer.as_deref()).clone()
    }

    /// Sync the machines feed in (poll): facts for the
    /// move dialog, this computer's id/name, and the
    /// remote Pals feed — every online non-local member
    /// is read once when it joins the feed, a computer
    /// that leaves/offlines publishes nothing and a
    /// selected one falls back to this computer (v1
    /// `useRemotePalsFeed`). `machines` rows are
    /// (id, name, online, local).
    pub fn sync_computers(&mut self, machines: &[(String, String, bool, bool)]) {
        self.machine_facts = machines
            .iter()
            .map(|(id, name, online, _local)| MachineFacts {
                machine_id: id.clone(),
                name: name.clone(),
                offline: !online,
                member: true,
                features: self
                    .machine_features
                    .iter()
                    .find(|(machine, _)| machine == id)
                    .map(|(_, features)| features.clone()),
            })
            .collect();
        if let Some((id, name, _, _)) = machines.iter().find(|(_, _, _, local)| *local) {
            self.local_machine_id = Some(id.clone());
            self.local_computer_name.clone_from(name);
        }
        let feed: Vec<&(String, String, bool, bool)> = machines
            .iter()
            .filter(|(_, _, online, local)| *online && !local)
            .collect();
        let feed_ids: Vec<String> = feed.iter().map(|(id, _, _, _)| id.clone()).collect();
        if feed_ids == self.remote_feed_ids {
            // Names may still have moved.
            for remote in &mut self.remotes {
                if let Some((_, name, _, _)) =
                    feed.iter().find(|(id, _, _, _)| *id == remote.machine_id)
                {
                    remote.name.clone_from(name);
                }
            }
            return;
        }
        self.remotes
            .retain(|remote| feed_ids.contains(&remote.machine_id));
        self.remote_details
            .retain(|(machine, _)| feed_ids.contains(machine));
        if let Some(selected) = &self.selected_computer
            && !feed_ids.contains(selected)
        {
            self.selected_computer = None;
        }
        for (id, name, _, _) in feed {
            if !self.remotes.iter().any(|remote| &remote.machine_id == id) {
                self.remotes.push(ComputerPals {
                    machine_id: id.clone(),
                    name: name.clone(),
                    pals: None,
                });
                self.queue_remote(id, PalAction::List);
            } else if let Some(remote) = self
                .remotes
                .iter_mut()
                .find(|remote| &remote.machine_id == id)
            {
                remote.name.clone_from(name);
            }
        }
        self.remote_feed_ids = feed_ids;
    }

    /// A remote daemon named its features on relay
    /// connect; the move dialog reads them.
    pub fn remote_features(&mut self, machine_id: &str, features: Vec<String>) {
        match self
            .machine_features
            .iter_mut()
            .find(|(machine, _)| machine == machine_id)
        {
            Some((_, held)) => *held = features,
            None => self
                .machine_features
                .push((machine_id.to_owned(), features)),
        }
        for fact in &mut self.machine_facts {
            if fact.machine_id == machine_id {
                fact.features = self
                    .machine_features
                    .iter()
                    .find(|(machine, _)| machine == machine_id)
                    .map(|(_, features)| features.clone());
            }
        }
    }

    /// Another computer's `pals.changed`: re-read its
    /// list (v1 80ms coalesce approximated by the
    /// queue's list coalescing).
    pub fn remote_pals_changed(&mut self, machine_id: &str) {
        if self.remote_feed_ids.iter().any(|id| id == machine_id) {
            self.queue_remote(machine_id, PalAction::List);
        }
    }

    /// Connected (or reconnected): v1 re-reads the
    /// Pals + groups lists; an older daemon answers
    /// method-not-found and the section stays hidden.
    pub fn connected(&mut self) {
        if !self.order_loaded {
            self.order_loaded = true;
            self.order = load_order(&order_path());
        }
        if !self.sections_loaded {
            self.sections_loaded = true;
            (self.pals_collapsed, self.groups_collapsed) = load_sections(&sections_path());
        }
        self.queue(PalAction::List);
        self.queue(PalAction::GroupsList);
        // v1 re-reads every held timeline on reconnect.
        if let Some(group_id) = self.open_group.clone() {
            self.load_timeline(group_id, None, None);
        }
    }

    /// v1 `SectionToggle`: fold/unfold one section,
    /// independent of the other, persisted live.
    pub fn toggle_pals_section(&mut self) {
        self.pals_collapsed = !self.pals_collapsed;
        self.save_sections();
    }

    /// Groups half of [`Self::toggle_pals_section`].
    pub fn toggle_groups_section(&mut self) {
        self.groups_collapsed = !self.groups_collapsed;
        self.save_sections();
    }

    fn save_sections(&self) {
        if self.sections_loaded {
            save_sections(
                &sections_path(),
                (self.pals_collapsed, self.groups_collapsed),
            );
        }
    }

    /// Queue one `pals.groups.messages` page for the
    /// open group (newest when both cursors are absent).
    pub(crate) fn load_timeline(
        &mut self,
        group_id: String,
        before_seq: Option<u64>,
        after_seq: Option<u64>,
    ) {
        if after_seq.is_none() {
            self.timeline_loading = true;
        }
        self.queue(PalAction::GroupsMessages {
            group_id,
            before_seq,
            after_seq,
            limit: None,
        });
    }

    /// v1 `openGroup`: select the row, hold the group
    /// open, read its newest page. A different group
    /// starts from an empty timeline.
    fn open_group(&mut self, group_id: String) -> Effect {
        if self.open_group.as_deref() != Some(group_id.as_str()) {
            self.timeline.clear();
            self.timeline_has_more = false;
        }
        self.open_group = Some(group_id.clone());
        self.selected_group = Some(group_id.clone());
        self.selected_pal = None;
        self.load_timeline(group_id.clone(), None, None);
        Effect::OpenGroup { group_id }
    }

    /// Submit the New group form (v1 `create`): problems
    /// paint and nothing is sent; a clean form queues
    /// `pals.groups.create` busy-guarded.
    pub fn submit_create_group(&mut self) {
        if !self.creating_group {
            return;
        }
        let form = &mut self.create_group;
        // v1 `create`: in flight drops the press whole;
        // a press on problems bumps `attempt` (the
        // announcer remounts) and clears the failure.
        if form.busy {
            return;
        }
        form.attempted = true;
        if form.problems() != (None, None) {
            form.attempt += 1;
            form.error = None;
            return;
        }
        form.busy = true;
        form.creating = Some(form.name.text.trim().to_owned());
        form.error = None;
        let params = CreateGroup {
            name: form.name.text.trim().to_owned(),
            pal_ids: form.picked.clone(),
            reply_mode: Some(form.reply_mode.clone()),
            speaking_mode: None,
            group_prompt: None,
        };
        self.queue(PalAction::GroupsCreate(Box::new(params)));
    }

    /// v1 `openGroupSettings`: seed the sheet form
    /// from the held group. False when it is not held.
    pub fn open_group_settings(&mut self, group_id: &str) -> bool {
        self.open_group_settings_to(group_id, None)
    }

    /// Sheet open from a named opener element: focus
    /// moves into the sheet at the press and returns
    /// to `opener` when it closes (v1 Sheet `focus` +
    /// `useReturnFocus`).
    pub fn open_group_settings_from(&mut self, group_id: &str, opener: &str) -> bool {
        self.open_group_settings_to(group_id, Some(opener.to_owned()))
    }

    fn open_group_settings_to(&mut self, group_id: &str, return_to: Option<String>) -> bool {
        let Some(group) = self.groups.iter().find(|group| group.id == group_id) else {
            return false;
        };
        let mut form = GroupSettingsForm::open(group);
        form.return_to = return_to;
        self.group_settings = Some(Box::new(form));
        true
    }

    /// v1 `askDeleteGroup`, recording the opener key
    /// focus returns to when the confirm closes. The
    /// confirm dialog asks regardless; only the delete
    /// call needs the daemon. The settings sheet stays
    /// under it.
    pub fn ask_delete_group_from(&mut self, group_id: &str, return_to: Option<String>) {
        if let Some(group) = self.groups.iter().find(|group| group.id == group_id) {
            self.deleting_group = Some(GroupDeleteForm {
                group_id: group.id.clone(),
                name: group.name.clone(),
                busy: false,
                return_to,
            });
        }
    }

    /// Save the sheet (v1 `save`): problems or an
    /// over-long prompt send nothing; a clean form
    /// queues `pals.groups.update` with every field,
    /// the organizer dropped when no longer a member.
    pub fn submit_group_settings(&mut self) {
        let Some(form) = &mut self.group_settings else {
            return;
        };
        if form.busy || form.problems() != (None, None) || form.prompt_over() {
            return;
        }
        form.busy = true;
        form.error = None;
        form.saved = false;
        let organizer = form
            .organizer
            .clone()
            .filter(|id| form.members.iter().any(|member| &member.pal_id == id));
        let params = UpdateGroup {
            group_id: form.group_id.clone(),
            name: Some(form.name.text.trim().to_owned()),
            reply_mode: Some(form.reply_mode.clone()),
            speaking_mode: Some(form.speaking_mode.clone()),
            group_prompt: Some(form.prompt.text.clone()),
            members: Some(
                form.members
                    .iter()
                    .map(|member| PalGroupMember {
                        pal_id: member.pal_id.clone(),
                        status: if member.active {
                            PalGroupMemberStatus::Active
                        } else {
                            PalGroupMemberStatus::Inactive
                        },
                        model: member.model.clone(),
                    })
                    .collect(),
            ),
            organizer_pal_id: Some(organizer),
            keep_talking: Some(form.keep_talking),
            auto_continue_plan: Some(form.auto_continue_plan),
        };
        self.queue(PalAction::GroupsUpdate(Box::new(params)));
    }

    /// Connection lost: an in-flight `pals.open` will
    /// never settle, so its busy guard clears (the
    /// reconnect feed re-reads the lists).
    pub fn disconnected(&mut self) {
        self.opening = None;
        // In-flight create/draft calls never settle.
        self.create.busy = false;
        self.create.describe_busy = false;
        self.timeline_loading = false;
        self.create_group.busy = false;
        self.group_send_busy = false;
        self.desk_in_flight = false;
        // Transfer calls in flight never settle; the
        // dialog unbusies so it can close/retry.
        self.opening_remote = None;
        self.transfer.inspecting = None;
        match &mut self.transfer.dialog {
            Some(TransferDialog::Export { busy, .. }) => *busy = false,
            Some(TransferDialog::Inspect { busy, .. }) => *busy = None,
            Some(TransferDialog::Move { busy, .. }) => *busy = None,
            None => {}
        }
        if let Some(form) = &mut self.deleting {
            form.busy = false;
        }
        if let Some(form) = &mut self.deleting_group {
            form.busy = false;
        }
        if let Some(form) = &mut self.group_settings {
            form.busy = false;
        }
    }

    /// New Pal dialog title (v1 CreatePal header):
    /// the selected computer names itself when the
    /// Pal is made on another machine.
    pub fn create_title(&self) -> String {
        match &self.create_machine {
            Some(machine) => match self
                .choices()
                .iter()
                .find(|choice| choice.machine_id.as_deref() == Some(machine.as_str()))
            {
                Some(choice) => format!("New Pal on {}", choice.name),
                None => "New Pal".to_owned(),
            },
            None => "New Pal".to_owned(),
        }
    }

    /// Create press (v1 `create`): attempted shows all
    /// problems; valid + explicit model queues
    /// `pals.create`, busy until it settles.
    pub fn submit_create(&mut self) {
        let form = &mut self.create;
        form.attempted = true;
        if form.busy
            || crate::pals_create::problems(form)
                .iter()
                .any(Option::is_some)
            || !crate::pals_create::has_explicit_model(&form.model)
        {
            return;
        }
        form.busy = true;
        form.creating_name = Some(form.name.text.clone());
        form.error.clear();
        let params = crate::pals_create::create_params(form);
        // New Pal creates on the selected computer
        // (v1 `openCreatePal` + `clientOfComputer`).
        let machine = self.create_machine.clone();
        self.queue_on(machine.as_deref(), PalAction::Create(Box::new(params)));
    }

    /// The Pal a transfer dialog acts on, from the
    /// held details of the computer it lives on.
    fn transfer_pal(&self, pal_id: &str, machine_id: Option<&str>) -> Option<TransferPal> {
        let detail = match machine_id {
            Some(machine) => self
                .remote_details
                .iter()
                .find(|(id, _)| id == machine)
                .and_then(|(_, pals)| pals.iter().find(|pal| pal.id == pal_id)),
            None => self.details.iter().find(|pal| pal.id == pal_id),
        };
        if let Some(pal) = detail {
            return Some(TransferPal {
                id: pal.id.clone(),
                name: pal.profile.name.clone(),
                version: pal.version,
                built_in: pal.built_in,
            });
        }
        // Card-only fallback (seeded scenes): export
        // needs no version; a move's expected version
        // is then the daemon's to refuse, named.
        let card = match machine_id {
            Some(machine) => self
                .remotes
                .iter()
                .find(|remote| remote.machine_id == machine)
                .and_then(|remote| remote.pals.as_deref())
                .and_then(|pals| pals.iter().find(|pal| pal.id == pal_id)),
            None => self.pals.iter().find(|pal| pal.id == pal_id),
        }?;
        Some(TransferPal {
            id: card.id.clone(),
            name: card.name.clone(),
            version: 0,
            built_in: card.built_in,
        })
    }

    /// Export… (v1 `askExportPal`): open the dialog
    /// for a Pal on `machine_id` (`None` = this one).
    pub fn ask_export(&mut self, pal_id: &str, machine_id: Option<String>) {
        if let Some(pal) = self.transfer_pal(pal_id, machine_id.as_deref()) {
            self.transfer.dialog = Some(TransferDialog::Export {
                pal,
                machine_id,
                memory: false,
                about_you: false,
                busy: false,
                error: None,
            });
        }
    }

    /// Move to computer… (v1 `askMovePal`).
    pub fn ask_move(&mut self, pal_id: &str, machine_id: Option<String>) {
        if let Some(pal) = self.transfer_pal(pal_id, machine_id.as_deref()) {
            self.transfer.dialog = Some(TransferDialog::Move {
                pal,
                machine_id,
                busy: None,
                error: None,
            });
        }
    }

    /// Dismiss the transfer dialog unless a call is in
    /// flight (v1 `dismiss`).
    pub fn close_transfer(&mut self) {
        if self
            .transfer
            .dialog
            .as_ref()
            .is_some_and(|dialog| !dialog.busy())
        {
            self.transfer.dialog = None;
        }
    }

    /// Save file press (v1 `exportPalPackage`): queue
    /// `pals.packages.export` on the Pal's computer;
    /// its answer waits for the save panel in poll.
    pub fn submit_export(&mut self) {
        let Some(TransferDialog::Export {
            pal,
            machine_id,
            memory,
            about_you,
            busy,
            error,
        }) = &mut self.transfer.dialog
        else {
            return;
        };
        if *busy {
            return;
        }
        *busy = true;
        *error = None;
        let action = PalAction::PackagesExport {
            pal_id: pal.id.clone(),
            include_memory: *memory,
            include_user_context: *about_you,
        };
        let machine = machine_id.clone();
        self.queue_on(machine.as_deref(), action);
    }

    /// Install press (v1 `installInspected`).
    pub fn submit_install(&mut self) {
        self.submit_inspect(InspectBusy::Install);
    }

    /// Update press (v1 `updateFromInspected`).
    pub fn submit_update(&mut self) {
        self.submit_inspect(InspectBusy::Update);
    }

    fn submit_inspect(&mut self, kind: InspectBusy) {
        let Some(TransferDialog::Inspect {
            text,
            summary,
            machine_id,
            busy,
            error,
        }) = &mut self.transfer.dialog
        else {
            return;
        };
        if busy.is_some() {
            return;
        }
        let action = match kind {
            InspectBusy::Install => PalAction::PackagesInstall {
                package: text.clone(),
            },
            InspectBusy::Update => {
                let Some(installed) = &summary.installed else {
                    return;
                };
                PalAction::PackagesUpdate {
                    pal_id: installed.pal_id.clone(),
                    package: text.clone(),
                }
            }
        };
        *busy = Some(kind);
        *error = None;
        let machine = machine_id.clone();
        self.queue_on(machine.as_deref(), action);
    }

    /// Move here press (v1 `movePal`): `pals.move` on
    /// the computer the Pal lives on.
    pub fn submit_move(&mut self, target_machine: &str, _target_name: &str) {
        let Some(TransferDialog::Move {
            pal,
            machine_id,
            busy,
            error,
        }) = &mut self.transfer.dialog
        else {
            return;
        };
        if busy.is_some() {
            return;
        }
        *busy = Some(target_machine.to_owned());
        *error = None;
        let action = PalAction::Move {
            pal_id: pal.id.clone(),
            machine_id: target_machine.to_owned(),
            expected_version: pal.version,
        };
        let machine = machine_id.clone();
        self.queue_on(machine.as_deref(), action);
    }

    /// A `.kokopal` file was picked (v1
    /// `inspectPalPackageFile`): cap-check + read it,
    /// then `pals.packages.inspect` on the target
    /// computer; the sheet opens on the answer.
    pub fn inspect_package_file(
        &mut self,
        path: &std::path::Path,
        machine_id: Option<String>,
    ) -> Option<Effect> {
        match crate::pals_transfer::read_package_file(path) {
            Ok(text) => {
                self.transfer.inspecting = Some((text.clone(), machine_id.clone()));
                self.queue_on(
                    machine_id.as_deref(),
                    PalAction::PackagesInspect { package: text },
                );
                None
            }
            Err(reason) => Some(Effect::Notice(reason)),
        }
    }

    /// `pals.changed`: re-read the list; the groups
    /// feed also re-reads groups on any Pal change
    /// (v1 `usePalGroupsFeed`: deleting a Pal takes it
    /// out of its groups).
    pub fn pals_changed(&mut self, _changed: &crate::pals_rpc::PalsChanged) {
        self.queue(PalAction::List);
        self.queue(PalAction::GroupsList);
    }

    /// `pals.groups.changed` (v1 feed): a deletion
    /// drops the group (closing it if open); otherwise
    /// re-read the list, and a grown open timeline
    /// reads only what came after the last held `seq`.
    pub fn groups_changed(&mut self, changed: &PalGroupsChanged) {
        if changed.deleted {
            if let Some(group_id) = &changed.group_id {
                self.groups.retain(|group| &group.id != group_id);
                if self.open_group.as_deref() == Some(group_id.as_str()) {
                    self.open_group = None;
                    self.timeline.clear();
                    self.timeline_has_more = false;
                    self.timeline_loading = false;
                }
                if self.selected_group.as_deref() == Some(group_id.as_str()) {
                    self.selected_group = None;
                }
                if self
                    .group_settings
                    .as_ref()
                    .is_some_and(|form| &form.group_id == group_id)
                {
                    self.group_settings = None;
                }
            }
            return;
        }
        self.queue(PalAction::GroupsList);
        if changed.seq.is_some()
            && let Some(group_id) = &changed.group_id
            && self.open_group.as_deref() == Some(group_id.as_str())
            && let Some(last) = self.timeline.last().map(|message| message.seq)
        {
            self.load_timeline(group_id.clone(), None, Some(last));
        }
    }

    /// Card-menu rows for one Pal (v1 `PalMenuItems`):
    /// Duplicate only for a non-built-in Pal;
    /// Move-to-computer waits on member facts
    /// (multi-computer lane), so it never paints here.
    pub fn menu_items(&self, pal: &Pal) -> Vec<MenuItem> {
        let mut items = vec![
            MenuItem::Open,
            MenuItem::MoveUp,
            MenuItem::MoveDown,
            MenuItem::Pin,
            MenuItem::Hide,
        ];
        if !pal.built_in {
            items.push(MenuItem::Duplicate);
        }
        items.extend([MenuItem::Settings, MenuItem::Export, MenuItem::Delete]);
        items
    }

    /// Whether a menu row can be picked (v1 disabled
    /// Move up/down at the grid ends).
    pub fn menu_enabled(&self, pal_id: &str, item: MenuItem) -> bool {
        let ids: Vec<&str> = self.ordered().iter().map(|pal| pal.id.as_str()).collect();
        let at = ids.iter().position(|id| *id == pal_id);
        match item {
            MenuItem::MoveUp => at.is_some_and(|at| at > 0),
            MenuItem::MoveDown => at.is_some_and(|at| at + 1 < ids.len()),
            _ => true,
        }
    }

    /// Open the card menu at a section point.
    pub fn open_card_menu(&mut self, pal_id: String, x: f32, y: f32) {
        self.options_open = false;
        self.card_menu = Some(CardMenu {
            pal_id,
            x,
            y,
            active: None,
        });
    }

    /// Pick one card-menu row (v1 `onSelect`s): the
    /// menu closes first, then the action runs —
    /// flags/duplicate queue `pals.*` (an offline
    /// mutation settles named), Open/Settings/Delete/
    /// Export ride the intent path, Move steps the
    /// saved local order.
    pub fn pick_menu_item(&mut self, pal_id: &str, item: MenuItem) {
        self.card_menu = None;
        let Some(pal) = self.pals.iter().find(|pal| pal.id == pal_id).cloned() else {
            return;
        };
        match item {
            MenuItem::Open => {
                self.selected_pal = Some(pal.id.clone());
                self.selected_group = None;
                self.intent = Some(Intent::OpenPal(pal.id));
            }
            MenuItem::MoveUp => self.step_order(&pal.id, -1),
            MenuItem::MoveDown => self.step_order(&pal.id, 1),
            MenuItem::Pin => self.queue(PalAction::SetFlags {
                pal_id: pal.id,
                hidden: None,
                pinned: Some(!pal.pinned),
            }),
            MenuItem::Hide => self.queue(PalAction::SetFlags {
                pal_id: pal.id,
                hidden: Some(!pal.hidden),
                pinned: None,
            }),
            MenuItem::Duplicate => self.queue(PalAction::Duplicate { pal_id: pal.id }),
            MenuItem::Settings => self.intent = Some(Intent::OpenSettings(pal.id)),
            MenuItem::Export => self.intent = Some(Intent::ExportPal(pal.id)),
            MenuItem::Delete => {
                // The menu row unmounts; focus returns
                // to the card behind it.
                self.delete_return = Some(format!("pal-card-{}", pal.id));
                self.intent = Some(Intent::DeletePal(pal.id));
            }
        }
    }

    /// Open the group row menu at a section point.
    pub fn open_group_menu(&mut self, group_id: String, x: f32, y: f32) {
        self.options_open = false;
        self.card_menu = None;
        self.group_menu = Some(GroupMenu {
            group_id,
            x,
            y,
            active: None,
        });
    }

    /// Pick one group-menu row (v1 `onSelect`s): the
    /// menu closes first, then Open/Settings/Delete
    /// ride the intent path.
    pub fn pick_group_menu_item(&mut self, group_id: &str, item: GroupMenuItem) {
        self.group_menu = None;
        if !self.groups.iter().any(|group| group.id == group_id) {
            return;
        }
        match item {
            GroupMenuItem::Open => {
                self.selected_group = Some(group_id.to_owned());
                self.selected_pal = None;
                self.intent = Some(Intent::OpenGroup(group_id.to_owned()));
            }
            GroupMenuItem::Settings => {
                self.selected_group = Some(group_id.to_owned());
                self.selected_pal = None;
                // The menu row itself unmounts; focus
                // returns to the group row behind it.
                self.group_settings_return = Some(format!("pal-group-row-{group_id}"));
                self.intent = Some(Intent::OpenGroupSettings(group_id.to_owned()));
            }
            GroupMenuItem::Delete => {
                self.delete_return = Some(format!("pal-group-row-{group_id}"));
                self.intent = Some(Intent::DeleteGroup(group_id.to_owned()));
            }
        }
    }

    /// Confirm the delete-group dialog (v1 `confirm`):
    /// busy-guarded `pals.groups.delete`.
    pub fn submit_delete_group(&mut self) {
        let Some(form) = &mut self.deleting_group else {
            return;
        };
        if form.busy {
            return;
        }
        form.busy = true;
        let action = PalAction::GroupsDelete {
            group_id: form.group_id.clone(),
        };
        self.queue(action);
    }

    /// v1 `commitStepPal`: step one Pal in the shown
    /// grid order, keep offscreen saved ids as a tail,
    /// persist (live only).
    fn step_order(&mut self, pal_id: &str, delta: i32) {
        let ids: Vec<String> = self.ordered().iter().map(|pal| pal.id.clone()).collect();
        let Some(from) = ids.iter().position(|id| id == pal_id) else {
            return;
        };
        #[expect(clippy::cast_possible_truncation, reason = "grid index is tiny")]
        let to = from as i32 + delta;
        self.commit_move(&ids, pal_id, to);
    }

    /// v1 `commitMovePal`: move one Pal to a grid
    /// index inside `ids`, keep hidden/offscreen saved
    /// ids as a tail, persist (live only). A no-op
    /// move writes nothing.
    fn commit_move(&mut self, ids: &[String], pal_id: &str, to: i32) {
        let next = move_in_order(ids, pal_id, to);
        if next == ids {
            return;
        }
        let tail: Vec<String> = self
            .order
            .iter()
            .filter(|id| !next.contains(id))
            .cloned()
            .collect();
        self.order = [next, tail].concat();
        if self.order_loaded {
            save_order(&order_path(), &self.order);
        }
    }

    /// v1 `beginPalDrag`: a primary press on a card
    /// arms a pending drag (under two cards, none).
    /// `shown` is how many cards paint (the fold).
    pub fn begin_card_drag(&mut self, pal_id: &str, shown: usize) {
        // A fresh press ends the last drag's press
        // suppression (v1's 250ms window): the drop
        // release lands on the target card, whose
        // press never fires, so nothing else clears it.
        self.suppress_card_press = None;
        if self.card_drag.is_some() {
            return;
        }
        let ids: Vec<String> = self.ordered().iter().map(|pal| pal.id.clone()).collect();
        let Some(from) = ids.iter().position(|id| id == pal_id) else {
            return;
        };
        if ids.len() < 2 || from >= shown {
            return;
        }
        let shown = shown.min(ids.len());
        self.card_drag = Some(CardDrag {
            pal_id: pal_id.to_owned(),
            ids,
            from,
            to: from,
            shown,
            dx: 0.0,
            dy: 0.0,
            active: false,
        });
    }

    /// v1 `trackPalDrag`: past the 6px threshold the
    /// drag lifts; the target slot follows the pointer
    /// in section coordinates. Returns whether active.
    pub fn track_card_drag(&mut self, dx: f32, dy: f32, px: f32, py: f32) -> bool {
        let Some(drag) = &mut self.card_drag else {
            return false;
        };
        drag.dx = dx;
        drag.dy = dy;
        if !drag.active && dx.hypot(dy) < 6.0 {
            return false;
        }
        let lifted = !drag.active;
        drag.active = true;
        drag.to = grid_target_index(drag.shown, px, py);
        if lifted {
            self.card_menu = None;
        }
        true
    }

    /// v1 `release`: drop commits the move, cancel
    /// (Escape/focus loss) keeps the order; either way
    /// an active drag eats the release press. A press
    /// that never lifted is just a click.
    pub fn end_card_drag(&mut self, end: DragEnd) {
        let Some(drag) = self.card_drag.take() else {
            return;
        };
        if !drag.active {
            return;
        }
        self.suppress_card_press = Some(drag.pal_id.clone());
        if end == DragEnd::Commit && drag.to != drag.from {
            #[expect(clippy::cast_possible_truncation, reason = "grid index is tiny")]
            let to = drag.to as i32;
            self.commit_move(&drag.ids, &drag.pal_id, to);
        }
    }

    /// v1 `consumePalDrag`: true once for the Pal a
    /// finished drag just dropped.
    pub fn consume_card_press(&mut self, pal_id: &str) -> bool {
        if self.suppress_card_press.as_deref() == Some(pal_id) {
            self.suppress_card_press = None;
            true
        } else {
            false
        }
    }

    /// Seeded drag scene: Scout lifted toward Rhea's
    /// slot, ghost mid-travel (snap eye-check only).
    pub fn seed_card_drag(&mut self) {
        self.begin_card_drag("scout", CARD_LIMIT);
        let (x, y) = card_slot(2);
        self.track_card_drag(38.0, 10.0, x + 20.0, y + 30.0);
    }

    /// Ask before deleting (v1 `askDeletePal`): the
    /// one AlertDialog every entry (card menu, title
    /// actions, settings Lifecycle) shares; keep
    /// defaults on.
    pub fn ask_delete(&mut self, pal_id: String, name: String, built_in: On) {
        self.ask_delete_from(pal_id, name, built_in, None);
    }

    /// `ask_delete` recording the opener key focus
    /// returns to when the confirm closes.
    pub fn ask_delete_from(
        &mut self,
        pal_id: String,
        name: String,
        built_in: On,
        return_to: Option<String>,
    ) {
        self.deleting = Some(DeleteForm {
            pal_id,
            name,
            built_in: built_in == On::Yes,
            keep_threads: true,
            busy: false,
            error: None,
            return_to,
        });
    }

    /// Confirm the delete dialog (v1 `confirm`):
    /// busy-guarded `pals.delete` with the keep choice.
    pub fn submit_delete(&mut self) {
        let Some(form) = &mut self.deleting else {
            return;
        };
        if form.busy {
            return;
        }
        form.busy = true;
        form.error = None;
        let action = PalAction::Delete {
            pal_id: form.pal_id.clone(),
            keep_threads: form.keep_threads,
        };
        self.queue(action);
    }

    /// Open the onboarding dialog seeded from the
    /// held Pals/presets (v1 `openPalOnboarding`).
    pub fn open_onboarding(&mut self) {
        self.onboarding = Some(Box::new(crate::pals_onboarding::Form::open(
            &self.details,
            &self.presets,
        )));
    }

    /// Pick an onboarding starter card (v1
    /// `pickChoice`).
    pub fn pick_onboarding(&mut self, choice: crate::pals_onboarding::Choice) {
        if let Some(form) = &mut self.onboarding {
            form.pick(&self.details, &self.presets, choice);
        }
    }

    /// Dismiss onboarding (v1 `dismiss`): record the
    /// done flag, close. Never while a finish save
    /// is in flight (create-dialog precedent).
    pub fn dismiss_onboarding(&mut self) {
        if self.onboarding.as_ref().is_some_and(|form| form.busy) {
            return;
        }
        self.write_onboarding_done();
        self.onboarding = None;
    }

    /// "Create custom Pal" (v1): dismiss (done flag
    /// recorded), then the New Pal dialog on the
    /// selected computer.
    pub fn onboarding_custom(&mut self) {
        if self.onboarding.as_ref().is_some_and(|form| form.busy) {
            return;
        }
        self.write_onboarding_done();
        self.onboarding = None;
        *self.create = CreateForm::default();
        self.create_machine = self.choice().machine_id;
        self.create_open = true;
    }

    /// Record v1 `koko.pals.onboarding.done`, live
    /// only (seeded scenes never write the file).
    fn write_onboarding_done(&self) {
        if self.order_loaded {
            save_onboarding_done(&onboarding_path());
        }
    }

    /// Finish onboarding (v1 `finish`): explicit
    /// model required, then `pals.update` for an
    /// existing Pal (capabilities merged over its
    /// own) or `pals.create` from a preset. No
    /// starter card at all closes, v1 exactly.
    pub fn submit_onboarding(&mut self, open_apps_after: On) {
        use crate::pals_onboarding::{Choice, Finishing};
        let Some(form) = &mut self.onboarding else {
            return;
        };
        if form.busy {
            return;
        }
        let Some(choice) = form.resolved(&self.details, &self.presets) else {
            self.dismiss_onboarding();
            return;
        };
        let display_name = form.display_name(&self.details, &self.presets);
        if !crate::pals_create::has_explicit_model(&form.model) {
            form.error = format!("Choose a model for {display_name} before finishing.");
            return;
        }
        form.busy = true;
        form.error.clear();
        form.open_apps_after = open_apps_after == On::Yes;
        let capabilities = form.capabilities();
        let about = form.about.text.clone();
        match choice {
            Choice::Pal(pal_id) => {
                let Some(detail) = self.details.iter().find(|pal| pal.id == pal_id) else {
                    // Resolved from the held list, so this
                    // is unreachable; refuse named anyway.
                    if let Some(form) = &mut self.onboarding {
                        form.busy = false;
                        form.error = "That Pal is no longer available.".to_owned();
                    }
                    return;
                };
                let expected_version = detail.version;
                // v1 spreads the Pal's own capabilities
                // under the onboarding switches/model;
                // those are every field there is.
                if let Some(form) = &mut self.onboarding {
                    form.finishing = Some(Finishing::Update(pal_id.clone()));
                }
                self.queue(PalAction::Update(Box::new(crate::pals_rpc::UpdatePal {
                    pal_id,
                    expected_version,
                    name: Some(display_name),
                    user_context: Some(about),
                    capabilities: Some(capabilities),
                    ..crate::pals_rpc::UpdatePal::default()
                })));
            }
            Choice::Preset(preset_id) => {
                let Some(preset) = self.presets.iter().find(|preset| preset.id == preset_id) else {
                    if let Some(form) = &mut self.onboarding {
                        form.busy = false;
                        form.error = "That preset is no longer available.".to_owned();
                    }
                    return;
                };
                let params = crate::pals_rpc::CreatePal {
                    name: display_name,
                    description: preset.description.clone(),
                    avatar: Some(preset.avatar.clone()),
                    hue: preset.hue,
                    soul: preset.soul.clone(),
                    user_context: about,
                    capabilities: Some(capabilities),
                    draft_id: None,
                };
                if let Some(form) = &mut self.onboarding {
                    form.finishing = Some(Finishing::Create);
                }
                self.queue(PalAction::Create(Box::new(params)));
            }
        }
    }

    /// Settle the onboarding finish save. `None`
    /// when the call is not onboarding's (the create
    /// dialog / drawer settle their own).
    fn onboarding_settled(
        &mut self,
        action: &PalAction,
        result: Result<Value, String>,
    ) -> Option<Option<Effect>> {
        use crate::pals_onboarding::{Choice, Finishing};
        let form = self.onboarding.as_deref()?;
        if !form.busy {
            return None;
        }
        let ours = match (&form.finishing, action) {
            (Some(Finishing::Update(pal_id)), PalAction::Update(params)) => {
                &params.pal_id == pal_id
            }
            (Some(Finishing::Create), PalAction::Create(_)) => true,
            (None, PalAction::AvatarSet { pal_id, .. }) => {
                form.pending_open.as_deref() == Some(pal_id.as_str())
            }
            _ => false,
        };
        if !ours {
            return None;
        }
        match (action, result) {
            (PalAction::AvatarSet { pal_id, .. }, result) => {
                let pal_id = pal_id.clone();
                self.finish_onboarding_open(&pal_id);
                Some(match result {
                    Ok(_) => None,
                    Err(reason) => Some(Effect::Notice(format!(
                        "Couldn't set the Pal's picture: {reason}"
                    ))),
                })
            }
            (_, Ok(value)) => match action.parse_outcome(&value) {
                Ok(PalOutcome::Pal(pal)) => {
                    self.put(fold_pal(&pal));
                    self.selected_pal = Some(pal.id.clone());
                    self.selected_group = None;
                    // A preset finish uploads its bundled
                    // portrait before opening (v1
                    // `createPal`); Riri's travels in
                    // create, an update uploads nothing.
                    let portrait = match self
                        .onboarding
                        .as_deref()
                        .and_then(|form| form.resolved(&self.details, &self.presets))
                    {
                        Some(Choice::Preset(preset_id)) if preset_id != "riri" => {
                            crate::pals_portraits::read_preset_portrait(Some(&preset_id))
                        }
                        _ => None,
                    };
                    let created = matches!(
                        self.onboarding
                            .as_deref()
                            .and_then(|form| form.finishing.as_ref()),
                        Some(Finishing::Create)
                    );
                    if created && let Some((mime, data_base64)) = portrait {
                        if let Some(form) = &mut self.onboarding {
                            form.finishing = None;
                            form.pending_open = Some(pal.id.clone());
                        }
                        self.queue(PalAction::AvatarSet {
                            pal_id: pal.id.clone(),
                            expected_version: pal.version,
                            mime,
                            data_base64,
                        });
                    } else {
                        self.finish_onboarding_open(&pal.id);
                    }
                    Some(None)
                }
                _ => {
                    self.onboarding_failed("The daemon did not save your Pal setup.");
                    Some(None)
                }
            },
            (_, Err(reason)) => {
                // Fields kept for another press (v1).
                // Refusal copy is v1 `problemSentence`
                // with action "save your Pal setup",
                // not the raw daemon words.
                self.onboarding_failed(
                    &crate::rest::TaskFailure::from(reason.as_str())
                        .sentence("save your Pal setup"),
                );
                Some(None)
            }
        }
    }

    fn onboarding_failed(&mut self, reason: &str) {
        if let Some(form) = &mut self.onboarding {
            form.busy = false;
            form.finishing = None;
            form.pending_open = None;
            form.error = reason.to_owned();
        }
    }

    /// v1 finish tail: done flag, close, open the
    /// Pal; the chat-apps finish remembers to land
    /// in its drawer once the open settles.
    fn finish_onboarding_open(&mut self, pal_id: &str) {
        let apps = self
            .onboarding
            .as_deref()
            .is_some_and(|form| form.open_apps_after);
        self.write_onboarding_done();
        self.onboarding = None;
        self.onboarding_apps = apps.then(|| pal_id.to_owned());
        self.queue(PalAction::Open {
            pal_id: pal_id.to_owned(),
        });
    }

    /// Consume the recorded press intent. `live` is a
    /// connected daemon behind the shell; without one
    /// (seeded scene / offline) every press refuses
    /// named instead of faking its surface.
    pub fn take_intent(&mut self, live: Link) -> Option<Effect> {
        let intent = self.intent.take()?;
        let refusal = |words: &str| Some(Effect::Notice(words.to_owned()));
        match intent {
            Intent::OpenPal(pal_id) => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod — this Pal was not opened.");
                }
                if self.opening.is_some() {
                    return None;
                }
                self.opening = Some(pal_id.clone());
                self.queue(PalAction::Open { pal_id });
                None
            }
            Intent::OpenGroup(group_id) => {
                if live == Link::Offline {
                    // Roll the row selection back to the
                    // group actually open (if any).
                    self.selected_group = self.open_group.clone();
                    return refusal("Not connected to kokod — this group was not opened.");
                }
                Some(self.open_group(group_id))
            }
            Intent::NewPal => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod \u{2014} a Pal was not created.");
                }
                *self.create = CreateForm::default();
                // Creates on the selected computer (v1).
                self.create_machine = self.choice().machine_id;
                self.create_open = true;
                None
            }
            Intent::OpenSettings(pal_id) => {
                if self.details.iter().any(|pal| pal.id == pal_id) {
                    Some(Effect::OpenSettings(pal_id))
                } else {
                    refusal("That Pal isn't loaded yet — its settings were not opened.")
                }
            }
            Intent::OpenHeartbeatSettings(pal_id) => {
                if self.details.iter().any(|pal| pal.id == pal_id) {
                    Some(Effect::OpenHeartbeatSettings(pal_id))
                } else {
                    refusal("That Pal isn't loaded yet — its settings were not opened.")
                }
            }
            Intent::SetUpPals => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod \u{2014} Pals were not set up.");
                }
                self.open_onboarding();
                None
            }
            Intent::ImportPal => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod \u{2014} a Pal was not imported.");
                }
                // Installs on the selected computer (v1
                // `useImportPal(choice.machineId)`).
                Some(Effect::ImportPal {
                    machine_id: self.choice().machine_id,
                })
            }
            Intent::OpenRemotePal { machine_id, pal_id } => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod — this Pal was not opened.");
                }
                if self.opening_remote.is_some() {
                    return None;
                }
                self.opening_remote = Some((machine_id.clone(), pal_id.clone()));
                self.queue_remote(&machine_id, PalAction::Open { pal_id });
                None
            }
            Intent::NewGroup => {
                // v1 opens the dialog regardless; only the
                // create call needs the daemon.
                self.create_group = GroupCreateForm::default();
                self.creating_group = true;
                None
            }
            Intent::OpenDeskThread(thread_id) => {
                if live == Link::Offline {
                    return refusal(
                        "Not connected to kokod \u{2014} this background task was not opened.",
                    );
                }
                Some(Effect::OpenDeskThread { thread_id })
            }
            Intent::DeletePal(pal_id) => {
                // v1 `askDeletePal`: the dialog asks
                // regardless; only the delete call
                // needs the daemon.
                let return_to = self.delete_return.take();
                if let Some(pal) = self.pals.iter().find(|pal| pal.id == pal_id) {
                    let (id, name, built_in) =
                        (pal.id.clone(), pal.display_name().to_owned(), pal.built_in);
                    self.ask_delete_from(id, name, built_in.into(), return_to);
                }
                None
            }
            Intent::OpenGroupSettings(group_id) => {
                let return_to = self.group_settings_return.take();
                if live == Link::Offline {
                    self.selected_group = self.open_group.clone();
                    return refusal("Not connected to kokod \u{2014} this group was not opened.");
                }
                // v1 opens the group with its settings
                // sheet up.
                let _ = self.open_group(group_id.clone());
                self.open_group_settings_to(&group_id, return_to);
                Some(Effect::OpenGroupSettings { group_id })
            }
            Intent::DeleteGroup(group_id) => {
                let return_to = self.delete_return.take();
                self.ask_delete_group_from(&group_id, return_to);
                None
            }
            Intent::AttachGroupFiles => {
                // v1 opens the picker regardless; only
                // the upload needs the daemon, and its
                // refusal lands on the composer line.
                // The button is disabled while uploading
                // or sending (v1), so a press then is a
                // no-op here too.
                if self.group_uploading || self.group_send_busy {
                    None
                } else {
                    Some(Effect::AttachGroupFiles)
                }
            }
            Intent::ExportPal(pal_id) => {
                // One export dialog: the transfer lane's
                // (save panel after the answer, v1
                // `exportPalPackage`), not a second form.
                self.ask_export(&pal_id, None);
                None
            }
        }
    }

    /// Settle one queued call. List answers fold into
    /// the shell; method-not-found hides it silently
    /// (v1), any other list failure keeps the last
    /// rows. `pals.open` hands its thread to the
    /// owner; a refusal names the daemon's line and
    /// rolls the card selection back.
    /// Settle one transfer call (export/inspect/
    /// install/update/move) on the computer it ran on
    /// (`None` = this one), v1 `transfer/store.ts`.
    /// Failures keep their dialog open with the line;
    /// inspect's failure is a toast (no sheet yet).
    fn apply_transfer(
        &mut self,
        machine_id: Option<&str>,
        action: &PalAction,
        result: Result<Value, String>,
    ) -> Option<Effect> {
        use crate::pals_transfer::{gap_summary, move_summary, update_summary};
        let dialog_error = |ui: &mut Self, reason: String| {
            match &mut ui.transfer.dialog {
                Some(TransferDialog::Export { busy, error, .. }) => {
                    *busy = false;
                    *error = Some(reason);
                }
                Some(TransferDialog::Inspect { busy, error, .. }) => {
                    *busy = None;
                    *error = Some(reason);
                }
                Some(TransferDialog::Move { busy, error, .. }) => {
                    *busy = None;
                    *error = Some(reason);
                }
                None => return Some(Effect::Notice(reason)),
            }
            None
        };
        match (action, result) {
            (PalAction::PackagesInspect { .. }, Ok(value)) => {
                let (text, target) = self.transfer.inspecting.take()?;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::PackageSummary(summary)) => {
                        self.transfer.dialog = Some(TransferDialog::Inspect {
                            text,
                            summary,
                            machine_id: target,
                            busy: None,
                            error: None,
                        });
                        None
                    }
                    _ => Some(Effect::Notice(
                        "The daemon could not read that package.".to_owned(),
                    )),
                }
            }
            (PalAction::PackagesInspect { .. }, Err(reason)) => {
                self.transfer.inspecting = None;
                Some(Effect::Notice(format!(
                    "Could not read the Pal package: {reason}"
                )))
            }
            (PalAction::PackagesExport { .. }, Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::PackageExport(exported)) => {
                        // Save panel next poll; dialog stays
                        // busy until it answers (v1).
                        let pal_name = match &self.transfer.dialog {
                            Some(TransferDialog::Export { pal, .. }) => {
                                pal.display_name().to_owned()
                            }
                            _ => exported.summary.name.clone(),
                        };
                        self.transfer.pending_save = Some(PendingSave {
                            file_name: exported.file_name,
                            package: exported.package,
                            pal_name,
                            gap_line: gap_summary(&exported.gaps),
                        });
                        None
                    }
                    _ => dialog_error(self, "The daemon did not export the Pal.".to_owned()),
                }
            }
            (PalAction::PackagesInstall { .. }, Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::PackageInstall(installed)) => {
                        self.transfer.dialog = None;
                        let name = installed.pal.profile.name.clone();
                        let pal_id = installed.pal.id.clone();
                        let added = installed.routines_added;
                        let mut lines = Vec::new();
                        if let Some(welcome) = &installed.welcome
                            && !welcome.is_empty()
                        {
                            lines.push(welcome.clone());
                        }
                        if added > 0 {
                            lines.push(format!(
                                "{} off until you turn {} on.",
                                if added == 1 {
                                    "Its routine is".to_owned()
                                } else {
                                    format!("Its {added} routines are")
                                },
                                if added == 1 { "it" } else { "them" }
                            ));
                        }
                        if let Some(gaps) = gap_summary(&installed.gaps) {
                            lines.push(gaps);
                        }
                        // Open it where it installed (v1
                        // `openPalOn`); the notice rides
                        // after via the open settle's own
                        // surface, so name it now.
                        match machine_id {
                            None => {
                                self.put(fold_pal(&installed.pal));
                                self.fold_detail(installed.pal);
                                self.queue(PalAction::Open { pal_id });
                            }
                            Some(machine) => {
                                self.queue_remote(machine, PalAction::Open { pal_id });
                                self.queue_remote(machine, PalAction::List);
                            }
                        }
                        let mut words = format!("Installed {name}");
                        if !lines.is_empty() {
                            words = format!("{words}. {}", lines.join(" "));
                        }
                        Some(Effect::Notice(words))
                    }
                    _ => dialog_error(self, "The daemon did not install the package.".to_owned()),
                }
            }
            (PalAction::PackagesUpdate { .. }, Ok(value)) => match action.parse_outcome(&value) {
                Ok(PalOutcome::PackageUpdate(updated)) => {
                    self.transfer.dialog = None;
                    let name = updated.pal.profile.name.clone();
                    if machine_id.is_none() {
                        self.put(fold_pal(&updated.pal));
                        self.fold_detail(updated.pal);
                    } else if let Some(machine) = machine_id {
                        self.queue_remote(machine, PalAction::List);
                    }
                    let description = [
                        update_summary(&updated.updated, &updated.kept, updated.routines_added),
                        gap_summary(&updated.gaps),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ");
                    let mut words = format!("Updated {name} to {}", updated.package_version);
                    if !description.is_empty() {
                        words = format!("{words}. {description}");
                    }
                    Some(Effect::Notice(words))
                }
                _ => dialog_error(self, "The daemon did not update the Pal.".to_owned()),
            },
            (PalAction::Move { .. }, Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Move(moved)) => {
                        let name = match &self.transfer.dialog {
                            Some(TransferDialog::Move { pal, .. }) => pal.display_name().to_owned(),
                            _ => "This Pal".to_owned(),
                        };
                        self.transfer.dialog = None;
                        let (title, description) = move_summary(&name, &moved);
                        // Show it there (v1 `selectComputer`
                        // + open its thread).
                        let here = Some(moved.machine_id.as_str())
                            == self.local_machine_id.as_deref()
                            || moved.machine_id.is_empty();
                        self.selected_computer = (!here).then(|| moved.machine_id.clone());
                        self.queue(PalAction::List);
                        if !here {
                            self.queue_remote(&moved.machine_id, PalAction::List);
                        }
                        let mut words = title;
                        if let Some(description) = description {
                            words = format!("{words}. {description}");
                        }
                        match moved.thread_id {
                            Some(thread_id) if here => {
                                // Notice first would be lost
                                // under the open; carry it in
                                // the open by queueing the
                                // notice as the effect and
                                // opening via pals.open.
                                self.queue(PalAction::Open {
                                    pal_id: moved.pal_id,
                                });
                                let _ = thread_id;
                                Some(Effect::Notice(words))
                            }
                            Some(thread_id) => Some(Effect::OpenRemoteThread {
                                machine_id: moved.machine_id,
                                pal_id: moved.pal_id,
                                thread_id,
                            }),
                            None => Some(Effect::Notice(words)),
                        }
                    }
                    _ => dialog_error(self, "The daemon did not move the Pal.".to_owned()),
                }
            }
            (_, Err(reason)) => dialog_error(self, reason),
            _ => None,
        }
    }

    /// Settle one call that ran on another computer
    /// (relay): its list folds into the remote rows, a
    /// refusal/unsupported list publishes nothing (v1),
    /// transfer/create/open settle like local ones.
    pub fn apply_remote(
        &mut self,
        machine_id: &str,
        action: &PalAction,
        result: Result<Value, String>,
    ) -> Option<Effect> {
        match action {
            PalAction::PackagesInspect { .. }
            | PalAction::PackagesExport { .. }
            | PalAction::PackagesInstall { .. }
            | PalAction::PackagesUpdate { .. }
            | PalAction::Move { .. } => {
                return self.apply_transfer(Some(machine_id), action, result);
            }
            _ => {}
        }
        match (action, result) {
            (PalAction::List, Ok(value)) => {
                if let Ok(PalOutcome::List(list)) = action.parse_outcome(&value) {
                    let folded: Vec<Pal> = list
                        .pals
                        .iter()
                        .filter(|pal| pal.status != PalStatus::Deleting)
                        .map(fold_pal)
                        .collect();
                    self.want_avatars(&folded, Some(machine_id));
                    match self
                        .remotes
                        .iter_mut()
                        .find(|remote| remote.machine_id == machine_id)
                    {
                        Some(remote) => remote.pals = Some(folded),
                        None => self.remotes.push(ComputerPals {
                            machine_id: machine_id.to_owned(),
                            name: machine_id.to_owned(),
                            pals: Some(folded),
                        }),
                    }
                    match self
                        .remote_details
                        .iter_mut()
                        .find(|(machine, _)| machine == machine_id)
                    {
                        Some((_, pals)) => *pals = list.pals,
                        None => self.remote_details.push((machine_id.to_owned(), list.pals)),
                    }
                }
                None
            }
            (PalAction::List, Err(_)) => {
                // A daemon without Pals (or unreachable)
                // publishes none (v1).
                if let Some(remote) = self
                    .remotes
                    .iter_mut()
                    .find(|remote| remote.machine_id == machine_id)
                {
                    remote.pals = None;
                }
                None
            }
            (PalAction::Open { .. }, Ok(value)) => {
                self.opening_remote = None;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Open(opened)) => Some(Effect::OpenRemoteThread {
                        machine_id: machine_id.to_owned(),
                        pal_id: opened.pal.id,
                        thread_id: opened.thread_id,
                    }),
                    _ => Some(Effect::Notice(
                        "The daemon did not open the Pal.".to_owned(),
                    )),
                }
            }
            (PalAction::Open { .. }, Err(reason)) => {
                self.opening_remote = None;
                Some(Effect::Notice(reason))
            }
            (PalAction::Create(_), Ok(value)) => match action.parse_outcome(&value) {
                Ok(PalOutcome::Pal(pal)) => {
                    if let Some(image) = crate::pals_create::take_create_upload(&mut self.create) {
                        self.create.pending_open = Some(pal.id.clone());
                        self.queue_remote(
                            machine_id,
                            PalAction::AvatarSet {
                                pal_id: pal.id.clone(),
                                expected_version: pal.version,
                                mime: image.mime,
                                data_base64: image.data_base64,
                            },
                        );
                    } else {
                        self.create.busy = false;
                        self.create_open = false;
                        self.queue_remote(machine_id, PalAction::List);
                        self.queue_remote(machine_id, PalAction::Open { pal_id: pal.id });
                    }
                    None
                }
                _ => {
                    self.create.busy = false;
                    self.create.error = "The daemon did not create the Pal.".to_owned();
                    None
                }
            },
            (PalAction::Create(_), Err(reason)) => {
                self.create.busy = false;
                self.create.error = reason;
                None
            }
            (PalAction::AvatarSet { pal_id, .. }, result) => {
                if self.create.pending_open.as_deref() == Some(pal_id.as_str()) {
                    self.create.pending_open = None;
                    self.create.busy = false;
                    self.create_open = false;
                    self.queue_remote(machine_id, PalAction::List);
                    self.queue_remote(
                        machine_id,
                        PalAction::Open {
                            pal_id: pal_id.clone(),
                        },
                    );
                    match result {
                        Ok(_) => None,
                        Err(reason) => Some(Effect::Notice(format!(
                            "Couldn't set the Pal's picture: {reason}"
                        ))),
                    }
                } else {
                    match result {
                        Ok(_) => None,
                        Err(reason) => Some(Effect::Notice(reason)),
                    }
                }
            }
            (PalAction::AvatarGet { pal_id, revision }, result) => {
                match result {
                    Ok(value) => match action.parse_outcome(&value) {
                        Ok(PalOutcome::AvatarImage(image)) => {
                            crate::pals_portraits::store_uploaded(pal_id, *revision, &image);
                        }
                        _ => crate::pals_portraits::fail_uploaded(pal_id, *revision),
                    },
                    Err(_) => crate::pals_portraits::fail_uploaded(pal_id, *revision),
                }
                None
            }
            (PalAction::DraftsCreate { .. }, Ok(value)) => {
                self.create.describe_busy = false;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Draft(draft)) => {
                        self.create.draft_preview = Some(*draft);
                        None
                    }
                    _ => {
                        self.create.describe_error = "Koko did not write a draft.".to_owned();
                        None
                    }
                }
            }
            (PalAction::DraftsCreate { .. }, Err(reason)) => {
                self.create.describe_busy = false;
                self.create.describe_error = reason;
                None
            }
            (other, Err(reason)) if other.is_mutation() => Some(Effect::Notice(reason)),
            _ => None,
        }
    }

    pub fn apply(&mut self, action: &PalAction, result: Result<Value, String>) -> Option<Effect> {
        if matches!(
            action,
            PalAction::PackagesInspect { .. }
                | PalAction::PackagesExport { .. }
                | PalAction::PackagesInstall { .. }
                | PalAction::PackagesUpdate { .. }
                | PalAction::Move { .. }
        ) {
            return self.apply_transfer(None, action, result);
        }
        // A fresh Pal (update/lifecycle/get/open) folds
        // into the detail + its card before settling.
        if let Ok(value) = &result
            && let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(value)
        {
            self.fold_detail(*pal);
        }
        let deleted_name = match (action, &result) {
            (PalAction::Delete { pal_id, .. }, Ok(_)) => self
                .pals
                .iter()
                .find(|pal| &pal.id == pal_id)
                .map(|pal| pal.display_name().to_owned()),
            _ => None,
        };
        if let (PalAction::Delete { pal_id, .. }, Ok(_)) = (action, &result) {
            self.details.retain(|pal| &pal.id != pal_id);
            self.pals.retain(|pal| &pal.id != pal_id);
            if self.selected_pal.as_deref() == Some(pal_id.as_str()) {
                self.selected_pal = None;
            }
            if self
                .card_menu
                .as_ref()
                .is_some_and(|menu| &menu.pal_id == pal_id)
            {
                self.card_menu = None;
            }
            if self
                .deleting
                .as_ref()
                .is_some_and(|form| &form.pal_id == pal_id)
            {
                self.deleting = None;
            }
        }
        if let Some(effect) = self.onboarding_settled(action, result.clone()) {
            return effect;
        }
        match (action, result) {
            (PalAction::List, Ok(value)) => {
                if let Ok(PalOutcome::List(list)) = action.parse_outcome(&value) {
                    self.supported = Some(true);
                    self.presets = list.presets.clone();
                    self.details = list.pals.clone();
                    // v1 `palSections`: a deleting Pal is
                    // listed nowhere.
                    let drafts: Vec<(String, String, bool)> = self
                        .pals
                        .iter()
                        .map(|pal| (pal.id.clone(), pal.draft.clone(), pal.model_ready))
                        .collect();
                    self.pals = list
                        .pals
                        .iter()
                        .filter(|pal| pal.status != PalStatus::Deleting)
                        .map(fold_pal)
                        .collect();
                    for pal in &mut self.pals {
                        if let Some((_, draft, was_ready)) =
                            drafts.iter().find(|(id, _, _)| id == &pal.id)
                        {
                            pal.draft.clone_from(draft);
                            if !was_ready && pal.model_ready {
                                self.welcome = Some((pal.id.clone(), pal.model_label.clone()));
                            }
                        }
                    }
                    self.refresh_marks();
                    for (pal_id, revision) in avatar_wants(&self.pals) {
                        if crate::pals_portraits::claim_uploaded(&pal_id, revision) {
                            self.queue(PalAction::AvatarGet { pal_id, revision });
                        }
                    }
                    if let Some(selected) = &self.selected_pal
                        && !self.pals.iter().any(|pal| &pal.id == selected)
                    {
                        self.selected_pal = None;
                    }
                }
                None
            }
            (PalAction::List, Err(reason)) => {
                if is_unsupported(&reason) {
                    self.supported = Some(false);
                    self.pals.clear();
                    self.details.clear();
                    self.selected_pal = None;
                }
                None
            }
            (PalAction::GroupsList, Ok(value)) => {
                if let Ok(PalOutcome::Groups(groups)) = action.parse_outcome(&value) {
                    self.groups_supported = Some(true);
                    self.groups = groups.iter().map(fold_group).collect();
                    if let Some(selected) = &self.selected_group
                        && !self.groups.iter().any(|group| &group.id == selected)
                    {
                        self.selected_group = None;
                    }
                    if let Some(open) = &self.open_group
                        && !self.groups.iter().any(|group| &group.id == open)
                    {
                        self.open_group = None;
                        self.timeline.clear();
                        self.timeline_has_more = false;
                        self.timeline_loading = false;
                    }
                }
                None
            }
            (PalAction::GroupsList, Err(reason)) => {
                if is_unsupported(&reason) {
                    self.groups_supported = Some(false);
                    self.groups.clear();
                    self.selected_group = None;
                    self.open_group = None;
                    self.timeline.clear();
                    self.timeline_has_more = false;
                    self.timeline_loading = false;
                }
                None
            }
            (PalAction::GroupsCreate(_), Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Group(group)) => {
                        // v1 `putGroup` + close + openGroup.
                        self.put_group(&group);
                        self.creating_group = false;
                        Some(self.open_group(group.id.clone()))
                    }
                    Ok(_) => {
                        self.create_failed("The daemon did not create the group.");
                        None
                    }
                    Err(reason) => {
                        self.create_failed(&reason);
                        None
                    }
                }
            }
            (PalAction::GroupsCreate(_), Err(reason)) => {
                // v1 keeps the dialog, error in its footer.
                self.create_failed(&reason);
                None
            }
            (PalAction::GroupsUpdate(_), Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Group(group)) => {
                        // v1 `putGroup` + Saved line; the
                        // sheet stays up.
                        self.put_group(&group);
                        if let Some(form) = &mut self.group_settings
                            && form.group_id == group.id
                        {
                            form.busy = false;
                            form.saved = true;
                        }
                    }
                    _ => {
                        if let Some(form) = &mut self.group_settings {
                            form.busy = false;
                            form.error = Some("The daemon did not save the group.".to_owned());
                        }
                    }
                }
                None
            }
            (PalAction::GroupsUpdate(_), Err(reason)) => {
                // v1 keeps the sheet, error in its footer.
                if let Some(form) = &mut self.group_settings {
                    form.busy = false;
                    form.error = Some(reason);
                    None
                } else {
                    Some(Effect::Notice(reason))
                }
            }
            (
                PalAction::GroupsMessages {
                    group_id,
                    after_seq,
                    ..
                },
                Ok(value),
            ) => {
                if self.open_group.as_deref() != Some(group_id.as_str()) {
                    return None;
                }
                self.timeline_loading = false;
                if let Ok(PalOutcome::GroupMessages(page)) = action.parse_outcome(&value) {
                    if after_seq.is_none() {
                        self.timeline_has_more = page.has_more;
                    }
                    merge_messages(&mut self.timeline, page.messages);
                    // A long burst may need more than one
                    // page (v1 `loadTimeline` after).
                    if after_seq.is_some()
                        && page.has_more
                        && let Some(last) = self.timeline.last().map(|m| m.seq)
                    {
                        self.load_timeline(group_id.clone(), None, Some(last));
                    }
                }
                None
            }
            (
                PalAction::GroupsMessages {
                    group_id,
                    after_seq,
                    ..
                },
                Err(reason),
            ) => {
                if self.open_group.as_deref() != Some(group_id.as_str()) {
                    return None;
                }
                self.timeline_loading = false;
                // v1 toasts only a newest/older failure;
                // an after-read failure stays quiet.
                if after_seq.is_some() {
                    None
                } else {
                    Some(Effect::Notice(reason))
                }
            }
            (PalAction::GroupsSend(_), Ok(value)) => {
                self.group_send_busy = false;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::GroupMessage(message)) => {
                        // v1 merges the posted message and
                        // clears text/picks; a fresh client
                        // id for the next send.
                        if self.open_group.as_deref() == Some(message.group_id.as_str()) {
                            merge_messages(&mut self.timeline, vec![*message]);
                        }
                        self.group_draft = TextEdit::default();
                        self.group_picked.clear();
                        self.group_attachments.clear();
                        self.group_error = None;
                        self.group_client_seq += 1;
                        None
                    }
                    _ => {
                        self.group_error = Some("The daemon did not post the message.".to_owned());
                        None
                    }
                }
            }
            (PalAction::GroupsSend(_), Err(reason)) => {
                // Draft + picks kept for another press.
                self.group_send_busy = false;
                self.group_error = Some(reason);
                None
            }
            (
                PalAction::GroupsContinue { .. }
                | PalAction::GroupsStop { .. }
                | PalAction::GroupsPlanAct { .. }
                | PalAction::GroupsPlanEdit { .. },
                Ok(value),
            ) => match action.parse_outcome(&value) {
                // v1 `putGroup` on the answered group.
                Ok(PalOutcome::Group(group)) => {
                    self.put_group(&group);
                    None
                }
                _ => None,
            },
            (
                PalAction::GroupsContinue { .. }
                | PalAction::GroupsStop { .. }
                | PalAction::GroupsPlanAct { .. }
                | PalAction::GroupsPlanEdit { .. },
                Err(reason),
            ) => Some(Effect::Notice(reason)),
            (PalAction::Open { .. }, Ok(value)) => {
                self.opening = None;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Open(opened)) => {
                        // v1 `put(result.pal)` then open: the
                        // canonical thread is Pal-owned from
                        // this instant, before any re-read.
                        let mut folded = fold_pal(&opened.pal);
                        if folded.canonical_thread_id.is_none() {
                            folded.canonical_thread_id = Some(opened.thread_id.clone());
                        }
                        if !folded.thread_ids.contains(&opened.thread_id) {
                            folded.thread_ids.push(opened.thread_id.clone());
                        }
                        self.put(folded);
                        self.selected_pal = Some(opened.pal.id.clone());
                        self.selected_group = None;
                        if self.onboarding_apps.as_deref() == Some(opened.pal.id.as_str()) {
                            self.onboarding_apps = None;
                            Some(Effect::OpenThreadChatApps {
                                pal_id: opened.pal.id,
                                thread_id: opened.thread_id,
                            })
                        } else {
                            Some(Effect::OpenThread {
                                pal_id: opened.pal.id,
                                thread_id: opened.thread_id,
                            })
                        }
                    }
                    Err(reason) => Some(Effect::Notice(reason)),
                    _ => Some(Effect::Notice(
                        "The daemon did not open the Pal.".to_owned(),
                    )),
                }
            }
            (PalAction::Open { pal_id }, Err(reason)) => {
                self.opening = None;
                if self.onboarding_apps.as_deref() == Some(pal_id.as_str()) {
                    self.onboarding_apps = None;
                }
                if self.selected_pal.as_deref() == Some(pal_id.as_str()) {
                    self.selected_pal = None;
                }
                Some(Effect::Notice(reason))
            }
            (PalAction::Create(_), Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Pal(pal)) => {
                        // v1 createPal: put, set the picked
                        // image, then open the Pal.
                        let folded = fold_pal(&pal);
                        match self.pals.iter_mut().find(|row| row.id == folded.id) {
                            Some(row) => *row = folded,
                            None => self.pals.push(folded),
                        }
                        self.selected_pal = Some(pal.id.clone());
                        self.selected_group = None;
                        if let Some(image) =
                            crate::pals_create::take_create_upload(&mut self.create)
                        {
                            self.create.pending_open = Some(pal.id.clone());
                            self.queue(PalAction::AvatarSet {
                                pal_id: pal.id.clone(),
                                expected_version: pal.version,
                                mime: image.mime,
                                data_base64: image.data_base64,
                            });
                        } else {
                            self.create.busy = false;
                            self.create_open = false;
                            self.queue(PalAction::Open {
                                pal_id: pal.id.clone(),
                            });
                        }
                        None
                    }
                    _ => {
                        self.create.busy = false;
                        self.create.error = "The daemon did not create the Pal.".to_owned();
                        None
                    }
                }
            }
            (PalAction::Create(_), Err(reason)) => {
                // Fields kept for another press (v1).
                self.create.busy = false;
                self.create.error = reason;
                None
            }
            (PalAction::AvatarSet { pal_id, .. }, result) => {
                // The create flow's picture set: failure
                // is named, the Pal still opens (v1).
                if self.create.pending_open.as_deref() == Some(pal_id.as_str()) {
                    self.create.pending_open = None;
                    self.create.busy = false;
                    self.create_open = false;
                    self.queue(PalAction::Open {
                        pal_id: pal_id.clone(),
                    });
                    match result {
                        Ok(_) => None,
                        Err(reason) => Some(Effect::Notice(format!(
                            "Couldn't set the Pal's picture: {reason}"
                        ))),
                    }
                } else {
                    match result {
                        Ok(_) => None,
                        Err(reason) => Some(Effect::Notice(reason)),
                    }
                }
            }
            (PalAction::AvatarGet { pal_id, revision }, result) => {
                // v1 `avatarFile`: bytes decode into the
                // shared cache; a refusal is forgotten
                // and the fallback keeps painting.
                match result {
                    Ok(value) => match action.parse_outcome(&value) {
                        Ok(PalOutcome::AvatarImage(image)) => {
                            crate::pals_portraits::store_uploaded(pal_id, *revision, &image);
                        }
                        _ => crate::pals_portraits::fail_uploaded(pal_id, *revision),
                    },
                    Err(_) => crate::pals_portraits::fail_uploaded(pal_id, *revision),
                }
                None
            }
            (PalAction::DraftsCreate { .. }, Ok(value)) => {
                self.create.describe_busy = false;
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Draft(draft)) => {
                        self.create.draft_preview = Some(*draft);
                        None
                    }
                    _ => {
                        self.create.describe_error = "Koko did not write a draft.".to_owned();
                        None
                    }
                }
            }
            (PalAction::DraftsCreate { .. }, Err(reason)) => {
                self.create.describe_busy = false;
                self.create.describe_error = reason;
                None
            }
            (PalAction::Lifecycle { .. } | PalAction::SetFlags { .. }, Ok(value)) => {
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Pal(pal)) => {
                        let name = pal.profile.name.clone();
                        self.put(fold_pal(&pal));
                        // v1 toasts only the restart.
                        matches!(
                            action,
                            PalAction::Lifecycle {
                                action: PalLifecycleAction::Restart,
                                ..
                            }
                        )
                        .then(|| Effect::Notice(format!("Restarted {name}")))
                    }
                    _ => None,
                }
            }
            (PalAction::Duplicate { .. }, Ok(value)) => {
                // v1 `duplicatePal`: put the copy, toast
                // "Made {name}".
                match action.parse_outcome(&value) {
                    Ok(PalOutcome::Pal(pal)) => {
                        let name = pal.profile.name.clone();
                        self.put(fold_pal(&pal));
                        Some(Effect::Notice(format!("Made {name}")))
                    }
                    _ => None,
                }
            }
            (PalAction::Delete { .. }, Ok(_)) => {
                // v1 `deletePal` toast; the drop above
                // already closed the dialog.
                deleted_name.map(|name| Effect::Notice(format!("Deleted {name}")))
            }
            (PalAction::Delete { pal_id, .. }, Err(reason)) => {
                // v1 keeps the dialog up on refusal.
                if let Some(form) = &mut self.deleting
                    && &form.pal_id == pal_id
                {
                    form.busy = false;
                    form.error = Some(reason);
                    None
                } else {
                    Some(Effect::Notice(reason))
                }
            }
            (PalAction::GroupsDelete { group_id }, Ok(_)) => {
                // v1 `deleteGroup`: drop + toast
                // "Deleted {name}"; an open/selected
                // group closes with it.
                let name = self
                    .groups
                    .iter()
                    .find(|group| &group.id == group_id)
                    .map(|group| group.name.clone())
                    .or_else(|| {
                        self.deleting_group
                            .as_ref()
                            .filter(|form| &form.group_id == group_id)
                            .map(|form| form.name.clone())
                    });
                self.groups.retain(|group| &group.id != group_id);
                if self.selected_group.as_deref() == Some(group_id.as_str()) {
                    self.selected_group = None;
                }
                if self.open_group.as_deref() == Some(group_id.as_str()) {
                    self.open_group = None;
                    self.timeline.clear();
                    self.timeline_has_more = false;
                    self.timeline_loading = false;
                }
                if self
                    .deleting_group
                    .as_ref()
                    .is_some_and(|form| &form.group_id == group_id)
                {
                    self.deleting_group = None;
                }
                if self
                    .group_settings
                    .as_ref()
                    .is_some_and(|form| &form.group_id == group_id)
                {
                    self.group_settings = None;
                }
                name.map(|name| Effect::Notice(format!("Deleted {name}")))
            }
            (PalAction::GroupsDelete { group_id }, Err(reason)) => {
                // v1 toasts the problem and keeps the
                // dialog up (`deleteGroup` false).
                if let Some(form) = &mut self.deleting_group
                    && &form.group_id == group_id
                {
                    form.busy = false;
                }
                Some(Effect::Notice(reason))
            }
            (PalAction::Heartbeat { pal_id, action, .. }, result) => {
                // Card actions settle here (the drawer
                // settles its own page writes and the
                // shell suppresses this effect then):
                // busy clears either way (v1 `finally`),
                // "Check less often" toasts the new
                // interval on success only, a refusal
                // names itself (v1 `toastProblem`
                // "update heartbeat").
                let was_less = self.heartbeat_busy == Some(HeartbeatBusy::Less);
                self.heartbeat_busy = None;
                self.heartbeat_more_open = false;
                match result {
                    Ok(_) => {
                        if was_less
                            && let HeartbeatAction::Configure {
                                interval_minutes, ..
                            } = action
                        {
                            let name = self.pals.iter().find(|pal| &pal.id == pal_id).map_or_else(
                                || "Your Pal".to_owned(),
                                |pal| pal.display_name().to_owned(),
                            );
                            Some(Effect::Notice(format!(
                                "{name} will check every {}",
                                crate::pals_rpc::format_heartbeat_interval(*interval_minutes)
                            )))
                        } else {
                            None
                        }
                    }
                    Err(reason) => Some(Effect::Notice(format!(
                        "Couldn't update heartbeat. {reason}"
                    ))),
                }
            }
            (other, Err(reason)) if other.is_mutation() => Some(Effect::Notice(reason)),
            _ => None,
        }
    }

    /// v1 `putGroup`: replace in place, else prepend.
    fn put_group(&mut self, group: &PalGroup) {
        let folded = fold_group(group);
        if let Some(at) = self.groups.iter().position(|g| g.id == folded.id) {
            self.groups[at] = folded;
        } else {
            self.groups.insert(0, folded);
        }
        self.groups_supported = Some(true);
    }

    fn create_failed(&mut self, reason: &str) {
        self.create_group.busy = false;
        self.create_group.error = Some(reason.to_owned());
    }

    fn fold_detail(&mut self, pal: crate::pals_rpc::Pal) {
        let card = fold_pal(&pal);
        self.want_avatars(std::slice::from_ref(&card), None);
        if let Some(slot) = self.pals.iter_mut().find(|p| p.id == pal.id) {
            *slot = card;
        }
        if let Some(slot) = self.details.iter_mut().find(|p| p.id == pal.id) {
            *slot = pal;
        } else {
            self.details.push(pal);
        }
    }

    /// v1 `palSections`: pinned by creation, the rest by
    /// last activity newest first, hidden by name.
    fn ordered(&self) -> Vec<&Pal> {
        let mut pinned: Vec<&Pal> = self.pals.iter().filter(|p| p.pinned && !p.hidden).collect();
        pinned.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        let mut rest: Vec<&Pal> = self
            .pals
            .iter()
            .filter(|p| !p.pinned && !p.hidden)
            .collect();
        rest.sort_by(|a, b| {
            b.last_activity_at
                .cmp(&a.last_activity_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        let mut out = pinned;
        out.extend(rest);
        if self.show_hidden {
            let mut hidden: Vec<&Pal> = self.pals.iter().filter(|p| p.hidden).collect();
            hidden.sort_by(|a, b| a.name.cmp(&b.name));
            out.extend(hidden);
        }
        // v1 `orderPals`: saved ids keep their exact
        // relative order over the default list; new
        // Pals append in default order.
        if !self.order.is_empty() {
            let rank = |id: &str| self.order.iter().position(|saved| saved == id);
            let mut indexed: Vec<(usize, &Pal)> = out.into_iter().enumerate().collect();
            indexed.sort_by(|(ai, a), (bi, b)| match (rank(&a.id), rank(&b.id)) {
                (Some(ra), Some(rb)) => ra.cmp(&rb),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => ai.cmp(bi),
            });
            out = indexed.into_iter().map(|(_, pal)| pal).collect();
        }
        out
    }

    fn hidden_count(&self) -> usize {
        self.pals.iter().filter(|p| p.hidden).count()
    }

    /// Seeded scene data: v1 `pals/pals.fixture.tsx` PALS +
    /// the Release crew group, verbatim names/states.
    pub fn seeded() -> Self {
        let pal = |id: &str,
                   name: &str,
                   avatar: Avatar,
                   hue: Option<i32>,
                   pinned: bool,
                   hidden: bool,
                   mark: Mark,
                   created: &str,
                   active: &str| Pal {
            id: id.to_owned(),
            name: name.to_owned(),
            avatar,
            hue,
            pinned,
            hidden,
            status: match mark {
                Mark::Paused => PalStatus::Paused,
                Mark::Error => PalStatus::Error,
                _ => PalStatus::Active,
            },
            mark,
            created_at: created.to_owned(),
            last_activity_at: active.to_owned(),
            description: String::new(),
            built_in: false,
            canonical_thread_id: None,
            thread_ids: Vec::new(),
            attention_blocked: false,
            attention_message: String::new(),
            has_attention: false,
            model_ready: true,
            model_label: String::new(),
            draft: String::new(),
            heartbeat: None,
        };
        let preset = |id: &str| Avatar::Preset(id.to_owned());
        Self {
            supported: Some(true),
            groups_supported: Some(true),
            pals: vec![
                pal(
                    "riri",
                    "Riri",
                    preset("riri"),
                    Some(352),
                    true,
                    false,
                    Mark::None,
                    "2026-11-01T09:00:00Z",
                    "2026-12-19T09:00:00Z",
                ),
                pal(
                    "scout",
                    "Scout",
                    preset("researcher"),
                    Some(160),
                    true,
                    false,
                    Mark::Working,
                    "2026-11-20T09:00:00Z",
                    "2026-12-19T08:00:00Z",
                ),
                pal(
                    "rhea",
                    "Rhea",
                    preset("reviewer"),
                    Some(210),
                    false,
                    false,
                    Mark::None,
                    "2026-12-01T09:00:00Z",
                    "2026-12-19T07:30:00Z",
                ),
                pal(
                    "milo",
                    "Milo",
                    preset("writer"),
                    Some(300),
                    false,
                    false,
                    Mark::Error,
                    "2026-12-01T09:00:00Z",
                    "2026-12-18T21:00:00Z",
                ),
                pal(
                    "juno",
                    "Juno",
                    preset("planner"),
                    Some(45),
                    false,
                    false,
                    Mark::Paused,
                    "2026-12-01T09:00:00Z",
                    "2026-12-17T10:00:00Z",
                ),
                pal(
                    "ivy",
                    "Ivy",
                    Avatar::Emoji("\u{1f331}".to_owned()),
                    None,
                    false,
                    false,
                    Mark::None,
                    "2026-12-01T09:00:00Z",
                    "2026-12-10T10:00:00Z",
                ),
                pal(
                    "hidden",
                    "Atlas",
                    Avatar::Emoji("\u{1f9ed}".to_owned()),
                    None,
                    false,
                    true,
                    Mark::None,
                    "2026-12-01T09:00:00Z",
                    "",
                ),
            ],
            // v1 fixture PRESETS, verbatim.
            presets: [
                (
                    "riri",
                    "Riri",
                    "Your first Pal: fresh, helpful, bright and a bit cheeky.",
                    None,
                    352,
                ),
                (
                    "reviewer",
                    "Reviewer",
                    "Reads changes closely and says what is wrong, what is risky and what is fine.",
                    Some("\u{1f50e}"),
                    210,
                ),
                (
                    "researcher",
                    "Researcher",
                    "Digs into a question across sources and comes back with a checked answer.",
                    Some("\u{1f4da}"),
                    160,
                ),
                (
                    "writer",
                    "Writing partner",
                    "Drafts, edits and tightens writing in your own voice.",
                    Some("\u{270d}\u{fe0f}"),
                    300,
                ),
                (
                    "planner",
                    "Planner",
                    "Turns goals into plans, keeps track of what is due and checks in.",
                    Some("\u{1f5d3}\u{fe0f}"),
                    45,
                ),
            ]
            .into_iter()
            .map(|(id, name, description, emoji, hue)| PalPreset {
                id: id.to_owned(),
                name: name.to_owned(),
                description: description.to_owned(),
                avatar: emoji.map_or_else(
                    || PalAvatar::Preset { id: id.to_owned() },
                    |emoji| PalAvatar::Emoji {
                        emoji: emoji.to_owned(),
                    },
                ),
                hue: Some(hue),
                soul: String::new(),
            })
            .collect(),
            groups: vec![Group {
                id: "group-release".to_owned(),
                name: "Release crew".to_owned(),
                members: ["riri", "rhea", "milo"]
                    .into_iter()
                    .map(|pal_id| Member {
                        pal_id: pal_id.to_owned(),
                        active: true,
                        model: None,
                    })
                    .collect(),
                reply_mode: PalGroupReplyMode::All,
                speaking_mode: PalGroupSpeakingMode::Auto,
                group_prompt: "Keep replies short.".to_owned(),
                organizer_pal_id: Some("riri".to_owned()),
                keep_talking: true,
                auto_continue_plan: false,
                talking: true,
                speaking: vec!["rhea".to_owned()],
                speaking_threads: Vec::new(),
                planning: None,
                auto_round: 0,
                plan: None,
                last_message: None,
            }],
            selected_pal: Some("riri".to_owned()),
            details: vec![seeded_pal()],
            ..Self::default()
        }
    }

    /// Seeded Pal chat scene: Riri's canonical thread
    /// open (model ready), sidebar fixture behind it.
    pub fn seeded_chat() -> Self {
        let mut ui = Self::seeded();
        if let Some(riri) = ui.pals.iter_mut().find(|pal| pal.id == "riri") {
            riri.canonical_thread_id = Some("seed-thread".into());
            riri.thread_ids = vec!["seed-thread".into()];
            riri.built_in = true;
            riri.description = "Your first Pal.".into();
            riri.model_label = "claude-sonnet".into();
        }
        ui
    }

    /// Seeded group chat scene: Release crew open
    /// mid-round, user + Pal + notice + round-end in
    /// the timeline, Rhea writing.
    pub fn seeded_group_chat() -> Self {
        let mut ui = Self::seeded();
        ui.selected_pal = None;
        ui.selected_group = Some("group-release".into());
        ui.open_group = Some("group-release".into());
        let msg = |seq: u64, author: PalGroupAuthor, text: &str, kind: PalGroupMessageKind| {
            PalGroupMessage {
                id: format!("seed-msg-{seq}"),
                group_id: "group-release".into(),
                seq,
                author,
                text: text.into(),
                mentions: Vec::new(),
                mention_all: false,
                kind,
                notice: None,
                created_at: "2026-12-26T09:00:00Z".into(),
                attachments: Vec::new(),
                plan_id: None,
                files: Vec::new(),
            }
        };
        ui.timeline = vec![
            msg(
                1,
                PalGroupAuthor::User,
                "@everyone release notes are ready for a last look",
                PalGroupMessageKind::Message,
            ),
            msg(
                2,
                PalGroupAuthor::Pal {
                    pal_id: "riri".into(),
                },
                "Read them through. The upgrade note needs the new pin spelled out, everything else is clear.",
                PalGroupMessageKind::Message,
            ),
            msg(
                3,
                PalGroupAuthor::Pal {
                    pal_id: "milo".into(),
                },
                "",
                PalGroupMessageKind::Notice,
            ),
            msg(4, PalGroupAuthor::System, "", PalGroupMessageKind::RoundEnd),
            msg(
                5,
                PalGroupAuthor::User,
                "@Rhea can you check the installer line?",
                PalGroupMessageKind::Message,
            ),
        ];
        if let Some(notice) = ui.timeline.get_mut(2) {
            notice.notice = Some(crate::pals_rpc::PalGroupNotice::MemberUnavailable);
        }
        ui
    }

    /// Seeded group plan scene: Release crew with a
    /// proposed three-step plan in the timeline (step
    /// who-selects + remove buttons paint).
    pub fn seeded_group_plan() -> Self {
        use crate::pals_rpc::{
            PalGroupPlan, PalGroupPlanStatus, PalGroupPlanStep, PalGroupPlanStepStatus,
        };
        let mut ui = Self::seeded_group_chat();
        if let Some(group) = ui.groups.first_mut() {
            group.talking = false;
            group.speaking.clear();
            group.plan = Some(PalGroupPlan {
                id: "plan-release".into(),
                group_id: "group-release".into(),
                organizer_pal_id: "riri".into(),
                request_seq: 5,
                status: PalGroupPlanStatus::Proposed,
                current_step: None,
                steps: [
                    ("rhea", "Check the installer line"),
                    ("milo", "Draft the upgrade note"),
                    ("riri", "Post the release summary"),
                ]
                .into_iter()
                .map(|(pal_id, task)| PalGroupPlanStep {
                    pal_id: pal_id.into(),
                    task: task.into(),
                    status: PalGroupPlanStepStatus::Pending,
                    pending_notes: 0,
                })
                .collect(),
                work_dir: None,
                created_at: "2026-12-26T09:01:00Z".into(),
                updated_at: "2026-12-26T09:01:00Z".into(),
            });
        }
        ui.timeline.push(PalGroupMessage {
            id: "seed-msg-6".into(),
            group_id: "group-release".into(),
            seq: 6,
            author: PalGroupAuthor::Pal {
                pal_id: "riri".into(),
            },
            text: String::new(),
            mentions: Vec::new(),
            mention_all: false,
            kind: PalGroupMessageKind::Plan,
            notice: None,
            created_at: "2026-12-26T09:01:00Z".into(),
            attachments: Vec::new(),
            plan_id: Some("plan-release".into()),
            files: Vec::new(),
        });
        ui
    }

    /// Seeded Pal desk scene: five delegated tasks
    /// active (one waiting), list expanded, plus a
    /// native subagent the strip must hide.
    pub fn seeded_desk() -> Self {
        let mut ui = Self::seeded_chat();
        let task = |id: &str, title: &str, kind: &str, status: &str| DeskTask {
            id: id.to_owned(),
            title: title.to_owned(),
            provider_kind: kind.to_owned(),
            parent_thread_id: Some("seed-thread".to_owned()),
            delegation: true,
            subagent: false,
            running: status == "running",
            waiting: status == "awaiting-approval",
        };
        ui.desk_parent = "seed-thread".to_owned();
        ui.desk_fetched = vec![
            task(
                "desk-1",
                "Audit the release checklist",
                "claude-code",
                "running",
            ),
            task(
                "desk-2",
                "Draft the changelog entry",
                "codex",
                "awaiting-approval",
            ),
            task(
                "desk-3",
                "Compare provider pricing",
                "claude-code",
                "running",
            ),
            task("desk-4", "Summarize yesterday's notes", "codex", "running"),
            task("desk-5", "Watch the deploy queue", "claude-code", "running"),
            DeskTask {
                delegation: false,
                subagent: true,
                ..task("desk-sub", "Native subagent", "claude-code", "running")
            },
        ];
        ui.desk_expanded = true;
        ui.desk_pulse_on = true;
        ui
    }

    /// Seeded multi-computer scene: Studio publishes
    /// two Pals (one waiting), selected in the filter.
    pub fn seeded_remote() -> Self {
        let mut ui = Self::seeded();
        ui.local_machine_id = Some("m-local".into());
        ui.local_computer_name = "This Mac".into();
        let mut nova = ui.pals[1].clone();
        nova.id = "nova".into();
        nova.name = "Nova".into();
        nova.pinned = true;
        nova.has_attention = true;
        nova.attention_blocked = true;
        nova.mark = Mark::Waiting;
        let mut iris = ui.pals[5].clone();
        iris.id = "iris".into();
        iris.name = "Iris".into();
        iris.pinned = false;
        iris.hidden = false;
        ui.remotes = vec![ComputerPals {
            machine_id: "m-studio".into(),
            name: "Studio".into(),
            pals: Some(vec![nova, iris]),
        }];
        ui.machine_facts = vec![
            MachineFacts {
                machine_id: "m-local".into(),
                name: "This Mac".into(),
                offline: false,
                member: true,
                features: Some(vec![crate::pals_rpc::PALS_TRANSFER_V1.into()]),
            },
            MachineFacts {
                machine_id: "m-studio".into(),
                name: "Studio".into(),
                offline: false,
                member: true,
                features: Some(vec![crate::pals_rpc::PALS_TRANSFER_V1.into()]),
            },
            MachineFacts {
                machine_id: "m-laptop".into(),
                name: "Laptop".into(),
                offline: true,
                member: true,
                features: None,
            },
        ];
        ui.selected_computer = Some("m-studio".into());
        ui
    }
}

/// v1 `movePalInOrder`: move one id to `to` inside
/// the order, clamped to the ends; unknown id, a
/// lone card, or its own slot returns it unchanged.
fn move_in_order(ids: &[String], pal_id: &str, to: i32) -> Vec<String> {
    let Some(from) = ids.iter().position(|id| id == pal_id) else {
        return ids.to_vec();
    };
    if ids.len() < 2 {
        return ids.to_vec();
    }
    #[expect(clippy::cast_possible_truncation, reason = "grid index is tiny")]
    let last = ids.len() as i32 - 1;
    #[expect(clippy::cast_sign_loss, reason = "clamped to 0..=last")]
    let to = to.clamp(0, last) as usize;
    if to == from {
        return ids.to_vec();
    }
    let mut next = ids.to_vec();
    let id = next.remove(from);
    next.insert(to, id);
    next
}

/// v1 `gridTargetIndex` over the shown card slots:
/// the slot under the pointer, else the nearest slot
/// centre. Slots are the fixed grid geometry
/// (`card_slot`, 54.5x68 cards).
fn grid_target_index(shown: usize, x: f32, y: f32) -> usize {
    let mut best = 0;
    let mut best_dist = f32::INFINITY;
    for index in 0..shown {
        let (sx, sy) = card_slot(index);
        if x >= sx && x <= sx + 54.5 && y >= sy && y <= sy + 68.0 {
            return index;
        }
        let dist = (x - (sx + 27.25)).hypot(y - (sy + 34.0));
        if dist < best_dist {
            best_dist = dist;
            best = index;
        }
    }
    best
}

/// Saved-order file (v1 `pals-order.json` in the
/// config dir; ours in the KokoRune app root).
fn order_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("pals-order.json")
}

/// v1 `loadOrder`: `{order: [ids]}`, anything else
/// (missing, torn, wrong shape) reads as no order.
fn load_order(path: &std::path::Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    value
        .get("order")
        .and_then(Value::as_array)
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// v1 `saveOrder`: tmp file + rename, best effort.
fn save_order(path: &std::path::Path, order: &[String]) {
    if let Some(parent) = path.parent() {
        drop(std::fs::create_dir_all(parent));
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::json!({ "order": order }).to_string();
    if std::fs::write(&tmp, body).is_ok() {
        drop(std::fs::rename(&tmp, path));
    }
}

/// Folded-sections file (v1 prefs
/// `palSectionsCollapsed`; ours in the app root).
fn sections_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("pal-sections.json")
}

/// v1 prefs read: `{pals, groups}` booleans, anything
/// else (missing, torn, wrong shape) reads open.
fn load_sections(path: &std::path::Path) -> (bool, bool) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return (false, false);
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return (false, false);
    };
    let flag = |key: &str| value.get(key).and_then(Value::as_bool).unwrap_or(false);
    (flag("pals"), flag("groups"))
}

/// Tmp file + rename, best effort (v1 prefs write).
fn save_sections(path: &std::path::Path, collapsed: (bool, bool)) {
    let (pals, groups) = collapsed;
    if let Some(parent) = path.parent() {
        drop(std::fs::create_dir_all(parent));
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::json!({ "pals": pals, "groups": groups }).to_string();
    if std::fs::write(&tmp, body).is_ok() {
        drop(std::fs::rename(&tmp, path));
    }
}

/// Onboarding done-flag file (v1 localStorage
/// `koko.pals.onboarding.done`; ours in the app
/// root).
fn onboarding_path() -> std::path::PathBuf {
    crate::bundle::app_root().join("pals-onboarding.json")
}

/// Tmp file + rename, best effort (v1 prefs write).
fn save_onboarding_done(path: &std::path::Path) {
    if let Some(parent) = path.parent() {
        drop(std::fs::create_dir_all(parent));
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::json!({ "done": true }).to_string();
    if std::fs::write(&tmp, body).is_ok() {
        drop(std::fs::rename(&tmp, path));
    }
}

/// v1 `usePalsMark`: the one mark a folded Pals
/// section shows for every Pal inside it — waiting
/// beats a problem, work and unread; paused stays
/// out (a choice, not something asking for them).
fn folded_mark(marks: impl IntoIterator<Item = Mark>) -> Mark {
    let mut best = Mark::None;
    for mark in marks {
        let rank = |mark: Mark| match mark {
            Mark::Waiting => 4,
            Mark::Error => 3,
            Mark::Working => 2,
            Mark::Unread => 1,
            Mark::Paused | Mark::None => 0,
        };
        if rank(mark) > rank(best) {
            best = mark;
        }
    }
    best
}

/// v1 `PalSectionMark`: 15px summary glyph beside a
/// folded header; nothing for `none`.
fn folded_mark_glyph(mark: Mark, t: Tokens) -> Option<El> {
    let glyph = match mark {
        Mark::None | Mark::Paused => return None,
        Mark::Waiting => icon(&HOURGLASS, 13.0).color(Color::srgb(if t.dark {
            0x00FF_D230
        } else {
            0x00E1_7100
        })),
        Mark::Error => icon(&ALERT, 13.0).color(t.red),
        Mark::Working => icon(&WORKING, 13.0).color(t.accent()),
        Mark::Unread => el().size(6.0, 6.0).radius(3.0).fill(t.accent()),
    };
    Some(
        el().key("pals-collapsed-mark")
            .role("img")
            .label(mark.words().to_owned())
            .size(15.0, 15.0)
            .center()
            .child(glyph),
    )
}

/// Which sidebar section a toggle folds (v1
/// `PalSection`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Pals,
    Groups,
}

/// v1 `SectionToggle` (9f61367): the section title +
/// 12px chevron (down open, right folded), the whole
/// header row its press target here — the action
/// buttons nested in the row keep their own press.
/// Enter/Space fold too (v1 keydown).
fn section_toggle(ui: &PalsUi, section: Section, t: Tokens) -> El {
    let (key, name, size, color, collapsed) = match section {
        Section::Pals => (
            "pals-section-toggle",
            "Pals",
            14.0,
            t.muted(0.58),
            ui.pals_collapsed,
        ),
        Section::Groups => (
            "groups-section-toggle",
            "Groups",
            12.0,
            t.muted(0.5),
            ui.groups_collapsed,
        ),
    };
    let toggle = move |s: &mut State| match section {
        Section::Pals => s.pals_ui.toggle_pals_section(),
        Section::Groups => s.pals_ui.toggle_groups_section(),
    };
    row()
        .key(key)
        .role("button")
        .label(format!(
            "{} {name}",
            if collapsed { "Expand" } else { "Collapse" }
        ))
        .focusable(true)
        .h(22.0)
        .items_center()
        .gap(4.0)
        .radius(6.0)
        .on_press(toggle)
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                if ev.key == Key::Enter || ev.key == Key::Text(" ".into()) {
                    toggle(s);
                    return true;
                }
                false
            },
        )
        .child(label(name, size, 400.0, color))
        .child(icon(if collapsed { &CHEV_R } else { &CHEV_D }, 12.0).color(t.muted(0.48)))
}

/// Seeded Riri detail (settings drawer scene + card
/// secondary-press in seeded scenes).
pub(crate) fn seeded_pal() -> crate::pals_rpc::Pal {
    use crate::pals_rpc::{PalAvatar, PalCapabilities, PalModel, PalProfile, ProviderInstance};
    crate::pals_rpc::Pal {
        id: "riri".to_owned(),
        profile: PalProfile {
            name: "Riri".to_owned(),
            description: "Your first Pal. Keeps track of what matters and says it plainly."
                .to_owned(),
            avatar: PalAvatar::Preset {
                id: "riri".to_owned(),
            },
            hue: Some(352),
            soul: "Warm, direct, a little dry. Short answers first, detail when it helps."
                .to_owned(),
            user_context: "Works on Koko. In Japan for now; home base is Jakarta.".to_owned(),
            system_prompt: String::new(),
            capabilities: PalCapabilities {
                memory: true,
                tasks: true,
                automations: true,
                own_skills: true,
                browser: true,
                model: PalModel {
                    provider: Some(ProviderInstance {
                        kind: "grok-build".to_owned(),
                        instance: "default".to_owned(),
                    }),
                    model: Some("grok-4".to_owned()),
                    effort: Some("high".to_owned()),
                },
            },
        },
        heartbeat: None,
        version: 3,
        status: PalStatus::Active,
        built_in: true,
        hidden: false,
        pinned: true,
        canonical_thread_id: None,
        thread_ids: Vec::new(),
        review_thread_id: None,
        home_dir: "~/.koko/pals/riri".to_owned(),
        attention: None,
        created_at: "2026-11-01T09:00:00Z".to_owned(),
        updated_at: "2026-12-20T09:00:00Z".to_owned(),
        last_activity_at: Some("2026-12-19T09:00:00Z".to_owned()),
    }
}

/// One daemon Pal as a sidebar card. Mark precedence
/// is v1 `palMark`'s head (waiting, error, paused);
/// working/unread read thread live state and land
/// with that feed (owed), never guessed here.
/// `(pal_id, revision)` for every uploaded avatar.
fn avatar_wants(pals: &[Pal]) -> Vec<(String, u32)> {
    pals.iter()
        .filter_map(|pal| match pal.avatar {
            Avatar::Image(revision) => Some((pal.id.clone(), revision)),
            _ => None,
        })
        .collect()
}

fn fold_pal(pal: &crate::pals_rpc::Pal) -> Pal {
    let model = &pal.profile.capabilities.model;
    let model_ready = model
        .provider
        .as_ref()
        .is_some_and(|provider| !provider.kind.is_empty())
        && model.model.as_ref().is_some_and(|m| !m.is_empty());
    let model_label = match (&model.model, &model.effort) {
        (Some(m), Some(effort)) if !m.is_empty() => format!("{m} \u{b7} {effort}"),
        (Some(m), _) => m.clone(),
        _ => "No model".to_owned(),
    };
    let mut folded = Pal {
        id: pal.id.clone(),
        name: pal.profile.name.clone(),
        avatar: match &pal.profile.avatar {
            PalAvatar::Emoji { emoji } => Avatar::Emoji(emoji.clone()),
            PalAvatar::Preset { id } => Avatar::Preset(id.clone()),
            PalAvatar::Image { revision } => Avatar::Image(*revision),
            PalAvatar::Unknown { .. } => Avatar::Initial,
        },
        hue: pal.profile.hue.and_then(|hue| i32::try_from(hue).ok()),
        pinned: pal.pinned,
        hidden: pal.hidden,
        mark: Mark::None,
        created_at: pal.created_at.clone(),
        last_activity_at: pal.activity_at().to_owned(),
        description: pal.profile.description.clone(),
        status: pal.status.clone(),
        built_in: pal.built_in,
        canonical_thread_id: pal.canonical_thread_id.clone(),
        thread_ids: pal.thread_ids.clone(),
        attention_blocked: pal
            .attention
            .as_ref()
            .is_some_and(|a| a.reason == PalAttentionReason::Blocked),
        attention_message: pal
            .attention
            .as_ref()
            .map_or_else(String::new, |a| a.message.clone()),
        has_attention: pal.attention.is_some(),
        model_ready,
        model_label,
        draft: String::new(),
        heartbeat: pal.heartbeat.clone(),
    };
    folded.mark = folded.effective_mark(LiveState::default());
    folded
}

/// One daemon group as a sidebar row.
fn fold_group(group: &PalGroup) -> Group {
    Group {
        id: group.id.clone(),
        name: group.name.clone(),
        members: group
            .members
            .iter()
            .map(|member| Member {
                pal_id: member.pal_id.clone(),
                active: member.status == PalGroupMemberStatus::Active,
                model: member.model.clone(),
            })
            .collect(),
        reply_mode: group.reply_mode.clone(),
        speaking_mode: group.speaking_mode.clone(),
        group_prompt: group.group_prompt.clone(),
        organizer_pal_id: group.organizer_pal_id.clone(),
        keep_talking: group.keep_talking,
        auto_continue_plan: group.auto_continue_plan,
        talking: group.round.is_some(),
        speaking: group
            .round
            .as_ref()
            .map_or_else(Vec::new, |round| round.speaking.clone()),
        speaking_threads: group
            .round
            .as_ref()
            .map_or_else(Vec::new, |round| round.speaking_threads.clone()),
        planning: group.planning.clone(),
        auto_round: group.round.as_ref().map_or(0, |round| round.auto_round),
        plan: group.plan.clone(),
        last_message: group.last_message.clone(),
    }
}

/// v1 `mergeMessages`: merge a page by `seq`, oldest
/// first; a re-read message replaces the held copy.
pub(crate) fn merge_messages(held: &mut Vec<PalGroupMessage>, page: Vec<PalGroupMessage>) {
    for message in page {
        if let Some(at) = held.iter().position(|m| m.seq == message.seq) {
            held[at] = message;
        } else {
            held.push(message);
        }
    }
    held.sort_by_key(|message| message.seq);
}

/// v1 `palHue`: the Pal's own hue, else one hashed from
/// its id so it stays put.
pub(crate) fn pal_hue(seed: &str, hue: Option<i32>) -> i32 {
    if let Some(h) = hue {
        return ((h % 360) + 360) % 360;
    }
    let mut h: i32 = 0;
    for unit in seed.encode_utf16() {
        h = (h * 31 + i32::from(unit)) % 360;
    }
    h
}

/// `oklch(0.62 0.12 hue)` as sRGB (v1 initial disc).
pub(crate) fn oklch_disc(hue_deg: i32) -> Color {
    oklch(0.62, 0.12, f64::from(hue_deg))
}

/// `oklch(l c hue)` as sRGB (v1 machine badge tints).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "channels are clamped to 0..=1 before scaling"
)]
pub(crate) fn oklch(l: f64, c: f64, hue_deg: f64) -> Color {
    let h = hue_deg.to_radians();
    let (a, b) = (c * h.cos(), c * h.sin());
    let l_ = l + 0.396_337_777_4 * a + 0.215_803_757_3 * b;
    let m_ = l - 0.105_561_345_8 * a - 0.063_854_172_8 * b;
    let s_ = l - 0.089_484_177_5 * a - 1.291_485_548_0 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let lin = [
        4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3,
        -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3,
        -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3,
    ];
    let mut packed = 0_u32;
    for v in lin {
        let srgb = if v <= 0.003_130_8 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        packed = (packed << 8) | (srgb.clamp(0.0, 1.0) * 255.0).round() as u32;
    }
    Color::srgb(packed)
}

/// v1 `palStateColor`.
pub fn ring_color(t: Tokens, mark: Mark) -> Color {
    match mark {
        Mark::Working | Mark::Unread => t.accent(),
        Mark::Waiting => Color::srgb(if t.dark { 0x00E6_B86A } else { 0x00C9_7B00 }),
        Mark::Error => t.red,
        Mark::Paused => t.dim(if t.dark { 0.34 } else { 0.30 }),
        Mark::None => t.dim(if t.dark { 0.14 } else { 0.12 }),
    }
}

/// The avatar core at `size`/`radius` (v1
/// `PalAvatarView` without the ring): bundled preset
/// portrait (built-in image avatars fall back to
/// Riri's, v1 `PalAvatar`), else emoji on a quiet
/// disc, else the hue initial.
pub(crate) fn avatar_core(pal: &Pal, size: f32, radius: f32, t: Tokens) -> El {
    if let Avatar::Image(revision) = pal.avatar
        && let Some(el) = crate::pals_portraits::uploaded_el(&pal.id, revision, size, radius, t)
    {
        return el;
    }
    let portrait = match &pal.avatar {
        Avatar::Preset(id) => Some(id.as_str()),
        Avatar::Image(_) if pal.built_in => Some("riri"),
        _ => None,
    };
    if let Some(id) = portrait
        && let Some(el) = crate::pals_portraits::portrait_el(id, size, radius, t)
    {
        return el;
    }
    match &pal.avatar {
        Avatar::Emoji(emoji) => el()
            .size(size, size)
            .radius(radius)
            .fill(t.wash(0.065))
            .border(1.0, t.wash(0.06))
            .center()
            .child(label(emoji, (size * 0.58).round().max(9.0), 400.0, t.text)),
        _ => {
            let initial = pal
                .name
                .trim()
                .chars()
                .next()
                .map_or_else(|| "P".to_owned(), |c| c.to_uppercase().to_string());
            el().size(size, size)
                .radius(radius)
                .fill(oklch_disc(pal_hue(&pal.id, pal.hue)))
                .center()
                .child(label(
                    &initial,
                    (size * 0.48).round().max(8.0),
                    600.0,
                    Color::WHITE,
                ))
        }
    }
}

/// Ring geometry (v1 `PalAvatarView`): pad/stroke by
/// size tier, idle thinner than active.
pub(crate) fn ring_geometry(size: f32, mark: Mark) -> (f32, f32) {
    let active = mark != Mark::None;
    if size >= 56.0 {
        (3.0, if active { 2.5 } else { 1.5 })
    } else if size >= 28.0 {
        (2.0, if active { 2.0 } else { 1.0 })
    } else {
        (1.5, 1.5)
    }
}

/// The avatar at `size`, optionally state-ringed (v1
/// `PalAvatar` circle, radius `size / 2`).
pub fn avatar(pal: &Pal, size: f32, ring: Option<Mark>, t: Tokens) -> El {
    avatar_sized(pal, size, size / 2.0, ring, t)
}

/// A Pal thread's avatar wherever a thread would wear
/// its harness logo (v1 `threadAvatar.tsx`
/// `PalAvatar ?? ProviderMark`, #1909): keyed
/// `thread-pal-avatar`, `None` for any other thread.
pub fn thread_avatar(ui: &PalsUi, thread_id: &str, size: f32, t: Tokens) -> Option<El> {
    ui.thread_pal(thread_id)
        .map(|pal| avatar(pal, size, None, t).key("thread-pal-avatar"))
}

/// The avatar at `size` with an explicit corner
/// `radius` (detail pane's rounded square), ringed
/// when `ring` is given (v1 `PalAvatarView` ring:
/// outer radius follows the corner).
pub(crate) fn avatar_sized(pal: &Pal, size: f32, radius: f32, ring: Option<Mark>, t: Tokens) -> El {
    let core = avatar_core(pal, size, radius, t);
    match ring {
        None => core,
        Some(mark) => {
            let (pad, stroke) = ring_geometry(size, mark);
            let outer = size + (pad + stroke) * 2.0;
            el().size(outer, outer)
                .radius(radius + pad + stroke)
                .border(stroke, ring_color(t, mark))
                .center()
                .child(core)
        }
    }
}

/// Avatar disc from a full Pal profile (settings
/// header/profile), same paint as the card's.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs are independent v1 PalAvatarView props; a bundle struct would add a type v1 does not have"
)]
pub(crate) fn avatar_for(
    name: &str,
    id: &str,
    kind: &PalAvatar,
    hue: Option<u32>,
    built_in: On,
    size: f32,
    ring: Option<Mark>,
    t: Tokens,
) -> El {
    let pal = Pal {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar: match kind {
            PalAvatar::Emoji { emoji } => Avatar::Emoji(emoji.clone()),
            PalAvatar::Preset { id } => Avatar::Preset(id.clone()),
            PalAvatar::Image { revision } => Avatar::Image(*revision),
            PalAvatar::Unknown { .. } => Avatar::Initial,
        },
        hue: hue.and_then(|hue| i32::try_from(hue).ok()),
        pinned: false,
        hidden: false,
        mark: Mark::None,
        status: PalStatus::Active,
        created_at: String::new(),
        last_activity_at: String::new(),
        description: String::new(),
        built_in: built_in == On::Yes,
        canonical_thread_id: None,
        thread_ids: Vec::new(),
        attention_blocked: false,
        attention_message: String::new(),
        has_attention: false,
        model_ready: true,
        model_label: String::new(),
        draft: String::new(),
        heartbeat: None,
    };
    avatar(&pal, size, ring, t)
}

fn icon_btn(key: &str, glyph: &'static Icon, name: &str, t: Tokens) -> El {
    el().key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.037))
        // v1 kit IconButton rest glyph is
        // iconSecondary, core 106/153 on the
        // 6b5042c refs = muted(1), not dim(0.72)
        // (core 73/189).
        .child(icon(glyph, 15.0).color(t.muted(1.0)))
}

/// Card slot in section coordinates (grid inset
/// INSET+4, 4 columns of 54.5 in the 256 sidebar,
/// rows 68 + 6 gap under the 6+28+2 header stack).
fn card_slot(index: usize) -> (f32, f32) {
    #[expect(clippy::cast_precision_loss, reason = "grid index is tiny")]
    let (col, row) = ((index % COLS) as f32, (index / COLS) as f32);
    (10.0 + col * 60.5, 36.0 + row * 74.0)
}

/// One grid card: 68 tall, radius 11, ringed 28 avatar
/// over an 11px name (v1 `PalCard`), with the quiet
/// corner overflow on hover/focus/menu-open and the
/// shared card menu from right-click or Shift+F10.
fn card(ui: &PalsUi, pal: &Pal, index: usize, shown: usize, t: Tokens) -> El {
    let selected = ui.selected_pal.as_deref() == Some(pal.id.as_str());
    let name = pal.display_name();
    let mut words = vec![name.to_owned()];
    if !pal.mark.words().is_empty() {
        words.push(pal.mark.words().to_owned());
    }
    if pal.pinned {
        words.push("pinned".to_owned());
    }
    if pal.hidden {
        words.push("hidden".to_owned());
    }
    let (slot_x, slot_y) = card_slot(index);
    let menu_open = ui
        .card_menu
        .as_ref()
        .is_some_and(|menu| menu.pal_id == pal.id);
    // Drag reorder (v1 `usePalDragState`): the lifted
    // card dims, the target slot takes the link wash,
    // the corner overflow hides while dragging.
    let drag = ui.card_drag.as_ref().filter(|drag| drag.active);
    let is_dragging = drag.is_some_and(|drag| drag.pal_id == pal.id);
    let is_target = drag.is_some_and(|drag| drag.to == index && drag.from != index);
    let show_overflow = drag.is_none()
        && (ui.hover_pal.as_deref() == Some(pal.id.as_str())
            || ui.focused_pal.as_deref() == Some(pal.id.as_str())
            || menu_open);
    let id = pal.id.clone();
    let hover_id = pal.id.clone();
    let focus_id = pal.id.clone();
    let menu_id = pal.id.clone();
    let key_id = pal.id.clone();
    let drag_id = pal.id.clone();
    let fill = if is_target {
        t.accent().alpha(if t.dark { 0.16 } else { 0.12 })
    } else if selected {
        t.wash(0.07)
    } else {
        t.wash(if t.dark { 0.025 } else { 0.02 })
    };
    let border = if is_target {
        t.accent().alpha(if t.dark { 0.72 } else { 0.65 })
    } else if selected {
        t.accent().alpha(if t.dark { 0.52 } else { 0.44 })
    } else {
        t.wash(0.06)
    };
    let mut card = col()
        .key(format!("pal-card-{}", pal.id))
        .role("button")
        .label(words.join(", "))
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .h(68.0)
        .items_center()
        .justify_center()
        .gap(5.0)
        .px(4.0)
        .pt(6.0)
        .pb(5.0)
        .radius(11.0)
        .border(1.0, border)
        .fill(fill)
        .hover(if drag.is_some() { fill } else { t.wash(0.037) })
        .press_fill(if drag.is_some() { fill } else { t.wash(0.06) })
        .opacity(if is_dragging {
            0.28
        } else if pal.hidden {
            0.55
        } else {
            1.0
        })
        .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
            if hovered {
                s.pals_ui.hover_pal = Some(hover_id.clone());
            } else if s.pals_ui.hover_pal.as_deref() == Some(hover_id.as_str()) {
                s.pals_ui.hover_pal = None;
            }
        })
        .on_focus_change(move |s: &mut State, focused: bool, _tx: &mut rune::Tx| {
            if focused {
                s.pals_ui.focused_pal = Some(focus_id.clone());
            } else if s.pals_ui.focused_pal.as_deref() == Some(focus_id.as_str()) {
                s.pals_ui.focused_pal = None;
            }
        })
        .on_press(move |s: &mut State| {
            // v1 `consumePalDrag`: the drop's release
            // press never opens the Pal.
            if s.pals_ui.consume_card_press(&id) {
                return;
            }
            s.pals_ui.card_menu = None;
            s.pals_ui.selected_pal = Some(id.clone());
            s.pals_ui.selected_group = None;
            s.pals_ui.intent = Some(Intent::OpenPal(id.clone()));
        })
        .on_drag(
            move |s: &mut State, drag: &mut rune::Drag, tx: &mut rune::Tx| {
                if tx.button() != rune::PointerButton::Primary {
                    return;
                }
                match drag.phase {
                    rune::Phase::Down => s.pals_ui.begin_card_drag(&drag_id, shown),
                    rune::Phase::Move => {
                        s.pals_ui.track_card_drag(
                            drag.dx,
                            drag.dy,
                            slot_x + drag.x,
                            slot_y + drag.y,
                        );
                    }
                    rune::Phase::Up => s.pals_ui.end_card_drag(if drag.cancelled() {
                        DragEnd::Cancel
                    } else {
                        DragEnd::Commit
                    }),
                }
            },
        )
        .on_secondary_press_local(
            move |s: &mut State, e: rune::PointerEvent, tx: &mut rune::Tx| {
                s.pals_ui
                    .open_card_menu(menu_id.clone(), slot_x + e.x, slot_y + e.y);
                tx.focus("pal-menu", true);
            },
        )
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
                // v1 `onMenuKey` + Enter/Space opens.
                if (ev.key == Key::Function(10) && ev.mods.shift) || ev.key == Key::ContextMenu {
                    s.pals_ui
                        .open_card_menu(key_id.clone(), slot_x, slot_y + 68.0);
                    tx.focus("pal-menu", true);
                    return true;
                }
                if ev.key == Key::Enter || ev.key == Key::Text(" ".into()) {
                    s.pals_ui.selected_pal = Some(key_id.clone());
                    s.pals_ui.selected_group = None;
                    s.pals_ui.intent = Some(Intent::OpenPal(key_id.clone()));
                    return true;
                }
                false
            },
        )
        .child(avatar(pal, 28.0, Some(pal.mark), t))
        .child(
            label(
                name,
                11.0,
                if selected { 600.0 } else { 500.0 },
                if selected { t.text } else { t.dim(0.72) },
            )
            .truncate()
            .min_w(0.0),
        );
    if show_overflow {
        let overflow_id = pal.id.clone();
        card = card.child(
            el().key(format!("pal-card-more-{}", pal.id))
                .role("button")
                .label(format!("{name} actions"))
                .size(18.0, 18.0)
                .radius(6.0)
                .center()
                .fill(if t.dark {
                    Color::BLACK.alpha(0.72)
                } else {
                    Color::WHITE.alpha(0.85)
                })
                .hover(if t.dark { t.wash(0.16) } else { t.wash(0.06) })
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.pals_ui
                        .open_card_menu(overflow_id.clone(), slot_x, slot_y + 68.0);
                    tx.focus("pal-menu", true);
                })
                .child(icon(&DOTS, 11.0).color(t.dim(0.72)))
                .absolute(33.5, 3.0),
        );
    }
    card
}

/// The card menu panel (v1 `PalMenu`, 200 wide) over
/// a full-window scrim: outside press or Escape
/// closes, arrows move the active row, Enter picks.
fn card_menu(ui: &PalsUi, t: Tokens) -> Option<El> {
    let menu = ui.card_menu.as_ref()?;
    let pal = ui.pals.iter().find(|pal| pal.id == menu.pal_id)?;
    let items = ui.menu_items(pal);
    let mut panel = col()
        .key("pal-menu")
        .role("menu")
        .label(format!("{} actions", pal.display_name()))
        .focusable(true)
        .w(200.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .on_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
            let Some(menu) = &s.pals_ui.card_menu else {
                return false;
            };
            let pal_id = menu.pal_id.clone();
            let Some(pal) = s.pals_ui.pals.iter().find(|pal| pal.id == pal_id).cloned() else {
                s.pals_ui.card_menu = None;
                return true;
            };
            let items = s.pals_ui.menu_items(&pal);
            let enabled: Vec<usize> = items
                .iter()
                .enumerate()
                .filter(|(_, item)| s.pals_ui.menu_enabled(&pal_id, **item))
                .map(|(at, _)| at)
                .collect();
            match ev.key {
                Key::Escape => {
                    s.pals_ui.card_menu = None;
                    true
                }
                Key::Down | Key::Up => {
                    let down = ev.key == Key::Down;
                    let current = menu
                        .active
                        .and_then(|active| enabled.iter().position(|at| *at == active));
                    let next = match (current, down) {
                        (None, true) => enabled.first().copied(),
                        (None, false) => enabled.last().copied(),
                        (Some(at), true) => enabled.get((at + 1) % enabled.len()).copied(),
                        (Some(at), false) => enabled
                            .get((at + enabled.len() - 1) % enabled.len())
                            .copied(),
                    };
                    if let Some(menu) = &mut s.pals_ui.card_menu {
                        menu.active = next;
                    }
                    true
                }
                Key::Enter => {
                    if let Some(item) = menu.active.and_then(|at| items.get(at).copied()) {
                        s.pals_ui.pick_menu_item(&pal_id, item);
                        if item == MenuItem::Delete {
                            tx.focus_when_shown("delete-pal-cancel", false);
                        }
                    }
                    true
                }
                _ => false,
            }
        });
    for (at, item) in items.iter().enumerate() {
        if *item == MenuItem::Delete {
            panel = panel.child(el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08)));
        }
        let (text, glyph): (String, &'static Icon) = match item {
            MenuItem::Open => ("Open".into(), &ARROW_R),
            MenuItem::MoveUp => ("Move up".into(), &ARROW_UP),
            MenuItem::MoveDown => ("Move down".into(), &ARROW_DOWN),
            MenuItem::Pin => (
                if pal.pinned { "Unpin" } else { "Pin" }.into(),
                if pal.pinned { &PIN_FILLED } else { &PIN },
            ),
            MenuItem::Hide => (
                if pal.hidden { "Show" } else { "Hide" }.into(),
                if pal.hidden { &EYE } else { &EYE_OFF },
            ),
            MenuItem::Duplicate => ("Duplicate".into(), &COPY),
            MenuItem::Settings => ("Settings".into(), &GEAR),
            MenuItem::Export => ("Export\u{2026}".into(), &EXPORT),
            MenuItem::Delete => ("Delete\u{2026}".into(), &TRASH),
        };
        let enabled = ui.menu_enabled(&pal.id, *item);
        let danger = *item == MenuItem::Delete;
        let ink = if !enabled {
            t.dim(0.45)
        } else if danger {
            t.red
        } else {
            t.text
        };
        let pal_id = pal.id.clone();
        let item = *item;
        let mut row_el = row()
            .key(item.key())
            .role("menuitem")
            .label(text.clone())
            .min_h(26.0)
            .items_center()
            .gap(8.0)
            .px(8.0)
            .py(1.0)
            .radius(8.0)
            .opacity(if enabled { 1.0 } else { 0.64 })
            .fill(if menu.active == Some(at) && enabled {
                t.wash(0.05)
            } else {
                Color::TRANSPARENT
            })
            .child(icon(glyph, 16.0).color(if danger && enabled { t.red } else { t.dim(0.8) }))
            .child(label(&text, 13.5, 400.0, ink).grow(1.0).truncate());
        if enabled {
            row_el =
                row_el
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                        s.pals_ui.pick_menu_item(&pal_id, item);
                        if item == MenuItem::Delete {
                            tx.focus_when_shown("delete-pal-cancel", false);
                        }
                    });
        }
        panel = panel.child(row_el);
    }
    // Section point -> window point via the recorded
    // section origin; clamp inside the sidebar column.
    // The scrim covers the window so any outside
    // press closes (v1 `onMouseDownOutside`).
    let (origin_x, origin_y) = ui.section_origin;
    let x = origin_x + menu.x.clamp(4.0, 256.0 - 200.0 - 4.0);
    let y = origin_y + menu.y.max(0.0);
    Some(
        el().key("pal-menu-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State| {
                s.pals_ui.card_menu = None;
            })
            .child(panel.absolute(x, y))
            .absolute(0.0, 0.0),
    )
}

fn group_avatars(ui: &PalsUi, group: &Group, t: Tokens) -> El {
    group_avatars_sized(ui, group, 18.0, t)
}

/// Up to three member avatars stacked (v1
/// `GroupAvatars`: discs at `size`, 1.5 separation
/// ring, 0.62 step; sidebar 18, header 42, hero 56).
pub fn group_avatars_sized(ui: &PalsUi, group: &Group, size: f32, t: Tokens) -> El {
    let members: Vec<&Pal> = group
        .members
        .iter()
        .filter_map(|member| ui.pals.iter().find(|p| p.id == member.pal_id))
        .take(3)
        .collect();
    let outer = size + 3.0;
    let step = (outer * 0.62).round();
    let width = if members.is_empty() {
        outer
    } else {
        #[expect(clippy::cast_precision_loss, reason = "at most 3 members")]
        let extra = step * (members.len() - 1) as f32;
        outer + extra
    };
    let mut stack = el().size(width, outer).shrink();
    for (i, pal) in members.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "at most 3 members")]
        let left = i as f32 * step;
        stack = stack.child(
            el().size(outer, outer)
                .radius(outer / 2.0)
                .fill(t.content)
                .border(1.5, t.content)
                .center()
                .child(avatar(pal, size, None, t))
                .absolute(left, 0.0),
        );
    }
    stack
}

fn group_row(ui: &PalsUi, group: &Group, index: usize, t: Tokens) -> El {
    let selected = ui.selected_group.as_deref() == Some(group.id.as_str());
    let menu_open = ui
        .group_menu
        .as_ref()
        .is_some_and(|menu| menu.group_id == group.id);
    let reveal = ui.hover_group.as_deref() == Some(group.id.as_str())
        || ui.focused_group.as_deref() == Some(group.id.as_str())
        || menu_open;
    // Section coordinates of this row (v1 `below()`:
    // menu under the row bounds). Groups area sits at
    // the section foot: total height less the area,
    // then its pt 4 + header 24 + 30-pitch rows.
    #[expect(clippy::cast_precision_loss, reason = "group count is tiny")]
    let row_y = section_height(ui) - (4.0 + 24.0 + 30.0 * ui.groups.len() as f32)
        + 4.0
        + 24.0
        + 30.0 * index as f32
        + 2.0;
    let id = group.id.clone();
    let hover_id = group.id.clone();
    let focus_id = group.id.clone();
    let menu_id = group.id.clone();
    let key_id = group.id.clone();
    let mut row_el = row()
        .key(format!("pal-group-row-{}", group.id))
        .role("button")
        .label(if group.talking {
            format!("{}, Pals are talking", group.name)
        } else {
            group.name.clone()
        })
        .focusable(true)
        .h(28.0)
        .items_center()
        .gap(ICON_GAP + 2.0)
        .pl(ROW_INDENT - 1.0)
        .pr(30.0)
        .radius(8.0)
        .fill(if selected {
            t.wash(0.07)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
            if hovered {
                s.pals_ui.hover_group = Some(hover_id.clone());
            } else if s.pals_ui.hover_group.as_deref() == Some(hover_id.as_str()) {
                s.pals_ui.hover_group = None;
            }
        })
        .on_focus_change(move |s: &mut State, focused: bool, _tx: &mut rune::Tx| {
            if focused {
                s.pals_ui.focused_group = Some(focus_id.clone());
            } else if s.pals_ui.focused_group.as_deref() == Some(focus_id.as_str()) {
                s.pals_ui.focused_group = None;
            }
        })
        .on_press(move |s: &mut State| {
            s.pals_ui.group_menu = None;
            s.pals_ui.selected_group = Some(id.clone());
            s.pals_ui.selected_pal = None;
            s.pals_ui.intent = Some(Intent::OpenGroup(id.clone()));
        })
        .on_secondary_press_local(
            move |s: &mut State, e: rune::PointerEvent, tx: &mut rune::Tx| {
                s.pals_ui
                    .open_group_menu(menu_id.clone(), INSET + e.x, row_y + e.y);
                tx.focus("pal-group-menu", true);
            },
        )
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
                // v1 GroupRow keys: Shift+F10 / Menu
                // opens below, Enter/Space opens.
                if (ev.key == Key::Function(10) && ev.mods.shift) || ev.key == Key::ContextMenu {
                    s.pals_ui
                        .open_group_menu(key_id.clone(), INSET, row_y + 28.0);
                    tx.focus("pal-group-menu", true);
                    return true;
                }
                if ev.key == Key::Enter || ev.key == Key::Text(" ".into()) {
                    s.pals_ui.selected_group = Some(key_id.clone());
                    s.pals_ui.selected_pal = None;
                    s.pals_ui.intent = Some(Intent::OpenGroup(key_id.clone()));
                    return true;
                }
                false
            },
        )
        .child(group_avatars(ui, group, t))
        .child(
            label(
                &group.name,
                14.0,
                400.0,
                if selected { t.text } else { t.dim(0.95) },
            )
            .grow(1.0)
            .truncate(),
        );
    if reveal {
        // v1 overflow replaces the talking dot.
        let overflow_id = group.id.clone();
        row_el = row_el.child(
            el().key(format!("pal-group-row-more-{}", group.id))
                .role("button")
                .label(format!("{} actions", group.name))
                .size(24.0, 24.0)
                .radius(6.0)
                .center()
                .hover(t.wash(0.06))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.pals_ui
                        .open_group_menu(overflow_id.clone(), INSET, row_y + 28.0);
                    tx.focus("pal-group-menu", true);
                })
                .child(icon(&DOTS, 15.0).color(t.dim(0.72)))
                .absolute(256.0 - INSET * 2.0 - 26.0, 2.0),
        );
    } else if group.talking {
        row_el = row_el.child(
            el().size(24.0, 28.0)
                .center()
                .child(el().size(6.0, 6.0).radius(3.0).fill(t.accent()))
                .absolute(256.0 - INSET * 2.0 - 26.0, 0.0),
        );
    }
    col().px(INSET).pt(2.0).child(row_el)
}

/// The group row menu panel (v1 `pal-group-menu`,
/// 190 wide) over a full-window scrim: outside press
/// or Escape closes, arrows move, Enter picks.
fn group_menu(ui: &PalsUi, t: Tokens) -> Option<El> {
    let menu = ui.group_menu.as_ref()?;
    let group = ui.groups.iter().find(|group| group.id == menu.group_id)?;
    let items = [
        GroupMenuItem::Open,
        GroupMenuItem::Settings,
        GroupMenuItem::Delete,
    ];
    let mut panel = col()
        .key("pal-group-menu")
        .role("menu")
        .label(format!("{} actions", group.name))
        .focusable(true)
        .w(190.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .on_key(|s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
            let Some(menu) = &s.pals_ui.group_menu else {
                return false;
            };
            let group_id = menu.group_id.clone();
            let items = [
                GroupMenuItem::Open,
                GroupMenuItem::Settings,
                GroupMenuItem::Delete,
            ];
            match ev.key {
                Key::Escape => {
                    s.pals_ui.group_menu = None;
                    true
                }
                Key::Down | Key::Up => {
                    let down = ev.key == Key::Down;
                    let next = match (menu.active, down) {
                        (None, true) => Some(0),
                        (None, false) => Some(items.len() - 1),
                        (Some(at), true) => Some((at + 1) % items.len()),
                        (Some(at), false) => Some((at + items.len() - 1) % items.len()),
                    };
                    if let Some(menu) = &mut s.pals_ui.group_menu {
                        menu.active = next;
                    }
                    true
                }
                Key::Enter => {
                    if let Some(item) = menu.active.and_then(|at| items.get(at).copied()) {
                        s.pals_ui.pick_group_menu_item(&group_id, item);
                        if item == GroupMenuItem::Settings {
                            // v1 Sheet `focus`: into the
                            // sheet once the intent mounts it.
                            tx.focus_when_shown("group-settings-name-input", false);
                        }
                        if item == GroupMenuItem::Delete {
                            tx.focus_when_shown("delete-group-cancel", false);
                        }
                    }
                    true
                }
                _ => false,
            }
        });
    for (at, item) in items.iter().enumerate() {
        if *item == GroupMenuItem::Delete {
            panel = panel.child(el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08)));
        }
        let (text, glyph): (&str, &'static Icon) = match item {
            GroupMenuItem::Open => ("Open", &ARROW_R),
            GroupMenuItem::Settings => ("Settings", &GEAR),
            GroupMenuItem::Delete => ("Delete\u{2026}", &TRASH),
        };
        let danger = *item == GroupMenuItem::Delete;
        let group_id = group.id.clone();
        let item = *item;
        panel = panel.child(
            row()
                .key(item.key())
                .role("menuitem")
                .label(text.to_owned())
                .min_h(26.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(1.0)
                .radius(8.0)
                .fill(if menu.active == Some(at) {
                    t.wash(0.05)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.pals_ui.pick_group_menu_item(&group_id, item);
                    if item == GroupMenuItem::Settings {
                        tx.focus_when_shown("group-settings-name-input", false);
                    }
                    if item == GroupMenuItem::Delete {
                        tx.focus_when_shown("delete-group-cancel", false);
                    }
                })
                .child(icon(glyph, 16.0).color(if danger { t.red } else { t.dim(0.8) }))
                .child(
                    label(text, 13.5, 400.0, if danger { t.red } else { t.text })
                        .grow(1.0)
                        .truncate(),
                ),
        );
    }
    let (origin_x, origin_y) = ui.section_origin;
    let x = origin_x + menu.x.clamp(4.0, 256.0 - 190.0 - 4.0);
    let y = origin_y + menu.y.max(0.0);
    Some(
        el().key("pal-group-menu-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State| {
                s.pals_ui.group_menu = None;
            })
            .child(panel.absolute(x, y))
            .absolute(0.0, 0.0),
    )
}

/// Delete-group confirm (v1 `DeleteGroupDialog`,
/// 448 wide): Cancel the safe press.
fn delete_group_dialog(form: &GroupDeleteForm, t: Tokens) -> El {
    let mut panel = col()
        .key("delete-group")
        .role("alertdialog")
        .label(format!("Delete \u{201c}{}\u{201d}?", form.name))
        .w(448.0)
        .child(crate::spoken::announcer(
            "delete-group-announcer",
            crate::spoken::delete_group_spoken(
                form.busy.then_some(form.name.as_str()),
            ),
        ))
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(label(
                    &format!("Delete \u{201c}{}\u{201d}?", form.name),
                    18.0,
                    600.0,
                    t.text,
                ))
                .child(
                    label(
                        "The group chat and each Pal\u{2019}s conversation for it are removed. The Pals stay. This can\u{2019}t be undone.",
                        14.0,
                        400.0,
                        t.dim(0.68),
                    )
                    .wrap(),
                ),
        )
        .child(
            row()
                .items_center()
                .justify_end()
                .gap(8.0)
                .px(16.0)
                .pt(8.0)
                .pb(16.0)
                .child(dialog_button(
                    "delete-group-cancel",
                    "Cancel",
                    DialogKind::Ghost,
                    On::No,
                    t,
                    |s: &mut State, _tx: &mut rune::Tx| {
                        if s.pals_ui
                            .deleting_group
                            .as_ref()
                            .is_some_and(|form| !form.busy)
                        {
                            s.pals_ui.deleting_group = None;
                        }
                    },
                ))
                .child(dialog_button(
                    "delete-group-confirm",
                    "Delete group",
                    DialogKind::Destructive,
                    form.busy.into(),
                    t,
                    |s: &mut State, _tx: &mut rune::Tx| s.pals_ui.submit_delete_group(),
                )),
        );
    if let Some(opener) = &form.return_to {
        panel = panel.focus_return(opener.clone());
    }
    dialog_scrim("delete-group-scrim", panel, t)
}

/// Section options menu (v1 `pals-options`, 200 wide):
/// New Pal / Set up Pals… / Import Pal… / Show hidden.
/// Waiting dot (v1 `PalMarkGlyph` waiting) for the
/// computer filter + remote rows.
fn waiting_dot(t: Tokens) -> El {
    el().size(7.0, 7.0)
        .radius(3.5)
        .fill(ring_color(t, Mark::Waiting))
}

/// The computer whose Pals the list shows, as a small
/// menu beside the section title (v1 `ComputerFilter`).
fn computer_filter(ui: &PalsUi, choices: &[ComputerChoice], t: Tokens) -> El {
    let choice = crate::pals_transfer::selected_choice(choices, ui.selected_computer.as_deref());
    let waiting_elsewhere = choices
        .iter()
        .any(|other| other.waiting && other.machine_id != choice.machine_id);
    let mut trigger = row()
        .key("pals-computer-filter-button")
        .role("button")
        .label(format!(
            "Pals on {}{}",
            choice.name,
            if waiting_elsewhere {
                ", a Pal on another computer waits for you"
            } else {
                ""
            }
        ))
        .h(22.0)
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(4.0)
        .radius(6.0)
        .max_w(140.0)
        .hover(t.wash(0.037))
        .on_press(|s: &mut State| {
            s.pals_ui.computer_menu_open = !s.pals_ui.computer_menu_open;
        })
        .child(label(&choice.name, 12.0, 400.0, t.dim(0.7)).truncate());
    if waiting_elsewhere {
        trigger = trigger.child(waiting_dot(t));
    }
    let mut out = col().child(trigger);
    if ui.computer_menu_open {
        let mut menu = col()
            .key("pals-computer-filter")
            .w(200.0)
            .padding(4.0)
            .radius(10.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.08))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
            .child(
                label("Show Pals on", 11.0, 600.0, t.dim(0.55))
                    .key("pals-computer-filter-label")
                    .px(8.0)
                    .py(4.0),
            );
        for option in choices {
            let machine_id = option.machine_id.clone();
            let checked = option.machine_id == choice.machine_id;
            let detail = if option.waiting {
                "Waiting for you".to_owned()
            } else {
                option.count.to_string()
            };
            menu = menu.child(
                row()
                    .key(format!(
                        "pals-computer-{}",
                        option.machine_id.as_deref().unwrap_or("local")
                    ))
                    .role("button")
                    .label(option.name.clone())
                    .h(28.0)
                    .items_center()
                    .gap(6.0)
                    .px(8.0)
                    .radius(6.0)
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        s.pals_ui.selected_computer = machine_id.clone();
                        s.pals_ui.computer_menu_open = false;
                        s.pals_ui.remote_menu = None;
                    })
                    .child(
                        label(if checked { "\u{2713}" } else { "" }, 12.0, 400.0, t.text).w(14.0),
                    )
                    .child(
                        label(&option.name, 13.0, 400.0, t.text)
                            .grow(1.0)
                            .truncate(),
                    )
                    .child(label(&detail, 12.0, 400.0, t.dim(0.55))),
            );
        }
        out = out.child(menu.absolute(0.0, 24.0));
    }
    out
}

/// Why a computer's list is empty, painted (v1
/// `PalsEmptyLine`).
fn pals_empty_line(pals: &[Pal], computer: &str, t: Tokens) -> Option<El> {
    let state = crate::pals_transfer::pals_empty_state(pals)?;
    let built_in = pals
        .iter()
        .find(|pal| pal.built_in)
        .map(|pal| pal.name.as_str());
    Some(
        row()
            .key("pals-empty")
            .h(28.0)
            .items_center()
            .pl(ROW_INDENT + INSET + 20.0)
            .child(
                label(
                    &crate::pals_transfer::empty_state_line(state, computer, built_in),
                    14.0,
                    400.0,
                    t.muted(0.48),
                )
                .truncate(),
            ),
    )
}

/// Another computer's Pals in local order: pinned by
/// creation, then by last activity, hidden excluded
/// (v1 `palSections` tiles + rows).
fn remote_ordered(pals: &[Pal]) -> Vec<&Pal> {
    let mut pinned: Vec<&Pal> = pals.iter().filter(|p| p.pinned && !p.hidden).collect();
    pinned.sort_by(|a, b| {
        a.created_at
            .cmp(&b.created_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut rest: Vec<&Pal> = pals.iter().filter(|p| !p.pinned && !p.hidden).collect();
    rest.sort_by(|a, b| {
        b.last_activity_at
            .cmp(&a.last_activity_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    pinned.extend(rest);
    pinned
}

/// One remote Pal row (v1 `RemotePalRow`): avatar,
/// name, waiting mark or last-activity age, overflow
/// menu (Open / Export… / Move to computer…).
fn remote_pal_row(ui: &PalsUi, machine_id: &str, pal: &Pal, t: Tokens) -> El {
    let name = pal.display_name().to_owned();
    let ago = crate::pals_transfer::activity_ago(&pal.last_activity_at, crate::daemon::now_unix());
    let open_machine = machine_id.to_owned();
    let open_id = pal.id.clone();
    let menu_machine = machine_id.to_owned();
    let menu_id = pal.id.clone();
    let menu_open = ui
        .remote_menu
        .as_ref()
        .is_some_and(|(machine, id)| machine == machine_id && id == &pal.id);
    let mut row_el = row()
        .key(format!("remote-pal-row-{}", pal.id))
        .role("button")
        .label(name.clone())
        .h(28.0)
        .items_center()
        .gap(ICON_GAP + 2.0)
        .pl(ROW_INDENT - 1.0)
        .pr(6.0)
        .radius(8.0)
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| {
            s.pals_ui.remote_menu = None;
            s.pals_ui.intent = Some(Intent::OpenRemotePal {
                machine_id: open_machine.clone(),
                pal_id: open_id.clone(),
            });
        })
        .child(avatar(pal, 18.0, None, t))
        .child(label(&name, 14.0, 400.0, t.dim(0.95)).grow(1.0).truncate());
    if pal.has_attention {
        row_el = row_el.child(waiting_dot(t));
    } else if !ago.is_empty() {
        row_el = row_el.child(label(&ago, 11.0, 400.0, t.dim(0.5)));
    }
    row_el = row_el.child(
        icon_btn(
            &format!("remote-pal-row-more-{}", pal.id),
            &DOTS,
            &format!("{name} actions"),
            t,
        )
        .on_press(move |s: &mut State| {
            let entry = (menu_machine.clone(), menu_id.clone());
            s.pals_ui.remote_menu = if s.pals_ui.remote_menu.as_ref() == Some(&entry) {
                None
            } else {
                Some(entry)
            };
        }),
    );
    let mut out = col().px(INSET).pt(2.0).child(row_el);
    if menu_open {
        let networked = ui.machine_facts.iter().filter(|fact| fact.member).count() > 1;
        let export_machine = machine_id.to_owned();
        let export_id = pal.id.clone();
        let move_machine = machine_id.to_owned();
        let move_id = pal.id.clone();
        let open_machine2 = machine_id.to_owned();
        let open_id2 = pal.id.clone();
        let item = |key: &str, text: &str, act: Box<dyn Fn(&mut State)>| {
            row()
                .key(key.to_owned())
                .role("button")
                .label(text.to_owned())
                .h(28.0)
                .items_center()
                .px(8.0)
                .radius(6.0)
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| act(s))
                .child(label(text, 13.0, 400.0, t.text))
        };
        let mut menu = col()
            .key("remote-pal-menu")
            .w(200.0)
            .padding(4.0)
            .radius(10.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.08))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
            .child(item(
                "remote-pal-open",
                "Open",
                Box::new(move |s: &mut State| {
                    s.pals_ui.remote_menu = None;
                    s.pals_ui.intent = Some(Intent::OpenRemotePal {
                        machine_id: open_machine2.clone(),
                        pal_id: open_id2.clone(),
                    });
                }),
            ))
            .child(item(
                "pal-menu-export",
                "Export\u{2026}",
                Box::new(move |s: &mut State| {
                    s.pals_ui.remote_menu = None;
                    s.pals_ui
                        .ask_export(&export_id, Some(export_machine.clone()));
                }),
            ));
        if networked && !pal.built_in {
            menu = menu.child(item(
                "pal-menu-move",
                "Move to computer\u{2026}",
                Box::new(move |s: &mut State| {
                    s.pals_ui.remote_menu = None;
                    s.pals_ui.ask_move(&move_id, Some(move_machine.clone()));
                }),
            ));
        }
        out = out.child(menu.absolute(256.0 - INSET - 200.0, 30.0));
    }
    out
}

/// Another computer's list + its empty line (v1
/// `RemotePalsList`).
fn remote_pals_list(ui: &PalsUi, remote: &ComputerPals, t: Tokens) -> El {
    let pals: &[Pal] = remote.pals.as_deref().unwrap_or(&[]);
    let rows = remote_ordered(pals);
    let mut out = col().key("remote-pals-list");
    for pal in &rows {
        out = out.child(remote_pal_row(ui, &remote.machine_id, pal, t));
    }
    if (rows.is_empty() || rows.iter().all(|pal| pal.built_in))
        && let Some(line) = pals_empty_line(pals, &remote.name, t)
    {
        out = out.child(line);
    }
    out
}

fn options_menu(ui: &PalsUi, t: Tokens) -> El {
    let hidden = ui.hidden_count();
    let item = |key: &str, text: String, disabled: bool, act: fn(&mut State)| {
        row()
            .key(key.to_owned())
            .role("button")
            .label(text.clone())
            .h(28.0)
            .items_center()
            .px(8.0)
            .radius(6.0)
            .hover(t.wash(0.037))
            .opacity(if disabled { 0.45 } else { 1.0 })
            .on_press(move |s: &mut State| {
                if !disabled {
                    act(s);
                }
            })
            .child(label(&text, 13.0, 400.0, t.text).truncate())
    };
    let show_label = if ui.show_hidden {
        "Hide hidden Pals".to_owned()
    } else if hidden > 0 {
        format!("Show hidden Pals ({hidden})")
    } else {
        "Show hidden Pals".to_owned()
    };
    let mut panel = col()
        .key("pals-options-menu")
        .w(200.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "pals-opt-new",
            crate::pals_transfer::new_pal_label(&ui.choice()),
            false,
            |s| {
                s.pals_ui.options_open = false;
                s.pals_ui.intent = Some(Intent::NewPal);
            },
        ))
        .child(item(
            "pals-opt-onboarding",
            "Set up Pals\u{2026}".into(),
            false,
            |s| {
                s.pals_ui.options_open = false;
                s.pals_ui.intent = Some(Intent::SetUpPals);
            },
        ))
        .child(item(
            "pals-opt-import",
            "Import Pal\u{2026}".into(),
            false,
            |s| {
                s.pals_ui.options_open = false;
                s.pals_ui.intent = Some(Intent::ImportPal);
            },
        ))
        .child(item(
            "pals-opt-hidden",
            show_label,
            !ui.show_hidden && hidden == 0,
            |s| {
                s.pals_ui.show_hidden = !s.pals_ui.show_hidden;
                s.pals_ui.options_open = false;
            },
        ));
    // v1: hidden Pals listed under a separator, each
    // with a Show detail that unhides it.
    let hidden_pals: Vec<&Pal> = ui.pals.iter().filter(|pal| pal.hidden).collect();
    if !hidden_pals.is_empty() {
        panel = panel
            .child(el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08)))
            .child(
                label("Hidden", 12.0, 500.0, t.dim(0.58))
                    .key("pals-opt-hidden-label")
                    .px(8.0)
                    .py(2.0),
            );
        for pal in hidden_pals {
            let pal_id = pal.id.clone();
            panel = panel.child(
                row()
                    .key(format!("pals-opt-hidden-{}", pal.id))
                    .role("button")
                    .label(pal.display_name().to_owned())
                    .h(28.0)
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .radius(6.0)
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        s.pals_ui.options_open = false;
                        s.pals_ui.queue(PalAction::SetFlags {
                            pal_id: pal_id.clone(),
                            hidden: Some(false),
                            pinned: None,
                        });
                    })
                    .child(
                        label(pal.display_name(), 13.0, 400.0, t.text)
                            .grow(1.0)
                            .truncate(),
                    )
                    .child(label("Show", 12.0, 500.0, t.dim(0.58))),
            );
        }
    }
    panel.absolute(256.0 - INSET - 200.0, 36.0)
}

/// Painted height of [`section`], for root-anchored
/// overlays below it (projects section menus must track
/// the Projects row wherever this section pushes it).
/// Mirrors the layout below; the options menu is absolute
/// and adds nothing.
pub fn section_height(ui: &PalsUi) -> f32 {
    if ui.supported != Some(true) {
        return 0.0;
    }
    let mut height = 6.0 + 28.0 + 2.0;
    // Another computer selected: its rows + empty line
    // replace the grid/groups (v1 section shape).
    if let Some(machine_id) = &ui.choice().machine_id {
        if !ui.pals_collapsed
            && let Some(remote) = ui
                .remotes
                .iter()
                .find(|remote| &remote.machine_id == machine_id)
        {
            let pals: &[Pal] = remote.pals.as_deref().unwrap_or(&[]);
            let rows = remote_ordered(pals);
            for _ in &rows {
                height += 30.0;
            }
            if (rows.is_empty() || rows.iter().all(|pal| pal.built_in))
                && crate::pals_transfer::pals_empty_state(pals).is_some()
            {
                height += 28.0;
            }
        }
        return height;
    }
    if !ui.pals_collapsed {
        let cards = ui.ordered();
        let shown = if ui.expanded {
            cards.len()
        } else {
            cards.len().min(CARD_LIMIT)
        };
        if shown > 0 {
            height += 2.0 + 4.0;
            for row in 0..shown.div_ceil(COLS) {
                height += 68.0 + if row > 0 { 6.0 } else { 0.0 };
            }
        }
        if cards.len() > shown || ui.expanded {
            height += 2.0 + 24.0;
        }
        if ui.pals.is_empty() {
            height += 28.0;
        } else if ui.groups_supported == Some(true)
            && crate::pals_transfer::show_computer_filter(&ui.choices())
            && crate::pals_transfer::pals_empty_state(&ui.pals).is_some()
        {
            // Built-in only, with the filter up (v1).
            height += 28.0;
        }
    }
    // Groups area stays up while Pals fold.
    if !ui.pals.is_empty() && ui.groups_supported == Some(true) {
        height += 4.0 + 24.0;
        if !ui.groups_collapsed {
            if ui.groups.is_empty() {
                height += 26.0;
            } else {
                for _ in &ui.groups {
                    height += 30.0;
                }
            }
        }
    }
    height
}

/// v1 `PalField`: label row (problem in red beside it),
/// control, optional hint under it.
fn pal_field(
    key: &str,
    name: &str,
    problem: Option<&str>,
    hint: Option<&str>,
    control: El,
    t: Tokens,
) -> El {
    pal_field_counter(key, name, problem, hint, None, control, t)
}

/// `pal_field` plus v1's character counter beside the
/// label (red while over).
fn pal_field_counter(
    key: &str,
    name: &str,
    problem: Option<&str>,
    hint: Option<&str>,
    counter: Option<(String, On)>,
    control: El,
    t: Tokens,
) -> El {
    let mut head = row()
        .h(18.0)
        .items_center()
        .gap(8.0)
        .child(label(name, 13.0, 500.0, t.text))
        .child(el().grow(1.0));
    if let Some((words, over)) = counter {
        head = head.child(
            label(
                &words,
                12.0,
                400.0,
                if over == On::Yes { t.red } else { t.dim(0.6) },
            )
            .key(format!("{key}-counter")),
        );
    }
    if let Some(problem) = problem {
        head = head.child(
            label(problem, 12.0, 400.0, t.red)
                .key(format!("{key}-problem"))
                .truncate(),
        );
    }
    let mut field = col()
        .key(key.to_owned())
        .gap(6.0)
        .child(head)
        .child(control);
    if let Some(hint) = hint {
        field = field.child(label(hint, 12.0, 400.0, t.dim(0.7)).wrap());
    }
    field
}

/// v1 `MemberPicker`: a checkbox row per listed Pal
/// (deleting/archived excluded), pick order kept, the
/// unpicked rows dim once six are picked.
fn member_picker(
    ui: &PalsUi,
    picked: &[String],
    prefix: &str,
    settings: On,
    disabled: On,
    t: Tokens,
) -> El {
    let listed: Vec<&Pal> = ui
        .pals
        .iter()
        .filter(|pal| !matches!(pal.status, PalStatus::Deleting | PalStatus::Archived))
        .collect();
    if listed.is_empty() {
        return label("Create a Pal first.", 13.0, 400.0, t.dim(0.7));
    }
    let mut rows = col().key(prefix.to_owned()).gap(2.0);
    for pal in listed {
        let checked = picked.iter().any(|id| id == &pal.id);
        // v1 MemberPicker `full`: disabled, or at the
        // cap while unchecked.
        let full = disabled == On::Yes || (!checked && picked.len() >= PAL_GROUP_MAX_MEMBERS);
        let id = pal.id.clone();
        let box_el = if checked {
            el().size(16.0, 16.0)
                .radius(5.0)
                .fill(t.accent())
                .center()
                .child(icon(&CHECK, 12.0).color(Color::WHITE))
        } else {
            el().size(16.0, 16.0).radius(5.0).border(1.5, t.dim(0.45))
        };
        let mut row_el = row()
            .key(format!("{prefix}-{}", pal.id))
            .role("checkbox")
            .label(pal.name.clone())
            .h(32.0)
            .items_center()
            .gap(10.0)
            .px(4.0)
            .radius(8.0)
            .hover(t.wash(0.037))
            .opacity(if full { 0.5 } else { 1.0 })
            .on_press(move |s: &mut State| {
                if full {
                    return;
                }
                if settings == On::Yes {
                    if let Some(form) = &mut s.pals_ui.group_settings {
                        form.toggle_member(&id);
                    }
                } else {
                    s.pals_ui.create_group.toggle(&id);
                }
            })
            .child(box_el)
            .child(avatar(pal, 20.0, None, t))
            .child(label(&pal.name, 13.0, 400.0, t.text).grow(1.0).truncate());
        if pal.status == PalStatus::Paused {
            row_el = row_el.child(label("Paused", 12.0, 400.0, t.dim(0.6)));
        }
        rows = rows.child(row_el);
    }
    rows
}

/// Checkbox square (v1 kit `Checkbox` paint, member
/// picker precedent).
fn checkbox(checked: On, t: Tokens) -> El {
    if checked == On::Yes {
        el().size(16.0, 16.0)
            .radius(5.0)
            .fill(t.accent())
            .center()
            .child(icon(&CHECK, 11.0).color(Color::WHITE))
    } else {
        el().size(16.0, 16.0).radius(5.0).border(1.5, t.dim(0.45))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DialogKind {
    Ghost,
    Destructive,
}

pub(crate) fn dialog_button(
    key: &str,
    text: &str,
    kind: DialogKind,
    busy: On,
    t: Tokens,
    act: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    let (fill, ink) = match kind {
        DialogKind::Destructive => (t.red, Color::WHITE),
        DialogKind::Ghost => (t.wash(if t.dark { 0.075 } else { 0.05 }), t.text),
    };
    // v1 kit `Button`: tabIndex 0 (busy: -1),
    // Enter/Space runs it.
    let act = std::rc::Rc::new(act);
    let key_act = act.clone();
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .focusable(busy == On::No)
        .h(32.0)
        .items_center()
        .px(14.0)
        .radius(9.0)
        .fill(fill)
        .hover(t.wash(0.10))
        .opacity(if busy == On::Yes { 0.6 } else { 1.0 })
        .on_press(move |s: &mut State, tx: &mut rune::Tx| act(s, tx))
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, tx: &mut rune::Tx| {
                if busy == On::No && (ev.key == Key::Enter || ev.key == Key::Text(" ".into())) {
                    key_act(s, tx);
                    return true;
                }
                false
            },
        )
        .child(label(text, 13.0, 500.0, ink))
}

pub(crate) fn dialog_scrim(key: &str, panel: El, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(
            panel
                .radius(22.0)
                .fill(t.popover)
                .border(1.0, t.border_light())
                .shadow(
                    16.0,
                    50.0,
                    Color::BLACK.alpha(if t.dark { 0.7 } else { 0.34 }),
                )
                .clip_rounded(22.0),
        )
        .absolute(0.0, 0.0)
}

/// Delete confirm (v1 `DeletePalDialog`, 448 wide):
/// keep-conversations choice, Cancel the safe press.
fn delete_dialog(form: &DeleteForm, t: Tokens) -> El {
    let name = if form.name.is_empty() {
        "this Pal"
    } else {
        &form.name
    };
    let mut panel = col()
        .key("delete-pal")
        .role("alertdialog")
        .label(format!("Delete \u{201c}{name}\u{201d}?"))
        .w(448.0)
        .child(crate::spoken::announcer(
            "delete-pal-announcer",
            crate::spoken::delete_pal_spoken(form.busy.then_some(name)),
        ))
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(label(
                    &format!("Delete \u{201c}{name}\u{201d}?"),
                    18.0,
                    600.0,
                    t.text,
                ))
                .child(
                    label(
                        if form.built_in {
                            "Its settings and memory are removed. A fresh built-in Pal returns the next time you use Pals."
                        } else {
                            "Its settings and memory are removed. This can\u{2019}t be undone."
                        },
                        14.0,
                        400.0,
                        t.dim(0.68),
                    )
                    .wrap(),
                ),
        )
        .child(
            row()
                .key("delete-pal-keep")
                .role("checkbox")
                .label("Keep conversations as chats")
                .items_center()
                .gap(10.0)
                .px(16.0)
                .pt(4.0)
                .pb(8.0)
                .on_press(|s: &mut State| {
                    if let Some(form) = &mut s.pals_ui.deleting
                        && !form.busy
                    {
                        form.keep_threads = !form.keep_threads;
                    }
                })
                .child(checkbox(form.keep_threads.into(), t))
                .child(
                    col()
                        .gap(2.0)
                        .child(label("Keep conversations as chats", 14.0, 400.0, t.text))
                        .child(label(
                            "They move to your chats instead of being deleted.",
                            13.0,
                            400.0,
                            t.dim(0.68),
                        )),
                ),
        )
        .child({
            let mut footer = row()
                .items_center()
                .justify_end()
                .gap(8.0)
                .px(16.0)
                .pt(8.0)
                .pb(16.0);
            if let Some(error) = &form.error {
                footer = footer.child(
                    label(error, 12.0, 400.0, t.red)
                        .key("delete-pal-error")
                        .grow(1.0)
                        .truncate(),
                );
            }
            footer
                .child(dialog_button(
                    "delete-pal-cancel",
                    "Cancel",
                    DialogKind::Ghost,
                    On::No,
                    t,
                    |s: &mut State, _tx: &mut rune::Tx| {
                        if s.pals_ui.deleting.as_ref().is_some_and(|form| !form.busy) {
                            s.pals_ui.deleting = None;
                        }
                    },
                ))
                .child(dialog_button(
                    "delete-pal-confirm",
                    "Delete Pal",
                    DialogKind::Destructive,
                    form.busy.into(),
                    t,
                    |s: &mut State, _tx: &mut rune::Tx| s.pals_ui.submit_delete(),
                ))
        });
    if let Some(opener) = &form.return_to {
        panel = panel.focus_return(opener.clone());
    }
    dialog_scrim("delete-pal-scrim", panel, t)
}

/// One radio row (v1 kit `RadioRow` paint, create
/// dialog precedent).
fn settings_radio(
    key: String,
    title: &str,
    desc: &str,
    checked: On,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let checked = checked == On::Yes;
    let dot = if checked {
        el().size(16.0, 16.0)
            .radius(8.0)
            .fill(t.accent())
            .center()
            .child(el().size(6.0, 6.0).radius(3.0).fill(Color::WHITE))
    } else {
        el().size(16.0, 16.0).radius(8.0).border(1.5, t.dim(0.45))
    };
    row()
        .key(key)
        .role("radio")
        .label(title.to_owned())
        .items_start()
        .gap(10.0)
        .padding(8.0)
        .radius(12.0)
        .fill(if checked {
            t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.04))
        .on_press(press)
        .child(col().pt(2.0).child(dot))
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .child(label(title, 14.0, 500.0, t.text))
                .child(label(desc, 13.0, 400.0, t.dim(0.68)).wrap()),
        )
}

/// One conversation toggle row (v1 `ToggleRow`).
fn settings_toggle(
    key: &str,
    title: &str,
    desc: String,
    on: On,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .items_center()
        .gap(12.0)
        .child(
            col()
                .gap(2.0)
                .grow(1.0)
                .shrink()
                .child(label(title, 13.0, 400.0, t.text))
                .child(label(&desc, 12.0, 400.0, t.dim(0.65)).wrap()),
        )
        .child(switch(key, on, t, press))
}

/// v1 `charCounter`: "1,204 / 8,000".
fn char_counter(text: &str, max: usize) -> String {
    let grouped = |n: usize| {
        let digits = n.to_string();
        let mut out = String::new();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(ch);
        }
        out
    };
    format!("{} / {}", grouped(text.chars().count()), grouped(max))
}

/// Group settings sheet (v1 `GroupSettingsSheet`,
/// inset 600): name, Pals, answering switches, who
/// answers, first answers, organizer + conversation
/// toggles, group instructions, delete, Save footer.
/// Nothing paints once the group is gone (v1 Sheet
/// `open` gate).
fn group_settings_sheet(ui: &PalsUi, form: &GroupSettingsForm, t: Tokens) -> Option<El> {
    let group = ui.groups.iter().find(|group| group.id == form.group_id)?;
    let (name_problem, members_problem) = form.problems();
    let prompt_over = form.prompt_over();
    let save_off = name_problem.is_some() || members_problem.is_some() || prompt_over;
    let title = {
        let trimmed = form.name.text.trim();
        if trimmed.is_empty() {
            group.name.clone()
        } else {
            trimmed.to_owned()
        }
    };
    let header = row()
        .items_center()
        .gap(12.0)
        .pl(20.0)
        .pr(16.0)
        .py(14.0)
        .child(group_avatars_sized(ui, group, 32.0, t))
        .child(
            col()
                .gap(1.0)
                .grow(1.0)
                .shrink()
                .child(label(&title, 15.5, 600.0, t.text).truncate())
                .child(label("Group settings", 11.5, 400.0, t.dim(0.68))),
        )
        .child(
            el().key("group-settings-close")
                .role("button")
                .label("Close")
                .size(32.0, 32.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.06))
                // v1 IconButton onClick={onClose}: closes
                // even while a save is in flight.
                .on_press(|s: &mut State| {
                    s.pals_ui.group_settings = None;
                })
                .child(icon(&CLOSE, 16.0).color(t.dim(0.72))),
        );

    let mut name_field = row()
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.04 }))
        .child(
            text_input(&form.name, font(13.0, 400.0))
                .single_line()
                .key("group-settings-name-input")
                .label("Name")
                .color(t.text)
                .on_edit(|s: &mut State| {
                    &mut s
                        .pals_ui
                        .group_settings
                        .get_or_insert_with(|| Box::new(GroupSettingsForm::scratch()))
                        .name
                })
                .grow(1.0)
                .shrink(),
        );
    if name_problem.is_some() {
        name_field = name_field.border(1.0, t.red);
    }

    let picked: Vec<String> = form
        .members
        .iter()
        .map(|member| member.pal_id.clone())
        .collect();
    let mut body = col()
        .key("group-settings")
        .gap(20.0)
        .px(20.0)
        .pt(16.0)
        .pb(24.0)
        .child(pal_field(
            "group-settings-name",
            "Name",
            name_problem.as_deref(),
            None,
            name_field,
            t,
        ))
        .child(pal_field(
            "group-settings-members",
            "Pals",
            members_problem.as_deref(),
            Some("Changing the Pals stops a discussion in progress."),
            member_picker(
                ui,
                &picked,
                "group-settings-pal",
                On::Yes,
                form.busy.into(),
                t,
            ),
            t,
        ));
    if !form.members.is_empty() {
        let mut rows = col().gap(0.0);
        for member in &form.members {
            let pal = ui.pals.iter().find(|pal| pal.id == member.pal_id);
            let name = pal.map_or_else(|| "A Pal who left".to_owned(), |pal| pal.name.clone());
            let id = member.pal_id.clone();
            let active = member.active;
            let mut row_el = row()
                .key(format!("group-settings-answering-{}", member.pal_id))
                .items_center()
                .gap(10.0)
                .h(34.0);
            if let Some(pal) = pal {
                row_el = row_el.child(avatar(pal, 22.0, None, t));
            }
            rows = rows.child(
                row_el
                    .child(label(&name, 13.0, 400.0, t.text).grow(1.0).truncate())
                    .child(switch(
                        &format!("group-settings-active-{}", member.pal_id),
                        active.into(),
                        t,
                        move |s: &mut State| {
                            if let Some(form) = &mut s.pals_ui.group_settings {
                                form.set_active(&id, (!active).into());
                            }
                        },
                    )),
            );
        }
        body = body.child(pal_field(
            "group-settings-active",
            "Answering",
            None,
            Some("An inactive Pal stays in the group but does not answer."),
            rows,
            t,
        ));
    }
    let reply = |mode: PalGroupReplyMode, title: &str, desc: &str| {
        let checked = form.reply_mode == mode;
        settings_radio(
            format!("group-settings-reply-{}", mode.as_str()),
            title,
            desc,
            checked.into(),
            t,
            move |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.group_settings {
                    form.saved = false;
                    form.reply_mode = mode.clone();
                }
            },
        )
    };
    body = body.child(pal_field(
        "group-settings-reply-mode",
        "Who answers",
        None,
        None,
        col()
            .gap(2.0)
            .child(reply(
                PalGroupReplyMode::All,
                "Every Pal answers",
                "A message that mentions nobody goes to every active Pal.",
            ))
            .child(reply(
                PalGroupReplyMode::Mentioned,
                "Only mentioned Pals answer",
                "Pals answer when you @mention them.",
            )),
        t,
    ));
    let speaking = |mode: PalGroupSpeakingMode, title: &str, desc: &str| {
        let checked = form.speaking_mode == mode;
        settings_radio(
            format!("group-settings-speaking-{}", mode.as_str()),
            title,
            desc,
            checked.into(),
            t,
            move |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.group_settings {
                    form.saved = false;
                    form.speaking_mode = mode.clone();
                }
            },
        )
    };
    body = body.child(pal_field(
        "group-settings-speaking-mode",
        "First answers",
        None,
        None,
        col()
            .gap(2.0)
            .child(speaking(
                PalGroupSpeakingMode::Auto,
                "All at once, then in turns",
                "A message to everyone gets the first answers together.",
            ))
            .child(speaking(
                PalGroupSpeakingMode::Sequential,
                "One at a time",
                "Pals always answer one after another.",
            )),
        t,
    ));
    // Organizer options are the members still listed
    // as Pals (v1 filters to known Pals); a non-member
    // organizer reads "No organizer".
    let listed: Vec<String> = form
        .members
        .iter()
        .filter(|member| ui.pals.iter().any(|pal| pal.id == member.pal_id))
        .map(|member| member.pal_id.clone())
        .collect();
    let organizer_label = form
        .organizer
        .as_ref()
        .filter(|id| listed.contains(id))
        .and_then(|id| ui.pals.iter().find(|pal| &pal.id == id))
        .map_or_else(|| "No organizer".to_owned(), |pal| pal.name.clone());
    body = body
        .child(pal_field(
            "group-settings-organizer",
            "Organizer",
            None,
            Some(
                "The organizer splits work that needs several Pals into steps, and you start the plan. Without one, use Split the work in the composer.",
            ),
            select(
                "group-settings-organizer-select",
                &organizer_label,
                t,
                move |s: &mut State| {
                    if let Some(form) = &mut s.pals_ui.group_settings {
                        form.cycle_organizer(&listed);
                    }
                },
            ),
            t,
        ))
        .child(pal_field(
            "group-settings-conversation",
            "Conversation",
            None,
            None,
            col()
                .gap(14.0)
                .child(settings_toggle(
                    "group-settings-keep-talking",
                    "Keep talking",
                    format!(
                        "After a round, the Pals go on by themselves for up to {PAL_GROUP_KEEP_TALKING_MAX_ROUNDS} more rounds."
                    ),
                    form.keep_talking.into(),
                    t,
                    |s: &mut State| {
                        if let Some(form) = &mut s.pals_ui.group_settings {
                            form.saved = false;
                            form.keep_talking = !form.keep_talking;
                        }
                    },
                ))
                .child(settings_toggle(
                    "group-settings-auto-continue",
                    "Run plan steps in a row",
                    "The next step starts by itself when one is done.".to_owned(),
                    form.auto_continue_plan.into(),
                    t,
                    |s: &mut State| {
                        if let Some(form) = &mut s.pals_ui.group_settings {
                            form.saved = false;
                            form.auto_continue_plan = !form.auto_continue_plan;
                        }
                    },
                )),
            t,
        ));
    let prompt_area = auto_grow(
        text_input(&form.prompt, font(13.5, 400.0).lh(19.0))
            .key("group-settings-prompt-input")
            .label("Group instructions")
            .color(t.text)
            .placeholder(
                "Answer in English. Keep replies under five lines.",
                t.dim(0.36),
            )
            .on_edit(|s: &mut State| {
                &mut s
                    .pals_ui
                    .group_settings
                    .get_or_insert_with(|| Box::new(GroupSettingsForm::scratch()))
                    .prompt
            }),
        3,
        12,
    )
    .padding(9.0)
    .radius(9.0)
    .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
    .border(1.0, if prompt_over { t.red } else { t.wash(0.10) });
    let counter = (!form.prompt.text.is_empty()).then(|| {
        (
            char_counter(&form.prompt.text, PAL_GROUP_PROMPT_MAX_CHARS),
            prompt_over.into(),
        )
    });
    body = body
        .child(pal_field_counter(
            "group-settings-prompt",
            "Group instructions",
            None,
            Some(
                "Rules every Pal follows in this group, before anything else. They apply to each Pal's next conversation for the group.",
            ),
            counter,
            prompt_area,
            t,
        ))
        .child(
            row().pt(8.0).child(
                row()
                    .key("group-settings-delete")
                    .role("button")
                    .label("Delete group\u{2026}")
                    .focusable(true)
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .h(30.0)
                    .radius(8.0)
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State, tx: &mut rune::Tx| {
                        if let Some(form) = &s.pals_ui.group_settings {
                            let group_id = form.group_id.clone();
                            s.pals_ui.ask_delete_group_from(
                                &group_id,
                                Some("group-settings-delete".to_owned()),
                            );
                            tx.focus_when_shown("delete-group-cancel", false);
                        }
                    })
                    .child(icon(&TRASH, 14.0).color(t.red))
                    .child(label("Delete group\u{2026}", 13.0, 500.0, t.red)),
            ),
        );

    // Typing after a save clears the Saved line in
    // effect: it shows only while name + prompt still
    // match the saved group (presses clear it outright).
    let saved_shown =
        form.saved && form.name.text.trim() == group.name && form.prompt.text == group.group_prompt;
    let mut footer = row().items_center().gap(8.0).px(20.0).pt(12.0).pb(16.0);
    if let Some(error) = &form.error {
        footer = footer.child(
            label(error, 12.0, 400.0, t.red)
                .key("group-settings-error")
                .grow(1.0)
                .truncate(),
        );
    } else if saved_shown {
        footer = footer.child(
            label("Saved", 12.0, 400.0, t.dim(0.7))
                .key("group-settings-saved")
                .grow(1.0),
        );
    } else {
        footer = footer.child(el().grow(1.0));
    }
    let mut save = row()
        .key("group-settings-save")
        .role("button")
        .label("Save")
        .h(32.0)
        .items_center()
        .px(14.0)
        .radius(9.0)
        .fill(if save_off { t.wash(0.035) } else { t.text })
        .opacity(if form.busy { 0.6 } else { 1.0 })
        .child(label(
            "Save",
            13.0,
            600.0,
            if save_off { t.dim(0.45) } else { t.composer },
        ));
    if !save_off {
        save = save
            .hover(t.wash(0.10))
            .on_press(|s: &mut State| s.pals_ui.submit_group_settings());
    }
    footer = footer.child(save);

    // v1 kit Sheet `focus` + `useReturnFocus`: focus
    // moves into the sheet on open (its name field;
    // a focusable panel subtree is retained after
    // unmount and its scrim eats presses) and hands
    // back to the opener on close, any path.
    let mut panel = col()
        .key("group-settings-sheet")
        .role("dialog")
        .label("Group settings")
        .w(600.0)
        .h_full()
        .fill(t.popover)
        .border(1.0, t.wash(0.1))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .child(header)
        .child(el().h(1.0).fill(t.wash(0.08)))
        .child(
            body.scroll(ScrollSpec::default())
                .grow(1.0)
                .shrink()
                .min_h(0.0),
        )
        .child(el().h(1.0).fill(t.wash(0.08)))
        .child(footer);
    if let Some(opener) = &form.return_to {
        panel = panel.focus_return(opener.clone());
    }
    Some(
        row()
            .key("group-settings-scrim")
            .w_full()
            .h_full()
            .justify_end()
            .fill(Color::BLACK.alpha(0.6))
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

/// New group dialog (v1 `CreateGroupDialog`, 520 wide):
/// name, member picker, who-answers radios, footer
/// error + Cancel / Create group.
pub fn overlay(ui: &PalsUi, t: Tokens) -> Option<El> {
    if let Some(form) = &ui.deleting {
        return Some(delete_dialog(form, t));
    }
    if let Some(form) = &ui.deleting_group {
        let dialog = delete_group_dialog(form, t);
        // v1 layering: the settings sheet stays
        // mounted under the confirm (ask_delete_group),
        // so its focus/return-focus survives the ask.
        if let Some(sheet_form) = &ui.group_settings
            && let Some(sheet) = group_settings_sheet(ui, sheet_form, t)
        {
            return Some(
                el().key("pals-overlay-stack")
                    .w_full()
                    .h_full()
                    .absolute(0.0, 0.0)
                    .child(sheet)
                    .child(dialog),
            );
        }
        return Some(dialog);
    }
    if let Some(form) = &ui.group_settings {
        return group_settings_sheet(ui, form, t);
    }
    if let Some(menu) = card_menu(ui, t) {
        return Some(menu);
    }
    if let Some(menu) = group_menu(ui, t) {
        return Some(menu);
    }
    if !ui.creating_group {
        return None;
    }
    let form = &ui.create_group;
    let (name_problem, members_problem) = form.problems();
    let attempted = form.attempted;
    let mut name_field = row()
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.04 }))
        .child(
            text_input(&form.name, font(13.0, 400.0))
                .single_line()
                .key("create-group-name-input")
                .label("Name")
                .color(t.text)
                .placeholder("Launch team", t.dim(0.4))
                .on_edit(|s: &mut State| &mut s.pals_ui.create_group.name)
                .on_submit(|s: &mut State, _| s.pals_ui.submit_create_group())
                .grow(1.0)
                .shrink(),
        );
    if attempted && name_problem.is_some() {
        name_field = name_field.border(1.0, t.red);
    }
    let radio = |mode: PalGroupReplyMode, title: &str, desc: &str| {
        let checked = form.reply_mode == mode;
        let key = format!("create-group-reply-{}", mode.as_str());
        let dot = if checked {
            el().size(16.0, 16.0)
                .radius(8.0)
                .fill(t.accent())
                .center()
                .child(el().size(6.0, 6.0).radius(3.0).fill(Color::WHITE))
        } else {
            el().size(16.0, 16.0).radius(8.0).border(1.5, t.dim(0.45))
        };
        row()
            .key(key)
            .role("radio")
            .label(title.to_owned())
            .items_start()
            .gap(10.0)
            .padding(8.0)
            .radius(12.0)
            .fill(if checked {
                t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.04))
            .opacity(if form.busy { 0.5 } else { 1.0 })
            .on_press(move |s: &mut State| {
                // v1 RadioRow `disabled={busy}`.
                if !s.pals_ui.create_group.busy {
                    s.pals_ui.create_group.reply_mode = mode.clone();
                }
            })
            .child(col().pt(2.0).child(dot))
            .child(
                col()
                    .gap(2.0)
                    .grow(1.0)
                    .child(label(title, 14.0, 500.0, t.text))
                    .child(label(desc, 13.0, 400.0, t.dim(0.68)).wrap()),
            )
    };
    let button = |key: &str, text: &str, primary: bool, act: fn(&mut State)| {
        row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(32.0)
            .items_center()
            .px(14.0)
            .radius(9.0)
            .fill(if primary {
                t.text
            } else {
                t.wash(if t.dark { 0.075 } else { 0.05 })
            })
            .hover(t.wash(0.10))
            .press_fill(t.wash(0.14))
            .opacity(if form.busy && primary { 0.6 } else { 1.0 })
            .on_press(act)
            .child(label(
                text,
                13.0,
                if primary { 600.0 } else { 400.0 },
                if primary { t.composer } else { t.text },
            ))
    };
    let mut footer = row().items_center().gap(8.0).px(16.0).pt(12.0).pb(16.0);
    if let Some(error) = &form.error {
        footer = footer.child(
            label(error, 12.0, 400.0, t.red)
                .key("create-group-error")
                .grow(1.0)
                .truncate(),
        );
    } else {
        footer = footer.child(el().grow(1.0));
    }
    footer = footer
        .child(button("create-group-cancel", "Cancel", false, |s| {
            if !s.pals_ui.create_group.busy {
                s.pals_ui.creating_group = false;
            }
        }))
        .child(button("create-group-create", "Create group", true, |s| {
            s.pals_ui.submit_create_group();
        }));
    let spoken_problems: Vec<&str> = if attempted {
        [name_problem.as_deref(), members_problem.as_deref()]
            .into_iter()
            .flatten()
            .collect()
    } else {
        Vec::new()
    };
    let mut panel = col()
        .key("create-group")
        .role("dialog")
        .label("New group")
        .w(520.0)
        .child(crate::spoken::announcer(
            // v1 `key={attempt}`: remount per problem
            // press so the same line speaks again.
            &format!("create-group-announcer-{}", form.attempt),
            crate::spoken::create_group_spoken(crate::spoken::CreateGroupSpoken {
                creating: form.busy.then(|| {
                    form.creating
                        .as_deref()
                        .unwrap_or_else(|| form.name.text.trim())
                }),
                error: form.error.as_deref().unwrap_or(""),
                problems: &spoken_problems,
            }),
        ))
        .radius(24.0)
        .fill(t.popover)
        .border(1.0, t.border_light())
        .shadow(
            16.0,
            50.0,
            Color::BLACK.alpha(if t.dark { 0.7 } else { 0.34 }),
        )
        .clip_rounded(24.0)
        .child(
            row()
                .items_start()
                .pl(16.0)
                .pr(8.0)
                .pt(16.0)
                .pb(8.0)
                .child(
                    col()
                        .gap(6.0)
                        .grow(1.0)
                        .child(label("New group", 18.0, 600.0, t.text))
                        .child(
                            label(
                                "Talk with several Pals at once. They take turns answering.",
                                14.0,
                                400.0,
                                t.dim(0.68),
                            )
                            .wrap(),
                        ),
                )
                .child(
                    el().key("dialog-close")
                        .role("button")
                        .label("Close")
                        .size(32.0, 32.0)
                        .radius(10.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            if !s.pals_ui.create_group.busy {
                                s.pals_ui.creating_group = false;
                            }
                        })
                        .child(icon(&CLOSE, 16.0).color(t.dim(0.72))),
                ),
        )
        .child(
            col()
                .gap(16.0)
                .px(16.0)
                .pt(8.0)
                .pb(12.0)
                .child(pal_field(
                    "create-group-name",
                    "Name",
                    attempted.then_some(name_problem.as_deref()).flatten(),
                    None,
                    name_field,
                    t,
                ))
                .child(pal_field(
                    "create-group-members",
                    "Pals",
                    attempted.then_some(members_problem.as_deref()).flatten(),
                    Some("Up to 6. They answer in the order you pick them."),
                    member_picker(
                        ui,
                        &ui.create_group.picked,
                        "create-group-pal",
                        On::No,
                        form.busy.into(),
                        t,
                    ),
                    t,
                ))
                .child(pal_field(
                    "create-group-reply-mode",
                    "Who answers",
                    None,
                    None,
                    col()
                        .gap(2.0)
                        .child(radio(
                            PalGroupReplyMode::All,
                            "Every Pal answers",
                            "A message that mentions nobody goes to every active Pal.",
                        ))
                        .child(radio(
                            PalGroupReplyMode::Mentioned,
                            "Only mentioned Pals answer",
                            "Pals answer when you @mention them.",
                        )),
                    t,
                )),
        )
        .child(footer);
    // v1 Dialog `useReturnFocus`: closing (Cancel,
    // close, Escape, created) hands focus back to
    // the opener the press recorded.
    if let Some(opener) = &ui.create_group_return {
        panel = panel.focus_return(opener.clone());
    }
    Some(
        col()
            .key("create-group-scrim")
            .w_full()
            .h_full()
            .center()
            .fill(Color::BLACK.alpha(0.6))
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

/// The whole section, or nothing while unsupported.
/// Callers mount it between the sidebar actions and the
/// Projects section label (v1 `Sidebar.tsx`).
pub fn section(ui: &PalsUi, t: Tokens) -> El {
    if ui.supported != Some(true) {
        return el().h(0.0);
    }
    let cards = ui.ordered();
    let shown = if ui.expanded {
        cards.len()
    } else {
        cards.len().min(CARD_LIMIT)
    };
    let more = cards.len() - shown;
    let choices = ui.choices();
    let choice =
        crate::pals_transfer::selected_choice(&choices, ui.selected_computer.as_deref()).clone();
    let remote = choice.machine_id.as_ref().and_then(|machine_id| {
        ui.remotes
            .iter()
            .find(|remote| &remote.machine_id == machine_id)
    });
    let new_label = crate::pals_transfer::new_pal_label(&choice);

    // Folded, the header carries one summary glyph
    // for the Pals inside (v1 `PalSectionMark`);
    // another computer's rows only ever say waiting,
    // so its summary says the same.
    let folded = if ui.pals_collapsed {
        let mark = match remote {
            Some(remote) => folded_mark(remote.pals.as_deref().unwrap_or(&[]).iter().map(|pal| {
                if pal.mark == Mark::Error {
                    Mark::Waiting
                } else {
                    pal.mark
                }
            })),
            None => folded_mark(cards.iter().map(|pal| ui.mark_of(pal))),
        };
        folded_mark_glyph(mark, t)
    } else {
        None
    };
    let mut header = row()
        .key("pals-header")
        .h(28.0)
        .items_center()
        .gap(ICON_GAP)
        .pl(ROW_INDENT + INSET)
        .pr(6.0 + INSET)
        // Full-header toggle target (#1880): the whole
        // row folds; nested action buttons keep theirs.
        .on_press(|s: &mut State| s.pals_ui.toggle_pals_section())
        .child(section_toggle(ui, Section::Pals, t));
    if let Some(mark) = folded {
        header = header.child(mark);
    }
    if crate::pals_transfer::show_computer_filter(&choices) {
        header = header.child(computer_filter(ui, &choices, t));
    }
    let header = header
        .child(el().grow(1.0))
        .child(
            icon_btn("pals-new", &PLUS, &new_label, t).on_press(|s: &mut State| {
                s.pals_ui.intent = Some(Intent::NewPal);
            }),
        )
        .child(
            icon_btn("pals-options-button", &DOTS, "Pals options", t).on_press(|s: &mut State| {
                s.pals_ui.options_open = !s.pals_ui.options_open;
            }),
        );

    let mut out = col()
        .key("pals-section")
        .pt(6.0)
        .pb(2.0)
        .on_layout(|s: &mut State, rect: [f32; 4]| {
            let origin = (rect[0], rect[1]);
            if (s.pals_ui.section_origin.0 - origin.0).abs() > 0.5
                || (s.pals_ui.section_origin.1 - origin.1).abs() > 0.5
            {
                s.pals_ui.section_origin = origin;
            }
        })
        .child(header);

    if !ui.pals_collapsed
        && let Some(remote) = remote
    {
        out = out.child(remote_pals_list(ui, remote, t));
    }

    if !ui.pals_collapsed && remote.is_none() && shown > 0 {
        let mut grid = col()
            .key("pals-grid")
            .gap(6.0)
            .px(INSET + 4.0)
            .pt(2.0)
            .pb(4.0);
        for (row_at, chunk) in cards[..shown].chunks(COLS).enumerate() {
            let mut grid_row = row().gap(6.0).w_full();
            for (col_at, pal) in chunk.iter().enumerate() {
                grid_row = grid_row.child(card(ui, pal, row_at * COLS + col_at, shown, t));
            }
            for _ in chunk.len()..COLS {
                grid_row = grid_row.child(el().grow(1.0).min_w(0.0));
            }
            grid = grid.child(grid_row);
        }
        out = out.child(grid);
        // Lifted ghost (v1 `PalDragGhostCard`): the
        // card at its slot plus pointer travel, link
        // border, popover fill, deep shadow. It rides
        // the section so it paints over the grid; the
        // drag itself stays captured by the card.
        if let Some(drag) = ui.card_drag.as_ref().filter(|drag| drag.active)
            && let Some(pal) = cards.iter().find(|pal| pal.id == drag.pal_id)
        {
            let (slot_x, slot_y) = card_slot(drag.from);
            out = out.child(
                col()
                    .key("pal-drag-ghost")
                    .w(54.5)
                    .h(68.0)
                    .items_center()
                    .justify_center()
                    .gap(5.0)
                    .px(4.0)
                    .pt(6.0)
                    .pb(5.0)
                    .radius(11.0)
                    .border(1.0, t.accent().alpha(if t.dark { 0.65 } else { 0.55 }))
                    .fill(t.popover)
                    .shadow(
                        10.0,
                        24.0,
                        Color::BLACK.alpha(if t.dark { 0.52 } else { 0.18 }),
                    )
                    .child(avatar(pal, 28.0, Some(pal.mark), t))
                    .child(
                        label(pal.display_name(), 11.0, 600.0, t.text)
                            .truncate()
                            .min_w(0.0),
                    )
                    .absolute(slot_x + drag.dx, slot_y + drag.dy),
            );
        }
    }

    if !ui.pals_collapsed && remote.is_none() && (more > 0 || ui.expanded) {
        let text = if ui.expanded {
            "Show fewer".to_owned()
        } else {
            format!("Show {more} more")
        };
        out = out.child(
            col().px(INSET).pt(2.0).child(
                row()
                    .key("pals-more")
                    .role("button")
                    .label(if ui.expanded {
                        "Show fewer Pals".to_owned()
                    } else {
                        format!("Show {more} more Pals")
                    })
                    .h(24.0)
                    .items_center()
                    .pl(ROW_INDENT + 20.0)
                    .radius(8.0)
                    .hover(t.wash(0.037))
                    .on_press(|s: &mut State| {
                        s.pals_ui.expanded = !s.pals_ui.expanded;
                    })
                    .child(label(&text, 12.0, 400.0, t.muted(0.58))),
            ),
        );
    }

    if !ui.pals_collapsed && remote.is_none() && ui.pals.is_empty() {
        // With the filter up the empty line names the
        // computer (v1 `PalsEmptyLine`); alone it is
        // the plain "No Pals yet".
        if crate::pals_transfer::show_computer_filter(&choices) {
            if let Some(line) = pals_empty_line(&ui.pals, ui.local_name(), t) {
                out = out.child(line);
            }
        } else {
            out = out.child(
                row()
                    .h(28.0)
                    .items_center()
                    .pl(ROW_INDENT + INSET + 20.0)
                    .child(label("No Pals yet", 14.0, 400.0, t.muted(0.48))),
            );
        }
    } else if remote.is_none() && !ui.pals.is_empty() && ui.groups_supported == Some(true) {
        // Groups area stays up while Pals fold (v1
        // renders `PalGroupsArea` outside the fold).
        if !ui.pals_collapsed
            && crate::pals_transfer::show_computer_filter(&choices)
            && let Some(line) = pals_empty_line(&ui.pals, ui.local_name(), t)
        {
            out = out.child(line);
        }
        // Groups area (v1 `PalGroupsArea`): only under a
        // non-empty Pals list, nothing while unsupported.
        let mut groups_header = row()
            .key("pal-groups-header")
            .h(24.0)
            .items_center()
            .gap(ICON_GAP)
            .pl(ROW_INDENT + INSET)
            .pr(6.0 + INSET)
            .on_press(|s: &mut State| s.pals_ui.toggle_groups_section())
            .child(section_toggle(ui, Section::Groups, t));
        // Folded, the talking dot its rows would show
        // stays on the header (v1 GroupsSection).
        if ui.groups_collapsed && ui.groups.iter().any(|group| group.talking) {
            groups_header = groups_header.child(
                el().key("groups-collapsed-talking")
                    .role("img")
                    .label("Pals are talking".to_owned())
                    .size(15.0, 15.0)
                    .center()
                    .child(el().size(6.0, 6.0).radius(3.0).fill(t.accent())),
            );
        }
        let mut groups = col().key("pal-groups").pt(4.0).child(
            groups_header.child(el().grow(1.0)).child(
                icon_btn("pal-groups-new", &PLUS, "New group", t)
                    .focusable(true)
                    .on_press(|s: &mut State, tx: &mut rune::Tx| {
                        s.pals_ui.create_group_return = Some("pal-groups-new".to_owned());
                        s.pals_ui.intent = Some(Intent::NewGroup);
                        // v1 CreateGroup name `autoFocus`
                        // once the intent mounts it.
                        tx.focus_when_shown("create-group-name-input", false);
                    }),
            ),
        );
        if !ui.groups_collapsed {
            for (index, group) in ui.groups.iter().enumerate() {
                groups = groups.child(group_row(ui, group, index, t));
            }
        }
        if !ui.groups_collapsed && ui.groups.is_empty() {
            groups = groups.child(
                row()
                    .h(26.0)
                    .items_center()
                    .pl(ROW_INDENT + INSET + 20.0)
                    .child(label(
                        "Chat with several Pals at once",
                        12.0,
                        400.0,
                        t.muted(0.48),
                    )),
            );
        }
        out = out.child(groups);
    }

    if ui.options_open {
        out = out.child(options_menu(ui, t));
    }
    out
}

static GEAR: Icon = glyph(
    "pals-gear",
    r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.7"/>"#,
);
static ARROW_R: Icon = glyph(
    "pals-arrow-r",
    r#"<path d="M5 12h14M13 6l6 6-6 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// Activity phrase tables (v1 `activityPhrases.ts`,
/// categories the chat status can resolve to).
fn phrases(category: &str) -> &'static [&'static str] {
    match category {
        "browsing" => &[
            "Browsing the web\u{2026}",
            "Opening a page\u{2026}",
            "Reading the site\u{2026}",
            "Clicking around\u{2026}",
            "Following a link\u{2026}",
            "Filling in a form\u{2026}",
            "Scrolling for the good part\u{2026}",
            "Looking at the page\u{2026}",
            "Waiting for a page to load\u{2026}",
            "Comparing tabs\u{2026}",
        ],
        "searching" => &[
            "Searching the codebase\u{2026}",
            "Rummaging through files\u{2026}",
            "Tracing the call graph\u{2026}",
            "Skimming the docs\u{2026}",
            "Flipping through logs\u{2026}",
            "Sniffing out references\u{2026}",
            "Following the breadcrumbs\u{2026}",
            "Peeking at git history\u{2026}",
            "Scanning for clues\u{2026}",
            "Reading between the lines\u{2026}",
        ],
        "compacting" => &[
            "Compacting conversation\u{2026}",
            "Folding old notes neatly\u{2026}",
            "Distilling the thread\u{2026}",
            "Packing the context tighter\u{2026}",
            "Trimming the paper trail\u{2026}",
            "Compressing long memories\u{2026}",
            "Keeping only what matters\u{2026}",
            "Summarizing earlier turns\u{2026}",
            "Squeezing out the fluff\u{2026}",
            "Archiving older chatter\u{2026}",
        ],
        "tidying" => &[
            "Tidying up\u{2026}",
            "Reviewing recent chats\u{2026}",
            "Sorting lasting memories\u{2026}",
            "Merging duplicate notes\u{2026}",
            "Sweeping stale facts\u{2026}",
            "Filing this away for later\u{2026}",
            "Updating SOUL.md notes\u{2026}",
            "Dusting off old skills\u{2026}",
            "Organizing your preferences\u{2026}",
            "Running nightly review\u{2026}",
        ],
        "delegating" => &[
            "Delegating to a helper\u{2026}",
            "Handing off a thread\u{2026}",
            "Passing the baton\u{2026}",
            "Asking another thread\u{2026}",
            "Splitting the workload\u{2026}",
            "Syncing with a sibling thread\u{2026}",
            "Dispatching a focused task\u{2026}",
            "Coordinating parallel runs\u{2026}",
            "Checking in on a delegate\u{2026}",
            "Waiting on a thread reply\u{2026}",
        ],
        "subagents" => &[
            "Spinning up subagents\u{2026}",
            "Sending out a small fleet\u{2026}",
            "Spawning child agents\u{2026}",
            "Fanning out subagents\u{2026}",
            "Gathering subagent reports\u{2026}",
            "Herding child threads\u{2026}",
            "Running parallel scouts\u{2026}",
            "Merging subagent findings\u{2026}",
            "Briefing a specialist\u{2026}",
            "Listening for child pings\u{2026}",
        ],
        "testing" => &[
            "Running the test suite\u{2026}",
            "Double-checking the build\u{2026}",
            "Validating every token\u{2026}",
            "Linting the changed files\u{2026}",
            "Verifying the diff\u{2026}",
            "Checking for regressions\u{2026}",
            "Snapshotting the output\u{2026}",
            "Making sure nothing broke\u{2026}",
            "Re-running a flaky check\u{2026}",
            "Green-lighting the changes\u{2026}",
        ],
        "waiting" => &[
            "Waiting for your nod\u{2026}",
            "Needs your approval\u{2026}",
            "Holding at a safety gate\u{2026}",
            "Pausing for confirmation\u{2026}",
            "Ready when you confirm\u{2026}",
            "Checking permission first\u{2026}",
            "Awaiting your go-ahead\u{2026}",
            "Hands off until you say go\u{2026}",
            "Parked on a tool prompt\u{2026}",
            "Standing by for your click\u{2026}",
        ],
        _ => &[
            "Working on it\u{2026}",
            "Combobulating\u{2026}",
            "Tinkering under the hood\u{2026}",
            "Wiring the pieces together\u{2026}",
            "Polishing the rough edges\u{2026}",
            "Hammering out the details\u{2026}",
            "Stitching this cleanly\u{2026}",
            "Riried stuff in progress\u{2026}",
            "Cooking up a clean fix\u{2026}",
            "Putting the bolts back in\u{2026}",
        ],
    }
}

/// v1 `resolvePalActivityCategory` + deterministic
/// `pickPalActivityPhrase` (FNV-1a seed + tick).
pub fn activity_phrase(mark: Mark, tool_name: &str, seed: &str, tick: u64) -> Option<&'static str> {
    let tool = tool_name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| tool.contains(w));
    let category = if mark == Mark::Waiting {
        "waiting"
    } else if tool.starts_with("koko_browser_") || tool.contains("_koko_browser_") {
        // v1 /(^|_)koko_browser_/ ahead of every other
        // tool arm, so a browser read never reads as
        // searching.
        "browsing"
    } else if has(&["compact", "summariz"]) {
        "compacting"
    } else if !tool.is_empty() && has(&["subagent", "invoke_subagent", "spawn"]) {
        "subagents"
    } else if !tool.is_empty() && has(&["delegate", "send_message", "thread_send"]) {
        "delegating"
    } else if !tool.is_empty() && has(&["grep", "find", "search", "read", "glob", "ls", "list"]) {
        "searching"
    } else if !tool.is_empty()
        && has(&[
            "test",
            "nextest",
            "lint",
            "clippy",
            "tsc",
            "typecheck",
            "check",
            "verify",
        ])
    {
        "testing"
    } else if !tool.is_empty() && has(&["memory", "tidy", "review", "soul"]) {
        "tidying"
    } else if mark == Mark::Working {
        "working"
    } else {
        return None;
    };
    let list = phrases(category);
    let mut hash: u32 = 2_166_136_261;
    for unit in seed.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    let index = (u64::from(hash) + tick) % list.len() as u64;
    #[expect(clippy::cast_possible_truncation, reason = "index < list length")]
    Some(list[index as usize])
}

/// v1 `useSmartStatus`: quiet when idle, the attention
/// line on error, Paused, else an activity phrase.
pub fn smart_status(pal: &Pal, mark: Mark, tool_name: &str, tick: u64) -> Option<String> {
    if mark == Mark::Error && !pal.attention_message.is_empty() {
        return Some(pal.attention_message.clone());
    }
    if mark == Mark::Paused {
        return Some("Paused".into());
    }
    activity_phrase(mark, tool_name, &pal.id, tick).map(str::to_owned)
}

/// Title-bar Pal header (v1 `PalHeader`): avatar, name,
/// status line, settings gear, in place of thread title.
pub fn chat_header(pal: &Pal, mark: Mark, t: Tokens) -> El {
    let name = pal.display_name().to_owned();
    let status = pal.status_line(mark);
    let id = pal.id.clone();
    let mut head = row()
        .key("pal-header")
        .role("group")
        .label(if status.is_empty() {
            name.clone()
        } else {
            format!("{name}, {status}")
        })
        .items_center()
        .gap(8.0)
        .pl(25.0)
        .shrink()
        .child(avatar(pal, 22.0, None, t))
        .child(label(&name, 14.0, 500.0, t.text).truncate().shrink());
    if !status.is_empty() {
        head = head.child(
            row()
                .items_center()
                .gap(4.0)
                .shrink()
                .child(el().size(6.0, 6.0).radius(3.0).fill(ring_color(t, mark)))
                .child(label(&status, 12.0, 400.0, t.dim(0.75)).truncate().shrink()),
        );
    }
    head.child(
        icon_btn("pal-header-settings", &GEAR, &format!("{name} settings"), t).on_press(
            move |s: &mut State| {
                s.pals_ui.intent = Some(Intent::OpenSettings(id.clone()));
            },
        ),
    )
}

/// Floating avatar + frosted name chip over an active
/// Pal chat (v1 `PalFloatingHeader`): 52 avatar, chip
/// radius 999 idle / 14 with status, press toggles the
/// Pal details dock.
pub fn floating_header(pal: &Pal, mark: Mark, status: Option<String>, t: Tokens) -> El {
    let name = pal.display_name().to_owned();
    let mut chip = col()
        .key("pal-floating-chip")
        .items_center()
        .gap(1.0)
        .px(13.0)
        .pt(if status.is_some() { 5.0 } else { 4.0 })
        .pb(if status.is_some() { 6.0 } else { 4.0 })
        .radius(if status.is_some() { 14.0 } else { 999.0 })
        .border(1.0, t.wash(if t.dark { 0.11 } else { 0.09 }))
        .fill(if t.dark {
            Color::srgb(0x001C_1C1E).alpha(0.88)
        } else {
            Color::WHITE.alpha(0.9)
        })
        .shadow(
            6.0,
            18.0,
            Color::BLACK.alpha(if t.dark { 0.36 } else { 0.1 }),
        )
        .child(
            row()
                .items_center()
                .gap(5.0)
                .child(label(&name, 12.5, 600.0, t.text).truncate())
                .child(if mark == Mark::None {
                    el().size(0.0, 0.0)
                } else {
                    el().size(6.0, 6.0).radius(3.0).fill(ring_color(t, mark))
                }),
        );
    if let Some(status) = &status {
        chip = chip.child(
            label(status, 11.0, 400.0, t.dim(0.72))
                .key("pal-activity-status")
                .truncate(),
        );
    }
    row()
        .key("pal-floating-header")
        .w_full()
        .justify_center()
        .absolute(0.0, 10.0)
        .child(
            col()
                .key("pal-floating-avatar")
                .role("button")
                .label(match &status {
                    Some(status) => format!("{name}, {status}. Open details"),
                    None => format!("{name} details"),
                })
                .items_center()
                .gap(6.0)
                .on_press(|s: &mut State| s.dock.toggle())
                .child(avatar(pal, 52.0, Some(mark), t))
                .child(chip),
        )
}

/// One side of v1 `WavyLine` (transcript/WavyLine.tsx):
/// height 8, half-wavelength 10, amplitude 1.75,
/// stroke 1.5, brand accent at the event alpha. Each
/// side starts its wave at the label, so the halves
/// mirror however wide the column is. Painted as a
/// sampled quadratic (v1's `q`/`t` path) on a canvas
/// sized by layout; the fresh-arrival draw-out and
/// the label hover `Tip` have no Rune substrate yet,
/// so the hover words ride the row's label.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WaveSide {
    Left,
    Right,
}

fn wavy_line(key: &str, side: WaveSide, t: Tokens) -> El {
    let color = t.brand_accent(if t.dark { 0.36 } else { 0.45 });
    canvas_with(move |size, _scale| {
        let width = size[0].max(0.0);
        let mut points: Vec<[f32; 2]> = Vec::new();
        let mut x = 0.0;
        loop {
            // Distance from the label edge: the wave
            // starts there on both sides (mirrored).
            let d = if side == WaveSide::Left { width - x } else { x };
            let segment = (d / 10.0).floor();
            let u = (d - segment * 10.0) / 10.0;
            // Quadratic peak: control 3.5 out, curve
            // reaches 7u(1-u), max 1.75 at u = 0.5.
            let lift = 7.0 * u * (1.0 - u);
            let y = if segment.rem_euclid(2.0) == 0.0 {
                4.0 - lift
            } else {
                4.0 + lift
            };
            points.push([x, y]);
            if x >= width {
                break;
            }
            x = (x + 2.0).min(width);
        }
        Shape::new().stroke(points, 1.5, color)
    })
    .key(key.to_owned())
    .h(8.0)
    .min_w(24.0)
    .grow(1.0)
}

/// Kit `Button` size sm (24 high, padX 8, radius 8,
/// 12/16 label) in its primary/secondary/ghost
/// variants (kit/controls.ts Direction C tokens).
#[derive(Clone, Copy, PartialEq, Eq)]
enum HeartbeatButton {
    Primary,
    Secondary,
    Ghost,
}

/// One action's press state under the busy guard:
/// ready, the busy action itself (spinner), or
/// disabled while another action runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HeartbeatButtonState {
    Ready,
    Busy,
    Disabled,
}

fn heartbeat_button(
    key: &str,
    text: &str,
    variant: HeartbeatButton,
    state: HeartbeatButtonState,
    t: Tokens,
    act: impl Fn(&mut State) + 'static,
) -> El {
    let busy = state == HeartbeatButtonState::Busy;
    let disabled = state != HeartbeatButtonState::Ready;
    let (fill, hover, ink, weight) = if disabled && !busy {
        (
            if variant == HeartbeatButton::Ghost {
                Color::TRANSPARENT
            } else {
                t.wash(0.035)
            },
            Color::TRANSPARENT,
            t.dim(0.45),
            if variant == HeartbeatButton::Primary {
                600.0
            } else {
                500.0
            },
        )
    } else {
        match variant {
            HeartbeatButton::Primary => (
                t.accent().alpha(if t.dark { 0.16 } else { 0.11 }),
                t.accent().alpha(if t.dark { 0.21 } else { 0.16 }),
                t.accent_fg(),
                600.0,
            ),
            HeartbeatButton::Secondary => (
                t.wash(if t.dark { 0.075 } else { 0.05 }),
                t.wash(if t.dark { 0.105 } else { 0.08 }),
                t.text,
                500.0,
            ),
            HeartbeatButton::Ghost => (
                Color::TRANSPARENT,
                t.wash(0.06),
                t.dim(if t.dark { 0.70 } else { 0.68 }),
                500.0,
            ),
        }
    };
    let act = std::rc::Rc::new(act);
    let key_act = act.clone();
    let mut button = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .focusable(!disabled)
        .h(24.0)
        .items_center()
        .gap(4.0)
        .px(8.0)
        .radius(8.0)
        .fill(fill)
        .hover(hover)
        .child(label(text, 12.0, weight, ink));
    if busy {
        // v1 busy: label kept, led by a 12px spinner.
        button = row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(24.0)
            .items_center()
            .gap(4.0)
            .px(8.0)
            .radius(8.0)
            .fill(fill)
            .child(icon(&WORKING, 12.0).color(ink))
            .child(label(text, 12.0, weight, ink));
    }
    if disabled {
        button
    } else {
        button.on_press(move |s: &mut State| act(s)).on_key(
            move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                if ev.key == Key::Enter || ev.key == Key::Text(" ".into()) {
                    key_act(s);
                    return true;
                }
                false
            },
        )
    }
}

/// Kit `IconButton` size sm: 24 square, radius 8,
/// glyph 14, ghost until hover.
fn heartbeat_icon_button(
    key: &str,
    glyph_icon: &'static Icon,
    name: &str,
    state: HeartbeatButtonState,
    t: Tokens,
    act: impl Fn(&mut State) + 'static,
) -> El {
    let disabled = state != HeartbeatButtonState::Ready;
    let act = std::rc::Rc::new(act);
    let key_act = act.clone();
    let button = el()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .focusable(!disabled)
        .size(24.0, 24.0)
        .radius(8.0)
        .center()
        .hover(if disabled {
            Color::TRANSPARENT
        } else {
            t.wash(0.06)
        })
        .child(icon(glyph_icon, 14.0).color(if disabled { t.dim(0.45) } else { t.muted(1.0) }));
    if disabled {
        button
    } else {
        button.on_press(move |s: &mut State| act(s)).on_key(
            move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                if ev.key == Key::Enter || ev.key == Key::Text(" ".into()) {
                    key_act(s);
                    return true;
                }
                false
            },
        )
    }
}

/// Pal Heartbeat check-in, in-flow (44e1640 #2447,
/// v1 `pals/Heartbeat.tsx` `HeartbeatCard`): boxless
/// full-width transcript prose introduced by the
/// mirrored wavy divider, inline trigger reason,
/// grouped actions (Reply, Explore this, Later, a
/// More menu, Dismiss) under one busy guard. The
/// caller gates it (Pal chat, composer present,
/// thread idle, explicit model — v1 Transcript);
/// this paints nothing without a matching message.
/// No floating overlay: it sits at the transcript
/// tail (or in the empty hero), never over messages.
pub fn heartbeat_card(ui: &PalsUi, pal: &Pal, thread_id: &str, t: Tokens) -> Option<El> {
    let message = pal.heartbeat_message(thread_id)?;
    let heartbeat = pal.heartbeat.as_ref()?;
    let busy = ui.heartbeat_busy;
    let name = pal.display_name().to_owned();
    let reason = message.reason.trim().to_owned();
    let config_interval = heartbeat.interval_minutes;
    let can_less_often = config_interval < 1440;
    let next_action = HeartbeatAction::less_often(Some(heartbeat));
    let next_interval = match &next_action {
        HeartbeatAction::Configure {
            interval_minutes, ..
        } => *interval_minutes,
        _ => config_interval,
    };
    // Hover words (v1 `eventHint(at, name)`): who,
    // then when. Rune has no tooltip substrate, so
    // they ride the divider row's label.
    let when = crate::pals_detail::when_label(&message.at, crate::daemon::now_unix());
    let hint = if when.is_empty() {
        name.clone()
    } else {
        format!("{name} \u{b7} {when}")
    };

    let heading = if reason.is_empty() {
        format!("{name} \u{b7} Heartbeat")
    } else {
        "Heartbeat".to_owned()
    };
    let mut label_slot = row()
        .key("pal-heartbeat-label")
        .label(hint)
        .h(22.0)
        .items_center()
        .gap(6.0)
        .px(8.0)
        .shrink()
        .min_w(0.0)
        .child(icon(&HEARTBEAT_MARK, 12.0).color(t.brand_accent(if t.dark { 0.8 } else { 0.7 })))
        .child(label(&heading, 12.0, 500.0, t.muted(1.0)));
    if !reason.is_empty() {
        label_slot = label_slot
            .child(label("\u{b7}", 12.0, 400.0, t.muted(0.45)))
            .child(
                label(&reason, 12.0, 400.0, t.muted(0.65))
                    .key("pal-heartbeat-reason")
                    .shrink()
                    .min_w(0.0)
                    .truncate(),
            );
    }

    let pal_id = pal.id.clone();
    let revision = heartbeat.revision;
    let message_id = message.id.clone();
    let message_text = message.text.clone();
    let thread = thread_id.to_owned();
    let button_state = |own: Option<HeartbeatBusy>| match busy {
        None => HeartbeatButtonState::Ready,
        Some(running) if Some(running) == own => HeartbeatButtonState::Busy,
        Some(_) => HeartbeatButtonState::Disabled,
    };
    let reply = {
        let (id, text, thread) = (message_id.clone(), message_text.clone(), thread.clone());
        heartbeat_button(
            "pal-heartbeat-reply",
            "Reply",
            HeartbeatButton::Primary,
            button_state(None),
            t,
            move |s: &mut State| {
                if s.pals_ui.heartbeat_busy.is_none() {
                    s.pals_ui.heartbeat_reply = Some((id.clone(), text.clone(), thread.clone()));
                }
            },
        )
    };
    let explore = {
        let (pal_id, id, text, thread) = (
            pal_id.clone(),
            message_id.clone(),
            message_text.clone(),
            thread,
        );
        heartbeat_button(
            "pal-heartbeat-explore",
            "Explore this",
            HeartbeatButton::Secondary,
            button_state(Some(HeartbeatBusy::Explore)),
            t,
            move |s: &mut State| {
                if s.pals_ui.heartbeat_busy.is_none() {
                    s.pals_ui.heartbeat_busy = Some(HeartbeatBusy::Explore);
                    s.pals_ui.heartbeat_more_open = false;
                    s.pals_ui.heartbeat_explore = Some((
                        pal_id.clone(),
                        revision,
                        id.clone(),
                        text.clone(),
                        thread.clone(),
                    ));
                }
            },
        )
    };
    let later = {
        let (pal_id, id) = (pal_id.clone(), message_id.clone());
        heartbeat_button(
            "pal-heartbeat-later",
            "Later",
            HeartbeatButton::Ghost,
            button_state(Some(HeartbeatBusy::Later)),
            t,
            move |s: &mut State| {
                if s.pals_ui.heartbeat_busy.is_none() {
                    s.pals_ui.heartbeat_busy = Some(HeartbeatBusy::Later);
                    s.pals_ui.heartbeat_more_open = false;
                    s.pals_ui.queue(PalAction::Heartbeat {
                        pal_id: pal_id.clone(),
                        revision,
                        action: HeartbeatAction::Later { id: id.clone() },
                    });
                }
            },
        )
        .label("Remind me later")
    };
    let more = heartbeat_icon_button(
        "pal-heartbeat-more",
        &DOTS,
        "More heartbeat options",
        button_state(None),
        t,
        |s: &mut State| {
            if s.pals_ui.heartbeat_busy.is_none() {
                s.pals_ui.heartbeat_more_open = !s.pals_ui.heartbeat_more_open;
            }
        },
    );
    let dismiss = {
        let (pal_id, id) = (pal_id.clone(), message_id);
        heartbeat_icon_button(
            "pal-heartbeat-dismiss",
            &CLOSE,
            "Dismiss",
            button_state(None),
            t,
            move |s: &mut State| {
                if s.pals_ui.heartbeat_busy.is_none() {
                    s.pals_ui.heartbeat_busy = Some(HeartbeatBusy::Dismiss);
                    s.pals_ui.heartbeat_more_open = false;
                    s.pals_ui.queue(PalAction::Heartbeat {
                        pal_id: pal_id.clone(),
                        revision,
                        action: HeartbeatAction::Dismiss { id: id.clone() },
                    });
                }
            },
        )
    };

    let mut card = col()
        .key("pal-heartbeat-message")
        .role("region")
        .label(format!("{name} heartbeat suggestion"))
        .w_full()
        .min_w(0.0)
        .pt(20.0)
        .pb(8.0)
        .child(
            row()
                .key("pal-heartbeat-divider")
                .items_center()
                .gap(12.0)
                .pb(12.0)
                .min_w(0.0)
                .child(wavy_line("pal-heartbeat-wave-left", WaveSide::Left, t))
                .child(label_slot)
                .child(wavy_line("pal-heartbeat-wave-right", WaveSide::Right, t)),
        )
        .child(
            label(&message_text, 14.0, 400.0, t.text)
                .key("pal-heartbeat-text")
                .font(font(14.0, 400.0).lh(22.75))
                .min_w(0.0)
                .wrap(),
        )
        .child(
            row()
                .key("pal-heartbeat-actions")
                .items_center()
                .gap(6.0)
                .mt(10.0)
                .min_w(0.0)
                .child(reply)
                .child(explore)
                .child(el().grow(1.0))
                .child(later)
                .child(more)
                .child(dismiss),
        );

    if ui.heartbeat_more_open && busy.is_none() {
        // v1 `Menu` side top, align end, sideOffset
        // 6, minWidth 210: panel above the More
        // trigger, right edges aligned. Rune menus
        // paint absolute in the card; an outside
        // press does not dismiss (the trigger
        // toggles, a pick closes).
        let item = |key: &str,
                    text: &str,
                    detail: Option<String>,
                    glyph_icon: &'static Icon,
                    act: Box<dyn Fn(&mut State)>| {
            let mut row_el = row()
                .key(key.to_owned())
                .role("menuitem")
                .label(text.to_owned())
                .min_h(26.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(1.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| act(s))
                .child(icon(glyph_icon, 16.0).color(t.dim(0.8)))
                .child(label(text, 13.5, 400.0, t.text).grow(1.0).truncate());
            if let Some(detail) = detail {
                row_el = row_el.child(label(&detail, 12.0, 400.0, t.muted(1.0)));
            }
            row_el
        };
        let mut menu = col()
            .key("pal-heartbeat-more-menu")
            .role("menu")
            .label("More heartbeat options")
            .w(210.0)
            .padding(4.0)
            .radius(10.0)
            .fill(t.popover)
            .border(1.0, t.wash(0.08))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
        if can_less_often {
            let pal_id = pal_id.clone();
            menu = menu.child(item(
                "pal-heartbeat-less-often",
                "Check less often",
                Some(format!(
                    "Every {}",
                    crate::pals_rpc::format_heartbeat_interval(next_interval)
                )),
                &CLOCK,
                Box::new(move |s: &mut State| {
                    if s.pals_ui.heartbeat_busy.is_none() {
                        s.pals_ui.heartbeat_busy = Some(HeartbeatBusy::Less);
                        s.pals_ui.heartbeat_more_open = false;
                        s.pals_ui.queue(PalAction::Heartbeat {
                            pal_id: pal_id.clone(),
                            revision,
                            action: next_action.clone(),
                        });
                    }
                }),
            ));
        }
        let settings_id = pal_id;
        menu = menu.child(item(
            "pal-heartbeat-settings",
            "Heartbeat settings\u{2026}",
            None,
            &GEAR,
            Box::new(move |s: &mut State| {
                s.pals_ui.heartbeat_more_open = false;
                s.pals_ui.intent = Some(Intent::OpenHeartbeatSettings(settings_id.clone()));
            }),
        ));
        // Above the actions row (24 + card pb 8 +
        // offset 6), right edge at the More
        // trigger's (Dismiss 24 + gap 6 in from the
        // card edge). Item rows are 28 with the
        // panel's 4 padding each way.
        let items = if can_less_often { 2.0 } else { 1.0 };
        let menu_h = items * 28.0 + 8.0;
        card = card.child(menu.absolute_frac(1.0, 1.0).ml(-240.0).mt(-(38.0 + menu_h)));
    }
    Some(card)
}

/// Empty Pal chat hero (v1 `PalEmptyHero`): 76 avatar,
/// name, intro, welcome + starters right after a model
/// is picked. No model guide: a no-model Pal runs on
/// the computer default and the composer stays open.
/// A waiting Heartbeat check-in replaces the starter
/// prompts (44e1640 #2447: in-flow, max 560 wide);
/// the caller gates it like the transcript tail.
pub fn empty_hero(
    ui: &PalsUi,
    pal: &Pal,
    mark: Mark,
    status: Option<String>,
    heartbeat: Option<El>,
    t: Tokens,
) -> El {
    let name = pal.display_name().to_owned();
    let intro = pal.description.trim().to_owned();
    let welcome = ui
        .welcome
        .as_ref()
        .filter(|(id, _)| id == &pal.id && pal.model_ready)
        .map(|(_, label)| label.clone());
    let ring = if welcome.is_some() {
        Mark::Working
    } else {
        mark
    };
    let heading = name.clone();
    let mut hero = col()
        .key("pal-empty-hero")
        .grow(1.0)
        .items_center()
        .justify_center()
        .gap(14.0)
        .px(28.0)
        .pb(92.0)
        .child(
            el().key("pal-empty-avatar")
                .role("button")
                .label(format!("{name} details"))
                .center()
                .on_press(|s: &mut State| s.dock.toggle())
                .child(avatar(pal, 76.0, Some(ring), t)),
        )
        .child(
            col()
                .items_center()
                .gap(6.0)
                .child(label(&heading, 22.0, 600.0, t.text))
                .child(match &status {
                    Some(status) => {
                        label(status, 12.0, 400.0, t.dim(0.72)).key("pal-activity-status")
                    }
                    _ => el().size(0.0, 0.0),
                })
                .child(if intro.is_empty() {
                    el().size(0.0, 0.0)
                } else {
                    row()
                        .w(420.0)
                        .justify_center()
                        .child(label(&intro, 13.5, 400.0, t.dim(0.72)).wrap())
                }),
        );
    if let Some(model_label) = welcome {
        let id = pal.id.clone();
        let mut starters = row().gap(8.0).justify_center();
        for prompt in pal.starter_prompts() {
            let sent = prompt.clone();
            starters = starters.child(
                row()
                    .key(format!("pal-starter-{prompt}"))
                    .role("button")
                    .label(prompt.clone())
                    .h(30.0)
                    .items_center()
                    .gap(6.0)
                    .px(12.0)
                    .radius(999.0)
                    .border(1.0, t.wash(if t.dark { 0.11 } else { 0.1 }))
                    .fill(t.wash(if t.dark { 0.04 } else { 0.03 }))
                    .hover(t.wash(if t.dark { 0.08 } else { 0.06 }))
                    .on_press(move |s: &mut State| {
                        s.pals_ui.starter = Some(sent.clone());
                    })
                    .child(label(&prompt, 12.0, 500.0, t.text))
                    .child(icon(&ARROW_R, 11.0).color(t.dim(0.55))),
            );
        }
        hero = hero.child(
            col()
                .key("pal-proactive-welcome")
                .w(480.0)
                .items_center()
                .gap(12.0)
                .mt(4.0)
                .child(
                    row()
                        .key("pal-welcome-model")
                        .role("button")
                        .label(format!("Running on {model_label} \u{2014} change model"))
                        .h(26.0)
                        .items_center()
                        .px(10.0)
                        .radius(999.0)
                        .border(1.0, t.accent().alpha(if t.dark { 0.3 } else { 0.25 }))
                        .fill(t.accent().alpha(if t.dark { 0.12 } else { 0.08 }))
                        .on_press(move |s: &mut State| {
                            s.pals_ui.intent = Some(Intent::OpenSettings(id.clone()));
                        })
                        .child(label(&model_label, 11.5, 500.0, t.text)),
                )
                .child(
                    col()
                        .w_full()
                        .px(18.0)
                        .py(14.0)
                        .radius(16.0)
                        .fill(t.composer)
                        .border(1.0, t.wash(0.08))
                        .child(label(&pal.welcome_copy(&model_label), 13.5, 400.0, t.text).wrap()),
                )
                .child(match heartbeat {
                    Some(card) => col().w_full().max_w(560.0).child(card),
                    None => starters,
                }),
        );
    } else if let Some(card) = heartbeat {
        hero = hero.child(col().w_full().max_w(560.0).child(card));
    }
    hero
}

/// Title-bar Pal actions menu (v1 `PalTitleActions`):
/// find, technical steps, pause/resume, restart, pin,
/// export/move (v1 `PalTransferItems`: move only while
/// networked and never for the built-in Pal),
/// settings, delete.
pub fn actions_menu(ui: &PalsUi, pal: &Pal, thread_id: &str, t: Tokens) -> El {
    let paused = pal.status == PalStatus::Paused;
    let item = |key: &str, text: &str, danger: bool, act: Box<dyn Fn(&mut State)>| {
        row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(28.0)
            .items_center()
            .px(8.0)
            .radius(6.0)
            .hover(t.wash(0.037))
            .on_press(move |s: &mut State| act(s))
            .child(label(
                text,
                13.0,
                400.0,
                if danger { t.red } else { t.text },
            ))
    };
    let find_thread = thread_id.to_owned();
    let lifecycle_id = pal.id.clone();
    let restart_id = pal.id.clone();
    let pin_id = pal.id.clone();
    let pinned = pal.pinned;
    let settings_id = pal.id.clone();
    let delete_id = pal.id.clone();
    let export_id = pal.id.clone();
    let move_id = pal.id.clone();
    let networked = ui.machine_facts.iter().filter(|fact| fact.member).count() > 1;
    let can_move = networked && !pal.built_in;
    let mut menu = col()
        .key("pal-actions-menu")
        .w(216.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(item(
            "pal-action-find",
            "Find in chat",
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.rest.open_find(&find_thread);
            }),
        ))
        .child(item(
            "pal-action-technical-steps",
            if ui.show_technical_steps {
                "Show technical steps \u{2713}"
            } else {
                "Show technical steps"
            },
            false,
            Box::new(|s: &mut State| {
                s.pals_ui.show_technical_steps = !s.pals_ui.show_technical_steps;
                s.pals_ui.actions_open = false;
            }),
        ))
        .child(el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08)))
        .child(item(
            "pal-action-lifecycle",
            if paused { "Resume" } else { "Pause" },
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.pals_ui.queue(PalAction::Lifecycle {
                    pal_id: lifecycle_id.clone(),
                    action: if paused {
                        PalLifecycleAction::Resume
                    } else {
                        PalLifecycleAction::Pause
                    },
                });
            }),
        ))
        .child(item(
            "pal-action-restart",
            "Restart session",
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.pals_ui.queue(PalAction::Lifecycle {
                    pal_id: restart_id.clone(),
                    action: PalLifecycleAction::Restart,
                });
            }),
        ))
        .child(item(
            "pal-action-pin",
            if pinned { "Unpin" } else { "Pin" },
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.pals_ui.queue(PalAction::SetFlags {
                    pal_id: pin_id.clone(),
                    hidden: None,
                    pinned: Some(!pinned),
                });
            }),
        ))
        .child(item(
            "pal-menu-export",
            "Export\u{2026}",
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.pals_ui.ask_export(&export_id, None);
            }),
        ));
    if can_move {
        menu = menu.child(item(
            "pal-menu-move",
            "Move to computer\u{2026}",
            false,
            Box::new(move |s: &mut State| {
                s.pals_ui.actions_open = false;
                s.pals_ui.ask_move(&move_id, None);
            }),
        ));
    }
    menu.child(item(
        "pal-action-settings",
        "Pal settings\u{2026}",
        false,
        Box::new(move |s: &mut State| {
            s.pals_ui.actions_open = false;
            s.pals_ui.intent = Some(Intent::OpenSettings(settings_id.clone()));
        }),
    ))
    .child(el().h(1.0).mx(4.0).my(4.0).fill(t.wash(0.08)))
    .child(item(
        "pal-action-delete",
        "Delete\u{2026}",
        true,
        Box::new(move |s: &mut State| {
            s.pals_ui.actions_open = false;
            s.pals_ui.intent = Some(Intent::DeletePal(delete_id.clone()));
        }),
    ))
    .absolute(1040.0, 40.0)
}

/// v1 desk pill summary, verbatim.
fn desk_summary(active: &[DeskTask]) -> String {
    let approvals = active.iter().filter(|task| task.waiting).count();
    match (active.len(), approvals) {
        (1, 0) => "1 background task running".to_owned(),
        (1, _) => "1 background task \u{b7} needs approval".to_owned(),
        (n, 0) => format!("{n} background tasks running"),
        (n, a) => format!("{n} background tasks \u{b7} {a} needs approval"),
    }
}

/// Pal's Desk strip (v1 `PalDeskStrip`): invisible
/// with no delegated background task running; a
/// frosted pill above the composer expands inline to
/// up to four tasks, each opening its thread. The
/// caller hides it behind a blocking request, as v1
/// ThreadPage does. The dot pulses on the 1.4s
/// `desk_pulse_on` phase.
pub fn desk_strip(ui: &PalsUi, pal: &Pal, t: Tokens) -> Option<El> {
    let pulse_on = ui.desk_pulse_on;
    let parent = pal.canonical_thread_id.as_deref()?;
    let active = ui.desk_active(parent);
    if active.is_empty() {
        return None;
    }
    let summary = desk_summary(&active);
    let has_approval = active.iter().any(|task| task.waiting);
    let accent = if has_approval {
        ring_color(t, Mark::Waiting)
    } else {
        t.accent_fg()
    };
    let expanded = ui.desk_expanded;
    let mut strip = col()
        .key("pal-desk-strip")
        .w_full()
        .items_center()
        .gap(6.0)
        .mb(8.0);
    if expanded {
        let mut list = col()
            .key("pal-desk-list")
            .w_full()
            .max_w(420.0)
            .padding(6.0)
            .gap(2.0)
            .radius(14.0)
            .fill(t.composer.alpha(if t.dark { 0.94 } else { 0.96 }))
            .border(1.0, t.wash(if t.dark { 0.12 } else { 0.1 }))
            .shadow(
                8.0,
                24.0,
                Color::BLACK.alpha(if t.dark { 0.42 } else { 0.12 }),
            );
        for task in active.iter().take(4) {
            let waiting = task.waiting;
            let row_accent = if waiting {
                ring_color(t, Mark::Waiting)
            } else {
                t.accent_fg()
            };
            let title = if task.title.is_empty() {
                "Background task".to_owned()
            } else {
                task.title.clone()
            };
            let id = task.id.clone();
            list = list.child(
                row()
                    .key(format!("pal-desk-item-{}", task.id))
                    .role("button")
                    .label(format!(
                        "{title} \u{2014} {}",
                        if waiting { "Needs approval" } else { "Running" }
                    ))
                    .min_h(32.0)
                    .items_center()
                    .gap(8.0)
                    .pl(8.0)
                    .pr(10.0)
                    .py(5.0)
                    .radius(9.0)
                    .hover(t.wash(if t.dark { 0.07 } else { 0.045 }))
                    .on_press(move |s: &mut State| {
                        s.pals_ui.intent = Some(Intent::OpenDeskThread(id.clone()));
                    })
                    .child(crate::settings::provider_mark(&task.provider_kind, 14.0, t))
                    .child(
                        label(&title, 12.5, 500.0, t.text)
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    )
                    .child(
                        row()
                            .items_center()
                            .gap(5.0)
                            .px(7.0)
                            .py(2.0)
                            .radius(999.0)
                            .fill(row_accent.alpha(if t.dark { 0.16 } else { 0.12 }))
                            .child(el().size(5.0, 5.0).radius(3.0).fill(row_accent))
                            .child(label(
                                if waiting { "Needs approval" } else { "Running" },
                                11.0,
                                500.0,
                                row_accent,
                            )),
                    ),
            );
        }
        if active.len() > 4 {
            list = list.child(row().justify_center().py(2.0).child(label(
                &format!("+{} more running", active.len() - 4),
                11.0,
                400.0,
                t.dim(0.55),
            )));
        }
        strip = strip.child(list);
    }
    let dot = el()
        .size(12.0, 12.0)
        .radius(6.0)
        .fill(accent.alpha(if pulse_on { 0.24 } else { 0.1 }))
        .center()
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(accent.alpha(if pulse_on { 1.0 } else { 0.65 })),
        );
    Some(
        strip.child(
            row()
                .key("pal-desk-pill")
                .role("button")
                .label(format!(
                    "{summary} \u{2014} {}",
                    if expanded { "hide list" } else { "view tasks" }
                ))
                .h(28.0)
                .items_center()
                .gap(7.0)
                .px(10.0)
                .radius(999.0)
                .fill(t.composer.alpha(if t.dark { 0.88 } else { 0.9 }))
                .border(1.0, t.wash(if t.dark { 0.12 } else { 0.1 }))
                .hover(t.accent().alpha(if t.dark { 0.14 } else { 0.08 }))
                .shadow(
                    4.0,
                    14.0,
                    Color::BLACK.alpha(if t.dark { 0.34 } else { 0.08 }),
                )
                .on_press(|s: &mut State| {
                    s.pals_ui.desk_expanded = !s.pals_ui.desk_expanded;
                })
                .child(dot)
                .child(label(&summary, 12.0, 500.0, t.text))
                .child(
                    row()
                        .items_center()
                        .gap(3.0)
                        .pl(2.0)
                        .child(label(
                            if expanded { "Hide" } else { "View" },
                            11.5,
                            500.0,
                            t.dim(0.72),
                        ))
                        .child(
                            icon(&crate::CHEV_D, 11.0)
                                .color(t.dim(0.72))
                                .rotate(if expanded { std::f32::consts::PI } else { 0.0 }),
                        ),
                ),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_order_is_pinned_then_activity_hidden_last() {
        let mut ui = PalsUi::seeded();
        let ids: Vec<&str> = ui.ordered().iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["riri", "scout", "rhea", "milo", "juno", "ivy"]);
        ui.show_hidden = true;
        let ids: Vec<&str> = ui.ordered().iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids.last(), Some(&"hidden"));
        assert_eq!(ui.hidden_count(), 1);
    }

    #[test]
    fn hue_wraps_and_hashes_like_v1() {
        assert_eq!(pal_hue("ivy", Some(352)), 352);
        assert_eq!(pal_hue("ivy", Some(-8)), 352);
        // v1 palHue("ivy"): fold (h*31 + unit) mod 360.
        assert_eq!(pal_hue("ivy", None), 284);
    }

    fn pal_answer(id: &str, status: &str) -> Value {
        serde_json::json!({
            "id": id,
            "profile": { "name": "Riri",
                "avatar": { "kind": "preset", "id": "riri" }, "hue": 352 },
            "version": 1, "status": status, "pinned": true,
            "created_at": "2026-11-01T09:00:00Z",
            "updated_at": "2026-12-01T09:00:00Z",
            "last_activity_at": "2026-12-19T09:00:00Z"
        })
    }

    #[test]
    fn feed_folds_list_and_hides_on_method_not_found() {
        let mut ui = PalsUi::default();
        ui.connected();
        ui.connected();
        // Re-reads coalesce while queued.
        assert_eq!(ui.outbox, [PalAction::List, PalAction::GroupsList]);
        let list = PalAction::List;
        ui.apply(
            &list,
            Ok(serde_json::json!({ "pals": [pal_answer("riri", "paused")] })),
        );
        assert_eq!(ui.supported, Some(true));
        assert_eq!(ui.pals[0].mark, Mark::Paused);
        assert_eq!(ui.pals[0].avatar, Avatar::Preset("riri".into()));
        // Other failures keep the last rows (v1).
        ui.apply(&list, Err("daemon busy".into()));
        assert_eq!(ui.pals.len(), 1);
        // Method-not-found hides silently.
        ui.apply(&list, Err("method not found".into()));
        assert_eq!(ui.supported, Some(false));
        assert!(ui.pals.is_empty());
    }

    #[test]
    fn image_avatar_reads_once_per_revision_and_settles() {
        let mut ui = PalsUi::default();
        let mut answer = pal_answer("pal-avatar-r42", "active");
        answer["profile"]["avatar"] = serde_json::json!({ "kind": "image", "revision": 3 });
        let list = serde_json::json!({ "pals": [answer] });
        ui.apply(&PalAction::List, Ok(list.clone()));
        assert_eq!(ui.pals[0].avatar, Avatar::Image(3));
        assert_eq!(
            ui.outbox,
            [PalAction::AvatarGet {
                pal_id: "pal-avatar-r42".into(),
                revision: 3
            }]
        );
        assert_eq!(ui.outbox[0].method(), "pals.avatar.get");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({ "pal_id": "pal-avatar-r42" })
        );
        // A list re-fold while in flight queues no twin.
        ui.apply(&PalAction::List, Ok(list));
        assert_eq!(ui.outbox.len(), 1);
        let action = ui.outbox[0].clone();
        let bytes = crate::pals_portraits::preset_portrait("planner")
            .expect("shipped")
            .bytes;
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({
                "mime": "image/jpeg",
                "data_base64": crate::terminal::base64_encode(bytes),
                "revision": 3
            })),
        );
        assert_eq!(effect, None);
        assert!(
            !crate::pals_portraits::claim_uploaded("pal-avatar-r42", 3),
            "decoded revision never re-reads"
        );
    }

    #[test]
    fn open_pal_queues_rpc_and_settles_thread() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::OpenPal("riri".into()));
        // Seeded/offline press refuses named, queues nothing.
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        assert!(ui.outbox.is_empty());
        ui.intent = Some(Intent::OpenPal("riri".into()));
        assert_eq!(ui.take_intent(Link::Online), None);
        assert_eq!(
            ui.outbox,
            [PalAction::Open {
                pal_id: "riri".into()
            }]
        );
        assert_eq!(ui.outbox[0].method(), "pals.open");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({ "pal_id": "riri" })
        );
        let action = ui.outbox[0].clone();
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({
                "pal": pal_answer("riri", "active"),
                "thread_id": "thread-1"
            })),
        );
        assert_eq!(
            effect,
            Some(Effect::OpenThread {
                pal_id: "riri".into(),
                thread_id: "thread-1".into()
            })
        );
    }

    #[test]
    fn open_refusal_rolls_selection_back_and_surfaces_refuse() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::OpenPal("riri".into()));
        ui.take_intent(Link::Online);
        let action = ui.outbox[0].clone();
        let effect = ui.apply(&action, Err("Pal is paused".into()));
        assert_eq!(effect, Some(Effect::Notice("Pal is paused".into())));
        assert_eq!(ui.selected_pal, None);
        ui.intent = Some(Intent::SetUpPals);
        assert_eq!(ui.take_intent(Link::Online), None);
        assert!(ui.onboarding.is_some());
        ui.dismiss_onboarding();
        assert!(ui.onboarding.is_none());
        ui.intent = Some(Intent::SetUpPals);
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        // Import opens the picker for this computer;
        // offline it refuses named.
        ui.intent = Some(Intent::ImportPal);
        assert_eq!(
            ui.take_intent(Link::Online),
            Some(Effect::ImportPal { machine_id: None })
        );
        ui.intent = Some(Intent::ImportPal);
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        // Offline group press refuses and rolls back.
        ui.selected_group = Some("group-release".into());
        ui.intent = Some(Intent::OpenGroup("group-release".into()));
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        assert_eq!(ui.selected_group, None);
        // Changed feeds re-read pals and groups.
        ui.outbox.clear();
        ui.pals_changed(&crate::pals_rpc::PalsChanged {
            pal_id: None,
            deleted: false,
        });
        ui.groups_changed(&PalGroupsChanged {
            group_id: None,
            seq: None,
            deleted: false,
        });
        assert_eq!(ui.outbox, [PalAction::List, PalAction::GroupsList]);
    }

    fn group_answer(id: &str) -> Value {
        serde_json::json!({
            "id": id, "name": "Launch",
            "reply_mode": "mentioned",
            "members": [
                { "pal_id": "rhea" },
                { "pal_id": "riri", "status": "inactive" }
            ],
            "created_at": "2026-12-26T00:00:00Z",
            "updated_at": "2026-12-26T00:00:00Z"
        })
    }

    fn message(seq: u64, text: &str) -> Value {
        serde_json::json!({
            "id": format!("msg-{seq}"), "group_id": "group-release",
            "seq": seq, "author": { "kind": "user" },
            "text": text, "mentions": [],
            "created_at": "2026-12-26T00:00:00Z"
        })
    }

    #[test]
    fn create_group_validates_picks_in_order_and_opens() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::NewGroup);
        assert_eq!(ui.take_intent(Link::Online), None);
        assert!(ui.creating_group);
        // Empty form: problems paint, nothing sent;
        // each problem press bumps the announcer attempt.
        ui.submit_create_group();
        assert!(ui.create_group.attempted);
        assert_eq!(ui.create_group.attempt, 1);
        assert_eq!(
            ui.create_group.problems(),
            (
                Some("Add a name".into()),
                Some("Pick at least one Pal".into())
            )
        );
        assert!(ui.outbox.is_empty());
        // Pick order is answering order; cap is six.
        ui.create_group.toggle("rhea");
        ui.create_group.toggle("riri");
        ui.create_group.toggle("rhea");
        ui.create_group.toggle("rhea");
        assert_eq!(ui.create_group.picked, ["riri", "rhea"]);
        ui.create_group.name = TextEdit::new(" Launch ");
        ui.create_group.reply_mode = PalGroupReplyMode::Mentioned;
        ui.submit_create_group();
        // Busy press drops whole; the spoken name stays
        // pinned at the first press (v1 `creating`).
        ui.create_group.name = TextEdit::new("Renamed");
        ui.submit_create_group();
        assert_eq!(ui.create_group.creating.as_deref(), Some("Launch"));
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(ui.outbox[0].method(), "pals.groups.create");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({
                "name": "Launch",
                "pal_ids": ["riri", "rhea"],
                "reply_mode": "mentioned"
            })
        );
        // A refusal keeps the dialog with its error.
        let action = ui.outbox[0].clone();
        assert_eq!(ui.apply(&action, Err("name taken".into())), None);
        assert!(ui.creating_group);
        assert_eq!(ui.create_group.error.as_deref(), Some("name taken"));
        assert!(!ui.create_group.busy);
        // Success folds, closes, and opens the group.
        ui.outbox.clear();
        ui.submit_create_group();
        let action = ui.outbox[0].clone();
        let effect = ui.apply(&action, Ok(group_answer("group-launch")));
        assert_eq!(
            effect,
            Some(Effect::OpenGroup {
                group_id: "group-launch".into()
            })
        );
        assert!(!ui.creating_group);
        assert_eq!(ui.groups[0].id, "group-launch");
        assert_eq!(ui.groups[0].reply_mode, PalGroupReplyMode::Mentioned);
        assert!(ui.groups[0].members[0].active);
        assert!(!ui.groups[0].members[1].active);
        assert_eq!(ui.open_group.as_deref(), Some("group-launch"));
        assert_eq!(
            ui.outbox.last().map(PalAction::method),
            Some("pals.groups.messages")
        );
    }

    #[test]
    fn plan_step_edit_cycles_removes_and_guards() {
        use crate::pals_rpc::{PalGroupPlanStatus, PalGroupPlanStepEdit};
        let mut ui = PalsUi::seeded_group_plan();
        // Who-select cycles rhea -> milo (member order).
        ui.cycle_plan_step(0);
        assert_eq!(ui.outbox[0].method(), "pals.groups.plan.edit");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({
                "group_id": "group-release",
                "plan_id": "plan-release",
                "position": 0,
                "edit": { "kind": "reassign", "pal_id": "milo" }
            })
        );
        // Answered group folds (v1 putGroup); a refusal
        // notices and changes nothing.
        let action = ui.outbox[0].clone();
        ui.apply(&action, Ok(group_answer("group-release")));
        assert_eq!(ui.groups[0].name, "Launch");
        // The answer carried no plan; restore the
        // seeded one for the remove/guard checks.
        ui.groups[0] = PalsUi::seeded_group_plan().groups[0].clone();
        ui.outbox.clear();
        ui.plan_edit_step(1, PalGroupPlanStepEdit::Remove);
        assert_eq!(
            ui.outbox[0].params()["edit"],
            serde_json::json!({ "kind": "remove" })
        );
        let action = ui.outbox[0].clone();
        assert_eq!(
            ui.apply(&action, Err("plan already started".into())),
            Some(Effect::Notice("plan already started".into()))
        );
        // Guards: same Pal, non-member, last step, and a
        // running plan's finished step queue nothing.
        ui.outbox.clear();
        ui.plan_edit_step(
            0,
            PalGroupPlanStepEdit::Reassign {
                pal_id: "rhea".into(),
            },
        );
        ui.plan_edit_step(
            0,
            PalGroupPlanStepEdit::Reassign {
                pal_id: "scout".into(),
            },
        );
        assert!(ui.outbox.is_empty());
        if let Some(plan) = &mut ui.groups[0].plan {
            plan.steps.truncate(1);
        }
        ui.plan_edit_step(0, PalGroupPlanStepEdit::Remove);
        assert!(ui.outbox.is_empty());
        if let Some(plan) = &mut ui.groups[0].plan {
            plan.status = PalGroupPlanStatus::Running;
            plan.steps[0].status = crate::pals_rpc::PalGroupPlanStepStatus::Done;
        }
        ui.cycle_plan_step(0);
        assert!(ui.outbox.is_empty());
    }

    #[test]
    fn group_entry_timeline_merges_and_feed_reads_after() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::OpenGroup("group-release".into()));
        assert_eq!(
            ui.take_intent(Link::Online),
            Some(Effect::OpenGroup {
                group_id: "group-release".into()
            })
        );
        assert!(ui.timeline_loading);
        let action = ui.outbox[0].clone();
        assert_eq!(
            action.params(),
            serde_json::json!({ "group_id": "group-release" })
        );
        ui.apply(
            &action,
            Ok(serde_json::json!({
                "messages": [message(1, "hi"), message(2, "yo")],
                "has_more": true
            })),
        );
        assert!(!ui.timeline_loading);
        assert!(ui.timeline_has_more);
        assert_eq!(ui.timeline.len(), 2);
        // Grown timeline: read after the last held seq.
        ui.outbox.clear();
        ui.groups_changed(&PalGroupsChanged {
            group_id: Some("group-release".into()),
            seq: Some(3),
            deleted: false,
        });
        assert_eq!(
            ui.outbox,
            [
                PalAction::GroupsList,
                PalAction::GroupsMessages {
                    group_id: "group-release".into(),
                    before_seq: None,
                    after_seq: Some(2),
                    limit: None,
                }
            ]
        );
        let action = ui.outbox[1].clone();
        ui.apply(
            &action,
            Ok(serde_json::json!({
                "messages": [message(2, "yo!"), message(3, "again")],
                "has_more": false
            })),
        );
        // Merged by seq, replacement wins, has_more kept.
        let texts: Vec<&str> = ui.timeline.iter().map(|m| m.text.as_str()).collect();
        assert_eq!(texts, ["hi", "yo!", "again"]);
        assert!(ui.timeline_has_more);
        // A stale page for another group is dropped.
        let stale = PalAction::GroupsMessages {
            group_id: "group-other".into(),
            before_seq: None,
            after_seq: None,
            limit: None,
        };
        ui.apply(
            &stale,
            Ok(serde_json::json!({ "messages": [message(9, "no")], "has_more": false })),
        );
        assert_eq!(ui.timeline.len(), 3);
        // Deletion drops the group and closes it.
        ui.groups_changed(&PalGroupsChanged {
            group_id: Some("group-release".into()),
            seq: None,
            deleted: true,
        });
        assert!(ui.groups.is_empty());
        assert_eq!(ui.open_group, None);
        assert!(ui.timeline.is_empty());
    }

    #[test]
    fn group_chat_send_mentions_stop_continue_settle() {
        let mut ui = PalsUi::seeded_group_chat();
        // Mention pick replaces the query, send queues
        // the kept mention only.
        ui.group_draft = TextEdit::new("hey @rh");
        ui.pick_mention(Some(("rhea".into(), "Rhea".into())));
        assert_eq!(ui.group_draft.text, "hey @Rhea ");
        ui.group_draft = TextEdit::new("hey @Rhea and @Milo");
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(ui.outbox[0].method(), "pals.groups.send");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({
                "group_id": "group-release",
                "text": "hey @Rhea and @Milo",
                "mentions": ["rhea"],
                "mention_all": false,
                "client_id": "group-group-release-0"
            })
        );
        // Refusal keeps draft + error, busy clears.
        let action = ui.outbox[0].clone();
        ui.apply(&action, Err("round is full".into()));
        assert!(!ui.group_send_busy);
        assert_eq!(ui.group_error.as_deref(), Some("round is full"));
        assert_eq!(ui.group_draft.text, "hey @Rhea and @Milo");
        // Retry posts once (same client id), success
        // merges the message and clears the composer.
        ui.outbox.clear();
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        assert_eq!(ui.outbox[0].params()["client_id"], "group-group-release-0");
        let action = ui.outbox[0].clone();
        ui.apply(&action, Ok(message(6, "hey @Rhea and @Milo")));
        assert_eq!(ui.timeline.len(), 6);
        assert!(ui.group_draft.text.is_empty());
        assert!(ui.group_picked.is_empty());
        assert_eq!(ui.group_error, None);
        // @everyone addresses every member, split work
        // rides the same send.
        ui.outbox.clear();
        ui.group_draft = TextEdit::new("@everyone split this");
        ui.send_group(crate::pals_group_chat::SendKind::SplitWork);
        let params = ui.outbox[0].params();
        assert_eq!(
            params["mentions"],
            serde_json::json!(["riri", "rhea", "milo"])
        );
        assert_eq!(params["mention_all"], true);
        assert_eq!(params["split_work"], true);
        assert_eq!(params["client_id"], "group-group-release-1");
        // Stop/continue queue and fold the answered
        // group; a refusal notices.
        ui.outbox.clear();
        ui.stop_group();
        assert_eq!(ui.outbox[0].method(), "pals.groups.stop");
        let action = ui.outbox[0].clone();
        let mut answer = group_answer("group-release");
        answer["name"] = serde_json::json!("Release crew");
        ui.apply(&action, Ok(answer));
        assert!(!ui.groups[0].talking);
        ui.outbox.clear();
        ui.continue_group();
        assert_eq!(ui.outbox[0].method(), "pals.groups.continue");
        let action = ui.outbox[0].clone();
        assert_eq!(
            ui.apply(&action, Err("nothing to continue".into())),
            Some(Effect::Notice("nothing to continue".into()))
        );
        // Older page reads before the first held seq.
        ui.timeline_has_more = true;
        ui.outbox.clear();
        ui.load_older_group();
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({ "group_id": "group-release", "before_seq": 1 })
        );
        // Leaving closes the stage, timeline held.
        ui.close_group();
        assert_eq!(ui.open_group, None);
        assert_eq!(ui.timeline.len(), 6);
    }

    #[test]
    fn group_attach_chips_send_and_settle() {
        let mut ui = PalsUi::seeded_group_chat();
        let chip = |id: &str| PalGroupAttachment {
            asset_id: id.into(),
            name: format!("{id}.md"),
            media_type: "text/markdown".into(),
            size: 820,
        };
        // A refused batch adds none of it and names
        // the line; uploading clears either way.
        ui.begin_group_attach();
        assert!(ui.group_uploading);
        ui.settle_group_attach(Err("Upload failed (413)".into()));
        assert!(!ui.group_uploading);
        assert!(ui.group_attachments.is_empty());
        assert_eq!(ui.group_error.as_deref(), Some("Upload failed (413)"));
        // A landed batch joins once each; the paperclip
        // intent is a no-op while uploading.
        ui.begin_group_attach();
        ui.intent = Some(Intent::AttachGroupFiles);
        assert_eq!(ui.take_intent(Link::Online), None);
        ui.settle_group_attach(Ok(vec![chip("a"), chip("b"), chip("a")]));
        assert_eq!(ui.group_attachments.len(), 2);
        ui.intent = Some(Intent::AttachGroupFiles);
        assert_eq!(ui.take_intent(Link::Online), Some(Effect::AttachGroupFiles));
        // Remove is by asset; files alone send (empty
        // text), Split work still needs words.
        ui.remove_group_attachment("b");
        ui.send_group(crate::pals_group_chat::SendKind::SplitWork);
        assert!(ui.outbox.is_empty());
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(
            ui.outbox[0].params()["attachments"],
            serde_json::json!([{
                "asset_id": "a",
                "name": "a.md",
                "media_type": "text/markdown",
                "size": 820
            }])
        );
        assert_eq!(ui.outbox[0].params()["text"], "");
        // Refusal keeps the chips; success clears them.
        let action = ui.outbox[0].clone();
        ui.apply(&action, Err("round is full".into()));
        assert_eq!(ui.group_attachments.len(), 1);
        ui.outbox.clear();
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        let action = ui.outbox[0].clone();
        ui.apply(&action, Ok(message(6, "")));
        assert!(ui.group_attachments.is_empty());
        // Over twenty blocks send; an upload in flight
        // blocks it too.
        ui.group_attachments = (0..21).map(|n| chip(&format!("f{n}"))).collect();
        ui.group_draft = TextEdit::new("hi");
        ui.outbox.clear();
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        assert!(ui.outbox.is_empty());
        ui.group_attachments.truncate(1);
        ui.group_uploading = true;
        ui.send_group(crate::pals_group_chat::SendKind::Message);
        assert!(ui.outbox.is_empty());
    }

    #[test]
    fn member_picker_cap_and_name_length() {
        let mut form = GroupCreateForm::default();
        for n in 0..8 {
            form.toggle(&format!("pal-{n}"));
        }
        assert_eq!(form.picked.len(), PAL_GROUP_MAX_MEMBERS);
        form.name = TextEdit::new("x".repeat(PAL_GROUP_NAME_MAX_CHARS + 1));
        assert_eq!(
            form.problems().0.as_deref(),
            Some("Keep it under 40 characters")
        );
    }

    #[test]
    fn create_flow_opens_validates_and_settles_open() {
        let mut ui = PalsUi::seeded();
        // Offline New Pal refuses named, opens nothing.
        ui.intent = Some(Intent::NewPal);
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        assert!(!ui.create_open);
        // Online opens a fresh form with seeded presets.
        ui.intent = Some(Intent::NewPal);
        assert_eq!(ui.take_intent(Link::Online), None);
        assert!(ui.create_open);
        assert_eq!(ui.presets.len(), 5);
        // Create with no name/model: attempted, no call.
        ui.submit_create();
        assert!(ui.create.attempted);
        assert!(ui.outbox.is_empty());
        // Name + explicit model queues pals.create.
        ui.create.name = rune::TextEdit::new("Nova");
        ui.create.model = crate::pals_rpc::PalModel {
            provider: Some(crate::pals_rpc::ProviderInstance {
                kind: "claude-code".into(),
                instance: "default".into(),
            }),
            model: Some("claude-sonnet-4-5".into()),
            effort: None,
        };
        ui.submit_create();
        assert!(ui.create.busy);
        // Spoken name pinned at press (v1 creatingName).
        assert_eq!(ui.create.creating_name.as_deref(), Some("Nova"));
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(ui.outbox[0].method(), "pals.create");
        let params = ui.outbox[0].params();
        assert_eq!(params["name"], "Nova");
        assert_eq!(
            params["capabilities"]["model"]["model"],
            "claude-sonnet-4-5"
        );
        assert_eq!(params["capabilities"]["memory"], true);
        // Refusal keeps the dialog + fields, names error.
        let action = ui.outbox.remove(0);
        assert_eq!(ui.apply(&action, Err("name taken".into())), None);
        assert!(ui.create_open);
        assert_eq!(ui.create.error, "name taken");
        assert_eq!(ui.create.name.text, "Nova");
        // Success folds the Pal, closes, queues open.
        ui.submit_create();
        let action = ui.outbox.remove(0);
        assert_eq!(ui.apply(&action, Ok(pal_answer("nova", "active"))), None);
        assert!(!ui.create_open);
        assert!(ui.pals.iter().any(|pal| pal.id == "nova"));
        assert_eq!(
            ui.outbox,
            [PalAction::Open {
                pal_id: "nova".into()
            }]
        );
    }

    #[test]
    fn create_with_image_sets_avatar_then_opens() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::NewPal);
        ui.take_intent(Link::Online);
        ui.create.name = rune::TextEdit::new("Nova");
        ui.create.model = crate::pals_rpc::PalModel {
            provider: Some(crate::pals_rpc::ProviderInstance {
                kind: "codex".into(),
                instance: "default".into(),
            }),
            model: Some("m".into()),
            effort: None,
        };
        ui.create.image = Some(crate::pals_create::PickedImage {
            mime: "image/png".into(),
            data_base64: "aGk=".into(),
            preview: None,
            name: "momo.png".into(),
        });
        ui.submit_create();
        let action = ui.outbox.remove(0);
        ui.apply(&action, Ok(pal_answer("nova", "active")));
        // Avatar set first (expected_version from create),
        // dialog stays until it settles.
        assert!(ui.create_open);
        assert_eq!(ui.outbox[0].method(), "pals.avatar.set");
        assert_eq!(ui.outbox[0].params()["expected_version"], 1);
        let action = ui.outbox.remove(0);
        // Failure named, Pal still opens.
        let effect = ui.apply(&action, Err("too big".into()));
        assert!(matches!(effect, Some(Effect::Notice(_))));
        assert!(!ui.create_open);
        assert_eq!(
            ui.outbox,
            [PalAction::Open {
                pal_id: "nova".into()
            }]
        );
    }

    #[test]
    fn onboarding_finish_updates_opens_and_lands_chat_apps() {
        let mut ui = PalsUi::seeded();
        ui.open_onboarding();
        // Seeded Riri carries an explicit model, so
        // finish queues pals.update at her version.
        ui.submit_onboarding(On::Yes);
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(ui.outbox[0].method(), "pals.update");
        let params = ui.outbox[0].params();
        assert_eq!(params["pal_id"], "riri");
        assert_eq!(params["expected_version"], 3);
        assert_eq!(params["name"], "Riri");
        assert_eq!(
            params["user_context"],
            "Works on Koko. In Japan for now; home base is Jakarta."
        );
        assert_eq!(params["capabilities"]["model"]["model"], "grok-4");
        // Refusal keeps the dialog + fields, names it
        // in v1 `problemSentence` shape (action "save
        // your Pal setup"), not the raw daemon words.
        let action = ui.outbox.remove(0);
        assert_eq!(ui.apply(&action, Err("version moved".into())), None);
        let form = ui.onboarding.as_deref().expect("still open");
        assert!(!form.busy);
        assert_eq!(
            form.error,
            "Couldn\u{2019}t save your Pal setup. version moved."
        );
        // Success closes, queues open, remembers the
        // chat-apps landing for the open settle.
        ui.submit_onboarding(On::Yes);
        let action = ui.outbox.remove(0);
        assert_eq!(ui.apply(&action, Ok(pal_answer("riri", "active"))), None);
        assert!(ui.onboarding.is_none());
        assert_eq!(ui.onboarding_apps.as_deref(), Some("riri"));
        assert_eq!(
            ui.outbox,
            [PalAction::Open {
                pal_id: "riri".into()
            }]
        );
        let action = ui.outbox.remove(0);
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({
                "pal": pal_answer("riri", "active"),
                "thread_id": "thread-riri"
            })),
        );
        assert_eq!(
            effect,
            Some(Effect::OpenThreadChatApps {
                pal_id: "riri".into(),
                thread_id: "thread-riri".into()
            })
        );
        assert!(ui.onboarding_apps.is_none());
    }

    #[test]
    fn onboarding_preset_finish_creates_sets_portrait_opens() {
        let mut ui = PalsUi::seeded();
        ui.open_onboarding();
        ui.pick_onboarding(crate::pals_onboarding::Choice::Preset("reviewer".into()));
        // No explicit model: v1 error line, no call.
        ui.submit_onboarding(On::No);
        assert!(ui.outbox.is_empty());
        assert_eq!(
            ui.onboarding.as_deref().expect("open").error,
            "Choose a model for Reviewer before finishing."
        );
        if let Some(form) = &mut ui.onboarding {
            form.model = crate::pals_rpc::PalModel {
                provider: Some(crate::pals_rpc::ProviderInstance {
                    kind: "codex".into(),
                    instance: "default".into(),
                }),
                model: Some("m".into()),
                effort: None,
            };
            form.memory = false;
        }
        ui.submit_onboarding(On::No);
        assert_eq!(ui.outbox[0].method(), "pals.create");
        let params = ui.outbox[0].params();
        assert_eq!(params["name"], "Reviewer");
        assert_eq!(params["hue"], 210);
        assert_eq!(params["capabilities"]["memory"], false);
        assert_eq!(params["capabilities"]["tasks"], true);
        let action = ui.outbox.remove(0);
        assert_eq!(
            ui.apply(&action, Ok(pal_answer("reviewer-pal", "active"))),
            None
        );
        // Bundled portrait uploads before the open.
        assert!(ui.onboarding.is_some());
        assert_eq!(ui.outbox[0].method(), "pals.avatar.set");
        assert_eq!(ui.outbox[0].params()["pal_id"], "reviewer-pal");
        let action = ui.outbox.remove(0);
        assert_eq!(
            ui.apply(&action, Ok(pal_answer("reviewer-pal", "active"))),
            None
        );
        assert!(ui.onboarding.is_none());
        assert_eq!(
            ui.outbox,
            [PalAction::Open {
                pal_id: "reviewer-pal".into()
            }]
        );
    }

    // Pals onboarding choice/pick rules (v1
    // `Onboarding.tsx` choices/pickChoice).
    use crate::pals_onboarding::{
        Choice as OnboardingChoice, Form as OnboardingForm, choices as onboarding_choices,
    };
    use crate::pals_rpc::{PalAvatar, PalProfile, PalStatus};

    fn onboarding_pal(id: &str, name: &str) -> crate::pals_rpc::Pal {
        crate::pals_rpc::Pal {
            id: id.to_owned(),
            heartbeat: None,
            profile: PalProfile {
                name: name.to_owned(),
                user_context: format!("about {name}"),
                capabilities: crate::pals_rpc::PalCapabilities {
                    memory: false,
                    ..crate::pals_rpc::PalCapabilities::default()
                },
                ..PalProfile::default()
            },
            version: 2,
            status: PalStatus::Active,
            built_in: id == "riri",
            hidden: false,
            pinned: false,
            canonical_thread_id: None,
            thread_ids: Vec::new(),
            review_thread_id: None,
            home_dir: String::new(),
            attention: None,
            created_at: String::new(),
            updated_at: String::new(),
            last_activity_at: None,
        }
    }

    fn onboarding_preset(id: &str, name: &str) -> crate::pals_rpc::PalPreset {
        crate::pals_rpc::PalPreset {
            id: id.to_owned(),
            name: name.to_owned(),
            description: format!("{name} desc"),
            avatar: PalAvatar::Preset { id: id.to_owned() },
            hue: Some(160),
            soul: "soul".to_owned(),
        }
    }

    #[test]
    fn choices_are_pals_first_then_non_duplicate_presets() {
        let details = vec![onboarding_pal("riri", "Riri")];
        let presets = vec![
            onboarding_preset("riri", "Riri"),
            onboarding_preset("reviewer", "Reviewer"),
            onboarding_preset("researcher", "Researcher"),
            onboarding_preset("writer", "Writing partner"),
        ];
        assert_eq!(
            onboarding_choices(&details, &presets),
            vec![
                OnboardingChoice::Pal("riri".to_owned()),
                OnboardingChoice::Preset("reviewer".to_owned()),
                OnboardingChoice::Preset("researcher".to_owned()),
            ]
        );
        // Three Pals fill the row; no presets offered.
        let details = vec![
            onboarding_pal("a", "A"),
            onboarding_pal("b", "B"),
            onboarding_pal("c", "C"),
            onboarding_pal("d", "D"),
        ];
        assert_eq!(onboarding_choices(&details, &presets).len(), 3);
        assert!(onboarding_choices(&[], &[]).is_empty());
    }

    #[test]
    fn pick_seeds_like_v1_and_preset_keeps_about() {
        let details = vec![onboarding_pal("riri", "Riri")];
        let presets = vec![onboarding_preset("reviewer", "Reviewer")];
        let mut form = OnboardingForm::open(&details, &presets);
        assert_eq!(
            form.selected,
            Some(OnboardingChoice::Pal("riri".to_owned()))
        );
        assert_eq!(form.name.text, "Riri");
        assert_eq!(form.about.text, "about Riri");
        assert!(!form.memory);
        form.pick(
            &details,
            &presets,
            OnboardingChoice::Preset("reviewer".to_owned()),
        );
        assert_eq!(form.name.text, "Reviewer");
        assert_eq!(form.about.text, "about Riri");
        assert!(form.memory && form.tasks && form.automations && form.own_skills);
        assert_eq!(form.display_name(&details, &presets), "Reviewer");
        form.name = TextEdit::new("  ");
        assert_eq!(form.display_name(&details, &presets), "Reviewer");
        form.name = TextEdit::new(" Mine ");
        assert_eq!(form.display_name(&details, &presets), "Mine");
    }

    #[test]
    fn unsupported_paints_nothing() {
        let ui = PalsUi::default();
        assert_eq!(ui.supported, None);
        assert!(ui.ordered().is_empty());
        assert_eq!(section_height(&ui), 0.0);
        let empty = PalsUi {
            supported: Some(true),
            groups_supported: Some(true),
            ..PalsUi::default()
        };
        assert_eq!(section_height(&empty), 64.0, "header + No Pals yet");
    }
    #[test]
    fn chat_identity_marks_and_status_line_follow_v1() {
        let mut ui = PalsUi::seeded_chat();
        assert_eq!(
            ui.pal_for_thread("seed-thread").map(|pal| pal.id.as_str()),
            Some("riri")
        );
        assert!(ui.pal_for_thread("").is_none());
        assert!(ui.pal_thread_ids().contains(&"seed-thread".to_owned()));
        let riri = ui.pals.iter_mut().find(|pal| pal.id == "riri").unwrap();
        // palMark precedence: waiting > error > working
        // > unread > paused.
        riri.status = PalStatus::Paused;
        assert_eq!(
            riri.effective_mark(LiveState {
                unread: true,
                ..LiveState::default()
            }),
            Mark::Unread
        );
        assert_eq!(
            riri.effective_mark(LiveState {
                working: true,
                unread: true,
                ..LiveState::default()
            }),
            Mark::Working
        );
        riri.has_attention = true;
        riri.attention_message = "Quota hit".into();
        assert_eq!(
            riri.effective_mark(LiveState {
                working: true,
                ..LiveState::default()
            }),
            Mark::Error
        );
        assert_eq!(riri.status_line(Mark::Error), "Quota hit");
        riri.attention_blocked = true;
        assert_eq!(riri.effective_mark(LiveState::default()), Mark::Waiting);
        assert_eq!(riri.status_line(Mark::Waiting), "Waiting for you");
        riri.has_attention = false;
        riri.attention_blocked = false;
        riri.status = PalStatus::Archived;
        assert_eq!(riri.status_line(Mark::None), "Archived");
    }

    #[test]
    fn open_puts_pal_and_model_gate_folds() {
        let mut ui = PalsUi {
            intent: Some(Intent::OpenPal("riri".into())),
            ..PalsUi::default()
        };
        ui.take_intent(Link::Online);
        let action = ui.outbox[0].clone();
        // No explicit model: computer default, no gate.
        let mut answer = pal_answer("riri", "active");
        answer["canonical_thread_id"] = serde_json::json!("thread-9");
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({ "pal": answer, "thread_id": "thread-9" })),
        );
        assert!(matches!(effect, Some(Effect::OpenThread { .. })));
        let pal = ui.pal_for_thread("thread-9").expect("pal owns thread");
        assert!(!pal.model_ready);
        assert_eq!(pal.model_label, "No model");
        // A later list with an explicit model flips the
        // gate and arms the welcome, draft preserved.
        ui.pals[0].draft = "half typed".into();
        let mut listed = pal_answer("riri", "active");
        listed["canonical_thread_id"] = serde_json::json!("thread-9");
        listed["profile"]["capabilities"] = serde_json::json!({
            "model": { "provider": { "kind": "claude-code", "instance": "default" },
                       "model": "claude-sonnet", "effort": "high" }
        });
        ui.apply(
            &PalAction::List,
            Ok(serde_json::json!({ "pals": [listed] })),
        );
        assert!(ui.pals[0].model_ready);
        assert_eq!(ui.pals[0].draft, "half typed");
        assert_eq!(
            ui.welcome,
            Some(("riri".into(), "claude-sonnet \u{b7} high".into()))
        );
        assert_eq!(ui.pals[0].starter_prompts()[0], "Introduce yourself, Riri");
    }

    #[test]
    fn lifecycle_settle_folds_and_restart_toasts() {
        let mut ui = PalsUi::seeded_chat();
        let pause = PalAction::Lifecycle {
            pal_id: "riri".into(),
            action: PalLifecycleAction::Pause,
        };
        assert_eq!(ui.apply(&pause, Ok(pal_answer("riri", "paused"))), None);
        assert_eq!(ui.pals[0].status, PalStatus::Paused);
        assert_eq!(ui.pals[0].mark, Mark::Paused);
        let restart = PalAction::Lifecycle {
            pal_id: "riri".into(),
            action: PalLifecycleAction::Restart,
        };
        assert_eq!(
            ui.apply(&restart, Ok(pal_answer("riri", "active"))),
            Some(Effect::Notice("Restarted Riri".into()))
        );
    }

    #[test]
    fn activity_phrase_categories_and_determinism() {
        assert_eq!(activity_phrase(Mark::None, "", "riri", 0), None);
        let working = activity_phrase(Mark::Working, "", "riri", 0);
        assert_eq!(working, activity_phrase(Mark::Working, "", "riri", 0));
        assert_ne!(working, activity_phrase(Mark::Working, "", "riri", 1));
        assert!(
            phrases("searching")
                .contains(&activity_phrase(Mark::Working, "Grep", "riri", 0).unwrap())
        );
        assert!(
            phrases("waiting")
                .contains(&activity_phrase(Mark::Waiting, "Grep", "riri", 0).unwrap())
        );
        // v1 browsing arm wins over the searching "read"
        // substring, but only on a `_`-bounded segment.
        assert!(phrases("browsing").contains(
            &activity_phrase(Mark::Working, "mcp__koko__koko_browser_read", "riri", 0).unwrap()
        ));
        assert!(
            phrases("searching").contains(
                &activity_phrase(Mark::Working, "xkoko_browser_read", "riri", 0).unwrap()
            )
        );
        assert!(
            phrases("compacting")
                .contains(&activity_phrase(Mark::Working, "summarize_thread", "riri", 0).unwrap())
        );
        let mut ui = PalsUi::seeded_chat();
        let pal = &mut ui.pals[0];
        pal.attention_message = "Needs a key".into();
        assert_eq!(
            smart_status(pal, Mark::Error, "", 0).as_deref(),
            Some("Needs a key")
        );
        assert_eq!(
            smart_status(pal, Mark::Paused, "", 0).as_deref(),
            Some("Paused")
        );
        assert_eq!(smart_status(pal, Mark::None, "", 0), None);
    }

    fn desk_row(
        id: &str,
        parent: Option<&str>,
        kind: &str,
        status: &str,
    ) -> crate::daemon::ThreadRow {
        let delegation = matches!(kind, "delegated" | "both");
        let subagent = matches!(kind, "subagent" | "both");
        crate::daemon::ThreadRow {
            id: id.to_owned(),
            project_id: crate::daemon::FREE_CHAT_PROJECT_ID.to_owned(),
            title: id.to_owned(),
            pinned: false,
            failed: false,
            pending: status == "awaiting-approval",
            running: status == "running",
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            snooze_woke_at: None,
            cwd: String::new(),
            model: String::new(),
            archived: status == "archived",
            child: delegation || subagent,
            parent_thread_id: parent.map(str::to_owned),
            delegation,
            subagent,
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            last_seen_at: None,
            origin: None,
            worktree_branch: None,
            worktree_path: None,
            updated_at: String::new(),
            provider_kind: "claude-code".to_owned(),
            provider_instance: String::new(),
            interaction_mode: String::new(),
            problem: None,
            comparison_group_id: None,
            created_at: String::new(),
            child_started_at: String::new(),
            child_status: String::new(),
            child_completed_at: String::new(),
            inbound: false,
            last_seq: 0,
            group_members: false,
            tags: Vec::new(),
            recap: None,
            next_turn_label: None,
            coordinator_project_id: None,
            delegation_task_id: None,
            keep_out_of_older: false,
            older_at: String::new(),
            branch: None,
        }
    }

    #[test]
    fn desk_merges_fetched_and_live_with_v1_filter() {
        let mut ui = PalsUi::default();
        // Fetched children: delegated running, native
        // subagent running (hidden), delegated idle.
        ui.apply_desk(
            "pal-thread",
            Ok(vec![
                desk_row("a", Some("pal-thread"), "delegated", "running"),
                desk_row("sub", Some("pal-thread"), "subagent", "running"),
                desk_row("idle", Some("pal-thread"), "delegated", "idle"),
                desk_row("both", Some("pal-thread"), "both", "running"),
            ]),
        );
        let ids: Vec<String> = ui
            .desk_active("pal-thread")
            .iter()
            .map(|task| task.id.clone())
            .collect();
        assert_eq!(ids, ["a", "both"], "delegated subagent still shows");
        // Live feed replaces a fetched copy in place
        // (a finished, both now waiting) and appends a
        // live-only child; other parents never leak in.
        ui.desk_expanded = true;
        ui.fold_desk_live(&[
            desk_row("a", Some("pal-thread"), "delegated", "idle"),
            desk_row("both", Some("pal-thread"), "both", "awaiting-approval"),
            desk_row("live", Some("pal-thread"), "delegated", "running"),
            desk_row("other", Some("elsewhere"), "delegated", "running"),
        ]);
        let active = ui.desk_active("pal-thread");
        let ids: Vec<&str> = active.iter().map(|task| task.id.as_str()).collect();
        assert_eq!(ids, ["both", "live"]);
        assert!(active[0].waiting);
        assert_eq!(
            desk_summary(&active),
            "2 background tasks \u{b7} 1 needs approval"
        );
        assert_eq!(desk_summary(&active[1..]), "1 background task running");
        assert_eq!(
            desk_summary(&active[..1]),
            "1 background task \u{b7} needs approval"
        );
        // Everything settles: list collapses (v1).
        ui.fold_desk_live(&[desk_row("both", Some("pal-thread"), "both", "idle")]);
        ui.apply_desk("pal-thread", Ok(Vec::new()));
        assert!(ui.desk_active("pal-thread").is_empty());
        assert!(!ui.desk_expanded);
    }

    #[test]
    fn desk_read_staleness_and_row_press() {
        let mut ui = PalsUi::default();
        assert!(ui.desk_want("pal-thread", 100.0));
        assert!(!ui.desk_want("pal-thread", 100.0), "one in flight");
        // Failure is silent and keeps the last rows.
        ui.apply_desk("pal-thread", Err("boom".into()));
        assert!(!ui.desk_in_flight);
        ui.apply_desk("pal-thread", Ok(Vec::new()));
        assert!(!ui.desk_want("pal-thread", 104.9), "fresh copy");
        assert!(ui.desk_want("pal-thread", 105.0), "5s stale (v1)");
        ui.apply_desk("pal-thread", Ok(Vec::new()));
        assert!(ui.desk_want("other-thread", 105.1), "new parent reads");
        // Row press: offline refuses named, online opens.
        ui.intent = Some(Intent::OpenDeskThread("a".into()));
        assert!(matches!(
            ui.take_intent(Link::Offline),
            Some(Effect::Notice(_))
        ));
        ui.intent = Some(Intent::OpenDeskThread("a".into()));
        assert_eq!(
            ui.take_intent(Link::Online),
            Some(Effect::OpenDeskThread {
                thread_id: "a".into()
            })
        );
    }

    #[test]
    fn transfer_export_inspect_install_and_move_settle() {
        let mut ui = PalsUi::seeded_remote();
        ui.selected_computer = None;
        // Export dialog queues with both choices off by
        // default; the answer waits for the save panel.
        ui.ask_export("riri", None);
        ui.submit_export();
        assert_eq!(
            ui.outbox.last().map(PalAction::method),
            Some("pals.packages.export")
        );
        assert_eq!(
            ui.outbox.last().unwrap().params(),
            serde_json::json!({
                "pal_id": "riri",
                "include_memory": false,
                "include_user_context": false
            })
        );
        let action = ui.outbox.pop().unwrap();
        let summary = serde_json::json!({
            "package_id": "pal-riri", "package_version": "1.0.0",
            "format_version": 1, "name": "Riri",
            "capabilities": {}, "file_count": 1, "content_bytes": 10
        });
        assert_eq!(
            ui.apply(
                &action,
                Ok(serde_json::json!({
                    "file_name": "riri.kokopal", "package": "{}",
                    "summary": summary, "gaps": []
                })),
            ),
            None
        );
        let save = ui.transfer.pending_save.take().unwrap();
        assert_eq!(save.file_name, "riri.kokopal");
        assert_eq!(save.pal_name, "Riri");
        ui.transfer.dialog = None;

        // Inspect answer opens the sheet; install queues
        // on the target computer and opens the new Pal.
        ui.transfer.inspecting = Some(("{}".into(), None));
        let inspect = PalAction::PackagesInspect {
            package: "{}".into(),
        };
        assert_eq!(ui.apply(&inspect, Ok(summary)), None);
        assert!(matches!(
            ui.transfer.dialog,
            Some(TransferDialog::Inspect { .. })
        ));
        ui.submit_install();
        assert_eq!(
            ui.outbox.last().map(PalAction::method),
            Some("pals.packages.install")
        );
        let action = ui.outbox.pop().unwrap();
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({
                "pal": pal_answer("scout2", "active"),
                "routines_added": 1,
                "welcome": "Hi.",
                "gaps": []
            })),
        );
        assert!(
            matches!(effect, Some(Effect::Notice(words)) if words.contains("Installed Riri") && words.contains("routine is off"))
        );
        assert!(ui.transfer.dialog.is_none());
        assert_eq!(ui.outbox.last().map(PalAction::method), Some("pals.open"));

        // Move queues expected_version from the detail
        // and selects the target computer on settle.
        ui.outbox.clear();
        ui.ask_move("riri", None);
        ui.submit_move("m-studio", "Studio");
        let action = ui.outbox.pop().unwrap();
        assert_eq!(action.method(), "pals.move");
        assert_eq!(
            action.params(),
            serde_json::json!({
                "pal_id": "riri",
                "machine_id": "m-studio",
                "expected_version": 3
            })
        );
        let effect = ui.apply(
            &action,
            Ok(serde_json::json!({
                "machine_id": "m-studio", "machine_name": "Studio",
                "pal_id": "riri", "thread_id": "thread-9",
                "carried_messages": 2, "gaps": []
            })),
        );
        assert_eq!(
            effect,
            Some(Effect::OpenRemoteThread {
                machine_id: "m-studio".into(),
                pal_id: "riri".into(),
                thread_id: "thread-9".into()
            })
        );
        assert_eq!(ui.selected_computer.as_deref(), Some("m-studio"));

        // A refusal keeps its dialog open with the line.
        ui.ask_export("riri", None);
        ui.submit_export();
        let action = ui.outbox.pop().unwrap();
        assert_eq!(ui.apply(&action, Err("nope".into())), None);
        assert!(matches!(
            &ui.transfer.dialog,
            Some(TransferDialog::Export { busy: false, error: Some(words), .. }) if words == "nope"
        ));
    }

    #[test]
    fn remote_feed_sync_choices_and_list_fold() {
        let mut ui = PalsUi::seeded();
        let machines = vec![
            ("m-local".to_owned(), "This Mac".to_owned(), true, true),
            ("m-studio".to_owned(), "Studio".to_owned(), true, false),
            ("m-laptop".to_owned(), "Laptop".to_owned(), false, false),
        ];
        ui.sync_computers(&machines);
        // Only the online remote is read, once.
        assert_eq!(ui.remote_outbox.len(), 1);
        assert_eq!(ui.remote_outbox[0].0, "m-studio");
        ui.sync_computers(&machines);
        assert_eq!(ui.remote_outbox.len(), 1);
        assert_eq!(ui.local_name(), "This Mac");
        // Unread remote publishes nothing: no filter yet.
        assert!(!crate::pals_transfer::show_computer_filter(&ui.choices()));

        let action = ui.remote_outbox.pop().unwrap().1;
        let mut nova = pal_answer("nova", "active");
        nova["profile"]["name"] = serde_json::json!("Nova");
        nova["attention"] = serde_json::json!({
            "reason": "blocked", "message": "Sign in",
            "at": "2026-12-26T00:00:00Z"
        });
        assert_eq!(
            ui.apply_remote(
                "m-studio",
                &action,
                Ok(serde_json::json!({ "pals": [nova] })),
            ),
            None
        );
        let choices = ui.choices();
        assert!(crate::pals_transfer::show_computer_filter(&choices));
        assert_eq!(choices[1].count, 1);
        assert!(choices[1].waiting);

        // Selecting Studio targets New Pal + Import there.
        ui.selected_computer = Some("m-studio".into());
        ui.intent = Some(Intent::ImportPal);
        assert_eq!(
            ui.take_intent(Link::Online),
            Some(Effect::ImportPal {
                machine_id: Some("m-studio".into())
            })
        );
        ui.intent = Some(Intent::NewPal);
        assert_eq!(ui.take_intent(Link::Online), None);
        assert_eq!(ui.create_machine.as_deref(), Some("m-studio"));
        // The dialog title names the target computer.
        assert_eq!(ui.create_title(), "New Pal on Studio");

        // Studio going offline drops it and the selection.
        let machines = vec![
            ("m-local".to_owned(), "This Mac".to_owned(), true, true),
            ("m-studio".to_owned(), "Studio".to_owned(), false, false),
        ];
        ui.sync_computers(&machines);
        assert!(ui.remotes.is_empty());
        assert_eq!(ui.selected_computer, None);
    }

    #[test]
    fn card_menu_items_match_v1_and_pick_queues() {
        let mut ui = PalsUi::seeded();
        let scout = ui
            .pals
            .iter()
            .find(|pal| pal.id == "scout")
            .unwrap()
            .clone();
        assert_eq!(
            ui.menu_items(&scout),
            [
                MenuItem::Open,
                MenuItem::MoveUp,
                MenuItem::MoveDown,
                MenuItem::Pin,
                MenuItem::Hide,
                MenuItem::Duplicate,
                MenuItem::Settings,
                MenuItem::Export,
                MenuItem::Delete,
            ]
        );
        // Built-in Pals never duplicate (v1).
        let mut built_in = scout;
        built_in.built_in = true;
        assert!(!ui.menu_items(&built_in).contains(&MenuItem::Duplicate));
        // Move ends disable (v1 reorder actions).
        assert!(!ui.menu_enabled("riri", MenuItem::MoveUp));
        assert!(ui.menu_enabled("riri", MenuItem::MoveDown));
        assert!(!ui.menu_enabled("ivy", MenuItem::MoveDown));
        // Pin pick queues set_flags with the flipped
        // value and closes the menu.
        ui.open_card_menu("scout".into(), 10.0, 20.0);
        ui.pick_menu_item("scout", MenuItem::Pin);
        assert!(ui.card_menu.is_none());
        assert_eq!(
            ui.outbox,
            [PalAction::SetFlags {
                pal_id: "scout".into(),
                hidden: None,
                pinned: Some(false),
            }]
        );
        ui.outbox.clear();
        ui.pick_menu_item("scout", MenuItem::Hide);
        assert_eq!(
            ui.outbox,
            [PalAction::SetFlags {
                pal_id: "scout".into(),
                hidden: Some(true),
                pinned: None,
            }]
        );
        ui.outbox.clear();
        ui.pick_menu_item("scout", MenuItem::Duplicate);
        assert_eq!(
            ui.outbox,
            [PalAction::Duplicate {
                pal_id: "scout".into()
            }]
        );
        // Duplicate settle puts the copy and toasts.
        let action = ui.outbox[0].clone();
        let effect = ui.apply(&action, Ok(pal_answer("scout-copy", "active")));
        assert_eq!(effect, Some(Effect::Notice("Made Riri".into())));
        assert!(ui.pals.iter().any(|pal| pal.id == "scout-copy"));
    }

    #[test]
    fn move_step_reorders_and_order_file_round_trips() {
        let mut ui = PalsUi::seeded();
        ui.pick_menu_item("scout", MenuItem::MoveUp);
        let ids: Vec<&str> = ui.ordered().iter().map(|pal| pal.id.as_str()).collect();
        assert_eq!(ids, ["scout", "riri", "rhea", "milo", "juno", "ivy"]);
        // Stepping past the end is a no-op (v1 clamp).
        ui.pick_menu_item("scout", MenuItem::MoveUp);
        let ids: Vec<&str> = ui.ordered().iter().map(|pal| pal.id.as_str()).collect();
        assert_eq!(ids[0], "scout");
        // New Pals append after saved ids (orderPals).
        ui.order = vec!["ivy".into(), "gone".into()];
        let ids: Vec<&str> = ui.ordered().iter().map(|pal| pal.id.as_str()).collect();
        assert_eq!(ids, ["ivy", "riri", "scout", "rhea", "milo", "juno"]);
        // File shape round-trips; torn reads empty.
        let dir = std::env::temp_dir().join(format!("pals-order-test-{}", std::process::id()));
        let path = dir.join("pals-order.json");
        save_order(&path, &ui.order);
        assert_eq!(load_order(&path), ui.order);
        std::fs::write(&path, "not json").unwrap();
        assert!(load_order(&path).is_empty());
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn card_drag_reorders_like_v1_pal_reorder() {
        // v1 palOrder.test movePalInOrder cases.
        let ids: Vec<String> = ["a", "b", "c", "d"]
            .iter()
            .map(|id| id.to_string())
            .collect();
        assert_eq!(move_in_order(&ids, "a", 2), ["b", "c", "a", "d"]);
        assert_eq!(move_in_order(&ids, "d", 0), ["d", "a", "b", "c"]);
        assert_eq!(move_in_order(&ids, "b", 99), ["a", "c", "d", "b"]);
        assert_eq!(move_in_order(&ids, "b", -5), ["b", "a", "c", "d"]);
        assert_eq!(move_in_order(&ids, "gone", 1), ids);
        // v1 gridTargetIndex: hit slot first, nearest
        // centre in the gaps (our slot geometry).
        let (x1, y1) = card_slot(1);
        assert_eq!(grid_target_index(6, x1 + 20.0, y1 + 20.0), 1);
        let (x4, y4) = card_slot(4);
        assert_eq!(grid_target_index(6, x4 + 20.0, y4 + 20.0), 4);
        // Gap between rows near column 0 snaps down.
        let (x0, y0) = card_slot(0);
        assert_eq!(grid_target_index(6, x0 + 27.0, y0 + 72.0), 4);

        // Full gesture: under threshold is a click,
        // past it lifts, drop commits + eats the press.
        let mut ui = PalsUi::seeded();
        ui.begin_card_drag("scout", CARD_LIMIT);
        let (sx, sy) = card_slot(1);
        assert!(!ui.track_card_drag(3.0, 2.0, sx + 20.0, sy + 20.0));
        ui.end_card_drag(DragEnd::Commit);
        assert!(!ui.consume_card_press("scout"));
        assert_eq!(ui.ordered()[1].id, "scout");

        ui.begin_card_drag("scout", CARD_LIMIT);
        let (tx, ty) = card_slot(3);
        assert!(ui.track_card_drag(120.0, 4.0, tx + 20.0, ty + 20.0));
        ui.end_card_drag(DragEnd::Commit);
        let ids: Vec<&str> = ui.ordered().iter().map(|pal| pal.id.as_str()).collect();
        assert_eq!(ids, ["riri", "rhea", "milo", "scout", "juno", "ivy"]);
        assert!(ui.consume_card_press("scout"));
        assert!(!ui.consume_card_press("scout"));

        // Cancel (Escape) keeps the order, still eats
        // the release press (v1 release(false)).
        ui.begin_card_drag("scout", CARD_LIMIT);
        let (tx, ty) = card_slot(0);
        assert!(ui.track_card_drag(-180.0, 0.0, tx + 20.0, ty + 20.0));
        ui.end_card_drag(DragEnd::Cancel);
        assert_eq!(ui.ordered()[3].id, "scout");
        assert!(ui.consume_card_press("scout"));

        // Offscreen saved ids stay as a tail on drop
        // (v1 commitMovePal); a lone card never drags.
        ui.order.push("gone".into());
        ui.begin_card_drag("ivy", CARD_LIMIT);
        let (tx, ty) = card_slot(0);
        assert!(ui.track_card_drag(-300.0, 0.0, tx + 20.0, ty + 20.0));
        ui.end_card_drag(DragEnd::Commit);
        assert_eq!(ui.order.first().map(String::as_str), Some("ivy"));
        assert_eq!(ui.order.last().map(String::as_str), Some("gone"));
    }

    #[test]
    fn sections_fold_independently_and_persist() {
        // v1 SectionToggle.test: independent folds.
        let mut ui = PalsUi::seeded();
        ui.toggle_pals_section();
        assert!(ui.pals_collapsed && !ui.groups_collapsed);
        ui.toggle_groups_section();
        ui.toggle_pals_section();
        assert!(!ui.pals_collapsed && ui.groups_collapsed);
        // File shape round-trips; torn reads open.
        let dir = std::env::temp_dir().join(format!("pal-sections-test-{}", std::process::id()));
        let path = dir.join("pal-sections.json");
        save_sections(&path, (true, false));
        assert_eq!(load_sections(&path), (true, false));
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(load_sections(&path), (false, false));
        drop(std::fs::remove_dir_all(&dir));
        // Folded height: headers only, groups area
        // stays up while Pals fold.
        let open = section_height(&PalsUi::seeded());
        let mut folded = PalsUi::seeded();
        folded.pals_collapsed = true;
        let pals_folded = section_height(&folded);
        assert!(pals_folded < open);
        assert_eq!(pals_folded, 6.0 + 28.0 + 2.0 + 4.0 + 24.0 + 30.0);
        folded.groups_collapsed = true;
        assert_eq!(section_height(&folded), pals_folded - 30.0);
    }

    #[test]
    fn folded_mark_precedence() {
        // v1 usePalsMark: waiting > problem > work >
        // unread; paused never folds into the summary.
        assert_eq!(folded_mark([Mark::Working, Mark::Error]), Mark::Error);
        assert_eq!(
            folded_mark([Mark::Error, Mark::Waiting, Mark::Working]),
            Mark::Waiting
        );
        assert_eq!(folded_mark([Mark::Paused, Mark::Unread]), Mark::Unread);
        assert_eq!(folded_mark([Mark::Paused, Mark::None]), Mark::None);
    }

    #[test]
    fn heartbeat_suggestion_marks_active_pal_unread() {
        // v1 usePalMark/usePalsMark: a waiting heartbeat
        // message is unread on an active Pal, below
        // working; a paused Pal keeps its paused mark.
        let mut ui = PalsUi::seeded();
        let pal = &mut ui.pals[0];
        pal.heartbeat = Some(PalHeartbeat {
            message: Some(HeartbeatMessage {
                id: "hb-1".into(),
                thread_id: "thread-riri".into(),
                at: "2026-12-26T08:00:00Z".into(),
                text: "Pick one task.".into(),
                reason: "A saved idea was due".into(),
            }),
            ..PalHeartbeat::default()
        });
        assert_eq!(pal.effective_mark(LiveState::default()), Mark::Unread);
        assert_eq!(
            pal.effective_mark(LiveState {
                working: true,
                ..LiveState::default()
            }),
            Mark::Working
        );
        pal.status = PalStatus::Paused;
        assert_eq!(pal.effective_mark(LiveState::default()), Mark::Paused);
    }

    #[test]
    fn delete_dialog_asks_confirms_and_refusal_stays() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::DeletePal("scout".into()));
        assert_eq!(ui.take_intent(Link::Offline), None);
        let form = ui.deleting.as_ref().unwrap();
        assert_eq!(form.name, "Scout");
        assert!(form.keep_threads);
        ui.submit_delete();
        ui.submit_delete();
        assert_eq!(
            ui.outbox,
            [PalAction::Delete {
                pal_id: "scout".into(),
                keep_threads: true,
            }]
        );
        // Refusal keeps the dialog with the line.
        let action = ui.outbox[0].clone();
        assert_eq!(ui.apply(&action, Err("daemon busy".into())), None);
        let form = ui.deleting.as_ref().unwrap();
        assert!(!form.busy);
        assert_eq!(form.error.as_deref(), Some("daemon busy"));
        // Success drops the Pal, closes, toasts.
        ui.submit_delete();
        let action = ui.outbox[1].clone();
        let effect = ui.apply(&action, Ok(serde_json::json!({})));
        assert_eq!(effect, Some(Effect::Notice("Deleted Scout".into())));
        assert!(ui.deleting.is_none());
        assert!(!ui.pals.iter().any(|pal| pal.id == "scout"));
    }

    #[test]
    fn group_menu_picks_and_delete_settles() {
        let mut ui = PalsUi::seeded();
        // Settings pick opens the group with its
        // settings sheet seeded from the held group.
        ui.open_group_menu("group-release".into(), 6.0, 100.0);
        ui.pick_group_menu_item("group-release", GroupMenuItem::Settings);
        assert!(ui.group_menu.is_none());
        assert_eq!(
            ui.take_intent(Link::Online),
            Some(Effect::OpenGroupSettings {
                group_id: "group-release".into()
            })
        );
        assert_eq!(ui.open_group.as_deref(), Some("group-release"));
        let form = ui.group_settings.as_ref().unwrap();
        assert_eq!(form.name.text, "Release crew");
        assert_eq!(form.members.len(), 3);
        assert_eq!(form.organizer.as_deref(), Some("riri"));
        assert!(form.keep_talking);
        ui.outbox.clear();
        // Delete pick asks; confirm queues once.
        ui.pick_group_menu_item("group-release", GroupMenuItem::Delete);
        assert_eq!(ui.take_intent(Link::Offline), None);
        assert_eq!(ui.deleting_group.as_ref().unwrap().name, "Release crew");
        ui.submit_delete_group();
        ui.submit_delete_group();
        assert_eq!(
            ui.outbox,
            [PalAction::GroupsDelete {
                group_id: "group-release".into()
            }]
        );
        // Refusal toasts and keeps the dialog (v1).
        let action = ui.outbox[0].clone();
        assert_eq!(
            ui.apply(&action, Err("daemon busy".into())),
            Some(Effect::Notice("daemon busy".into()))
        );
        assert!(!ui.deleting_group.as_ref().unwrap().busy);
        // Success drops the group, closes it, toasts.
        ui.submit_delete_group();
        let action = ui.outbox[1].clone();
        assert_eq!(
            ui.apply(&action, Ok(serde_json::json!({}))),
            Some(Effect::Notice("Deleted Release crew".into()))
        );
        assert!(ui.deleting_group.is_none());
        assert!(ui.groups.is_empty());
        assert_eq!(ui.open_group, None);
        assert_eq!(ui.selected_group, None);
        // The sheet closes with its group.
        assert!(ui.group_settings.is_none());
    }

    #[test]
    fn dialog_focus_returns_to_the_recorded_opener() {
        let mut ui = PalsUi::seeded();
        // Group-menu Settings: the pending opener is
        // the group row, consumed into the sheet form.
        ui.open_group_menu("group-release".into(), 6.0, 100.0);
        ui.pick_group_menu_item("group-release", GroupMenuItem::Settings);
        assert_eq!(
            ui.group_settings_return.as_deref(),
            Some("pal-group-row-group-release")
        );
        assert!(ui.take_intent(Link::Online).is_some());
        assert_eq!(ui.group_settings_return, None);
        assert_eq!(
            ui.group_settings.as_ref().unwrap().return_to.as_deref(),
            Some("pal-group-row-group-release")
        );
        // Direct opener (detail pane / actions menu)
        // reseeds the form with its own return target;
        // an unknown group opens nothing.
        assert!(ui.open_group_settings_from("group-release", "group-detail-settings"));
        assert_eq!(
            ui.group_settings.as_ref().unwrap().return_to.as_deref(),
            Some("group-detail-settings")
        );
        assert!(!ui.open_group_settings_from("nope", "group-detail-settings"));
        // Offline menu pick drops the pending opener
        // with the refusal, never leaking it onwards.
        ui.group_settings = None;
        ui.pick_group_menu_item("group-release", GroupMenuItem::Settings);
        assert!(ui.take_intent(Link::Offline).is_some());
        assert_eq!(ui.group_settings_return, None);
        assert!(ui.group_settings.is_none());
        // New group: the opener press records the
        // return key and the intent keeps it for the
        // dialog paint.
        ui.create_group_return = Some("pal-groups-new".to_owned());
        ui.intent = Some(Intent::NewGroup);
        assert_eq!(ui.take_intent(Link::Online), None);
        assert!(ui.creating_group);
        assert_eq!(ui.create_group_return.as_deref(), Some("pal-groups-new"));
    }

    #[test]
    fn delete_confirm_focus_returns_to_the_recorded_opener() {
        let mut ui = PalsUi::seeded();
        // Card-menu Delete: pending opener is the
        // card, consumed into the confirm form.
        ui.pick_menu_item("scout", MenuItem::Delete);
        assert_eq!(ui.delete_return.as_deref(), Some("pal-card-scout"));
        assert_eq!(ui.take_intent(Link::Online), None);
        assert_eq!(ui.delete_return, None);
        assert_eq!(
            ui.deleting.as_ref().unwrap().return_to.as_deref(),
            Some("pal-card-scout")
        );
        ui.deleting = None;
        // Group-menu Delete: same through the row.
        ui.pick_group_menu_item("group-release", GroupMenuItem::Delete);
        assert_eq!(
            ui.delete_return.as_deref(),
            Some("pal-group-row-group-release")
        );
        assert_eq!(ui.take_intent(Link::Online), None);
        assert_eq!(ui.delete_return, None);
        assert_eq!(
            ui.deleting_group.as_ref().unwrap().return_to.as_deref(),
            Some("pal-group-row-group-release")
        );
        ui.deleting_group = None;
        // Direct asks record their opener; a vanished
        // target drops the pending opener with it.
        ui.ask_delete_from(
            "scout".into(),
            "Scout".into(),
            On::No,
            Some("pal-lifecycle-delete".into()),
        );
        assert_eq!(
            ui.deleting.as_ref().unwrap().return_to.as_deref(),
            Some("pal-lifecycle-delete")
        );
        ui.deleting = None;
        ui.delete_return = Some("pal-card-gone".into());
        ui.intent = Some(Intent::DeletePal("gone".into()));
        assert_eq!(ui.take_intent(Link::Online), None);
        assert_eq!(ui.delete_return, None);
        assert!(ui.deleting.is_none());
        ui.ask_delete_group_from("nope", Some("group-actions-button".into()));
        assert!(ui.deleting_group.is_none());
    }

    #[test]
    fn group_settings_save_sends_whole_form_and_settles() {
        let mut ui = PalsUi::seeded();
        assert!(ui.open_group_settings("group-release"));
        assert!(!ui.open_group_settings("nope"));
        // Problems / over-long prompt send nothing.
        {
            let form = ui.group_settings.as_mut().unwrap();
            form.name = TextEdit::new("  ");
        }
        ui.submit_group_settings();
        assert!(ui.outbox.is_empty());
        {
            let form = ui.group_settings.as_mut().unwrap();
            form.name = TextEdit::new(" Release crew 2 ");
            form.prompt = TextEdit::new("x".repeat(PAL_GROUP_PROMPT_MAX_CHARS + 1));
            assert!(form.prompt_over());
        }
        ui.submit_group_settings();
        assert!(ui.outbox.is_empty());
        // Edit every field; removing the organizer
        // member drops the organizer on save (v1).
        {
            let form = ui.group_settings.as_mut().unwrap();
            form.prompt = TextEdit::new("Answer in English.");
            form.toggle_member("riri");
            form.toggle_member("scout");
            form.set_active("rhea", On::No);
            form.reply_mode = PalGroupReplyMode::Mentioned;
            form.speaking_mode = PalGroupSpeakingMode::Sequential;
            form.auto_continue_plan = true;
        }
        ui.submit_group_settings();
        ui.submit_group_settings();
        assert_eq!(ui.outbox.len(), 1);
        assert_eq!(ui.outbox[0].method(), "pals.groups.update");
        assert_eq!(
            ui.outbox[0].params(),
            serde_json::json!({
                "group_id": "group-release",
                "name": "Release crew 2",
                "reply_mode": "mentioned",
                "speaking_mode": "sequential",
                "group_prompt": "Answer in English.",
                "members": [
                    { "pal_id": "rhea", "status": "inactive", "settings": {} },
                    { "pal_id": "milo", "status": "active", "settings": {} },
                    { "pal_id": "scout", "status": "active", "settings": {} }
                ],
                "organizer_pal_id": null,
                "keep_talking": true,
                "auto_continue_plan": true
            })
        );
        // A refusal keeps the sheet with its error.
        let action = ui.outbox[0].clone();
        assert_eq!(ui.apply(&action, Err("name taken".into())), None);
        let form = ui.group_settings.as_ref().unwrap();
        assert!(!form.busy && !form.saved);
        assert_eq!(form.error.as_deref(), Some("name taken"));
        // Success folds the group and shows Saved; the
        // sheet stays up, an edit clears the line.
        ui.outbox.clear();
        ui.submit_group_settings();
        let action = ui.outbox[0].clone();
        let mut answer = group_answer("group-release");
        answer["name"] = serde_json::json!("Release crew 2");
        answer["group_prompt"] = serde_json::json!("Answer in English.");
        assert_eq!(ui.apply(&action, Ok(answer)), None);
        assert_eq!(ui.groups[0].name, "Release crew 2");
        let form = ui.group_settings.as_mut().unwrap();
        assert!(form.saved && !form.busy && form.error.is_none());
        form.set_active("milo", On::No);
        assert!(!form.saved);
        // Organizer cycle: none -> members -> none; a
        // non-member organizer reads as none (v1).
        form.organizer = Some("ghost".into());
        let listed = vec!["rhea".to_owned(), "milo".to_owned()];
        form.cycle_organizer(&listed);
        assert_eq!(form.organizer.as_deref(), Some("rhea"));
        form.cycle_organizer(&listed);
        assert_eq!(form.organizer.as_deref(), Some("milo"));
        form.cycle_organizer(&listed);
        assert_eq!(form.organizer, None);
    }

    #[test]
    fn card_menu_export_opens_the_transfer_dialog() {
        // Reconciled r39: card-menu Export and the
        // transfer lane share one ExportPalDialog
        // (save panel after the answer), not two forms.
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::ExportPal("scout".into()));
        assert_eq!(ui.take_intent(Link::Offline), None);
        assert!(
            matches!(
                &ui.transfer.dialog,
                Some(TransferDialog::Export { pal, .. }) if pal.id == "scout"
            ),
            "card-menu Export opens the transfer dialog"
        );
        if let Some(TransferDialog::Export {
            machine_id,
            memory,
            about_you,
            busy,
            error,
            ..
        }) = &mut ui.transfer.dialog
        {
            assert_eq!(*machine_id, None);
            assert!(!*memory && !*about_you && !*busy && error.is_none());
            *memory = true;
        }
        ui.submit_export();
        let action = ui.outbox.pop().unwrap();
        assert_eq!(
            action,
            PalAction::PackagesExport {
                pal_id: "scout".into(),
                include_memory: true,
                include_user_context: false,
            }
        );
        // Refusal keeps the dialog with the line.
        assert_eq!(ui.apply(&action, Err("nope".into())), None);
        assert!(matches!(
            &ui.transfer.dialog,
            Some(TransferDialog::Export { busy: false, error: Some(words), .. }) if words == "nope"
        ));
        // Answer waits for the save panel in poll,
        // gap line riding the toast (v1).
        ui.submit_export();
        let action = ui.outbox.pop().unwrap();
        let answer = serde_json::json!({
            "file_name": "Scout.kokopal",
            "package": "{\"pal\":true}",
            "summary": {
                "package_id": "pkg-1", "name": "Scout",
                "package_version": "1", "content_bytes": 12
            },
            "gaps": [{ "kind": "skill", "item": "deploy", "reason": "Missing." }]
        });
        assert_eq!(ui.apply(&action, Ok(answer)), None);
        let save = ui.transfer.pending_save.take().unwrap();
        assert_eq!(save.file_name, "Scout.kokopal");
        assert_eq!(save.pal_name, "Scout");
        assert_eq!(save.gap_line.as_deref(), Some("Left out deploy. Missing."));
    }

    #[test]
    fn heartbeat_card_gate_and_less_often_toast() {
        // v1 Heartbeat.test (44e1640 #2447): nothing
        // without a matching message; the card gate is
        // active + canonical + enabled + same thread.
        let mut ui = PalsUi::seeded();
        let pal = &mut ui.pals[0];
        pal.canonical_thread_id = Some("thread-riri".into());
        pal.heartbeat = Some(PalHeartbeat {
            revision: 1,
            enabled: true,
            interval_minutes: 60,
            message: Some(HeartbeatMessage {
                id: "hb-1".into(),
                thread_id: "thread-riri".into(),
                at: "2026-12-26T08:00:00Z".into(),
                text: "Pick one task.".into(),
                reason: "A saved idea was due".into(),
            }),
            ..PalHeartbeat::default()
        });
        assert_eq!(
            ui.pals[0]
                .heartbeat_message("thread-riri")
                .map(|m| m.id.as_str()),
            Some("hb-1")
        );
        assert!(ui.pals[0].heartbeat_message("other").is_none());
        // Check less often settles with the interval
        // toast and clears the shared busy guard.
        ui.heartbeat_busy = Some(HeartbeatBusy::Less);
        let action = PalAction::Heartbeat {
            pal_id: ui.pals[0].id.clone(),
            revision: 1,
            action: HeartbeatAction::less_often(ui.pals[0].heartbeat.as_ref()),
        };
        let effect = ui.apply(&action, Ok(serde_json::json!({})));
        assert_eq!(ui.heartbeat_busy, None);
        assert_eq!(
            effect,
            Some(Effect::Notice("Riri will check every 2h".to_owned()))
        );
        // A refusal names itself and clears busy.
        ui.heartbeat_busy = Some(HeartbeatBusy::Dismiss);
        let effect = ui.apply(&action, Err("moved".into()));
        assert_eq!(ui.heartbeat_busy, None);
        assert_eq!(
            effect,
            Some(Effect::Notice(
                "Couldn't update heartbeat. moved".to_owned()
            ))
        );
    }
}

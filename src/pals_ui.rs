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
//! whose surface is not built yet (set-up/import/group
//! chat/new group) and any press with no daemon behind
//! it (seeded scenes) settle as a named refusal
//! notice, never a faked surface. Settings/detail
//! surfaces, drag reorder, working/unread marks from
//! thread state, and the multi-computer filter land
//! in their own lanes. Card menu (r39): right-click,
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
//! Presses whose surface is not built yet
//! (create/set-up/import Pal) and any press with no
//! daemon behind it (seeded scenes) settle as a named
//! refusal notice, never a faked surface. The group
//! chat timeline paint/composer, group settings/delete
//! menu, Pal create/settings/detail surfaces, drag
//! reorder, working/unread marks from thread state,
//! and the multi-computer filter land in their own
//! lanes.
//! Preset portraits (`assets/pals/*.jpg`, `riri.webp`) are
//! not bundled yet: a preset avatar paints v1's own
//! fallback, the hue initial disc (`oklch(0.62 0.12 hue)`).

use rune::{Color, El, Icon, Key, TextEdit, col, el, icon, row, text_input};
use serde_json::Value;

use crate::dock::Link;
use crate::pals_create::CreateForm;
use crate::pals_rpc::{
    CreateGroup, PAL_GROUP_MAX_MEMBERS, PAL_GROUP_MIN_MEMBERS, PAL_GROUP_NAME_MAX_CHARS, PalAction,
    PalAttentionReason, PalAvatar, PalGroup, PalGroupMemberStatus, PalGroupMessage,
    PalGroupReplyMode, PalGroupsChanged, PalLifecycleAction, PalOutcome, PalPreset, PalStatus,
};
use crate::settings::On;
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

/// v1 `PalAvatar`: emoji on a quiet disc, a bundled preset
/// portrait (initial disc until portraits bundle), or the
/// hue initial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Avatar {
    Emoji(String),
    Preset(String),
    /// Uploaded/unknown avatar kind: hue initial disc
    /// until avatar bytes bundle (owed).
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
    /// `hasExplicitPalModel`); without one the chat
    /// composer is read-only and the hero guides the
    /// pick instead of falling back to a default agent.
    pub model_ready: bool,
    /// Model label for the welcome chip (`model ·
    /// effort`, v1 `palModelLabel` minus catalog name).
    pub model_label: String,
    /// Unsent composer draft for its canonical thread
    /// (v1 per-thread composer drafts).
    pub draft: String,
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

    /// v1 `palMark` precedence from live thread state.
    pub fn effective_mark(&self, live: LiveState) -> Mark {
        let LiveState {
            waiting,
            working,
            unread,
        } = live;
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// Members in answering order.
    pub members: Vec<Member>,
    /// Who answers an unmentioned message.
    pub reply_mode: PalGroupReplyMode,
    /// A round is running (the talking dot).
    pub talking: bool,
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
    /// `pals.groups.create` in flight.
    pub busy: bool,
    /// The daemon's refusal line, in the footer.
    pub error: Option<String>,
}

impl GroupCreateForm {
    /// v1 `groupDraftProblems`, verbatim words.
    pub fn problems(&self) -> (Option<String>, Option<String>) {
        let name = self.name.text.trim();
        let name_problem = if name.is_empty() {
            Some("Add a name".to_owned())
        } else if name.chars().count() > PAL_GROUP_NAME_MAX_CHARS {
            Some(format!(
                "Keep it under {PAL_GROUP_NAME_MAX_CHARS} characters"
            ))
        } else {
            None
        };
        let members_problem = if self.picked.len() < PAL_GROUP_MIN_MEMBERS {
            Some("Pick at least one Pal".to_owned())
        } else if self.picked.len() > PAL_GROUP_MAX_MEMBERS {
            Some(format!("Pick up to {PAL_GROUP_MAX_MEMBERS} Pals"))
        } else {
            None
        };
        (name_problem, members_problem)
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

/// What a shell press asks the owning lane to do; the
/// shell never fakes the surface behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    OpenPal(String),
    /// Card menu Settings: open the settings drawer.
    OpenSettings(String),
    NewPal,
    SetUpPals,
    ImportPal,
    OpenGroup(String),
    NewGroup,
    /// Card/actions menu Delete\u{2026}: ask the v1
    /// confirm dialog (`askDeletePal`).
    DeletePal(String),
    /// Card menu Export\u{2026} (`askExportPal`).
    ExportPal(String),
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
}

/// Export dialog state (v1 `ExportPalDialog`): both
/// inclusions off unless chosen. Save picks a folder
/// first (Rune has no save panel), then
/// `pals.packages.export` writes the package there;
/// dismissing the picker keeps the dialog, as v1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportForm {
    pub pal_id: String,
    pub name: String,
    pub memory: bool,
    pub about_you: bool,
    pub busy: bool,
    pub error: Option<String>,
    /// Folder the package lands in once it answers.
    pub target_dir: Option<std::path::PathBuf>,
}

#[derive(Debug, Default)]
pub struct PalsUi {
    /// `None` until the daemon answers; only `Some(true)`
    /// paints (v1 `supported !== true` renders null).
    pub supported: Option<bool>,
    pub groups_supported: Option<bool>,
    pub pals: Vec<Pal>,
    /// Create presets from `pals.list` (v1 store).
    pub presets: Vec<PalPreset>,
    /// Full daemon Pals behind the cards (profile for
    /// the settings drawer; the card row is a fold).
    pub details: Vec<crate::pals_rpc::Pal>,
    pub groups: Vec<Group>,
    /// New Pal dialog open (`src/pals_create.rs`).
    pub create_open: bool,
    /// Create form state, reset on each open.
    pub create: Box<CreateForm>,
    pub expanded: bool,
    pub show_hidden: bool,
    pub options_open: bool,
    /// Open card menu, if any.
    pub card_menu: Option<CardMenu>,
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
    /// Delete confirm dialog, if asking.
    pub deleting: Option<DeleteForm>,
    /// Export dialog, if asking.
    pub exporting: Option<ExportForm>,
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
    /// New group dialog open (v1 `GroupsUi.creating`).
    pub creating_group: bool,
    /// New group form; reset on each open.
    pub create_group: GroupCreateForm,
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

    /// Every Pal-owned thread id (list filtering).
    pub fn pal_thread_ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for pal in &self.pals {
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

    /// Fold one daemon Pal in place (v1 `put`): the
    /// screen changes before the re-read lands. Draft
    /// and a just-ready model transition survive.
    fn put(&mut self, folded: Pal) {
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

    /// Connected (or reconnected): v1 re-reads the
    /// Pals + groups lists; an older daemon answers
    /// method-not-found and the section stays hidden.
    pub fn connected(&mut self) {
        if !self.order_loaded {
            self.order_loaded = true;
            self.order = load_order(&order_path());
        }
        self.queue(PalAction::List);
        self.queue(PalAction::GroupsList);
        // v1 re-reads every held timeline on reconnect.
        if let Some(group_id) = self.open_group.clone() {
            self.load_timeline(group_id, None, None);
        }
    }

    /// Queue one `pals.groups.messages` page for the
    /// open group (newest when both cursors are absent).
    fn load_timeline(&mut self, group_id: String, before_seq: Option<u64>, after_seq: Option<u64>) {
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
        form.attempted = true;
        if form.busy || form.problems() != (None, None) {
            return;
        }
        form.busy = true;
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
        if let Some(form) = &mut self.deleting {
            form.busy = false;
        }
        if let Some(form) = &mut self.exporting {
            form.busy = false;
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
        form.error.clear();
        let params = crate::pals_create::create_params(form);
        self.queue(PalAction::Create(Box::new(params)));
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
            MenuItem::Delete => self.intent = Some(Intent::DeletePal(pal.id)),
        }
    }

    /// v1 `commitStepPal`: step one Pal in the shown
    /// grid order, keep offscreen saved ids as a tail,
    /// persist (live only).
    fn step_order(&mut self, pal_id: &str, delta: i32) {
        let ids: Vec<String> = self.ordered().iter().map(|pal| pal.id.clone()).collect();
        let next = step_in_order(&ids, pal_id, delta);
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
            Intent::SetUpPals => refusal("Setting up Pals isn't in this build yet."),
            Intent::ImportPal => refusal("Importing a Pal isn't in this build yet."),
            Intent::NewGroup => {
                // v1 opens the dialog regardless; only the
                // create call needs the daemon.
                self.create_group = GroupCreateForm::default();
                self.creating_group = true;
                None
            }
            Intent::DeletePal(pal_id) => {
                // v1 `askDeletePal`: the dialog asks
                // regardless; only the delete call
                // needs the daemon.
                if let Some(pal) = self.pals.iter().find(|pal| pal.id == pal_id) {
                    self.deleting = Some(DeleteForm {
                        pal_id: pal.id.clone(),
                        name: pal.display_name().to_owned(),
                        built_in: pal.built_in,
                        keep_threads: true,
                        busy: false,
                        error: None,
                    });
                }
                None
            }
            Intent::ExportPal(pal_id) => {
                if let Some(pal) = self.pals.iter().find(|pal| pal.id == pal_id) {
                    self.exporting = Some(ExportForm {
                        pal_id: pal.id.clone(),
                        name: pal.display_name().to_owned(),
                        memory: false,
                        about_you: false,
                        busy: false,
                        error: None,
                        target_dir: None,
                    });
                }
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
    pub fn apply(&mut self, action: &PalAction, result: Result<Value, String>) -> Option<Effect> {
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
                        Some(Effect::OpenThread {
                            pal_id: opened.pal.id,
                            thread_id: opened.thread_id,
                        })
                    }
                    Err(reason) => Some(Effect::Notice(reason)),
                    _ => Some(Effect::Notice(
                        "The daemon did not open the Pal.".to_owned(),
                    )),
                }
            }
            (PalAction::Open { pal_id }, Err(reason)) => {
                self.opening = None;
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
                        if let Some(image) = self.create.image.take() {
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
            (PalAction::PackagesExport { pal_id, .. }, Ok(value)) => {
                self.settle_export(pal_id, action, &value)
            }
            (PalAction::PackagesExport { pal_id, .. }, Err(reason)) => {
                if let Some(form) = &mut self.exporting
                    && &form.pal_id == pal_id
                {
                    form.busy = false;
                    form.error = Some(reason);
                    None
                } else {
                    Some(Effect::Notice(reason))
                }
            }
            (other, Err(reason)) if other.is_mutation() => Some(Effect::Notice(reason)),
            _ => None,
        }
    }

    /// `pals.packages.export` answered: write the
    /// package into the picked folder under the
    /// daemon's file name, close, toast v1's
    /// "Exported {name}" (+ left-out line). A write
    /// failure keeps the dialog with the reason.
    fn settle_export(&mut self, pal_id: &str, action: &PalAction, value: &Value) -> Option<Effect> {
        let outcome = action.parse_outcome(value);
        let Some(form) = &mut self.exporting else {
            return None;
        };
        if form.pal_id != pal_id {
            return None;
        }
        form.busy = false;
        let exported = match outcome {
            Ok(PalOutcome::PackageExport(exported)) => exported,
            _ => {
                form.error = Some("The daemon returned no package.".to_owned());
                return None;
            }
        };
        let Some(dir) = form.target_dir.clone() else {
            form.error = Some("No folder was chosen for the export.".to_owned());
            return None;
        };
        // The daemon names the file; never let it
        // escape the picked folder.
        let file_name = std::path::Path::new(&exported.file_name)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("{}.kokopal", form.name));
        match std::fs::write(dir.join(&file_name), &exported.package) {
            Ok(()) => {
                let name = form.name.clone();
                self.exporting = None;
                let gaps = gap_summary(&exported.gaps);
                Some(Effect::Notice(match gaps {
                    Some(line) => format!("Exported {name}. {line}"),
                    None => format!("Exported {name}"),
                }))
            }
            Err(error) => {
                form.error = Some(format!("Couldn't save {file_name}: {error}"));
                None
            }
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
                    })
                    .collect(),
                reply_mode: PalGroupReplyMode::All,
                talking: true,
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
}

/// v1 `stepPalInOrder` + `movePalInOrder`: move one
/// id a step inside the shown order, clamped.
fn step_in_order(ids: &[String], pal_id: &str, delta: i32) -> Vec<String> {
    let Some(from) = ids.iter().position(|id| id == pal_id) else {
        return ids.to_vec();
    };
    if ids.len() < 2 {
        return ids.to_vec();
    }
    let to = if delta < 0 {
        from.saturating_sub(1)
    } else {
        (from + 1).min(ids.len() - 1)
    };
    if to == from {
        return ids.to_vec();
    }
    let mut next = ids.to_vec();
    let id = next.remove(from);
    next.insert(to, id);
    next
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

/// v1 `gapSummary`: what an export/move left out.
fn gap_summary(gaps: &[crate::pals_rpc::PalTransferGap]) -> Option<String> {
    let first = gaps.first()?;
    Some(if gaps.len() == 1 {
        format!("Left out {}. {}", first.item, first.reason)
    } else {
        format!(
            "{} items left out, starting with {}. {}",
            gaps.len(),
            first.item,
            first.reason
        )
    })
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
            PalAvatar::Image { .. } | PalAvatar::Unknown { .. } => Avatar::Initial,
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
            })
            .collect(),
        reply_mode: group.reply_mode.clone(),
        talking: group.round.is_some(),
    }
}

/// v1 `mergeMessages`: merge a page by `seq`, oldest
/// first; a re-read message replaces the held copy.
fn merge_messages(held: &mut Vec<PalGroupMessage>, page: Vec<PalGroupMessage>) {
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
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "channels are clamped to 0..=1 before scaling"
)]
pub(crate) fn oklch_disc(hue_deg: i32) -> Color {
    let (l, c) = (0.62_f64, 0.12_f64);
    let h = f64::from(hue_deg).to_radians();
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

/// The avatar disc at `size`, optionally state-ringed
/// (v1 `PalAvatarView`: pad 2 / stroke 1 idle, 2 active
/// at card size 28).
pub fn avatar(pal: &Pal, size: f32, ring: Option<Mark>, t: Tokens) -> El {
    let core = match &pal.avatar {
        Avatar::Emoji(emoji) => el()
            .size(size, size)
            .radius(size / 2.0)
            .fill(t.wash(0.065))
            .border(1.0, t.wash(0.06))
            .center()
            .child(label(emoji, (size * 0.58).round().max(9.0), 400.0, t.text)),
        Avatar::Preset(_) | Avatar::Initial => {
            let initial = pal
                .name
                .trim()
                .chars()
                .next()
                .map_or_else(|| "P".to_owned(), |c| c.to_uppercase().to_string());
            el().size(size, size)
                .radius(size / 2.0)
                .fill(oklch_disc(pal_hue(&pal.id, pal.hue)))
                .center()
                .child(label(
                    &initial,
                    (size * 0.48).round().max(8.0),
                    600.0,
                    Color::WHITE,
                ))
        }
    };
    match ring {
        None => core,
        Some(mark) => {
            let active = mark != Mark::None;
            let pad = if size >= 28.0 { 2.0 } else { 1.5 };
            let stroke = if size >= 28.0 {
                if active { 2.0 } else { 1.0 }
            } else {
                1.5
            };
            let outer = size + (pad + stroke) * 2.0;
            el().size(outer, outer)
                .radius(outer / 2.0)
                .border(stroke, ring_color(t, mark))
                .center()
                .child(core)
        }
    }
}

/// Hue disc fill for a swatch/avatar (v1 `oklch` disc).
pub(crate) fn disc_color(hue: u32) -> Color {
    #[expect(clippy::cast_possible_wrap, reason = "hue is 0..=359")]
    oklch_disc(hue as i32)
}

/// Avatar disc from a full Pal profile (settings
/// header/profile), same paint as the card's.
pub(crate) fn avatar_for(
    name: &str,
    id: &str,
    kind: &PalAvatar,
    hue: Option<u32>,
    size: f32,
    t: Tokens,
) -> El {
    let pal = Pal {
        id: id.to_owned(),
        name: name.to_owned(),
        avatar: match kind {
            PalAvatar::Emoji { emoji } => Avatar::Emoji(emoji.clone()),
            PalAvatar::Preset { id } => Avatar::Preset(id.clone()),
            PalAvatar::Image { .. } | PalAvatar::Unknown { .. } => Avatar::Initial,
        },
        hue: hue.and_then(|hue| i32::try_from(hue).ok()),
        pinned: false,
        hidden: false,
        mark: Mark::None,
        status: PalStatus::Active,
        created_at: String::new(),
        last_activity_at: String::new(),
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
    };
    avatar(&pal, size, None, t)
}

fn icon_btn(key: &str, glyph: &'static Icon, name: &str, t: Tokens) -> El {
    el().key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.037))
        .child(icon(glyph, 15.0).color(t.dim(0.72)))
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
fn card(ui: &PalsUi, pal: &Pal, index: usize, t: Tokens) -> El {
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
    let show_overflow = ui.hover_pal.as_deref() == Some(pal.id.as_str())
        || ui.focused_pal.as_deref() == Some(pal.id.as_str())
        || menu_open;
    let id = pal.id.clone();
    let hover_id = pal.id.clone();
    let focus_id = pal.id.clone();
    let menu_id = pal.id.clone();
    let key_id = pal.id.clone();
    let fill = if selected {
        t.wash(0.07)
    } else {
        t.wash(if t.dark { 0.025 } else { 0.02 })
    };
    let border = if selected {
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
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .opacity(if pal.hidden { 0.55 } else { 1.0 })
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
            s.pals_ui.card_menu = None;
            s.pals_ui.selected_pal = Some(id.clone());
            s.pals_ui.selected_group = None;
            s.pals_ui.intent = Some(Intent::OpenPal(id.clone()));
        })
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
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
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
            row_el = row_el.hover(t.wash(0.05)).on_press(move |s: &mut State| {
                s.pals_ui.pick_menu_item(&pal_id, item);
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

/// Up to three member avatars stacked (v1 `GroupAvatars`,
/// 18px discs, 1.5 separation ring, 0.62 step).
fn group_avatars(ui: &PalsUi, group: &Group, t: Tokens) -> El {
    let members: Vec<&Pal> = group
        .members
        .iter()
        .filter_map(|member| ui.pals.iter().find(|p| p.id == member.pal_id))
        .take(3)
        .collect();
    let size = 18.0_f32;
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

fn group_row(ui: &PalsUi, group: &Group, t: Tokens) -> El {
    let selected = ui.selected_group.as_deref() == Some(group.id.as_str());
    let id = group.id.clone();
    let mut row_el = row()
        .key(format!("pal-group-row-{}", group.id))
        .role("button")
        .label(if group.talking {
            format!("{}, Pals are talking", group.name)
        } else {
            group.name.clone()
        })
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
        .on_press(move |s: &mut State| {
            s.pals_ui.selected_group = Some(id.clone());
            s.pals_ui.intent = Some(Intent::OpenGroup(id.clone()));
        })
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
    if group.talking {
        row_el = row_el.child(
            el().size(24.0, 28.0)
                .center()
                .child(el().size(6.0, 6.0).radius(3.0).fill(t.accent()))
                .absolute(256.0 - INSET * 2.0 - 26.0, 0.0),
        );
    }
    col().px(INSET).pt(2.0).child(row_el)
}

/// Section options menu (v1 `pals-options`, 200 wide):
/// New Pal / Set up Pals… / Import Pal… / Show hidden.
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
        .child(item("pals-opt-new", "New Pal".into(), false, |s| {
            s.pals_ui.options_open = false;
            s.pals_ui.intent = Some(Intent::NewPal);
        }))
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
    let cards = ui.ordered();
    let shown = if ui.expanded {
        cards.len()
    } else {
        cards.len().min(CARD_LIMIT)
    };
    let mut height = 6.0 + 28.0 + 2.0;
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
    } else if ui.groups_supported == Some(true) {
        height += 4.0 + 24.0;
        if ui.groups.is_empty() {
            height += 26.0;
        } else {
            for _ in &ui.groups {
                height += 30.0;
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
    let mut head = row()
        .h(18.0)
        .items_center()
        .gap(8.0)
        .child(label(name, 13.0, 500.0, t.text))
        .child(el().grow(1.0));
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
fn member_picker(ui: &PalsUi, t: Tokens) -> El {
    let listed: Vec<&Pal> = ui
        .pals
        .iter()
        .filter(|pal| !matches!(pal.status, PalStatus::Deleting | PalStatus::Archived))
        .collect();
    if listed.is_empty() {
        return label("Create a Pal first.", 13.0, 400.0, t.dim(0.7));
    }
    let picked = &ui.create_group.picked;
    let mut rows = col().key("create-group-pal").gap(2.0);
    for pal in listed {
        let checked = picked.iter().any(|id| id == &pal.id);
        let full = !checked && picked.len() >= PAL_GROUP_MAX_MEMBERS;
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
            .key(format!("create-group-pal-{}", pal.id))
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
                if !full {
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
enum DialogKind {
    Ghost,
    Primary,
    Destructive,
}

fn dialog_button(
    key: &str,
    text: &str,
    kind: DialogKind,
    busy: On,
    t: Tokens,
    act: impl Fn(&mut State, &mut rune::Tx) + 'static,
) -> El {
    let (fill, ink) = match kind {
        DialogKind::Primary => (t.text, t.composer),
        DialogKind::Destructive => (t.red, Color::WHITE),
        DialogKind::Ghost => (t.wash(if t.dark { 0.075 } else { 0.05 }), t.text),
    };
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(32.0)
        .items_center()
        .px(14.0)
        .radius(9.0)
        .fill(fill)
        .hover(t.wash(0.10))
        .opacity(if busy == On::Yes { 0.6 } else { 1.0 })
        .on_press(act)
        .child(label(text, 13.0, 500.0, ink))
}

fn dialog_scrim(key: &str, panel: El, t: Tokens) -> El {
    col()
        .key(key.to_owned())
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(
            panel
                .radius(24.0)
                .fill(t.popover)
                .border(1.0, t.border_light())
                .shadow(
                    16.0,
                    50.0,
                    Color::BLACK.alpha(if t.dark { 0.7 } else { 0.34 }),
                )
                .clip_rounded(24.0),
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
    let panel = col()
        .key("delete-pal")
        .w(448.0)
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
    dialog_scrim("delete-pal-scrim", panel, t)
}

/// Export dialog (v1 `ExportPalDialog`, 480 wide):
/// memory / about-you choices, both off unless
/// chosen; Save file picks the folder, then the
/// package is written there.
fn export_dialog(form: &ExportForm, t: Tokens) -> El {
    let name = if form.name.is_empty() {
        "this Pal"
    } else {
        &form.name
    };
    let choice = |key: &'static str,
                  checked: On,
                  title: &'static str,
                  detail: &'static str,
                  toggle: fn(&mut ExportForm)| {
        row()
            .key(key)
            .role("checkbox")
            .label(title)
            .items_start()
            .gap(10.0)
            .on_press(move |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.exporting
                    && !form.busy
                {
                    toggle(form);
                }
            })
            .child(col().pt(2.0).child(checkbox(checked, t)))
            .child(
                col()
                    .gap(2.0)
                    .child(label(title, 14.0, 400.0, t.text))
                    .child(label(detail, 13.0, 400.0, t.dim(0.68)).wrap()),
            )
    };
    let panel = col()
        .key("export-pal")
        .w(480.0)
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
                        .child(label(&format!("Export {name}"), 18.0, 600.0, t.text))
                        .child(
                            label(
                                "A .kokopal file with its personality, skills and routines. Routines arrive off wherever it is installed. Models stay with each computer.",
                                14.0,
                                400.0,
                                t.dim(0.68),
                            )
                            .wrap(),
                        ),
                )
                .child(
                    el().key("export-pal-close")
                        .role("button")
                        .label("Close")
                        .size(32.0, 32.0)
                        .radius(10.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            if s.pals_ui.exporting.as_ref().is_some_and(|form| !form.busy) {
                                s.pals_ui.exporting = None;
                            }
                        })
                        .child(icon(&CLOSE, 16.0).color(t.dim(0.72))),
                ),
        )
        .child(
            col()
                .gap(12.0)
                .px(16.0)
                .pt(8.0)
                .pb(12.0)
                .child(choice(
                    "export-pal-memory",
                    form.memory.into(),
                    "Include its memory",
                    "What it has saved while working with you.",
                    |form| form.memory = !form.memory,
                ))
                .child(choice(
                    "export-pal-about-you",
                    form.about_you.into(),
                    "Include what it knows about you",
                    "Only for a copy you keep. Anyone with the file can read it.",
                    |form| form.about_you = !form.about_you,
                )),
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
                        .key("export-pal-problem")
                        .grow(1.0)
                        .truncate(),
                );
            }
            footer
                .child(dialog_button(
                    "export-pal-cancel",
                    "Cancel",
                    DialogKind::Ghost,
                    On::No,
                    t,
                    |s: &mut State, _tx: &mut rune::Tx| {
                        if s.pals_ui.exporting.as_ref().is_some_and(|form| !form.busy) {
                            s.pals_ui.exporting = None;
                        }
                    },
                ))
                .child(dialog_button(
                    "export-pal-save",
                    if form.busy { "Saving\u{2026}" } else { "Save file" },
                    DialogKind::Primary,
                    form.busy.into(),
                    t,
                    |s: &mut State, tx: &mut rune::Tx| {
                        let Some(form) = &s.pals_ui.exporting else {
                            return;
                        };
                        if form.busy {
                            return;
                        }
                        let options = rune::FileDialogOptions {
                            title: "Save Pal package".into(),
                            ..Default::default()
                        };
                        tx.open_folder(options, |s: &mut State, result, _| {
                            let Some(form) = &mut s.pals_ui.exporting else {
                                return;
                            };
                            match result {
                                Ok(Some(dir)) => {
                                    form.busy = true;
                                    form.error = None;
                                    form.target_dir = Some(dir);
                                    let action = PalAction::PackagesExport {
                                        pal_id: form.pal_id.clone(),
                                        include_memory: form.memory,
                                        include_user_context: form.about_you,
                                    };
                                    s.pals_ui.queue(action);
                                }
                                // Picker dismissed: dialog
                                // stays, as v1.
                                Ok(None) => {}
                                Err(err) => {
                                    form.error = Some(format!("File picker failed: {err}"));
                                }
                            }
                        });
                    },
                ))
        });
    dialog_scrim("export-pal-scrim", panel, t)
}

/// New group dialog (v1 `CreateGroupDialog`, 520 wide):
/// name, member picker, who-answers radios, footer
/// error + Cancel / Create group.
pub fn overlay(ui: &PalsUi, t: Tokens) -> Option<El> {
    if let Some(form) = &ui.deleting {
        return Some(delete_dialog(form, t));
    }
    if let Some(form) = &ui.exporting {
        return Some(export_dialog(form, t));
    }
    if let Some(menu) = card_menu(ui, t) {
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
            .on_press(move |s: &mut State| {
                s.pals_ui.create_group.reply_mode = mode.clone();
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
    let panel = col()
        .key("create-group")
        .w(520.0)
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
                    member_picker(ui, t),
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

    let header = row()
        .key("pals-header")
        .h(28.0)
        .items_center()
        .gap(ICON_GAP)
        .pl(ROW_INDENT + INSET)
        .pr(6.0 + INSET)
        .child(label("Pals", 14.0, 400.0, t.dim(0.58)))
        .child(el().grow(1.0))
        .child(
            icon_btn("pals-new", &PLUS, "New Pal", t).on_press(|s: &mut State| {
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

    if shown > 0 {
        let mut grid = col()
            .key("pals-grid")
            .gap(6.0)
            .px(INSET + 4.0)
            .pt(2.0)
            .pb(4.0);
        for (row_at, chunk) in cards[..shown].chunks(COLS).enumerate() {
            let mut grid_row = row().gap(6.0).w_full();
            for (col_at, pal) in chunk.iter().enumerate() {
                grid_row = grid_row.child(card(ui, pal, row_at * COLS + col_at, t));
            }
            for _ in chunk.len()..COLS {
                grid_row = grid_row.child(el().grow(1.0).min_w(0.0));
            }
            grid = grid.child(grid_row);
        }
        out = out.child(grid);
    }

    if more > 0 || ui.expanded {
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
                    .child(label(&text, 12.0, 400.0, t.dim(0.58))),
            ),
        );
    }

    if ui.pals.is_empty() {
        out = out.child(
            row()
                .h(28.0)
                .items_center()
                .pl(ROW_INDENT + INSET + 20.0)
                .child(label("No Pals yet", 14.0, 400.0, t.dim(0.48))),
        );
    } else if ui.groups_supported == Some(true) {
        // Groups area (v1 `PalGroupsArea`): only under a
        // non-empty Pals list, nothing while unsupported.
        let mut groups = col().key("pal-groups").pt(4.0).child(
            row()
                .h(24.0)
                .items_center()
                .gap(ICON_GAP)
                .pl(ROW_INDENT + INSET)
                .pr(6.0 + INSET)
                .child(label("Groups", 12.0, 400.0, t.dim(0.5)).grow(1.0))
                .child(icon_btn("pal-groups-new", &PLUS, "New group", t).on_press(
                    |s: &mut State| {
                        s.pals_ui.intent = Some(Intent::NewGroup);
                    },
                )),
        );
        for group in &ui.groups {
            groups = groups.child(group_row(ui, group, t));
        }
        if ui.groups.is_empty() {
            groups = groups.child(
                row()
                    .h(26.0)
                    .items_center()
                    .pl(ROW_INDENT + INSET + 20.0)
                    .child(label(
                        "Chat with several Pals at once",
                        12.0,
                        400.0,
                        t.dim(0.48),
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
    } else if has(&["compact"]) {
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

/// Empty Pal chat hero (v1 `PalEmptyHero`): 76 avatar,
/// Meet/name, intro, model guide while no explicit
/// model, welcome + starters right after one is picked.
pub fn empty_hero(ui: &PalsUi, pal: &Pal, mark: Mark, status: Option<String>, t: Tokens) -> El {
    let name = pal.display_name().to_owned();
    let intro = pal.description.trim().to_owned();
    let welcome = ui
        .welcome
        .as_ref()
        .filter(|(id, _)| id == &pal.id && pal.model_ready)
        .map(|(_, label)| label.clone());
    let ring = if !pal.model_ready {
        Mark::Waiting
    } else if welcome.is_some() {
        Mark::Working
    } else {
        mark
    };
    let heading = if pal.model_ready {
        name.clone()
    } else {
        format!("Meet {name}")
    };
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
                    Some(status) if pal.model_ready => {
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
    if !pal.model_ready {
        let id = pal.id.clone();
        let settings_id = pal.id.clone();
        hero = hero.child(
            col()
                .key("pal-first-model-guide")
                .w(456.0)
                .gap(12.0)
                .mt(4.0)
                .padding(18.0)
                .radius(16.0)
                .fill(t.composer)
                .border(1.0, t.wash(0.08))
                .child(
                    col()
                        .gap(3.0)
                        .child(label(
                            &format!("Choose a model to wake {name} up"),
                            14.0,
                            600.0,
                            t.text,
                        ))
                        .child(
                            label(
                                &format!(
                                    "Pick which agent and model {name} should run on. You can switch anytime in Settings."
                                ),
                                12.5,
                                400.0,
                                t.dim(0.72),
                            )
                            .wrap(),
                        ),
                )
                .child(
                    row()
                        .key("pal-welcome-model-picker")
                        .role("button")
                        .label(format!("Choose {name}'s model"))
                        .h(36.0)
                        .items_center()
                        .px(12.0)
                        .radius(10.0)
                        .border(1.0, t.wash(0.10))
                        .hover(t.wash(0.037))
                        .on_press(move |s: &mut State| {
                            s.pals_ui.intent = Some(Intent::OpenSettings(id.clone()));
                        })
                        .child(
                            label(
                                &format!("Choose {name}'s model"),
                                13.0,
                                500.0,
                                t.text,
                            )
                            .grow(1.0),
                        )
                        .child(label(
                            "Select an agent and model to start chatting",
                            11.5,
                            400.0,
                            t.dim(0.55),
                        )),
                )
                .child(
                    row()
                        .items_center()
                        .child(
                            label(
                                "Pals always run on a model you choose.",
                                11.5,
                                400.0,
                                t.dim(0.55),
                            )
                            .grow(1.0),
                        )
                        .child(
                            row()
                                .key("pal-welcome-settings")
                                .role("button")
                                .label("Settings")
                                .h(26.0)
                                .items_center()
                                .gap(5.0)
                                .px(8.0)
                                .radius(7.0)
                                .hover(t.wash(0.037))
                                .on_press(move |s: &mut State| {
                                    s.pals_ui.intent =
                                        Some(Intent::OpenSettings(settings_id.clone()));
                                })
                                .child(icon(&GEAR, 13.0).color(t.dim(0.72)))
                                .child(label("Settings", 12.5, 500.0, t.text)),
                        ),
                ),
        );
    } else if let Some(model_label) = welcome {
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
                .child(starters),
        );
    }
    hero
}

/// Title-bar Pal actions menu (v1 `PalTitleActions`):
/// find, technical steps, pause/resume, restart, pin,
/// settings, delete. Transfer items land with the
/// multi-computer lane.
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
    col()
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
        for intent in [Intent::SetUpPals, Intent::ImportPal] {
            ui.intent = Some(intent);
            assert!(matches!(
                ui.take_intent(Link::Online),
                Some(Effect::Notice(_))
            ));
        }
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
        // Empty form: problems paint, nothing sent.
        ui.submit_create_group();
        assert!(ui.create_group.attempted);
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
        ui.submit_create_group();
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
        // No explicit model: chat stays read-only.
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
    fn export_dialog_writes_package_to_picked_folder() {
        let mut ui = PalsUi::seeded();
        ui.intent = Some(Intent::ExportPal("scout".into()));
        assert_eq!(ui.take_intent(Link::Offline), None);
        let dir = std::env::temp_dir().join(format!("pals-export-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        {
            let form = ui.exporting.as_mut().unwrap();
            assert!(!form.memory && !form.about_you);
            form.memory = true;
            form.busy = true;
            form.target_dir = Some(dir.clone());
        }
        let action = PalAction::PackagesExport {
            pal_id: "scout".into(),
            include_memory: true,
            include_user_context: false,
        };
        // Refusal keeps the dialog with the line.
        assert_eq!(ui.apply(&action, Err("nope".into())), None);
        assert_eq!(
            ui.exporting.as_ref().unwrap().error.as_deref(),
            Some("nope")
        );
        let answer = serde_json::json!({
            "file_name": "../Scout.kokopal",
            "package": "{\"pal\":true}",
            "summary": {
                "package_id": "pkg-1", "name": "Scout",
                "package_version": "1", "content_bytes": 12
            },
            "gaps": [{ "kind": "skill", "item": "deploy", "reason": "Missing." }]
        });
        let effect = ui.apply(&action, Ok(answer));
        assert_eq!(
            effect,
            Some(Effect::Notice(
                "Exported Scout. Left out deploy. Missing.".into()
            ))
        );
        assert!(ui.exporting.is_none());
        // File name never escapes the picked folder.
        assert_eq!(
            std::fs::read_to_string(dir.join("Scout.kokopal")).unwrap(),
            "{\"pal\":true}"
        );
        drop(std::fs::remove_dir_all(&dir));
    }
}

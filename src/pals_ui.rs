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
//! canonical thread it answers; presses whose surface
//! is not built yet (create/set-up/import/group chat/
//! new group) and any press with no daemon behind it
//! (seeded scenes) settle as a named refusal notice,
//! never a faked surface. Create/settings/detail
//! surfaces, drag reorder, card context menu, working/
//! unread marks from thread state, and the
//! multi-computer filter land in their own lanes.
//! Preset portraits (`assets/pals/*.jpg`, `riri.webp`) are
//! not bundled yet: a preset avatar paints v1's own
//! fallback, the hue initial disc (`oklch(0.62 0.12 hue)`).

use rune::{Color, El, Icon, col, el, icon, row};
use serde_json::Value;

use crate::dock::Link;
use crate::pals_rpc::{
    PalAction, PalAttentionReason, PalAvatar, PalLifecycleAction, PalOutcome, PalStatus,
};
use crate::{State, Tokens, glyph, label};

static PLUS: Icon = glyph(
    "pals-plus",
    r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
);
static DOTS: Icon = glyph(
    "pals-dots",
    r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#,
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
    pub mark: Mark,
    /// ISO stamps; ordering is lexicographic like v1.
    pub created_at: String,
    pub last_activity_at: String,
    /// Self-introduction (empty-chat hero intro).
    pub description: String,
    /// Lifecycle status (header status line / menu).
    pub status: PalStatus,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// Member Pal ids in answer order.
    pub members: Vec<String>,
    /// A round is running (the talking dot).
    pub talking: bool,
}

/// What a shell press asks the owning lane to do; the
/// shell never fakes the surface behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    OpenPal(String),
    NewPal,
    SetUpPals,
    ImportPal,
    OpenGroup(String),
    NewGroup,
    /// Chat header gear / actions menu (settings lane).
    OpenSettings(String),
    /// Actions menu Delete (settings lane dialog).
    DeletePal(String),
}

#[derive(Debug, Default)]
pub struct PalsUi {
    /// `None` until the daemon answers; only `Some(true)`
    /// paints (v1 `supported !== true` renders null).
    pub supported: Option<bool>,
    pub groups_supported: Option<bool>,
    pub pals: Vec<Pal>,
    pub groups: Vec<Group>,
    pub expanded: bool,
    pub show_hidden: bool,
    pub options_open: bool,
    /// Pal whose canonical thread is open (selected card).
    pub selected_pal: Option<String>,
    pub selected_group: Option<String>,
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
        self.queue(PalAction::List);
        self.queue(PalAction::GroupsList);
    }

    /// Connection lost: an in-flight `pals.open` will
    /// never settle, so its busy guard clears (the
    /// reconnect feed re-reads the lists).
    pub fn disconnected(&mut self) {
        self.opening = None;
    }

    /// `pals.changed`: re-read the list; a deletion
    /// also re-reads groups (v1 store rule).
    pub fn pals_changed(&mut self, changed: &crate::pals_rpc::PalsChanged) {
        self.queue(PalAction::List);
        if changed.deleted {
            self.queue(PalAction::GroupsList);
        }
    }

    /// `pals.groups.changed`: re-read the groups list
    /// (an open group's messages re-read lands with
    /// the group-chat surface, owed).
    pub fn groups_changed(&mut self) {
        self.queue(PalAction::GroupsList);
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
            Intent::OpenGroup(_) => {
                refusal("Group chat isn't in this build yet — nothing was opened.")
            }
            Intent::NewPal => refusal("Creating a Pal isn't in this build yet."),
            Intent::SetUpPals => refusal("Setting up Pals isn't in this build yet."),
            Intent::ImportPal => refusal("Importing a Pal isn't in this build yet."),
            Intent::NewGroup => refusal("Creating a group isn't in this build yet."),
            Intent::OpenSettings(_) => refusal("Pal settings isn't in this build yet."),
            Intent::DeletePal(_) => refusal("Deleting a Pal isn't in this build yet."),
        }
    }

    /// Settle one queued call. List answers fold into
    /// the shell; method-not-found hides it silently
    /// (v1), any other list failure keeps the last
    /// rows. `pals.open` hands its thread to the
    /// owner; a refusal names the daemon's line and
    /// rolls the card selection back.
    pub fn apply(&mut self, action: &PalAction, result: Result<Value, String>) -> Option<Effect> {
        match (action, result) {
            (PalAction::List, Ok(value)) => {
                if let Ok(PalOutcome::List(list)) = action.parse_outcome(&value) {
                    self.supported = Some(true);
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
                    self.selected_pal = None;
                }
                None
            }
            (PalAction::GroupsList, Ok(value)) => {
                if let Ok(PalOutcome::Groups(groups)) = action.parse_outcome(&value) {
                    self.groups_supported = Some(true);
                    self.groups = groups
                        .iter()
                        .map(|group| Group {
                            id: group.id.clone(),
                            name: group.name.clone(),
                            members: group
                                .members
                                .iter()
                                .map(|member| member.pal_id.clone())
                                .collect(),
                            talking: group.round.is_some(),
                        })
                        .collect();
                    if let Some(selected) = &self.selected_group
                        && !self.groups.iter().any(|group| &group.id == selected)
                    {
                        self.selected_group = None;
                    }
                }
                None
            }
            (PalAction::GroupsList, Err(reason)) => {
                if is_unsupported(&reason) {
                    self.groups_supported = Some(false);
                    self.groups.clear();
                    self.selected_group = None;
                }
                None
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
            (other, Err(reason)) if other.is_mutation() => Some(Effect::Notice(reason)),
            _ => None,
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
            mark,
            created_at: created.to_owned(),
            last_activity_at: active.to_owned(),
            description: String::new(),
            status: PalStatus::Active,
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
            groups: vec![Group {
                id: "group-release".to_owned(),
                name: "Release crew".to_owned(),
                members: vec!["riri".into(), "rhea".into(), "milo".into()],
                talking: true,
            }],
            selected_pal: Some("riri".to_owned()),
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

/// v1 `palHue`: the Pal's own hue, else one hashed from
/// its id so it stays put.
fn pal_hue(seed: &str, hue: Option<i32>) -> i32 {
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
fn oklch_disc(hue_deg: i32) -> Color {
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

/// One grid card: 68 tall, radius 11, ringed 28 avatar
/// over an 11px name (v1 `PalCard`).
fn card(pal: &Pal, selected_pal: Option<&str>, t: Tokens) -> El {
    let selected = selected_pal == Some(pal.id.as_str());
    let name = if pal.name.is_empty() {
        "Untitled Pal"
    } else {
        &pal.name
    };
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
    let id = pal.id.clone();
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
    col()
        .key(format!("pal-card-{}", pal.id))
        .role("button")
        .label(words.join(", "))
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
        .on_press(move |s: &mut State| {
            s.pals_ui.selected_pal = Some(id.clone());
            s.pals_ui.selected_group = None;
            s.pals_ui.intent = Some(Intent::OpenPal(id.clone()));
        })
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
        )
}

/// Up to three member avatars stacked (v1 `GroupAvatars`,
/// 18px discs, 1.5 separation ring, 0.62 step).
fn group_avatars(ui: &PalsUi, group: &Group, t: Tokens) -> El {
    let members: Vec<&Pal> = group
        .members
        .iter()
        .filter_map(|id| ui.pals.iter().find(|p| &p.id == id))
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
    col()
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
        ))
        .absolute(256.0 - INSET - 200.0, 36.0)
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

    let mut out = col().key("pals-section").pt(6.0).pb(2.0).child(header);

    if shown > 0 {
        let mut grid = col()
            .key("pals-grid")
            .gap(6.0)
            .px(INSET + 4.0)
            .pt(2.0)
            .pb(4.0);
        for chunk in cards[..shown].chunks(COLS) {
            let mut grid_row = row().gap(6.0).w_full();
            for pal in chunk {
                grid_row = grid_row.child(card(pal, ui.selected_pal.as_deref(), t));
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
        for intent in [
            Intent::NewPal,
            Intent::SetUpPals,
            Intent::ImportPal,
            Intent::NewGroup,
            Intent::OpenGroup("group-release".into()),
        ] {
            ui.intent = Some(intent);
            assert!(matches!(
                ui.take_intent(Link::Online),
                Some(Effect::Notice(_))
            ));
        }
        // Changed feeds re-read; deletion also groups.
        ui.outbox.clear();
        ui.pals_changed(&crate::pals_rpc::PalsChanged {
            pal_id: None,
            deleted: true,
        });
        ui.groups_changed();
        assert_eq!(ui.outbox, [PalAction::List, PalAction::GroupsList]);
    }

    #[test]
    fn unsupported_paints_nothing() {
        let ui = PalsUi::default();
        assert_eq!(ui.supported, None);
        assert!(ui.ordered().is_empty());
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
}

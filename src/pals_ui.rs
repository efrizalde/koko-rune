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
//! surfaces, drag reorder, card context menu, working/
//! unread marks from thread state, and the
//! multi-computer filter land in their own lanes.
//! Preset portraits (`assets/pals/*.jpg`, `riri.webp`) are
//! not bundled yet: a preset avatar paints v1's own
//! fallback, the hue initial disc (`oklch(0.62 0.12 hue)`).

use rune::{Color, El, Icon, col, el, icon, row};
use serde_json::Value;

use crate::dock::Link;
use crate::pals_create::CreateForm;
use crate::pals_rpc::{PalAction, PalAvatar, PalOutcome, PalPreset, PalStatus};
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
    #[expect(dead_code, reason = "constructed by the pals feed lane")]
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
    pub groups: Vec<Group>,
    /// New Pal dialog open (`src/pals_create.rs`).
    pub create_open: bool,
    /// Create form state, reset on each open.
    pub create: Box<CreateForm>,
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
        // In-flight create/draft calls never settle.
        self.create.busy = false;
        self.create.describe_busy = false;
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
            Intent::NewPal => {
                if live == Link::Offline {
                    return refusal("Not connected to kokod \u{2014} a Pal was not created.");
                }
                *self.create = CreateForm::default();
                self.create_open = true;
                None
            }
            Intent::SetUpPals => refusal("Setting up Pals isn't in this build yet."),
            Intent::ImportPal => refusal("Importing a Pal isn't in this build yet."),
            Intent::NewGroup => refusal("Creating a group isn't in this build yet."),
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
                    self.presets = list.presets.clone();
                    self.pals = list.pals.iter().map(fold_pal).collect();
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
                members: vec!["riri".into(), "rhea".into(), "milo".into()],
                talking: true,
            }],
            selected_pal: Some("riri".to_owned()),
            ..Self::default()
        }
    }
}

/// One daemon Pal as a sidebar card. Mark precedence
/// is v1 `palMark`'s head (waiting, error, paused);
/// working/unread read thread live state and land
/// with that feed (owed), never guessed here.
fn fold_pal(pal: &crate::pals_rpc::Pal) -> Pal {
    Pal {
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
        mark: if pal.attention.is_some() {
            Mark::Waiting
        } else if pal.status == PalStatus::Error {
            Mark::Error
        } else if pal.status == PalStatus::Paused {
            Mark::Paused
        } else {
            Mark::None
        },
        created_at: pal.created_at.clone(),
        last_activity_at: pal.activity_at().to_owned(),
    }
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
fn ring_color(t: Tokens, mark: Mark) -> Color {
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
fn avatar(pal: &Pal, size: f32, ring: Option<Mark>, t: Tokens) -> El {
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
}

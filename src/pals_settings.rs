//! Pal settings drawer (v1 `6b5042c`
//! `pals/PalSettings.tsx` + `pals/PalModelControl.tsx` +
//! `packages/koko-client/src/pals.ts` form logic): an
//! 880-wide inset sheet, header identity + save state +
//! status pills (state / model / memory / chat apps,
//! each jumping to its page), a 196 rail (Profile,
//! Personality, About you, Memory, Model, Capabilities,
//! Chat apps, Advanced, Lifecycle) and one focused page.
//! The Heartbeat page (v1 9f61367 `pals/Heartbeat.tsx`,
//! client `palHeartbeat.ts`) sits between Capabilities
//! and Chat apps: opt-in switch with the consent copy
//! verbatim, interval presets (Quiet 4h / Balanced 1h /
//! Curious 30m) + custom minutes, quiet-hour selects,
//! ideas to revisit (forget / save), preview + Check
//! now, month tokens with the shared-budget copy, and
//! run history — every write one `pals.heartbeat`
//! naming the held revision. Quiet-hour selects cycle
//! on press (house Select first slice); the picker
//! popover is owed. History stamps paint ISO date+time
//! where v1 uses the locale string.
//! It saves on its own: 700ms after the last edit only
//! the changed fields go in `pals.update` with
//! `expected_version`; a version conflict re-reads
//! (`pals.get`) and rebases the user's edits onto the
//! newer copy ("Changed on another device. Your edits
//! are kept."); a field over its v1 limit blocks the
//! save and says so beside the field. The Memory page
//! mounts `pals_memory::pal_memory_section` (the Pal's
//! list + the shared About-you list, entry
//! list/search/edit/delete via `memory.*`). The Model
//! page picks an explicit agent + model + effort from
//! the live `providers.list` catalog — never a default
//! fallback (v1 `PalModelControl`); account-instance
//! picking and the picker popover are owed, the rows
//! here are the same choices inline. The Memory page
//! also mounts the Learning & routines rows (v1
//! `learning/LearningSettings.tsx` + `learning.ts`):
//! `pals.learning.get` on entry and on `pals.changed`
//! for this Pal, nightly/weekly switches through
//! `pals.learning.set`, last review + Run review now
//! (`pals.learning.run`); a method-not-found daemon
//! hides the rows, heading stays (v1). Profile is
//! v1's AvatarPicker (shared with Create): emoji
//! grid + another-emoji, preview disc press/drop,
//! a picked picture previews at once and uploads
//! (`pals.avatar.set` with the drawer's version,
//! the create flow's file rules); a refusal clears
//! the picked preview and names itself under the
//! picker (v1 toasts it).
//! The Chat apps page (v1 7d6028d
//! `pals/channels/{ChatApps,model,store}`) lists this
//! Pal's Telegram/Discord/Slack connections from
//! `pals.channels.list` (re-read on entry, reconnect
//! and `pals.channels.changed`; method-not-found
//! paints v1's newer-Koko line), adds one per press
//! (`pals.channels.create`), and every control saves
//! on its own: enable switch, setup steps, write-only
//! secure token boxes (`pals.channels.set_secrets`,
//! only non-empty trimmed boxes travel, cleared on
//! success), Check tokens (`pals.channels.test`),
//! owner/people/allowed-chat id boxes (v1 `parseIds`,
//! commit on Enter and blur, as the guest limit),
//! audience/group-reply/guest
//! radios, guest memory + reply limit (1..=50), and
//! two-press Remove (`pals.channels.delete`; the
//! armed "Remove for good" lapses after 4s, v1).
//! Refusals paint where they happened (v1
//! ProblemLine shape, daemon words kept).
//! Opened by secondary-pressing a
//! Pal card (v1 card menu's Settings item; the menu
//! itself is owed).

use rune::{Color, El, Icon, ScrollSpec, TextEdit, col, el, icon, row, text_input};
use serde_json::Value;

use crate::pals_rpc::{
    CreateChannel, HEARTBEAT_BUDGET, HEARTBEAT_CONSENT, HEARTBEAT_IDEA_MAX_CHARS,
    HEARTBEAT_INTERVAL_MAX, HEARTBEAT_INTERVAL_MIN, HEARTBEAT_PRESETS, HeartbeatAction,
    HeartbeatRun, PAL_DESCRIPTION_MAX_CHARS, PAL_NAME_MAX_CHARS, PAL_SOUL_MAX_CHARS,
    PAL_SYSTEM_PROMPT_MAX_CHARS, PAL_USER_CONTEXT_MAX_CHARS, Pal, PalAction, PalAvatar,
    PalCapabilities, PalChannel, PalChannelAudience, PalChannelGroupReplies, PalChannelGuestAccess,
    PalChannelProvider, PalChannelSecretState, PalChannelStatus, PalHeartbeat, PalIntention,
    PalLearningOutcome, PalLearningRun, PalLearningState, PalLifecycleAction, PalModel, PalOutcome,
    PalStatus, ProviderInstance, SetChannelSecrets, UpdateChannel, UpdatePal, heartbeat_hour,
};
use crate::settings::{On, button, select, switch};
use crate::{State, Tokens, font, glyph, label};

static CLOSE: Icon = glyph(
    "pal-settings-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static SPINNER: Icon = glyph(
    "pal-settings-spinner",
    r#"<path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#,
);
static CHECK: Icon = glyph(
    "pal-settings-check",
    r#"<path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// v1 `SAVE_DELAY_MS`.
const SAVE_DELAY_SECS: f64 = 0.7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Profile,
    Personality,
    AboutYou,
    Memory,
    Model,
    Capabilities,
    Heartbeat,
    ChatApps,
    Advanced,
    Lifecycle,
}

impl Page {
    fn id(self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::Personality => "personality",
            Self::AboutYou => "about-you",
            Self::Memory => "memory",
            Self::Model => "model",
            Self::Capabilities => "capabilities",
            Self::Heartbeat => "heartbeat",
            Self::ChatApps => "chat-apps",
            Self::Advanced => "advanced",
            Self::Lifecycle => "lifecycle",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Profile => "Profile",
            Self::Personality => "Personality",
            Self::AboutYou => "About you",
            Self::Memory => "Memory",
            Self::Model => "Model",
            Self::Capabilities => "Capabilities",
            Self::Heartbeat => "Heartbeat",
            Self::ChatApps => "Chat apps",
            Self::Advanced => "Advanced",
            Self::Lifecycle => "Lifecycle",
        }
    }
}

const CORE_PAGES: [Page; 8] = [
    Page::Profile,
    Page::Personality,
    Page::AboutYou,
    Page::Memory,
    Page::Model,
    Page::Capabilities,
    Page::Heartbeat,
    Page::ChatApps,
];
const SYSTEM_PAGES: [Page; 2] = [Page::Advanced, Page::Lifecycle];

/// What the drawer edits (v1 `PalForm`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Form {
    name: String,
    description: String,
    avatar: PalAvatar,
    hue: Option<u32>,
    soul: String,
    user_context: String,
    system_prompt: String,
    capabilities: PalCapabilities,
}

impl Form {
    fn of(pal: &Pal) -> Self {
        let p = &pal.profile;
        Self {
            name: p.name.clone(),
            description: p.description.clone(),
            avatar: p.avatar.clone(),
            hue: p.hue,
            soul: p.soul.clone(),
            user_context: p.user_context.clone(),
            system_prompt: p.system_prompt.clone(),
            capabilities: p.capabilities.clone(),
        }
    }

    /// Fields changed against `base`, v1 `PAL_FIELDS`
    /// order.
    fn changed(&self, base: &Self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.name != base.name {
            out.push("name");
        }
        if self.description != base.description {
            out.push("description");
        }
        if self.avatar != base.avatar {
            out.push("avatar");
        }
        if self.hue != base.hue {
            out.push("hue");
        }
        if self.soul != base.soul {
            out.push("soul");
        }
        if self.user_context != base.user_context {
            out.push("user_context");
        }
        if self.system_prompt != base.system_prompt {
            out.push("system_prompt");
        }
        if self.capabilities != base.capabilities {
            out.push("capabilities");
        }
        out
    }

    /// v1 `rebasePalForm`: start from `theirs`, put back
    /// every field changed since `base`.
    fn rebased(&self, base: &Self, theirs: &Self) -> Self {
        let mut next = theirs.clone();
        for field in self.changed(base) {
            match field {
                "name" => next.name.clone_from(&self.name),
                "description" => next.description.clone_from(&self.description),
                "avatar" => next.avatar.clone_from(&self.avatar),
                "hue" => next.hue = self.hue,
                "soul" => next.soul.clone_from(&self.soul),
                "user_context" => next.user_context.clone_from(&self.user_context),
                "system_prompt" => next.system_prompt.clone_from(&self.system_prompt),
                _ => next.capabilities.clone_from(&self.capabilities),
            }
        }
        next
    }
}

/// Characters as the daemon counts them (v1
/// `palCharCount`: Unicode scalar values).
fn char_count(text: &str) -> usize {
    text.chars().count()
}

/// v1 `overLimit` copy.
fn over_limit(label: &str, max: usize, text: &str) -> Option<String> {
    let count = char_count(text);
    (count > max).then(|| {
        format!(
            "{label} is {} of {} characters",
            grouped(count),
            grouped(max)
        )
    })
}

/// v1 `charCounter`: "1,204 / 12,000".
fn counter(text: &str, max: usize) -> String {
    format!("{} / {}", grouped(char_count(text)), grouped(max))
}

fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// What keeps the form from saving, by field (v1
/// `palFormProblems`).
fn problems(form: &Form) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if form.name.trim().is_empty() {
        out.push(("name", "Add a name".to_owned()));
    }
    for (field, label, max, text) in [
        ("name", "Name", PAL_NAME_MAX_CHARS, &form.name),
        (
            "description",
            "Introduction",
            PAL_DESCRIPTION_MAX_CHARS,
            &form.description,
        ),
        ("soul", "Personality", PAL_SOUL_MAX_CHARS, &form.soul),
        (
            "user_context",
            "What it knows about you",
            PAL_USER_CONTEXT_MAX_CHARS,
            &form.user_context,
        ),
        (
            "system_prompt",
            "System prompt",
            PAL_SYSTEM_PROMPT_MAX_CHARS,
            &form.system_prompt,
        ),
    ] {
        if let Some(problem) = over_limit(label, max, text)
            && !out.iter().any(|(f, _)| *f == field)
        {
            out.push((field, problem));
        }
    }
    out
}

/// v1 `hasExplicitPalModel` / `palModelLabel` (the
/// display-name lookup needs the catalog; the id is
/// what the pill shows until then).
fn model_label(model: &PalModel) -> String {
    match (&model.provider, &model.model) {
        (Some(_), Some(id)) if !id.is_empty() => match &model.effort {
            Some(effort) => format!("{id} · {}", crate::effort_label(effort)),
            None => id.clone(),
        },
        _ => "No model".to_owned(),
    }
}

fn has_model(model: &PalModel) -> bool {
    model.provider.is_some() && model.model.as_deref().is_some_and(|id| !id.is_empty())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Save {
    Idle,
    Saving,
    Saved,
    Conflict,
    Error,
}

/// What a settled drawer call asks the owner to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    None,
    Notice(String),
    /// Deleted: close the drawer.
    Close,
}

pub struct Drawer {
    pal_id: String,
    version: u32,
    status: PalStatus,
    built_in: bool,
    home_dir: String,
    pub page: Page,
    base: Form,
    /// Non-text form parts (avatar/hue/capabilities);
    /// text parts live in the edits below.
    avatar: PalAvatar,
    hue: Option<u32>,
    capabilities: PalCapabilities,
    name: TextEdit,
    description: TextEdit,
    soul: TextEdit,
    user_context: TextEdit,
    system_prompt: TextEdit,
    emoji: TextEdit,
    save: Save,
    error: String,
    notice: String,
    in_flight: bool,
    /// (base, sent) of the in-flight update, for the
    /// v1 settle rebase.
    sent: Option<(Form, Form)>,
    /// A conflict re-read is owed its notice on settle.
    conflict_read: bool,
    last_form: Form,
    dirty_since: Option<f64>,
    lifecycle_busy: Option<PalLifecycleAction>,
    /// Agent row the Model page shows.
    model_agent: usize,
    /// Learning switches/last runs, once
    /// `pals.learning.get` answers (v1 rows paint
    /// nothing until then).
    learning: Option<PalLearningState>,
    /// Daemon has no learning methods: rows hide.
    learning_unsupported: bool,
    /// Run review now pressed, awaiting its settle
    /// (v1 `starting` busy button).
    learning_starting: bool,
    /// Picture upload in flight (`pals.avatar.set`).
    avatar_busy: bool,
    /// Just-picked picture (v1 `picked`): its preview
    /// paints over the saved avatar until an emoji
    /// pick or a refusal clears it.
    avatar_picked: Option<crate::pals_create::PickedImage>,
    /// Last picture refusal, painted by the button.
    avatar_error: String,
    /// Heartbeat state as last read (the Pal copy);
    /// `None` until the daemon reports one — the page
    /// still paints the opt-in default (v1).
    heartbeat: Option<PalHeartbeat>,
    /// "New idea" box (v1 local text state).
    hb_idea: TextEdit,
    /// "Custom minutes" box.
    hb_custom: TextEdit,
    /// Custom interval row opened by hand (v1
    /// `customOpen`); a non-preset interval opens it
    /// on its own.
    hb_custom_open: bool,
    /// Chat-app connections for every Pal (v1 store
    /// keeps all, the page filters to this Pal).
    channels: Vec<PalChannel>,
    /// `None` until the first list answers; `false`
    /// on a daemon without chat apps (v1).
    channels_supported: Option<bool>,
    channels_loading: bool,
    channel_drafts: Vec<ChannelDraft>,
    /// Channel id (or `add:<provider>`) with a write
    /// in flight; its controls wait (v1 `busy`).
    channel_busy: Option<String>,
    /// Add-connection refusal (v1 page ProblemLine).
    channels_error: String,
    /// Last poll clock (seconds); press handlers arm
    /// the Remove confirm against it.
    clock: f64,
}

/// One connection card's local state (v1
/// `ChannelCard`/`TokenFields`/`IdField` state).
struct ChannelDraft {
    id: String,
    bot: TextEdit,
    app: TextEdit,
    owner: TextEdit,
    people: TextEdit,
    chats: TextEdit,
    limit: TextEdit,
    /// Saved words the id/limit boxes last synced
    /// from; a moved saved value re-seeds the box
    /// (v1 `useEffect` on the saved string), an
    /// unchanged re-read never clobbers typing.
    saved_owner: String,
    saved_people: String,
    saved_chats: String,
    saved_limit: String,
    steps: bool,
    /// Armed two-press Remove deadline on the
    /// drawer clock (v1 4s `confirmDelete` timer).
    confirm_until: Option<f64>,
    error: String,
    test_problem: String,
}

impl ChannelDraft {
    fn of(channel: &PalChannel) -> Self {
        Self {
            id: channel.id.clone(),
            bot: TextEdit::default(),
            app: TextEdit::default(),
            owner: TextEdit::new(format_ids(&channel.owner_user_ids)),
            people: TextEdit::new(format_ids(&channel.allowed_user_ids)),
            chats: TextEdit::new(format_ids(&channel.allowed_chat_ids)),
            limit: TextEdit::new(channel.guest_reply_limit.to_string()),
            saved_owner: format_ids(&channel.owner_user_ids),
            saved_people: format_ids(&channel.allowed_user_ids),
            saved_chats: format_ids(&channel.allowed_chat_ids),
            saved_limit: channel.guest_reply_limit.to_string(),
            // v1: steps start open for a fresh,
            // tokenless, turned-off connection.
            steps: !channel.enabled && channel.secrets.bot_token != PalChannelSecretState::Set,
            confirm_until: None,
            error: String::new(),
            test_problem: String::new(),
        }
    }

    fn sync(&mut self, channel: &PalChannel) {
        for (edit, saved, ids) in [
            (
                &mut self.owner,
                &mut self.saved_owner,
                &channel.owner_user_ids,
            ),
            (
                &mut self.people,
                &mut self.saved_people,
                &channel.allowed_user_ids,
            ),
            (
                &mut self.chats,
                &mut self.saved_chats,
                &channel.allowed_chat_ids,
            ),
        ] {
            let words = format_ids(ids);
            if *saved != words {
                *saved = words.clone();
                *edit = TextEdit::new(&words);
            }
        }
        let limit = channel.guest_reply_limit.to_string();
        if self.saved_limit != limit {
            self.saved_limit.clone_from(&limit);
            self.limit = TextEdit::new(&limit);
        }
    }
}

impl Drawer {
    pub fn open(pal: &Pal) -> Self {
        let form = Form::of(pal);
        Self {
            pal_id: pal.id.clone(),
            version: pal.version,
            status: pal.status.clone(),
            built_in: pal.built_in,
            home_dir: pal.home_dir.clone(),
            page: Page::Profile,
            avatar: form.avatar.clone(),
            hue: form.hue,
            capabilities: form.capabilities.clone(),
            name: TextEdit::new(&form.name),
            description: TextEdit::new(&form.description),
            soul: TextEdit::new(&form.soul),
            user_context: TextEdit::new(&form.user_context),
            system_prompt: TextEdit::new(&form.system_prompt),
            emoji: TextEdit::new(match &form.avatar {
                PalAvatar::Emoji { emoji } => emoji.as_str(),
                _ => "",
            }),
            base: form.clone(),
            last_form: form,
            save: Save::Idle,
            error: String::new(),
            notice: String::new(),
            in_flight: false,
            sent: None,
            conflict_read: false,
            dirty_since: None,
            lifecycle_busy: None,
            model_agent: 0,
            learning: None,
            learning_unsupported: false,
            learning_starting: false,
            avatar_busy: false,
            avatar_picked: None,
            avatar_error: String::new(),
            heartbeat: pal.heartbeat.clone(),
            hb_idea: TextEdit::default(),
            hb_custom: TextEdit::default(),
            hb_custom_open: false,
            channels: Vec::new(),
            channels_supported: None,
            channels_loading: false,
            channel_drafts: Vec::new(),
            channel_busy: None,
            channels_error: String::new(),
            clock: 0.0,
        }
    }

    pub fn is_pal(&self, pal_id: &str) -> bool {
        self.pal_id == pal_id
    }

    pub fn set_model_agent(&mut self, agent: usize) {
        self.model_agent = agent;
    }

    fn form(&self) -> Form {
        Form {
            name: self.name.text.clone(),
            description: self.description.text.clone(),
            avatar: self.avatar.clone(),
            hue: self.hue,
            soul: self.soul.text.clone(),
            user_context: self.user_context.text.clone(),
            system_prompt: self.system_prompt.text.clone(),
            capabilities: self.capabilities.clone(),
        }
    }

    fn set_form(&mut self, form: &Form) {
        self.avatar.clone_from(&form.avatar);
        self.hue = form.hue;
        self.capabilities.clone_from(&form.capabilities);
        // Only rewrite an edit whose text actually moves,
        // so the caret survives an adopt (v1 rebase keeps
        // the user's fields verbatim).
        for (edit, text) in [
            (&mut self.name, &form.name),
            (&mut self.description, &form.description),
            (&mut self.soul, &form.soul),
            (&mut self.user_context, &form.user_context),
            (&mut self.system_prompt, &form.system_prompt),
        ] {
            if edit.text != *text {
                *edit = TextEdit::new(text);
            }
        }
        self.last_form = form.clone();
    }

    fn blocked(&self, form: &Form) -> bool {
        let problems = problems(form);
        form.changed(&self.base)
            .iter()
            .any(|field| problems.iter().any(|(f, _)| f == field))
    }

    /// v1 `palUpdateParams`: only changed fields; an
    /// image avatar and a cleared hue never travel.
    fn update_params(&self, form: &Form) -> Option<UpdatePal> {
        let mut params = UpdatePal {
            pal_id: self.pal_id.clone(),
            expected_version: self.version,
            ..UpdatePal::default()
        };
        for field in form.changed(&self.base) {
            match field {
                "name" => params.name = Some(form.name.clone()),
                "description" => params.description = Some(form.description.clone()),
                "avatar" => {
                    if !form.avatar.is_image() {
                        params.avatar = Some(form.avatar.clone());
                    }
                }
                "hue" => params.hue = form.hue,
                "soul" => params.soul = Some(form.soul.clone()),
                "user_context" => params.user_context = Some(form.user_context.clone()),
                "system_prompt" => params.system_prompt = Some(form.system_prompt.clone()),
                _ => params.capabilities = Some(form.capabilities.clone()),
            }
        }
        (!params.is_empty()).then_some(params)
    }

    /// Autosave clock (v1 700ms debounce): returns the
    /// `pals.update` to queue when the form has been
    /// quiet long enough, unblocked and not in flight.
    pub fn tick(&mut self, now: f64) -> Option<PalAction> {
        // `retry` ticks at f64::MAX/2 to force the
        // debounce; that synthetic clock must not move
        // the real one or lapse a Remove confirm.
        if now < 1e12 {
            self.clock = now;
            for draft in &mut self.channel_drafts {
                if draft.confirm_until.is_some_and(|until| now >= until) {
                    draft.confirm_until = None;
                }
            }
        }
        let form = self.form();
        if form != self.last_form {
            self.last_form = form;
            self.dirty_since = Some(now);
            if self.save == Save::Error {
                self.save = Save::Idle;
            }
            return None;
        }
        if self.in_flight || self.save == Save::Error || self.blocked(&form) {
            return None;
        }
        let since = self.dirty_since?;
        if now - since < SAVE_DELAY_SECS {
            return None;
        }
        let params = self.update_params(&form)?;
        self.dirty_since = None;
        self.in_flight = true;
        self.save = Save::Saving;
        self.error.clear();
        self.sent = Some((self.base.clone(), form));
        Some(PalAction::Update(Box::new(params)))
    }

    /// Retry after an error (v1 header Retry).
    fn retry(&mut self) -> Option<PalAction> {
        if self.in_flight {
            return None;
        }
        self.save = Save::Idle;
        self.dirty_since = Some(0.0);
        self.tick(f64::MAX / 2.0)
    }

    /// Take a newer copy of the Pal (v1 `adopt`): the
    /// user's changes since `base` stay on top.
    pub fn adopt(&mut self, pal: &Pal) {
        if pal.id != self.pal_id {
            return;
        }
        // Heartbeat moves on its own revision, not the
        // profile version: sync it even when the
        // profile is unchanged.
        self.heartbeat.clone_from(&pal.heartbeat);
        if pal.version <= self.version {
            return;
        }
        self.version = pal.version;
        self.status.clone_from(&pal.status);
        self.built_in = pal.built_in;
        self.home_dir.clone_from(&pal.home_dir);
        let theirs = Form::of(pal);
        let rebased = self.form().rebased(&self.base, &theirs);
        self.base = theirs;
        self.set_form(&rebased);
        self.dirty_since = None;
    }

    /// Whether this drawer settles `action` itself (the
    /// shell's generic mutation notice stands down).
    pub fn wants(&self, action: &PalAction) -> bool {
        match action {
            PalAction::Update(params) => params.pal_id == self.pal_id,
            PalAction::Get { pal_id }
            | PalAction::Lifecycle { pal_id, .. }
            | PalAction::Delete { pal_id, .. }
            | PalAction::LearningGet { pal_id }
            | PalAction::LearningSet { pal_id, .. }
            | PalAction::LearningRun { pal_id }
            | PalAction::Heartbeat { pal_id, .. }
            | PalAction::AvatarSet { pal_id, .. } => pal_id == &self.pal_id,
            // Chat apps: the list is every Pal's (v1
            // store), writes name a held connection.
            PalAction::ChannelsList { .. } => true,
            PalAction::ChannelsCreate(params) => params.pal_id == self.pal_id,
            PalAction::ChannelsUpdate(params) => self.holds_channel(&params.channel_id),
            PalAction::ChannelsDelete { channel_id } | PalAction::ChannelsTest { channel_id } => {
                self.holds_channel(channel_id)
            }
            PalAction::ChannelsSetSecrets(params) => self.holds_channel(&params.channel_id),
            _ => false,
        }
    }

    fn holds_channel(&self, channel_id: &str) -> bool {
        self.channels.iter().any(|channel| channel.id == channel_id)
    }

    /// `pals.channels.list` on page entry / reconnect
    /// / `pals.channels.changed` (v1 feed); one read
    /// in flight at a time.
    pub fn channels_read(&mut self) -> Option<PalAction> {
        if self.channels_loading {
            return None;
        }
        self.channels_loading = true;
        Some(PalAction::ChannelsList { pal_id: None })
    }

    /// v1 store `put`: replace by id or append, and
    /// keep the card draft in step.
    fn put_channel(&mut self, channel: PalChannel) {
        match self
            .channel_drafts
            .iter_mut()
            .find(|draft| draft.id == channel.id)
        {
            Some(draft) => draft.sync(&channel),
            None => self.channel_drafts.push(ChannelDraft::of(&channel)),
        }
        match self.channels.iter_mut().find(|held| held.id == channel.id) {
            Some(held) => *held = channel,
            None => self.channels.push(channel),
        }
    }

    fn channel_error(&mut self, channel_id: &str, words: String) {
        if let Some(draft) = self
            .channel_drafts
            .iter_mut()
            .find(|draft| draft.id == channel_id)
        {
            draft.error = words;
        }
    }

    /// Settle one drawer call. Returns follow-up calls
    /// to queue plus what the owner paints.
    pub fn apply(
        &mut self,
        action: &PalAction,
        result: Result<Value, String>,
    ) -> (Vec<PalAction>, Settled) {
        match (action, result) {
            (PalAction::Update(_), Ok(value)) => {
                self.in_flight = false;
                if let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(&value) {
                    self.version = pal.version;
                    self.status.clone_from(&pal.status);
                    let theirs = Form::of(&pal);
                    if let Some((sent_base, sent)) = self.sent.take() {
                        // v1 settle: saved base is theirs
                        // with the sent fields as sent, so
                        // daemon normalization does not
                        // read as a fresh edit.
                        let mut saved_base = theirs.clone();
                        for field in sent.changed(&sent_base) {
                            match field {
                                "name" => saved_base.name.clone_from(&sent.name),
                                "description" => {
                                    saved_base.description.clone_from(&sent.description);
                                }
                                "avatar" => saved_base.avatar.clone_from(&sent.avatar),
                                "hue" => saved_base.hue = sent.hue,
                                "soul" => saved_base.soul.clone_from(&sent.soul),
                                "user_context" => {
                                    saved_base.user_context.clone_from(&sent.user_context);
                                }
                                "system_prompt" => {
                                    saved_base.system_prompt.clone_from(&sent.system_prompt);
                                }
                                _ => saved_base.capabilities.clone_from(&sent.capabilities),
                            }
                        }
                        let rebased = self.form().rebased(&sent_base, &theirs);
                        self.base = saved_base;
                        self.set_form(&rebased);
                    } else {
                        self.base = theirs;
                    }
                    self.save = Save::Saved;
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::Update(_), Err(reason)) => {
                self.in_flight = false;
                self.sent = None;
                if is_conflict(&reason) {
                    // v1: re-read, adopt, keep edits, say so.
                    self.conflict_read = true;
                    (
                        vec![PalAction::Get {
                            pal_id: self.pal_id.clone(),
                        }],
                        Settled::None,
                    )
                } else {
                    self.save = Save::Error;
                    self.error = reason;
                    (Vec::new(), Settled::None)
                }
            }
            (PalAction::Get { .. }, Ok(value)) => {
                if let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(&value) {
                    // A conflict re-read must adopt even at
                    // the same version the update named.
                    if self.conflict_read && pal.version == self.version {
                        self.version = pal.version.saturating_sub(1);
                    }
                    self.adopt(&pal);
                }
                if self.conflict_read {
                    self.conflict_read = false;
                    self.save = Save::Conflict;
                    self.notice = "Changed on another device. Your edits are kept.".to_owned();
                    // The rebased edits save again (v1
                    // effect re-runs on the new base).
                    self.dirty_since = Some(0.0);
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::Get { .. }, Err(reason)) => {
                self.conflict_read = false;
                self.save = Save::Error;
                self.error = reason;
                (Vec::new(), Settled::None)
            }
            (PalAction::Lifecycle { action: act, .. }, Ok(value)) => {
                let busy = self.lifecycle_busy.take();
                if let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(&value) {
                    self.status.clone_from(&pal.status);
                    if pal.version > self.version {
                        self.adopt(&pal);
                    }
                    if busy == Some(PalLifecycleAction::Restart) {
                        return (
                            Vec::new(),
                            Settled::Notice(format!("Restarted {}", pal.profile.name)),
                        );
                    }
                }
                let _ = act;
                (Vec::new(), Settled::None)
            }
            (PalAction::Lifecycle { .. }, Err(reason)) => {
                self.lifecycle_busy = None;
                (Vec::new(), Settled::Notice(reason))
            }
            (PalAction::Delete { .. }, Ok(_)) => (Vec::new(), Settled::Close),
            // Refusal stays on the shared delete dialog
            // (pals_ui owns its line); no second toast.
            (PalAction::Delete { .. }, Err(_)) => (Vec::new(), Settled::None),
            (
                PalAction::LearningGet { .. }
                | PalAction::LearningSet { .. }
                | PalAction::LearningRun { .. },
                Ok(value),
            ) => {
                self.learning_starting = false;
                if let Ok(PalOutcome::Learning(state)) = action.parse_outcome(&value)
                    && state.pal_id == self.pal_id
                {
                    // v1 `adopt`: the answer replaces the
                    // held state whole.
                    self.learning = Some(*state);
                    self.learning_unsupported = false;
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::LearningGet { .. }, Err(reason)) => {
                // v1 keeps the held state; only a
                // method-not-found daemon hides the rows.
                if is_unsupported(&reason) {
                    self.learning_unsupported = true;
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::LearningSet { .. }, Err(reason)) => (
                Vec::new(),
                Settled::Notice(format!("Couldn't change the learning settings. {reason}")),
            ),
            (PalAction::LearningRun { .. }, Err(reason)) => {
                self.learning_starting = false;
                (
                    Vec::new(),
                    Settled::Notice(format!(
                        "Couldn't review {}. {reason}",
                        self.learning_name()
                    )),
                )
            }
            (PalAction::Heartbeat { action: act, .. }, Ok(value)) => {
                if let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(&value) {
                    self.heartbeat.clone_from(&pal.heartbeat);
                    self.status.clone_from(&pal.status);
                }
                // v1 clears the idea box only on success.
                if matches!(act, HeartbeatAction::Remember { .. }) {
                    self.hb_idea = TextEdit::default();
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::Heartbeat { .. }, Err(reason)) => (
                Vec::new(),
                Settled::Notice(format!("Couldn't update heartbeat. {reason}")),
            ),
            (PalAction::AvatarSet { .. }, Ok(value)) => {
                self.avatar_busy = false;
                self.avatar_error.clear();
                if let Ok(PalOutcome::Pal(pal)) = action.parse_outcome(&value) {
                    // Adopt the newer copy (version +
                    // image avatar); edits since base
                    // stay on top, then re-read the
                    // list so the card paints it too.
                    self.adopt(&pal);
                }
                (vec![PalAction::List], Settled::None)
            }
            (PalAction::AvatarSet { .. }, Err(reason)) => {
                self.avatar_busy = false;
                self.avatar_picked = None;
                self.avatar_error = format!("Couldn't set the Pal's picture: {reason}");
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsList { .. }, Ok(value)) => {
                self.channels_loading = false;
                if let Ok(PalOutcome::Channels(channels)) = action.parse_outcome(&value) {
                    self.channels_supported = Some(true);
                    // Wholesale replace (v1 loadChannels);
                    // drafts for gone connections drop.
                    let ids: Vec<String> =
                        channels.iter().map(|channel| channel.id.clone()).collect();
                    self.channel_drafts.retain(|draft| ids.contains(&draft.id));
                    self.channels.clear();
                    for channel in channels {
                        self.put_channel(channel);
                    }
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsList { .. }, Err(reason)) => {
                self.channels_loading = false;
                if is_unsupported(&reason) {
                    self.channels_supported = Some(false);
                    self.channels.clear();
                    self.channel_drafts.clear();
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsCreate(params), Ok(value)) => {
                self.channel_busy = None;
                self.channels_error.clear();
                if let Ok(PalOutcome::Channel(channel)) = action.parse_outcome(&value) {
                    let _ = params;
                    self.put_channel(*channel);
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsCreate(params), Err(reason)) => {
                self.channel_busy = None;
                self.channels_error =
                    channel_refusal(&format!("add {}", params.provider.label()), &reason);
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsUpdate(params), Ok(value)) => {
                self.channel_busy = None;
                if let Ok(PalOutcome::Channel(channel)) = action.parse_outcome(&value) {
                    self.put_channel(*channel);
                }
                let _ = params;
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsUpdate(params), Err(reason)) => {
                self.channel_busy = None;
                let id = params.channel_id.clone();
                self.channel_error(&id, channel_refusal("save the connection", &reason));
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsSetSecrets(params), Ok(value)) => {
                self.channel_busy = None;
                let id = params.channel_id.clone();
                if let Ok(PalOutcome::Channel(channel)) = action.parse_outcome(&value) {
                    self.put_channel(*channel);
                }
                // v1 clears the boxes only on success;
                // the tokens never come back.
                if let Some(draft) = self.channel_drafts.iter_mut().find(|draft| draft.id == id) {
                    draft.bot = TextEdit::default();
                    draft.app = TextEdit::default();
                    draft.test_problem.clear();
                    draft.error.clear();
                }
                (Vec::new(), Settled::Notice("Saved the token".to_owned()))
            }
            (PalAction::ChannelsSetSecrets(params), Err(reason)) => {
                self.channel_busy = None;
                let id = params.channel_id.clone();
                self.channel_error(&id, channel_refusal("save the token", &reason));
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsTest { channel_id }, Ok(value)) => {
                self.channel_busy = None;
                let name = self
                    .channels
                    .iter()
                    .find(|channel| &channel.id == channel_id)
                    .map_or("The chat app", |channel| channel.provider.label())
                    .to_owned();
                if let Ok(PalOutcome::ChannelTest(result)) = action.parse_outcome(&value) {
                    if result.ok {
                        if let Some(draft) = self
                            .channel_drafts
                            .iter_mut()
                            .find(|draft| &draft.id == channel_id)
                        {
                            draft.test_problem.clear();
                        }
                        let words = match &result.bot_name {
                            Some(bot) => {
                                format!("{name} accepted the tokens for {bot}")
                            }
                            None => format!("{name} accepted the tokens"),
                        };
                        return (Vec::new(), Settled::Notice(words));
                    }
                    let problem = result
                        .problem
                        .unwrap_or_else(|| format!("{name} did not accept the tokens."));
                    if let Some(draft) = self
                        .channel_drafts
                        .iter_mut()
                        .find(|draft| &draft.id == channel_id)
                    {
                        draft.test_problem = problem;
                    }
                }
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsTest { channel_id }, Err(reason)) => {
                self.channel_busy = None;
                let id = channel_id.clone();
                self.channel_error(&id, channel_refusal("check the tokens", &reason));
                (Vec::new(), Settled::None)
            }
            (PalAction::ChannelsDelete { channel_id }, Ok(_)) => {
                self.channel_busy = None;
                let label = self
                    .channels
                    .iter()
                    .find(|channel| &channel.id == channel_id)
                    .map(|channel| channel.label.clone());
                self.channels.retain(|channel| &channel.id != channel_id);
                self.channel_drafts.retain(|draft| &draft.id != channel_id);
                match label {
                    Some(label) => (Vec::new(), Settled::Notice(format!("Removed {label}"))),
                    None => (Vec::new(), Settled::None),
                }
            }
            (PalAction::ChannelsDelete { channel_id }, Err(reason)) => {
                self.channel_busy = None;
                let id = channel_id.clone();
                if let Some(draft) = self.channel_drafts.iter_mut().find(|draft| draft.id == id) {
                    draft.confirm_until = None;
                }
                self.channel_error(&id, channel_refusal("remove the connection", &reason));
                (Vec::new(), Settled::None)
            }
            _ => (Vec::new(), Settled::None),
        }
    }

    /// A picked picture (v1 AvatarPicker upload):
    /// queue `pals.avatar.set` at the drawer's
    /// version. Busy-guarded; a second pick while
    /// one is in flight is dropped, not queued
    /// behind a version that is about to move.
    pub fn queue_avatar(&mut self, image: crate::pals_create::PickedImage) -> Option<PalAction> {
        if self.avatar_busy {
            return None;
        }
        self.avatar_busy = true;
        self.avatar_error.clear();
        let action = PalAction::AvatarSet {
            pal_id: self.pal_id.clone(),
            expected_version: self.version,
            mime: image.mime.clone(),
            data_base64: image.data_base64.clone(),
        };
        self.avatar_picked = Some(image);
        Some(action)
    }

    /// The Pal's saved name for learning copy (v1
    /// `pal.profile.name.trim() || 'this Pal'`).
    fn learning_name(&self) -> &str {
        let name = self.base.name.trim();
        if name.is_empty() { "this Pal" } else { name }
    }

    /// One `pals.heartbeat` write at the held
    /// revision (v1 `changeHeartbeat`: revision 0
    /// when the Pal has no heartbeat yet).
    fn heartbeat_action(&self, action: HeartbeatAction) -> PalAction {
        PalAction::Heartbeat {
            pal_id: self.pal_id.clone(),
            revision: self.heartbeat.as_ref().map_or(0, |h| h.revision),
            action,
        }
    }

    /// `pals.learning.get` for this Pal (v1
    /// `usePalLearning` read on mount / reconnect /
    /// `pals.changed`).
    pub fn learning_read(&self) -> PalAction {
        PalAction::LearningGet {
            pal_id: self.pal_id.clone(),
        }
    }

    /// Connection lost: an in-flight Run review now
    /// will never settle, so its busy guard clears
    /// (v1 `finally` on the rejected call).
    pub fn disconnected(&mut self) {
        self.learning_starting = false;
        self.avatar_busy = false;
        self.channels_loading = false;
        self.channel_busy = None;
    }

    /// Whether a `pals.changed` re-reads learning: the
    /// rows are mounted (Memory page) and the change
    /// names this Pal or none (v1 listener).
    pub fn learning_changed(&self, changed: &crate::pals_rpc::PalsChanged) -> bool {
        self.page == Page::Memory
            && changed
                .pal_id
                .as_deref()
                .is_none_or(|pal_id| pal_id == self.pal_id)
    }

    /// Seeded scene drawer (pal-settings snaps): Riri
    /// with a persona, a model and memory on.
    pub fn seeded() -> Self {
        let mut drawer = Self::open(&crate::pals_ui::seeded_pal());
        drawer.learning = Some(PalLearningState {
            pal_id: drawer.pal_id.clone(),
            nightly_review: true,
            memory_enabled: true,
            weekly_tidy: true,
            running: false,
            last_review: Some(PalLearningRun {
                job: crate::pals_rpc::PalLearningJob::Review,
                started_at: "2026-12-25T03:00:00Z".to_owned(),
                finished_at: Some("2026-12-25T03:04:00Z".to_owned()),
                outcome: PalLearningOutcome::Updated,
                manual: false,
                summary: Some("Kept 2 memories and updated 1 skill.".to_owned()),
            }),
            last_tidy: None,
        });
        drawer.heartbeat = Some(PalHeartbeat {
            revision: 3,
            enabled: true,
            interval_minutes: 60,
            quiet_start: 0,
            quiet_end: 8,
            next_at: Some("2026-12-26T10:00:00Z".to_owned()),
            intentions: vec![PalIntention {
                id: "seed-idea".to_owned(),
                text: "Ask about the balcony plants".to_owned(),
                due: "2026-12-27T09:00:00Z".to_owned(),
                expires: "2027-01-03T09:00:00Z".to_owned(),
            }],
            history: vec![HeartbeatRun {
                at: "2026-12-26T09:00:00Z".to_owned(),
                outcome: "suggested".to_owned(),
                tokens: 812,
            }],
            message: None,
            month_tokens: 12_345,
            preview: "Next check in about an hour".to_owned(),
        });
        drawer.channels_supported = Some(true);
        for channel in [
            PalChannel {
                id: "seed-telegram".to_owned(),
                pal_id: drawer.pal_id.clone(),
                provider: PalChannelProvider::Telegram,
                label: "Riri on Telegram".to_owned(),
                enabled: true,
                status: PalChannelStatus::Connected,
                status_reason: None,
                bot_name: Some("@riri_bot".to_owned()),
                owner_user_ids: vec!["111".to_owned()],
                audience: PalChannelAudience::Owner,
                allowed_user_ids: Vec::new(),
                allowed_chat_ids: Vec::new(),
                group_replies: PalChannelGroupReplies::Mentioned,
                guest_access: PalChannelGuestAccess::AskOwner,
                guest_memory: false,
                guest_reply_limit: 5,
                secrets: crate::pals_rpc::PalChannelSecrets {
                    bot_token: PalChannelSecretState::Set,
                    app_token: None,
                },
                created_at: "2026-12-20T09:00:00Z".to_owned(),
                updated_at: "2026-12-20T09:00:00Z".to_owned(),
            },
            PalChannel {
                id: "seed-slack".to_owned(),
                pal_id: drawer.pal_id.clone(),
                provider: PalChannelProvider::Slack,
                label: "Riri on Slack".to_owned(),
                enabled: false,
                status: PalChannelStatus::Stopped,
                status_reason: None,
                bot_name: None,
                owner_user_ids: Vec::new(),
                audience: PalChannelAudience::Listed,
                allowed_user_ids: vec!["U222".to_owned()],
                allowed_chat_ids: vec!["C333".to_owned()],
                group_replies: PalChannelGroupReplies::Ambient,
                guest_access: PalChannelGuestAccess::AskOwner,
                guest_memory: false,
                guest_reply_limit: 5,
                secrets: crate::pals_rpc::PalChannelSecrets {
                    bot_token: PalChannelSecretState::Missing,
                    app_token: Some(PalChannelSecretState::Missing),
                },
                created_at: "2026-12-20T09:00:00Z".to_owned(),
                updated_at: "2026-12-20T09:00:00Z".to_owned(),
            },
        ] {
            drawer.put_channel(channel);
        }
        drawer
    }
}

/// The RPC code is lost on the call path (message only),
/// so v1's conflict check matches the text (house
/// pattern, pals_memory).
fn is_conflict(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("conflict") || lower.contains("-32004") || lower.contains("version")
}

/// v1 `isMethodNotFound`, message-text match (the RPC
/// code is lost on the call path, house pattern).
fn is_unsupported(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("method not found") || lower.contains("-32601")
}

/// v1 `learningRunOutcome` (client `palLearning.ts`).
fn learning_outcome(run: &PalLearningRun) -> &'static str {
    match run.outcome {
        PalLearningOutcome::Running => "Running now",
        PalLearningOutcome::Updated => "Updated memories or skills",
        PalLearningOutcome::NoChanges => "Nothing to change",
        PalLearningOutcome::Failed => "Did not finish",
        PalLearningOutcome::Unknown(_) => "Did not finish",
    }
}

/// Epoch seconds for an ISO stamp (`Z` or `±hh:mm`
/// offset), or `None` when it does not parse.
fn iso_epoch(iso: &str) -> Option<i64> {
    let bytes = iso.as_bytes();
    if bytes.len() < 19 || bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return None;
    }
    let num = |from: usize, len: usize| iso.get(from..from + len)?.parse::<i64>().ok();
    let (year, month, day) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (hour, minute, second) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let mut epoch = days * 86_400 + hour * 3600 + minute * 60 + second;
    // Trailing offset shifts back to UTC; `Z`/absent is
    // already UTC (daemon stamps).
    if let Some(tail) = iso.get(19..)
        && let Some(at) = tail.find(['+', '-'])
        && let Some(offset) = tail.get(at..)
        && offset.len() >= 6
    {
        let sign = if offset.starts_with('-') { -1 } else { 1 };
        let oh = offset.get(1..3)?.parse::<i64>().ok()?;
        let om = offset.get(4..6)?.parse::<i64>().ok()?;
        epoch -= sign * (oh * 3600 + om * 60);
    }
    Some(epoch)
}

/// v1 `when` over `relativeTime`: "just now", "5m
/// ago", or "on Dec 3" once five weeks out.
fn learning_when(iso: &str, now: i64) -> String {
    let Some(at) = iso_epoch(iso) else {
        return String::new();
    };
    let secs = (now - at).max(0);
    if secs < 45 {
        return "just now".to_owned();
    }
    let round = |value: i64, unit: i64| (value + unit / 2) / unit;
    let minutes = round(secs, 60);
    if minutes < 60 {
        return format!("{minutes}m ago");
    }
    let hours = round(minutes, 60);
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = round(hours, 24);
    if days < 7 {
        return format!("{days}d ago");
    }
    let weeks = round(days, 7);
    if weeks < 5 {
        return format!("{weeks}w ago");
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = iso
        .get(5..7)
        .and_then(|m| m.parse::<usize>().ok())
        .filter(|m| (1..=12).contains(m));
    let day = iso.get(8..10).and_then(|d| d.parse::<u32>().ok());
    match (month, day) {
        (Some(month), Some(day)) => format!("on {} {day}", MONTHS[month - 1]),
        _ => String::new(),
    }
}

/// v1 last-review line: running wins, then the last
/// run, else no review yet.
fn learning_last_line(state: &PalLearningState, now: i64) -> String {
    if state.running {
        return "Reviewing now".to_owned();
    }
    match &state.last_review {
        Some(last) => format!(
            "Last review {}: {}",
            learning_when(last.finished_at.as_deref().unwrap_or(&last.started_at), now),
            learning_outcome(last)
        ),
        None => "No review yet".to_owned(),
    }
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn save_words(drawer: &Drawer, t: Tokens) -> El {
    if !drawer.notice.is_empty() {
        return label(&format!("· {}", drawer.notice), 11.5, 400.0, t.dim(0.65));
    }
    if drawer.blocked(&drawer.form()) {
        return label("· Fix marked field", 11.5, 400.0, t.red);
    }
    match drawer.save {
        Save::Saving => label("· Saving…", 11.5, 400.0, t.dim(0.65)),
        Save::Saved => row()
            .items_center()
            .gap(4.0)
            .child(label("·", 11.5, 400.0, t.dim(0.65)))
            .child(icon(&CHECK, 11.0).color(t.dim(0.65)))
            .child(label("Saved", 11.5, 400.0, t.dim(0.65))),
        Save::Error => label("· Not saved", 11.5, 400.0, t.red),
        Save::Idle | Save::Conflict => el(),
    }
}

fn pill(
    key: &str,
    text: &str,
    dot: Option<Color>,
    fg: Color,
    active: On,
    page: Page,
    t: Tokens,
) -> El {
    let mut out = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .a11y_selected(active == On::Yes)
        .h(25.0)
        .items_center()
        .gap(5.0)
        .pl(9.0)
        .pr(10.0)
        .radius(999.0)
        .border(1.0, t.wash(if active == On::Yes { 0.16 } else { 0.08 }))
        .fill(if active == On::Yes {
            t.accent().alpha(if t.dark { 0.18 } else { 0.12 })
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.06))
        .on_press(move |s: &mut State| set_page(s, page));
    if let Some(dot) = dot {
        out = out.child(el().size(6.0, 6.0).radius(3.0).fill(dot));
    }
    out.child(label(text, 11.5, 500.0, fg).truncate())
}

/// Switch page; the Memory page reads its lists on
/// entry (v1 mounts `SavedMemories` there).
fn set_page(s: &mut State, page: Page) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    drawer.page = page;
    if page == Page::ChatApps
        && let Some(read) = drawer.channels_read()
    {
        s.pals_ui.queue(read);
    }
    if page == Page::Memory {
        let pal_id = drawer.pal_id.clone();
        // v1 mounts `PalLearningRows` here: read the
        // learning state on entry.
        let read = drawer.learning_read();
        s.pals_ui.queue(read);
        for call in s.settings.memory.open_pal(&pal_id) {
            s.settings.queue_call(crate::settings::Call::Memory(call));
        }
    }
}

fn rail_item(page: Page, selected: On, danger: On, t: Tokens) -> El {
    let fg = if danger == On::Yes && selected == On::No {
        t.red
    } else if selected == On::Yes {
        t.text
    } else {
        t.dim(0.68)
    };
    row()
        .key(format!("pal-settings-jump-{}", page.id()))
        .role("button")
        .label(page.label().to_owned())
        .a11y_selected(selected == On::Yes)
        .h(34.0)
        .items_center()
        .px(10.0)
        .radius(9.0)
        .fill(if selected == On::Yes {
            t.wash(0.09)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(if selected == On::Yes { 0.09 } else { 0.05 }))
        .on_press(move |s: &mut State| set_page(s, page))
        .child(label(
            page.label(),
            13.0,
            if selected == On::Yes { 600.0 } else { 500.0 },
            fg,
        ))
}

fn section(title: &str, description: &str, t: Tokens) -> El {
    col()
        .gap(3.0)
        .child(label(title, 17.0, 600.0, t.text).font(font(17.0, 600.0).lh(22.0)))
        .child(
            label(description, 13.0, 400.0, t.dim(0.68))
                .font(font(13.0, 400.0).lh(19.0))
                .wrap(),
        )
}

/// v1 `PalField`: label, problem (red, beside it) or
/// counter, control, hint.
fn field(
    title: &str,
    problem: Option<String>,
    counter: Option<String>,
    hint: Option<&str>,
    control: El,
    t: Tokens,
) -> El {
    let mut head = row()
        .items_center()
        .gap(8.0)
        .child(label(title, 13.0, 500.0, t.text))
        .child(el().grow(1.0));
    if let Some(problem) = &problem {
        head = head.child(label(problem, 12.0, 400.0, t.red).truncate());
    } else if let Some(counter) = counter {
        head = head.child(label(&counter, 12.0, 400.0, t.dim(0.55)));
    }
    let mut out = col().gap(6.0).child(head).child(control);
    if let Some(hint) = hint {
        out = out.child(label(hint, 12.0, 400.0, t.dim(0.62)).wrap());
    }
    out
}

fn text_box(
    key: &str,
    edit: &TextEdit,
    title: &str,
    shape: (f32, On, On),
    pick: fn(&mut Drawer) -> &mut TextEdit,
    t: Tokens,
) -> El {
    let (height, single, invalid) = shape;
    let mut input = text_input(edit, font(13.0, 400.0))
        .key(key.to_owned())
        .label(title.to_owned())
        .color(t.text)
        .on_edit(move |s: &mut State| {
            // The drawer is open while its fields paint;
            // a closed drawer edits a scratch that the
            // next open replaces.
            pick(
                s.pals_settings
                    .get_or_insert_with(|| Box::new(Drawer::seeded())),
            )
        })
        .grow(1.0)
        .shrink();
    if single == On::Yes {
        input = input.single_line();
    }
    col()
        .h(height)
        .px(10.0)
        .py(8.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(
            1.0,
            if invalid == On::Yes {
                t.red
            } else {
                t.wash(0.09)
            },
        )
        .child(input)
}

fn problem_of<'a>(problems: &'a [(&'static str, String)], field: &str) -> Option<&'a str> {
    problems
        .iter()
        .find(|(f, _)| *f == field)
        .map(|(_, words)| words.as_str())
}

fn card(body: El, t: Tokens) -> El {
    col()
        .radius(12.0)
        .fill(t.settings_card)
        .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
        .child(body)
}

fn switch_row(
    key: &str,
    title: &str,
    description: &str,
    on: On,
    divider: On,
    flip: fn(&mut PalCapabilities),
    t: Tokens,
) -> El {
    let out = row()
        .items_center()
        .gap(16.0)
        .px(16.0)
        .py(13.0)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(label(title, 13.5, 500.0, t.text))
                .child(label(description, 12.5, 400.0, t.dim(0.68)).wrap()),
        )
        .child(switch(key, on, t, move |s: &mut State| {
            if let Some(drawer) = &mut s.pals_settings {
                flip(&mut drawer.capabilities);
            }
        }));
    if divider == On::Yes {
        col()
            .child(el().h(1.0).fill(t.wash(0.07)).mx(16.0))
            .child(out)
    } else {
        col().child(out)
    }
}

/// Profile avatar picker (v1 `AvatarPicker` in
/// PalSettings Profile): preview is the just-picked
/// picture over the saved avatar (v1
/// `picked?.preview ?? savedImage`), emoji picks
/// clear the picked picture, an image pick uploads
/// at once (`pals.avatar.set` at the drawer's
/// version), refusal paints under the picker.
fn avatar_picker(drawer: &Drawer, form: &Form, t: Tokens) -> El {
    let current = match &drawer.avatar {
        PalAvatar::Emoji { emoji } => Some(emoji.as_str()),
        _ => None,
    };
    let preview = match drawer
        .avatar_picked
        .as_ref()
        .and_then(|image| image.preview.as_ref())
    {
        Some(pixels) => crate::pals_portraits::pixels_el(pixels, 56.0, 28.0, t),
        None => crate::pals_ui::avatar_for(
            &form.name,
            &drawer.pal_id,
            &drawer.avatar,
            drawer.hue,
            drawer.built_in.into(),
            56.0,
            None,
            t,
        ),
    };
    let mut picker = col().gap(8.0).child(crate::pals_create::avatar_picker(
        "pal-settings-avatar",
        preview,
        current,
        &drawer.emoji,
        &drawer.avatar_error,
        drawer
            .avatar_picked
            .as_ref()
            .map(|image| image.name.as_str()),
        drawer.avatar_busy.into(),
        drawer.avatar.is_image().into(),
        t,
        settings_pick_emoji,
        settings_custom_emoji,
        settings_pick_image,
        settings_avatar_error,
    ));
    if drawer.avatar_busy {
        picker = picker.child(label(
            "Uploading the picture\u{2026}",
            12.0,
            400.0,
            t.dim(0.62),
        ));
    }
    picker
}

/// Settings emoji pick (v1 `onEmoji`): clears the
/// picked picture, edits the avatar (autosave
/// carries it).
fn settings_pick_emoji(s: &mut State, emoji: &str) {
    if let Some(drawer) = &mut s.pals_settings {
        drawer.avatar_picked = None;
        drawer.avatar = PalAvatar::Emoji {
            emoji: emoji.to_owned(),
        };
    }
}

/// Settings another-emoji edit (v1 `onChange`).
fn settings_custom_emoji(s: &mut State) -> &mut TextEdit {
    let text = s
        .pals_settings
        .as_ref()
        .map(|drawer| drawer.emoji.text.clone())
        .unwrap_or_default();
    if let Some(emoji) = crate::pals_create::first_emoji(&text) {
        settings_pick_emoji(s, &emoji);
    }
    // The drawer is open while its picker paints; a
    // closed drawer edits a scratch (text_box shape).
    &mut s
        .pals_settings
        .get_or_insert_with(|| Box::new(Drawer::seeded()))
        .emoji
}

/// Settings image pick (v1 `onImage` ->
/// `uploadImage`): queue the set at once.
fn settings_pick_image(s: &mut State, image: crate::pals_create::PickedImage) {
    let action = s
        .pals_settings
        .as_mut()
        .and_then(|drawer| drawer.queue_avatar(image));
    if let Some(action) = action {
        s.pals_ui.queue(action);
    }
}

fn settings_avatar_error(s: &mut State, reason: String) {
    if let Some(drawer) = &mut s.pals_settings {
        drawer.avatar_error = reason;
    }
}

fn profile_page(
    drawer: &Drawer,
    form: &Form,
    problems: &[(&'static str, String)],
    t: Tokens,
) -> El {
    col()
        .gap(16.0)
        .child(section(
            "Profile",
            "How this Pal appears in your sidebar and chat header.",
            t,
        ))
        .child(avatar_picker(drawer, form, t))
        .child(field(
            "Name",
            problem_of(problems, "name").map(str::to_owned),
            None,
            None,
            text_box(
                "pal-settings-name-input",
                &drawer.name,
                "Name",
                (
                    32.0,
                    On::Yes,
                    problem_of(problems, "name")
                        .map(str::to_owned)
                        .is_some()
                        .into(),
                ),
                |d| &mut d.name,
                t,
            ),
            t,
        ))
        .child(field(
            "Self-introduction",
            problem_of(problems, "description").map(str::to_owned),
            (!form.description.is_empty())
                .then(|| counter(&form.description, PAL_DESCRIPTION_MAX_CHARS)),
            None,
            text_box(
                "pal-settings-description-input",
                &drawer.description,
                "Self-introduction",
                (
                    64.0,
                    On::No,
                    problem_of(problems, "description")
                        .map(str::to_owned)
                        .is_some()
                        .into(),
                ),
                |d| &mut d.description,
                t,
            ),
            t,
        ))
}

fn model_page(s: &State, drawer: &Drawer, t: Tokens) -> El {
    let model = &drawer.capabilities.model;
    let chosen = has_model(model);
    let agents = crate::agent_count(s);
    let mut agent_rows = col().gap(2.0);
    for agent in 0..agents {
        let kind = crate::agent_kind(s, agent).to_owned();
        if kind == "acp" {
            continue;
        }
        let available = s.catalog.get(agent).is_none_or(|row| row.available);
        if !available {
            continue;
        }
        let selected = drawer.model_agent == agent;
        let name = crate::agent_name(s, agent).to_owned();
        agent_rows = agent_rows.child(
            row()
                .key(format!("pal-settings-agent-{kind}"))
                .role("button")
                .label(name.clone())
                .a11y_selected(selected)
                .h(34.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(if selected {
                    t.wash(0.09)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    let models = crate::models_for(s, agent);
                    let picked = models
                        .iter()
                        .find(|m| m.is_default)
                        .or_else(|| models.first())
                        .map(|m| m.id.clone());
                    let provider = ProviderInstance {
                        kind: crate::agent_kind(s, agent).to_owned(),
                        instance: crate::agent_instance(s, agent),
                    };
                    if let Some(drawer) = &mut s.pals_settings {
                        drawer.model_agent = agent;
                        let effort = if picked.is_some() {
                            drawer.capabilities.model.effort.clone()
                        } else {
                            None
                        };
                        drawer.capabilities.model = PalModel {
                            provider: Some(provider),
                            model: picked,
                            effort,
                        };
                    }
                })
                .child(label(&name, 13.0, if selected { 600.0 } else { 500.0 }, t.text).grow(1.0))
                .child(if selected && chosen {
                    icon(&CHECK, 13.0).color(t.dim(0.7))
                } else {
                    el()
                }),
        );
    }
    let chosen_label = model_label(model);
    let models = crate::models_for(s, drawer.model_agent);
    let mut model_rows = col().gap(2.0);
    if models.is_empty() {
        model_rows = model_rows.child(
            label(
                "No models reported for this agent yet. Pick another agent, or check it in Settings > Agents.",
                13.0,
                400.0,
                t.dim(0.68),
            )
            .wrap(),
        );
    }
    for choice in &models {
        let selected = model.model.as_deref() == Some(choice.id.as_str())
            && model
                .provider
                .as_ref()
                .is_some_and(|p| p.kind == crate::agent_kind(s, drawer.model_agent));
        let id = choice.id.clone();
        let mut row_el = row()
            .key(format!("pal-settings-model-{id}"))
            .role("button")
            .label(choice.name.clone())
            .a11y_selected(selected)
            .items_center()
            .gap(10.0)
            .px(10.0)
            .py(7.0)
            .radius(8.0)
            .fill(if selected {
                t.wash(0.09)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| {
                let provider = ProviderInstance {
                    kind: crate::agent_kind(
                        s,
                        s.pals_settings.as_ref().map_or(0, |d| d.model_agent),
                    )
                    .to_owned(),
                    instance: crate::agent_instance(
                        s,
                        s.pals_settings.as_ref().map_or(0, |d| d.model_agent),
                    ),
                };
                if let Some(drawer) = &mut s.pals_settings {
                    drawer.capabilities.model.provider = Some(provider);
                    drawer.capabilities.model.model = Some(id.clone());
                }
            })
            .child(
                col().grow(1.0).shrink().gap(1.0).child(
                    label(
                        &choice.name,
                        13.0,
                        if selected { 600.0 } else { 500.0 },
                        t.text,
                    )
                    .truncate(),
                ),
            );
        if !choice.desc.is_empty() {
            row_el = row_el.child(label(&choice.desc, 12.0, 400.0, t.dim(0.6)).truncate());
        }
        if selected {
            row_el = row_el.child(icon(&CHECK, 13.0).color(t.dim(0.7)));
        }
        model_rows = model_rows.child(row_el);
    }
    // Effort chips for the chosen model (v1 picker
    // effort row, inline).
    let efforts = models
        .iter()
        .find(|m| Some(m.id.as_str()) == model.model.as_deref())
        .map(|m| m.efforts.clone())
        .unwrap_or_default();
    let mut body = col()
        .gap(16.0)
        .child(section(
            "Model",
            "Every Pal runs on an explicitly chosen agent and model — never a default fallback.",
            t,
        ))
        .child(
            row()
                .items_center()
                .gap(12.0)
                .padding(12.0)
                .radius(12.0)
                .fill(t.settings_card)
                .border(
                    1.0,
                    if chosen {
                        t.wash(0.08)
                    } else {
                        t.accent().alpha(0.4)
                    },
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label(
                            if chosen {
                                &chosen_label
                            } else {
                                "Choose a model"
                            },
                            13.0,
                            600.0,
                            t.text,
                        ))
                        .child(label(
                            if chosen {
                                "Change the agent, model or effort below."
                            } else {
                                "Pick an agent & model"
                            },
                            11.5,
                            400.0,
                            t.dim(0.68),
                        )),
                )
                .child(label(
                    if chosen { "Change" } else { "Select" },
                    11.5,
                    600.0,
                    t.dim(0.7),
                )),
        )
        .child(field(
            "Agent",
            None,
            None,
            None,
            card(agent_rows.padding(6.0), t),
            t,
        ))
        .child(field(
            "Model",
            None,
            None,
            None,
            card(model_rows.padding(6.0), t),
            t,
        ));
    if !efforts.is_empty() {
        let mut chips = row().gap(6.0);
        for effort in efforts {
            let selected = model.effort.as_deref() == Some(effort.as_str());
            let words = crate::effort_label(&effort);
            chips = chips.child(
                row()
                    .key(format!("pal-settings-effort-{effort}"))
                    .role("button")
                    .label(words.clone())
                    .a11y_selected(selected)
                    .h(26.0)
                    .items_center()
                    .px(10.0)
                    .radius(999.0)
                    .fill(if selected { t.wash(0.12) } else { t.wash(0.05) })
                    .hover(t.wash(0.09))
                    .on_press(move |s: &mut State| {
                        if let Some(drawer) = &mut s.pals_settings {
                            drawer.capabilities.model.effort = Some(effort.clone());
                        }
                    })
                    .child(label(
                        &words,
                        12.0,
                        if selected { 600.0 } else { 500.0 },
                        t.text,
                    )),
            );
        }
        body = body.child(field("Effort", None, None, None, chips, t));
    }
    body
}

fn lifecycle_page(drawer: &Drawer, form: &Form, t: Tokens) -> El {
    let paused = drawer.status == PalStatus::Paused;
    let name = if form.name.trim().is_empty() {
        "this Pal".to_owned()
    } else {
        form.name.trim().to_owned()
    };
    col()
        .gap(16.0)
        .child(section("Lifecycle", "Pause, restart, or remove this Pal.", t))
        .child(card(
            col()
                .child(
                    row()
                        .items_center()
                        .gap(16.0)
                        .px(16.0)
                        .py(14.0)
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(label(if paused { "Paused" } else { "Running" }, 13.5, 500.0, t.text))
                                .child(
                                    label(
                                        if paused {
                                            "It answers nothing and runs no routines until you resume it."
                                        } else {
                                            "Pause to stop it answering and running routines."
                                        },
                                        12.5,
                                        400.0,
                                        t.dim(0.68),
                                    )
                                    .wrap(),
                                ),
                        )
                        .child(button(
                            "pal-lifecycle-pause",
                            if paused { "Resume" } else { "Pause" },
                            t,
                            move |s: &mut State| {
                                if let Some(drawer) = &mut s.pals_settings
                                    && drawer.lifecycle_busy.is_none()
                                {
                                    let act = if paused {
                                        PalLifecycleAction::Resume
                                    } else {
                                        PalLifecycleAction::Pause
                                    };
                                    drawer.lifecycle_busy = Some(act.clone());
                                    s.pals_ui.queue(PalAction::Lifecycle {
                                        pal_id: drawer.pal_id.clone(),
                                        action: act,
                                    });
                                }
                            },
                        )),
                )
                .child(
                    row()
                        .items_center()
                        .gap(16.0)
                        .px(16.0)
                        .py(14.0)
                        .border(1.0, t.wash(0.07))
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(label("Restart", 13.5, 500.0, t.text))
                                .child(
                                    label(
                                        "Starts its session again with the latest settings. The conversation stays.",
                                        12.5,
                                        400.0,
                                        t.dim(0.68),
                                    )
                                    .wrap(),
                                ),
                        )
                        .child(button("pal-lifecycle-restart", "Restart", t, |s: &mut State| {
                            if let Some(drawer) = &mut s.pals_settings
                                && drawer.lifecycle_busy.is_none()
                            {
                                drawer.lifecycle_busy = Some(PalLifecycleAction::Restart);
                                s.pals_ui.queue(PalAction::Lifecycle {
                                    pal_id: drawer.pal_id.clone(),
                                    action: PalLifecycleAction::Restart,
                                });
                            }
                        })),
                ),
            t,
        ))
        .child(
            col()
                .radius(12.0)
                .fill(t.red.alpha(if t.dark { 0.06 } else { 0.035 }))
                .border(1.0, t.red.alpha(if t.dark { 0.28 } else { 0.24 }))
                .child(
                    row()
                        .items_center()
                        .gap(16.0)
                        .px(16.0)
                        .py(14.0)
                        .child(
                            col()
                                .grow(1.0)
                                .shrink()
                                .gap(2.0)
                                .child(label("Delete Pal", 13.5, 500.0, t.text))
                                .child(
                                    label(
                                        if drawer.built_in {
                                            "Removes its settings and memory. A fresh built-in Pal returns the next time you use Pals."
                                        } else {
                                            "Removes its settings and memory for good."
                                        },
                                        12.5,
                                        400.0,
                                        t.dim(0.68),
                                    )
                                    .wrap(),
                                ),
                        )
                        .child(button("pal-lifecycle-delete", "Delete…", t, {
                            let (pal_id, name, built_in) =
                                (drawer.pal_id.clone(), name, drawer.built_in);
                            move |s: &mut State| {
                                // v1 `askDeletePal`: the shared
                                // AlertDialog, not an inline card.
                                s.pals_ui.ask_delete_from(
                                    pal_id.clone(),
                                    name.clone(),
                                    built_in.into(),
                                    Some("pal-lifecycle-delete".to_owned()),
                                );
                            }
                        })),
                ),
        )
}

/// One learning switch row (v1 `Row`): title 14/500,
/// description 13 muted, switch trailing. A disabled
/// switch paints dimmed and presses do nothing (v1
/// kit Switch disabled).
fn learning_row(
    key: &'static str,
    title: &str,
    description: String,
    checked: On,
    disabled: On,
    press: fn(&mut State),
    t: Tokens,
) -> El {
    row()
        .items_center()
        .gap(16.0)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(2.0)
                .child(label(title, 14.0, 500.0, t.text).font(font(14.0, 500.0).lh(20.0)))
                .child(
                    label(&description, 13.0, 400.0, t.dim(0.75))
                        .font(font(13.0, 400.0).lh(18.0))
                        .wrap(),
                ),
        )
        .child(
            switch(key, checked, t, move |s: &mut State| {
                if disabled == On::No {
                    press(s);
                }
            })
            .opacity(if disabled == On::Yes { 0.4 } else { 1.0 }),
        )
}

/// Learning & routines (v1 `PalLearningRows` under its
/// heading): nothing but the heading until the state
/// answers or while the daemon lacks the methods.
fn learning_section(drawer: &Drawer, t: Tokens) -> El {
    let mut out = col()
        .gap(8.0)
        .child(label("Learning & routines", 13.0, 600.0, t.text));
    let Some(state) = drawer
        .learning
        .as_ref()
        .filter(|_| !drawer.learning_unsupported)
    else {
        return out;
    };
    let memory_on = drawer.capabilities.memory;
    let name = drawer.learning_name().to_owned();
    let nightly_desc = if memory_on {
        format!(
            "Overnight, {name} goes over recent conversations and keeps what lasts in memory and skills."
        )
    } else {
        "Turn on memory to let it review overnight.".to_owned()
    };
    let run_disabled = !memory_on
        || state.running
        || drawer.learning_starting
        || drawer.status != PalStatus::Active;
    let mut last = col().grow(1.0).shrink().gap(2.0).child(
        label(
            &learning_last_line(state, now_secs()),
            13.0,
            400.0,
            t.dim(0.8),
        )
        .font(font(13.0, 400.0).lh(18.0))
        .truncate(),
    );
    if !state.running
        && let Some(summary) = state
            .last_review
            .as_ref()
            .and_then(|run| run.summary.as_deref())
            .filter(|summary| !summary.is_empty())
    {
        last = last.child(
            label(summary, 12.0, 400.0, t.dim(0.65))
                .font(font(12.0, 400.0).lh(17.0))
                .wrap(),
        );
    }
    // v1 Button sm secondary: h24, padX 8, font 12/500;
    // busy/disabled paint the disabled fill + label.
    let run_button = row()
        .key("pal-learning-run")
        .role("button")
        .label("Run review now".to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .fill(t.wash(if run_disabled {
            0.035
        } else if t.dark {
            0.075
        } else {
            0.05
        }))
        .hover(t.wash(if run_disabled { 0.035 } else { 0.09 }))
        .on_press(|s: &mut State| {
            if let Some(drawer) = &mut s.pals_settings
                && !drawer.learning_starting
                && drawer.capabilities.memory
                && drawer.status == PalStatus::Active
                && drawer.learning.as_ref().is_some_and(|state| !state.running)
            {
                drawer.learning_starting = true;
                let pal_id = drawer.pal_id.clone();
                s.pals_ui.queue(PalAction::LearningRun { pal_id });
            }
        })
        .child(label(
            "Run review now",
            12.0,
            500.0,
            if run_disabled { t.dim(0.55) } else { t.text },
        ));
    out = out.child(
        col()
            .gap(14.0)
            .child(learning_row(
                "pal-learning-nightly",
                "Nightly review",
                nightly_desc,
                (memory_on && state.nightly_review).into(),
                (!memory_on).into(),
                |s: &mut State| {
                    if let Some(drawer) = &s.pals_settings
                        && let Some(state) = &drawer.learning
                    {
                        s.pals_ui.queue(PalAction::LearningSet {
                            pal_id: drawer.pal_id.clone(),
                            nightly_review: Some(!state.nightly_review),
                            weekly_tidy: None,
                        });
                    }
                },
                t,
            ))
            .child(learning_row(
                "pal-learning-tidy",
                "Weekly tidy",
                "Once a week, merges repeated memories and removes outdated ones. Applies to every Pal."
                    .to_owned(),
                state.weekly_tidy.into(),
                On::No,
                |s: &mut State| {
                    if let Some(drawer) = &s.pals_settings
                        && let Some(state) = &drawer.learning
                    {
                        s.pals_ui.queue(PalAction::LearningSet {
                            pal_id: drawer.pal_id.clone(),
                            nightly_review: None,
                            weekly_tidy: Some(!state.weekly_tidy),
                        });
                    }
                },
                t,
            ))
            .child(row().items_center().gap(12.0).child(last).child(run_button)),
    );
    out
}

/// Custom interval the UI accepts (v1: integer
/// 15..=1440, else Set interval stays disabled).
fn custom_interval(text: &str) -> Option<u32> {
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|n| (HEARTBEAT_INTERVAL_MIN..=HEARTBEAT_INTERVAL_MAX).contains(n))
}

/// Save-idea gate (v1: non-blank, at most 240).
fn idea_ready(text: &str) -> bool {
    !text.trim().is_empty() && char_count(text) <= HEARTBEAT_IDEA_MAX_CHARS
}

/// Configure action with one field patched (v1
/// `update(patch)` over `heartbeatConfig`).
fn heartbeat_patch(drawer: &Drawer, patch: impl Fn(&mut HeartbeatAction)) -> PalAction {
    let mut config = PalHeartbeat::config(drawer.heartbeat.as_ref());
    patch(&mut config);
    drawer.heartbeat_action(config)
}

/// Small secondary button (v1 Button sm secondary:
/// h24, padX 8, 12/500); disabled paints dim and
/// swallows the press.
fn hb_button(
    key: String,
    text: &str,
    disabled: On,
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let disabled = disabled == On::Yes;
    row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .shrink()
        .px(8.0)
        .radius(8.0)
        .fill(t.wash(if disabled {
            0.035
        } else if t.dark {
            0.075
        } else {
            0.05
        }))
        .hover(t.wash(if disabled { 0.035 } else { 0.09 }))
        .on_press(move |s: &mut State| {
            if !disabled {
                press(s);
            }
        })
        .child(label(
            text,
            12.0,
            500.0,
            if disabled { t.dim(0.55) } else { t.text },
        ))
}

fn hb_row(title: &str, control: El, t: Tokens) -> El {
    row()
        .items_center()
        .gap(8.0)
        .child(label(title, 13.0, 500.0, t.text))
        .child(el().grow(1.0))
        .child(control)
}

/// History line (v1 locale stamp + outcome + tokens;
/// ISO date+time here, locale formatting owed).
fn history_line(run: &HeartbeatRun) -> String {
    let stamp = match (run.at.get(..10), run.at.get(11..16)) {
        (Some(date), Some(time)) => format!("{date} {time}"),
        _ => run.at.clone(),
    };
    format!(
        "{stamp} \u{b7} {} \u{b7} {} tokens",
        run.outcome, run.tokens
    )
}

/// Heartbeat page (v1 `HeartbeatSettings`).
fn heartbeat_page(drawer: &Drawer, form: &Form, t: Tokens) -> El {
    let heartbeat = drawer.heartbeat.as_ref();
    let config = PalHeartbeat::config(heartbeat);
    let (enabled, interval, quiet_start, quiet_end) = match config {
        HeartbeatAction::Configure {
            enabled,
            interval_minutes,
            quiet_start,
            quiet_end,
        } => (enabled, interval_minutes, quiet_start, quiet_end),
        _ => (false, 60, 0, 8),
    };
    let dim = t.dim(0.78);
    let mut out = col()
        .gap(16.0)
        .child(section(
            "Heartbeat",
            "Revisit open ideas and share a suggestion when it helps.",
            t,
        ))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(label(
                    &format!("Let {} start conversations", form.name),
                    14.0,
                    500.0,
                    t.text,
                ))
                .child(el().grow(1.0))
                .child(switch(
                    "pal-heartbeat-enable",
                    enabled.into(),
                    t,
                    move |s: &mut State| {
                        if let Some(drawer) = &s.pals_settings {
                            let action = heartbeat_patch(drawer, |config| {
                                if let HeartbeatAction::Configure { enabled, .. } = config {
                                    *enabled = !*enabled;
                                }
                            });
                            s.pals_ui.queue(action);
                        }
                    },
                )),
        )
        .child(
            label(HEARTBEAT_CONSENT, 13.0, 400.0, dim)
                .font(font(13.0, 400.0).lh(18.0))
                .wrap(),
        );
    if heartbeat.is_some_and(|h| h.enabled) {
        let custom =
            drawer.hb_custom_open || !HEARTBEAT_PRESETS.iter().any(|(m, _)| *m == interval);
        let active = if custom {
            HEARTBEAT_PRESETS.len()
        } else {
            HEARTBEAT_PRESETS
                .iter()
                .position(|(m, _)| *m == interval)
                .unwrap_or(1)
        };
        let options: Vec<String> = HEARTBEAT_PRESETS
            .iter()
            .map(|(minutes, name)| {
                let count = if *minutes >= 60 {
                    format!("{}h", minutes / 60)
                } else {
                    format!("{minutes}m")
                };
                format!("{name} {count}")
            })
            .chain(["Custom".to_owned()])
            .collect();
        out = out.child(hb_row(
            "Check interval",
            crate::rest::segmented(
                "pal-heartbeat-interval",
                &options,
                active,
                t,
                |s: &mut State, pick| {
                    let Some(drawer) = &mut s.pals_settings else {
                        return;
                    };
                    if pick >= HEARTBEAT_PRESETS.len() {
                        drawer.hb_custom_open = true;
                        return;
                    }
                    drawer.hb_custom_open = false;
                    let minutes = HEARTBEAT_PRESETS[pick].0;
                    let action = heartbeat_patch(drawer, |config| {
                        if let HeartbeatAction::Configure {
                            interval_minutes, ..
                        } = config
                        {
                            *interval_minutes = minutes;
                        }
                    });
                    s.pals_ui.queue(action);
                },
            ),
            t,
        ));
        if custom {
            let ready = custom_interval(&drawer.hb_custom.text);
            out = out.child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(col().grow(1.0).shrink().child(field(
                        "Custom minutes",
                        None,
                        None,
                        None,
                        text_box(
                            "pal-heartbeat-custom-input",
                            &drawer.hb_custom,
                            "Custom minutes",
                            (36.0, On::Yes, On::No),
                            |d| &mut d.hb_custom,
                            t,
                        ),
                        t,
                    )))
                    .child(hb_button(
                        "pal-heartbeat-custom-set".to_owned(),
                        "Set interval",
                        ready.is_none().into(),
                        t,
                        move |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings
                                && let Some(minutes) = custom_interval(&drawer.hb_custom.text)
                            {
                                let action = heartbeat_patch(drawer, |config| {
                                    if let HeartbeatAction::Configure {
                                        interval_minutes, ..
                                    } = config
                                    {
                                        *interval_minutes = minutes;
                                    }
                                });
                                s.pals_ui.queue(action);
                            }
                        },
                    )),
            );
        }
        out = out
            .child(hb_row(
                "Quiet hours",
                row()
                    .items_center()
                    .gap(8.0)
                    .child(select(
                        "pal-heartbeat-quiet-from",
                        &heartbeat_hour(quiet_start),
                        t,
                        |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings {
                                let action = heartbeat_patch(drawer, |config| {
                                    if let HeartbeatAction::Configure { quiet_start, .. } = config {
                                        *quiet_start = (*quiet_start + 1) % 24;
                                    }
                                });
                                s.pals_ui.queue(action);
                            }
                        },
                    ))
                    .child(label("to", 13.0, 400.0, dim))
                    .child(select(
                        "pal-heartbeat-quiet-until",
                        &heartbeat_hour(quiet_end),
                        t,
                        |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings {
                                let action = heartbeat_patch(drawer, |config| {
                                    if let HeartbeatAction::Configure { quiet_end, .. } = config {
                                        *quiet_end = (*quiet_end + 1) % 24;
                                    }
                                });
                                s.pals_ui.queue(action);
                            }
                        },
                    )),
                t,
            ))
            .child(label("Equal hours turn quiet time off.", 12.0, 400.0, dim));
    }
    if let Some(heartbeat) = heartbeat
        && (heartbeat.enabled || !heartbeat.intentions.is_empty())
    {
        out = out.child(label("Ideas to revisit", 13.0, 500.0, t.text));
        for intention in &heartbeat.intentions {
            let id = intention.id.clone();
            out = out.child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .child(label(&intention.text, 13.0, 400.0, t.text).wrap()),
                    )
                    .child(hb_button(
                        format!("pal-heartbeat-forget-{id}"),
                        "Forget",
                        On::No,
                        t,
                        move |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings {
                                let action = drawer
                                    .heartbeat_action(HeartbeatAction::Forget { id: id.clone() });
                                s.pals_ui.queue(action);
                            }
                        },
                    )),
            );
        }
    }
    if let Some(heartbeat) = heartbeat.filter(|h| h.enabled) {
        let ready = idea_ready(&drawer.hb_idea.text);
        let check_disabled = drawer.status != PalStatus::Active || heartbeat.message.is_some();
        out = out
            .child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(col().grow(1.0).shrink().child(field(
                        "New idea",
                        None,
                        None,
                        None,
                        text_box(
                            "pal-heartbeat-idea-input",
                            &drawer.hb_idea,
                            "New idea",
                            (36.0, On::Yes, On::No),
                            |d| &mut d.hb_idea,
                            t,
                        ),
                        t,
                    )))
                    .child(hb_button(
                        "pal-heartbeat-idea-save".to_owned(),
                        "Save idea",
                        (!ready).into(),
                        t,
                        |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings
                                && idea_ready(&drawer.hb_idea.text)
                            {
                                let action = drawer.heartbeat_action(HeartbeatAction::Remember {
                                    text: drawer.hb_idea.text.clone(),
                                });
                                s.pals_ui.queue(action);
                            }
                        },
                    )),
            )
            .child(hb_row(
                &heartbeat.preview,
                hb_button(
                    "pal-heartbeat-check-now".to_owned(),
                    "Check now",
                    check_disabled.into(),
                    t,
                    |s: &mut State| {
                        if let Some(drawer) = &s.pals_settings {
                            let action = drawer.heartbeat_action(HeartbeatAction::Run);
                            s.pals_ui.queue(action);
                        }
                    },
                ),
                t,
            ))
            .child(
                label(
                    &format!(
                        "{} tokens this month. {HEARTBEAT_BUDGET}",
                        grouped(usize::try_from(heartbeat.month_tokens).unwrap_or(usize::MAX))
                    ),
                    13.0,
                    400.0,
                    dim,
                )
                .font(font(13.0, 400.0).lh(18.0))
                .wrap(),
            );
        for run in &heartbeat.history {
            out = out.child(label(&history_line(run), 12.0, 400.0, dim));
        }
    }
    out
}

// ---- Chat apps (v1 pals/channels/model.ts) ----

/// v1 `PROVIDERS` order.
const CHANNEL_PROVIDERS: [PalChannelProvider; 3] = [
    PalChannelProvider::Telegram,
    PalChannelProvider::Discord,
    PalChannelProvider::Slack,
];

fn provider_slug(provider: &PalChannelProvider) -> &'static str {
    match provider {
        PalChannelProvider::Telegram => "telegram",
        PalChannelProvider::Discord => "discord",
        PalChannelProvider::Slack => "slack",
        PalChannelProvider::Unknown(_) => "unknown",
    }
}

/// v1 `missingTokens`.
fn missing_tokens(channel: &PalChannel) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if channel.secrets.bot_token != PalChannelSecretState::Set {
        missing.push("bot token");
    }
    if channel.provider == PalChannelProvider::Slack
        && channel.secrets.app_token != Some(PalChannelSecretState::Set)
    {
        missing.push("app-level token");
    }
    missing
}

/// v1 `statusChip` words; tone paints the chip ink.
fn channel_chip(channel: &PalChannel, t: Tokens) -> (&'static str, Color) {
    let ok = Color::srgb(if t.dark { 0x0040_C977 } else { 0x0016_A34A });
    let warn = Color::srgb(if t.dark { 0x00E6_B86A } else { 0x00C9_7B00 });
    if !channel.enabled {
        return ("Off", t.dim(0.55));
    }
    match channel.status {
        PalChannelStatus::Connected => ("Connected", ok),
        PalChannelStatus::Connecting => ("Connecting", t.accent_fg()),
        PalChannelStatus::Error => ("Problem", t.red),
        _ => ("Stopped", warn),
    }
}

/// v1 `statusLine`, verbatim.
fn channel_status_line(channel: &PalChannel) -> String {
    let name = channel.provider.label();
    let missing = missing_tokens(channel);
    if !channel.enabled {
        if !missing.is_empty() {
            return format!("Paste the {} to connect.", missing.join(" and "));
        }
        if channel.owner_user_ids.is_empty() {
            return "Add your own user id, then turn it on.".to_owned();
        }
        return "Turned off.".to_owned();
    }
    if let Some(reason) = &channel.status_reason {
        return reason.clone();
    }
    match channel.status {
        PalChannelStatus::Connected => match &channel.bot_name {
            Some(bot) => format!("Connected to {name} as {bot}."),
            None => format!("Connected to {name}."),
        },
        PalChannelStatus::Connecting => format!("Connecting to {name}\u{2026}"),
        PalChannelStatus::Error => format!("The connection to {name} has a problem."),
        _ => "Not connected.".to_owned(),
    }
}

/// v1 `parseIds`: split at commas/spaces/lines,
/// once each, order kept.
fn parse_ids(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for piece in text.split(|c: char| c.is_whitespace() || c == ',') {
        let id = piece.trim();
        if !id.is_empty() && !out.iter().any(|held| held == id) {
            out.push(id.to_owned());
        }
    }
    out
}

/// v1 `formatIds`.
fn format_ids(ids: &[String]) -> String {
    ids.join(", ")
}

/// v1 `ID_HINTS` (user, chat).
fn id_hints(provider: &PalChannelProvider) -> (&'static str, &'static str) {
    match provider {
        PalChannelProvider::Discord => (
            "With Developer Mode on, right-click your name and pick Copy User ID.",
            "Right-click a channel and pick Copy Channel ID.",
        ),
        PalChannelProvider::Slack => (
            "Your member id: open your profile, pick More, then Copy member ID.",
            "The channel id is at the bottom of the channel details.",
        ),
        _ => (
            "Your numeric Telegram user id. @userinfobot tells you yours.",
            "Group chat ids start with a minus sign.",
        ),
    }
}

/// v1 `SETUP_STEPS`, verbatim.
fn setup_steps(provider: &PalChannelProvider) -> &'static [&'static str] {
    match provider {
        PalChannelProvider::Discord => &[
            "In the Discord Developer Portal, create an application and open its Bot page.",
            "Under Privileged Gateway Intents, turn on Message Content Intent.",
            "Pick Reset Token, copy the token and paste it below as the bot token.",
            "Under OAuth2, URL Generator, pick the bot scope with View Channels, Send Messages and Read Message History, then open the link to add the bot to your server.",
            "Turn on Developer Mode in Discord (Settings, Advanced) to copy user and channel ids.",
        ],
        PalChannelProvider::Slack => &[
            "At api.slack.com/apps, create an app from scratch in your workspace.",
            "Turn on Socket Mode. Make an app-level token with the connections:write scope and paste it below (it starts with xapp-).",
            "Under OAuth and Permissions, add the bot scopes chat:write, im:history, channels:history, groups:history, mpim:history, users:read, channels:read, groups:read and files:read. Install the app and paste the Bot User OAuth Token (xoxb-).",
            "Under Event Subscriptions, turn events on and add the bot events message.im, message.channels, message.groups and message.mpim. Socket Mode needs no Request URL.",
            "Under App Home, allow people to send messages from the Messages tab. Invite the bot to a channel with /invite.",
        ],
        _ => &[
            "In Telegram, message @BotFather, send /newbot and follow the steps.",
            "Copy the token BotFather sends and paste it below as the bot token.",
            "Add your own user id below, then turn the connection on and message your bot.",
            "For group chats, add the bot to the group. To let it hear messages that do not mention it, send /setprivacy to BotFather and turn privacy off.",
            "Koko reads messages with long polling. Do not set a webhook for this bot.",
        ],
    }
}

/// v1 `confirmDelete` timer: 4000ms.
const CONFIRM_DELETE_SECS: f64 = 4.0;
const NO_SERVER_NOTE: &str = "Koko connects out to the chat app from the computer this Pal lives on. You do not need a server, a public address or a webhook.";
const GUEST_NOTE: &str = "Guests never see what the Pal knows about you, and cannot read or change its memory unless you allow it below.";

/// Queue one `pals.channels.update` patch (v1
/// `save`); one channel write in flight at a time.
fn channel_update(s: &mut State, channel_id: &str, patch: impl Fn(&mut UpdateChannel)) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    if drawer.channel_busy.is_some() {
        return;
    }
    let mut params = UpdateChannel {
        channel_id: channel_id.to_owned(),
        ..UpdateChannel::default()
    };
    patch(&mut params);
    drawer.channel_busy = Some(channel_id.to_owned());
    drawer.channel_error(channel_id, String::new());
    s.pals_ui.queue(PalAction::ChannelsUpdate(Box::new(params)));
}

#[derive(Clone, Copy)]
enum IdKind {
    Owner,
    People,
    Chats,
}

/// Commit an id box (v1 `IdField` commit): queue
/// only when the parsed list actually moves.
fn commit_ids(s: &mut State, channel_id: &str, kind: IdKind) {
    let Some(drawer) = &s.pals_settings else {
        return;
    };
    let Some(channel) = drawer
        .channels
        .iter()
        .find(|channel| channel.id == channel_id)
    else {
        return;
    };
    let Some(draft) = drawer
        .channel_drafts
        .iter()
        .find(|draft| draft.id == channel_id)
    else {
        return;
    };
    let (text, saved) = match kind {
        IdKind::Owner => (&draft.owner.text, &channel.owner_user_ids),
        IdKind::People => (&draft.people.text, &channel.allowed_user_ids),
        IdKind::Chats => (&draft.chats.text, &channel.allowed_chat_ids),
    };
    let ids = parse_ids(text);
    if &ids == saved {
        return;
    }
    channel_update(s, channel_id, move |params| match kind {
        IdKind::Owner => params.owner_user_ids = Some(ids.clone()),
        IdKind::People => params.allowed_user_ids = Some(ids.clone()),
        IdKind::Chats => params.allowed_chat_ids = Some(ids.clone()),
    });
}

/// Commit the guest limit (v1 `NumberField`
/// 1..=50): clamp, queue only on a move, an
/// unparsable box re-seeds from the saved value.
fn commit_limit(s: &mut State, channel_id: &str) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    let Some(channel) = drawer
        .channels
        .iter()
        .find(|channel| channel.id == channel_id)
    else {
        return;
    };
    let current = channel.guest_reply_limit;
    let Some(draft) = drawer
        .channel_drafts
        .iter_mut()
        .find(|draft| draft.id == channel_id)
    else {
        return;
    };
    let Ok(parsed) = draft.limit.text.trim().parse::<u32>() else {
        draft.limit = TextEdit::new(current.to_string());
        return;
    };
    let limit = parsed.clamp(1, 50);
    if limit != current {
        channel_update(s, channel_id, move |params| {
            params.guest_reply_limit = Some(limit);
        });
    }
}

/// One chat-apps refusal in v1 `problemSentence`
/// shape ("{headline}. {body}", wire jargon kept
/// detail-only) over the shared problem port.
fn channel_refusal(action: &str, reason: &str) -> String {
    crate::rest::TaskFailure::from(reason).sentence(action)
}

/// v1 `NumberField` arrow step: from the typed
/// value (the saved one when the box does not
/// parse), clamped to the field's 1..=50.
fn limit_step(text: &str, saved: u32, delta: i32) -> u32 {
    let saved = i32::try_from(saved).unwrap_or(50);
    let base = text.trim().parse::<i32>().unwrap_or(saved);
    u32::try_from((base + delta).clamp(1, 50)).unwrap_or(1)
}

/// Arrow-key step on the guest limit: paint the
/// stepped value and commit it at once (the same
/// queue-only-on-a-move, busy-guarded path as
/// Enter/blur, so a step in flight is not doubled).
fn step_limit(s: &mut State, channel_id: &str, delta: i32) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    let Some(saved) = drawer
        .channels
        .iter()
        .find(|channel| channel.id == channel_id)
        .map(|channel| channel.guest_reply_limit)
    else {
        return;
    };
    let Some(draft) = drawer
        .channel_drafts
        .iter_mut()
        .find(|draft| draft.id == channel_id)
    else {
        return;
    };
    draft.limit = TextEdit::new(limit_step(&draft.limit.text, saved, delta).to_string());
    commit_limit(s, channel_id);
}

/// Escape on the guest limit (v1 `NumberField`
/// revert): the box re-seeds from the saved value
/// and nothing queues.
fn revert_limit(s: &mut State, channel_id: &str) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    let Some(saved) = drawer
        .channels
        .iter()
        .find(|channel| channel.id == channel_id)
        .map(|channel| channel.guest_reply_limit)
    else {
        return;
    };
    if let Some(draft) = drawer
        .channel_drafts
        .iter_mut()
        .find(|draft| draft.id == channel_id)
    {
        draft.limit = TextEdit::new(saved.to_string());
    }
}

/// Save the token boxes (v1 `saveChannelTokens`):
/// only non-empty trimmed boxes travel, so an
/// empty box never removes a saved token.
fn save_tokens(s: &mut State, channel_id: &str) {
    let Some(drawer) = &mut s.pals_settings else {
        return;
    };
    if drawer.channel_busy.is_some() {
        return;
    }
    let Some(draft) = drawer
        .channel_drafts
        .iter()
        .find(|draft| draft.id == channel_id)
    else {
        return;
    };
    let bot = draft.bot.text.trim().to_owned();
    let app = draft.app.text.trim().to_owned();
    if bot.is_empty() && app.is_empty() {
        return;
    }
    drawer.channel_busy = Some(channel_id.to_owned());
    drawer.channel_error(channel_id, String::new());
    s.pals_ui
        .queue(PalAction::ChannelsSetSecrets(Box::new(SetChannelSecrets {
            channel_id: channel_id.to_owned(),
            bot_token: (!bot.is_empty()).then_some(bot),
            app_token: (!app.is_empty()).then_some(app),
        })));
}

fn channel_button(
    key: String,
    text: &str,
    shape: (On, On),
    t: Tokens,
    press: impl Fn(&mut State) + 'static,
) -> El {
    let (enabled, primary) = shape;
    let mut out = row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .shrink()
        .px(12.0)
        .radius(8.0)
        .fill(if primary == On::Yes && enabled == On::Yes {
            t.text
        } else {
            t.wash(if t.dark { 0.075 } else { 0.05 })
        })
        .opacity(if enabled == On::Yes { 1.0 } else { 0.5 })
        .child(label(
            text,
            13.0,
            500.0,
            if primary == On::Yes && enabled == On::Yes {
                t.content
            } else {
                t.text
            },
        ));
    if enabled == On::Yes {
        out = out.hover(t.wash(0.09)).on_press(press);
    }
    out
}

/// One single-line box on a channel card; Enter
/// commits, and blur too where v1 does (`IdField` /
/// `NumberField` `onBlur`; token boxes never save
/// on blur, v1 `TokenFields` has no blur save). The
/// guest-limit box also takes v1 `NumberField` keys:
/// bare ArrowUp/Down step and commit, Escape
/// reverts to the saved value without closing the
/// drawer (preview, so the root Escape never sees
/// it).
#[expect(
    clippy::too_many_arguments,
    reason = "one box: identity, paint and commit travel together"
)]
fn channel_input(
    key: String,
    edit: &TextEdit,
    title: &str,
    placeholder: &str,
    secure: On,
    blur_commit: On,
    number_keys: On,
    channel_id: String,
    pick: fn(&mut ChannelDraft) -> &mut TextEdit,
    commit: fn(&mut State, &str),
    t: Tokens,
) -> El {
    let edit_id = channel_id.clone();
    let mut input = text_input(edit, font(13.0, 400.0))
        .key(key)
        .label(title.to_owned())
        .placeholder(placeholder.to_owned(), t.dim(0.4))
        .color(t.text)
        .single_line()
        .on_edit(move |s: &mut State| {
            // The card paints only while the drawer
            // holds its draft; a gone draft edits a
            // scratch the next list replaces.
            let drawer = s
                .pals_settings
                .get_or_insert_with(|| Box::new(Drawer::seeded()));
            if !drawer
                .channel_drafts
                .iter()
                .any(|draft| draft.id == edit_id)
            {
                drawer.channel_drafts.push(ChannelDraft {
                    id: edit_id.clone(),
                    bot: TextEdit::default(),
                    app: TextEdit::default(),
                    owner: TextEdit::default(),
                    people: TextEdit::default(),
                    chats: TextEdit::default(),
                    limit: TextEdit::default(),
                    saved_owner: String::new(),
                    saved_people: String::new(),
                    saved_chats: String::new(),
                    saved_limit: String::new(),
                    steps: false,
                    confirm_until: None,
                    error: String::new(),
                    test_problem: String::new(),
                });
            }
            let index = drawer
                .channel_drafts
                .iter()
                .position(|draft| draft.id == edit_id)
                .unwrap_or(0);
            pick(&mut drawer.channel_drafts[index])
        })
        .on_submit({
            let channel_id = channel_id.clone();
            move |s: &mut State, _: &mut rune::Tx| commit(s, &channel_id)
        })
        .on_focus_change({
            let channel_id = channel_id.clone();
            move |s: &mut State, focused, _: &mut rune::Tx| {
                if !focused && blur_commit == On::Yes {
                    commit(s, &channel_id);
                }
            }
        })
        .on_key_preview(
            move |s: &mut State, ev: &rune::KeyEvent, _: &mut rune::Tx| {
                if number_keys != On::Yes
                    || ev.mods.cmd
                    || ev.mods.ctrl
                    || ev.mods.alt
                    || ev.mods.shift
                {
                    return false;
                }
                match ev.key {
                    rune::Key::Up => step_limit(s, &channel_id, 1),
                    rune::Key::Down => step_limit(s, &channel_id, -1),
                    rune::Key::Escape => revert_limit(s, &channel_id),
                    _ => return false,
                }
                true
            },
        )
        .grow(1.0)
        .shrink();
    if secure == On::Yes {
        input = input.secure();
    }
    col()
        .h(34.0)
        .px(10.0)
        .py(7.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(1.0, t.wash(0.09))
        .child(input)
}

/// One radio row (v1 kit `RadioRow` paint, group
/// settings precedent).
fn channel_radio(
    key: String,
    title: &'static str,
    desc: &'static str,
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
        .a11y_selected(checked)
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

fn radio_group(title: &str, rows: Vec<El>, t: Tokens) -> El {
    let mut out = col().gap(4.0);
    if !title.is_empty() {
        out = out.child(label(title, 13.0, 500.0, t.text));
    }
    for row_el in rows {
        out = out.child(row_el);
    }
    out
}

/// Chat-apps busy spinner (v1 kit `Spinner` on the
/// busy card / add row, replacing the dim-only
/// stand-in): one revolution per 0.9s off the
/// drawer clock, which the open drawer polls.
#[expect(
    clippy::cast_possible_truncation,
    reason = "spinner angle in [0, TAU); f32 paint precision is enough"
)]
fn channel_spinner(drawer: &Drawer, key: String, t: Tokens) -> El {
    let angle = ((drawer.clock / 0.9).fract() * std::f64::consts::TAU) as f32;
    icon(&SPINNER, 14.0)
        .key(key)
        .role("status")
        .label("Working".to_owned())
        .color(t.dim(0.65))
        .rotate(angle)
        .rotate_motion(rune::Anim::INSTANT)
}

/// One connection card (v1 `ChannelCard`).
fn channel_card(drawer: &Drawer, channel: &PalChannel, t: Tokens) -> El {
    let slug = provider_slug(&channel.provider);
    let name = channel.provider.label().to_owned();
    let (chip_words, chip_ink) = channel_chip(channel, t);
    let hints = id_hints(&channel.provider);
    let fallback;
    let draft = match drawer
        .channel_drafts
        .iter()
        .find(|draft| draft.id == channel.id)
    {
        Some(draft) => draft,
        None => {
            fallback = ChannelDraft::of(channel);
            &fallback
        }
    };
    let busy = drawer.channel_busy.as_deref() == Some(channel.id.as_str());
    let tokens_ready = missing_tokens(channel).is_empty();
    let slack = channel.provider == PalChannelProvider::Slack;

    let toggle_id = channel.id.clone();
    let enabled = channel.enabled;
    let mut body = col().padding(16.0).gap(14.0).child(
        row()
            .items_center()
            .gap(10.0)
            .child(
                col()
                    .gap(2.0)
                    .grow(1.0)
                    .shrink()
                    .child(
                        row()
                            .items_center()
                            .gap(8.0)
                            .child(label(&channel.label, 14.0, 600.0, t.text).truncate())
                            .child(
                                row()
                                    .key(format!("pal-chat-app-{slug}-status"))
                                    .px(7.0)
                                    .py(2.0)
                                    .radius(999.0)
                                    .fill(chip_ink.alpha(if t.dark { 0.16 } else { 0.1 }))
                                    .child(label(chip_words, 11.0, 600.0, chip_ink)),
                            )
                            .child(if busy {
                                channel_spinner(drawer, format!("pal-chat-app-{slug}-busy"), t)
                            } else {
                                el().size(0.0, 0.0)
                            }),
                    )
                    .child(
                        label(
                            &channel_status_line(channel),
                            13.0,
                            400.0,
                            if channel.enabled && channel.status == PalChannelStatus::Error {
                                t.red
                            } else {
                                t.dim(0.75)
                            },
                        )
                        .wrap(),
                    ),
            )
            .child(switch(
                &format!("pal-chat-app-{slug}-enabled"),
                enabled.into(),
                t,
                move |s: &mut State| {
                    channel_update(s, &toggle_id, move |params| {
                        params.enabled = Some(!enabled);
                    });
                },
            )),
    );

    // Setup steps (v1 toggle + numbered steps).
    let steps_id = channel.id.clone();
    let mut steps = col().gap(6.0).child(
        row()
            .key(format!("pal-chat-app-{slug}-steps-toggle"))
            .role("button")
            .label("How to set up".to_owned())
            .on_press(move |s: &mut State| {
                if let Some(drawer) = &mut s.pals_settings
                    && let Some(draft) = drawer
                        .channel_drafts
                        .iter_mut()
                        .find(|draft| draft.id == steps_id)
                {
                    draft.steps = !draft.steps;
                }
            })
            .child(label(
                &if draft.steps {
                    "Hide setup steps".to_owned()
                } else {
                    format!("How to set up {name}")
                },
                13.0,
                400.0,
                t.accent_fg(),
            )),
    );
    if draft.steps {
        let mut list = col().key(format!("pal-chat-app-{slug}-steps")).gap(4.0);
        for (index, step) in setup_steps(&channel.provider).iter().enumerate() {
            list = list
                .child(label(&format!("{}. {step}", index + 1), 13.0, 400.0, t.dim(0.85)).wrap());
        }
        steps = steps.child(list);
    }
    body = body.child(steps);

    // Tokens (v1 TokenFields): secure, write-only.
    let save_id = channel.id.clone();
    let check_id = channel.id.clone();
    let can_save = !draft.bot.text.trim().is_empty() || !draft.app.text.trim().is_empty();
    let mut token_controls = col().gap(8.0).child(channel_input(
        format!("pal-chat-app-{slug}-bot-token"),
        &draft.bot,
        if slack {
            "Bot token (xoxb-)"
        } else {
            "Bot token"
        },
        if channel.secrets.bot_token == PalChannelSecretState::Set {
            "Bot token saved"
        } else if slack {
            "Bot token (xoxb-)"
        } else {
            "Paste the bot token"
        },
        On::Yes,
        On::No,
        On::No,
        channel.id.clone(),
        |draft| &mut draft.bot,
        save_tokens,
        t,
    ));
    if slack {
        token_controls = token_controls.child(channel_input(
            "pal-chat-app-slack-app-token".to_owned(),
            &draft.app,
            "App-level token (xapp-)",
            if channel.secrets.app_token == Some(PalChannelSecretState::Set) {
                "App-level token saved"
            } else {
                "App-level token (xapp-)"
            },
            On::Yes,
            On::No,
            On::No,
            channel.id.clone(),
            |draft| &mut draft.app,
            save_tokens,
            t,
        ));
    }
    token_controls = token_controls.child(
        row()
            .gap(8.0)
            .child(channel_button(
                format!("pal-chat-app-{slug}-save-tokens"),
                "Save token",
                ((can_save && !busy).into(), On::Yes),
                t,
                move |s: &mut State| save_tokens(s, &save_id),
            ))
            .child(channel_button(
                format!("pal-chat-app-{slug}-test"),
                "Check tokens",
                ((tokens_ready && !busy).into(), On::No),
                t,
                move |s: &mut State| {
                    let Some(drawer) = &mut s.pals_settings else {
                        return;
                    };
                    if drawer.channel_busy.is_some() {
                        return;
                    }
                    drawer.channel_busy = Some(check_id.clone());
                    drawer.channel_error(&check_id, String::new());
                    if let Some(draft) = drawer
                        .channel_drafts
                        .iter_mut()
                        .find(|draft| draft.id == check_id)
                    {
                        draft.test_problem.clear();
                    }
                    s.pals_ui.queue(PalAction::ChannelsTest {
                        channel_id: check_id.clone(),
                    });
                },
            )),
    );
    body = body.child(field(
        if slack { "Tokens" } else { "Bot token" },
        None,
        None,
        Some(if tokens_ready {
            "Saved. Paste a new one to replace it."
        } else {
            "Stored only by Koko on this Pal's computer."
        }),
        token_controls,
        t,
    ));

    // Owner id.
    body = body.child(field(
        "Your user id",
        None,
        None,
        Some(hints.0),
        channel_input(
            format!("pal-chat-app-{slug}-owner-input"),
            &draft.owner,
            "Your user id",
            "",
            On::No,
            On::Yes,
            On::No,
            channel.id.clone(),
            |draft| &mut draft.owner,
            |s, id| commit_ids(s, id, IdKind::Owner),
            t,
        ),
        t,
    ));

    // Who may talk (v1 AUDIENCES).
    let audience = channel.audience.clone();
    body = body.child(radio_group(
        "Who may talk to the Pal",
        [
            (
                PalChannelAudience::Owner,
                "owner",
                "Only me",
                "Messages from anyone else are ignored.",
            ),
            (
                PalChannelAudience::Listed,
                "listed",
                "Me and people I list",
                "Listed people can message the Pal directly and in allowed chats.",
            ),
            (
                PalChannelAudience::Anyone,
                "anyone",
                "Anyone in allowed chats",
                "Everyone in the chats below, plus listed people in direct messages.",
            ),
        ]
        .into_iter()
        .map(|(value, slug_value, title, desc)| {
            let id = channel.id.clone();
            channel_radio(
                format!("pal-chat-app-{slug}-audience-{slug_value}"),
                title,
                desc,
                (audience == value).into(),
                t,
                move |s: &mut State| {
                    let value = value.clone();
                    channel_update(s, &id, move |params| {
                        params.audience = Some(value.clone());
                    });
                },
            )
        })
        .collect(),
        t,
    ));

    if audience != PalChannelAudience::Owner {
        body = body.child(field(
            "People who may talk",
            None,
            None,
            Some("Their user ids, separated by commas."),
            channel_input(
                format!("pal-chat-app-{slug}-people-input"),
                &draft.people,
                "People who may talk",
                "",
                On::No,
                On::Yes,
                On::No,
                channel.id.clone(),
                |draft| &mut draft.people,
                |s, id| commit_ids(s, id, IdKind::People),
                t,
            ),
            t,
        ));
    }

    let chats_hint = format!(
        "{} Leave empty to use the Pal yourself in any chat it is in.",
        hints.1
    );
    body = body.child(field(
        "Allowed chats",
        None,
        None,
        Some(&chats_hint),
        channel_input(
            format!("pal-chat-app-{slug}-chats-input"),
            &draft.chats,
            "Allowed chats",
            "",
            On::No,
            On::Yes,
            On::No,
            channel.id.clone(),
            |draft| &mut draft.chats,
            |s, id| commit_ids(s, id, IdKind::Chats),
            t,
        ),
        t,
    ));

    // Group replies (v1 GROUP_REPLIES).
    let replies = channel.group_replies.clone();
    body = body.child(radio_group(
        "In group chats, answer",
        [
            (
                PalChannelGroupReplies::Mentioned,
                "mentioned",
                "When mentioned",
                "In group chats the Pal answers only when someone mentions it or replies to it.",
            ),
            (
                PalChannelGroupReplies::Ambient,
                "ambient",
                "When it can help",
                "A quick check decides whether to chime in. When unsure, it stays quiet.",
            ),
        ]
        .into_iter()
        .map(|(value, slug_value, title, desc)| {
            let id = channel.id.clone();
            channel_radio(
                format!("pal-chat-app-{slug}-replies-{slug_value}"),
                title,
                desc,
                (replies == value).into(),
                t,
                move |s: &mut State| {
                    let value = value.clone();
                    channel_update(s, &id, move |params| {
                        params.group_replies = Some(value.clone());
                    });
                },
            )
        })
        .collect(),
        t,
    ));

    // Guests (v1: audience beyond owner, or any
    // allowed chat).
    if audience != PalChannelAudience::Owner || !channel.allowed_chat_ids.is_empty() {
        let guest_access = channel.guest_access.clone();
        let memory_id = channel.id.clone();
        let guest_memory = channel.guest_memory;
        let guests = col()
            .key(format!("pal-chat-app-{slug}-guests"))
            .gap(8.0)
            .child(label("Guests", 13.0, 500.0, t.text))
            .child(label(GUEST_NOTE, 13.0, 400.0, t.dim(0.75)).wrap())
            .child(radio_group(
                "",
                [
                    (
                        PalChannelGuestAccess::AskOwner,
                        "ask_owner",
                        "Ask me first",
                        "Anything that changes or runs something waits for you in Koko.",
                    ),
                    (
                        PalChannelGuestAccess::Auto,
                        "auto",
                        "Automatic",
                        "The agent decides with its own safety checks.",
                    ),
                    (
                        PalChannelGuestAccess::SameAsOwner,
                        "same_as_owner",
                        "Same as me",
                        "Guests get the same permissions as your own conversations.",
                    ),
                ]
                .into_iter()
                .map(|(value, slug_value, title, desc)| {
                    let id = channel.id.clone();
                    channel_radio(
                        format!("pal-chat-app-{slug}-guest-{slug_value}"),
                        title,
                        desc,
                        (guest_access == value).into(),
                        t,
                        move |s: &mut State| {
                            let value = value.clone();
                            channel_update(s, &id, move |params| {
                                params.guest_access = Some(value.clone());
                            });
                        },
                    )
                })
                .collect(),
                t,
            ))
            .child(
                row()
                    .items_center()
                    .gap(16.0)
                    .child(
                        col()
                            .gap(2.0)
                            .grow(1.0)
                            .shrink()
                            .child(label("Guests may use its memory", 14.0, 500.0, t.text))
                            .child(
                                label(
                                    "Only the Pal's own memory, never what it knows about you.",
                                    13.0,
                                    400.0,
                                    t.dim(0.75),
                                )
                                .wrap(),
                            ),
                    )
                    .child(switch(
                        &format!("pal-chat-app-{slug}-guest-memory"),
                        guest_memory.into(),
                        t,
                        move |s: &mut State| {
                            channel_update(s, &memory_id, move |params| {
                                params.guest_memory = Some(!guest_memory);
                            });
                        },
                    )),
            )
            .child(
                row()
                    .items_center()
                    .gap(16.0)
                    .child(
                        col()
                            .gap(2.0)
                            .grow(1.0)
                            .shrink()
                            .child(label("Guest replies in a row", 14.0, 500.0, t.text))
                            .child(
                                label(
                                    "Then the Pal waits for you to say something in that chat.",
                                    13.0,
                                    400.0,
                                    t.dim(0.75),
                                )
                                .wrap(),
                            ),
                    )
                    .child(col().w(84.0).child(channel_input(
                        format!("pal-chat-app-{slug}-guest-limit"),
                        &draft.limit,
                        "Guest replies in a row",
                        "",
                        On::No,
                        On::Yes,
                        On::Yes,
                        channel.id.clone(),
                        |draft| &mut draft.limit,
                        commit_limit,
                        t,
                    ))),
            );
        body = body.child(guests);
    }

    if !draft.test_problem.is_empty() {
        body = body.child(
            label(&draft.test_problem, 13.0, 400.0, t.red)
                .key(format!("pal-chat-app-{slug}-test-problem"))
                .wrap(),
        );
    }
    if !draft.error.is_empty() {
        body = body.child(
            label(&draft.error, 13.0, 400.0, t.red)
                .key(format!("pal-chat-app-{slug}-problem"))
                .wrap(),
        );
    }

    // Footer: Reconnect (error) + two-press Remove.
    let remove_id = channel.id.clone();
    let confirm = draft.confirm_until.is_some();
    let mut footer = row().items_center().gap(8.0);
    if channel.enabled && channel.status == PalChannelStatus::Error {
        let reconnect_id = channel.id.clone();
        footer = footer.child(channel_button(
            format!("pal-chat-app-{slug}-reconnect"),
            "Reconnect",
            ((!busy).into(), On::No),
            t,
            move |s: &mut State| {
                channel_update(s, &reconnect_id, |params| {
                    params.enabled = Some(true);
                });
            },
        ));
    }
    footer = footer.child(el().grow(1.0)).child(channel_button(
        format!("pal-chat-app-{slug}-delete"),
        if confirm { "Remove for good" } else { "Remove" },
        ((!busy).into(), On::No),
        t,
        move |s: &mut State| {
            let Some(drawer) = &mut s.pals_settings else {
                return;
            };
            if drawer.channel_busy.is_some() {
                return;
            }
            let clock = drawer.clock;
            let Some(draft) = drawer
                .channel_drafts
                .iter_mut()
                .find(|draft| draft.id == remove_id)
            else {
                return;
            };
            if draft.confirm_until.is_none() {
                // v1: the armed confirm lapses in 4s.
                draft.confirm_until = Some(clock + CONFIRM_DELETE_SECS);
                return;
            }
            drawer.channel_busy = Some(remove_id.clone());
            drawer.channel_error(&remove_id, String::new());
            s.pals_ui.queue(PalAction::ChannelsDelete {
                channel_id: remove_id.clone(),
            });
        },
    ));
    body = body.child(footer);

    card(body, t).key(format!("pal-chat-app-{slug}"))
}

/// The Chat apps page body (v1 `ChatApps`).
fn chat_apps_page(drawer: &Drawer, t: Tokens) -> El {
    if drawer.channels_supported == Some(false) {
        return label(
            "Chat apps need a newer Koko on the computer this Pal lives on.",
            13.0,
            400.0,
            t.dim(0.8),
        )
        .wrap();
    }
    let mut body = col().key("pal-chat-apps").gap(14.0);
    for channel in drawer
        .channels
        .iter()
        .filter(|channel| channel.pal_id == drawer.pal_id)
    {
        body = body.child(channel_card(drawer, channel, t));
    }
    let mut add = row().gap(8.0).flex_wrap();
    for provider in CHANNEL_PROVIDERS {
        let slug = provider_slug(&provider);
        let adding = drawer.channel_busy.as_deref() == Some(format!("add:{slug}").as_str());
        add = add.child(channel_button(
            format!("pal-chat-apps-add-{slug}"),
            &format!("Add {}", provider.label()),
            ((!adding && drawer.channel_busy.is_none()).into(), On::No),
            t,
            move |s: &mut State| {
                let Some(drawer) = &mut s.pals_settings else {
                    return;
                };
                if drawer.channel_busy.is_some() {
                    return;
                }
                drawer.channel_busy = Some(format!("add:{}", provider_slug(&provider)));
                drawer.channels_error.clear();
                s.pals_ui
                    .queue(PalAction::ChannelsCreate(Box::new(CreateChannel {
                        pal_id: drawer.pal_id.clone(),
                        provider: provider.clone(),
                        label: None,
                        owner_user_ids: Vec::new(),
                    })));
            },
        ));
    }
    if drawer
        .channel_busy
        .as_deref()
        .is_some_and(|busy| busy.starts_with("add:"))
    {
        add = add.child(channel_spinner(
            drawer,
            "pal-chat-apps-add-busy".to_owned(),
            t,
        ));
    }
    body = body.child(add);
    if !drawer.channels_error.is_empty() {
        body = body.child(
            label(&drawer.channels_error, 13.0, 400.0, t.red)
                .key("pal-chat-apps-problem")
                .wrap(),
        );
    }
    body.child(label(NO_SERVER_NOTE, 12.0, 400.0, t.dim(0.7)).wrap())
}

fn page_body(s: &State, drawer: &Drawer, t: Tokens) -> El {
    let form = drawer.form();
    let problems = problems(&form);
    match drawer.page {
        Page::Profile => profile_page(drawer, &form, &problems, t),
        Page::Personality => col()
            .gap(16.0)
            .child(section(
                "Personality",
                "Who the Pal is and how it talks. New conversations use the latest version; one already running keeps its own.",
                t,
            ))
            .child(field(
                "Personality",
                problem_of(&problems, "soul").map(str::to_owned),
                Some(counter(&form.soul, PAL_SOUL_MAX_CHARS)),
                None,
                text_box(
                    "pal-settings-soul-input",
                    &drawer.soul,
                    "Personality",
                    (220.0, On::No, problem_of(&problems, "soul").map(str::to_owned).is_some().into()),
                    |d| &mut d.soul,
                    t,
                ),
                t,
            )),
        Page::AboutYou => col()
            .gap(16.0)
            .child(section(
                "What you know about me",
                "What the Pal should always know about you: your name, how to address you, what you work on.",
                t,
            ))
            .child(field(
                "About me",
                problem_of(&problems, "user_context").map(str::to_owned),
                Some(counter(&form.user_context, PAL_USER_CONTEXT_MAX_CHARS)),
                None,
                text_box(
                    "pal-settings-user-context-input",
                    &drawer.user_context,
                    "What you know about me",
                    (180.0, On::No, problem_of(&problems, "user_context").map(str::to_owned).is_some().into()),
                    |d| &mut d.user_context,
                    t,
                ),
                t,
            )),
        Page::Memory => col()
            .gap(16.0)
            .child(section(
                "Memory",
                "What the Pal saved while you talked. Open one to read, edit or delete it.",
                t,
            ))
            .child(crate::pals_memory::pal_memory_section(
                s,
                t,
                &form.name,
                drawer.capabilities.memory.into(),
            ))
            .child(learning_section(drawer, t)),
        Page::Model => model_page(s, drawer, t),
        Page::Capabilities => {
            let caps = &drawer.capabilities;
            col()
                .gap(16.0)
                .child(section(
                    "Capabilities",
                    "Control what this Pal can remember, track, and automate on its own.",
                    t,
                ))
                .child(card(
                    col()
                        .child(switch_row(
                            "pal-capability-memory",
                            "Memory",
                            "Saves what matters across conversations and reads it back.",
                            caps.memory.into(),
                            On::No,
                            |c| c.memory = !c.memory,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-tasks",
                            "Tasks",
                            "Sees your tasks and can add or update them.",
                            caps.tasks.into(),
                            On::Yes,
                            |c| c.tasks = !c.tasks,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-automations",
                            "Automations",
                            "Can set up schedules that run on their own.",
                            caps.automations.into(),
                            On::Yes,
                            |c| c.automations = !c.automations,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-own-skills",
                            "Own skills",
                            "Can save methods it learns as skills of its own.",
                            caps.own_skills.into(),
                            On::Yes,
                            |c| c.own_skills = !c.own_skills,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-browser",
                            "Browser",
                            if crate::settings::browser_use_doc(s.settings.doc.as_ref()).enabled {
                                "Can open sites in a private browser you can watch."
                            } else {
                                "Can open sites in a private browser, once Browser use is on in Settings."
                            },
                            caps.browser.into(),
                            On::Yes,
                            |c| c.browser = !c.browser,
                            t,
                        )),
                    t,
                ))
        }
        Page::Heartbeat => heartbeat_page(drawer, &form, t),
        Page::ChatApps => col()
            .gap(16.0)
            .child(section(
                "Chat apps",
                "Talk to the Pal from Telegram, Discord or Slack.",
                t,
            ))
            .child(chat_apps_page(drawer, t)),
        Page::Advanced => col()
            .gap(16.0)
            .child(section(
                "Advanced",
                "Low-level overrides and the Pal's local directory.",
                t,
            ))
            .child(field(
                "System prompt",
                problem_of(&problems, "system_prompt").map(str::to_owned),
                (!form.system_prompt.is_empty())
                    .then(|| counter(&form.system_prompt, PAL_SYSTEM_PROMPT_MAX_CHARS)),
                Some("Replaces Koko's own instructions for this Pal. Leave it empty to use them."),
                text_box(
                    "pal-settings-system-prompt-input",
                    &drawer.system_prompt,
                    "System prompt",
                    (110.0, On::No, problem_of(&problems, "system_prompt").map(str::to_owned).is_some().into()),
                    |d| &mut d.system_prompt,
                    t,
                ),
                t,
            ))
            .child(field(
                "Folder",
                None,
                None,
                Some("SOUL.md, memories and skills live here. Editing them by hand changes the Pal too."),
                card(
                    row()
                        .items_center()
                        .gap(8.0)
                        .padding(10.0)
                        .child(
                            row()
                                .grow(1.0)
                                .shrink()
                                .px(10.0)
                                .py(6.0)
                                .radius(7.0)
                                .fill(t.wash(0.045))
                                .child(label(&drawer.home_dir, 12.0, 400.0, t.text).truncate()),
                        )
                        .child(button("pal-settings-folder-copy", "Copy", t, |s: &mut State| {
                            if let Some(drawer) = &s.pals_settings {
                                s.rest.notice =
                                    Some(format!("Folder: {}", drawer.home_dir));
                            }
                        })),
                    t,
                ),
                t,
            )),
        Page::Lifecycle => lifecycle_page(drawer, &form, t),
    }
}

/// The drawer overlay (v1 `Sheet` inset, width 880), or
/// nothing while closed.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    let drawer = s.pals_settings.as_ref()?;
    let form = drawer.form();
    let name = if form.name.trim().is_empty() {
        "Untitled Pal".to_owned()
    } else {
        form.name.trim().to_owned()
    };
    let paused = drawer.status == PalStatus::Paused;
    let state_label = if paused {
        "Paused"
    } else if drawer.status == PalStatus::Error {
        "Error"
    } else {
        "Idle"
    };
    let model = &drawer.capabilities.model;
    let chosen = has_model(model);
    let warn = Color::srgb(if t.dark { 0x00E6_B86A } else { 0x00C9_7B00 });
    let ok = Color::srgb(if t.dark { 0x0040_C977 } else { 0x0016_A34A });

    let header = row()
        .items_center()
        .gap(12.0)
        .pl(20.0)
        .pr(16.0)
        .py(14.0)
        .child(crate::pals_ui::avatar_for(
            &form.name,
            &drawer.pal_id,
            &drawer.avatar,
            drawer.hue,
            drawer.built_in.into(),
            36.0,
            None,
            t,
        ))
        .child(
            col()
                .gap(1.0)
                .shrink()
                .child(label(&name, 15.5, 600.0, t.text).truncate())
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(label(
                            if drawer.built_in {
                                "Built-in Pal"
                            } else {
                                "Pal settings"
                            },
                            11.5,
                            400.0,
                            t.dim(0.68),
                        ))
                        .child(save_words(drawer, t))
                        .child(if drawer.save == Save::Error {
                            button("pal-settings-retry", "Retry", t, |s: &mut State| {
                                if let Some(drawer) = &mut s.pals_settings
                                    && let Some(action) = drawer.retry()
                                {
                                    s.pals_ui.queue(action);
                                }
                            })
                        } else {
                            el()
                        }),
                ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(5.0)
                .padding(4.0)
                .radius(999.0)
                .border(1.0, t.wash(0.08))
                .fill(t.wash(if t.dark { 0.03 } else { 0.025 }))
                .child(pill(
                    "pal-pill-state",
                    state_label,
                    Some(if paused { t.dim(0.4) } else { ok }),
                    t.text,
                    (drawer.page == Page::Lifecycle).into(),
                    Page::Lifecycle,
                    t,
                ))
                .child(pill(
                    "pal-pill-model",
                    &model_label(model),
                    if chosen { None } else { Some(warn) },
                    if chosen { t.text } else { warn },
                    (drawer.page == Page::Model).into(),
                    Page::Model,
                    t,
                ))
                .child(pill(
                    "pal-pill-memory",
                    if drawer.capabilities.memory {
                        "Memory on"
                    } else {
                        "Memory off"
                    },
                    Some(if drawer.capabilities.memory {
                        ok
                    } else {
                        t.dim(0.3)
                    }),
                    if drawer.capabilities.memory {
                        ok
                    } else {
                        t.text
                    },
                    (drawer.page == Page::Memory).into(),
                    Page::Memory,
                    t,
                ))
                .child(pill(
                    "pal-pill-apps",
                    "Chat apps",
                    None,
                    t.text,
                    (drawer.page == Page::ChatApps).into(),
                    Page::ChatApps,
                    t,
                )),
        )
        .child(
            el().key("pal-settings-close")
                .role("button")
                .label("Close".to_owned())
                .size(32.0, 32.0)
                .radius(8.0)
                .center()
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| s.pals_settings = None)
                .child(icon(&CLOSE, 15.0).color(t.dim(0.72))),
        );
    let mut rail = col().w(196.0).padding(12.0).gap(2.0);
    for page in CORE_PAGES {
        rail = rail.child(rail_item(page, (drawer.page == page).into(), On::No, t));
    }
    rail = rail.child(el().h(1.0).fill(t.wash(0.07)).my(8.0).mx(8.0));
    for page in SYSTEM_PAGES {
        rail = rail.child(rail_item(
            page,
            (drawer.page == page).into(),
            (page == Page::Lifecycle).into(),
            t,
        ));
    }

    let mut body = col().gap(22.0).px(28.0).pt(24.0).pb(32.0);
    if drawer.save == Save::Error && !drawer.error.is_empty() {
        body = body.child(label(&drawer.error, 12.0, 400.0, t.red).wrap());
    }
    body = body.child(page_body(s, drawer, t));

    let panel = col()
        .key("pal-settings")
        .w(880.0)
        .h_full()
        .fill(t.popover)
        .border(1.0, t.wash(0.1))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .child(header)
        .child(el().h(1.0).fill(t.wash(0.08)))
        .child(
            row()
                .grow(1.0)
                .min_h(0.0)
                .child(rail)
                .child(el().w(1.0).fill(t.wash(0.08)))
                .child(
                    body.scroll(ScrollSpec::default())
                        .grow(1.0)
                        .shrink()
                        .min_h(0.0),
                ),
        );
    Some(
        row()
            .key("pal-settings-scrim")
            .w_full()
            .h_full()
            .justify_end()
            .fill(Color::BLACK.alpha(0.6))
            .child(panel)
            .absolute(0.0, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pal(version: u32, name: &str, soul: &str) -> Pal {
        Pal::parse(&json!({
            "id": "riri",
            "profile": {
                "name": name, "description": "hi",
                "avatar": { "kind": "preset", "id": "riri" }, "hue": 352,
                "soul": soul, "user_context": "", "system_prompt": "",
                "capabilities": { "memory": true }
            },
            "version": version, "status": "active", "built_in": true,
            "home_dir": "/home/u/.koko/pals/riri",
            "created_at": "2026-11-01T09:00:00Z", "updated_at": "2026-12-20T09:00:00Z"
        }))
        .unwrap()
    }

    #[test]
    fn remove_confirm_lapses_after_four_seconds() {
        let mut drawer = Drawer::seeded();
        assert!(!drawer.channel_drafts.is_empty());
        drawer.tick(100.0);
        assert_eq!(drawer.clock, 100.0);
        drawer.channel_drafts[0].confirm_until = Some(drawer.clock + CONFIRM_DELETE_SECS);
        drawer.tick(103.9);
        assert!(drawer.channel_drafts[0].confirm_until.is_some());
        drawer.tick(104.0);
        assert!(drawer.channel_drafts[0].confirm_until.is_none());
        // The retry synthetic clock neither moves the
        // real clock nor lapses an armed confirm.
        drawer.channel_drafts[0].confirm_until = Some(200.0);
        drawer.tick(f64::MAX / 2.0);
        assert_eq!(drawer.clock, 104.0);
        assert_eq!(drawer.channel_drafts[0].confirm_until, Some(200.0));
    }

    #[test]
    fn autosave_sends_only_changed_fields_after_debounce() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        assert_eq!(drawer.tick(10.0), None);
        drawer.soul = TextEdit::new("be blunt");
        drawer.capabilities.memory = false;
        // First sight of the edit starts the clock.
        assert_eq!(drawer.tick(10.0), None);
        assert_eq!(drawer.tick(10.5), None);
        let action = drawer.tick(10.8).expect("debounced update");
        assert_eq!(action.method(), "pals.update");
        assert_eq!(
            action.params(),
            json!({
                "pal_id": "riri", "expected_version": 3, "soul": "be blunt",
                "capabilities": {
                    "memory": false, "tasks": true, "automations": true,
                    "own_skills": true, "browser": true, "model": {}
                }
            })
        );
        // In flight: no second save queues.
        assert_eq!(drawer.tick(12.0), None);
    }

    #[test]
    fn blocked_field_never_saves_and_problems_match_v1() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        drawer.name = TextEdit::new("  ");
        let form = drawer.form();
        assert_eq!(problems(&form), [("name", "Add a name".to_owned())]);
        assert!(drawer.blocked(&form));
        drawer.tick(0.0);
        assert_eq!(drawer.tick(5.0), None);
        let long = "x".repeat(PAL_SOUL_MAX_CHARS + 1);
        assert_eq!(
            over_limit("Personality", PAL_SOUL_MAX_CHARS, &long).unwrap(),
            "Personality is 12,001 of 12,000 characters"
        );
        assert_eq!(counter("abc", PAL_SOUL_MAX_CHARS), "3 / 12,000");
    }

    #[test]
    fn settle_adopts_version_and_conflict_rebases_edits() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        drawer.soul = TextEdit::new("be blunt");
        drawer.tick(0.0);
        let action = drawer.tick(1.0).unwrap();
        let answer = json!({
            "id": "riri",
            "profile": { "name": "Riri", "description": "hi",
                "avatar": { "kind": "preset", "id": "riri" }, "hue": 352,
                "soul": "be blunt", "capabilities": { "memory": true } },
            "version": 4, "status": "active"
        });
        drawer.apply(&action, Ok(answer));
        assert_eq!(drawer.version, 4);
        assert_eq!(drawer.save, Save::Saved);
        assert_eq!(drawer.form().changed(&drawer.base), Vec::<&str>::new());

        // Conflict: their rename lands, my soul edit stays.
        drawer.soul = TextEdit::new("be dry");
        drawer.tick(2.0);
        let action = drawer.tick(3.0).unwrap();
        let (follow, _) = drawer.apply(&action, Err("version conflict".into()));
        assert_eq!(
            follow,
            [PalAction::Get {
                pal_id: "riri".into()
            }]
        );
        let fresh = json!({
            "id": "riri",
            "profile": { "name": "Riri Two", "description": "hi",
                "avatar": { "kind": "preset", "id": "riri" }, "hue": 352,
                "soul": "be blunt", "capabilities": { "memory": true } },
            "version": 5, "status": "active"
        });
        drawer.apply(&follow[0], Ok(fresh));
        assert_eq!(drawer.version, 5);
        assert_eq!(drawer.name.text, "Riri Two");
        assert_eq!(drawer.soul.text, "be dry");
        assert_eq!(
            drawer.notice,
            "Changed on another device. Your edits are kept."
        );
        // The kept edit saves against the new version.
        let retry = drawer.tick(10.0).expect("rebased save");
        assert_eq!(retry.params()["expected_version"], json!(5));
        assert_eq!(retry.params()["soul"], json!("be dry"));
    }

    #[test]
    fn model_label_and_explicit_rule() {
        assert_eq!(model_label(&PalModel::default()), "No model");
        let model = PalModel {
            provider: Some(ProviderInstance {
                kind: "grok-build".into(),
                instance: "default".into(),
            }),
            model: Some("grok-4".into()),
            effort: Some("xhigh".into()),
        };
        assert!(has_model(&model));
        assert_eq!(model_label(&model), "grok-4 · XHigh");
        // Provider without a model is not explicit (v1).
        let half = PalModel {
            model: None,
            ..model
        };
        assert!(!has_model(&half));
    }

    fn learning_state() -> PalLearningState {
        PalLearningState {
            pal_id: "riri".into(),
            nightly_review: true,
            memory_enabled: true,
            weekly_tidy: false,
            running: false,
            last_review: Some(PalLearningRun {
                job: crate::pals_rpc::PalLearningJob::Review,
                started_at: "2026-12-25T03:00:00Z".into(),
                finished_at: Some("2026-12-25T03:04:00Z".into()),
                outcome: PalLearningOutcome::Updated,
                manual: false,
                summary: Some("Kept 2 memories.".into()),
            }),
            last_tidy: None,
        }
    }

    #[test]
    fn learning_read_set_run_settle_and_hide_unsupported() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        drawer.page = Page::Memory;
        let read = drawer.learning_read();
        assert_eq!(read.method(), "pals.learning.get");
        assert_eq!(read.params(), json!({ "pal_id": "riri" }));
        assert!(drawer.wants(&read));
        // Nothing paints from state until it answers.
        assert!(drawer.learning.is_none());
        let answer = json!({
            "pal_id": "riri", "nightly_review": true,
            "memory_enabled": true, "weekly_tidy": false,
            "running": false,
            "last_review": { "job": "review",
                "started_at": "2026-12-25T03:00:00Z",
                "finished_at": "2026-12-25T03:04:00Z",
                "outcome": "updated", "manual": false,
                "summary": "Kept 2 memories." },
            "last_tidy": null
        });
        drawer.apply(&read, Ok(answer.clone()));
        assert_eq!(drawer.learning, Some(learning_state()));
        // A later read failure keeps the held state; a
        // method-not-found daemon hides the rows.
        drawer.apply(&read, Err("boom".into()));
        assert!(!drawer.learning_unsupported);
        assert!(drawer.learning.is_some());
        drawer.apply(&read, Err("method not found".into()));
        assert!(drawer.learning_unsupported);
        // Set/run answers adopt whole and clear busy.
        let set = PalAction::LearningSet {
            pal_id: "riri".into(),
            nightly_review: Some(false),
            weekly_tidy: None,
        };
        assert_eq!(
            set.params(),
            json!({ "pal_id": "riri", "nightly_review": false })
        );
        drawer.apply(&set, Ok(answer));
        assert!(!drawer.learning_unsupported);
        drawer.learning_starting = true;
        let run = PalAction::LearningRun {
            pal_id: "riri".into(),
        };
        let (_, settled) = drawer.apply(&run, Err("no model".into()));
        assert!(!drawer.learning_starting);
        assert_eq!(
            settled,
            Settled::Notice("Couldn't review Riri. no model".into())
        );
        let (_, settled) = drawer.apply(&set, Err("nope".into()));
        assert_eq!(
            settled,
            Settled::Notice("Couldn't change the learning settings. nope".into())
        );
        // Another Pal's state never adopts.
        let other = PalAction::LearningGet {
            pal_id: "riri".into(),
        };
        drawer.apply(
            &other,
            Ok(json!({ "pal_id": "rhea", "nightly_review": false })),
        );
        assert_eq!(drawer.learning, Some(learning_state()));
    }

    #[test]
    fn learning_changed_only_while_mounted_for_this_pal() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        let changed = |pal_id: Option<&str>| crate::pals_rpc::PalsChanged {
            pal_id: pal_id.map(str::to_owned),
            deleted: false,
        };
        // Profile page: rows unmounted, no re-read.
        assert!(!drawer.learning_changed(&changed(Some("riri"))));
        drawer.page = Page::Memory;
        assert!(drawer.learning_changed(&changed(Some("riri"))));
        assert!(drawer.learning_changed(&changed(None)));
        assert!(!drawer.learning_changed(&changed(Some("rhea"))));
    }

    #[test]
    fn learning_last_line_matches_v1_words() {
        let now = iso_epoch("2026-12-25T03:09:00Z").unwrap();
        assert_eq!(
            learning_last_line(&learning_state(), now),
            "Last review 5m ago: Updated memories or skills"
        );
        assert_eq!(learning_when("2026-12-25T03:08:30Z", now), "just now");
        assert_eq!(learning_when("2026-12-24T03:09:00Z", now), "1d ago");
        assert_eq!(learning_when("2026-12-11T03:09:00Z", now), "2w ago");
        assert_eq!(learning_when("2026-11-03T03:09:00Z", now), "on Nov 3");
        // Offset stamps read as the same instant.
        assert_eq!(iso_epoch("2026-12-25T10:09:00+07:00"), Some(now));
        let mut state = learning_state();
        state.running = true;
        assert_eq!(learning_last_line(&state, now), "Reviewing now");
        state.running = false;
        state.last_review = None;
        assert_eq!(learning_last_line(&state, now), "No review yet");
        let failed = PalLearningRun {
            outcome: PalLearningOutcome::Failed,
            ..learning_state().last_review.unwrap()
        };
        assert_eq!(learning_outcome(&failed), "Did not finish");
    }

    #[test]
    fn lifecycle_and_delete_settle() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        let pause = PalAction::Lifecycle {
            pal_id: "riri".into(),
            action: PalLifecycleAction::Pause,
        };
        assert!(drawer.wants(&pause));
        let answer = json!({
            "id": "riri", "profile": { "name": "Riri" },
            "version": 3, "status": "paused"
        });
        drawer.apply(&pause, Ok(answer));
        assert_eq!(drawer.status, PalStatus::Paused);
        let delete = PalAction::Delete {
            pal_id: "riri".into(),
            keep_threads: true,
        };
        let (_, settled) = drawer.apply(&delete, Ok(json!({})));
        assert_eq!(settled, Settled::Close);
        let (_, settled) = drawer.apply(&delete, Err("nope".into()));
        assert_eq!(settled, Settled::None);
    }

    #[test]
    fn avatar_upload_queues_settles_and_refusal_paints() {
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        let image = || crate::pals_create::PickedImage {
            mime: "image/png".into(),
            data_base64: "aGk=".into(),
            preview: None,
            name: "momo.png".into(),
        };
        let action = drawer.queue_avatar(image()).expect("queued");
        // The picked picture is held for its preview.
        assert!(drawer.avatar_picked.is_some());
        assert_eq!(action.method(), "pals.avatar.set");
        assert_eq!(action.params()["expected_version"], json!(3));
        assert!(drawer.wants(&action));
        // Busy: a second pick drops instead of queueing
        // behind the version about to move.
        assert!(drawer.queue_avatar(image()).is_none());
        let answer = json!({
            "id": "riri",
            "profile": { "name": "Riri", "description": "hi",
                "avatar": { "kind": "image", "revision": 1 }, "hue": 352,
                "soul": "be kind", "capabilities": { "memory": true } },
            "version": 4, "status": "active"
        });
        let (follow, _) = drawer.apply(&action, Ok(answer));
        assert_eq!(follow, [PalAction::List]);
        assert_eq!(drawer.version, 4);
        assert!(drawer.avatar.is_image());
        assert!(!drawer.avatar_busy);
        // Refusal names itself in the field, avatar kept.
        let action = drawer.queue_avatar(image()).expect("queued again");
        let (follow, _) = drawer.apply(&action, Err("too large".into()));
        assert!(follow.is_empty());
        assert_eq!(
            drawer.avatar_error,
            "Couldn't set the Pal's picture: too large"
        );
        // Refusal clears the picked preview (v1).
        assert!(drawer.avatar_picked.is_none());
        assert!(drawer.avatar.is_image());
    }

    #[test]
    fn heartbeat_page_gates_and_settle() {
        assert_eq!(custom_interval("15"), Some(15));
        assert_eq!(custom_interval("1440"), Some(1440));
        assert_eq!(custom_interval("14"), None);
        assert_eq!(custom_interval("1441"), None);
        assert_eq!(custom_interval(""), None);
        assert_eq!(custom_interval("1.5"), None);
        assert!(idea_ready("  a thought "));
        assert!(!idea_ready("   "));
        assert!(!idea_ready(&"x".repeat(HEARTBEAT_IDEA_MAX_CHARS + 1)));
        assert_eq!(Page::Heartbeat.id(), "heartbeat");
        assert_eq!(CORE_PAGES[6], Page::Heartbeat);

        // No heartbeat yet: configure names revision 0
        // with the opt-in defaults patched on.
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        assert!(drawer.heartbeat.is_none());
        let action = heartbeat_patch(&drawer, |config| {
            if let HeartbeatAction::Configure { enabled, .. } = config {
                *enabled = true;
            }
        });
        assert_eq!(
            action.params(),
            json!({ "pal_id": "riri", "revision": 0,
                "action": "configure", "enabled": true,
                "interval_minutes": 60, "quiet_start": 0,
                "quiet_end": 8 })
        );
        assert!(drawer.wants(&action));

        // Settle adopts the returned heartbeat whole and
        // clears the idea box after a remember.
        drawer.hb_idea = TextEdit::new("the plants");
        let remember = drawer.heartbeat_action(HeartbeatAction::Remember {
            text: "the plants".to_owned(),
        });
        let mut answer = pal(3, "Riri", "be kind");
        answer.heartbeat = Some(PalHeartbeat {
            revision: 1,
            enabled: true,
            interval_minutes: 60,
            quiet_end: 8,
            intentions: vec![PalIntention {
                id: "i1".to_owned(),
                text: "the plants".to_owned(),
                ..PalIntention::default()
            }],
            ..PalHeartbeat::default()
        });
        let value = json!({
            "id": "riri", "version": 3, "status": "active",
            "profile": { "name": "Riri" },
            "heartbeat": answer.heartbeat.as_ref().unwrap().to_json(),
        });
        let (_, settled) = drawer.apply(&remember, Ok(value));
        assert_eq!(settled, Settled::None);
        assert_eq!(drawer.heartbeat.as_ref().unwrap().revision, 1);
        assert_eq!(drawer.hb_idea.text, "");

        // A refusal names the surface, keeps the state.
        let (_, settled) = drawer.apply(
            &drawer.heartbeat_action(HeartbeatAction::Run),
            Err("revision moved".to_owned()),
        );
        assert_eq!(
            settled,
            Settled::Notice("Couldn't update heartbeat. revision moved".to_owned())
        );
        assert_eq!(drawer.heartbeat.as_ref().unwrap().revision, 1);

        // Adopt syncs heartbeat without a profile bump.
        let mut newer = pal(3, "Riri", "be kind");
        newer.heartbeat = Some(PalHeartbeat {
            revision: 2,
            ..PalHeartbeat::default()
        });
        drawer.adopt(&newer);
        assert_eq!(drawer.heartbeat.as_ref().unwrap().revision, 2);
        assert_eq!(
            history_line(&HeartbeatRun {
                at: "2026-12-26T09:00:00Z".to_owned(),
                outcome: "suggested".to_owned(),
                tokens: 812,
            }),
            "2026-12-26 09:00 \u{b7} suggested \u{b7} 812 tokens"
        );
    }

    #[test]
    fn chat_apps_model_and_settle_match_v1() {
        // v1 model.test.ts cases.
        let mut drawer = Drawer::open(&pal(3, "Riri", "be kind"));
        let read = drawer.channels_read().expect("first read");
        assert_eq!(read.method(), "pals.channels.list");
        assert_eq!(read.params(), json!({}));
        assert!(drawer.channels_read().is_none(), "one read in flight");
        let channel = |patch: serde_json::Value| {
            let mut base = json!({
                "id": "c1", "pal_id": "riri", "provider": "telegram",
                "label": "Riri on Telegram", "enabled": true,
                "status": "connected", "bot_name": "@riri_bot",
                "owner_user_ids": ["111"], "guest_reply_limit": 5,
                "secrets": { "bot_token": "set" },
                "created_at": "2026-12-19T00:00:00Z",
                "updated_at": "2026-12-19T00:00:00Z"
            });
            base.as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            base
        };
        drawer.apply(&read, Ok(json!({ "channels": [channel(json!({}))] })));
        assert_eq!(drawer.channels_supported, Some(true));
        let held = &drawer.channels[0];
        assert_eq!(
            channel_status_line(held),
            "Connected to Telegram as @riri_bot."
        );
        assert_eq!(missing_tokens(held), Vec::<&str>::new());
        assert_eq!(parse_ids(" 111, 222\n333  111 ,,"), ["111", "222", "333"]);
        assert_eq!(parse_ids(""), Vec::<String>::new());
        for provider in CHANNEL_PROVIDERS {
            assert!(setup_steps(&provider).len() > 3);
        }
        assert!(
            setup_steps(&PalChannelProvider::Telegram)
                .join(" ")
                .contains("Do not set a webhook")
        );

        // Create settles by put; refusal paints the page line.
        let create = PalAction::ChannelsCreate(Box::new(CreateChannel {
            pal_id: "riri".into(),
            provider: PalChannelProvider::Slack,
            label: None,
            owner_user_ids: Vec::new(),
        }));
        assert!(drawer.wants(&create));
        assert_eq!(
            create.params(),
            json!({ "pal_id": "riri", "provider": "slack" })
        );
        drawer.channel_busy = Some("add:slack".into());
        drawer.apply(
            &create,
            Ok(channel(json!({
                "id": "c2", "provider": "slack", "label": "Riri on Slack",
                "enabled": false, "status": "stopped", "bot_name": null,
                "owner_user_ids": [],
                "secrets": { "bot_token": "missing", "app_token": "missing" }
            }))),
        );
        assert_eq!(drawer.channels.len(), 2);
        assert_eq!(
            channel_status_line(&drawer.channels[1]),
            "Paste the bot token and app-level token to connect."
        );
        assert!(drawer.channel_drafts[1].steps, "fresh card opens steps");

        // Update refusal paints on the card, keeps the row.
        let update = PalAction::ChannelsUpdate(Box::new(UpdateChannel {
            channel_id: "c1".into(),
            enabled: Some(false),
            ..UpdateChannel::default()
        }));
        assert!(drawer.wants(&update));
        drawer.apply(&update, Err("daemon said no".into()));
        assert_eq!(
            drawer.channel_drafts[0].error,
            "Couldn\u{2019}t save the connection. daemon said no."
        );
        assert!(drawer.channels[0].enabled);

        // Token save clears the boxes only on success.
        drawer.channel_drafts[1].bot = TextEdit::new(" xoxb-secret ");
        let secrets = PalAction::ChannelsSetSecrets(Box::new(SetChannelSecrets {
            channel_id: "c2".into(),
            bot_token: Some("xoxb-secret".into()),
            app_token: None,
        }));
        let (_, settled) = drawer.apply(
            &secrets,
            Ok(channel(json!({
                "id": "c2", "provider": "slack", "label": "Riri on Slack",
                "enabled": false, "status": "stopped",
                "secrets": { "bot_token": "set", "app_token": "missing" }
            }))),
        );
        assert_eq!(settled, Settled::Notice("Saved the token".into()));
        assert_eq!(drawer.channel_drafts[1].bot.text, "");
        assert_eq!(missing_tokens(&drawer.channels[1]), ["app-level token"]);

        // Check tokens: problem paints, ok notices.
        let check = PalAction::ChannelsTest {
            channel_id: "c1".into(),
        };
        drawer.apply(
            &check,
            Ok(json!({ "ok": false, "problem": "Telegram refused the bot token." })),
        );
        assert_eq!(
            drawer.channel_drafts[0].test_problem,
            "Telegram refused the bot token."
        );
        let (_, settled) = drawer.apply(&check, Ok(json!({ "ok": true, "bot_name": "@riri_bot" })));
        assert_eq!(
            settled,
            Settled::Notice("Telegram accepted the tokens for @riri_bot".into())
        );
        assert_eq!(drawer.channel_drafts[0].test_problem, "");

        // Delete drops row + draft and notices the label.
        let delete = PalAction::ChannelsDelete {
            channel_id: "c2".into(),
        };
        let (_, settled) = drawer.apply(&delete, Ok(json!({})));
        assert_eq!(settled, Settled::Notice("Removed Riri on Slack".into()));
        assert_eq!(drawer.channels.len(), 1);
        assert_eq!(drawer.channel_drafts.len(), 1);

        // A daemon without chat apps says so (v1).
        let read = drawer.channels_read().expect("re-read");
        drawer.apply(&read, Err("method not found".into()));
        assert_eq!(drawer.channels_supported, Some(false));
        assert!(drawer.channels.is_empty());
    }

    #[test]
    fn guest_limit_number_keys_and_refusal_copy() {
        // v1 NumberField arrows: step the typed value,
        // clamp 1..=50, unparsable steps from saved.
        assert_eq!(limit_step("5", 5, 1), 6);
        assert_eq!(limit_step("5", 5, -1), 4);
        assert_eq!(limit_step("50", 5, 1), 50);
        assert_eq!(limit_step("1", 5, -1), 1);
        assert_eq!(limit_step(" 9 ", 5, 1), 10);
        assert_eq!(limit_step("", 5, 1), 6);
        assert_eq!(limit_step("abc", 5, -1), 4);
        // v1 problemSentence: plain daemon words ride
        // the headline; wire jargon stays detail-only.
        assert_eq!(
            channel_refusal("save the token", "That token was refused"),
            "Couldn\u{2019}t save the token. That token was refused."
        );
        assert_eq!(
            channel_refusal("check the tokens", "method not found: pals.channels.test"),
            "Update Koko to check the tokens. This needs a newer Koko on this computer."
        );
        assert_eq!(
            channel_refusal("remove the connection", "connection lost"),
            "Can't reach Koko to remove the connection. Check the connection. Koko keeps trying."
        );
    }
}

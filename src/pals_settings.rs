//! Pal settings drawer (v1 `6b5042c`
//! `pals/PalSettings.tsx` + `pals/PalModelControl.tsx` +
//! `packages/koko-client/src/pals.ts` form logic): an
//! 880-wide inset sheet, header identity + save state +
//! status pills (state / model / memory / chat apps,
//! each jumping to its page), a 196 rail (Profile,
//! Personality, About you, Memory, Model, Capabilities,
//! Chat apps, Advanced, Lifecycle) and one focused page.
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
//! here are the same choices inline. Avatar image
//! upload, Chat apps and Learning & routines are their
//! own lanes: those pages/rows say so named instead of
//! faking a surface. Opened by secondary-pressing a
//! Pal card (v1 card menu's Settings item; the menu
//! itself is owed).

use rune::{Color, El, Icon, ScrollSpec, TextEdit, col, el, icon, row, text_input};
use serde_json::Value;

use crate::pals_rpc::{
    PAL_DESCRIPTION_MAX_CHARS, PAL_NAME_MAX_CHARS, PAL_SOUL_MAX_CHARS, PAL_SYSTEM_PROMPT_MAX_CHARS,
    PAL_USER_CONTEXT_MAX_CHARS, Pal, PalAction, PalAvatar, PalCapabilities, PalLifecycleAction,
    PalModel, PalOutcome, PalStatus, ProviderInstance, UpdatePal,
};
use crate::settings::{button, switch};
use crate::{State, Tokens, font, glyph, label};

static CLOSE: Icon = glyph(
    "pal-settings-close",
    r#"<path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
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
            Self::ChatApps => "Chat apps",
            Self::Advanced => "Advanced",
            Self::Lifecycle => "Lifecycle",
        }
    }
}

const CORE_PAGES: [Page; 7] = [
    Page::Profile,
    Page::Personality,
    Page::AboutYou,
    Page::Memory,
    Page::Model,
    Page::Capabilities,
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
    confirm_delete: bool,
    keep_threads: bool,
    /// Agent row the Model page shows.
    model_agent: usize,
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
            confirm_delete: false,
            keep_threads: true,
            model_agent: 0,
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
        let form = self.form();
        if form != self.last_form {
            self.last_form = form.clone();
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
        if pal.id != self.pal_id || pal.version <= self.version {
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
            | PalAction::Delete { pal_id, .. } => pal_id == &self.pal_id,
            _ => false,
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
            (PalAction::Delete { .. }, Err(reason)) => {
                self.confirm_delete = false;
                (Vec::new(), Settled::Notice(reason))
            }
            _ => (Vec::new(), Settled::None),
        }
    }

    /// Seeded scene drawer (pal-settings snaps): Riri
    /// with a persona, a model and memory on.
    pub fn seeded() -> Self {
        let pal = Pal::parse(&serde_json::json!({
            "id": "riri",
            "profile": {
                "name": "Riri",
                "description": "Your first Pal. Keeps track of what matters and says it plainly.",
                "avatar": { "kind": "preset", "id": "riri" },
                "hue": 352,
                "soul": "Warm, direct, a little dry. Short answers first, detail when it helps. Never performative.",
                "user_context": "Works on Koko. In Japan for now; home base is Jakarta.",
                "system_prompt": "",
                "capabilities": {
                    "memory": true, "tasks": true, "automations": true, "own_skills": true,
                    "model": {
                        "provider": { "kind": "grok-build", "instance": "default" },
                        "model": "grok-4", "effort": "high"
                    }
                }
            },
            "version": 3, "status": "active", "built_in": true, "pinned": true,
            "home_dir": "~/.koko/pals/riri",
            "created_at": "2026-11-01T09:00:00Z",
            "updated_at": "2026-12-20T09:00:00Z"
        }))
        .expect("seeded pal parses");
        Self::open(&pal)
    }
}

/// The RPC code is lost on the call path (message only),
/// so v1's conflict check matches the text (house
/// pattern, pals_memory).
fn is_conflict(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("conflict") || lower.contains("-32004") || lower.contains("version")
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
    active: bool,
    page: Page,
    t: Tokens,
) -> El {
    let mut out = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .a11y_selected(active)
        .h(25.0)
        .items_center()
        .gap(5.0)
        .pl(9.0)
        .pr(10.0)
        .radius(999.0)
        .border(1.0, t.wash(if active { 0.16 } else { 0.08 }))
        .fill(if active {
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
    if page == Page::Memory {
        let pal_id = drawer.pal_id.clone();
        for call in s.settings.memory.open_pal(&pal_id) {
            s.settings.queue_call(crate::settings::Call::Memory(call));
        }
    }
}

fn rail_item(page: Page, selected: bool, danger: bool, t: Tokens) -> El {
    let fg = if danger && !selected {
        t.red
    } else if selected {
        t.text
    } else {
        t.dim(0.68)
    };
    row()
        .key(format!("pal-settings-jump-{}", page.id()))
        .role("button")
        .label(page.label().to_owned())
        .a11y_selected(selected)
        .h(34.0)
        .items_center()
        .px(10.0)
        .radius(9.0)
        .fill(if selected {
            t.wash(0.09)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(if selected { 0.09 } else { 0.05 }))
        .on_press(move |s: &mut State| set_page(s, page))
        .child(label(
            page.label(),
            13.0,
            if selected { 600.0 } else { 500.0 },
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
    height: f32,
    single: bool,
    invalid: bool,
    pick: fn(&mut Drawer) -> &mut TextEdit,
    t: Tokens,
) -> El {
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
    if single {
        input = input.single_line();
    }
    col()
        .h(height)
        .px(10.0)
        .py(8.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(1.0, if invalid { t.red } else { t.wash(0.09) })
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
    on: bool,
    divider: bool,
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
        .child(switch(key, on.into(), t, move |s: &mut State| {
            if let Some(drawer) = &mut s.pals_settings {
                flip(&mut drawer.capabilities);
            }
        }));
    if divider {
        col()
            .child(el().h(1.0).fill(t.wash(0.07)).mx(16.0))
            .child(out)
    } else {
        col().child(out)
    }
}

fn profile_page(
    drawer: &Drawer,
    form: &Form,
    problems: &[(&'static str, String)],
    t: Tokens,
) -> El {
    let hues: [u32; 8] = [352, 20, 45, 120, 160, 210, 265, 300];
    let mut swatches = row().gap(8.0).items_center();
    for hue in hues {
        let selected = drawer.hue == Some(hue);
        swatches = swatches.child(
            el().key(format!("pal-settings-hue-{hue}"))
                .role("button")
                .label(format!("Hue {hue}"))
                .a11y_selected(selected)
                .size(22.0, 22.0)
                .radius(11.0)
                .fill(crate::pals_ui::disc_color(hue))
                .border(
                    if selected { 2.0 } else { 1.0 },
                    if selected { t.text } else { t.wash(0.1) },
                )
                .on_press(move |s: &mut State| {
                    if let Some(drawer) = &mut s.pals_settings {
                        drawer.hue = Some(hue);
                    }
                }),
        );
    }
    col()
        .gap(16.0)
        .child(section(
            "Profile",
            "How this Pal appears in your sidebar and chat header.",
            t,
        ))
        .child(
            row()
                .items_center()
                .gap(14.0)
                .child(crate::pals_ui::avatar_for(
                    &form.name,
                    &drawer.pal_id,
                    &drawer.avatar,
                    drawer.hue,
                    52.0,
                    t,
                ))
                .child(
                    col()
                        .gap(6.0)
                        .child(label("Avatar colour", 13.0, 500.0, t.text))
                        .child(swatches),
                ),
        )
        .child(field(
            "Emoji avatar",
            None,
            None,
            Some("Use an emoji instead of the portrait. Picture upload isn't in this build yet."),
            row()
                .gap(8.0)
                .items_center()
                .child(
                    text_box(
                        "pal-settings-emoji-input",
                        &drawer.emoji,
                        "Emoji avatar",
                        32.0,
                        true,
                        false,
                        |d| &mut d.emoji,
                        t,
                    )
                    .w(120.0),
                )
                .child(button(
                    "pal-settings-emoji-use",
                    "Use emoji",
                    t,
                    |s: &mut State| {
                        if let Some(drawer) = &mut s.pals_settings {
                            let emoji = drawer.emoji.text.trim().to_owned();
                            if !emoji.is_empty() {
                                drawer.avatar = PalAvatar::Emoji { emoji };
                            }
                        }
                    },
                )),
            t,
        ))
        .child(field(
            "Name",
            problem_of(problems, "name").map(str::to_owned),
            None,
            None,
            text_box(
                "pal-settings-name-input",
                &drawer.name,
                "Name",
                32.0,
                true,
                problem_of(problems, "name").map(str::to_owned).is_some(),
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
                64.0,
                false,
                problem_of(problems, "description")
                    .map(str::to_owned)
                    .is_some(),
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
    let mut body = col()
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
                        .child(button("pal-lifecycle-delete", "Delete…", t, |s: &mut State| {
                            if let Some(drawer) = &mut s.pals_settings {
                                drawer.confirm_delete = true;
                            }
                        })),
                ),
        );
    if drawer.confirm_delete {
        body = body.child(
            col()
                .gap(10.0)
                .padding(16.0)
                .radius(12.0)
                .fill(t.popover)
                .border(1.0, t.wash(0.1))
                .child(label(&format!("Delete “{name}”?"), 15.0, 600.0, t.text).wrap())
                .child(
                    label(
                        if drawer.built_in {
                            "Its settings and memory are removed. A fresh built-in Pal returns the next time you use Pals."
                        } else {
                            "Its settings and memory are removed. This can’t be undone."
                        },
                        13.0,
                        400.0,
                        t.dim(0.72),
                    )
                    .wrap(),
                )
                .child(
                    row()
                        .items_center()
                        .gap(10.0)
                        .child(switch(
                            "delete-pal-keep",
                            drawer.keep_threads.into(),
                            t,
                            |s: &mut State| {
                                if let Some(drawer) = &mut s.pals_settings {
                                    drawer.keep_threads = !drawer.keep_threads;
                                }
                            },
                        ))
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
                .child(
                    row()
                        .justify_end()
                        .gap(8.0)
                        .child(button("delete-pal-cancel", "Cancel", t, |s: &mut State| {
                            if let Some(drawer) = &mut s.pals_settings {
                                drawer.confirm_delete = false;
                            }
                        }))
                        .child(
                            row()
                                .key("delete-pal-confirm")
                                .role("button")
                                .label("Delete Pal".to_owned())
                                .h(28.0)
                                .items_center()
                                .px(12.0)
                                .radius(8.0)
                                .fill(t.red)
                                .hover(t.red.alpha(0.85))
                                .on_press(|s: &mut State| {
                                    if let Some(drawer) = &s.pals_settings {
                                        s.pals_ui.queue(PalAction::Delete {
                                            pal_id: drawer.pal_id.clone(),
                                            keep_threads: drawer.keep_threads,
                                        });
                                    }
                                })
                                .child(label("Delete Pal", 13.0, 500.0, Color::WHITE)),
                        ),
                ),
        );
    }
    body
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
                    220.0,
                    false,
                    problem_of(&problems, "soul").map(str::to_owned).is_some(),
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
                    180.0,
                    false,
                    problem_of(&problems, "user_context").map(str::to_owned).is_some(),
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
            .child(
                col()
                    .gap(8.0)
                    .child(label("Learning & routines", 13.0, 600.0, t.text))
                    .child(
                        label(
                            "Learning & routines aren't in this build yet — nightly review and tidy switches land with that lane.",
                            13.0,
                            400.0,
                            t.dim(0.68),
                        )
                        .wrap(),
                    ),
            ),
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
                            caps.memory,
                            false,
                            |c| c.memory = !c.memory,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-tasks",
                            "Tasks",
                            "Sees your tasks and can add or update them.",
                            caps.tasks,
                            true,
                            |c| c.tasks = !c.tasks,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-automations",
                            "Automations",
                            "Can set up schedules that run on their own.",
                            caps.automations,
                            true,
                            |c| c.automations = !c.automations,
                            t,
                        ))
                        .child(switch_row(
                            "pal-capability-own-skills",
                            "Own skills",
                            "Can save methods it learns as skills of its own.",
                            caps.own_skills,
                            true,
                            |c| c.own_skills = !c.own_skills,
                            t,
                        )),
                    t,
                ))
        }
        Page::ChatApps => col()
            .gap(16.0)
            .child(section(
                "Chat apps",
                "Talk to the Pal from Telegram, Discord or Slack.",
                t,
            ))
            .child(
                label(
                    "Chat apps aren't in this build yet — nothing was connected. The channels lane brings Telegram, Discord and Slack here.",
                    13.0,
                    400.0,
                    t.dim(0.68),
                )
                .wrap(),
            ),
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
                    110.0,
                    false,
                    problem_of(&problems, "system_prompt").map(str::to_owned).is_some(),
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
            36.0,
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
                    drawer.page == Page::Lifecycle,
                    Page::Lifecycle,
                    t,
                ))
                .child(pill(
                    "pal-pill-model",
                    &model_label(model),
                    if chosen { None } else { Some(warn) },
                    if chosen { t.text } else { warn },
                    drawer.page == Page::Model,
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
                    drawer.page == Page::Memory,
                    Page::Memory,
                    t,
                ))
                .child(pill(
                    "pal-pill-apps",
                    "Chat apps",
                    None,
                    t.text,
                    drawer.page == Page::ChatApps,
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
        rail = rail.child(rail_item(page, drawer.page == page, false, t));
    }
    rail = rail.child(el().h(1.0).fill(t.wash(0.07)).my(8.0).mx(8.0));
    for page in SYSTEM_PAGES {
        rail = rail.child(rail_item(
            page,
            drawer.page == page,
            page == Page::Lifecycle,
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
                    "own_skills": true, "model": {}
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
        assert_eq!(settled, Settled::Notice("nope".into()));
    }
}

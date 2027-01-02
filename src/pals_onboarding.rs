//! Pals onboarding (v1 `7d6028d`
//! `pals/Onboarding.tsx`, 800 dialog): "Set up
//! Pals…" from the Pals section options. Step 1
//! "Meet your Pal": up to three starter cards
//! (existing Pals first, then non-duplicate
//! presets), a quick rename, or jump to custom Pal
//! creation. Step 2 "Model & setup": explicit model
//! (the shared create picker, v1 `PalModelControl`),
//! shared About-you text, Memory / Tasks /
//! Automations / Own skills switches, and an
//! optional chat-apps finish. Finish saves through
//! the real wire: an existing Pal via `pals.update`
//! (expected version, capabilities merged over its
//! own), a preset via `pals.create` plus its bundled
//! portrait (`pals.avatar.set`, non-Riri, v1
//! `readPresetPortrait`); then the Pal opens
//! (`pals.open`), and the chat-apps finish lands in
//! its settings drawer on the Chat apps page (v1
//! `openPalSettings(id, 'chat-apps')`). Dismiss and
//! finish record the done flag (v1 localStorage
//! `koko.pals.onboarding.done`; ours
//! `pals-onboarding.json` in the app root, written
//! live only). v1 never auto-opens it — the
//! first-open effect is a no-op comment there — so
//! neither does this.

use rune::{Color, El, Icon, Key, ScrollSpec, TextEdit, col, el, icon, row};

use crate::pals_create::{ModelTarget, button, disc, model_field, text_area, text_field};
use crate::pals_rpc::{Pal, PalCapabilities, PalModel, PalPreset};
use crate::pals_ui::{Mark, avatar, avatar_for, ring_color, ring_geometry};
use crate::settings::{On, switch};
use crate::{State, Tokens, glyph, label};

static PLUS: Icon = glyph(
    "pal-onboarding-plus",
    r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"#,
);
static ARROW_LEFT: Icon = glyph(
    "pal-onboarding-arrow-left",
    r#"<path d="M20 12H5M11 6l-6 6 6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static CHECK: Icon = glyph(
    "pal-onboarding-check",
    r#"<path d="M5.252 12.7 10.2 18.63 18.748 5.37" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// One starter card (v1 `StarterChoice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Pal(String),
    Preset(String),
}

/// The save a finish press queued, so its settle is
/// told apart from the create dialog's / drawer's
/// own calls on the same wire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finishing {
    Update(String),
    Create,
}

/// The onboarding form (v1 `PalOnboardingView`
/// state).
#[derive(Debug)]
pub struct Form {
    /// 1 = Meet your Pal, 2 = Model & setup.
    pub step: u8,
    pub selected: Option<Choice>,
    pub name: TextEdit,
    pub about: TextEdit,
    pub model: PalModel,
    pub model_open: bool,
    pub memory: bool,
    pub tasks: bool,
    pub automations: bool,
    pub own_skills: bool,
    /// A finish save (or its portrait set) in flight.
    pub busy: bool,
    pub error: String,
    /// Finish through "Set up chat apps".
    pub open_apps_after: bool,
    pub finishing: Option<Finishing>,
    /// Created Pal awaiting its portrait set, then
    /// open (the create flow's `pending_open` shape).
    pub pending_open: Option<String>,
}

/// Up to three starter cards: existing Pals first,
/// then presets whose name no Pal already carries
/// (v1 `choices`).
pub fn choices(details: &[Pal], presets: &[PalPreset]) -> Vec<Choice> {
    let mut out: Vec<Choice> = details
        .iter()
        .take(3)
        .map(|pal| Choice::Pal(pal.id.clone()))
        .collect();
    let taken: Vec<String> = details
        .iter()
        .map(|pal| pal.profile.name.trim().to_lowercase())
        .collect();
    for preset in presets {
        if out.len() >= 3 {
            break;
        }
        if taken.contains(&preset.name.trim().to_lowercase()) {
            continue;
        }
        out.push(Choice::Preset(preset.id.clone()));
    }
    out
}

impl Form {
    /// Open seeded from the first starter card (v1
    /// initial state).
    pub fn open(details: &[Pal], presets: &[PalPreset]) -> Self {
        let mut form = Self {
            step: 1,
            selected: None,
            name: TextEdit::default(),
            about: TextEdit::default(),
            model: PalModel::default(),
            model_open: false,
            memory: true,
            tasks: true,
            automations: true,
            own_skills: true,
            busy: false,
            error: String::new(),
            open_apps_after: false,
            finishing: None,
            pending_open: None,
        };
        if let Some(first) = choices(details, presets).into_iter().next() {
            form.pick(details, presets, first);
        }
        form
    }

    /// Pick a starter card (v1 `pickChoice`): a Pal
    /// seeds every field from its profile; a preset
    /// seeds name/model/switches and keeps whatever
    /// About-you text is already typed.
    pub fn pick(&mut self, details: &[Pal], presets: &[PalPreset], choice: Choice) {
        self.error.clear();
        match &choice {
            Choice::Pal(id) => {
                if let Some(pal) = details.iter().find(|pal| &pal.id == id) {
                    let profile = &pal.profile;
                    self.name = TextEdit::new(&profile.name);
                    self.about = TextEdit::new(&profile.user_context);
                    self.model = profile.capabilities.model.clone();
                    self.memory = profile.capabilities.memory;
                    self.tasks = profile.capabilities.tasks;
                    self.automations = profile.capabilities.automations;
                    self.own_skills = profile.capabilities.own_skills;
                }
            }
            Choice::Preset(id) => {
                if let Some(preset) = presets.iter().find(|preset| &preset.id == id) {
                    self.name = TextEdit::new(&preset.name);
                    self.model = PalModel::default();
                    self.memory = true;
                    self.tasks = true;
                    self.automations = true;
                    self.own_skills = true;
                }
            }
        }
        self.selected = Some(choice);
    }

    /// The card actually in force: the pick while it
    /// is still offered, else the first card (v1
    /// `selected` fallback; fields keep their text).
    pub fn resolved(&self, details: &[Pal], presets: &[PalPreset]) -> Option<Choice> {
        let offered = choices(details, presets);
        match &self.selected {
            Some(picked) if offered.contains(picked) => Some(picked.clone()),
            _ => offered.into_iter().next(),
        }
    }

    /// Typed name, else the card's own, else
    /// "your Pal" (v1 `displayName`).
    pub fn display_name(&self, details: &[Pal], presets: &[PalPreset]) -> String {
        let typed = self.name.text.trim();
        if !typed.is_empty() {
            return typed.to_owned();
        }
        match self.resolved(details, presets) {
            Some(Choice::Pal(id)) => details
                .iter()
                .find(|pal| pal.id == id)
                .map(|pal| pal.profile.name.clone())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "your Pal".to_owned()),
            Some(Choice::Preset(id)) => presets
                .iter()
                .find(|preset| preset.id == id)
                .map(|preset| preset.name.clone())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| "your Pal".to_owned()),
            None => "your Pal".to_owned(),
        }
    }

    /// The four switches + explicit model (v1
    /// `capabilities`).
    pub fn capabilities(&self) -> PalCapabilities {
        PalCapabilities {
            memory: self.memory,
            tasks: self.tasks,
            automations: self.automations,
            own_skills: self.own_skills,
            browser: true,
            model: self.model.clone(),
        }
    }
}

// ---- view ----

fn step_pill(num: u8, words: &str, active: On, done: On, t: Tokens) -> El {
    let active = active == On::Yes;
    let done = done == On::Yes;
    let ok = if t.dark {
        Color::srgb_u8(0x40, 0xc9, 0x77)
    } else {
        Color::srgb_u8(0x16, 0xa3, 0x4a)
    };
    let fg = if done {
        ok
    } else if active {
        t.accent()
    } else {
        t.dim(0.62)
    };
    let mut pill = row()
        .key(format!("onboarding-step-{num}"))
        .items_center()
        .gap(6.0)
        .h(26.0)
        .pl(12.0)
        .pr(13.0)
        .radius(999.0)
        .border(
            1.0,
            if done {
                ok.alpha(0.45)
            } else if active {
                t.accent().alpha(0.45)
            } else {
                t.wash(0.1)
            },
        )
        .fill(if done {
            ok.alpha(if t.dark { 0.12 } else { 0.08 })
        } else if active {
            t.accent().alpha(if t.dark { 0.12 } else { 0.08 })
        } else {
            t.wash(0.03)
        });
    if done {
        pill = pill.child(icon(&CHECK, 11.0).color(ok));
    }
    pill.child(label(&format!("{num}. {words}"), 11.5, 500.0, fg))
}

/// v1 kit ghost/secondary button (ghost: no fill
/// at rest; secondary: quiet wash).
fn nav_button(
    key: &str,
    words: &str,
    glyph_icon: Option<&'static Icon>,
    filled: On,
    enabled: On,
    t: Tokens,
    on_press: fn(&mut State),
) -> El {
    let enabled = enabled == On::Yes;
    let mut el = row()
        .key(key.to_owned())
        .role("button")
        .label(words.to_owned())
        .h(30.0)
        .items_center()
        .gap(6.0)
        .px(12.0)
        .radius(8.0)
        .fill(if filled == On::Yes {
            t.wash(if t.dark { 0.075 } else { 0.05 })
        } else {
            Color::TRANSPARENT
        })
        .opacity(if enabled { 1.0 } else { 0.45 });
    if let Some(glyph_icon) = glyph_icon {
        el = el.child(icon(glyph_icon, 13.0).color(t.dim(0.72)));
    }
    el = el.child(label(words, 13.0, 500.0, t.text));
    if enabled {
        el = el.hover(t.wash(0.06)).on_press(on_press);
    }
    el
}

/// v1 starter-card `onKeyDown`: Enter or Space
/// picks, every other key falls through.
fn starter_key_picks(key: &Key) -> bool {
    match key {
        Key::Enter => true,
        Key::Text(text) => text == " ",
        _ => false,
    }
}

fn starter_card(s: &State, choice: &Choice, active: On, t: Tokens) -> El {
    let ui = &s.pals_ui;
    let active = active == On::Yes;
    let ring = if active { Mark::Working } else { Mark::None };
    let (key, name, subtitle, desc, face) = match choice {
        Choice::Pal(id) => {
            let detail = ui.details.iter().find(|pal| &pal.id == id);
            let name = detail.map_or_else(String::new, |pal| pal.profile.name.clone());
            let subtitle = if detail.is_some_and(|pal| pal.built_in) {
                "Built-in \u{b7} Everyday Pal"
            } else {
                "Your Pal"
            };
            let desc = detail.map_or_else(String::new, |pal| pal.profile.description.clone());
            let face = match ui.pals.iter().find(|pal| &pal.id == id) {
                Some(card) => avatar(card, 56.0, Some(ring), t),
                None => detail.map_or_else(
                    || el().size(56.0, 56.0),
                    |pal| {
                        avatar_for(
                            &pal.profile.name,
                            &pal.id,
                            &pal.profile.avatar,
                            pal.profile.hue,
                            pal.built_in.into(),
                            56.0,
                            Some(ring),
                            t,
                        )
                    },
                ),
            };
            (format!("onboarding-pal-{id}"), name, subtitle, desc, face)
        }
        Choice::Preset(id) => {
            let preset = ui.presets.iter().find(|preset| &preset.id == id);
            let name = preset.map_or_else(String::new, |preset| preset.name.clone());
            let desc = preset.map_or_else(String::new, |preset| preset.description.clone());
            // v1 `PalAvatarView` with `presetId`: the
            // bundled portrait paints even for
            // emoji-backed presets, ringed.
            let face = preset.map_or_else(
                || el().size(56.0, 56.0),
                |preset| {
                    let (pad, stroke) = ring_geometry(56.0, ring);
                    let outer = 56.0 + (pad + stroke) * 2.0;
                    el().size(outer, outer)
                        .radius(28.0 + pad + stroke)
                        .border(stroke, ring_color(t, ring))
                        .center()
                        .child(disc(
                            &preset.name,
                            Some(&preset.avatar),
                            Some(&preset.id),
                            preset.hue,
                            56.0,
                            t,
                        ))
                },
            );
            (
                format!("onboarding-preset-{id}"),
                name,
                "Starter preset",
                desc,
                face,
            )
        }
    };
    let picked = choice.clone();
    let key_picked = choice.clone();
    let mut card = col()
        .key(key)
        .role("button")
        .label(name.clone())
        .a11y_selected(active)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .max_w(250.0)
        .items_center()
        .gap(10.0)
        .padding(20.0)
        .radius(16.0)
        .border(
            1.0,
            if active {
                t.accent()
            } else {
                t.wash(if t.dark { 0.1 } else { 0.09 })
            },
        )
        .fill(if active {
            t.accent().alpha(if t.dark { 0.12 } else { 0.07 })
        } else {
            t.wash(if t.dark { 0.025 } else { 0.02 })
        })
        .hover(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .on_press(move |s: &mut State| s.pals_ui.pick_onboarding(picked.clone()))
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                if starter_key_picks(&ev.key) {
                    s.pals_ui.pick_onboarding(key_picked.clone());
                    return true;
                }
                false
            },
        )
        .child(face)
        .child(
            col()
                .items_center()
                .gap(2.0)
                .child(label(&name, 15.0, 600.0, t.text))
                .child(label(
                    subtitle,
                    11.5,
                    500.0,
                    if active { t.accent() } else { t.dim(0.5) },
                )),
        );
    if !desc.is_empty() {
        card = card.child(label(&desc, 12.0, 400.0, t.dim(0.62)).wrap().max_w(210.0));
    }
    card
}

/// v1 kit `Button` busy paint for Finish
/// (`busy={busy}`): the label stays, a 12px spinner
/// leads it, and the button never reacts. At rest
/// it is the plain primary button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FinishPaint {
    spinner: bool,
    enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FinishState {
    Busy,
    Ready,
}

fn finish_paint(state: FinishState) -> FinishPaint {
    FinishPaint {
        spinner: state == FinishState::Busy,
        enabled: state == FinishState::Ready,
    }
}

fn finish_button(s: &State, display_name: &str, state: FinishState, t: Tokens) -> El {
    let words = format!("Finish & meet {display_name}");
    let paint = finish_paint(state);
    if paint.enabled {
        return button(
            "onboarding-finish",
            &words,
            On::Yes,
            On::Yes,
            t,
            |s: &mut State| s.pals_ui.submit_onboarding(On::No),
        );
    }
    // Busy: disabled primary fill/label (the shared
    // button's off paint), spinner in the kit
    // accent, label kept.
    let mut el = row()
        .key("onboarding-finish")
        .role("button")
        .label(words.clone())
        .disabled(true)
        .h(30.0)
        .items_center()
        .gap(6.0)
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(0.035));
    if paint.spinner {
        el = el.child(
            crate::spinner(s, t, 12.0)
                .key("onboarding-finish-busy")
                .role("status")
                .label("Loading".to_owned())
                .color(t.accent()),
        );
    }
    el.child(label(&words, 13.0, 500.0, t.dim(0.45)))
}

fn toggle_line(
    key: &str,
    title: &str,
    desc: &str,
    checked: On,
    t: Tokens,
    on_press: fn(&mut State),
) -> El {
    row()
        .items_center()
        .justify_between()
        .gap(12.0)
        .child(
            col()
                .gap(1.0)
                .grow(1.0)
                .min_w(0.0)
                .child(label(title, 13.0, 500.0, t.text))
                .child(label(desc, 11.5, 400.0, t.dim(0.62)).wrap()),
        )
        .child(switch(key, checked, t, on_press))
}

/// The four capability switches (v1 `ToggleLine`
/// rows with hairlines between).
fn toggles(form: &Form, t: Tokens) -> El {
    type ToggleRow = (
        &'static str,
        &'static str,
        &'static str,
        bool,
        fn(&mut State),
    );
    let rows: [ToggleRow; 4] = [
        (
            "onboarding-toggle-memory",
            "Memory",
            "Remembers what lasts across chats.",
            form.memory,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.memory = !form.memory;
                }
            },
        ),
        (
            "onboarding-toggle-tasks",
            "Tasks",
            "Sees your tasks and can update them.",
            form.tasks,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.tasks = !form.tasks;
                }
            },
        ),
        (
            "onboarding-toggle-automations",
            "Automations",
            "Can set up schedules on its own.",
            form.automations,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.automations = !form.automations;
                }
            },
        ),
        (
            "onboarding-toggle-own-skills",
            "Own skills",
            "Saves learned methods as skills.",
            form.own_skills,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.own_skills = !form.own_skills;
                }
            },
        ),
    ];
    let mut col = col().gap(12.0);
    for (at, (key, title, desc, checked, on_press)) in rows.into_iter().enumerate() {
        if at > 0 {
            col = col.child(el().h(1.0).fill(t.wash(0.06)));
        }
        col = col.child(toggle_line(key, title, desc, checked.into(), t, on_press));
    }
    col
}

fn card(t: Tokens) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(12.0)
        .padding(18.0)
        .radius(14.0)
        .fill(t.settings_card)
        .border(1.0, t.wash(0.08))
}

pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    let ui = &s.pals_ui;
    let form = ui.onboarding.as_deref()?;
    let offered = choices(&ui.details, &ui.presets);
    let selected = form.resolved(&ui.details, &ui.presets);
    let display_name = form.display_name(&ui.details, &ui.presets);
    let busy = form.busy;

    let mut body = col().gap(22.0).padding(28.0).child(
        row()
            .justify_center()
            .gap(10.0)
            .child(step_pill(
                1,
                "Meet your Pal",
                (form.step == 1).into(),
                (form.step > 1).into(),
                t,
            ))
            .child(step_pill(
                2,
                "Model & setup",
                (form.step == 2).into(),
                On::No,
                t,
            )),
    );
    if form.step == 1 {
        let mut cards = row().justify_center().gap(12.0).w_full();
        for choice in &offered {
            cards = cards.child(starter_card(
                s,
                choice,
                (selected.as_ref() == Some(choice)).into(),
                t,
            ));
        }
        body = body.child(
            col()
                .items_center()
                .gap(18.0)
                .child(
                    col()
                        .items_center()
                        .gap(6.0)
                        .child(label("Welcome to Koko Pals", 23.0, 600.0, t.text))
                        .child(
                            label(
                                "Pals are named companions with their own personality, memory, \
                                 and routines. Pick one to start with \u{2014} you can add or \
                                 customize more anytime.",
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .wrap()
                            .max_w(520.0),
                        ),
                )
                .child(cards)
                .child(
                    row()
                        .items_center()
                        .gap(12.0)
                        .w_full()
                        .px(14.0)
                        .py(10.0)
                        .radius(12.0)
                        .fill(t.settings_card)
                        .border(1.0, t.wash(0.08))
                        .child(label("Pal name", 12.5, 500.0, t.dim(0.62)))
                        .child(el().w(200.0).child(text_field(
                            "onboarding-name-input",
                            "Pal name",
                            &form.name,
                            "",
                            On::No,
                            t,
                            |s: &mut State| {
                                // Paints only while open; a
                                // closed dialog edits a scratch
                                // the next open replaces
                                // (drawer precedent).
                                &mut s
                                    .pals_ui
                                    .onboarding
                                    .get_or_insert_with(|| Box::new(Form::open(&[], &[])))
                                    .name
                            },
                        )))
                        .child(el().grow(1.0))
                        .child(nav_button(
                            "onboarding-custom-pal",
                            "Create custom Pal",
                            Some(&PLUS),
                            On::No,
                            (!busy).into(),
                            t,
                            |s: &mut State| s.pals_ui.onboarding_custom(),
                        )),
                ),
        );
    } else {
        body = body.child(
            col()
                .gap(16.0)
                .child(
                    col()
                        .items_center()
                        .gap(4.0)
                        .child(label(
                            &format!("Set up how {display_name} works with you"),
                            21.0,
                            600.0,
                            t.text,
                        ))
                        .child(label(
                            "Pick a model, share a little about yourself, and tune \
                             capabilities in one calm pass.",
                            12.5,
                            400.0,
                            t.dim(0.62),
                        )),
                )
                .child(
                    row()
                        .gap(16.0)
                        .items_start()
                        .child(
                            card(t)
                                .child(
                                    col()
                                        .gap(2.0)
                                        .child(label("Model", 14.0, 600.0, t.text))
                                        .child(
                                            label(
                                                "Choose the exact agent and model this Pal \
                                                 runs on.",
                                                12.0,
                                                400.0,
                                                t.dim(0.62),
                                            )
                                            .wrap(),
                                        ),
                                )
                                .child(model_field(
                                    s,
                                    &form.model,
                                    form.model_open.into(),
                                    On::No,
                                    ModelTarget::Onboarding,
                                    t,
                                ))
                                .child(el().h(1.0).fill(t.wash(0.07)))
                                .child(
                                    col()
                                        .gap(2.0)
                                        .child(label("About you", 14.0, 600.0, t.text))
                                        .child(
                                            label(
                                                "Optional context so you never repeat yourself.",
                                                12.0,
                                                400.0,
                                                t.dim(0.62),
                                            )
                                            .wrap(),
                                        ),
                                )
                                .child(text_area(
                                    "onboarding-about-input",
                                    "About you",
                                    &form.about,
                                    "Your name, what you work on, how you like answers.",
                                    (3, 6),
                                    On::No,
                                    t,
                                    |s: &mut State| {
                                        &mut s
                                            .pals_ui
                                            .onboarding
                                            .get_or_insert_with(|| Box::new(Form::open(&[], &[])))
                                            .about
                                    },
                                )),
                        )
                        .child(
                            card(t)
                                .child(label("Memory & capabilities", 14.0, 600.0, t.text))
                                .child(toggles(form, t))
                                .child(el().grow(1.0))
                                .child(el().h(1.0).fill(t.wash(0.07)))
                                .child(
                                    row()
                                        .items_center()
                                        .justify_between()
                                        .gap(8.0)
                                        .child(label(
                                            "Want Telegram, Discord or Slack?",
                                            12.0,
                                            400.0,
                                            t.dim(0.62),
                                        ))
                                        .child(button(
                                            "onboarding-connect-apps",
                                            "Set up chat apps",
                                            On::No,
                                            (!busy).into(),
                                            t,
                                            |s: &mut State| s.pals_ui.submit_onboarding(On::Yes),
                                        )),
                                ),
                        ),
                ),
        );
    }
    if !form.error.is_empty() {
        body = body.child(label(&form.error, 12.0, 400.0, t.red).wrap());
    }
    let mut footer = row().items_center().justify_between().gap(8.0);
    footer = footer.child(if form.step == 1 {
        nav_button(
            "onboarding-skip",
            "Skip for now",
            None,
            On::No,
            (!busy).into(),
            t,
            |s: &mut State| s.pals_ui.dismiss_onboarding(),
        )
    } else {
        nav_button(
            "onboarding-back",
            "Back",
            Some(&ARROW_LEFT),
            On::Yes,
            (!busy).into(),
            t,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.step = 1;
                }
            },
        )
    });
    let mut right = row().gap(8.0);
    if form.step == 2 {
        right = right.child(nav_button(
            "onboarding-skip",
            "Skip for now",
            None,
            On::No,
            (!busy).into(),
            t,
            |s: &mut State| s.pals_ui.dismiss_onboarding(),
        ));
    }
    right = right.child(if form.step == 1 {
        button(
            "onboarding-continue",
            "Continue",
            On::Yes,
            On::Yes,
            t,
            |s: &mut State| {
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.step = 2;
                }
            },
        )
    } else {
        finish_button(
            s,
            &display_name,
            if busy {
                FinishState::Busy
            } else {
                FinishState::Ready
            },
            t,
        )
    });
    body = body.child(footer.child(right));

    let dialog = col()
        .key("pal-onboarding")
        .w(800.0)
        .max_h(760.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(body.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    Some(
        col()
            .key("pal-onboarding-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(dialog)
            .absolute(0.0, 0.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_card_picks_on_enter_and_space() {
        // v1 Onboarding starter card: role button,
        // tabIndex 0, aria-selected, Enter/Space picks.
        assert!(starter_key_picks(&Key::Enter));
        assert!(starter_key_picks(&Key::Text(" ".into())));
        assert!(!starter_key_picks(&Key::Escape));
        assert!(!starter_key_picks(&Key::Tab));
        assert!(!starter_key_picks(&Key::Text("r".into())));
    }

    #[test]
    fn finish_busy_leads_with_spinner_and_never_reacts() {
        // v1 kit Button busy={busy}: label kept, 12px
        // spinner leads, off; at rest plain primary.
        assert_eq!(
            finish_paint(FinishState::Busy),
            FinishPaint {
                spinner: true,
                enabled: false,
            }
        );
        assert_eq!(
            finish_paint(FinishState::Ready),
            FinishPaint {
                spinner: false,
                enabled: true,
            }
        );
    }
}

//! New Pal dialog (v1 `6b5042c` v0.5.0,
//! `pals/CreatePal.tsx` + `pals/AvatarPicker.tsx` +
//! `pals/learning/DescribePal.tsx` + client
//! `pals.ts`/`palLearning.ts`): 680 dialog, preset card
//! grid (3 cols, daemon presets + inline "Describe
//! yours"), required explicit model (never the app
//! default), avatar emoji/upload, name /
//! self-introduction / personality with v1 validation
//! (problems show once touched or after a Create
//! press), counters, and `pals.create` with
//! capabilities all on + the picked model. An uploaded
//! image is set after creation (`pals.avatar.set`,
//! failure named, Pal still opens); then the Pal opens
//! (`pals.open`, v1 `openPalOn` on this computer).
//!
//! Preset portraits paint from the bundled v1 assets
//! (`crate::pals_portraits`): preset cards and the
//! picker preview show the portrait until the avatar
//! is touched, and creating from a non-Riri preset
//! uploads its portrait bytes after create (v1
//! `readPresetPortrait`); Riri's preset avatar travels
//! in create. A picked PNG is centre-square cropped
//! (`pals_square_png`, v1 `readAvatarImage`), and the
//! picked bytes preview in the picker disc (v1
//! `PickedImage.preview`); the disc itself presses
//! and takes file drops (v1 `AvatarPicker`, shared
//! with Pal settings Profile). Creating targets the
//! selected computer (title names it, v1
//! `useSelectedComputer`). Owed, named: the full
//! model picker popover (this is an inline
//! provider/model/effort/account list over the same
//! catalog).

use rune::{Color, El, Icon, ScrollSpec, TextEdit, auto_grow, col, el, icon, row, text_input};

use crate::pals_rpc::{
    CreatePal, PAL_AVATAR_MAX_BYTES, PAL_DESCRIPTION_MAX_CHARS, PAL_DRAFT_DESCRIPTION_MAX_CHARS,
    PAL_NAME_MAX_CHARS, PAL_SOUL_MAX_CHARS, PalAvatar, PalCapabilities, PalDraft, PalModel,
    PalPreset, ProviderInstance,
};
use crate::settings::On;
use crate::{State, Tokens, font, glyph, label};

static CLOSE: Icon = glyph(
    "pal-create-close",
    r#"<path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
);
static CHECK: Icon = glyph(
    "pal-create-check",
    r#"<path d="M5 12.5l4.5 4.5L19 7.5" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);
static PENCIL: Icon = glyph(
    "pal-create-pencil",
    r#"<path d="M4 20l1-4L16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4 1z" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" fill="none"/>"#,
);
static CHEVRON: Icon = glyph(
    "pal-create-chevron",
    r#"<path d="M6 9l6 6 6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
);

/// v1 `AvatarPicker` PAL_EMOJI row, verbatim.
const PAL_EMOJI: [&str; 24] = [
    "\u{1f642}",
    "\u{1f63a}",
    "\u{1f98a}",
    "\u{1f43b}",
    "\u{1f43c}",
    "\u{1f989}",
    "\u{1f419}",
    "\u{1f422}",
    "\u{1f331}",
    "\u{1f33b}",
    "\u{1f319}",
    "\u{2b50}",
    "\u{1f525}",
    "\u{1f30a}",
    "\u{1f340}",
    "\u{1f3a7}",
    "\u{1f4da}",
    "\u{1f9ed}",
    "\u{1f6e0}\u{fe0f}",
    "\u{1f3a8}",
    "\u{1f9ea}",
    "\u{1f680}",
    "\u{1f4a1}",
    "\u{1f916}",
];

/// Fields the user changed; a preset/draft fill keeps
/// their values (v1 `touched` set).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Touched {
    /// Name edited.
    pub name: bool,
    /// Self-introduction edited.
    pub description: bool,
    /// Avatar picked (emoji or image).
    pub avatar: bool,
    /// Hue came with a touched avatar/preset fill.
    pub hue: bool,
    /// Personality edited.
    pub soul: bool,
}

/// An uploaded picture ready for `pals.avatar.set`,
/// with the decoded preview the picker paints (v1
/// `PickedImage.preview`).
#[derive(Debug, Clone)]
pub struct PickedImage {
    /// `image/png`, `image/jpeg` or `image/webp`.
    pub mime: String,
    /// Standard base64 bytes.
    pub data_base64: String,
    /// Decoded preview pixels; `None` when the bytes
    /// do not decode (the hue initial paints).
    pub preview: Option<rune::Pixels>,
    /// Picked file name for the spoken ready line
    /// (v1 `path.split(/[\\/]/).pop() || 'image'`);
    /// empty for a bundled preset portrait.
    pub name: String,
}

/// The create form (v1 `CreatePalForm` state).
#[derive(Debug, Default)]
pub struct CreateForm {
    /// Name field.
    pub name: TextEdit,
    /// Self-introduction field.
    pub description: TextEdit,
    /// Personality (soul) field.
    pub soul: TextEdit,
    /// "Describe your Pal" prompt field.
    pub describe: TextEdit,
    /// "Another emoji" field.
    pub custom_emoji: TextEdit,
    /// Chosen avatar; `None` = hue initial disc.
    pub avatar: Option<PalAvatar>,
    /// Hue from a preset fill.
    pub hue: Option<u32>,
    /// Picked image awaiting `pals.avatar.set`.
    pub image: Option<PickedImage>,
    /// Avatar picker refusal line.
    pub image_error: String,
    /// Preset card selected, if any.
    pub selected_preset: Option<String>,
    /// Describe panel open.
    pub show_describe: bool,
    /// `pals.drafts.create` in flight.
    pub describe_busy: bool,
    /// Describe failure line.
    pub describe_error: String,
    /// Draft preview awaiting "Use this draft".
    pub draft_preview: Option<PalDraft>,
    /// Draft the form took; Create applies it.
    pub generated: Option<PalDraft>,
    /// Explicit model pick; empty until chosen.
    pub model: PalModel,
    /// Inline model list open.
    pub model_open: bool,
    /// Create pressed once (problems all show).
    pub attempted: bool,
    /// `pals.create` (or avatar set) in flight.
    pub busy: bool,
    /// Name pinned at the Create press for the spoken
    /// line (v1 `creatingName`); `Some` while busy.
    pub creating_name: Option<String>,
    /// Create failure line (fields kept, v1).
    pub error: String,
    /// Touched fields.
    pub touched: Touched,
    /// Created Pal awaiting its avatar set, then open.
    pub pending_open: Option<String>,
}

/// Characters as the daemon counts them (Unicode
/// scalar values, v1 `palCharCount`).
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

/// "1,204" (v1 `Intl.NumberFormat("en-US")`).
fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// "1,204 / 12,000" (v1 `charCounter`).
fn counter(text: &str, max: usize) -> String {
    format!("{} / {}", grouped(char_count(text)), grouped(max))
}

/// "Personality is 12,040 of 12,000 characters", or
/// `None` when it fits (v1 `overLimit`).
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

/// What keeps the draft from being created, by field
/// (v1 `palDraftProblems`): name, description, soul.
pub fn problems(form: &CreateForm) -> [Option<String>; 3] {
    let name = if form.name.text.trim().is_empty() {
        Some("Add a name".to_owned())
    } else {
        over_limit("Name", PAL_NAME_MAX_CHARS, &form.name.text)
    };
    [
        name,
        over_limit(
            "Introduction",
            PAL_DESCRIPTION_MAX_CHARS,
            &form.description.text,
        ),
        over_limit("Personality", PAL_SOUL_MAX_CHARS, &form.soul.text),
    ]
}

/// A problem shows once the field was used, or after
/// a press of Create (v1 `shown`).
fn shown(form: &CreateForm, at: usize, touched: On) -> Option<String> {
    if form.attempted || touched == On::Yes {
        problems(form).into_iter().nth(at).flatten()
    } else {
        None
    }
}

/// v1 `hasExplicitPalModel`: provider kind + model.
pub fn has_explicit_model(model: &PalModel) -> bool {
    model
        .provider
        .as_ref()
        .is_some_and(|provider| !provider.kind.is_empty())
        && model.model.as_ref().is_some_and(|model| !model.is_empty())
}

/// Fill a preset into untouched fields (v1
/// `applyPalPreset`); a picked image clears when the
/// avatar was untouched.
pub fn apply_preset(form: &mut CreateForm, preset: &PalPreset) {
    form.selected_preset = Some(preset.id.clone());
    form.show_describe = false;
    if !form.touched.name {
        form.name = TextEdit::new(&preset.name);
    }
    if !form.touched.description {
        form.description = TextEdit::new(&preset.description);
    }
    if !form.touched.avatar {
        form.avatar = Some(preset.avatar.clone());
        form.image = None;
        form.image_error.clear();
    }
    if !form.touched.hue {
        form.hue = preset.hue;
    }
    if !form.touched.soul {
        form.soul = TextEdit::new(&preset.soul);
    }
}

/// Fill a generated draft into untouched fields (v1
/// `applyGeneratedDraft`); hue is not the draft's.
pub fn apply_generated(form: &mut CreateForm, draft: PalDraft) {
    if !form.touched.name {
        form.name = TextEdit::new(&draft.name);
    }
    if !form.touched.description {
        form.description = TextEdit::new(&draft.description);
    }
    if !form.touched.avatar {
        form.avatar = Some(draft.avatar.clone());
        form.image = None;
        form.image_error.clear();
    }
    if !form.touched.soul {
        form.soul = TextEdit::new(&draft.soul);
    }
    form.generated = Some(draft);
}

/// The `pals.create` params for the form (v1
/// `palCreateParamsWithDraft` + capabilities all on
/// with the explicit model). A soul still equal to
/// the draft's is omitted so the daemon composes it
/// again with the final name/introduction.
pub fn create_params(form: &CreateForm) -> CreatePal {
    let mut soul = form.soul.text.clone();
    if let Some(draft) = &form.generated
        && soul.trim() == draft.soul.trim()
    {
        soul.clear();
    }
    CreatePal {
        name: form.name.text.clone(),
        description: form.description.text.clone(),
        avatar: form.avatar.clone(),
        hue: form.hue,
        soul,
        user_context: String::new(),
        capabilities: Some(PalCapabilities {
            memory: true,
            tasks: true,
            automations: true,
            own_skills: true,
            browser: true,
            model: form.model.clone(),
        }),
        draft_id: form.generated.as_ref().map(|draft| draft.draft_id.clone()),
    }
}

/// The picture to set after `pals.create` (v1
/// `create`): a picked image wins; else, while the
/// avatar is untouched, a selected non-Riri preset's
/// bundled portrait uploads as the saved avatar.
/// Riri needs none (preset avatar + daemon portrait),
/// and a touched avatar (emoji/image pick) or no
/// preset uploads nothing.
pub fn take_create_upload(form: &mut CreateForm) -> Option<PickedImage> {
    if let Some(image) = form.image.take() {
        return Some(image);
    }
    if form.touched.avatar {
        return None;
    }
    let preset = form.selected_preset.as_deref()?;
    if preset == "riri" {
        return None;
    }
    crate::pals_portraits::read_preset_portrait(Some(preset)).map(|(mime, data_base64)| {
        PickedImage {
            mime,
            data_base64,
            preview: None,
            name: String::new(),
        }
    })
}

/// First emoji of a typed value: v1 `firstGrapheme`
/// with its Extended_Pictographic test, approximated
/// to the pictographic ranges plus VS16/ZWJ chain.
pub fn first_emoji(text: &str) -> Option<String> {
    let mut chars = text.trim().chars();
    let first = chars.next()?;
    let pictographic = matches!(first,
        '\u{1f000}'..='\u{1faff}'
        | '\u{2600}'..='\u{27bf}'
        | '\u{2b00}'..='\u{2bff}'
        | '\u{203c}' | '\u{2049}' | '\u{3030}' | '\u{303d}' | '\u{3297}' | '\u{3299}');
    if !pictographic {
        return None;
    }
    let mut out = String::from(first);
    let mut rest = chars.peekable();
    while let Some(&next) = rest.peek() {
        if next == '\u{fe0f}' || next == '\u{200d}' {
            out.push(next);
            rest.next();
            if next == '\u{200d}'
                && let Some(joined) = rest.next()
            {
                out.push(joined);
            }
        } else {
            break;
        }
    }
    Some(out)
}

/// Read a picked avatar file (v1 `readAvatarImage`):
/// PNG/JPEG/WebP by extension, a PNG cropped to its
/// centred square first (`pals_square_png`), then
/// under 5 MB, else the v1 refusal.
pub fn read_avatar_image(path: &std::path::Path) -> Result<PickedImage, String> {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "webp" => "image/webp",
        _ => return Err("Choose a PNG, JPEG or WebP image".to_owned()),
    };
    let mut bytes = std::fs::read(path).map_err(|_| "Couldn't read the image.".to_owned())?;
    if mime == "image/png"
        && let Some(square) = crate::pals_square_png::square_png(&bytes, 512)
    {
        bytes = square;
    }
    if bytes.len() > PAL_AVATAR_MAX_BYTES {
        return Err("Choose an image under 5 MB".to_owned());
    }
    Ok(PickedImage {
        mime: mime.to_owned(),
        preview: crate::pals_portraits::decode_pixels(&bytes),
        data_base64: crate::terminal::base64_encode(&bytes),
        name: path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("image")
            .to_owned(),
    })
}

// ---- view ----

fn field_head(
    name: &str,
    problem: Option<&str>,
    counter_text: Option<String>,
    over: On,
    t: Tokens,
) -> El {
    let mut head = row()
        .items_center()
        .gap(8.0)
        .min_h(18.0)
        .child(label(name, 13.0, 500.0, t.text))
        .child(el().grow(1.0));
    if let Some(problem) = problem {
        head = head.child(label(problem, 12.0, 400.0, t.red).truncate().shrink());
    } else if let Some(counter_text) = counter_text {
        head = head.child(label(
            &counter_text,
            12.0,
            400.0,
            if over == On::Yes { t.red } else { t.dim(0.6) },
        ));
    }
    head
}

pub(crate) fn text_field(
    key: &str,
    name: &str,
    edit: &TextEdit,
    placeholder: &str,
    invalid: On,
    t: Tokens,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    text_input(edit, font(13.5, 400.0))
        .single_line()
        .key(key.to_owned())
        .label(name.to_owned())
        .color(t.text)
        .placeholder(placeholder.to_owned(), t.dim(0.36))
        .on_edit(on_edit)
        .padding(9.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
        .border(
            1.0,
            if invalid == On::Yes {
                t.red
            } else {
                t.wash(0.10)
            },
        )
}

#[expect(
    clippy::too_many_arguments,
    reason = "the inputs are independent v1 props with no shared invariant; a bundle struct would add a type v1 does not have and churn every call site"
)]
pub(crate) fn text_area(
    key: &str,
    name: &str,
    edit: &TextEdit,
    placeholder: &str,
    rows: (usize, usize),
    invalid: On,
    t: Tokens,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    auto_grow(
        text_input(edit, font(13.5, 400.0).lh(19.0))
            .key(key.to_owned())
            .label(name.to_owned())
            .color(t.text)
            .placeholder(placeholder.to_owned(), t.dim(0.36))
            .on_edit(on_edit),
        rows.0,
        rows.1,
    )
    .padding(9.0)
    .radius(9.0)
    .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
    .border(
        1.0,
        if invalid == On::Yes {
            t.red
        } else {
            t.wash(0.10)
        },
    )
}

pub(crate) fn button(
    key: &str,
    text: &str,
    primary: On,
    enabled: On,
    t: Tokens,
    on_press: fn(&mut State),
) -> El {
    let primary = primary == On::Yes;
    let enabled = enabled == On::Yes;
    let mut el = row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(30.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(if primary && enabled {
            t.text
        } else if enabled {
            t.wash(if t.dark { 0.075 } else { 0.05 })
        } else {
            t.wash(0.035)
        })
        .child(label(
            text,
            13.0,
            500.0,
            if primary && enabled {
                t.content
            } else if enabled {
                t.text
            } else {
                t.dim(0.45)
            },
        ));
    if enabled {
        el = el.hover(t.wash(0.09)).on_press(on_press);
    }
    el
}

/// Avatar disc for the form/preview (v1
/// `PalAvatarView` with `presetId`): bundled preset
/// portrait first (emoji-backed presets included),
/// else emoji on a quiet disc, else the hue initial.
pub(crate) fn disc(
    name: &str,
    avatar: Option<&PalAvatar>,
    preset_id: Option<&str>,
    hue: Option<u32>,
    size: f32,
    t: Tokens,
) -> El {
    if let Some(id) = crate::pals_portraits::portrait_id(avatar, preset_id)
        && let Some(el) = crate::pals_portraits::portrait_el(id, size, size / 2.0, t)
    {
        return el;
    }
    match avatar {
        Some(PalAvatar::Emoji { emoji }) => el()
            .size(size, size)
            .radius(size / 2.0)
            .fill(t.wash(0.065))
            .border(1.0, t.wash(0.06))
            .center()
            .child(label(emoji, (size * 0.58).round().max(9.0), 400.0, t.text)),
        _ => {
            let initial = name
                .trim()
                .chars()
                .next()
                .map_or_else(|| "P".to_owned(), |c| c.to_uppercase().to_string());
            let hue = crate::pals_ui::pal_hue(name, hue.and_then(|hue| i32::try_from(hue).ok()));
            el().size(size, size)
                .radius(size / 2.0)
                .fill(crate::pals_ui::oklch_disc(hue))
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

fn preset_card(preset: &PalPreset, active: On, t: Tokens) -> El {
    let active = active == On::Yes;
    let id = preset.id.clone();
    let mut card = col()
        .key(format!("create-pal-preset-{}", preset.id))
        .role("button")
        .label(preset.name.clone())
        .grow(1.0)
        .min_w(0.0)
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .border(
            1.0,
            if active {
                t.accent()
            } else {
                t.wash(if t.dark { 0.10 } else { 0.09 })
            },
        )
        .fill(if active {
            t.accent().alpha(if t.dark { 0.12 } else { 0.07 })
        } else {
            t.wash(if t.dark { 0.025 } else { 0.02 })
        })
        .hover(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .on_press(move |s: &mut State| {
            if let Some(preset) = s
                .pals_ui
                .presets
                .iter()
                .find(|preset| preset.id == id)
                .cloned()
            {
                apply_preset(&mut s.pals_ui.create, &preset);
            }
        })
        .child(
            row()
                .items_center()
                .gap(10.0)
                .min_w(0.0)
                .child(disc(
                    &preset.name,
                    Some(&preset.avatar),
                    Some(&preset.id),
                    preset.hue,
                    34.0,
                    t,
                ))
                .child(
                    label(&preset.name, 13.0, 600.0, t.text)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(if active {
                    icon(&CHECK, 13.0).color(t.accent())
                } else {
                    el().size(0.0, 0.0)
                }),
        );
    if !preset.description.is_empty() {
        card = card.child(
            label(&preset.description, 11.5, 400.0, t.dim(0.62))
                .font(font(11.5, 400.0).lh(15.5))
                .wrap(),
        );
    }
    card
}

fn describe_card(active: On, t: Tokens) -> El {
    let active = active == On::Yes;
    col()
        .key("create-pal-preset-describe")
        .role("button")
        .label("Describe with AI")
        .grow(1.0)
        .min_w(0.0)
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .border(
            1.0,
            if active {
                t.accent()
            } else {
                t.wash(if t.dark { 0.10 } else { 0.09 })
            },
        )
        .fill(if active {
            t.accent().alpha(if t.dark { 0.12 } else { 0.07 })
        } else {
            t.wash(if t.dark { 0.025 } else { 0.02 })
        })
        .hover(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .on_press(|s: &mut State| {
            let form = &mut s.pals_ui.create;
            form.show_describe = !form.show_describe;
            if form.show_describe {
                form.selected_preset = None;
            }
        })
        .child(
            row()
                .items_center()
                .gap(10.0)
                .min_w(0.0)
                .child(
                    el().size(34.0, 34.0)
                        .radius(17.0)
                        .fill(t.accent().alpha(if t.dark { 0.16 } else { 0.10 }))
                        .center()
                        .child(icon(&PENCIL, 15.0).color(t.accent())),
                )
                .child(
                    label("Describe yours", 13.0, 600.0, t.text)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(if active {
                    icon(&CHECK, 13.0).color(t.accent())
                } else {
                    el().size(0.0, 0.0)
                }),
        )
        .child(
            label(
                "Draft a custom name, personality and starter skills from a prompt.",
                11.5,
                400.0,
                t.dim(0.62),
            )
            .font(font(11.5, 400.0).lh(15.5))
            .wrap(),
        )
}

fn describe_panel(form: &CreateForm, t: Tokens) -> El {
    let over = char_count(&form.describe.text) > PAL_DRAFT_DESCRIPTION_MAX_CHARS;
    let can_write = !form.describe.text.trim().is_empty() && !over && !form.describe_busy;
    let applied = form.draft_preview.as_ref().is_some_and(|draft| {
        form.generated
            .as_ref()
            .is_some_and(|generated| generated.draft_id == draft.draft_id)
    });
    let mut panel = col()
        .key("describe-pal")
        .gap(10.0)
        .child(crate::spoken::announcer(
            "describe-pal-announcer",
            crate::spoken::describe_pal_spoken(crate::spoken::DescribePal {
                busy: form.describe_busy,
                draft_name: form.draft_preview.as_ref().map(|draft| draft.name.as_str()),
                error: &form.describe_error,
                applied,
            }),
        ))
        .padding(14.0)
        .radius(12.0)
        .fill(t.settings_card)
        .border(1.0, t.wash(0.08))
        .child(field_head(
            "Describe your Pal",
            None,
            (!form.describe.text.is_empty())
                .then(|| counter(&form.describe.text, PAL_DRAFT_DESCRIPTION_MAX_CHARS)),
            over.into(),
            t,
        ))
        .child(text_area(
            "describe-pal-input",
            "Describe your Pal",
            &form.describe,
            "A patient Japanese tutor who loves old films and corrects me gently",
            (2, 6),
            over.into(),
            t,
            |s: &mut State| &mut s.pals_ui.create.describe,
        ))
        .child(label(
            "Koko drafts a name, a personality and starter skills. Nothing is saved until you create the Pal.",
            12.0,
            400.0,
            t.dim(0.62),
        ).wrap())
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(button(
                    "describe-pal-write",
                    if form.draft_preview.is_some() {
                        "Write again"
                    } else {
                        "Write a draft"
                    },
                    On::No,
                    can_write.into(),
                    t,
                    |s: &mut State| {
                        let form = &mut s.pals_ui.create;
                        let description = form.describe.text.trim().to_owned();
                        if description.is_empty() || form.describe_busy {
                            return;
                        }
                        form.describe_busy = true;
                        form.describe_error.clear();
                        let name = if form.touched.name {
                            let name = form.name.text.trim().to_owned();
                            (!name.is_empty()).then_some(name)
                        } else {
                            None
                        };
                        s.pals_ui.queue(crate::pals_rpc::PalAction::DraftsCreate {
                            description,
                            name,
                        });
                    },
                ))
                .child(if form.describe_error.is_empty() {
                    el().size(0.0, 0.0)
                } else {
                    label(&form.describe_error, 12.0, 400.0, t.red)
                        .truncate()
                        .shrink()
                }),
        );
    if let Some(draft) = &form.draft_preview {
        let applied = form
            .generated
            .as_ref()
            .is_some_and(|generated| generated.draft_id == draft.draft_id);
        let mut preview = col()
            .key("describe-pal-preview")
            .gap(8.0)
            .px(12.0)
            .py(10.0)
            .radius(10.0)
            .fill(t.wash(0.04))
            .child(
                row()
                    .items_center()
                    .gap(10.0)
                    .child(disc(&draft.name, Some(&draft.avatar), None, None, 28.0, t))
                    .child(
                        col()
                            .gap(2.0)
                            .grow(1.0)
                            .min_w(0.0)
                            .child(label(&draft.name, 14.0, 600.0, t.text).truncate())
                            .child(label(&draft.description, 13.0, 400.0, t.dim(0.8)).wrap()),
                    ),
            )
            .child(
                label(
                    &format!("How it talks: {}", draft.conversation_style),
                    12.0,
                    400.0,
                    t.dim(0.8),
                )
                .wrap(),
            );
        if !draft.skills.is_empty() {
            let mut skills =
                col()
                    .gap(3.0)
                    .child(label("Starts with these skills", 12.0, 500.0, t.text));
            for skill in &draft.skills {
                skills = skills.child(
                    label(
                        &format!("{}: {}", skill.name, skill.description),
                        12.0,
                        400.0,
                        t.dim(0.8),
                    )
                    .wrap(),
                );
            }
            preview = preview.child(skills);
        }
        preview = preview.child(if applied {
            label(
                "Draft applied. Change anything below.",
                12.0,
                400.0,
                t.dim(0.8),
            )
        } else {
            button(
                "describe-pal-apply",
                "Use this draft",
                On::Yes,
                On::Yes,
                t,
                |s| {
                    if let Some(draft) = s.pals_ui.create.draft_preview.clone() {
                        apply_generated(&mut s.pals_ui.create, draft);
                    }
                },
            )
        });
        panel = panel.child(preview);
    }
    panel
}

/// Which form the shared model picker edits: the
/// New Pal dialog (v1 `CreatePal`) or Pals onboarding
/// (v1 `PalModelControl` in `Onboarding.tsx`). Keys
/// carry each surface's v1 testId prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModelTarget {
    Create,
    Onboarding,
}

impl ModelTarget {
    fn prefix(self) -> &'static str {
        match self {
            Self::Create => "create-pal",
            Self::Onboarding => "onboarding",
        }
    }

    /// The model slot this picker writes.
    fn slot(self, s: &mut State) -> Option<&mut PalModel> {
        match self {
            Self::Create => Some(&mut s.pals_ui.create.model),
            Self::Onboarding => s
                .pals_ui
                .onboarding
                .as_deref_mut()
                .map(|form| &mut form.model),
        }
    }
}

pub(crate) fn model_field(
    s: &State,
    model: &PalModel,
    open: On,
    attempted: On,
    target: ModelTarget,
    t: Tokens,
) -> El {
    let chosen = has_explicit_model(model);
    let open = open == On::Yes;
    let problem = (attempted == On::Yes && !chosen)
        .then_some("Choose a model for this Pal before creating it.");
    let provider_row = model
        .provider
        .as_ref()
        .and_then(|provider| s.catalog.iter().find(|row| row.kind == provider.kind));
    let model_name = model.model.as_deref().map(|id| {
        provider_row
            .and_then(|row| row.models.iter().find(|model| model.id == id))
            .map_or_else(
                || crate::features::uncatalogued_name(id),
                |model| model.display_name.clone(),
            )
    });
    let sub = if chosen {
        let mut parts = vec![provider_row.map_or_else(
            || {
                model
                    .provider
                    .as_ref()
                    .map_or_else(String::new, |provider| provider.kind.clone())
            },
            |row| row.display_name.clone(),
        )];
        if let Some(provider) = &model.provider
            && provider.instance != "default"
        {
            parts.push(provider.instance.clone());
        }
        if let Some(effort) = &model.effort {
            parts.push(crate::effort_label(effort));
        }
        parts.join(" \u{b7} ")
    } else if s.catalog.is_empty() {
        "Loading available agents\u{2026}".to_owned()
    } else {
        "Pals always run on a model you explicitly pick".to_owned()
    };
    let mut field = col().gap(6.0);
    if target == ModelTarget::Create {
        field = field.child(field_head("Model", problem, None, On::No, t));
    }
    let mut field = field.child(
        row()
            .key(format!("{}-model-picker", target.prefix()))
            .role("button")
            .label("Choose a model")
            .items_center()
            .gap(12.0)
            .px(12.0)
            .py(10.0)
            .radius(12.0)
            .border(
                1.0,
                if open || problem.is_some() {
                    t.accent()
                } else if chosen {
                    t.wash(0.10)
                } else {
                    t.accent().alpha(if t.dark { 0.36 } else { 0.32 })
                },
            )
            .fill(if chosen {
                t.settings_card
            } else {
                t.accent().alpha(if t.dark { 0.08 } else { 0.045 })
            })
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| match target {
                ModelTarget::Create => {
                    s.pals_ui.create.model_open = !s.pals_ui.create.model_open;
                }
                ModelTarget::Onboarding => {
                    if let Some(form) = &mut s.pals_ui.onboarding {
                        form.model_open = !form.model_open;
                    }
                }
            })
            .child(
                col()
                    .gap(1.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .child(
                        label(
                            model_name.as_deref().unwrap_or("Choose a model"),
                            13.0,
                            600.0,
                            t.text,
                        )
                        .truncate(),
                    )
                    .child(label(&sub, 11.5, 400.0, t.dim(0.62)).truncate()),
            )
            .child(
                row()
                    .items_center()
                    .gap(5.0)
                    .h(26.0)
                    .pl(9.0)
                    .pr(8.0)
                    .radius(13.0)
                    .fill(if chosen {
                        t.wash(0.05)
                    } else {
                        t.accent().alpha(if t.dark { 0.2 } else { 0.12 })
                    })
                    .child(label(
                        if chosen { "Change" } else { "Select" },
                        11.5,
                        600.0,
                        if chosen { t.dim(0.62) } else { t.accent_fg() },
                    ))
                    .child(icon(&CHEVRON, 11.0).color(if chosen {
                        t.dim(0.62)
                    } else {
                        t.accent_fg()
                    })),
            ),
    );
    if open {
        field = field.child(model_list(s, model, target, t));
    }
    // Effort + account chips for the chosen model
    // (v1 picker rows, inline).
    if chosen && let Some(provider) = provider_row {
        let efforts = provider
            .models
            .iter()
            .find(|row| Some(&row.id) == model.model.as_ref())
            .map(|model| {
                if model.efforts.is_empty() {
                    provider.supported_efforts.clone()
                } else {
                    model.efforts.clone()
                }
            })
            .unwrap_or_default();
        if !efforts.is_empty() {
            let mut chips =
                row()
                    .gap(6.0)
                    .items_center()
                    .child(label("Effort", 12.0, 400.0, t.dim(0.62)));
            for effort in efforts {
                let active = model.effort.as_deref() == Some(effort.as_str());
                let picked = effort.clone();
                chips = chips.child(chip(
                    &format!("{}-effort-{effort}", target.prefix()),
                    &crate::effort_label(&effort),
                    active.into(),
                    t,
                    move |s: &mut State| {
                        if let Some(slot) = target.slot(s) {
                            slot.effort = Some(picked.clone());
                        }
                    },
                ));
            }
            field = field.child(chips);
        }
        if provider.instances.len() > 1 {
            let mut chips =
                row()
                    .gap(6.0)
                    .items_center()
                    .child(label("Account", 12.0, 400.0, t.dim(0.62)));
            for instance in &provider.instances {
                let active = model
                    .provider
                    .as_ref()
                    .is_some_and(|provider| &provider.instance == instance);
                let instance = instance.clone();
                let picked = instance.clone();
                chips = chips.child(chip(
                    &format!("{}-account-{instance}", target.prefix()),
                    &instance,
                    active.into(),
                    t,
                    move |s: &mut State| {
                        if let Some(provider) =
                            target.slot(s).and_then(|slot| slot.provider.as_mut())
                        {
                            provider.instance.clone_from(&picked);
                        }
                    },
                ));
            }
            field = field.child(chips);
        }
    }
    field
}

fn chip(
    key: &str,
    text: &str,
    active: On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let active = active == On::Yes;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .px(9.0)
        .radius(12.0)
        .border(1.0, if active { t.accent() } else { t.wash(0.10) })
        .fill(if active {
            t.accent().alpha(if t.dark { 0.14 } else { 0.08 })
        } else {
            t.wash(0.03)
        })
        .hover(t.wash(0.06))
        .on_press(on_press)
        .child(label(text, 12.0, 500.0, t.text))
}

fn model_list(s: &State, picked_model: &PalModel, target: ModelTarget, t: Tokens) -> El {
    // v1: available providers, ACP excluded.
    let available: Vec<_> = s
        .catalog
        .iter()
        .filter(|row| row.available && row.kind != "acp")
        .collect();
    let mut list = col()
        .key(format!("{}-model-list", target.prefix()))
        .gap(2.0)
        .padding(6.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08));
    if available.is_empty() {
        return list.child(label(
            if s.catalog.is_empty() {
                "Loading available agents\u{2026}"
            } else {
                "No agents available on this computer."
            },
            12.5,
            400.0,
            t.dim(0.62),
        ));
    }
    for provider in available {
        list = list.child(
            label(&provider.display_name, 11.0, 600.0, t.dim(0.55))
                .px(8.0)
                .pt(6.0)
                .pb(2.0),
        );
        if provider.models.is_empty() {
            list = list.child(label("No models reported.", 12.5, 400.0, t.dim(0.55)).px(8.0));
        }
        for model in &provider.models {
            let active = picked_model
                .provider
                .as_ref()
                .is_some_and(|picked| picked.kind == provider.kind)
                && picked_model.model.as_deref() == Some(model.id.as_str());
            let kind = provider.kind.clone();
            let instance = provider
                .instances
                .first()
                .cloned()
                .unwrap_or_else(|| "default".to_owned());
            let model_id = model.id.clone();
            let effort = model.default_effort.clone();
            let mut item = row()
                .key(format!(
                    "{}-model-{}-{}",
                    target.prefix(),
                    provider.kind,
                    model.id
                ))
                .role("button")
                .label(format!("{} {}", provider.display_name, model.display_name))
                .items_center()
                .gap(8.0)
                .px(8.0)
                .py(6.0)
                .radius(8.0)
                .fill(if active {
                    t.accent().alpha(if t.dark { 0.14 } else { 0.08 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if let Some(slot) = target.slot(s) {
                        *slot = PalModel {
                            provider: Some(ProviderInstance {
                                kind: kind.clone(),
                                instance: instance.clone(),
                            }),
                            model: Some(model_id.clone()),
                            effort: effort.clone(),
                        };
                    }
                    match target {
                        ModelTarget::Create => s.pals_ui.create.model_open = false,
                        ModelTarget::Onboarding => {
                            if let Some(form) = &mut s.pals_ui.onboarding {
                                form.model_open = false;
                                // v1 `onChange` clears the error.
                                form.error.clear();
                            }
                        }
                    }
                })
                .child(
                    col()
                        .gap(1.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(label(&model.display_name, 13.0, 500.0, t.text).truncate())
                        .child(if model.description.is_empty() {
                            el().size(0.0, 0.0)
                        } else {
                            label(&model.description, 11.5, 400.0, t.dim(0.62)).truncate()
                        }),
                );
            if active {
                item = item.child(icon(&CHECK, 13.0).color(t.accent()));
            }
            list = list.child(item);
        }
    }
    list.scroll(ScrollSpec::default()).max_h(320.0)
}

/// The shared avatar picker (v1 `AvatarPicker`):
/// 56 preview disc that presses to upload and takes
/// a file drop, the PAL_EMOJI grid, another-emoji
/// field, Upload/Replace button, refusal or the
/// type/size hint. `prefix` is v1's testId
/// (`create-pal-avatar` / `pal-settings-avatar`).
/// Handlers are the surface's own writes: emoji pick
/// (v1 `onEmoji`), image pick (`onImage`), and the
/// refusal line (`avatarProblem`).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs are v1 AvatarPicker's own props plus its three callbacks; a bundle struct would add a type v1 does not have"
)]
pub(crate) fn avatar_picker(
    prefix: &str,
    preview: El,
    current_emoji: Option<&str>,
    custom: &TextEdit,
    error: &str,
    picked_name: Option<&str>,
    busy: On,
    has_image: On,
    t: Tokens,
    on_emoji: fn(&mut State, &str),
    on_custom: fn(&mut State) -> &mut TextEdit,
    on_image: fn(&mut State, PickedImage),
    on_error: fn(&mut State, String),
) -> El {
    let busy = busy == On::Yes;
    let mut grid = row().flex_wrap().gap(2.0);
    for emoji in PAL_EMOJI {
        grid = grid.child(
            el().key(format!("{prefix}-emoji-{emoji}"))
                .role("radio")
                .label(emoji.to_owned())
                .a11y_selected(current_emoji == Some(emoji))
                .size(28.0, 28.0)
                .radius(7.0)
                .center()
                .fill(if current_emoji == Some(emoji) {
                    t.wash(0.12)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.08))
                .opacity(if busy { 0.5 } else { 1.0 })
                .on_press(move |s: &mut State| {
                    // v1 `pickEmoji`: locked while a read
                    // is in flight, the pick drops.
                    if !busy {
                        on_emoji(s, emoji);
                    }
                })
                .child(label(emoji, 17.0, 400.0, t.text)),
        );
    }
    // v1: the preview itself is the upload target —
    // press opens the picker, a dropped file reads
    // the same way. Busy drops both (v1 `choose`
    // guard + busy button).
    let mut disc = el()
        .key(format!("{prefix}-preview"))
        .role("button")
        .label("Upload an image")
        .radius(30.0)
        .shrink()
        .child(preview);
    if !busy {
        disc = disc
            .on_press(move |_: &mut State, tx: &mut rune::Tx| {
                open_avatar_files(tx, on_image, on_error);
            })
            .on_drop_files(move |s: &mut State, files, _| {
                if let Some(path) = files.first() {
                    match read_avatar_image(path) {
                        Ok(image) => on_image(s, image),
                        Err(reason) => on_error(s, reason),
                    }
                }
            });
    }
    let upload_text = if has_image == On::Yes {
        "Replace image"
    } else {
        "Upload image"
    };
    let mut upload = row()
        .key(format!("{prefix}-upload"))
        .role("button")
        .label(upload_text.to_owned())
        .h(30.0)
        .items_center()
        .shrink()
        .px(12.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .opacity(if busy { 0.55 } else { 1.0 })
        .child(label(upload_text, 13.0, 500.0, t.text));
    if !busy {
        upload = upload
            .hover(t.wash(0.09))
            .on_press(move |_: &mut State, tx: &mut rune::Tx| {
                open_avatar_files(tx, on_image, on_error);
            });
    }
    row()
        .gap(14.0)
        .child(crate::spoken::announcer(
            &format!("{prefix}-announcer"),
            crate::spoken::avatar_picker_spoken(crate::spoken::AvatarPicker {
                busy,
                error,
                picked_name,
            }),
        ))
        .child(disc)
        .child(
            col()
                .gap(8.0)
                .grow(1.0)
                .min_w(0.0)
                .child(grid)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(
                            text_field(
                                &format!("{prefix}-custom"),
                                "Another emoji",
                                custom,
                                "Another emoji",
                                On::No,
                                t,
                                on_custom,
                            )
                            .w(150.0),
                        )
                        .child(upload),
                )
                .child(if error.is_empty() {
                    label(
                        "PNG, JPEG or WebP, under 5 MB. Images are cropped to a square.",
                        12.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap()
                } else {
                    label(error, 12.0, 400.0, t.red).wrap()
                }),
        )
}

/// The native picker half of v1 `choose`: one file,
/// read by the avatar rules, refusal to the line.
fn open_avatar_files(
    tx: &mut rune::Tx,
    on_image: fn(&mut State, PickedImage),
    on_error: fn(&mut State, String),
) {
    let options = rune::FileDialogOptions {
        title: "Choose".into(),
        ..Default::default()
    };
    tx.open_files(options, move |s: &mut State, result, _| match result {
        Ok(Some(files)) => {
            if let Some(path) = files.first() {
                match read_avatar_image(path) {
                    Ok(image) => on_image(s, image),
                    Err(reason) => on_error(s, reason),
                }
            }
        }
        Ok(None) => {}
        Err(err) => on_error(s, format!("File picker failed: {err}")),
    });
}

/// Create form emoji pick (v1 `onEmoji`): clears a
/// picked image, marks the avatar touched.
fn create_pick_emoji(s: &mut State, emoji: &str) {
    let form = &mut s.pals_ui.create;
    form.image = None;
    form.image_error.clear();
    form.avatar = Some(PalAvatar::Emoji {
        emoji: emoji.to_owned(),
    });
    form.touched.avatar = true;
}

/// Create form another-emoji edit: pick the first
/// emoji as typed (v1 `onChange`).
fn create_custom_emoji(s: &mut State) -> &mut TextEdit {
    let text = s.pals_ui.create.custom_emoji.text.clone();
    if let Some(emoji) = first_emoji(&text) {
        create_pick_emoji(s, &emoji);
    }
    &mut s.pals_ui.create.custom_emoji
}

/// Create form image pick (v1 `onImage`).
fn create_pick_image(s: &mut State, image: PickedImage) {
    let form = &mut s.pals_ui.create;
    form.image = Some(image);
    form.avatar = Some(PalAvatar::Image { revision: 0 });
    form.touched.avatar = true;
    form.image_error.clear();
}

fn create_avatar_error(s: &mut State, reason: String) {
    s.pals_ui.create.image_error = reason;
}

fn avatar_field(form: &CreateForm, t: Tokens) -> El {
    let current = match &form.avatar {
        Some(PalAvatar::Emoji { emoji }) => Some(emoji.as_str()),
        _ => None,
    };
    // v1 AvatarPicker image: the picked bytes
    // preview until an emoji/preset replaces them;
    // undecodable bytes keep the hue initial.
    let preview = match form.image.as_ref().and_then(|image| image.preview.as_ref()) {
        Some(pixels) => crate::pals_portraits::pixels_el(pixels, 56.0, 28.0, t),
        None => {
            let preview_avatar = if form.image.is_some() {
                None
            } else {
                form.avatar.as_ref()
            };
            // v1 AvatarPicker presetId: the selected
            // preset's portrait shows until a custom
            // emoji/image pick.
            let preview_preset = if form.image.is_none() && !form.touched.avatar {
                form.selected_preset.as_deref()
            } else {
                None
            };
            disc(
                if form.name.text.trim().is_empty() {
                    "Pal"
                } else {
                    &form.name.text
                },
                preview_avatar,
                preview_preset,
                form.hue,
                56.0,
                t,
            )
        }
    };
    col()
        .gap(6.0)
        .child(field_head("Avatar", None, None, On::No, t))
        .child(avatar_picker(
            "create-pal-avatar",
            preview,
            current,
            &form.custom_emoji,
            &form.image_error,
            form.image.as_ref().map(|image| image.name.as_str()),
            On::No,
            form.image.is_some().into(),
            t,
            create_pick_emoji,
            create_custom_emoji,
            create_pick_image,
            create_avatar_error,
        ))
}

/// The dialog, or `None` while closed.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    if !s.pals_ui.create_open {
        return None;
    }
    let form = &s.pals_ui.create;
    let name_problem = shown(form, 0, form.touched.name.into());
    let desc_problem = shown(form, 1, form.touched.description.into());
    let soul_problem = shown(form, 2, form.touched.soul.into());
    let soul_over = char_count(&form.soul.text) > PAL_SOUL_MAX_CHARS;

    // Preset grid: daemon presets + Describe card,
    // 3 columns (v1 PRESET_COLS).
    let mut grid = col().gap(8.0);
    let mut cards: Vec<El> = s
        .pals_ui
        .presets
        .iter()
        .map(|preset| {
            preset_card(
                preset,
                (form.selected_preset.as_deref() == Some(preset.id.as_str())).into(),
                t,
            )
        })
        .collect();
    cards.push(describe_card(form.show_describe.into(), t));
    let mut cards = cards.into_iter();
    loop {
        let row_cards: Vec<El> = cards.by_ref().take(3).collect();
        if row_cards.is_empty() {
            break;
        }
        let mut line = row().gap(8.0).w_full();
        let count = row_cards.len();
        for card in row_cards {
            line = line.child(card);
        }
        for _ in count..3 {
            line = line.child(el().grow(1.0).min_w(0.0));
        }
        grid = grid.child(line);
    }

    let mut body = col().gap(18.0).px(20.0).pt(10.0).pb(16.0).child(
        col()
            .gap(6.0)
            .child(field_head("Start from a preset", None, None, On::No, t))
            .child(grid),
    );
    if form.show_describe {
        body = body.child(describe_panel(form, t));
    }
    body = body
        .child(model_field(s, &form.model, form.model_open.into(), form.attempted.into(), ModelTarget::Create, t))
        .child(avatar_field(form, t))
        .child(
            col()
                .gap(6.0)
                .child(field_head("Name", name_problem.as_deref(), None, On::No, t))
                .child(text_field(
                    "create-pal-name-input",
                    "Name",
                    &form.name,
                    "What should your Pal be called?",
                    name_problem.is_some().into(),
                    t,
                    |s: &mut State| {
                        s.pals_ui.create.touched.name = true;
                        &mut s.pals_ui.create.name
                    },
                )),
        )
        .child(
            col()
                .gap(6.0)
                .child(field_head(
                    "Self-introduction",
                    desc_problem.as_deref(),
                    (!form.description.text.is_empty())
                        .then(|| counter(&form.description.text, PAL_DESCRIPTION_MAX_CHARS)),
                    (char_count(&form.description.text) > PAL_DESCRIPTION_MAX_CHARS).into(),
                    t,
                ))
                .child(text_area(
                    "create-pal-description-input",
                    "Self-introduction",
                    &form.description,
                    "A line or two the Pal says about itself",
                    (2, 4),
                    desc_problem.is_some().into(),
                    t,
                    |s: &mut State| {
                        s.pals_ui.create.touched.description = true;
                        &mut s.pals_ui.create.description
                    },
                )),
        )
        .child(
            col()
                .gap(6.0)
                .child(field_head(
                    "Personality",
                    soul_problem.as_deref(),
                    Some(counter(&form.soul.text, PAL_SOUL_MAX_CHARS)),
                    soul_over.into(),
                    t,
                ))
                .child(text_area(
                    "create-pal-soul-input",
                    "Personality",
                    &form.soul,
                    "Warm and direct. Asks before big changes. Keeps answers short.",
                    (4, 10),
                    soul_problem.is_some().into(),
                    t,
                    |s: &mut State| {
                        s.pals_ui.create.touched.soul = true;
                        &mut s.pals_ui.create.soul
                    },
                ))
                .child(label(
                    "Who the Pal is and how it talks. Leave it empty and Koko writes one from the name and introduction.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                ).wrap()),
        );

    let [name_p, desc_p, soul_p] = problems(form);
    let dialog = col()
        .key("create-pal")
        .w(680.0)
        .child(crate::spoken::announcer(
            "create-pal-announcer",
            crate::spoken::create_pal_spoken(crate::spoken::CreatePalSpoken {
                creating_name: form
                    .busy
                    .then(|| form.creating_name.as_deref().unwrap_or("")),
                attempted: form.attempted,
                model_missing: !has_explicit_model(&form.model),
                problems: crate::spoken::CreatePalProblems {
                    name: name_p.as_deref(),
                    description: desc_p.as_deref(),
                    soul: soul_p.as_deref(),
                },
                error: &form.error,
            }),
        ))
        .max_h(760.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(20.0)
                .pt(18.0)
                .pb(6.0)
                .child(
                    col()
                        .gap(2.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(label(&s.pals_ui.create_title(), 15.0, 600.0, t.text))
                        .child(
                            label(
                                "Start from a preset or describe your own, then choose a model.",
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .wrap(),
                        ),
                )
                .child(
                    el().key("create-pal-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            if !s.pals_ui.create.busy {
                                s.pals_ui.create_open = false;
                            }
                        })
                        .child(icon(&CLOSE, 14.0).color(t.dim(0.72))),
                ),
        )
        .child(body.scroll(ScrollSpec::default()).shrink().min_h(0.0))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(20.0)
                .py(12.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.08))
                .child(if form.error.is_empty() {
                    el().grow(1.0)
                } else {
                    label(&form.error, 12.0, 400.0, t.red)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0)
                })
                .child(button(
                    "create-pal-cancel",
                    "Cancel",
                    On::No,
                    (!form.busy).into(),
                    t,
                    |s: &mut State| s.pals_ui.create_open = false,
                ))
                .child(button(
                    "create-pal-create",
                    "Create Pal",
                    On::Yes,
                    (!form.busy).into(),
                    t,
                    |s: &mut State| s.pals_ui.submit_create(),
                )),
        );
    Some(
        col()
            .key("create-pal-overlay")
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

    fn preset() -> PalPreset {
        PalPreset {
            id: "researcher".into(),
            name: "Researcher".into(),
            description: "Digs into a question.".into(),
            avatar: PalAvatar::Emoji {
                emoji: "\u{1f4da}".into(),
            },
            hue: Some(160),
            soul: "Checked answers.".into(),
        }
    }

    #[test]
    fn validation_matches_v1_problems_and_counters() {
        let mut form = CreateForm::default();
        assert_eq!(problems(&form)[0].as_deref(), Some("Add a name"));
        // Untouched + not attempted: nothing shows.
        assert_eq!(shown(&form, 0, On::No), None);
        form.attempted = true;
        assert_eq!(shown(&form, 0, On::No).as_deref(), Some("Add a name"));
        form.name = TextEdit::new("x".repeat(PAL_NAME_MAX_CHARS + 1));
        assert_eq!(
            problems(&form)[0].as_deref(),
            Some("Name is 201 of 200 characters")
        );
        form.soul = TextEdit::new("y".repeat(12_040));
        assert_eq!(
            problems(&form)[2].as_deref(),
            Some("Personality is 12,040 of 12,000 characters")
        );
        assert_eq!(counter(&"y".repeat(1204), 12_000), "1,204 / 12,000");
        // Unicode scalars, not bytes (v1 palCharCount).
        assert_eq!(char_count("\u{1f642}\u{1f642}"), 2);
    }

    #[test]
    fn preset_and_draft_fill_only_untouched_fields() {
        let mut form = CreateForm {
            name: TextEdit::new("Mine"),
            touched: Touched {
                name: true,
                ..Touched::default()
            },
            ..CreateForm::default()
        };
        apply_preset(&mut form, &preset());
        assert_eq!(form.name.text, "Mine");
        assert_eq!(form.description.text, "Digs into a question.");
        assert_eq!(form.hue, Some(160));
        assert_eq!(form.selected_preset.as_deref(), Some("researcher"));
        let draft = PalDraft {
            draft_id: "draft-1".into(),
            expires_at: String::new(),
            name: "Drafty".into(),
            description: "Draft intro.".into(),
            background: String::new(),
            conversation_style: "Warm.".into(),
            soul: "Draft soul.".into(),
            avatar: PalAvatar::Emoji {
                emoji: "\u{1f98a}".into(),
            },
            skills: Vec::new(),
        };
        apply_generated(&mut form, draft);
        assert_eq!(form.name.text, "Mine");
        assert_eq!(form.description.text, "Draft intro.");
        // Soul still the draft's: omitted, draft_id sent.
        let params = create_params(&form);
        assert_eq!(params.soul, "");
        assert_eq!(params.draft_id.as_deref(), Some("draft-1"));
        // Edited soul travels.
        form.soul = TextEdit::new("My soul.");
        assert_eq!(create_params(&form).soul, "My soul.");
    }

    #[test]
    fn explicit_model_and_capabilities_in_params() {
        let mut form = CreateForm::default();
        assert!(!has_explicit_model(&form.model));
        form.model = PalModel {
            provider: Some(ProviderInstance {
                kind: "claude-code".into(),
                instance: "default".into(),
            }),
            model: None,
            effort: None,
        };
        assert!(!has_explicit_model(&form.model));
        form.model.model = Some("claude-sonnet-4-5".into());
        assert!(has_explicit_model(&form.model));
        let caps = create_params(&form).capabilities.expect("capabilities");
        assert!(caps.memory && caps.tasks && caps.automations && caps.own_skills);
        assert_eq!(caps.model.model.as_deref(), Some("claude-sonnet-4-5"));
    }

    #[test]
    fn create_upload_is_v1_preset_portrait_rule() {
        // Non-Riri preset, avatar untouched: portrait bytes.
        let mut form = CreateForm::default();
        apply_preset(&mut form, &preset());
        let upload = take_create_upload(&mut form).expect("portrait upload");
        assert_eq!(upload.mime, "image/jpeg");
        assert!(!upload.data_base64.is_empty());
        // Riri: preset avatar travels, no upload.
        let mut form = CreateForm {
            selected_preset: Some("riri".into()),
            ..CreateForm::default()
        };
        assert!(take_create_upload(&mut form).is_none());
        // Touched avatar (emoji pick): no portrait upload.
        let mut form = CreateForm::default();
        apply_preset(&mut form, &preset());
        form.touched.avatar = true;
        assert!(take_create_upload(&mut form).is_none());
        // Picked image wins over the preset portrait.
        let mut form = CreateForm::default();
        apply_preset(&mut form, &preset());
        form.image = Some(PickedImage {
            mime: "image/png".into(),
            data_base64: "AAAA".into(),
            preview: None,
            name: "momo.png".into(),
        });
        form.touched.avatar = true;
        let upload = take_create_upload(&mut form).expect("picked");
        assert_eq!(upload.mime, "image/png");
        assert!(form.image.is_none());
        // No preset, nothing picked: nothing.
        assert!(take_create_upload(&mut CreateForm::default()).is_none());
    }

    #[test]
    fn first_emoji_and_image_refusals() {
        assert_eq!(first_emoji("  \u{1f98a} fox").as_deref(), Some("\u{1f98a}"));
        assert_eq!(
            first_emoji("\u{1f6e0}\u{fe0f}x").as_deref(),
            Some("\u{1f6e0}\u{fe0f}")
        );
        assert_eq!(first_emoji("abc"), None);
        assert_eq!(first_emoji(""), None);
        let dir = std::env::temp_dir();
        let bad = dir.join("koko-rune-avatar-test.gif");
        std::fs::write(&bad, b"GIF89a").expect("write");
        assert_eq!(
            read_avatar_image(&bad).expect_err("refused"),
            "Choose a PNG, JPEG or WebP image"
        );
        let png = dir.join("koko-rune-avatar-test.png");
        std::fs::write(&png, [0x89, b'P', b'N', b'G']).expect("write");
        let picked = read_avatar_image(&png).expect("picked");
        assert_eq!(picked.mime, "image/png");
        assert!(!picked.data_base64.is_empty());
    }

    #[test]
    fn picked_png_is_cropped_to_its_centred_square() {
        // 6x2 RGBA, pixel (x, y) = (x, y, 7, 255):
        // the crop keeps columns 2 and 3 (v1 test).
        let mut rgba = vec![0u8; 6 * 2 * 4];
        for y in 0..2usize {
            for x in 0..6usize {
                let at = (y * 6 + x) * 4;
                rgba[at] = u8::try_from(x).expect("small");
                rgba[at + 1] = u8::try_from(y).expect("small");
                rgba[at + 2] = 7;
                rgba[at + 3] = 255;
            }
        }
        let path = std::env::temp_dir().join("koko-rune-avatar-wide-test.png");
        std::fs::write(&path, crate::pals_square_png::encode_png(6, 2, &rgba)).expect("write");
        let picked = read_avatar_image(&path).expect("picked");
        let bytes = crate::terminal::base64_decode(&picked.data_base64).expect("base64");
        let (width, height, pixels) = crate::pals_square_png::decode_png(&bytes).expect("decoded");
        assert_eq!((width, height), (2, 2));
        assert_eq!(&pixels[0..4], &[2, 0, 7, 255]);
        // The picker preview decodes the same bytes.
        let preview = picked.preview.expect("preview");
        assert_eq!(preview.size(), (2, 2));
    }
}

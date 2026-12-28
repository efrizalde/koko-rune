//! Koko on Rune — R1 shell + sidebar, daemon client on
//! `rune::task::serve` (src/daemon.rs).
//! v1 (`b482d8f`) geometry/tokens per docs/r1-sidebar-audit.md:
//! 46 titlebar, 52 rail, 256 sidebar, 8 frame inset, card radius 12.
//! Header row + titlebar app-menu follow audit §2.1 (machine filter
//! row; no Create-coordinator rows, project card tint/outline).
//! Composer fill is the measured reference token (white / #2A2A2A).
//! Live runs fold kokod lists/events into state; the audit §7.2
//! seed is the pre-connect placeholder and the seeded scene data.
//! `-- --snap out.png --scene sidebar-selected{,-dark}` renders it
//! headless at 1280x820 for parity capture (no daemon started);
//! `sidebar-connecting` / `sidebar-unavailable` paint the
//! connection states. Reference PNGs are the b482d8f re-capture
//! in parity/sidebar/reference-b482d8f/.
//! R2 composer: v1 b482d8f default "attached" shape — editor pill
//! (real `TextEdit`, attachments row, add, send) over a 36px
//! footer strip whose right tab carries permission / effort /
//! model chips; the model chip opens the 482x404 agent+model+
//! effort picker popover (rail 152 + pane 328, v1 ModelPicker).
//! Scenes `composer-typed{,-dark}` / `picker-open{,-dark}` seed
//! that surface. Live, the picker catalog is the daemon's
//! `providers.list` (seeded reference catalog until it
//! answers), send is `threads.create`/`threads.send` with
//! busy/error settle, and attachments upload via
//! `POST /assets` before they can send. Paste attaches
//! copied files / clipboard images / large text (v1);
//! inside a live thread the picker switches model/effort
//! via `threads.target.set` and permission via
//! `threads.update`, busy until the settle adopts or
//! rolls back (`threads.target.get` on open).
//! R3 projects (src/projects.rs, docs/projects-r3.md): org
//! controls (view/filter/hide-empty), collapse, Activity
//! grouping, palette search, create dialog recording the
//! daemon-shaped `projects.add`; scenes `projects{,-dark}`
//! seed the add menu over the resting list.

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod agent_toasts;
mod attention;
mod background;
mod bundle;
mod computer_rpc;
mod copy_file;
mod daemon;
mod diff_comments;
mod dock;
mod dock_rpc;
mod drafts;
mod edit_menu;
mod editors;
mod export_thread;
mod features;
mod file_find;
mod file_icons;
mod file_preview;
mod front_matter;
mod gargantua;
mod gargantua_paint;
mod image_viewer;
mod keybindings;
mod machines_rpc;
mod markdown_preview;
mod merged;
mod network_intro;
mod notify;
mod onboarding;
mod onboarding_hero;
mod onboarding_style;
mod orbital;
mod pals_create;
mod pals_detail;
mod pals_group_chat;
mod pals_memory;
mod pals_onboarding;
mod pals_portraits;
mod pals_receipts;
mod pals_settings;
mod pals_square_png;
// Pals/memory RPC data layer; pub keeps the not-yet-
// surfaced actions (create/settings/channels/…) out
// of the dead-code gate until their lanes consume them.
pub mod pals_rpc;
mod pals_transfer;
mod pals_ui;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "pin spoken rekey/register/release land tested ahead of transcript PinAction, environment pinned list, and move-observer wiring; unpin press wired, docs/tt-r54.md"
    )
)]
mod pin_spoken;
mod projects;
// Protocol delta recognition (a29d4c6); pub keeps the
// not-yet-surfaced shapes out of the dead-code gate
// until their UI lanes consume them.
pub mod protocol;
mod pull_follow;
mod quote;
mod recall;
mod report_dialog;
mod rest;
mod search_rpc;
mod secret;
mod sessions;
mod settings;
mod skill_text;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "spoken lines land tested ahead of per-surface announcer wiring; settings search wired, rest owed per surface"
    )
)]
mod spoken;
mod stash;
mod storage_rpc;
mod syntax_palette;
mod terminal;
mod theme;
mod transcript;
mod update_run;
mod whats_new;
mod wt_merge;

use rune::{
    App, AppSpec, ClipboardContent, Color, Cx, El, Family, FontSmoothing, Icon, Key, KeyEvent,
    ScrollSpec, Span, TextEdit, TextStyle, Tx, auto_grow, col, el, icon, rich, row, text,
    text_input,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Light,
    Dark,
}

/// v1 Solid-material tokens (audit §4), resolved values.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tokens {
    pub(crate) dark: bool,
    frame: Color,
    sidebar: Color,
    pub(crate) content: Color,
    composer: Color,
    pub(crate) text: Color,
    /// Ink base for alpha washes: light rgb(13,13,13), dark rgb(252,252,252).
    ink: Color,
    card_edge: Color,
    pub(crate) red: Color,
    pub(crate) green: Color,
    /// User bubble (transcript refs #FBFBFA / #2A2A2A).
    bubble: Color,
    /// Code block / inline-code chip / table header bg.
    code_bg: Color,
    /// Popover fill (picker panel), measured off the v1 refs.
    pub(crate) popover: Color,
    /// Recessed field fill inside a popover (search, default row).
    popover_field: Color,
    /// Selected rail-row fill in the picker.
    rail_selected: Color,
    /// Settings card surface (`--app-settings-card-surface`).
    card: Color,
    /// Interaction accent / accent ink / ink on accent fill.
    /// Default Koko: light blue / deep blue / white, dark
    /// lime / lime / carbon; a color theme seeds all three.
    accent_c: Color,
    accent_fg_c: Color,
    on_accent_c: Color,
    /// Hairline + settings page edge (see `border_light` /
    /// `page_edge`); stored so a theme seed can move them.
    border_light_c: Color,
    page_edge_c: Color,
    /// Settings section card fill: measured #EBEAE4 /
    /// #202020 on the default theme, seed-derived otherwise.
    pub(crate) settings_card: Color,
    /// Theme syntax slots + ANSI palette (v1 theme/syntax.ts);
    /// `None` on the default Koko theme.
    pub(crate) syntax: Option<syntax_palette::Syntax>,
    pub(crate) term: Option<syntax_palette::TermPalette>,
}

impl Tokens {
    fn of(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                dark: false,
                frame: Color::srgb(0x00DE_DDD7),
                sidebar: Color::srgb(0x00E7_E6E1),
                content: Color::srgb(0x00F1_F0EA),
                composer: Color::WHITE,
                text: Color::srgb(0x0015_1515),
                ink: Color::srgb(0x000D_0D0D),
                card_edge: Color::BLACK.alpha(26.0 / 255.0),
                red: Color::srgb(0x00BA_2623),
                green: Color::srgb(0x0000_A240),
                bubble: Color::srgb(0x00FB_FBFA),
                code_bg: Color::srgb(0x00E9_E8E2),
                popover: Color::srgb(0x00F2_F1EC),
                popover_field: Color::srgb(0x00EA_E9E4),
                rail_selected: Color::srgb(0x00D7_E3E8),
                card: Color::srgb(0x00FA_FAF7),
                accent_c: Color::srgb(0x0001_69CC),
                accent_fg_c: Color::srgb(0x0001_60BD),
                on_accent_c: Color::WHITE,
                border_light_c: Color::srgb(0x00E4_E3DD),
                page_edge_c: Color::srgb(0x00C7_C6C1),
                settings_card: Color::srgb(0x00EB_EAE4),
                syntax: None,
                term: None,
            },
            Mode::Dark => Self {
                dark: true,
                frame: Color::srgb(0x002A_2A2A),
                sidebar: Color::srgb(0x001E_1E1E),
                content: Color::srgb(0x0015_1515),
                composer: Color::srgb(0x002A_2A2A),
                text: Color::srgb(0x00F1_F0EA),
                ink: Color::srgb(0x00FC_FCFC),
                card_edge: Color::WHITE.alpha(20.0 / 255.0),
                red: Color::srgb(0x00FA_423E),
                green: Color::srgb(0x0040_C977),
                bubble: Color::srgb(0x002A_2A2A),
                code_bg: Color::srgb(0x001B_1B1A),
                popover: Color::srgb(0x002E_2E2E),
                popover_field: Color::srgb(0x0034_3433),
                rail_selected: Color::srgb(0x0049_4E3E),
                card: Color::srgb(0x0020_201F),
                accent_c: Color::srgb(0x00D8_F795),
                accent_fg_c: Color::srgb(0x00D8_F795),
                on_accent_c: Color::srgb(0x0015_1515),
                border_light_c: Color::srgb(0x001F_1F1F),
                page_edge_c: Color::srgb(0x003B_3B3B),
                settings_card: Color::srgb(0x0020_2020),
                syntax: None,
                term: None,
            },
        }
    }

    /// Tokens for a color theme (v1 theme studio): the
    /// default Koko theme is the exact pre-delta token set;
    /// any other seed re-derives the chrome with v1's steps
    /// (`theme.logic.ts`: sidebar 4%, frame 9%, dark raised
    /// chrome 5.5/9/10.7% toward white, settings card
    /// 4.8/2.5%, editor bg, accent-background selection).
    fn of_theme(mode: Mode, def: &theme::ThemeDef) -> Self {
        if def.is_default_koko() {
            return Self::of(mode);
        }
        let dark = mode == Mode::Dark;
        let step = if dark { 0xFF_FFFF } else { 0x00_0000 };
        let mix = theme::mix;
        let surface = def.surface;
        let c = f32::from(def.contrast) / 100.0;
        Self {
            dark,
            frame: hue(mix(surface, step, 0.09)),
            sidebar: hue(mix(surface, step, 0.04)),
            content: hue(surface),
            composer: hue(mix(surface, 0xFF_FFFF, 0.09 + c * 0.04)),
            text: hue(def.ink),
            ink: hue(def.ink),
            card_edge: hue(def.ink).alpha(if dark { 20.0 / 255.0 } else { 26.0 / 255.0 }),
            red: hue(def.diff_removed),
            green: hue(def.diff_added),
            bubble: hue(mix(surface, def.ink, 0.04)),
            code_bg: hue(if dark {
                mix(surface, def.ink, 0.07)
            } else {
                mix(surface, 0xFF_FFFF, 0.12)
            }),
            popover: hue(mix(
                surface,
                0xFF_FFFF,
                if dark {
                    0.107 + c * 0.08
                } else {
                    0.16 + c * 0.12
                },
            )),
            popover_field: hue(mix(surface, 0xFF_FFFF, 0.09)),
            rail_selected: hue(mix(surface, def.accent, 0.14 + c * 0.04)),
            card: hue(mix(surface, step, if dark { 0.048 } else { 0.025 })),
            accent_c: hue(def.accent),
            accent_fg_c: hue(theme::ensure_contrast(def.accent, surface, 4.5)),
            on_accent_c: hue(theme::on_accent(def.accent)),
            border_light_c: hue(mix(
                surface,
                def.ink,
                if dark {
                    0.04 + c * 0.02
                } else {
                    0.07 + c * 0.02
                },
            )),
            page_edge_c: hue(mix(surface, def.ink, 0.16)),
            settings_card: hue(mix(surface, step, if dark { 0.048 } else { 0.025 })),
            syntax: syntax_palette::syntax_slots(def),
            term: syntax_palette::terminal_palette(def),
        }
    }

    /// Interaction accent (#1583): light blue, dark Koko
    /// lime `#D8F795`. Solid fills, toggles, selection,
    /// focus and caret handles paint this; dark tints use
    /// it at 16% (was 24% blue).
    pub(crate) fn accent(self) -> Color {
        self.accent_c
    }

    /// Accent as foreground ink on a tint/surface: light
    /// deep blue, dark lime (already pale on dark).
    pub(crate) fn accent_fg(self) -> Color {
        self.accent_fg_c
    }

    /// Glyph ink on a solid accent fill: white on light
    /// blue, dark on solid lime (#1583).
    pub(crate) fn on_accent(self) -> Color {
        self.on_accent_c
    }

    /// Alpha wash over the surface (hover/selected/fills).
    pub(crate) fn wash(self, a: f32) -> Color {
        self.ink.alpha(a)
    }

    /// Text/icon ink at a given strength.
    pub(crate) fn dim(self, a: f32) -> Color {
        self.ink.alpha(a)
    }

    /// v1 `muted(t, f)` (`composer/Menu.tsx`): the muted
    /// ink at f of its own alpha — ink 0.598 light /
    /// 0.58 dark, scaled by f. Not `dim(f)`: copying the
    /// fraction as the alpha paints ~1.7x too strong
    /// (6b5042c terminal ref Pals header core 155/105
    /// vs dim(0.58)'s 105/159).
    pub(crate) fn muted(self, f: f32) -> Color {
        self.dim((if self.dark { 0.58 } else { 0.598 }) * f)
    }

    /// v1 `borderLight` hairline (dock left edge, section
    /// dividers): ink at ~6% light / ~4% dark over the
    /// content surface, measured off the 62b5248 refs
    /// (#e4e3dd on #f1f0ea, #1f1f1f on #151515). The outer
    /// card edge stays `card_edge`, a step darker.
    pub(crate) fn border_light(self) -> Color {
        // Opaque, not alpha: the dock divider column sits
        // over the frame, where an alpha ink would composite
        // a step too dark.
        self.border_light_c
    }

    /// Settings page shell edge (62b5248 refs): the
    /// settings card border is a solid step darker than
    /// the workspace `card_edge` alpha — #c7c6c1 light /
    /// #3b3b3b dark on every side, nav and content alike.
    pub(crate) fn page_edge(self) -> Color {
        self.page_edge_c
    }

    /// Titlebar chrome glyph ink: refs paint #949490
    /// light / #82817F dark. Square panel glyphs
    /// composite at ~0.64 stroke coverage, so dim
    /// strengths are pre-compensated: dim 0.62/0.52
    /// painted cores 120 dark / 156 light vs ref
    /// 130 / 148 (6b5042c dock refs, split glyph).
    pub(crate) fn chrome(self) -> Color {
        self.dim(if self.dark { 0.70 } else { 0.58 })
    }

    /// Panel-glyph ink at Lucide stroke 2: the wider
    /// stroke composites at ~0.667 coverage (toggle
    /// cores 179/203/126 dark, 65/132/196 light in the
    /// 6b5042c dock refs, vs 167/183/119 and
    /// 79/141/198 at stroke 1.8), so dim strengths step
    /// down by the coverage ratio to hold the split /
    /// left-panel cores at the ref 130 dark / 148
    /// light that `chrome()` painted at stroke 1.8.
    pub(crate) fn panel_chrome(self) -> Color {
        self.dim(if self.dark { 0.63 } else { 0.52 })
    }

    /// Glyph ink by its old icon-pack colour value: the
    /// 8e4c057 refs paint chrome/sidebar/composer glyphs
    /// muted ink, not pack colour (brand marks keep their
    /// own colours at the call site). The one pack value
    /// that is a fill, not a glyph — the rail/dock
    /// selection tint — keeps its light blue / dark lime
    /// twin; the forward disc is a plain wash.
    pub(crate) fn pack(self, light: u32) -> Color {
        match light {
            0x00D7_E3E8 => self.rail_selected,
            0x00B0_CDE0 => self.wash(0.14),
            _ => self.dim(0.72),
        }
    }

    /// Terminal pen colour: a non-default theme's derived
    /// ANSI palette overrides indices 0-15 (v1
    /// `deriveTerminalPalette`); OSC 4 overrides inside the
    /// session still win via `resolve_color` for the rest.
    pub(crate) fn term_color(
        self,
        session: &terminal::Session,
        color: terminal::TermColor,
    ) -> Color {
        if let (Some(pal), terminal::TermColor::Indexed(i)) = (self.term, color)
            && i < 16
        {
            return hue(pal.ansi[usize::from(i)]);
        }
        let (r, g, b) = session.resolve_color(color);
        Color::srgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
    }

    /// Window material opacity taking effect (v1
    /// `materialVars` coats): while translucent, the
    /// sidebar and content coats paint at their opacity
    /// over the frame coat, so the Sidebar/Content
    /// sliders move pixels. Sidebar-only is content
    /// opacity 100, so the content stays opaque exactly
    /// as v1's sidebar scope. Rune has no OS
    /// translucency substrate (vibrancy/DWM owed), so
    /// the coat stacks over the in-window frame instead
    /// of the desktop; the frame itself stays opaque.
    /// Solid (every seeded scene) is untouched. An
    /// active backdrop's scrim alpha replaces these
    /// (`with_backdrop` runs after).
    fn with_material(mut self, material: settings::VariantMaterial) -> Self {
        if !material.translucent {
            return self;
        }
        self.sidebar = self
            .sidebar
            .alpha(f32::from(material.sidebar_opacity) / 100.0);
        self.content = self
            .content
            .alpha(f32::from(material.content_opacity) / 100.0);
        self
    }

    /// Backdrop scrim: sidebar/content paint at the
    /// readability-tint alpha over the backdrop layer (v1
    /// `effectiveWindowState` opacities). Window scope
    /// tints both, sidebar scope only the sidebar.
    fn with_backdrop(mut self, config: &background::Config) -> Self {
        if !config.active() {
            return self;
        }
        let scrim = f32::from(u16::try_from(config.scrim).unwrap_or(0)) / 100.0;
        match config.scope {
            background::Scope::Window => {
                self.sidebar = self.sidebar.alpha((scrim - 0.10).clamp(0.0, 0.96));
                self.content = self.content.alpha(scrim);
                self.frame = Color::TRANSPARENT;
            }
            background::Scope::Sidebar => {
                self.sidebar = self.sidebar.alpha((scrim - 0.10).clamp(0.0, 0.96));
                self.frame = Color::TRANSPARENT;
            }
            background::Scope::Draft => {}
        }
        self
    }
}

/// Backdrop layer (v1 `WindowBackground`): the 64x36
/// gradient/live frame painted as a cell grid at the
/// config opacity, behind the whole window. Draft scope
/// paints only over the new-chat surface, handled by the
/// same layer when no thread is open.
#[expect(
    clippy::cast_possible_truncation,
    reason = "frame clock seconds for animation phase"
)]
fn backdrop_layer(s: &State, t: Tokens) -> Option<El> {
    let variant = if s.mode == Mode::Dark {
        theme::Variant::Dark
    } else {
        theme::Variant::Light
    };
    let config = s.settings.backgrounds.get(variant);
    if !config.active() {
        return None;
    }
    if config.scope == background::Scope::Draft && !s.open_thread.is_empty() {
        return None;
    }
    let def = s.settings.theme_studio.active(variant);
    let energy = if config.live_reactive && s.live_epoch_ms > 0 {
        1.0
    } else {
        0.0
    };
    let cells = background::frame(
        config,
        variant,
        def.surface,
        def.accent,
        def.skill,
        s.toast_clock as f32,
        energy,
        32,
        18,
    );
    let alpha = f32::from(u16::try_from(config.opacity).unwrap_or(0)) / 100.0;
    let mut layer = col()
        .key("window-backdrop")
        .w_full()
        .h_full()
        .absolute(0.0, 0.0);
    for row_cells in cells.chunks(32) {
        let mut row_el = row().grow(1.0).w_full();
        for cell in row_cells {
            row_el = row_el.child(el().grow(1.0).fill(hue(*cell).alpha(alpha)));
        }
        layer = layer.child(row_el);
    }
    let _ = t;
    Some(layer)
}

// Claude provider mark #D97757, in linear sRGB.
const CLAUDE: Color = Color {
    r: 0.693,
    g: 0.183,
    b: 0.098,
    a: 1.0,
};

/// Brand/status hues (provider marks, Pending, alerts).
pub(crate) fn hue(rgb: u32) -> Color {
    Color::srgb(rgb)
}

/// Twin-K logo (v1 brand mark, 120 viewBox, stroke 9).
static LOGO: Icon = Icon {
    name: "logo",
    view: 120.0,
    body: r#"<path d="M28 27V93M28 60L60 27M28 60L60 93M60 27V93M60 60L92 27M60 60L92 93" fill="none" stroke="currentColor" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) fn font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

/// v1 terminal face (`terminal/Terminal.tsx` at
/// 7d6028d): JetBrains Mono, not the Geist Mono code
/// face — weight 300 (bold runs 500), sized
/// 12 * 7 / 7.2 so a glyph advances one 7px cell
/// (advance 600/1000em, same as Geist Mono).
pub(crate) fn term_font() -> TextStyle {
    font(12.0 * 7.0 / 7.2, 300.0)
        .family(Family::Named("JetBrains Mono"))
        .lh(21.0)
}

pub(crate) const fn glyph(name: &'static str, body: &'static str) -> Icon {
    Icon {
        name,
        view: 24.0,
        body,
    }
}

macro_rules! glyphs {
    ($($name:ident = $body:literal;)*) => {$(
        static $name: Icon = glyph(stringify!($name), $body);
    )*};
}

// Icon-pack glyphs (24 viewBox): v1's set paints filled
// in colour with darker accents, not monochrome outline.
glyphs! {
    HOME = r##"<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><path d="M9.5 21v-6.5h5V21Z" fill="currentColor" fill-opacity="0.35"/>"##;
    TASKS = r##"<path d="m3.5 6 1.6 1.6L8 4.7M3.5 12l1.6 1.6L8 10.7M3.5 18l1.6 1.6L8 16.7" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.5 5.5H21M11.5 11.5H21M11.5 17.5H21" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"##;
    FEATHER = r#"<path d="M12.67 19a2 2 0 0 0 1.42-.59l6.15-6.15a6 6 0 0 0-8.49-8.49L5.6 9.92A2 2 0 0 0 5 11.34V18a1 1 0 0 0 1 1Z" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M16 8 2 22M17.5 15H9" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CALENDAR = r##"<rect x="3.5" y="5" width="17" height="15.5" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M3.5 10h17M8 3v4M16 3v4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M7 14h.01M12 14h.01M17 14h.01M7 17.5h.01M12 17.5h.01" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>"##;
    BRANCH = r#"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="18" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M6 8.1v7.8M18 15.9v-3.4a3.5 3.5 0 0 0-3.5-3.5H9" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHART = r##"<path d="M3.5 20.5h17" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><rect x="6" y="13" width="3.4" height="7" rx="1" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="10.8" y="8" width="3.4" height="12" rx="1" fill="none" stroke="currentColor" stroke-width="1.8"/><rect x="15.6" y="10.5" width="3.4" height="9.5" rx="1" fill="none" stroke="currentColor" stroke-width="1.8"/>"##;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>"#;
    GEAR = r##"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.7"/>"##;
    // Lucide panel-left/right are square (rect 3,3,18,18,
    // divider at 9/15): the 6b5042c refs paint the
    // titlebar panel glyphs 14x14 (toggle x1240-1253
    // y16-29, divider x1248), where the old 18x16 rect
    // painted 13x12 with half-pixel strokes.
    PANEL = r#"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M9 3v18" stroke="currentColor" stroke-width="2"/>"#;
    CHEV_D = r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SEARCH = r##"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="2.1"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"##;
    EYE = r#"<path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7-9.5-7-9.5-7Z" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="2.1"/>"#;
    TARGET = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="12" cy="12" r="4.5" fill="none" stroke="currentColor" stroke-width="1.9"/><circle cx="12" cy="12" r="1.2" fill="currentColor"/>"#;
    MAIL = r#"<rect x="3" y="5.5" width="18" height="13" rx="2" fill="currentColor" fill-opacity="0.85" stroke="currentColor" stroke-width="2.1"/><path d="m4 7 8 6 8-6" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // Lucide at-sign (v1 mentionJump).
    AT_SIGN = r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    BELL = r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 3h-15Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M10 21a2.2 2.2 0 0 0 4 0" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    // v1 machine icon is a monitor on a stand (6b5042c
    // sidebar refs), not a laptop wedge.
    LAPTOP = r##"<rect x="3" y="4" width="18" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 16v4M8.5 20.5h7" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"##;
    HISTORY = r#"<path d="M5 5v14" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/><path d="M19 5.5v13L9.5 12Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#;
    // v1 Line set artwork (62b5248 icons/artwork/line.ts,
    // stroke 1.75): check-check, filter-add, folder-01.
    CHECKS = r#"<path d="M2 13 L6.5 17.5 L16 7" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M11.5 16.5 L12.5 17.5 L22 7" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FILTER = r#"<path d="M3 6 H21" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M6.5 12 H17.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M9.5 18 H14.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#;
    FOLDER = r##"<path d="M3 7 A2 2 0 0 1 5 5 H9 L11 7 H19 A2 2 0 0 1 21 9 V18 A2 2 0 0 1 19 20 H5 A2 2 0 0 1 3 18 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"##;
    FOLDER_OPEN = r##"<path d="M5 20 A2 2 0 0 1 3 18 V7 A2 2 0 0 1 5 5 H9 L11 7 H17 A2 2 0 0 1 19 9 V11.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 20 L7.18 12.58 A1.5 1.5 0 0 1 8.62 11.5 L19.5 11.5 A1.5 1.5 0 0 1 20.93 13.42 L19.42 18.56 A2 2 0 0 1 17.5 20 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"##;
    LAYERS = r##"<path d="M12.67 2.84 L19.71 6.36 A1 1 0 0 1 19.71 8.14 L12.67 11.66 A1.5 1.5 0 0 1 11.33 11.66 L4.29 8.14 A1 1 0 0 1 4.29 6.36 L11.33 2.84 A1.5 1.5 0 0 1 12.67 2.84 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M2.5 11.75 L11.33 16.16 A1.5 1.5 0 0 0 12.67 16.16 L21.5 11.75" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M2.5 16.25 L11.33 20.66 A1.5 1.5 0 0 0 12.67 20.66 L21.5 16.25" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"##;
    ARCHIVE = r#"<rect x="3" y="4" width="18" height="5" rx="1" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M5 9v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9Z" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M10 13h4" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    PIN = r#"<path d="M14.5 3.5a2.8 2.8 0 0 1 4 4L13 13l-4-4Z" fill="currentColor" fill-opacity="0.55" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="m9.5 14.5-4.5 4.5M7 10l7 7" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    // v1 Line set: hourglass, network (coordinator),
    // chat-add-01 (new thread), octagon-x (failed).
    HOURGLASS = r#"<path d="M5 2.5 H19" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M5 21.5 H19" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M7 2.5 V6 C7 9 9.5 10.2 12 12 C14.5 13.8 17 15 17 18 V21.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M17 2.5 V6 C17 9 14.5 10.2 12 12 C9.5 13.8 7 15 7 18 V21.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ANTENNA = r#"<path d="M7.5 21.5 L12 9.5 L16.5 21.5 M9 17.5 H15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M13.25 7.5 A1.25 1.25 0 1 1 10.75 7.5 A1.25 1.25 0 1 1 13.25 7.5 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M8.54 5.5 A4 4 0 0 0 8.54 9.5 M15.46 5.5 A4 4 0 0 1 15.46 9.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M5.5 3.75 A7.5 7.5 0 0 0 5.5 11.25 M18.5 3.75 A7.5 7.5 0 0 1 18.5 11.25" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#;
    CHAT_PLUS = r#"<path d="M3 21 V5.5 A2 2 0 0 1 5 3.5 H19 A2 2 0 0 1 21 5.5 V15.5 A2 2 0 0 1 19 17.5 H6.5 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 7 V14" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M8.5 10.5 H15.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#;
    ALERT = r#"<path d="M7.76 3.51 A1.75 1.75 0 0 1 9 3 L15 3 A1.75 1.75 0 0 1 16.24 3.51 L20.49 7.76 A1.75 1.75 0 0 1 21 9 L21 15 A1.75 1.75 0 0 1 20.49 16.24 L16.24 20.49 A1.75 1.75 0 0 1 15 21 L9 21 A1.75 1.75 0 0 1 7.76 20.49 L3.51 16.24 A1.75 1.75 0 0 1 3 15 L3 9 A1.75 1.75 0 0 1 3.51 7.76 Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M9 9 L15 15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><path d="M15 9 L9 15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#;
    PLUS_CIRCLE = r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M12 8v8M8 12h8" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    DOTS = r#"<circle cx="5" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="19" cy="12" r="1.7" fill="currentColor"/>"#;
    SWAP = r#"<path d="M4 12h16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="M10 7 4 12l6 5M14 7l6 5-6 5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SPINNER = r#"<path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#;
    ARROW_UP = r#"<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_R = r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHAT = r#"<path d="M4 4h16a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H9l-5 4V5a1 1 0 0 1 1-1Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#;
    KEYBOARD = r#"<rect x="2.5" y="6" width="19" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M6 14h.01M18 14h.01M9 14h6" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    SHIELD = r#"<path d="M12 3l7 2.5V11c0 4.6-3 8.1-7 10-4-1.9-7-5.4-7-10V5.5Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="m9 11.5 2.2 2.2L15.5 9.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ARROW_L = r#"<path d="M19.5 12h-15M10 5.5 4.5 12l5.5 6.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ARROW_R = r#"<path d="M4 12h15.5M14 5.5l6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PANEL_R = r##"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M15 3v18" fill="none" stroke="currentColor" stroke-width="2"/>"##;
    WINDOW = r##"<rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M15 3v18" fill="none" stroke="currentColor" stroke-width="2"/>"##;
    MARK = r#"<path d="M12 2.5v19M2.5 12h19M4.8 7.2l14.4 9.6M19.2 7.2 4.8 16.8M7.2 4.8l9.6 14.4M16.8 4.8 7.2 19.2" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    STAR_O = r#"<path d="m12 3.5 2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.7-5.2 2.7 1-5.8L3.5 9.7l5.9-.9Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    BOLT = r#"<path d="M13 2.5 4.5 13.5H11L9.5 21.5 19 10h-6.5Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    SPARKLE = r#"<path d="M12 3l1.9 5.6L19.5 10l-5.6 1.9L12 17.5l-1.9-5.6L4.5 10l5.6-1.4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M19 16.5l.8 2.2 2.2.8-2.2.8L19 22.5l-.8-2.2-2.2-.8 2.2-.8Z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>"#;
    REFRESH = r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5V8h-4.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // Lucide download (v1 menu `N.download`).
    DOWNLOAD = r#"<path d="M12 3v12M6.5 10.5 12 16l5.5-5.5" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    X = r#"<path d="m6 6 12 12M18 6 6 18" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    HAND = r#"<path d="M8 12V5.5a1.5 1.5 0 0 1 3 0V11m0-6.5v-1a1.5 1.5 0 0 1 3 0V11m0-7.5a1.5 1.5 0 0 1 3 0V12m0-5.5a1.5 1.5 0 0 1 3 0V14a7 7 0 0 1-7 7h-1.6a7 7 0 0 1-5.8-3.2L3 13.6a1.6 1.6 0 0 1 2.7-1.7L8 14.5" fill="currentColor" fill-opacity="0.35" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHECK = r#"<path d="m4.5 12.5 5 5 10-11" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    LOCK_OPEN = r#"<rect x="4.5" y="10.5" width="15" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M8 10.5V7a4 4 0 0 1 7.8-1.2" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    // Closed padlock: composer Ask chip (04b022b ref
    // paints a shut lock, not the open shackle).
    LOCK = r#"<rect x="4.5" y="10.5" width="15" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M8 10.5V7a4 4 0 0 1 8 0v3.5" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="15.5" r="1.4" fill="currentColor"/>"#;
    CLOCK_Q = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.9"/><path d="M12 7v5l3.5 2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_U = r#"<path d="m5.5 14.5 6.5-6.5 6.5 6.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PENCIL_Q = r##"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"##;
    PAUSE_Q = r#"<path d="M9 5v14M15 5v14" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#;
    PLAY_Q = r#"<path d="M8 5.5v13l11-6.5Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/>"#;
    STEER_Q = r#"<path d="M5 19v-6a4 4 0 0 1 4-4h9" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><path d="m13.5 4.5 4.5 4.5-4.5 4.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    // Interaction modes (#111): v1 list-todo / bug-01.
    PLAN_MODE = r#"<path d="m3.5 6 1.8 1.8L9 4" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="M12.5 6.5H21M12.5 12H21M12.5 17.5H21" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/><path d="m3.5 11.5 1.8 1.8L9 9.5M3.5 17l1.8 1.8L9 15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
    DEBUG_MODE = r#"<path d="M8 8a4 4 0 0 1 8 0v7a4 4 0 0 1-8 0Z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M12 8v11M8 12H4.5M20 12h-3.5M8.5 6 5.5 3.5M15.5 6l3-2.5M8 17.5l-3.5 2M16 17.5l3.5 2" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Pinned,
    Failed,
    Pending,
    Running,
}

/// Words for the thread row's status glyph, in the glyph's
/// own precedence (v1 `sidebar/statusLabel.ts` at
/// 9f61367): pending, working, damaged, failed, unread,
/// pinned. A damaged thread names the damage instead of
/// the generic failure or archive state. An idle read
/// thread has no status to name. Rune `El` has no
/// separate a11y description/tooltip, so the words ride
/// the row label after the title (v1 keeps the name as
/// title only — named deviation, docs/v1-f568c48-delta.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReadState {
    Read,
    Unread,
}

fn thread_status_label(
    status: Status,
    read: ReadState,
    problem: Option<daemon::ThreadProblem>,
) -> Option<&'static str> {
    match status {
        Status::Pending => Some("Pending approval"),
        Status::Running => Some("Working"),
        _ if problem.is_some() => problem.map(daemon::ThreadProblem::label),
        Status::Failed => Some("Failed"),
        Status::Pinned | Status::Idle if read == ReadState::Unread => Some("Unread"),
        Status::Pinned => Some("Pinned"),
        Status::Idle => None,
    }
}

/// Attention rank (v1 `threadAttention.ts`
/// `attentionKind` at 7d6028d): blocked/pending first,
/// then failed, then unread (done). Children, subagents,
/// archived and settled threads never ask; a snoozed
/// thread claims nothing until it wakes, except blocked,
/// which the daemon wakes it for; a failed claim expires
/// four hours after `updated_at` (an unreadable stamp
/// keeps the claim). A dismissal (the `last_seq` the
/// reader waved the thread off at) lifts a blocked or
/// failed claim until newer events pass it; a done
/// claim is cleared by reading, never by dismissal
/// (v1 `attentionKind` tail).
pub(crate) fn attention_rank(th: &Thread, now: i64, dismissed: Option<i64>) -> Option<u8> {
    if th.settled || th.archived || th.subagent || th.parent_thread_id.is_some() {
        return None;
    }
    let rank = match th.status {
        Status::Pending => 0,
        Status::Failed => 1,
        Status::Idle | Status::Pinned if th.unread => 2,
        Status::Idle | Status::Pinned | Status::Running => return None,
    };
    if rank != 0 && th.snoozed {
        return None;
    }
    if rank == 1
        && let Some(at) = rest::rfc3339_secs(&th.updated_at)
        && now >= at + 4 * 3600
    {
        return None;
    }
    if rank != 2 && dismissed.is_some_and(|at| th.last_seq <= at) {
        return None;
    }
    Some(rank)
}

/// Bell dot ink (v1 `NotificationBell` `KIND_DOT`):
/// yellow waiting, red failed, blue finished.
fn attention_dot(rank: u8, t: Tokens) -> Color {
    match (rank, t.dark) {
        (0, true) => hue(0x00FF_DF20).alpha(0.9),
        (0, false) => hue(0x00F0_B100),
        (1, true) => hue(0x00FF_6467).alpha(0.9),
        (1, false) => hue(0x00FB_2C36),
        (_, true) => hue(0x0051_A2FF).alpha(0.9),
        (_, false) => hue(0x002B_7FFF),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Thread {
    id: String,
    title: String,
    status: Status,
    /// Marked unread locally (v1 read-state signal; selecting
    /// the thread clears it, palette Mark unread sets it).
    unread: bool,
    /// Pinned (wire `pinned`, v1 togglePin): the truth
    /// behind the pin glyph/filter; `Status::Pinned`
    /// remains only as the seeded row's status word.
    pinned: bool,
    /// Settled into Older/Settled (daemon `older_at`, or the
    /// palette Settle command before its RPC settles).
    settled: bool,
    /// Snoozed (daemon `snoozed_until`/`snoozed_indefinitely`,
    /// or the palette snooze before its RPC settles, #1490).
    snoozed: bool,
    /// Wake deadline (wire `snoozed_until`, or the
    /// optimistic menu/dialog pick); wake label +
    /// Snoozed order (v1 `wakeLabel`/`compareSnoozed`).
    snoozed_until: Option<String>,
    /// Snoozed with no deadline (wire
    /// `snoozed_indefinitely`).
    snoozed_indefinitely: bool,
    /// Folder the thread works in (wire `cwd`); Copy
    /// reference names it.
    cwd: String,
    /// Model the thread runs (wire `model`); Copy
    /// reference's agent line.
    model: String,
    /// Owning machine (sidebar machine filter); `None` =
    /// local. Client-side federation tag from
    /// `daemon::ThreadRow`, never a wire field (v1 Thread
    /// has no `machine_id`; docs/machines-rpc.md).
    machine_id: Option<String>,
    /// Own project on its machine when merged under
    /// another row (v1 `ownProjectId`); routing key.
    own_project_id: Option<String>,
    /// Own project name when it differs from the row's
    /// (v1 `ownProjectName`).
    own_project_name: Option<String>,
    /// Owning machine unreachable, cached copy (v1
    /// `offline`).
    machine_offline: bool,
    /// Unsent composer draft for this thread (v1
    /// `composerDrafts[thread:<id>]`): stashed when the
    /// selection leaves, restored when it returns; the
    /// selected thread's live draft is `State::draft`.
    /// Paints the pencil marker (fc51519).
    draft: String,
    /// Worktree branch when the thread runs in its own
    /// git worktree (wire `worktree.branch`); paints the
    /// fork marker (fc51519).
    worktree_branch: Option<String>,
    /// Worktree folder (wire `worktree.path`), `Some`
    /// whenever a worktree is recorded; the sidebar's
    /// group-by-worktree cluster key (a29d4c6 #267).
    worktree_path: Option<String>,
    /// Last update (wire `updated_at`, ISO); the Activity
    /// row's relative timestamp. Empty for seed rows.
    updated_at: String,
    /// Harness kind (wire `provider.kind`); names the agent
    /// in waiting toasts. Empty for seed rows.
    provider_kind: String,
    /// Interaction mode index (#111, wire
    /// `interaction_mode`); seed rows are Default.
    interaction: usize,
    /// Durable damage state (wire `problem`, v1
    /// 9f61367); the row names it Damaged and the open
    /// thread shows the problem row, no composer.
    problem: Option<daemon::ThreadProblem>,
    /// Archived (wire status); archived rows hide from
    /// the lists today, kept so the problem body can
    /// pick its archived wording when one is shown.
    archived: bool,
    /// "Compare 1 of 3" for a live model-comparison run
    /// (#1888); runs share one title. `None` otherwise.
    compare_label: Option<String>,
    /// Parent thread (wire `parent_thread_id`); the
    /// open-parent shortcut's target for subagents.
    parent_thread_id: Option<String>,
    /// Native subagent child (wire `subagent`).
    subagent: bool,
    /// Last event sequence (wire `last_seq`); an
    /// attention dismissal covers claims up to it, newer
    /// events bring the claim back (v1
    /// `attentionDismissals`). 0 for seed rows.
    last_seq: i64,
    /// Group thread (wire `members` snapshot present);
    /// only group threads raise mention reminders (v1
    /// `mentionReminderFromEvent`).
    group_members: bool,
    /// Person's own labels (wire `tags`, #307); the
    /// sidebar Tag filter reads them. Empty for seed rows.
    tags: Vec<String>,
}

impl Thread {
    /// Unsent-draft marker state: the live composer draft
    /// on the selected thread, the stashed draft elsewhere.
    fn has_draft(&self, live: Option<&str>) -> bool {
        !live.unwrap_or(&self.draft).trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Project {
    /// Daemon project id; empty for seed rows.
    id: String,
    name: String,
    /// Project folder; empty for seed/free-chat rows.
    path: String,
    threads: Vec<Thread>,
    archived: bool,
    /// Disclosure state (v1 project card collapse).
    collapsed: bool,
    /// Settled disclosure open (#1509; settled threads hide
    /// behind it in the Projects view).
    settled_open: bool,
    /// Group of repositories (v1 group project).
    group: bool,
    /// Machines with a checkout here (sidebar machine
    /// filter): `None` = free chat, `Some([])` = none
    /// recorded (local only). From
    /// `daemon::ProjectRow`; client-side federation data,
    /// not a wire field (docs/machines-rpc.md).
    checkout_machines: Option<Vec<String>>,
    /// Space this project belongs to (wire `space_id`);
    /// `None` for seed/free-chat rows and daemons without
    /// spaces. The space filter reads it (v1 `inSpace`).
    space_id: Option<String>,
}

#[derive(Debug, Clone, Copy)]
struct SeedThread {
    title: &'static str,
    status: Status,
}

#[derive(Debug, Clone, Copy)]
struct SeedProject {
    name: &'static str,
    threads: &'static [SeedThread],
    archived: bool,
}

const fn thread(title: &'static str, status: Status) -> SeedThread {
    SeedThread { title, status }
}

impl From<&SeedThread> for Thread {
    fn from(seed: &SeedThread) -> Self {
        Self {
            id: String::new(),
            title: seed.title.to_owned(),
            status: seed.status,
            unread: false,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            cwd: String::new(),
            model: String::new(),
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            draft: String::new(),
            worktree_branch: None,
            worktree_path: None,
            // Fakedaemon seed stamp (xtask seed.rs): old
            // enough that the failed row's attention claim
            // has expired, like the v1 refs' bare bell in
            // scenes with no pending row. Equal on every
            // seed row, so palette order stays sidebar
            // order.
            updated_at: SEED_UPDATED.to_owned(),
            provider_kind: String::new(),
            interaction: 0,
            problem: None,
            archived: false,
            compare_label: None,
            parent_thread_id: None,
            subagent: false,
            last_seq: 0,
            pinned: seed.status == Status::Pinned,
            group_members: false,
            tags: Vec::new(),
        }
    }
}

/// Seed rows' `updated_at`, the fakedaemon stamp.
const SEED_UPDATED: &str = "2026-12-09T12:00:00Z";

/// Audit §7.2 seed: 3 projects, 8 project threads + 2 recents.
const SEED_PROJECTS: &[SeedProject] = &[
    SeedProject {
        name: "Alpha Service",
        archived: true,
        threads: &[
            thread("Investigate p99 latency", Status::Pinned),
            thread(
                "Add retry backoff to the payment webhook handler and cover it with tests",
                Status::Idle,
            ),
            thread("Fix the flaky checkout test", Status::Idle),
        ],
    },
    SeedProject {
        name: "Beta Mobile",
        archived: false,
        threads: &[
            thread("Turn that will fail without a provider", Status::Failed),
            thread("Offline queue for uploads", Status::Idle),
            thread("Crash on rotation in the photo picker", Status::Idle),
        ],
    },
    SeedProject {
        name: "Gamma Experiments With A Long Project Name",
        archived: false,
        threads: &[
            thread("Spike: on-device summarization", Status::Idle),
            thread("Prototype the new onboarding flow", Status::Idle),
        ],
    },
];

const SEED_RECENTS: &[SeedThread] = &[
    thread("Brainstorm names for the release", Status::Idle),
    thread("Quick question about lifetimes", Status::Idle),
];

/// Flat thread index of the seeded selection.
const SELECTED: usize = 2;

/// Seeded picker rail agents, v1 reference order (Favorites
/// sits above); the live rail is `providers.list` order.
const AGENTS: [&str; 8] = [
    "Codex",
    "Claude Code",
    "OpenCode",
    "pi",
    "Oh My Pi",
    "Cursor",
    "Antigravity",
    "Grok Build",
];

/// Seeded Codex catalog from the v1 model-picker reference.
/// Other agents show Agent default until providers.list wiring.
const CODEX_MODELS: [(&str, &str); 6] = [
    ("GPT-6.1-Sol", "Latest workhorse model for coding"),
    (
        "GPT-6-Astra",
        "Frontier intelligence for the most demanding work",
    ),
    ("GPT-6-Sol", "Previous generation workhorse model"),
    ("GPT-6-Luna", "Fast and affordable model for everyday tasks"),
    ("GPT-5.6-Sol", "Older generation workhorse model"),
    (
        "GPT-5.6-Terra",
        "Older balanced model for straightforward tasks",
    ),
];

/// Effort slider steps (6 dots in the v1 reference).
const EFFORTS: [&str; 6] = ["Low", "Medium", "High", "XHigh", "Ultra", "Max"];

/// Permission modes: chip label, menu label, menu description
/// (v1 PermissionPicker MODES).
const PERMISSION_MODES: [(&str, &str, &str); 4] = [
    (
        "Ask",
        "Ask for approval",
        "Always ask before editing files or running commands",
    ),
    (
        "Approve edits",
        "Approve edits",
        "Edit files freely, ask before running commands",
    ),
    (
        "Approve for me",
        "Approve for me",
        "Only ask for actions detected as potentially unsafe",
    ),
    (
        "Full access",
        "Full access",
        "Unrestricted access to the internet and any file on your computer",
    ),
];

/// Harness kinds behind the seeded rail, same order
/// (v1 `ProviderKind` / `PROVIDER_DISPLAY_NAME`).
const AGENT_KINDS: [&str; 8] = [
    "codex",
    "claude-code",
    "opencode",
    "pi",
    "omp",
    "cursor",
    "antigravity",
    "grok-build",
];

/// Permission mode wire words behind PERMISSION_MODES
/// (v1 `PermissionMode`).
const PERMISSION_WIRE: [&str; 4] = ["supervised", "accept-edits", "auto", "full-access"];

/// Interaction modes (#111): chip/menu label + menu
/// description (v1 `InteractionPicker` INTERACTION_MODES).
const INTERACTION_MODES: [(&str, &str); 3] = [
    ("Default", "Work as usual, within the permission mode"),
    (
        "Plan",
        "Inspect and propose a plan; edits and mutating commands are refused",
    ),
    (
        "Debug",
        "Reproduce first, fix the smallest root cause, verify the original symptom",
    ),
];

/// Interaction mode wire words behind INTERACTION_MODES
/// (v1 `InteractionMode`); absent reads as `default`.
const INTERACTION_WIRE: [&str; 3] = ["default", "plan", "debug"];

/// Index for a wire word; unknown/absent is Default, never
/// a guessed Plan/Debug.
fn interaction_index(wire: &str) -> usize {
    INTERACTION_WIRE
        .iter()
        .position(|word| *word == wire.trim())
        .unwrap_or(0)
}

/// v1 `interaction_mode_changed` fold (#111): the daemon
/// approved-plan flip. A Plan thread leaves Plan only for
/// this server-issued reason, never an ordinary toggle;
/// any other reason/current mode leaves the pick alone.
/// Returns the mode index to adopt, if any.
fn plan_approved_flip(current: usize, mode: &str, reason: &str) -> Option<usize> {
    (reason == "plan_approved" && current == 1).then(|| interaction_index(mode))
}

/// Glyph for an interaction mode (v1 message / list-todo /
/// bug-01).
fn interaction_glyph(mode: usize) -> &'static Icon {
    match mode {
        1 => &PLAN_MODE,
        2 => &DEBUG_MODE,
        _ => &CHAT,
    }
}

/// Rail length: live catalog when it answered, else seeded.
pub(crate) fn agent_count(s: &State) -> usize {
    if s.catalog.is_empty() {
        AGENTS.len()
    } else {
        s.catalog.len()
    }
}

/// Rail display name for an agent index.
pub(crate) fn agent_name(s: &State, agent: usize) -> &str {
    if s.catalog.is_empty() {
        AGENTS.get(agent).copied().unwrap_or("Agent")
    } else {
        s.catalog
            .get(agent)
            .map_or("Agent", |row| row.display_name.as_str())
    }
}

/// Harness kind for an agent index (send target).
pub(crate) fn agent_kind(s: &State, agent: usize) -> &str {
    if s.catalog.is_empty() {
        AGENT_KINDS.get(agent).copied().unwrap_or("claude-code")
    } else {
        s.catalog
            .get(agent)
            .map_or("claude-code", |row| row.kind.as_str())
    }
}

/// Account instance for an agent: first configured, else the
/// CLI account (`default`, v1 `ProviderInstance`).
pub(crate) fn agent_instance(s: &State, agent: usize) -> String {
    s.catalog
        .get(agent)
        .and_then(|row| row.instances.first())
        .cloned()
        .unwrap_or_else(|| "default".to_owned())
}

/// One picker model row: selector, display name, description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModelChoice {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) desc: String,
    pub(crate) efforts: Vec<String>,
    pub(crate) default_effort: Option<String>,
    pub(crate) is_default: bool,
}

/// Models for an agent: live catalog rows, else the seeded
/// Codex reference catalog (other seeded agents: none).
pub(crate) fn models_for(s: &State, agent: usize) -> Vec<ModelChoice> {
    if let Some(row) = s.catalog.get(agent) {
        return row
            .models
            .iter()
            .map(|m| ModelChoice {
                id: m.id.clone(),
                name: m.display_name.clone(),
                desc: m.description.clone(),
                efforts: if m.efforts.is_empty() {
                    row.supported_efforts.clone()
                } else {
                    m.efforts.clone()
                },
                default_effort: m.default_effort.clone(),
                is_default: m.is_default,
            })
            .collect();
    }
    if s.catalog.is_empty() && agent == 0 {
        return CODEX_MODELS
            .iter()
            .enumerate()
            .map(|(i, (name, desc))| ModelChoice {
                id: (*name).to_owned(),
                name: (*name).to_owned(),
                desc: (*desc).to_owned(),
                efforts: EFFORTS.iter().map(|e| e.to_lowercase()).collect(),
                default_effort: None,
                is_default: i == 0,
            })
            .collect();
    }
    Vec::new()
}

/// Effort display label for a wire value (`xhigh` = XHigh).
pub(crate) fn effort_label(wire: &str) -> String {
    match wire {
        "xhigh" => "XHigh".to_owned(),
        other => {
            let mut chars = other.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        }
    }
}

/// Quote chips held by the open thread's draft
/// (v1: a chip belongs to its thread's composer).
fn current_quotes(s: &State) -> Vec<&quote::TerminalQuote> {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() {
        return Vec::new();
    }
    s.quotes
        .iter()
        .filter(|quote| quote.thread_id == thread_id)
        .collect()
}

/// Send gate: not busy (send or model/permission switch —
/// a send racing a switch could land on the old target),
/// every attachment uploaded, and a non-empty draft, a
/// ready attachment, or a staged quote chip.
fn can_send(s: &State) -> bool {
    // A Pal with no chosen model runs on the computer
    // default (9f61367): no model gate on send.
    current_problem(s).is_none()
        && s.secret_queue.is_empty()
        && !s.send_busy
        && !s.target_busy
        && s.attachments
            .iter()
            .all(|a| matches!(a.state, AttachState::Ready { .. }))
        && (!s.draft.text.trim().is_empty()
            || !s.attachments.is_empty()
            || !current_quotes(s).is_empty())
}

/// Nothing to stash/send: no text, attachments, or
/// quote chips on the open thread (v1 `empty`).
fn composer_empty(s: &State) -> bool {
    s.draft.text.trim().is_empty() && s.attachments.is_empty() && current_quotes(s).is_empty()
}

/// Save the stash after a change and name the
/// outcome (v1 `publish` persists on add/remove).
/// Seeded scenes and tests hold no client and
/// write nothing; a failed write is named, never
/// pretended stuck.
fn persist_stashes(s: &mut State, ok: &str) {
    s.rest.notice = Some(ok.to_owned());
    if s.client.is_some()
        && let Err(reason) = s.stashes.save()
    {
        s.rest.notice = Some(format!("{ok}, but the stash could not be saved: {reason}"));
    }
}

/// Stash the current draft and clear the composer
/// (v1 `stashCurrent`, ⌘⇧S): text, attachments and
/// quote chips ride the entry; leaving chips behind
/// would strand them on the next draft. False when
/// there is nothing to stash, an upload is in
/// flight, or the stash is full — each named, never
/// silently dropped.
pub(crate) fn stash_current(s: &mut State) -> bool {
    // A held key is never written anywhere, the
    // stash included, until the person chooses.
    if !s.secret_queue.is_empty() {
        s.rest.notice = Some(secret_held_line(s.secret_queue.len()).to_owned());
        return false;
    }
    if composer_empty(s) {
        s.rest.notice = Some("Nothing to stash yet".to_owned());
        return false;
    }
    if s.attachments
        .iter()
        .any(|a| matches!(a.state, AttachState::Uploading))
    {
        s.rest.notice = Some("Wait for attachments to finish uploading, then stash".to_owned());
        return false;
    }
    let thread_id = current_thread_id(s);
    let quotes: Vec<quote::TerminalQuote> = s
        .quotes
        .iter()
        .filter(|quote| quote.thread_id == thread_id && !thread_id.is_empty())
        .cloned()
        .collect();
    let entry = stash::StashEntry {
        id: s.next_stash_key,
        at: daemon::rfc3339_utc(daemon::now_unix()),
        text: s.draft.text.clone(),
        attachments: s
            .attachments
            .iter()
            .map(|a| match &a.state {
                AttachState::Ready {
                    asset_id,
                    media_type,
                    size,
                } => stash::StashedAttachment {
                    name: a.name.clone(),
                    image: a.image,
                    asset_id: asset_id.clone(),
                    media_type: media_type.clone(),
                    size: *size,
                    borrowed: a.borrowed,
                },
                // Failed uploads ride as name-only and
                // restore as failed chips, never faked
                // ready.
                _ => stash::StashedAttachment {
                    name: a.name.clone(),
                    image: a.image,
                    asset_id: String::new(),
                    media_type: media_type_for(&a.name).to_owned(),
                    size: 0,
                    borrowed: a.borrowed,
                },
            })
            .collect(),
        quotes,
        thread_id: (!thread_id.is_empty()).then_some(thread_id.clone()),
    };
    if !s.stashes.add(entry) {
        s.send_error = Some(
            "The stash is full (100 prompts). Restore or delete one, then stash again.".to_owned(),
        );
        return false;
    }
    s.next_stash_key += 1;
    s.stash_deleted = None;
    // Stashing ends any queued edit (v1
    // `stashCurrent`): the words now live in the
    // stash, not in an in-place edit.
    s.features.queued_editing = None;
    s.draft = TextEdit::default();
    s.attachments.clear();
    s.quotes.retain(|quote| quote.thread_id != thread_id);
    if s.quote_editing.is_some() {
        s.quote_editing = None;
    }
    persist_stashes(s, "Prompt stashed");
    true
}

/// Load a queued follow-up for editing (v1
/// `editQueuedItem`): a draft in the way is stashed
/// first so nothing is overwritten, attachment parts
/// seed borrowed chips, and submitting saves back in
/// place. Edit again on the row already being edited
/// (incl. a remembered edit restored after a restart)
/// never reloads the queued copy over the saved text.
pub(crate) fn edit_queued(s: &mut State, id: &str, message: &str) {
    if s.features
        .queued_editing
        .as_ref()
        .is_some_and(|edit| edit.id == id)
    {
        s.rest.notice =
            Some("Already editing this follow-up: Enter saves it in place, Esc cancels".to_owned());
        return;
    }
    // Parse before stashing: a row that cannot
    // round-trip refuses with the draft untouched.
    let Some(draft) = features::queued_draft(message) else {
        s.features.queue_error =
            Some("This follow-up carries parts that cannot be edited here yet.".to_owned());
        return;
    };
    if !composer_empty(s) && !stash_current(s) {
        return;
    }
    s.recall = recall::Recall::default();
    s.draft = TextEdit::new(&draft.text);
    s.attachments = draft
        .attachments
        .into_iter()
        .map(|seed| {
            let key = s.next_attach_key;
            s.next_attach_key += 1;
            Attachment {
                key,
                image: seed.media_type.starts_with("image/"),
                name: seed.name,
                state: AttachState::Ready {
                    asset_id: seed.asset_id,
                    media_type: seed.media_type,
                    size: seed.size,
                },
                borrowed: true,
            }
        })
        .collect();
    s.features.queued_editing = Some(drafts::queued_edit_ref(id, message));
    s.send_error = None;
    s.rest.notice =
        Some("Editing queued follow-up: Enter saves it in place, Esc cancels".to_owned());
}

/// Restore a stash entry; it leaves the stash (v1
/// `restoreStash`). A draft in the way is stashed
/// first, so nothing is lost. A quote tied to
/// another conversation keeps its prompt stashed:
/// dropping the chip to restore the rest would lose
/// it silently.
fn restore_stash(s: &mut State, id: u64) {
    let Some(entry) = s.stashes.get(id).cloned() else {
        return;
    };
    if !entry.fits_thread(&current_thread_id(s)) {
        s.rest.notice =
            Some("That prompt has a quote for another conversation. Restore it there.".to_owned());
        return;
    }
    if !composer_empty(s) && !stash_current(s) {
        return;
    }
    let Some(entry) = s.stashes.remove(id) else {
        return;
    };
    s.stash_open = false;
    s.draft = TextEdit::new(&entry.text);
    s.attachments = entry
        .attachments
        .iter()
        .map(|a| {
            let key = s.next_attach_key;
            s.next_attach_key += 1;
            Attachment {
                key,
                name: a.name.clone(),
                image: a.image,
                state: if a.asset_id.is_empty() {
                    AttachState::Failed("Attachment upload failed.".to_owned())
                } else {
                    AttachState::Ready {
                        asset_id: a.asset_id.clone(),
                        media_type: a.media_type.clone(),
                        size: a.size,
                    }
                },
                borrowed: a.borrowed,
            }
        })
        .collect();
    s.quotes.extend(entry.quotes);
    s.stash_deleted = None;
    persist_stashes(s, "Stashed prompt restored");
}

/// Stashed-prompts tray above the pill (v1
/// `stash-list`): newest first, preview line,
/// Restore + delete per entry. Hidden while closed
/// or empty, like v1's PanelPresence gate.
fn stash_tray(s: &State, t: Tokens) -> El {
    if !s.stash_open || (s.stashes.is_empty() && s.stash_deleted.is_none()) {
        return el().size(0.0, 0.0);
    }
    let mut tray = col()
        .key("stash-list")
        .w_full()
        .padding(7.0)
        .mb(8.0)
        .radius(14.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .pl(4.0)
                .pr(2.0)
                .h(28.0)
                .child(label("Stashed prompts", 13.0, 500.0, t.text))
                .child(label(
                    &format!("{} of 100", s.stashes.len()),
                    12.0,
                    400.0,
                    t.dim(0.45),
                ))
                .child(el().grow(1.0))
                .child(
                    el().key("stash-close")
                        .role("button")
                        .label("Close stashed prompts")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            s.stash_open = false;
                            s.stash_deleted = None;
                        })
                        .child(label("\u{00d7}", 14.0, 400.0, t.dim(0.62))),
                ),
        );
    if s.stash_deleted.is_some() {
        tray = tray.child(
            row()
                .key("stash-deleted")
                .items_center()
                .gap(8.0)
                .min_h(34.0)
                .pl(4.0)
                .pr(2.0)
                .child(
                    label("Draft discarded", 13.0, 400.0, t.dim(0.62))
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                )
                .child(
                    el().key("stash-undo-delete")
                        .role("button")
                        .label("Undo")
                        .h(26.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| {
                            if s.stashes.len() >= stash::STASH_LIMIT {
                                s.rest.notice = Some(
                                    "The stash is full (100 prompts). Restore or delete one first."
                                        .to_owned(),
                                );
                            } else if let Some((at, gone)) = s.stash_deleted.take()
                                && s.stashes.insert_at(at, gone)
                            {
                                persist_stashes(s, "Draft restored to the stash");
                            }
                        })
                        .child(label("Undo", 13.0, 500.0, t.text)),
                )
                .child(
                    el().key("stash-deleted-dismiss")
                        .role("button")
                        .label("Dismiss")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| {
                            s.stash_deleted = None;
                            if s.stashes.is_empty() {
                                s.stash_open = false;
                            }
                        })
                        .child(label("\u{00d7}", 14.0, 400.0, t.dim(0.62))),
                ),
        );
    }
    for entry in s.stashes.list() {
        let id = entry.id;
        let meta = if entry.attachments.is_empty() {
            entry.at.clone()
        } else {
            format!(
                "{} \u{00b7} {} attachment{}",
                entry.at,
                entry.attachments.len(),
                if entry.attachments.len() == 1 {
                    ""
                } else {
                    "s"
                }
            )
        };
        tray = tray.child(
            row()
                .key(format!("stash-entry-{id}"))
                .items_center()
                .gap(8.0)
                .min_h(34.0)
                .pl(4.0)
                .pr(2.0)
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(
                            label(&stash::stash_preview(entry), 13.0, 400.0, t.text)
                                .shrink()
                                .truncate(),
                        )
                        .child(label(&meta, 11.0, 400.0, t.dim(0.45)).shrink().truncate()),
                )
                .child(
                    el().key(format!("stash-restore-{id}"))
                        .role("button")
                        .label("Restore")
                        .h(26.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| restore_stash(s, id))
                        .child(label("Restore", 13.0, 500.0, t.text)),
                )
                .child(
                    el().key(format!("stash-delete-{id}"))
                        .role("button")
                        .label("Delete stashed prompt")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(move |s: &mut State| {
                            if let Some(at) = s.stashes.position(id)
                                && let Some(gone) = s.stashes.remove(id)
                            {
                                s.stash_deleted = Some((at, gone));
                            }
                            persist_stashes(s, "Draft discarded");
                        })
                        .child(label("\u{00d7}", 14.0, 400.0, t.dim(0.62))),
                ),
        );
    }
    tray
}

/// The composer thread's turn is running (v1 `running`):
/// a follow-up queues or steers instead of sending.
fn composer_running(s: &State) -> bool {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() {
        return false;
    }
    // Pal threads are filtered out of the lists, so
    // their running state reads the list feed +
    // streaming transcript + a send still starting.
    if current_pal(s).is_some() {
        return s.pals_ui.running_threads.contains(&thread_id)
            || s.pals_ui.waiting_threads.contains(&thread_id)
            || s.send_busy
            || s.transcript
                .last()
                .is_some_and(|turn| turn.running && !turn.end);
    }
    s.thread_at(s.selected)
        .is_some_and(|th| th.status == Status::Running && th.id == thread_id)
}

/// Delivery for a composer send (v1 Composer submit):
/// idle sends; running queues by default, steers only
/// when picked and the agent takes steers. The pick
/// resets to Queue on another thread (v1 draftKey).
/// Picked delivery mode (v1 `DeliveryMode`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeliveryPick {
    Queue,
    Steer,
}

fn composer_delivery(
    s: &mut State,
    thread_id: &str,
    steer_once: Option<DeliveryPick>,
) -> daemon::Delivery {
    if s.delivery_thread != thread_id {
        s.delivery_thread = thread_id.to_owned();
        s.delivery_steer = false;
    }
    // v1 `effectiveSteer`: the picked mode, overridden
    // to steer for one send by the ⌘↵ chord, and never
    // without steering support or in Pal chat.
    if thread_id.is_empty() || !composer_running(s) {
        daemon::Delivery::Send
    } else if current_pal(s).is_none()
        && (steer_once == Some(DeliveryPick::Steer) || s.delivery_steer)
        && features::can_steer(agent_kind(s, s.agent))
    {
        daemon::Delivery::Steer
    } else {
        daemon::Delivery::Queue
    }
}

/// Pick Queue/Steer from the delivery menu (v1
/// `onModeChange`): the pick belongs to this thread
/// and Enter follows it until changed; the menu
/// closes on the pick.
fn pick_delivery(s: &mut State, pick: DeliveryPick) {
    s.delivery_thread = current_thread_id(s);
    s.delivery_steer = pick == DeliveryPick::Steer;
    s.delivery_menu_open = false;
}

/// ⌘↵ / Ctrl+Enter in the composer (v1
/// `isAdvanceKey`): while a turn runs it steers this
/// one send without changing the picked mode, even
/// with a completion menu open. Idle it is
/// send-and-advance in v1; the advance half (move to
/// the next thread after the send settles) is not
/// ported yet, so idle the chord sends in place —
/// named delta, docs/comp-r52.md. A held secret is
/// never sent by habit: the chord is not claimed
/// while one is held (v1 keeps it as text first).
/// True = key consumed.
fn send_chord(s: &mut State) -> bool {
    if !s.secret_queue.is_empty() {
        return false;
    }
    s.delivery_menu_open = false;
    send_with(s, Some(DeliveryPick::Steer));
    true
}

/// Plain Escape stops the running turn (v1 #735
/// `composer/escapeStop.ts`), only when nothing
/// nearer claims the press: no dialog, palette,
/// settings, find, terminal focus, composer menu,
/// secret catch, queued edit, or approval card.
/// While stopping, Escape is consumed with no
/// second interrupt (v1 `stopping` action).
pub(crate) fn escape_stops_turn(s: &State) -> bool {
    s.rest.page == rest::Page::Home
        && s.rest.dialog.is_none()
        && !s.rest.palette_open
        && !s.settings.open
        && !s.rest.find_open
        && !s.rest.term_focused
        && !s.picker_open
        && !s.perm_open
        && !s.interaction_open
        && !s.add_menu_open
        && !s.delivery_menu_open
        && skill_menu(s).is_none()
        && s.secret_queue.is_empty()
        && s.features.queued_editing.is_none()
        && !(s.settings.requests_open && !s.settings.requests.is_empty())
        && composer_running(s)
}

/// ↑/↓ prompt recall in the composer (v1
/// `recallStep`): plain arrows only, never while
/// a secret is held or a queued follow-up is
/// being edited (v1 gates both), and only in a
/// real thread — the new-chat composer has no
/// history to walk. True = key consumed; false
/// leaves the caret move to the field. History
/// freezes at the first ↑ from the open
/// transcript's sent prompts; a send still in
/// flight joins only once the transcript refolds
/// it (v1 appends pending sends — named delta,
/// src/recall.rs).
fn recall_step(s: &mut State, dir: recall::Dir) -> bool {
    let thread_id = current_thread_id(s);
    // Nearer arrow claims win (palette/sessions/
    // settings select own ↑/↓ at the root; menus
    // and dialogs sit over the composer): recall
    // only on the plain home composer surface.
    if thread_id.is_empty()
        || !s.secret_queue.is_empty()
        || s.features.queued_editing.is_some()
        || s.rest.page != rest::Page::Home
        || s.rest.dialog.is_some()
        || s.rest.palette_open
        || s.rest.find_open
        || s.sessions.open
        || s.settings.open
        || s.picker_open
        || s.perm_open
        || s.interaction_open
        || s.add_menu_open
    {
        return false;
    }
    let current = s.draft.text.clone();
    let step = if dir == recall::Dir::Up {
        let transcript = &s.transcript;
        s.recall.up(&thread_id, &current, || {
            recall::history(
                transcript
                    .iter()
                    .map(|turn| (turn.id.clone(), turn.prompt.clone())),
            )
        })
    } else {
        s.recall.down(&thread_id, &current)
    };
    match step {
        recall::Step::Show(text) | recall::Step::Restore(text) => {
            s.draft = TextEdit::new(&text);
            true
        }
        recall::Step::Stay => true,
        recall::Step::None => false,
    }
}

/// Where the skill list comes from (v1
/// `listMachine`/`listProject`/`provider`): the
/// thread's machine and own project, else the
/// new-chat draft's project on this machine; a
/// free chat lists under the free-chat id.
struct SkillContext {
    key: String,
    machine: Option<String>,
    project_id: String,
    provider: String,
    instance: String,
}

fn skill_context(s: &State) -> SkillContext {
    let thread_id = current_thread_id(s);
    let mut machine = None;
    let mut project_id = None;
    let mut provider = None;
    if !thread_id.is_empty() {
        for project in &s.projects {
            if let Some(th) = project.threads.iter().find(|th| th.id == thread_id) {
                machine = th.machine_id.clone();
                project_id = th
                    .own_project_id
                    .clone()
                    .filter(|id| !id.is_empty())
                    .or_else(|| (!project.id.is_empty()).then(|| project.id.clone()));
                provider = (!th.provider_kind.is_empty()).then(|| th.provider_kind.clone());
                break;
            }
        }
        if provider.is_none()
            && let Some(th) = s.recents.iter().find(|th| th.id == thread_id)
        {
            machine = th.machine_id.clone();
            project_id = th.own_project_id.clone().filter(|id| !id.is_empty());
            provider = (!th.provider_kind.is_empty()).then(|| th.provider_kind.clone());
        }
    } else {
        project_id = s.draft_project.clone();
    }
    let project_id = project_id.unwrap_or_else(|| daemon::FREE_CHAT_PROJECT_ID.to_owned());
    let provider = provider.unwrap_or_else(|| agent_kind(s, s.agent).to_owned());
    let instance = s
        .instance
        .clone()
        .unwrap_or_else(|| agent_instance(s, s.agent));
    let key = format!(
        "{}:{project_id}:{provider}:{instance}",
        machine.as_deref().unwrap_or_default()
    );
    SkillContext {
        key,
        machine,
        project_id,
        provider,
        instance,
    }
}

/// The open skill list, if the draft's caret
/// stands in a `$`/`/` trigger on the plain
/// composer surface (v1 `open`): trigger, rows
/// (empty while the catalog loads or nothing
/// matches), highlighted row, loading flag.
fn skill_menu(s: &State) -> Option<(skill_text::Trigger, Vec<skill_text::Skill>, usize, bool)> {
    if s.rest.page != rest::Page::Home
        || s.rest.dialog.is_some()
        || s.rest.palette_open
        || s.rest.find_open
        || s.sessions.open
        || s.settings.open
        || s.picker_open
        || s.perm_open
        || s.interaction_open
        || s.add_menu_open
        || s.delivery_menu_open
        || s.pals_ui.open_group.is_some()
        || current_problem(s).is_some()
    {
        return None;
    }
    let trigger = skill_text::trigger_at(&s.draft.text, s.draft.focus)?;
    if s.skills.dismissed.as_deref() == Some(trigger.menu_key().as_str()) {
        return None;
    }
    let context = skill_context(s);
    let loading = s.skills.catalog_key != context.key;
    let rows = if loading {
        Vec::new()
    } else {
        skill_text::rows(&s.skills.catalog, &trigger)
    };
    let sig = format!(
        "{}:{}",
        trigger.menu_key(),
        rows.iter()
            .map(|row| row.path.as_str())
            .collect::<Vec<_>>()
            .join("|")
    );
    let index = s.skills.index(&sig, rows.len());
    Some((trigger, rows, index, loading))
}

/// Queue a `skills.list` for the open trigger's
/// context when the held catalog answers for
/// another chat (v1 catalog effect); called
/// from poll, seeded scenes never fetch (no
/// client, and no seeded draft triggers).
fn skill_list_tick(s: &mut State) {
    if s.client.is_none() || skill_menu(s).is_none() {
        return;
    }
    let context = skill_context(s);
    if s.skills.catalog_key == context.key
        || s.skills.loading_key.as_deref() == Some(context.key.as_str())
    {
        return;
    }
    s.skills.loading_key = Some(context.key.clone());
    s.skills.outbox.push(skill_text::Call::List {
        key: context.key,
        machine: context.machine,
        project_id: context.project_id,
        provider: context.provider,
        instance: context.instance,
    });
}

/// Pick a skill row (v1 `pick` skill arm): the
/// trigger gives way to the `$name` token plus
/// its trailing space, which whitespace after
/// the caret stands in for and closing
/// punctuation hugs (v1 `replace`).
fn pick_skill(s: &mut State, trigger: &skill_text::Trigger, skill: &skill_text::Skill) {
    let caret = s.draft.focus.min(s.draft.text.len());
    let mut token = format!("${} ", skill.name);
    let mut end = caret;
    match s.draft.text[caret..].chars().next() {
        Some(ch) if ch.is_whitespace() => {
            end = caret + ch.len_utf8();
            token = format!("${}{ch}", skill.name);
        }
        Some(ch) if "，。．、；：？！｡､)]}）］｝】」』》〉〕〗〙〛｠".contains(ch) =>
        {
            token = format!("${}", skill.name);
        }
        _ => {}
    }
    s.draft.set_selection(trigger.start, end);
    s.draft.insert(&token);
}

/// Shift+Enter on a skill row (v1
/// `insertSkillText`, #857): read the body
/// through `skills.read` on the chat's
/// machine; the settle replaces the typed
/// trigger, or refuses with a plain notice.
fn insert_skill_text(s: &mut State, trigger: &skill_text::Trigger, skill: &skill_text::Skill) {
    if s.skills.inserting.is_some() {
        return;
    }
    if s.client.is_none() {
        s.rest.notice = Some(format!(
            "Couldn't insert {}: its computer is offline.",
            skill.name
        ));
        return;
    }
    let caret = s.draft.focus.min(s.draft.text.len());
    let typed = s.draft.text[trigger.start..caret].to_owned();
    let context = skill_context(s);
    s.skills.inserting = Some(skill.path.clone());
    s.skills.outbox.push(skill_text::Call::Read {
        machine: context.machine,
        project_id: context.project_id,
        provider: context.provider,
        instance: context.instance,
        name: skill.name.clone(),
        path: skill.path.clone(),
        start: trigger.start,
        typed,
    });
}

/// Keys the composer editor forwards while the
/// skill list is up (v1 `onKey` skill arms):
/// ↑/↓ move, Enter/Tab pick, Shift+Enter
/// inserts as text, Escape dismisses that
/// trigger. True = consumed; an empty list
/// claims only Escape, so Enter still sends.
fn skill_menu_key(s: &mut State, ev: &KeyEvent) -> bool {
    let Some((trigger, rows, index, _loading)) = skill_menu(s) else {
        return false;
    };
    if ev.key == Key::Escape && !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt {
        s.skills.dismissed = Some(trigger.menu_key());
        return true;
    }
    if rows.is_empty() {
        return false;
    }
    let plain = !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt && !ev.mods.shift;
    match ev.key {
        Key::Down | Key::Up if plain => {
            let step = if ev.key == Key::Down {
                1
            } else {
                rows.len() - 1
            };
            let sig = format!(
                "{}:{}",
                trigger.menu_key(),
                rows.iter()
                    .map(|row| row.path.as_str())
                    .collect::<Vec<_>>()
                    .join("|")
            );
            s.skills.sel_sig = sig;
            s.skills.sel_index = (index + step) % rows.len();
            true
        }
        Key::Enter | Key::Tab if plain => {
            pick_skill(s, &trigger, &rows[index]);
            true
        }
        Key::Enter if ev.mods.shift && !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt => {
            insert_skill_text(s, &trigger, &rows[index]);
            true
        }
        _ => false,
    }
}

/// Selected thread id, when the selection is a live row.
fn selected_thread_id(s: &State) -> String {
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .nth(s.selected)
        .map_or_else(String::new, |t| t.id.clone())
}

/// Composer send: `threads.send` into the open/selected
/// thread, else `threads.create` (free chat from the new-chat
/// surface). Busy until the daemon settles it; the draft and
/// chips clear only on success, an error keeps both and
/// names itself. No client = not sent, said plainly.
/// The Pal whose conversation is open (v1
/// `usePalForThread`): canonical or side thread.
fn current_pal(s: &State) -> Option<&pals_ui::Pal> {
    if s.new_chat || s.pals_ui.open_group.is_some() {
        return None;
    }
    s.pals_ui.pal_for_thread(&current_thread_id(s))
}

/// Pal desk strip for the open Pal chat, hidden
/// behind a blocking request (v1 ThreadPage
/// `pal && !blocking`).
pub(crate) fn pal_desk(s: &State, t: Tokens) -> Option<El> {
    if s.settings.requests_open && !s.settings.requests.is_empty() {
        return None;
    }
    let pal = current_pal(s)?;
    pals_ui::desk_strip(&s.pals_ui, pal, t)
}

/// Live mark for the open Pal: list-feed running/
/// waiting plus this transcript's streaming turn and
/// pending requests (v1 `usePalMark`).
fn pal_mark_live(s: &State, pal: &pals_ui::Pal) -> pals_ui::Mark {
    let base = s.pals_ui.mark_of(pal);
    let waiting = base == pals_ui::Mark::Waiting
        || (s.settings.requests_open && !s.settings.requests.is_empty());
    let working = base == pals_ui::Mark::Working
        || s.transcript
            .last()
            .is_some_and(|turn| turn.running && !turn.end);
    pal.effective_mark(pals_ui::LiveState {
        waiting,
        working,
        unread: false,
    })
}

/// Smart status line for the floating chip / hero.
fn pal_smart_status(s: &State, pal: &pals_ui::Pal) -> Option<String> {
    let mark = pal_mark_live(s, pal);
    let tool = s
        .transcript
        .last()
        .and_then(|turn| turn.tools.iter().rev().find(|tool| !tool.complete))
        .map_or("", |tool| tool.name.as_str());
    // Phrase advances every few seconds of poll ticks
    // while working (v1 3.5s activity tick).
    let tick = s.events_seen / 8;
    pals_ui::smart_status(pal, mark, tool, tick)
}

/// Thread the composer acts on: empty on the new-chat
/// surface and for seeded rows (no daemon id), else the
/// open/selected live thread.
fn current_thread_id(s: &State) -> String {
    if s.new_chat {
        String::new()
    } else if s.open_thread.is_empty() {
        selected_thread_id(s)
    } else {
        s.open_thread.clone()
    }
}

/// Send one viewer fetch to the daemon client; a
/// missing client settles the viewer as a transport
/// failure at once (v1 status 0), never a spinner
/// that never ends.
pub(crate) fn send_image_fetch(s: &mut State, fetch: image_viewer::Fetch) {
    let sent = s.client.as_ref().is_some_and(|client| {
        client
            .commands
            .send(daemon::Command::ImageFetch(Box::new(fetch.clone())))
            .is_ok()
    });
    if !sent
        && let Some(viewer) = &mut s.image_viewer
        && viewer.wants(&fetch)
    {
        drop(viewer.settle(Err(0)));
    }
}

/// Open the read-image viewer for one member row
/// (v1 file-chip press): the open thread's machine
/// serves it; seeded rows carry no daemon thread,
/// so they never open.
pub(crate) fn open_image_read(s: &mut State, read: transcript::ImageRead) {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() {
        return;
    }
    let machine = s
        .projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .find(|th| th.id == thread_id)
        .and_then(|th| th.machine_id.clone());
    let (viewer, fetch) = image_viewer::Viewer::open(&read, thread_id, machine);
    s.image_viewer = Some(viewer);
    if let Some(fetch) = fetch {
        send_image_fetch(s, fetch);
    }
}

/// The open thread's durable damage state, when the
/// daemon marked it (v1 `threadHasProblem` over the
/// listed row: the list is the daemon's current word).
/// Returns the problem plus its archived flag, which
/// picks the problem-row wording.
fn current_problem(s: &State) -> Option<(daemon::ThreadProblem, bool)> {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() {
        return None;
    }
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .find(|th| th.id == thread_id)
        .and_then(|th| th.problem.map(|problem| (problem, th.archived)))
}

/// Answer the front request; a declined question's typed
/// answer returns to this thread's composer, merged after
/// the existing draft without duplicating lines, with its
/// attachments back as chips once (v1 2919c24). When the
/// composer shows another thread, the draft stays saved
/// restore-pending for the notice instead.
fn answer_request(s: &mut State, i: usize) {
    let Some(ret) = s.settings.answer(i) else {
        return;
    };
    if ret.thread_id.is_empty() || ret.thread_id == current_thread_id(s) {
        apply_declined_return(s, &ret.lines, &ret.attachments);
        s.settings.clear_question_draft(&ret.key);
    } else {
        s.settings.mark_question_draft_restore_pending(&ret.key);
    }
}

/// Restore-pending notice action: same merge as decline.
fn restore_pending_draft(s: &mut State, key: &str) {
    let Some(draft) = s
        .settings
        .question_drafts
        .iter()
        .find(|draft| draft.key == key)
        .cloned()
    else {
        return;
    };
    let lines = settings::draft_restore_lines(&draft);
    let attachments = settings::draft_restore_attachments(&draft);
    apply_declined_return(s, &lines, &attachments);
    s.settings.clear_question_draft(key);
}

fn apply_declined_return(
    s: &mut State,
    lines: &[String],
    attachments: &[settings::QuestionDraftAttachment],
) {
    let merged = settings::merge_restore_text(&s.draft.text, lines);
    if merged != s.draft.text {
        s.draft = TextEdit::new(&merged);
    }
    for item in attachments {
        if let Some(asset_id) = &item.asset_id {
            let held = s.attachments.iter().any(|att| {
                matches!(&att.state, AttachState::Ready { asset_id: held, .. } if held == asset_id)
            });
            if held {
                continue;
            }
            let key = s.next_attach_key;
            s.next_attach_key += 1;
            let media_type = media_type_for(&item.name).to_owned();
            s.attachments.push(Attachment {
                key,
                name: item.name.clone(),
                image: item.kind == "image" || media_type.starts_with("image/"),
                state: AttachState::Ready {
                    asset_id: asset_id.clone(),
                    media_type,
                    size: 0,
                },
                borrowed: false,
            });
        } else if let Some(path) = &item.path {
            if s.attachments.iter().any(|att| att.name == item.name) {
                continue;
            }
            attach_paths(s, &[std::path::PathBuf::from(path)]);
        }
    }
}

fn send(s: &mut State) {
    send_with(s, None);
}

/// Composer submit; `steer_once` is the ⌘↵ override
/// (v1 `submit('steer')` while running).
fn send_with(s: &mut State, steer_once: Option<DeliveryPick>) {
    // A caught key must not go out by habit (v1:
    // send disabled while held, Enter opens the
    // name form instead).
    if !s.secret_queue.is_empty() {
        s.send_error = Some(secret_held_line(s.secret_queue.len()).to_owned());
        return;
    }
    // A skill's instructions still on their way
    // into the draft (#857): sending now would
    // leave them out (v1 submit feedback).
    if s.skills.inserting.is_some() {
        s.send_error =
            Some("The skill text is still loading. Send once it is in the draft.".to_owned());
        return;
    }
    // Slash commands first (v1): `/btw` asks a side question
    // that never reaches the agent or transcript; `/goal`
    // edits/sets the thread's persistent goal. Neither is a
    // message send.
    if s.features.queued_editing.is_none()
        && let Some(question) = features::parse_aside(&s.draft.text)
    {
        let thread_id = current_thread_id(s);
        if thread_id.is_empty() {
            s.send_error =
                Some("Open a thread first — /btw asks about its conversation.".to_owned());
            return;
        }
        if question.is_empty() {
            s.send_error = Some("Type a question after /btw.".to_owned());
            return;
        }
        s.features.ask_aside(&thread_id, question);
        s.draft = TextEdit::default();
        s.send_error = None;
        return;
    }
    if let Some(command) = features::parse_goal_command(&s.draft.text) {
        let thread_id = current_thread_id(s);
        if thread_id.is_empty() {
            s.send_error = Some("Open a thread first — a goal belongs to a thread.".to_owned());
            return;
        }
        match command {
            features::GoalCommand::Edit => open_goal_editor(s, &thread_id, None),
            features::GoalCommand::Set(text) => {
                if text.chars().count() > features::MAX_GOAL_CHARS {
                    s.send_error = Some(format!(
                        "Goal is {} characters; the limit is {}. Shorten it to save.",
                        text.chars().count(),
                        features::MAX_GOAL_CHARS
                    ));
                    return;
                }
                if s.features.goal_thread == thread_id && s.features.goal_loaded {
                    // Revision known: save directly (v1
                    // slash-goal), busy until the settle.
                    s.features.goal_busy = true;
                    s.features.outbox.push(features::Call::GoalSet {
                        thread_id,
                        text,
                        paused: None,
                        expected_revision: s.features.goal.as_ref().map_or(0, |g| g.revision),
                    });
                } else {
                    // Revision unknown: the editor loads it
                    // first, seeded with the typed goal.
                    open_goal_editor(s, &thread_id, Some(text));
                }
            }
        }
        s.draft = TextEdit::default();
        s.send_error = None;
        return;
    }
    if let Some(edit) = s.features.queued_editing.clone() {
        // Editing a queued follow-up saves in place
        // (v1 `queue.update` over `buildParts`),
        // keeping its queue position: quote chips
        // lead the words, ready attachments ride as
        // parts, an attachment-only edit still saves.
        // An upload still in flight (or failed) holds
        // the save, as v1's `canSend` gate does —
        // saving would silently drop the chip.
        if composer_empty(s)
            || s.attachments
                .iter()
                .any(|a| !matches!(a.state, AttachState::Ready { .. }))
        {
            return;
        }
        let thread_id = current_thread_id(s);
        let quoted = quote::serialize_all(&current_quotes(s));
        let draft = s.draft.text.trim();
        let text = match (quoted.is_empty(), draft.is_empty()) {
            (true, _) => draft.to_owned(),
            (false, true) => quoted,
            (false, false) => format!("{quoted}\n\n{draft}"),
        };
        let mut parts: Vec<serde_json::Value> = Vec::new();
        if !text.is_empty() {
            parts.push(serde_json::json!({ "type": "text", "text": text }));
        }
        for attachment in &s.attachments {
            if let AttachState::Ready {
                asset_id,
                media_type,
                size,
            } = &attachment.state
            {
                parts.push(serde_json::json!({
                    "type": "attachment",
                    "asset_id": asset_id,
                    "name": attachment.name,
                    "media_type": media_type,
                    "size": size,
                }));
            }
        }
        s.features.outbox.push(features::Call::QueueUpdate {
            thread_id: thread_id.clone(),
            id: edit.id,
            message: serde_json::json!({ "parts": parts }).to_string(),
        });
        s.features.queued_editing = None;
        s.draft = TextEdit::default();
        s.attachments.clear();
        s.quotes.retain(|quote| quote.thread_id != thread_id);
        if s.quote_editing.is_some() {
            s.quote_editing = None;
        }
        s.send_error = None;
        s.rest.notice = Some("Queued follow-up updated".to_owned());
        return;
    }
    if !can_send(s) {
        return;
    }
    let thread_id = current_thread_id(s);
    // Running turn: Queue by default (`queue.add`), Steer
    // only when picked (#249/#1587); idle/new sends.
    let delivery = composer_delivery(s, &thread_id, steer_once);
    // A steer names the running turn from the transcript
    // tail (v1 runningTurnId): if it ended in flight the
    // daemon refuses and the send queues in line.
    let expected_turn_id = (delivery == daemon::Delivery::Steer)
        .then(|| {
            s.transcript
                .iter()
                .rev()
                .find(|turn| !turn.end && !turn.turn_id.is_empty())
                .map(|turn| turn.turn_id.clone())
        })
        .flatten();
    s.send_seq += 1;
    let send_seq = s.send_seq;
    // #111: a new chat starts in the picked mode;
    // Default omits the field (absent = default, and
    // an older daemon sees no unknown field). Inside
    // a thread the mode already persisted via
    // `threads.update`, so no per-turn override rides.
    let interaction_mode = (thread_id.is_empty() && s.interaction > 0)
        .then(|| INTERACTION_WIRE[s.interaction].to_owned());
    let req = daemon::SendRequest {
        thread_id: (!thread_id.is_empty()).then_some(thread_id.clone()),
        // Project-scoped new chat (v1 draft project):
        // only a create carries it, never a follow-up.
        project_id: thread_id
            .is_empty()
            .then(|| s.draft_project.clone())
            .flatten(),
        provider_kind: agent_kind(s, s.agent).to_owned(),
        provider_instance: s
            .instance
            .clone()
            .unwrap_or_else(|| agent_instance(s, s.agent)),
        model: s.model_id.clone(),
        effort: s.effort.clone(),
        permission_mode: Some(PERMISSION_WIRE[s.permission].to_owned()),
        interaction_mode,
        // Quote chips serialize ahead of the user's
        // words (v1 `quoteParts`).
        text: {
            let quoted = quote::serialize_all(&current_quotes(s));
            let draft = s.draft.text.trim();
            match (quoted.is_empty(), draft.is_empty()) {
                (true, _) => draft.to_owned(),
                (false, true) => quoted,
                (false, false) => format!("{quoted}\n\n{draft}"),
            }
        },
        attachments: s
            .attachments
            .iter()
            .filter_map(|a| match &a.state {
                AttachState::Ready {
                    asset_id,
                    media_type,
                    size,
                } => Some(daemon::AttachmentPart {
                    asset_id: asset_id.clone(),
                    name: a.name.clone(),
                    media_type: media_type.clone(),
                    size: *size,
                }),
                AttachState::Uploading | AttachState::Failed(_) => None,
            })
            .collect(),
        delivery,
        message_id: format!(
            "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
            u32::try_from(daemon::now_unix()).unwrap_or(0),
            u16::try_from(send_seq >> 16).unwrap_or(0),
            u16::try_from(send_seq & 0xfff).unwrap_or(0),
            u16::try_from(s.events_seen & 0xfff).unwrap_or(0),
            (u64::try_from(daemon::now_unix()).unwrap_or(0) << 16) | (send_seq & 0xffff),
        ),
        expected_turn_id,
    };
    let Some(client) = &s.client else {
        s.send_error = Some("Not connected to kokod — message not sent.".to_owned());
        return;
    };
    if client
        .commands
        .send(daemon::Command::Send(Box::new(req)))
        .is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        s.send_error = Some("Daemon client stopped — message not sent.".to_owned());
        return;
    }
    s.send_busy = true;
    s.send_error = None;
    s.send_text = s.draft.text.trim().to_owned();
    s.send_keys = s.attachments.iter().map(|a| a.key).collect();
    s.send_quote_ids = current_quotes(s).iter().map(|quote| quote.id).collect();
}

/// Opens the goal editor for a thread (v1 GoalDialog):
/// seeded from the folded goal when known, else
/// `threads.goal.get` loads it (save waits for the load).
fn open_goal_editor(s: &mut State, thread_id: &str, seed: Option<String>) {
    let f = &mut s.features;
    f.goal_open = true;
    f.goal_error = None;
    f.goal_busy = false;
    if f.goal_thread == thread_id && f.goal_loaded {
        f.goal_draft = TextEdit::new(
            seed.as_deref()
                .unwrap_or_else(|| f.goal.as_ref().map_or("", |g| g.text.as_str())),
        );
    } else {
        f.goal_loaded = false;
        f.goal_draft = TextEdit::new(seed.as_deref().unwrap_or(""));
        f.outbox.push(features::Call::GoalGet {
            thread_id: thread_id.to_owned(),
        });
    }
}

/// Opens a shareable prompt link (v1 openPromptLink):
/// prefill a new-thread draft, never send; the named
/// project/provider/model are honoured when they exist
/// here, permission/branch/worktree never change.
/// Paint an announcement's notice pill; post its OS
/// notification only while the window is unfocused (v1
/// `announce`: toast always, system notification when not
/// looking). The master `notifications` gate already ran
/// in `features::apply` for followed pulls.
fn announce_notice(s: &mut State, announce: notify::Announce) {
    if announce.posts() && !s.window_focused {
        notify::post(&announce);
    }
    s.rest.notice = Some(announce.notice);
}

/// Flat index + title + provider of a known top-level thread.
fn known_thread(s: &State, thread_id: &str) -> Option<(usize, String, String)> {
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .enumerate()
        .find(|(_, th)| th.id == thread_id && !th.id.is_empty())
        .map(|(i, th)| (i, th.title.clone(), th.provider_kind.clone()))
}

/// Harness short name for waiting lines (v1 `agentName`,
/// capitalised): "Claude", "Codex", …
fn toast_agent(provider_kind: &str) -> String {
    let name = match provider_kind {
        "claude-code" => "Claude",
        "" => "The agent",
        other => features::provider_name(other),
    };
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "The agent".into(),
    }
}

/// Reader is looking at this thread (v1 isViewing, minus
/// window visibility, which Rune does not signal here).
fn viewing_thread(s: &State, thread_id: &str) -> bool {
    !s.new_chat
        && s.rest.page == rest::Page::Home
        && !s.settings.open
        && !s.settings.schedules_open
        && known_thread(s, thread_id)
            .is_some_and(|(i, _, _)| i == s.selected || s.rest.panes.contains(&i))
}

/// Sync the terminal votes with the daemon (v1
/// `voteVisibility` on open/change + activity link
/// gate): feature-gated, deduped per connection in
/// `crate::terminal`, re-sent after reconnect.
fn sync_terminal_votes(s: &mut State) {
    if s.conn != daemon::Conn::Connected {
        return;
    }
    let features = &s.features.local_features;
    let visibility = features.iter().any(|f| f == "terminal.visibility.v1");
    let activity = features.iter().any(|f| f == "terminals.activity.v1");
    s.rest.term.vote_visibility(s.window_visible, visibility);
    s.rest.term.set_activity(true, activity);
}

/// Deliver queued terminal notices (v1 `deliver`):
/// the marker already settled in `crate::terminal`;
/// only the announcement is gated by the terminal
/// notifications setting. OS post while unfocused,
/// in-app toast with an Open terminal action either
/// way (v1 posts both when unfocused).
fn deliver_terminal_notices(s: &mut State) {
    if s.rest.term.notices.is_empty() {
        return;
    }
    let notices = std::mem::take(&mut s.rest.term.notices);
    if !s.settings.terminal_notifications {
        return;
    }
    for notice in notices {
        s.term_notice_seq += 1;
        let seq = s.term_notice_seq;
        if !s.window_focused {
            notify::post(&notify::Announce {
                notice: String::new(),
                id: format!("terminal:{}:{seq}", notice.terminal_id),
                title: notice.title.clone(),
                body: notice.body.clone(),
                group: format!("terminal:{}", notice.terminal_id),
            });
        }
        s.toasts.show_terminal(&notice, seq);
    }
}

/// Open a terminal tab by id (toast action / OS
/// click, v1 `focus`): its thread, pane open, tab
/// selected (which clears its marker).
fn open_terminal_by_id(s: &mut State, terminal_id: &str) {
    let thread_id = s
        .rest
        .term
        .sessions
        .iter()
        .find(|session| session.info.id == terminal_id)
        .and_then(|session| session.info.thread_id.clone());
    if let Some(thread_id) = thread_id {
        open_thread_by_id(s, &thread_id);
    }
    s.rest.terminal_open = true;
    if let Some(at) = s
        .rest
        .term
        .sessions
        .iter()
        .position(|session| session.info.id == terminal_id)
    {
        s.rest.term.select(at);
    }
}

/// Deliver one agent announcement (v1 `deliver`): OS post
/// only while unfocused, in-app toast unless the thread is
/// already on screen, nothing while viewing it focused.
fn deliver_agent(s: &mut State, delivery: agent_toasts::Delivery) {
    let Some((_, title, _)) = known_thread(s, &delivery.thread_id) else {
        return;
    };
    let enabled = s.settings.doc.is_none() || s.settings.notifications;
    if !delivery.kind.allowed(agent_toasts::Prefs {
        enabled,
        needs_you_only: s.settings.notifications_needs_you_only,
    }) {
        return;
    }
    let viewing = viewing_thread(s, &delivery.thread_id);
    if viewing && s.window_focused {
        return;
    }
    let title = if title.trim().is_empty() {
        "Thread".to_owned()
    } else {
        title
    };
    if !s.window_focused {
        notify::post(&notify::Announce {
            notice: String::new(),
            id: format!("agent:{}:{}", delivery.thread_id, delivery.seq),
            title: title.clone(),
            body: delivery.body.clone(),
            group: delivery.thread_id.clone(),
        });
    }
    // On screen but unfocused: the OS post said it; a toast
    // would only sit on the page being read (v1).
    if !viewing {
        s.toasts.show(&delivery, title);
    }
}

/// Open a thread by daemon id (toast action / OS click).
fn open_thread_by_id(s: &mut State, thread_id: &str) {
    if let Some((idx, _, _)) = known_thread(s, thread_id) {
        s.select_thread(idx);
        if s.toasts.viewed(thread_id) {
            notify::dismiss_group(thread_id);
        }
    }
}

/// Settle a Pals shell effect: refusal/failure paints
/// the notice; `pals.open` opens the canonical thread
/// (composer follows `open_thread`, Sessions pattern).
fn pals_effect(s: &mut State, effect: pals_ui::Effect, tx: Option<&mut Tx>) {
    match effect {
        pals_ui::Effect::Notice(words) => s.rest.notice = Some(words),
        pals_ui::Effect::ImportPal { machine_id } => {
            // v1 `useImportPal`: pick a `.kokopal`, then
            // inspect it for the selected computer.
            match tx {
                Some(tx) => {
                    let options = rune::FileDialogOptions {
                        title: "Import".into(),
                        ..Default::default()
                    }
                    .filter("Pal package", &["kokopal"]);
                    tx.open_files(options, move |s: &mut State, result, _| match result {
                        Ok(Some(files)) => {
                            if let Some(path) = files.first()
                                && let Some(effect) =
                                    s.pals_ui.inspect_package_file(path, machine_id)
                            {
                                pals_effect(s, effect, None);
                            }
                        }
                        Ok(None) => {}
                        Err(err) => {
                            s.rest.notice = Some(format!("File picker failed: {err}"));
                        }
                    });
                }
                None => {
                    s.rest.notice = Some(
                        "The file picker is not available here — a Pal was not imported."
                            .to_owned(),
                    );
                }
            }
        }
        pals_ui::Effect::AttachGroupFiles => {
            // v1 `attach`: pick files (prompt
            // "Attach"), then upload each in order.
            match tx {
                Some(tx) => {
                    let options = rune::FileDialogOptions {
                        title: "Attach".into(),
                        ..Default::default()
                    };
                    tx.open_files(options, |s: &mut State, result, _| match result {
                        Ok(Some(files)) => begin_group_attach(s, files),
                        Ok(None) => {}
                        Err(err) => {
                            s.pals_ui.group_error = Some(format!("File picker failed: {err}"));
                        }
                    });
                }
                None => {
                    s.pals_ui.group_error = Some(
                        "The file picker is not available here \u{2014} no file was attached."
                            .to_owned(),
                    );
                }
            }
        }
        pals_ui::Effect::OpenRemoteThread {
            machine_id,
            pal_id,
            thread_id: _,
        } => {
            // The Pal opened on its computer; its
            // conversation paint is the multi-machine
            // chat lane. Select that computer and name
            // it — never paint a local thread for it.
            s.pals_ui.selected_computer = Some(machine_id.clone());
            let computer = s
                .pals_ui
                .remotes
                .iter()
                .find(|remote| remote.machine_id == machine_id)
                .map_or_else(|| machine_id.clone(), |remote| remote.name.clone());
            let pal = s
                .pals_ui
                .remotes
                .iter()
                .find(|remote| remote.machine_id == machine_id)
                .and_then(|remote| remote.pals.as_deref())
                .and_then(|pals| pals.iter().find(|pal| pal.id == pal_id))
                .map_or_else(
                    || "This Pal".to_owned(),
                    |pal| pal.display_name().to_owned(),
                );
            s.rest.notice = Some(format!(
                "{pal} is open on {computer}. Its conversation lives there — \
                 remote Pal chat isn't in this build yet."
            ));
        }
        pals_ui::Effect::OpenGroup { .. } => {
            // v1 `openGroup`: home page, settings closed;
            // the group chat stage paints from
            // `pals_ui.open_group` + its held timeline.
            s.record_nav();
            s.rest.page = rest::Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
        }
        pals_ui::Effect::OpenGroupSettings { .. } => {
            // v1 `openGroup(id, 'settings')`: home page,
            // settings closed, group settings sheet up
            // (seeded in pals_ui).
            s.record_nav();
            s.rest.page = rest::Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
        }
        pals_ui::Effect::OpenThreadChatApps { pal_id, thread_id } => {
            // v1 onboarding finish: open the Pal, then
            // its settings drawer on Chat apps.
            pals_effect(
                s,
                pals_ui::Effect::OpenThread {
                    pal_id: pal_id.clone(),
                    thread_id,
                },
                None,
            );
            pals_effect(s, pals_ui::Effect::OpenSettings(pal_id), None);
            if let Some(drawer) = &mut s.pals_settings {
                drawer.page = pals_settings::Page::ChatApps;
            }
            if let Some(drawer) = &mut s.pals_settings
                && let Some(read) = drawer.channels_read()
            {
                s.pals_ui.queue(read);
            }
        }
        pals_ui::Effect::OpenSettings(pal_id) => {
            if let Some(pal) = s
                .pals_ui
                .details
                .iter()
                .find(|pal| pal.id == pal_id)
                .cloned()
            {
                let mut drawer = pals_settings::Drawer::open(&pal);
                // Model page opens on the Pal's agent row.
                if let Some(kind) = pal
                    .profile
                    .capabilities
                    .model
                    .provider
                    .as_ref()
                    .map(|provider| provider.kind.clone())
                    && let Some(agent) =
                        (0..agent_count(s)).find(|agent| agent_kind(s, *agent) == kind)
                {
                    drawer.set_model_agent(agent);
                }
                s.pals_settings = Some(Box::new(drawer));
                for call in s.settings.memory.open_pal(&pal_id) {
                    s.settings.queue_call(settings::Call::Memory(call));
                }
            }
        }
        pals_ui::Effect::OpenDeskThread { thread_id } => {
            // v1 `openThread` on a desk row: the child
            // opens as an ordinary conversation; it is
            // in no sidebar list, so a refresh must not
            // yank it away (`request_open` desk guard).
            if !s.new_chat {
                let leaving = current_thread_id(s);
                if let Some(pal) = s
                    .pals_ui
                    .pals
                    .iter_mut()
                    .find(|pal| pal.owns_thread(&leaving))
                {
                    pal.draft = std::mem::take(&mut s.draft.text);
                }
            }
            s.draft = TextEdit::default();
            s.record_nav();
            s.rest.page = rest::Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
            s.pals_ui.close_group();
            s.pals_ui.selected_pal = None;
            s.pals_ui.actions_open = false;
            if thread_id != s.open_thread {
                s.open_thread = thread_id.clone();
                s.pending_open = Some(thread_id);
                s.transcript.clear();
            }
        }
        pals_ui::Effect::OpenThread { pal_id, thread_id } => {
            // Pal threads live outside the ordinary lists
            // (v1 `palThreadIds`): open by id, history
            // loads through the same transcript path, and
            // a list refresh must not yank it away.
            if current_pal(s).is_some_and(|pal| pal.id == pal_id)
                && s.open_thread == thread_id
                && !s.new_chat
            {
                s.rest.page = rest::Page::Home;
                return;
            }
            // Per-thread drafts: stash the leaving
            // thread's, restore this Pal's.
            if !s.new_chat {
                let leaving = current_thread_id(s);
                if let Some(pal) = s
                    .pals_ui
                    .pals
                    .iter_mut()
                    .find(|pal| pal.owns_thread(&leaving))
                {
                    pal.draft = std::mem::take(&mut s.draft.text);
                } else {
                    let draft = std::mem::take(&mut s.draft.text);
                    if let Some(th) = s.thread_at_mut(s.selected) {
                        th.draft = draft;
                    }
                }
            }
            s.draft = TextEdit::new(
                s.pals_ui
                    .pals
                    .iter()
                    .find(|pal| pal.id == pal_id)
                    .map_or_else(String::new, |pal| pal.draft.clone()),
            );
            s.record_nav();
            s.rest.page = rest::Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
            s.pals_ui.close_group();
            s.pals_ui.actions_open = false;
            if thread_id != s.open_thread {
                s.open_thread = thread_id.clone();
                s.pending_open = Some(thread_id);
                s.transcript.clear();
            }
        }
    }
}

/// Settle one pals.* call into the shell + drawer:
/// the drawer settles its own calls (update/lifecycle/
/// delete/get), the shell folds lists/cards, and a
/// list answer adopts into an open drawer (v1 store).
fn pals_settle(
    s: &mut State,
    action: &pals_rpc::PalAction,
    result: Result<serde_json::Value, String>,
) {
    // The detail pane's chat-apps list (v1 channels
    // feed): fold before the shell/drawer settle.
    if matches!(action, pals_rpc::PalAction::ChannelsList { .. }) {
        let folded = match &result {
            Ok(value) => match action.parse_outcome(value) {
                Ok(pals_rpc::PalOutcome::Channels(channels)) => Ok(channels),
                Ok(_) => Err("The daemon did not list chat apps.".to_owned()),
                Err(reason) => Err(reason),
            },
            Err(reason) => Err(reason.clone()),
        };
        s.pals_detail.apply_channels(folded);
    }
    let drawer_wants = s
        .pals_settings
        .as_ref()
        .is_some_and(|drawer| drawer.wants(action));
    if let Some(effect) = s.pals_ui.apply(action, result.clone())
        && !drawer_wants
    {
        pals_effect(s, effect, None);
    }
    if matches!(action, pals_rpc::PalAction::List)
        && let Some(drawer) = &mut s.pals_settings
        && let Some(pal) = s
            .pals_ui
            .details
            .iter()
            .find(|pal| drawer.is_pal(&pal.id))
            .cloned()
    {
        drawer.adopt(&pal);
    }
    if drawer_wants && let Some(drawer) = &mut s.pals_settings {
        let (follow, settled) = drawer.apply(action, result);
        for action in follow {
            s.pals_ui.queue(action);
        }
        match settled {
            pals_settings::Settled::None => {}
            pals_settings::Settled::Notice(words) => s.rest.notice = Some(words),
            pals_settings::Settled::Close => {
                s.pals_settings = None;
                s.pals_ui.queue(pals_rpc::PalAction::List);
                s.pals_ui.queue(pals_rpc::PalAction::GroupsList);
            }
        }
    }
}

/// Settle one Pal detail press (v1 `openThread` /
/// `openSchedule` + schedules nav / `openSettingsTab` /
/// `openPalSettings(pal, page)`).
fn pals_detail_action(s: &mut State, action: pals_detail::Action) {
    match action {
        pals_detail::Action::OpenThread(thread_id) => {
            s.record_nav();
            s.rest.page = rest::Page::Home;
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.new_chat = false;
            if thread_id != s.open_thread {
                s.open_thread = thread_id.clone();
                s.pending_open = Some(thread_id);
                s.transcript.clear();
            }
        }
        pals_detail::Action::OpenSchedule(id) => {
            s.record_nav();
            s.settings.open = false;
            s.settings.schedules_open = true;
            if let Some(index) = s.settings.schedules.iter().position(|row| row.id == id) {
                s.settings.open_schedule_editor(index);
            }
        }
        pals_detail::Action::AllSchedules => {
            s.record_nav();
            s.settings.open = false;
            s.settings.schedules_open = true;
        }
        pals_detail::Action::ComputerSettings => {
            s.record_nav();
            s.settings.schedules_open = false;
            s.settings.open = true;
            s.settings.tab = settings::COMPUTER_TAB;
            if s.client.is_some() {
                s.settings.queue_call(settings::Call::ComputerStatus);
            }
        }
        pals_detail::Action::JumpPin { thread_id, seq } => {
            // Reveal in poll (it owns the Tx); a jump for
            // another thread opens it first, as v1's
            // pane-scoped request lands on its thread.
            if thread_id != s.open_thread {
                s.record_nav();
                s.rest.page = rest::Page::Home;
                s.settings.open = false;
                s.new_chat = false;
                s.open_thread = thread_id.clone();
                s.pending_open = Some(thread_id.clone());
                s.transcript.clear();
            }
            s.pals_detail.pin_jump = Some((thread_id, seq));
        }
        pals_detail::Action::UnpinPin {
            thread_id,
            message_id,
        } => {
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::UnpinMessage {
                        thread_id,
                        message_id: message_id.clone(),
                    })
                    .is_ok()
            });
            if !sent {
                s.pals_detail.unpin_settled(&message_id, settings::On::No);
                s.rest.notice =
                    Some("Couldn't unpin this message: not connected to kokod.".to_owned());
            }
        }
        pals_detail::Action::Settings { pal_id, page } => {
            pals_effect(s, pals_ui::Effect::OpenSettings(pal_id.clone()), None);
            if let Some(drawer) = &mut s.pals_settings {
                drawer.page = page;
            }
            if page == pals_settings::Page::Memory {
                for call in s.settings.memory.open_pal(&pal_id) {
                    s.settings.queue_call(settings::Call::Memory(call));
                }
            }
            if page == pals_settings::Page::ChatApps
                && let Some(drawer) = &mut s.pals_settings
                && let Some(read) = drawer.channels_read()
            {
                s.pals_ui.queue(read);
            }
        }
    }
}

/// Drop Pal-owned rows from the ordinary lists once
/// the Pals feed names them (they may have landed
/// first); selection follows the open ordinary thread.
fn prune_pal_threads(s: &mut State) {
    let ids = s.pals_ui.pal_thread_ids();
    if ids.is_empty() {
        return;
    }
    let open = s.open_thread.clone();
    let mut removed = false;
    for project in &mut s.projects {
        let before = project.threads.len();
        project.threads.retain(|th| !ids.contains(&th.id));
        removed |= project.threads.len() != before;
    }
    let before = s.recents.len();
    s.recents.retain(|th| !ids.contains(&th.id));
    removed |= s.recents.len() != before;
    if !removed {
        return;
    }
    if let Some((idx, _, _)) = known_thread(s, &open) {
        s.selected = idx;
    } else {
        let count = s.thread_count();
        s.selected = if count == 0 {
            0
        } else {
            s.selected.min(count - 1)
        };
    }
    if s.rest.panes.iter().any(|&pane| pane >= s.thread_count()) {
        s.rest.panes.clear();
        s.rest.split_cache.clear();
        s.rest.active_pane = 0;
    }
}

fn open_prompt_link(s: &mut State, link: features::PromptLink) {
    let mut notice = None;
    let mut link_project = None;
    if let Some(repo) = &link.repo {
        let wanted = repo.to_lowercase();
        link_project = s
            .projects
            .iter()
            .find(|p| p.id.to_lowercase() == wanted || p.name.to_lowercase() == wanted)
            .map(|p| p.id.clone())
            .filter(|id| !id.is_empty());
        if link_project.is_none() {
            notice = Some(format!(
                "Project {repo} is not added here. Draft opened without it."
            ));
        }
    }
    if let Some(provider) = &link.provider
        && let Some(i) = AGENT_KINDS.iter().position(|k| k == provider)
    {
        s.agent = i;
        if let Some(model) = &link.model {
            s.model_id = Some(model.clone());
            s.model = Some(features::uncatalogued_name(model));
        }
    }
    s.record_nav();
    s.settings.open = false;
    s.settings.schedules_open = false;
    s.rest.page = rest::Page::Home;
    enter_new_chat(s);
    s.draft_project = link_project;
    let text = match &link.pull_request {
        Some(pr) => format!("{}\n\nPull request: {pr}", link.text),
        None => link.text.clone(),
    };
    s.draft = TextEdit::new(&text);
    if link.removed_invisible > 0 {
        notice = Some(format!(
            "Removed {} invisible character{} from the shared prompt.",
            link.removed_invisible,
            if link.removed_invisible == 1 { "" } else { "s" }
        ));
    }
    if let Some(notice) = notice {
        s.rest.notice = Some(notice);
    }
}

/// Attachment chip state: uploading until `POST /assets`
/// settles it ready (sendable) or failed (named, removable).
#[derive(Debug, Clone, PartialEq, Eq)]
enum AttachState {
    Uploading,
    Ready {
        asset_id: String,
        media_type: String,
        size: u64,
    },
    Failed(String),
}

/// One composer attachment chip.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Attachment {
    /// Upload key the settle event names.
    key: u64,
    name: String,
    image: bool,
    state: AttachState,
    /// Restored from a sent prompt (#1878): the upload
    /// is the original thread's, so removing the chip or
    /// clearing the draft drops only the reference and
    /// never deletes the file. False on a fresh pick;
    /// sending references the same asset either way.
    borrowed: bool,
}

/// MIME type by extension (v1 `uploadMediaType` fallback).
fn media_type_for(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or_default().to_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        // `.jfif` is JPEG whatever the platform reports (v1).
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        // Unambiguous audio names (v1 AUDIO_MEDIA_TYPES).
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" | "opus" => "audio/ogg",
        "md" => "text/markdown",
        "txt" => "text/plain",
        "json" => "application/json",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// v1 attachment size cap (`MAX_ATTACHMENT_BYTES`).
const MAX_ATTACHMENT_BYTES: u64 = 25 * 1024 * 1024;

/// Attaches picked/dropped files: read bytes (cap-checked),
/// then upload. A read failure is a failed chip, named.
fn attach_paths(s: &mut State, files: &[std::path::PathBuf]) {
    for path in files {
        let name = path.file_name().map_or_else(
            || "attachment".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        match std::fs::metadata(path) {
            Ok(meta) if meta.len() > MAX_ATTACHMENT_BYTES => {
                let key = s.next_attach_key;
                s.next_attach_key += 1;
                s.attachments.push(Attachment {
                    key,
                    name,
                    image: false,
                    state: AttachState::Failed("File is larger than 25 MB.".to_owned()),
                    borrowed: false,
                });
            }
            _ => match std::fs::read(path) {
                Ok(bytes) => attach_bytes(s, name, bytes),
                Err(err) => {
                    let key = s.next_attach_key;
                    s.next_attach_key += 1;
                    s.attachments.push(Attachment {
                        key,
                        name,
                        image: false,
                        state: AttachState::Failed(format!("Could not read file: {err}")),
                        borrowed: false,
                    });
                }
            },
        }
    }
}

/// Attaches file bytes: chip appears uploading, bytes go to
/// `POST /assets` through the daemon client. Over the v1
/// size cap the chip lands failed, named, never uploaded.
fn attach_bytes(s: &mut State, name: String, bytes: Vec<u8>) {
    let media_type = media_type_for(&name).to_owned();
    let key = s.next_attach_key;
    s.next_attach_key += 1;
    let image = media_type.starts_with("image/");
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_ATTACHMENT_BYTES {
        s.attachments.push(Attachment {
            key,
            name,
            image,
            state: AttachState::Failed("File is larger than 25 MB.".to_owned()),
            borrowed: false,
        });
        return;
    }
    let Some(client) = &s.client else {
        s.attachments.push(Attachment {
            key,
            name,
            image,
            state: AttachState::Failed("Not connected to kokod.".to_owned()),
            borrowed: false,
        });
        return;
    };
    let req = daemon::UploadRequest {
        key,
        name: name.clone(),
        media_type,
        bytes,
    };
    let queued = client
        .commands
        .send(daemon::Command::Upload(Box::new(req)))
        .is_ok();
    s.attachments.push(Attachment {
        key,
        name,
        image,
        state: if queued {
            AttachState::Uploading
        } else {
            AttachState::Failed("Daemon client stopped.".to_owned())
        },
        borrowed: false,
    });
}

/// One group-composer attach batch (v1
/// `uploadGroupFiles`): the picks still to upload,
/// the ones already up, and the upload key the
/// settle event will name.
#[derive(Debug)]
struct GroupAttachBatch {
    paths: Vec<std::path::PathBuf>,
    next: usize,
    uploaded: Vec<pals_rpc::PalGroupAttachment>,
    awaiting: Option<u64>,
}

/// Start a group attach batch (v1 `attach`): the
/// composer line clears and says Attaching\u{2026}
/// until the batch settles whole or refused.
fn begin_group_attach(s: &mut State, paths: Vec<std::path::PathBuf>) {
    if paths.is_empty() || s.group_attach.is_some() {
        return;
    }
    s.pals_ui.begin_group_attach();
    s.group_attach = Some(GroupAttachBatch {
        paths,
        next: 0,
        uploaded: Vec::new(),
        awaiting: None,
    });
    advance_group_attach(s);
}

/// Upload the batch's next pick, or settle it whole
/// when none is left. A read failure, the v1 size
/// cap, no daemon, or a stopped client refuses the
/// batch (v1 throws out of `uploadGroupFiles`, so
/// none of the batch lands as chips).
fn advance_group_attach(s: &mut State) {
    let Some(batch) = &mut s.group_attach else {
        return;
    };
    let Some(path) = batch.paths.get(batch.next).cloned() else {
        if let Some(batch) = s.group_attach.take() {
            s.pals_ui.settle_group_attach(Ok(batch.uploaded));
        }
        return;
    };
    batch.next += 1;
    let name = path
        .file_name()
        .map_or_else(|| "file".to_owned(), |n| n.to_string_lossy().into_owned());
    let refuse = |s: &mut State, reason: String| {
        s.group_attach = None;
        s.pals_ui.settle_group_attach(Err(reason));
    };
    let bytes = match std::fs::metadata(&path) {
        Ok(meta) if meta.len() > MAX_ATTACHMENT_BYTES => {
            refuse(s, "File is larger than 25 MB.".to_owned());
            return;
        }
        _ => match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) => {
                refuse(s, format!("Could not read file: {err}"));
                return;
            }
        },
    };
    let Some(client) = &s.client else {
        refuse(s, "Not connected to kokod.".to_owned());
        return;
    };
    let key = s.next_attach_key;
    s.next_attach_key += 1;
    let media_type = media_type_for(&name).to_owned();
    let req = daemon::UploadRequest {
        key,
        name,
        media_type,
        bytes,
    };
    if client
        .commands
        .send(daemon::Command::Upload(Box::new(req)))
        .is_err()
    {
        refuse(s, "Daemon client stopped.".to_owned());
        return;
    }
    if let Some(batch) = &mut s.group_attach {
        batch.awaiting = Some(key);
    }
}

/// An upload settled: the group batch's key advances
/// it (asset joins, next pick uploads, a refusal
/// drops the batch); any other key is a composer
/// chip's. Returns whether the batch took it.
fn settle_group_upload(s: &mut State, key: u64, result: &Result<daemon::AssetRow, String>) -> bool {
    let Some(batch) = &mut s.group_attach else {
        return false;
    };
    if batch.awaiting != Some(key) {
        return false;
    }
    batch.awaiting = None;
    match result {
        Ok(asset) => {
            batch.uploaded.push(pals_rpc::PalGroupAttachment {
                asset_id: asset.id.clone(),
                name: asset.name.clone(),
                media_type: asset.media_type.clone(),
                size: asset.size,
            });
            advance_group_attach(s);
        }
        Err(reason) => {
            s.group_attach = None;
            s.pals_ui.settle_group_attach(Err(reason.clone()));
        }
    }
    true
}

/// Text pastes at or above this size become attachments
/// (v1 `LARGE_PASTE_BYTES`).
const LARGE_PASTE_BYTES: usize = 32 * 1024;

/// Composer paste (v1): copied files attach as files, a
/// clipboard image attaches as `pasted-image.png`, a large
/// text paste attaches as `pasted-text.txt` — each chip
/// uploading via `POST /assets`. Anything else returns
/// false and the editor pastes plain text as usual. Rune
/// at the pin reads all three forms (`Forms::All` for a
/// field with `on_input_paste`, incl. Windows CF_HDROP /
/// DIB-to-PNG), so no upstream blocker.
fn paste_into_composer(s: &mut State, content: &ClipboardContent) -> bool {
    // A pasted prompt link opens as a prefilled draft
    // (never sent), like following the link itself.
    if let Some(link) = features::parse_prompt_link(content.text()) {
        open_prompt_link(s, link);
        return true;
    }
    if !content.files().is_empty() {
        attach_paths(s, content.files());
        return true;
    }
    if let Some(image) = content.image() {
        attach_bytes(s, "pasted-image.png".to_owned(), image.png().to_vec());
        return true;
    }
    // The secret catcher wins over the large-paste
    // attachment (v1): a key inside stays inline
    // and is held, never uploaded as a file.
    if content.text().len() >= LARGE_PASTE_BYTES && secret::find_secret(content.text()).is_none() {
        attach_bytes(
            s,
            "pasted-text.txt".to_owned(),
            content.text().as_bytes().to_vec(),
        );
        return true;
    }
    false
}

/// Chip title: pasted content is named for how it arrived
/// (v1 `Pasted image` / `Pasted text`), files by name.
fn chip_title(att: &Attachment) -> &str {
    if att.name == "pasted-image.png" && att.image {
        "Pasted image"
    } else if att.name == "pasted-text.txt" {
        "Pasted text"
    } else {
        &att.name
    }
}

/// One pasted key held by the catcher (v1
/// `HeldSecret`): resolves one at a time from the
/// head; while any key is held nothing is sent,
/// stashed, or kept as a per-thread draft.
#[derive(Clone)]
struct HeldSecret {
    secret_match: secret::SecretMatch,
    /// Name form open for this (head) key.
    naming: bool,
}

impl std::fmt::Debug for HeldSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HeldSecret")
            .field("secret_match", &self.secret_match)
            .field("naming", &self.naming)
            .finish()
    }
}

/// The name form (v1 `SecretNameForm` state):
/// name and env file, target checked as they change
/// (`secrets.target`, no value) so Replace and the
/// `.gitignore` line say what will happen first.
#[derive(Clone)]
struct SecretCatchForm {
    thread_id: Option<String>,
    project_id: Option<String>,
    name: TextEdit,
    file: String,
    /// Person picked the file; the first look no
    /// longer chooses it.
    picked: bool,
    busy: bool,
    error: Option<String>,
    /// Settled check for `check_key`, or its refusal.
    check: Option<Result<rest::SecretTarget, String>>,
    check_key: Option<(String, String)>,
    seen: (String, String),
    seen_at: f64,
    /// First look at both files under the guessed
    /// name: (file, answer) with `None` in flight.
    initial: Vec<(String, Option<Result<rest::SecretTarget, String>>)>,
    initial_name: String,
}

impl SecretCatchForm {
    fn valid(&self) -> bool {
        rest::secret_name_valid(&self.name.text)
    }

    fn target(&self) -> Option<&rest::SecretTarget> {
        match &self.check {
            Some(Ok(target)) => Some(target),
            _ => None,
        }
    }

    /// v1 `blocked`: a refused check or a tracked
    /// file. An unignored file is not blocked —
    /// storing adds it to `.gitignore`.
    fn blocked(&self) -> bool {
        matches!(&self.check, Some(Err(_))) || self.target().is_some_and(|t| t.tracked)
    }

    fn add_ignore(&self) -> bool {
        self.target().is_some_and(|t| !t.ignored && !t.tracked)
    }

    /// Guidance line (v1 `message`, backticks
    /// stripped as painted) + paints-red flag.
    fn message(&self) -> Option<(String, bool)> {
        if !self.valid() {
            return None;
        }
        let file = &self.file;
        match &self.check {
            None => None,
            Some(Err(reason)) => Some((reason.clone(), true)),
            Some(Ok(target)) if target.tracked => Some((
                format!("Git tracks {file}, so it can't hold a key. Choose another file."),
                true,
            )),
            Some(Ok(target)) if target.replaces => Some((
                format!(
                    "{file} already has {}. Storing replaces it.",
                    self.name.text
                ),
                false,
            )),
            Some(Ok(_)) if self.add_ignore() => Some((
                format!("Git doesn't ignore {file} yet; Koko adds it to .gitignore."),
                false,
            )),
            Some(Ok(_)) => Some((format!("Saved to {file}, which Git ignores."), false)),
        }
    }

    fn can_store(&self) -> bool {
        !self.busy && self.valid() && self.check.is_some() && !self.blocked()
    }
}

impl SecretCatchForm {
    /// Empty form, only to give the name field an
    /// edit target if it outlives the form.
    fn blank() -> Self {
        Self {
            thread_id: None,
            project_id: None,
            name: TextEdit::default(),
            file: CATCH_FILES[0].to_owned(),
            picked: false,
            busy: false,
            error: None,
            check: None,
            check_key: None,
            seen: (String::new(), CATCH_FILES[0].to_owned()),
            seen_at: 0.0,
            initial: Vec::new(),
            initial_name: String::new(),
        }
    }
}

/// Env files the catcher offers (v1 `CATCH_FILES`).
const CATCH_FILES: [&str; 2] = [".env.local", ".env"];

/// Held-key refusal line (v1 `disabledReason` /
/// stash feedback).
fn secret_held_line(count: usize) -> &'static str {
    if count > 1 {
        "Choose what to do with the keys first."
    } else {
        "Choose what to do with the key first."
    }
}

/// Scan the draft for a fresh insert (v1 composer
/// `onChange` + relocate effect, run from `poll`):
/// every recognized key in the insert queues
/// behind the held ones; a held key deleted or
/// edited away drops alone. Programmatic draft
/// swaps that must not scan (thread switch) sync
/// `secret_seen_draft` themselves.
fn secret_catch_scan(s: &mut State) {
    if s.draft.text == s.secret_seen_draft {
        return;
    }
    let previous = std::mem::replace(&mut s.secret_seen_draft, s.draft.text.clone());
    if !s.secret_queue.is_empty() {
        let held: Vec<secret::SecretMatch> = s
            .secret_queue
            .iter()
            .map(|h| h.secret_match.clone())
            .collect();
        let relocated = secret::relocate(&held, &s.draft.text);
        let mut queue = Vec::new();
        for (entry, found) in s.secret_queue.drain(..).zip(relocated) {
            if let Some(secret_match) = found {
                queue.push(HeldSecret {
                    secret_match,
                    naming: entry.naming,
                });
            } else if entry.naming {
                s.secret_form = None;
            }
        }
        s.secret_queue = queue;
    }
    let range = secret::inserted_range(&previous, &s.draft.text);
    let hits = secret::scan_inserted(&s.draft.text, range);
    if hits.is_empty() {
        return;
    }
    let held: Vec<secret::SecretMatch> = s
        .secret_queue
        .iter()
        .map(|h| h.secret_match.clone())
        .collect();
    for secret_match in secret::new_held(&held, hits, &s.secret_kept) {
        s.secret_queue.push(HeldSecret {
            secret_match,
            naming: false,
        });
    }
}

/// Keep-as-text outcome (v1 `keepSecret(send)`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SecretKeep {
    /// Stay in the draft.
    Text,
    /// Send once the last held key resolves.
    Send,
}

/// Keep the head key as text (v1 `keepSecret`):
/// this session, in memory only, it is not flagged
/// again. Keeping one never releases another.
pub(crate) fn secret_keep(s: &mut State, keep: SecretKeep) {
    if s.secret_queue.is_empty() {
        return;
    }
    let head = s.secret_queue.remove(0);
    s.secret_kept.push(head.secret_match.value);
    if head.naming {
        s.secret_form = None;
    }
    if keep == SecretKeep::Send && s.secret_queue.is_empty() {
        send(s);
    }
}

/// Open the name form for the head key (v1 Store
/// privately): workspace from the open thread /
/// draft project; the first look checks both env
/// files under the guessed name so an existing
/// git-ignored one is picked.
pub(crate) fn secret_open_form(s: &mut State) {
    let Some(head) = s.secret_queue.first() else {
        return;
    };
    let Some((thread_id, project_id)) = rest::secret_workspace_ids(s) else {
        return;
    };
    let name = head.secret_match.name.clone();
    s.secret_queue[0].naming = true;
    s.secret_form = Some(SecretCatchForm {
        thread_id: thread_id.clone(),
        project_id: project_id.clone(),
        name: TextEdit::new(&name),
        file: CATCH_FILES[0].to_owned(),
        picked: false,
        busy: false,
        error: None,
        check: None,
        check_key: Some((name.clone(), CATCH_FILES[0].to_owned())),
        seen: (name.clone(), CATCH_FILES[0].to_owned()),
        seen_at: 0.0,
        initial: CATCH_FILES
            .iter()
            .map(|file| ((*file).to_owned(), None))
            .collect(),
        initial_name: name.clone(),
    });
    for file in CATCH_FILES {
        s.rest
            .palette_outbox
            .push(rest::PaletteCall::SecretCatchTarget {
                thread_id: thread_id.clone(),
                project_id: project_id.clone(),
                env_key: name.clone(),
                file: file.to_owned(),
            });
    }
}

/// Back to the detection line (v1 form Cancel /
/// Escape); a store in flight refuses.
pub(crate) fn secret_cancel_form(s: &mut State) {
    if s.secret_form.as_ref().is_some_and(|form| form.busy) {
        return;
    }
    s.secret_form = None;
    if let Some(head) = s.secret_queue.first_mut() {
        head.naming = false;
    }
}

/// Commit the form (v1 `store`): gates, then
/// `secrets.store` rides the palette outbox with
/// the held value; the settle rewrites the run to
/// `$NAME`, a refusal stays inline.
pub(crate) fn secret_commit_store(s: &mut State) {
    let Some(form) = &s.secret_form else {
        return;
    };
    if !form.can_store() {
        return;
    }
    // The run may have moved since the form opened.
    secret_catch_scan(s);
    let Some(head) = s.secret_queue.first() else {
        s.secret_form = None;
        return;
    };
    if !head.naming {
        return;
    }
    let value = head.secret_match.value.clone();
    let Some(form) = s.secret_form.as_mut() else {
        return;
    };
    form.busy = true;
    form.error = None;
    let call = rest::PaletteCall::SecretStore {
        thread_id: form.thread_id.clone(),
        project_id: form.project_id.clone(),
        env_key: form.name.text.clone(),
        value: rest::SecretValue(value),
        file: form.file.clone(),
        add_to_gitignore: form.add_ignore(),
    };
    s.rest.palette_outbox.push(call);
}

/// Form tick (from `poll`): name uppercased as
/// typed, target re-checked 200 ms after name/file
/// settle (v1 debounce; the first look is queued
/// at open). A criteria change drops the settled
/// check at once so Store never rides another
/// name/file's check.
fn secret_catch_tick(s: &mut State, now: f64) -> bool {
    let Some(form) = &mut s.secret_form else {
        return false;
    };
    let upper = form.name.text.to_uppercase();
    if upper != form.name.text {
        form.name.text = upper;
    }
    let seen = (form.name.text.clone(), form.file.clone());
    if seen != form.seen {
        form.seen = seen;
        form.seen_at = now;
        form.check = None;
        form.check_key = None;
        form.error = None;
    }
    let key = (form.name.text.clone(), form.file.clone());
    if s.client.is_some()
        && form.valid()
        && form.check_key.as_ref() != Some(&key)
        && now - form.seen_at >= 0.2
    {
        form.check_key = Some(key.clone());
        let call = rest::PaletteCall::SecretCatchTarget {
            thread_id: form.thread_id.clone(),
            project_id: form.project_id.clone(),
            env_key: key.0,
            file: key.1,
        };
        s.rest.palette_outbox.push(call);
    }
    true
}

/// A target check dropped unsent (offline): clear
/// its claim so the form re-checks when the daemon
/// is back (v1 checks run again once it returns);
/// the first-look file pick gives up rather than
/// wedging on answers that will never land.
fn secret_catch_target_dropped(s: &mut State, call: &rest::PaletteCall) {
    let rest::PaletteCall::SecretCatchTarget { env_key, file, .. } = call else {
        return;
    };
    if let Some(form) = &mut s.secret_form {
        if form.check_key.as_ref() == Some(&(env_key.clone(), file.clone())) {
            form.check_key = None;
            form.seen_at = 0.0;
        }
        if *env_key == form.initial_name {
            form.picked = true;
        }
    }
}

/// Settle a catcher call (intercepted in `apply` /
/// the offline outbox drain before the sheet fold):
/// target answers fold into the form (first look
/// picks the file), a store rewrites the held run
/// to `$NAME` — all the agent receives — and
/// notices; refusals stay inline / named.
fn apply_secret_catch_palette(
    s: &mut State,
    call: &rest::PaletteCall,
    result: Result<rest::PaletteOutcome, String>,
) {
    match call {
        rest::PaletteCall::SecretCatchTarget { env_key, file, .. } => {
            let Some(form) = &mut s.secret_form else {
                return;
            };
            let answer = match result {
                Ok(outcome) => match outcome.secret_target {
                    Some(target) => Ok(target),
                    None => return,
                },
                Err(reason) => Err(reason),
            };
            if *env_key == form.initial_name
                && let Some(slot) = form
                    .initial
                    .iter_mut()
                    .find(|(name, answer)| name == file && answer.is_none())
            {
                slot.1 = Some(answer.clone());
                // Both files answered: an existing
                // git-ignored env file first (`.env`
                // before `.env.local`), else stay.
                if !form.picked && form.initial.iter().all(|(_, a)| a.is_some()) {
                    let best = [".env", ".env.local"].iter().find(|want| {
                        form.initial.iter().any(|(name, a)| {
                            name == *want
                                && matches!(a, Some(Ok(t)) if t.exists && t.ignored && !t.tracked)
                        })
                    });
                    if let Some(best) = best {
                        form.file = (*best).to_owned();
                        form.seen = (form.name.text.clone(), form.file.clone());
                        if form.name.text == form.initial_name {
                            form.check = form
                                .initial
                                .iter()
                                .find(|(name, _)| name == &form.file)
                                .and_then(|(_, a)| a.clone());
                            form.check_key = Some((form.name.text.clone(), form.file.clone()));
                        } else {
                            form.check = None;
                            form.check_key = None;
                        }
                    }
                    form.picked = true;
                }
            }
            if form.check_key.as_ref() == Some(&(env_key.clone(), file.clone())) {
                form.check = Some(answer);
            }
        }
        rest::PaletteCall::SecretStore { .. } => match result {
            Ok(outcome) => {
                let Some((env_key, file, _replaced, gitignore_updated)) = outcome.secret_stored
                else {
                    return;
                };
                // Left the form meanwhile: the late
                // store must not rewrite this draft.
                if !s.secret_queue.first().is_some_and(|head| head.naming) {
                    return;
                }
                secret_catch_scan(s);
                let Some(head) = s.secret_queue.first().cloned() else {
                    s.secret_form = None;
                    return;
                };
                if !head.naming {
                    return;
                }
                let (start, end) = (head.secret_match.start, head.secret_match.end);
                let source = s.draft.text.clone();
                let token = format!("${env_key}");
                let lead = if start > 0 && !source[..start].ends_with(char::is_whitespace) {
                    " "
                } else {
                    ""
                };
                let trail = if source[end..].starts_with(char::is_whitespace) {
                    ""
                } else {
                    " "
                };
                s.draft = TextEdit::new(format!(
                    "{}{lead}{token}{trail}{}",
                    &source[..start],
                    &source[end..]
                ));
                s.secret_seen_draft = s.draft.text.clone();
                s.secret_queue.remove(0);
                s.secret_form = None;
                // Remaining held keys relocate onto the
                // rewritten draft at once.
                if !s.secret_queue.is_empty() {
                    let held: Vec<secret::SecretMatch> = s
                        .secret_queue
                        .iter()
                        .map(|h| h.secret_match.clone())
                        .collect();
                    let relocated = secret::relocate(&held, &s.draft.text);
                    s.secret_queue = s
                        .secret_queue
                        .drain(..)
                        .zip(relocated)
                        .filter_map(|(entry, found)| {
                            found.map(|secret_match| HeldSecret {
                                secret_match,
                                naming: entry.naming,
                            })
                        })
                        .collect();
                }
                s.rest.notice = Some(format!(
                    "Stored {env_key} in {file}{}",
                    if gitignore_updated {
                        " and added it to .gitignore"
                    } else {
                        ""
                    }
                ));
            }
            Err(reason) => {
                if let Some(form) = &mut s.secret_form {
                    form.busy = false;
                    form.error = Some(reason);
                }
            }
        },
        _ => {}
    }
}

/// The catcher tray above the pill (v1
/// `SecretCatch.tsx` in the composer tray grammar):
/// detection line, or the name form. Hidden while
/// nothing is held, so seeded scenes are unchanged.
fn secret_catch_tray(s: &State, t: Tokens) -> El {
    let Some(head) = s.secret_queue.first() else {
        return el().size(0.0, 0.0);
    };
    let card = col()
        .key("secret-catch-card")
        .w_full()
        .mb(8.0)
        .radius(12.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .shadow(1.0, 6.0, Color::BLACK.alpha(0.03));
    let ghost = |key: &'static str, text: &'static str, on_press: fn(&mut State)| {
        row()
            .key(key)
            .role("button")
            .label(text)
            .h(28.0)
            .items_center()
            .px(10.0)
            .radius(8.0)
            .hover(t.wash(0.05))
            .press_fill(t.wash(0.08))
            .on_press(on_press)
            .child(label(text, 13.0, 500.0, t.text))
    };
    if !head.naming || s.secret_form.is_none() {
        let held = s.secret_queue.len();
        let workspace = rest::secret_workspace_ids(s).is_some();
        let provider = head.secret_match.provider;
        let mut provider = provider.to_owned();
        if let Some(first) = provider.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        let sub = if workspace {
            format!("{provider}, pasted just now")
        } else {
            "Open a project to store it privately".to_owned()
        };
        let store = row()
            .key("secret-store")
            .role("button")
            .label("Store privately")
            .h(28.0)
            .items_center()
            .px(10.0)
            .radius(8.0)
            .fill(if workspace { t.text } else { t.wash(0.037) })
            .hover(t.dim(0.85))
            .press_fill(t.wash(0.08))
            .on_press(|s: &mut State| secret_open_form(s))
            .child(label(
                "Store privately",
                13.0,
                500.0,
                if workspace { t.composer } else { t.dim(0.55) },
            ));
        return card.child(
            row()
                .key("secret-catch")
                .items_center()
                .gap(8.0)
                .min_h(40.0)
                .pl(12.0)
                .pr(6.0)
                .child(icon(&rest::KEY, 14.0).color(t.dim(0.62)))
                .child(label(
                    &if held > 1 {
                        format!("Looks like {held} API keys.")
                    } else {
                        "Looks like an API key.".to_owned()
                    },
                    13.0,
                    500.0,
                    t.text,
                ))
                .child(label(&sub, 12.0, 400.0, t.dim(0.45)).shrink().truncate())
                .child(el().grow(1.0))
                .child(ghost("secret-keep", "Keep as text", |s: &mut State| {
                    secret_keep(s, SecretKeep::Text);
                }))
                .child(store),
        );
    }
    let Some(form) = s.secret_form.as_ref() else {
        return card;
    };
    let valid = form.valid();
    let can_store = form.can_store();
    let replaces = form.target().is_some_and(|target| target.replaces);
    let field_fill = t.wash(if t.dark { 0.06 } else { 0.04 });
    let mut name_field = row()
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(9.0)
        .fill(field_fill)
        .grow(1.0)
        .shrink()
        .child(label("$", 12.5, 400.0, t.dim(0.45)).font(font(12.5, 400.0).mono()))
        .child(
            text_input(&form.name, font(12.5, 400.0).mono())
                .single_line()
                .key("secret-name-input")
                .label("Variable name")
                .color(t.text)
                .on_edit(|s: &mut State| {
                    &mut s
                        .secret_form
                        .get_or_insert_with(SecretCatchForm::blank)
                        .name
                })
                .on_submit(|s: &mut State, _| secret_commit_store(s))
                .grow(1.0)
                .shrink(),
        );
    if !valid {
        name_field = name_field.border(1.0, t.red);
    }
    let file_chip = row()
        .key("secret-file")
        .role("button")
        .label(format!("Env file {}", form.file))
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(9.0)
        .fill(field_fill)
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09))
        .on_press(|s: &mut State| {
            if let Some(form) = &mut s.secret_form {
                form.picked = true;
                form.file = if form.file == CATCH_FILES[0] {
                    CATCH_FILES[1].to_owned()
                } else {
                    CATCH_FILES[0].to_owned()
                };
            }
        })
        .child(label(&form.file, 12.5, 500.0, t.text).font(font(12.5, 500.0).mono()));
    let mut body = col()
        .key("secret-name")
        .gap(8.0)
        .pl(12.0)
        .pr(6.0)
        .pt(10.0)
        .pb(6.0)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .min_h(20.0)
                .child(icon(&rest::KEY, 14.0).color(t.dim(0.62)))
                .child(label("Store the key privately", 13.0, 500.0, t.text))
                .child(el().grow(1.0))
                .child(
                    label(
                        "The agent gets the name, never the value",
                        12.0,
                        400.0,
                        t.dim(0.45),
                    )
                    .shrink()
                    .truncate(),
                ),
        )
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(name_field)
                .child(file_chip),
        );
    if !valid {
        body = body.child(
            label(
                "Use letters, digits and underscores, and start with a letter.",
                12.0,
                400.0,
                t.red,
            )
            .key("secret-name-error")
            .wrap(),
        );
    }
    if let Some(error) = &form.error {
        body = body.child(label(error, 12.0, 400.0, t.red).key("secret-error").wrap());
    }
    let (message, failing) = form.message().unwrap_or((String::new(), false));
    let store_label = if form.busy {
        "Storing…"
    } else if replaces {
        "Replace"
    } else {
        "Store"
    };
    let store = row()
        .key("secret-confirm")
        .role("button")
        .label(store_label)
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(8.0)
        .fill(if can_store { t.text } else { t.wash(0.037) })
        .hover(t.dim(0.85))
        .press_fill(t.wash(0.08))
        .on_press(|s: &mut State| secret_commit_store(s))
        .child(label(
            store_label,
            13.0,
            500.0,
            if can_store { t.composer } else { t.dim(0.55) },
        ));
    body = body.child(
        row()
            .items_center()
            .gap(8.0)
            .min_h(28.0)
            .child(
                label(
                    &message,
                    12.0,
                    400.0,
                    if failing { t.red } else { t.dim(0.45) },
                )
                .key("secret-message")
                .grow(1.0)
                .shrink()
                .truncate(),
            )
            .child(ghost("secret-cancel", "Cancel", |s: &mut State| {
                secret_cancel_form(s);
            }))
            .child(store),
    );
    card.child(body)
}

/// Composer target pick snapshot, for switch rollback.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pick {
    agent: usize,
    instance: Option<String>,
    model: Option<String>,
    model_id: Option<String>,
    effort: Option<String>,
    permission: usize,
    interaction: usize,
}

fn snapshot(s: &State) -> Pick {
    Pick {
        agent: s.agent,
        instance: s.instance.clone(),
        model: s.model.clone(),
        model_id: s.model_id.clone(),
        effort: s.effort.clone(),
        permission: s.permission,
        interaction: s.interaction,
    }
}

fn restore(s: &mut State, pick: Pick) {
    s.agent = pick.agent;
    s.instance = pick.instance;
    s.model = pick.model;
    s.model_id = pick.model_id;
    s.effort = pick.effort;
    s.permission = pick.permission;
    s.interaction = pick.interaction;
}

/// Commits an already-applied pick. New chat / seeded rows
/// keep it local (`threads.create` carries it). Inside a
/// live thread it goes to the daemon — `threads.target.set`
/// for model/effort, `threads.update` for permission — busy
/// until the settle adopts the resolved target or rolls
/// back to `prev` naming the failure. Returns false when
/// the pick did not take (busy, or no client to switch
/// with), so menus stay open on a refused pick.
enum PickKind {
    Target,
    Permission,
    Interaction,
}

fn commit_pick(s: &mut State, prev: Pick, kind: PickKind) -> bool {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() {
        return true;
    }
    let command = if matches!(kind, PickKind::Permission) {
        daemon::Command::SetPermission {
            thread_id: thread_id.clone(),
            mode: PERMISSION_WIRE[s.permission].to_owned(),
        }
    } else if matches!(kind, PickKind::Interaction) {
        daemon::Command::SetInteraction {
            thread_id: thread_id.clone(),
            mode: INTERACTION_WIRE[s.interaction].to_owned(),
        }
    } else {
        daemon::Command::SetTarget(Box::new(daemon::TargetRequest {
            thread_id: thread_id.clone(),
            provider_kind: agent_kind(s, s.agent).to_owned(),
            provider_instance: s
                .instance
                .clone()
                .unwrap_or_else(|| agent_instance(s, s.agent)),
            model: s.model_id.clone(),
            effort: s.effort.clone(),
        }))
    };
    let Some(client) = &s.client else {
        restore(s, prev);
        s.send_error = Some("Not connected to kokod \u{2014} switch not applied.".to_owned());
        return false;
    };
    if client.commands.send(command).is_err() {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        restore(s, prev);
        s.send_error = Some("Daemon client stopped \u{2014} switch not applied.".to_owned());
        return false;
    }
    s.target_busy = true;
    s.target_prev = Some(prev);
    s.target_thread = thread_id;
    s.send_error = None;
    true
}

/// Picker model row (or Agent default when `choice` is
/// None): agent/model commit, effort defaults from the
/// model when unset, then the in-thread switch if any.
fn pick_model(s: &mut State, agent: usize, choice: Option<&ModelChoice>) -> bool {
    if s.target_busy {
        return false;
    }
    let prev = snapshot(s);
    s.agent = agent;
    s.instance = Some(agent_instance(s, agent));
    match choice {
        Some(choice) => {
            s.model = Some(choice.name.clone());
            s.model_id = Some(choice.id.clone());
            if s.effort.is_none() {
                s.effort = choice
                    .default_effort
                    .clone()
                    .or_else(|| choice.efforts.first().cloned());
            }
        }
        None => {
            s.model = None;
            s.model_id = None;
        }
    }
    commit_pick(s, prev, PickKind::Target)
}

/// Effort slider step.
fn pick_effort(s: &mut State, effort: &str) -> bool {
    if s.target_busy {
        return false;
    }
    let prev = snapshot(s);
    s.effort = Some(effort.to_owned());
    commit_pick(s, prev, PickKind::Target)
}

/// Permission menu row.
fn pick_permission(s: &mut State, permission: usize) -> bool {
    if s.target_busy {
        return false;
    }
    let prev = snapshot(s);
    s.permission = permission;
    commit_pick(s, prev, PickKind::Permission)
}

/// Interaction menu row (#111): on the new-chat surface
/// the pick is the draft's (carried by `threads.create`);
/// inside a live thread it persists via `threads.update`
/// like permission. A seeded row (no daemon id, not new
/// chat) refuses named through `commit_pick`'s no-client
/// leg only when it has an id; seed rows carry none, so
/// the pick stays local to the seeded scene and sends
/// nothing — the same local leg as permission.
fn pick_interaction(s: &mut State, interaction: usize) -> bool {
    if s.target_busy {
        return false;
    }
    if interaction == s.interaction {
        return true;
    }
    let prev = snapshot(s);
    s.interaction = interaction;
    if s.new_chat {
        s.draft_interaction = interaction;
        return true;
    }
    let took = commit_pick(s, prev, PickKind::Interaction);
    if took {
        let tid = current_thread_id(s);
        for th in s
            .projects
            .iter_mut()
            .flat_map(|p| p.threads.iter_mut())
            .chain(s.recents.iter_mut())
        {
            if th.id == tid && !tid.is_empty() {
                th.interaction = interaction;
            }
        }
    }
    took
}

/// Adopts a resolved target (`threads.target.get` on open,
/// or the `threads.target.set` settle): agent by harness
/// kind when the rail knows it, model display name from
/// the catalog, pending permission over effective (the
/// picked mode, applying when the running turn settles).
fn adopt_target(s: &mut State, target: &daemon::TargetState) {
    if let Some(agent) = (0..agent_count(s)).find(|&i| agent_kind(s, i) == target.provider_kind) {
        s.agent = agent;
    }
    if !target.provider_instance.is_empty() {
        s.instance = Some(target.provider_instance.clone());
    }
    s.model_id.clone_from(&target.model);
    s.model = target.model.as_ref().map(|id| {
        models_for(s, s.agent)
            .iter()
            .find(|c| &c.id == id)
            .map_or_else(|| features::uncatalogued_name(id), |c| c.name.clone())
    });
    s.effort.clone_from(&target.effort);
    if let Some(mode) = target
        .pending_permission_mode
        .as_deref()
        .or(target.effective_permission_mode.as_deref())
        && let Some(index) = PERMISSION_WIRE.iter().position(|wire| *wire == mode)
    {
        s.permission = index;
    }
}

/// How a thread selection lands: `Open` navigates to it
/// (page Home, back-stack, space follow); `BehindPage`
/// swaps the chat behind the current page (space switch).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SelectChat {
    Open,
    BehindPage,
}

struct State {
    mode: Mode,
    selected: usize,
    projects: Vec<Project>,
    recents: Vec<Thread>,
    conn: daemon::Conn,
    hostname: String,
    last_seq: i64,
    events_seen: u64,
    /// v1 spinner delay: shown only after 400ms connecting.
    show_spinner: bool,
    spinner_angle: f32,
    connecting_since: Option<f64>,
    client: Option<daemon::Handle>,
    /// Open thread's transcript (seeded scene or daemon fold).
    transcript: Vec<transcript::Turn>,
    /// Seeded slice framing / live rendering.
    slice: transcript::Slice,
    /// Turn whose user footer hover overlay paints.
    hover_turn: Option<usize>,
    /// Running-turn checklist expanded (#1590).
    checklist_open: bool,
    /// Silence-notice Stop sent, awaiting its settle
    /// (v1 "Stopping…"); cleared on settle/error.
    stopping: bool,
    /// Open read-image viewer (v1 `ImageViewer`);
    /// `None` = closed. Seeded scenes never open it.
    image_viewer: Option<image_viewer::Viewer>,
    /// Epoch ms stamped by poll while a turn is live, so
    /// "Working for {elapsed}" ticks once a second.
    live_epoch_ms: i64,
    /// Frame-clock ms for the orbit loader phase.
    orbit_ms: f64,
    /// Message ids the daemon confirmed steered into the
    /// running turn (#1587 `message_steered` events); folded
    /// onto turns by id/text across transcript refetches.
    steered_ids: Vec<String>,
    /// Reconnect shield scrim shown (300ms delay, #1549).
    shield_shown: bool,
    shield_since: Option<f64>,
    /// Daemon thread id the transcript belongs to.
    open_thread: String,
    /// Thread id to fetch via the client on the next poll.
    pending_open: Option<String>,
    // R2 composer.
    draft: TextEdit,
    attachments: Vec<Attachment>,
    next_attach_key: u64,
    /// Group composer attach batch in flight (v1
    /// `uploadGroupFiles`): picks upload one at a
    /// time in order; the batch lands as chips only
    /// when every upload did.
    group_attach: Option<GroupAttachBatch>,
    /// Staged terminal citation chips (v1 #104),
    /// each held by its thread's draft; only the
    /// open thread's paint and send.
    quotes: Vec<quote::TerminalQuote>,
    next_quote_key: u64,
    /// Serialized chips as last persisted (or
    /// loaded), so a frame saves only on change.
    quotes_saved: String,
    /// Unreadable quotes file left untouched:
    /// chips stay session-only (v1 persist).
    quotes_blocked: bool,
    /// New-chat unsent text while another
    /// surface holds the composer (v1 free
    /// draft); the live draft while `new_chat`.
    free_draft: String,
    /// Stored composer drafts by key (v1
    /// `composer/drafts.ts`): thread + free
    /// text across restarts, synced from the
    /// live/per-thread drafts each poll.
    stored_drafts: Vec<drafts::StoredDraft>,
    /// Serialized drafts as last persisted (or
    /// loaded), so a frame saves only on change.
    drafts_saved: String,
    /// Unreadable drafts file left untouched:
    /// drafts stay session-only (v1 persist).
    drafts_blocked: bool,
    /// Pal ids whose stored draft was already
    /// offered back, so a cleared Pal draft is
    /// never resurrected by the restore.
    draft_pals_seen: Vec<String>,
    /// Pasted keys held by the secret catcher (v1
    /// `secretQueue`): head resolves first.
    secret_queue: Vec<HeldSecret>,
    /// Name form for the head key, while open.
    secret_form: Option<SecretCatchForm>,
    /// Values kept as text this session (v1
    /// `keptSecrets`, in memory only).
    secret_kept: Vec<String>,
    /// Draft text at the last catcher scan; the
    /// insert diff rides it (v1 `textNow`).
    secret_seen_draft: String,
    /// Chip whose comment editor is open (v1
    /// QuoteChips `editing`), with its field text
    /// mirrored into the chip as typed.
    quote_editing: Option<u64>,
    quote_comment: TextEdit,
    /// Prompt stash (v1 `composer/stash.ts`):
    /// drafts set aside with attachments + quote
    /// chips, restored from any composer.
    stashes: stash::StashStore,
    /// Last deleted stash entry + its place, for
    /// the tray's Undo row (v1 `undoToast`);
    /// closing the tray dismisses it.
    stash_deleted: Option<(usize, stash::StashEntry)>,
    /// Stash list tray open above the pill.
    stash_open: bool,
    next_stash_key: u64,
    /// Live `providers.list` catalog; empty = seeded rail.
    catalog: Vec<daemon::ProviderRow>,
    /// Ask the client for a force-refresh on the next poll.
    pub(crate) pending_catalog_refresh: bool,
    /// A send is in flight until its settle event.
    send_busy: bool,
    /// Running-turn delivery pick (v1 #249): false = Queue
    /// (the default), true = Steer. Resets to Queue when
    /// the composer moves to another thread.
    delivery_steer: bool,
    /// Thread the delivery pick belongs to.
    delivery_thread: String,
    /// Queue/Steer menu open (v1 `delivery-menu`).
    delivery_menu_open: bool,
    /// Sends minted this session; salts the client
    /// message id so same-second sends never collide.
    send_seq: u64,
    /// Text/chips the in-flight send carries; typing or
    /// attaching while busy is the next draft, not this one.
    send_text: String,
    send_keys: Vec<u64>,
    /// Quote chips the in-flight send carries;
    /// cleared only on success, like attachments.
    send_quote_ids: Vec<u64>,
    /// Last send/attach failure line, painted over the pill.
    send_error: Option<String>,
    /// Index into the rail; v1 fresh-install default is Claude Code.
    agent: usize,
    /// Picked model display name; None = agent default.
    model: Option<String>,
    /// Picked model selector for `threads.create`.
    model_id: Option<String>,
    /// Picked effort wire value; None = model default.
    effort: Option<String>,
    /// Index into PERMISSION_MODES.
    permission: usize,
    /// Picked/adopted account instance; None = the agent's
    /// first configured (or `default`). Adopted from
    /// `threads.target.get` so an effort-only switch never
    /// resets an account-pinned thread.
    instance: Option<String>,
    /// A model/effort/permission switch inside the open
    /// thread is in flight until its settle event; picks
    /// and sends wait (single-flight, never raced).
    target_busy: bool,
    /// Pick before the in-flight switch, restored on error.
    target_prev: Option<Pick>,
    /// Thread the in-flight switch belongs to.
    target_thread: String,
    picker_open: bool,
    /// Agent whose catalog the picker pane shows.
    picker_agent: usize,
    picker_search: TextEdit,
    perm_open: bool,
    /// Composer-facing interaction mode index (#111):
    /// the open thread's mode, or the new-chat draft's
    /// pick while `new_chat`.
    interaction: usize,
    /// New-chat draft's interaction pick (v1
    /// `DraftChoices.interactionMode`), kept apart from
    /// any thread's mode so visiting a Plan thread does
    /// not leak into the next new chat.
    draft_interaction: usize,
    interaction_open: bool,
    /// Composer + menu open (v1 `ComposerAdd`): only
    /// raised when another machine can take/receive the
    /// clipboard; otherwise + opens the file picker.
    add_menu_open: bool,
    /// New-chat surface (Free chat headline + centred composer).
    new_chat: bool,
    /// Project the new-chat draft belongs to (v1 draft
    /// project from `newThread(project.id)`): the send
    /// rides `threads.create {project_id}`, the scope
    /// headline names it. `None` = free chat.
    draft_project: Option<String>,
    /// Sends the daemon settled ok (draft text, in order).
    sent: Vec<String>,
    /// ↑/↓ prompt-recall walk (v1 `recall` state,
    /// src/recall.rs): frozen history + saved
    /// draft for the open thread's composer.
    recall: recall::Recall,
    /// `$`/`/` skill completion + insert-as-text
    /// (v1 #857, src/skill_text.rs).
    skills: skill_text::Completion,
    /// R3 right dock (src/dock.rs). The six surface
    /// states are boxed: inline they made State so
    /// large that constructing/moving it overflowed
    /// test-thread stacks (CI 51742504726 linux,
    /// lane_c_slash_commands_and_prompt_links).
    dock: Box<dock::Dock>,
    /// R3 projects org/create/search state (src/projects.rs).
    projects_ui: Box<projects::Ui>,
    /// R4 settings/requests/schedules (src/settings.rs).
    settings: Box<settings::Settings>,
    /// R4 rest surfaces (src/rest.rs).
    rest: Box<rest::Rest>,
    /// Lane-C features (src/features.rs): /btw cards, goal,
    /// usage page, migrate dialog.
    features: Box<features::Features>,
    /// Resume-session picker (src/sessions.rs).
    sessions: Box<sessions::Picker>,
    /// Open in-window field edit menu (src/edit_menu.rs);
    /// only platforms without a native popup menu fill it.
    edit_menu: Option<edit_menu::OpenMenu>,
    /// Window focus (Rune `on_window_focus`): OS
    /// notifications post only while unfocused (v1
    /// announce). Starts focused; the first focus event
    /// corrects a background launch.
    window_focused: bool,
    /// Window on screen (Rune `Tx::window_visible`):
    /// the `terminals.visibility` vote's state.
    /// Starts visible; poll/focus events correct it.
    window_visible: bool,
    /// Host reduced-motion preference (view's `Cx`,
    /// told through the login terminal's layout):
    /// its cursor stays solid (v1 `REDUCED_MOTION`).
    reduced_motion: bool,
    /// Terminal notice sequence (toast/OS ids).
    term_notice_seq: u64,
    /// Agent event toasts (src/agent_toasts.rs).
    toasts: agent_toasts::Toasts,
    /// Pals sidebar shell (src/pals_ui.rs, v1 6b5042c);
    /// paints nothing until the daemon feed says supported.
    pals_ui: pals_ui::PalsUi,
    /// Pal settings drawer (src/pals_settings.rs);
    /// `None` while closed.
    pals_settings: Option<Box<pals_settings::Drawer>>,
    /// Pal detail pane (src/pals_detail.rs): the dock
    /// content inside a Pal chat.
    pals_detail: Box<pals_detail::Detail>,
    /// Last poll frame clock (toast timers).
    toast_clock: f64,
    /// What's new dialog (src/whats_new.rs).
    whats_new: whats_new::WhatsNew,
    /// Machine-network intro dialog
    /// (src/network_intro.rs).
    network_intro: network_intro::Intro,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Light,
            selected: SELECTED,
            projects: SEED_PROJECTS
                .iter()
                .map(|p| Project {
                    id: String::new(),
                    name: p.name.to_owned(),
                    path: String::new(),
                    threads: p.threads.iter().map(Thread::from).collect(),
                    archived: p.archived,
                    collapsed: false,
                    settled_open: false,
                    group: false,
                    checkout_machines: Some(Vec::new()),
                    space_id: None,
                })
                .collect(),
            recents: SEED_RECENTS.iter().map(Thread::from).collect(),
            conn: daemon::Conn::Connecting,
            hostname: String::new(),
            last_seq: 0,
            events_seen: 0,
            show_spinner: false,
            spinner_angle: 0.0,
            connecting_since: None,
            client: None,
            transcript: Vec::new(),
            slice: transcript::Slice::Live,
            hover_turn: None,
            checklist_open: false,
            stopping: false,
            image_viewer: None,
            live_epoch_ms: 0,
            orbit_ms: 0.0,
            steered_ids: Vec::new(),
            shield_shown: false,
            shield_since: None,
            open_thread: String::new(),
            pending_open: None,
            draft: TextEdit::default(),
            attachments: Vec::new(),
            next_attach_key: 1,
            group_attach: None,
            quotes: Vec::new(),
            next_quote_key: 1,
            quotes_saved: "[]".to_owned(),
            quotes_blocked: false,
            free_draft: String::new(),
            stored_drafts: Vec::new(),
            drafts_saved: "[]".to_owned(),
            drafts_blocked: false,
            draft_pals_seen: Vec::new(),
            secret_queue: Vec::new(),
            secret_form: None,
            secret_kept: Vec::new(),
            secret_seen_draft: String::new(),
            quote_editing: None,
            quote_comment: TextEdit::default(),
            stashes: stash::StashStore::default(),
            stash_deleted: None,
            stash_open: false,
            next_stash_key: 1,
            catalog: Vec::new(),
            pending_catalog_refresh: false,
            send_busy: false,
            delivery_steer: false,
            delivery_thread: String::new(),
            delivery_menu_open: false,
            send_seq: 0,
            send_text: String::new(),
            send_keys: Vec::new(),
            send_quote_ids: Vec::new(),
            send_error: None,
            agent: 1,
            model: None,
            model_id: None,
            effort: None,
            permission: 0,
            instance: None,
            target_busy: false,
            target_prev: None,
            target_thread: String::new(),
            picker_open: false,
            picker_agent: 1,
            picker_search: TextEdit::default(),
            perm_open: false,
            interaction: 0,
            draft_interaction: 0,
            interaction_open: false,
            add_menu_open: false,
            new_chat: false,
            draft_project: None,
            sent: Vec::new(),
            recall: recall::Recall::default(),
            skills: skill_text::Completion::default(),
            dock: Box::default(),
            projects_ui: Box::default(),
            settings: Box::default(),
            rest: Box::default(),
            features: Box::default(),
            sessions: Box::default(),
            edit_menu: None,
            window_focused: true,
            window_visible: true,
            reduced_motion: false,
            term_notice_seq: 0,
            toasts: agent_toasts::Toasts::default(),
            pals_ui: pals_ui::PalsUi::default(),
            pals_settings: None,
            pals_detail: Box::default(),
            toast_clock: 0.0,
            whats_new: whats_new::WhatsNew::default(),
            network_intro: network_intro::Intro::default(),
        }
    }
}

impl State {
    /// Fold one settled machines call, then the
    /// network intro's own turn-on settle (v1
    /// `setNetworkEnabled` then/catch).
    fn apply_machines(
        &mut self,
        action: &machines_rpc::MachineAction,
        result: Result<machines_rpc::MachineOutcome, String>,
    ) {
        let settle = match &result {
            Ok(_) => Ok(()),
            Err(reason) => Err(reason.as_str()),
        };
        let notice = self.network_intro.on_settle(action, settle);
        self.rest.apply_machines(action, result);
        if let Some(notice) = notice {
            self.rest.notice = Some(notice);
        }
    }

    fn thread_count(&self) -> usize {
        self.projects.iter().map(|p| p.threads.len()).sum::<usize>() + self.recents.len()
    }

    /// Machine the sidebar filter names (v1
    /// `activeMachineFilter`): the chosen filter only while
    /// that machine is still a member and several exist; a
    /// gone machine (or a lone one) filters nothing.
    pub(crate) fn active_machine(&self) -> Option<&str> {
        let ids: Vec<&str> = self.rest.machines.iter().map(|m| m.id.as_str()).collect();
        machines_rpc::active_filter_id(&ids, self.settings.machine_filter.as_deref())
    }

    /// This machine's member id, once `network.status` has
    /// landed; `None` before that (rows still paint: no
    /// filter can be active without members either).
    pub(crate) fn local_machine(&self) -> Option<&str> {
        self.rest
            .machines
            .iter()
            .find(|m| m.local)
            .map(|m| m.id.as_str())
    }

    /// Thread stays under the machine filter (v1
    /// `filterByMachine`: owner is its machine, else local).
    pub(crate) fn thread_on_machine(&self, th: &Thread) -> bool {
        machines_rpc::thread_visible(
            self.active_machine(),
            th.machine_id.as_deref(),
            self.local_machine(),
        )
    }

    /// Project stays under the machine filter (v1
    /// `filterByMachine`: free chat always, known checkouts
    /// where it has one, none recorded = local only).
    pub(crate) fn project_on_machine(&self, p: &Project) -> bool {
        machines_rpc::project_visible(
            self.active_machine(),
            p.checkout_machines.as_deref(),
            self.local_machine(),
        )
    }

    /// Project shows in the active space (v1 `inSpace`):
    /// no active space shows everything, free chat always
    /// shows, else the project's `space_id` must match.
    pub(crate) fn project_in_space(&self, p: &Project) -> bool {
        match &self.rest.active_space {
            None => true,
            Some(active) => {
                p.id == daemon::FREE_CHAT_PROJECT_ID
                    || p.space_id.as_deref() == Some(active.as_str())
            }
        }
    }

    /// An item owned by `project_id` shows in the active
    /// space (v1 `inSpace`): no project, free chat, and
    /// projects this client has not loaded always show.
    pub(crate) fn project_id_in_space(&self, project_id: &str) -> bool {
        if project_id.is_empty() || project_id == daemon::FREE_CHAT_PROJECT_ID {
            return true;
        }
        match self.projects.iter().find(|p| p.id == project_id) {
            Some(p) => self.project_in_space(p),
            None => true,
        }
    }

    /// Flat thread by sidebar index (projects then recents).
    fn thread_at(&self, idx: usize) -> Option<&Thread> {
        self.projects
            .iter()
            .flat_map(|p| p.threads.iter())
            .chain(self.recents.iter())
            .nth(idx)
    }

    fn thread_at_mut(&mut self, idx: usize) -> Option<&mut Thread> {
        self.projects
            .iter_mut()
            .flat_map(|p| p.threads.iter_mut())
            .chain(self.recents.iter_mut())
            .nth(idx)
    }

    /// Current surface snapshot for the back stack.
    fn nav_entry(&self) -> rest::NavEntry {
        rest::NavEntry {
            selected: self.selected,
            page: self.rest.page,
            new_chat: self.new_chat,
            settings_open: self.settings.open,
            schedules_open: self.settings.schedules_open,
        }
    }

    /// Record the current surface before leaving it (v1
    /// go-back: one previous selection, here a stack so
    /// repeated Alt+← walks back through threads/pages).
    fn record_nav(&mut self) {
        let entry = self.nav_entry();
        if self.rest.nav_back.last() == Some(&entry) {
            return;
        }
        self.rest.nav_back.push(entry);
        // A fresh navigation leaves the forward stack
        // behind (v1 history).
        self.rest.nav_forward.clear();
        if self.rest.nav_back.len() > 50 {
            self.rest.nav_back.remove(0);
        }
    }

    /// Open a thread by flat index: back-stack entry, unread
    /// cleared (v1 select), split pane follows/focuses.
    /// Opening a thread in another space makes that space
    /// active (v1 `reconcile` follow, `spaces/current.ts`).
    fn select_thread(&mut self, idx: usize) {
        self.select_thread_inner(idx, SelectChat::Open);
    }

    /// Swap the chat behind the current page (v1 space
    /// switch `selectChat`): no back-stack entry, page and
    /// Settings/Schedules stay as they are.
    pub(crate) fn select_thread_quiet(&mut self, idx: usize) {
        self.select_thread_inner(idx, SelectChat::BehindPage);
    }

    fn select_thread_inner(&mut self, idx: usize, mode: SelectChat) {
        let quiet = mode == SelectChat::BehindPage;
        if idx >= self.thread_count() {
            return;
        }
        // Another machine's thread: opening it here
        // (transcript/send routing over its relay) is
        // not wired yet, and sending its id to the local
        // daemon would open the wrong thing or nothing.
        // Refuse named, selection unmoved.
        if let Some(machine_id) = self.thread_at(idx).and_then(|th| th.machine_id.clone()) {
            let name = self
                .rest
                .machines
                .iter()
                .find(|m| m.id == machine_id)
                .map(|m| m.name.clone())
                .unwrap_or(machine_id);
            self.rest.notice = Some(format!(
                "That thread lives on {name}; opening it from here isn't wired yet"
            ));
            return;
        }
        if quiet && idx == self.selected && !self.new_chat {
            if let Some(th) = self.thread_at_mut(idx) {
                th.unread = false;
            }
            return;
        }
        if idx == self.selected
            && current_pal(self).is_none()
            && self.pals_ui.open_group.is_none()
            && !self.new_chat
            && self.rest.page == rest::Page::Home
            && !self.settings.open
            && !self.settings.schedules_open
        {
            if let Some(th) = self.thread_at_mut(idx) {
                th.unread = false;
            }
            return;
        }
        // Leaving a Pal chat stashes its draft on the
        // Pal and clears the card selection.
        if current_pal(self).is_some() {
            let leaving = current_thread_id(self);
            if let Some(pal) = self
                .pals_ui
                .pals
                .iter_mut()
                .find(|pal| pal.owns_thread(&leaving))
            {
                pal.draft = std::mem::take(&mut self.draft.text);
            }
            self.pals_ui.selected_pal = None;
            self.pals_ui.actions_open = false;
        }
        // Per-thread composer drafts (v1 composerDrafts):
        // stash the leaving thread's unsent text, restore
        // the arriving thread's. Leaving new chat stashes
        // the free draft the same way, so its text never
        // leaks into the arriving thread's composer.
        if self.new_chat {
            // A held key is never saved as a draft (v1).
            let held = !self.secret_queue.is_empty();
            if held {
                self.secret_queue.clear();
                self.secret_form = None;
            }
            let text = std::mem::take(&mut self.draft.text);
            self.free_draft = if held { String::new() } else { text };
            if let Some(th) = self.thread_at_mut(idx) {
                self.draft = TextEdit::new(std::mem::take(&mut th.draft));
            }
            self.secret_seen_draft = self.draft.text.clone();
        } else if idx != self.selected {
            let leaving = self.selected;
            // A held key is never saved as a draft
            // (v1): leaving drops the queue and the
            // text with it, arriving text is not
            // scanned as a fresh insert.
            let held = !self.secret_queue.is_empty();
            if held {
                self.secret_queue.clear();
                self.secret_form = None;
            }
            let text = std::mem::take(&mut self.draft.text);
            if let Some(th) = self.thread_at_mut(leaving) {
                th.draft = if held { String::new() } else { text };
            }
            if let Some(th) = self.thread_at_mut(idx) {
                self.draft = TextEdit::new(std::mem::take(&mut th.draft));
            }
            self.secret_seen_draft = self.draft.text.clone();
        }
        if !quiet {
            self.record_nav();
            self.rest.page = rest::Page::Home;
            self.settings.open = false;
            self.settings.schedules_open = false;
        }
        self.new_chat = false;
        self.pals_ui.close_group();
        // Split: picking the inactive pane's thread focuses
        // that pane (cached transcript swaps in); picking any
        // other thread loads it into the active pane.
        if self.rest.panes.len() == 2 {
            let inactive = 1 - self.rest.active_pane.min(1);
            if self.rest.panes[inactive] == idx && idx != self.selected {
                std::mem::swap(&mut self.transcript, &mut self.rest.split_cache);
                self.rest.active_pane = inactive;
            } else if let Some(pane) = self.rest.panes.get_mut(self.rest.active_pane) {
                *pane = idx;
            }
        }
        self.selected = idx;
        if let Some(th) = self.thread_at_mut(idx) {
            th.unread = false;
            // The arriving thread's mode names the chip
            // (#111); the draft pick stays separate.
            self.interaction = th.interaction;
        }
        self.interaction_open = false;
        // Looking at the thread clears its waiting toasts.
        let viewed_id = self
            .thread_at(idx)
            .map(|th| th.id.clone())
            .unwrap_or_default();
        if !viewed_id.is_empty() && self.toasts.viewed(&viewed_id) {
            notify::dismiss_group(&viewed_id);
        }
        self.request_open();
        if !quiet {
            rest::follow_space(self);
        }
    }

    /// Folds one daemon-client event into app state.
    fn apply(&mut self, event: daemon::Event) {
        match event {
            daemon::Event::Conn(conn) => {
                // Terminal subscriptions die with the socket:
                // a fresh connection re-lists (replay) while
                // the pane is open.
                match &conn {
                    daemon::Conn::Connected if self.rest.terminal_open => {
                        self.rest.term.relist();
                    }
                    daemon::Conn::Connected => {
                        self.rest.term.connection_reset();
                    }
                    _ => self.rest.term.disconnected(),
                }
                let connected = conn == daemon::Conn::Connected;
                self.conn = conn;
                if connected {
                    // v1 re-reads Pals/groups on reconnect.
                    self.pals_ui.connected();
                    // Learning rows mounted on the Memory
                    // page re-read too (v1 effect on
                    // status open).
                    if let Some(drawer) = &self.pals_settings
                        && drawer.page == pals_settings::Page::Memory
                    {
                        let read = drawer.learning_read();
                        self.pals_ui.queue(read);
                    }
                    // Chat apps page mounted: re-read
                    // its feed too (v1 effect on open).
                    if let Some(drawer) = &mut self.pals_settings
                        && drawer.page == pals_settings::Page::ChatApps
                        && let Some(read) = drawer.channels_read()
                    {
                        self.pals_ui.queue(read);
                    }
                } else {
                    self.pals_ui.disconnected();
                    if let Some(drawer) = &mut self.pals_settings {
                        drawer.disconnected();
                    }
                }
                sync_terminal_votes(self);
            }
            daemon::Event::Info {
                hostname,
                features,
                environment_id,
                scopes,
                version,
                protocol_version,
                os,
                arch,
                data_dir,
            } => {
                self.hostname = hostname.clone();
                self.settings.daemon_version = version;
                self.settings.daemon_protocol = protocol_version;
                self.settings.daemon_host = if hostname.is_empty() {
                    String::new()
                } else {
                    format!("{hostname} · {os} {arch}")
                };
                self.settings.daemon_data_dir = data_dir;
                self.features.local_features.clone_from(&features);
                self.settings.acp_supported = Some(features.iter().any(|f| f == "acp.agents.v1"));
                self.settings.worktrees_supported = features
                    .iter()
                    .any(|f| f == crate::storage_rpc::WORKTREES_FEATURE);
                self.features.queue_pause_supported =
                    features.iter().any(|f| f == "queue.pause.v1");
                self.features.pal_queue_join_supported = features::supports_pal_join(&features);
                self.settings.environment_id = environment_id;
                self.settings.access_writes = scopes.iter().any(|scope| scope == "access_write");
                sync_terminal_votes(self);
            }
            daemon::Event::Lists(lists) => self.apply_lists(&lists),
            daemon::Event::Transcript {
                thread_id,
                turns,
                requests,
                approvals,
                pins,
            } => {
                if thread_id == self.open_thread {
                    self.pals_detail.apply_approvals(&thread_id, approvals);
                    self.pals_detail.apply_pins(&thread_id, pins);
                    self.transcript = turns;
                    for turn in &mut self.transcript {
                        if self.steered_ids.contains(&turn.id) {
                            turn.steered = true;
                        }
                    }
                    self.slice = transcript::Slice::Live;
                    self.hover_turn = None;
                    self.settings.requests_open = !requests.is_empty();
                    self.settings.requests = requests;
                }
            }
            daemon::Event::Steered {
                thread_id,
                message_id,
                text,
            } => {
                if thread_id == self.open_thread {
                    if !message_id.is_empty() && !self.steered_ids.contains(&message_id) {
                        self.steered_ids.push(message_id.clone());
                    }
                    for turn in &mut self.transcript {
                        if (!message_id.is_empty() && turn.id == message_id)
                            || (!text.is_empty() && turn.user == text)
                        {
                            turn.steered = true;
                        }
                    }
                }
            }
            daemon::Event::InteractionModeChanged {
                thread_id,
                mode,
                reason,
            } => {
                // #111 approved-plan flip: row + composer pick
                // follow the daemon, guarded exactly like v1.
                for th in self
                    .projects
                    .iter_mut()
                    .flat_map(|p| p.threads.iter_mut())
                    .chain(self.recents.iter_mut())
                {
                    if th.id == thread_id
                        && let Some(next) = plan_approved_flip(th.interaction, &mode, &reason)
                    {
                        th.interaction = next;
                    }
                }
                if thread_id == self.open_thread
                    && let Some(next) = plan_approved_flip(self.interaction, &mode, &reason)
                {
                    self.interaction = next;
                    self.interaction_open = false;
                }
            }
            daemon::Event::SettingsDoc(doc) => {
                self.features.untracked = untracked_of(&doc);
                self.settings.apply_doc(doc);
            }
            daemon::Event::Schedules { rows, time_zone } => {
                // Name the project in each line once lists
                // know it (listLine: timing · project), then
                // fold: editor adoption + PastRuns reload on
                // a changed last_run (settings.rs).
                if !time_zone.is_empty() {
                    self.settings.schedules_time_zone = time_zone;
                }
                let rows = rows
                    .into_iter()
                    .map(|mut row| {
                        if row.enabled
                            && let Some(project) =
                                self.projects.iter().find(|p| p.id == row.project_id)
                        {
                            row.line = format!("{} · {}", row.line, project.name);
                        }
                        row
                    })
                    .collect();
                self.settings.apply_schedules_list(rows);
            }
            daemon::Event::DaemonSeq { seq } => {
                self.last_seq = self.last_seq.max(seq);
                self.events_seen += 1;
            }
            daemon::Event::Providers(rows) => {
                // Keep the picked agent across the seeded→live
                // swap by harness kind.
                let kind = agent_kind(self, self.agent).to_owned();
                let picker_kind = agent_kind(self, self.picker_agent).to_owned();
                let was_favorites = self.picker_agent >= agent_count(self);
                self.catalog = rows;
                if self
                    .send_error
                    .as_deref()
                    .is_some_and(|e| e.starts_with("Providers failed"))
                {
                    self.send_error = None;
                }
                let index_of = |kind: &str, fallback: usize| {
                    self.catalog
                        .iter()
                        .position(|row| row.kind == kind)
                        .unwrap_or_else(|| fallback.min(self.catalog.len().saturating_sub(1)))
                };
                if !self.catalog.is_empty() {
                    self.agent = index_of(&kind, self.agent);
                    self.picker_agent = if was_favorites {
                        self.catalog.len()
                    } else {
                        index_of(&picker_kind, self.picker_agent)
                    };
                }
            }
            daemon::Event::ProvidersFailed(reason) => {
                // Seeded catalog stands, failure named.
                self.send_error = Some(format!("Providers failed: {reason}"));
            }
            daemon::Event::SendSettled(result) => {
                self.send_busy = false;
                match result {
                    Ok(outcome) => {
                        self.sent.push(std::mem::take(&mut self.send_text));
                        // Typing while busy is the next draft.
                        if self.draft.text.trim() == self.sent.last().map_or("", String::as_str) {
                            self.draft = TextEdit::default();
                        }
                        let sent_keys = std::mem::take(&mut self.send_keys);
                        self.attachments.retain(|a| !sent_keys.contains(&a.key));
                        let sent_quotes = std::mem::take(&mut self.send_quote_ids);
                        self.quotes.retain(|q| !sent_quotes.contains(&q.id));
                        if self
                            .quote_editing
                            .is_some_and(|id| sent_quotes.contains(&id))
                        {
                            self.quote_editing = None;
                        }
                        self.send_error = None;
                        self.new_chat = false;
                        if outcome.queued {
                            // Landed in the queue: re-read it
                            // so the tray shows the row (v1
                            // loadQueue after queue.add).
                            self.features.queue_requested = false;
                        }
                        if outcome.thread_id != self.open_thread {
                            self.open_thread = outcome.thread_id.clone();
                            self.pending_open = Some(outcome.thread_id);
                            self.transcript.clear();
                        }
                    }
                    Err(reason) => {
                        self.send_error = Some(format!("Send failed: {reason}"));
                    }
                }
            }
            daemon::Event::TargetState {
                thread_id,
                from_set,
                result,
            } => {
                if from_set {
                    // Settle the switch: adopt the resolved
                    // target, or roll the pick back naming
                    // the failure. A thread switch meanwhile
                    // owns the picker now; its own get follows
                    // in daemon order, so neither adopt nor
                    // rollback may clobber it.
                    self.target_busy = false;
                    let prev = self.target_prev.take();
                    let mine = thread_id == self.target_thread;
                    self.target_thread.clear();
                    match result {
                        Ok(target) => {
                            if mine && thread_id == current_thread_id(self) {
                                adopt_target(self, &target);
                                self.send_error = None;
                            }
                        }
                        Err(reason) => {
                            if mine
                                && thread_id == current_thread_id(self)
                                && let Some(prev) = prev
                            {
                                restore(self, prev);
                            }
                            self.send_error = Some(format!("Model switch failed: {reason}"));
                        }
                    }
                } else if thread_id == current_thread_id(self) && !self.target_busy {
                    match result {
                        Ok(target) => adopt_target(self, &target),
                        Err(reason) => {
                            self.send_error = Some(format!("Model target failed: {reason}"));
                        }
                    }
                }
            }
            daemon::Event::InterruptSettled { thread_id, result } => {
                // Answered: the header unmounts when the turn
                // settles; failed: Stop is offered again and
                // the failure is named, never faked stopped.
                if let Err(reason) = result
                    && thread_id == current_thread_id(self)
                {
                    self.stopping = false;
                    self.send_error = Some(format!("Stop failed: {reason}"));
                }
            }
            daemon::Event::PermissionSettled { thread_id, result } => {
                self.target_busy = false;
                let prev = self.target_prev.take();
                let mine = thread_id == self.target_thread;
                self.target_thread.clear();
                if let Err(reason) = result {
                    if mine
                        && thread_id == current_thread_id(self)
                        && let Some(prev) = prev
                    {
                        restore(self, prev);
                    }
                    self.send_error = Some(format!("Permission switch failed: {reason}"));
                } else if mine {
                    // Picked mode stands (it may pend until
                    // the running turn settles, v1).
                    self.send_error = None;
                }
            }
            daemon::Event::InteractionSettled { thread_id, result } => {
                self.target_busy = false;
                let prev = self.target_prev.take();
                let mine = thread_id == self.target_thread;
                self.target_thread.clear();
                if let Err(reason) = result {
                    if mine
                        && thread_id == current_thread_id(self)
                        && let Some(prev) = prev
                    {
                        restore(self, prev);
                        for th in self
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.threads.iter_mut())
                            .chain(self.recents.iter_mut())
                        {
                            if th.id == thread_id {
                                th.interaction = self.interaction;
                            }
                        }
                    }
                    self.send_error = Some(format!("Interaction mode switch failed: {reason}"));
                } else if mine {
                    self.send_error = None;
                }
            }
            daemon::Event::Dock { fetch, result } => {
                self.dock.apply(&fetch, result);
                if let Some(notice) = self.dock.take_note_notice() {
                    self.rest.notice = Some(notice);
                }
                // A pull request opened from a thread is
                // followed on its own (v1 autoFollowPull),
                // unless auto-follow is off.
                if let Some((project_id, number, title, url)) = self.dock.take_created_pr() {
                    self.features.follow.auto_follow(
                        &self.settings.notify,
                        pull_follow::Target {
                            project_id,
                            number,
                            repo: None,
                        },
                        title,
                        url,
                    );
                }
            }
            daemon::Event::Search { fetch, result } => {
                self.rest.apply(&fetch, result);
            }
            daemon::Event::Terminal(terminal::In::AskHistory(page)) => {
                rest::stage_term_ask(self, page.ok());
            }
            daemon::Event::Terminal(incoming) => {
                if self.features.apply_login_terminal(&incoming) {
                    // Embedded login terminal consumed it.
                } else if let Some(line) = self.rest.term.apply(incoming)
                    && self.rest.term_input.text.is_empty()
                {
                    self.rest.term_input = TextEdit::new(&line);
                }
            }
            daemon::Event::WorkspaceChanged { thread_id } => {
                self.dock.refresh_workspace(&thread_id);
            }
            daemon::Event::NotesChanged => {
                self.dock.refresh_notes();
            }
            daemon::Event::LimitsChanged => {
                // v1 re-asks pooled cached (rail rings + Limits).
                self.features.limits_requested = false;
            }
            daemon::Event::StorageReclaimProgress(reclaim) => {
                self.settings.apply_reclaim_progress(reclaim);
            }
            daemon::Event::AccountLogin(value) => {
                self.features.account_login_changed(&value);
            }
            daemon::Event::QueueChanged { thread_id } => {
                if thread_id == self.features.queued_thread || thread_id == current_thread_id(self)
                {
                    self.features.queue_requested = false;
                }
            }
            daemon::Event::TasksList(result) => match result {
                Ok((mut tasks, footer)) => {
                    for task in &mut tasks {
                        self.name_task(task);
                    }
                    self.rest.apply_task_list(tasks, footer);
                }
                Err(reason) => {
                    self.rest.apply_task_failed(
                        &rest::TaskCall::List {
                            all_machines: false,
                        },
                        reason,
                    );
                }
            },
            daemon::Event::TaskSettled {
                call,
                result,
                mut batch,
            } => match result {
                Ok(mut task) => {
                    if let Some(task) = &mut task {
                        self.name_task(task);
                    }
                    if let Some(batch) = &mut batch {
                        for task in &mut batch.started {
                            self.name_task(task);
                        }
                    }
                    self.rest.apply_task_settled(&call, task, batch);
                }
                Err(reason) => self.rest.apply_task_failed(&call, reason),
            },
            daemon::Event::TasksChanged {
                mut task,
                deleted_id,
            } => {
                if let Some(task) = &mut task {
                    self.name_task(task);
                }
                self.rest.apply_task_changed(task, deleted_id);
            }
            daemon::Event::Machines { action, result } => {
                // v1: the status answer drives the Updates
                // follow switch; absent (older daemon) is
                // its disabled state, never a guessed off.
                if let Ok(machines_rpc::MachineOutcome::Status(status)) = &result {
                    self.settings.follow_updates = status.follow_updates;
                }
                self.apply_machines(&action, result);
            }
            daemon::Event::NetworkChanged(status) => {
                // v1 useNetwork: whole-status push applies
                // as-is (follow switch included); a
                // status-less push re-reads only while the
                // Machines pane shows.
                if let Some(status) = &status {
                    self.settings.follow_updates = status.follow_updates;
                }
                let pane = if self.settings.open && self.settings.tab == settings::MACHINES_TAB {
                    rest::MachinesPane::Showing
                } else {
                    rest::MachinesPane::Hidden
                };
                self.rest
                    .network_changed(status.map(|status| *status), pane);
            }
            daemon::Event::OutboxChanged => {
                let pane = if self.settings.open && self.settings.tab == settings::MACHINES_TAB {
                    rest::MachinesPane::Showing
                } else {
                    rest::MachinesPane::Hidden
                };
                self.rest.outbox_changed(pane);
            }
            daemon::Event::ProjectAdded { request, result } => {
                projects::settle_add(self, &request, result);
            }
            daemon::Event::RootsApplied { result } => {
                projects::settle_roots(self, result);
            }
            daemon::Event::Palette { call, result } => {
                // Space folds can move the active space
                // (create/delete/list): the chat behind the
                // page settles after the fold (v1 switch /
                // reconcile), so remember where it was.
                let space_before = self.rest.active_space.clone();
                // A settled archive drops the sidebar row
                // (the open thread stays on screen, v1); a
                // refused rename restores the prior title.
                if result.is_ok()
                    && let rest::PaletteCall::Archive { thread_id } = &*call
                    && let Some(idx) = rest::flat_thread_index(self, thread_id)
                {
                    rest::remove_thread_row(self, idx, thread_id);
                }
                if result.is_err()
                    && let rest::PaletteCall::Rename {
                        thread_id,
                        previous,
                        ..
                    } = &*call
                    && let Some(idx) = rest::flat_thread_index(self, thread_id)
                    && let Some(th) = self.thread_at_mut(idx)
                {
                    th.title = previous.clone();
                }
                if result.is_err()
                    && let rest::PaletteCall::Pin {
                        thread_id,
                        previous,
                        ..
                    } = &*call
                    && let Some(idx) = rest::flat_thread_index(self, thread_id)
                    && let Some(th) = self.thread_at_mut(idx)
                {
                    th.pinned = *previous;
                }
                if result.is_err()
                    && let rest::PaletteCall::RenameProject {
                        project_id,
                        previous,
                        ..
                    } = &*call
                    && let Some(p) = self.projects.iter_mut().find(|p| &p.id == project_id)
                {
                    p.name = previous.clone();
                }
                if result.is_ok()
                    && let rest::PaletteCall::RemoveProject { project_id, .. } = &*call
                    && let Some(pi) = self.projects.iter().position(|p| &p.id == project_id)
                {
                    rest::drop_project(self, pi);
                }
                if result.is_err()
                    && let rest::PaletteCall::Tags {
                        thread_id,
                        previous,
                        ..
                    } = &*call
                    && let Some(idx) = rest::flat_thread_index(self, thread_id)
                    && let Some(th) = self.thread_at_mut(idx)
                {
                    th.tags = previous.clone();
                }
                // A refused settle rolls the optimistic
                // settled flag back; the notice names it.
                if result.is_err() {
                    // Roll the optimistic flag back; the
                    // notice names the failure.
                    let (thread_id, settled, snoozed) = match &*call {
                        rest::PaletteCall::Settle { thread_id } => {
                            (Some(thread_id), Some(false), None)
                        }
                        rest::PaletteCall::Snooze { thread_id, .. } => {
                            (Some(thread_id), None, Some(false))
                        }
                        rest::PaletteCall::Wake { thread_id } => {
                            (Some(thread_id), None, Some(true))
                        }
                        rest::PaletteCall::Reopen { thread_id } => {
                            (Some(thread_id), Some(true), None)
                        }
                        _ => (None, None, None),
                    };
                    if let Some(thread_id) = thread_id {
                        for th in self
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.threads.iter_mut())
                            .chain(self.recents.iter_mut())
                        {
                            if &th.id == thread_id {
                                if let Some(settled) = settled {
                                    th.settled = settled;
                                }
                                if let Some(snoozed) = snoozed {
                                    th.snoozed = snoozed;
                                }
                            }
                        }
                    }
                }
                // A settled delete folds its projects to
                // `moved_to` at once (v1 `deleteSpace`; the
                // projects notification follows). A refused
                // move rolls the optimistic placement back.
                if let Ok(outcome) = &result
                    && let rest::PaletteCall::DeleteSpace { space_id, .. } = &*call
                    && let Some(moved_to) = &outcome.moved_to
                {
                    for p in &mut self.projects {
                        if p.space_id.as_deref() == Some(space_id.as_str()) {
                            p.space_id = Some(moved_to.clone());
                        }
                    }
                }
                if result.is_err()
                    && let rest::PaletteCall::PlaceProject {
                        project_id,
                        previous,
                        ..
                    } = &*call
                    && let Some(p) = self.projects.iter_mut().find(|p| &p.id == project_id)
                {
                    p.space_id = previous.clone();
                }
                // Create-then-move (v1 editor `moveProject`):
                // a settled create moves the project into
                // the new space (now active), no Undo on it.
                // A create switches to the new space (v1
                // editor `switchSpace`, after the move); a
                // delete/list that moved the active space
                // settles the chat behind the page.
                let space_settle = if result.is_ok() {
                    match &*call {
                        rest::PaletteCall::CreateSpace { .. } => Some(rest::SpaceSettle::Switch),
                        rest::PaletteCall::DeleteSpace { .. } | rest::PaletteCall::ListSpaces => {
                            Some(rest::SpaceSettle::KeepBelonging)
                        }
                        _ => None,
                    }
                } else {
                    None
                };
                let move_into = match (&*call, &result) {
                    (
                        rest::PaletteCall::CreateSpace {
                            move_project: Some(pid),
                            ..
                        },
                        Ok(_),
                    ) => Some(pid.clone()),
                    _ => None,
                };
                if matches!(
                    &*call,
                    rest::PaletteCall::SecretCatchTarget { .. }
                        | rest::PaletteCall::SecretStore { .. }
                ) {
                    apply_secret_catch_palette(self, &call, result);
                } else {
                    self.rest.apply_palette(&call, result);
                }
                if let Some(pid) = move_into
                    && let Some(space_id) = self.rest.active_space.clone()
                {
                    rest::move_project_to_space_undo(
                        self,
                        &pid,
                        &space_id,
                        rest::MoveUndo::Suppress,
                    );
                }
                if let Some(settle) = space_settle
                    && self.rest.active_space != space_before
                {
                    rest::settle_space_chat(self, space_before, settle);
                }
            }
            daemon::Event::SettingsCall { call, result } => {
                if matches!(&*call, settings::Call::Install(_)) && result.is_ok() {
                    self.pending_catalog_refresh = true;
                }
                self.settings.apply_call(&call, result);
                if let Some(notice) = self.settings.schedule_notice.take() {
                    self.rest.notice = Some(notice);
                }
            }
            daemon::Event::Sessions { call, result } => {
                let projects: Vec<(String, String)> = self
                    .projects
                    .iter()
                    .map(|project| (project.name.clone(), project.path.clone()))
                    .collect();
                if let Some(thread_id) = self.sessions.apply(&call, result, &projects) {
                    self.record_nav();
                    self.rest.page = rest::Page::Home;
                    self.settings.open = false;
                    self.settings.schedules_open = false;
                    self.new_chat = false;
                    if thread_id != self.open_thread {
                        self.open_thread = thread_id.clone();
                        self.pending_open = Some(thread_id);
                        self.transcript.clear();
                    }
                }
            }
            daemon::Event::Feature { call, result } => {
                let mut prefs = self.settings.notify.clone();
                prefs.master = self.settings.notifications;
                if let Some(announce) = self.features.apply(&call, result, &prefs) {
                    announce_notice(self, announce);
                }
                // Pricing save returned the saved document
                // (v1 setSettings): adopt it whole.
                if let Some(doc) = self.features.saved_settings.take() {
                    self.features.untracked = untracked_of(&doc);
                    self.settings.apply_doc(doc);
                }
            }
            daemon::Event::Pals { action, result } => {
                pals_settle(self, &action, result);
                prune_pal_threads(self);
            }
            daemon::Event::PalsChanged(changed) => {
                self.pals_ui.pals_changed(&changed);
                // v1 `usePalLearning` listener: re-read
                // when the change names this Pal or none.
                if let Some(drawer) = &self.pals_settings
                    && drawer.learning_changed(&changed)
                {
                    let read = drawer.learning_read();
                    self.pals_ui.queue(read);
                }
            }
            daemon::Event::PalGroupsChanged(changed) => {
                self.pals_ui.groups_changed(&changed);
            }
            daemon::Event::PalDesk {
                parent_thread_id,
                result,
            } => {
                self.pals_ui.apply_desk(&parent_thread_id, result);
            }
            daemon::Event::PalMemoryChanged(changed) => {
                for call in self.settings.memory.changed(changed.scope.as_ref()) {
                    self.settings.queue_call(settings::Call::Memory(call));
                }
            }
            daemon::Event::PalChannelsChanged => {
                self.pals_detail.channels_changed(&mut self.pals_ui);
                // The settings Chat apps page follows
                // the same feed while mounted (v1).
                if let Some(drawer) = &mut self.pals_settings
                    && drawer.page == pals_settings::Page::ChatApps
                    && let Some(read) = drawer.channels_read()
                {
                    self.pals_ui.queue(read);
                }
            }
            daemon::Event::PalChildren { parent_id, result } => {
                self.pals_detail.apply_children(&parent_id, result);
            }
            daemon::Event::PinUpdated {
                thread_id,
                message_id,
                pinned,
                pin,
            } => {
                self.pals_detail
                    .apply_pin_event(&thread_id, &message_id, pinned.into(), pin);
            }
            daemon::Event::UnpinSettled { message_id, result } => {
                self.pals_detail
                    .unpin_settled(&message_id, result.is_ok().into());
                if let Err(reason) = result {
                    // v1 toastProblem action line.
                    self.rest.notice = Some(format!("Couldn't unpin this message: {reason}"));
                }
            }
            daemon::Event::PalsRemote {
                machine_id,
                action,
                result,
            } => {
                if let Some(effect) = self.pals_ui.apply_remote(&machine_id, &action, result) {
                    pals_effect(self, effect, None);
                }
                prune_pal_threads(self);
            }
            daemon::Event::RemotePalsChanged { machine_id } => {
                self.pals_ui.remote_pals_changed(&machine_id);
            }
            daemon::Event::RemoteFeatures {
                machine_id,
                features,
            } => {
                self.pals_ui.remote_features(&machine_id, features);
            }
            daemon::Event::Agent(event) => {
                let thread_id = event
                    .get("thread_id")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                // Personal mention reminder (v1
                // `noteMentionEvent`): a group thread's
                // `@you` the reader is not looking at.
                if current_thread_id(self) != thread_id
                    && let Some(th) = self
                        .projects
                        .iter()
                        .flat_map(|p| &p.threads)
                        .chain(&self.recents)
                        .find(|th| th.id == thread_id)
                    && let Some(reminder) =
                        attention::reminder_from_event(&event, th.group_members.into())
                {
                    attention::add_reminder(&mut self.projects_ui.mentions, reminder);
                }
                let known = known_thread(self, &thread_id);
                let agent = known
                    .as_ref()
                    .map_or_else(|| "The agent".into(), |(_, _, kind)| toast_agent(kind));
                if let Some(raw) = agent_toasts::parse(&event, &agent) {
                    let resolved = matches!(raw, agent_toasts::Raw::Resolved { .. });
                    let enabled = self.settings.doc.is_none() || self.settings.notifications;
                    let allowed = match &raw {
                        agent_toasts::Raw::Notice { kind, .. } => {
                            kind.allowed(agent_toasts::Prefs {
                                enabled,
                                needs_you_only: self.settings.notifications_needs_you_only,
                            })
                        }
                        _ => true,
                    };
                    let deliveries = self.toasts.apply(
                        raw,
                        agent_toasts::Gate {
                            known: known.is_some(),
                            allowed,
                        },
                    );
                    if resolved {
                        notify::dismiss_group(&thread_id);
                    }
                    for delivery in deliveries {
                        deliver_agent(self, delivery);
                    }
                }
            }
            daemon::Event::ExportFetched {
                thread_id,
                export_id,
                result,
            } => {
                if let Some(notice) = self
                    .features
                    .apply_export_fetch(&thread_id, &export_id, result)
                {
                    self.rest.notice = Some(notice);
                }
            }
            daemon::Event::ImageFetched { fetch, result } => {
                // Only the viewer still waiting on this
                // exact fetch takes the answer; a closed
                // or reopened viewer drops it.
                let fallback = match &mut self.image_viewer {
                    Some(viewer) if viewer.wants(&fetch) => viewer.settle(result),
                    _ => None,
                };
                if let Some(fallback) = fallback {
                    send_image_fetch(self, fallback);
                }
            }
            daemon::Event::SkillText { call, result } => match *call {
                skill_text::Call::List { key, .. } => {
                    if self.skills.loading_key.as_deref() == Some(key.as_str()) {
                        self.skills.loading_key = None;
                    }
                    // A failed list reads as no
                    // skills for this context (v1
                    // catalog catch), never a spinner.
                    self.skills.catalog = result
                        .map(|value| skill_text::parse_skills(&value))
                        .unwrap_or_default();
                    self.skills.catalog_key = key;
                }
                skill_text::Call::Read {
                    name, start, typed, ..
                } => {
                    self.skills.inserting = None;
                    match result {
                        Ok(value) => {
                            let read = skill_text::parse_read(&value);
                            match skill_text::insertion(
                                &name,
                                &read,
                                &self.draft.text.clone(),
                                start,
                                &typed,
                            ) {
                                Ok((from, to, body)) => {
                                    // One undoable edit
                                    // (v1 token editor
                                    // edit): trigger out,
                                    // body in, caret after.
                                    self.draft.set_selection(from, to);
                                    self.draft.insert(&body);
                                }
                                Err(refusal) => self.rest.notice = Some(refusal),
                            }
                        }
                        Err(reason) => {
                            self.rest.notice =
                                Some(format!("Couldn't insert {name} as text: {reason}"));
                        }
                    }
                }
            },
            daemon::Event::UploadSettled { key, result } => {
                if settle_group_upload(self, key, &result) {
                    // The group batch took it.
                } else if let Some(att) = self.attachments.iter_mut().find(|a| a.key == key) {
                    att.state = match result {
                        Ok(asset) => AttachState::Ready {
                            asset_id: asset.id,
                            media_type: if asset.media_type.is_empty() {
                                media_type_for(&att.name).to_owned()
                            } else {
                                asset.media_type
                            },
                            size: asset.size,
                        },
                        Err(reason) => AttachState::Failed(reason),
                    };
                }
            }
        }
    }

    /// Names a live task's project from the lists (v1
    /// `projectName`); global/unknown paints "Global".
    fn name_task(&self, task: &mut rest::Task) {
        if !task.project_id.is_empty() {
            task.project = self
                .projects
                .iter()
                .find(|p| p.id == task.project_id)
                .map_or_else(|| "Global".to_owned(), |p| p.name.clone());
        }
    }

    /// Replace semantics: cards land in the
    /// reader's order (v1 `orderProjects` over
    /// nav `projectOrder`; unmentioned projects
    /// follow alphabetically). Free chats land
    /// in Recents; child/archived threads hide.
    fn apply_lists(&mut self, lists: &daemon::Lists) {
        self.last_seq = self.last_seq.max(lists.head_seq);
        // Selection follows its thread across the
        // reorder/refresh shuffle, by daemon id.
        let selected_id = self
            .thread_at(self.selected)
            .map(|th| th.id.clone())
            .filter(|id| !id.is_empty());
        // Local read/settle signals survive a list refresh
        // by thread id (unread is a client signal in v1;
        // settled also folds the daemon's `older_at`).
        let prior: Vec<(String, bool, bool, String)> = self
            .projects
            .iter()
            .flat_map(|p| p.threads.iter())
            .chain(self.recents.iter())
            .filter(|th| !th.id.is_empty())
            .map(|th| (th.id.clone(), th.unread, th.settled, th.draft.clone()))
            .collect();
        // Rows kept whole for an incomplete list (below):
        // (owning project id, None = recents).
        let prior_rows: Vec<(Option<String>, Thread)> = self
            .projects
            .iter()
            .flat_map(|p| {
                p.threads
                    .iter()
                    .map(|th| (Some(p.id.clone()), th.clone()))
                    .collect::<Vec<_>>()
            })
            .chain(self.recents.iter().map(|th| (None, th.clone())))
            .filter(|(_, th)| !th.id.is_empty())
            .collect();
        // Comparison runs labelled over the whole list
        // (archived/inbound excluded inside, #1888), so a
        // run hidden by a filter still counts in the set.
        let compare_labels = daemon::comparison_labels(&lists.threads);
        // Stored drafts (v1 drafts.ts) restore onto
        // rows with no in-session draft; the live
        // thread is excluded, its composer text is
        // the source and a cleared draft must not
        // resurrect from the store.
        let stored_drafts = self.stored_drafts.clone();
        let live_id = if self.new_chat {
            String::new()
        } else {
            current_thread_id(self)
        };
        let row = |t: &daemon::ThreadRow| {
            let kept = prior.iter().find(|(id, _, _, _)| id == &t.id);
            Thread {
                id: t.id.clone(),
                title: t.title.clone(),
                status: if t.pending {
                    Status::Pending
                } else if t.running {
                    Status::Running
                } else if t.failed {
                    Status::Failed
                } else {
                    // Pinned is its own field now; the
                    // status word stays Idle so a running
                    // pinned thread keeps both truths.
                    Status::Idle
                },
                unread: kept.is_some_and(|(_, unread, _, _)| *unread),
                settled: t.settled || kept.is_some_and(|(_, _, settled, _)| *settled),
                snoozed: t.snoozed,
                snoozed_until: t.snoozed_until.clone(),
                snoozed_indefinitely: t.snoozed_indefinitely,
                cwd: t.cwd.clone(),
                model: t.model.clone(),
                machine_id: t.machine_id.clone(),
                own_project_id: t.own_project_id.clone(),
                own_project_name: t.own_project_name.clone(),
                machine_offline: t.machine_offline,
                draft: {
                    let held = kept.map_or_else(String::new, |(_, _, _, draft)| draft.clone());
                    if held.is_empty() && t.id != live_id && t.machine_id.is_none() {
                        drafts::text_for(&stored_drafts, &drafts::thread_key(&t.id))
                            .unwrap_or_default()
                            .to_owned()
                    } else {
                        held
                    }
                },
                worktree_branch: t.worktree_branch.clone(),
                worktree_path: t.worktree_path.clone(),
                updated_at: t.updated_at.clone(),
                provider_kind: t.provider_kind.clone(),
                interaction: interaction_index(&t.interaction_mode),
                problem: t.problem,
                archived: t.archived,
                compare_label: compare_labels.get(&t.id).cloned(),
                parent_thread_id: t.parent_thread_id.clone(),
                subagent: t.subagent,
                last_seq: t.last_seq,
                pinned: t.pinned,
                group_members: t.group_members,
                tags: t.tags.clone(),
            }
        };
        // Pal-owned threads stay out of the ordinary
        // lists (v1 `palThreadIds`); their live state
        // feeds the Pal marks instead.
        let pal_ids = self.pals_ui.pal_thread_ids();
        // Incomplete list: marks for unnamed Pal threads
        // survive; absence proves nothing (v1 9f61367).
        let named: Vec<&str> = lists.threads.iter().map(|t| t.id.as_str()).collect();
        let kept_marks = |prior: &[String]| -> Vec<String> {
            if lists.complete {
                Vec::new()
            } else {
                prior
                    .iter()
                    .filter(|id| !named.contains(&id.as_str()))
                    .cloned()
                    .collect()
            }
        };
        let kept_running = kept_marks(&self.pals_ui.running_threads);
        let kept_waiting = kept_marks(&self.pals_ui.waiting_threads);
        self.pals_ui.running_threads = lists
            .threads
            .iter()
            .filter(|t| t.running && pal_ids.contains(&t.id))
            .map(|t| t.id.clone())
            .chain(kept_running)
            .collect();
        self.pals_ui.waiting_threads = lists
            .threads
            .iter()
            .filter(|t| t.pending && pal_ids.contains(&t.id))
            .map(|t| t.id.clone())
            .chain(kept_waiting)
            .collect();
        self.pals_ui.refresh_marks();
        self.pals_ui.fold_desk_live(&lists.threads);
        let visible = |t: &daemon::ThreadRow| !t.child && !t.archived && !pal_ids.contains(&t.id);
        // Card fold state is a client signal (v1 nav store):
        // a refresh must not reopen every collapsed card.
        // Optimistic adds (empty id) survive until their
        // settle, unless the daemon list already carries
        // that folder (then the real row owns it).
        let folds: Vec<(String, bool, bool)> = self
            .projects
            .iter()
            .filter(|p| !p.id.is_empty())
            .map(|p| (p.id.clone(), p.collapsed, p.settled_open))
            .collect();
        // Only a card whose add is still in flight counts:
        // seeded fixture cards also carry empty ids and must
        // never survive the first live list.
        let optimistic: Vec<Project> = self
            .projects
            .iter()
            .filter(|p| {
                p.id.is_empty()
                    && (self
                        .projects_ui
                        .pending_adds
                        .iter()
                        .any(|req| req.path == p.path && req.name == p.name)
                        || (p.group
                            && self
                                .projects_ui
                                .sheet
                                .as_ref()
                                .is_some_and(|sheet| sheet.busy)))
                    && !lists
                        .projects
                        .iter()
                        .any(|row| row.path == p.path && !p.path.is_empty())
            })
            .cloned()
            .collect();
        // Merged lists (v1 ListMerger): other machines'
        // lists arrive in `lists.remote` (relay-fetched,
        // cached offline) and fold through the seam —
        // one row per logical project, remote threads
        // under it tagged with their machine, glyphs
        // paint from the tag. Remote-only projects land
        // in the default space (replicated placements
        // owed). Before `network.status` lands there is
        // no local id to merge under, and no remote
        // lists either. Delegated remote children stay
        // unlisted until nesting lands (merged.children
        // dropped here, named in docs/mach-r52.md).
        let default_space = self
            .rest
            .spaces
            .iter()
            .find(|space| space.is_default)
            .map(|space| space.id.clone());
        let (project_rows, remote_threads) = match self.local_machine() {
            Some(local) => {
                let merged = merged::merge_lists(
                    local,
                    &lists.projects,
                    &lists.remote,
                    default_space.as_deref(),
                );
                (merged.projects, merged.threads)
            }
            None => (lists.projects.clone(), Vec::new()),
        };
        let all_threads: Vec<daemon::ThreadRow> = lists
            .threads
            .iter()
            .cloned()
            .chain(remote_threads)
            .collect();
        self.projects = project_rows
            .iter()
            .map(|p| {
                let fold = folds.iter().find(|(id, _, _)| id == &p.id);
                Project {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    path: p.path.clone(),
                    threads: all_threads
                        .iter()
                        .filter(|t| visible(t) && t.project_id == p.id)
                        .map(row)
                        .collect(),
                    archived: lists.archived_projects.contains(&p.id),
                    collapsed: fold.is_some_and(|(_, collapsed, _)| *collapsed),
                    settled_open: fold.is_some_and(|(_, _, open)| *open),
                    group: p.group,
                    checkout_machines: p.checkout_machines.clone(),
                    space_id: p.space_id.clone(),
                }
            })
            .chain(optimistic)
            .collect();
        projects::sort_projects(&mut self.projects, &self.projects_ui.project_order);
        self.recents = all_threads
            .iter()
            .filter(|t| visible(t) && t.project_id == daemon::FREE_CHAT_PROJECT_ID)
            .map(row)
            .collect();
        // Incomplete `threads.list` (v1 9f61367
        // `complete: false`): unnamed prior rows keep
        // their place, draft and unread instead of being
        // pruned; a complete list still replaces wholesale
        // so deletions propagate.
        if !lists.complete {
            for (project_id, th) in prior_rows {
                if all_threads.iter().any(|t| t.id == th.id) {
                    continue;
                }
                match project_id {
                    Some(pid) => {
                        if let Some(p) = self.projects.iter_mut().find(|p| p.id == pid) {
                            p.threads.push(th);
                        }
                    }
                    None => self.recents.push(th),
                }
            }
        }
        // Task rows may have landed before the lists named
        // their projects; rename from the fresh lists.
        for i in 0..self.rest.tasks.len() {
            let mut task = self.rest.tasks[i].clone();
            self.name_task(&mut task);
            self.rest.tasks[i].project = task.project;
        }
        if let Some(id) = &selected_id
            && let Some(at) = rest::flat_thread_index(self, id)
        {
            self.selected = at;
        }
        let count = self.thread_count();
        if count == 0 {
            self.selected = 0;
        } else if self.selected >= count {
            self.selected = count - 1;
        }
        // First lists after a restart: the selected
        // thread's restored draft enters the
        // composer (later refreshes exclude the
        // live thread above, so this cannot
        // resurrect a cleared draft).
        if !self.new_chat && self.draft.text.is_empty() && self.open_thread.is_empty() {
            let selected = self.selected;
            if let Some(th) = self.thread_at_mut(selected)
                && !th.draft.is_empty()
            {
                self.draft = TextEdit::new(std::mem::take(&mut th.draft));
                self.secret_seen_draft = self.draft.text.clone();
            }
        }
        // A daemon-side mode change (plan approved)
        // renames the chip on the next list; an in-flight
        // pick or the new-chat draft is never clobbered.
        if !self.new_chat && !self.target_busy {
            let tid = current_thread_id(self);
            if let Some(th) = self
                .projects
                .iter()
                .flat_map(|p| p.threads.iter())
                .chain(self.recents.iter())
                .find(|th| th.id == tid && !tid.is_empty())
            {
                self.interaction = th.interaction;
            }
        }
        // Split panes naming threads the refresh dropped
        // close instead of pointing at another row.
        if self.rest.panes.iter().any(|&pane| pane >= count) {
            self.rest.panes.clear();
            self.rest.split_cache.clear();
            self.rest.active_pane = 0;
        }
        // First-run gate (v1 `useOnboardingGate`): lists
        // have landed, so brand-new installs open the flow
        // and returning users get the completion mark.
        onboarding::startup_gate(self, lists.projects.len(), lists.threads.len());
        self.request_open();
    }

    /// Asks the daemon client for the selected thread's
    /// transcript (no-op for seed rows without an id).
    fn request_open(&mut self) {
        // An open Pal conversation is not in the lists;
        // a refresh never yanks it to the selection.
        if !self.new_chat && self.pals_ui.pal_for_thread(&self.open_thread).is_some() {
            return;
        }
        // An open desk child is in no list either.
        if !self.new_chat
            && !self.open_thread.is_empty()
            && self
                .pals_ui
                .desk_live
                .iter()
                .chain(self.pals_ui.desk_fetched.iter())
                .any(|task| task.id == self.open_thread)
        {
            return;
        }
        let selected = self
            .projects
            .iter()
            .flat_map(|p| p.threads.iter())
            .chain(self.recents.iter())
            .nth(self.selected);
        if selected.is_some_and(|t| t.machine_id.is_some()) {
            return;
        }
        let id = selected.map(|t| t.id.clone()).unwrap_or_default();
        if !id.is_empty() && id != self.open_thread {
            self.open_thread = id.clone();
            self.pending_open = Some(id);
            self.transcript.clear();
        }
    }
}

fn selected_title(s: &State) -> &str {
    if let Some(pal) = current_pal(s) {
        return pal.display_name();
    }
    if let Some(task) = s
        .pals_ui
        .desk_live
        .iter()
        .chain(s.pals_ui.desk_fetched.iter())
        .find(|task| task.id == s.open_thread && !s.new_chat)
        && !task.title.is_empty()
    {
        return &task.title;
    }
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .nth(s.selected)
        .map_or("New chat", |t| t.title.as_str())
}

/// Machine-row / banner / unavailable Reconnect: cut the
/// backoff and retry now; a dead client thread is named.
fn reconnect(s: &mut State) {
    if let Some(client) = &s.client
        && client.commands.send(daemon::Command::Reconnect).is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
    }
}

pub(crate) fn label(s: &str, size: f32, weight: f32, color: Color) -> El {
    text(s.to_owned()).font(font(size, weight)).color(color)
}

/// 24px icon-button, glyph 15 (v1 sm icon-button,
/// audit §2.1/§2.3: 24px buttons, glyph 15).
fn icon_button(key: &str, glyph: &'static Icon, t: Tokens, color: Color) -> El {
    icon_button_glyph(key, glyph, 15.0, t, color)
}

fn icon_button_glyph(key: &str, glyph: &'static Icon, size: f32, t: Tokens, color: Color) -> El {
    el().key(key.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.037))
        .child(icon(glyph, size).color(color))
}

/// Icon button with a press handler (projects org controls).
fn press_button(
    key: &str,
    glyph: &'static Icon,
    t: Tokens,
    color: Color,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    icon_button(key, glyph, t, color)
        .role("button")
        .label(key.to_owned())
        .on_press(on_press)
}

/// 28px titlebar chrome button, glyph 16 (ref ink 14).
fn chrome_button(key: &str, glyph: &'static Icon, t: Tokens, color: Color) -> El {
    el().key(key.to_owned())
        .size(28.0, 28.0)
        .radius(7.0)
        .center()
        .hover(t.wash(0.037))
        .child(icon(glyph, 16.0).color(color))
}

/// Active right-sidebar toggle: 28px tinted pill, accent
/// glyph (dock/terminal refs x1232-1259 y9-36).
fn dock_toggle(t: Tokens) -> El {
    el().key("tb-dock")
        .role("button")
        .label("Toggle right sidebar")
        .size(28.0, 28.0)
        .radius(9.0)
        .center()
        .fill(hue(if t.dark { 0x0046_4B3B } else { 0x00C6_D1D5 }))
        .hover(t.wash(0.08))
        .on_press(|s: &mut State| s.dock.toggle())
        // Solid glyph: at alpha 0.85 the square glyph
        // painted cores 152/167/110 dark and 97/150/200
        // light vs ref 179/203/126 and 65/132/196
        // (6b5042c dock refs, x1240-1253 y16-29); the
        // 0.85 was compensation for the old half-pixel
        // 18x16 rect, solid lands closer both themes.
        .child(icon(&PANEL_R, 16.0).color(hue(if t.dark { 0x00E7_FF9E } else { 0x0000_5FBC })))
}

fn titlebar(s: &State, t: Tokens) -> El {
    // v1 order: sidebar toggle, app menu (88 wide, logo + 17/700
    // wordmark + chevron), back/forward arrows (disabled: dimmed).
    let left = row()
        .key("titlebar-left")
        .w(308.0)
        .h_full()
        .items_center()
        // Toggle/wordmark/arrows paint 5px right of
        // the unadjusted flow in the refs.
        .pl(13.0)
        .child(
            el().key("tb-panel")
                .size(28.0, 28.0)
                .radius(7.0)
                .center()
                .hover(t.wash(0.037))
                .child(icon(&PANEL, 16.0).color(t.panel_chrome())),
        )
        .child(
            row()
                .key("app-menu")
                .role("button")
                .label("Koko")
                .w(88.0)
                .h(28.0)
                .items_center()
                .gap(4.0)
                .pl(4.0)
                .pr(4.0)
                .radius(7.0)
                .hover(t.wash(0.037))
                .child(icon(&LOGO, 16.0).color(t.text))
                .child(label("Koko", 17.0, 700.0, t.text))
                .child(icon(&CHEV_D, 12.0).color(t.chrome())),
        )
        .child(
            chrome_button("tb-back", &ARROW_L, t, t.chrome())
                .role("button")
                .label("Go back")
                .on_press(|s: &mut State| {
                    rest::go_back(s);
                }),
        )
        .child(
            chrome_button(
                "tb-forward",
                &ARROW_R,
                t,
                if s.rest.nav_forward.is_empty() {
                    t.dim(if t.dark { 0.13 } else { 0.16 })
                } else {
                    t.chrome()
                },
            )
            .role("button")
            .label("Go forward")
            .on_press(|s: &mut State| {
                rest::go_forward(s);
            }),
        );
    let divider = el()
        .key("titlebar-divider")
        .size(1.0, 20.0)
        .fill(t.dim(0.10));
    let title = if s.pals_ui.open_group_record().is_some() {
        // v1 group title bar: no thread title (the
        // floating chip carries the name).
        row().key("titlebar-title").items_center().pl(25.0)
    } else {
        match current_pal(s) {
            // A Pal conversation shows the Pal, not the
            // thread title (v1 TitleBar + PalHeader).
            Some(pal) => pals_ui::chat_header(pal, pal_mark_live(s, pal), t),
            None => row()
                .key("titlebar-title")
                .items_center()
                .gap(6.0)
                .pl(25.0)
                .child(icon(&MARK, 16.0).color(CLAUDE))
                // Weight 500 measured worse (+79/+98 bad px in
                // the title band vs 04b022b); 400 stays.
                .child(label(selected_title(s), 14.0, 400.0, t.text)),
        }
    };
    // Pal chat title actions replace Hand off / the
    // coding-thread menu (v1 PalTitleActions): actions
    // menu + Pal details dock toggle.
    let right = if s.pals_ui.open_group_record().is_some() {
        // v1 `GroupTitleActions`: actions menu + group
        // details dock toggle.
        row()
            .key("titlebar-right")
            .items_center()
            .gap(8.0)
            .pr(20.0)
            .child(
                chrome_button("group-actions-button", &DOTS, t, t.chrome())
                    .role("button")
                    .label("Group actions")
                    .on_press(|s: &mut State| {
                        s.pals_ui.group_actions_open = !s.pals_ui.group_actions_open;
                    }),
            )
            .child(
                chrome_button("tb-dock", &PANEL_R, t, t.chrome())
                    .role("button")
                    .label("Toggle Group details")
                    .on_press(|s: &mut State| s.dock.toggle()),
            )
            .child(chrome_button("tb-window", &WINDOW, t, t.chrome()))
    } else if current_pal(s).is_some() {
        row()
            .key("titlebar-right")
            .items_center()
            .gap(8.0)
            .pr(20.0)
            .child(
                chrome_button("pal-actions", &DOTS, t, t.chrome())
                    .role("button")
                    .label("Pal actions")
                    .on_press(|s: &mut State| {
                        s.pals_ui.actions_open = !s.pals_ui.actions_open;
                    }),
            )
            .child(
                chrome_button("tb-dock", &PANEL_R, t, t.panel_chrome())
                    .role("button")
                    .label("Toggle Pal details")
                    .on_press(|s: &mut State| s.dock.toggle()),
            )
            .child(chrome_button("tb-window", &WINDOW, t, t.panel_chrome()))
    } else {
        row()
            .key("titlebar-right")
            .items_center()
            .gap(8.0)
            .pr(20.0)
            .child(
                row()
                    .items_center()
                    .gap(7.0)
                    .mr(12.0)
                    .child(icon(&SWAP, 16.0).color(t.dim(if t.dark { 0.78 } else { 0.58 })))
                    .child(label("Hand off", 13.0, 400.0, t.dim(0.72))),
            )
            .child(thread_actions_button("tb-more", s, t))
            .child(
                chrome_button("tb-dock", &PANEL_R, t, t.panel_chrome())
                    .role("button")
                    .label("Toggle right sidebar")
                    .on_press(|s: &mut State| s.dock.toggle()),
            )
            .child(chrome_button("tb-window", &WINDOW, t, t.panel_chrome()))
    };
    if s.settings.open || s.settings.schedules_open || s.rest.page != rest::Page::Home {
        let crumb = if s.settings.open {
            format!("Settings  /  {}", s.settings.tab_label())
        } else if s.settings.schedules_open {
            "Schedules".to_owned()
        } else if s.rest.page == rest::Page::Tasks {
            // v1 tasks header lives in the titlebar row:
            // filter label left, view/Display controls right
            // (62b5248 ref), not inside the content card.
            rest::tasks_title(s).to_owned()
        } else {
            // Usage is the only other rail page; it
            // painted the Tasks title until the seeded
            // usage-profile scene showed it.
            "Usage".to_owned()
        };
        // Settings drops the chrome buttons (v1 refs: wordmark
        // only, dim breadcrumb); rail pages keep them with a
        // divider + 14/500 page title.
        let (left, crumb_el) = if s.settings.open {
            (
                row()
                    .key("titlebar-left")
                    .w(308.0)
                    .h_full()
                    .items_center()
                    // Settings wordmark at x20 in the
                    // refs, not inset past the rail.
                    .pl(13.0)
                    .child(
                        row()
                            .key("app-menu")
                            .role("button")
                            .label("Koko")
                            .w(88.0)
                            .h(28.0)
                            .items_center()
                            .gap(4.0)
                            .pl(4.0)
                            .pr(4.0)
                            .radius(7.0)
                            .hover(t.wash(0.037))
                            .child(icon(&LOGO, 16.0).color(t.text))
                            .child(label("Koko", 17.0, 700.0, t.text))
                            .child(icon(&CHEV_D, 12.0).color(t.chrome())),
                    ),
                label(&crumb, 12.0, 400.0, t.dim(0.62))
                    .key("settings-breadcrumb")
                    .pl(20.0),
            )
        } else {
            (
                left,
                row()
                    .items_center()
                    .child(el().size(1.0, 20.0).fill(t.dim(0.10)))
                    .child(
                        label(&crumb, 14.0, 500.0, t.text)
                            .key("settings-breadcrumb")
                            .pl(20.0),
                    ),
            )
        };
        let mut bar = row()
            .key("titlebar")
            .h(46.0)
            .w_full()
            .items_center()
            .fill(t.frame)
            .child(left)
            .child(crumb_el)
            .child(el().grow(1.0));
        if s.rest.page == rest::Page::Tasks && !s.settings.open {
            bar = bar.child(rest::tasks_header_controls(s, t));
        }
        return bar;
    }
    if s.new_chat {
        return row()
            .key("titlebar")
            .h(46.0)
            .w_full()
            .items_center()
            .fill(t.frame)
            .child(left)
            .child(el().grow(1.0))
            .child(
                row()
                    .pr(20.0)
                    .child(chrome_button("tb-window", &WINDOW, t, t.panel_chrome())),
            );
    }
    if s.rest.terminal_open && !s.dock.open {
        // Terminal pane open (49fe014 ref): plain thread
        // title, Hand off gives way to the dock-open
        // cluster (swap, overflow, panel, active pill).
        let cluster = row()
            .key("titlebar-right")
            .items_center()
            .gap(8.0)
            .pr(20.0)
            .child(chrome_button(
                "tb-swap",
                &SWAP,
                t,
                t.dim(if t.dark { 0.78 } else { 0.58 }),
            ))
            .child(thread_actions_button("tb-term", s, t))
            .child(chrome_button("tb-split", &PANEL_R, t, t.panel_chrome()))
            .child(dock_toggle(t));
        return row()
            .key("titlebar")
            .h(46.0)
            .w_full()
            .items_center()
            .fill(t.frame)
            .child(left)
            .child(divider)
            .child(title)
            .child(el().grow(1.0))
            .child(cluster);
    }
    if s.dock.open {
        // Dock open: thread becomes a tab pill, Hand off gives
        // way to the window icon cluster (dock refs).
        let pill = row()
            .key("titlebar-tab")
            .h(30.0)
            .items_center()
            .gap(6.0)
            .px(8.0)
            .ml(19.0)
            .radius(9.0)
            .fill(t.wash(0.05))
            .child(
                pals_ui::thread_avatar(&s.pals_ui, &current_thread_id(s), 18.0, t)
                    .unwrap_or_else(|| icon(&MARK, 14.0).color(CLAUDE)),
            )
            .child(label(selected_title(s), 13.0, 500.0, t.text));
        let cluster = row()
            .key("titlebar-right")
            .items_center()
            .gap(8.0)
            .pr(20.0)
            .child(chrome_button(
                "tb-swap",
                &SWAP,
                t,
                t.dim(if t.dark { 0.78 } else { 0.58 }),
            ))
            .child(thread_actions_button("tb-term", s, t))
            .child(chrome_button("tb-split", &PANEL_R, t, t.panel_chrome()))
            .child(dock_toggle(t));
        return row()
            .key("titlebar")
            .h(46.0)
            .w_full()
            .items_center()
            .fill(t.frame)
            .child(left)
            .child(divider)
            .child(pill)
            .child(chrome_button("tb-new-tab", &PLUS, t, t.chrome()).ml(6.0))
            .child(el().grow(1.0))
            .child(cluster);
    }
    row()
        .key("titlebar")
        .h(46.0)
        .w_full()
        .items_center()
        .fill(t.frame)
        .child(left)
        .child(divider)
        .child(title)
        .child(el().grow(1.0))
        .child(right)
}

/// One ring arc as a Rune icon. Icon bodies are
/// `&'static str`, so each distinct arc (half x fill
/// quantized to 0.5%) is leaked once into a bounded
/// cache (<= 402 bodies); the path itself is v1's
/// `ringArc` geometry (`features::ring_arc_path`).
fn ring_icon(half: Option<features::RailHalf>, fraction: f64) -> &'static Icon {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(u8, u16), &'static Icon>>> = OnceLock::new();
    let half_key = match half {
        None => 0,
        Some(features::RailHalf::Top) => 1,
        Some(features::RailHalf::Bottom) => 2,
    };
    #[expect(clippy::cast_possible_truncation, reason = "quantized 0..=200")]
    #[expect(clippy::cast_sign_loss, reason = "clamped fraction")]
    let step = (fraction.clamp(0.0, 1.0) * 200.0).round() as u16;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = match cache.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.entry((half_key, step)).or_insert_with(|| {
        let path = features::ring_arc_path(half, f64::from(step) / 200.0);
        let body: &'static str = Box::leak(
            format!(
                "<path d=\"{path}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"/>"
            )
            .into_boxed_str(),
        );
        let name: &'static str =
            Box::leak(format!("rail-ring-{half_key}-{step}").into_boxed_str());
        Box::leak(Box::new(Icon {
            name,
            view: 24.0,
            body,
        }))
    })
}

/// Plan-usage rings at the rail foot (v1 `RailUsage`,
/// 593bf23 + 2986c5c): one 36px ring per provider with
/// limits, 5h arc (40%) above the 11px logo and Weekly
/// arc (60%) below, tightest reading per window, fill by
/// the reader's direction, tone near a limit, stale
/// dimmed to half. Click opens Usage > Limits. Hover
/// card and untracked-provider filtering are owed
/// (docs/usage-limits.md); no limits = no rings (v1).
fn rail_usage(s: &State, t: Tokens) -> El {
    let Some(limits) = &s.features.limits else {
        return el().size(0.0, 0.0);
    };
    let now = daemon::now_unix();
    let mut col_ = col().key("rail-usage-rings").items_center().gap(6.0);
    let mut any = false;
    for (kind, cards) in limits.groups() {
        // Default account's entry (v1 railEntries), else first.
        let Some(card) = cards
            .iter()
            .find(|c| c.account.is_some_and(|a| a.is_default))
            .or_else(|| cards.first())
        else {
            continue;
        };
        any = true;
        let entry = card.entry;
        let windows = features::rail_windows(entry, now);
        let stale = windows.iter().all(|w| w.used.is_none()) || features::limits_stale(entry, now);
        let description = windows
            .iter()
            .map(|w| {
                let reading = w.used.map_or_else(
                    || "unavailable".to_owned(),
                    features::limit_screen_reader_text,
                );
                if w.label.is_empty() {
                    reading
                } else {
                    format!("{} {reading}", w.label)
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let mut ring = el().size(24.0, 24.0);
        for window in &windows {
            let fill = window.used.map_or(0.0, |used| {
                features::limit_fill_percent(used, s.features.limits_fill)
            });
            ring = ring.child(
                icon(ring_icon(window.half, 1.0), 24.0)
                    .color(t.dim(0.12))
                    .absolute(0.0, 0.0),
            );
            if fill > 0.0 {
                let tone = match window.used.map(features::limit_tone) {
                    Some("critical") => t.red,
                    Some("warning") => Color::srgb(0x00B7_791F),
                    _ => t.dim(0.62),
                };
                ring = ring.child(
                    icon(ring_icon(window.half, fill / 100.0), 24.0)
                        .color(tone)
                        .absolute(0.0, 0.0),
                );
            }
        }
        let mark = match AGENT_KINDS.iter().position(|k| *k == kind) {
            Some(agent) => agent_mark_sized(agent, t, 11.0),
            None => label(
                &kind
                    .chars()
                    .next()
                    .map_or_else(|| "?".into(), |c| c.to_uppercase().collect::<String>()),
                11.0,
                600.0,
                t.dim(0.62),
            ),
        };
        ring = ring.child(
            el().size(24.0, 24.0)
                .center()
                .absolute(0.0, 0.0)
                .child(mark),
        );
        col_ = col_.child(
            el().key(format!("rail-usage-{kind}"))
                .role("button")
                .label(format!("{}: {description}", features::provider_name(&kind)))
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| {
                    s.record_nav();
                    s.settings.open = false;
                    s.settings.schedules_open = false;
                    s.rest.page = rest::Page::Usage;
                    s.features.limits_tab = true;
                    s.features.limits_requested = false;
                })
                .child(ring.opacity(if stale { 0.5 } else { 1.0 })),
        );
    }
    if any { col_ } else { el().size(0.0, 0.0) }
}

fn rail(s: &State, t: Tokens) -> El {
    // v1 rail order (b482d8f ref): home, notes feather,
    // tasks checklist, schedules calendar, pulls branch,
    // usage chart; colours are pack light values.
    let destinations: [(&str, &'static Icon, u32); 6] = [
        ("home", &HOME, 0x004B_A8F5),
        ("notes", &FEATHER, 0x00F8_CC60),
        ("tasks", &TASKS, 0x0069_AFEC),
        ("schedules", &CALENDAR, 0x00F8_9EBD),
        ("pulls", &BRANCH, 0x0069_B3EF),
        ("usage", &CHART, 0x0069_B3EF),
    ];
    let mut col_ = col()
        .key("rail")
        .w(52.0)
        .h_full()
        .items_center()
        .pt(6.0)
        .gap(6.0)
        .fill(t.frame);
    for (i, (name, glyph, color)) in destinations.iter().enumerate() {
        let active = match i {
            0 => !s.settings.open && !s.settings.schedules_open && s.rest.page == rest::Page::Home,
            2 => s.rest.page == rest::Page::Tasks && !s.settings.open,
            3 => s.settings.schedules_open,
            5 => s.rest.page == rest::Page::Usage && !s.settings.open,
            _ => false,
        };
        let mut dest = el()
            .key(format!("rail-{name}"))
            .role("button")
            .label((*name).to_owned())
            .a11y_selected(active)
            .size(36.0, 36.0)
            .radius(10.0)
            .center()
            .fill(if active {
                t.wash(0.105)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.037))
            .child(icon(glyph, 17.0).color(t.pack(*color)))
            .child(
                if i == 2
                    && s.rest
                        .tasks
                        .iter()
                        .any(|task| task.status == rest::TaskStatus::NeedsReview)
                {
                    el().size(7.0, 7.0)
                        .radius(3.5)
                        .fill(hue(0x00F5_9E0B))
                        .absolute(26.0, 3.0)
                } else {
                    el().size(0.0, 0.0)
                },
            );
        dest = match i {
            0 => dest.on_press(|s: &mut State| {
                s.record_nav();
                s.settings.open = false;
                s.settings.schedules_open = false;
                s.rest.page = rest::Page::Home;
            }),
            2 => dest.on_press(|s: &mut State| {
                s.record_nav();
                s.settings.open = false;
                s.settings.schedules_open = false;
                s.rest.page = rest::Page::Tasks;
            }),
            3 => dest.on_press(|s: &mut State| {
                s.record_nav();
                s.settings.open = false;
                s.settings.schedules_open = true;
            }),
            5 => dest.on_press(|s: &mut State| {
                s.record_nav();
                s.settings.open = false;
                s.settings.schedules_open = false;
                s.rest.page = rest::Page::Usage;
                s.features.usage_requested = false;
            }),
            _ => dest,
        };
        col_ = col_.child(dest);
    }
    // Spaces (v1 `RailSpaces`): initial buttons under the
    // destinations, only once a second space exists; plus
    // opens New space. The active tile wears v1's leading
    // pill; another space's strongest attention claim
    // dots its corner (done in text ink, blocked/failed
    // in `taskReview`). Pressing another tile switches
    // (remembered chat swaps in behind the page); pressing
    // the active tile goes Home (v1 `activateSpace`) —
    // there is no all-spaces state once spaces exist.
    for space in if s.rest.spaces.len() >= 2 {
        &s.rest.spaces[..]
    } else {
        &[]
    } {
        let active = s.rest.active_space.as_deref() == Some(space.id.as_str());
        let id = space.id.clone();
        let edit_id = space.id.clone();
        // v1 SpaceLogo tile: initials on the swatch fill.
        let (fill, ink) = rest::space_swatch(&space.color);
        let initials = rest::space_initials(&space.name);
        let dot = if active {
            None
        } else {
            space_attention(s, &space.id)
        };
        col_ = col_.child(
            el().key(format!("rail-space-{id}"))
                .role("button")
                .label(if active {
                    format!("{} space, current", space.name)
                } else {
                    format!("{} space", space.name)
                })
                .a11y_selected(active)
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    rest::activate_space(s, &id);
                })
                .on_secondary_press_local(
                    move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                        rest::open_space_menu(s, &edit_id, e.window_x, e.window_y);
                    },
                )
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(hue(fill))
                        .child(label(
                            if initials.is_empty() { "?" } else { &initials },
                            if initials.chars().count() > 1 {
                                13.0
                            } else {
                                15.0
                            },
                            600.0,
                            hue(ink),
                        )),
                )
                // v1 active pill: 3x20 on the rail's
                // leading edge (the 36px button sits 8px
                // in from it), text ink, radius 1.5.
                .child(if active {
                    el().size(3.0, 20.0)
                        .radius(1.5)
                        .fill(t.text)
                        .absolute(-8.0, 8.0)
                } else {
                    el().size(0.0, 0.0)
                })
                // v1 attention dot: 7px at the tile's
                // top-right (right 7, top 1 of the 52x40
                // row), 2px frame-coloured ring so it
                // lifts off the swatch.
                .child(match dot {
                    Some(rank) => el()
                        .key(format!("rail-space-dot-{}", space.id))
                        .size(7.0, 7.0)
                        .radius(3.5)
                        .fill(if rank == 2 {
                            t.text
                        } else if t.dark {
                            hue(0x00EB_B353)
                        } else {
                            hue(0x00D4_8300)
                        })
                        .border(2.0, t.frame)
                        .absolute(30.0, -1.0),
                    None => el().size(0.0, 0.0),
                }),
        );
    }
    col_.child(el().w(24.0).h(1.0).my(8.0).fill(t.dim(0.12)))
        .child(
            el().key("rail-plus")
                .role("button")
                .label("New space")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .fill(t.wash(0.06))
                .hover(t.wash(0.08))
                .on_press(|s: &mut State| rest::open_new_space(s))
                .child(icon(&PLUS, 17.0).color(t.pack(0x0067_B0EC))),
        )
        .child(el().grow(1.0))
        .child(rail_usage(s, t))
        .child(
            el().key("rail-settings")
                .role("button")
                .label("Settings")
                .a11y_selected(s.settings.open)
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .mb(12.0)
                .fill(if s.settings.open {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| {
                    s.record_nav();
                    s.settings.schedules_open = false;
                    s.settings.open = true;
                })
                .child(icon(&GEAR, 18.0).color(t.pack(0x0069_B3EF))),
        )
}

/// Unsent-draft pencil (v1 `edit-03` identity glyph).
static DRAFT_PENCIL: Icon = glyph(
    "draft-pencil",
    r#"<path d="M3.78181 16.3092L3 21L7.69086 20.2182C8.50544 20.0825 9.25725 19.6956 9.84119 19.1116L20.4198 8.53288C21.1934 7.75922 21.1934 6.5049 20.4197 5.73126L18.2687 3.58024C17.495 2.80658 16.2406 2.80659 15.4669 3.58027L4.88841 14.159C4.30447 14.7429 3.91757 15.4947 3.78181 16.3092Z" stroke-linecap="round" stroke-linejoin="round" fill="currentColor" opacity="0.34" stroke="none"/><path d="M3.78181 16.3092L3 21L7.69086 20.2182C8.50544 20.0825 9.25725 19.6956 9.84119 19.1116L20.4198 8.53288C21.1934 7.75922 21.1934 6.5049 20.4197 5.73126L18.2687 3.58024C17.495 2.80658 16.2406 2.80659 15.4669 3.58027L4.88841 14.159C4.30447 14.7429 3.91757 15.4947 3.78181 16.3092Z" stroke-linecap="round" stroke-linejoin="round" fill="none" stroke="currentColor" stroke-width="2.66"/><path d="M14 6L18 10" stroke-linecap="round" stroke-linejoin="round" fill="none" stroke="currentColor" stroke-width="2.66"/>"#,
);
/// Worktree fork (v1 `git-fork` identity glyph).
static WORKTREE_FORK: Icon = glyph(
    "worktree-fork",
    r#"<path d="M6 8C7.10457 8 8 7.10457 8 6C8 4.89543 7.10457 4 6 4C4.89543 4 4 4.89543 4 6C4 7.10457 4.89543 8 6 8Z" fill="currentColor" opacity="0.34" stroke="none"/><path d="M12 20C13.1046 20 14 19.1046 14 18C14 16.8954 13.1046 16 12 16C10.8954 16 10 16.8954 10 18C10 19.1046 10.8954 20 12 20Z" fill="currentColor" opacity="0.34" stroke="none"/><path d="M18 8C19.1046 8 20 7.10457 20 6C20 4.89543 19.1046 4 18 4C16.8954 4 16 4.89543 16 6C16 7.10457 16.8954 8 18 8Z" fill="currentColor" opacity="0.34" stroke="none"/><path d="M6 8C7.10457 8 8 7.10457 8 6C8 4.89543 7.10457 4 6 4C4.89543 4 4 4.89543 4 6C4 7.10457 4.89543 8 6 8Z" fill="none" stroke="currentColor" stroke-width="2.66"/><path d="M12 20C13.1046 20 14 19.1046 14 18C14 16.8954 13.1046 16 12 16C10.8954 16 10 16.8954 10 18C10 19.1046 10.8954 20 12 20Z" fill="none" stroke="currentColor" stroke-width="2.66"/><path d="M18 8C19.1046 8 20 7.10457 20 6C20 4.89543 19.1046 4 18 4C16.8954 4 16 4.89543 16 6C16 7.10457 16.8954 8 18 8Z" fill="none" stroke="currentColor" stroke-width="2.66"/><path d="M6.01734 8.74067C6.01734 10.4142 5.77537 12.1995 9.22051 11.9855H12.0053M17.9929 8.57617C18.1259 11.9855 16.9199 11.7648 15.7861 11.9855H12.0053M12.0053 15.7001V11.9855" stroke-linecap="round" stroke-linejoin="round" fill="none" stroke="currentColor" stroke-width="2.66"/>"#,
);

/// Where a thread-row marker sits (fc51519): Projects
/// rows carry markers on the top line with the tooltip
/// above; Activity rows move them to the bottom-right
/// under the timestamp, tooltip to the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkerSide {
    Top,
    Right,
}

/// Draft marker (v1 `DraftMarker`): 12px pencil, muted
/// 0.65, "Unsent draft" tooltip. Compact (Activity) is
/// a 12x18 box; the Projects top line is 16x16.
pub(crate) fn draft_marker(side: MarkerSide, t: Tokens) -> El {
    let (w, h, tip) = match side {
        MarkerSide::Top => (16.0, 16.0, rune::Side::Top),
        MarkerSide::Right => (12.0, 18.0, rune::Side::Right),
    };
    el().key("draft-marker")
        .role("img")
        .label("Unsent draft")
        .help("Unsent draft")
        .help_side(tip)
        .size(w, h)
        .center()
        .child(icon(&DRAFT_PENCIL, 12.0).color(t.dim(0.65)))
}

/// Worktree marker (v1 `WorktreeMarker`): 12px fork,
/// muted 0.55, "Worktree: <branch>" tooltip.
pub(crate) fn worktree_marker(branch: &str, side: MarkerSide, t: Tokens) -> El {
    let label = if branch.is_empty() {
        "Worktree".to_owned()
    } else {
        format!("Worktree: {branch}")
    };
    let (h, tip) = match side {
        MarkerSide::Top => (16.0, rune::Side::Top),
        MarkerSide::Right => (18.0, rune::Side::Right),
    };
    el().key("worktree-marker")
        .role("img")
        .label(label.clone())
        .help(label)
        .help_side(tip)
        .size(12.0, h)
        .center()
        .child(icon(&WORKTREE_FORK, 12.0).color(t.dim(0.55)))
}

/// Live composer draft text when `idx` is the selected
/// thread (its marker reads the composer, not the stash).
pub(crate) fn live_draft(s: &State, idx: usize) -> Option<&str> {
    (idx == s.selected && !s.new_chat).then_some(s.draft.text.as_str())
}

/// Machine glyph badge for a remote thread row (v1
/// sidebar/MachineBadge.tsx): 14px square, radius 4,
/// monogram letter tinted `oklch` from the machine id,
/// full name as the accessible label (v1 also tooltips
/// it; no tooltip host on rows yet). Letters are
/// assigned over the current machine set (v1 persists
/// assignments across renames; that store is owed).
/// `None` for local rows and lone-machine networks
/// (v1 `showMachineGlyph`).
fn machine_badge(s: &State, th: &Thread, t: Tokens) -> Option<El> {
    let machine_id = th.machine_id.as_deref()?;
    if !merged::show_machine_glyph(s.rest.machines.len(), machine_id, s.local_machine()) {
        return None;
    }
    let machines: Vec<(&str, &str)> = s
        .rest
        .machines
        .iter()
        .map(|machine| (machine.id.as_str(), machine.name.as_str()))
        .collect();
    let name = machines
        .iter()
        .find(|(id, _)| *id == machine_id)
        .map(|(_, name)| (*name).to_owned())?;
    let (glyphs, _) = merged::machine_glyphs(&machines, &std::collections::HashMap::new());
    let glyph = glyphs.get(machine_id)?;
    let hue = f64::from(glyph.hue);
    // Two letters set smaller so they stay in the square.
    let letter_size = if glyph.letter.chars().count() > 1 {
        7.0
    } else {
        9.0
    };
    Some(
        el().key(format!("machine-{}", th.id))
            .label(name)
            .size(14.0, 14.0)
            .radius(4.0)
            .center()
            .fill(pals_ui::oklch(
                if t.dark { 0.36 } else { 0.92 },
                if t.dark { 0.07 } else { 0.05 },
                hue,
            ))
            .child(label(
                &glyph.letter,
                letter_size,
                600.0,
                pals_ui::oklch(if t.dark { 0.84 } else { 0.42 }, 0.12, hue),
            )),
    )
}

/// Custom thread row (kit defaults don't match v1): 28 tall, radius 8,
/// 16 mark slot + 4 gap, 14px truncated title, status glyph trailing.
fn thread_row(idx: usize, th: &Thread, depth: f32, s: &State, t: Tokens) -> El {
    // Inline tag edit (v1 `Tags…`, #307): comma field
    // replaces the title; Enter commits, Escape
    // cancels at the root key handler.
    if s.rest.tag_thread == Some(idx) {
        return row()
            .key(format!("thread-tags-{idx}"))
            .h(28.0)
            .w_full()
            .mx(6.0)
            .items_center()
            .gap(4.0)
            .pl(4.0 + depth * 6.0)
            .pr(10.0)
            .radius(8.0)
            .fill(t.wash(0.037))
            .child(
                el().size(16.0, 16.0).center().child(
                    pals_ui::thread_avatar(&s.pals_ui, &th.id, 14.0, t)
                        .unwrap_or_else(|| icon(&MARK, 14.0).color(CLAUDE)),
                ),
            )
            .child(
                text_input(&s.rest.tag_input, font(13.0, 400.0))
                    .single_line()
                    .key("thread-tags-input")
                    .label(format!(
                        "Tags for {}, comma separated",
                        if th.title.is_empty() {
                            "Untitled"
                        } else {
                            &th.title
                        }
                    ))
                    .color(t.text)
                    .placeholder("urgent, waiting", t.dim(0.4))
                    .on_edit(|s: &mut State| &mut s.rest.tag_input)
                    .on_submit(|s: &mut State, _: &mut Tx| rest::commit_tags(s))
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0),
            )
            .child(
                el().key("thread-tags-commit")
                    .role("button")
                    .label("Save tags")
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(rest::commit_tags)
                    .child(icon(&CHECK, 14.0).color(t.green)),
            )
            .child(
                el().key("thread-tags-cancel")
                    .role("button")
                    .label("Cancel tags")
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State| {
                        s.rest.tag_thread = None;
                        s.rest.tag_id = None;
                    })
                    .child(icon(&X, 13.0).color(t.dim(0.65))),
            );
    }
    // Inline rename (v1 F2 row edit, sidebar/renameThread.ts).
    if s.rest.rename_thread == Some(idx) {
        return row()
            .key(format!("thread-rename-{idx}"))
            .h(28.0)
            .w_full()
            .mx(6.0)
            .items_center()
            .gap(4.0)
            .pl(4.0 + depth * 6.0)
            .pr(10.0)
            .radius(8.0)
            .fill(t.wash(0.037))
            .child(
                el().size(16.0, 16.0).center().child(
                    pals_ui::thread_avatar(&s.pals_ui, &th.id, 14.0, t)
                        .unwrap_or_else(|| icon(&MARK, 14.0).color(CLAUDE)),
                ),
            )
            .child(
                text_input(&s.rest.rename_input, font(14.0, 400.0))
                    .single_line()
                    .key("thread-rename-input")
                    .label("Thread name")
                    .color(t.text)
                    .placeholder("Thread name", t.dim(0.4))
                    .on_edit(|s: &mut State| &mut s.rest.rename_input)
                    // Enter commits, as the check button does
                    // (v1 inline rename submit); Escape
                    // cancels at the root key handler.
                    .on_submit(|s: &mut State, _: &mut Tx| rest::commit_rename(s))
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0),
            )
            .child(
                el().key("thread-rename-commit")
                    .role("button")
                    .label("Rename")
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(rest::commit_rename)
                    .child(icon(&CHECK, 14.0).color(t.green)),
            )
            .child(
                el().key("thread-rename-cancel")
                    .role("button")
                    .label("Cancel rename")
                    .size(24.0, 24.0)
                    .radius(6.0)
                    .center()
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State| s.rest.rename_thread = None)
                    .child(icon(&X, 13.0).color(t.dim(0.65))),
            );
    }
    let selected = idx == s.selected;
    // v1 glyph priority: pending > working > failed >
    // unread (envelope, link ink) > pinned; settled dims.
    // v1 StatusGlyph: hourglass 13 amber (#e17100 light,
    // rgba(255,210,48,.9) dark), blue plus-circle working
    // (#276ED2 light / #6AA7F4 dark, 4f45f35 refs),
    // octagon-x 13 red, pin 12 muted(0.34) = ink ~0.20.
    let amber = if t.dark {
        hue(0x00FF_D230).alpha(0.9)
    } else {
        hue(0x00E1_7100)
    };
    let trailing = match th.status {
        // Damaged (v1 9f61367): the failed octagon, even
        // when the status word is archived/pinned.
        _ if th.problem.is_some() && !matches!(th.status, Status::Pending | Status::Running) => {
            icon(&ALERT, 13.0).color(t.red)
        }
        Status::Pending => row()
            .items_center()
            .gap(4.0)
            .mt(-2.0)
            .ml(2.0)
            // v1 badge Label size 10 (rows.tsx); 12
            // painted 44px wide vs ref 36 (6b5042c).
            .child(label("Pending", 10.0, 500.0, amber))
            .child(icon(&HOURGLASS, 13.0).color(amber)),
        Status::Running => {
            icon(&PLUS_CIRCLE, 15.0).color(hue(if t.dark { 0x006A_A7F4 } else { 0x0027_6ED2 }))
        }
        Status::Failed => icon(&ALERT, 13.0).color(t.red),
        Status::Pinned | Status::Idle if th.unread => {
            icon(&MAIL, 13.0).color(hue(if t.dark { 0x00E0_F9AA } else { 0x0052_6D28 }))
        }
        Status::Pinned => icon(&PIN, 12.0).color(t.dim(0.20)),
        Status::Idle if th.pinned => icon(&PIN, 12.0).color(t.dim(0.20)),
        Status::Idle => el().size(0.0, 0.0),
    };
    let mut row_ = row()
        .key(format!("thread-{idx}"))
        .role("button")
        .label({
            // Title, then compare label, then status
            // words (v1 aria-label order, #1888).
            let mut parts = vec![th.title.clone()];
            if let Some(compare) = &th.compare_label {
                parts.push(compare.clone());
            }
            if let Some(words) = thread_status_label(
                th.status,
                if th.unread {
                    ReadState::Unread
                } else {
                    ReadState::Read
                },
                th.problem,
            ) {
                parts.push(words.to_owned());
            }
            parts.join(", ")
        })
        .a11y_selected(selected)
        .h(28.0)
        .w_full()
        // v1 row wrapper INSET 6: selected/hover pill sits
        // inside the card edge, content x unchanged.
        .mx(6.0)
        .items_center()
        .gap(4.0)
        .pl(4.0 + depth * 6.0)
        // Ref trailing status ink ends ~14px shy of the
        // card edge, idle rows included. mx(6) shifts the
        // w_full row right, so pr carries both insets.
        .pr(20.0)
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| s.select_thread(idx))
        // v1 thread context menu at the pointer; the
        // row is not selected first.
        .on_secondary_press_local(
            move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                rest::open_thread_menu(s, idx, e.window_x, e.window_y);
            },
        )
        .child(
            el().size(16.0, 16.0).center().child(
                pals_ui::thread_avatar(&s.pals_ui, &th.id, 14.0, t)
                    .unwrap_or_else(|| icon(&MARK, 14.0).color(CLAUDE)),
            ),
        )
        .child(
            label(
                &th.title,
                14.0,
                if th.unread { 600.0 } else { 400.0 },
                if th.settled && !selected {
                    t.dim(0.52)
                } else if selected {
                    t.text
                } else if t.dark {
                    t.dim(0.95)
                } else {
                    t.text
                },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        );
    // Comparison label after the title, never truncated:
    // it tells same-title runs apart (v1 #1888, 11px
    // secondary; v1's fixed digit cells are owed).
    if let Some(compare) = &th.compare_label {
        row_ = row_
            .child(label(compare, 11.0, 400.0, t.dim(0.52)).key(format!("compare-label-{idx}")));
    }
    // Projects view markers stay on the top line
    // (fc51519): draft pencil after the title, worktree
    // fork before the trailing status glyph.
    if th.has_draft(live_draft(s, idx)) {
        row_ = row_.child(draft_marker(MarkerSide::Top, t));
    }
    // v1 TagChips after the draft marker (#307).
    if let Some(chips) = projects::tag_chips(idx, th, s, t) {
        row_ = row_.child(chips);
    }
    if let Some(branch) = &th.worktree_branch {
        row_ = row_.child(worktree_marker(branch, MarkerSide::Top, t));
    }
    // Machine glyph on other machines' rows (v1
    // rows.tsx `MachineBadge` after the worktree
    // marker): seeded/local rows carry no machine, so
    // seeded scenes are unchanged.
    if let Some(badge) = machine_badge(s, th, t) {
        row_ = row_.child(badge);
    }
    row_.child(el().center().child(trailing))
}

fn project_block(pi: usize, p: &Project, first_idx: usize, s: &State, t: Tokens) -> El {
    // Whole header is the disclosure press (v1 card header);
    // a chevron-only nested button did not receive the press
    // in the CI interaction test.
    let header = row()
        .key(format!("project-{pi}"))
        .role("button")
        .label(p.name.clone())
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(9.0)
        .pr(3.0)
        .corners(if p.collapsed && !s.projects_ui.filtering() {
            [8.0, 8.0, 8.0, 8.0]
        } else {
            [8.0, 8.0, 0.0, 0.0]
        })
        .fill(t.wash(0.04))
        .hover(t.wash(0.075))
        .on_press(move |s: &mut State| {
            if let Some(p) = s.projects.get_mut(pi) {
                p.collapsed = !p.collapsed;
            }
        })
        // v1 project context menu at the pointer
        // (New thread / Rename / Move to space… /
        // Remove project).
        .on_secondary_press_local(
            move |s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
                rest::open_project_menu(s, pi, e.window_x, e.window_y);
            },
        )
        .child(
            // v1 ProjectMark: group layers-01, open
            // folder-open, closed folder-01, ink 0.95.
            el().size(16.0, 16.0).center().child(
                icon(
                    if p.group {
                        &LAYERS
                    } else if p.collapsed {
                        &FOLDER
                    } else {
                        &FOLDER_OPEN
                    },
                    16.0,
                )
                .color(if t.dark { t.dim(0.95) } else { t.text }),
            ),
        )
        .child(if s.rest.rename_project == Some(pi) {
            // Inline project rename (v1 header edit):
            // Enter/check commits, Escape cancels at the
            // root key handler.
            row()
                .items_center()
                .gap(4.0)
                .grow(1.0)
                .shrink()
                .child(
                    text_input(&s.rest.rename_project_input, font(14.0, 600.0))
                        .single_line()
                        .key("project-rename-input")
                        .label("Project name")
                        .color(t.text)
                        .placeholder("Project name", t.dim(0.4))
                        .on_edit(|s: &mut State| &mut s.rest.rename_project_input)
                        .on_submit(|s: &mut State, _: &mut Tx| rest::commit_rename_project(s))
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0),
                )
                .child(
                    el().key("project-rename-commit")
                        .role("button")
                        .label("Rename project")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(rest::commit_rename_project)
                        .child(icon(&CHECK, 14.0).color(t.green)),
                )
                .child(
                    el().key("project-rename-cancel")
                        .role("button")
                        .label("Cancel rename")
                        .size(24.0, 24.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| {
                            s.rest.rename_project = None;
                            s.rest.rename_project_id = None;
                        })
                        .child(icon(&X, 13.0).color(t.dim(0.65))),
                )
        } else {
            row().grow(1.0).shrink().child(
                label(&p.name, 14.0, 600.0, t.text)
                    .grow(1.0)
                    .shrink()
                    .truncate(),
            )
        })
        // Trailing cluster: 24px buttons at 24px pitch
        // (62b5248 ref ink centres 24 apart); the header
        // row's 4px gap is folder-to-name only.
        .child(
            row()
                .items_center()
                .child(icon_button_glyph(
                    &format!("project-{pi}-coordinator"),
                    &ANTENNA,
                    14.0,
                    t,
                    t.pack(0x00F8_9FBE),
                ))
                .child(
                    icon_button(
                        &format!("project-{pi}-new"),
                        &CHAT_PLUS,
                        t,
                        t.pack(0x006C_B4EE),
                    )
                    .role("button")
                    .label(format!("New thread in {}", p.name))
                    .on_press(move |s: &mut State| rest::new_thread_in_project(s, pi)),
                )
                .child(icon_button_glyph(
                    &format!("project-{pi}-open"),
                    if p.collapsed { &CHEV_R } else { &CHEV_D },
                    14.0,
                    t,
                    t.dim(0.55),
                )),
        );
    let mut block = col()
        .key(format!("project-block-{pi}"))
        .mx(6.0)
        // Card bottoms vs 49fe014: pb1 + the archived
        // row's own 2px gap below (net +1 archived,
        // -1 plain) lands Alpha/Beta/Gamma bottoms and
        // the following card tops on the ref lines.
        .pb(if p.collapsed && !s.projects_ui.filtering() {
            0.0
        } else {
            1.0
        })
        .corners([8.0, 8.0, 12.0, 12.0])
        // Left hairline paints 1px inset in refs (x59, not
        // the x58 border box); overlay it, contents unmoved.
        .border_sides([1.0, 1.0, 1.0, 0.0], t.wash(0.12))
        .child(header);
    let hairline = || el().w(1.0).h_full().fill(t.wash(0.12)).absolute(1.0, 0.0);
    if p.collapsed && !s.projects_ui.filtering() {
        return block.child(hairline());
    }
    block = block.child(el().h(5.0));
    if p.threads.is_empty() {
        block = block.child(
            row()
                .key(format!("project-{pi}-empty"))
                .h(28.0)
                .items_center()
                .pl(36.0)
                .child(label("No threads yet", 14.0, 400.0, t.dim(0.52))),
        );
    }
    // Settled disclosure (#1509): settled threads hide
    // behind a "Settled" row in the Projects view (the
    // owed Older disclosure, with v1's new name). Filtering
    // or a settled selection paints them inline.
    let visible = |th: &Thread| projects::shown(th, &s.projects_ui) && s.thread_on_machine(th);
    let settled_count = p
        .threads
        .iter()
        .filter(|th| th.settled && visible(th))
        .count();
    let settled_open = p.settled_open
        || s.projects_ui.filtering()
        || p.threads
            .iter()
            .enumerate()
            .any(|(i, th)| th.settled && first_idx + i == s.selected);
    // Group by worktree (a29d4c6 #267): main-checkout
    // threads keep the plain list; each worktree follows
    // as a labeled cluster, before Settled/Archived like
    // v1's snoozed/older order. Filters and the bell list
    // every match flat, so grouping is plain-list only.
    // Settled threads stay in Settled either way (v1's
    // Older group is likewise outside the clusters).
    let listed: Vec<usize> = p
        .threads
        .iter()
        .enumerate()
        .filter(|(_, th)| visible(th) && !th.settled)
        .map(|(i, _)| i)
        .collect();
    let grouped = (s.projects_ui.group_by_worktree && !s.projects_ui.filtering()).then(|| {
        let places: Vec<_> = listed
            .iter()
            .map(|&i| {
                let th = &p.threads[i];
                projects::worktree_place(
                    th.worktree_branch.as_deref(),
                    th.worktree_path.as_deref(),
                    &th.cwd,
                )
            })
            .collect();
        projects::worktree_clusters(&places, &vec![0; listed.len()])
    });
    let grouped = grouped.flatten();
    let main_rows: &[usize] = match &grouped {
        Some((main, _)) => main,
        None => &[],
    };
    let plain: Vec<usize> = (0..listed.len()).collect();
    for &row in if grouped.is_some() { main_rows } else { &plain } {
        let i = listed[row];
        block = block
            .child(thread_row(first_idx + i, &p.threads[i], 1.0, s, t))
            .child(el().h(2.0));
    }
    if let Some((_, clusters)) = &grouped {
        for cluster in clusters {
            let holds_selected = !s.new_chat
                && cluster
                    .rows
                    .iter()
                    .any(|&row| first_idx + listed[row] == s.selected);
            let open = holds_selected || s.projects_ui.worktree_open(&p.id, &cluster.key);
            let chats = if cluster.count == 1 {
                "1 chat".to_owned()
            } else {
                format!("{} chats", cluster.count)
            };
            let project_id = p.id.clone();
            let cluster_key = cluster.key.clone();
            // v1 `WorktreeRow`: chevron slot, git-fork
            // glyph, branch label, count only while shut.
            let mut head =
                row()
                    .key(format!("worktree-{pi}-{}", cluster.label))
                    .role("button")
                    .label(format!(
                        "Worktree {}, {chats}, {}",
                        cluster.label,
                        if open { "expanded" } else { "collapsed" }
                    ))
                    .a11y_selected(open)
                    .h(28.0)
                    .items_center()
                    .gap(4.0)
                    .pl(16.0)
                    .pr(8.0)
                    .radius(8.0)
                    .hover(t.wash(0.037))
                    .on_press(move |s: &mut State| {
                        s.projects_ui
                            .toggle_worktree_fold(&project_id, &cluster_key);
                    })
                    .child(el().size(16.0, 16.0).center().child(
                        icon(if open { &CHEV_D } else { &CHEV_R }, 12.0).color(t.muted(0.65)),
                    ))
                    .child(icon(&WORKTREE_FORK, 13.0).color(t.muted(0.58)))
                    .child(
                        label(&cluster.label, 14.0, 400.0, t.muted(0.72))
                            .shrink()
                            .truncate(),
                    );
            if !open {
                head = head.child(label(
                    &format!("{}", cluster.count),
                    12.0,
                    400.0,
                    t.muted(0.5),
                ));
            }
            block = block.child(head).child(el().h(2.0));
            if open {
                for &row in &cluster.rows {
                    let i = listed[row];
                    block = block
                        .child(thread_row(first_idx + i, &p.threads[i], 1.0, s, t))
                        .child(el().h(2.0));
                }
            }
        }
    }
    if settled_count > 0 && !s.projects_ui.filtering() {
        block = block.child(
            row()
                .key(format!("settled-{pi}"))
                .role("button")
                .label("Settled")
                .a11y_selected(settled_open)
                .h(28.0)
                .items_center()
                .gap(4.0)
                .pl(16.0)
                .pr(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    if let Some(p) = s.projects.get_mut(pi) {
                        p.settled_open = !p.settled_open;
                    }
                })
                .child(
                    el().size(16.0, 16.0).center().child(
                        icon(if settled_open { &CHEV_D } else { &CHEV_R }, 12.0)
                            .color(t.pack(0x006C_B4EE)),
                    ),
                )
                .child(label("Settled", 14.0, 400.0, t.dim(0.52)))
                .child(label(&format!("{settled_count}"), 12.5, 400.0, t.dim(0.42))),
        );
    }
    if settled_open {
        for (i, th) in p.threads.iter().enumerate() {
            if !visible(th) || !th.settled {
                continue;
            }
            block = block
                .child(thread_row(first_idx + i, th, 1.0, s, t))
                .child(el().h(2.0));
        }
    }
    if p.archived && !s.projects_ui.filtering() {
        block = block.child(
            row()
                .key(format!("archived-{pi}"))
                .role("button")
                .label("Archived")
                // Ref archived text sits 1px above the
                // 30px row pitch; the 3px spacer after
                // restores the card bottom (see pb above).
                .mt(-1.0)
                .h(28.0)
                .items_center()
                .gap(4.0)
                .pl(16.0)
                .pr(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .child(el().size(16.0, 16.0).center().child(
                    // Ref archived row is faint ink
                    // (core ~155 light / ~105 dark),
                    // not pack-strength glyph + dim
                    // 0.52 label (cores 73 / 118).
                    icon(&ARCHIVE, 12.0).color(t.dim(0.29)),
                ))
                .child(label("Archived", 14.0, 400.0, t.dim(0.34))),
        );
        block = block.child(el().h(3.0));
    }
    block.child(hairline())
}

fn action_row(key: &str, glyph: &'static Icon, name: &str, s: &State, t: Tokens, color: u32) -> El {
    let selected = key == "new-chat" && s.new_chat;
    let mut row_ = row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .a11y_selected(selected)
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(8.0)
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037));
    if key == "new-chat" {
        row_ = row_.on_press(|s: &mut State| {
            s.record_nav();
            enter_new_chat(s);
            s.pals_ui.close_group();
            s.interaction = s.draft_interaction;
            s.transcript.clear();
            s.picker_open = false;
            s.perm_open = false;
            s.interaction_open = false;
        });
    }
    row_.child(
        el().size(16.0, 16.0)
            .center()
            .child(icon(glyph, 16.0).color(t.pack(color))),
    )
    .child(label(
        name,
        14.0,
        400.0,
        if t.dark { t.dim(0.95) } else { t.text },
    ))
}

/// Threads the bell covers (v1 `NotificationBell`
/// scope): the active space's project threads plus
/// recents; Pal threads stay out in v1 and no local row
/// is one.
fn bell_threads(s: &State) -> Vec<&Thread> {
    s.projects
        .iter()
        .filter(|p| s.project_in_space(p))
        .flat_map(|p| &p.threads)
        .chain(&s.recents)
        .collect()
}

/// Strongest attention claim among one space's project
/// threads (v1 `RailSpaces` `attentionKey`): the space
/// comes from the thread's project, so free-chat recents
/// (no project here) claim no space. Dismissals apply as
/// they do to the bell.
fn space_attention(s: &State, space_id: &str) -> Option<u8> {
    let now = daemon::now_unix();
    s.projects
        .iter()
        .filter(|p| p.space_id.as_deref() == Some(space_id))
        .flat_map(|p| &p.threads)
        .filter_map(|th| attention_rank(th, now, s.projects_ui.dismissals.get(&th.id).copied()))
        .min()
}

/// Strongest live attention claim in bell scope, with
/// dismissals applied (v1 `attentionItems` head).
fn bell_top(s: &State) -> Option<u8> {
    let now = daemon::now_unix();
    bell_threads(s)
        .into_iter()
        .filter_map(|th| attention_rank(th, now, s.projects_ui.dismissals.get(&th.id).copied()))
        .min()
}

/// Dismiss every attention claim (v1
/// `dismissAllAttention`): dismissals cover waiting and
/// failed threads at their current `last_seq`, and the
/// unread sweep clears their marks. Mention reminders
/// survive: only jumping or dismissing them settles one.
fn dismiss_all_attention(s: &mut State) {
    let now = daemon::now_unix();
    let ids: Vec<(String, i64)> = bell_threads(s)
        .into_iter()
        .filter(|th| {
            attention_rank(th, now, s.projects_ui.dismissals.get(&th.id).copied()).is_some()
        })
        .map(|th| (th.id.clone(), th.last_seq))
        .collect();
    for (id, seq) in &ids {
        if !id.is_empty() {
            s.projects_ui.dismissals.insert(id.clone(), *seq);
        }
    }
    for th in s
        .projects
        .iter_mut()
        .flat_map(|p| &mut p.threads)
        .chain(&mut s.recents)
    {
        if ids.iter().any(|(id, _)| id == &th.id) {
            th.unread = false;
        }
    }
    s.projects_ui.bell_menu = None;
}

/// Jump to a mention's message and settle its reminder
/// (v1 `jumpToMention`): open the group thread, reveal
/// the mentioning turn via the pin-jump landing, draft
/// untouched (drafts are per-thread).
fn jump_to_mention(s: &mut State, reminder: &attention::MentionReminder) {
    attention::settle_reminder(&mut s.projects_ui.mentions, &reminder.id);
    s.projects_ui.bell_menu = None;
    if let Some((idx, _, _)) = known_thread(s, &reminder.group_id) {
        s.select_thread(idx);
        s.pals_detail.pin_jump = Some((reminder.group_id.clone(), reminder.seq));
    }
}

/// One bell-menu row (v1 `MenuItem`): 16px icon, label,
/// optional muted description line; disabled rows dim
/// and do not press.
fn bell_menu_row(
    key: String,
    glyph: &'static Icon,
    text: &str,
    description: Option<&str>,
    disabled: settings::On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let disabled = disabled == settings::On::Yes;
    let mut row_ = row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .min_h(26.0)
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(if description.is_some() { 5.0 } else { 1.0 })
        .radius(8.0);
    if disabled {
        row_ = row_.opacity(0.64);
    } else {
        row_ = row_.hover(t.wash(0.037)).on_press(on_press);
    }
    let mut text_col = col().grow(1.0).shrink().gap(1.0).child(
        label(
            text,
            14.0,
            400.0,
            if disabled { t.dim(0.45) } else { t.text },
        )
        .truncate(),
    );
    if let Some(description) = description {
        text_col = text_col.child(label(description, 12.0, 400.0, t.dim(0.62)).truncate());
    }
    row_.child(icon(glyph, 16.0).color(t.dim(if disabled { 0.4 } else { 0.8 })))
        .child(text_col)
}

/// Bell right-click menu (v1 `NotificationBell`
/// `ContextMenu` at the pointer, 224 wide, 320 with
/// mentions): mention reminders newest first, per-group
/// dismissal (keeps the menu open), then Notifications
/// toggle + Dismiss all.
fn bell_menu(s: &State, t: Tokens) -> Option<El> {
    let (x, y) = s.projects_ui.bell_menu?;
    let mentions = attention::ordered(&s.projects_ui.mentions);
    let width = if mentions.is_empty() { 224.0 } else { 320.0 };
    let mut menu = col()
        .key("bell-menu")
        .w(width)
        .padding(4.0)
        .radius(10.4)
        .fill(t.popover)
        .border(1.0, t.wash(0.07))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    let menu_label = |text: &str| {
        row()
            .px(8.0)
            .py(6.0)
            .child(label(text, 12.0, 400.0, t.dim(0.55)))
    };
    if !mentions.is_empty() {
        menu = menu.child(menu_label("Mentions of you"));
        for reminder in &mentions {
            let group_title = bell_threads(s)
                .into_iter()
                .find(|th| th.id == reminder.group_id)
                .map(|th| th.title.clone())
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| "Group thread".to_owned());
            let jump = reminder.clone();
            menu = menu.child(bell_menu_row(
                format!("mention-reminder-{}", reminder.id),
                &AT_SIGN,
                &reminder.preview.clone(),
                Some(&group_title),
                settings::On::No,
                t,
                move |s: &mut State| jump_to_mention(s, &jump),
            ));
        }
        let mut groups: Vec<String> = Vec::new();
        for reminder in &mentions {
            if !groups.contains(&reminder.group_id) {
                groups.push(reminder.group_id.clone());
            }
        }
        for group_id in groups {
            let title = bell_threads(s)
                .into_iter()
                .find(|th| th.id == group_id)
                .map(|th| th.title.clone())
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| "this group".to_owned());
            menu = menu.child(bell_menu_row(
                format!("mention-dismiss-{group_id}"),
                &CHECKS,
                &format!("Dismiss mentions in {title}"),
                None,
                settings::On::No,
                t,
                move |s: &mut State| {
                    attention::dismiss_group(&mut s.projects_ui.mentions, &group_id);
                },
            ));
        }
    }
    menu = menu.child(menu_label("Notifications"));
    menu = menu.child(bell_menu_row(
        "bell-menu-toggle".to_owned(),
        &BELL,
        if s.projects_ui.attention {
            "Show all threads"
        } else {
            "Show notifications"
        },
        None,
        settings::On::No,
        t,
        |s: &mut State| {
            s.projects_ui.attention = !s.projects_ui.attention;
            s.projects_ui.bell_menu = None;
        },
    ));
    menu = menu.child(bell_menu_row(
        "bell-menu-dismiss".to_owned(),
        &CHECK,
        "Dismiss all",
        None,
        bell_top(s).is_none().into(),
        t,
        dismiss_all_attention,
    ));
    Some(menu.absolute(x.min(960.0), y.max(0.0)))
}

/// Below-the-fold pill (v1 #50): waiting threads below
/// the fold first, else unread ones; press scrolls the
/// named row into view. Rune reports no scroll offset
/// or row visibility at this pin, so the fold is the
/// seeded viewport's estimated list height and rows up
/// to the last pill-revealed thread count as seen —
/// the pure rule (`attention::below_fold`) is v1's
/// whole; the anchor is the named deviation.
fn below_fold_pill<'a>(s: &'a State, t: Tokens) -> Option<El> {
    const FOLD: f32 = 560.0;
    let ui = &s.projects_ui;
    let mut rows: Vec<(Option<&'a Thread>, bool)> = Vec::new();
    let mut top = 0.0f32;
    let mut revealed = ui.pill_revealed.is_none();
    let mut push = |rows: &mut Vec<(Option<&'a Thread>, bool)>, th: Option<&'a Thread>, h: f32| {
        let visible = top < FOLD || !revealed;
        if let Some(th) = th
            && ui.pill_revealed.as_deref() == Some(th.id.as_str())
        {
            revealed = true;
        }
        rows.push((th, visible));
        top += h;
    };
    for p in &s.projects {
        if !(projects::project_visible(p, ui) && s.project_on_machine(p) && s.project_in_space(p)) {
            continue;
        }
        push(&mut rows, None, 40.0);
        if p.collapsed && !ui.filtering() {
            continue;
        }
        for th in &p.threads {
            if projects::shown(th, ui) {
                push(&mut rows, Some(th), 30.0);
            }
        }
    }
    let recents: Vec<&Thread> = s
        .recents
        .iter()
        .filter(|th| projects::shown(th, ui) && s.thread_on_machine(th))
        .collect();
    if !recents.is_empty() {
        push(&mut rows, None, 41.0);
        for th in recents {
            push(&mut rows, Some(th), 30.0);
        }
    }
    let below = attention::below_fold(&rows, &ui.dismissals, daemon::now_unix())?;
    let title = if below.title.is_empty() {
        "Untitled".to_owned()
    } else {
        below.title.clone()
    };
    let text = if below.waiting {
        format!("{} waiting below \u{00b7} {title}", below.count)
    } else {
        format!("{} unread below \u{00b7} {title}", below.count)
    };
    let spoken = if below.waiting {
        format!(
            "{} waiting for you below, first {title}. Scroll to it",
            below.count
        )
    } else {
        format!("{} unread below, first {title}. Scroll to it", below.count)
    };
    let thread_id = below.thread_id.clone();
    let pill = row()
        .key("sidebar-below-fold-pill")
        .role("button")
        .label(spoken)
        .h(26.0)
        .max_w(248.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(999.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(2.0, 8.0, Color::BLACK.alpha(0.18))
        .hover(t.wash(0.037))
        .on_press(move |s: &mut State| {
            // v1 `focusRow`: scroll the named row into
            // view; selection does not move.
            if let Some((idx, _, _)) = known_thread(s, &thread_id) {
                s.projects_ui.pill_scroll = Some(format!("thread-{idx}"));
            }
            s.projects_ui.pill_revealed = Some(thread_id.clone());
        })
        .child(
            el().size(6.0, 6.0)
                .radius(3.0)
                .fill(attention_dot(if below.waiting { 0 } else { 2 }, t)),
        )
        .child(label(&text, 12.0, 500.0, t.text).truncate());
    Some(
        row()
            .key("sidebar-below-fold-wrap")
            .w_full()
            .h(26.0)
            .mt(-36.0)
            .mb(10.0)
            .center()
            .child(pill),
    )
}

fn sidebar(s: &State, t: Tokens) -> El {
    // Notification bell (v1 `NotificationBell` at
    // 7d6028d): the dot is the strongest attention claim
    // in the active space (recents always count; Pal
    // threads stay out in v1, and no local row is one),
    // press toggles the attention filter. The 7d6028d
    // refs paint the yellow dot wherever the pending
    // Approval fixture is seeded and a bare bell where
    // only the expired failed row remains. Right-click
    // opens the dismiss/mention menu (`bell_menu`); a
    // mention alone paints the blue done dot (v1
    // `top ? KIND_DOT[top] : KIND_DOT.done`).
    let top = bell_top(s).or_else(|| (!s.projects_ui.mentions.is_empty()).then_some(2));
    let mut bell = el()
        .key("bell")
        .role("button")
        .label(if s.projects_ui.attention {
            "Show all threads"
        } else {
            "Show threads that need attention"
        })
        .a11y_selected(s.projects_ui.attention)
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .fill(if s.projects_ui.attention {
            t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037))
        .on_press(|s: &mut State| {
            s.projects_ui.attention = !s.projects_ui.attention;
            s.projects_ui.bell_menu = None;
        })
        .on_secondary_press_local(|s: &mut State, e: rune::PointerEvent, _tx: &mut rune::Tx| {
            s.projects_ui.bell_menu = Some((e.window_x, e.window_y));
        })
        .child(icon(&BELL, 15.0).color(t.pack(0x00FA_CE63)));
    if let Some(rank) = top {
        // Ref dot ink x292-297 y61-66: 6px at the
        // button's top-right (v1 top/right 2).
        bell = bell.child(
            el().key("bell-dot")
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(attention_dot(rank, t))
                .absolute(16.0, 3.0),
        );
    }
    // Audit 2.1 header row: machine filter (flex-grow) + search + bell,
    // padding 8/4/6/8. App-menu lives in the titlebar (see titlebar()).
    // Trigger label (v1 MachineFilter): the chosen machine,
    // else "All machines" once a live status names several,
    // else this machine's name. Seeded scenes have no live
    // status, so they keep the ref's "This computer".
    let machine_label: String = match s.active_machine() {
        Some(active) => s
            .rest
            .machines
            .iter()
            .find(|m| m.id == active)
            .map_or_else(|| "All machines".to_owned(), |m| m.name.clone()),
        None if s.rest.machines_live && s.rest.machines.len() > 1 => "All machines".to_owned(),
        None => s
            .rest
            .machines
            .iter()
            .find(|m| m.local)
            .map_or_else(|| "This computer".to_owned(), |m| m.name.clone()),
    };
    let machine = row()
        .key("machine")
        .role("button")
        .label(machine_label.clone())
        .h(28.0)
        .grow(1.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(2.0)
        .radius(10.0)
        .hover(t.wash(0.037))
        .on_press(|s: &mut State| {
            s.rest.machine_menu_open = !s.rest.machine_menu_open;
        })
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&LAPTOP, 16.0).color(t.dim(0.72)))
                .child(
                    el().key("machine-dot")
                        .size(6.0, 6.0)
                        .radius(3.0)
                        .fill(match s.conn {
                            // Status dot stays #00BC7D both
                            // themes (refs x79-82 y74-77);
                            // t.green is the diff-stat ink.
                            daemon::Conn::Connected => hue(0x0000_BC7D),
                            daemon::Conn::Connecting | daemon::Conn::Reconnecting { .. } => {
                                t.dim(0.45)
                            }
                            daemon::Conn::Unavailable { .. } | daemon::Conn::NeedsPairing => t.red,
                        })
                        .absolute(10.0, 10.0),
                ),
        )
        .child(
            label(&machine_label, 14.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(icon(&CHEV_R, 11.0).color(t.dim(0.45)))
        .child(icon(&TARGET, 15.0).color(t.dim(0.62)));
    let header = row()
        .key("sidebar-header")
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(8.0)
        .pt(10.0)
        .pb(5.0)
        .child(machine)
        .child(press_button(
            "search",
            &SEARCH,
            t,
            t.pack(0x00FA_CE63),
            |s: &mut State| {
                // v1 sidebar search opens the command palette.
                if s.rest.palette_open {
                    s.rest.close_palette();
                } else {
                    s.rest.open_palette();
                    s.dock.ensure_notes();
                }
                s.projects_ui.menu = projects::Menu::None;
            },
        ))
        .child(bell);
    let actions = col()
        .key("actions")
        .px(6.0)
        .pt(6.0)
        .pb(5.0)
        .gap(3.0)
        .child(action_row(
            "new-chat",
            &CHAT_PLUS,
            "New chat",
            s,
            t,
            0x004B_A8F5,
        ))
        .child(action_row(
            "resume",
            &HISTORY,
            "Resume session",
            s,
            t,
            0x00FE_8FB7,
        ));
    let ui = &s.projects_ui;
    let view_name = match ui.view {
        projects::View::Projects => "Projects",
        projects::View::Activity => "Activity",
    };
    let mut section = row()
        .key("section")
        .h(28.0)
        .mx(6.0)
        .mt(10.0)
        .mb(4.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(2.0)
        .child(
            row()
                .key("sidebar-view")
                .role("button")
                .label("Sidebar view")
                .h(26.0)
                .items_center()
                .gap(4.0)
                .px(2.0)
                .radius(5.0)
                .fill(if ui.menu == projects::Menu::View {
                    t.wash(0.037)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| {
                    s.projects_ui.menu = if s.projects_ui.menu == projects::Menu::View {
                        projects::Menu::None
                    } else {
                        projects::Menu::View
                    };
                })
                .child(label(view_name, 14.0, 500.0, t.dim(0.78)))
                .child(icon(&CHEV_D, 12.0).color(t.chrome())),
        );
    if let Some(summary) = ui.summary() {
        section = section
            .child(label("·", 14.0, 400.0, t.dim(0.58)))
            .child(label(&summary, 14.0, 400.0, t.dim(0.7)).truncate());
    }
    // Active space name follows the section label (v1
    // `SectionLabel`, 12px secondary) once a second space
    // exists.
    if let Some(space) = (s.rest.spaces.len() >= 2)
        .then(|| {
            s.rest
                .active_space
                .as_ref()
                .and_then(|id| s.rest.spaces.iter().find(|sp| &sp.id == id))
        })
        .flatten()
    {
        section = section.child(
            label(&space.name, 12.0, 400.0, t.dim(0.62))
                .key("section-space")
                .truncate(),
        );
    }
    let section = section.child(el().grow(1.0));
    // Trailing cluster at 24px pitch like the project
    // header (ref ink centres 239/263/287).
    let mut trailing = row().items_center();
    if ui.view == projects::View::Activity {
        trailing = trailing.child(press_button(
            "activity-new-thread",
            &CHAT_PLUS,
            t,
            t.pack(0x006C_B4EE),
            |s: &mut State| {
                s.record_nav();
                enter_new_chat(s);
                s.pals_ui.close_group();
                s.transcript.clear();
            },
        ));
    }
    let trailing = trailing
        .child(press_button(
            "mark-all-read",
            &CHECKS,
            t,
            t.pack(0x008C_D7A8),
            |s: &mut State| rest::mark_all_read(s),
        ))
        .child(
            press_button(
                "filter",
                &FILTER,
                t,
                // v1 kit IconButton active: accent tint bg,
                // accentFg glyph.
                if ui.filtering() || ui.hide_empty {
                    t.accent_fg()
                } else {
                    t.pack(0x006E_B6F0)
                },
                |s: &mut State| {
                    s.projects_ui.menu = if s.projects_ui.menu == projects::Menu::Filter {
                        projects::Menu::None
                    } else {
                        projects::Menu::Filter
                    };
                },
            )
            .fill(if ui.filtering() || ui.hide_empty {
                t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
            } else {
                Color::TRANSPARENT
            }),
        )
        .child(
            press_button(
                "add-project",
                &projects::FOLDER_PLUS,
                t,
                if ui.menu == projects::Menu::Add {
                    t.accent_fg()
                } else {
                    t.pack(0x00FE_C844)
                },
                |s: &mut State| {
                    s.projects_ui.menu = if s.projects_ui.menu == projects::Menu::Add {
                        projects::Menu::None
                    } else {
                        projects::Menu::Add
                    };
                },
            )
            .fill(if ui.menu == projects::Menu::Add {
                t.accent().alpha(if t.dark { 0.16 } else { 0.11 })
            } else {
                Color::TRANSPARENT
            }),
        );
    let section = section.child(trailing);
    let list = if ui.view == projects::View::Activity {
        projects::activity_list(s, t)
    } else {
        let mut list = col().key("row-list").w_full();
        let mut idx = 0;
        let mut shown = 0;
        for (pi, p) in s.projects.iter().enumerate() {
            if projects::project_visible(p, ui) && s.project_on_machine(p) && s.project_in_space(p)
            {
                if shown > 0 {
                    list = list.child(el().h(12.0).key(format!("project-gap-{pi}")));
                }
                list = list.child(project_block(pi, p, idx, s, t));
                shown += 1;
            }
            idx += p.threads.len();
        }
        if let Some(empty) = projects::empty_message(s, t) {
            list = list.child(empty);
        }
        let recents: Vec<&Thread> = s
            .recents
            .iter()
            .filter(|th| projects::shown(th, ui) && s.thread_on_machine(th))
            .collect();
        if !recents.is_empty() {
            list = list.child(
                row()
                    .key("recents")
                    .role("button")
                    .label("Recents")
                    .h(28.0)
                    .mx(6.0)
                    .mt(13.0)
                    .items_center()
                    .gap(4.0)
                    // Ref Recents ink x69/y707, faint
                    // like Archived (core ~155/105);
                    // chevron core ~185 light is far
                    // fainter than dim 0.52.
                    .pl(9.0)
                    .radius(8.0)
                    .hover(t.wash(0.037))
                    .child(label("Recents", 14.0, 400.0, t.dim(0.34)).mt(-2.0))
                    .child(icon(&CHEV_D, 12.0).color(t.dim(if t.dark { 0.30 } else { 0.22 }))),
            );
            for th in &s.recents {
                if projects::shown(th, ui) && s.thread_on_machine(th) {
                    list = list
                        .child(el().h(2.0).key(format!("recent-gap-{idx}")))
                        .child(
                            col()
                                .key(format!("recent-{idx}"))
                                .px(6.0)
                                .child(thread_row(idx, th, 0.0, s, t)),
                        );
                }
                idx += 1;
            }
        }
        list.child(el().h(6.0).key("row-list-end"))
    };

    col()
        .key("sidebar")
        .w(256.0)
        .h_full()
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.6, 0.0, 0.6, 0.6], t.card_edge)
        .child(header)
        .child(actions)
        .child(pals_ui::section(&s.pals_ui, t))
        .child(section)
        .child(match &ui.add_error {
            Some(error) => row()
                .key("projects-add-error")
                .mx(6.0)
                .mb(4.0)
                .px(8.0)
                .py(6.0)
                .radius(8.0)
                .fill(t.red.alpha(0.10))
                .child(label(error, 12.5, 400.0, t.red).wrap()),
            None => el().h(0.0),
        })
        .child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
        .child(below_fold_pill(s, t).unwrap_or_else(|| el().h(0.0)))
}

pub(crate) fn spinner(s: &State, t: Tokens, size: f32) -> El {
    icon(&SPINNER, size)
        .color(t.dim(0.65))
        .rotate(s.spinner_angle)
        .rotate_motion(rune::Anim::INSTANT)
}

fn reconnect_button(t: Tokens) -> El {
    row()
        .key("reconnect")
        .role("button")
        .label("Reconnect")
        .h(32.0)
        .px(14.0)
        .items_center()
        .radius(8.0)
        .fill(t.wash(0.06))
        .hover(t.wash(0.09))
        .press_fill(t.wash(0.12))
        .on_press(reconnect)
        .child(label("Reconnect", 14.0, 500.0, t.text))
}

/// Reconnect shield (#1549, replaces the banner pill):
/// full-window overlay under the titlebar (drag + window
/// buttons still work) while reconnecting / a Reconnect is
/// in flight / it failed — nothing under it takes a click.
/// Centred card swaps in place: spinner + "Reconnecting to
/// {machine}…" in flight, reason + Reconnect while backing
/// off. The scrim/card paint after a 300ms delay
/// (`shield_shown`, poll-driven); the click block is
/// immediate. First-connection Welcome gets click-block
/// only, no card.
/// Shield layer (v1 `shieldPriority`, 93f0ef2): `Some(false)`
/// is the card-less click block, which paints under every
/// dialog — an unseen shield must not cover a dialog that
/// looks ready and ignores clicks. `Some(true)` is the card,
/// over dialogs that read the daemon. Rune has no local
/// What's-new/crash/report dialog yet; its exemption lands
/// with those surfaces.
fn shield_card(s: &State) -> Option<bool> {
    match &s.conn {
        daemon::Conn::Reconnecting { .. } => Some(s.shield_shown),
        daemon::Conn::Connecting if s.rest.onboard.is_some() => Some(false),
        _ => None,
    }
}

fn shield(s: &State, t: Tokens) -> Option<El> {
    let reason = match &s.conn {
        daemon::Conn::Reconnecting { reason, .. } => reason,
        daemon::Conn::Connecting if s.rest.onboard.is_some() => {
            return Some(
                el().key("conn-shield")
                    .w_full()
                    .h_full()
                    .on_press(|_: &mut State| {})
                    .absolute(0.0, 46.0),
            );
        }
        _ => return None,
    };
    if !s.shield_shown {
        return Some(
            el().key("conn-shield")
                .w_full()
                .h_full()
                .on_press(|_: &mut State| {})
                .absolute(0.0, 46.0),
        );
    }
    let card = match reason {
        None => col()
            .key("conn-shield-card")
            .role("status")
            .label("Reconnecting")
            .w(340.0)
            .items_center()
            .gap(12.0)
            .padding(24.0)
            .radius(16.0)
            .fill(t.composer)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
            .child(spinner(s, t, 20.0))
            .child(label(
                &format!("Reconnecting to {}…", env_name(s)),
                15.0,
                500.0,
                t.text,
            )),
        Some(reason) => col()
            .key("conn-shield-card")
            .role("status")
            .label(reason.clone())
            .w(340.0)
            .items_center()
            .gap(12.0)
            .padding(24.0)
            .radius(16.0)
            .fill(t.composer)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
            .child(el().size(8.0, 8.0).radius(4.0).fill(t.red))
            .child(label(reason, 14.0, 400.0, t.dim(0.85)).wrap())
            .child(reconnect_button(t)),
    };
    Some(
        col()
            .key("conn-shield")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(if t.dark { 0.45 } else { 0.28 }))
            .on_press(|_: &mut State| {})
            .child(card)
            .absolute(0.0, 46.0),
    )
}

fn env_name(s: &State) -> &str {
    if s.hostname.is_empty() {
        "This computer"
    } else {
        &s.hostname
    }
}

/// v1 connecting phase: logo + spinner (after 400ms) +
/// "Connecting to {env}".
fn connecting(s: &State, t: Tokens) -> El {
    let mut status = row().items_center().gap(8.0);
    if s.show_spinner {
        status = status.child(spinner(s, t, 14.0));
    }
    status = status.child(label(
        &format!("Connecting to {}", env_name(s)),
        14.0,
        400.0,
        t.dim(0.78),
    ));
    col()
        .key("conn-connecting")
        .grow(1.0)
        .h_full()
        .items_center()
        .center()
        .gap(16.0)
        .child(icon(&MARK, 30.0).color(CLAUDE))
        .child(status)
}

/// v1 unavailable phase: first load failed (or pairing).
fn unavailable(t: Tokens, reason: &str) -> El {
    col()
        .key("conn-unavailable")
        .grow(1.0)
        .h_full()
        .items_center()
        .center()
        .gap(10.0)
        .child(icon(&MARK, 30.0).color(CLAUDE))
        .child(el().h(6.0))
        .child(label(
            "This environment is unavailable.",
            16.0,
            600.0,
            t.text,
        ))
        .child(label(
            "Reconnect or choose another machine.",
            14.0,
            400.0,
            t.dim(0.78),
        ))
        .child(label(reason, 12.5, 400.0, t.dim(0.52)))
        .child(el().h(6.0))
        .child(reconnect_button(t))
}

/// Footer chip: glyph + 13.5px label + chevron, v1 PickerChip.
fn chip(
    key: &str,
    glyph: &'static Icon,
    glyph_color: Color,
    text: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(5.0)
        .px(6.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(on_press)
        .child(icon(glyph, 14.0).color(glyph_color))
        .child(if text.is_empty() {
            el().size(0.0, 0.0)
        } else {
            label(text, 14.0, 400.0, t.dim(0.9)).shrink().truncate()
        })
        .child(if text.is_empty() {
            el().size(0.0, 0.0)
        } else {
            icon(&CHEV_D, 11.0).color(t.dim(0.45))
        })
}

fn agent_mark(agent: usize, t: Tokens) -> El {
    agent_mark_sized(agent, t, 13.0)
}

/// Provider mark at a given size (rail rings paint 11px,
/// v1 `ProviderMark size={11}`; picker/composer 13-14).
fn agent_mark_sized(agent: usize, t: Tokens, size: f32) -> El {
    // Real provider brand marks (v1 ProviderMark, shared
    // with settings), boxed so rail labels stay aligned
    // whatever the mark's own aspect (OpenCode frame, omp
    // pi). Generic glyphs read as placeholders vs the
    // 04b022b picker refs.
    let kind = AGENT_KINDS.get(agent).copied().unwrap_or("grok-build");
    // Claude's v1 mark at these sizes is the soft asterisk
    // (sidebar/chip/picker refs), not the spiky settings
    // brand path; the other providers take the real marks.
    let mark = if kind == "claude-code" {
        icon(&MARK, size).color(CLAUDE)
    } else {
        settings::provider_mark(kind, size + 1.0, t)
    };
    el().size(size + 1.0, size + 1.0).center().child(mark)
}

/// Quote glyph (v1 transcript `T.quote`).
static QUOTE_MARK: Icon = glyph(
    "quote-mark",
    r#"<path d="M5 16c-1.7 0-3-1.3-3-3V7c0-1.7 1.3-3 3-3h3c.6 0 1 .4 1 1v3c0 .6-.4 1-1 1H6v2c0 1.1.9 2 2 2v2c0 .6-.4 1-1 1H5Zm10 0c-1.7 0-3-1.3-3-3V7c0-1.7 1.3-3 3-3h3c.6 0 1 .4 1 1v3c0 .6-.4 1-1 1h-2v2c0 1.1.9 2 2 2v2c0 .6-.4 1-1 1h-2Z" fill="currentColor" fill-opacity="0.55"/>"#,
);

/// Staged terminal quote chips above the editor
/// (v1 QuoteChips): one row per chip — preview +
/// source, comment pencil, remove; the face expands
/// to exactly what will be sent, the comment (the
/// explain/fix ask preset) edits under the row.
fn quote_chips(s: &State, t: Tokens) -> El {
    let mut list = col().key("quote-chips").w_full().gap(6.0).pb(8.0);
    for quote in current_quotes(s) {
        let id = quote.id;
        let editing = s.quote_editing == Some(id);
        let mut chip = col()
            .key(format!("quote-chip-{id}"))
            .radius(9.0)
            .border(1.0, t.wash(0.09))
            .fill(t.wash(0.03))
            .pl(10.0)
            .pr(6.0)
            .py(6.0)
            .child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(icon(&QUOTE_MARK, 13.0).color(t.dim(0.45)))
                    .child(
                        row()
                            .key(format!("quote-jump-{id}"))
                            .role("button")
                            .label(if quote.expanded {
                                "Hide terminal selection"
                            } else {
                                "Show exactly what will be sent"
                            })
                            .items_center()
                            .gap(6.0)
                            .grow(1.0)
                            .shrink()
                            .on_press(move |s: &mut State| {
                                if let Some(quote) = s.quotes.iter_mut().find(|q| q.id == id) {
                                    quote.expanded = !quote.expanded;
                                }
                            })
                            .child(
                                label(&quote.preview(), 12.5, 400.0, t.text)
                                    .shrink()
                                    .truncate(),
                            )
                            .child(label(&quote.source_label(), 11.5, 400.0, t.dim(0.45))),
                    )
                    .child(
                        el().key(format!("quote-comment-{id}"))
                            .role("button")
                            .label(if quote.comment.is_empty() {
                                "Add comment"
                            } else {
                                "Edit comment"
                            })
                            .size(24.0, 24.0)
                            .radius(6.0)
                            .center()
                            .hover(t.wash(0.06))
                            .on_press(move |s: &mut State| {
                                if s.quote_editing == Some(id) {
                                    save_quote_comment(s);
                                    s.quote_editing = None;
                                } else {
                                    s.quote_comment = TextEdit::new(
                                        s.quotes
                                            .iter()
                                            .find(|q| q.id == id)
                                            .map_or_else(String::new, |q| q.comment.clone()),
                                    );
                                    s.quote_editing = Some(id);
                                }
                            })
                            .child(icon(&DRAFT_PENCIL, 12.0).color(
                                if editing || !quote.comment.is_empty() {
                                    t.text
                                } else {
                                    t.dim(0.55)
                                },
                            )),
                    )
                    .child(
                        el().key(format!("quote-remove-{id}"))
                            .role("button")
                            .label("Remove quote")
                            .size(24.0, 24.0)
                            .radius(6.0)
                            .center()
                            .hover(t.wash(0.06))
                            .on_press(move |s: &mut State| {
                                s.quotes.retain(|q| q.id != id);
                                if s.quote_editing == Some(id) {
                                    s.quote_editing = None;
                                }
                            })
                            .child(icon(&X, 11.0).color(t.dim(0.6))),
                    ),
            );
        if quote.expanded {
            let mut body = col().pl(21.0).pr(6.0).gap(2.0);
            let meta = quote.meta();
            if !meta.is_empty() {
                body = body.child(label(&meta, 11.5, 400.0, t.dim(0.45)).wrap());
            }
            body = body.child(
                label(&quote.text, 13.0, 400.0, t.text)
                    .font(font(13.0, 400.0).lh(19.0))
                    .wrap(),
            );
            chip = chip.child(body.max_h(160.0).scroll(ScrollSpec::default()).shrink());
        }
        if !quote.comment.is_empty() && !editing {
            chip = chip.child(
                label(&quote.comment, 12.0, 400.0, t.dim(0.72))
                    .pl(21.0)
                    .pt(2.0)
                    .wrap(),
            );
        }
        if editing {
            chip = chip.child(
                col()
                    .pl(21.0)
                    .pt(6.0)
                    .pb(2.0)
                    .gap(6.0)
                    .child(
                        text_input(&s.quote_comment, font(13.5, 400.0))
                            .key(format!("quote-comment-input-{id}"))
                            .label("Comment on this quote")
                            .color(t.text)
                            .placeholder("Your comment on this quote…", t.dim(0.4))
                            .on_edit(|s: &mut State| &mut s.quote_comment)
                            .on_key_preview(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
                                match ev.key {
                                    // Escape closes like Save
                                    // (v1): the comment is
                                    // held, never discarded.
                                    Key::Escape => {
                                        save_quote_comment(s);
                                        s.quote_editing = None;
                                        true
                                    }
                                    Key::Enter if ev.mods.logo || ev.mods.ctrl => {
                                        save_quote_comment(s);
                                        s.quote_editing = None;
                                        send(s);
                                        true
                                    }
                                    _ => false,
                                }
                            })
                            .on_submit(|s: &mut State, _: &mut Tx| {
                                save_quote_comment(s);
                                s.quote_editing = None;
                            })
                            .w_full(),
                    )
                    .child(
                        row()
                            .justify_end()
                            .gap(6.0)
                            .child(
                                row()
                                    .key(format!("quote-comment-save-{id}"))
                                    .role("button")
                                    .label("Save")
                                    .h(28.0)
                                    .items_center()
                                    .gap(6.0)
                                    .px(10.0)
                                    .radius(7.0)
                                    .hover(t.wash(0.05))
                                    .on_press(|s: &mut State| {
                                        save_quote_comment(s);
                                        s.quote_editing = None;
                                    })
                                    .child(label("Save", 13.0, 500.0, t.dim(0.85)))
                                    .child(label("↵", 12.0, 400.0, t.dim(0.5))),
                            )
                            .child(
                                row()
                                    .key(format!("quote-comment-send-{id}"))
                                    .role("button")
                                    .label("Send")
                                    .h(28.0)
                                    .items_center()
                                    .gap(6.0)
                                    .px(10.0)
                                    .radius(7.0)
                                    .fill(t.text)
                                    .hover(t.dim(0.85))
                                    .on_press(|s: &mut State| {
                                        save_quote_comment(s);
                                        s.quote_editing = None;
                                        send(s);
                                    })
                                    .child(label("Send", 13.0, 500.0, t.composer))
                                    .child(label(
                                        if cfg!(target_os = "macos") {
                                            "⌘↵"
                                        } else {
                                            "⌃↵"
                                        },
                                        12.0,
                                        400.0,
                                        t.composer.alpha(0.7),
                                    )),
                            ),
                    ),
            );
        }
        list = list.child(chip);
    }
    list
}

/// The comment field's text into its chip (v1 holds
/// it in the draft as typed; here Save/Escape/Send
/// commit the field).
fn save_quote_comment(s: &mut State) {
    if let Some(id) = s.quote_editing
        && let Some(quote) = s.quotes.iter_mut().find(|q| q.id == id)
    {
        quote.comment = s.quote_comment.text.clone();
    }
}

/// Attachments row inside the editor pill: 28px chips with a
/// remove button, v1 compact attachment chips.
fn attachments_row(s: &State, t: Tokens) -> El {
    let mut row_ = row()
        .key("attachments")
        .w_full()
        .items_center()
        .gap(6.0)
        .pb(6.0);
    for (i, att) in s.attachments.iter().enumerate() {
        row_ = row_.child(
            row()
                .key(format!("attachment-{i}"))
                .h(28.0)
                .items_center()
                .gap(6.0)
                .pl(8.0)
                .pr(4.0)
                .radius(8.0)
                .fill(t.wash(0.05))
                .border(1.0, t.wash(0.07))
                .child({
                    let (glyph, color) = file_icons::paint_for_attachment(
                        &att.name,
                        Some(media_type_for(&att.name)),
                        t,
                    );
                    icon(glyph, 14.0).color(color)
                })
                .child(
                    label(
                        &match &att.state {
                            AttachState::Ready { .. } => chip_title(att).to_owned(),
                            AttachState::Uploading => format!("{} · uploading", chip_title(att)),
                            AttachState::Failed(_) => format!("{} · failed", chip_title(att)),
                        },
                        13.0,
                        400.0,
                        if matches!(att.state, AttachState::Failed(_)) {
                            t.red
                        } else {
                            t.dim(0.9)
                        },
                    )
                    .shrink()
                    .truncate(),
                )
                .child(
                    el().key(format!("attachment-{i}-remove"))
                        .role("button")
                        .label(format!("Remove {}", att.name))
                        .size(20.0, 20.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.07))
                        .on_press(move |s: &mut State| {
                            if i < s.attachments.len() {
                                s.attachments.remove(i);
                            }
                        })
                        .child(icon(&X, 11.0).color(t.dim(0.6))),
                ),
        );
    }
    row_
}

/// The real composer: v1 b482d8f attached shape. Editor pill
/// (add, TextEdit editor, send) over the footer strip; the
/// right tab carries permission / effort / model chips.
/// Queued follow-ups tray above the composer (v1
/// ComposerTray queued section at a29d4c6). Header
/// summary toggles the body; rows are 28px with a 16px
/// glyph column. Row actions stay hidden at rest
/// across single, attached and multi-row queues
/// (0bd4050, superseding the 8f381e6 at-rest Steer
/// and the lone-row pin): resting rows show metadata
/// only, and hover or keyboard focus reveals edit,
/// move, merge, pause and remove as icon buttons
/// beside a labelled Steer pill on the right edge
/// while the running turn can take a steer. A paused
/// row, or a turn that cannot steer, omits Steer and
/// keeps the same reveal for its remaining actions.
/// Subagent/task/helper sections are owed elsewhere.
fn queued_tray(s: &State, t: Tokens) -> El {
    let f = &s.features;
    if f.queued.is_empty() || f.queued_thread != current_thread_id(s) {
        return el().size(0.0, 0.0);
    }
    let thread_id = f.queued_thread.clone();
    let paused = f.queued.iter().filter(|q| q.paused).count();
    let summary = features::queued_summary(f.queued.len(), paused, f.queued_hold.as_ref());
    let open = f.tray_open.unwrap_or(f.queued.len() <= 7);
    let running = s
        .thread_at(s.selected)
        .is_some_and(|th| th.status == Status::Running);
    // Pal queue-join (v1 9f61367 `supportsPalJoin`): when
    // the daemon hands a Pal's queued message into the
    // running turn itself, rows offer no Steer and carry
    // the wait note instead. An older daemon without the
    // feature keeps the ordinary Steer affordance.
    let pal = current_pal(s);
    let joins = pal.is_some() && f.pal_queue_join_supported;
    let pal_running = pal.is_some()
        && (s.pals_ui.running_threads.contains(&thread_id)
            || s.pals_ui.waiting_threads.contains(&thread_id));
    let steerable =
        (running || pal_running) && !joins && features::can_steer(agent_kind(s, s.agent));
    // Pal always-send: rows join the running turn on
    // their own; a line only when one has to wait (v1
    // ComposerTray `note`, gated on pals.queue.join.v1).
    let pal_note = current_pal(s)
        .filter(|_| s.features.pal_queue_join_supported)
        .and_then(|pal| {
            let status = if s.pals_ui.waiting_threads.contains(&thread_id) {
                "awaiting-approval"
            } else if s.pals_ui.running_threads.contains(&thread_id)
                || s.transcript
                    .last()
                    .is_some_and(|turn| turn.running && !turn.end)
            {
                "running"
            } else {
                "idle"
            };
            let kind = s
                .pals_ui
                .details
                .iter()
                .find(|detail| detail.id == pal.id)
                .and_then(|detail| {
                    detail
                        .profile
                        .capabilities
                        .model
                        .provider
                        .as_ref()
                        .map(|provider| provider.kind.clone())
                })
                .filter(|kind| !kind.is_empty())
                .unwrap_or_else(|| agent_kind(s, s.agent).to_owned());
            let version = s
                .catalog
                .iter()
                .find(|row| row.kind == kind)
                .and_then(|row| row.version.clone());
            features::pal_queue_note(&pal.name, status, &kind, version.as_deref())
        });
    let pal_joins = current_pal(s).is_some() && s.features.pal_queue_join_supported;
    let mut card = col()
        .key("composer-tray")
        .w_full()
        .mb(8.0)
        .radius(12.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .child(
            row()
                .key("composer-tray-toggle")
                .role("button")
                .label(format!(
                    "{summary}. {} details",
                    if open { "Hide" } else { "Show" }
                ))
                .a11y_selected(open)
                .h(36.0)
                .items_center()
                .gap(8.0)
                .pl(14.0)
                .pr(8.0)
                .on_press(move |s: &mut State| {
                    let now_open = s.features.tray_open.unwrap_or(s.features.queued.len() <= 7);
                    s.features.tray_open = Some(!now_open);
                })
                .child(icon(&CLOCK_Q, 14.0).color(t.dim(0.5)))
                .child(label(&summary, 12.0, 500.0, t.dim(0.85)).grow(1.0))
                .child(icon(if open { &CHEV_U } else { &CHEV_D }, 12.0).color(t.dim(0.45))),
        );
    if let Some(error) = &f.queue_error {
        card = card.child(
            label(error, 12.0, 400.0, t.red)
                .key("queue-error")
                .pl(14.0)
                .pb(6.0)
                .wrap(),
        );
    }
    if let Some(note) = &pal_note {
        card = card.child(
            label(note, 12.0, 400.0, t.dim(0.62))
                .key("pal-queue-note")
                .pl(14.0)
                .pb(6.0),
        );
    }
    if !open {
        return card;
    }
    let mut body = col().key("composer-tray-body").px(8.0).pb(6.0);
    if let Some(hold) = &f.queued_hold {
        let turn_id = hold.turn_id.clone();
        let tid = thread_id;
        body = body.child(
            row()
                .key("composer-tray-label-queued")
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(6.0)
                .pr(2.0)
                .child(
                    label(
                        features::queue_hold_label(&hold.reason),
                        13.0,
                        500.0,
                        Color::srgb(0x00B7_791F),
                    )
                    .grow(1.0)
                    .shrink()
                    .truncate(),
                )
                .child(
                    el().key("queued-resume")
                        .role("button")
                        .label("Resume".to_owned())
                        .h(24.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.05))
                        .on_press(move |s: &mut State| {
                            s.features.outbox.push(features::Call::QueueResume {
                                thread_id: tid.clone(),
                                turn_id: turn_id.clone(),
                            });
                        })
                        .child(label("Resume", 13.0, 500.0, t.text)),
                ),
        );
    } else if f.queued.len() > 1 && !pal_joins {
        // A joining Pal's rows carry their own reason:
        // no "Queued" heading (v1 unlabelled section).
        body = body.child(
            label("Queued", 12.0, 600.0, t.dim(0.45))
                .key("composer-tray-label-queued")
                .pl(6.0)
                .h(22.0)
                .pt(4.0),
        );
    }
    let count = f.queued.len();
    for (at, item) in f.queued.iter().enumerate() {
        body = body.child(queued_row(
            s,
            t,
            item,
            at,
            count,
            if steerable { Steer::Yes } else { Steer::No },
            pal_note.as_deref(),
        ));
    }
    card.child(body)
}

/// Whether the running turn can take a steer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Steer {
    Yes,
    No,
}

/// Move direction for one queued follow-up.
#[derive(Clone, Copy, PartialEq, Eq)]
enum QueueDir {
    Up,
    Down,
}

/// Move one queued follow-up one position (v1
/// `moveQueued`): optimistic swap past the neighbor
/// crossed, then `queue.move` anchored on that neighbor;
/// settle re-reads the daemon's truth either way.
/// `None` at the end it already sits on (v1
/// `canMoveUp`/`canMoveDown` gate): nothing changes and
/// no call leaves. Returns the new position.
fn move_queued(s: &mut State, id: &str, dir: QueueDir) -> Option<usize> {
    let pos = s.features.queued.iter().position(|q| q.id == id)?;
    let next = match dir {
        QueueDir::Up => pos.checked_sub(1)?,
        QueueDir::Down if pos + 1 < s.features.queued.len() => pos + 1,
        QueueDir::Down => return None,
    };
    let anchor_id = s.features.queued[next].id.clone();
    let thread_id = s.features.queued[pos].thread_id.clone();
    s.features.queued.swap(pos, next);
    s.features.outbox.push(features::Call::QueueMove {
        thread_id,
        id: id.to_owned(),
        anchor_id,
    });
    Some(next)
}

/// One queued row; see `queued_tray` for the reveal rule.
fn queued_row(
    s: &State,
    t: Tokens,
    item: &features::QueuedItem,
    at: usize,
    count: usize,
    steerable: Steer,
    pal_note: Option<&str>,
) -> El {
    let steerable = steerable == Steer::Yes;
    let f = &s.features;
    let (text, detail, image_count, images_only) = features::queued_preview(&item.message);
    let can_up = at > 0;
    let can_down = at + 1 < count;
    let row_steer = steerable && !item.paused;
    // v1 0bd4050: no pin, no at-rest Steer — hover or
    // keyboard focus is the only reveal, lone row too.
    let reveal = f.queue_hover.as_deref() == Some(item.id.as_str())
        || f.queue_focus.as_deref() == Some(item.id.as_str());
    let thread_id = item.thread_id.clone();
    let id = item.id.clone();
    let btn = |key: String,
               label_text: &str,
               glyph: &'static Icon,
               glyph_size: f32,
               disabled: bool,
               on_press: Box<dyn Fn(&mut State) + 'static>|
     -> El {
        let focus_id = id.clone();
        let mut button = el()
            .key(key)
            .role("button")
            .label(label_text.to_owned())
            .size(24.0, 24.0)
            // v1 kit IconButton sm: 24px, RADIUS.sm 8.
            .radius(8.0)
            .center()
            .opacity(if disabled { 0.35 } else { 1.0 })
            .on_focus_change(move |s: &mut State, focused: bool, _tx: &mut Tx| {
                if focused {
                    s.features.queue_focus = Some(focus_id.clone());
                } else if s.features.queue_focus.as_deref() == Some(focus_id.as_str()) {
                    s.features.queue_focus = None;
                }
            })
            .child(icon(glyph, glyph_size).color(t.dim(0.62)));
        if !disabled {
            button = button.hover(t.wash(0.05)).on_press(on_press);
        }
        button
    };
    let mut actions = row().items_center().gap(2.0);
    if can_up || can_down {
        let qid = id.clone();
        actions = actions.child(btn(
            format!("queued-move-up-{id}"),
            "Move follow-up up",
            &CHEV_U,
            12.0,
            !can_up,
            Box::new(move |s: &mut State| {
                move_queued(s, &qid, QueueDir::Up);
            }),
        ));
        let qid = id.clone();
        actions = actions.child(btn(
            format!("queued-move-down-{id}"),
            "Move follow-up down",
            &CHEV_D,
            12.0,
            !can_down,
            Box::new(move |s: &mut State| {
                move_queued(s, &qid, QueueDir::Down);
            }),
        ));
    }
    {
        let message = item.message.clone();
        let qid = id.clone();
        actions = actions.child(btn(
            format!("queued-edit-{id}"),
            "Edit queued message",
            &PENCIL_Q,
            13.0,
            false,
            Box::new(move |s: &mut State| edit_queued(s, &qid, &message)),
        ));
    }
    if at > 0 && f.queued_editing.as_ref().is_none_or(|edit| edit.id != *id) {
        let (tid, qid) = (thread_id.clone(), id.clone());
        let into_id = f.queued[at - 1].id.clone();
        actions = actions.child(btn(
            format!("queued-merge-{id}"),
            "Merge with previous follow-up",
            &BRANCH,
            13.0,
            false,
            Box::new(move |s: &mut State| {
                s.features.outbox.push(features::Call::QueueMerge {
                    thread_id: tid.clone(),
                    id: qid.clone(),
                    into_id: into_id.clone(),
                });
            }),
        ));
    }
    if f.queue_pause_supported {
        let (tid, qid, paused) = (thread_id.clone(), id.clone(), item.paused);
        actions = actions.child(btn(
            format!("queued-pause-{id}"),
            if paused {
                "Resume follow-up"
            } else {
                "Pause follow-up"
            },
            if paused { &PLAY_Q } else { &PAUSE_Q },
            13.0,
            false,
            Box::new(move |s: &mut State| {
                if let Some(row) = s.features.queued.iter_mut().find(|q| q.id == qid) {
                    row.paused = !paused;
                }
                s.features.outbox.push(features::Call::QueueSetPaused {
                    thread_id: tid.clone(),
                    id: qid.clone(),
                    paused: !paused,
                });
            }),
        ));
    }
    {
        let (tid, qid) = (thread_id.clone(), id.clone());
        actions = actions.child(btn(
            format!("queued-remove-{id}"),
            "Remove queued follow-up",
            &X,
            12.0,
            false,
            Box::new(move |s: &mut State| {
                s.features.queued.retain(|q| q.id != qid);
                s.features.outbox.push(features::Call::QueueRemove {
                    thread_id: tid.clone(),
                    id: qid.clone(),
                });
            }),
        ));
    }
    if row_steer {
        // v1 SteerButton (0bd4050): labelled secondary
        // pill on the right edge — kit secondary fill
        // ink 0.05 light / 0.075 dark, hover 0.08 /
        // 0.105, marginLeft 2, padding 8/6, "Steer"
        // 12/500 beside the 13px glyph at 0.7.
        let (tid, qid, message) = (thread_id, id.clone(), item.message.clone());
        let focus_id = id.clone();
        actions = actions.child(
            row()
                .key(format!("queued-steer-{id}"))
                .role("button")
                .label("Steer now".to_owned())
                .h(24.0)
                .items_center()
                .gap(4.0)
                .ml(2.0)
                .pl(8.0)
                .pr(6.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
                .hover(t.wash(if t.dark { 0.105 } else { 0.08 }))
                .on_focus_change(move |s: &mut State, focused: bool, _tx: &mut Tx| {
                    if focused {
                        s.features.queue_focus = Some(focus_id.clone());
                    } else if s.features.queue_focus.as_deref() == Some(focus_id.as_str()) {
                        s.features.queue_focus = None;
                    }
                })
                .on_press(move |s: &mut State| {
                    s.features.queued.retain(|q| q.id != qid);
                    s.features.outbox.push(features::Call::QueueSteer {
                        thread_id: tid.clone(),
                        id: qid.clone(),
                        message: message.clone(),
                    });
                })
                .child(label("Steer", 12.0, 500.0, t.text))
                .child(icon(&STEER_Q, 13.0).color(t.dim(0.7))),
        );
    }
    let hover_id = id.clone();
    let key_id = id.clone();
    let mut row_ = row()
        .key(format!("queued-{id}"))
        // v1 QueuedRow onKeyDown: Alt+Arrow moves the
        // focused row one position; at the end it sits
        // on, the key passes through untouched. Focus
        // returns to the move button that can still move
        // it (same direction first, so holding the path
        // walks the row to the end, then offers the way
        // back).
        .on_key_preview(move |s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
            if !ev.mods.alt {
                return false;
            }
            let dir = match ev.key {
                Key::Up => QueueDir::Up,
                Key::Down => QueueDir::Down,
                _ => return false,
            };
            let Some(pos) = move_queued(s, &key_id, dir) else {
                return false;
            };
            let last = s.features.queued.len() - 1;
            let way = match dir {
                QueueDir::Up if pos > 0 => "up",
                QueueDir::Up => "down",
                QueueDir::Down if pos < last => "down",
                QueueDir::Down => "up",
            };
            tx.focus(format!("queued-move-{way}-{key_id}"), true);
            true
        })
        .h(28.0)
        .items_center()
        .gap(8.0)
        .pl(6.0)
        .pr(4.0)
        .radius(8.0)
        .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut Tx| {
            if hovered {
                s.features.queue_hover = Some(hover_id.clone());
            } else if s.features.queue_hover.as_deref() == Some(hover_id.as_str()) {
                s.features.queue_hover = None;
            }
        })
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&CLOCK_Q, 14.0).color(t.dim(0.5))),
        )
        .child(
            label(&text, 13.0, 400.0, t.dim(0.88))
                .key("queued-preview")
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    // Mention labels hold their place so the words truncate
    // first; pause/blocked state is its own meta (d80a6a2).
    if let Some(detail) = &detail {
        row_ = row_.child(label(detail, 13.0, 400.0, t.dim(0.55)).shrink().truncate());
    }
    if item.paused {
        row_ = row_.child(label("Paused", 13.0, 400.0, Color::srgb(0x00B7_791F)));
    } else if let Some(reason) = &item.blocked_reason {
        row_ = row_.child(
            label(reason, 13.0, 400.0, Color::srgb(0x00B7_791F))
                .shrink()
                .truncate(),
        );
    } else if let Some(note) = pal_note {
        // Why this Pal message waits instead of joining.
        row_ = row_.child(label(note, 13.0, 400.0, t.dim(0.55)).shrink().truncate());
    }
    // v1 Row right column: minWidth 52, padding 4/2;
    // the visible side sizes it — the trailing value
    // (image count) at rest, the actions on reveal.
    // Hidden actions stay mounted out of layout so
    // Tab still reaches them and focus reveals the
    // row. The revealed actions are a direct child:
    // a min-width wrapper does not grow to them in
    // Rune layout and they would overflow the tray.
    if reveal {
        row_.child(actions.pl(4.0).pr(2.0))
    } else {
        let mut right = row()
            .items_center()
            .justify_end()
            .w(52.0)
            .h(28.0)
            .pl(4.0)
            .pr(2.0);
        if image_count > 0 && !images_only {
            right = right.child(label(&format!("+{image_count}"), 12.0, 400.0, t.dim(0.45)));
        }
        row_.child(
            right.child(
                el().w(0.0)
                    .h(24.0)
                    .opacity(0.0)
                    .child(actions.absolute(0.0, 0.0)),
            ),
        )
    }
}

/// Stop the open thread's running turn
/// (`threads.interrupt`, v1 composer Stop, #735);
/// failure settles named through
/// `InterruptSettled`, never faked stopped.
pub(crate) fn stop_turn(s: &mut State) {
    let thread_id = current_thread_id(s);
    if thread_id.is_empty() || s.stopping {
        return;
    }
    let Some(client) = &s.client else {
        s.send_error = Some("Not connected to kokod \u{2014} turn not stopped.".to_owned());
        return;
    };
    if client
        .commands
        .send(daemon::Command::Interrupt { thread_id })
        .is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        s.send_error = Some("Daemon client stopped \u{2014} turn not stopped.".to_owned());
        return;
    }
    s.stopping = true;
}

/// What can show through the composer (v1
/// `composer/surface.ts` `useComposerSurface` at
/// 7d6028d): solid unless the translucent pref is on and
/// something is underneath (window material translucent
/// or a window backdrop; Rune has no backdrop-blur
/// substrate, so the alpha tint paints over what is
/// under it instead of blurring it). Whole-window glass
/// takes the frostMenu recipe (dark rgb(46,46,46) 0.66,
/// light white 0.72, scaled by the Surface opacity over
/// its 55/70 default, cap 1); other translucent takes
/// v1's tint (dark rgba(49,49,50,0.82), light
/// rgba(255,255,255,0.86)). Seeded scenes (solid
/// material, no backdrop) keep the solid fill exactly.
#[derive(Clone, Copy)]
enum ComposerUnderlay {
    Solid,
    Tint,
    Glass(Option<u8>),
}

fn composer_fill(underlay: ComposerUnderlay, t: Tokens) -> Color {
    match underlay {
        ComposerUnderlay::Solid => t.composer,
        ComposerUnderlay::Glass(surface_opacity) => {
            let (base, default) = if t.dark { (0.66, 55.0) } else { (0.72, 70.0) };
            let scale = surface_opacity.map_or(1.0, |v| f32::from(v) / default);
            let alpha = (base * scale).min(1.0);
            if t.dark {
                hue(0x002E_2E2E).alpha(alpha)
            } else {
                Color::WHITE.alpha(alpha)
            }
        }
        ComposerUnderlay::Tint if t.dark => hue(0x0031_3132).alpha(0.82),
        ComposerUnderlay::Tint => Color::WHITE.alpha(0.86),
    }
}

pub(crate) fn composer(s: &State, t: Tokens) -> El {
    // Damaged thread (v1 9f61367 ThreadPage): the problem
    // row stands where the composer was; no composer, so
    // nothing can be sent into an unreadable thread.
    if let Some((problem, archived)) = current_problem(s) {
        return col()
            .key("thread-damaged-problem")
            .w_full()
            .gap(6.0)
            .padding(14.0)
            .mb(8.0)
            .radius(12.0)
            .fill(t.composer)
            .border(1.0, t.wash(0.08))
            .child(label(problem.title(), 13.0, 600.0, t.text))
            .child(
                label(
                    problem.body(if archived {
                        daemon::Archived::Yes
                    } else {
                        daemon::Archived::No
                    }),
                    13.0,
                    400.0,
                    t.dim(0.75),
                )
                .wrap(),
            );
    }
    // Pal chat is chat-only (v1 `chatOnly`): attach +
    // text + send, no coding footer, queue never steer.
    let pal = current_pal(s);
    // Always-send (9f61367): with queue-join the Pal
    // composer always reads Message <Pal>, even while a
    // turn runs or an approval waits; the queued row
    // names any wait. Older daemon: follow-up wording.
    let pal_joins = pal.is_some() && s.features.pal_queue_join_supported;
    // Composer shape (v1 `composer.shape`): 0 attached
    // (default, parity-tuned), 1 flat, 2 legacy. The pick
    // persisted since the theme-studio port but painted
    // nothing; flat/legacy now paint v1's geometry.
    let shape = s.settings.composer_style.min(2);
    let legacy = shape == 2;
    let flat = shape == 1;
    // Narrow (dock open): v1's footer tab keeps only the
    // icons; legacy radius drops to 14 compact (v1
    // `usePaneCompact` ? COMPOSER_RADIUS : LEGACY_RADIUS).
    let narrow = s.dock.open || s.rest.terminal_open || s.rest.panes.len() == 2;
    let legacy_radius = if narrow { 14.0 } else { 19.2 };
    let material = s.settings.window_material[usize::from(!t.dark)];
    let variant = if t.dark {
        theme::Variant::Dark
    } else {
        theme::Variant::Light
    };
    let underlay = if !s.settings.composer_translucent
        || (!material.translucent && !s.settings.backgrounds.get(variant).active())
    {
        ComposerUnderlay::Solid
    } else if material.translucent && !material.sidebar_only() {
        ComposerUnderlay::Glass(material.surface_opacity)
    } else {
        ComposerUnderlay::Tint
    };
    let fill = composer_fill(underlay, t);
    let placeholder = if pal_joins {
        format!(
            "Message {}\u{2026}",
            pal.map_or("your Pal", |pal| {
                if pal.name.is_empty() {
                    "your Pal"
                } else {
                    &pal.name
                }
            })
        )
    } else if s.settings.requests_open && !s.settings.requests.is_empty() {
        "Resolve this approval request to continue".to_owned()
    } else if pal.is_some() && composer_running(s) {
        "Ask for follow-up changes".to_owned()
    } else if let Some(pal) = pal {
        format!(
            "Message {}\u{2026}",
            if pal.name.is_empty() {
                "your Pal"
            } else {
                &pal.name
            }
        )
    } else if legacy {
        "Ask anything, @ to mention, $ skills, or / commands".to_owned()
    } else {
        "Type / for commands".to_owned()
    };
    let editor = auto_grow(
        text_input(&s.draft, font(14.0, 400.0).lh(19.6))
            .key("composer-editor")
            .label("Message")
            .color(t.text)
            .placeholder(
                &placeholder,
                if legacy { t.muted(0.4) } else { t.dim(0.36) },
            )
            .caret(
                t.text,
                // Selection: dark lime, light blue unchanged.
                if t.dark {
                    t.accent().alpha(0.28)
                } else {
                    hue(0x003B_82F6).alpha(0.28)
                },
            )
            .on_edit(|s: &mut State| &mut s.draft)
            // ↑/↓ prompt recall (v1 composer keys):
            // plain arrows claim before the field's
            // caret move only when recall takes
            // them; modified arrows (Alt+↑ queued
            // move lives on the tray rows, Shift+↑
            // selection) pass through untouched.
            .on_key_preview(|s: &mut State, ev: &KeyEvent, _tx: &mut Tx| {
                // Skill list first (v1 completion
                // onKey): ↑/↓/Enter/Tab/Shift+Enter/
                // Escape claim before recall, the
                // steer chord and submit.
                if skill_menu_key(s, ev) {
                    return true;
                }
                // ⌘↵ / Ctrl+Enter (AltGr-safe: Alt
                // excluded): steer one send while
                // running, send in place while idle.
                if ev.key == Key::Enter
                    && (ev.mods.cmd || ev.mods.ctrl)
                    && !ev.mods.alt
                    && !ev.mods.shift
                {
                    return send_chord(s);
                }
                if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.shift {
                    return false;
                }
                match ev.key {
                    Key::Up => recall_step(s, recall::Dir::Up),
                    Key::Down => recall_step(s, recall::Dir::Down),
                    _ => false,
                }
            })
            .on_input_paste(|s: &mut State, content, _| paste_into_composer(s, content))
            .on_submit(|s: &mut State, _: &mut Tx| send(s)),
        if legacy { 2 } else { 1 },
        6,
    )
    .grow(1.0)
    .shrink()
    .mb(if legacy { 0.0 } else { 5.0 });
    let ready = can_send(s);
    // Running-turn delivery pill (v1 #249
    // `DeliveryPicker.tsx`): rests as the mode icon
    // alone (clock Queue, pointer Steer) in a 28px
    // circle beside Stop; the word + chevron show
    // while the menu is open or a send is in flight
    // (v1 also expands on hover/focus/held modifier —
    // rune exposes no hover/focus state here, named
    // delta). Press opens the Queue/Steer menu; with
    // no steering support there is nothing to pick,
    // so the icon alone queues the follow-up.
    let delivery_pill = if pal.is_none() && composer_running(s) {
        let can_steer = features::can_steer(agent_kind(s, s.agent));
        let steering = can_steer && s.delivery_thread == current_thread_id(s) && s.delivery_steer;
        let word = if s.send_busy {
            "Sending\u{2026}"
        } else if steering {
            "Steer"
        } else {
            "Queue"
        };
        let expanded = can_steer && (s.delivery_menu_open || s.send_busy);
        let mut pill = row()
            .key(if can_steer { "delivery-pill" } else { "queue" })
            .role("button")
            .label(if can_steer {
                format!("Choose delivery mode: {word}")
            } else {
                "Queue follow-up \u{00b7} \u{21b5}".to_owned()
            })
            .h(28.0)
            .items_center()
            .justify_end()
            .radius(14.0)
            .fill(if steering || expanded {
                t.wash(0.08)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.05))
            .press_fill(t.wash(0.08))
            .on_press(move |s: &mut State| {
                if can_steer {
                    s.delivery_menu_open = !s.delivery_menu_open;
                    s.picker_open = false;
                    s.perm_open = false;
                    s.interaction_open = false;
                    s.add_menu_open = false;
                } else if can_send(s) {
                    send(s);
                }
            });
        if expanded {
            pill = pill
                .pl(10.0)
                .gap(6.0)
                .child(label(word, 13.0, 500.0, t.text))
                .child(icon(&CHEV_D, 11.0).color(t.dim(0.62)));
        }
        pill.child(el().size(28.0, 28.0).center().child(
            icon(if steering { &STEER_Q } else { &CLOCK_Q }, 14.0).color(
                if steering || expanded || !can_steer {
                    t.text
                } else {
                    t.dim(0.62)
                },
            ),
        ))
    } else {
        row().size(0.0, 0.0)
    };
    // Legacy is one card (v1 drop-zone): editor area on
    // top, footer inside the same border below; the pill
    // paints the card top, the strip its bottom. Flat is
    // the attached pill with all corners rounded and a
    // plain footer (no hanging tab).
    let mut pill = col()
        .key("composer-pill")
        .on_drop_files(|s: &mut State, files, _| attach_paths(s, files))
        .w_full();
    pill = if legacy {
        pill.pt(14.0).pb(8.0).px(16.0)
    } else {
        pill.padding(7.0)
    };
    pill = pill
        .corners(if legacy && pal.is_some() {
            [legacy_radius; 4]
        } else if legacy {
            [legacy_radius, legacy_radius, 0.0, 0.0]
        } else if pal.is_some() || flat {
            [14.0, 14.0, 14.0, 14.0]
        } else {
            [14.0, 14.0, 0.0, 14.0]
        })
        .opacity(1.0)
        .fill(fill);
    pill = if legacy && pal.is_none() {
        pill.border_sides(
            [1.0, 1.0, 0.0, 1.0],
            t.wash(if t.dark { 0.052 } else { 0.076 }),
        )
    } else if legacy {
        pill.border(1.0, t.wash(if t.dark { 0.052 } else { 0.076 }))
    } else {
        pill.border(1.0, t.wash(0.08))
            .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
    };
    if !current_quotes(s).is_empty() {
        pill = pill.child(quote_chips(s, t));
    }
    if !s.attachments.is_empty() {
        pill = pill.child(attachments_row(s, t));
    }
    // Legacy moves add + send into the footer inside the
    // card (v1 `legacyControls`); chat-only keeps them in
    // the editor row. Build once, place by shape.
    let add_btn = el()
        .key("composer-add")
        .role("button")
        .label("Add attachment")
        .size(30.0, 30.0)
        .radius(15.0)
        .center()
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(|s: &mut State, tx: &mut Tx| {
            // v1 + opens the add menu; with no
            // other machine to share a clipboard
            // with it stays the file picker.
            if clipboard_targets_of(s).is_empty() {
                let options = rune::FileDialogOptions {
                    title: "Add attachment".into(),
                    ..Default::default()
                };
                tx.open_files(options, |s: &mut State, result, _| match result {
                    Ok(Some(files)) => attach_paths(s, &files),
                    Ok(None) => {}
                    Err(err) => {
                        s.send_error = Some(format!("File picker failed: {err}"));
                    }
                });
            } else {
                s.add_menu_open = !s.add_menu_open;
                s.picker_open = false;
                s.perm_open = false;
                s.interaction_open = false;
            }
        })
        .child(icon(&PLUS, 16.0).color(t.pack(0x0073_BBF7)));
    let send_cluster = {
        // Pal dual send (v1 ComposerSubmit): while
        // a turn runs, a typed follow-up queues
        // beside Stop; with nothing typed the one
        // button is Stop.
        let send_btn = el()
            .key("send")
            .role("button")
            .label(if s.send_busy { "Sending" } else { "Send" })
            .size(30.0, 30.0)
            .radius(15.0)
            .center()
            .fill(if ready { t.text } else { t.wash(0.037) })
            .hover(if ready { t.dim(0.85) } else { t.wash(0.06) })
            .on_press(send)
            .child(icon(&ARROW_UP, 16.0).color(if ready { t.composer } else { t.dim(0.55) }));
        // v1 SendButton running: the round button is
        // Stop (destructive wash, stop square), not
        // send; queue/steer submits from Enter beside
        // the delivery pill. Pal chat keeps its dual
        // send + Stop. Stopping disables the press.
        let stop_btn = el()
            .key(if pal.is_some() { "pal-stop" } else { "stop" })
            .role("button")
            .label(if s.stopping {
                "Stopping\u{2026}"
            } else {
                "Stop generation"
            })
            .size(30.0, 30.0)
            .radius(15.0)
            .center()
            .fill(t.red.alpha(if t.dark { 0.18 } else { 0.10 }))
            .hover(t.red.alpha(if t.dark { 0.25 } else { 0.15 }))
            .on_press(stop_turn)
            .child(
                el().size(10.0, 10.0)
                    .radius(2.0)
                    .fill(t.red.alpha(if s.stopping { 0.45 } else { 1.0 })),
            );
        if composer_running(s) && !s.send_busy {
            if pal.is_some() && ready {
                row()
                    .items_center()
                    .gap(4.0)
                    .child(send_btn)
                    .child(stop_btn)
            } else {
                row().child(stop_btn)
            }
        } else {
            row().child(send_btn)
        }
    };
    let in_footer = legacy && pal.is_none();
    let (pill_add, footer_add) = if in_footer {
        (el().size(0.0, 0.0), add_btn)
    } else {
        (add_btn, el().size(0.0, 0.0))
    };
    let (pill_send, footer_send) = if in_footer {
        (el().size(0.0, 0.0), send_cluster)
    } else {
        (send_cluster, el().size(0.0, 0.0))
    };
    let pill = pill.child(
        row()
            .key("composer-editor-row")
            .w_full()
            .items_end()
            .gap(6.0)
            .child(pill_add)
            .child(editor)
            .child(delivery_pill)
            .child(pill_send),
    );
    let permission_chip = chip(
        "permission-chip",
        if s.permission == 0 { &LOCK } else { &SHIELD },
        t.pack(0x0082_DAA5),
        if narrow {
            ""
        } else {
            PERMISSION_MODES[s.permission].0
        },
        t,
        |s: &mut State| {
            s.perm_open = !s.perm_open;
            s.picker_open = false;
            s.interaction_open = false;
        },
    );
    let (tab_permission, footer_permission) = if legacy {
        (el().size(0.0, 0.0), permission_chip)
    } else {
        (permission_chip, el().size(0.0, 0.0))
    };
    let mut tab = row()
        .key("composer-modes")
        // Bottom border y406 in the centred draft
        // refs, y794 bottom-anchored: half pixel
        // rounds to both.
        .h(36.5)
        .items_center()
        .gap(2.0)
        // Ref tab left edge is straight (x898 wide /
        // x558 narrow) with a square top-left under the
        // pill; the extra left padding widens the tab
        // leftwards without moving its contents.
        // Attached widens the tab leftwards (pl above);
        // flat/legacy footer tab is plain (v1 paddingLeft
        // 4, no fill/border, radius 14): the strip paints
        // the legacy card bottom, flat paints nothing.
        .pl(if legacy || flat {
            10.0
        } else if narrow {
            18.0
        } else {
            30.0
        })
        .pr(if legacy || flat { 6.0 } else { 8.0 })
        .corners(if legacy || flat {
            [14.0, 14.0, 14.0, 14.0]
        } else {
            [0.0, 0.0, 10.0, 10.0]
        })
        .fill(if legacy || flat {
            Color::TRANSPARENT
        } else {
            fill
        })
        // No top border: the tab hangs off the pill
        // (refs paint white straight through y758).
        .border_sides(
            if legacy || flat {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 1.0, 1.0]
            },
            t.wash(0.08),
        )
        .child(el().size(13.0, 13.0).radius(6.5).border(1.5, t.dim(0.25)))
        .child(el().w(4.0))
        .child(tab_permission);
    let model_label = s.model.as_deref().unwrap_or_else(|| agent_name(s, s.agent));
    let mut model_chip = row()
        .key("model-chip")
        .role("button")
        .label(model_label.to_owned())
        .h(28.0)
        .items_center()
        .gap(5.0)
        .px(6.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .press_fill(t.wash(0.08))
        .on_press(|s: &mut State| {
            s.picker_agent = s.agent;
            s.picker_open = !s.picker_open;
            s.perm_open = false;
            s.interaction_open = false;
        })
        .child(agent_mark(s.agent, t))
        .child(if narrow {
            el().size(0.0, 0.0)
        } else {
            label(model_label, 14.0, 400.0, t.dim(0.9))
                .shrink()
                .truncate()
        });
    if let Some(effort) = &s.effort {
        model_chip = model_chip
            .child(label(&effort_label(effort), 13.0, 500.0, hue(0x000E_7C86)).key("effort-chip"));
    }
    if s.target_busy {
        // Switch in flight until its settle; picks/send wait.
        model_chip =
            model_chip.child(label("\u{2026}", 13.0, 500.0, t.dim(0.55)).key("target-busy"));
    }
    tab = tab.child(model_chip.child(if narrow {
        el().size(0.0, 0.0)
    } else {
        icon(&CHEV_D, 11.0).color(t.pack(0x006C_B4EE))
    }));
    // The pill's bottom border paints straight across
    // the tab top (y758); refs paint composer white
    // through it where the tab hangs. Overlay 1px.
    tab = tab.child(if legacy || flat {
        el().size(0.0, 0.0)
    } else {
        el().h(1.0).w_full().fill(fill).absolute(0.0, -1.0)
    });
    let mut composer_col = col().key("composer").w_full();
    // /btw cards above the composer (v1 AsideStack): this
    // thread's side questions, oldest first, dismissible.
    let tid = current_thread_id(s);
    for aside in s.features.asides_of(&tid) {
        let card_id = aside.id;
        let mut card = col()
            .key(format!("aside-{card_id}"))
            .gap(4.0)
            .padding(12.0)
            .mb(8.0)
            .radius(12.0)
            .fill(t.composer)
            .border(1.0, t.wash(0.08))
            .child(
                row()
                    .items_center()
                    .gap(6.0)
                    .child(label("/btw", 12.0, 600.0, t.dim(0.55)))
                    .child(
                        label(&aside.question, 13.5, 500.0, t.text)
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    )
                    .child(
                        el().key(format!("aside-close-{card_id}"))
                            .role("button")
                            .label("Dismiss side question")
                            .size(22.0, 22.0)
                            .radius(6.0)
                            .center()
                            .hover(t.wash(0.06))
                            .on_press(move |s: &mut State| {
                                s.features.asides.retain(|a| a.id != card_id);
                            })
                            .child(label("×", 14.0, 400.0, t.dim(0.62))),
                    ),
            );
        card = match &aside.state {
            features::AsideState::Asking => card.child(label("Asking…", 13.5, 400.0, t.dim(0.62))),
            features::AsideState::Answered { answer, running } => {
                let mut card = card.child(
                    label(answer, 14.0, 400.0, t.dim(0.95))
                        .font(font(14.0, 400.0).lh(20.0))
                        .wrap(),
                );
                if *running {
                    card = card.child(label(
                        "Answered from the conversation so far; the turn is still running.",
                        12.0,
                        400.0,
                        t.dim(0.55),
                    ));
                }
                card
            }
            features::AsideState::Failed(reason) => card.child(
                label(
                    &format!("Couldn't answer that. {reason}"),
                    13.5,
                    400.0,
                    t.red,
                )
                .wrap(),
            ),
        };
        composer_col = composer_col.child(card);
    }
    if let Some(error) = &s.send_error {
        composer_col = composer_col.child(
            label(error, 12.5, 400.0, t.red)
                .key("send-error")
                .pl(14.0)
                .pb(6.0),
        );
    }
    if s.features.queued_editing.is_some() {
        // v1 banner: pencil + label, ghost Cancel,
        // primary Save (`queued-edit-save`, disabled
        // while `!canSend`, submits like Enter).
        let save_enabled = can_send(s);
        let mut save = el()
            .key("queued-edit-save")
            .role("button")
            .label("Save".to_owned())
            .h(24.0)
            .items_center()
            .px(10.0)
            .radius(6.0)
            .fill(if save_enabled { t.text } else { t.wash(0.035) })
            .child(label(
                "Save",
                13.0,
                500.0,
                if save_enabled { t.content } else { t.dim(0.45) },
            ));
        if save_enabled {
            save = save.on_press(|s: &mut State| send(s));
        }
        composer_col = composer_col.child(
            row()
                .key("queued-editing")
                .items_center()
                .gap(8.0)
                .pl(14.0)
                .pb(6.0)
                .child(icon(&DRAFT_PENCIL, 13.0).color(t.dim(0.62)))
                .child(
                    label(
                        "Editing queued follow-up: Enter saves it in place",
                        12.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .grow(1.0),
                )
                .child(
                    el().key("queued-editing-cancel")
                        .role("button")
                        .label("Cancel edit".to_owned())
                        .h(24.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| {
                            // Cancel keeps the words as an
                            // ordinary draft (v1), never
                            // discards them.
                            s.features.queued_editing = None;
                            s.rest.notice =
                                Some("Edit cancelled, the text stays as a draft".to_owned());
                        })
                        .child(label("Cancel", 13.0, 500.0, t.text)),
                )
                .child(save),
        );
    }
    composer_col = composer_col.child(secret_catch_tray(s, t));
    composer_col = composer_col.child(stash_tray(s, t));
    composer_col = composer_col.child(queued_tray(s, t));
    if pal.is_some() {
        // Chat-only: no footer strip/tab under the pill.
        return composer_col.child(pill);
    }
    // Legacy strip is the card bottom (v1 footer inside
    // the drop-zone: padding 6/6/10, minHeight 36): same
    // fill/border as the pill top, bottom corners only.
    let mut strip = row()
        .key("composer-strip")
        .h(if legacy { 46.0 } else { 35.0 })
        .items_center()
        .gap(if legacy { 4.0 } else { 14.0 })
        .pl(if legacy { 6.0 } else { 14.0 });
    if legacy {
        strip = strip
            .pr(6.0)
            .pb(10.0)
            .corners([0.0, 0.0, legacy_radius, legacy_radius])
            .fill(fill)
            .border_sides(
                [0.0, 1.0, 1.0, 1.0],
                t.wash(if t.dark { 0.052 } else { 0.076 }),
            );
    }
    // Zero-size placeholders still eat strip gap, which
    // shifted the attached tab/icons 14px vs the refs;
    // only add footer controls when they paint (legacy).
    let mut strip = strip;
    if in_footer {
        strip = strip.child(footer_add);
    }
    strip = strip
        .child(
            // Interaction picker (#111): v1's bare
            // icon-only chip (message / list-todo /
            // bug), accent ink off Default. The
            // resting glyph is the strip's chat icon
            // in the refs, now pressable.
            el().key("interaction-picker")
                .role("button")
                .label(format!(
                    "Interaction mode: {}",
                    INTERACTION_MODES[s.interaction].0
                ))
                .size(26.0, 26.0)
                .radius(7.0)
                .center()
                .hover(t.wash(0.05))
                .press_fill(t.wash(0.08))
                .on_press(|s: &mut State| {
                    s.interaction_open = !s.interaction_open;
                    s.perm_open = false;
                    s.picker_open = false;
                })
                .child(
                    icon(interaction_glyph(s.interaction), 15.0).color(if s.interaction == 0 {
                        t.dim(0.62)
                    } else {
                        t.pack(0x006C_B4EE)
                    }),
                ),
        )
        .child({
            // Goal chip (v1): flag + goal text only
            // while a goal is set on this thread; the
            // resting strip is chat + keyboard (refs).
            // Migrate lives in the palette commands.
            let goal_text = if s.new_chat || s.features.goal_thread != current_thread_id(s) {
                None
            } else {
                s.features.goal.as_ref().map(|g| {
                    if g.paused {
                        format!("Goal paused: {}", g.text)
                    } else {
                        format!("Goal: {}", g.text)
                    }
                })
            };
            match goal_text {
                Some(text) => row()
                    .key("goal-chip")
                    .role("button")
                    .label(text.clone())
                    .h(26.0)
                    .items_center()
                    .gap(5.0)
                    .px(6.0)
                    .radius(7.0)
                    .hover(t.wash(0.05))
                    .on_press(|s: &mut State| {
                        let tid = current_thread_id(s);
                        if !tid.is_empty() {
                            open_goal_editor(s, &tid, None);
                        }
                    })
                    .child(icon(&crate::rest::FLAG, 15.0).color(t.pack(0x00FC_A3C1)))
                    .child(if narrow {
                        el().size(0.0, 0.0)
                    } else {
                        label(&text, 12.5, 400.0, t.dim(0.75))
                            .shrink()
                            .truncate()
                            .w(220.0)
                    }),
                // Negative margin cancels the strip gap
                // so the resting chat/keyboard pitch
                // matches the ref (34px centres).
                None => el().size(0.0, 0.0).ml(-14.0),
            }
        })
        .child(if s.draft.text.trim().is_empty() || narrow {
            el().size(0.0, 0.0).ml(-14.0)
        } else {
            // Shareable prompt link for the current draft
            // (v1 promptLinkHref): copy, never send.
            row()
                .key("copy-prompt-link")
                .role("button")
                .label("Copy prompt link")
                .h(26.0)
                .items_center()
                .px(6.0)
                .radius(7.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State, tx: &mut Tx| {
                    let href = features::prompt_link_href(&s.draft.text, None);
                    tx.copy_then(href, |s: &mut State, result, _| {
                        s.rest.notice = Some(match result {
                            Ok(()) => "Copied prompt link".to_owned(),
                            Err(err) => format!("Copy failed: {err}"),
                        });
                    });
                })
                .child(label("Copy prompt link", 12.5, 400.0, t.dim(0.75)))
        })
        .child(if s.stashes.is_empty() || narrow {
            el().size(0.0, 0.0).ml(-14.0)
        } else {
            // Stash count (v1 ComposerAdd stashCount):
            // press toggles the stashed-prompts tray.
            row()
                .key("stash-toggle")
                .role("button")
                .label(format!("Stashed prompts ({})", s.stashes.len()))
                .h(26.0)
                .items_center()
                .px(6.0)
                .radius(7.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| s.stash_open = !s.stash_open)
                .child(label(
                    &format!("Stashed ({})", s.stashes.len()),
                    12.5,
                    400.0,
                    t.dim(0.75),
                ))
        })
        .child(icon(&KEYBOARD, 16.0).color(t.dim(0.55)));
    if legacy {
        strip = strip.child(footer_permission);
    }
    strip = strip.child(el().grow(1.0)).child(tab);
    if in_footer {
        strip = strip.child(footer_send);
    }
    composer_col.child(pill).child(strip)
}

fn kbd(text: &str, t: Tokens) -> El {
    row()
        .h(18.0)
        .min_w(18.0)
        .items_center()
        .justify_center()
        // px 5 + min_w 18: ref caps are Ctrl 28px / digit
        // 18px wide (8b581ff model-picker, x1062-1089 /
        // 1093-1110); a bare "1" cap shrank to 14px.
        .px(5.0)
        .radius(4.0)
        .border(1.0, t.wash(0.14))
        .child(label(text, 11.0, 400.0, t.dim(0.65)))
}

/// Model picker popover: v1 geometry 482x404 (rail 152 + pane
/// 330) at x670 (62b5248 refs: divider x822, search 832-1110,
/// model rows 827-1146, slider 835-1137), anchored end above
/// the footer tab.
fn model_picker(s: &State, t: Tokens) -> El {
    let favorites = s.picker_agent >= agent_count(s);
    let viewed = if favorites { s.agent } else { s.picker_agent };
    let mut rail = col()
        .key("picker-rail")
        // 153: right hairline paints x822 on refs; pane
        // gives the px back, its paddings drop 1 left.
        .w(153.0)
        .h_full()
        .padding(6.0)
        .gap(2.0)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.wash(0.07))
        .child(
            row()
                .key("picker-favorites")
                .role("button")
                .label("Favorites")
                .h(30.0)
                .items_center()
                .gap(8.0)
                .pl(9.0)
                .radius(6.0)
                .fill(if favorites {
                    t.rail_selected
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| s.picker_agent = agent_count(s))
                .child(icon(&STAR_O, 13.0).color(t.dim(0.62)))
                .child(label("Favorites", 13.0, 500.0, t.dim(0.60))),
        )
        .child(el().h(1.0).mx(6.0).mt(5.0).mb(4.0).fill(t.wash(0.07)));
    for i in 0..agent_count(s) {
        let name = agent_name(s, i);
        let selected = !favorites && i == s.picker_agent;
        rail = rail.child(
            row()
                .key(format!("picker-agent-{i}"))
                .role("button")
                .label(name.to_owned())
                .h(30.0)
                .items_center()
                .gap(8.0)
                .pl(9.0)
                .radius(6.0)
                .fill(if selected {
                    t.rail_selected
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.picker_agent = i)
                .child(agent_mark(i, t))
                .child(label(
                    name,
                    13.0,
                    500.0,
                    if selected && t.dark {
                        t.accent_fg()
                    } else if selected {
                        hue(0x002B_6CB0)
                    } else {
                        t.dim(0.60)
                    },
                )),
        );
    }
    rail = rail
        .child(el().grow(1.0))
        .child(el().h(1.0).mx(6.0).mb(5.0).fill(t.wash(0.07)))
        .child(
            row()
                .key("picker-add-provider")
                .role("button")
                .label("Add Provider")
                .h(30.0)
                .items_center()
                .gap(8.0)
                .pl(9.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .child(icon(&PLUS, 14.0).color(t.pack(0x00F8_9FBE)))
                .child(label("Add Provider", 13.0, 500.0, t.dim(0.70))),
        );
    let query = s.picker_search.text.to_lowercase();
    let mut list = col()
        .key("picker-models")
        .w_full()
        .pl(4.0)
        .pr(5.0)
        .py(4.0)
        .grow(1.0)
        .shrink()
        .min_h(0.0);
    if favorites {
        let note = match &s.model {
            Some(model) => format!("{model} · {}", agent_name(s, s.agent)),
            None => "No favorites yet".to_owned(),
        };
        list = list.child(
            label(&note, 13.5, 400.0, t.dim(0.65))
                .key("picker-favorites-note")
                .pl(8.0)
                .pt(6.0),
        );
    } else {
        // v1 picker: no separate Agent-default row — the
        // catalog default model carries a Default chip and
        // the selected fill (62b5248 model-picker refs).
        // The row only paints when the agent has no models
        // to pick from, so the default stays reachable.
        let choices = models_for(s, viewed);
        if choices.is_empty() {
            list = list.child(
                row()
                    .key("picker-model-default")
                    .role("button")
                    .label("Agent default")
                    .h(28.0)
                    .items_center()
                    .pl(11.0)
                    .radius(6.0)
                    .fill(t.popover_field)
                    .hover(t.wash(0.06))
                    .on_press(move |s: &mut State| {
                        if pick_model(s, viewed, None) {
                            s.picker_open = false;
                        }
                    })
                    .child(label("Agent default", 13.5, 400.0, t.dim(0.9))),
            );
        }
        let mut shown = 0;
        for (i, choice) in choices.into_iter().enumerate() {
            if !query.is_empty() && !choice.name.to_lowercase().contains(&query) {
                continue;
            }
            shown += 1;
            let picked = choice.clone();
            let selected = s.model_id.as_deref() == Some(choice.id.as_str())
                || (s.model_id.is_none() && choice.is_default);
            list = list.child(
                row()
                    .key(format!("picker-model-{i}"))
                    .role("button")
                    .label(choice.name.clone())
                    .a11y_selected(selected)
                    .h(43.0)
                    .items_center()
                    // No uniform gap: ref cap rhythm is
                    // Ctrl -4- digit -13- star (spacers below).
                    .pl(8.0)
                    .pr(10.0)
                    .radius(8.0)
                    .fill(if selected {
                        t.popover_field
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        if pick_model(s, viewed, Some(&picked)) {
                            s.picker_open = false;
                        }
                    })
                    .child(
                        col()
                            // Desc ink runs to x1038-1046 in
                            // the refs, before Ctrl caps at
                            // x1062; 208 wide from x842 lets
                            // truncate reach that extent
                            // (198 stopped ink ~x1025).
                            .w(208.0)
                            .shrink()
                            .child(
                                row()
                                    .items_center()
                                    .gap(7.0)
                                    .child(label(&choice.name, 14.0, 400.0, t.text).truncate())
                                    .child(if choice.is_default {
                                        row()
                                            .h(17.0)
                                            .items_center()
                                            .px(6.0)
                                            .radius(5.0)
                                            .border(1.0, t.wash(0.14))
                                            .child(label("Default", 11.0, 400.0, t.dim(0.62)))
                                    } else {
                                        el().size(0.0, 0.0)
                                    }),
                            )
                            .child(label(&choice.desc, 12.5, 400.0, t.dim(0.34)).truncate()),
                    )
                    .child(el().grow(1.0))
                    .child(kbd("Ctrl", t))
                    .child(el().w(4.0))
                    .child(kbd(&format!("{}", i + 1), t))
                    .child(el().w(13.0))
                    .child(icon(&STAR_O, 13.0).color(t.dim(0.62))),
            );
        }
        if shown == 0 && !query.is_empty() {
            list = list.child(
                label("No models match", 13.5, 400.0, t.dim(0.6))
                    .key("picker-no-match")
                    .pl(11.0)
                    .pt(6.0),
            );
        }
    }
    // Slider steps: the viewed agent's picked (or first)
    // model efforts when the catalog names them, else the
    // seeded six. Geometry spreads steps across the track;
    // six steps reproduce the reference positions.
    let steps: Vec<String> = {
        let choices = models_for(s, viewed);
        let chosen = s
            .model_id
            .as_ref()
            .and_then(|id| choices.iter().find(|c| &c.id == id))
            .or_else(|| choices.first());
        match chosen {
            Some(choice) if !choice.efforts.is_empty() => choice.efforts.clone(),
            _ => EFFORTS.iter().map(|e| e.to_lowercase()).collect(),
        }
    };
    let effort_idx = s
        .effort
        .as_ref()
        .and_then(|e| steps.iter().position(|x| x == e))
        .unwrap_or(0);
    let mut slider = row()
        .key("effort-slider")
        .w_full()
        .h(32.0)
        .items_center()
        .radius(16.0)
        .fill(t.wash(0.105));
    let step_span = if steps.len() > 1 {
        272.0 / f32::from(u16::try_from(steps.len() - 1).unwrap_or(u16::MAX))
    } else {
        0.0
    };
    for (i, step) in steps.into_iter().enumerate() {
        let thumb = i == effort_idx;
        slider = slider.child(
            el().key(format!("effort-step-{i}"))
                .role("button")
                .label(effort_label(&step))
                .size(32.0, 32.0)
                .center()
                .absolute(
                    step_span * f32::from(u16::try_from(i).unwrap_or(u16::MAX)),
                    0.0,
                )
                .on_press(move |s: &mut State| {
                    pick_effort(s, &step);
                })
                .child(if thumb {
                    // v1 effort thumb (04b022b ref): 32px
                    // dark-teal ring around a glossy mint
                    // sphere — pale top-left, dark base,
                    // latitude bands, orbit ring. A flat
                    // disc + wireframe glyph was the single
                    // biggest picker cluster (~635 bad px).
                    el().size(32.0, 32.0)
                        .radius(16.0)
                        .fill(hue(0x0000_876F))
                        .shadow(1.0, 4.0, Color::BLACK.alpha(0.15))
                        .clip_rounded(16.0)
                        .child(
                            el().size(24.0, 24.0)
                                .radius(12.0)
                                .fill(hue(0x0057_C2AB))
                                .clip_rounded(12.0)
                                .absolute(3.0, 2.0)
                                .child(
                                    el().size(21.0, 13.0)
                                        .radius(7.5)
                                        .fill(hue(0x00BF_FFEA).alpha(0.78))
                                        .absolute(-1.0, -4.0),
                                )
                                .child(
                                    el().size(25.0, 13.0)
                                        .radius(6.5)
                                        .fill(hue(0x0000_6B57).alpha(0.52))
                                        .absolute(0.0, 14.0),
                                )
                                .child(
                                    el().size(18.0, 3.5)
                                        .radius(1.75)
                                        .fill(Color::WHITE.alpha(0.22))
                                        .absolute(3.0, 8.5),
                                )
                                .child(
                                    el().size(20.0, 3.5)
                                        .radius(1.75)
                                        .fill(Color::WHITE.alpha(0.18))
                                        .absolute(2.0, 13.0),
                                )
                                .child(
                                    el().size(15.0, 3.0)
                                        .radius(1.5)
                                        .fill(Color::WHITE.alpha(0.15))
                                        .absolute(4.5, 17.5),
                                ),
                        )
                        .child(
                            el().size(28.0, 28.0)
                                .radius(14.0)
                                .border(1.2, Color::WHITE.alpha(0.35))
                                .absolute(2.0, 2.0),
                        )
                        .child(
                            el().size(3.0, 3.0)
                                .radius(1.5)
                                .fill(Color::WHITE.alpha(0.85))
                                .absolute(22.5, 3.5),
                        )
                } else {
                    el().size(4.0, 4.0).radius(2.0).fill(t.dim(0.35))
                }),
        );
    }
    let pane = col()
        .key("picker-pane")
        .w(329.0)
        .h_full()
        .child(
            row()
                .key("picker-search-row")
                .items_center()
                .gap(4.0)
                .pl(9.0)
                .pr(10.0)
                .pt(5.0)
                .pb(4.0)
                .child(
                    row()
                        .key("picker-search")
                        .grow(1.0)
                        .shrink()
                        .h(28.0)
                        .items_center()
                        .gap(6.0)
                        .pl(8.0)
                        .radius(8.0)
                        .fill(t.popover_field)
                        .child(icon(&SEARCH, 14.0).color(t.pack(0x00FA_CE63)))
                        .child(
                            text_input(&s.picker_search, font(13.5, 400.0))
                                .key("picker-search-input")
                                .label("Search models")
                                .color(t.text)
                                .placeholder(
                                    if favorites {
                                        "Search favorites".to_owned()
                                    } else {
                                        format!("Search {} models", agent_name(s, viewed))
                                    },
                                    t.dim(0.42),
                                )
                                .on_edit(|s: &mut State| &mut s.picker_search)
                                .grow(1.0)
                                .shrink(),
                        ),
                )
                .child(
                    el().key("picker-refresh")
                        .role("button")
                        .label("Refresh model catalog")
                        .size(28.0, 28.0)
                        .radius(6.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| {
                            s.picker_search = TextEdit::default();
                            s.pending_catalog_refresh = true;
                        })
                        .child(icon(&REFRESH, 14.0).color(t.pack(0x006C_B4EE))),
                ),
        )
        .child(el().h(1.0).ml(11.0).mr(12.0).fill(t.wash(0.07)))
        .child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
        .child(el().h(1.0).ml(11.0).mr(12.0).fill(t.wash(0.07)))
        .child(
            col()
                .key("picker-effort")
                .pl(12.0)
                .pr(13.0)
                // pt10/gap7/pb10: divider, effort label and
                // slider track land on the 49fe014 rows
                // (divider y338, label y354, track y372-403).
                .pt(10.0)
                .pb(10.0)
                .gap(7.0)
                .child(
                    row()
                        .items_center()
                        .child(label(
                            &s.effort
                                .as_deref()
                                .map_or_else(|| "Default".to_owned(), effort_label),
                            13.0,
                            500.0,
                            if t.dark {
                                hue(0x0048_D4B1)
                            } else {
                                hue(0x0000_6A50)
                            },
                        ))
                        .child(el().grow(1.0))
                        // 04b022b ref: 12px icons, bolt
                        // x1062, sparkle x1089, hairline
                        // divider x1110, refresh x1122.
                        .child(icon(&BOLT, 12.0).color(t.dim(0.62)))
                        .child(el().w(15.0))
                        .child(icon(&SPARKLE, 12.0).color(t.dim(0.62)))
                        .child(el().w(11.0))
                        .child(el().size(1.0, 14.0).fill(t.wash(0.10)))
                        .child(el().w(11.0))
                        .child(icon(&REFRESH, 12.0).color(t.dim(0.62)))
                        .child(el().w(6.0)),
                )
                .child(slider),
        );
    row()
        .key("model-picker")
        .w(482.0)
        // 406: ref panel border lands y413 (top y8).
        .h(406.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(2.0, 16.0, Color::BLACK.alpha(0.10))
        .clip_rounded(12.0)
        .child(rail)
        .child(pane)
        .absolute(670.0, if s.new_chat { 8.0 } else { 349.0 })
}

/// Permission menu: v1 416px wide, 44px two-line rows.
/// Clipboard send targets from the live machine list
/// (v1 `sendTargets` over `useMachines`); seeded scenes
/// never raise the + menu, so snaps stay put.
fn clipboard_targets_of(s: &State) -> Vec<machines_rpc::ClipboardTarget> {
    if !s.rest.machines_live {
        return Vec::new();
    }
    machines_rpc::clipboard_targets(s.rest.machines.iter().map(|m| {
        (
            m.id.as_str(),
            m.name.as_str(),
            m.online,
            m.local,
            m.paused,
            m.status.as_str(),
        )
    }))
}

/// Send this machine's clipboard text to `target`
/// (v1 `sendClipboardTo`): empty/oversize named before
/// any call, the daemon relays, settle words the notice.
fn send_clipboard_to(s: &mut State, tx: &mut Tx, target: machines_rpc::ClipboardTarget) {
    s.add_menu_open = false;
    tx.read_clipboard(move |s: &mut State, content, _| {
        let text = content.text();
        if text.is_empty() {
            s.rest.notice =
                Some("Nothing to send · The clipboard has no text. Copy some text first.".into());
            return;
        }
        if machines_rpc::clipboard_too_large(text) {
            s.rest.notice = Some(format!(
                "The clipboard is too big to send · Text can be up to {}. Copy less, or send a file instead.",
                machines_rpc::format_bytes(1024 * 1024)
            ));
            return;
        }
        if !s
            .rest
            .queue_machine(machines_rpc::MachineAction::ClipboardSend {
                machine_id: target.id,
                name: target.name,
                text: text.to_owned(),
            })
        {
            s.rest.notice =
                Some("Another machine change is in flight — try again in a moment.".into());
        }
    });
}

/// Composer + menu (v1 `ComposerAdd`, clipboard legs):
/// Add files, then Send clipboard to… / Paste from…
/// sections when machines qualify. Folder/stash/link
/// rows keep their existing surfaces (strip chips).
fn add_menu(s: &State, t: Tokens) -> El {
    let targets = clipboard_targets_of(s);
    let sources = machines_rpc::clipboard_sources(&targets);
    let mut menu = col()
        .key("composer-add-menu")
        .w(260.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14))
        .child(
            row()
                .key("add-files")
                .role("button")
                .label("Add files")
                .h(36.0)
                .items_center()
                .gap(10.0)
                .px(10.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.add_menu_open = false;
                    let options = rune::FileDialogOptions {
                        title: "Add attachment".into(),
                        ..Default::default()
                    };
                    tx.open_files(options, |s: &mut State, result, _| match result {
                        Ok(Some(files)) => attach_paths(s, &files),
                        Ok(None) => {}
                        Err(err) => {
                            s.send_error = Some(format!("File picker failed: {err}"));
                        }
                    });
                })
                .child(icon(&PLUS, 15.0).color(t.dim(0.85)))
                .child(label("Add files", 14.0, 400.0, t.text)),
        );
    let section = |menu: El, title: &str| {
        menu.child(
            label(title, 12.0, 500.0, t.dim(0.55))
                .key(format!("add-menu-{title}"))
                .pl(10.0)
                .pt(8.0)
                .pb(2.0),
        )
    };
    if !targets.is_empty() {
        menu = section(menu, "Send clipboard to…");
        for target in &targets {
            let picked = target.clone();
            menu = menu.child(
                row()
                    .key(format!("clipboard-send-{}", target.id))
                    .role("button")
                    .label(format!("Send clipboard to {}", target.name))
                    .h(36.0)
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .radius(8.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        send_clipboard_to(s, tx, picked.clone());
                    })
                    .child(el().size(8.0, 8.0).radius(4.0).fill(if target.online {
                        t.green
                    } else {
                        t.dim(0.35)
                    }))
                    .child(
                        col()
                            .grow(1.0)
                            .shrink()
                            .child(label(&target.name, 14.0, 400.0, t.text).truncate())
                            .child(label(&target.detail, 11.5, 400.0, t.dim(0.55)).truncate()),
                    ),
            );
        }
    }
    if !sources.is_empty() {
        menu = section(menu, "Paste from…");
        for source in &sources {
            let picked = source.clone();
            menu = menu.child(
                row()
                    .key(format!("clipboard-paste-{}", source.id))
                    .role("button")
                    .label(format!("Paste from {}", source.name))
                    .h(36.0)
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .radius(8.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        s.add_menu_open = false;
                        if !s
                            .rest
                            .queue_machine(machines_rpc::MachineAction::ClipboardPaste {
                                machine_id: picked.id.clone(),
                                name: picked.name.clone(),
                                terminal_id: None,
                            })
                        {
                            s.rest.notice = Some(
                                "Another machine change is in flight — try again in a moment."
                                    .into(),
                            );
                        }
                    })
                    .child(el().size(8.0, 8.0).radius(4.0).fill(t.green))
                    .child(label(&source.name, 14.0, 400.0, t.text).truncate()),
            );
        }
    }
    // Above the composer pill in a thread; below the
    // centred new-chat composer (no room above).
    let rows = 1 + targets.len() + sources.len();
    #[expect(
        clippy::cast_precision_loss,
        reason = "menu row count is a handful of machines; f32 paint precision is enough"
    )]
    let height = 48.0 + rows as f32 * 38.0;
    menu.absolute(
        432.0,
        if s.new_chat {
            452.0
        } else {
            (680.0 - height).max(56.0)
        },
    )
}

fn permission_menu(s: &State, t: Tokens) -> El {
    let mut menu = col()
        .key("permission-menu")
        .w(416.0)
        .padding(6.0)
        .gap(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (i, (_, name, desc)) in PERMISSION_MODES.iter().enumerate() {
        let glyph = match i {
            0 => &HAND,
            1 => &CHECK,
            2 => &SHIELD,
            _ => &LOCK_OPEN,
        };
        menu = menu.child(
            row()
                .key(format!("permission-{i}"))
                .role("button")
                .label((*name).to_owned())
                .h(44.0)
                .items_center()
                .gap(12.0)
                .px(10.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if pick_permission(s, i) {
                        s.perm_open = false;
                    }
                })
                .child(icon(glyph, 18.0).color(if i == 3 {
                    t.pack(0x00FA_CE63)
                } else {
                    t.dim(0.85)
                }))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(label(name, 14.0, 500.0, t.text).truncate())
                        .child(label(desc, 12.5, 400.0, t.dim(0.6)).truncate()),
                )
                .child(if i == s.permission {
                    icon(&CHECK, 15.0).color(t.dim(0.85))
                } else {
                    el().size(15.0, 15.0)
                }),
        );
    }
    menu.absolute(742.0, 553.0)
}

/// Delivery menu (v1 `delivery-menu`, 316px,
/// side top / align end): Queue follow-up ↵ and
/// Steer now ⌘↵ rows with descriptions and the
/// picked row checked. Anchored above the pill at
/// the seeded composer right edge, like the
/// permission menu's fixed anchor.
fn delivery_menu(s: &State, t: Tokens) -> El {
    let steering = s.delivery_thread == current_thread_id(s) && s.delivery_steer;
    let mut menu = col()
        .key("delivery-menu")
        .w(316.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (pick, key, glyph, name, desc, keys) in [
        (
            DeliveryPick::Queue,
            "delivery-queue",
            &CLOCK_Q,
            "Queue follow-up",
            "After the current work finishes",
            "\u{21b5}",
        ),
        (
            DeliveryPick::Steer,
            "delivery-steer",
            &STEER_Q,
            "Steer now",
            "Guide the current turn now",
            "\u{2318}\u{21b5}",
        ),
    ] {
        menu = menu.child(
            row()
                .key(key)
                .role("button")
                .label(name)
                .a11y_selected(steering == (pick == DeliveryPick::Steer))
                .h(44.0)
                .items_center()
                .gap(10.0)
                .px(10.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| pick_delivery(s, pick))
                .child(icon(glyph, 14.0).color(t.dim(0.62)))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(1.0)
                        .child(label(name, 13.0, 500.0, t.text).truncate())
                        .child(label(desc, 12.0, 400.0, t.dim(0.6)).truncate()),
                )
                .child(kbd(keys, t))
                .child(if steering == (pick == DeliveryPick::Steer) {
                    icon(&CHECK, 15.0).color(t.text)
                } else {
                    el().size(15.0, 15.0)
                }),
        );
    }
    menu.absolute(842.0, 618.0)
}

/// Skill completion list (v1 `CompletionList`
/// skill rows): one opaque list floating 8px
/// above the composer at its full width, 36px
/// rows, 16px icon, title in full ink and the
/// description muted on one line, source label
/// trailing; the highlighted row names
/// Shift+Enter, and the row being read says
/// "Inserting text…" instead (#857). A skill
/// already standing in the draft carries the
/// attached check. Click picks; hover does not
/// move the highlight yet (no mouse-move claim
/// in this surface, named delta).
fn skill_menu_el(s: &State, t: Tokens) -> Option<El> {
    let (trigger, rows, index, loading) = skill_menu(s)?;
    let narrow = s.dock.open || s.rest.terminal_open || s.rest.panes.len() == 2;
    let (x, width, bottom) = if narrow {
        (364.0, 312.0, 700.0)
    } else if s.new_chat {
        (394.0, 792.0, 430.0)
    } else if s.transcript.is_empty() {
        (394.0, 792.0, 700.0)
    } else {
        (422.0, 736.0, 700.0)
    };
    // Ten 36px rows + the 6px list padding (v1
    // listMax 402 with a section label; skill
    // rows carry none here).
    let visible = rows.len().min(10);
    let height = if rows.is_empty() {
        48.0
    } else {
        #[expect(clippy::cast_precision_loss, reason = "visible rows capped at ten")]
        {
            visible as f32 * 36.0 + 12.0
        }
    };
    let mut menu = col()
        .key("completion")
        .role("listbox")
        .label("Skills")
        .w(width)
        .padding(6.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    if rows.is_empty() {
        let empty = if loading {
            "Loading agent skills"
        } else if trigger.sigil == skill_text::Sigil::Dollar {
            "No matching skills"
        } else {
            "No matching commands or skills"
        };
        menu = menu.child(
            row()
                .key("completion-empty")
                .h(36.0)
                .items_center()
                .px(10.0)
                .child(label(empty, 13.0, 400.0, t.dim(0.6))),
        );
    }
    // Keep the highlighted row in the painted
    // window when the list outgrows ten rows.
    let first = index
        .saturating_sub(9)
        .min(rows.len().saturating_sub(visible));
    for (offset, skill) in rows.iter().skip(first).take(visible).enumerate() {
        let i = first + offset;
        let active = i == index;
        let token = format!("${}", skill.name);
        let attached = s
            .draft
            .text
            .match_indices(&token)
            .any(|(at, _)| at + token.len() <= trigger.start || at >= s.draft.focus);
        let inserting = s.skills.inserting.as_deref() == Some(skill.path.as_str());
        let hint = if inserting {
            Some("Inserting text\u{2026}")
        } else if active && s.skills.inserting.is_none() {
            Some("\u{21e7}\u{21b5} Insert as text")
        } else {
            None
        };
        let trigger_row = trigger.clone();
        let skill_row = skill.clone();
        let mut row_el = row()
            .key(format!("completion-{i}"))
            .role("option")
            .label(skill.title())
            .a11y_selected(active)
            .h(36.0)
            .items_center()
            .gap(10.0)
            .px(10.0)
            .radius(8.0)
            .hover(t.wash(0.05))
            .on_press(move |s: &mut State| pick_skill(s, &trigger_row, &skill_row))
            .child(
                el().size(16.0, 16.0)
                    .center()
                    .child(icon(&SPARKLE, 16.0).color(if active { t.text } else { t.dim(0.85) })),
            )
            .child(label(&skill.title(), 13.0, 400.0, t.text).truncate());
        if let Some(description) = &skill.description
            && description != &skill.title()
        {
            row_el = row_el.child(
                label(description, 13.0, 400.0, t.dim(0.55))
                    .truncate()
                    .grow(1.0)
                    .shrink(),
            );
        } else {
            row_el = row_el.child(el().grow(1.0));
        }
        if let Some(hint) = hint {
            row_el = row_el.child(
                label(hint, 13.0, 400.0, t.dim(0.45))
                    .key(if inserting {
                        "completion-skill-text-loading"
                    } else {
                        "completion-insert-text"
                    })
                    .truncate(),
            );
        }
        row_el = row_el.child(label(&skill.source_label(), 13.0, 400.0, t.dim(0.45)).truncate());
        if attached {
            row_el = row_el.child(
                icon(&CHECK, 14.0)
                    .color(t.accent())
                    .key(format!("completion-attached-{i}")),
            );
        }
        if active || attached {
            row_el = row_el.fill(t.wash(if active { 0.08 } else { 0.05 }));
        }
        menu = menu.child(row_el);
    }
    Some(menu.absolute(x, bottom - height))
}

/// Interaction menu (#111): v1 416px wide, 44px two-line
/// rows, anchored start above the strip chip.
fn interaction_menu(s: &State, t: Tokens) -> El {
    let mut menu = col()
        .key("interaction-menu")
        .w(416.0)
        .padding(6.0)
        .gap(4.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (i, (name, desc)) in INTERACTION_MODES.iter().enumerate() {
        menu = menu.child(
            row()
                .key(format!("interaction-{}", INTERACTION_WIRE[i]))
                .role("button")
                .label((*name).to_owned())
                .h(44.0)
                .items_center()
                .gap(12.0)
                .px(10.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if pick_interaction(s, i) {
                        s.interaction_open = false;
                    }
                })
                .child(
                    icon(interaction_glyph(i), 18.0).color(if i == s.interaction && i > 0 {
                        t.pack(0x006C_B4EE)
                    } else {
                        t.dim(0.85)
                    }),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(label(name, 14.0, 500.0, t.text).truncate())
                        .child(label(desc, 12.5, 400.0, t.dim(0.6)).truncate()),
                )
                .child(if i == s.interaction {
                    icon(&CHECK, 15.0).color(t.dim(0.85))
                } else {
                    el().size(15.0, 15.0)
                }),
        );
    }
    // Above the strip: centred on the new-chat surface,
    // bottom-anchored in a thread (permission menu's
    // fixed anchor is the thread scene's).
    menu.absolute(432.0, if s.new_chat { 228.0 } else { 592.0 })
}

/// Content card border widths [top, right, bottom, left].
/// With the dock open the right edge is the dock's own
/// `borderLight` divider column (painted in `view`), not
/// the darker card edge — v1 DockShell `borderLeftWidth:
/// 0.6, borderColor: t.borderLight` inside one card.
fn content_border(s: &State) -> [f32; 4] {
    if (s.dock.open || s.rest.terminal_open) && s.rest.panes.len() != 2 {
        // Dock/terminal left edge is the borderLight
        // divider column painted in `view`, not card edge.
        [0.6, 0.0, 0.6, 0.6]
    } else {
        [0.6, 0.6, 0.6, 0.6]
    }
}

/// Empty-thread content + composer. Connection phases
/// replace/overlay it per the v1 shell.
fn content(s: &State, t: Tokens) -> El {
    match &s.conn {
        daemon::Conn::Connecting => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border_sides(content_border(s), t.card_edge)
                .child(connecting(s, t));
        }
        daemon::Conn::Unavailable { reason } => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border_sides(content_border(s), t.card_edge)
                .child(unavailable(t, reason));
        }
        daemon::Conn::NeedsPairing => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border_sides(content_border(s), t.card_edge)
                .child(unavailable(t, "This device is not paired with the daemon."));
        }
        daemon::Conn::Connected | daemon::Conn::Reconnecting { .. } => {}
    }
    if s.settings.requests_open && !s.settings.requests.is_empty() {
        if let Some(pal) = current_pal(s)
            && s.transcript.is_empty()
        {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .px(114.0)
                .pb(18.0)
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border_sides(content_border(s), t.card_edge)
                .child(pals_ui::empty_hero(
                    &s.pals_ui,
                    pal,
                    pal_mark_live(s, pal),
                    pal_smart_status(s, pal),
                    t,
                ))
                .child(settings::requests_view(s, t))
                .child(composer(s, t));
        }
        let body = col()
            .key("content")
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .items_center()
            .px(114.0)
            .pb(18.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .border_sides(content_border(s), t.card_edge)
            .child(
                label(
                    "Send a message to start the conversation.",
                    14.0,
                    400.0,
                    t.dim(0.20),
                )
                .mt(18.0),
            )
            .child(el().grow(1.0))
            .child(settings::requests_view(s, t))
            .child(composer(s, t));
        return body;
    }
    if s.pals_ui.open_group_record().is_some() {
        // Group chat stage (v1 `GroupChatPage`) replaces
        // the thread canvas while a group is open.
        return col()
            .key("content")
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .border_sides(content_border(s), t.card_edge)
            .child(pals_group_chat::stage(s, t));
    }
    if !s.transcript.is_empty() {
        let mut body = col()
            .key("content")
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .border_sides(content_border(s), t.card_edge)
            .child(transcript::view(s, t));
        // Active Pal chat: floating avatar + name chip
        // over the transcript (v1 PalFloatingHeader);
        // the transcript keeps 124px clear at the top.
        if let Some(pal) = current_pal(s) {
            body = body.child(pals_ui::floating_header(
                pal,
                pal_mark_live(s, pal),
                pal_smart_status(s, pal),
                t,
            ));
        }
        return body;
    }
    // New chat (b482d8f draft refs): scope headline over the
    // composer, group sitting above centre; empty thread keeps
    // the hint line + bottom composer (sidebar refs).
    let mut body = col()
        .key("content")
        .grow(1.0)
        .h_full()
        .items_center()
        .px(114.0)
        .pb(18.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides(content_border(s), t.card_edge);
    if s.new_chat {
        // Scope headline: the draft project's name, or
        // Free chat for an unscoped draft (v1).
        let scope = s
            .draft_project
            .as_ref()
            .and_then(|id| s.projects.iter().find(|p| &p.id == id))
            .map_or_else(|| "Free chat".to_owned(), |p| p.name.clone());
        body = body
            .child(el().grow(0.59))
            .child(
                row()
                    .key("new-chat-scope")
                    .role("button")
                    .label(scope.clone())
                    .h(30.0)
                    .mt(3.0)
                    .items_center()
                    .gap(6.0)
                    .child(label(&scope, 24.0, 500.0, t.text))
                    .child(icon(&CHEV_D, 14.0).color(t.dim(0.45))),
            )
            .child(el().h(19.0))
            .child(composer(s, t))
            .child(el().grow(1.0));
    } else if let Some(pal) = current_pal(s) {
        // Empty Pal chat: welcome hero, not the generic
        // hint (v1 PalEmptyHero).
        body = body
            .child(pals_ui::empty_hero(
                &s.pals_ui,
                pal,
                pal_mark_live(s, pal),
                pal_smart_status(s, pal),
                t,
            ))
            .child(settings::requests_view(s, t));
        if let Some(desk) = pal_desk(s, t) {
            body = body.child(desk);
        }
        body = body.child(composer(s, t));
    } else {
        body = body
            .child(
                label(
                    "Send a message to start the conversation.",
                    14.0,
                    400.0,
                    t.dim(0.20),
                )
                .mt(18.0),
            )
            .child(el().grow(1.0))
            .child(settings::requests_view(s, t))
            .child(composer(s, t));
    }
    body
}

/// Inactive split pane (Split right): header press focuses
/// it into the main content, X closes the split. Body paints
/// the pane's cached turns read-only; the composer stays
/// with the active pane, as the single transcript model
/// allows (docs/palette-commands.md).
fn split_pane(s: &State, t: Tokens) -> El {
    let inactive = 1 - s.rest.active_pane.min(1);
    let idx = s.rest.panes.get(inactive).copied().unwrap_or(s.selected);
    let title = s
        .thread_at(idx)
        .map_or_else(|| "Thread".to_owned(), |th| th.title.clone());
    let thread_id = s
        .thread_at(idx)
        .map_or_else(String::new, |th| th.id.clone());
    let header = row()
        .key("split-header")
        .h(46.0)
        .w_full()
        .items_center()
        .gap(6.0)
        .pl(14.0)
        .pr(8.0)
        .border_sides([0.0, 0.0, 0.6, 0.0], t.card_edge)
        .child(
            row()
                .key("split-focus")
                .role("button")
                .label(title.clone())
                .grow(1.0)
                .h_full()
                .items_center()
                .gap(6.0)
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| rest::focus_split(s))
                .child(
                    pals_ui::thread_avatar(&s.pals_ui, &thread_id, 14.0, t)
                        .unwrap_or_else(|| icon(&MARK, 12.0).color(CLAUDE)),
                )
                .child(
                    label(&title, 14.0, 500.0, t.text)
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                ),
        )
        .child(
            el().key("split-close")
                .role("button")
                .label("Close split pane")
                .size(24.0, 24.0)
                .radius(6.0)
                .center()
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| rest::close_split(s))
                .child(icon(&X, 13.0).color(t.dim(0.65))),
        );
    let mut body = col().key("split-body").w_full().px(18.0).py(14.0).gap(14.0);
    if s.rest.split_cache.is_empty() {
        body = body.child(label(&title, 15.0, 600.0, t.text).wrap()).child(
            label(
                "No messages loaded in this pane yet. Press its header to open it.",
                13.5,
                400.0,
                t.dim(0.62),
            )
            .wrap(),
        );
    }
    for (i, turn) in s.rest.split_cache.iter().enumerate() {
        if !turn.user.is_empty() {
            body = body.child(
                col()
                    .key(format!("split-turn-user-{i}"))
                    .gap(3.0)
                    .child(label("You", 11.5, 600.0, t.dim(0.5)))
                    .child(label(&turn.user, 14.0, 400.0, t.text).wrap()),
            );
        }
        if !turn.assistant.is_empty() {
            body = body.child(
                label(&turn.assistant, 14.0, 400.0, t.dim(0.95))
                    .key(format!("split-turn-{i}"))
                    .wrap(),
            );
        }
    }
    let pane = col()
        .key("split-pane")
        .fill(t.content)
        .child(header)
        .child(body.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    if s.rest.split_down {
        pane.h(320.0)
            .w_full()
            .min_w(0.0)
            .border_sides([0.6, 0.0, 0.0, 0.0], t.card_edge)
    } else {
        pane.w(380.0)
            .h_full()
            .min_h(0.0)
            .border_sides([0.0, 0.0, 0.0, 0.6], t.card_edge)
    }
}

/// Notice pill (toast equivalent): copy/settle/space
/// outcomes, press dismisses.
fn notice_pill(s: &State, t: Tokens) -> Option<El> {
    let notice = s.rest.notice.as_ref()?;
    // v1 moved-toast Undo action, while this notice is
    // still the move it belongs to.
    let undo = s
        .rest
        .notice_undo
        .as_ref()
        .is_some_and(|undo| &undo.notice == notice);
    let mut pill = row()
        .key("notice")
        .role("button")
        .label(notice.clone())
        .h(36.0)
        .px(16.0)
        .items_center()
        .gap(12.0)
        .radius(18.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.10))
        .shadow(2.0, 12.0, Color::BLACK.alpha(0.08))
        .hover(t.wash(0.04))
        .on_press(|s: &mut State| {
            s.rest.notice = None;
            s.rest.notice_undo = None;
        })
        .child(label(notice, 13.5, 400.0, t.dim(0.9)).truncate());
    if undo {
        pill = pill.child(
            row()
                .key("notice-undo")
                .role("button")
                .label("Undo")
                .h(24.0)
                .items_center()
                .px(10.0)
                .radius(12.0)
                .fill(t.wash(0.08))
                .hover(t.wash(0.14))
                .on_press(|s: &mut State| rest::undo_notice_move(s))
                .child(label("Undo", 13.0, 500.0, t.text)),
        );
    }
    Some(
        row()
            .key("notice-row")
            .w_full()
            .center()
            .absolute(0.0, 54.0)
            .child(pill),
    )
}

/// Agent toast stack (v1 `Toaster`): 356px cards, 16px
/// padding, 14px gap, 16px from the bottom-right corner,
/// newest three, title 13/500 over body 13, ink "Open
/// thread" pill. Seeded scenes carry no toasts.
fn toast_stack(s: &State, t: Tokens) -> Option<El> {
    if s.toasts.visible.is_empty() {
        return None;
    }
    let mut stack = col()
        .key("toast-stack")
        .w_full()
        .h_full()
        .items_end()
        .justify_end()
        .gap(14.0)
        .padding(16.0)
        .absolute(0.0, 0.0);
    for toast in s
        .toasts
        .visible
        .iter()
        .rev()
        .take(agent_toasts::VISIBLE)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let id = toast.id.clone();
        let thread_id = toast.thread_id.clone();
        let terminal_id = toast.id.strip_prefix("terminal:").map(|rest| {
            rest.rsplit_once(':')
                .map_or(rest, |(term, _)| term)
                .to_owned()
        });
        let open_label = if terminal_id.is_some() {
            "Open terminal"
        } else {
            "Open thread"
        };
        let text = col()
            .grow(1.0)
            .gap(2.0)
            .child(label(&toast.title, 13.0, 500.0, t.text).truncate())
            .child(label(&toast.body, 13.0, 400.0, t.text));
        let card = row()
            .key(format!("toast-{}", toast.id))
            .role("status")
            .label(format!("{}: {}", toast.title, toast.body))
            .w(356.0)
            .items_center()
            .gap(6.0)
            .padding(16.0)
            .radius(10.0)
            .fill(t.composer)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 12.0, Color::BLACK.alpha(0.10))
            .child(text)
            .child(
                row()
                    .key(format!("toast-open-{}", toast.id))
                    .role("button")
                    .label(open_label)
                    .h(24.0)
                    .items_center()
                    .px(10.0)
                    .radius(4.0)
                    .fill(t.text)
                    .on_press(move |s: &mut State| {
                        s.toasts.dismiss(&id);
                        match &terminal_id {
                            Some(terminal_id) => open_terminal_by_id(s, terminal_id),
                            None => open_thread_by_id(s, &thread_id),
                        }
                    })
                    .child(label(open_label, 12.0, 500.0, t.composer)),
            );
        stack = stack.child(card);
    }
    Some(stack)
}

/// Dialog button emphasis (v1 kit Button variants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogButton {
    /// Filled primary action.
    Primary,
    /// Secondary wash action.
    Secondary,
}

/// Small dialog button (v1 kit Button sm).
fn dialog_button(
    key: &str,
    text: &str,
    kind: DialogButton,
    enabled: settings::On,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let primary = kind == DialogButton::Primary;
    let enabled = enabled == settings::On::Yes;
    let mut button = row()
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
        button = button.hover(t.wash(0.09)).on_press(on_press);
    }
    button
}

/// Thread-goal editor (v1 dialogs/Goal): one editor, save
/// never sends a message; clear/pause/resume beside save.
fn goal_overlay(s: &State, t: Tokens) -> Option<El> {
    let f = &s.features;
    if !f.goal_open {
        return None;
    }
    let draft = f.goal_draft.text.trim().to_owned();
    let chars = draft.chars().count();
    let over = chars > features::MAX_GOAL_CHARS;
    let dirty = f.goal_loaded && draft != f.goal.as_ref().map_or("", |g| g.text.as_str());
    let can_save = f.goal_loaded && !f.goal_busy && !over && !draft.is_empty() && dirty;
    let mut body = col()
        .key("goal-dialog")
        .w(440.0)
        .gap(12.0)
        .padding(20.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(label(
            if f.goal.is_some() {
                "Thread goal"
            } else {
                "Set a goal"
            },
            15.0,
            600.0,
            t.text,
        ))
        .child(
            label(
                if f.goal.as_ref().is_some_and(|g| g.paused) {
                    "Paused: stored, but not sent to the agent until you resume it."
                } else {
                    "Sent to the agent with every turn until you pause or clear it. Saving sends nothing now."
                },
                13.0,
                400.0,
                t.dim(0.62),
            )
            .font(font(13.0, 400.0).lh(18.0))
            .wrap(),
        )
        .child(
            auto_grow(
                text_input(&f.goal_draft, font(14.0, 400.0).lh(19.6))
                    .key("goal-input")
                    .label("Thread goal")
                    .color(t.text)
                    .placeholder("What this thread exists to achieve…", t.dim(0.36))
                    .on_edit(|s: &mut State| &mut s.features.goal_draft),
                2,
                6,
            )
            .padding(10.0)
            .radius(10.0)
            .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
            .border(1.0, if over { t.red } else { t.wash(0.10) }),
        )
        .child(
            row()
                .items_center()
                .child(label(
                    &if over {
                        format!(
                            "{chars} of {} characters. Shorten it to save.",
                            features::MAX_GOAL_CHARS
                        )
                    } else if chars > 0 {
                        format!("About {} tokens each turn", chars.div_ceil(4))
                    } else {
                        String::new()
                    },
                    12.0,
                    400.0,
                    if over { t.red } else { t.dim(0.55) },
                ))
                .child(el().grow(1.0))
                .child(label(
                    &if chars > 0 {
                        format!("{chars} / {}", features::MAX_GOAL_CHARS)
                    } else {
                        String::new()
                    },
                    12.0,
                    400.0,
                    t.dim(0.55),
                )),
        );
    if !f.goal_loaded {
        body = body.child(label("Loading the current goal…", 13.0, 400.0, t.dim(0.62)));
    }
    if let Some(error) = &f.goal_error {
        body = body.child(label(error, 13.0, 400.0, t.red).wrap());
    }
    let mut actions = row().items_center().gap(6.0);
    if f.goal.is_some() {
        actions = actions.child(dialog_button(
            "goal-clear",
            "Clear",
            DialogButton::Secondary,
            (!f.goal_busy).into(),
            t,
            |s: &mut State| {
                let revision = s.features.goal.as_ref().map_or(0, |g| g.revision);
                s.features.goal_busy = true;
                s.features.outbox.push(features::Call::GoalClear {
                    thread_id: s.features.goal_thread.clone(),
                    expected_revision: revision,
                });
            },
        ));
    }
    actions = actions.child(el().grow(1.0)).child(dialog_button(
        "goal-cancel",
        "Cancel",
        DialogButton::Secondary,
        (!f.goal_busy).into(),
        t,
        |s: &mut State| s.features.goal_open = false,
    ));
    if let Some(goal) = &f.goal
        && !dirty
    {
        let paused = goal.paused;
        actions = actions.child(dialog_button(
            "goal-pause",
            if paused { "Resume" } else { "Pause" },
            DialogButton::Secondary,
            (!f.goal_busy).into(),
            t,
            move |s: &mut State| {
                let (text, revision) = s
                    .features
                    .goal
                    .as_ref()
                    .map_or_else(|| (String::new(), 0), |g| (g.text.clone(), g.revision));
                s.features.goal_busy = true;
                s.features.outbox.push(features::Call::GoalSet {
                    thread_id: s.features.goal_thread.clone(),
                    text,
                    paused: Some(!paused),
                    expected_revision: revision,
                });
            },
        ));
    }
    actions = actions.child(dialog_button(
        "goal-save",
        if f.goal_busy {
            "Saving…"
        } else {
            "Save goal"
        },
        DialogButton::Primary,
        can_save.into(),
        t,
        |s: &mut State| {
            let text = s.features.goal_draft.text.trim().to_owned();
            let revision = s.features.goal.as_ref().map_or(0, |g| g.revision);
            s.features.goal_busy = true;
            s.features.outbox.push(features::Call::GoalSet {
                thread_id: s.features.goal_thread.clone(),
                text,
                paused: None,
                expected_revision: revision,
            });
        },
    ));
    body = body.child(actions);
    Some(
        col()
            .key("goal-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(body)
            .absolute(0.0, 0.0),
    )
}

/// Migrate-to-project dialog (v1 nav/Migrate): searchable
/// same-machine project picker, archive ticked by default,
/// picking a row starts it (no confirm button).
fn migrate_overlay(s: &State, t: Tokens) -> Option<El> {
    let f = &s.features;
    if !f.migrate_open {
        return None;
    }
    let thread_id = current_thread_id(s);
    // Source project = the one holding the selected thread.
    let source = s.projects.iter().find(|p| {
        p.threads
            .iter()
            .any(|th| th.id == thread_id && !th.id.is_empty())
    });
    let query = f.migrate_query.text.trim().to_lowercase();
    let choices: Vec<&Project> = s
        .projects
        .iter()
        .filter(|p| {
            !p.id.is_empty()
                && p.id != daemon::FREE_CHAT_PROJECT_ID
                && Some(p.id.as_str()) != source.map(|src| src.id.as_str())
                && (query.is_empty()
                    || p.name.to_lowercase().contains(&query)
                    || p.path.to_lowercase().contains(&query))
        })
        .collect();
    let mut body = col()
        .key("migrate-dialog")
        .w(448.0)
        .gap(8.0)
        .padding(20.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .child(label("Migrate to project", 15.0, 600.0, t.text).grow(1.0))
                .child(
                    el().key("migrate-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| s.features.migrate_open = false)
                        .child(label("×", 16.0, 400.0, t.dim(0.62))),
                ),
        )
        .child(
            label(
                "Starts a new thread in the project you pick, on the same agent. It gets the conversation so far and is told the folder changed.",
                13.0,
                400.0,
                t.dim(0.62),
            )
            .font(font(13.0, 400.0).lh(18.0))
            .wrap(),
        )
        .child(
            row()
                .key("migrate-archive")
                .role("checkbox")
                .label("Archive the original thread")
                .a11y_selected(f.migrate_archive)
                .items_center()
                .gap(8.0)
                .pl(10.0)
                .py(4.0)
                .hover(t.wash(0.04))
                .on_press(|s: &mut State| {
                    s.features.migrate_archive = !s.features.migrate_archive;
                })
                .child(
                    el().size(16.0, 16.0)
                        .radius(4.0)
                        .center()
                        .border(1.0, t.wash(0.25))
                        .fill(if f.migrate_archive {
                            t.text
                        } else {
                            Color::TRANSPARENT
                        })
                        .child(if f.migrate_archive {
                            label("✓", 11.0, 600.0, t.content)
                        } else {
                            el().size(0.0, 0.0)
                        }),
                )
                .child(label("Archive the original thread", 13.0, 400.0, t.text)),
        )
        .child(
            text_input(&f.migrate_query, font(14.0, 400.0))
                .key("migrate-input")
                .label("Search projects")
                .color(t.text)
                .placeholder("Project name or folder", t.dim(0.36))
                .on_edit(|s: &mut State| &mut s.features.migrate_query)
                .padding(10.0)
                .radius(10.0)
                .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                .border(1.0, t.wash(0.10)),
        );
    if thread_id.is_empty() {
        body = body.child(label(
            "This thread is no longer listed.",
            13.0,
            400.0,
            t.dim(0.62),
        ));
    } else if choices.is_empty() {
        body = body.child(
            label(
                if query.is_empty() {
                    "No other project on this machine. Add the right folder as a project first."
                } else {
                    "No project matches."
                },
                13.0,
                400.0,
                t.dim(0.62),
            )
            .wrap(),
        );
    }
    for project in choices {
        let project_id = project.id.clone();
        let busy = f.migrate_busy.as_deref() == Some(project.id.as_str());
        body = body.child(
            row()
                .key(format!("migrate-{}", project.id))
                .role("button")
                .label(project.name.clone())
                .items_center()
                .gap(10.0)
                .px(10.0)
                .py(6.0)
                .radius(10.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if s.features.migrate_busy.is_some() {
                        return;
                    }
                    let thread_id = current_thread_id(s);
                    let Some(target) = s.projects.iter().find(|p| p.id == project_id).cloned()
                    else {
                        return;
                    };
                    let source = s
                        .projects
                        .iter()
                        .find(|p| {
                            p.threads
                                .iter()
                                .any(|th| th.id == thread_id && !th.id.is_empty())
                        })
                        .cloned();
                    let seed = features::migration_seed(
                        source.as_ref().map(|p| p.name.as_str()),
                        source.as_ref().map_or("", |p| p.path.as_str()),
                        &target.name,
                        &target.path,
                        &features::transcript_text(&s.transcript),
                    );
                    let title = s
                        .thread_at(s.selected)
                        .map_or_else(String::new, |th| th.title.clone());
                    s.features.migrate_busy = Some(project_id.clone());
                    s.features.migrate_error = None;
                    s.features.outbox.push(features::Call::Migrate {
                        thread_id,
                        project_id: project_id.clone(),
                        provider_kind: agent_kind(s, s.agent).to_owned(),
                        provider_instance: s
                            .instance
                            .clone()
                            .unwrap_or_else(|| agent_instance(s, s.agent)),
                        model: s.model_id.clone(),
                        effort: s.effort.clone(),
                        permission_mode: PERMISSION_WIRE[s.permission].to_owned(),
                        title,
                        seed,
                        archive: s.features.migrate_archive,
                    });
                })
                .child(icon(&FOLDER, 16.0).color(t.dim(0.62)))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .child(label(&project.name, 14.0, 400.0, t.text).truncate())
                        .child(
                            label(
                                &features::migration_path_label(&project.path),
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .truncate(),
                        ),
                )
                .child(if busy {
                    label("Migrating…", 12.5, 400.0, t.dim(0.62))
                } else {
                    el().size(0.0, 0.0)
                }),
        );
    }
    if let Some(error) = &f.migrate_error {
        body = body.child(label(error, 13.0, 400.0, t.red).wrap());
    }
    Some(
        col()
            .key("migrate-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(body)
            .absolute(0.0, 0.0),
    )
}

/// Worktree-merge eligibility (v1 TitleBar
/// `mergeSupported` + worktree + not subagent): the
/// selected thread runs in a worktree on this computer
/// and its daemon lists `threads.worktree.merge.v1`.
/// Remote threads stay hidden until a per-machine
/// feature read exists (the call already routes by
/// machine); subagent rows carry no flag here yet.
fn wt_merge_target(s: &State) -> Option<(String, Option<String>, Option<String>)> {
    if s.new_chat || !wt_merge::supported(&s.features.local_features) {
        return None;
    }
    let thread = s.thread_at(s.selected)?;
    let branch = thread.worktree_branch.as_ref()?;
    if thread.id.is_empty() || thread.machine_id.is_some() {
        return None;
    }
    Some((
        thread.id.clone(),
        thread.machine_id.clone(),
        Some(branch.clone()),
    ))
}

/// Export target for the header menu (v1 TitleBar
/// `header-export`): any real selected thread, local
/// or remote; seeded rows (empty id) and new chat
/// paint no menu, so seeded scenes are unchanged.
fn export_target(s: &State) -> Option<(String, Option<String>, String)> {
    if s.new_chat {
        return None;
    }
    let thread = s.thread_at(s.selected)?;
    if thread.id.is_empty() {
        return None;
    }
    Some((
        thread.id.clone(),
        thread.machine_id.clone(),
        thread.title.clone(),
    ))
}

/// Header dots button: opens the thread actions menu
/// while a row can paint (v1 header menu); otherwise
/// the inert chrome it was before.
fn thread_actions_button(key: &str, s: &State, t: Tokens) -> El {
    let button = chrome_button(key, &DOTS, t, t.chrome());
    if export_target(s).is_none() && wt_merge_target(s).is_none() {
        return button;
    }
    button
        .role("button")
        .label("Thread actions")
        .on_press(|s: &mut State| {
            s.features.thread_menu_open = !s.features.thread_menu_open;
        })
}

/// One header-menu row (v1 MenuItem, 28px).
fn thread_menu_row(
    key: &str,
    glyph: &'static Icon,
    text: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(8.0)
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.037))
        .on_press(on_press)
        .child(icon(glyph, 14.0).color(t.dim(0.62)))
        .child(label(text, 13.0, 400.0, t.text))
}

/// Thread header actions menu (v1 TitleBar menu,
/// minWidth 208): "Merge branch…" while eligible,
/// "Export thread…" for any real thread; other v1
/// rows (cleanup/fork/…) are still owed surfaces.
fn thread_actions_menu(s: &State, t: Tokens) -> Option<El> {
    if !s.features.thread_menu_open {
        return None;
    }
    let merge = wt_merge_target(s);
    let export = export_target(s);
    if merge.is_none() && export.is_none() {
        return None;
    }
    let mut menu = col()
        .key("thread-actions-menu")
        .w(208.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    if let Some((thread_id, machine, branch)) = merge {
        menu = menu.child(thread_menu_row(
            "header-worktree-merge",
            &BRANCH,
            "Merge branch…",
            t,
            move |s: &mut State| {
                s.features
                    .open_wt_merge(thread_id.clone(), machine.clone(), branch.clone());
            },
        ));
    }
    if let Some((thread_id, machine, title)) = export {
        menu = menu.child(thread_menu_row(
            "header-export",
            &DOWNLOAD,
            "Export thread…",
            t,
            move |s: &mut State| {
                s.features
                    .open_export(thread_id.clone(), machine.clone(), title.clone());
            },
        ));
    }
    Some(menu.absolute(1040.0, 40.0))
}

/// Export thread dialog (v1 dialogs/ExportThread, 512
/// wide): preparing line, built file + summary, or the
/// problem line with Try again; Close / Save ZIP
/// (Saving… while the fetch / panel runs, close
/// refused then).
fn export_overlay(s: &State, t: Tokens) -> Option<El> {
    let dialog = s.features.export.as_ref()?;
    let mut body = col()
        .key("export-thread")
        .role("status")
        .label(dialog.spoken())
        .w(512.0)
        .gap(12.0)
        .padding(16.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(label("Export thread", 15.0, 600.0, t.text))
                        .child(
                            label(&dialog.description(), 13.0, 400.0, t.dim(0.62))
                                .font(font(13.0, 400.0).lh(18.0))
                                .wrap(),
                        ),
                )
                .child(
                    el().key("export-thread-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| s.features.close_export())
                        .child(label("×", 16.0, 400.0, t.dim(0.62))),
                ),
        );
    if let Some(error) = &dialog.error {
        body = body.child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    label(
                        &format!("Couldn\u{2019}t export the thread. {error}"),
                        13.0,
                        400.0,
                        t.red,
                    )
                    .font(font(13.0, 400.0).lh(18.0))
                    .wrap()
                    .grow(1.0)
                    .shrink(),
                )
                .child(dialog_button(
                    "export-thread-retry",
                    "Try again",
                    DialogButton::Secondary,
                    settings::On::Yes,
                    t,
                    |s: &mut State| s.features.export_build(),
                )),
        );
    } else if let Some(built) = &dialog.built {
        body = body
            .child(
                label(&built.file_name, 14.0, 400.0, t.text)
                    .font(font(14.0, 400.0).lh(22.0))
                    .truncate(),
            )
            .child(
                label(&built.summary(), 14.0, 400.0, t.dim(0.62))
                    .font(font(14.0, 400.0).lh(22.0))
                    .wrap(),
            );
    } else {
        body = body.child(label("Preparing export…", 14.0, 400.0, t.dim(0.62)));
    }
    body = body.child(
        row()
            .items_center()
            .justify_end()
            .gap(8.0)
            .child(dialog_button(
                "export-thread-dismiss",
                "Close",
                DialogButton::Secondary,
                dialog.dismissible().into(),
                t,
                |s: &mut State| s.features.close_export(),
            ))
            .child(dialog_button(
                "export-thread-save",
                if dialog.busy { "Saving…" } else { "Save ZIP" },
                DialogButton::Primary,
                dialog.can_save().into(),
                t,
                |s: &mut State| s.features.export_save(),
            )),
    );
    // Nav Dialog: outside press dismisses (saving
    // refuses, `close_export`); card swallows its own.
    Some(
        col()
            .key("export-thread-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .on_background_press(|s: &mut State| s.features.close_export())
            .child(body.on_background_press(|_: &mut State| {}))
            .absolute(0.0, 0.0),
    )
}

/// Crash offer + report sheet (v1 dialogs/CrashOffer
/// 440 wide, dialogs/ReportProblem 560 wide): the offer
/// only asks; the sheet is the exact redacted issue
/// text, editable, with the diagnostics offer and
/// Copy report / Cancel / Open on GitHub. Nothing
/// leaves the computer until Copy or Open.
fn report_overlay(s: &State, t: Tokens) -> Option<El> {
    let dialog = s.features.report.as_ref()?;
    let body = match dialog {
        report_dialog::Dialog::Crash { .. } => col()
            .key("crash-offer")
            .w(440.0)
            .gap(12.0)
            .padding(20.0)
            .radius(14.0)
            .fill(t.content)
            .border(1.0, t.wash(0.10))
            .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
            .child(label("Koko closed unexpectedly", 17.0, 600.0, t.text))
            .child(
                label(
                    "Last time, Koko hit a problem and had to close. A report with the crash details and the end of the app log attached would help fix it. You can read exactly what would be sent, with anything personal already removed, before deciding.",
                    13.0,
                    400.0,
                    t.dim(0.62),
                )
                .font(font(13.0, 400.0).lh(19.0))
                .wrap(),
            )
            .child(
                row()
                    .items_center()
                    .justify_end()
                    .gap(8.0)
                    .child(dialog_button(
                        "crash-dismiss",
                        "Not now",
                        DialogButton::Secondary,
                        settings::On::Yes,
                        t,
                        |s: &mut State| s.features.close_report(),
                    ))
                    .child(dialog_button(
                        "crash-report",
                        "Report a bug",
                        DialogButton::Primary,
                        settings::On::Yes,
                        t,
                        |s: &mut State| s.features.report_from_crash(),
                    )),
            ),
        report_dialog::Dialog::Sheet(sheet) => {
            let report_dialog::Sheet {
                title,
                body: draft_body,
                diagnostics,
                diagnostics_added,
                ..
            } = &**sheet;
            let can_submit = dialog.can_submit();
            let mut sheet = col()
                .key("report-problem")
                .role("status")
                .label(dialog.spoken())
                .w(560.0)
                .gap(16.0)
                .padding(20.0)
                .radius(14.0)
                .fill(t.content)
                .border(1.0, t.wash(0.10))
                .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
                .child(label("Report a problem", 17.0, 600.0, t.text))
                .child(
                    col()
                        .gap(6.0)
                        .child(label("Title", 13.0, 500.0, t.text))
                        .child(
                            text_input(title, font(14.0, 400.0).lh(19.6))
                                .single_line()
                                .key("report-title")
                                .label("Title")
                                .color(t.text)
                                .on_edit(report_title_edit)
                                .padding(10.0)
                                .radius(10.0)
                                .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                                .border(1.0, t.wash(0.10)),
                        ),
                )
                .child(
                    col()
                        .gap(6.0)
                        .child(label("Details", 13.0, 500.0, t.text))
                        .child(
                            auto_grow(
                                text_input(draft_body, font(12.0, 400.0).lh(17.0))
                                    .key("report-body")
                                    .label("Details")
                                    .color(t.text)
                                    .on_edit(report_body_edit),
                                8,
                                20,
                            )
                            .padding(10.0)
                            .radius(10.0)
                            .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                            .border(1.0, t.wash(0.10)),
                        ),
                );
            if !diagnostics.is_empty() {
                let added = *diagnostics_added;
                sheet = sheet.child(
                    col()
                        .gap(8.0)
                        .child(
                            row()
                                .items_center()
                                .child(
                                    label(
                                        &format!(
                                            "Unrecognized provider events ({})",
                                            diagnostics.len()
                                        ),
                                        13.0,
                                        600.0,
                                        t.text,
                                    )
                                    .grow(1.0),
                                )
                                .child(dialog_button(
                                    "report-add-diagnostics",
                                    if added { "Added" } else { "Add to report" },
                                    DialogButton::Secondary,
                                    (!added).into(),
                                    t,
                                    |s: &mut State| {
                                        if let Some(dialog) = &mut s.features.report {
                                            dialog.add_diagnostics();
                                        }
                                    },
                                )),
                        )
                        .child(
                            label(
                                "Event types your harnesses sent that Koko does not map yet, with redacted samples. They are not included unless you add them, and you can edit or remove the added text above before sending.",
                                12.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .font(font(12.0, 400.0).lh(16.0))
                            .wrap(),
                        ),
                );
            }
            sheet.child(
                row()
                    .items_center()
                    .justify_end()
                    .gap(8.0)
                    .child(dialog_button(
                        "report-copy",
                        "Copy report",
                        DialogButton::Secondary,
                        can_submit.into(),
                        t,
                        |s: &mut State| {
                            let Some(draft) =
                                s.features.report.as_ref().and_then(|d| d.composed())
                            else {
                                return;
                            };
                            s.rest.notice = Some(
                                match copy_file::write_clipboard_text(
                                    &report_dialog::clipboard_text(&draft),
                                ) {
                                    Ok(()) => "Report copied".to_owned(),
                                    Err(reason) => {
                                        format!("Couldn\u{2019}t copy the report. {reason}")
                                    }
                                },
                            );
                        },
                    ))
                    .child(dialog_button(
                        "report-cancel",
                        "Cancel",
                        DialogButton::Secondary,
                        settings::On::Yes,
                        t,
                        |s: &mut State| s.features.close_report(),
                    ))
                    .child(dialog_button(
                        "report-open",
                        "Open on GitHub",
                        DialogButton::Primary,
                        can_submit.into(),
                        t,
                        |s: &mut State| {
                            if let Some(draft) =
                                s.features.report.as_ref().and_then(|d| d.composed())
                            {
                                s.features.report_open_url_pending =
                                    Some(report_dialog::report_issue_url(&draft));
                            }
                        },
                    )),
            )
        }
    };
    // Nav Dialog: outside press closes offer/sheet;
    // card swallows its own presses.
    Some(
        col()
            .key("report-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .on_background_press(|s: &mut State| s.features.close_report())
            .child(body.on_background_press(|_: &mut State| {}))
            .absolute(0.0, 0.0),
    )
}

/// Report field editors: the fields only paint on the
/// sheet; an edit landing after close writes the
/// scratch field rather than panic.
fn report_title_edit(s: &mut State) -> &mut TextEdit {
    match &mut s.features.report {
        Some(report_dialog::Dialog::Sheet(sheet)) => &mut sheet.title,
        _ => &mut s.features.report_scratch,
    }
}

fn report_body_edit(s: &mut State) -> &mut TextEdit {
    match &mut s.features.report {
        Some(report_dialog::Dialog::Sheet(sheet)) => &mut sheet.body,
        _ => &mut s.features.report_scratch,
    }
}

/// Worktree merge dialog (v1 dialogs/MergeBranch,
/// 512 wide): target picker, capped commit list,
/// verdict line, confirm gated on the previewed
/// heads. Refresh refetches; a refused confirm shows
/// fresh state beside the refusal.
fn wt_merge_overlay(s: &State, t: Tokens) -> Option<El> {
    let dialog = s.features.wt_merge.as_ref()?;
    let mut body = col()
        .key("worktree-merge-dialog")
        .w(512.0)
        .gap(12.0)
        .padding(16.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(
            row()
                .items_center()
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(label("Merge branch", 15.0, 600.0, t.text))
                        .child(
                            label(&dialog.description(), 13.0, 400.0, t.dim(0.62))
                                .font(font(13.0, 400.0).lh(18.0))
                                .wrap(),
                        ),
                )
                .child(
                    el().key("worktree-merge-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.06))
                        .on_press(|s: &mut State| s.features.close_wt_merge())
                        .child(label("×", 16.0, 400.0, t.dim(0.62))),
                ),
        );
    if let Some(error) = &dialog.error {
        body = body.child(
            label(error, 13.0, 400.0, t.red)
                .font(font(13.0, 400.0).lh(18.0))
                .wrap(),
        );
    }
    if dialog.checking() {
        body = body.child(label("Checking branches", 14.0, 400.0, t.dim(0.62)));
    }
    if let (Some(preview), None) = (&dialog.preview, &dialog.result) {
        let picker_enabled = !dialog.busy && !preview.targets.is_empty();
        let mut select = row()
            .key("worktree-merge-target")
            .role("button")
            .label("Target branch")
            .h(32.0)
            .grow(1.0)
            .shrink()
            .items_center()
            .gap(8.0)
            .px(10.0)
            .radius(8.0)
            .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
            .border(1.0, t.wash(0.10))
            .child(
                label(
                    preview
                        .target_branch
                        .as_deref()
                        .unwrap_or("No target branch"),
                    14.0,
                    400.0,
                    if preview.target_branch.is_some() && picker_enabled {
                        t.text
                    } else {
                        t.dim(0.45)
                    },
                )
                .grow(1.0)
                .shrink()
                .truncate(),
            )
            .child(icon(&CHEV_D, 12.0).color(t.dim(0.55)));
        if picker_enabled {
            select = select.hover(t.wash(0.05)).on_press(|s: &mut State| {
                if let Some(dialog) = &mut s.features.wt_merge {
                    dialog.picker_open = !dialog.picker_open;
                }
            });
        }
        body = body.child(
            row()
                .items_center()
                .gap(10.0)
                .child(label("Into", 14.0, 400.0, t.dim(0.62)))
                .child(select),
        );
        if dialog.picker_open && picker_enabled {
            let mut list = col()
                .key("worktree-merge-targets")
                .padding(4.0)
                .radius(10.0)
                .fill(t.popover)
                .border(1.0, t.wash(0.08));
            for target in &preview.targets {
                let branch = target.clone();
                let current = preview.target_branch.as_deref() == Some(target.as_str());
                list = list.child(
                    row()
                        .key(format!("worktree-merge-target-{target}"))
                        .role("button")
                        .label(target.clone())
                        .a11y_selected(current)
                        .h(28.0)
                        .items_center()
                        .gap(8.0)
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.037))
                        .on_press(move |s: &mut State| {
                            s.features.wt_merge_pick(branch.clone());
                        })
                        .child(
                            label(target, 13.0, 400.0, t.text)
                                .grow(1.0)
                                .shrink()
                                .truncate(),
                        )
                        .child(if current {
                            label("✓", 12.0, 600.0, t.dim(0.62))
                        } else {
                            el().size(0.0, 0.0)
                        }),
                );
            }
            body = body.child(list);
        }
        if !preview.commits.is_empty() {
            let mut commits = col().key("worktree-merge-commits").gap(4.0);
            for commit in &preview.commits {
                commits = commits.child(
                    row()
                        .gap(10.0)
                        .child(
                            label(&commit.short_id(), 13.0, 400.0, t.dim(0.62))
                                .font(font(13.0, 400.0).mono()),
                        )
                        .child(
                            label(&commit.subject, 14.0, 400.0, t.text)
                                .grow(1.0)
                                .shrink()
                                .truncate(),
                        ),
                );
            }
            if preview.more_commits() > 0 {
                commits = commits.child(label(
                    &format!("And {} more.", preview.more_commits()),
                    13.0,
                    400.0,
                    t.dim(0.62),
                ));
            }
            body = body.child(
                commits
                    .max_h(180.0)
                    .scroll(ScrollSpec::default())
                    .shrink()
                    .min_h(0.0),
            );
        }
        body = body.child(
            label(
                &preview.message,
                14.0,
                400.0,
                if preview.verdict.calm() {
                    t.text
                } else {
                    t.red
                },
            )
            .font(font(14.0, 400.0).lh(22.0))
            .wrap(),
        );
    }
    if let Some(result) = &dialog.result {
        body = body.child(
            label(&result.line(), 14.0, 400.0, t.text)
                .font(font(14.0, 400.0).lh(22.0))
                .wrap(),
        );
    }
    let mut actions = row().items_center().gap(8.0);
    if dialog.result.is_some() {
        actions = actions.child(el().grow(1.0)).child(dialog_button(
            "worktree-merge-done",
            "Done",
            DialogButton::Primary,
            (!dialog.busy).into(),
            t,
            |s: &mut State| s.features.close_wt_merge(),
        ));
    } else {
        let mut refresh = row()
            .key("worktree-merge-refresh")
            .role("button")
            .label("Refresh")
            .h(30.0)
            .items_center()
            .gap(6.0)
            .px(10.0)
            .radius(8.0)
            .child(icon(&REFRESH, 13.0).color(t.dim(0.72)))
            .child(label("Refresh", 13.0, 500.0, t.text));
        if !dialog.busy {
            refresh = refresh
                .hover(t.wash(0.05))
                .on_press(|s: &mut State| s.features.wt_merge_refresh());
        }
        actions = actions
            .child(refresh)
            .child(el().grow(1.0))
            .child(dialog_button(
                "worktree-merge-cancel",
                "Cancel",
                DialogButton::Secondary,
                (!dialog.busy).into(),
                t,
                |s: &mut State| s.features.close_wt_merge(),
            ))
            .child(dialog_button(
                "worktree-merge-confirm",
                if dialog.busy { "Merging…" } else { "Merge" },
                DialogButton::Primary,
                dialog.can_merge().into(),
                t,
                |s: &mut State| s.features.wt_merge_confirm(),
            ));
    }
    body = body.child(actions);
    Some(
        col()
            .key("worktree-merge-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(body)
            .absolute(0.0, 0.0),
    )
}

/// `usage.untracked_providers` out of a settings doc.
fn untracked_of(doc: &serde_json::Value) -> Vec<String> {
    doc.pointer("/usage/untracked_providers")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Ghost text button (v1 kit Button ghost, dialog rows).
fn usage_ghost_button(
    key: String,
    text: &str,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(10.0)
        .radius(7.0)
        .hover(t.wash(0.05))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.text))
}

/// Labelled dialog text field (v1 kit TextField).
fn usage_text_field(
    key: &str,
    name: &str,
    edit: &TextEdit,
    placeholder: &str,
    width: Option<f32>,
    t: Tokens,
    on_edit: fn(&mut State) -> &mut TextEdit,
) -> El {
    let mut field = text_input(edit, font(13.5, 400.0))
        .single_line()
        .key(key.to_owned())
        .label(name.to_owned())
        .color(t.text)
        .placeholder(placeholder.to_owned(), t.dim(0.36))
        .on_edit(on_edit)
        .padding(9.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
        .border(1.0, t.wash(0.10));
    field = match width {
        Some(width) => field.w(width),
        None => field.grow(1.0).shrink(),
    };
    col()
        .gap(4.0)
        .child(label(name, 11.0, 400.0, t.dim(0.62)))
        .child(field)
}

fn pricing_edit(at: usize) -> fn(&mut State) -> &mut TextEdit {
    match at {
        0 => |s: &mut State| &mut s.features.pricing_edits[0],
        1 => |s: &mut State| &mut s.features.pricing_edits[1],
        2 => |s: &mut State| &mut s.features.pricing_edits[2],
        3 => |s: &mut State| &mut s.features.pricing_edits[3],
        4 => |s: &mut State| &mut s.features.pricing_edits[4],
        5 => |s: &mut State| &mut s.features.pricing_edits[5],
        6 => |s: &mut State| &mut s.features.pricing_edits[6],
        _ => |s: &mut State| &mut s.features.pricing_edits[7],
    }
}

fn quota_edit(at: usize) -> fn(&mut State) -> &mut TextEdit {
    match at {
        0 => |s: &mut State| &mut s.features.quota_edits[0],
        1 => |s: &mut State| &mut s.features.quota_edits[1],
        _ => |s: &mut State| &mut s.features.quota_edits[2],
    }
}

/// Embedded login terminal (v1 `TerminalScreen`
/// 382x256 in the sheet): styled PTY rows + cursor,
/// click/autofocus keys and paste go to the program.
/// Root chords yield while it holds focus.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "host reduced-motion flag from the view's Cx; an enum would only rename it"
)]
fn account_terminal_el(s: &State, t: Tokens, reduced_motion: bool) -> El {
    // Same v1 terminal metrics as the pane: 11.667px
    // weight 300, one glyph per 7px cell.
    let mono = term_font();
    let mut screen = col()
        .key("account-terminal")
        .role("textbox")
        .label("Sign-in terminal")
        .focusable(true)
        .on_key_preview(|s: &mut State, ev: &KeyEvent, tx: &mut Tx| {
            // Paste chord (v1 terminal paste): macOS
            // logo+V, Ctrl+Shift+V elsewhere; plain
            // Ctrl+V stays the program's.
            let paste = if cfg!(target_os = "macos") {
                ev.mods.logo && ev.is_command('v')
            } else {
                ev.mods.ctrl && ev.mods.shift && ev.is_command('v')
            };
            if paste {
                tx.read_clipboard(|s: &mut State, content, _| {
                    s.features.login_term_paste(content.text());
                });
                return true;
            }
            s.features.login_term_key(ev)
        })
        .on_focus_within_change(|s: &mut State, within, _tx: &mut Tx| {
            s.features.login_term_focused = within;
            if let Some(session) = &mut s.features.login_term {
                if within {
                    session.note_focus();
                } else {
                    session.note_blur();
                }
            }
        })
        .on_layout(move |s: &mut State, _rect: [f32; 4]| {
            s.reduced_motion = reduced_motion;
        })
        .h(256.0)
        .radius(8.0)
        .border(1.0, t.wash(0.10))
        .fill(t.wash(0.03))
        .pl(12.0)
        .pr(8.0)
        .pt(2.0)
        .clip_rounded(8.0);
    let Some(session) = &s.features.login_term else {
        return screen
            .child(label("Starting terminal\u{2026}", 12.0, 400.0, t.dim(0.55)).font(mono));
    };
    let start = session.paint_row_count().saturating_sub(12);
    let rows = session.paint_window(start..usize::MAX);
    let cursor = session.cursor_paint(s.features.login_term_focused, reduced_motion);
    for (offset, paint_row) in rows.iter().enumerate() {
        let i = start + offset;
        let mut text = String::new();
        let mut spans: Vec<Span> = Vec::new();
        let mut strikes: Vec<(usize, usize)> = Vec::new();
        // Custom glyphs (v1 glyphs.ts, same Screen):
        // box/block cells hold a space and paint as
        // cell-filling rects (x, y, w, h, ink).
        let mut glyphs: Vec<(f32, f32, f32, f32, Color)> = Vec::new();
        let mut column = 0_usize;
        for run in &paint_row.runs {
            let run_column = column;
            column += run.columns;
            let pen = &run.pen;
            let (plain, run_glyphs) = terminal::plain_and_glyphs(&run.text, pen, 21.0);
            let span_start = text.len();
            text.push_str(&plain);
            let span_end = text.len();
            let rgb = |color: terminal::TermColor| t.term_color(session, color);
            let bright = |color: terminal::TermColor| match color {
                terminal::TermColor::Indexed(i) if pen.bold && i < 8 => {
                    rgb(terminal::TermColor::Indexed(i + 8))
                }
                other => rgb(other),
            };
            let default_fg = if t.dark {
                Color::srgb(0x00ED_F1F7)
            } else {
                Color::srgb(0x001C_2129)
            };
            let fg = if pen.hidden {
                Some(Color::TRANSPARENT)
            } else if pen.inverse {
                Some(pen.bg.map_or(t.content, rgb))
            } else {
                pen.fg.map(bright)
            };
            if !run_glyphs.is_empty() {
                // Rect ink follows the span ink (dim at
                // half alpha; shade blocks multiply).
                let (color, alpha) = match fg {
                    Some(color) if pen.dim => (color, 0.5),
                    Some(color) => (color, 1.0),
                    None if pen.dim => (default_fg, 0.5),
                    None => (default_fg, 1.0),
                };
                for (col, rect) in run_glyphs {
                    #[expect(clippy::cast_precision_loss, reason = "column <= 512")]
                    let x = (run_column + col) as f32 * 7.0 + rect.x;
                    glyphs.push((x, rect.y, rect.w, rect.h, color.alpha(alpha * rect.alpha)));
                }
            }
            if *pen == terminal::Pen::default() {
                continue;
            }
            let mut span = Span::new(span_start, span_end);
            if let Some(color) = fg {
                span = span.color(if pen.dim { color.alpha(0.5) } else { color });
            } else if pen.dim {
                span = span.color(default_fg.alpha(0.5));
            }
            let bg = if pen.inverse {
                Some(pen.fg.map_or(t.text, bright))
            } else {
                pen.bg.map(rgb)
            };
            if let Some(color) = bg {
                span = span.bg(color, 0.0);
            }
            if pen.bold {
                span = span.weight(500.0);
            }
            if pen.italic {
                span = span.italic();
            }
            if (pen.underline || pen.link.is_some()) && !pen.hidden {
                span = span.underline(
                    pen.underline_color
                        .map(rgb)
                        .unwrap_or_else(|| fg.unwrap_or(default_fg)),
                );
            }
            if pen.strike {
                strikes.push((span_start, span_end));
            }
            spans.push(span);
        }
        // Baseline 1px down, as the pane screen
        // (JetBrains Mono ascent, rest.rs).
        let mut line_el = rich(text, spans)
            .mt(1.0)
            .font(mono)
            .color(if t.dark {
                Color::srgb(0x00ED_F1F7)
            } else {
                Color::srgb(0x001C_2129)
            })
            .grow(1.0)
            .shrink()
            .truncate();
        for (span_start, span_end) in strikes {
            line_el = line_el.strike(span_start, span_end, None);
        }
        let mut row_el = row()
            .key(format!("account-terminal-line-{offset}"))
            .h(21.0)
            .child(line_el);
        for (n, (x, y, w, h, color)) in glyphs.into_iter().enumerate() {
            row_el = row_el.child(
                el().key(format!("account-terminal-glyph-{offset}-{n}"))
                    .absolute(x, y)
                    .size(w, h)
                    .fill(color),
            );
        }
        if let Some((cursor_row, cursor_col, shape)) = cursor
            && cursor_row == i
            && session.info.alive
        {
            row_el = row_el.child(rest::terminal_cursor_el(
                session,
                cursor_col,
                shape,
                t,
                mono,
                "account-terminal-cursor",
            ));
        }
        screen = screen.child(row_el);
    }
    screen
}

/// Account sheet (v1 `dialogs/Account.tsx` at 49fe014):
/// 448 dialog, pick agent + name + machines, then one
/// sign-in per machine in queue order — update step,
/// borrow, authorize-only handoff, browser / paste /
/// device / embedded-terminal steps, duplicate +
/// someone-else + error + summary. Footer Cancel (and
/// Skip on a queue) left of the primary; close X
/// cancels a running sign-in (features).
/// Problem-detail disclosure (v1 `useDetails`): ghost
/// Show/Hide details toggle; open paints the technical
/// text in a mono box with a copy button. Detail is
/// daemon words, never a secret value.
fn account_problem_details(detail: &str, open: settings::On, key: &str, t: Tokens) -> El {
    let open = open == settings::On::Yes;
    let mut col = col().gap(6.0).items_start().w_full().child(
        row()
            .key(format!("{key}-details"))
            .role("button")
            .label(if open { "Hide details" } else { "Show details" })
            .a11y_selected(open)
            .h(26.0)
            .items_center()
            .px(8.0)
            .radius(7.0)
            .hover(t.wash(0.05))
            .on_press(|s: &mut State| {
                if let Some(sheet) = &mut s.features.account_sheet {
                    sheet.details_open = !sheet.details_open;
                }
            })
            .child(label(
                if open { "Hide details" } else { "Show details" },
                12.5,
                500.0,
                t.dim(0.75),
            )),
    );
    if open {
        let copy = detail.to_owned();
        col = col.child(
            row()
                .key(format!("{key}-detail"))
                .gap(8.0)
                .items_start()
                .w_full()
                .padding(8.0)
                .radius(9.0)
                .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                .border(1.0, t.wash(0.10))
                .child(
                    label(detail, 12.0, 400.0, t.dim(0.8))
                        .font(font(12.0, 400.0).mono().lh(18.0))
                        .wrap()
                        .grow(1.0)
                        .shrink(),
                )
                .child(
                    row()
                        .key(format!("{key}-copy"))
                        .role("button")
                        .label("Copy details")
                        .h(24.0)
                        .items_center()
                        .px(8.0)
                        .radius(6.0)
                        .hover(t.wash(0.06))
                        .on_press(move |_s: &mut State, tx: &mut Tx| {
                            tx.copy_then(copy.clone(), |s: &mut State, result, _| {
                                s.rest.notice = Some(match result {
                                    Ok(()) => "Copied".to_owned(),
                                    Err(err) => format!("Copy failed: {err}"),
                                });
                            });
                        })
                        .child(label("Copy", 12.0, 500.0, t.dim(0.75))),
                ),
        );
    }
    col
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "host reduced-motion flag from the view's Cx; an enum would only rename it"
)]
fn account_sheet_overlay(s: &State, t: Tokens, reduced_motion: bool) -> Option<El> {
    let sheet = s.features.account_sheet.as_ref()?;
    let kind = sheet.kind.clone().unwrap_or_default();
    let agent = features::provider_name(&kind).to_owned();
    let login = sheet.login.as_ref();
    let step = features::login_step(login);
    let verifying = login.is_some_and(|login| login.phase == "verifying");
    let item = sheet.item();
    let remote = sheet.remote();
    let machine_name = item
        .as_ref()
        .map(|item| item.machine.clone())
        .unwrap_or_default();
    let on_machine = sheet.on_machine();
    let multi = sheet.queue.len() > 1;
    let mut body = col().gap(12.0).px(16.0).pt(16.0).pb(16.0);
    if multi && !sheet.summary {
        // Queue progress chips (v1): machine names, or
        // the account when every item shares a machine.
        let same_machine = sheet
            .queue
            .iter()
            .all(|entry| entry.machine_id == sheet.queue[0].machine_id);
        let mut chips = row().key("account-queue").gap(6.0).items_center();
        for (at, entry) in sheet.queue.iter().enumerate() {
            let label_text = if same_machine {
                entry
                    .name
                    .clone()
                    .or_else(|| entry.email.clone())
                    .unwrap_or_else(|| features::provider_name(&entry.kind).to_owned())
            } else {
                entry.machine.clone()
            };
            let result = sheet.results.get(at).copied().flatten();
            let mark = match result {
                Some("signed_in" | "already" | "borrowed") => "\u{2713} ",
                Some("skipped") => "\u{2013} ",
                Some(_) => "! ",
                None => "",
            };
            let current = at == sheet.index;
            chips = chips.child(
                row()
                    .key(format!("account-queue-{at}"))
                    .h(24.0)
                    .items_center()
                    .px(9.0)
                    .radius(12.0)
                    .fill(if current { t.wash(0.08) } else { t.wash(0.04) })
                    .child(label(
                        &format!("{mark}{label_text}"),
                        12.0,
                        if current { 600.0 } else { 400.0 },
                        if current || result.is_some() {
                            t.text
                        } else {
                            t.dim(0.62)
                        },
                    )),
            );
        }
        body = body.child(chips);
    }
    let mut footer = row()
        .items_center()
        .gap(8.0)
        .px(16.0)
        .py(12.0)
        .child(el().grow(1.0))
        .child(dialog_button(
            "account-cancel",
            "Cancel",
            DialogButton::Secondary,
            settings::On::Yes,
            t,
            |s: &mut State| s.features.close_account_sheet(),
        ));
    if multi && !sheet.summary {
        footer = footer.child(dialog_button(
            "account-skip",
            "Skip",
            DialogButton::Secondary,
            settings::On::Yes,
            t,
            |s: &mut State| s.features.account_sheet_skip(),
        ));
    }
    let title = |text: &str, center: bool| {
        let mut el = label(text, 18.0, 600.0, t.text)
            .font(font(18.0, 600.0).lh(22.5))
            .wrap();
        if center {
            el = el.center();
        }
        el
    };
    let desc = |text: &str, center: bool| {
        let mut el = label(text, 14.0, 400.0, t.dim(0.62))
            .font(font(14.0, 400.0).lh(19.25))
            .wrap();
        if center {
            el = el.center();
        }
        el
    };
    let quiet = |key: &str, text: &str, on_press: fn(&mut State)| {
        row()
            .key(key.to_owned())
            .role("button")
            .label(text.to_owned())
            .h(26.0)
            .items_center()
            .px(8.0)
            .radius(7.0)
            .hover(t.wash(0.05))
            .on_press(on_press)
            .child(label(text, 12.5, 500.0, t.dim(0.75)))
    };
    if sheet.summary {
        // Queue summary (v1): counts + one row per machine.
        let ok = sheet
            .results
            .iter()
            .filter(|r| matches!(r, Some("signed_in" | "already" | "borrowed")))
            .count();
        let total = sheet.queue.len();
        let head = if ok == total {
            format!("Signed in on {total} machines")
        } else if ok > 0 {
            format!("Signed in on {ok} of {total}")
        } else {
            format!("{agent} isn\u{2019}t signed in")
        };
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(if ok > 0 {
                        hue(0x0022_C55E).alpha(0.12)
                    } else {
                        t.red.alpha(0.10)
                    })
                    .child(label(
                        if ok > 0 { "\u{2713}" } else { "!" },
                        20.0,
                        600.0,
                        if ok > 0 { hue(0x0022_C55E) } else { t.red },
                    )),
            )
            .child(title(&head, true));
        if let Some(email) = &sheet.settled_email {
            body = body.child(desc(email, true));
        }
        let mut rows = col().key("account-summary").gap(6.0).w_full();
        for (at, entry) in sheet.queue.iter().enumerate() {
            let word = match sheet.results.get(at).copied().flatten() {
                Some("signed_in" | "borrowed") => "Signed in",
                Some("already") => "Already signed in",
                Some("skipped") => "Skipped",
                _ => "Not signed in",
            };
            let detail = match (&entry.lender, sheet.results.get(at).copied().flatten()) {
                (Some((lender, _)), Some("borrowed")) => {
                    format!("Using {lender}\u{2019}s sign-in")
                }
                _ => features::provider_name(&entry.kind).to_owned(),
            };
            rows = rows.child(
                row()
                    .items_center()
                    .gap(12.0)
                    .child(
                        col()
                            .grow(1.0)
                            .child(label(&entry.machine, 13.5, 500.0, t.text))
                            .child(label(&detail, 12.0, 400.0, t.dim(0.62))),
                    )
                    .child(label(word, 12.5, 500.0, t.dim(0.8))),
            );
        }
        body = body.child(rows);
        footer = row()
            .items_center()
            .gap(8.0)
            .px(16.0)
            .py(12.0)
            .child(el().grow(1.0))
            .child(dialog_button(
                "account-done",
                "Done",
                DialogButton::Primary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.close_account_sheet(),
            ));
    } else if sheet.update_step {
        body = body
            .child(title(&format!("Update Koko on {machine_name}"), false))
            .child(desc(
                "It runs an older Koko that can\u{2019}t take sign-ins from here.",
                false,
            ));
        if let Some(line) = &sheet.update_line {
            body = body.child(desc(line, false).key("account-update-line"));
        }
        footer = footer.child(dialog_button(
            "account-update",
            if sheet.update_busy {
                "Updating\u{2026}"
            } else {
                "Update"
            },
            DialogButton::Primary,
            (!sheet.update_busy).into(),
            t,
            |s: &mut State| s.features.account_sheet_update(),
        ));
    } else if let Some((head, message, instead)) = &sheet.borrow_error {
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(t.red.alpha(0.10))
                    .child(label("!", 20.0, 600.0, t.red)),
            )
            .child(title(head, true))
            .child(desc(message, true).key("account-error"));
        let instead = instead.clone();
        footer = footer
            .child(dialog_button(
                "account-sign-in-instead",
                &instead,
                DialogButton::Secondary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.account_sheet_sign_in_instead(),
            ))
            .child(dialog_button(
                "account-retry",
                "Try again",
                DialogButton::Primary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.account_sheet_retry(),
            ));
    } else if sheet.borrow_busy
        || item.as_ref().is_some_and(|entry| entry.method == "borrow")
            && login.is_none()
            && sheet.failure.is_none()
    {
        let lender = item
            .as_ref()
            .and_then(|entry| entry.lender.as_ref().map(|(name, _)| name.clone()))
            .unwrap_or_default();
        body = body
            .child(title(
                &format!("Using {lender}\u{2019}s sign-in on {machine_name}\u{2026}"),
                false,
            ))
            .child(el().h(64.0).radius(6.0).fill(t.wash(0.06)));
    } else if let Some(unbind) = &sheet.unbind_error {
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(t.red.alpha(0.10))
                    .child(label("!", 20.0, 600.0, t.red)),
            )
            .child(title("Unable to sign in", true))
            .child(desc(unbind, true).key("account-error"));
        footer = footer.child(dialog_button(
            "account-retry",
            "Try again",
            DialogButton::Primary,
            settings::On::Yes,
            t,
            |s: &mut State| s.features.account_sheet_retry(),
        ));
    } else if let Some(done) = &sheet.done_title {
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(hue(0x0022_C55E).alpha(0.12))
                    .child(label("\u{2713}", 20.0, 600.0, hue(0x0022_C55E))),
            )
            .child(title(done, true));
        footer = row()
            .items_center()
            .gap(8.0)
            .px(16.0)
            .py(12.0)
            .child(el().grow(1.0))
            .child(dialog_button(
                "account-done",
                "Done",
                DialogButton::Primary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.close_account_sheet(),
            ));
    } else if sheet.failure.is_some() || sheet.lost.is_some() || step == Some("error") {
        let where_ = if remote {
            machine_name.clone()
        } else {
            "this computer".to_owned()
        };
        let (head, message) = if let Some(failure) = &sheet.failure {
            (format!("Unable to sign in{on_machine}"), failure.clone())
        } else if sheet.lost == Some("offline") {
            (
                format!("Lost the connection to {where_}"),
                "Try again when it\u{2019}s back.".to_owned(),
            )
        } else if sheet.lost == Some("ended") {
            (
                "The sign-in ended".to_owned(),
                format!(
                    "{} restarted or stopped waiting for it. Try again.",
                    if remote {
                        machine_name
                    } else {
                        "This computer".to_owned()
                    }
                ),
            )
        } else {
            (
                format!("Unable to sign in{on_machine}"),
                login
                    .and_then(|login| login.error.clone())
                    .unwrap_or_else(|| "Try again, or show the terminal.".to_owned()),
            )
        };
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(t.red.alpha(0.10))
                    .child(label("!", 20.0, 600.0, t.red)),
            )
            .child(title(&head, true))
            .child(desc(&message, true).key("account-error"));
        if let Some(detail) = login.and_then(|login| login.problem_detail.clone()) {
            body = body.child(account_problem_details(
                &detail,
                sheet.details_open.into(),
                "account-error",
                t,
            ));
        }
        if sheet.lost.is_none()
            && !sheet.legacy
            && login.is_some_and(|login| login.mode != "terminal")
        {
            footer = footer.child(dialog_button(
                "account-show-terminal",
                "Show terminal",
                DialogButton::Secondary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.account_sheet_restart("terminal"),
            ));
        }
        footer = footer.child(dialog_button(
            "account-retry",
            "Try again",
            DialogButton::Primary,
            settings::On::Yes,
            t,
            |s: &mut State| s.features.account_sheet_retry(),
        ));
    } else if let Some(other) = &sheet.other_email {
        let added_as = login
            .and_then(|login| login.duplicate_of.clone())
            .map(|dup| {
                if dup == "default" {
                    "the terminal login".to_owned()
                } else {
                    let name = sheet
                        .accounts
                        .iter()
                        .find(|a| a.kind == kind && a.instance.as_deref() == Some(dup.as_str()))
                        .map(|a| a.name.clone());
                    features::account_display_name(Some(&dup), name.as_deref())
                }
            });
        let note = if let Some(added) = &added_as {
            format!("It\u{2019}s already added as {added}.")
        } else if let Some(previous) = login.and_then(|login| login.previous_email.clone()) {
            let target = sheet.target_name.clone().unwrap_or_else(|| agent.clone());
            format!("{target} was {previous}.")
        } else {
            String::new()
        };
        body = body
            .items_center()
            .gap(8.0)
            .child(account_avatar(
                &kind,
                None,
                sheet.instance.as_deref(),
                32.0,
                t,
            ))
            .child(title(
                &if remote {
                    format!("{machine_name} signed in as {other}")
                } else {
                    format!("This computer signed in as {other}")
                },
                true,
            ))
            .child(desc(&note, true));
        if added_as.is_none() {
            footer = footer.child(dialog_button(
                "account-keep",
                "Keep",
                DialogButton::Secondary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.account_sheet_keep(),
            ));
        }
        footer = footer.child(dialog_button(
            "account-retry",
            "Try again",
            DialogButton::Primary,
            settings::On::Yes,
            t,
            |s: &mut State| {
                if let Some(sheet) = &mut s.features.account_sheet {
                    sheet.other_email = None;
                    sheet.handled_id = None;
                }
                let mode = s
                    .features
                    .account_sheet
                    .as_ref()
                    .and_then(|sheet| sheet.params.as_ref().map(|p| p.mode.clone()))
                    .unwrap_or_else(|| "browser".to_owned());
                s.features.account_sheet_restart(&mode);
            },
        ));
    } else if let Some(finish_error) = &sheet.finish_error {
        body = body
            .items_center()
            .gap(8.0)
            .child(
                el().size(40.0, 40.0)
                    .radius(20.0)
                    .center()
                    .fill(t.red.alpha(0.10))
                    .child(label("!", 20.0, 600.0, t.red)),
            )
            .child(title("Couldn\u{2019}t save the account", true))
            .child(desc(finish_error, true).key("account-error"));
        footer = footer.child(dialog_button(
            "account-retry",
            "Try again",
            DialogButton::Primary,
            settings::On::Yes,
            t,
            |s: &mut State| {
                if let Some(sheet) = &mut s.features.account_sheet {
                    sheet.finish_error = None;
                }
                // Re-settle the signed-in login.
                s.features.account_sheet_retry();
            },
        ));
    } else if step == Some("duplicate")
        && let Some(login) = login
    {
        let dup = login.duplicate_of.clone().unwrap_or_default();
        let existing = sheet
            .accounts
            .iter()
            .find(|a| a.kind == kind && a.instance.as_deref() == Some(dup.as_str()));
        let is_cli = dup == "default";
        let existing_name =
            features::account_display_name(Some(&dup), existing.map(|a| a.name.as_str()));
        body = body
            .items_center()
            .gap(8.0)
            .child(account_avatar(
                &kind,
                existing.and_then(|a| a.color.as_deref()),
                Some(&dup),
                32.0,
                t,
            ))
            .child(title(
                &if is_cli {
                    if remote {
                        format!("Already signed in on {machine_name}")
                    } else {
                        "Already signed in on this computer".to_owned()
                    }
                } else {
                    format!("Already added as {existing_name}")
                },
                true,
            ))
            .child(desc(
                &if is_cli {
                    format!("This is the account your {agent} terminal login uses.")
                } else {
                    format!(
                        "{} is {agent}\u{2019}s {existing_name} account.",
                        login.email.as_deref().unwrap_or("This email")
                    )
                },
                true,
            ));
        footer = row()
            .items_center()
            .gap(8.0)
            .px(16.0)
            .py(12.0)
            .child(el().grow(1.0))
            .child(dialog_button(
                "account-done",
                "Done",
                DialogButton::Primary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.close_account_sheet(),
            ));
    } else if sheet.queue.is_empty() && login.is_none() && !sheet.starting {
        // Pick step (v1 PickDialog + PickStep).
        body = body.child(title("Add an account", false));
        let mut tiles = col().key("account-provider").gap(8.0);
        for chunk in features::SIGN_IN_KINDS.chunks(3) {
            let mut line = row().gap(8.0);
            for option in chunk {
                let option = *option;
                let available = s
                    .catalog
                    .iter()
                    .find(|row| row.kind == option)
                    .is_none_or(|row| row.available);
                let selected = sheet.kind.as_deref() == Some(option);
                line = line.child(
                    col()
                        .key(format!("account-provider-{option}"))
                        .role("radio")
                        .label(features::provider_name(option).to_owned())
                        .a11y_selected(selected)
                        .w(131.0)
                        .gap(8.0)
                        .padding(12.0)
                        .radius(12.0)
                        .border(1.0, if selected { t.text } else { t.wash(0.10) })
                        .fill(if selected {
                            t.wash(0.06)
                        } else {
                            Color::TRANSPARENT
                        })
                        .hover(t.wash(0.04))
                        .on_press(move |s: &mut State| {
                            let available = s
                                .catalog
                                .iter()
                                .find(|row| row.kind == option)
                                .is_none_or(|row| row.available);
                            if !available {
                                // v1: not installed goes to
                                // Settings > Agents.
                                s.features.close_account_sheet();
                                s.settings.open = true;
                                s.settings.tab = settings::AGENTS_TAB;
                                return;
                            }
                            if let Some(sheet) = &mut s.features.account_sheet {
                                sheet.kind = Some(option.to_owned());
                            }
                        })
                        .child(settings::provider_mark(option, 18.0, t))
                        .child(label(
                            features::provider_name(option),
                            14.0,
                            500.0,
                            if available { t.text } else { t.dim(0.55) },
                        ))
                        .child(if available {
                            el().size(0.0, 0.0)
                        } else {
                            label("Not installed", 13.0, 400.0, t.dim(0.62))
                        }),
                );
            }
            tiles = tiles.child(line);
        }
        body = body.child(tiles);
        if sheet.kind.is_some() && kind != "antigravity" {
            let name = s.features.account_name.text.clone();
            let name_ok = name.trim().is_empty() || features::is_name_valid(&name);
            body = body.child(usage_text_field(
                "account-name",
                "Name",
                &s.features.account_name,
                "Same as the email",
                None,
                t,
                |s: &mut State| &mut s.features.account_name,
            ));
            if !name_ok {
                body = body.child(label("Use up to 120 characters.", 13.0, 400.0, t.red));
            }
        }
        if sheet.several() && sheet.kind.is_some() {
            // Machine checks (v1 MachineChecks): ticked
            // unless blocked or unticked by hand.
            let mut checks = col().key("account-machines").gap(4.0);
            for machine in &sheet.machines {
                let blocker = features::machine_blocker(machine, Some(&kind));
                let ticked =
                    blocker.is_none() && !sheet.unticked.iter().any(|id| id == &machine.id);
                let machine_id = machine.id.clone();
                let update_id = machine.id.clone();
                let mut line = row()
                    .key(format!("account-machine-{}", machine.id))
                    .role("checkbox")
                    .label(machine.name.clone())
                    .a11y_selected(ticked)
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(8.0)
                    .radius(10.0)
                    .border(1.0, t.wash(0.10))
                    .hover(t.wash(0.04))
                    .on_press(move |s: &mut State| {
                        s.features.account_sheet_toggle_machine(&machine_id);
                    })
                    .child(
                        el().size(18.0, 18.0)
                            .radius(5.0)
                            .center()
                            .fill(if ticked { t.text } else { Color::TRANSPARENT })
                            .border(1.0, if ticked { t.text } else { t.wash(0.25) })
                            .child(label(
                                if ticked { "\u{2713}" } else { "" },
                                12.0,
                                600.0,
                                t.content,
                            )),
                    )
                    .child(
                        col()
                            .grow(1.0)
                            .child(label(&machine.name, 13.5, 500.0, t.text))
                            .child(label(
                                if machine.local {
                                    "This computer"
                                } else if machine.online {
                                    "Online"
                                } else {
                                    "Offline"
                                },
                                12.0,
                                400.0,
                                t.dim(0.62),
                            )),
                    );
                if let Some(blocker) = blocker {
                    line = line.child(label(blocker, 12.5, 500.0, t.dim(0.75)));
                    if blocker == "Update needed" {
                        line = line.child(
                            row()
                                .key(format!("account-machine-update-{}", machine.id))
                                .role("button")
                                .label(format!("Update Koko on {}", machine.name))
                                .h(28.0)
                                .items_center()
                                .px(10.0)
                                .radius(8.0)
                                .fill(t.wash(0.06))
                                .hover(t.wash(0.10))
                                .on_press(move |s: &mut State| {
                                    s.features.account_sheet_update_machine(&update_id);
                                })
                                .child(label("Update", 12.5, 500.0, t.text)),
                        );
                    }
                }
                checks = checks.child(line);
            }
            body = body.child(checks);
        }
        if sheet.kind.is_some()
            && kind != "antigravity"
            && (!sheet.several()
                || sheet
                    .machines
                    .iter()
                    .filter(|m| {
                        features::machine_blocker(m, Some(&kind)).is_none()
                            && !sheet.unticked.iter().any(|id| id == &m.id)
                    })
                    .count()
                    <= 1)
        {
            body = body.child(quiet(
                "account-advanced",
                if sheet.advanced_open {
                    "Advanced \u{2304}"
                } else {
                    "Advanced \u{2303}"
                },
                |s: &mut State| {
                    if let Some(sheet) = &mut s.features.account_sheet {
                        sheet.advanced_open = !sheet.advanced_open;
                    }
                },
            ));
            if sheet.advanced_open {
                let placeholder = match kind.as_str() {
                    "claude-code" => "~/.claude-work",
                    "codex" => "~/.codex-work",
                    _ => "~/.agent-work",
                };
                body = body
                    .child(label(
                        if sheet.several() {
                            "Use an existing folder on that machine"
                        } else {
                            "Use an existing folder on this machine"
                        },
                        13.0,
                        500.0,
                        t.dim(0.8),
                    ))
                    .child({
                        // v1 PickStep: Choose… beside the
                        // field, local machine only (a
                        // native panel cannot pick a folder
                        // on another machine).
                        let field = usage_text_field(
                            "account-folder",
                            "Folder",
                            &s.features.account_folder,
                            placeholder,
                            None,
                            t,
                            |s: &mut State| &mut s.features.account_folder,
                        );
                        if sheet.several() {
                            field
                        } else {
                            row()
                                .gap(8.0)
                                .items_end()
                                .child(field.grow(1.0).shrink())
                                .child(
                                    row()
                                        .key("account-choose-folder")
                                        .role("button")
                                        .label("Choose\u{2026}")
                                        .h(30.0)
                                        .items_center()
                                        .px(12.0)
                                        .radius(8.0)
                                        .fill(t.wash(0.05))
                                        .hover(t.wash(0.09))
                                        .on_press(|_s: &mut State, tx: &mut Tx| {
                                            let options = rune::FileDialogOptions {
                                                title: "Choose a folder".into(),
                                                ..Default::default()
                                            };
                                            tx.open_folder(options, |s: &mut State, result, _| {
                                                match result {
                                                    Ok(Some(path)) => {
                                                        s.features.account_folder = TextEdit::new(
                                                            path.to_string_lossy().into_owned(),
                                                        );
                                                    }
                                                    Ok(None) => {}
                                                    Err(err) => {
                                                        s.rest.notice = Some(format!(
                                                            "Folder picker failed: {err}"
                                                        ));
                                                    }
                                                }
                                            });
                                        })
                                        .child(label("Choose\u{2026}", 13.0, 500.0, t.text)),
                                )
                        }
                    })
                    .child(desc(
                        "Koko uses the sign-in already saved in this folder and never deletes it.",
                        false,
                    ));
            }
        }
        let name = s.features.account_name.text.clone();
        let name_ok = name.trim().is_empty() || features::is_name_valid(&name);
        let available = sheet.kind.as_ref().is_some_and(|kind| {
            s.catalog
                .iter()
                .find(|row| &row.kind == kind)
                .is_none_or(|row| row.available)
        });
        let targets = if sheet.several() {
            sheet
                .machines
                .iter()
                .filter(|m| {
                    features::machine_blocker(m, Some(&kind)).is_none()
                        && !sheet.unticked.iter().any(|id| id == &m.id)
                })
                .count()
        } else {
            usize::from(available)
        };
        let ready = sheet.kind.is_some() && targets > 0 && name_ok;
        footer = footer.child(dialog_button(
            "account-start",
            if !sheet.several()
                && sheet
                    .kind
                    .as_deref()
                    .is_some_and(features::supports_browser_login)
            {
                "Continue in browser"
            } else {
                "Continue"
            },
            DialogButton::Primary,
            ready.into(),
            t,
            |s: &mut State| s.features.account_sheet_go(),
        ));
    } else if sheet.handoff
        && step == Some("waiting")
        && let Some(login) = login
    {
        // Authorize-only (v1): this computer catches the
        // redirect; Authorize opens the page here.
        body = body
            .items_center()
            .gap(8.0)
            .pt(20.0)
            .child(account_avatar(
                &kind,
                None,
                sheet.instance.as_deref(),
                32.0,
                t,
            ))
            .child(title(
                &format!("Sign in to {agent} on {machine_name}"),
                true,
            ));
        if let Some(email) = item.as_ref().and_then(|entry| entry.email.clone()) {
            body = body.child(desc(&email, true));
        }
        if verifying {
            body = body.child(desc("Checking the sign-in\u{2026}", true));
        }
        if sheet.authorizing.is_some() {
            body = body.child(quiet(
                "account-reopen",
                "Open browser again",
                |s: &mut State| s.features.account_sheet_authorize(),
            ));
        }
        body = body.child(quiet(
            "account-code-instead",
            if features::supports_device_code(&kind) {
                "Use a code instead"
            } else {
                "Paste code instead"
            },
            |s: &mut State| s.features.account_sheet_use_code(),
        ));
        let can_authorize = login.handoff && !sheet.handoff_asking;
        footer = footer.child(dialog_button(
            "account-authorize",
            if sheet.authorizing.is_some() || sheet.handoff_asking {
                "Authorizing\u{2026}"
            } else {
                "Authorize"
            },
            DialogButton::Primary,
            can_authorize.into(),
            t,
            |s: &mut State| s.features.account_sheet_authorize(),
        ));
    } else if step == Some("waiting")
        && let Some(login) = login
    {
        let host = features::login_host(login.url.as_deref());
        let head = if sheet.reauth() {
            let target = sheet.target_name.clone().unwrap_or_else(|| agent.clone());
            format!("Sign in again to {target}{on_machine}")
        } else if remote {
            format!("Finish signing in to {agent} on {machine_name}")
        } else {
            "Finish signing in in your browser".to_owned()
        };
        body = body
            .items_center()
            .gap(8.0)
            .pt(20.0)
            .child(account_avatar(
                &kind,
                None,
                sheet.instance.as_deref(),
                32.0,
                t,
            ))
            .child(title(&head, true));
        if let Some(host) = host {
            body = body.child(desc(
                &format!("We opened {host}. Come back here when you\u{2019}re done."),
                true,
            ));
        }
        if verifying {
            body = body.child(desc("Checking the sign-in\u{2026}", true));
        }
        if let Some(url) = login.url.clone() {
            body = body.child(
                row()
                    .key("account-reopen")
                    .role("button")
                    .label("Open browser again")
                    .h(26.0)
                    .items_center()
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.05))
                    .on_press(move |_s: &mut State, tx: &mut Tx| {
                        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
                            if result.is_err() {
                                s.rest.notice = Some("Could not open the sign-in page.".to_owned());
                            }
                        });
                    })
                    .child(label("Open browser again", 12.5, 500.0, t.dim(0.75))),
            );
        }
        if features::supports_paste_code(&kind) {
            body = body.child(quiet(
                "account-code-instead",
                "Paste code instead",
                |s: &mut State| s.features.account_sheet_restart("paste"),
            ));
        } else if features::supports_device_code(&kind) {
            body = body.child(quiet(
                "account-code-instead",
                "Use a code instead",
                |s: &mut State| s.features.account_sheet_restart("device_code"),
            ));
        }
        body = body.child(quiet(
            "account-show-terminal",
            "Having trouble? Show terminal",
            |s: &mut State| s.features.account_sheet_restart("terminal"),
        ));
    } else if step == Some("paste")
        && let Some(login) = login
    {
        body = body.child(title(
            &if remote || multi {
                format!("Paste {machine_name}\u{2019}s sign-in code")
            } else {
                "Paste the sign-in code".to_owned()
            },
            false,
        ));
        if remote {
            body = body.child(desc(
                &format!(
                    "The browser can\u{2019}t return the code to {machine_name} directly, so paste it here."
                ),
                false,
            ));
        }
        if let Some(url) = login.url.clone() {
            let copy_url = url.clone();
            body = body.child(
                row()
                    .gap(8.0)
                    .child(
                        row()
                            .key("account-open-page")
                            .role("button")
                            .label("Open sign-in page")
                            .h(30.0)
                            .items_center()
                            .px(12.0)
                            .radius(8.0)
                            .fill(t.wash(0.05))
                            .hover(t.wash(0.09))
                            .on_press(move |_s: &mut State, tx: &mut Tx| {
                                let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
                                    if result.is_err() {
                                        s.rest.notice =
                                            Some("Could not open the sign-in page.".to_owned());
                                    }
                                });
                            })
                            .child(label("Open sign-in page", 13.0, 500.0, t.text)),
                    )
                    .child(
                        row()
                            .key("account-copy-link")
                            .role("button")
                            .label("Copy link")
                            .h(30.0)
                            .items_center()
                            .px(12.0)
                            .radius(8.0)
                            .hover(t.wash(0.05))
                            .on_press(move |_s: &mut State, tx: &mut Tx| {
                                tx.copy_then(copy_url.clone(), |s: &mut State, result, _| {
                                    s.rest.notice = Some(match result {
                                        Ok(()) => "Copied".to_owned(),
                                        Err(err) => format!("Copy failed: {err}"),
                                    });
                                });
                            })
                            .child(label("Copy link", 13.0, 500.0, t.dim(0.75))),
                    ),
            );
        }
        {
            // v1 PasteStep: secure field, eye toggle
            // (account-code-toggle) shows the code.
            let shown = sheet.code_shown;
            let mut input = text_input(&s.features.account_code, font(13.5, 400.0).mono())
                .single_line()
                .key("account-code")
                .label("Code")
                .color(t.text)
                .placeholder("Paste code".to_owned(), t.dim(0.36))
                .on_edit(|s: &mut State| &mut s.features.account_code)
                .on_submit(|s: &mut State, _: &mut Tx| {
                    s.features.account_sheet_submit_code();
                })
                .padding(9.0)
                .radius(9.0)
                .fill(t.wash(if t.dark { 0.05 } else { 0.03 }))
                .border(1.0, t.wash(0.10))
                .grow(1.0)
                .shrink();
            if !shown {
                input = input.secure();
            }
            body = body.child(
                col()
                    .gap(4.0)
                    .child(label("Code from the page", 11.0, 400.0, t.dim(0.62)))
                    .child(
                        row().gap(8.0).items_center().child(input).child(
                            el().key("account-code-toggle")
                                .role("button")
                                .label(if shown { "Hide code" } else { "Show code" })
                                .a11y_selected(shown)
                                .size(30.0, 30.0)
                                .radius(8.0)
                                .center()
                                .fill(if shown {
                                    t.wash(0.08)
                                } else {
                                    Color::TRANSPARENT
                                })
                                .hover(t.wash(0.05))
                                .on_press(|s: &mut State| {
                                    if let Some(sheet) = &mut s.features.account_sheet {
                                        sheet.code_shown = !sheet.code_shown;
                                    }
                                })
                                .child(icon(&EYE, 16.0).color(if shown {
                                    t.text
                                } else {
                                    t.dim(0.62)
                                })),
                        ),
                    ),
            );
        }
        if sheet.code_state == "wrong" {
            body = body.child(
                label(
                    "That code didn\u{2019}t work. Open the sign-in page again and paste the new code. Each code works only with the newest link.",
                    13.0,
                    400.0,
                    t.red,
                )
                .font(font(13.0, 400.0).lh(19.0))
                .wrap(),
            );
            if let Some(detail) = login.problem_detail.clone() {
                body = body.child(account_problem_details(
                    &detail,
                    sheet.details_open.into(),
                    "account-code-problem",
                    t,
                ));
            }
        }
        if sheet.code_state == "unsent" {
            body = body.child(label(
                &format!(
                    "Couldn\u{2019}t send the code to {}. Try again.",
                    if remote {
                        &machine_name
                    } else {
                        "this computer"
                    }
                ),
                13.0,
                400.0,
                t.red,
            ));
        }
        body = body.child(quiet(
            "account-show-terminal",
            "Having trouble? Show terminal",
            |s: &mut State| s.features.account_sheet_restart("terminal"),
        ));
        let sending = sheet.code_state == "sending" || verifying;
        footer = footer.child(dialog_button(
            "account-paste-submit",
            if sending {
                "Signing in\u{2026}"
            } else {
                "Sign in"
            },
            DialogButton::Primary,
            (!sending).into(),
            t,
            |s: &mut State| s.features.account_sheet_submit_code(),
        ));
    } else if step == Some("device")
        && let Some(login) = login
    {
        let host = features::login_host(login.url.as_deref());
        body = body.child(title(
            &if remote {
                format!("Enter this code to sign in on {machine_name}")
            } else {
                "Enter this code to sign in".to_owned()
            },
            false,
        ));
        let mut card = col()
            .items_center()
            .gap(12.0)
            .padding(20.0)
            .radius(12.0)
            .border(1.0, t.wash(0.10));
        if let Some(code) = &login.user_code {
            card = card.child(label(code, 30.0, 500.0, t.text).font(font(30.0, 500.0).lh(30.0)));
        } else {
            card = card.child(el().w(192.0).h(32.0).radius(6.0).fill(t.wash(0.06)));
        }
        let mut actions = row().gap(8.0);
        if let Some(code) = login.user_code.clone() {
            actions = actions.child(
                row()
                    .key("account-copy")
                    .role("button")
                    .label("Copy code")
                    .h(30.0)
                    .items_center()
                    .px(12.0)
                    .radius(8.0)
                    .fill(t.wash(0.05))
                    .hover(t.wash(0.09))
                    .on_press(move |_s: &mut State, tx: &mut Tx| {
                        tx.copy_then(code.clone(), |s: &mut State, result, _| {
                            s.rest.notice = Some(match result {
                                Ok(()) => "Copied".to_owned(),
                                Err(err) => format!("Copy failed: {err}"),
                            });
                        });
                    })
                    .child(label("Copy code", 13.0, 500.0, t.text)),
            );
        }
        if let Some(url) = login.url.clone() {
            let text = format!("Open {}", host.as_deref().unwrap_or("sign-in page"));
            actions = actions.child(
                row()
                    .key("account-open-page")
                    .role("button")
                    .label(text.clone())
                    .h(30.0)
                    .items_center()
                    .px(12.0)
                    .radius(8.0)
                    .fill(t.wash(0.05))
                    .hover(t.wash(0.09))
                    .on_press(move |_s: &mut State, tx: &mut Tx| {
                        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
                            if result.is_err() {
                                s.rest.notice = Some("Could not open the sign-in page.".to_owned());
                            }
                        });
                    })
                    .child(label(&text, 13.0, 500.0, t.text)),
            );
        }
        card = card.child(actions);
        body = body
            .child(card)
            .child(desc("The code expires in 15 minutes.", true));
        if verifying {
            body = body.child(desc("Checking the sign-in\u{2026}", true));
        }
        body = body.child(quiet(
            "account-show-terminal",
            "Having trouble? Show terminal",
            |s: &mut State| s.features.account_sheet_restart("terminal"),
        ));
    } else if step == Some("terminal") || sheet.legacy_terminal_id.is_some() {
        let copy = if sheet.legacy {
            format!(
                "Update Koko on {} to sign in from the browser.",
                if remote {
                    &machine_name
                } else {
                    "this computer"
                }
            )
        } else if kind == "antigravity" && !sheet.own() {
            "Open the Google link below, then paste the code from Google\u{2019}s page into the terminal."
                .to_owned()
        } else if kind == "antigravity" {
            "Antigravity opens your browser to finish signing in with Google. Koko checks the sign-in when it finishes."
                .to_owned()
        } else {
            "Follow the agent\u{2019}s prompts in its terminal. Koko checks the sign-in when it finishes."
                .to_owned()
        };
        body = body
            .child(title(&format!("Finish in the terminal{on_machine}"), false))
            .child(desc(&copy, false))
            .child(account_terminal_el(s, t, reduced_motion));
        if verifying {
            body = body.child(desc("Checking the sign-in\u{2026}", true));
        }
    } else {
        // Starting / saving skeleton (v1 loading body).
        body = body
            .child(title(
                &if sheet.finish_busy {
                    "Saving the account\u{2026}".to_owned()
                } else {
                    format!("Sign in to {agent}{on_machine}")
                },
                false,
            ))
            .child(el().h(64.0).radius(6.0).fill(t.wash(0.06)));
    }
    let card = col()
        .key("add-account")
        .w(448.0)
        .radius(14.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .child(body)
        .child(footer)
        .child(
            el().key("account-close")
                .role("button")
                .label("Close")
                .size(32.0, 32.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.06))
                .on_press(|s: &mut State| s.features.close_account_sheet())
                .child(label("\u{d7}", 16.0, 400.0, t.dim(0.62)))
                .absolute(408.0, 8.0),
        );
    Some(
        col()
            .key("add-account-overlay")
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(card)
            .absolute(0.0, 0.0),
    )
}

/// Usage dialogs (pooled/redeem/pricing/quota; v1 `usage/PooledDialogs.tsx` (v1 `usage/PooledDialogs.tsx`
/// at 49fe014): 512 dialog, header 18/600 + description,
/// body px16, footer right. Redeem spends a banked credit
/// only from its confirm; close is refused while busy.
fn usage_dialog_overlay(s: &State, t: Tokens) -> Option<El> {
    let dialog = s.features.usage_dialog.as_ref()?;
    let now = daemon::now_unix();
    let (key, title, description, mut body, footer, width) = match dialog {
        features::UsageDialog::Pooled {
            entry,
            account_name,
        } => {
            let mut body = col().gap(12.0).px(16.0).pt(4.0).pb(8.0);
            for name in &entry.pooled_from {
                let status = s
                    .features
                    .limits
                    .as_ref()
                    .and_then(|limits| limits.machines.iter().find(|m| &m.name == name));
                let (text, color) = match status {
                    Some(machine) if machine.stale => (
                        format!(
                            "Last seen {} · stale",
                            features::updated_ago(machine.updated_at.as_deref(), now)
                                .unwrap_or_else(|| "earlier".to_owned())
                        ),
                        Color::srgb(0x00B7_791F),
                    ),
                    _ => ("Live".to_owned(), t.dim(0.62)),
                };
                body = body.child(
                    row()
                        .items_center()
                        .gap(12.0)
                        .child(label(name, 13.0, 400.0, t.text).grow(1.0))
                        .child(label(&text, 12.0, 400.0, color)),
                );
            }
            if let Some(machine) = &entry.machine_name {
                let ago = features::updated_ago(entry.updated_at.as_deref(), now)
                    .map(|ago| format!(", {ago}"))
                    .unwrap_or_default();
                body = body.child(
                    label(
                        &format!("Freshest reading from {machine}{ago}."),
                        12.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                );
            }
            if let Some((available, _)) = entry.reset_credits.filter(|(n, _)| *n > 0) {
                body = body.child(label(
                    &format!(
                        "{available} banked reset {} on this account.",
                        if available == 1 { "credit" } else { "credits" }
                    ),
                    12.0,
                    400.0,
                    t.dim(0.62),
                ));
            }
            let footer = row()
                .items_center()
                .gap(8.0)
                .px(16.0)
                .py(12.0)
                .child(el().grow(1.0))
                .child(dialog_button(
                    "usage-pooled-close",
                    "Done",
                    DialogButton::Secondary,
                    settings::On::Yes,
                    t,
                    |s: &mut State| s.features.usage_dialog = None,
                ));
            (
                "usage-pooled",
                account_name.clone(),
                "This account is signed in on more than one machine. Each window shows the freshest reading; the machines below contributed.".to_owned(),
                body,
                footer,
                512.0,
            )
        }
        features::UsageDialog::Redeem {
            entry,
            account_name,
            window,
            busy,
            answer,
            failed,
        } => {
            let windows = features::UsageDialog::redeem_windows(entry);
            let chosen_label = windows
                .iter()
                .find(|(name, _)| name == window)
                .map(|(_, label)| label.clone())
                .unwrap_or_default();
            let mut body = col().gap(12.0).px(16.0).pt(4.0).pb(8.0);
            if windows.len() > 1 {
                let mut segmented = row().key("usage-redeem-window").items_center().gap(4.0);
                for (name, label_text) in &windows {
                    let active = name == window;
                    let name = name.clone();
                    segmented = segmented.child(
                        row()
                            .key(format!("usage-redeem-window-{name}"))
                            .role("button")
                            .label(label_text.clone())
                            .a11y_selected(active)
                            .h(28.0)
                            .items_center()
                            .px(12.0)
                            .radius(8.0)
                            .fill(if active {
                                t.wash(0.105)
                            } else {
                                Color::TRANSPARENT
                            })
                            .hover(t.wash(0.05))
                            .on_press(move |s: &mut State| {
                                if let Some(features::UsageDialog::Redeem {
                                    window: chosen,
                                    busy,
                                    ..
                                }) = &mut s.features.usage_dialog
                                    && !*busy
                                {
                                    chosen.clone_from(&name);
                                }
                            })
                            .child(label(label_text, 13.0, 500.0, t.text)),
                    );
                }
                body = body.child(segmented);
            }
            if let Some(answer) = answer {
                body = body.child(
                    label(answer, 13.0, 400.0, if *failed { t.red } else { t.text })
                        .font(font(13.0, 400.0).lh(19.0))
                        .wrap(),
                );
            }
            let done = answer.is_some() && !failed;
            let mut footer = row()
                .items_center()
                .gap(8.0)
                .px(16.0)
                .py(12.0)
                .child(el().grow(1.0))
                .child(dialog_button(
                    "usage-redeem-cancel",
                    if done { "Done" } else { "Cancel" },
                    DialogButton::Secondary,
                    (!busy).into(),
                    t,
                    |s: &mut State| s.features.usage_dialog = None,
                ));
            if answer.is_none() || *failed {
                footer = footer.child(dialog_button(
                    "usage-redeem-confirm",
                    if *busy { "Using…" } else { "Use reset" },
                    DialogButton::Primary,
                    (!busy && !window.is_empty()).into(),
                    t,
                    |s: &mut State| {
                        let Some(features::UsageDialog::Redeem {
                            entry,
                            window,
                            busy,
                            answer,
                            ..
                        }) = &mut s.features.usage_dialog
                        else {
                            return;
                        };
                        if *busy || window.is_empty() {
                            return;
                        }
                        *busy = true;
                        *answer = None;
                        let call = features::Call::RedeemReset {
                            provider: entry.provider.clone(),
                            instance: entry
                                .instance
                                .clone()
                                .unwrap_or_else(|| "default".to_owned()),
                            window: window.clone(),
                        };
                        s.features.outbox.push(call);
                    },
                ));
            }
            (
                "usage-redeem",
                "Use a reset credit?".to_owned(),
                format!(
                    "This spends one banked reset credit for {account_name} on the {chosen_label} window. It cannot be undone."
                ),
                body,
                footer,
                512.0,
            )
        }
        features::UsageDialog::Pricing {
            doc,
            prices,
            mappings,
            models,
            busy,
            error,
        } => {
            let mut body = col().gap(12.0).px(16.0).pt(4.0).pb(8.0);
            if let Some(error) = error {
                body = body.child(
                    label(error, 12.0, 400.0, t.red)
                        .font(font(12.0, 400.0).lh(18.0))
                        .wrap(),
                );
            }
            if !prices.is_empty() {
                let mut list = col().gap(8.0);
                for price in prices {
                    let model = price.model.clone();
                    let mut line = format!(
                        "${} in \u{b7} ${} out",
                        price.input_per_million, price.output_per_million
                    );
                    if let Some(read) = price.cache_read_per_million {
                        line.push_str(&format!(" \u{b7} ${read} cache read"));
                    }
                    if let Some(write) = price.cache_write_per_million {
                        line.push_str(&format!(" \u{b7} ${write} cache write"));
                    }
                    if let Some(write_1h) = price.cache_write_1h_per_million {
                        line.push_str(&format!(" \u{b7} ${write_1h} cache write 1h"));
                    }
                    list = list.child(
                        col()
                            .gap(2.0)
                            .child(
                                row()
                                    .items_center()
                                    .gap(12.0)
                                    .child(
                                        label(&price.model, 13.0, 400.0, t.text)
                                            .grow(1.0)
                                            .shrink()
                                            .truncate(),
                                    )
                                    .child(usage_ghost_button(
                                        format!("usage-price-remove-{}", price.model),
                                        "Remove",
                                        t,
                                        move |s: &mut State| {
                                            if let Some(features::UsageDialog::Pricing {
                                                prices,
                                                ..
                                            }) = &mut s.features.usage_dialog
                                            {
                                                prices.retain(|entry| entry.model != model);
                                            }
                                        },
                                    )),
                            )
                            .child(label(&line, 12.0, 400.0, t.dim(0.62))),
                    );
                }
                body = body.child(list);
            }
            let mut add = col()
                .gap(8.0)
                .child(label("Add a price", 13.0, 600.0, t.text));
            let unpriced: Vec<&String> = models
                .iter()
                .filter(|candidate| !prices.iter().any(|price| &price.model == *candidate))
                .take(6)
                .collect();
            if !unpriced.is_empty() {
                let mut chips = row().gap(6.0);
                for candidate in unpriced {
                    let candidate = candidate.clone();
                    let active = s.features.pricing_edits[0].text == candidate;
                    let value = candidate.clone();
                    chips = chips.child(
                        row()
                            .key(format!("usage-price-candidate-{candidate}"))
                            .role("button")
                            .label(candidate.clone())
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(8.0)
                            .fill(if active {
                                t.text
                            } else {
                                t.wash(if t.dark { 0.075 } else { 0.05 })
                            })
                            .on_press(move |s: &mut State| {
                                s.features.pricing_edits[0] = TextEdit::new(&value);
                            })
                            .child(label(
                                &candidate,
                                12.5,
                                500.0,
                                if active { t.content } else { t.text },
                            )),
                    );
                }
                add = add.child(chips);
            }
            add = add
                .child(usage_text_field(
                    "usage-price-model",
                    "Model",
                    &s.features.pricing_edits[0],
                    "model-id",
                    None,
                    t,
                    pricing_edit(0),
                ))
                .child(
                    row()
                        .gap(8.0)
                        .child(usage_text_field(
                            "usage-price-input",
                            "Input / 1M",
                            &s.features.pricing_edits[1],
                            "0.00",
                            Some(110.0),
                            t,
                            pricing_edit(1),
                        ))
                        .child(usage_text_field(
                            "usage-price-output",
                            "Output / 1M",
                            &s.features.pricing_edits[2],
                            "0.00",
                            Some(110.0),
                            t,
                            pricing_edit(2),
                        )),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(usage_text_field(
                            "usage-price-cache-read",
                            "Cache read / 1M",
                            &s.features.pricing_edits[3],
                            "Input price",
                            Some(130.0),
                            t,
                            pricing_edit(3),
                        ))
                        .child(usage_text_field(
                            "usage-price-cache-write",
                            "Cache write / 1M",
                            &s.features.pricing_edits[4],
                            "Input price",
                            Some(130.0),
                            t,
                            pricing_edit(4),
                        ))
                        .child(usage_text_field(
                            "usage-price-cache-write-1h",
                            "Cache write 1h / 1M",
                            &s.features.pricing_edits[7],
                            "Cache write",
                            Some(130.0),
                            t,
                            pricing_edit(7),
                        )),
                )
                .child(row().child(dialog_button(
                    "usage-price-add",
                    "Add price",
                    DialogButton::Secondary,
                    settings::On::Yes,
                    t,
                    |s: &mut State| s.features.add_price(),
                )));
            body = body.child(add);
            if !mappings.is_empty() {
                let mut list = col().gap(8.0);
                for mapping in mappings {
                    let from = mapping.from.clone();
                    list = list.child(
                        row()
                            .items_center()
                            .gap(12.0)
                            .child(
                                label(
                                    &format!("{} \u{2192} {}", mapping.from, mapping.to),
                                    13.0,
                                    400.0,
                                    t.text,
                                )
                                .grow(1.0),
                            )
                            .child(usage_ghost_button(
                                format!("usage-mapping-remove-{}", mapping.from),
                                "Remove",
                                t,
                                move |s: &mut State| {
                                    if let Some(features::UsageDialog::Pricing {
                                        mappings, ..
                                    }) = &mut s.features.usage_dialog
                                    {
                                        mappings.retain(|entry| entry.from != from);
                                    }
                                },
                            )),
                    );
                }
                body = body.child(list);
            }
            body = body.child(
                col()
                    .gap(8.0)
                    .child(label("Map a model", 13.0, 600.0, t.text))
                    .child(
                        row()
                            .gap(8.0)
                            .child(usage_text_field(
                                "usage-mapping-from",
                                "From model",
                                &s.features.pricing_edits[5],
                                "preview-model",
                                Some(200.0),
                                t,
                                pricing_edit(5),
                            ))
                            .child(usage_text_field(
                                "usage-mapping-to",
                                "Count as",
                                &s.features.pricing_edits[6],
                                "release-model",
                                Some(200.0),
                                t,
                                pricing_edit(6),
                            ))
                            .child(col().pt(15.0).child(dialog_button(
                                "usage-mapping-add",
                                "Add mapping",
                                DialogButton::Secondary,
                                settings::On::Yes,
                                t,
                                |s: &mut State| s.features.add_mapping(),
                            ))),
                    ),
            );
            let footer = row()
                .items_center()
                .gap(8.0)
                .px(16.0)
                .py(12.0)
                .child(el().grow(1.0))
                .child(dialog_button(
                    "usage-pricing-cancel",
                    "Cancel",
                    DialogButton::Secondary,
                    settings::On::Yes,
                    t,
                    |s: &mut State| s.features.usage_dialog = None,
                ))
                .child(dialog_button(
                    "usage-pricing-save",
                    if *busy {
                        "Saving\u{2026}"
                    } else {
                        "Save prices"
                    },
                    DialogButton::Primary,
                    (!busy && doc.is_some()).into(),
                    t,
                    |s: &mut State| s.features.save_pricing(),
                ));
            (
                "usage-pricing",
                "Model prices".to_owned(),
                "Prices are USD per million tokens. Totals priced this way are API-equivalent estimates. A mapping counts one model's usage toward another's totals.".to_owned(),
                body,
                footer,
                560.0,
            )
        }
        features::UsageDialog::Quota {
            sources,
            status,
            editing,
            busy,
            error,
        } => {
            let mut body = col().gap(12.0).px(16.0).pt(4.0).pb(8.0);
            if let Some(error) = error {
                body = body.child(
                    label(error, 12.0, 400.0, t.red)
                        .font(font(12.0, 400.0).lh(18.0))
                        .wrap(),
                );
            }
            if sources.is_empty() && editing.is_none() {
                body = body.child(
                    label(
                        "No quota sources yet. Add one to fold another service's limits into an account card.",
                        13.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .font(font(13.0, 400.0).lh(19.0))
                    .wrap(),
                );
            }
            for source in sources {
                let health = status.iter().find(|entry| entry.id == source.id);
                let edit_source = source.clone();
                let remove_id = source.id.clone();
                let mut block = col()
                    .gap(4.0)
                    .py(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.09))
                    .child(
                        row()
                            .items_center()
                            .gap(12.0)
                            .child(label(&source.name, 13.0, 500.0, t.text).grow(1.0))
                            .child(usage_ghost_button(
                                format!("usage-quota-edit-{}", source.id),
                                "Edit",
                                t,
                                move |s: &mut State| {
                                    s.features.edit_quota_source(Some(&edit_source));
                                },
                            ))
                            .child(usage_ghost_button(
                                format!("usage-quota-remove-{}", source.id),
                                "Remove",
                                t,
                                move |s: &mut State| {
                                    s.features.remove_quota_source(&remove_id);
                                },
                            )),
                    )
                    .child(label(
                        &format!(
                            "{}{} \u{b7} {}",
                            features::provider_name(&source.provider),
                            source
                                .instance
                                .as_deref()
                                .map(|instance| format!(" \u{b7} {instance}"))
                                .unwrap_or_default(),
                            source.url
                        ),
                        12.0,
                        400.0,
                        t.dim(0.62),
                    ));
                if let Some(health) = health {
                    let (text, color) = if health.ok {
                        (
                            format!(
                                "Reading windows{}",
                                features::updated_ago(health.updated_at.as_deref(), now)
                                    .map(|ago| format!(" \u{b7} updated {ago}"))
                                    .unwrap_or_default()
                            ),
                            t.dim(0.62),
                        )
                    } else {
                        (
                            health
                                .error
                                .clone()
                                .unwrap_or_else(|| "Could not read this source.".to_owned()),
                            t.red,
                        )
                    };
                    block = block.child(label(&text, 12.0, 400.0, color).wrap());
                }
                body = body.child(block);
            }
            if let Some(editing) = editing {
                let mut providers = row().key("usage-quota-provider").gap(6.0);
                for kind in features::QUOTA_PROVIDERS {
                    let active = editing.provider == kind;
                    providers = providers.child(
                        row()
                            .key(format!("usage-quota-provider-{kind}"))
                            .role("button")
                            .label(features::provider_name(kind).to_owned())
                            .a11y_selected(active)
                            .h(28.0)
                            .items_center()
                            .px(10.0)
                            .radius(8.0)
                            .fill(if active {
                                t.wash(0.105)
                            } else {
                                Color::TRANSPARENT
                            })
                            .hover(t.wash(0.05))
                            .on_press(move |s: &mut State| {
                                if let Some(features::UsageDialog::Quota {
                                    editing: Some(editing),
                                    ..
                                }) = &mut s.features.usage_dialog
                                {
                                    editing.provider = kind.to_owned();
                                }
                            })
                            .gap(6.0)
                            .child(settings::provider_mark(kind, 14.0, t))
                            .child(label(features::provider_name(kind), 12.5, 500.0, t.text)),
                    );
                }
                body = body.child(
                    col()
                        .gap(8.0)
                        .pt(8.0)
                        .border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.09))
                        .child(usage_text_field(
                            "usage-quota-name",
                            "Name",
                            &s.features.quota_edits[0],
                            "Team quota",
                            None,
                            t,
                            quota_edit(0),
                        ))
                        .child(usage_text_field(
                            "usage-quota-url",
                            "URL",
                            &s.features.quota_edits[1],
                            "https://example.com/quota",
                            None,
                            t,
                            quota_edit(1),
                        ))
                        .child(
                            col()
                                .gap(4.0)
                                .child(label("Provider", 11.0, 400.0, t.dim(0.62)))
                                .child(providers),
                        )
                        .child(usage_text_field(
                            "usage-quota-instance",
                            "Account instance (optional)",
                            &s.features.quota_edits[2],
                            "Default account",
                            Some(200.0),
                            t,
                            quota_edit(2),
                        ))
                        .child(usage_text_field(
                            "usage-quota-bearer",
                            "Bearer token (optional)",
                            &s.features.quota_bearer.0,
                            if editing.has_bearer {
                                "Stored, type to replace"
                            } else {
                                "None"
                            },
                            None,
                            t,
                            |s: &mut State| {
                                if let Some(features::UsageDialog::Quota {
                                    editing: Some(editing),
                                    ..
                                }) = &mut s.features.usage_dialog
                                {
                                    editing.bearer_touched = true;
                                }
                                &mut s.features.quota_bearer.0
                            },
                        ))
                        .child(
                            row()
                                .gap(8.0)
                                .child(dialog_button(
                                    "usage-quota-save",
                                    if *busy {
                                        "Saving\u{2026}"
                                    } else {
                                        "Save source"
                                    },
                                    DialogButton::Primary,
                                    (!busy).into(),
                                    t,
                                    |s: &mut State| s.features.save_quota_source(),
                                ))
                                .child(usage_ghost_button(
                                    "usage-quota-cancel-edit".to_owned(),
                                    "Cancel",
                                    t,
                                    |s: &mut State| {
                                        if let Some(features::UsageDialog::Quota {
                                            editing, ..
                                        }) = &mut s.features.usage_dialog
                                        {
                                            *editing = None;
                                        }
                                        s.features.quota_bearer = features::BearerEdit::default();
                                    },
                                )),
                        ),
                );
            }
            let mut footer = row()
                .items_center()
                .gap(8.0)
                .px(16.0)
                .py(12.0)
                .child(el().grow(1.0));
            if editing.is_none() {
                footer = footer.child(dialog_button(
                    "usage-quota-add",
                    "Add source",
                    DialogButton::Secondary,
                    settings::On::Yes,
                    t,
                    |s: &mut State| s.features.edit_quota_source(None),
                ));
            }
            footer = footer.child(dialog_button(
                "usage-quota-close",
                "Done",
                DialogButton::Secondary,
                settings::On::Yes,
                t,
                |s: &mut State| s.features.usage_dialog = None,
            ));
            (
                "usage-quota-sources",
                "Quota sources".to_owned(),
                "An HTTPS or HTTP endpoint returning versioned account windows. Its windows join the bound account's card.".to_owned(),
                body,
                footer,
                560.0,
            )
        }
    };
    // Header close (v1 DialogHeader X): refused while a
    // redeem is in flight, like the scrim close in v1.
    let busy = matches!(
        dialog,
        features::UsageDialog::Redeem { busy: true, .. }
            | features::UsageDialog::Pricing { busy: true, .. }
            | features::UsageDialog::Quota { busy: true, .. }
    );
    let mut header = col()
        .gap(6.0)
        .pl(16.0)
        .pr(48.0)
        .pt(16.0)
        .pb(8.0)
        .child(
            label(&title, 18.0, 600.0, t.text)
                .font(font(18.0, 600.0).lh(22.0))
                .wrap(),
        )
        .child(
            label(&description, 14.0, 400.0, t.dim(0.62))
                .font(font(14.0, 400.0).lh(19.0))
                .wrap(),
        );
    if !busy {
        header = header.child(
            el().key("usage-dialog-close")
                .role("button")
                .label("Close")
                .size(32.0, 32.0)
                .radius(10.0)
                .center()
                .hover(t.wash(0.06))
                .on_press(|s: &mut State| s.features.usage_dialog = None)
                .child(label("×", 16.0, 400.0, t.dim(0.62)))
                .absolute(width - 40.0, 8.0),
        );
    }
    body = col().child(header).child(body).child(footer);
    Some(
        col()
            .key(format!("{key}-overlay"))
            .w_full()
            .h_full()
            .center()
            .items_center()
            .fill(Color::BLACK.alpha(0.32))
            .child(
                body.key(key.to_owned())
                    .w(width)
                    .radius(14.0)
                    .fill(t.content)
                    .border(1.0, t.wash(0.10))
                    .shadow(4.0, 24.0, Color::BLACK.alpha(0.18)),
            )
            .absolute(0.0, 0.0),
    )
}

/// Usage/Limits tab switch (v1 TABS segmented).
fn usage_tabs(s: &State, t: Tokens) -> El {
    let mut tabs = row().key("usage-tab").items_center().gap(4.0);
    for (limits, name) in [(false, "Usage"), (true, "Limits")] {
        let active = s.features.limits_tab == limits;
        tabs = tabs.child(
            row()
                .key(format!("usage-tab-{name}"))
                .role("button")
                .label(name.to_owned())
                .a11y_selected(active)
                .h(28.0)
                .items_center()
                .px(12.0)
                .radius(8.0)
                .fill(if active {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if s.features.limits_tab != limits {
                        s.features.limits_tab = limits;
                        // Each tab entry re-reads (v1 effects);
                        // the choice persists (v1 `usage.tab`).
                        s.features.usage_requested = false;
                        s.features.limits_requested = false;
                        if let Err(err) = s.features.save_usage_prefs() {
                            s.rest.notice = Some(format!("Could not save usage tab: {err}"));
                        }
                    }
                })
                .child(label(name, 13.0, 500.0, t.text)),
        );
    }
    tabs
}

/// Account mark stack (v1 `AccountMarkStack`): provider
/// mark with the account colour dot beside it at the
/// top-right, never on the mark; CLI/unknown colour
/// paints no dot.
fn account_mark_stack(
    kind: &str,
    color: Option<&str>,
    instance: Option<&str>,
    size: f32,
    t: Tokens,
) -> El {
    let mut stack = row()
        .items_start()
        .gap(1.0)
        .child(settings::provider_mark(kind, size, t));
    if !features::is_cli_instance(instance)
        && let Some(rgb) = features::account_color_rgb(color, t.dark)
    {
        stack = stack.child(el().size(6.0, 6.0).radius(3.0).fill(hue(rgb)));
    }
    stack
}

/// Account avatar tile (v1 `AccountAvatar`): colour-tinted
/// rounded tile, mark centred at half size; CLI accounts
/// keep the plain wash + border.
fn account_avatar(
    kind: &str,
    color: Option<&str>,
    instance: Option<&str>,
    size: f32,
    t: Tokens,
) -> El {
    let cli = features::is_cli_instance(instance);
    let rgb = if cli {
        None
    } else {
        features::account_color_rgb(color, t.dark)
    };
    el().size(size, size)
        .radius(if size <= 20.0 {
            6.0
        } else if size >= 40.0 {
            10.0
        } else {
            8.0
        })
        .center()
        .fill(rgb.map_or(t.wash(0.06), |rgb| hue(rgb).alpha(0.14)))
        .border(1.0, rgb.map_or(t.wash(0.09), |rgb| hue(rgb).alpha(0.4)))
        .child(settings::provider_mark(kind, (size * 0.5).round(), t))
}

/// One pooled account card (v1 LimitCard): header, window
/// bars with pace tick, reset credits, stale caption,
/// pooled/machine line.
fn limit_card(
    card: features::LimitCard<'_>,
    group_cards: usize,
    machines: usize,
    s: &State,
    t: Tokens,
) -> El {
    let show_default = group_cards > 1;
    let show_machine = machines > 1;
    let entry = card.entry;
    let now = daemon::now_unix();
    let fill_mode = s.features.limits_fill;
    let mut head = row()
        .items_center()
        .gap(8.0)
        .child(account_mark_stack(
            &entry.provider,
            card.account.and_then(|a| a.color.as_deref()),
            entry.instance.as_deref(),
            20.0,
            t,
        ))
        .child(
            label(&features::limit_card_title(card), 13.0, 500.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if show_default && card.account.is_some_and(|a| a.is_default) {
        head = head.child(label("Default", 11.0, 400.0, t.dim(0.62)));
    }
    let plan = entry
        .plan
        .clone()
        .or_else(|| card.account.and_then(|a| a.plan.clone()))
        .unwrap_or_default();
    if !plan.is_empty() {
        head = head.child(label(&plan, 12.0, 400.0, t.dim(0.62)));
    }
    let mut body = col()
        .key(format!(
            "usage-limit-card-{}",
            entry.account_key.clone().unwrap_or_else(|| format!(
                "{}:{}",
                entry.provider,
                entry.instance.as_deref().unwrap_or("default")
            ))
        ))
        .grow(1.0)
        .shrink()
        .gap(16.0)
        .padding(16.0)
        .radius(12.0)
        .border(1.0, t.wash(0.09))
        .child(head);
    for window in &entry.limits {
        let used = features::limit_used(window, now);
        let pace = features::limit_pace(window, now);
        let mut block = col().gap(7.0).child(
            row()
                .items_center()
                .gap(8.0)
                .child(label(&features::limit_label(window), 12.0, 400.0, t.text).grow(1.0))
                .child(label(
                    &features::limit_usage_label(window, now),
                    12.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
        if let Some(used) = used {
            let fill = features::limit_fill_percent(used, fill_mode);
            let color = match features::limit_tone(used) {
                "critical" => t.red,
                "warning" => Color::srgb(0x00B7_791F),
                _ => t.dim(0.65),
            };
            #[expect(clippy::cast_possible_truncation, reason = "bar proportion")]
            let mut bar = row()
                .key(format!("usage-limit-bar-{}", window.name))
                .h(4.0)
                .radius(2.0)
                .fill(t.wash(0.10))
                .child(el().grow(fill as f32).h(4.0).radius(2.0).fill(color))
                .child(el().grow((100.0 - fill) as f32).h(4.0));
            if let Some((even_left, _, _)) = &pace {
                let tick = if fill_mode == features::LimitFill::Used {
                    100.0 - even_left
                } else {
                    *even_left
                };
                #[expect(clippy::cast_possible_truncation, reason = "tick proportion")]
                let tick_row = row()
                    .h(10.0)
                    .child(el().grow(tick as f32).h(10.0))
                    .child(el().w(1.0).h(10.0).fill(t.dim(0.45)))
                    .child(el().grow((100.0 - tick) as f32).h(10.0));
                bar = col().child(bar).child(tick_row.absolute(0.0, -3.0));
            }
            block = block.child(bar);
        }
        let reset = features::limit_reset_label(window, now);
        if reset.is_some() || pace.is_some() {
            let mut line = row().items_center().gap(8.0);
            if let Some(reset) = reset {
                line = line.child(label(&reset, 11.0, 400.0, t.dim(0.62)).grow(1.0));
            } else {
                line = line.child(el().grow(1.0));
            }
            if let Some((_, pace_label, short)) = pace {
                line = line.child(label(
                    &pace_label,
                    11.0,
                    400.0,
                    if short {
                        Color::srgb(0x00B7_791F)
                    } else {
                        t.dim(0.62)
                    },
                ));
            }
            block = block.child(line);
        }
        body = body.child(block);
    }
    if let Some((available, redeemable)) = entry.reset_credits.filter(|(n, _)| *n > 0) {
        let mut credits = row().items_center().gap(8.0).child(
            label(
                &format!(
                    "{available} reset {}",
                    if available == 1 { "credit" } else { "credits" }
                ),
                12.0,
                400.0,
                t.dim(0.62),
            )
            .grow(1.0),
        );
        if redeemable {
            let entry = entry.clone();
            let account_name = features::limit_card_title(card);
            credits = credits.child(
                row()
                    .key(format!(
                        "usage-redeem-{}-{}",
                        entry.provider,
                        entry.instance.as_deref().unwrap_or("default")
                    ))
                    .role("button")
                    .label("Use reset")
                    .h(26.0)
                    .items_center()
                    .px(8.0)
                    .radius(7.0)
                    .hover(t.wash(0.05))
                    .on_press(move |s: &mut State| {
                        let window = features::UsageDialog::redeem_windows(&entry)
                            .first()
                            .map(|(name, _)| name.clone())
                            .unwrap_or_default();
                        s.features.usage_dialog = Some(features::UsageDialog::Redeem {
                            entry: entry.clone(),
                            account_name: account_name.clone(),
                            window,
                            busy: false,
                            answer: None,
                            failed: false,
                        });
                    })
                    .child(label("Use reset", 12.0, 500.0, t.text)),
            );
        }
        body = body.child(credits);
    }
    if let Some(caption) = features::stale_caption(entry, now) {
        body = body.child(label(&caption, 11.0, 400.0, t.dim(0.62)).wrap());
    }
    if entry.pooled_from.len() > 1 {
        let pooled_entry = entry.clone();
        let account_name = features::limit_card_title(card);
        body = body.child(
            row()
                .key(format!(
                    "usage-pooled-{}-{}",
                    entry.provider,
                    entry.instance.as_deref().unwrap_or("default")
                ))
                .role("button")
                .label(format!("Pooled · {} machines", entry.pooled_from.len()))
                .items_center()
                .px(4.0)
                .py(2.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.features.usage_dialog = Some(features::UsageDialog::Pooled {
                        entry: pooled_entry.clone(),
                        account_name: account_name.clone(),
                    });
                })
                .child(label(
                    &format!("Pooled · {} machines", entry.pooled_from.len()),
                    12.0,
                    500.0,
                    t.text,
                )),
        );
    } else if show_machine && let Some(machine) = &entry.machine_name {
        body = body.child(label(&format!("On {machine}"), 11.0, 400.0, t.dim(0.62)));
    }
    if let Some((provider, instance)) = features::stale_fix(entry) {
        // Sign-in action (v1 `staleFix` + `sign_in`): the
        // account sheet, instance signing in again; no
        // instance adds an account of that kind.
        // Antigravity's own login is the terminal login,
        // which only Settings > Accounts signs in (v1
        // fallback, provider preselected).
        body = body.child(
            row()
                .key(format!(
                    "usage-sign-in-{}-{}",
                    provider,
                    instance.as_deref().unwrap_or("default")
                ))
                .role("button")
                .label("Sign in")
                .items_center()
                .px(4.0)
                .py(2.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    if provider == "antigravity" && instance.as_deref() == Some("default") {
                        s.settings.open = true;
                        s.settings.tab = settings::ACCOUNTS_TAB;
                        s.settings.account_sel = 3;
                    } else {
                        let target = instance
                            .as_deref()
                            .map(|instance| features::account_display_name(Some(instance), None));
                        s.features.open_account_sheet(
                            Some(provider.clone()),
                            instance.clone(),
                            false,
                            target,
                        );
                    }
                })
                .child(label("Sign in", 12.0, 500.0, t.text)),
        );
    }
    body
}

/// Limits tab (v1 UsagePage limits sections): fill-mode
/// segmented, Refresh (forced re-read), account-limit
/// cards grouped by provider, quota sources.
fn limits_view(s: &State, t: Tokens) -> El {
    let f = &s.features;
    let now = daemon::now_unix();
    let mut toolbar = row()
        .key("usage-toolbar")
        .items_center()
        .gap(8.0)
        .child(label("Usage", 20.0, 600.0, t.text).grow(1.0))
        .child(label("Limit bars fill by", 12.0, 400.0, t.dim(0.62)));
    for (fill_mode, name) in [
        (features::LimitFill::Remaining, "Remaining"),
        (features::LimitFill::Used, "Used"),
    ] {
        let active = f.limits_fill == fill_mode;
        toolbar = toolbar.child(
            row()
                .key(format!("usage-fill-{name}"))
                .role("button")
                .label(name.to_owned())
                .a11y_selected(active)
                .h(28.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(if active {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    // v1 `setLimitFillMode`: switch every bar
                    // at once, remember across restarts
                    // (`usage.fill-mode`).
                    if s.features.limits_fill != fill_mode {
                        s.features.limits_fill = fill_mode;
                        if let Err(err) = s.features.save_usage_prefs() {
                            s.rest.notice = Some(format!("Could not save fill mode: {err}"));
                        }
                    }
                })
                .child(label(name, 13.0, 500.0, t.text)),
        );
    }
    toolbar = toolbar
        .child(dialog_button(
            "tracking-menu-button",
            "Tracked providers",
            DialogButton::Secondary,
            settings::On::Yes,
            t,
            |s: &mut State| {
                s.features.tracking_open = !s.features.tracking_open;
            },
        ))
        .child(dialog_button(
            "usage-refresh",
            if f.limits_loading {
                "Loading…"
            } else {
                "Refresh"
            },
            DialogButton::Secondary,
            (!f.limits_loading).into(),
            t,
            |s: &mut State| {
                s.features.limits_requested = true;
                s.features.limits_loading = true;
                s.features.outbox.push(s.features.limits_call(true));
            },
        ))
        .child(usage_tabs(s, t));
    let body = col()
        .key("page-usage")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .px(40.0)
        .pt(26.0)
        .pb(40.0)
        .gap(16.0)
        .fill(t.content)
        .corners([12.0, 12.0, 12.0, 12.0])
        .border(0.6, t.card_edge)
        .child(toolbar);
    let mut sections = col().key("usage-limits").gap(28.0);
    if f.tracking_open {
        // v1 tracking menu: checked = tracked, keep-open
        // toggles write settings.usage.untracked_providers;
        // disabled until the settings document lands.
        let have_doc = s.settings.doc.is_some();
        let mut menu = col()
            .key("tracking-menu")
            .gap(2.0)
            .padding(8.0)
            .radius(12.0)
            .border(1.0, t.wash(0.09));
        for kind in features::TRACKABLE {
            let tracked = !f.untracked.iter().any(|entry| entry == kind);
            let mut item = row()
                .key(format!("tracking-{kind}"))
                .role("menuitemcheckbox")
                .label(features::provider_name(kind).to_owned())
                .a11y_selected(tracked)
                .items_center()
                .gap(8.0)
                .px(10.0)
                .py(6.0)
                .radius(8.0)
                .child(
                    label(
                        if tracked { "\u{2713}" } else { "" },
                        12.0,
                        600.0,
                        if have_doc { t.text } else { t.dim(0.4) },
                    )
                    .w(16.0),
                )
                .child(settings::provider_mark(kind, 16.0, t))
                .child(label(
                    features::provider_name(kind),
                    13.0,
                    400.0,
                    if have_doc { t.text } else { t.dim(0.4) },
                ));
            if have_doc {
                item = item.hover(t.wash(0.05)).on_press(move |s: &mut State| {
                    let untracked = s.features.toggle_tracked(kind);
                    if !s.settings.set_untracked_providers(&untracked) {
                        s.features.tracking_error =
                            Some("Could not save provider tracking. Try again.".to_owned());
                    }
                });
            }
            menu = menu.child(item);
        }
        sections = sections.child(menu);
    }
    if let Some(error) = &f.tracking_error {
        sections = sections.child(label(error, 13.0, 400.0, t.red).wrap());
    }
    if s.conn != daemon::Conn::Connected {
        sections = sections.child(label(
            "Not connected to kokod — limits load when the daemon answers.",
            14.0,
            400.0,
            t.dim(0.62),
        ));
    }
    if let Some(error) = &f.limits_error {
        sections = sections.child(label(error, 13.5, 400.0, t.red).wrap());
        if f.limits.is_some() {
            sections = sections.child(label(
                "Showing the last loaded limits.",
                13.0,
                400.0,
                t.dim(0.62),
            ));
        }
    }
    let groups = f
        .limits
        .as_ref()
        .map(|limits| limits.groups_excluding(&f.untracked));
    match (&f.limits, &groups) {
        (None, _) => {
            if f.limits_loading || s.conn == daemon::Conn::Connected {
                sections = sections.child(
                    label("Reading account limits…", 13.0, 400.0, t.dim(0.62))
                        .key("usage-limits-loading"),
                );
            }
        }
        (Some(_), Some(groups))
            if groups.is_empty() && f.untracked.len() >= features::TRACKABLE.len() =>
        {
            sections = sections.child(label(
                "Select a tracked provider to see its limits.",
                13.0,
                400.0,
                t.dim(0.62),
            ));
        }
        (Some(limits), Some(groups)) if groups.is_empty() => {
            if f.limits_loading || !limits.refreshing.is_empty() {
                sections = sections.child(
                    label("Reading account limits…", 13.0, 400.0, t.dim(0.62))
                        .key("usage-limits-loading"),
                );
            } else {
                sections = sections.child(
                    col()
                        .key("usage-limits-empty")
                        .gap(10.0)
                        .py(30.0)
                        .child(label("No account limits yet", 15.0, 500.0, t.text))
                        .child(
                            label(
                                "Limits appear here once a signed-in agent reports its plan windows. Refresh to read them now.",
                                13.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .wrap(),
                        ),
                );
            }
        }
        (Some(limits), Some(groups)) => {
            let detail = if f.limits_loading || !limits.refreshing.is_empty() {
                "Updating…".to_owned()
            } else {
                features::updated_ago(
                    limits
                        .providers
                        .iter()
                        .chain(&limits.accounts)
                        .filter(|entry| !f.untracked.contains(&entry.provider))
                        .filter_map(|entry| entry.updated_at.as_deref())
                        .max(),
                    now,
                )
                .map(|ago| format!("Updated {ago}"))
                .unwrap_or_default()
            };
            sections = sections.child(
                row()
                    .items_center()
                    .gap(8.0)
                    .child(label("Account limits", 14.0, 600.0, t.text).grow(1.0))
                    .child(label(&detail, 12.0, 400.0, t.dim(0.62))),
            );
            if limits.machines.len() > 1 {
                let mut machines = row().key("usage-machines").gap(16.0);
                for machine in &limits.machines {
                    let text = if machine.stale {
                        format!(
                            "{} · last seen {} (stale)",
                            machine.name,
                            features::updated_ago(machine.updated_at.as_deref(), now)
                                .unwrap_or_else(|| "earlier".to_owned())
                        )
                    } else {
                        format!("{} · live", machine.name)
                    };
                    machines = machines.child(label(
                        &text,
                        12.0,
                        400.0,
                        if machine.stale {
                            Color::srgb(0x00B7_791F)
                        } else {
                            t.dim(0.62)
                        },
                    ));
                }
                sections = sections.child(machines);
            }
            for (kind, cards) in groups {
                let mut group = col().key(format!("usage-limits-{kind}")).gap(10.0).child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(settings::provider_mark(kind, 14.0, t))
                        .child(label(
                            features::provider_name(kind),
                            12.0,
                            500.0,
                            t.dim(0.62),
                        )),
                );
                // v1 wraps 248-basis cards; two per row here.
                for pair in cards.chunks(2) {
                    let mut line = row().gap(14.0);
                    for card in pair {
                        line =
                            line.child(limit_card(*card, cards.len(), limits.machines.len(), s, t));
                    }
                    if pair.len() == 1 {
                        line = line.child(el().grow(1.0));
                    }
                    group = group.child(line);
                }
                sections = sections.child(group);
            }
            // Cross-account forecast (v1 ForecastSection),
            // behind its toggle, untracked folded out.
            let forecast_providers =
                features::forecast_providers(limits.forecast.as_ref(), &f.untracked);
            let hint = features::use_before_reset_label(
                limits.forecast.as_ref(),
                &f.untracked,
                &limits.summaries,
                now,
            );
            if !forecast_providers.is_empty() || hint.is_some() {
                let mut forecast = col().gap(10.0).child(usage_ghost_button(
                    "usage-forecast-toggle".to_owned(),
                    if f.forecast_open {
                        "Hide cross-account forecast"
                    } else {
                        "Show cross-account forecast"
                    },
                    t,
                    |s: &mut State| {
                        s.features.forecast_open = !s.features.forecast_open;
                    },
                ));
                if f.forecast_open {
                    let mut section = col().key("usage-forecast").gap(12.0).child(
                        row()
                            .items_center()
                            .gap(12.0)
                            .child(label("Across accounts", 14.0, 600.0, t.text).grow(1.0))
                            .child(label(
                                "Forecasts assume nothing else is used",
                                12.0,
                                400.0,
                                t.dim(0.62),
                            )),
                    );
                    if let Some(hint) = &hint {
                        section = section.child(
                            label(hint, 12.0, 400.0, t.text)
                                .font(font(12.0, 400.0).lh(18.0))
                                .wrap(),
                        );
                    }
                    for target in &forecast_providers {
                        let name = features::provider_name(target.provider);
                        let by_model = f
                            .forecast_views
                            .iter()
                            .find(|(kind, _)| kind == target.provider)
                            .is_some_and(|(_, by_model)| *by_model);
                        let mut head = row()
                            .items_center()
                            .gap(8.0)
                            .child(settings::provider_mark(target.provider, 14.0, t))
                            .child(label(name, 13.0, 600.0, t.text).grow(1.0));
                        if target.split {
                            let mut segmented = row()
                                .key(format!("usage-forecast-view-{}", target.provider))
                                .items_center()
                                .gap(4.0);
                            for (value, text) in [(false, "All models"), (true, "By model")] {
                                let active = by_model == value;
                                let provider = target.provider.to_owned();
                                segmented = segmented.child(
                                    row()
                                        .key(format!(
                                            "usage-forecast-view-{}-{}",
                                            target.provider,
                                            if value { "by_model" } else { "all_models" }
                                        ))
                                        .role("button")
                                        .label(text.to_owned())
                                        .a11y_selected(active)
                                        .h(26.0)
                                        .items_center()
                                        .px(10.0)
                                        .radius(7.0)
                                        .fill(if active {
                                            t.wash(0.105)
                                        } else {
                                            Color::TRANSPARENT
                                        })
                                        .hover(t.wash(0.05))
                                        .on_press(move |s: &mut State| {
                                            s.features
                                                .forecast_views
                                                .retain(|(kind, _)| kind != &provider);
                                            s.features
                                                .forecast_views
                                                .push((provider.clone(), value));
                                        })
                                        .child(label(text, 12.5, 500.0, t.text)),
                                );
                            }
                            head = head.child(segmented);
                        }
                        let mut block = col()
                            .key(format!("usage-forecast-{}", target.provider))
                            .gap(10.0)
                            .child(head);
                        if let Some(headline) = target.headline {
                            let mut lines = col()
                                .key(format!("usage-headline-{}", target.provider))
                                .gap(4.0)
                                .child(label(
                                    &features::headline_label(headline),
                                    13.0,
                                    400.0,
                                    t.text,
                                ));
                            if let Some(next) = features::headline_next_label(headline, now) {
                                lines = lines.child(label(&next, 12.0, 400.0, t.dim(0.62)));
                            }
                            block = block.child(lines);
                        }
                        let pools = features::provider_pools(target, by_model);
                        for pair in pools.chunks(2) {
                            let mut line = row().gap(14.0);
                            for pool in pair {
                                let remaining = pool.remaining_percent.clamp(0.0, 100.0);
                                #[expect(
                                    clippy::cast_possible_truncation,
                                    reason = "bar proportion"
                                )]
                                let bar = row()
                                    .h(4.0)
                                    .radius(2.0)
                                    .fill(t.wash(0.10))
                                    .child(
                                        el().grow(remaining as f32)
                                            .h(4.0)
                                            .radius(2.0)
                                            .fill(t.dim(if pool.estimated { 0.4 } else { 0.65 })),
                                    )
                                    .child(el().grow((100.0 - remaining) as f32).h(4.0));
                                let mut card = col()
                                    .key(format!(
                                        "usage-pool-{}-{}",
                                        pool.provider, pool.window_minutes
                                    ))
                                    .grow(1.0)
                                    .shrink()
                                    .gap(8.0)
                                    .padding(16.0)
                                    .radius(12.0)
                                    .border(1.0, t.wash(0.09))
                                    .child(
                                        label(&features::pool_label(pool), 13.0, 500.0, t.text)
                                            .truncate(),
                                    )
                                    .child(label(
                                        &features::pool_level_label(pool),
                                        13.0,
                                        400.0,
                                        t.text,
                                    ))
                                    .child(bar)
                                    .child(label(
                                        features::pool_basis_label(pool),
                                        11.0,
                                        400.0,
                                        t.dim(0.62),
                                    ));
                                if let Some(unlock) = &pool.unlock {
                                    card = card.child(label(
                                        &features::unlock_label(unlock, pool.estimated, now),
                                        12.0,
                                        400.0,
                                        Color::srgb(0x00B7_791F),
                                    ));
                                }
                                for wave in pool.waves.iter().take(4) {
                                    card = card.child(label(
                                        &features::wave_label(wave, pool.estimated, now),
                                        12.0,
                                        400.0,
                                        t.dim(0.62),
                                    ));
                                }
                                if let Some(note) = features::exhausted_note(pool) {
                                    card = card.child(
                                        label(&note, 11.0, 400.0, t.dim(0.62))
                                            .font(font(11.0, 400.0).lh(16.0))
                                            .wrap(),
                                    );
                                }
                                line = line.child(card);
                            }
                            if pair.len() == 1 {
                                line = line.child(el().grow(1.0));
                            }
                            block = block.child(line);
                        }
                        section = section.child(block);
                    }
                    forecast = forecast.child(section);
                }
                sections = sections.child(forecast);
            }
        }
        _ => {}
    }
    {
        let limits = f.limits.as_ref();
        let quota_sources: Vec<&features::QuotaSource> = limits
            .map(|limits| {
                limits
                    .quota_sources
                    .iter()
                    .filter(|source| !f.untracked.contains(&source.provider))
                    .collect()
            })
            .unwrap_or_default();
        let mut quota = col().key("usage-quota").gap(10.0).child(
            row()
                .items_center()
                .gap(12.0)
                .child(label("Quota sources", 14.0, 600.0, t.text).grow(1.0))
                .child(usage_ghost_button(
                    "usage-quota-manage".to_owned(),
                    "Manage",
                    t,
                    |s: &mut State| s.features.open_quota(),
                )),
        );
        if quota_sources.is_empty() {
            quota = quota.child(label(
                "Extra limit windows from your own endpoint can join an account card.",
                12.0,
                400.0,
                t.dim(0.62),
            ));
        } else {
            for source in quota_sources {
                let (text, color) = if source.ok {
                    (
                        format!(
                            "Reading windows{}",
                            features::updated_ago(source.updated_at.as_deref(), now)
                                .map(|ago| format!(" · updated {ago}"))
                                .unwrap_or_default()
                        ),
                        t.dim(0.62),
                    )
                } else {
                    (
                        source
                            .error
                            .clone()
                            .unwrap_or_else(|| "Could not read this source.".to_owned()),
                        t.red,
                    )
                };
                quota = quota.child(
                    row()
                        .items_center()
                        .gap(12.0)
                        .child(label(&source.name, 13.0, 400.0, t.text).grow(1.0))
                        .child(label(&text, 12.0, 400.0, color)),
                );
            }
        }
        sections = sections.child(quota);
    }
    body.child(sections.scroll(ScrollSpec::default()).shrink().min_h(0.0))
}

/// Metric amount text (v1 ActivityChart `format`).
fn usage_metric_text(n: f64, metric: usize) -> String {
    match metric {
        0 => {
            if n == 0.0 {
                "$0.00".to_owned()
            } else {
                features::format_usd(n)
            }
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "turn count display, non-negative"
        )]
        2 => format!("{}", n.max(0.0) as u64),
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "token count display, clamped"
        )]
        _ => features::format_tokens(n.max(0.0) as u64),
    }
}

/// Activity chart (v1 usage/ActivityChart): headline +
/// provider filter rows left, bucketed per-provider
/// columns right (Rune has no SVG path element, so the
/// v1 monotone curve paints as stacked columns whose
/// segment heights are the same per-provider amounts;
/// axis/ceiling/labels are v1's). Buckets are UTC, as
/// v1, and the axis says so.
fn usage_chart(s: &State, t: Tokens, summary: &features::UsageSummary) -> El {
    let f = &s.features;
    let metric = f.usage_metric.min(2);
    let mut providers = if summary.rows.first().is_some_and(|r| r.provider.is_some()) {
        features::combine_usage(&summary.rows, "", 1)
    } else {
        Vec::new()
    };
    providers.sort_by(|a, b| {
        features::usage_amount(b, metric).total_cmp(&features::usage_amount(a, metric))
    });
    let provider = if providers.iter().any(|p| p.key == f.usage_provider) {
        f.usage_provider.clone()
    } else {
        String::new()
    };
    let total = providers
        .iter()
        .find(|p| p.key == provider && !provider.is_empty())
        .unwrap_or(&summary.total);
    let timeline: &[features::UsageRow] = if f.usage_group == 3 && f.usage_period != 0 {
        &summary.rows
    } else {
        &f.usage_timeline
    };
    let now = if f.usage_now > 0 {
        f.usage_now
    } else {
        daemon::now_unix()
    };
    let activity = features::activity_buckets(timeline, f.usage_period, now, metric, &provider);
    let visible: Vec<&features::UsageRow> = providers
        .iter()
        .filter(|p| provider.is_empty() || p.key == provider)
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "layout height")]
    let frame: f32 = (if visible.len() == 2 {
        300.0_f32
    } else {
        278.0_f32
    })
    .max(66.0 + 58.0 * visible.len() as f32)
        + if total.unmeasured_turns > 0 {
            18.0
        } else {
            0.0
        }
        + if total.partial_turns > 0 { 18.0 } else { 0.0 };
    let height = frame - 66.0;
    let max_part = activity
        .buckets
        .iter()
        .flat_map(|b| b.parts.iter().map(|(_, n)| *n))
        .fold(0.0_f64, f64::max);
    let top = features::usage_ceiling(max_part, metric);
    let value = features::usage_amount(total, metric);
    let headline = if features::usage_missing(total, metric) {
        "—".to_owned()
    } else if metric == 0 && total.turns == 0 && value == 0.0 {
        "$0".to_owned()
    } else {
        usage_metric_text(value, metric)
    };
    let cost = if features::usage_missing(total, 0) {
        "Partial cost".to_owned()
    } else {
        format!(
            "{}{}",
            usage_metric_text(total.cost_usd, 0),
            if total.unpriced { "+" } else { "" }
        )
    };
    let note = if metric == 0 {
        if total.unpriced {
            "Partial cost · see Prices".to_owned()
        } else if total.estimated {
            "API estimate".to_owned()
        } else {
            "Reported cost".to_owned()
        }
    } else {
        format!("{cost} API equivalent")
    };
    let mut left = col().key("usage-stats").w(288.0).h(frame).gap(14.0).child(
        col()
            .gap(4.0)
            .child(label(&headline, 36.0, 600.0, t.text))
            .child(
                label(
                    &format!(
                        "{} · {note}",
                        if metric == 2 {
                            format!(
                                "{} tokens",
                                features::format_tokens(total.input + total.output)
                            )
                        } else {
                            format!("{} turns", total.turns)
                        }
                    ),
                    12.0,
                    400.0,
                    t.dim(0.62),
                )
                .wrap(),
            ),
    );
    if total.unmeasured_turns > 0 {
        left = left.child(label(
            &format!("{} turns without usage", total.unmeasured_turns),
            11.0,
            400.0,
            t.red,
        ));
    }
    if total.partial_turns > 0 {
        left = left.child(label(
            &format!("{} partial turns", total.partial_turns),
            11.0,
            400.0,
            t.red,
        ));
    }
    for p in &visible {
        let n = features::usage_amount(p, metric);
        let share = if value > 0.0 && !features::usage_missing(p, metric) {
            format!(
                "{:.1}% of {}",
                100.0 * n / value,
                features::USAGE_METRICS[metric].0
            )
        } else {
            "—".to_owned()
        };
        let detail = if metric == 0 {
            format!("{} tokens", features::format_tokens(p.input + p.output))
        } else if features::usage_missing(p, 0) {
            "Cost unknown".to_owned()
        } else {
            usage_metric_text(p.cost_usd, 0)
        };
        let key = p.key.clone();
        let filtered = !provider.is_empty();
        left = left.child(
            col()
                .key(format!("usage-filter-{key}"))
                .role("button")
                .label(format!("Filter {}", features::provider_name(&key)))
                .a11y_selected(filtered)
                .gap(5.0)
                .py(3.0)
                .px(4.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.features.usage_provider = if filtered { String::new() } else { key.clone() };
                })
                .child(
                    row()
                        .items_center()
                        .gap(7.0)
                        .child(
                            el().size(8.0, 8.0)
                                .radius(4.0)
                                .fill(hue(features::provider_color(&p.key, usize::from(!t.dark)))),
                        )
                        .child(settings::provider_mark(&p.key, 15.0, t))
                        .child(label(features::provider_name(&p.key), 13.0, 500.0, t.text))
                        .child(
                            label(
                                &if metric == 2 {
                                    String::new()
                                } else {
                                    format!("{} turns", p.turns)
                                },
                                11.0,
                                400.0,
                                t.dim(0.62),
                            )
                            .grow(1.0),
                        )
                        .child(label(
                            &if features::usage_missing(p, metric) {
                                "—".to_owned()
                            } else {
                                usage_metric_text(n, metric)
                            },
                            14.0,
                            600.0,
                            t.text,
                        )),
                )
                .child(label(
                    &format!("{share} · {detail}"),
                    12.0,
                    400.0,
                    t.dim(0.62),
                )),
        );
    }
    if visible.len() < 3 {
        let mut split = col().gap(8.0).pt(12.0).border(0.6, t.card_edge);
        for (name, count) in [
            ("Input", total.input),
            ("Output", total.output),
            ("Cache read", total.cached),
        ] {
            split = split.child(
                row()
                    .gap(12.0)
                    .child(label(name, 12.0, 400.0, t.dim(0.62)).grow(1.0))
                    .child(label(
                        &if features::usage_missing(total, 1) {
                            "—".to_owned()
                        } else {
                            features::format_tokens(count)
                        },
                        12.0,
                        400.0,
                        t.text,
                    )),
            );
        }
        left = left.child(split);
    }
    let grain = if f.usage_period == 0 {
        "Hourly".to_owned()
    } else if f.usage_period != 3 {
        "Daily".to_owned()
    } else if activity.stride == 1 {
        "Monthly".to_owned()
    } else {
        format!("Every {} months ·", activity.stride)
    };
    let mut metric_row = row().items_center().gap(4.0);
    for (i, (_, name)) in features::USAGE_METRICS.iter().enumerate() {
        metric_row = metric_row.child(
            row()
                .key(format!("usage-metric-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(i == metric)
                .h(24.0)
                .items_center()
                .px(9.0)
                .radius(7.0)
                .fill(if i == metric {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.features.usage_metric = i)
                .child(label(name, 12.0, 500.0, t.text)),
        );
    }
    let mut axis = col().w(56.0).h(height).gap((height - 80.0) / 4.0);
    for i in (0..=4).rev() {
        axis = axis.child(
            label(
                &if top > 0.0 || i == 0 {
                    usage_metric_text(top * f64::from(i) / 4.0, metric)
                } else {
                    String::new()
                },
                11.0,
                400.0,
                t.dim(0.62),
            )
            .h(16.0),
        );
    }
    let mut bars = row()
        .key("usage-chart")
        .h(height)
        .items_end()
        .gap(2.0)
        .grow(1.0);
    for (i, bucket) in activity.buckets.iter().enumerate() {
        let help = {
            let mut parts = vec![format!("{} UTC", bucket.key.replace('T', " "))];
            for (key, n) in &bucket.parts {
                parts.push(format!(
                    "{}: {}",
                    if key.is_empty() {
                        "All providers"
                    } else {
                        features::provider_name(key)
                    },
                    if bucket.missing.contains(key) {
                        "Unknown".to_owned()
                    } else {
                        usage_metric_text(*n, metric)
                    }
                ));
            }
            if bucket.incomplete {
                parts.push("Partial data".to_owned());
            }
            parts.join(" · ")
        };
        let mut column = col()
            .key(format!("usage-point-{i}"))
            .label(help)
            .h(height)
            .grow(1.0)
            .justify_end();
        // Stack bottom-up in reverse so first provider
        // sits at the baseline like v1's first curve.
        for (key, n) in bucket.parts.iter().rev() {
            #[expect(clippy::cast_possible_truncation, reason = "pixel height")]
            let px = if top > 0.0 && *n > 0.0 {
                ((*n / top) * f64::from(height)) as f32
            } else {
                0.0
            };
            if px > 0.0 {
                column = column.child(
                    el().w_full()
                        .h(px.max(2.0))
                        .radius(2.0)
                        .fill(hue(features::provider_color(key, usize::from(!t.dark)))),
                );
            }
        }
        bars = bars.child(column);
    }
    let last = activity.buckets.len().saturating_sub(1);
    let mid = last / 2;
    let mut x_labels = row().h(14.0).ml(64.0).mt(8.0).items_center();
    for (i, bucket) in activity.buckets.iter().enumerate() {
        if i == 0 || i == last || (last > 2 && i == mid) {
            if i > 0 {
                x_labels = x_labels.child(el().grow(1.0));
            }
            x_labels = x_labels.child(label(
                &bucket.label.to_uppercase(),
                10.0,
                400.0,
                t.dim(0.62),
            ));
        }
    }
    let mut right = col()
        .key("usage-plot-pane")
        .grow(1.0)
        .h(frame)
        .gap(20.0)
        .child(
            row()
                .h(24.0)
                .items_center()
                .gap(12.0)
                .child(
                    label(
                        &format!("{grain} {}", features::USAGE_METRICS[metric].0),
                        14.0,
                        600.0,
                        t.text,
                    )
                    .grow(1.0),
                )
                .child(metric_row),
        )
        .child(
            col()
                .child(row().gap(8.0).child(axis).child(bars))
                .child(el().ml(64.0).h(1.0).fill(t.card_edge))
                .child(x_labels),
        );
    let mut footnotes = Vec::new();
    if f.usage_period == 0 {
        footnotes.push("UTC · First and last hours are partial".to_owned());
    }
    if activity.unknown > 0 {
        footnotes.push(format!(
            "{} turns without an hour excluded",
            activity.unknown
        ));
    }
    if !footnotes.is_empty() {
        right = right.child(label(&footnotes.join(" · "), 11.0, 400.0, t.dim(0.62)).ml(64.0));
    }
    row()
        .key("usage-activity")
        .gap(28.0)
        .pt(4.0)
        .pb(24.0)
        .child(left)
        .child(right)
}

/// Heatmap greens (v1 ActiveHours `GREENS`, shared
/// with the Profile calendar).
fn usage_greens(t: Tokens) -> [u32; 5] {
    if t.dark {
        [
            0x0020_252C,
            0x000E_4429,
            0x0000_6D32,
            0x0026_A641,
            0x0039_D353,
        ]
    } else {
        [
            0x00EB_EDF0,
            0x009B_E9A8,
            0x0040_C463,
            0x0030_A14E,
            0x0021_6E39,
        ]
    }
}

/// Profile (v1 usage/UsageProfile at a29d4c6):
/// most-worked project / top agent / top model tiles
/// for the period + 26-week tokens-by-day calendar.
/// Unknown days are outlined, never filled as zero.
fn usage_profile_view(s: &State, t: Tokens) -> El {
    let f = &s.features;
    let now = if f.usage_now > 0 {
        f.usage_now
    } else {
        daemon::now_unix()
    };
    let offset_at = |secs: i64| rune::LocalTime::at(secs.saturating_mul(1000)).offset;
    let provider = &f.usage_provider;
    let tiles = match (&f.usage_profile_projects, &f.usage_profile_models) {
        (Some(projects), Some(models)) => {
            // Top agent: model rows recombined by
            // provider, unnamed as `unknown` (v1).
            let named: Vec<features::UsageRow> = models
                .iter()
                .cloned()
                .map(|mut row| {
                    if row.provider.is_none() {
                        row.provider = Some("unknown".to_owned());
                    }
                    row
                })
                .collect();
            Some(features::usage_highlights(
                &features::combine_usage(projects, provider, 0),
                &features::combine_usage(&named, provider, 1),
                &features::combine_usage(models, provider, 0),
            ))
        }
        _ => None,
    };
    let calendar = f.usage_profile_days.as_ref().map(|days| {
        let combined = features::combine_usage(days, provider, 0);
        features::token_calendar(
            &combined,
            26,
            features::local_week_start(now, 25, offset_at),
            features::local_today_days(now, offset_at),
        )
    });
    let day_name = |day: &str| {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let month: usize = day[5..7].parse().unwrap_or(1);
        // Weekday from the civil date: days since epoch,
        // 1970-01-01 Thursday (Mon = 0 offset +3).
        let (y, m, d): (i64, i64, i64) = (
            day[..4].parse().unwrap_or(1970),
            day[5..7].parse().unwrap_or(1),
            day[8..10].parse().unwrap_or(1),
        );
        let z = y - i64::from(m <= 2);
        let era = z.div_euclid(400);
        let yoe = z - era * 400;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let days = era * 146_097 + (yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d - 1)
            - 719_468;
        format!(
            "{}, {} {}",
            WEEKDAYS[usize::try_from((days + 3).rem_euclid(7)).unwrap_or(0)],
            MONTHS[(month - 1).min(11)],
            day[8..10].trim_start_matches('0')
        )
    };
    let greens = usage_greens(t);
    let mut section = col().key("usage-profile").gap(14.0);
    match &tiles {
        Some(tiles) => {
            let mut line = row().gap(12.0);
            for tile in tiles {
                line = line.child(
                    col()
                        .key(format!("usage-highlight-{}", tile.key))
                        .label(format!("{}: {}, {}", tile.title, tile.value, tile.detail))
                        .grow(1.0)
                        .min_w(160.0)
                        .gap(3.0)
                        .px(14.0)
                        .py(10.0)
                        .radius(10.0)
                        .border(1.0, t.card_edge)
                        .child(label(tile.title, 11.0, 400.0, t.dim(0.62)))
                        .child(label(&tile.value, 14.0, 600.0, t.text).truncate())
                        .child(label(&tile.detail, 11.0, 400.0, t.dim(0.62))),
                );
            }
            section = section.child(line);
        }
        None if f.usage_profile_failed => {}
        None => {
            section = section.child(el().h(64.0).radius(8.0).fill(t.wash(0.04)));
        }
    }
    let mut head = row()
        .items_center()
        .gap(8.0)
        .child(label("Tokens by day", 14.0, 600.0, t.text))
        .child(label("Last 26 weeks · Local time", 12.0, 400.0, t.dim(0.62)).grow(1.0));
    if let Some(calendar) = &calendar {
        head = head.child(label(
            &features::calendar_caption(calendar),
            12.0,
            400.0,
            t.dim(0.62),
        ));
    }
    let mut block = col().gap(8.0).child(head);
    match &calendar {
        Some(calendar) => {
            let mut grid = row().key("usage-calendar").gap(2.0);
            let mut weekdays = col().gap(2.0).w(28.0);
            for name in ["Mon", "", "Wed", "", "Fri", "", ""] {
                weekdays = weekdays.child(el().h(11.0).child(label(name, 9.0, 400.0, t.dim(0.62))));
            }
            grid = grid.child(weekdays);
            for week in &calendar.weeks {
                let mut column = col().gap(2.0);
                for cell in week {
                    let level = features::day_level(cell, calendar.max_tokens);
                    let mut box_el = el()
                        .key(format!("usage-day-{}", cell.day))
                        .label(features::day_summary(cell, &day_name(&cell.day)))
                        .size(11.0, 11.0)
                        .radius(2.0)
                        .fill(if cell.future {
                            Color::TRANSPARENT
                        } else {
                            hue(greens[level])
                        });
                    if f.usage_profile_hover.as_deref() == Some(cell.day.as_str()) {
                        box_el = box_el.border(1.0, t.text);
                    } else if features::day_unknown(cell) {
                        box_el = box_el.border(1.0, t.dim(0.62));
                    }
                    let day = cell.day.clone();
                    column = column.child(box_el.on_hover_change(
                        move |s: &mut State, hovered: bool, _tx: &mut Tx| {
                            if hovered {
                                s.features.usage_profile_hover = Some(day.clone());
                            } else if s.features.usage_profile_hover.as_deref()
                                == Some(day.as_str())
                            {
                                s.features.usage_profile_hover = None;
                            }
                        },
                    ));
                }
                grid = grid.child(column);
            }
            block = block.child(grid);
        }
        None if f.usage_profile_failed => {
            block = block.child(label(
                "Could not load daily usage. Refresh to try again.",
                12.0,
                400.0,
                t.dim(0.62),
            ));
        }
        None => {
            block = block.child(el().h(89.0).radius(8.0).fill(t.wash(0.04)));
        }
    }
    let hovered = calendar.as_ref().and_then(|calendar| {
        let hover = f.usage_profile_hover.as_deref()?;
        calendar
            .weeks
            .iter()
            .flatten()
            .find(|cell| cell.day == hover)
            .map(|cell| features::day_summary(cell, &day_name(&cell.day)))
    });
    let mut foot = row()
        .items_center()
        .gap(5.0)
        .child(
            label(
                hovered
                    .as_deref()
                    .unwrap_or("Outlined days had turns that reported no usage."),
                11.0,
                400.0,
                t.dim(0.62),
            )
            .grow(1.0),
        )
        .child(label("Fewer tokens", 11.0, 400.0, t.dim(0.62)));
    for color in greens {
        foot = foot.child(el().size(11.0, 11.0).radius(2.0).fill(hue(color)));
    }
    block = block.child(foot.child(label("More", 11.0, 400.0, t.dim(0.62))));
    section.child(block)
}

/// Active hours (v1 usage/ActiveHours): Mon-Sun x 24h
/// local-time heatmap under the breakdown, week nav
/// expanding the cached `day_hour` window in four-week
/// chunks. Hover detail paints as a line under the
/// header (v1's floating HourTip popover is the named
/// deviation; figures are v1's). Entry motion owed.
fn usage_hours_view(s: &State, t: Tokens) -> El {
    let f = &s.features;
    let now = if f.usage_now > 0 {
        f.usage_now
    } else {
        daemon::now_unix()
    };
    let offset_at = |secs: i64| rune::LocalTime::at(secs.saturating_mul(1000)).offset;
    let monday = features::local_week_start(now, f.usage_hours_back, offset_at);
    let day_label = |day: &str| {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let month: usize = day[5..7].parse().unwrap_or(1);
        format!(
            "{} {}",
            MONTHS[(month - 1).min(11)],
            day[8..10].trim_start_matches('0')
        )
    };
    // Grid only when the snapshot covers this week
    // (v1: snapshot.since <= week start).
    let week_since = features::usage_hours_since(now, f.usage_hours_back, offset_at);
    let grid = f.usage_hours.as_ref().and_then(|(since, rows)| {
        if since.as_str() > week_since.as_str() {
            return None;
        }
        let first = features::since_rfc3339(monday * 86_400, 0)[..10].to_owned();
        let after = format!(
            "{}T24",
            &features::since_rfc3339((monday + 6) * 86_400, 0)[..10]
        );
        let kept: Vec<features::UsageRow> = rows
            .iter()
            .filter(|r| r.key == "unknown" || (r.key >= first && r.key < after))
            .cloned()
            .collect();
        let combined = features::combine_usage(&kept, &f.usage_provider, 0);
        Some(features::hour_grid(&combined, monday))
    });
    let busiest = grid.as_ref().and_then(|g| g.busiest_hour);
    let start_day = features::since_rfc3339(monday * 86_400, 0)[..10].to_owned();
    let end_day = features::since_rfc3339((monday + 6) * 86_400, 0)[..10].to_owned();
    let range = if start_day[..7] == end_day[..7] {
        format!(
            "{} – {}, {}",
            day_label(&start_day),
            end_day[8..10].trim_start_matches('0'),
            &end_day[..4]
        )
    } else {
        format!(
            "{}, {} – {}, {}",
            day_label(&start_day),
            &start_day[..4],
            day_label(&end_day),
            &end_day[..4]
        )
    };
    let nav = |key: &'static str,
               glyph: &'static Icon,
               name: &'static str,
               enabled: bool,
               direction: i64| {
        let mut button = icon_button(key, glyph, t, t.dim(if enabled { 0.72 } else { 0.3 }))
            .role("button")
            .label(name.to_owned());
        if enabled {
            button = button.on_press(move |s: &mut State| {
                s.features.move_usage_hours(direction);
            });
        }
        button
    };
    let mut section = col().key("usage-hours").gap(10.0).child(
        row()
            .items_center()
            .gap(8.0)
            .child(label("Active hours", 14.0, 600.0, t.text))
            .child(
                label(
                    &busiest.map_or_else(
                        || "Local time".to_owned(),
                        |h| format!("Busiest around {h:02}:00 · Local time"),
                    ),
                    12.0,
                    400.0,
                    t.dim(0.62),
                )
                .grow(1.0),
            )
            .child(nav("usage-week-prev", &ARROW_L, "Previous week", true, -1))
            .child(label(&range, 12.0, 500.0, t.text).w(178.0))
            .child(nav(
                "usage-week-next",
                &ARROW_R,
                "Next week",
                f.usage_hours_back > 0,
                1,
            )),
    );
    // Hover detail line (v1 HourTip figures).
    if let (Some(grid), Some(hover)) = (&grid, &f.usage_hours_hover)
        && let Some((day, cell)) = grid
            .days
            .iter()
            .find_map(|d| d.cells.iter().find(|c| &c.key == hover).map(|c| (d, c)))
    {
        let detail = match &cell.row {
            Some(r) if cell.turns > 0 => format!(
                "{} · {:02}:00–{:02}:00 — {} turns · {} tokens · in/out {}/{} · cached {} · cost {}{}",
                day_label(&day.day),
                cell.hour,
                (cell.hour + 1) % 24,
                cell.turns,
                if features::usage_missing(r, 1) {
                    "Unknown".to_owned()
                } else {
                    cell.tokens.to_string()
                },
                features::format_tokens(r.input),
                features::format_tokens(r.output),
                features::format_tokens(r.cached),
                if features::usage_missing(r, 0) {
                    "Unknown".to_owned()
                } else {
                    format!(
                        "{}{}{}",
                        if r.estimated { "≈" } else { "" },
                        features::format_usd(r.cost_usd),
                        if r.unpriced { "+" } else { "" }
                    )
                },
                if cell.unmeasured > 0 {
                    format!(" · {} without usage", cell.unmeasured)
                } else {
                    String::new()
                },
            ),
            _ => format!(
                "{} · {:02}:00–{:02}:00 — No turns",
                day_label(&day.day),
                cell.hour,
                (cell.hour + 1) % 24
            ),
        };
        section = section.child(
            label(&detail, 12.0, 400.0, t.dim(0.72))
                .key("usage-hour-tip")
                .truncate(),
        );
    }
    let greens = usage_greens(t);
    match &grid {
        Some(grid) => {
            let mut rows = col().gap(2.0).pt(6.0);
            for day in &grid.days {
                let mut line = row()
                    .gap(2.0)
                    .h(16.0)
                    .items_center()
                    .child(label(&day_label(&day.day), 10.0, 400.0, t.dim(0.62)).w(52.0));
                for cell in &day.cells {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "level is 0..=4"
                    )]
                    let level =
                        (features::hour_cell_level(cell, grid.max_tokens) * 4.0).ceil() as usize;
                    let shown = f.usage_hours_hover.as_deref() == Some(cell.key.as_str());
                    let mut box_el = el()
                        .key(format!("usage-hour-{}", cell.key))
                        .label(features::hour_cell_summary(cell, &day_label(&day.day)))
                        .grow(1.0)
                        .h(16.0)
                        .radius(2.0)
                        .fill(hue(greens[level.min(4)]));
                    if shown {
                        box_el = box_el.border(1.0, t.text);
                    } else if cell.unmeasured > 0 && level == 0 {
                        box_el = box_el.border(1.0, t.dim(0.62));
                    }
                    let key = cell.key.clone();
                    line = line.child(box_el.on_hover_change(
                        move |s: &mut State, hovered: bool, _tx: &mut Tx| {
                            if hovered {
                                s.features.usage_hours_hover = Some(key.clone());
                            } else if s.features.usage_hours_hover.as_deref() == Some(key.as_str())
                            {
                                s.features.usage_hours_hover = None;
                            }
                        },
                    ));
                }
                rows = rows.child(line);
            }
            let mut axis = row().gap(2.0).child(el().w(52.0));
            for hour in 0..24usize {
                axis = axis.child(el().grow(1.0).child(if [0, 6, 12, 18].contains(&hour) {
                    label(&format!("{hour:02}"), 10.0, 400.0, t.dim(0.62))
                } else {
                    label("", 10.0, 400.0, t.dim(0.62))
                }));
            }
            section = section.child(rows).child(axis);
            let mut legend = row()
                .items_center()
                .gap(5.0)
                .child(el().grow(1.0))
                .child(label("Fewer tokens", 11.0, 400.0, t.dim(0.62)));
            for color in greens {
                legend = legend.child(el().size(11.0, 11.0).radius(2.0).fill(hue(color)));
            }
            section = section.child(legend.child(label("More", 11.0, 400.0, t.dim(0.62))));
            if grid.unknown_turns > 0 {
                section = section.child(label(
                    "Some older turns have no recorded hour and cannot be placed on the grid.",
                    12.0,
                    400.0,
                    t.dim(0.62),
                ));
            }
            if f.usage_hours_failed {
                section = section.child(label(
                    "Showing the last loaded hours. Refresh to try again.",
                    12.0,
                    400.0,
                    hue(0x00B7_791F),
                ));
            }
        }
        None if f.usage_hours_failed => {
            section = section.child(row().h(124.0).center().child(label(
                "Could not load hourly usage. Refresh to try again.",
                12.0,
                400.0,
                t.dim(0.62),
            )));
        }
        None => {
            section = section.child(el().h(124.0).radius(8.0).fill(t.wash(0.04)));
        }
    }
    section
}

/// Usage page (v1 usage/UsagePage): Usage tab period +
/// group pickers over live `usage.summary`; Limits tab
/// pooled account cards over live `usage.limits`
/// (docs/usage-limits.md).
fn usage_view(s: &State, t: Tokens) -> El {
    if s.features.limits_tab {
        return limits_view(s, t);
    }
    let f = &s.features;
    let mut toolbar = row()
        .key("usage-toolbar")
        .items_center()
        .gap(8.0)
        .child(label("Usage", 20.0, 600.0, t.text).grow(1.0))
        .child(usage_tabs(s, t));
    for (i, (name, _)) in features::USAGE_PERIODS.iter().enumerate() {
        let active = i == f.usage_period;
        toolbar = toolbar.child(
            row()
                .key(format!("usage-period-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(active)
                .h(28.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(if active {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.features.usage_period = i;
                    s.features.usage_requested = false;
                })
                .child(label(name, 13.0, 500.0, t.text)),
        );
    }
    toolbar = toolbar
        .child(usage_ghost_button(
            "usage-prices".to_owned(),
            "Prices",
            t,
            |s: &mut State| {
                let models = if s.features.usage_group == 1 {
                    s.features
                        .usage
                        .as_ref()
                        .map(|summary| {
                            summary
                                .rows
                                .iter()
                                .filter(|row| row.unpriced)
                                .map(|row| row.key.clone())
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                s.features.open_pricing(None, models);
            },
        ))
        .child(dialog_button(
            "usage-refresh",
            if f.usage_loading {
                "Loading…"
            } else {
                "Refresh"
            },
            DialogButton::Secondary,
            (!f.usage_loading).into(),
            t,
            |s: &mut State| {
                s.features.usage_requested = false;
                s.features.usage_hours_requested = None;
            },
        ));
    let mut groups = row().key("usage-group").items_center().gap(4.0);
    for (i, (_, name)) in features::USAGE_GROUPS.iter().enumerate() {
        let active = i == f.usage_group;
        groups = groups.child(
            row()
                .key(format!("usage-group-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(active)
                .h(26.0)
                .items_center()
                .px(10.0)
                .radius(7.0)
                .fill(if active {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.features.usage_group = i;
                    s.features.usage_requested = false;
                })
                .child(label(name, 13.0, 500.0, t.text)),
        );
    }
    let mut body = col()
        .key("page-usage")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .px(40.0)
        .pt(26.0)
        .pb(40.0)
        .gap(16.0)
        .fill(t.content)
        .corners([12.0, 12.0, 12.0, 12.0])
        .border(0.6, t.card_edge)
        .child(toolbar)
        .child(groups);
    if s.conn != daemon::Conn::Connected {
        body = body.child(label(
            "Not connected to kokod — usage loads when the daemon answers.",
            14.0,
            400.0,
            t.dim(0.62),
        ));
    }
    if let Some(error) = &f.usage_error {
        body = body.child(label(error, 13.5, 400.0, t.red).wrap());
        if f.usage.is_some() {
            body = body.child(label(
                "Showing the last loaded totals.",
                13.0,
                400.0,
                t.dim(0.62),
            ));
        }
    }
    match &f.usage {
        None => {
            if f.usage_loading || s.conn == daemon::Conn::Connected {
                body = body
                    .child(label("Loading usage…", 13.0, 400.0, t.dim(0.62)).key("usage-loading"));
            }
        }
        Some(summary) => {
            let total = &summary.total;
            if total.turns == 0 && summary.rows.is_empty() {
                body = body.child(label(
                    if f.usage_period == features::USAGE_PERIODS.len() - 1 {
                        "No usage recorded yet"
                    } else {
                        "No activity in this period"
                    },
                    15.0,
                    500.0,
                    t.text,
                ));
            } else {
                body = body.child(usage_chart(s, t, summary));
                if summary.unreadable_turns > 0 {
                    body = body.child(label(
                        &format!(
                            "{} turn{} couldn't be read; totals may be low.",
                            summary.unreadable_turns,
                            if summary.unreadable_turns == 1 {
                                ""
                            } else {
                                "s"
                            }
                        ),
                        12.0,
                        400.0,
                        t.dim(0.62),
                    ));
                }
                // Header + rows (v1 COLUMNS).
                let header = row()
                    .key("usage-columns")
                    .items_center()
                    .gap(12.0)
                    .pb(6.0)
                    .child(label("", 12.0, 600.0, t.dim(0.55)).grow(1.0));
                let mut header = header;
                for name in ["Turns", "Input", "Output", "Cached", "Tokens", "Cost"] {
                    header = header.child(label(name, 12.0, 600.0, t.dim(0.55)).w(76.0));
                }
                let mut table = col().key("usage-rows").gap(2.0).child(header);
                let mut rows = features::combine_usage(&summary.rows, &f.usage_provider, 0);
                if f.usage_group == 3 {
                    rows.sort_by(|a, b| b.key.cmp(&a.key));
                } else {
                    rows.sort_by(|a, b| {
                        features::usage_amount(b, f.usage_metric.min(2))
                            .total_cmp(&features::usage_amount(a, f.usage_metric.min(2)))
                            .then(b.turns.cmp(&a.turns))
                    });
                }
                for usage_row in &rows {
                    let mut line = row()
                        .key(format!("usage-row-{}", usage_row.key))
                        .items_center()
                        .gap(12.0)
                        .py(7.0)
                        .px(8.0)
                        .radius(8.0)
                        .hover(t.wash(0.04));
                    if f.usage_group == 0 && !usage_row.key.is_empty() {
                        line = line.child(settings::provider_mark(&usage_row.key, 14.0, t));
                    }
                    line = line.child(
                        label(
                            if usage_row.key.is_empty() {
                                "—"
                            } else {
                                &usage_row.key
                            },
                            14.0,
                            500.0,
                            t.text,
                        )
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                    );
                    if f.usage_group == 1 && usage_row.unpriced {
                        let model = usage_row.key.clone();
                        line = line.child(usage_ghost_button(
                            format!("usage-set-price-{}", usage_row.key),
                            "Set price",
                            t,
                            move |s: &mut State| {
                                let models = s
                                    .features
                                    .usage
                                    .as_ref()
                                    .map(|summary| {
                                        summary
                                            .rows
                                            .iter()
                                            .filter(|row| row.unpriced)
                                            .map(|row| row.key.clone())
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                s.features.open_pricing(Some(model.clone()), models);
                            },
                        ));
                    }
                    for value in [
                        usage_row.turns.to_string(),
                        features::format_tokens(usage_row.input),
                        features::format_tokens(usage_row.output),
                        features::format_tokens(usage_row.cached),
                        features::format_tokens(usage_row.input + usage_row.output),
                        format!(
                            "{}{}",
                            features::format_usd(usage_row.cost_usd),
                            if usage_row.estimated { " est." } else { "" }
                        ),
                    ] {
                        line = line.child(label(&value, 13.5, 400.0, t.dim(0.9)).w(76.0));
                    }
                    table = table.child(line);
                    if let Some(saved) = usage_row.cache_saved_usd.filter(|v| *v > 0.0) {
                        table = table.child(
                            label(
                                &format!("Cache saved {}", features::format_usd(saved)),
                                12.0,
                                400.0,
                                t.dim(0.55),
                            )
                            .pl(8.0),
                        );
                    }
                }
                body = body.child(table.scroll(ScrollSpec::default()).shrink().min_h(0.0));
                body = body.child(usage_profile_view(s, t));
                body = body.child(usage_hours_view(s, t));
            }
        }
    }
    body
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    // Host reduced-motion (v1 `REDUCED_MOTION`):
    // terminal cursors stay solid under it. Read
    // here, the only place the signal exists; the
    // screens tell their blink timers via layout.
    let reduced_motion = cx.is_reduced_motion();
    let variant = if s.mode == Mode::Dark {
        theme::Variant::Dark
    } else {
        theme::Variant::Light
    };
    // Studio sheet live preview (v1 `previewThemes`): the
    // draft recolors this window while the sheet is open
    // and never persists; cancel just closes the sheet.
    let active = match &s.settings.theme_sheet {
        Some(sheet) if !sheet.import && sheet.draft.variant == variant => sheet.draft_def(),
        _ => s.settings.theme_studio.active(variant),
    };
    let t = Tokens::of_theme(s.mode, &active)
        .with_material(s.settings.window_material[usize::from(!variant.is_dark())])
        .with_backdrop(s.settings.backgrounds.get(variant));
    let mut card = row()
        .key("card")
        .grow(1.0)
        .mr(8.0)
        .mb(8.0)
        .clip_rounded(12.0);
    if s.settings.open {
        card = card.child(settings::view(s, t));
    } else if s.settings.schedules_open {
        card = card.child(settings::schedules_view(s, t));
    } else if s.rest.page == rest::Page::Tasks {
        card = card.child(rest::tasks_view(s, t));
    } else if s.rest.page == rest::Page::Usage {
        card = card.child(usage_view(s, t));
    } else {
        card = card.child(sidebar(s, t));
        if s.rest.panes.len() == 2 && s.rest.split_down {
            // Split down: content over the second
            // pane, sidebar full height (v1 vertical
            // group).
            card = card.child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(content(s, t))
                    .child(split_pane(s, t)),
            );
        } else {
            card = card.child(content(s, t));
            if s.rest.panes.len() == 2 {
                card = card.child(split_pane(s, t));
            }
        }
        if s.rest.terminal_open {
            if s.rest.panes.len() != 2 {
                card = card.child(el().key("terminal-divider").w(1.0).fill(t.border_light()));
            }
            card = card.child(rest::terminal_view(s, t, reduced_motion));
        } else if s.dock.open {
            if s.rest.panes.len() != 2 {
                // The dock's left hairline as its own column
                // so it lands on the content card's old right
                // border pixel (v1 borderLight, not card edge).
                card = card.child(el().key("dock-divider").w(1.0).fill(t.border_light()));
            }
            // A group chat's dock is Group Details and a
            // Pal thread's dock is the Pal detail pane,
            // never the thread dock (v1 Dock.tsx).
            card = card.child(match pals_group_chat::detail_pane(s, t) {
                Some(pane) => pane,
                None => match current_pal(s) {
                    Some(pal) => {
                        pals_detail::view(s, pal, pal_mark_live(s, pal), &current_thread_id(s), t)
                    }
                    None => dock::view(&s.dock, &s.features.follow, t),
                },
            });
        }
    }
    // Popovers overlay the whole window (picker covers the
    // titlebar in the b482d8f refs), so they sit at root.
    let mut root = col()
        .w_full()
        .h_full()
        .fill(t.frame)
        .on_key_preview(|s: &mut State, ev: &rune::KeyEvent, tx: &mut Tx| {
            // Image viewer: Escape closes it first
            // (v1 ImageViewer keyboard close), never
            // stopping the turn behind it.
            if ev.key == Key::Escape && s.image_viewer.is_some() {
                s.image_viewer = None;
                return true;
            }
            // New Pal dialog: Escape closes it (v1 Dialog).
            if ev.key == Key::Escape && s.features.report.is_some() {
                s.features.close_report();
                return true;
            }
            if ev.key == Key::Escape && s.whats_new.open.is_some() {
                s.whats_new.dismiss();
                return true;
            }
            if ev.key == Key::Escape && s.network_intro.is_open() {
                s.network_intro.dismiss();
                return true;
            }
            if ev.key == Key::Escape && s.pals_ui.create_open && !s.pals_ui.create.busy {
                s.pals_ui.create_open = false;
                return true;
            }
            if ev.key == Key::Escape && s.pals_ui.onboarding.as_ref().is_some_and(|form| !form.busy)
            {
                s.pals_ui.dismiss_onboarding();
                return true;
            }
            // Receipt entry sheet: Escape closes it
            // (v1 Sheet onOpenChange).
            if ev.key == Key::Escape && s.settings.memory.close_delete_confirm() {
                return true;
            }
            if ev.key == Key::Escape && s.settings.memory.receipt_open {
                s.settings.memory.close_receipt();
                return true;
            }
            // Card menu + delete/transfer dialogs: Escape
            // closes (v1 menu/Dialog), never while busy.
            if ev.key == Key::Escape && s.pals_ui.card_menu.is_some() {
                s.pals_ui.card_menu = None;
                return true;
            }
            if ev.key == Key::Escape && s.pals_ui.group_menu.is_some() {
                s.pals_ui.group_menu = None;
                return true;
            }
            if ev.key == Key::Escape
                && s.pals_ui
                    .deleting_group
                    .as_ref()
                    .is_some_and(|form| !form.busy)
            {
                s.pals_ui.deleting_group = None;
                return true;
            }
            if ev.key == Key::Escape && s.pals_ui.deleting.as_ref().is_some_and(|form| !form.busy) {
                s.pals_ui.deleting = None;
                return true;
            }
            if ev.key == Key::Escape
                && s.pals_ui
                    .transfer
                    .dialog
                    .as_ref()
                    .is_some_and(|dialog| !dialog.busy())
            {
                s.pals_ui.close_transfer();
                return true;
            }
            // Thread actions menu / merge dialog: Escape
            // closes (v1 menu/Dialog), never while merging.
            if ev.key == Key::Escape && s.projects_ui.bell_menu.is_some() {
                s.projects_ui.bell_menu = None;
                return true;
            }
            if ev.key == Key::Escape && s.features.thread_menu_open {
                s.features.thread_menu_open = false;
                return true;
            }
            if ev.key == Key::Escape
                && s.features
                    .wt_merge
                    .as_ref()
                    .is_some_and(|dialog| dialog.dismissible())
            {
                s.features.wt_merge = None;
                return true;
            }
            if ev.key == Key::Escape
                && s.features
                    .export
                    .as_ref()
                    .is_some_and(|dialog| dialog.dismissible())
            {
                s.features.export = None;
                return true;
            }
            rest::key(s, ev, tx)
        })
        .on_window_focus(|s: &mut State, focused: bool, tx: &mut Tx| {
            s.window_focused = focused;
            s.window_visible = tx.window_visible();
            sync_terminal_votes(s);
        })
        .child(titlebar(s, t))
        .child(row().grow(1.0).w_full().child(rail(s, t)).child(card));
    if let Some(layer) = backdrop_layer(s, t) {
        // Behind everything: rebuild root with the layer
        // first (absolute, full-window).
        root = col()
            .w_full()
            .h_full()
            .child(layer)
            .child(root.absolute(0.0, 0.0));
    }
    if s.dock.open && s.dock.seeded {
        // Dock reference captures carry the title-tab hover
        // tooltip (62b5248 refs, all 14 dock frames); the
        // seeded scene paints that hover state.
        root = root.child(
            row()
                .key("titlebar-tooltip")
                .h(25.0)
                .items_center()
                .px(10.0)
                .radius(8.0)
                .fill(hue(if t.dark { 0x002E_2E2E } else { 0x00F2_F1EC }))
                .border(1.0, t.wash(0.08))
                .child(label(selected_title(s), 12.5, 400.0, t.text))
                .absolute(248.0, 42.0),
        );
    }
    if shield_card(s) == Some(false)
        && let Some(shield) = shield(s, t)
    {
        root = root.child(shield);
    }
    if s.pals_ui.actions_open
        && let Some(pal) = current_pal(s)
    {
        root = root.child(pals_ui::actions_menu(
            &s.pals_ui,
            pal,
            &current_thread_id(s),
            t,
        ));
    }
    if s.picker_open {
        root = root.child(model_picker(s, t));
    }
    if s.perm_open {
        root = root.child(permission_menu(s, t));
    }
    if s.delivery_menu_open {
        root = root.child(delivery_menu(s, t));
    }
    if let Some(menu) = skill_menu_el(s, t) {
        root = root.child(menu);
    }
    if s.interaction_open {
        root = root.child(interaction_menu(s, t));
    }
    if s.add_menu_open {
        root = root.child(add_menu(s, t));
    }
    if let Some(overlay) = projects::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = rest::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = settings::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = goal_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = migrate_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(menu) = thread_actions_menu(s, t) {
        root = root.child(menu);
    }
    if let Some(menu) = bell_menu(s, t) {
        root = root.child(menu);
    }
    if let Some(overlay) = wt_merge_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = export_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = report_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = usage_dialog_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = account_sheet_overlay(s, t, reduced_motion) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_create::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_onboarding::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_transfer::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_settings::overlay(s, t) {
        root = root.child(overlay);
    }
    // Above the settings drawer: the shared delete
    // AlertDialog asks over it (v1 `askDeletePal`
    // from Lifecycle), and the memory delete dialog
    // over whichever surface mounted the editor.
    if let Some(overlay) = pals_ui::overlay(&s.pals_ui, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_memory::delete_overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = pals_receipts::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = whats_new::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = image_viewer::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(overlay) = network_intro::overlay(s, t) {
        root = root.child(overlay);
    }
    if let Some(notice) = notice_pill(s, t) {
        root = root.child(notice);
    }
    if let Some(toasts) = toast_stack(s, t) {
        root = root.child(toasts);
    }
    if shield_card(s) == Some(true)
        && let Some(shield) = shield(s, t)
    {
        root = root.child(shield);
    }
    if let Some(menu) = edit_menu::overlay(s, t) {
        root = root.child(menu);
    }
    root
}

/// Starts the daemon client once at startup. Headless snap runs
/// never dial kokod: seeded scenes stay deterministic.
fn setup(s: &mut State, waker: rune::Waker) {
    if rune::is_headless() || s.client.is_some() {
        return;
    }
    // Live runs never paint the seeded fixture projects:
    // Alpha/Beta/Gamma are parity-scene data, and showing
    // them pre-connect (or forever, when kokod is down) is
    // fake data in the real app. Lists replace the empty
    // state when the daemon answers.
    s.projects.clear();
    s.recents.clear();
    s.selected = 0;
    s.transcript.clear();
    // Local notification prefs (quiet hours etc.) load
    // live only; seeded scenes keep the defaults.
    s.settings.notify = features::NotifyPrefs::load();
    // Device-local switches (device-prefs.json) load
    // live only; seeded scenes keep the v1 defaults.
    s.settings.load_device_prefs();
    // Appearance choice (appearance.json) loads live only
    // and resolves the launch mode; seeded scenes keep
    // their seeded mode (v1 settings/appearance.ts).
    s.mode = s.settings.load_appearance();
    // Dismissed suggested schedules load live only;
    // seeded scenes offer all three templates.
    s.settings.load_suggestions();
    // Active color themes (theme-studio.json) load live
    // only; seeded scenes keep the default Koko theme.
    s.settings.theme_studio = theme::ThemeState::load();
    s.settings.backgrounds = background::BackgroundState::load();
    // Usage fill/tab prefs load live only; seeded scenes
    // keep remaining + Usage tab.
    s.features.load_usage_prefs();
    // Persisted active space (space-prefs.json) loads
    // live only; seeded scenes keep no active space. It
    // scopes already while spaces.list is in flight (v1).
    s.rest.load_active_space();
    // Persisted project order + sidebar filter
    // (sidebar-prefs.json) load live only; seeded
    // scenes keep daemon/seed order, no filter.
    s.projects_ui.load_prefs();
    // "Name your machines" dismissal (machine-names-hint.json)
    // loads live only; seeded scenes never paint the hint.
    s.rest.load_names_hint();
    // Persisted update run (machine-updates.json) loads
    // live only; seeded scenes keep no run.
    s.rest.load_update_run();
    // Agent toasts: nothing predating this window announces.
    s.toasts.started_unix = daemon::now_unix();
    s.settings.load_question_drafts();
    // Prompt stash (composer-stashes.json) loads
    // live only; seeded scenes keep an empty stash.
    // Ids continue past the loaded entries/chips.
    s.stashes = stash::StashStore::load();
    // An unreadable stash file was moved aside
    // (or left untouched); tell the person once
    // where it went (v1 takeStateFileNotice).
    if let Some(notice) = s.stashes.take_notice() {
        s.rest.notice = Some(notice);
    }
    s.next_stash_key = s.stashes.next_key();
    s.next_quote_key = s.next_quote_key.max(s.stashes.max_quote_key() + 1);
    // Staged quote chips ride their thread's
    // draft across restarts (v1 drafts.ts);
    // ids continue past the restored chips.
    let persisted = quote::load_persisted();
    s.quotes_blocked = persisted.blocked;
    if let Some(notice) = persisted.notice {
        s.rest.notice = Some(notice);
    }
    s.next_quote_key = s.next_quote_key.max(
        persisted
            .quotes
            .iter()
            .map(|quote| quote.id + 1)
            .max()
            .unwrap_or(1),
    );
    s.quotes_saved = quote::quotes_json(&persisted.quotes).to_string();
    s.quotes = persisted.quotes;
    // Stored composer drafts (v1 drafts.ts)
    // load live only; thread rows and the free
    // draft pick them up as lists land.
    let stored = drafts::load_persisted();
    s.drafts_blocked = stored.blocked;
    if let Some(notice) = stored.notice {
        s.rest.notice = Some(notice);
    }
    s.free_draft = drafts::text_for(&stored.drafts, drafts::FREE_KEY)
        .unwrap_or_default()
        .to_owned();
    s.drafts_saved = drafts::drafts_json(&stored.drafts).to_string();
    s.stored_drafts = stored.drafts;
    s.features.follow.load();
    // What's new: first-install marker before
    // connecting, launch decision armed (v1
    // recordFirstInstall + WhatsNewSurface).
    whats_new::record_first_install(&mut s.whats_new);
    s.whats_new.arm();
    // Network intro: launch decision armed (v1
    // NetworkIntroSurface); the answer persists beside
    // the other device prefs.
    s.network_intro.arm(bundle::app_root());
    // Crash offer: consume the previous run's crash
    // file exactly once and offer the redacted report
    // (v1 offerCrashReport; live runs only, setup is
    // never headless).
    if let Some(draft) =
        report_dialog::offer_draft(&bundle::app_root(), whats_new::APP_VERSION, None)
    {
        s.features.open_crash(draft);
    }
    s.client = Some(daemon::start(waker));
}

/// Drains daemon-client events into state before each frame;
/// drives the 400ms spinner delay + rotation while a connect
/// or reconnect attempt is in flight.
/// Dock context from the selection: (thread, project, name).
/// Free chats and the new-chat surface have no project: the
/// Notes pane reads Global, project panes show their empty
/// state, thread panes still read by thread id.
fn dock_context(s: &State) -> (String, String, String, String) {
    if s.new_chat {
        return (String::new(), String::new(), "Global".into(), String::new());
    }
    let mut index = 0;
    for project in &s.projects {
        for thread in &project.threads {
            if index == s.selected {
                return (
                    thread.id.clone(),
                    project.id.clone(),
                    project.name.clone(),
                    project.path.clone(),
                );
            }
            index += 1;
        }
    }
    for thread in &s.recents {
        if index == s.selected {
            return (
                thread.id.clone(),
                String::new(),
                "Global".into(),
                String::new(),
            );
        }
        index += 1;
    }
    (String::new(), String::new(), "Global".into(), String::new())
}

/// Enter the new-chat surface, swapping drafts
/// (v1 free draft): the leaving thread/Pal keeps
/// its unsent text, the free draft returns to
/// the composer. A held secret is dropped, never
/// saved as a draft (v1).
pub(crate) fn enter_new_chat(s: &mut State) {
    // A plain new-chat entry is a free chat; the
    // project-scoped entry sets `draft_project` after.
    s.draft_project = None;
    if s.new_chat {
        return;
    }
    let held = !s.secret_queue.is_empty();
    if held {
        s.secret_queue.clear();
        s.secret_form = None;
    }
    let text = std::mem::take(&mut s.draft.text);
    let text = if held { String::new() } else { text };
    if let Some(pal_id) = current_pal(s).map(|pal| pal.id.clone()) {
        if let Some(pal) = s.pals_ui.pals.iter_mut().find(|pal| pal.id == pal_id) {
            pal.draft = text;
        }
    } else if let Some(th) = s.thread_at_mut(s.selected) {
        th.draft = text;
    }
    s.draft = TextEdit::new(std::mem::take(&mut s.free_draft));
    s.secret_seen_draft = s.draft.text.clone();
    s.new_chat = true;
}

/// Leave new chat for the selected thread,
/// swapping drafts back (nav restore): the
/// free draft stashes, the thread's returns.
pub(crate) fn leave_new_chat(s: &mut State) {
    if !s.new_chat {
        return;
    }
    let held = !s.secret_queue.is_empty();
    if held {
        s.secret_queue.clear();
        s.secret_form = None;
    }
    let text = std::mem::take(&mut s.draft.text);
    s.free_draft = if held { String::new() } else { text };
    if let Some(th) = s.thread_at_mut(s.selected) {
        s.draft = TextEdit::new(std::mem::take(&mut th.draft));
    }
    s.secret_seen_draft = s.draft.text.clone();
    s.new_chat = false;
}

/// Sync the stored draft store from the live,
/// per-thread, Pal and free drafts (v1 `keep`
/// per key): visited keys update or forget,
/// unvisited keys (thread not listed yet)
/// survive. A Pal seen first gets its stored
/// draft offered back once.
fn sync_stored_drafts(s: &mut State) {
    // Clearing the draft whole forgets the
    // remembered queued edit with it (v1 #1153):
    // words typed after the clear are a new
    // draft, never the edit.
    if s.features.queued_editing.is_some()
        && !s.new_chat
        && current_pal(s).is_none()
        && s.draft.text.trim().is_empty()
        && s.attachments.is_empty()
        && current_quotes(s).is_empty()
    {
        s.features.queued_editing = None;
        s.rest.notice = Some("Queued edit cleared, the follow-up is unchanged".to_owned());
    }
    let free = if s.new_chat {
        s.draft.text.clone()
    } else {
        s.free_draft.clone()
    };
    drafts::keep(&mut s.stored_drafts, drafts::FREE_KEY, &free, None);
    let pal_open = current_pal(s).map(|pal| pal.id.clone());
    // The live thread's draft carries the edit
    // lock; a non-live thread keeps whatever ref
    // its stored draft already holds, so leaving
    // and returning (or restarting) restores it.
    let live_edit = if s.new_chat || pal_open.is_some() {
        None
    } else {
        s.features.queued_editing.clone()
    };
    let live_key = (!s.new_chat && pal_open.is_none())
        .then(|| s.thread_at(s.selected).map(|th| drafts::thread_key(&th.id)))
        .flatten();
    let mut visited: Vec<(String, String)> = Vec::new();
    for (index, th) in s
        .projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .enumerate()
    {
        if !th.id.is_empty() {
            let live = index == s.selected && !s.new_chat && pal_open.is_none();
            let text = if live {
                s.draft.text.clone()
            } else {
                th.draft.clone()
            };
            visited.push((drafts::thread_key(&th.id), text));
        }
    }
    for (key, text) in visited {
        let edit = if live_key.as_deref() == Some(key.as_str()) {
            live_edit.clone()
        } else {
            drafts::queued_edit_for(&s.stored_drafts, &key)
        };
        drafts::keep(&mut s.stored_drafts, &key, &text, edit.as_ref());
    }
    let pals: Vec<(String, Option<String>, String)> = s
        .pals_ui
        .pals
        .iter()
        .map(|pal| {
            (
                pal.id.clone(),
                pal.canonical_thread_id.clone(),
                pal.draft.clone(),
            )
        })
        .collect();
    for (pal_id, thread_id, held) in pals {
        let Some(thread_id) = thread_id.filter(|id| !id.is_empty()) else {
            continue;
        };
        let key = drafts::thread_key(&thread_id);
        if pal_open.as_deref() == Some(pal_id.as_str()) {
            let text = s.draft.text.clone();
            let edit = drafts::queued_edit_for(&s.stored_drafts, &key);
            drafts::keep(&mut s.stored_drafts, &key, &text, edit.as_ref());
            if !s.draft_pals_seen.contains(&pal_id) {
                s.draft_pals_seen.push(pal_id);
            }
        } else if !s.draft_pals_seen.contains(&pal_id) {
            s.draft_pals_seen.push(pal_id.clone());
            if held.is_empty()
                && let Some(text) = drafts::text_for(&s.stored_drafts, &key).map(str::to_owned)
                && let Some(pal) = s.pals_ui.pals.iter_mut().find(|pal| pal.id == pal_id)
            {
                pal.draft = text;
            }
        } else {
            let edit = drafts::queued_edit_for(&s.stored_drafts, &key);
            drafts::keep(&mut s.stored_drafts, &key, &held, edit.as_ref());
        }
    }
}

/// Persist stored drafts when they changed
/// since the last write: live only, blocked
/// files stay untouched, a held secret never
/// reaches disk, and a failed write is named
/// once per change.
fn persist_drafts(s: &mut State) {
    if s.client.is_none() || s.drafts_blocked {
        return;
    }
    sync_stored_drafts(s);
    if !s.secret_queue.is_empty() {
        return;
    }
    let json = drafts::drafts_json(&s.stored_drafts).to_string();
    if json == s.drafts_saved {
        return;
    }
    s.drafts_saved = json;
    if let Err(reason) = drafts::save_persisted(&s.stored_drafts) {
        s.rest.notice = Some(format!("Drafts could not be saved: {reason}"));
    }
}

/// Persist staged chips when they changed since
/// the last write (stage/remove/comment/send/
/// stash all land here, v1 draft `keep`): live
/// only, blocked files stay untouched, and a
/// failed write is named once per change.
fn persist_quotes(s: &mut State) {
    if s.client.is_none() || s.quotes_blocked {
        return;
    }
    let json = quote::quotes_json(&s.quotes).to_string();
    if json == s.quotes_saved {
        return;
    }
    s.quotes_saved = json;
    if let Err(reason) = quote::save_persisted(&s.quotes) {
        s.rest.notice = Some(format!("Quote chips could not be saved: {reason}"));
    }
}

/// Paste from… landed: insert at the draft selection
/// (v1 `edit(selection.start, selection.end, clip)`),
/// feedback on the notice pill. True when it landed.
fn apply_clipboard_paste(s: &mut State) -> bool {
    let Some(text) = s.rest.clipboard_paste_pending.take() else {
        return false;
    };
    let start = s.draft.anchor.min(s.draft.focus).min(s.draft.text.len());
    let end = s.draft.anchor.max(s.draft.focus).min(s.draft.text.len());
    let start = (0..=start)
        .rev()
        .find(|i| s.draft.text.is_char_boundary(*i))
        .unwrap_or(0);
    let end = (end..=s.draft.text.len())
        .find(|i| s.draft.text.is_char_boundary(*i))
        .unwrap_or(s.draft.text.len());
    s.draft.text.replace_range(start..end, &text);
    s.draft.anchor = start + text.len();
    s.draft.focus = s.draft.anchor;
    s.rest.notice = Some("Pasted text".into());
    true
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "spinner angle in [0, TAU); f32 paint precision is enough"
)]
fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    persist_quotes(s);
    persist_drafts(s);
    if s.client.is_some()
        && let Some(reason) = s.projects_ui.persist_prefs()
    {
        s.rest.notice = Some(reason);
    }
    if apply_clipboard_paste(s) {
        return true;
    }
    // OS-notification clicks (src/notify.rs): a followed
    // pull opens the dock PRs pane (v1 openFollowed).
    let mut clicks_changed = false;
    for id in notify::take_clicks() {
        if let Some(rest) = id.strip_prefix("terminal:") {
            let terminal_id = rest.rsplit_once(':').map_or(rest, |(term, _)| term);
            open_terminal_by_id(s, terminal_id);
            clicks_changed = true;
        } else if let Some(rest) = id.strip_prefix("agent:") {
            // agent:<thread>:<seq>; a click on an older post
            // reports its group, which is the thread id.
            let thread_id = rest.rsplit_once(':').map_or(rest, |(thread, _)| thread);
            open_thread_by_id(s, thread_id);
            clicks_changed = true;
        } else if known_thread(s, &id).is_some() {
            open_thread_by_id(s, &id);
            clicks_changed = true;
        } else if id.starts_with("pull-follow:") {
            s.record_nav();
            s.settings.open = false;
            s.settings.schedules_open = false;
            s.rest.page = rest::Page::Home;
            s.dock.open_links();
            clicks_changed = true;
        }
    }
    // Terminal votes + attention (v1 live/notify):
    // occlusion vote on change, viewing settles the
    // active marker, 1s quiet check, notice delivery.
    {
        let visible = tx.window_visible();
        if visible != s.window_visible {
            s.window_visible = visible;
            sync_terminal_votes(s);
        }
        let viewing = s.rest.terminal_open && s.window_visible && s.window_focused;
        s.rest.term.set_viewing(viewing);
        s.rest.term.set_window_visible(s.window_visible);
        // Embedded login terminal cursor blink (v1
        // Screen interval, same 600 ms).
        if let Some(session) = &mut s.features.login_term
            && session.tick_blink(
                now,
                s.features.login_term_focused,
                s.window_visible,
                s.reduced_motion,
            )
        {
            clicks_changed = true;
        }
        if s.features.login_term.as_ref().is_some_and(|session| {
            session.cursor_blinking(s.features.login_term_focused, s.reduced_motion)
        }) {
            tx.request_poll();
        }
        if s.rest.term.needs_attention_tick() {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
                .unwrap_or_default();
            s.rest.term.tick_attention(now_ms);
            // Exited tabs close themselves 600 ms on
            // (v1 Screen `closing` timer).
            if s.rest.term.tick_exit_closes(now_ms) {
                clicks_changed = true;
            }
            tx.request_poll();
        }
        let before = s.toasts.visible.len();
        deliver_terminal_notices(s);
        if s.toasts.visible.len() != before {
            clicks_changed = true;
            tx.request_poll();
        }
    }
    // Agent toast timers (6s cards, 3s done-quote wait).
    {
        let dt = if s.toast_clock > 0.0 {
            (now - s.toast_clock).clamp(0.0, 1.0)
        } else {
            0.0
        };
        s.toast_clock = now;
        // Gargantua B-roll clock (hero/agents, live only;
        // seeded stills set onboard_still).
        #[expect(clippy::cast_possible_truncation, reason = "frame dt clamped to 1s")]
        if onboarding::tick(s, dt as f32) {
            clicks_changed = true;
            tx.request_poll();
        }
        // What's new launch decision (1200ms beat,
        // never over onboarding) + banner clock.
        #[expect(clippy::cast_possible_truncation, reason = "frame dt clamped to 1s")]
        if s.whats_new
            .tick(now, s.rest.onboard.is_some().into(), dt as f32)
        {
            clicks_changed = true;
            tx.request_poll();
        }
        // Network intro decision (1200ms settle after
        // connect, never over onboarding) + Tailscale
        // re-read while open.
        {
            let status = if s.rest.machines_live {
                network_intro::NetStatus::Enabled(s.rest.network_enabled)
            } else if s.rest.network_unavailable {
                network_intro::NetStatus::Unavailable
            } else {
                network_intro::NetStatus::Unknown
            };
            let running = s
                .rest
                .tailscale_state
                .as_ref()
                .is_some_and(|state| state.running);
            let paused =
                s.rest.network_unavailable || s.rest.network_status_failed || s.rest.machines_busy;
            #[expect(clippy::cast_possible_truncation, reason = "frame dt clamped to 1s")]
            let tick = s.network_intro.tick(
                now,
                (s.conn == daemon::Conn::Connected).into(),
                s.rest.onboard.is_some().into(),
                status,
                running.into(),
                paused.into(),
                dt as f32,
            );
            if tick.refresh {
                s.rest.queue_machine(machines_rpc::MachineAction::Refresh);
            }
            if tick.changed {
                clicks_changed = true;
                tx.request_poll();
            }
        }
        if s.toasts.needs_tick() {
            let before = s.toasts.visible.len();
            for delivery in s.toasts.tick(dt) {
                deliver_agent(s, delivery);
            }
            if s.toasts.visible.len() != before {
                clicks_changed = true;
            }
            tx.request_poll();
        }
    }
    // Dock first: context switches and debounced inputs queue
    // fetches even before the client exists (seeded scenes
    // no-op inside the dock).
    let (thread_id, project_id, project_name, project_path) = dock_context(s);
    let connected = if matches!(s.conn, daemon::Conn::Connected) {
        dock::Link::Online
    } else {
        dock::Link::Offline
    };
    let mut changed = clicks_changed;
    changed |= s.dock.set_context(
        &thread_id,
        &project_id,
        &project_name,
        &project_path,
        connected,
    );
    // Theme terminal palette: OSC 4/10/12 report the
    // derived ANSI palette of a non-default theme.
    {
        let variant = if s.mode == Mode::Dark {
            theme::Variant::Dark
        } else {
            theme::Variant::Light
        };
        let def = s.settings.theme_studio.active(variant);
        let pal = syntax_palette::terminal_palette(&def);
        let rgb = |c: u32| {
            (
                u8::try_from(c >> 16 & 0xFF).unwrap_or(0),
                u8::try_from(c >> 8 & 0xFF).unwrap_or(0),
                u8::try_from(c & 0xFF).unwrap_or(0),
            )
        };
        for session in &mut s.rest.term.sessions {
            session.set_theme_palette(
                pal.map(|p| p.ansi.map(rgb)),
                pal.map(|p| rgb(p.foreground)),
                pal.map(|p| rgb(p.cursor)),
            );
        }
    }
    // Live backdrop animation tick (paused unfocused when
    // the config asks, v1 pauseWhenUnfocused).
    {
        let variant = if s.mode == Mode::Dark {
            theme::Variant::Dark
        } else {
            theme::Variant::Light
        };
        let config = s.settings.backgrounds.get(variant);
        if config.kind == background::Kind::Live
            && config.active()
            && (s.window_focused || !config.live_pause_unfocused)
        {
            tx.request_poll();
            changed = true;
        }
    }
    s.dock.autosave = s.settings.autosave;
    s.dock.autosave_delay_ms = s.settings.autosave_delay_ms;
    changed |= s.dock.tick(now);
    if let Some(notice) = s.dock.take_note_notice() {
        s.rest.notice = Some(notice);
        changed = true;
    }
    if s.dock.needs_tick() {
        tx.request_poll();
    }
    // Search surfaces: debounced palette/find fetches queue
    // only with a client (seeded scenes never fetch).
    let live = if s.client.is_some() {
        dock::Link::Online
    } else {
        dock::Link::Offline
    };
    // Pasted-secret catcher: scan the insert, tick
    // the name form's target debounce (queued
    // checks drain with the palette outbox below).
    let secret_before = s.secret_queue.len();
    secret_catch_scan(s);
    if s.secret_queue.len() != secret_before {
        changed = true;
    }
    if secret_catch_tick(s, now) {
        tx.request_poll();
    }
    let find_thread = current_thread_id(s);
    changed |= s.rest.tick(now, live, &find_thread);
    // Settings panes re-read on their cadence (registry
    // once, devices 5s, exposure 10s) while open+connected.
    if s.client.is_some() {
        s.settings
            .tick(now, (s.conn == daemon::Conn::Connected).into());
        if s.settings.open {
            tx.request_poll();
        }
    }
    if s.rest.needs_tick(live) {
        tx.request_poll();
    }
    // Account sheet machines: live network rows (paused
    // members excluded, v1 unified others), else the one
    // local machine. Seeded scenes keep single-local.
    {
        let rows: Vec<features::SheetMachine> = if s.rest.machines_live {
            s.rest
                .machines
                .iter()
                .filter(|m| m.local || !m.paused)
                .map(|m| features::SheetMachine {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    local: m.local,
                    online: m.online,
                    paused: m.paused,
                    state: if m.local {
                        "ready"
                    } else if m.online {
                        "reading"
                    } else {
                        "unreachable"
                    },
                    features: if m.local {
                        s.features.local_features.clone()
                    } else {
                        Vec::new()
                    },
                    scopes: Vec::new(),
                    providers: None,
                    accounts: Vec::new(),
                    accounts_read: false,
                })
                .collect()
        } else {
            vec![features::SheetMachine::local_only(&s.hostname)]
        };
        let same = s.features.account_machines.len() == rows.len()
            && s.features.account_machines.iter().zip(&rows).all(|(a, b)| {
                a.id == b.id && a.name == b.name && a.local == b.local && a.online == b.online
            });
        if !same && !rows.is_empty() {
            // Account reads survive a rename/online flip:
            // offers must not blank while a row re-syncs.
            let mut rows = rows;
            for row in &mut rows {
                if let Some(old) = s
                    .features
                    .account_machines
                    .iter()
                    .find(|old| old.id == row.id)
                {
                    row.accounts.clone_from(&old.accounts);
                    row.accounts_read = old.accounts_read;
                }
            }
            s.features.account_machines = rows;
        }
    }
    // Embedded login terminal: focus it once it appears
    // so keys land in the PTY (v1 TerminalScreen).
    if let Some(session) = &s.features.login_term {
        let id = session.info.id.clone();
        if s.features.login_term_focus_id.as_deref() != Some(id.as_str()) {
            s.features.login_term_focus_id = Some(id);
            tx.focus("account-terminal", false);
        }
    }
    // Account sheet: 1s login poll while live, and the
    // browser page adopt queued (v1 openExternal).
    if s.features.tick_account_sheet(now) {
        tx.request_poll();
    }
    if let Some(url) = s.features.open_url_pending.take() {
        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
            if result.is_err() {
                s.rest.notice =
                    Some("Could not open the sign-in page. Use Open browser again.".to_owned());
            }
        });
    }
    // Report sheet Open on GitHub (v1 openExternal):
    // the sheet closes only once the browser took it.
    if let Some(url) = s.features.report_open_url_pending.take() {
        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
            if result.is_ok() {
                s.features.close_report();
            } else {
                s.rest.notice = Some("Could not open GitHub. Copy the report instead.".to_owned());
            }
        });
    }
    // Machines Get Tailscale (v1 `openUrl(TAILSCALE_DOWNLOAD)`).
    if let Some(url) = s.rest.open_url_pending.take() {
        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
            if result.is_err() {
                s.rest.notice = Some("Could not open the Tailscale download page.".to_owned());
            }
        });
    }
    // Onboarding backdrop Image... (v1 StyleScene
    // `promptForPaths`, "Choose background image"):
    // one file, imported into the background store;
    // dismissed keeps the current backdrop.
    if std::mem::take(&mut s.rest.onboard_backdrop_image_pending) {
        let options = rune::FileDialogOptions {
            title: "Choose background image".into(),
            ..Default::default()
        }
        .filter("Image", &["png", "jpg", "jpeg", "webp", "bmp", "svg"]);
        tx.open_files(options, |s: &mut State, result, _| match result {
            Ok(Some(files)) => {
                if let Some(path) = files.first() {
                    onboarding_style::apply_backdrop_image(s, std::path::Path::new(path));
                }
            }
            Ok(None) => {}
            Err(err) => {
                s.rest.notice = Some(format!(
                    "Couldn't update the backdrop. File picker failed: {err} Change it anytime in Settings \u{203a} Appearance."
                ));
            }
        });
    }
    // Artifact Open in Claude / Share (v1 `openUrl`).
    if let Some(url) = s.dock.open_url_pending.take() {
        let _ = tx.open_url_then(&url, |s: &mut State, result, _| {
            if result.is_err() {
                s.dock.artifacts_notice = Some("Could not open the artifact page.".to_owned());
            }
        });
    }
    // A terminal keystroke search scrolls its match
    // into view (v1 `find` per keystroke); tick owed it.
    if s.rest.take_term_find_reveal(tx) {
        changed = true;
    }
    // A settled search-jump/step target reveals once its
    // turn is loaded (v1 `useFindJump`); while the
    // transcript is still on its way, keep polling.
    if s.rest.find_reveal_pending() {
        if s.rest.reveal_pending_find(&mut s.transcript, tx) {
            changed = true;
        } else if s.transcript.is_empty() {
            tx.request_poll();
        }
    }
    // The below-fold pill's named row scrolls into the
    // sidebar list (v1 `focusRow`).
    if let Some(key) = s.projects_ui.pill_scroll.take() {
        tx.scroll_into_view_in("row-list", key);
        changed = true;
    }
    // A pinned-message jump reveals once its turn is
    // loaded (v1 `requestPinJump`); a loaded transcript
    // without the turn drops it (older-history paging
    // owed, as with find).
    if let Some((thread_id, seq)) = s.pals_detail.pin_jump.clone() {
        if thread_id != s.open_thread {
            s.pals_detail.pin_jump = None;
        } else if transcript::jump_to_seq(tx, &s.transcript, seq) {
            s.pals_detail.pin_jump = None;
            changed = true;
        } else if s.transcript.is_empty() {
            tx.request_poll();
        } else {
            s.pals_detail.pin_jump = None;
        }
    }
    if s.client.is_some() {
        for fetch in s.rest.take_pending() {
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Search(Box::new(fetch.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                s.rest
                    .apply(&fetch, Err("daemon client stopped".to_owned()));
                changed = true;
                break;
            }
        }
    }
    if s.client.is_some() {
        for fetch in s.dock.take_pending() {
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Dock(Box::new(fetch.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                s.dock
                    .apply(&fetch, Err("daemon client stopped".to_owned()));
                changed = true;
                break;
            }
        }
    }
    // Tasks calls queued by the page (create/update/delete/
    // restore/list retry), settled by daemon events.
    if !s.rest.task_outbox.is_empty() {
        let outbox = std::mem::take(&mut s.rest.task_outbox);
        for call in outbox {
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Tasks(Box::new(call.clone())))
                    .is_ok()
            });
            if !sent {
                // No client (or it stopped): settle named,
                // never leave quick-add busy or a row faked.
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                s.rest
                    .apply_task_failed(&call, "daemon client stopped".into());
                changed = true;
            }
        }
    }
    // Repository creates queued by the dialog; group ones
    // stay recorded (repo checklist owed). No client yet:
    // they wait, the optimistic card stands.
    if s.client.is_some() && s.projects_ui.pending_adds.iter().any(|r| !r.group) {
        let queued = std::mem::take(&mut s.projects_ui.pending_adds);
        for req in queued {
            if req.group {
                s.projects_ui.pending_adds.push(req);
                continue;
            }
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::AddProject(Box::new(req.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                projects::settle_add(s, &req, Err("daemon client stopped".to_owned()));
                changed = true;
            }
        }
    }
    // Skill completion: list for the open
    // trigger's context, then drain list/read
    // calls (#857). A stopped client settles
    // named, never a held Send or spinner.
    skill_list_tick(s);
    if !s.skills.outbox.is_empty() {
        let outbox = std::mem::take(&mut s.skills.outbox);
        for call in outbox {
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::SkillText(Box::new(call.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                match call {
                    skill_text::Call::List { .. } => s.skills.loading_key = None,
                    skill_text::Call::Read { name, .. } => {
                        s.skills.inserting = None;
                        s.rest.notice = Some(format!(
                            "Couldn't insert {name} as text: daemon client stopped"
                        ));
                    }
                }
                changed = true;
            }
        }
    }
    let events: Vec<daemon::Event> = match &s.client {
        Some(client) => std::iter::from_fn(|| client.events.try_recv().ok()).collect(),
        None => return changed,
    };
    changed |= !events.is_empty();
    for event in events {
        s.apply(event);
    }
    // Terminal PTY requests queued by the pane (list/create/
    // subscribe/input/resize/close/history).
    if !s.rest.term.outbox.is_empty() {
        let outbox = std::mem::take(&mut s.rest.term.outbox);
        for out in outbox {
            if let Some(client) = &s.client
                && client
                    .commands
                    .send(daemon::Command::Terminal(Box::new(out)))
                    .is_err()
            {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                changed = true;
                break;
            }
        }
    }
    // Pal settings autosave clock (700ms debounce);
    // poll while open so edits, memory timers and the
    // save label stay live even without a client.
    if s.pals_settings.is_some() {
        if let Some(drawer) = &mut s.pals_settings
            && let Some(action) = drawer.tick(now)
        {
            s.pals_ui.queue(action);
        }
        tx.request_poll();
    }
    // Pal hero starter: send it into the canonical
    // thread (v1 `threads.send`), welcome clears.
    if let Some(prompt) = s.pals_ui.starter.take() {
        s.pals_ui.welcome = None;
        s.draft = TextEdit::new(&prompt);
        send(s);
        changed = true;
    }
    // Pal detail pane: live reads while it is up (v1
    // mounts: children stale-read, channels feed,
    // memory lists, computer.status), press actions,
    // and the children outbox drain.
    {
        let live = s.client.is_some() && s.conn == daemon::Conn::Connected;
        if live
            && s.dock.open
            && let Some(pal) = current_pal(s).cloned()
            && s.pals_detail
                .ensure(&mut s.pals_ui, &mut s.settings, &pal, now)
        {
            changed = true;
        }
        if let Some(action) = s.pals_detail.action.take() {
            pals_detail_action(s, action);
            changed = true;
        }
        if !s.pals_detail.children_outbox.is_empty() {
            let outbox = std::mem::take(&mut s.pals_detail.children_outbox);
            for parent_id in outbox {
                let sent = live
                    && s.client.as_ref().is_some_and(|client| {
                        client
                            .commands
                            .send(daemon::Command::PalChildren {
                                parent_id: parent_id.clone(),
                            })
                            .is_ok()
                    });
                if !sent {
                    s.pals_detail
                        .apply_children(&parent_id, Err("Not connected to kokod.".to_owned()));
                    changed = true;
                }
            }
        }
    }
    // Pals shell: consume the press intent (seeded /
    // offline presses refuse named), then drain queued
    // pals.* calls. Offline reads drop (connect
    // re-reads); an offline open settles named.
    {
        let live = s.client.is_some() && s.conn == daemon::Conn::Connected;
        let link = if live {
            dock::Link::Online
        } else {
            dock::Link::Offline
        };
        // Machines feed -> transfer facts + remote Pals
        // feed (v1 `useRemotePalsFeed`): a newly online
        // member's `pals.list` queues here.
        if live && s.rest.machines_live {
            let machines: Vec<(String, String, bool, bool)> = s
                .rest
                .machines
                .iter()
                .map(|machine| {
                    (
                        machine.id.clone(),
                        machine.name.clone(),
                        machine.online,
                        machine.local,
                    )
                })
                .collect();
            s.pals_ui.sync_computers(&machines);
        }
        if let Some(effect) = s.pals_ui.take_intent(link) {
            pals_effect(s, effect, Some(tx));
            changed = true;
        }
        // Pal desk: read the open Pal's children when
        // the cached copy is stale (v1 useChildThreads),
        // and keep polling for the 1.4s pill pulse
        // while a task is active.
        if live && let Some(parent) = current_pal(s).and_then(|pal| pal.canonical_thread_id.clone())
        {
            if s.pals_ui.desk_want(&parent, now) {
                let sent = s.client.as_ref().is_some_and(|client| {
                    client
                        .commands
                        .send(daemon::Command::PalDesk {
                            parent_thread_id: parent.clone(),
                        })
                        .is_ok()
                });
                if !sent {
                    s.pals_ui.desk_in_flight = false;
                    s.client = None;
                    s.conn = daemon::Conn::Unavailable {
                        reason: "daemon client stopped".to_owned(),
                    };
                    changed = true;
                }
            }
            if !s.pals_ui.desk_active(&parent).is_empty() {
                if now - s.pals_ui.desk_pulse_at >= 1.4 {
                    s.pals_ui.desk_pulse_at = now;
                    s.pals_ui.desk_pulse_on = !s.pals_ui.desk_pulse_on;
                    changed = true;
                }
                tx.request_poll();
            }
        }
        if !s.pals_ui.outbox.is_empty() {
            let outbox = std::mem::take(&mut s.pals_ui.outbox);
            for action in outbox {
                if !live {
                    if action.is_mutation() {
                        pals_settle(
                            s,
                            &action,
                            Err("Not connected to kokod — change not sent.".to_owned()),
                        );
                    }
                    changed = true;
                    continue;
                }
                let sent = s.client.as_ref().is_some_and(|client| {
                    client
                        .commands
                        .send(daemon::Command::Pals(Box::new(action.clone())))
                        .is_ok()
                });
                if !sent {
                    s.client = None;
                    s.conn = daemon::Conn::Unavailable {
                        reason: "daemon client stopped".to_owned(),
                    };
                    pals_settle(s, &action, Err("daemon client stopped".to_owned()));
                    changed = true;
                    break;
                }
            }
        }
        // Other computers' queued pals.* calls (relay).
        if !s.pals_ui.remote_outbox.is_empty() {
            let outbox = std::mem::take(&mut s.pals_ui.remote_outbox);
            for (machine_id, action) in outbox {
                if !live {
                    if action.is_mutation()
                        && let Some(effect) = s.pals_ui.apply_remote(
                            &machine_id,
                            &action,
                            Err("Not connected to kokod — change not sent.".to_owned()),
                        )
                    {
                        pals_effect(s, effect, None);
                    }
                    changed = true;
                    continue;
                }
                let sent = s.client.as_ref().is_some_and(|client| {
                    client
                        .commands
                        .send(daemon::Command::PalsRemote {
                            machine_id: machine_id.clone(),
                            action: Box::new(action.clone()),
                        })
                        .is_ok()
                });
                if !sent {
                    s.client = None;
                    s.conn = daemon::Conn::Unavailable {
                        reason: "daemon client stopped".to_owned(),
                    };
                    if let Some(effect) = s.pals_ui.apply_remote(
                        &machine_id,
                        &action,
                        Err("daemon client stopped".to_owned()),
                    ) {
                        pals_effect(s, effect, None);
                    }
                    changed = true;
                    break;
                }
            }
        }
        // Export answered: the save panel (v1
        // `saveAppFile`). Dismissed keeps the dialog;
        // saved closes it with the toast.
        if let Some(save) = s.pals_ui.transfer.pending_save.take() {
            let options = rune::FileDialogOptions {
                title: "Export Pal".into(),
                file_name: Some(save.file_name.clone()),
                ..Default::default()
            }
            .filter("Pal package", &["kokopal"]);
            tx.save_file(options, move |s: &mut State, result, _| match result {
                Ok(Some(path)) => match std::fs::write(&path, &save.package) {
                    Ok(()) => {
                        s.pals_ui.transfer.dialog = None;
                        let mut words = format!("Exported {}", save.pal_name);
                        if let Some(gap) = &save.gap_line {
                            words = format!("{words}. {gap}");
                        }
                        s.rest.notice = Some(words);
                    }
                    Err(err) => {
                        if let Some(pals_transfer::Dialog::Export { busy, error, .. }) =
                            &mut s.pals_ui.transfer.dialog
                        {
                            *busy = false;
                            *error = Some(format!("Could not save the Pal package: {err}"));
                        }
                    }
                },
                Ok(None) => {
                    if let Some(pals_transfer::Dialog::Export { busy, .. }) =
                        &mut s.pals_ui.transfer.dialog
                    {
                        *busy = false;
                    }
                }
                Err(err) => {
                    if let Some(pals_transfer::Dialog::Export { busy, error, .. }) =
                        &mut s.pals_ui.transfer.dialog
                    {
                        *busy = false;
                        *error = Some(format!("File picker failed: {err}"));
                    }
                }
            });
            changed = true;
        }
    }
    // R4 daemon writes queued by controls (settings doc,
    // approval answers, schedule toggles).
    if !s.settings.outbox.is_empty() {
        let outbox = std::mem::take(&mut s.settings.outbox);
        for out in outbox {
            let command = match out {
                settings::Out::SettingsDoc => match (&s.settings.doc, &s.settings.base_doc) {
                    (Some(doc), Some(base)) => Some(daemon::Command::UpdateSettings {
                        settings: doc.clone(),
                        base: base.clone(),
                    }),
                    _ => None,
                },
                settings::Out::Respond { id, decision } => {
                    Some(daemon::Command::RespondApproval { id, decision })
                }
                settings::Out::Interrupt { thread_id } => {
                    // Cancel turn settles through the same
                    // InterruptSettled arm as silence Stop.
                    if s.client.is_some() && thread_id == current_thread_id(s) {
                        s.stopping = true;
                    }
                    Some(daemon::Command::Interrupt { thread_id })
                }
                settings::Out::ScheduleEnabled { id, enabled } => {
                    Some(daemon::Command::SetScheduleEnabled { id, enabled })
                }
                settings::Out::FactoryReset => {
                    // Stop daemon, respawn with the reset
                    // marker, quit (bundle thread; failure
                    // settles back into the dialog).
                    if bundle::claim_reset() {
                        std::thread::spawn(|| match bundle::factory_reset() {
                            Ok(()) => std::process::exit(0),
                            Err(reason) => bundle::fail_reset(reason),
                        });
                    }
                    None
                }
                settings::Out::Call(call) => {
                    if s.conn != daemon::Conn::Connected {
                        // Offline: mutations settle named,
                        // reads drop (next open re-reads).
                        if call.is_mutation() {
                            s.settings.apply_call(
                                &call,
                                Err("Not connected to kokod — change not sent.".to_owned()),
                            );
                        } else if matches!(call, settings::Call::Registry) {
                            s.settings.registry_requested = false;
                        }
                        None
                    } else {
                        Some(daemon::Command::SettingsCall(Box::new(call)))
                    }
                }
            };
            if let Some(command) = command
                && let Some(client) = &s.client
                && client.commands.send(command).is_err()
            {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                changed = true;
                break;
            }
        }
        if s.settings.doc.is_some() {
            s.settings.base_doc = s.settings.doc.clone();
        }
    }
    // Lane-C features: the open thread's goal loads once
    // per thread (chip + editor seed), the usage page
    // fetches on entry/selection change, and queued calls
    // drain. Offline settles named, never faked.
    if s.conn == daemon::Conn::Connected {
        let tid = current_thread_id(s);
        if !tid.is_empty()
            && s.features.goal_thread != tid
            && !s
                .features
                .outbox
                .iter()
                .any(|c| matches!(c, features::Call::GoalGet { thread_id } if *thread_id == tid))
        {
            s.features.goal_thread.clone_from(&tid);
            s.features.goal = None;
            s.features.goal_loaded = false;
            s.features
                .outbox
                .push(features::Call::GoalGet { thread_id: tid });
        }
        let tid = current_thread_id(s);
        if !tid.is_empty()
            && (s.features.queued_thread != tid || !s.features.queue_requested)
            && !s
                .features
                .outbox
                .iter()
                .any(|c| matches!(c, features::Call::QueueList { thread_id } if *thread_id == tid))
        {
            if s.features.queued_thread != tid {
                s.features.queued.clear();
                s.features.queued_hold = None;
                s.features.tray_open = None;
                // A remembered queued edit restores
                // with its draft (v1 #1153): banner
                // and save-in-place return before the
                // queue loads; the list settle then
                // validates gone/changed.
                s.features.queued_editing =
                    drafts::queued_edit_for(&s.stored_drafts, &drafts::thread_key(&tid));
            }
            s.features.queued_thread.clone_from(&tid);
            s.features.queue_requested = true;
            s.features
                .outbox
                .push(features::Call::QueueList { thread_id: tid });
        }
        // Rail rings read the same limits (v1 askLimits at
        // startup + on usage.limits.changed), so the fetch
        // is not gated on the Usage page being open.
        if !s.features.limits_requested && !s.features.limits_loading {
            s.features.limits_requested = true;
            s.features.limits_loading = true;
            s.features.outbox.push(s.features.limits_call(false));
        } else if s.rest.page == rest::Page::Usage
            && !s.features.limits_tab
            && !s.features.usage_requested
        {
            s.features.usage_requested = true;
            s.features.usage_loading = true;
            let now = daemon::now_unix();
            s.features.usage_now = now;
            let since = features::usage_since(now, s.features.usage_period);
            s.features.outbox.push(features::Call::Usage {
                period: s.features.usage_period,
                group: s.features.usage_group,
                since: since.clone(),
                timeline: false,
            });
            // Activity chart series (v1 second call); the
            // day group already is the timeline.
            if s.features.usage_period == 0 || s.features.usage_group != 3 {
                s.features.outbox.push(features::Call::Usage {
                    period: s.features.usage_period,
                    group: s.features.usage_group,
                    since: since.clone(),
                    timeline: true,
                });
            }
            // Profile (v1 UsageProfile): project + model
            // breakdowns for the period, day_hour over
            // the last 26 local weeks for the calendar.
            for group_by in ["project", "model"] {
                s.features.outbox.push(features::Call::UsageProfile {
                    group_by,
                    since: since.clone(),
                    offset_minutes: None,
                });
            }
            let calendar_since = features::usage_hours_since(now, 25, |secs| {
                rune::LocalTime::at(secs.saturating_mul(1000)).offset
            });
            s.features.outbox.push(features::Call::UsageProfile {
                group_by: "day_hour",
                since: Some(calendar_since),
                offset_minutes: Some(
                    i64::from(rune::LocalTime::at(now.saturating_mul(1000)).offset) / 60,
                ),
            });
        }
        // Active hours (v1): mounts with breakdown rows;
        // the cached window re-asks only when its since
        // moves (week nav past the cache, Refresh).
        if s.rest.page == rest::Page::Usage
            && !s.features.limits_tab
            && s.features
                .usage
                .as_ref()
                .is_some_and(|summary| !summary.rows.is_empty())
        {
            let now = daemon::now_unix();
            let since = features::usage_hours_since(now, s.features.usage_hours_oldest, |secs| {
                rune::LocalTime::at(secs.saturating_mul(1000)).offset
            });
            if s.features.usage_hours_requested.as_deref() != Some(since.as_str()) {
                s.features.usage_hours_requested = Some(since.clone());
                let offset_minutes =
                    i64::from(rune::LocalTime::at(now.saturating_mul(1000)).offset) / 60;
                s.features.outbox.push(features::Call::UsageHours {
                    since,
                    offset_minutes,
                });
            }
        }
    }
    // Pull-follow poller (v1 follow.ts): due records read
    // `github.pr.detail` through the feature lane; quiet
    // hours park the reads themselves. Local hour from
    // Rune's OS time zone.
    if s.client.is_some() && !s.features.follow.records.is_empty() {
        let now_unix = daemon::now_unix();
        let local = rune::LocalTime::at(now_unix.saturating_mul(1000));
        let prefs = s.settings.notify.clone();
        let due = s.features.follow.due_now(
            &prefs,
            now_unix,
            (
                u8::try_from(local.hour).unwrap_or(0),
                u8::try_from(local.minute).unwrap_or(0),
                u8::try_from(local.second).unwrap_or(0),
            ),
            if s.conn == daemon::Conn::Connected {
                dock::Link::Online
            } else {
                dock::Link::Offline
            },
        );
        for record in due {
            s.features.outbox.push(features::Call::PullDetail {
                target: record.target,
            });
        }
        tx.request_poll();
    }
    s.settings.sync_request_custom();
    changed |= s.sessions.tick(now);
    if s.sessions.search_pending() {
        // Keep polling so the 180ms search debounce lands.
        tx.request_poll();
    }
    if !s.sessions.outbox.is_empty() {
        let outbox = std::mem::take(&mut s.sessions.outbox);
        for call in outbox {
            if s.conn != daemon::Conn::Connected {
                let projects: Vec<(String, String)> = s
                    .projects
                    .iter()
                    .map(|project| (project.name.clone(), project.path.clone()))
                    .collect();
                s.sessions.apply(
                    &call,
                    Err("Not connected to kokod — change not sent.".to_owned()),
                    &projects,
                );
                changed = true;
                continue;
            }
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Sessions(Box::new(call.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                let projects: Vec<(String, String)> = s
                    .projects
                    .iter()
                    .map(|project| (project.name.clone(), project.path.clone()))
                    .collect();
                s.sessions
                    .apply(&call, Err("daemon client stopped".to_owned()), &projects);
                changed = true;
            }
        }
    }
    if !s.features.outbox.is_empty() {
        let outbox = std::mem::take(&mut s.features.outbox);
        for call in outbox {
            if s.conn != daemon::Conn::Connected {
                let mut prefs = s.settings.notify.clone();
                prefs.master = s.settings.notifications;
                if let Some(announce) = s.features.apply(
                    &call,
                    Err("Not connected to kokod — change not sent.".to_owned()),
                    &prefs,
                ) {
                    announce_notice(s, announce);
                }
                changed = true;
                continue;
            }
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Feature(Box::new(call.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                let mut prefs = s.settings.notify.clone();
                prefs.master = s.settings.notifications;
                if let Some(announce) =
                    s.features
                        .apply(&call, Err("daemon client stopped".to_owned()), &prefs)
                {
                    announce_notice(s, announce);
                }
                changed = true;
            }
        }
    }
    // Export Save fetches (v1 ExportThread): offline /
    // stopped settles as the save toast, dialog ready
    // again; never a faked archive.
    if !s.features.export_fetch_outbox.is_empty() {
        let outbox = std::mem::take(&mut s.features.export_fetch_outbox);
        for fetch in outbox {
            let refused = if s.conn != daemon::Conn::Connected {
                Some("Not connected to kokod — change not sent.".to_owned())
            } else {
                let sent = s.client.as_ref().is_some_and(|client| {
                    client
                        .commands
                        .send(daemon::Command::ExportFetch(Box::new(fetch.clone())))
                        .is_ok()
                });
                if sent {
                    None
                } else {
                    s.client = None;
                    s.conn = daemon::Conn::Unavailable {
                        reason: "daemon client stopped".to_owned(),
                    };
                    Some("daemon client stopped".to_owned())
                }
            };
            if let Some(reason) = refused
                && let Some(notice) =
                    s.features
                        .apply_export_fetch(&fetch.thread_id, &fetch.export_id, Err(reason))
            {
                s.rest.notice = Some(notice);
            }
            changed = true;
        }
    }
    // Fetched export: the save panel (v1
    // `saveExportFile` choose half). Dismissed keeps
    // the dialog ready; saved closes it; a write /
    // picker failure is the save toast, dialog stands.
    if let Some(save) = s.features.export_pending_save.take() {
        let options = rune::FileDialogOptions {
            title: "Export thread".into(),
            file_name: Some(save.file_name.clone()),
            ..Default::default()
        }
        .filter("ZIP archive", &["zip"]);
        tx.save_file(options, move |s: &mut State, result, _| {
            let settle = |s: &mut State, notice: Option<String>| {
                if let Some(dialog) = &mut s.features.export {
                    dialog.busy = false;
                }
                if let Some(notice) = notice {
                    s.rest.notice = Some(notice);
                }
            };
            match result {
                Ok(Some(path)) => match std::fs::write(&path, &save.bytes) {
                    Ok(()) => s.features.export = None,
                    Err(err) => {
                        settle(s, Some(format!("Unable to save export: write file: {err}")))
                    }
                },
                Ok(None) => settle(s, None),
                Err(err) => settle(
                    s,
                    Some(format!("Unable to save export: File picker failed: {err}")),
                ),
            }
        });
        changed = true;
    }
    // Embedded login-terminal requests (subscribe/input/
    // resize/close), routed to their machine. Offline
    // settles named through the sheet, never faked.
    if !s.features.login_term_outbox.is_empty() {
        let outbox = std::mem::take(&mut s.features.login_term_outbox);
        for (machine, out) in outbox {
            if s.conn != daemon::Conn::Connected {
                s.features.apply_login_terminal(&out.lost());
                changed = true;
                continue;
            }
            let command = match &machine {
                Some(machine_id) => daemon::Command::RemoteTerminal {
                    machine_id: machine_id.clone(),
                    out: Box::new(out.clone()),
                },
                None => daemon::Command::Terminal(Box::new(out.clone())),
            };
            let sent = s
                .client
                .as_ref()
                .is_some_and(|client| client.commands.send(command).is_ok());
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                s.features.apply_login_terminal(&out.lost());
                changed = true;
            }
        }
    }
    // Machines calls queued by the page/dialog. Offline
    // mutations drop unsent and settle named (v1/v2: no busy
    // guard wedged until reconnect); a dropped refresh is
    // silent because the connect fetch re-reads the status.
    if !s.rest.machines_outbox.is_empty() {
        let outbox = std::mem::take(&mut s.rest.machines_outbox);
        for action in outbox {
            if s.conn != daemon::Conn::Connected {
                s.rest.drop_machine_call(&action);
                if action.is_mutation() {
                    s.apply_machines(
                        &action,
                        Err("Not connected to kokod — change not sent.".to_owned()),
                    );
                    changed = true;
                }
                continue;
            }
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Machines(Box::new(action.clone())))
                    .is_ok()
            });
            if !sent {
                s.rest.drop_machine_call(&action);
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                if action.is_mutation() {
                    s.apply_machines(
                        &action,
                        Err("Daemon client stopped — change not sent.".to_owned()),
                    );
                }
                changed = true;
            }
        }
    }
    // Palette-command calls queued by settle/space dialog.
    // Offline mutations settle named (never faked applied);
    // a dropped list refresh is silent (next open re-reads).
    if !s.rest.palette_outbox.is_empty() {
        let outbox = std::mem::take(&mut s.rest.palette_outbox);
        for call in outbox {
            if s.conn != daemon::Conn::Connected {
                // A dropped target check is silent too:
                // v1 with no client never checks and
                // paints no guidance (save stays blocked).
                if matches!(call, rest::PaletteCall::SecretCatchTarget { .. }) {
                    secret_catch_target_dropped(s, &call);
                } else if matches!(call, rest::PaletteCall::SecretStore { .. }) {
                    apply_secret_catch_palette(
                        s,
                        &call,
                        Err("Not connected to kokod — change not sent.".to_owned()),
                    );
                    changed = true;
                } else if !matches!(
                    call,
                    rest::PaletteCall::ListSpaces
                        | rest::PaletteCall::SecretTarget { .. }
                        | rest::PaletteCall::SecretCatchTarget { .. }
                ) {
                    // Roll the optimistic settle/rename back too.
                    if let rest::PaletteCall::Rename {
                        thread_id,
                        previous,
                        ..
                    } = &call
                        && let Some(idx) = rest::flat_thread_index(s, thread_id)
                        && let Some(th) = s.thread_at_mut(idx)
                    {
                        th.title = previous.clone();
                    }
                    if let rest::PaletteCall::Tags {
                        thread_id,
                        previous,
                        ..
                    } = &call
                        && let Some(idx) = rest::flat_thread_index(s, thread_id)
                        && let Some(th) = s.thread_at_mut(idx)
                    {
                        th.tags = previous.clone();
                    }
                    if let rest::PaletteCall::Settle { thread_id } = &call {
                        for th in s
                            .projects
                            .iter_mut()
                            .flat_map(|p| p.threads.iter_mut())
                            .chain(s.recents.iter_mut())
                        {
                            if &th.id == thread_id {
                                th.settled = false;
                            }
                        }
                    }
                    if let rest::PaletteCall::PlaceProject {
                        project_id,
                        previous,
                        ..
                    } = &call
                        && let Some(p) = s.projects.iter_mut().find(|p| &p.id == project_id)
                    {
                        p.space_id = previous.clone();
                    }
                    s.rest.apply_palette(
                        &call,
                        Err("Not connected to kokod — change not sent.".to_owned()),
                    );
                    changed = true;
                }
                continue;
            }
            let sent = s.client.as_ref().is_some_and(|client| {
                client
                    .commands
                    .send(daemon::Command::Palette(Box::new(call.clone())))
                    .is_ok()
            });
            if !sent {
                s.client = None;
                s.conn = daemon::Conn::Unavailable {
                    reason: "daemon client stopped".to_owned(),
                };
                if matches!(call, rest::PaletteCall::SecretCatchTarget { .. }) {
                    secret_catch_target_dropped(s, &call);
                } else if matches!(call, rest::PaletteCall::SecretStore { .. }) {
                    apply_secret_catch_palette(
                        s,
                        &call,
                        Err("Daemon client stopped — change not sent.".to_owned()),
                    );
                } else if !matches!(
                    call,
                    rest::PaletteCall::ListSpaces
                        | rest::PaletteCall::SecretTarget { .. }
                        | rest::PaletteCall::SecretCatchTarget { .. }
                ) {
                    s.rest.apply_palette(
                        &call,
                        Err("Daemon client stopped — change not sent.".to_owned()),
                    );
                }
                changed = true;
            }
        }
    }
    if s.pending_catalog_refresh {
        s.pending_catalog_refresh = false;
        if let Some(client) = &s.client
            && client
                .commands
                .send(daemon::Command::RefreshProviders)
                .is_err()
        {
            s.client = None;
            s.conn = daemon::Conn::Unavailable {
                reason: "daemon client stopped".to_owned(),
            };
            changed = true;
        }
    }
    if let Some(id) = s.pending_open.take()
        && let Some(client) = &s.client
        && client
            .commands
            .send(daemon::Command::OpenThread(id))
            .is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        changed = true;
    }
    // Shield scrim delay (#1549): clicks block at once,
    // the scrim/card paint 300ms into a reconnect.
    if matches!(s.conn, daemon::Conn::Reconnecting { .. }) {
        let since = *s.shield_since.get_or_insert(now);
        let show = now - since >= 0.3;
        if show != s.shield_shown {
            s.shield_shown = show;
            changed = true;
        }
        if !show {
            tx.request_poll();
        }
    } else if s.shield_since.is_some() || s.shield_shown {
        s.shield_since = None;
        s.shield_shown = false;
        changed = true;
    }
    // Live turn header: orbit phase + elapsed/silence tick
    // while the latest turn works (v1 loader second); the
    // Stop guard clears once no turn is live.
    let thread_run = if s
        .thread_at(s.selected)
        .is_some_and(|th| th.status == Status::Running)
    {
        transcript::ThreadRun::Running
    } else {
        transcript::ThreadRun::Settled
    };
    let live_turn = !s.transcript.is_empty()
        && transcript::turn_is_live(&s.transcript, s.transcript.len() - 1, thread_run);
    if live_turn {
        s.orbit_ms = now * 1000.0;
        s.live_epoch_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
            });
        changed = true;
        tx.request_poll();
    } else if s.stopping {
        s.stopping = false;
        changed = true;
    }
    let spinning = matches!(s.conn, daemon::Conn::Connecting)
        || matches!(s.conn, daemon::Conn::Reconnecting { reason: None, .. });
    if spinning {
        let since = *s.connecting_since.get_or_insert(now);
        let show = now - since >= 0.4;
        if show != s.show_spinner {
            s.show_spinner = show;
            changed = true;
        }
        if show {
            // One revolution per 0.9s, from the frame clock.
            s.spinner_angle = ((now / 0.9).fract() * std::f64::consts::TAU) as f32;
            changed = true;
        }
        tx.request_poll();
    } else if s.connecting_since.is_some() {
        s.connecting_since = None;
        s.show_spinner = false;
        changed = true;
    }
    changed
}

/// Alpha rows in a fakedaemon profile order (b482d8f refs):
/// `full` (transcript) vs `composer` (Streaming second).
#[derive(Clone, Copy, PartialEq, Eq)]
enum SeedProfile {
    Full,
    Composer,
}

fn seed_alpha(s: &mut State, profile: SeedProfile) {
    let rows: [(&str, Status); 6] = if profile == SeedProfile::Composer {
        [
            ("Investigate p99 latency", Status::Pinned),
            ("Streaming fixture", Status::Running),
            (
                "Add retry backoff to the payment webhook handler and cover it with tests",
                Status::Idle,
            ),
            ("Fix the flaky checkout test", Status::Idle),
            ("Approval fixture", Status::Pending),
            ("Transcript parity fixture", Status::Idle),
        ]
    } else {
        [
            ("Investigate p99 latency", Status::Pinned),
            (
                "Add retry backoff to the payment webhook handler and cover it with tests",
                Status::Idle,
            ),
            ("Fix the flaky checkout test", Status::Idle),
            ("Approval fixture", Status::Pending),
            ("Streaming fixture", Status::Running),
            ("Transcript parity fixture", Status::Idle),
        ]
    };
    s.projects[0].threads = rows
        .iter()
        .map(|(title, status)| Thread {
            id: String::new(),
            title: (*title).to_owned(),
            status: *status,
            unread: false,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            cwd: String::new(),
            model: String::new(),
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            draft: String::new(),
            worktree_branch: None,
            worktree_path: None,
            updated_at: SEED_UPDATED.to_owned(),
            provider_kind: String::new(),
            interaction: 0,
            problem: None,
            archived: false,
            compare_label: None,
            parent_thread_id: None,
            subagent: false,
            last_seq: 0,
            pinned: false,
            group_members: false,
            tags: Vec::new(),
        })
        .collect();
}

/// Seeded transcript scene: full-profile sidebar, fixture
/// selected, tail framed like the 8e4c057 rich-bottom ref.
fn seed_transcript(s: &mut State, mode: Mode, slice: transcript::Slice) {
    // v1 6b5042c sidebar always carries the Pals
    // section ("No Pals yet" in the refs); every
    // sidebar-bearing scene seeds it so project rows
    // sit on the ref geometry instead of ~54px high.
    // Full-Pals scenes set `pals_ui` after this and
    // keep their cards (only the flags are set here).
    seed_pals_empty(s);
    s.mode = mode;
    seed_alpha(s, SeedProfile::Full);
    s.selected = 5;
    s.conn = daemon::Conn::Connected;
    s.slice = slice;
    s.transcript = match slice {
        transcript::Slice::Tail | transcript::Slice::Dock | transcript::Slice::Palette => {
            transcript::seed_tail()
        }
        transcript::Slice::Top => transcript::seed_top(),
        transcript::Slice::Work | transcript::Slice::Live => transcript::seed_work(),
    };
    if slice == transcript::Slice::Tail
        && let Some(last) = s.transcript.last_mut()
    {
        // 8e4c057 rich-bottom: thread-diff card on the last turn.
        last.edited_card = true;
    }
    s.hover_turn = None;
}

/// Seeded transcript parity scenes (tail/top/work): the
/// 6b5042c rich-bottom refs carry the empty Pals section
/// above Projects; without it every sidebar row sits a
/// section-height above the ref (same fixture gap the
/// projects/find/terminal scenes already seed past).
/// Dock/palette backgrounds keep their own lanes' seeding.
fn seed_transcript_ref(s: &mut State, mode: Mode, slice: transcript::Slice) {
    seed_pals_empty(s);
    seed_transcript(s, mode, slice);
}

/// Seeded composer scene: typed draft, two attachment chips,
/// Codex model + Low effort chips (v1 reference defaults).
fn seed_composer(s: &mut State, mode: Mode) {
    // 6b5042c sidebar carries the empty Pals section.
    seed_pals_empty(s);
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.draft = TextEdit::new("Fix the flaky checkout test and add a regression case");
    s.attachments = vec![
        Attachment {
            key: 1,
            name: "checkout.png".to_owned(),
            image: true,
            state: AttachState::Ready {
                asset_id: "seed-checkout".to_owned(),
                media_type: "image/png".to_owned(),
                size: 0,
            },
            borrowed: false,
        },
        Attachment {
            key: 2,
            name: "notes.md".to_owned(),
            image: false,
            state: AttachState::Ready {
                asset_id: "seed-notes".to_owned(),
                media_type: "text/markdown".to_owned(),
                size: 0,
            },
            borrowed: false,
        },
    ];
    s.agent = 0;
    s.model = Some("GPT-6.1-Sol".to_owned());
    s.model_id = Some("GPT-6.1-Sol".to_owned());
    s.effort = Some("low".to_owned());
}

/// Seeded draft scene: new-chat Free chat scope, composer
/// profile sidebar, stored Codex/GPT-6.1-Sol/Low choices
/// (b482d8f draft refs). No thread selected.
fn seed_draft(s: &mut State, mode: Mode) {
    // 6b5042c draft/model-picker refs carry the empty
    // Pals section above Projects.
    seed_pals_empty(s);
    s.mode = mode;
    seed_alpha(s, SeedProfile::Composer);
    s.selected = usize::MAX;
    s.conn = daemon::Conn::Connected;
    s.new_chat = true;
    s.agent = 0;
    s.model = Some("GPT-6.1-Sol".to_owned());
    s.model_id = Some("GPT-6.1-Sol".to_owned());
    s.effort = Some("low".to_owned());
}

/// Seeded picker scene: draft state, popover open on Codex
/// (b482d8f model-picker refs).
fn seed_picker(s: &mut State, mode: Mode) {
    // 6b5042c model-picker refs carry the empty Pals
    // section above Projects, like find/palette.
    seed_pals_empty(s);
    seed_draft(s, mode);
    // 04b022b model-picker refs carry the composer-draft
    // sidebar order (Streaming second), like the draft
    // refs; the 62b5248 full-profile override is stale.
    s.picker_agent = 0;
    s.picker_open = true;
}

/// Seeded dock scene: transcript fixture thread with the dock
/// open on one pane (b482d8f dock refs, docs/refs-dock-b482d8f.md).
fn seed_dock(s: &mut State, mode: Mode, scene: &'static str) {
    seed_transcript(s, mode, transcript::Slice::Tail);
    s.slice = transcript::Slice::Dock;
    if let Some(last) = s.transcript.last_mut() {
        last.edited_card = true;
    }
    *s.dock = dock::Dock::seeded(scene);
}

/// Seeded add-project menu scene: the two-row menu over
/// the Transcript parity fixture background (r5 ref:
/// bottom-anchored tail, previous card rows 1..4).
/// v1 6b5042c sidebar always carries the Pals section
/// ("No Pals yet" in the refs); sidebar-bearing scenes
/// (projects, find, terminal, transcript, composer,
/// palette, picker) seed it so their rows sit on the
/// ref geometry.
fn seed_pals_empty(s: &mut State) {
    s.pals_ui.supported = Some(true);
    s.pals_ui.groups_supported = Some(true);
}

fn seed_add_menu(s: &mut State, mode: Mode) {
    seed_pals_empty(s);
    seed_transcript(s, mode, transcript::Slice::Tail);
    s.slice = transcript::Slice::Palette;
    if let Some(last) = s.transcript.last_mut() {
        last.edited_card = true;
    }
    s.projects_ui.menu = projects::Menu::Add;
}

/// Seeded R3 scenes: 0 filter menu (Pinned), 1 Activity view,
/// 2 search palette, 3 create dialog with a typed folder path.
fn seed_projects(s: &mut State, mode: Mode, which: u8) {
    seed_pals_empty(s);
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    match which {
        0 => {
            s.projects_ui.filter = projects::Filter::Pinned;
            s.projects_ui.menu = projects::Menu::Filter;
        }
        1 => {
            s.projects_ui.view = projects::View::Activity;
            // Only the marker rows below carry a stamp;
            // the rest keep the blank relative label this
            // scene has always painted.
            for th in s
                .projects
                .iter_mut()
                .flat_map(|p| &mut p.threads)
                .chain(&mut s.recents)
            {
                th.updated_at.clear();
            }
            // Marker seed (fc51519): an unsent draft and a
            // worktree thread, timestamps old enough that
            // the relative label is a stable short date.
            if let Some(th) = s.projects[0].threads.get_mut(1) {
                th.draft = "Also cover the retry budget".to_owned();
                th.updated_at = "2026-11-02T09:00:00Z".to_owned();
            }
            if let Some(th) = s.projects[1].threads.first_mut() {
                th.worktree_branch = Some("koko/offline-queue".to_owned());
                th.updated_at = "2026-11-01T09:00:00Z".to_owned();
            }
            if let Some(th) = s.recents.first_mut() {
                th.draft = "Notes for tomorrow".to_owned();
                th.worktree_branch = Some("koko/spike".to_owned());
                th.updated_at = "2026-10-30T09:00:00Z".to_owned();
            }
        }
        2 => s.projects_ui.search_open = true,
        _ => {
            s.projects_ui.create = Some(projects::Create {
                group: false,
                path: TextEdit::new("/home/grope/delta-api"),
                name: TextEdit::default(),
            });
        }
    }
}

/// Seeded settings scene: one pane, connected seed.
fn seed_settings(s: &mut State, mode: Mode) {
    seed_settings_tab(s, mode, 0);
}

fn seed_settings_tab(s: &mut State, mode: Mode, tab: usize) {
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.settings.open = true;
    s.settings.tab = tab;
    s.settings.theme = 2; // System, v1 default
    if tab == settings::AGENTS_TAB {
        // 8e4c057 settings-agents ref shape (fakedaemon
        // seed): eight installed agents, no version/path,
        // settings doc without disabled_providers (no
        // switches), empty registry ("More agents" card).
        s.catalog = seed_catalog();
        s.settings.seed_agents();
        s.settings.disabled_providers = None;
        s.settings.registry = Some(Vec::new());
    }
    if tab == settings::TOOLS_TAB {
        s.settings.seed_tools();
    }
    if tab == settings::DEVICES_TAB {
        // Paired-devices seed: machines for the reach
        // strip + device rows.
        s.rest.seed_scene();
        s.settings.seed_devices();
    }
}

/// Seeded `providers.list` catalog for the providers
/// scene: the 8e4c057 fakedaemon catalog verbatim — eight
/// available agents, no version/binary_path fields (so no
/// version text, no path chevron, refresh except Cursor).
fn seed_catalog() -> Vec<daemon::ProviderRow> {
    let row = |kind: &str, name: &str| daemon::ProviderRow {
        kind: kind.to_owned(),
        display_name: name.to_owned(),
        available: true,
        unavailable_reason: None,
        version: None,
        binary_path: None,
        supported_efforts: Vec::new(),
        models: Vec::new(),
        instances: vec!["default".to_owned()],
    };
    vec![
        row("codex", "Codex"),
        row("claude-code", "Claude Code"),
        row("opencode", "OpenCode"),
        row("pi", "pi"),
        row("omp", "Oh My Pi"),
        row("cursor", "Cursor"),
        row("antigravity", "Antigravity"),
        row("grok-build", "Grok Build"),
    ]
}

/// Seeded schedules scene: rail page, seeded list.
fn seed_schedules(s: &mut State, mode: Mode) {
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.settings.schedules_open = true;
}

/// Seeded R4 rest scenes (src/rest.rs): 0 palette, 1 find,
/// 2 onboarding hero, 3 onboarding agents, 4 machines,
/// 5 terminal, 6 tasks, 7 tasks board, 8 confirm dialog,
/// 9 inline rename. Seeded data only.
fn seed_rest(s: &mut State, mode: Mode, which: u8) {
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.rest.seed_scene();
    match which {
        0 => {
            // Palette ref background: Transcript parity
            // fixture selected, bottom-anchored tail with
            // the edited-files card (Palette slice framing;
            // the dock itself stays shut). The 6b5042c ref
            // sidebar carries the empty Pals section above
            // Projects (same fixture gap find had in r39).
            seed_pals_empty(s);
            seed_transcript(s, mode, transcript::Slice::Tail);
            s.rest.seed_scene();
            s.slice = transcript::Slice::Palette;
            if let Some(last) = s.transcript.last_mut() {
                last.edited_card = true;
            }
            s.rest.palette_open = true;
        }
        1 => {
            // Find ref background: same bottom-anchored
            // tail as the palette/projects refs (previous
            // card rows 1..4, then the last turn whole).
            // The 6b5042c ref sidebar carries the empty
            // Pals section above Projects (r36: its absence
            // was the whole -2.24 whole-frame drop).
            seed_pals_empty(s);
            seed_transcript(s, mode, transcript::Slice::Tail);
            s.rest.seed_scene();
            s.slice = transcript::Slice::Palette;
            if let Some(last) = s.transcript.last_mut() {
                last.edited_card = true;
            }
            s.rest.find_open = true;
            s.rest.find_query = TextEdit::new("compare-and-swap");
            s.rest.seed_find();
        }
        2 => {
            // Reduced-motion still, as the 04b022b refs paint.
            s.rest.onboard = Some(0);
            s.rest.onboard_still = true;
        }
        3 => {
            s.rest.onboard = Some(1);
            s.rest.onboard_still = true;
            s.rest.onboard_visited[0] = true;
        }
        10 => {
            s.rest.onboard = Some(2);
            s.rest.onboard_still = true;
            s.rest.onboard_visited = [true, true, false, false, false];
        }
        11 => {
            s.rest.onboard = Some(3);
            s.rest.onboard_still = true;
            s.rest.onboard_visited = [true, true, true, false, false];
        }
        12 => {
            s.rest.onboard = Some(4);
            s.rest.onboard_still = true;
            s.rest.onboard_visited = [true, true, true, true, false];
        }
        4 => {
            // Machines is the Settings pane in the v1
            // Tailscale-missing state (r5 ref).
            s.settings.open = true;
            s.settings.tab = settings::MACHINES_TAB;
            s.rest.tailscale_missing = true;
        }
        5 => {
            // Terminal ref background: dock framing with
            // the edited-files card on the last turn. The
            // 6b5042c ref sidebar carries the empty Pals
            // section above Projects (like the projects
            // scenes seed); without it every project row
            // sits ~54px high against the ref.
            seed_pals_empty(s);
            seed_transcript(s, mode, transcript::Slice::Tail);
            s.rest.seed_scene();
            s.slice = transcript::Slice::Dock;
            if let Some(last) = s.transcript.last_mut() {
                last.edited_card = true;
            }
            s.rest.terminal_open = true;
        }
        6 => s.rest.page = rest::Page::Tasks,
        7 => {
            s.rest.page = rest::Page::Tasks;
            s.rest.task_view = rest::TaskView::Board;
        }
        8 => {
            s.rest.dialog = Some(rest::Dialog::Confirm {
                title: "Archive this thread?".to_owned(),
                desc: "“Fix the flaky checkout test” moves to Archived. Its worktree stays until cleanup removes it.".to_owned(),
                action: "Archive".to_owned(),
                intent: "threads.archive { thread_id }".to_owned(),
                drop_task: None,
                archive_thread: None,
            });
        }
        _ => {
            s.rest.rename_thread = Some(SELECTED);
            s.rest.rename_input = TextEdit::new("Fix the flaky checkout test");
        }
    }
}

/// Seeded running-turn scenes (#1590 checklist, #1587
/// steered, #1549 shield over the transcript).
fn seed_running(s: &mut State, mode: Mode, kind: u8) {
    seed_transcript(s, mode, transcript::Slice::Live);
    s.selected = 5;
    match kind {
        0 => s.transcript = transcript::seed_checklist(),
        1 => {
            s.transcript = transcript::seed_checklist();
            s.checklist_open = true;
        }
        2 => s.transcript = transcript::seed_steered(),
        _ => {
            s.conn = daemon::Conn::Reconnecting {
                delay_ms: 0,
                reason: None,
            };
            s.show_spinner = true;
            s.spinner_angle = 0.8;
            s.shield_shown = true;
        }
    }
}

/// Seeded Pal detail scenes: the dock open inside
/// Riri's chat on one detail tab, with a routine
/// linked to her thread, seeded memories and a
/// computer-use document for the Device tab.
fn seed_pal_detail(s: &mut State, mode: Mode, tab: pals_detail::Tab) {
    s.mode = mode;
    s.conn = daemon::Conn::Connected;
    s.pals_ui = pals_ui::PalsUi::seeded_chat();
    s.open_thread = "seed-thread".into();
    seed_transcript(s, mode, transcript::Slice::Live);
    s.dock.open = true;
    *s.pals_detail = pals_detail::Detail::seeded(tab);
    s.settings.memory.seed();
    let _ = s.settings.memory.open_pal("riri");
    s.settings.doc = Some(serde_json::json!({
        "computer_use": {
            "enabled": true,
            "foreground": "ask",
            "always_allowed_apps": ["Figma", "Notes"],
        }
    }));
    s.settings.schedules = vec![settings::ScheduleRow {
        id: "seed-routine".into(),
        name: "Morning digest".into(),
        line: "Weekdays at 9:00 AM".into(),
        enabled: true,
        project_id: String::new(),
        raw: serde_json::json!({
            "id": "seed-routine",
            "name": "Morning digest",
            "thread_id": "seed-thread",
            "timing": {"kind": "weekly", "days": [1, 2, 3, 4, 5], "time": "09:00"},
            "enabled": true,
        })
        .to_string(),
        last_run_key: String::new(),
        next_run_at: daemon::rfc3339_utc(daemon::now_unix() + 3600),
    }];
}

/// Seeded requests scene: three-card queue over the composer.
fn seed_requests(s: &mut State, mode: Mode) {
    // 6b5042c requests refs carry the empty Pals section
    // above Projects; without it every sidebar row sits a
    // section-height above the ref (r40 merged report:
    // requests worst surface, sidebar region 84.98/74.05
    // light/dark vs main pane 97.46/97.33).
    seed_pals_empty(s);
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.settings.requests = settings::seed_requests();
    s.settings.requests_open = true;
}

/// Seeded rail-rings scene (593bf23): Claude split
/// 5h/Weekly, Codex weekly-heavy, Cursor other-quota
/// full ring; fresh timestamps so nothing dims.
fn seed_rail_usage(s: &mut State, mode: Mode) {
    seed_pals_empty(s);
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    let now = daemon::now_unix();
    let entry = |provider: &str, limits: Vec<features::LimitWindow>| features::ProviderLimits {
        provider: provider.to_owned(),
        limits,
        updated_at: Some(features::since_rfc3339(now, 0)),
        plan: None,
        stale: None,
        source: None,
        retry_at: None,
        instance: None,
        account_key: None,
        machine_name: None,
        pooled_from: Vec::new(),
        reset_credits: None,
    };
    let win = |name: &str, used: f64, minutes: i64| features::LimitWindow {
        name: name.to_owned(),
        used_percent: used,
        window_minutes: Some(minutes),
        resets_at: Some(now + 3600),
        resets_text: None,
    };
    s.features.limits = Some(features::UsageLimits {
        providers: vec![
            entry(
                "claude-code",
                vec![win("five_hour", 38.0, 300), win("seven_day", 62.0, 10_080)],
            ),
            entry(
                "codex",
                vec![win("five_hour", 12.0, 300), win("seven_day", 84.0, 10_080)],
            ),
            entry("cursor", vec![win("monthly", 45.0, 43_200)]),
        ],
        ..features::UsageLimits::default()
    });
    s.features.limits_requested = true;
}

/// Seeded queued-tray scene: three follow-ups on a
/// running Claude turn, third paused — at rest every
/// row shows metadata only (0bd4050); hover/focus
/// reveals the actions and the Steer pill.
fn seed_queued_tray(s: &mut State, mode: Mode) {
    seed_transcript(s, mode, transcript::Slice::Work);
    s.agent = 1;
    s.open_thread = "seed-thread".to_owned();
    if let Some(thread) = s.thread_at_mut(s.selected) {
        thread.id = "seed-thread".to_owned();
        thread.status = Status::Running;
    }
    let item = |id: &str, text: &str, paused: bool| features::QueuedItem {
        id: id.to_owned(),
        thread_id: "seed-thread".to_owned(),
        message: format!("{{\"parts\":[{{\"type\":\"text\",\"text\":\"{text}\"}}]}}"),
        paused,
        blocked_reason: None,
    };
    s.features.queued = vec![
        item("a", "also update the changelog", false),
        item("b", "then run the full test suite", false),
        item("c", "and draft the release notes", true),
    ];
    s.features.queued_thread = "seed-thread".to_owned();
    s.features.queue_requested = true;
    s.features.queue_pause_supported = true;
}

/// Seeded sidebar worktree groups (a29d4c6 #267):
/// grouping on, Alpha's retry cluster open (it holds
/// the selected row), Beta's offline cluster folded so
/// the count paints. No v1 ref yet — this scene is the
/// capture target for the next refs round.
fn seed_projects_worktrees(s: &mut State, mode: Mode) {
    seed_pals_empty(s);
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.projects_ui.group_by_worktree = true;
    for th in &mut s.projects[0].threads[1..] {
        th.worktree_branch = Some("koko/retry-backoff".to_owned());
        th.worktree_path = Some("/seed/worktrees/retry-backoff".to_owned());
    }
    for th in &mut s.projects[1].threads[..2] {
        th.worktree_branch = Some("koko/offline-queue".to_owned());
        th.worktree_path = Some("/seed/worktrees/offline-queue".to_owned());
    }
    // Seed project ids are empty; the fold key is
    // `{project}:{cluster}` over that id.
    s.projects_ui
        .toggle_worktree_fold("", "/seed/worktrees/offline-queue");
}

/// Seeded Settings > Storage with the a29d4c6 Worktrees
/// section: two projects, safe/dirty/in-use rows, all
/// measured so no "Measuring…" state paints.
fn seed_settings_storage(s: &mut State, mode: Mode) {
    seed_settings_tab(s, mode, settings::STORAGE_TAB);
    s.settings.storage = Some(crate::storage_rpc::StorageStats {
        database_bytes: 48_200_000,
        files_bytes: 1_240_000_000,
        reclaimable_bytes: 312_000_000,
        reclaimable_files_bytes: 290_000_000,
        needed_disk_bytes: 0,
        free_disk_bytes: Some(84_000_000_000),
        terminal_scrollback_bytes: 0,
        media_processed: 0,
        media_total: 0,
        media_done: true,
        reclaim: crate::storage_rpc::Reclaim::Idle,
    });
    s.settings.worktrees_supported = true;
    let row = |path: &str,
               project: &str,
               branch: &str,
               health: crate::storage_rpc::WorktreeHealth,
               reasons: &[&str],
               threads: &[(&str, bool)],
               bytes: u64| crate::storage_rpc::Worktree {
        path: path.to_owned(),
        project_id: project.to_owned(),
        project_name: if project == "alpha" {
            "Alpha Service".to_owned()
        } else {
            "Beta Mobile".to_owned()
        },
        branch: branch.to_owned(),
        health,
        reasons: reasons.iter().map(|r| (*r).to_owned()).collect(),
        threads: threads
            .iter()
            .map(|(title, archived)| ((*title).to_owned(), *archived))
            .collect(),
        estimated_bytes: Some(bytes),
        build_output_bytes: Some(bytes / 2),
    };
    use crate::storage_rpc::WorktreeHealth as Health;
    s.settings.worktrees = Some(vec![
        row(
            "/seed/worktrees/retry-backoff",
            "alpha",
            "koko/retry-backoff",
            Health::InUse,
            &[],
            &[("Fix the flaky checkout test", false)],
            412_000_000,
        ),
        row(
            "/seed/worktrees/metrics",
            "alpha",
            "koko/metrics",
            Health::Safe,
            &[],
            &[("Add writer-labelled metrics", true)],
            268_000_000,
        ),
        row(
            "/seed/worktrees/offline-queue",
            "beta",
            "koko/offline-queue",
            Health::Dirty,
            &["2 files changed."],
            &[("Offline queue for uploads", false)],
            196_000_000,
        ),
        row(
            "/seed/worktrees/photo-picker",
            "beta",
            "koko/photo-picker",
            Health::Safe,
            &[],
            &[("Crash on rotation in the photo picker", true)],
            154_000_000,
        ),
    ]);
}

/// Seeded Usage page with the a29d4c6 Profile section:
/// highlight tiles + 26-week calendar. `usage_now` is
/// pinned so the calendar frame is deterministic.
#[expect(
    clippy::cast_precision_loss,
    reason = "seed turn counts are tiny literals"
)]
fn seed_usage_profile(s: &mut State, mode: Mode) {
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    s.rest.page = rest::Page::Usage;
    // 2026-12-28 12:00 UTC, the a29d4c6 capture week.
    s.features.usage_now = 1_798_459_200;
    let row = |key: &str, turns: u64, input: u64, output: u64, provider: Option<&str>| {
        features::UsageRow {
            key: key.to_owned(),
            turns,
            input,
            output,
            cached: input / 3,
            cost_usd: turns as f64 * 0.42,
            cache_saved_usd: None,
            estimated: false,
            unpriced: false,
            provider: provider.map(str::to_owned),
            unmeasured_turns: 0,
            partial_turns: 0,
        }
    };
    s.features.usage = Some(features::UsageSummary {
        rows: vec![
            row(
                "claude-code",
                412,
                9_800_000,
                1_240_000,
                Some("claude-code"),
            ),
            row("codex", 268, 6_100_000, 820_000, Some("codex")),
        ],
        total: row("", 680, 15_900_000, 2_060_000, None),
        unreadable_turns: 0,
    });
    s.features.usage_profile_projects = Some(vec![
        row("Alpha Service", 388, 9_200_000, 1_150_000, None),
        row("Beta Mobile", 204, 4_600_000, 610_000, None),
        row("Gamma Experiments", 88, 2_100_000, 300_000, None),
    ]);
    s.features.usage_profile_models = Some(vec![
        row(
            "claude-sonnet-4-5",
            412,
            9_800_000,
            1_240_000,
            Some("claude-code"),
        ),
        row("GPT-6.1-Sol", 268, 6_100_000, 820_000, Some("codex")),
    ]);
    // Weekday-ish activity over the last 26 weeks,
    // ending the pinned capture day.
    let mut days = Vec::new();
    let start = s.features.usage_now - 181 * 86_400;
    for i in 0..182_i64 {
        if i % 7 == 5 {
            continue;
        }
        let secs = start + i * 86_400;
        let day = daemon::rfc3339_utc(secs);
        let weight = u64::try_from((i * 37) % 11).unwrap_or(0);
        days.push(row(
            &day[..10],
            2 + weight,
            40_000 + weight * 31_000,
            6_000 + weight * 4_200,
            None,
        ));
    }
    s.features.usage_profile_days = Some(days);
    // Daily-cost chart timeline: last 7 days split by
    // provider, ending the pinned capture day.
    let mut timeline = Vec::new();
    for i in 0..7_i64 {
        let day = daemon::rfc3339_utc(s.features.usage_now - (6 - i) * 86_400);
        let weight = u64::try_from(i + 2).unwrap_or(0);
        timeline.push(row(
            &day[..10],
            9 + weight * 2,
            210_000 + weight * 45_000,
            27_000 + weight * 5_500,
            Some("claude-code"),
        ));
        timeline.push(row(
            &day[..10],
            6 + weight,
            130_000 + weight * 30_000,
            18_000 + weight * 4_000,
            Some("codex"),
        ));
    }
    s.features.usage_timeline = timeline;
}

fn main() {
    // Factory reset erase runs before anything opens our
    // root or claims single-instance (v1 factoryReset.ts
    // imports first): the asking window is quitting, this
    // copy erases and starts at onboarding.
    bundle::run_pending_reset();
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--check-bundle") {
        std::process::exit(bundle::check_bundle());
    }
    if args.iter().any(|a| a == "--register-protocol") {
        std::process::exit(bundle::register_protocol_cli());
    }
    if args.iter().any(|a| a == "--check-notify") {
        std::process::exit(notify::check_cli());
    }
    // Prompt-link handler: shipped builds point `koko://`
    // at this exe (installer writes the same keys; the
    // single-exe zip self-registers). Snap runs never do.
    // Single-instance (Rune substrate): a later launch —
    // a `koko://` link click, a toast activation, a second
    // double-click — forwards its links to the running
    // process (`on_open_url` below) and brings it forward
    // instead of opening a rival window/daemon. Identity
    // registers first so taskbar grouping + toasts carry
    // it from the first window.
    if !args.iter().any(|a| a == "--snap") {
        // Crash recorder first (v1 installCrashRecorder
        // early in main): a panic writes the crash file
        // the next start offers to report.
        report_dialog::install_crash_recorder(bundle::app_root(), whats_new::APP_VERSION);
        rune::url_schemes(["koko"]);
        notify::register();
        if !rune::single_instance(notify::app_id()) {
            return;
        }
        bundle::register_protocol();
    }
    // Bundled kokod auto-start (src/bundle.rs): a different
    // app from v1, own data dir/port/token, no external
    // daemon or env needed. Seeded snap runs never spawn it.
    // A failure still opens the UI, whose unavailable surface
    // names the data dir; the guard kills a spawned daemon
    // when the window closes and `rune::run` returns.
    let _daemon = if args.iter().any(|a| a == "--snap") {
        None
    } else {
        match bundle::ensure() {
            Ok(guard) => Some(guard),
            Err(reason) => {
                eprintln!("bundled kokod: {reason}");
                None
            }
        }
    };
    // HintedRgb (docs/text-aa.md): GPUI's Linux text as v1's
    // refs show it — light autohint, quarter-pixel pens,
    // filtered LCD (±0.3px subpixel centres), GPUI
    // gamma/contrast. LCD masks gate on dual-source blending
    // state only the GPU renderer notes; note it up front so
    // headless snaps engage LCD deterministically (a GPU
    // without dual-source re-notes false at device init).
    rune::text::note_dual_source(true);
    App::new(AppSpec::<State> {
        scenes: &[
            ("sidebar-selected", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connected;
            }),
            ("sidebar-selected-dark", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Dark;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connected;
            }),
            ("pals", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
            }),
            ("pals-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
            }),
            ("pals-collapsed", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.pals_collapsed = true;
                s.pals_ui.groups_collapsed = true;
            }),
            ("pals-collapsed-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.pals_collapsed = true;
                s.pals_ui.groups_collapsed = true;
            }),
            ("pals-drag", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.seed_card_drag();
            }),
            ("pals-drag-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.seed_card_drag();
            }),
            ("pals-delete", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::Lifecycle;
                s.pals_settings = Some(Box::new(drawer));
                s.pals_ui
                    .ask_delete("riri".into(), "Riri".into(), settings::On::Yes);
            }),
            ("pals-delete-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::Lifecycle;
                s.pals_settings = Some(Box::new(drawer));
                s.pals_ui
                    .ask_delete("riri".into(), "Riri".into(), settings::On::Yes);
            }),
            ("pals-memory-delete", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::MEMORY_TAB);
                s.settings.memory.seed();
                s.settings
                    .memory
                    .open_entry(pals_memory::Slot::Settings, "works-on-koko");
                if let Some(editor) = &mut s.settings.memory.settings.open {
                    editor.title = TextEdit::new("Works on Koko");
                    editor.confirm_delete = true;
                }
            }),
            ("pals-memory-delete-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::MEMORY_TAB);
                s.settings.memory.seed();
                s.settings
                    .memory
                    .open_entry(pals_memory::Slot::Settings, "works-on-koko");
                if let Some(editor) = &mut s.settings.memory.settings.open {
                    editor.title = TextEdit::new("Works on Koko");
                    editor.confirm_delete = true;
                }
            }),
            ("pals-create", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.create_open = true;
            }),
            ("pals-create-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.create_open = true;
            }),
            ("pals-onboarding", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.open_onboarding();
            }),
            ("pals-onboarding-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.open_onboarding();
            }),
            ("pals-onboarding-setup", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.catalog = seed_catalog();
                s.pals_ui.open_onboarding();
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.step = 2;
                }
            }),
            ("pals-onboarding-setup-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.catalog = seed_catalog();
                s.pals_ui.open_onboarding();
                if let Some(form) = &mut s.pals_ui.onboarding {
                    form.step = 2;
                }
            }),
            ("pals-group-create", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.creating_group = true;
                s.pals_ui.create_group.picked = vec!["riri".to_owned(), "rhea".to_owned()];
            }),
            ("pals-group-chat", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
            }),
            ("pals-group-chat-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
            }),
            ("pals-group-settings", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
                s.pals_ui.open_group_settings("group-release");
            }),
            ("pals-group-settings-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
                s.pals_ui.open_group_settings("group-release");
            }),
            ("pals-group-plan", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_plan();
            }),
            ("pals-group-plan-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_plan();
            }),
            ("pals-group-empty", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
                s.pals_ui.timeline.clear();
                if let Some(group) = s.pals_ui.groups.first_mut() {
                    group.talking = false;
                    group.speaking.clear();
                }
            }),
            ("pals-group-detail", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
                s.dock.open = true;
            }),
            ("pals-group-detail-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_group_chat();
                s.dock.open = true;
            }),
            ("pals-remote", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_remote();
            }),
            ("pals-remote-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_remote();
            }),
            ("pal-export", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.ask_export("riri", None);
            }),
            ("pal-inspect", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.transfer.dialog = Some(pals_transfer::Dialog::Inspect {
                    text: "{}".to_owned(),
                    summary: Box::new(pals_transfer::seeded_summary()),
                    machine_id: None,
                    busy: None,
                    error: None,
                });
            }),
            ("pal-move", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_remote();
                s.pals_ui.selected_computer = None;
                s.pals_ui.ask_move("scout", None);
            }),
            ("pals-card-menu", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.hover_pal = Some("scout".to_owned());
                // Layout origin a live frame records.
                s.pals_ui.section_origin = (52.0, 162.0);
                s.pals_ui.open_card_menu("scout".to_owned(), 70.5, 104.0);
            }),
            ("pals-card-menu-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.hover_pal = Some("scout".to_owned());
                // Layout origin a live frame records.
                s.pals_ui.section_origin = (52.0, 162.0);
                s.pals_ui.open_card_menu("scout".to_owned(), 70.5, 104.0);
            }),
            ("pals-group-menu", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.hover_group = Some("group-release".to_owned());
                // Layout origin a live frame records.
                s.pals_ui.section_origin = (52.0, 162.0);
                let y = pals_ui::section_height(&s.pals_ui) - 2.0;
                s.pals_ui
                    .open_group_menu("group-release".to_owned(), 6.0, y);
            }),
            ("pals-group-menu-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.hover_group = Some("group-release".to_owned());
                s.pals_ui.section_origin = (52.0, 162.0);
                let y = pals_ui::section_height(&s.pals_ui) - 2.0;
                s.pals_ui
                    .open_group_menu("group-release".to_owned(), 6.0, y);
            }),
            ("pal-group-delete", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.intent = Some(pals_ui::Intent::DeleteGroup("group-release".to_owned()));
                let _ = s.pals_ui.take_intent(dock::Link::Offline);
            }),
            ("pal-delete", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.intent = Some(pals_ui::Intent::DeletePal("scout".to_owned()));
                let _ = s.pals_ui.take_intent(dock::Link::Offline);
            }),
            ("pal-export-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_ui.intent = Some(pals_ui::Intent::ExportPal("scout".to_owned()));
                let _ = s.pals_ui.take_intent(dock::Link::Offline);
            }),
            ("pal-settings", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_settings = Some(Box::new(pals_settings::Drawer::seeded()));
            }),
            ("pal-settings-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.pals_settings = Some(Box::new(pals_settings::Drawer::seeded()));
            }),
            ("pal-settings-memory", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::Memory;
                s.pals_settings = Some(Box::new(drawer));
                s.settings.memory.seed();
                let _ = s.settings.memory.open_pal("riri");
            }),
            ("pal-settings-model", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                s.catalog = seed_catalog();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::Model;
                s.pals_settings = Some(Box::new(drawer));
            }),
            ("pal-settings-heartbeat", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::Heartbeat;
                s.pals_settings = Some(Box::new(drawer));
            }),
            ("pal-settings-chat-apps", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::ChatApps;
                s.pals_settings = Some(Box::new(drawer));
            }),
            ("pal-settings-chat-apps-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded();
                let mut drawer = pals_settings::Drawer::seeded();
                drawer.page = pals_settings::Page::ChatApps;
                s.pals_settings = Some(Box::new(drawer));
            }),
            ("pals-empty", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui.supported = Some(true);
                s.pals_ui.groups_supported = Some(true);
            }),
            ("whats-new", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.whats_new = whats_new::WhatsNew::seeded();
            }),
            ("whats-new-dark", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.whats_new = whats_new::WhatsNew::seeded();
            }),
            ("network-intro", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.network_intro = network_intro::Intro::seeded();
            }),
            ("network-intro-dark", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.network_intro = network_intro::Intro::seeded();
            }),
            ("pal-chat", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Light, transcript::Slice::Live);
            }),
            ("pal-chat-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Dark, transcript::Slice::Live);
            }),
            ("pal-desk", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_desk();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Light, transcript::Slice::Live);
            }),
            ("pal-desk-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_desk();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Dark, transcript::Slice::Live);
            }),
            ("pal-chat-empty", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.pals_ui.welcome = Some(("riri".into(), "claude-sonnet".into()));
                s.open_thread = "seed-thread".into();
            }),
            ("pal-chat-needs-model", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                if let Some(riri) = s.pals_ui.pals.iter_mut().find(|pal| pal.id == "riri") {
                    riri.model_ready = false;
                }
                s.open_thread = "seed-thread".into();
            }),
            ("pal-receipts", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Light, transcript::Slice::Live);
                s.transcript = vec![pals_receipts::seed_turn()];
            }),
            ("pal-receipts-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Dark, transcript::Slice::Live);
                s.transcript = vec![pals_receipts::seed_turn()];
            }),
            ("pal-receipt-entry", |s: &mut State| {
                s.mode = Mode::Light;
                s.conn = daemon::Conn::Connected;
                s.pals_ui = pals_ui::PalsUi::seeded_chat();
                s.open_thread = "seed-thread".into();
                seed_transcript(s, Mode::Light, transcript::Slice::Live);
                s.transcript = vec![pals_receipts::seed_turn()];
                s.settings.memory.seed_receipt();
            }),
            ("pal-detail", |s: &mut State| {
                seed_pal_detail(s, Mode::Light, pals_detail::Tab::Work)
            }),
            ("pal-detail-dark", |s: &mut State| {
                seed_pal_detail(s, Mode::Dark, pals_detail::Tab::Work)
            }),
            ("pal-detail-safety", |s: &mut State| {
                seed_pal_detail(s, Mode::Light, pals_detail::Tab::Safety)
            }),
            ("pal-detail-mind", |s: &mut State| {
                seed_pal_detail(s, Mode::Light, pals_detail::Tab::Mind)
            }),
            ("pal-detail-device", |s: &mut State| {
                seed_pal_detail(s, Mode::Dark, pals_detail::Tab::Device)
            }),
            ("sidebar-connecting", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connecting;
                s.show_spinner = true;
                s.spinner_angle = 0.8;
            }),
            ("sidebar-reconnecting", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Reconnecting {
                    delay_ms: 0,
                    reason: None,
                };
                s.show_spinner = true;
                s.spinner_angle = 0.8;
                s.shield_shown = true;
            }),
            ("transcript", |s: &mut State| {
                seed_transcript_ref(s, Mode::Light, transcript::Slice::Tail)
            }),
            ("transcript-dark", |s: &mut State| {
                seed_transcript_ref(s, Mode::Dark, transcript::Slice::Tail);
            }),
            ("transcript-top", |s: &mut State| {
                seed_transcript_ref(s, Mode::Light, transcript::Slice::Top);
            }),
            ("transcript-top-dark", |s: &mut State| {
                seed_transcript_ref(s, Mode::Dark, transcript::Slice::Top);
            }),
            ("transcript-work", |s: &mut State| {
                seed_transcript_ref(s, Mode::Light, transcript::Slice::Work);
            }),
            ("transcript-work-dark", |s: &mut State| {
                seed_transcript_ref(s, Mode::Dark, transcript::Slice::Work);
            }),
            ("transcript-rtl", |s: &mut State| {
                seed_transcript_ref(s, Mode::Light, transcript::Slice::Top);
                s.transcript = transcript::seed_rtl();
            }),
            ("transcript-rtl-dark", |s: &mut State| {
                seed_transcript_ref(s, Mode::Dark, transcript::Slice::Top);
                s.transcript = transcript::seed_rtl();
            }),
            ("sidebar-unavailable", |s: &mut State| {
                seed_pals_empty(s);
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Unavailable {
                    reason: "no daemon.token in ~/.koko (is kokod running?)".to_owned(),
                };
            }),
            ("rail-usage", |s: &mut State| {
                seed_rail_usage(s, Mode::Light)
            }),
            ("rail-usage-dark", |s: &mut State| {
                seed_rail_usage(s, Mode::Dark)
            }),
            ("queued-tray", |s: &mut State| {
                seed_queued_tray(s, Mode::Light)
            }),
            ("queued-tray-dark", |s: &mut State| {
                seed_queued_tray(s, Mode::Dark)
            }),
            ("composer-draft", |s: &mut State| seed_draft(s, Mode::Light)),
            ("composer-draft-dark", |s: &mut State| {
                seed_draft(s, Mode::Dark);
            }),
            ("composer-typed", |s: &mut State| {
                seed_composer(s, Mode::Light)
            }),
            ("composer-typed-dark", |s: &mut State| {
                seed_composer(s, Mode::Dark);
            }),
            ("composer-flat", |s: &mut State| {
                seed_composer(s, Mode::Light);
                s.settings.composer_style = 1;
            }),
            ("composer-flat-dark", |s: &mut State| {
                seed_composer(s, Mode::Dark);
                s.settings.composer_style = 1;
            }),
            ("composer-legacy", |s: &mut State| {
                seed_composer(s, Mode::Light);
                s.settings.composer_style = 2;
            }),
            ("composer-legacy-dark", |s: &mut State| {
                seed_composer(s, Mode::Dark);
                s.settings.composer_style = 2;
            }),
            ("picker-open", |s: &mut State| seed_picker(s, Mode::Light)),
            ("picker-open-dark", |s: &mut State| {
                seed_picker(s, Mode::Dark)
            }),
            ("dock-changes", |s: &mut State| {
                seed_dock(s, Mode::Light, "changes")
            }),
            ("dock-changes-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "changes")
            }),
            ("dock-history", |s: &mut State| {
                seed_dock(s, Mode::Light, "history")
            }),
            ("dock-history-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "history")
            }),
            ("dock-files", |s: &mut State| {
                seed_dock(s, Mode::Light, "files")
            }),
            ("dock-files-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "files")
            }),
            ("dock-editor", |s: &mut State| {
                seed_dock(s, Mode::Light, "editor")
            }),
            ("dock-editor-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "editor")
            }),
            ("dock-pulls", |s: &mut State| {
                seed_dock(s, Mode::Light, "pulls")
            }),
            ("dock-pulls-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "pulls")
            }),
            ("dock-previews", |s: &mut State| {
                seed_dock(s, Mode::Light, "previews")
            }),
            ("dock-previews-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "previews")
            }),
            ("dock-notes", |s: &mut State| {
                seed_dock(s, Mode::Light, "notes")
            }),
            ("dock-notes-dark", |s: &mut State| {
                seed_dock(s, Mode::Dark, "notes")
            }),
            ("projects", |s: &mut State| seed_add_menu(s, Mode::Light)),
            ("projects-dark", |s: &mut State| {
                seed_add_menu(s, Mode::Dark)
            }),
            ("projects-filter", |s: &mut State| {
                seed_projects(s, Mode::Light, 0)
            }),
            ("projects-filter-dark", |s: &mut State| {
                seed_projects(s, Mode::Dark, 0)
            }),
            ("projects-activity", |s: &mut State| {
                seed_projects(s, Mode::Light, 1)
            }),
            ("projects-activity-dark", |s: &mut State| {
                seed_projects(s, Mode::Dark, 1)
            }),
            ("projects-search", |s: &mut State| {
                seed_projects(s, Mode::Light, 2)
            }),
            ("projects-search-dark", |s: &mut State| {
                seed_projects(s, Mode::Dark, 2)
            }),
            ("projects-create", |s: &mut State| {
                seed_projects(s, Mode::Light, 3)
            }),
            ("projects-create-dark", |s: &mut State| {
                seed_projects(s, Mode::Dark, 3)
            }),
            ("projects-worktrees", |s: &mut State| {
                seed_projects_worktrees(s, Mode::Light)
            }),
            ("projects-worktrees-dark", |s: &mut State| {
                seed_projects_worktrees(s, Mode::Dark)
            }),
            ("settings", |s: &mut State| seed_settings(s, Mode::Light)),
            ("settings-dark", |s: &mut State| {
                seed_settings(s, Mode::Dark);
            }),
            ("requests", |s: &mut State| seed_requests(s, Mode::Light)),
            ("requests-dark", |s: &mut State| {
                seed_requests(s, Mode::Dark);
            }),
            ("settings-general", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, 0)
            }),
            ("settings-general-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, 0);
            }),
            ("settings-general-select", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, 0);
                s.settings
                    .toggle_select_menu(settings::SelectMenu::DefaultAgent);
            }),
            ("settings-general-settle-select", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, 0);
                s.settings.older_after = Some("seven_days".to_owned());
                s.settings.archive_settled_after = Some("never".to_owned());
                s.settings
                    .toggle_select_menu(settings::SelectMenu::OlderAfter);
            }),
            ("settings-general-threads-select", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, 0);
                s.settings.older_after = Some("seven_days".to_owned());
                s.settings.archive_settled_after = Some("never".to_owned());
                s.settings
                    .toggle_select_menu(settings::SelectMenu::TitleAgent);
            }),
            ("settings-projects-select", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::PROJECTS_TAB);
                s.settings.older_after = Some("seven_days".to_owned());
                s.settings.toggle_dynamic_select_menu(
                    settings::SelectMenu::ProjectOlderAfter,
                    std::iter::once(("inherit".to_owned(), "Use the general setting".to_owned()))
                        .chain(
                            [
                                ("never", "Never"),
                                ("thirty_minutes", "30 minutes"),
                                ("two_hours", "2 hours"),
                                ("one_day", "1 day"),
                                ("three_days", "3 days"),
                                ("seven_days", "7 days"),
                                ("thirty_days", "30 days"),
                            ]
                            .iter()
                            .map(|(v, l)| ((*v).to_owned(), (*l).to_owned())),
                        )
                        .collect(),
                    0,
                    String::new(),
                    // Anchor the pane computes for the
                    // seeded rows (project + older rows
                    // present); frame-tested below.
                    -(30.0 + 121.4 + 102.8 + 102.8 + 80.4 + 1.0 + 50.9) - 102.8,
                );
            }),
            ("settings-appearance", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, 1)
            }),
            ("settings-appearance-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, 1);
            }),
            ("settings-theme-catppuccin-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, 1);
                s.settings.theme_studio.dark_id = "catppuccin".to_owned();
            }),
            ("settings-theme-studio-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, 1);
                s.settings.open_theme_sheet(
                    theme::ThemeDef::from(theme::find("catppuccin", theme::Variant::Dark)),
                    settings::ThemeSheetKind::Create,
                );
            }),
            ("settings-agents", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::AGENTS_TAB)
            }),
            ("settings-agents-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::AGENTS_TAB);
            }),
            ("settings-devices", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::DEVICES_TAB)
            }),
            ("settings-devices-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::DEVICES_TAB);
            }),
            ("settings-pair", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::DEVICES_TAB);
                s.settings.seed_pair();
            }),
            ("settings-pair-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::DEVICES_TAB);
                s.settings.seed_pair();
            }),
            ("settings-tools", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::TOOLS_TAB)
            }),
            ("settings-tools-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::TOOLS_TAB);
            }),
            ("settings-tools-sheet", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::TOOLS_TAB);
                let entry = s
                    .settings
                    .tools
                    .as_ref()
                    .and_then(|view| view.servers.get(1).cloned());
                if let Some(entry) = entry {
                    s.settings.open_tool_sheet(Some(&entry), None);
                    if let Some(sheet) = &mut s.settings.tools_sheet {
                        sheet.operations = Some(Vec::new());
                    }
                }
            }),
            ("settings-memory", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::MEMORY_TAB);
                s.settings.memory.seed();
            }),
            ("settings-memory-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::MEMORY_TAB);
                s.settings.memory.seed();
            }),
            ("settings-memory-scope", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::MEMORY_TAB);
                s.settings.memory.seed();
                s.settings.memory.scope_menu_open = true;
            }),
            ("settings-accounts", |s: &mut State| {
                seed_settings_tab(s, Mode::Light, settings::ACCOUNTS_TAB)
            }),
            ("settings-accounts-dark", |s: &mut State| {
                seed_settings_tab(s, Mode::Dark, settings::ACCOUNTS_TAB);
            }),
            ("settings-storage", |s: &mut State| {
                seed_settings_storage(s, Mode::Light)
            }),
            ("settings-storage-dark", |s: &mut State| {
                seed_settings_storage(s, Mode::Dark)
            }),
            ("usage-profile", |s: &mut State| {
                seed_usage_profile(s, Mode::Light)
            }),
            ("usage-profile-dark", |s: &mut State| {
                seed_usage_profile(s, Mode::Dark)
            }),
            ("schedules", |s: &mut State| seed_schedules(s, Mode::Light)),
            ("schedules-dark", |s: &mut State| {
                seed_schedules(s, Mode::Dark);
            }),
            ("palette", |s: &mut State| seed_rest(s, Mode::Light, 0)),
            ("palette-dark", |s: &mut State| seed_rest(s, Mode::Dark, 0)),
            ("find", |s: &mut State| seed_rest(s, Mode::Light, 1)),
            ("find-dark", |s: &mut State| seed_rest(s, Mode::Dark, 1)),
            ("onboarding", |s: &mut State| seed_rest(s, Mode::Light, 2)),
            ("onboarding-dark", |s: &mut State| {
                seed_rest(s, Mode::Dark, 2);
            }),
            ("onboarding-agents", |s: &mut State| {
                seed_rest(s, Mode::Light, 3);
            }),
            ("onboarding-projects", |s: &mut State| {
                seed_rest(s, Mode::Light, 10);
            }),
            ("onboarding-style", |s: &mut State| {
                seed_rest(s, Mode::Light, 11);
            }),
            ("onboarding-connect", |s: &mut State| {
                seed_rest(s, Mode::Light, 12);
            }),
            ("machines", |s: &mut State| seed_rest(s, Mode::Light, 4)),
            ("machines-dark", |s: &mut State| seed_rest(s, Mode::Dark, 4)),
            ("terminal", |s: &mut State| seed_rest(s, Mode::Light, 5)),
            ("terminal-dark", |s: &mut State| seed_rest(s, Mode::Dark, 5)),
            ("tasks", |s: &mut State| seed_rest(s, Mode::Light, 6)),
            ("tasks-dark", |s: &mut State| seed_rest(s, Mode::Dark, 6)),
            ("tasks-board", |s: &mut State| seed_rest(s, Mode::Light, 7)),
            ("dialog-confirm", |s: &mut State| {
                seed_rest(s, Mode::Light, 8);
            }),
            ("dialog-confirm-dark", |s: &mut State| {
                seed_rest(s, Mode::Dark, 8);
            }),
            ("dialog-rename", |s: &mut State| {
                seed_rest(s, Mode::Light, 9);
            }),
            ("transcript-checklist", |s: &mut State| {
                seed_running(s, Mode::Light, 0)
            }),
            ("transcript-checklist-dark", |s: &mut State| {
                seed_running(s, Mode::Dark, 0);
            }),
            ("transcript-checklist-open", |s: &mut State| {
                seed_running(s, Mode::Light, 1)
            }),
            ("transcript-steered", |s: &mut State| {
                seed_running(s, Mode::Light, 2)
            }),
            ("transcript-steered-dark", |s: &mut State| {
                seed_running(s, Mode::Dark, 2);
            }),
            ("reconnect-shield", |s: &mut State| {
                seed_running(s, Mode::Light, 3)
            }),
            ("reconnect-shield-dark", |s: &mut State| {
                seed_running(s, Mode::Dark, 3);
            }),
        ],
        setup: Some(setup),
        poll: Some(poll),
        fonts: &[
            include_bytes!("../assets/fonts/Geist-Regular.ttf"),
            include_bytes!("../assets/fonts/Geist-Medium.ttf"),
            include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
            include_bytes!("../assets/fonts/Geist-Bold.ttf"),
            include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
            // v1 terminal faces (main.tsx FONTS at
            // 7d6028d): JetBrains Mono Light/Medium
            // for the 300/500 terminal weights, the
            // italics as their own family, Regular
            // for 400 JetBrains uses.
            include_bytes!("../assets/fonts/JetBrainsMono-Light.ttf"),
            include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
            include_bytes!("../assets/fonts/JetBrainsMono-LightItalic.ttf"),
            include_bytes!("../assets/fonts/JetBrainsMono-MediumItalic.ttf"),
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
        ],
        families: ("Geist", "Geist Mono"),
        ..AppSpec::new("Koko Rune", (1280.0, 820.0), State::default, view)
    })
    .font_smoothing(FontSmoothing::HintedRgb)
    // Right-click edit menu (v1 948c8db): native on
    // macOS/Windows; platforms without a native popup menu
    // (Linux) deliver the request here for the in-window
    // fallback in src/edit_menu.rs.
    .on_field_menu(|s: &mut State, req: rune::FieldMenuRequest, _tx: &mut Tx| {
        let masked = edit_menu::masked_field(s, req.field_key());
        s.edit_menu = Some(edit_menu::OpenMenu::from_request(&req, masked));
    })
    // `koko://` links: the launch link and every forwarded
    // later launch (single-instance). Prompt links prefill
    // a draft, never send; toast activations queue as
    // notification clicks for the poll loop.
    .on_open_url(|s: &mut State, url: &str, _tx: &mut Tx| {
        if notify::click_from_url(url) {
            return;
        }
        if let Some(link) = features::parse_prompt_link(url) {
            open_prompt_link(s, link);
        }
    })
    .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn thread_status_label_follows_glyph_precedence() {
        // v1 statusLabel.ts at f568c48, mapped to rune Status.
        assert_eq!(
            thread_status_label(Status::Pending, ReadState::Unread, None),
            Some("Pending approval")
        );
        assert_eq!(
            thread_status_label(Status::Running, ReadState::Unread, None),
            Some("Working")
        );
        assert_eq!(
            thread_status_label(Status::Failed, ReadState::Unread, None),
            Some("Failed")
        );
        assert_eq!(
            thread_status_label(Status::Pinned, ReadState::Unread, None),
            Some("Unread")
        );
        assert_eq!(
            thread_status_label(Status::Idle, ReadState::Unread, None),
            Some("Unread")
        );
        assert_eq!(
            thread_status_label(Status::Pinned, ReadState::Read, None),
            Some("Pinned")
        );
        assert_eq!(
            thread_status_label(Status::Idle, ReadState::Read, None),
            None
        );
        // Damaged beats Failed/Unread/Pinned, loses to
        // Pending/Working (v1 9f61367 statusLabel).
        let damaged = Some(daemon::ThreadProblem::StoredEventUnreadable);
        assert_eq!(
            thread_status_label(Status::Failed, ReadState::Unread, damaged),
            Some("Damaged")
        );
        assert_eq!(
            thread_status_label(Status::Pinned, ReadState::Read, damaged),
            Some("Damaged")
        );
        assert_eq!(
            thread_status_label(Status::Pending, ReadState::Read, damaged),
            Some("Pending approval")
        );
        assert_eq!(
            thread_status_label(Status::Running, ReadState::Read, damaged),
            Some("Working")
        );
    }

    #[test]
    fn space_attention_is_strongest_claim_in_space() {
        // v1 RailSpaces attentionKey: per-space strongest
        // claim via the thread's project; recents claim
        // no space; dismissals lift blocked/failed.
        let mut s = State::default();
        s.projects[0].space_id = Some("sp-work".to_owned());
        s.projects[1].space_id = Some("sp-play".to_owned());
        s.projects[0].threads[1].unread = true;
        assert_eq!(space_attention(&s, "sp-work"), Some(2), "done");
        assert_eq!(space_attention(&s, "sp-play"), None, "expired seed failure");
        let now = daemon::now_unix();
        s.projects[1].threads[0].id = "t-failed".to_owned();
        s.projects[1].threads[0].updated_at = daemon::rfc3339_utc(now - 60);
        s.projects[1].threads[0].last_seq = 5;
        assert_eq!(space_attention(&s, "sp-play"), Some(1), "failed");
        s.projects[1].threads[1].status = Status::Pending;
        assert_eq!(space_attention(&s, "sp-play"), Some(0), "blocked wins");
        s.projects_ui.dismissals.insert("t-failed".to_owned(), 5);
        s.projects[1].threads[1].status = Status::Idle;
        assert_eq!(space_attention(&s, "sp-play"), None, "dismissed");
        s.recents[0].status = Status::Pending;
        assert_eq!(
            space_attention(&s, "sp-work"),
            Some(2),
            "recent claims none"
        );
    }

    #[test]
    fn attention_rank_matches_v1_expiry_and_snooze() {
        // Seed state: only the expired failed row claims
        // nothing, so the bell is bare (requests/sidebar
        // refs); the pending fixture claims blocked.
        let s = State::default();
        let now = daemon::now_unix();
        let failed = &s.projects[1].threads[0];
        assert_eq!(failed.status, Status::Failed);
        assert_eq!(
            attention_rank(failed, now, None),
            None,
            "seed failure expired"
        );
        let mut th = failed.clone();
        th.updated_at = daemon::rfc3339_utc(now - 3600);
        assert_eq!(attention_rank(&th, now, None), Some(1), "fresh failure");
        th.updated_at = daemon::rfc3339_utc(now - 4 * 3600);
        assert_eq!(attention_rank(&th, now, None), None, "four-hour bound");
        th.updated_at = "junk".to_owned();
        assert_eq!(
            attention_rank(&th, now, None),
            Some(1),
            "unreadable stamp keeps"
        );
        th.snoozed = true;
        assert_eq!(attention_rank(&th, now, None), None, "snoozed failed");
        th.status = Status::Pending;
        assert_eq!(attention_rank(&th, now, None), Some(0), "blocked wakes");
        th.parent_thread_id = Some("p".to_owned());
        assert_eq!(attention_rank(&th, now, None), None, "children never ask");
        th.parent_thread_id = None;
        th.status = Status::Idle;
        th.unread = true;
        assert_eq!(attention_rank(&th, now, None), None, "snoozed unread");
        th.snoozed = false;
        assert_eq!(attention_rank(&th, now, None), Some(2), "done");
        th.archived = true;
        assert_eq!(attention_rank(&th, now, None), None, "archived");
        // Dismissal lifts blocked/failed until newer
        // events pass it; done is cleared by reading.
        th.archived = false;
        th.status = Status::Pending;
        th.unread = false;
        th.last_seq = 10;
        assert_eq!(attention_rank(&th, now, Some(10)), None, "dismissed");
        th.last_seq = 11;
        assert_eq!(attention_rank(&th, now, Some(10)), Some(0), "newer event");
        th.status = Status::Idle;
        th.unread = true;
        assert_eq!(attention_rank(&th, now, Some(99)), Some(2), "done stands");
    }

    #[test]
    fn bell_dismiss_all_and_below_fold_pill() {
        let mut s = State::default();
        // Seed pending fixture claims; dismiss-all waves
        // it off and clears unread, mentions survive.
        s.projects[0].threads[0].status = Status::Pending;
        s.projects[0].threads[0].id = "pending".to_owned();
        s.projects[0].threads[0].last_seq = 5;
        s.recents[0].id = "recent".to_owned();
        s.recents[0].unread = true;
        s.projects_ui.mentions.push(attention::MentionReminder {
            id: "g:m".to_owned(),
            group_id: "g".to_owned(),
            message_id: "m".to_owned(),
            seq: 1,
            preview: "@you".to_owned(),
            at: "2026-12-27T00:00:00Z".to_owned(),
        });
        assert_eq!(bell_top(&s), Some(0));
        dismiss_all_attention(&mut s);
        assert_eq!(s.projects_ui.dismissals.get("pending"), Some(&5));
        assert!(!s.recents[0].unread, "unread swept");
        assert_eq!(s.projects_ui.mentions.len(), 1, "mentions survive");
        assert_eq!(bell_top(&s), None);
        // Below-fold: waiting below beats unread below;
        // no visible anchor names nothing.
        let now = daemon::now_unix();
        let mut waiting = s.projects[0].threads[0].clone();
        waiting.id = "w".to_owned();
        waiting.title = "Waiting".to_owned();
        waiting.last_seq = 6;
        let mut unread = s.recents[0].clone();
        unread.unread = true;
        let rows = vec![
            (Some(&unread), true),
            (Some(&unread), false),
            (Some(&waiting), false),
        ];
        let below =
            attention::below_fold(&rows, &s.projects_ui.dismissals, now).expect("waiting below");
        assert!(below.waiting && below.count == 1 && below.title == "Waiting");
        let unanchored = vec![(Some(&waiting), false)];
        assert!(attention::below_fold(&unanchored, &s.projects_ui.dismissals, now).is_none());
    }

    #[test]
    fn pack_colours_are_muted_ink_except_selection_fill() {
        let light = Tokens::of(Mode::Light);
        let dark = Tokens::of(Mode::Dark);
        assert_eq!(light.pack(0x006C_B4EE), light.dim(0.72));
        assert_eq!(dark.pack(0x00FE_C844), dark.dim(0.72));
        assert_eq!(light.pack(0x00D7_E3E8), hue(0x00D7_E3E8));
        assert_eq!(dark.pack(0x00D7_E3E8), hue(0x0049_4E3E));
    }

    #[test]
    fn muted_scales_the_muted_ink_not_the_fraction() {
        // v1 muted(t, f) = ink (0.598 light / 0.58
        // dark) * f; dim(f) paints far too strong.
        let light = Tokens::of(Mode::Light);
        let dark = Tokens::of(Mode::Dark);
        assert_eq!(light.muted(0.58), light.dim(0.598 * 0.58));
        assert_eq!(dark.muted(0.48), dark.dim(0.58 * 0.48));
        assert_eq!(light.muted(1.0), light.dim(0.598));
    }

    #[test]
    fn dark_accent_is_lime_light_stays_blue() {
        let light = Tokens::of(Mode::Light);
        let dark = Tokens::of(Mode::Dark);
        assert_eq!(dark.accent(), hue(0x00D8_F795));
        assert_eq!(dark.accent_fg(), hue(0x00D8_F795));
        assert_eq!(dark.on_accent(), hue(0x0015_1515));
        assert_eq!(light.accent(), hue(0x0001_69CC));
        assert_eq!(light.accent_fg(), hue(0x0001_60BD));
        assert_eq!(light.on_accent(), Color::WHITE);
        assert_eq!(dark.rail_selected, hue(0x0049_4E3E));
        assert_eq!(light.rail_selected, hue(0x00D7_E3E8));
    }

    #[test]
    fn seed_is_three_projects_ten_threads_selected_checkout() {
        let s = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        assert_eq!(s.projects.len(), 3);
        assert_eq!(s.thread_count(), 10);
        assert_eq!(selected_title(&s), "Fix the flaky checkout test");
    }

    #[test]
    fn wt_merge_menu_gated_on_feature_and_worktree() {
        let mut s = State::default();
        // Seed thread: no worktree, no feature -> no row.
        assert!(wt_merge_target(&s).is_none());
        let idx = s.selected;
        let thread = s.thread_at_mut(idx).unwrap();
        thread.id = "t1".to_owned();
        thread.worktree_branch = Some("koko/t1".to_owned());
        // Worktree alone is not enough (older kokod).
        assert!(wt_merge_target(&s).is_none());
        s.features.local_features = vec![wt_merge::FEATURE.to_owned()];
        assert_eq!(
            wt_merge_target(&s),
            Some(("t1".to_owned(), None, Some("koko/t1".to_owned())))
        );
        // Remote thread: hidden until its daemon's
        // features are read (named owed).
        s.thread_at_mut(idx).unwrap().machine_id = Some("m2".to_owned());
        assert!(wt_merge_target(&s).is_none());
        s.thread_at_mut(idx).unwrap().machine_id = None;
        s.new_chat = true;
        assert!(wt_merge_target(&s).is_none());
    }

    #[test]
    fn composer_fill_translucent_gates() {
        let light = Tokens::of(Mode::Light);
        let dark = Tokens::of(Mode::Dark);
        // Solid underlay: the solid token, both variants.
        assert_eq!(
            composer_fill(ComposerUnderlay::Solid, light),
            light.composer
        );
        assert_eq!(composer_fill(ComposerUnderlay::Solid, dark), dark.composer);
        // Backdrop/sidebar-only tint alphas.
        assert_eq!(composer_fill(ComposerUnderlay::Tint, light).a, 0.86);
        assert_eq!(composer_fill(ComposerUnderlay::Tint, dark).a, 0.82);
        // Whole-window glass: frostMenu recipe, surface
        // opacity scales over the 55/70 default, cap 1.
        assert_eq!(composer_fill(ComposerUnderlay::Glass(None), dark).a, 0.66);
        assert_eq!(
            composer_fill(ComposerUnderlay::Glass(Some(35)), light).a,
            0.36
        );
        assert_eq!(
            composer_fill(ComposerUnderlay::Glass(Some(100)), dark).a,
            1.0
        );
    }

    #[test]
    fn window_material_opacity_paints_coats() {
        // Solid (seeded): tokens untouched.
        let solid = Tokens::of(Mode::Dark).with_material(settings::VariantMaterial::SEEDED);
        assert_eq!(solid.sidebar.a, 1.0);
        assert_eq!(solid.content.a, 1.0);
        // Translucent sidebar-only (v1 default): sidebar
        // coat at its opacity, content opaque.
        let mut mat = settings::VariantMaterial::SEEDED;
        mat.translucent = true;
        let glass = Tokens::of(Mode::Dark).with_material(mat);
        assert_eq!(glass.sidebar.a, 0.8);
        assert_eq!(glass.content.a, 1.0);
        assert_eq!(glass.frame.a, 1.0, "frame coat stays opaque");
        // Whole-window: content coat follows its slider.
        mat.content_opacity = 90;
        let glass = Tokens::of(Mode::Light).with_material(mat);
        assert_eq!(glass.sidebar.a, 0.8);
        assert_eq!(glass.content.a, 0.9);
    }

    #[test]
    fn composer_shapes_place_footer_controls() {
        // Attached/flat: add + send in the editor row.
        // Legacy: both move into the footer inside the
        // card, below the editor (v1 legacyControls).
        for (style, in_footer) in [(0, false), (1, false), (2, true)] {
            let mut state = State::default();
            seed_composer(&mut state, Mode::Light);
            state.settings.composer_style = style;
            let env = Env {
                system_dark: false,
                scale: 1.0,
            };
            let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
            rt.frame(0.0);
            let (_, editor_y) = rt.find("composer-editor").expect("editor");
            let (_, add_y) = rt.find("composer-add").expect("add");
            let (_, send_y) = rt.find("send").expect("send");
            let (_, perm_y) = rt.find("permission-chip").expect("permission");
            if in_footer {
                assert!(
                    add_y > editor_y + 20.0,
                    "legacy add in footer: {add_y} vs {editor_y}"
                );
                assert!(send_y > editor_y + 20.0, "legacy send in footer");
                assert!((perm_y - add_y).abs() < 20.0, "legacy permission with add");
            } else {
                assert!(
                    (add_y - editor_y).abs() < 20.0,
                    "style {style} add in editor row"
                );
                assert!(
                    (send_y - editor_y).abs() < 20.0,
                    "style {style} send in editor row"
                );
                assert!(perm_y > editor_y + 20.0, "style {style} permission in tab");
            }
        }
    }

    #[test]
    fn composer_style_cards_offer_all_three_shapes() {
        // Settings > Appearance > Workspace: v1's three
        // preview cards, Legacy included (the old 2-way
        // segmented painted it as Flat).
        let mut state = State::default();
        state.settings.open = true;
        state.settings.tab = settings::APPEARANCE_TAB;
        state.settings.appearance_page = 4;
        state.settings.composer_style = 2;
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let mut xs = Vec::new();
        for key in [
            "settings-composer-attached",
            "settings-composer-flat",
            "settings-composer-legacy",
        ] {
            let (x, _) = rt.find(key).expect(key);
            xs.push(x);
        }
        assert!(
            xs[0] < xs[1] && xs[1] < xs[2],
            "cards left to right: {xs:?}"
        );
    }

    #[test]
    fn settle_select_popover_aligns_over_trigger() {
        // Threads settle rows (r52): the popover's
        // selected row sits over its trigger
        // (v1 alignItemWithTrigger), 210 wide ending
        // 1px right of the 190 trigger.
        for (menu, trigger, selected) in [
            (settings::SelectMenu::OlderAfter, "settings-older-after", 5),
            (
                settings::SelectMenu::ArchiveSettledAfter,
                "settings-archive-settled-after",
                1,
            ),
        ] {
            let mut state = State::default();
            state.settings.open = true;
            state.settings.tab = 0;
            state.settings.older_after = Some("seven_days".to_owned());
            state.settings.archive_settled_after = Some("seven_days".to_owned());
            state.settings.toggle_select_menu(menu);
            let env = Env {
                system_dark: false,
                scale: 1.0,
            };
            let mut rt = Runtime::new(state, view, (1280.0, 1400.0), env);
            rt.frame(0.0);
            let (tx, ty) = rt.find(trigger).expect(trigger);
            let key = format!("settings-select-option-{selected}");
            let (ox, oy) = rt.find(&key).expect(&key);
            assert!(
                (oy - ty).abs() < 6.0,
                "{trigger}: option y {oy} vs trigger y {ty}"
            );
            // Centres: popup (210) right edge sits 1px
            // right of the trigger (190) right edge.
            assert!(
                ((ox + 105.0) - (tx + 95.0) - 1.0).abs() < 2.0,
                "{trigger}: option x {ox} vs trigger x {tx}"
            );
        }
    }

    #[test]
    fn threads_notes_select_popovers_align_over_triggers() {
        // Title agent / stop-silent / global notes
        // (r53): selected popover row over its trigger,
        // with and without the settle rows between.
        for (menu, trigger, selected, settle, idle) in [
            (
                settings::SelectMenu::TitleAgent,
                "settings-title-agent",
                0,
                true,
                "provider_default",
            ),
            (
                settings::SelectMenu::TitleAgent,
                "settings-title-agent",
                0,
                false,
                "off",
            ),
            (
                settings::SelectMenu::AcpIdleLimit,
                "settings-acp-idle-limit",
                0,
                true,
                "provider_default",
            ),
            (
                settings::SelectMenu::AcpIdleLimit,
                "settings-acp-idle-limit",
                8,
                false,
                "off",
            ),
            (
                settings::SelectMenu::GlobalNotes,
                "settings-global-notes",
                0,
                true,
                "provider_default",
            ),
        ] {
            let mut state = State::default();
            state.settings.open = true;
            state.settings.tab = 0;
            state.settings.acp_idle_limit = idle.to_owned();
            if settle {
                state.settings.older_after = Some("seven_days".to_owned());
                state.settings.archive_settled_after = Some("never".to_owned());
            }
            state.settings.toggle_select_menu(menu);
            let env = Env {
                system_dark: false,
                scale: 1.0,
            };
            let mut rt = Runtime::new(state, view, (1280.0, 1600.0), env);
            rt.frame(0.0);
            let (_, ty) = rt.find(trigger).expect(trigger);
            let key = format!("settings-select-option-{selected}");
            let (_, oy) = rt.find(&key).expect(&key);
            assert!(
                (oy - ty).abs() < 6.0,
                "{trigger} settle={settle} idle={idle}: option y {oy} vs trigger y {ty}"
            );
        }
    }

    #[test]
    fn projects_select_popovers_align_over_triggers() {
        // Projects pane (r55): each popover's selected
        // row sits over its 190 trigger, with and
        // without the auto-settle row. Options/anchor
        // come from the pane itself via a trigger
        // press simulated by opening with the pane's
        // snapshot shape; here we open through the
        // same toggle the press calls, using the
        // centres the pane computes.
        for (menu, trigger, selected, older) in [
            (
                settings::SelectMenu::ProjectPick,
                "projects-select",
                0,
                true,
            ),
            (
                settings::SelectMenu::ProjectOlderAfter,
                "projects-older-after",
                0,
                true,
            ),
            (
                settings::SelectMenu::ProjectSettleAfter,
                "projects-settle-after",
                0,
                true,
            ),
            (
                settings::SelectMenu::ProjectSettleAfter,
                "projects-settle-after",
                0,
                false,
            ),
            (
                settings::SelectMenu::ProjectPick,
                "projects-select",
                0,
                false,
            ),
        ] {
            let mut state = State::default();
            state.settings.open = true;
            state.settings.tab = settings::PROJECTS_TAB;
            if older {
                state.settings.older_after = Some("seven_days".to_owned());
            }
            // Render once closed so the pane paints its
            // triggers, then open with the pane centre
            // formula (below_settle + rows above).
            let below_settle = 30.0 + 121.4 + 102.8 + 102.8 + 80.4;
            let center = match menu {
                settings::SelectMenu::ProjectPick => {
                    -(below_settle + 102.8 + if older { 102.8 } else { 0.0 } + 30.0)
                }
                settings::SelectMenu::ProjectOlderAfter => -(below_settle + 1.0 + 50.9) - 102.8,
                _ => -(below_settle + 1.0 + 50.9),
            };
            let options = match menu {
                settings::SelectMenu::ProjectPick => state
                    .projects
                    .iter()
                    .map(|p| (p.name.clone(), p.name.clone()))
                    .collect(),
                settings::SelectMenu::ProjectOlderAfter => {
                    std::iter::once(("inherit".to_owned(), "Use the general setting".to_owned()))
                        .chain(
                            [("never", "Never"), ("one_day", "1 day")]
                                .iter()
                                .map(|(v, l)| ((*v).to_owned(), (*l).to_owned())),
                        )
                        .collect()
                }
                _ => vec![("never".to_owned(), "Only when archived".to_owned())],
            };
            state.settings.toggle_dynamic_select_menu(
                menu,
                options,
                selected,
                String::new(),
                center,
            );
            let env = Env {
                system_dark: false,
                scale: 1.0,
            };
            let mut rt = Runtime::new(state, view, (1280.0, 1600.0), env);
            rt.frame(0.0);
            let (tx, ty) = rt.find(trigger).expect(trigger);
            let key = format!("settings-select-option-{selected}");
            let (ox, oy) = rt.find(&key).expect(&key);
            assert!(
                (oy - ty).abs() < 6.0,
                "{trigger} older={older}: option y {oy} vs trigger y {ty}"
            );
            assert!(
                ((ox + 105.0) - (tx + 95.0) - 1.0).abs() < 2.0,
                "{trigger}: option x {ox} vs trigger x {tx}"
            );
        }
    }

    #[test]
    fn composer_send_gate_busy_and_settle() {
        let mut s = State::default();
        assert!(!can_send(&s), "empty draft cannot send");
        send(&mut s);
        assert!(s.sent.is_empty());
        s.draft = TextEdit::new("hello");
        assert!(can_send(&s));
        // No client: not sent, draft kept, failure named.
        send(&mut s);
        assert!(s.sent.is_empty());
        assert_eq!(s.draft.text, "hello");
        assert!(s.send_error.is_some());
        // Uploading attachment blocks the gate.
        s.attachments.push(Attachment {
            key: 9,
            name: "a.png".to_owned(),
            image: true,
            state: AttachState::Uploading,
            borrowed: false,
        });
        assert!(!can_send(&s), "uploading chip blocks send");
        s.apply(daemon::Event::UploadSettled {
            key: 9,
            result: Ok(daemon::AssetRow {
                id: "asset-1".to_owned(),
                name: "a.png".to_owned(),
                media_type: "image/png".to_owned(),
                size: 3,
            }),
        });
        assert!(can_send(&s));
        // With a client: command carries the ready asset,
        // busy until settle, clear only on success.
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        s.new_chat = true;
        send(&mut s);
        assert!(s.send_busy);
        assert!(!can_send(&s), "busy blocks resend");
        let daemon::Command::Send(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected send command");
        };
        assert_eq!(req.thread_id, None, "new chat creates");
        assert_eq!(req.text, "hello");
        assert_eq!(req.attachments.len(), 1);
        assert_eq!(req.attachments[0].asset_id, "asset-1");
        // Error settle: draft + chips kept, error named.
        s.apply(daemon::Event::SendSettled(Err("thread is busy".to_owned())));
        assert!(!s.send_busy);
        assert_eq!(s.draft.text, "hello");
        assert_eq!(s.attachments.len(), 1);
        assert!(s.send_error.as_deref().unwrap().contains("thread is busy"));
        // Success settle: clears what was sent, records it,
        // opens the created thread. Typing/attaching while
        // busy is the next draft and survives the settle.
        send(&mut s);
        s.draft = TextEdit::new("next draft");
        s.attachments.push(Attachment {
            key: 10,
            name: "b.png".to_owned(),
            image: true,
            state: AttachState::Uploading,
            borrowed: false,
        });
        s.apply(daemon::Event::SendSettled(Ok(daemon::SendOutcome {
            thread_id: "t-new".to_owned(),
            queued: false,
        })));
        assert_eq!(s.sent, vec!["hello".to_owned()]);
        assert_eq!(s.draft.text, "next draft");
        assert_eq!(s.attachments.len(), 1);
        assert_eq!(s.attachments[0].key, 10);
        assert_eq!(s.open_thread, "t-new");
        assert_eq!(s.pending_open.as_deref(), Some("t-new"));
    }

    #[test]
    fn group_attach_uploads_in_order_and_settles_whole() {
        let mut s = State::default();
        let dir =
            std::env::temp_dir().join(format!("koko-r45-group-attach-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let one = dir.join("one.md");
        let two = dir.join("two.txt");
        std::fs::write(&one, b"# one").unwrap();
        std::fs::write(&two, b"two").unwrap();
        // No daemon: the batch refuses named, no chips.
        begin_group_attach(&mut s, vec![one.clone()]);
        assert!(!s.pals_ui.group_uploading);
        assert!(s.group_attach.is_none());
        assert_eq!(
            s.pals_ui.group_error.as_deref(),
            Some("Not connected to kokod.")
        );
        // With a client: one upload at a time, in pick
        // order; chips land only when the batch does.
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        begin_group_attach(&mut s, vec![one, two]);
        assert!(s.pals_ui.group_uploading);
        assert_eq!(s.pals_ui.group_error, None);
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected upload command");
        };
        assert_eq!(req.name, "one.md");
        assert_eq!(req.media_type, "text/markdown");
        assert!(commands_rx.try_recv().is_err(), "second waits");
        s.apply(daemon::Event::UploadSettled {
            key: req.key,
            result: Ok(daemon::AssetRow {
                id: "asset-one".to_owned(),
                name: "one.md".to_owned(),
                media_type: "text/markdown".to_owned(),
                size: 5,
            }),
        });
        assert!(s.pals_ui.group_attachments.is_empty(), "batch not whole");
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected second upload");
        };
        assert_eq!(req.name, "two.txt");
        s.apply(daemon::Event::UploadSettled {
            key: req.key,
            result: Ok(daemon::AssetRow {
                id: "asset-two".to_owned(),
                name: "two.txt".to_owned(),
                media_type: "text/plain".to_owned(),
                size: 3,
            }),
        });
        assert!(!s.pals_ui.group_uploading);
        assert!(s.group_attach.is_none());
        assert_eq!(
            s.pals_ui
                .group_attachments
                .iter()
                .map(|a| a.asset_id.as_str())
                .collect::<Vec<_>>(),
            ["asset-one", "asset-two"]
        );
        // A refused upload drops its batch, held chips stay.
        let three = dir.join("three.txt");
        std::fs::write(&three, b"three").unwrap();
        begin_group_attach(&mut s, vec![three]);
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected third upload");
        };
        s.apply(daemon::Event::UploadSettled {
            key: req.key,
            result: Err("Upload failed (413)".to_owned()),
        });
        assert_eq!(s.pals_ui.group_attachments.len(), 2);
        assert_eq!(
            s.pals_ui.group_error.as_deref(),
            Some("Upload failed (413)")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn composer_running_delivery_queues_by_default() {
        let mut s = State::default();
        s.projects.clear();
        s.recents.truncate(1);
        s.recents[0].id = "t-run".to_owned();
        s.recents[0].status = Status::Running;
        s.selected = 0;
        s.open_thread = "t-run".to_owned();
        s.new_chat = false;
        s.transcript = vec![transcript::Turn {
            turn_id: "turn-9".to_owned(),
            ..transcript::Turn::default()
        }];
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        let sent_req = |s: &mut State| {
            s.draft = TextEdit::new("follow up");
            send(s);
            s.send_busy = false;
            let daemon::Command::Send(req) = commands_rx.try_recv().unwrap() else {
                unreachable!("expected send command");
            };
            req
        };
        // Running + no pick: queues, never steers (v1 #249).
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Queue);
        assert_eq!(req.thread_id.as_deref(), Some("t-run"));
        assert!(!req.message_id.is_empty());
        // Steer picked + steerable agent: steers, naming
        // the running turn.
        s.delivery_steer = true;
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Steer);
        assert_eq!(req.expected_turn_id.as_deref(), Some("turn-9"));
        // Non-steerable agent queues even when picked.
        s.agent = 2; // opencode
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Queue);
        // Another thread resets the pick to Queue.
        s.agent = 1; // claude-code
        s.recents[0].id = "t-other".to_owned();
        s.open_thread = "t-other".to_owned();
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Queue);
        assert!(!s.delivery_steer);
        // ⌘↵ chord steers one send without changing
        // the Queue pick (v1 effectiveSteer override).
        s.draft = TextEdit::new("steer this");
        assert!(send_chord(&mut s));
        s.send_busy = false;
        let daemon::Command::Send(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected send command");
        };
        assert_eq!(req.delivery, daemon::Delivery::Steer);
        assert!(!s.delivery_steer, "chord leaves the pick");
        // Menu pick: Steer sticks for Enter, menu closes.
        s.delivery_menu_open = true;
        pick_delivery(&mut s, DeliveryPick::Steer);
        assert!(s.delivery_steer && !s.delivery_menu_open);
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Steer);
        pick_delivery(&mut s, DeliveryPick::Queue);
        let req = sent_req(&mut s);
        assert_eq!(req.delivery, daemon::Delivery::Queue);
        // Queued settle re-reads the tray and clears draft.
        s.features.queue_requested = true;
        s.draft = TextEdit::new("follow up");
        s.send_text = "follow up".to_owned();
        s.apply(daemon::Event::SendSettled(Ok(daemon::SendOutcome {
            thread_id: "t-other".to_owned(),
            queued: true,
        })));
        assert!(!s.features.queue_requested, "tray re-reads");
        assert!(s.draft.text.is_empty());
    }

    #[test]
    fn stop_button_and_escape_interrupt_running_turn() {
        // v1 #735: running composer button is Stop and
        // plain Escape stops, both `threads.interrupt`
        // once; nearer Escape claims win.
        let mut s = State::default();
        s.projects.clear();
        s.recents.truncate(1);
        s.recents[0].id = "t-run".to_owned();
        s.recents[0].status = Status::Running;
        s.selected = 0;
        s.open_thread = "t-run".to_owned();
        s.new_chat = false;
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        assert!(escape_stops_turn(&s));
        s.rest.find_open = true;
        assert!(!escape_stops_turn(&s), "find claims Escape first");
        s.rest.find_open = false;
        s.picker_open = true;
        assert!(!escape_stops_turn(&s), "open menu claims Escape");
        s.picker_open = false;
        stop_turn(&mut s);
        assert!(s.stopping);
        let daemon::Command::Interrupt { thread_id } = commands_rx.try_recv().unwrap() else {
            unreachable!("expected interrupt command");
        };
        assert_eq!(thread_id, "t-run");
        stop_turn(&mut s);
        assert!(
            commands_rx.try_recv().is_err(),
            "no second interrupt while stopping"
        );
        // Idle thread: Escape does not stop anything.
        s.stopping = false;
        s.recents[0].status = Status::Idle;
        assert!(!escape_stops_turn(&s));
    }

    #[test]
    fn prompt_recall_walks_sent_prompts_and_restores_draft() {
        // v1 ↑/↓ recall: empty composer recalls
        // the newest sent prompt, ↑ walks older
        // (consumed at the oldest), ↓ walks back
        // and past the newest restores the draft
        // browsing started from. A typed draft,
        // the new-chat surface, and a held secret
        // never start the walk.
        let mut s = State::default();
        s.projects.clear();
        s.recents.truncate(1);
        s.recents[0].id = "t-recall".to_owned();
        s.selected = 0;
        s.open_thread = "t-recall".to_owned();
        s.new_chat = false;
        s.transcript = ["first prompt", "second @src/app.ts"]
            .iter()
            .enumerate()
            .map(|(index, prompt)| transcript::Turn {
                id: format!("m{}", index + 1),
                user: (*prompt).to_owned(),
                prompt: (*prompt).to_owned(),
                ..transcript::Turn::default()
            })
            .collect();
        s.draft = TextEdit::default();
        assert!(recall_step(&mut s, recall::Dir::Up));
        assert_eq!(s.draft.text, "second @src/app.ts");
        assert!(recall_step(&mut s, recall::Dir::Up));
        assert_eq!(s.draft.text, "first prompt");
        assert!(
            recall_step(&mut s, recall::Dir::Up),
            "oldest ↑ consumed, caret stays"
        );
        assert_eq!(s.draft.text, "first prompt");
        assert!(recall_step(&mut s, recall::Dir::Down));
        assert_eq!(s.draft.text, "second @src/app.ts");
        assert!(recall_step(&mut s, recall::Dir::Down));
        assert_eq!(s.draft.text, "", "starting draft restored");
        assert!(
            !recall_step(&mut s, recall::Dir::Down),
            "not browsing: caret key"
        );
        // Typed draft: ↑ moves the caret, no walk.
        s.draft = TextEdit::new("typing");
        assert!(!recall_step(&mut s, recall::Dir::Up));
        assert_eq!(s.draft.text, "typing");
        // Editing a recalled prompt ends the walk.
        s.draft = TextEdit::default();
        assert!(recall_step(&mut s, recall::Dir::Up));
        s.draft = TextEdit::new("second @src/app.ts!");
        assert!(!recall_step(&mut s, recall::Dir::Down));
        // New-chat surface has no history.
        s.new_chat = true;
        s.draft = TextEdit::default();
        assert!(!recall_step(&mut s, recall::Dir::Up));
        s.new_chat = false;
        // A held secret claims the composer keys.
        s.secret_queue.push(HeldSecret {
            secret_match: secret::SecretMatch {
                start: 0,
                end: 0,
                value: "sk-test".to_owned(),
                provider: "a key",
                name: "TEST_KEY".to_owned(),
            },
            naming: false,
        });
        assert!(!recall_step(&mut s, recall::Dir::Up));
    }

    #[test]
    fn skill_completion_pick_insert_and_send_hold() {
        // v1 #857: $ lists skills, Enter picks the
        // $name token, Shift+Enter reads the body
        // in as editable text (front matter out),
        // and Send waits while the read runs.
        let mut s = State {
            new_chat: true,
            ..State::default()
        };
        let (commands_tx, _commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        let context = skill_context(&s);
        s.skills.catalog_key = context.key;
        s.skills.catalog = skill_text::parse_skills(&serde_json::json!({"skills": [
            {"name": "release-notes", "description": "Draft release notes", "path": "/skills/release-notes", "scope": "user", "enabled": true},
            {"name": "review", "description": "Review code", "path": "/skills/review", "scope": "user", "enabled": true},
        ]}));
        let key = |key: Key, shift: bool| KeyEvent {
            key,
            mods: rune::Mods {
                shift,
                ..rune::Mods::default()
            },
        };
        // Enter picks the highlighted skill token.
        s.draft = TextEdit::new("Please $rel");
        s.draft.set_caret(s.draft.text.len());
        assert!(skill_menu(&s).is_some());
        assert!(skill_menu_key(&mut s, &key(Key::Enter, false)));
        assert_eq!(s.draft.text, "Please $release-notes ");
        // Shift+Enter queues skills.read and holds Send.
        s.draft = TextEdit::new("Please $rel");
        s.draft.set_caret(s.draft.text.len());
        assert!(skill_menu_key(&mut s, &key(Key::Enter, true)));
        assert_eq!(s.skills.inserting.as_deref(), Some("/skills/release-notes"));
        let Some(skill_text::Call::Read { path, typed, .. }) = s.skills.outbox.first().cloned()
        else {
            unreachable!("expected skills.read call");
        };
        assert_eq!(path, "/skills/release-notes");
        assert_eq!(typed, "$rel");
        send(&mut s);
        assert_eq!(
            s.send_error.as_deref(),
            Some("The skill text is still loading. Send once it is in the draft.")
        );
        assert_eq!(s.draft.text, "Please $rel", "draft intact while held");
        // The read lands: body replaces the trigger.
        let call = s.skills.outbox.remove(0);
        s.apply(daemon::Event::SkillText {
            call: Box::new(call),
            result: Ok(serde_json::json!({"read": {
                "content": "---\nname: release-notes\n---\n\n# Release notes\n\nDraft them.\n",
                "truncated": false,
                "binary": false,
            }})),
        });
        assert_eq!(s.draft.text, "Please # Release notes\n\nDraft them.");
        assert!(s.skills.inserting.is_none());
        // Escape dismisses that trigger; a fresh
        // trigger elsewhere lists again.
        s.draft = TextEdit::new("$rev");
        s.draft.set_caret(4);
        assert!(skill_menu_key(&mut s, &key(Key::Escape, false)));
        assert!(skill_menu(&s).is_none());
        s.draft = TextEdit::new("x $rev");
        s.draft.set_caret(6);
        assert!(skill_menu(&s).is_some());
    }

    #[test]
    fn catalog_replaces_seeded_picker_and_keeps_agent_kind() {
        let mut s = State::default();
        assert_eq!(agent_name(&s, 1), "Claude Code", "seeded rail first");
        s.apply(daemon::Event::Providers(vec![
            daemon::ProviderRow {
                kind: "codex".to_owned(),
                display_name: "Codex".to_owned(),
                available: true,
                unavailable_reason: None,
                version: None,
                binary_path: None,
                supported_efforts: vec!["low".to_owned()],
                models: vec![daemon::ModelRow {
                    id: "gpt-x".to_owned(),
                    display_name: "GPT-X".to_owned(),
                    description: "live".to_owned(),
                    provider: None,
                    efforts: vec!["low".to_owned(), "high".to_owned()],
                    default_effort: Some("high".to_owned()),
                    is_default: true,
                }],
                instances: vec!["work".to_owned()],
            },
            daemon::ProviderRow {
                kind: "claude-code".to_owned(),
                display_name: "Claude Code".to_owned(),
                available: false,
                unavailable_reason: Some("not installed".to_owned()),
                version: None,
                binary_path: None,
                supported_efforts: Vec::new(),
                models: Vec::new(),
                instances: Vec::new(),
            },
        ]));
        assert_eq!(agent_count(&s), 2);
        assert_eq!(s.agent, 1, "claude-code kept by kind");
        let choices = models_for(&s, 0);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].id, "gpt-x");
        assert_eq!(agent_instance(&s, 0), "work");
        assert_eq!(agent_instance(&s, 1), "default");
    }

    #[test]
    fn lane_c_slash_commands_and_prompt_links() {
        let mut s = State {
            conn: daemon::Conn::Connected,
            open_thread: "t1".to_owned(),
            ..State::default()
        };
        // /btw queues an aside card + call, never a send.
        s.draft = TextEdit::new("/btw why is it slow?");
        send(&mut s);
        assert!(s.draft.text.is_empty());
        assert_eq!(s.features.asides_of("t1").len(), 1);
        assert!(matches!(
            s.features.outbox.last(),
            Some(features::Call::Aside { question, .. }) if question == "why is it slow?"
        ));
        assert!(!s.send_busy, "aside is not a message send");
        // Bare /btw names itself and keeps the draft.
        s.draft = TextEdit::new("/btw");
        send(&mut s);
        assert_eq!(s.draft.text, "/btw");
        assert!(s.send_error.is_some());
        // /goal with a known revision saves directly.
        s.features.goal_thread = "t1".to_owned();
        s.features.goal_loaded = true;
        s.features.goal = Some(features::Goal {
            text: "old".to_owned(),
            paused: false,
            revision: 4,
        });
        s.draft = TextEdit::new("/goal ship the port");
        send(&mut s);
        assert!(matches!(
            s.features.outbox.last(),
            Some(features::Call::GoalSet { text, expected_revision: 4, .. })
                if text == "ship the port"
        ));
        // Bare /goal opens the editor seeded with the goal.
        s.draft = TextEdit::new("/goal");
        send(&mut s);
        assert!(s.features.goal_open);
        assert_eq!(s.features.goal_draft.text, "old");
        // A pasted prompt link prefills a new-chat draft,
        // never sends, and strips invisible characters.
        let href = features::prompt_link_href("fix \u{200b}it", None);
        assert!(paste_into_composer(&mut s, &ClipboardContent::new(href)));
        assert!(s.new_chat);
        assert_eq!(s.draft.text, "fix it");
        assert!(!s.send_busy);
        // Usage + migrate + pair surfaces paint their keys.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        state.rest.page = rest::Page::Usage;
        state.features.usage = features::parse_usage(&serde_json::json!({
            "rows": [{ "key": "claude-code", "turns": 3,
                       "usage": { "input_tokens": 1000, "output_tokens": 500 },
                       "cost_usd": 1.5 }],
            "total": { "key": "", "turns": 3,
                       "usage": { "input_tokens": 1000, "output_tokens": 500 },
                       "cost_usd": 1.5 },
        }));
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("page-usage").is_some(), "usage page paints");
        assert!(rt.find("usage-row-claude-code").is_some());
        // Limits tab paints pooled cards + quota section.
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        state.rest.page = rest::Page::Usage;
        state.features.limits_tab = true;
        state.settings.apply_doc(serde_json::json!({ "usage": {} }));
        state.features.limits = features::parse_limits(&serde_json::json!({
            "providers": [],
            "accounts": [{ "provider": "claude-code", "instance": "work",
                "account_key": "claude-code:a@example.com",
                "limits": [{ "name": "five_hour", "used_percent": 38.0,
                             "window_minutes": 300,
                             "resets_at": 4102444800_i64 },
                            { "name": "weekly", "used_percent": 10.0,
                              "window_minutes": 10080,
                              "resets_at": 4102444800_i64 }],
                "pooled_from": ["laptop", "desktop"],
                "machine_name": "laptop",
                "reset_credits": { "available": 2, "redeemable": true } }],
            "machines": [{ "name": "laptop", "stale": false },
                         { "name": "desktop", "stale": true,
                           "updated_at": "2026-12-23T00:00:00Z" }],
            "account_summaries": [{ "key": "claude-code:a@example.com",
                "provider": { "kind": "claude-code", "instance": "work" },
                "name": "Work", "is_default": true }],
            "quota_sources": [{ "id": "q1", "name": "Team quota",
                "provider": "claude-code", "ok": true }],
            "forecast": { "pools": [{ "provider": "claude-code",
                "window": "weekly", "window_minutes": 10080,
                "short": false, "remaining_percent": 52.0,
                "estimated": true,
                "members": [
                    { "instance": "work", "capacity": "plan",
                      "used_percent": 40.0, "share": 0.5,
                      "exhausted": false },
                    { "instance": "home", "capacity": "plan",
                      "used_percent": 56.0, "share": 0.5,
                      "exhausted": true }] }],
                "headlines": [{ "provider": "claude-code",
                    "window": "weekly", "window_minutes": 10080,
                    "remaining_percent": 52.0, "estimated": true,
                    "accounts": 2, "pools_compared": 1 }] },
        }));
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("usage-limits").is_some(), "limits tab paints");
        assert!(
            rt.find("usage-limit-card-claude-code:a@example.com")
                .is_some(),
            "pooled card paints"
        );
        assert!(rt.find("usage-quota").is_some());
        // Pooled line opens the pooled dialog; Done closes.
        let (px, py) = rt
            .find("usage-pooled-claude-code-work")
            .expect("pooled button paints");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("usage-pooled").is_some(), "pooled dialog paints");
        let (dx, dy) = rt.find("usage-pooled-close").expect("done paints");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(2.0 / 60.0);
        assert!(rt.state.features.usage_dialog.is_none());
        // Use reset opens the confirm; picking Weekly then
        // confirming queues the live redeem call, busy.
        let (rx, ry) = rt
            .find("usage-redeem-claude-code-work")
            .expect("use reset paints");
        rt.pointer_down(rx, ry);
        rt.pointer_up(rx, ry);
        rt.frame(3.0 / 60.0);
        assert!(rt.find("usage-redeem").is_some(), "redeem dialog paints");
        let (wx, wy) = rt
            .find("usage-redeem-window-weekly")
            .expect("window segmented paints");
        rt.pointer_down(wx, wy);
        rt.pointer_up(wx, wy);
        rt.frame(4.0 / 60.0);
        let (cx, cy) = rt.find("usage-redeem-confirm").expect("confirm paints");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(5.0 / 60.0);
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::RedeemReset { provider, instance, window })
                if provider == "claude-code" && instance == "work" && window == "weekly"
        ));
        assert!(matches!(
            rt.state.features.usage_dialog,
            Some(features::UsageDialog::Redeem { busy: true, .. })
        ));
        // Forecast toggle paints the pool; tracking menu
        // untracks a provider and re-asks limits; quota
        // Manage and Prices open their dialogs (round9).
        rt.state.features.usage_dialog = None;
        rt.frame(6.0 / 60.0);
        let (fx, fy) = rt
            .find("usage-forecast-toggle")
            .expect("forecast toggle paints");
        rt.pointer_down(fx, fy);
        rt.pointer_up(fx, fy);
        rt.frame(7.0 / 60.0);
        assert!(rt.find("usage-forecast").is_some(), "forecast paints");
        assert!(rt.find("usage-pool-claude-code-10080").is_some());
        let (tx, ty) = rt
            .find("tracking-menu-button")
            .expect("tracked providers paints");
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(8.0 / 60.0);
        assert!(rt.find("tracking-menu").is_some(), "tracking menu paints");
        let (cx, cy) = rt.find("tracking-codex").expect("codex row paints");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(9.0 / 60.0);
        assert_eq!(rt.state.features.untracked, ["codex"]);
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::Limits { untracked, .. })
                if untracked == &["codex".to_owned()]
        ));
        rt.state.features.tracking_open = false;
        rt.state.features.forecast_open = false;
        rt.frame(19.0 / 60.0);
        // Manage sits below the fold in this fixture;
        // open through the same call its press makes,
        // then a real press repaints with the overlay.
        assert!(rt.find("usage-quota-manage").is_some());
        rt.state.features.open_quota();
        let (tx, ty) = rt.find("tracking-menu-button").expect("toolbar paints");
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(20.0 / 60.0);
        assert!(
            rt.find("usage-quota-sources").is_some(),
            "quota dialog paints"
        );
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::QuotaLoad)
        ));
        let (dx, dy) = rt.find("usage-quota-close").expect("done paints");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(21.0 / 60.0);
        let (ux, uy) = rt.find("usage-tab-Usage").expect("usage tab paints");
        rt.pointer_down(ux, uy);
        rt.pointer_up(ux, uy);
        rt.frame(22.0 / 60.0);
        let (px, py) = rt.find("usage-prices").expect("prices paints");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(23.0 / 60.0);
        assert!(rt.find("usage-pricing").is_some(), "pricing dialog paints");
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::PricingLoad)
        ));
        // Account sheet paints pick tiles; choosing an
        // agent + Continue queues the login start.
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        state.features.open_account_sheet(None, None, false, None);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("add-account").is_some(), "account sheet paints");
        let (ax, ay) = rt
            .find("account-provider-claude-code")
            .expect("claude tile paints");
        rt.pointer_down(ax, ay);
        rt.pointer_up(ax, ay);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("account-name").is_some(), "name field paints");
        let (sx, sy) = rt.find("account-start").expect("continue paints");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(2.0 / 60.0);
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::LoginStart { params, .. })
                if params.kind == "claude-code" && params.mode == "browser"
        ));
        // Sign-in card press opens the sheet directly.
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        state.rest.page = rest::Page::Usage;
        state.features.limits_tab = true;
        state.features.limits = features::parse_limits(&serde_json::json!({
            "providers": [{ "provider": "codex", "instance": "work",
                "stale": "signed_out",
                "limits": [{ "name": "primary", "used_percent": 10.0,
                             "window_minutes": 300 }] }],
            "accounts": [], "machines": [], "account_summaries": [],
        }));
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (sx, sy) = rt.find("usage-sign-in-codex-work").expect("sign in paints");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("add-account").is_some(), "sheet opens from card");
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::LoginStart { params, .. })
                if params.kind == "codex"
                    && params.instance.as_deref() == Some("work")
        ));
        // Dialog surfaces paint from a preset state (first
        // frame), like the seeded picker scene.
        let mut state = State {
            conn: daemon::Conn::Connected,
            open_thread: "t1".to_owned(),
            ..State::default()
        };
        state.features.migrate_open = true;
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("migrate-dialog").is_some(), "migrate dialog paints");
        assert!(rt.find("migrate-archive").is_some());
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        state.settings.access_writes = true;
        state.settings.open_pair();
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("pair-dialog-scrim").is_some(), "pair dialog paints");
        assert!(rt.find("pairing-create").is_some());
    }

    #[test]
    fn composer_picker_and_permission_interactions() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        seed_picker(&mut state, Mode::Light);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (px, py) = rt.find("model-picker").expect("picker panel present");
        assert!((px - 911.0).abs() < 4.0, "panel centre x: {px}");
        assert!((py - 210.0).abs() < 4.0, "panel centre y: {py}");
        assert!(rt.find("composer-editor").is_some(), "real editor present");
        assert!(rt.find("effort-chip").is_some(), "effort chip present");
        // Pick the second model: agent/model/effort commit, panel closes.
        let (mx, my) = rt.find("picker-model-1").expect("model row present");
        rt.pointer_down(mx, my);
        rt.pointer_up(mx, my);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.agent, 0);
        assert_eq!(rt.state.model.as_deref(), Some("GPT-6-Astra"));
        assert_eq!(rt.state.model_id.as_deref(), Some("GPT-6-Astra"));
        assert_eq!(rt.state.effort.as_deref(), Some("low"));
        assert!(!rt.state.picker_open);
        // Permission chip opens its menu; picking Full access commits.
        let (cx, cy) = rt.find("permission-chip").expect("permission chip");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(2.0 / 60.0);
        assert!(rt.state.perm_open);
        let (fx, fy) = rt.find("permission-3").expect("full access row");
        rt.pointer_down(fx, fy);
        rt.pointer_up(fx, fy);
        rt.frame(3.0 / 60.0);
        assert_eq!(rt.state.permission, 3);
        assert!(!rt.state.perm_open);
        // Add button opens the native picker; no fake chip.
        rt.state.draft = TextEdit::new("ship it");
        rt.frame(4.0 / 60.0);
        let (ax, ay) = rt.find("composer-add").expect("add button");
        rt.pointer_down(ax, ay);
        rt.pointer_up(ax, ay);
        rt.frame(5.0 / 60.0);
        assert!(rt.state.attachments.is_empty());
        assert!(rt.file_dialog().is_some(), "picker opened");
        // Send without a client: draft kept, nothing recorded.
        let (sx, sy) = rt.find("send").expect("send button");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(6.0 / 60.0);
        assert!(rt.state.sent.is_empty());
        assert_eq!(rt.state.draft.text, "ship it");
    }

    #[test]
    fn clipboard_paste_inserts_at_selection_and_targets_gate_on_live() {
        let mut s = State::default();
        // Seeded rows never raise the + menu.
        s.rest.seed_scene();
        assert!(clipboard_targets_of(&s).is_empty());
        s.rest.machines_live = true;
        let targets = clipboard_targets_of(&s);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].name, "Studio Mac");
        assert!(!targets[0].online, "offline still a send target");
        assert!(machines_rpc::clipboard_sources(&targets).is_empty());
        // Paste replaces the selection, caret after it.
        s.draft = TextEdit::new("hello world");
        s.draft.anchor = 6;
        s.draft.focus = 11;
        s.rest.clipboard_paste_pending = Some("Studio".into());
        assert!(apply_clipboard_paste(&mut s));
        assert_eq!(s.draft.text, "hello Studio");
        assert_eq!(s.draft.focus, 12);
        assert_eq!(s.rest.notice.as_deref(), Some("Pasted text"));
        assert!(!apply_clipboard_paste(&mut s));
    }

    #[test]
    fn composer_paste_attaches_image_files_and_large_text() {
        let mut s = State::default();
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        // Small text is the editor's: not taken, no chip.
        assert!(!paste_into_composer(
            &mut s,
            &ClipboardContent::new("hello")
        ));
        assert!(s.attachments.is_empty());
        // Clipboard image: pasted-image.png chip uploading
        // via POST /assets, send gated until ready.
        let image = rune::ClipboardImage::from_rgba(1, 1, &[255, 0, 0, 255]).unwrap();
        assert!(paste_into_composer(
            &mut s,
            &ClipboardContent::new("").with_image(image)
        ));
        assert_eq!(s.attachments.len(), 1);
        assert_eq!(chip_title(&s.attachments[0]), "Pasted image");
        assert!(matches!(s.attachments[0].state, AttachState::Uploading));
        assert!(!can_send(&s), "uploading pasted image blocks send");
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected upload command");
        };
        assert_eq!(req.name, "pasted-image.png");
        assert_eq!(req.media_type, "image/png");
        assert!(req.bytes.starts_with(b"\x89PNG"));
        let key = s.attachments[0].key;
        s.apply(daemon::Event::UploadSettled {
            key,
            result: Ok(daemon::AssetRow {
                id: "asset-paste".to_owned(),
                name: "pasted-image.png".to_owned(),
                media_type: "image/png".to_owned(),
                size: req.bytes.len() as u64,
            }),
        });
        assert!(can_send(&s), "ready pasted image sends alone");
        // Copied file: attaches by name, bytes read + upload.
        let path = std::env::temp_dir().join(format!("koko-rune-paste-{}.txt", std::process::id()));
        std::fs::write(&path, b"copied").unwrap();
        assert!(paste_into_composer(
            &mut s,
            &ClipboardContent::new("").with_files([path.clone()])
        ));
        drop(std::fs::remove_file(&path));
        assert_eq!(s.attachments.len(), 2);
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected file upload command");
        };
        assert_eq!(req.bytes, b"copied");
        // Missing copied file: failed chip, named, no upload.
        assert!(paste_into_composer(
            &mut s,
            &ClipboardContent::new("").with_files([path])
        ));
        assert!(matches!(s.attachments[2].state, AttachState::Failed(_)));
        assert!(commands_rx.try_recv().is_err());
        // Large text paste: pasted-text.txt attachment.
        let large = "x".repeat(LARGE_PASTE_BYTES);
        assert!(paste_into_composer(&mut s, &ClipboardContent::new(large)));
        assert_eq!(chip_title(s.attachments.last().unwrap()), "Pasted text");
        let daemon::Command::Upload(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected large-text upload command");
        };
        assert_eq!(req.name, "pasted-text.txt");
        assert_eq!(req.media_type, "text/plain");
        assert_eq!(req.bytes.len(), LARGE_PASTE_BYTES);
        // No client: chip lands failed, never faked ready.
        s.client = None;
        let image = rune::ClipboardImage::from_rgba(1, 1, &[0, 255, 0, 255]).unwrap();
        assert!(paste_into_composer(
            &mut s,
            &ClipboardContent::new("").with_image(image)
        ));
        assert!(matches!(
            s.attachments.last().unwrap().state,
            AttachState::Failed(_)
        ));
    }

    #[test]
    fn pasted_secret_held_blocks_send_and_stash_until_stored_or_kept() {
        // v1 SecretCatch: a pasted key queues, send /
        // stash refuse, Store checks both env files
        // then secrets.store rewrites the run to
        // $NAME; a second key waits its turn, Keep
        // releases it and it is not flagged again.
        let key = format!("sk-proj-{}", "aB3x".repeat(12));
        let other = format!("ghp_{}", "cD4y".repeat(9));
        let mut s = State::default();
        // Large paste carrying a key stays inline
        // (catcher wins over the text attachment).
        let large = format!("{} {key}", "x".repeat(LARGE_PASTE_BYTES));
        assert!(!paste_into_composer(&mut s, &ClipboardContent::new(large)));
        assert!(s.attachments.is_empty());
        s.draft = TextEdit::new(format!("use {key} and {other} please"));
        secret_catch_scan(&mut s);
        assert_eq!(s.secret_queue.len(), 2);
        assert_eq!(s.secret_queue[0].secret_match.name, "OPENAI_API_KEY");
        assert_eq!(s.secret_queue[1].secret_match.name, "GITHUB_TOKEN");
        assert!(!can_send(&s), "held keys block send");
        send(&mut s);
        assert_eq!(
            s.send_error.as_deref(),
            Some("Choose what to do with the keys first.")
        );
        assert!(!stash_current(&mut s), "held keys block stash");
        assert!(s.stashes.is_empty());
        // Store privately: both files checked under
        // the guessed name, no value rides.
        secret_open_form(&mut s);
        assert_eq!(s.rest.palette_outbox.len(), 2);
        assert!(s.rest.palette_outbox.iter().all(|call| matches!(
            call,
            rest::PaletteCall::SecretCatchTarget { env_key, .. }
                if env_key == "OPENAI_API_KEY"
        )));
        assert!(!format!("{:?}", s.rest.palette_outbox).contains(&key));
        let checks = std::mem::take(&mut s.rest.palette_outbox);
        // Unchecked: store blocked.
        secret_commit_store(&mut s);
        assert!(s.rest.palette_outbox.is_empty());
        // .env exists + ignored: first look picks it.
        for call in &checks {
            let file = match call {
                rest::PaletteCall::SecretCatchTarget { file, .. } => file.clone(),
                _ => unreachable!(),
            };
            apply_secret_catch_palette(
                &mut s,
                call,
                Ok(rest::PaletteOutcome {
                    secret_target: Some(rest::SecretTarget {
                        file: file.clone(),
                        replaces: false,
                        ignored: file == ".env",
                        tracked: false,
                        exists: file == ".env",
                    }),
                    ..rest::PaletteOutcome::default()
                }),
            );
        }
        let form = s.secret_form.as_ref().expect("form open");
        assert_eq!(form.file, ".env", "existing ignored file picked");
        assert_eq!(
            form.message(),
            Some(("Saved to .env, which Git ignores.".to_owned(), false))
        );
        // Store queues secrets.store with the value
        // (redacted in Debug); busy refuses cancel.
        secret_commit_store(&mut s);
        assert_eq!(s.rest.palette_outbox.len(), 1);
        let store = s.rest.palette_outbox.remove(0);
        assert!(matches!(
            store,
            rest::PaletteCall::SecretStore { ref env_key, ref file, add_to_gitignore: false, .. }
                if env_key == "OPENAI_API_KEY" && file == ".env"
        ));
        assert!(!format!("{store:?}").contains(&key));
        secret_cancel_form(&mut s);
        assert!(s.secret_form.is_some(), "busy refuses cancel");
        // Refusal stays inline, form stays open.
        apply_secret_catch_palette(&mut s, &store, Err("daemon refused".to_owned()));
        assert_eq!(
            s.secret_form.as_ref().and_then(|f| f.error.as_deref()),
            Some("daemon refused")
        );
        secret_commit_store(&mut s);
        let store = s.rest.palette_outbox.remove(0);
        apply_secret_catch_palette(
            &mut s,
            &store,
            Ok(rest::PaletteOutcome {
                secret_stored: Some(("OPENAI_API_KEY".into(), ".env".into(), false, false)),
                ..rest::PaletteOutcome::default()
            }),
        );
        assert_eq!(
            s.draft.text,
            format!("use $OPENAI_API_KEY and {other} please")
        );
        assert_eq!(s.secret_queue.len(), 1, "second key still held");
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("Stored OPENAI_API_KEY in .env")
        );
        assert!(!can_send(&s));
        // Keep the second as text: send unblocks and
        // re-inserting the same value is not flagged.
        secret_keep(&mut s, SecretKeep::Text);
        assert!(s.secret_queue.is_empty());
        assert!(can_send(&s));
        s.draft = TextEdit::new(format!("again {other}"));
        secret_catch_scan(&mut s);
        assert!(s.secret_queue.is_empty(), "kept value not re-flagged");
        // Deleting a held key drops it alone.
        s.draft = TextEdit::new(format!("new {key}"));
        secret_catch_scan(&mut s);
        assert_eq!(s.secret_queue.len(), 1);
        s.draft = TextEdit::new("new ");
        secret_catch_scan(&mut s);
        assert!(s.secret_queue.is_empty(), "edited-away key drops");
        // No workspace (new chat): form refuses to open.
        s.draft = TextEdit::new(format!("x {key}"));
        secret_catch_scan(&mut s);
        s.new_chat = true;
        secret_open_form(&mut s);
        assert!(s.secret_form.is_none());
        assert!(!s.secret_queue[0].naming);
    }

    #[test]
    fn in_thread_pick_switches_via_daemon_and_settles() {
        let mut s = State {
            open_thread: "t1".to_owned(),
            draft: TextEdit::new("hi"),
            ..State::default()
        };
        // No client in a live thread: pick rolls back, named.
        assert!(!pick_effort(&mut s, "high"));
        assert_eq!(s.effort, None);
        assert!(s.send_error.is_some());
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        // target.get on open adopts the thread's target.
        s.apply(daemon::Event::TargetState {
            thread_id: "t1".to_owned(),
            from_set: false,
            result: Ok(daemon::TargetState {
                provider_kind: "codex".to_owned(),
                provider_instance: "work".to_owned(),
                model: Some("GPT-6-Sol".to_owned()),
                effort: Some("high".to_owned()),
                effective_permission_mode: Some("supervised".to_owned()),
                pending_permission_mode: Some("auto".to_owned()),
            }),
        });
        assert_eq!(s.agent, 0, "codex adopted by kind");
        assert_eq!(s.instance.as_deref(), Some("work"));
        assert_eq!(s.model.as_deref(), Some("GPT-6-Sol"));
        assert_eq!(s.effort.as_deref(), Some("high"));
        assert_eq!(s.permission, 2, "pending mode shown");
        // Effort-only switch keeps provider/model/account.
        assert!(pick_effort(&mut s, "low"));
        assert!(s.target_busy);
        assert!(!can_send(&s), "send waits for the switch");
        assert!(!pick_effort(&mut s, "max"), "single-flight pick refused");
        let daemon::Command::SetTarget(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected target.set command");
        };
        assert_eq!(req.thread_id, "t1");
        assert_eq!(req.provider_kind, "codex");
        assert_eq!(req.provider_instance, "work");
        assert_eq!(req.model.as_deref(), Some("GPT-6-Sol"));
        assert_eq!(req.effort.as_deref(), Some("low"));
        // Error settle: rollback to the adopted pick, named.
        s.apply(daemon::Event::TargetState {
            thread_id: "t1".to_owned(),
            from_set: true,
            result: Err("thread is busy".to_owned()),
        });
        assert!(!s.target_busy);
        assert_eq!(s.effort.as_deref(), Some("high"), "pick rolled back");
        assert!(s.send_error.as_deref().unwrap().contains("thread is busy"));
        assert!(can_send(&s));
        // Model switch settles adopting the resolved target.
        let choice = models_for(&s, 1).into_iter().next();
        assert!(pick_model(&mut s, 1, choice.as_ref()));
        let daemon::Command::SetTarget(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected target.set command");
        };
        assert_eq!(req.provider_kind, "claude-code");
        s.apply(daemon::Event::TargetState {
            thread_id: "t1".to_owned(),
            from_set: true,
            result: Ok(daemon::TargetState {
                provider_kind: "claude-code".to_owned(),
                provider_instance: "default".to_owned(),
                model: None,
                effort: Some("medium".to_owned()),
                effective_permission_mode: Some("auto".to_owned()),
                pending_permission_mode: None,
            }),
        });
        assert_eq!(s.agent, 1);
        assert_eq!(s.model, None);
        assert_eq!(s.effort.as_deref(), Some("medium"));
        assert_eq!(s.send_error, None);
        // Permission switch rides threads.update; error rolls back.
        assert!(pick_permission(&mut s, 3));
        let daemon::Command::SetPermission { thread_id, mode } = commands_rx.try_recv().unwrap()
        else {
            unreachable!("expected permission command");
        };
        assert_eq!(thread_id, "t1");
        assert_eq!(mode, "full-access");
        s.apply(daemon::Event::PermissionSettled {
            thread_id: "t1".to_owned(),
            result: Err("nope".to_owned()),
        });
        assert_eq!(s.permission, 2, "permission rolled back");
        assert!(!s.target_busy);
        // New chat picks stay local: create carries them.
        s.new_chat = true;
        assert!(pick_effort(&mut s, "max"));
        assert!(!s.target_busy);
        assert!(commands_rx.try_recv().is_err());
    }

    #[test]
    fn interaction_mode_pick_writes_and_create_carries_it() {
        // Unknown/absent wire words read as Default.
        assert_eq!(interaction_index(""), 0);
        assert_eq!(interaction_index("plan"), 1);
        assert_eq!(interaction_index("debug"), 2);
        assert_eq!(interaction_index("yolo"), 0);
        // #111 approved-plan flip: only from Plan, only for
        // the daemon's plan_approved reason (v1 fold).
        assert_eq!(plan_approved_flip(1, "default", "plan_approved"), Some(0));
        assert_eq!(plan_approved_flip(1, "debug", "plan_approved"), Some(2));
        assert_eq!(plan_approved_flip(0, "default", "plan_approved"), None);
        assert_eq!(plan_approved_flip(2, "default", "plan_approved"), None);
        assert_eq!(plan_approved_flip(1, "default", "toggle"), None);
        let mut s = State {
            open_thread: "t1".to_owned(),
            draft: TextEdit::new("hi"),
            ..State::default()
        };
        // No client in a live thread: refused named,
        // pick rolls back (seeded/offline honesty).
        assert!(!pick_interaction(&mut s, 1));
        assert_eq!(s.interaction, 0);
        assert!(s.send_error.is_some());
        let (commands_tx, commands_rx) = std::sync::mpsc::channel();
        let (_events_tx, events_rx) = std::sync::mpsc::channel();
        s.client = Some(daemon::Handle {
            events: events_rx,
            commands: commands_tx,
        });
        // Live pick rides threads.update; error rolls back.
        assert!(pick_interaction(&mut s, 1));
        assert!(s.target_busy);
        let daemon::Command::SetInteraction { thread_id, mode } = commands_rx.try_recv().unwrap()
        else {
            unreachable!("expected interaction command");
        };
        assert_eq!(thread_id, "t1");
        assert_eq!(mode, "plan");
        s.apply(daemon::Event::InteractionSettled {
            thread_id: "t1".to_owned(),
            result: Err("nope".to_owned()),
        });
        assert_eq!(s.interaction, 0, "interaction rolled back");
        assert!(!s.target_busy);
        assert!(
            s.send_error
                .as_deref()
                .unwrap()
                .contains("Interaction mode switch failed")
        );
        // Ok settle keeps the pick.
        assert!(pick_interaction(&mut s, 2));
        let _ = commands_rx.try_recv().unwrap();
        s.apply(daemon::Event::InteractionSettled {
            thread_id: "t1".to_owned(),
            result: Ok(()),
        });
        assert_eq!(s.interaction, 2);
        assert_eq!(s.send_error, None);
        // New-chat pick is the draft's, local until create;
        // the create send carries it, a thread send does not.
        s.new_chat = true;
        s.interaction = s.draft_interaction;
        assert_eq!(s.interaction, 0, "thread mode does not leak into draft");
        assert!(pick_interaction(&mut s, 1));
        assert_eq!(s.draft_interaction, 1);
        assert!(
            commands_rx.try_recv().is_err(),
            "draft pick sends nothing yet"
        );
        s.draft = TextEdit::new("plan this");
        send(&mut s);
        let daemon::Command::Send(req) = commands_rx.try_recv().unwrap() else {
            unreachable!("expected create send");
        };
        assert_eq!(req.thread_id, None);
        assert_eq!(req.interaction_mode.as_deref(), Some("plan"));
    }

    #[test]
    fn daemon_lists_replace_seed_and_clamp_selection() {
        let mut s = State::default();
        s.apply(daemon::Event::Lists(Box::new(daemon::Lists {
            projects: vec![daemon::ProjectRow {
                id: "p1".to_owned(),
                name: "Live".to_owned(),
                path: "/repos/live".to_owned(),
                checkout_machines: Some(vec!["m-studio".to_owned()]),
                space_id: Some("sp-work".to_owned()),
                group: true,
                repo: None,
                repos: Vec::new(),
            }],
            threads: vec![
                daemon::ThreadRow {
                    id: "t1".to_owned(),
                    project_id: "p1".to_owned(),
                    title: "Live thread".to_owned(),
                    pinned: true,
                    failed: false,
                    pending: false,
                    running: false,
                    settled: false,
                    snoozed: false,
                    snoozed_until: None,
                    snoozed_indefinitely: false,
                    cwd: String::new(),
                    model: String::new(),
                    archived: false,
                    child: false,
                    parent_thread_id: None,
                    delegation: false,
                    subagent: false,
                    machine_id: Some("m-studio".to_owned()),
                    own_project_id: None,
                    own_project_name: None,
                    machine_offline: false,
                    last_seen_at: None,
                    origin: None,
                    worktree_branch: Some("koko/t1".to_owned()),
                    worktree_path: Some("/wt/t1".to_owned()),
                    updated_at: "2026-11-02T09:00:00Z".to_owned(),
                    provider_kind: "claude-code".to_owned(),
                    interaction_mode: "plan".to_owned(),
                    problem: None,
                    comparison_group_id: None,
                    created_at: String::new(),
                    inbound: false,
                    last_seq: 0,
                    group_members: false,
                    tags: Vec::new(),
                },
                daemon::ThreadRow {
                    id: "t2".to_owned(),
                    project_id: daemon::FREE_CHAT_PROJECT_ID.to_owned(),
                    title: "Free chat".to_owned(),
                    pinned: false,
                    failed: true,
                    pending: false,
                    running: false,
                    settled: false,
                    snoozed: false,
                    snoozed_until: None,
                    snoozed_indefinitely: false,
                    cwd: String::new(),
                    model: String::new(),
                    archived: false,
                    child: false,
                    parent_thread_id: None,
                    delegation: false,
                    subagent: false,
                    machine_id: None,
                    own_project_id: None,
                    own_project_name: None,
                    machine_offline: false,
                    last_seen_at: None,
                    origin: None,
                    worktree_branch: None,
                    worktree_path: None,
                    updated_at: String::new(),
                    provider_kind: String::new(),
                    interaction_mode: String::new(),
                    problem: None,
                    comparison_group_id: None,
                    created_at: String::new(),
                    inbound: false,
                    last_seq: 0,
                    group_members: false,
                    tags: Vec::new(),
                },
                daemon::ThreadRow {
                    id: "t3".to_owned(),
                    project_id: "p1".to_owned(),
                    title: "Hidden child".to_owned(),
                    pinned: false,
                    failed: false,
                    pending: false,
                    running: false,
                    settled: false,
                    snoozed: false,
                    snoozed_until: None,
                    snoozed_indefinitely: false,
                    cwd: String::new(),
                    model: String::new(),
                    archived: false,
                    child: true,
                    parent_thread_id: None,
                    delegation: false,
                    subagent: false,
                    machine_id: None,
                    own_project_id: None,
                    own_project_name: None,
                    machine_offline: false,
                    last_seen_at: None,
                    origin: None,
                    worktree_branch: None,
                    worktree_path: None,
                    updated_at: String::new(),
                    provider_kind: String::new(),
                    interaction_mode: String::new(),
                    problem: None,
                    comparison_group_id: None,
                    created_at: String::new(),
                    inbound: false,
                    last_seq: 0,
                    group_members: false,
                    tags: Vec::new(),
                },
            ],
            archived_projects: vec!["p1".to_owned()],
            head_seq: 41,
            complete: true,
            remote: Vec::new(),
        })));
        assert_eq!(s.projects.len(), 1);
        assert!(s.projects[0].archived);
        // Federation tags ride the daemon rows into the
        // sidebar rows (machine filter input).
        assert_eq!(
            s.projects[0].checkout_machines,
            Some(vec!["m-studio".to_owned()])
        );
        assert_eq!(s.projects[0].space_id.as_deref(), Some("sp-work"));
        assert_eq!(
            s.projects[0].threads[0].machine_id.as_deref(),
            Some("m-studio")
        );
        assert_eq!(s.recents[0].machine_id, None);
        // Activity marker inputs ride the daemon rows.
        assert_eq!(
            s.projects[0].threads[0].worktree_branch.as_deref(),
            Some("koko/t1")
        );
        assert_eq!(s.projects[0].threads[0].updated_at, "2026-11-02T09:00:00Z");
        assert_eq!(s.thread_count(), 2);
        assert_eq!(s.selected, 1, "seed selection clamped into live rows");
        assert_eq!(selected_title(&s), "Free chat");
        assert_eq!(
            s.projects[0].threads[0].interaction, 1,
            "wire mode rides row"
        );
        // The m-studio row refuses named (remote open not
        // wired); untagged, arriving names the chip.
        s.select_thread(0);
        assert_eq!(s.selected, 1, "remote refusal leaves selection");
        s.projects[0].threads[0].machine_id = None;
        s.select_thread(0);
        assert_eq!(s.interaction, 1, "arriving thread names the chip");
        assert_eq!(s.last_seq, 41);
        assert!(s.projects[0].group, "wire kind=group rides the row");
        // A refresh keeps the fold and an in-flight
        // optimistic card; seeded cards never return.
        s.projects[0].collapsed = true;
        s.projects.push(Project {
            id: String::new(),
            name: "delta".to_owned(),
            path: "/repos/delta".to_owned(),
            threads: Vec::new(),
            archived: false,
            collapsed: false,
            settled_open: false,
            group: false,
            checkout_machines: Some(Vec::new()),
            space_id: None,
        });
        s.projects_ui.pending_adds.push(projects::AddRequest {
            path: "/repos/delta".to_owned(),
            name: "delta".to_owned(),
            group: false,
            space_id: None,
            members: Vec::new(),
            scan: false,
            extra_folders: Vec::new(),
        });
        s.apply(daemon::Event::Lists(Box::new(daemon::Lists {
            projects: vec![daemon::ProjectRow {
                id: "p1".to_owned(),
                name: "Live".to_owned(),
                path: "/repos/live".to_owned(),
                checkout_machines: Some(Vec::new()),
                space_id: None,
                group: true,
                repo: None,
                repos: Vec::new(),
            }],
            threads: Vec::new(),
            archived_projects: Vec::new(),
            head_seq: 42,
            complete: true,
            remote: Vec::new(),
        })));
        assert_eq!(s.projects.len(), 2);
        // Unmentioned projects paint alphabetically
        // (v1 orderProjects): delta before Live.
        assert_eq!(s.projects[0].name, "delta", "optimistic card survives");
        assert!(s.projects[1].collapsed, "fold survives refresh");
        s.apply(daemon::Event::DaemonSeq { seq: 42 });
        assert_eq!(s.last_seq, 42);
        assert_eq!(s.events_seen, 1);
    }

    #[test]
    fn incomplete_thread_list_never_prunes_unnamed_rows() {
        // v1 9f61367 `complete: false`: absence proves
        // nothing, so the unnamed row, its draft and its
        // unread flag survive; a complete list prunes.
        let mut s = State::default();
        let lists = |complete: bool, threads: Vec<daemon::ThreadRow>| {
            daemon::Event::Lists(Box::new(daemon::Lists {
                projects: vec![daemon::ProjectRow {
                    id: "p1".to_owned(),
                    name: "Live".to_owned(),
                    path: "/repos/live".to_owned(),
                    checkout_machines: Some(Vec::new()),
                    space_id: None,
                    group: false,
                    repo: None,
                    repos: Vec::new(),
                }],
                threads,
                archived_projects: Vec::new(),
                head_seq: 1,
                complete,
                remote: Vec::new(),
            }))
        };
        let row = |id: &str| daemon::ThreadRow {
            id: id.to_owned(),
            project_id: "p1".to_owned(),
            title: id.to_owned(),
            pinned: false,
            failed: false,
            pending: false,
            running: false,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            cwd: String::new(),
            model: String::new(),
            archived: false,
            child: false,
            parent_thread_id: None,
            delegation: false,
            subagent: false,
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            last_seen_at: None,
            origin: None,
            worktree_branch: None,
            worktree_path: None,
            updated_at: String::new(),
            provider_kind: String::new(),
            interaction_mode: String::new(),
            problem: None,
            comparison_group_id: None,
            created_at: String::new(),
            inbound: false,
            last_seq: 0,
            group_members: false,
            tags: Vec::new(),
        };
        s.apply(lists(true, vec![row("t1"), row("t2")]));
        s.projects[0].threads[1].draft = "keep me".to_owned();
        s.projects[0].threads[1].unread = true;
        s.apply(lists(false, vec![row("t1")]));
        assert_eq!(s.projects[0].threads.len(), 2, "unnamed row kept");
        assert_eq!(s.projects[0].threads[1].id, "t2");
        assert_eq!(s.projects[0].threads[1].draft, "keep me");
        assert!(s.projects[0].threads[1].unread);
        s.apply(lists(true, vec![row("t1")]));
        assert_eq!(s.projects[0].threads.len(), 1, "complete list prunes");
    }

    #[test]
    fn remote_lists_merge_and_remote_open_refuses_named() {
        let mut s = State::default();
        let machine = |id: &str, local: bool| rest::Machine {
            id: id.to_owned(),
            name: id.to_owned(),
            detail: String::new(),
            status: "Online".to_owned(),
            online: true,
            local,
            paused: false,
            version: None,
            update: None,
            update_progress: false,
        };
        s.rest.machines = vec![machine("m-self", true), machine("m-studio", false)];
        let project = |id: &str, root: &str| daemon::ProjectRow {
            id: id.to_owned(),
            name: id.to_owned(),
            path: format!("/{id}"),
            checkout_machines: None,
            repo: Some(daemon::RepoIdentity {
                root_commit: Some(root.to_owned()),
                root_commits: Vec::new(),
                remote: None,
            }),
            repos: Vec::new(),
            space_id: None,
            group: false,
        };
        let thread = |id: &str, project_id: &str| daemon::ThreadRow {
            id: id.to_owned(),
            project_id: project_id.to_owned(),
            title: id.to_owned(),
            pinned: false,
            failed: false,
            pending: false,
            running: false,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            cwd: String::new(),
            model: String::new(),
            archived: false,
            child: false,
            parent_thread_id: None,
            delegation: false,
            subagent: false,
            machine_id: None,
            own_project_id: None,
            own_project_name: None,
            machine_offline: false,
            last_seen_at: None,
            origin: None,
            worktree_branch: None,
            worktree_path: None,
            updated_at: "2026-12-27T00:00:00Z".to_owned(),
            provider_kind: String::new(),
            interaction_mode: String::new(),
            problem: None,
            comparison_group_id: None,
            created_at: String::new(),
            inbound: false,
            last_seq: 0,
            group_members: false,
            tags: Vec::new(),
        };
        s.apply(daemon::Event::Lists(Box::new(daemon::Lists {
            projects: vec![project("p-local", "root-1")],
            threads: vec![thread("t-local", "p-local")],
            archived_projects: Vec::new(),
            head_seq: 3,
            complete: true,
            remote: vec![merged::MachineLists {
                machine_id: "m-studio".to_owned(),
                // Same repo as p-local (one row, two
                // checkouts) + a remote-only project.
                projects: vec![project("p-there", "root-1"), project("p-only", "root-2")],
                threads: vec![thread("t-remote", "p-there"), thread("t-only", "p-only")],
                offline: false,
                last_seen_at: None,
            }],
        })));
        assert_eq!(s.projects.len(), 2, "same repo merges to one row");
        assert_eq!(
            s.projects[0].checkout_machines,
            Some(vec!["m-self".to_owned(), "m-studio".to_owned()])
        );
        let remote = s.projects[0]
            .threads
            .iter()
            .find(|th| th.id == "t-remote")
            .expect("remote thread under the merged row");
        assert_eq!(remote.machine_id.as_deref(), Some("m-studio"));
        assert_eq!(remote.own_project_id.as_deref(), Some("p-there"));
        assert_eq!(s.projects[1].threads[0].id, "t-only");
        // Opening a remote row refuses named; selection
        // stays on the local thread.
        let idx = rest::flat_thread_index(&s, "t-remote").unwrap();
        s.selected = rest::flat_thread_index(&s, "t-local").unwrap();
        s.select_thread(idx);
        assert_eq!(
            s.thread_at(s.selected).map(|th| th.id.as_str()),
            Some("t-local")
        );
        assert!(
            s.rest
                .notice
                .as_deref()
                .is_some_and(|notice| notice.contains("m-studio")),
            "{:?}",
            s.rest.notice
        );
        assert!(s.pending_open.is_none());
    }

    #[test]
    fn pal_chat_filters_lists_queues_and_gates_model() {
        let mut s = State {
            pals_ui: pals_ui::PalsUi::seeded_chat(),
            open_thread: "seed-thread".into(),
            new_chat: false,
            ..State::default()
        };
        let row = |id: &str, running: bool| daemon::ThreadRow {
            id: id.to_owned(),
            project_id: daemon::FREE_CHAT_PROJECT_ID.to_owned(),
            title: id.to_owned(),
            pinned: false,
            failed: false,
            pending: false,
            running,
            settled: false,
            snoozed: false,
            snoozed_until: None,
            snoozed_indefinitely: false,
            cwd: String::new(),
            model: String::new(),
            archived: false,
            child: false,
            parent_thread_id: None,
            delegation: false,
            subagent: false,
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
            interaction_mode: String::new(),
            problem: None,
            comparison_group_id: None,
            created_at: String::new(),
            inbound: false,
            last_seq: 0,
            group_members: false,
            tags: Vec::new(),
        };
        s.apply(daemon::Event::Lists(Box::new(daemon::Lists {
            projects: Vec::new(),
            threads: vec![row("seed-thread", true), row("t-ordinary", false)],
            archived_projects: Vec::new(),
            head_seq: 7,
            complete: true,
            remote: Vec::new(),
        })));
        // Pal thread filtered out, open Pal not yanked,
        // running state feeds the composer + mark.
        assert_eq!(s.thread_count(), 1);
        assert_eq!(s.recents[0].id, "t-ordinary");
        assert_eq!(s.open_thread, "seed-thread");
        assert_eq!(selected_title(&s), "Riri");
        assert!(composer_running(&s));
        assert_eq!(
            pal_mark_live(&s, current_pal(&s).unwrap()),
            pals_ui::Mark::Working
        );
        // Running Pal follow-up queues, never steers,
        // even with a steer pick left over.
        s.delivery_thread = "seed-thread".into();
        s.delivery_steer = true;
        assert_eq!(
            composer_delivery(&mut s, "seed-thread", None),
            daemon::Delivery::Queue
        );
        // No explicit model: runs on the computer
        // default, send stays open (9f61367 always-send).
        s.pals_ui.pals[0].model_ready = false;
        s.draft = TextEdit::new("hello");
        assert!(can_send(&s));
        // Draft stashes on the Pal when leaving.
        s.pals_ui.pals[0].model_ready = true;
        s.select_thread(0);
        assert_eq!(s.pals_ui.pals[0].draft, "hello");
        assert_eq!(s.pals_ui.selected_pal, None);
    }

    #[test]
    fn pal_work_tab_pinned_section_and_thread_avatar() {
        // v1 PinnedSection.test: newest four first, the
        // rest on demand, a row jumps to its message;
        // no pins = section with no rows/expand. Plus
        // #1909: the Pal thread row/tab wears the avatar.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_pal_detail(&mut state, Mode::Light, pals_detail::Tab::Work);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(
            rt.find("pal-detail-pins").is_some(),
            "pinned section paints"
        );
        assert!(
            rt.find("pal-detail-pins-all").is_none(),
            "nothing to expand"
        );
        assert!(
            rt.find("thread-pal-avatar").is_some(),
            "Pal tab pill wears the avatar"
        );
        let pins: Vec<pals_detail::MessagePin> = (1..=6)
            .map(|n| pals_detail::MessagePin {
                message_id: format!("m{n}"),
                turn_id: format!("t{n}"),
                seq: n,
                role: "assistant".into(),
                preview: format!("Pin {n}"),
                pinned_at: "2026-12-20T09:00:00Z".into(),
                reverted: false,
            })
            .collect();
        rt.state.pals_detail.apply_pins("seed-thread", pins);
        rt.frame(0.5);
        for shown in ["m6", "m5", "m4", "m3"] {
            assert!(
                rt.find(&format!("pal-detail-pin-{shown}")).is_some(),
                "newest pin {shown} paints"
            );
        }
        assert!(rt.find("pal-detail-pin-m2").is_none(), "older pins wait");
        let (x, y) = rt.find("pal-detail-pins-all").expect("show more");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0);
        assert!(rt.find("pal-detail-pin-m1").is_some(), "all pins paint");
        let (x, y) = rt.find("pal-detail-pin-m1").expect("pin row");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.5);
        assert_eq!(
            rt.state.pals_detail.action,
            Some(pals_detail::Action::JumpPin {
                thread_id: "seed-thread".into(),
                seq: 1,
            }),
            "row press asks for the jump"
        );
    }

    #[test]
    fn group_detail_pane_paints_and_presses_are_real() {
        // v1 GroupDetailPane: dock content in a group
        // chat; member press opens the Pal, Edit opens
        // the settings sheet, close shuts the dock.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State {
            mode: Mode::Light,
            conn: daemon::Conn::Connected,
            pals_ui: pals_ui::PalsUi::seeded_group_chat(),
            ..State::default()
        };
        // One muted member + one who left the roster.
        if let Some(group) = state.pals_ui.groups.first_mut() {
            group.members[2].active = false;
            group.members.push(pals_ui::Member {
                pal_id: "ghost".into(),
                active: false,
                model: None,
            });
        }
        state.dock.open = true;
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        for key in [
            "group-detail-pane",
            "group-detail-identity",
            "group-detail-members",
            "group-detail-member-riri",
            "group-detail-member-ghost",
            "group-detail-rules",
            "group-detail-settings",
            "group-detail-close",
        ] {
            assert!(rt.find(key).is_some(), "{key} paints");
        }
        let (x, y) = rt.find("group-detail-member-rhea").expect("member row");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.5);
        assert_eq!(
            rt.state.pals_ui.intent,
            Some(pals_ui::Intent::OpenPal("rhea".into())),
            "member press queues pals.open"
        );
        rt.state.pals_ui.intent = None;
        let (x, y) = rt.find("group-detail-settings").expect("edit settings");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0);
        assert!(
            rt.state.pals_ui.group_settings.is_some(),
            "Edit opens the group settings sheet"
        );
        rt.state.pals_ui.group_settings = None;
        rt.frame(1.5);
        let (x, y) = rt.find("group-detail-close").expect("close");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(2.0);
        assert!(!rt.state.dock.open, "close shuts the dock");
        assert!(rt.find("group-detail-pane").is_none(), "pane gone");
    }

    #[test]
    fn agent_toasts_deliver_live_and_suppress_viewed() {
        let mut s = State::default();
        s.toasts.started_unix = 1_000;
        // Two known top-level threads; viewing the first.
        for (i, id) in ["t-viewed", "t-other"].iter().enumerate() {
            let th = s.thread_at_mut(i).unwrap();
            th.id = (*id).to_owned();
            th.provider_kind = "claude-code".into();
        }
        s.selected = 0;
        s.new_chat = false;
        let event = |kind: &str, thread: &str, seq: i64| {
            daemon::Event::Agent(Box::new(serde_json::json!({
                "kind": kind, "thread_id": thread, "seq": seq,
                "at": "1970-01-01T01:00:00Z", "error": "boom",
                "stop_reason": "completed", "turn_id": format!("turn{seq}"),
                "approval": {"id": "a1", "tool_name": "Bash", "summary": "Run tests"},
            })))
        };
        // Viewing it focused: no toast.
        s.apply(event("turn_failed", "t-viewed", 1));
        assert!(s.toasts.visible.is_empty());
        // Another thread failing: toast with its title.
        s.apply(event("turn_failed", "t-other", 2));
        assert_eq!(s.toasts.visible.len(), 1);
        assert_eq!(s.toasts.visible[0].body, "Failed: boom");
        // Needs-you-only: done stays quiet, approval alerts
        // and stays until the thread is opened.
        s.settings.notifications = true;
        s.settings.doc = Some(serde_json::json!({}));
        s.settings.notifications_needs_you_only = true;
        s.apply(event("turn_completed", "t-other", 3));
        assert_eq!(s.toasts.visible.len(), 1);
        s.apply(event("approval_requested", "t-other", 4));
        assert_eq!(s.toasts.visible.len(), 2);
        assert_eq!(s.toasts.visible[1].body, "Needs approval: Run tests");
        open_thread_by_id(&mut s, "t-other");
        assert_eq!(s.toasts.visible.len(), 1, "viewed clears waiting toast");
        // Unknown/child thread never announces.
        s.apply(event("turn_failed", "t-child", 5));
        assert_eq!(s.toasts.visible.len(), 1);
    }

    #[test]
    fn unsent_drafts_stash_per_thread_and_paint_markers() {
        let mut s = State {
            selected: 0,
            draft: TextEdit::new("half-written reply"),
            ..State::default()
        };
        assert!(
            s.thread_at(0)
                .is_some_and(|th| th.has_draft(live_draft(&s, 0)))
        );
        s.select_thread(1);
        assert_eq!(s.draft.text, "", "arriving thread starts clean");
        assert_eq!(
            s.thread_at(0).map(|th| th.draft.as_str()),
            Some("half-written reply"),
            "leaving thread keeps its unsent draft"
        );
        s.draft = TextEdit::new("other draft");
        s.select_thread(0);
        assert_eq!(s.draft.text, "half-written reply", "draft restored");
        assert_eq!(
            s.thread_at(1).map(|th| th.draft.as_str()),
            Some("other draft")
        );
        // Activity seed paints both markers with tooltips.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_projects(&mut state, Mode::Light, 1);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("draft-marker").is_some(), "draft pencil paints");
        assert!(rt.find("worktree-marker").is_some(), "worktree fork paints");
        assert!(rt.find("activity-list").is_some());
    }

    #[test]
    fn free_and_thread_drafts_swap_and_sync_to_store() {
        let mut s = State {
            selected: 0,
            draft: TextEdit::new("thread words"),
            free_draft: "free words".into(),
            ..State::default()
        };
        if let Some(th) = s.thread_at_mut(0) {
            th.id = "t1".into();
        }
        // Entering new chat stashes the thread draft
        // and restores the free draft (v1 free draft);
        // leaving restores the thread's, no leak.
        enter_new_chat(&mut s);
        assert!(s.new_chat);
        assert_eq!(s.draft.text, "free words");
        assert_eq!(
            s.thread_at(0).map(|th| th.draft.as_str()),
            Some("thread words")
        );
        s.draft = TextEdit::new("free words, more");
        s.select_thread(0);
        assert!(!s.new_chat);
        assert_eq!(s.draft.text, "thread words");
        assert_eq!(s.free_draft, "free words, more");
        // Sync keeps both keys; clearing the live
        // draft forgets its key (v1 keep).
        sync_stored_drafts(&mut s);
        assert_eq!(
            drafts::text_for(&s.stored_drafts, "thread:t1"),
            Some("thread words")
        );
        assert_eq!(
            drafts::text_for(&s.stored_drafts, drafts::FREE_KEY),
            Some("free words, more")
        );
        s.draft = TextEdit::default();
        sync_stored_drafts(&mut s);
        assert_eq!(drafts::text_for(&s.stored_drafts, "thread:t1"), None);
        assert_eq!(
            drafts::text_for(&s.stored_drafts, drafts::FREE_KEY),
            Some("free words, more"),
            "unvisited-by-clear free draft survives"
        );
    }

    #[test]
    fn queued_edit_ref_syncs_restores_and_clears_with_draft() {
        let mut s = State {
            selected: 0,
            draft: TextEdit::new("edited follow-up"),
            ..State::default()
        };
        if let Some(th) = s.thread_at_mut(0) {
            th.id = "t1".into();
        }
        let edit = drafts::queued_edit_ref("q1", r#"{"parts":[{"type":"text","text":"later"}]}"#);
        s.features.queued_editing = Some(edit.clone());
        sync_stored_drafts(&mut s);
        assert_eq!(
            drafts::queued_edit_for(&s.stored_drafts, "thread:t1"),
            Some(edit.clone()),
            "live draft carries the ref to disk"
        );
        // Leaving for new chat: the non-live thread
        // keeps its stored ref (restart/return
        // restores the edit, v1 #1153).
        enter_new_chat(&mut s);
        sync_stored_drafts(&mut s);
        assert_eq!(
            drafts::queued_edit_for(&s.stored_drafts, "thread:t1"),
            Some(edit),
            "non-live sync preserves the ref"
        );
        // Back on the thread with the draft cleared
        // whole: lock and stored ref forget together.
        s.select_thread(0);
        s.features.queued_editing = drafts::queued_edit_for(&s.stored_drafts, "thread:t1");
        s.draft = TextEdit::default();
        sync_stored_drafts(&mut s);
        assert!(s.features.queued_editing.is_none());
        assert_eq!(drafts::queued_edit_for(&s.stored_drafts, "thread:t1"), None);
        assert_eq!(drafts::text_for(&s.stored_drafts, "thread:t1"), None);
    }

    #[test]
    fn prompt_stash_carries_quote_chips_and_refuses_other_threads() {
        let mut s = State {
            open_thread: "thread-1".to_owned(),
            draft: TextEdit::new("check the retry loop"),
            ..State::default()
        };
        let mut chip = quote::make_terminal_quote(
            1,
            "thread-1".into(),
            quote::Intent::Explain,
            "/work".into(),
            None,
            None,
            "the retry loop never backs off",
        )
        .expect("chip");
        chip.comment = "check this".to_owned();
        s.quotes.push(chip);
        assert!(stash_current(&mut s));
        assert_eq!(s.draft.text, "", "composer cleared");
        assert!(s.quotes.is_empty(), "chips ride the entry, not stranded");
        assert_eq!(s.stashes.len(), 1);
        assert_eq!(s.stashes.list()[0].quotes[0].comment, "check this");
        assert_eq!(s.rest.notice.as_deref(), Some("Prompt stashed"));
        // Empty composer refuses, named.
        assert!(!stash_current(&mut s));
        assert_eq!(s.rest.notice.as_deref(), Some("Nothing to stash yet"));
        // Another conversation: entry stays stashed whole.
        s.open_thread = "thread-2".to_owned();
        restore_stash(&mut s, 1);
        assert_eq!(s.stashes.len(), 1, "quote keeps its prompt stashed");
        assert_eq!(
            s.rest.notice.as_deref(),
            Some("That prompt has a quote for another conversation. Restore it there.")
        );
        // Back home, a draft in the way is stashed first.
        s.open_thread = "thread-1".to_owned();
        s.draft = TextEdit::new("in the way");
        restore_stash(&mut s, 1);
        assert_eq!(s.draft.text, "check the retry loop");
        assert_eq!(s.quotes.len(), 1, "chip restored with its comment");
        assert_eq!(s.quotes[0].comment, "check this");
        assert_eq!(s.stashes.len(), 1, "the way draft was stashed");
        assert_eq!(s.stashes.list()[0].text, "in the way");
        assert_eq!(s.rest.notice.as_deref(), Some("Stashed prompt restored"));
    }

    #[test]
    fn queued_edit_stashes_draft_seeds_attachments_and_saves_parts() {
        // v1 editQueuedItem + submit: the draft in the
        // way is stashed, attachment parts seed borrowed
        // chips, Save/Enter updates in place with the
        // attachment part riding, composer clears whole.
        let mut s = State {
            open_thread: "thread-1".to_owned(),
            draft: TextEdit::new("in the way"),
            ..State::default()
        };
        let message = r#"{"parts":[{"type":"text","text":"later "},{"type":"attachment","asset_id":"a1","name":"shot.png","media_type":"image/png","size":42}]}"#;
        edit_queued(&mut s, "q1", message);
        assert_eq!(s.stashes.len(), 1, "draft in the way stashed");
        assert_eq!(s.stashes.list()[0].text, "in the way");
        assert_eq!(s.draft.text, "later ");
        assert_eq!(s.attachments.len(), 1);
        assert!(s.attachments[0].borrowed, "seeded chip is borrowed");
        assert!(s.features.queued_editing.is_some());
        // Edit again never reloads over typed words.
        s.draft = TextEdit::new("edited words");
        edit_queued(&mut s, "q1", message);
        assert_eq!(s.draft.text, "edited words");
        send(&mut s);
        assert!(s.features.queued_editing.is_none());
        assert_eq!(s.draft.text, "");
        assert!(s.attachments.is_empty(), "chips clear with the save");
        assert_eq!(s.rest.notice.as_deref(), Some("Queued follow-up updated"));
        let update = s
            .features
            .outbox
            .iter()
            .find_map(|call| match call {
                features::Call::QueueUpdate { id, message, .. } => Some((id, message)),
                _ => None,
            })
            .expect("queue.update queued");
        assert_eq!(update.0, "q1");
        let parts: serde_json::Value = serde_json::from_str(update.1).expect("parts json");
        assert_eq!(parts["parts"][0]["text"], "edited words");
        assert_eq!(parts["parts"][1]["type"], "attachment");
        assert_eq!(parts["parts"][1]["asset_id"], "a1");
        // A row that cannot round-trip refuses with the
        // current draft untouched (no stash, no lock).
        s.draft = TextEdit::new("keep me");
        edit_queued(
            &mut s,
            "q2",
            r#"{"parts":[{"type":"image","media_type":"image/png","data":"x"}]}"#,
        );
        assert_eq!(s.draft.text, "keep me");
        assert!(s.features.queued_editing.is_none());
        assert!(s.features.queue_error.is_some());
    }

    #[test]
    fn queued_alt_arrow_move_swaps_anchors_and_gates_at_ends() {
        // v1 QueuedRow Alt+Arrow / moveQueued: one
        // position past the neighbor crossed, anchored
        // on it; at either end nothing moves and no
        // call leaves.
        let mut s = State::default();
        s.features.queued = ["a", "b", "c"]
            .iter()
            .map(|id| features::QueuedItem {
                id: (*id).to_owned(),
                thread_id: "thread-1".to_owned(),
                message: "{}".to_owned(),
                paused: false,
                blocked_reason: None,
            })
            .collect();
        let order = |s: &State| {
            s.features
                .queued
                .iter()
                .map(|q| q.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(move_queued(&mut s, "b", QueueDir::Up), Some(0));
        assert_eq!(order(&s), ["b", "a", "c"]);
        assert!(matches!(
            s.features.outbox.last(),
            Some(features::Call::QueueMove { id, anchor_id, .. })
                if id == "b" && anchor_id == "a"
        ));
        // Top end: gated, no further call.
        let calls = s.features.outbox.len();
        assert_eq!(move_queued(&mut s, "b", QueueDir::Up), None);
        assert_eq!(s.features.outbox.len(), calls);
        assert_eq!(order(&s), ["b", "a", "c"]);
        // Walk down to the bottom, then gated there too.
        assert_eq!(move_queued(&mut s, "b", QueueDir::Down), Some(1));
        assert_eq!(move_queued(&mut s, "b", QueueDir::Down), Some(2));
        assert_eq!(order(&s), ["a", "c", "b"]);
        assert!(matches!(
            s.features.outbox.last(),
            Some(features::Call::QueueMove { id, anchor_id, .. })
                if id == "b" && anchor_id == "c"
        ));
        let calls = s.features.outbox.len();
        assert_eq!(move_queued(&mut s, "b", QueueDir::Down), None);
        assert_eq!(move_queued(&mut s, "gone", QueueDir::Up), None);
        assert_eq!(s.features.outbox.len(), calls);
    }

    #[test]
    fn queued_actions_hide_at_rest_and_steer_pill_reveals_on_hover() {
        // v1 0bd4050: actions hidden at rest across
        // single/multi-row queues (metadata only, the
        // preview reclaims the right column), hover
        // reveals them with the labelled Steer pill on
        // the right edge, remove to its left; a paused
        // row omits Steer.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_queued_tray(&mut state, Mode::Light);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("queued-steer-c").is_none(), "paused row: no Steer");
        // At rest the actions sit mounted out of
        // layout past the right edge; hover brings
        // them into the right column.
        let (rest_x, _) = rt.find("queued-edit-a").expect("edit mounted hidden");
        rt.state.features.queue_hover = Some("a".to_owned());
        rt.frame(1.0 / 60.0);
        let (edit_x, _) = rt.find("queued-edit-a").expect("edit reveals");
        assert!(
            edit_x < rest_x - 20.0,
            "revealed actions take the right column: {rest_x} -> {edit_x}"
        );
        let (remove_x, _) = rt.find("queued-remove-a").expect("remove reveals");
        let (steer_x, steer_y) = rt.find("queued-steer-a").expect("Steer pill reveals");
        assert!(
            edit_x < remove_x && remove_x < steer_x,
            "Steer on the right edge"
        );
        rt.pointer_down(steer_x, steer_y);
        rt.pointer_up(steer_x, steer_y);
        rt.frame(2.0 / 60.0);
        assert!(matches!(
            rt.state.features.outbox.last(),
            Some(features::Call::QueueSteer { id, .. }) if id == "a"
        ));
        assert_eq!(
            rt.state
                .features
                .queued
                .iter()
                .map(|q| q.id.as_str())
                .collect::<Vec<_>>(),
            ["b", "c"]
        );
        // A lone row hides at rest too (no pin): focus
        // is what reveals it.
        rt.state.features.queued.retain(|q| q.id == "b");
        rt.state.features.queue_hover = None;
        rt.frame(3.0 / 60.0);
        let (lone_rest_x, _) = rt.find("queued-edit-b").expect("edit mounted hidden");
        rt.state.features.queue_focus = Some("b".to_owned());
        rt.frame(4.0 / 60.0);
        let (lone_focus_x, _) = rt.find("queued-edit-b").expect("edit reveals");
        assert!(
            lone_focus_x < lone_rest_x - 20.0,
            "lone row reveals on focus only: {lone_rest_x} -> {lone_focus_x}"
        );
        assert!(rt.find("queued-steer-b").is_some(), "lone row Steer pill");
    }

    #[test]
    fn borrowed_marker_rides_stash_and_restore_fresh_stays_unmarked() {
        // #1878: a borrowed chip (restored from a sent
        // prompt) keeps its marker through stash/restore;
        // a fresh pick never gains one.
        let mut s = State {
            draft: TextEdit::new("look at these"),
            ..State::default()
        };
        let chip = |key: u64, name: &str, borrowed: bool| Attachment {
            key,
            name: name.to_owned(),
            image: true,
            state: AttachState::Ready {
                asset_id: format!("asset-{key}"),
                media_type: "image/png".to_owned(),
                size: 3,
            },
            borrowed,
        };
        s.attachments = vec![chip(1, "theirs.png", true), chip(2, "mine.png", false)];
        assert!(stash_current(&mut s));
        let held = &s.stashes.list()[0].attachments;
        assert!(held[0].borrowed, "borrowed rides the stash");
        assert!(!held[1].borrowed, "fresh stays unmarked");
        restore_stash(&mut s, 1);
        assert_eq!(s.attachments.len(), 2);
        assert!(s.attachments[0].borrowed, "marker restored");
        assert!(!s.attachments[1].borrowed);
    }

    #[test]
    fn transcript_scenes_paint_turns_and_work_fold_toggles() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_transcript(&mut state, Mode::Light, transcript::Slice::Tail);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("transcript-column").is_some());
        // 8e4c057 rich-bottom: previous card tail + footer,
        // then only the last turn whole with its card.
        assert!(rt.find("edited-card-prev").is_some());
        assert!(rt.find("footer-tail-prev").is_some());
        assert!(rt.find("user-4").is_some());
        assert!(rt.find("user-3").is_none(), "earlier turns scrolled off");
        assert!(rt.find("edited-card").is_some());
        assert!(rt.find("user-footer").is_none(), "no hover in ref framing");
        assert!(rt.find("footer-4").is_some());
        assert!(rt.find("composer").is_some(), "attached composer");
        let mut state = State::default();
        seed_transcript(&mut state, Mode::Light, transcript::Slice::Top);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("work-head-0").expect("work fold head");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.transcript[0].work_open, "fold toggles open");
        assert!(rt.find("diff").is_some(), "tool diff paints when open");
        // Seeded RTL scene (v1 #1875): Arabic/Hebrew prose
        // paints in the transcript column.
        let mut state = State::default();
        seed_transcript(&mut state, Mode::Light, transcript::Slice::Top);
        state.transcript = transcript::seed_rtl();
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("transcript-column").is_some());
        assert!(rt.find("composer").is_some());
    }

    #[test]
    fn connection_surfaces_paint_only_when_not_connected() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let connected = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        let mut rt = Runtime::new(connected, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-shield").is_none(), "seeded scene unchanged");
        assert!(rt.find("conn-unavailable").is_none());
        assert!(rt.find("conn-connecting").is_none());
        // Sidebar geometry: rail 52 + sidebar 256 => content starts 308.
        let (cx, _) = rt.find("content").expect("content present");
        assert!(cx > 308.0, "content centre right of sidebar seam: {cx}");
        assert!(rt.find("app-menu").is_some(), "titlebar app-menu present");
        assert!(rt.find("machine").is_some(), "machine filter present");
        let (x, y) = rt.find("thread-4").expect("thread row present");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, 4);
        // Connecting phase replaces content; machine dot paints.
        let mut rt = Runtime::new(State::default(), view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-connecting").is_some());
        assert!(rt.find("machine-dot").is_some());
        // Reconnecting: the shield (#1549) covers the window
        // under the titlebar, centred card, and nothing under
        // it takes a click (sidebar row press is swallowed).
        let reconnecting = State {
            conn: daemon::Conn::Reconnecting {
                delay_ms: 0,
                reason: None,
            },
            show_spinner: true,
            shield_shown: true,
            ..State::default()
        };
        let mut rt = Runtime::new(reconnecting, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (bx, by) = rt.find("conn-shield-card").expect("shield card");
        assert!((bx - 640.0).abs() < 40.0, "card centred: {bx}");
        assert!(by > 300.0, "card centred vertically: {by}");
        assert!(rt.find("composer").is_some(), "content kept under shield");
        let before = rt.state.selected;
        let (x, y) = rt.find("thread-4").expect("thread row under shield");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, before, "shield blocks clicks");
        // Unavailable phase with a working Reconnect button.
        let unavailable = State {
            conn: daemon::Conn::Unavailable {
                reason: "no daemon.token".to_owned(),
            },
            ..State::default()
        };
        let mut rt = Runtime::new(unavailable, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-unavailable").is_some());
        assert!(rt.find("reconnect").is_some());
    }

    #[test]
    fn projects_org_create_and_search_interactions() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        rt.frame(0.0);
        // Filter menu: Pinned keeps only the pinned thread row.
        click(&mut rt, "filter");
        assert!(rt.find("projects-filter-menu").is_some());
        click(&mut rt, "filter-pinned");
        assert_eq!(rt.state.projects_ui.filter, projects::Filter::Pinned);
        assert!(rt.find("thread-0").is_some(), "pinned row stays");
        assert!(rt.find("thread-1").is_none(), "unpinned row filtered");
        assert!(rt.find("project-block-1").is_none(), "empty group hidden");
        // Working paints the v1 empty message; its action clears.
        click(&mut rt, "filter");
        click(&mut rt, "filter-working");
        assert!(rt.find("projects-empty").is_some());
        click(&mut rt, "projects-empty-action");
        assert_eq!(rt.state.projects_ui.filter, projects::Filter::All);
        assert!(rt.find("thread-1").is_some());
        // Collapse Gamma, then expand it again.
        click(&mut rt, "thread-6");
        assert_eq!(rt.state.selected, 6, "Gamma thread press lands");
        click(&mut rt, "project-0");
        assert!(rt.state.projects[0].collapsed, "Alpha header press lands");
        click(&mut rt, "project-0");
        assert!(!rt.state.projects[0].collapsed);
        click(&mut rt, "project-2");
        assert!(rt.state.projects[2].collapsed, "Gamma header press lands");
        assert!(rt.find("thread-6").is_none(), "collapsed rows hide");
        click(&mut rt, "project-2");
        assert!(rt.find("thread-6").is_some());
        // View menu: Activity groups Pinned/Active.
        click(&mut rt, "sidebar-view");
        click(&mut rt, "view-activity");
        assert!(rt.find("activity-pinned").is_some());
        assert!(rt.find("activity-active").is_some());
        click(&mut rt, "sidebar-view");
        click(&mut rt, "view-projects");
        // Add menu -> system folder panel -> local append
        // + recorded add (one folder adds straight away).
        click(&mut rt, "add-project");
        assert!(rt.find("projects-add-menu").is_some());
        click(&mut rt, "add-repository");
        assert!(rt.file_dialog().is_some(), "folder panel opened");
        assert!(rt.file_dialog_multiple(), "several folders allowed");
        rt.resolve_file_dialog_files(Some(vec!["/home/grope/delta-api".into()]))
            .expect("panel answer lands");
        rt.frame(50.0);
        assert_eq!(rt.state.projects.len(), 4);
        assert_eq!(
            rt.state.projects[2].name, "delta-api",
            "unmentioned alphabetical, before Gamma"
        );
        assert_eq!(rt.state.projects_ui.pending_adds.len(), 1);
        assert_eq!(
            rt.state.projects_ui.pending_adds[0].path,
            "/home/grope/delta-api"
        );
        assert!(rt.find("project-block-2").is_some(), "new card paints");
        // Command palette: query narrows, thread result selects.
        click(&mut rt, "search");
        assert!(rt.find("palette").is_some());
        click(&mut rt, "palette-input");
        rt.paste("offline");
        rt.frame(60.0);
        assert!(rt.find("palette-item-0").is_some());
        click(&mut rt, "palette-item-0");
        assert_eq!(rt.state.selected, 4);
        assert!(!rt.state.rest.palette_open);
    }

    #[test]
    fn machine_filter_menu_filters_sidebar_lists() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        // Seeded members: seed-self (local) + seed-studio.
        // Seed threads/projects are local-owned, so the
        // remote filter hides them (v1 filterByMachine).
        state.rest.seed_scene();
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        rt.frame(0.0);
        assert!(rt.find("project-block-0").is_some());
        assert!(rt.find("recents").is_some());
        // Remote machine: projects, threads and recents hide.
        click(&mut rt, "machine");
        assert!(rt.find("machine-filter-all").is_some());
        assert!(rt.find("machine-filter-seed-studio").is_some());
        click(&mut rt, "machine-filter-seed-studio");
        assert_eq!(
            rt.state.settings.machine_filter.as_deref(),
            Some("seed-studio")
        );
        assert_eq!(rt.state.active_machine(), Some("seed-studio"));
        assert!(rt.find("project-block-0").is_none(), "no checkout there");
        assert!(rt.find("thread-0").is_none(), "local thread hidden");
        assert!(rt.find("recents").is_none(), "local free chats hidden");
        assert!(rt.find("projects-empty").is_some());
        // The empty state's way back clears the filter.
        click(&mut rt, "projects-empty-action");
        assert_eq!(rt.state.settings.machine_filter, None);
        assert!(rt.find("project-block-0").is_some());
        // Local machine: everything local stays.
        click(&mut rt, "machine");
        click(&mut rt, "machine-filter-seed-self");
        assert_eq!(rt.state.active_machine(), Some("seed-self"));
        assert!(rt.find("project-block-0").is_some());
        assert!(rt.find("thread-0").is_some());
        assert!(rt.find("recents").is_some());
        // All machines clears back to unfiltered.
        click(&mut rt, "machine");
        click(&mut rt, "machine-filter-all");
        assert_eq!(rt.state.settings.machine_filter, None);
        assert_eq!(rt.state.active_machine(), None);
        assert!(rt.find("project-block-0").is_some());
    }

    #[test]
    fn rest_palette_find_tasks_dialogs_and_onboarding() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_rest(&mut state, Mode::Light, 6);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        // Palette command by name: sidebar search, type, pick.
        // (Direct state mutation does not mark the view dirty in
        // Rune, so surfaces are opened through real controls.)
        macro_rules! command {
            ($name:expr) => {{
                click(&mut rt, "search");
                click(&mut rt, "palette-input");
                rt.paste($name);
                rt.frame(1.0);
                click(&mut rt, "palette-item-0");
            }};
        }
        rt.frame(0.0);
        assert!(rt.find("page-tasks").is_some());
        assert!(rt.find("task-list").is_some());
        // Board switch, then back to list and open a task.
        click(&mut rt, "task-view-1");
        assert!(rt.find("task-board").is_some());
        click(&mut rt, "task-view-0");
        click(&mut rt, "task-row-0");
        assert!(rt.find("task-detail").is_some());
        click(&mut rt, "task-criterion-2");
        assert!(rt.state.rest.tasks[0].criteria[2].1);
        // Delete asks first; cancel keeps the task.
        click(&mut rt, "task-delete");
        assert!(rt.find("alert-dialog").is_some());
        click(&mut rt, "dialog-cancel");
        assert_eq!(rt.state.rest.tasks.len(), 6);
        click(&mut rt, "task-back");
        // Rail home, palette command opens find over the
        // transcript (query seeded before the opening click).
        click(&mut rt, "rail-home");
        seed_transcript(&mut rt.state, Mode::Light, transcript::Slice::Tail);
        rt.state.rest.find_query = TextEdit::new("compare-and-swap");
        command!("Find in thread");
        assert!(rt.find("thread-find-bar").is_some());
        assert!(rt.find("thread-find-result-2").is_some());
        click(&mut rt, "thread-find-next");
        assert_eq!(rt.state.rest.find_index, 1);
        click(&mut rt, "thread-find-close");
        assert!(!rt.state.rest.find_open);
        // Machine menu -> Settings > Machines pane -> rename
        // seeded machine (list paints: Tailscale present here).
        click(&mut rt, "machine");
        assert!(rt.find("machine-menu").is_some());
        click(&mut rt, "machine-manage");
        assert!(rt.state.settings.open);
        assert_eq!(rt.state.settings.tab, settings::MACHINES_TAB);
        assert!(rt.find("page-machines").is_some());
        click(&mut rt, "machine-rename-1");
        rt.state.rest.machine_name = TextEdit::new("Studio Mac Pro");
        click(&mut rt, "machine-name-save");
        assert_eq!(rt.state.rest.machines[1].name, "Studio Mac Pro");
        assert!(
            rt.state
                .rest
                .intents
                .iter()
                .any(|i| i.starts_with("network.rename"))
        );
        // Onboarding hero -> agents -> projects -> style ->
        // connect -> done, entered via Replay welcome.
        click(&mut rt, "rail-home");
        command!("Replay welcome");
        assert!(rt.find("onboarding").is_some());
        click(&mut rt, "onboarding-start");
        assert_eq!(rt.state.rest.onboard, Some(1));
        assert!(rt.state.rest.onboard_visited[0]);
        click(&mut rt, "agents-continue");
        assert_eq!(rt.state.rest.onboard, Some(2));
        click(&mut rt, "projects-primary");
        assert_eq!(rt.state.rest.onboard, Some(3));
        click(&mut rt, "onboarding-style-continue");
        assert_eq!(rt.state.rest.onboard, Some(4));
        click(&mut rt, "onboarding-done");
        assert_eq!(rt.state.rest.onboard, None);
        assert!(rt.state.new_chat);
        // Inline rename via palette command commits locally;
        // seeded rows send nothing and record no intent.
        rt.state.new_chat = false;
        command!("Rename thread");
        rt.state.rest.rename_input = TextEdit::new("Renamed thread");
        click(&mut rt, "thread-rename-commit");
        assert_eq!(selected_title(&rt.state), "Renamed thread");
        assert!(rt.state.rest.palette_outbox.is_empty());
        assert!(
            !rt.state
                .rest
                .intents
                .iter()
                .any(|i| i.starts_with("threads.rename"))
        );
    }

    #[test]
    fn seeded_find_scene_carries_empty_pals_section() {
        // 6b5042c find refs show "Pals / No Pals yet" above
        // Projects; without it every sidebar row sits a
        // section-height above the ref (parity-termfind-r36).
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_rest(&mut state, Mode::Light, 1);
        assert_eq!(state.pals_ui.supported, Some(true));
        assert!(state.pals_ui.pals.is_empty());
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("pals-header").is_some(), "Pals section paints");
        assert!(rt.find("project-block-0").is_some());
    }

    #[test]
    fn tag_chip_filters_without_opening_and_toggles_off() {
        // v1 TagChips (#307): chip + "+N" paint on the
        // row; pressing the chip filters to that tag
        // without opening the thread, again clears.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        state.projects[0].threads[0].tags = vec!["urgent".to_owned(), "waiting".to_owned()];
        let selected = state.selected;
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("tag-chip-0").is_some(), "chip paints");
        assert!(rt.find("tag-more-0").is_some(), "+N paints");
        let (x, y) = rt.find("tag-chip-0").expect("chip target");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.5);
        assert_eq!(rt.state.projects_ui.tag.as_deref(), Some("urgent"));
        assert_eq!(rt.state.selected, selected, "row did not open");
        let (x, y) = rt.find("tag-chip-0").expect("chip still paints");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0);
        assert!(rt.state.projects_ui.tag.is_none(), "toggle clears");
    }

    #[test]
    fn pals_groups_headers_fold_full_row() {
        // v1 9f61367 SectionToggle + full-header
        // target: header press folds, nested action
        // buttons keep their own press, Groups stays
        // up while Pals fold, folded Groups keeps the
        // talking dot.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let state = State {
            conn: daemon::Conn::Connected,
            pals_ui: pals_ui::PalsUi::seeded(),
            ..State::default()
        };
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        let mut tick = 0.0;
        let mut click = |rt: &mut Runtime<State>, key: &str| {
            tick += 0.5;
            let (x, y) = rt.find(key).expect("click target present");
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(tick);
        };
        rt.frame(0.0);
        assert!(rt.find("pals-grid").is_some());
        assert!(rt.find("pal-group-row-group-release").is_some());
        // Nested New Pal press does not fold.
        click(&mut rt, "pals-new");
        assert!(!rt.state.pals_ui.pals_collapsed, "plus keeps its press");
        assert!(rt.find("pals-grid").is_some());
        // Full header folds Pals; Groups area stays.
        click(&mut rt, "pals-header");
        assert!(rt.state.pals_ui.pals_collapsed, "header press folds");
        assert!(rt.find("pals-grid").is_none(), "cards fold away");
        assert!(rt.find("pals-collapsed-mark").is_some(), "summary mark");
        assert!(
            rt.find("pal-group-row-group-release").is_some(),
            "groups stay up"
        );
        // Groups header folds its rows; talking dot stays.
        click(&mut rt, "pal-groups-header");
        assert!(rt.state.pals_ui.groups_collapsed);
        assert!(rt.find("pal-group-row-group-release").is_none());
        assert!(rt.find("groups-collapsed-talking").is_some());
        // Toggle title unfolds again, independently.
        click(&mut rt, "pals-section-toggle");
        assert!(!rt.state.pals_ui.pals_collapsed);
        assert!(rt.state.pals_ui.groups_collapsed);
        assert!(rt.find("pals-grid").is_some());
    }

    #[test]
    fn seeded_scenes_carry_empty_pals_section() {
        // 6b5042c rich-bottom, draft/model-picker, palette
        // and requests refs show "Pals / No Pals yet" above
        // Projects; without it every sidebar row sits a
        // section-height above the ref.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        for seed in [
            (|s: &mut State| {
                seed_transcript_ref(s, Mode::Dark, transcript::Slice::Tail);
            }) as fn(&mut State),
            |s: &mut State| seed_draft(s, Mode::Dark),
            |s: &mut State| seed_picker(s, Mode::Light),
            |s: &mut State| seed_composer(s, Mode::Light),
            |s: &mut State| seed_rest(s, Mode::Light, 0),
            |s: &mut State| seed_requests(s, Mode::Dark),
        ] {
            let mut state = State::default();
            seed(&mut state);
            assert_eq!(state.pals_ui.supported, Some(true));
            assert!(state.pals_ui.pals.is_empty());
            let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
            rt.frame(0.0);
            assert!(rt.find("pals-header").is_some(), "Pals section paints");
            assert!(rt.find("project-block-0").is_some());
        }
        // Scroll fix untouched: the transcript scroll row
        // still paints (items_start/stick_bottom in
        // transcript.rs, Grope's unscrollable-chat fix).
        let mut state = State::default();
        seed_transcript_ref(&mut state, Mode::Light, transcript::Slice::Tail);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("transcript-scroll").is_some());
        assert!(rt.find("transcript-column").is_some());
    }

    #[test]
    fn seeded_new_surfaces_paint() {
        // a29d4c6 surfaces with no v1 ref yet: sidebar
        // worktree groups, Settings > Storage worktrees,
        // Usage Profile. Scenes are the capture targets;
        // each must paint its surface, not a loading or
        // empty state.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_projects_worktrees(&mut state, Mode::Dark);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(
            rt.find("worktree-0-koko/retry-backoff").is_some(),
            "open cluster paints"
        );
        assert!(
            rt.find("worktree-1-koko/offline-queue").is_some(),
            "folded cluster paints"
        );

        let mut state = State::default();
        seed_settings_storage(&mut state, Mode::Light);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(
            rt.find("storage-worktrees-free").is_some(),
            "free-up paints for safe rows"
        );
        assert!(rt.find("storage-worktrees-show").is_some());

        let mut state = State::default();
        seed_usage_profile(&mut state, Mode::Dark);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("usage-profile").is_some(), "profile paints");
        assert!(rt.find("usage-calendar").is_some(), "calendar paints");
        assert!(rt.find("usage-day-2026-12-28").is_some());
    }

    #[test]
    fn pal_card_drag_reorders_and_click_still_opens() {
        // v1 palReorder: drag Scout onto Milo's slot,
        // drop commits the order and the release press
        // does not open Scout; a plain click still does.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let state = State {
            conn: daemon::Conn::Connected,
            pals_ui: pals_ui::PalsUi::seeded(),
            ..State::default()
        };
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (sx, sy) = rt.find("pal-card-scout").expect("scout card");
        let (mx, my) = rt.find("pal-card-milo").expect("milo card");
        rt.pointer_down(sx, sy);
        rt.pointer_move(mx, my);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("pal-drag-ghost").is_some(), "ghost lifts");
        rt.pointer_up(mx, my);
        rt.frame(2.0 / 60.0);
        assert!(rt.find("pal-drag-ghost").is_none(), "ghost drops");
        assert_eq!(
            rt.state.pals_ui.order[..4],
            ["riri", "rhea", "milo", "scout"].map(str::to_owned)
        );
        assert_ne!(
            rt.state.pals_ui.selected_pal.as_deref(),
            Some("scout"),
            "release press eaten"
        );
        // Plain click on the moved card opens it.
        let (sx, sy) = rt.find("pal-card-scout").expect("scout card moved");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(3.0 / 60.0);
        assert_eq!(rt.state.pals_ui.selected_pal.as_deref(), Some("scout"));
    }

    #[test]
    fn settings_nav_toggles_and_requests_queue() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_settings(&mut state, Mode::Light);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("page-settings").is_some());
        assert!(rt.find("settings-breadcrumb").is_some());
        // Nav switches pane.
        let (x, y) = rt.find("settings-tab-appearance").expect("appearance tab");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.settings.tab_label(), "Appearance");
        // Theme card pick records the daemon-shaped patch
        // (icon packs sit below the fold now).
        let (x, y) = rt.find("settings-theme-1").expect("dark theme card");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.settings.theme, 1);
        assert_eq!(rt.state.settings.patches, vec!["appearance=dark"]);
        // Back returns to the workspace.
        let (x, y) = rt.find("settings-back").expect("back row");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(3.0 / 60.0);
        assert!(!rt.state.settings.open);
        // Requests queue answers front-first.
        let mut state = State::default();
        seed_requests(&mut state, Mode::Light);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("request-card").is_some());
        let (x, y) = rt.find("request-option-0").expect("first option");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.settings.answered, vec!["allow_once"]);
        assert_eq!(rt.state.settings.requests.len(), 2);
    }

    #[test]
    fn dialog_outside_press_closes_nav_dialogs_only() {
        // v1 nav/overlay Dialog: a press outside the card
        // closes (busy onClose guards decline); kit
        // AlertDialog: a backdrop press does NOT close.
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let press = |rt: &mut Runtime<State>, x: f32, y: f32| {
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(1.0 / 60.0);
        };
        // Snooze (nav Dialog): inside press stays, outside
        // press closes.
        let mut state = State::default();
        state.rest.dialog = Some(rest::Dialog::Snooze {
            idx: 0,
            id: String::new(),
        });
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("alert-dialog").expect("snooze paints");
        press(&mut rt, x, y - 120.0);
        assert!(rt.state.rest.dialog.is_some(), "inside press keeps snooze");
        press(&mut rt, 8.0, 8.0);
        assert!(
            rt.state.rest.dialog.is_none(),
            "outside press closes snooze"
        );
        // Confirm (AlertDialog): outside press never closes.
        let mut state = State::default();
        state.rest.dialog = Some(rest::Dialog::Confirm {
            title: "Delete?".into(),
            desc: String::new(),
            action: "Delete".into(),
            intent: String::new(),
            drop_task: None,
            archive_thread: None,
        });
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_some(), "alert backdrop press inert");
        // AddMachine busy join declines the outside press.
        let mut state = State::default();
        state.rest.dialog = Some(rest::Dialog::AddMachine);
        state.rest.join_busy = true;
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_some(), "busy join refuses close");
        rt.state.rest.join_busy = false;
        rt.frame(2.0 / 60.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_none(), "idle join closes outside");
        // AddSecret (nav Dialog): busy save declines and
        // keeps the value; idle outside press closes and
        // clears it. AddSshMachine closes outside too.
        let mut state = State::default();
        state.rest.dialog = Some(rest::Dialog::AddSecret {
            thread_id: None,
            project_id: Some("p".into()),
            project_name: String::new(),
        });
        state.rest.secret.value = TextEdit::new("sk-test");
        state.rest.secret.busy = true;
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("add-secret").expect("add-secret paints");
        press(&mut rt, x, y);
        assert!(rt.state.rest.dialog.is_some(), "inside keeps add-secret");
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_some(), "busy save refuses close");
        rt.state.rest.secret.busy = false;
        rt.frame(2.0 / 60.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_none(), "outside closes add-secret");
        assert!(rt.state.rest.secret.value.text.is_empty(), "value cleared");
        let mut state = State::default();
        state.rest.dialog = Some(rest::Dialog::AddSshMachine { advanced: false });
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.rest.dialog.is_none(), "outside closes ssh dialog");
        // Export (nav Dialog): outside closes, saving refuses.
        let mut state = State::default();
        state.features.export = Some(export_thread::Dialog::new(
            "t1".into(),
            None,
            "Thread".into(),
        ));
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("export-thread").expect("export paints");
        press(&mut rt, x, y);
        assert!(
            rt.state.features.export.is_some(),
            "inside press keeps export"
        );
        if let Some(dialog) = &mut rt.state.features.export {
            dialog.busy = true;
        }
        rt.frame(2.0 / 60.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.features.export.is_some(), "saving refuses close");
        if let Some(dialog) = &mut rt.state.features.export {
            dialog.busy = false;
        }
        rt.frame(3.0 / 60.0);
        press(&mut rt, 8.0, 8.0);
        assert!(rt.state.features.export.is_none(), "outside closes export");
        // Crash offer (nav Dialog): outside closes.
        let mut state = State::default();
        state.features.open_crash(report_dialog::Draft {
            title: "Crash".into(),
            body: "details".into(),
        });
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("crash-offer").expect("crash offer paints");
        press(&mut rt, x, y);
        assert!(
            rt.state.features.report.is_some(),
            "inside keeps crash offer"
        );
        press(&mut rt, 8.0, 8.0);
        assert!(
            rt.state.features.report.is_none(),
            "outside closes crash offer"
        );
        // What's new already dismisses on scrim press; an
        // inside press must not.
        let state = State {
            whats_new: whats_new::WhatsNew::seeded(),
            ..State::default()
        };
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("whats-new").expect("whats-new paints");
        press(&mut rt, x, y);
        assert!(rt.state.whats_new.open.is_some(), "inside keeps whats-new");
        press(&mut rt, 8.0, 8.0);
        assert!(
            rt.state.whats_new.open.is_none(),
            "outside closes whats-new"
        );
    }
}

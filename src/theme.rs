//! Color themes (v1 `theme/catalog.ts` + `theme/store.ts` at
//! `8b581ff`, PR #1715 theme studio): the built-in catalog
//! (6 signature + the editor/minimal seed catalog), the seed
//! color math, and per-variant active ids persisted in
//! `theme-studio.json` under this app's own root (never v1's
//! config dir). Custom themes, import/export, syntax/terminal
//! palettes, and window backdrops are owed slices; see
//! docs/theme-studio-port.md. The default `koko` theme keeps
//! the exact pre-delta tokens (`Tokens::of` fast path in
//! main.rs); any other seed re-derives the chrome tokens.

use serde_json::{Value, json};

/// Which chrome variant a theme definition belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Light,
    Dark,
}

impl Variant {
    pub fn is_dark(self) -> bool {
        self == Self::Dark
    }
}

/// Picker filter categories (v1 `THEME_CATEGORIES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Signature,
    Editor,
    Minimal,
    Custom,
}

impl Category {
    /// v1 `ThemeCategory` wire id (palette keywords).
    pub fn id(self) -> &'static str {
        match self {
            Self::Signature => "signature",
            Self::Editor => "editor",
            Self::Minimal => "minimal",
            Self::Custom => "custom",
        }
    }
}

/// Default sidebar opacity for translucent window material
/// (v1 `defaultVariantMaterial` at `8b581ff`: 80, down from
/// 90; the sharp-Linux 97 case waits for the material model,
/// which is not ported yet — the window stays solid, so no
/// seeded frame paints this yet).
pub const DEFAULT_SIDEBAR_OPACITY: u8 = 80;

/// One theme definition: identity plus the seed colors the
/// chrome derives from (v1 `KokoThemeDefinition.seed` subset:
/// surface/ink/accent + semantic diff/skill colors; fonts and
/// contrast are owed with the studio sheet).
#[derive(Debug, Clone, Copy)]
pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub variant: Variant,
    pub category: Category,
    pub description: &'static str,
    pub surface: u32,
    pub ink: u32,
    pub accent: u32,
    pub diff_added: u32,
    pub diff_removed: u32,
    pub skill: u32,
}

const fn def(
    id: &'static str,
    name: &'static str,
    variant: Variant,
    category: Category,
    description: &'static str,
    seed: [u32; 6],
) -> Def {
    Def {
        id,
        name,
        variant,
        category,
        description,
        surface: seed[0],
        ink: seed[1],
        accent: seed[2],
        diff_added: seed[3],
        diff_removed: seed[4],
        skill: seed[5],
    }
}

use Category::{Editor, Minimal, Signature};
use Variant::{Dark, Light};

/// Built-in catalog in v1 order: signature themes first, then
/// the seed catalog in `CODE_THEME_OPTIONS` order (the `koko`
/// option is the signature pair above, not repeated). Seeds
/// are v1 `theme.seed.generated.ts` values verbatim.
pub static BUILTIN: &[Def] = &[
    // Signature (v1 SIGNATURE_THEMES).
    def(
        "koko",
        "Koko Carbon",
        Dark,
        Signature,
        "Carbon neutral with Koko Lime.",
        [0x151515, 0xF1F0EA, 0xD8F795, 0x40C977, 0xFA423E, 0xAD7BF9],
    ),
    def(
        "koko",
        "Koko Bone",
        Light,
        Signature,
        "Warm bone paper with olive and crisp blue controls.",
        [0xF1F0EA, 0x151515, 0x526D28, 0x00A240, 0xBA2623, 0x924FF7],
    ),
    def(
        "koko-lime",
        "Koko Lime Light",
        Light,
        Signature,
        "Bone-sage paper paired with vivid olive-lime accents.",
        [0xF4F6EE, 0x151515, 0x4D7C0F, 0x15803D, 0xBA2623, 0x7C3AED],
    ),
    def(
        "koko-pitch",
        "Koko Pitch",
        Dark,
        Signature,
        "True dark OLED canvas with Koko Lime.",
        [0x09090B, 0xF1F0EA, 0xD8F795, 0x40C977, 0xFA423E, 0xAD7BF9],
    ),
    def(
        "koko-mono",
        "Koko Mono",
        Dark,
        Signature,
        "Pure carbon and bone with monochrome accents.",
        [0x161616, 0xF1F0EA, 0xD4D4D8, 0x52C47D, 0xE56864, 0xA1A1AA],
    ),
    def(
        "koko-mono",
        "Koko Mono Light",
        Light,
        Signature,
        "Quiet bone canvas with graphite accents.",
        [0xF5F5F3, 0x171717, 0x3F3F46, 0x15803D, 0xB91C1C, 0x52525B],
    ),
    // Seed catalog (v1 CODE_THEME_OPTIONS order).
    def(
        "absolutely",
        "Absolutely Light",
        Light,
        Minimal,
        "",
        [0xF9F9F7, 0x2D2D2B, 0xCC7D5E, 0x00C853, 0xFF5F38, 0xCC7D5E],
    ),
    def(
        "absolutely",
        "Absolutely Dark",
        Dark,
        Minimal,
        "",
        [0x2D2D2B, 0xF9F9F7, 0xCC7D5E, 0x00C853, 0xFF5F38, 0xCC7D5E],
    ),
    def(
        "ayu",
        "Ayu",
        Dark,
        Editor,
        "",
        [0x0B0E14, 0xBFBDB6, 0xE6B450, 0x7FD962, 0xEA6C73, 0xCDA1FA],
    ),
    def(
        "catppuccin",
        "Catppuccin Latte",
        Light,
        Editor,
        "",
        [0xEFF1F5, 0x4C4F69, 0x8839EF, 0x40A02B, 0xD20F39, 0x8839EF],
    ),
    def(
        "catppuccin",
        "Catppuccin Mocha",
        Dark,
        Editor,
        "",
        [0x1E1E2E, 0xCDD6F4, 0xCBA6F7, 0xA6E3A1, 0xF38BA8, 0xCBA6F7],
    ),
    def(
        "codex",
        "Codex Light",
        Light,
        Minimal,
        "",
        [0xFFFFFF, 0x0D0D0D, 0x0169CC, 0x00A240, 0xE02E2A, 0x751ED9],
    ),
    def(
        "codex",
        "Codex Dark",
        Dark,
        Minimal,
        "",
        [0x111111, 0xFCFCFC, 0x0169CC, 0x00A240, 0xE02E2A, 0xB06DFF],
    ),
    def(
        "dracula",
        "Dracula",
        Dark,
        Editor,
        "",
        [0x282A36, 0xF8F8F2, 0xFF79C6, 0x50FA7B, 0xFF5555, 0xFF79C6],
    ),
    def(
        "everforest",
        "Everforest Light",
        Light,
        Editor,
        "",
        [0xFDF6E3, 0x5C6A72, 0x93B259, 0x8DA101, 0xF85552, 0xDF69BA],
    ),
    def(
        "everforest",
        "Everforest Dark",
        Dark,
        Editor,
        "",
        [0x2D353B, 0xD3C6AA, 0xA7C080, 0xA7C080, 0xE67E80, 0xD699B6],
    ),
    def(
        "github",
        "GitHub Light",
        Light,
        Editor,
        "",
        [0xFFFFFF, 0x1F2328, 0x0969DA, 0x1A7F37, 0xCF222E, 0x8250DF],
    ),
    def(
        "github",
        "GitHub Dark",
        Dark,
        Editor,
        "",
        [0x0D1117, 0xE6EDF3, 0x1F6FEB, 0x3FB950, 0xF85149, 0xBC8CFF],
    ),
    def(
        "gruvbox",
        "Gruvbox Light",
        Light,
        Editor,
        "",
        [0xFBF1C7, 0x3C3836, 0x458588, 0x3C3836, 0xCC241D, 0xB16286],
    ),
    def(
        "gruvbox",
        "Gruvbox Dark",
        Dark,
        Editor,
        "",
        [0x282828, 0xEBDBB2, 0x458588, 0xEBDBB2, 0xCC241D, 0xB16286],
    ),
    def(
        "linear",
        "Linear Light",
        Light,
        Minimal,
        "",
        [0xFCFCFD, 0x1B1B1B, 0x5E6AD2, 0x52A450, 0xC94446, 0x8160D8],
    ),
    def(
        "linear",
        "Linear Dark",
        Dark,
        Minimal,
        "",
        [0x0F0F11, 0xE3E4E6, 0x606ACC, 0x69C967, 0xFF7E78, 0xC2A1FF],
    ),
    def(
        "lobster",
        "Lobster",
        Dark,
        Editor,
        "",
        [0x111827, 0xE4E4E7, 0xFF5C5C, 0x22C55E, 0xFF5C5C, 0x3B82F6],
    ),
    def(
        "material",
        "Material",
        Dark,
        Editor,
        "",
        [0x212121, 0xEEFFFF, 0x80CBC4, 0xC3E88D, 0xF07178, 0xC792EA],
    ),
    def(
        "matrix",
        "Matrix",
        Dark,
        Editor,
        "",
        [0x040805, 0xB8FFCA, 0x1EFF5A, 0x1EFF5A, 0xFA423E, 0x1EFF5A],
    ),
    def(
        "monokai",
        "Monokai",
        Dark,
        Editor,
        "",
        [0x272822, 0xF8F8F2, 0x99947C, 0x86B42B, 0xC4265E, 0x8C6BC8],
    ),
    def(
        "night-owl",
        "Night Owl",
        Dark,
        Editor,
        "",
        [0x011627, 0xD6DEEB, 0x44596B, 0xC5E478, 0xEF5350, 0xC792EA],
    ),
    def(
        "nord",
        "Nord",
        Dark,
        Editor,
        "",
        [0x2E3440, 0xD8DEE9, 0x88C0D0, 0xA3BE8C, 0xBF616A, 0xB48EAD],
    ),
    def(
        "notion",
        "Notion Light",
        Light,
        Minimal,
        "",
        [0xFFFFFF, 0x37352F, 0x3183D8, 0x008000, 0xA31515, 0x0000FF],
    ),
    def(
        "notion",
        "Notion Dark",
        Dark,
        Minimal,
        "",
        [0x191919, 0xD9D9D8, 0x3183D8, 0x4EC9B0, 0xFA423E, 0x3183D8],
    ),
    def(
        "one",
        "One Light",
        Light,
        Editor,
        "",
        [0xFAFAFA, 0x383A42, 0x526FFF, 0x3BBA54, 0xE45649, 0x526FFF],
    ),
    def(
        "one",
        "One Dark",
        Dark,
        Editor,
        "",
        [0x282C34, 0xABB2BF, 0x4D78CC, 0x8CC265, 0xE05561, 0xC162DE],
    ),
    def(
        "oscurange",
        "Oscurange",
        Dark,
        Editor,
        "",
        [0x0B0B0F, 0xE6E6E6, 0xF9B98C, 0x40C977, 0xFA423E, 0x479FFA],
    ),
    def(
        "proof",
        "Proof",
        Light,
        Minimal,
        "",
        [0xF5F3ED, 0x2F312D, 0x3D755D, 0x3D755D, 0xBA2623, 0x5F6AC2],
    ),
    def(
        "raycast",
        "Raycast Light",
        Light,
        Minimal,
        "",
        [0xFFFFFF, 0x030303, 0xFF6363, 0x006B4F, 0xB12424, 0x9A1B6E],
    ),
    def(
        "raycast",
        "Raycast Dark",
        Dark,
        Minimal,
        "",
        [0x101010, 0xFEFEFE, 0xFF6363, 0x59D499, 0xFF6363, 0xCF2F98],
    ),
    def(
        "rose-pine",
        "Rose Pine Dawn",
        Light,
        Editor,
        "",
        [0xFAF4ED, 0x575279, 0xD7827E, 0x56949F, 0x797593, 0x907AA9],
    ),
    def(
        "rose-pine",
        "Rose Pine Moon",
        Dark,
        Editor,
        "",
        [0x232136, 0xE0DEF4, 0xEA9A97, 0x9CCFD8, 0x908CAA, 0xC4A7E7],
    ),
    def(
        "sentry",
        "Sentry",
        Dark,
        Editor,
        "",
        [0x2D2935, 0xE6DFF9, 0x7055F6, 0x8EE6D7, 0xFA423E, 0x7055F6],
    ),
    def(
        "solarized",
        "Solarized Light",
        Light,
        Editor,
        "",
        [0xFDF6E3, 0x657B83, 0xB58900, 0x859900, 0xDC322F, 0xD33682],
    ),
    def(
        "solarized",
        "Solarized Dark",
        Dark,
        Editor,
        "",
        [0x002B36, 0x839496, 0xD30102, 0x859900, 0xDC322F, 0xD33682],
    ),
    def(
        "temple",
        "Temple",
        Dark,
        Editor,
        "",
        [0x02120C, 0xC7E6DA, 0xE4F222, 0x40C977, 0xFA423E, 0xE4F222],
    ),
    def(
        "tokyo-night",
        "Tokyo Night",
        Dark,
        Editor,
        "",
        [0x1A1B26, 0xA9B1D6, 0x3D59A1, 0x449DAB, 0x914C54, 0x9D7CD8],
    ),
    def(
        "vercel",
        "Vercel Light",
        Light,
        Minimal,
        "",
        [0xFFFFFF, 0x171717, 0x006AFF, 0x28A948, 0xEB001D, 0xA100F8],
    ),
    def(
        "vercel",
        "Vercel Dark",
        Dark,
        Minimal,
        "",
        [0x000000, 0xEDEDED, 0x006EFE, 0x00AD3A, 0xF13342, 0x9540D5],
    ),
    def(
        "vscode-plus",
        "VS Code Plus Light",
        Light,
        Editor,
        "",
        [0xFFFFFF, 0x000000, 0x007ACC, 0x008000, 0xEE0000, 0x0000FF],
    ),
    def(
        "vscode-plus",
        "VS Code Plus Dark",
        Dark,
        Editor,
        "",
        [0x1E1E1E, 0xD4D4D4, 0x007ACC, 0x369432, 0xF44747, 0x000080],
    ),
];

pub const DEFAULT_ID: &str = "koko";

/// Themes for one variant, catalog order (v1
/// `listThemesForVariant` without custom themes yet).
pub fn list(variant: Variant) -> Vec<&'static Def> {
    BUILTIN.iter().filter(|d| d.variant == variant).collect()
}

/// Theme by id for a variant; unknown ids fall back to the
/// default Koko theme of that variant (v1 `findTheme`).
pub fn find(id: &str, variant: Variant) -> &'static Def {
    BUILTIN
        .iter()
        .find(|d| d.id == id && d.variant == variant)
        // Catalog order pins the defaults first (test-pinned):
        // Koko Carbon, then Koko Bone.
        .unwrap_or(match variant {
            Variant::Dark => &BUILTIN[0],
            Variant::Light => &BUILTIN[1],
        })
}

// Color math (v1 catalog.ts): mix, WCAG luminance/contrast,
// ensure-contrast, on-accent pick. Colors are 0xRRGGBB.

fn channels(rgb: u32) -> [f32; 3] {
    let byte = |shift: u32| f32::from(u8::try_from((rgb >> shift) & 0xFF).unwrap_or(0));
    [byte(16), byte(8), byte(0)]
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "channels are rounded and clamped to 0..=255 first"
)]
fn pack(ch: [f32; 3]) -> u32 {
    let one = |v: f32| v.round().clamp(0.0, 255.0) as u32;
    (one(ch[0]) << 16) | (one(ch[1]) << 8) | one(ch[2])
}

/// v1 `mixHexColors`: linear sRGB mix toward `b` by `amount`.
pub fn mix(a: u32, b: u32, amount: f32) -> u32 {
    let (a, b) = (channels(a), channels(b));
    let t = amount.clamp(0.0, 1.0);
    pack([
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ])
}

/// v1 `relativeLuminance`.
pub fn luminance(rgb: u32) -> f32 {
    let lin = |c: f32| {
        let x = c / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    let ch = channels(rgb);
    0.2126 * lin(ch[0]) + 0.7152 * lin(ch[1]) + 0.0722 * lin(ch[2])
}

/// v1 `wcagContrast`.
pub fn contrast(a: u32, b: u32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// v1 `ensureContrast`: shift toward white/black until the
/// foreground meets `min_ratio` on the background.
pub fn ensure_contrast(fg: u32, bg: u32, min_ratio: f32) -> u32 {
    if contrast(fg, bg) >= min_ratio {
        return fg;
    }
    let target = if luminance(bg) < 0.45 {
        0xFF_FFFF
    } else {
        0x11_1111
    };
    for i in 1..=20_u8 {
        let candidate = mix(fg, target, f32::from(i) / 20.0);
        if contrast(candidate, bg) >= min_ratio {
            return candidate;
        }
    }
    target
}

/// v1 `onAccentColor`: dark carbon text on pale accents,
/// white otherwise.
pub fn on_accent(accent: u32) -> u32 {
    if luminance(accent) > 0.36 {
        0x15_1515
    } else {
        0xFF_FFFF
    }
}

/// Per-variant active theme ids (v1 `theme-studio.json`
/// version 1 `activeThemeIds`; the `backgrounds` half of the
/// file is preserved verbatim on save until the backdrop
/// slice lands, so this lane never clobbers it).
#[derive(Debug, Clone)]
pub struct ThemeState {
    pub dark_id: String,
    pub light_id: String,
    /// Last save failure, named in the picker.
    pub error: Option<String>,
    /// Persist selections to disk. Live state does; seeded
    /// scenes and tests turn it off so a pick never writes
    /// the real `theme-studio.json`.
    pub persist: bool,
    /// Untouched remainder of the loaded file (backgrounds).
    rest: Value,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            dark_id: DEFAULT_ID.to_owned(),
            light_id: DEFAULT_ID.to_owned(),
            error: None,
            persist: true,
            rest: json!({}),
        }
    }
}

impl ThemeState {
    pub fn active(&self, variant: Variant) -> &'static Def {
        find(
            if variant.is_dark() {
                &self.dark_id
            } else {
                &self.light_id
            },
            variant,
        )
    }

    /// Tolerant parse (v1 `loadFromDisk`): bad shapes fall
    /// back to the default id per variant, never an error.
    pub fn parse(value: &Value) -> Self {
        let ids = value.get("activeThemeIds");
        let pick = |key: &str| {
            ids.and_then(|ids| ids.get(key))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .unwrap_or(DEFAULT_ID)
                .to_owned()
        };
        let mut rest = value.clone();
        if let Some(obj) = rest.as_object_mut() {
            obj.remove("activeThemeIds");
            obj.remove("version");
        } else {
            rest = json!({});
        }
        Self {
            dark_id: pick("dark"),
            light_id: pick("light"),
            error: None,
            persist: true,
            rest,
        }
    }

    pub fn to_json(&self) -> Value {
        let mut out = if self.rest.is_object() {
            self.rest.clone()
        } else {
            json!({})
        };
        out["version"] = json!(1);
        out["activeThemeIds"] = json!({
            "dark": self.dark_id,
            "light": self.light_id,
        });
        out
    }

    fn path() -> Option<std::path::PathBuf> {
        crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("theme-studio.json"))
    }

    /// Loads live only (seeded scenes keep the default Koko
    /// theme); a missing/unreadable file is the defaults.
    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value))
    }

    /// Selects a theme for a variant and persists (v1
    /// `selectTheme`); failure is recorded for the picker
    /// instead of pretending the choice stuck. The in-memory
    /// choice still applies for the session.
    pub fn select(&mut self, variant: Variant, id: &str) {
        let target = find(id, variant);
        if variant.is_dark() {
            self.dark_id = target.id.to_owned();
        } else {
            self.light_id = target.id.to_owned();
        }
        self.error = if self.persist {
            self.save().err()
        } else {
            None
        };
    }

    /// Active backdrop kind for a variant from the preserved
    /// `backgrounds` half (v1 `studio.backgrounds[v].kind`);
    /// `None` when unset or `"none"`. Backdrops themselves
    /// are an owed slice, so this only reports a kind some
    /// other writer stored.
    pub fn background_kind(&self, variant: Variant) -> Option<String> {
        let key = if variant.is_dark() { "dark" } else { "light" };
        self.rest
            .get("backgrounds")
            .and_then(|b| b.get(key))
            .and_then(|b| b.get("kind"))
            .and_then(Value::as_str)
            .filter(|kind| !kind.is_empty() && *kind != "none")
            .map(str::to_owned)
    }

    /// Clear the backdrop for a variant (v1 palette
    /// `setBackground(variant, { kind: 'none' })`), keeping
    /// the rest of its stored background settings.
    pub fn clear_background(&mut self, variant: Variant) {
        let key = if variant.is_dark() { "dark" } else { "light" };
        if !self.rest.is_object() {
            self.rest = json!({});
        }
        if let Some(obj) = self.rest.as_object_mut() {
            let backgrounds = obj.entry("backgrounds").or_insert_with(|| json!({}));
            if !backgrounds.is_object() {
                *backgrounds = json!({});
            }
            if let Some(backgrounds) = backgrounds.as_object_mut() {
                let entry = backgrounds.entry(key).or_insert_with(|| json!({}));
                if !entry.is_object() {
                    *entry = json!({});
                }
                entry["kind"] = json!("none");
            }
        }
        self.error = if self.persist {
            self.save().err()
        } else {
            None
        };
    }
    fn save(&self) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| "no app data directory".to_owned())?;
        let root = path
            .parent()
            .ok_or_else(|| "no app data directory".to_owned())?;
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        // Atomic write like v1: tmp beside the target, rename.
        let tmp = root.join(format!(".theme-studio.json.tmp-{}", std::process::id()));
        let text = serde_json::to_string_pretty(&self.to_json()).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_counts_match_v1() {
        // 3 signature + 26 seed dark; 3 signature + 15 seed light.
        assert_eq!(list(Variant::Dark).len(), 29);
        assert_eq!(list(Variant::Light).len(), 18);
        assert_eq!(list(Variant::Dark)[0].name, "Koko Carbon");
        assert_eq!(list(Variant::Light)[0].name, "Koko Bone");
    }

    #[test]
    fn find_falls_back_to_default() {
        assert_eq!(find("catppuccin", Variant::Dark).name, "Catppuccin Mocha");
        assert_eq!(find("catppuccin", Variant::Light).name, "Catppuccin Latte");
        // Dark-only theme asked as light, and unknown ids, land on Koko.
        assert_eq!(find("dracula", Variant::Light).id, "koko");
        assert_eq!(find("nope", Variant::Dark).name, "Koko Carbon");
    }

    #[test]
    fn color_math_matches_v1() {
        assert_eq!(mix(0x000000, 0xFFFFFF, 0.5), 0x808080);
        assert_eq!(mix(0x151515, 0xFFFFFF, 0.0), 0x151515);
        assert!(contrast(0xFFFFFF, 0x000000) > 20.9);
        // Pale lime takes carbon text; blue takes white.
        assert_eq!(on_accent(0xD8F795), 0x151515);
        assert_eq!(on_accent(0x0169CC), 0xFFFFFF);
        // A low-contrast accent is shifted until it passes 4.5:1.
        let fixed = ensure_contrast(0x44596B, 0x011627, 4.5);
        assert!(contrast(fixed, 0x011627) >= 4.5);
        assert_eq!(ensure_contrast(0xFFFFFF, 0x000000, 4.5), 0xFFFFFF);
    }

    #[test]
    fn state_parse_and_roundtrip_preserve_backgrounds() {
        let raw = json!({
            "version": 1,
            "activeThemeIds": { "dark": "catppuccin", "light": "  " },
            "backgrounds": { "dark": { "kind": "gradient" } },
        });
        let state = ThemeState::parse(&raw);
        assert_eq!(state.dark_id, "catppuccin");
        assert_eq!(state.light_id, "koko");
        let out = state.to_json();
        assert_eq!(out["version"], 1);
        assert_eq!(out["activeThemeIds"]["dark"], "catppuccin");
        assert_eq!(out["backgrounds"]["dark"]["kind"], "gradient");
        // Garbage is defaults, never a panic.
        let state = ThemeState::parse(&json!("junk"));
        assert_eq!(state.active(Variant::Dark).id, "koko");
    }

    #[test]
    fn background_kind_and_clear() {
        let mut state = ThemeState::parse(&json!({
            "version": 1,
            "backgrounds": {
                "dark": { "kind": "gradient", "angle": 45 },
                "light": { "kind": "none" },
            },
        }));
        state.persist = false;
        assert_eq!(
            state.background_kind(Variant::Dark).as_deref(),
            Some("gradient")
        );
        assert_eq!(state.background_kind(Variant::Light), None);
        state.clear_background(Variant::Dark);
        assert_eq!(state.background_kind(Variant::Dark), None);
        // Sibling background settings survive the clear.
        assert_eq!(state.to_json()["backgrounds"]["dark"]["angle"], 45);
        assert_eq!(state.to_json()["backgrounds"]["dark"]["kind"], "none");
        // No stored backgrounds: no kind, clear still records none.
        let mut fresh = ThemeState {
            persist: false,
            ..ThemeState::default()
        };
        assert_eq!(fresh.background_kind(Variant::Dark), None);
        fresh.clear_background(Variant::Light);
        assert_eq!(fresh.to_json()["backgrounds"]["light"]["kind"], "none");
    }

    #[test]
    fn sidebar_opacity_default_is_80() {
        // v1 8b581ff defaultVariantMaterial (was 90).
        assert_eq!(DEFAULT_SIDEBAR_OPACITY, 80);
        assert_eq!(Category::Signature.id(), "signature");
    }
}

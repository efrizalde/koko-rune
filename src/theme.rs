//! Color themes (v1 `theme/catalog.ts` + `theme/store.ts` at
//! `8b581ff`, PR #1715 theme studio): the built-in catalog
//! (6 signature + the editor/minimal seed catalog), the seed
//! color math, per-variant active ids persisted in
//! `theme-studio.json`, and custom themes as one JSON file
//! per theme under `themes/` (studio sheet slice), all under
//! this app's own root (never v1's config dir).
//! Import/export beyond the Koko share code, syntax/terminal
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

    pub fn name(self) -> &'static str {
        if self.is_dark() { "dark" } else { "light" }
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

/// Owned theme definition (v1 `KokoThemeDefinition`): a
/// built-in catalog entry or a custom theme from `themes/`.
/// Seed colors plus the contrast strength; fonts/syntax and
/// any other seed keys ride along verbatim in `seed_rest` /
/// `syntax` so saving never clobbers what this slice does
/// not render yet (fonts/syntax land with slice 6).
#[derive(Debug, Clone)]
pub struct ThemeDef {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub variant: Variant,
    pub category: Category,
    pub builtin: bool,
    pub surface: u32,
    pub ink: u32,
    pub accent: u32,
    pub diff_added: u32,
    pub diff_removed: u32,
    pub skill: u32,
    /// Seed contrast strength 0..=100 (v1 `seed.contrast`).
    pub contrast: u8,
    /// File under `themes/` for custom themes.
    pub custom_file: Option<std::path::PathBuf>,
    /// Untouched seed keys (fonts, opaqueWindows, ...).
    seed_rest: Value,
    /// Untouched syntax slots, hex-validated on load.
    syntax: Option<Value>,
}

impl From<&Def> for ThemeDef {
    fn from(def: &Def) -> Self {
        Self {
            id: def.id.to_owned(),
            name: def.name.to_owned(),
            description: (!def.description.is_empty()).then(|| def.description.to_owned()),
            variant: def.variant,
            category: def.category,
            builtin: true,
            surface: def.surface,
            ink: def.ink,
            accent: def.accent,
            diff_added: def.diff_added,
            diff_removed: def.diff_removed,
            skill: def.skill,
            contrast: 0,
            custom_file: None,
            seed_rest: json!({ "fonts": { "ui": null, "code": null }, "opaqueWindows": false }),
            syntax: None,
        }
    }
}

impl ThemeDef {
    /// v1 `isDefaultKokoTheme`: only the built-in `koko`
    /// pair takes the exact pre-delta token fast path; a
    /// custom theme slugged `koko` still derives.
    pub fn is_default_koko(&self) -> bool {
        self.id == DEFAULT_ID && self.builtin
    }

    /// One preserved custom syntax slot (`syntax.keyword`
    /// etc.), hex-validated on load; `None` for built-ins.
    pub fn syntax_slot(&self, name: &str) -> Option<u32> {
        self.syntax
            .as_ref()?
            .get(name)?
            .as_str()
            .and_then(parse_hex6)
    }

    /// The six studio color fields in v1 sheet order:
    /// Background, Text, Accent, Added, Removed, Highlight.
    pub fn colors(&self) -> [u32; 6] {
        [
            self.surface,
            self.ink,
            self.accent,
            self.diff_added,
            self.diff_removed,
            self.skill,
        ]
    }

    pub fn set_color(&mut self, index: usize, rgb: u32) {
        match index {
            0 => self.surface = rgb,
            1 => self.ink = rgb,
            2 => self.accent = rgb,
            3 => self.diff_added = rgb,
            4 => self.diff_removed = rgb,
            _ => self.skill = rgb,
        }
    }

    /// Serialized seed (v1 `ChromeTheme` shape): known keys
    /// from the fields, the rest preserved verbatim.
    fn seed_json(&self) -> Value {
        let mut seed = if self.seed_rest.is_object() {
            self.seed_rest.clone()
        } else {
            json!({})
        };
        seed["surface"] = json!(hex_string(self.surface));
        seed["ink"] = json!(hex_string(self.ink));
        seed["accent"] = json!(hex_string(self.accent));
        seed["contrast"] = json!(self.contrast);
        seed["semanticColors"] = json!({
            "diffAdded": hex_string(self.diff_added),
            "diffRemoved": hex_string(self.diff_removed),
            "skill": hex_string(self.skill),
        });
        seed
    }

    /// `themes/*.json` file body (v1 `saveCustomTheme`).
    fn file_json(&self) -> Value {
        let mut out = json!({
            "id": self.id,
            "name": self.name,
            "variant": self.variant.name(),
            "seed": self.seed_json(),
        });
        if let Some(description) = &self.description {
            out["description"] = json!(description);
        }
        if let Some(syntax) = &self.syntax {
            out["syntax"] = syntax.clone();
        }
        out
    }

    /// Share code (v1 `exportThemeShareString`): the active
    /// backdrop rides along unless its kind is `none`.
    pub fn share_string_with(&self, background: Option<&crate::background::Config>) -> String {
        let mut payload = json!({
            "v": 1,
            "id": self.id,
            "name": self.name,
            "variant": self.variant.name(),
            "seed": self.seed_json(),
        });
        if let Some(syntax) = &self.syntax {
            payload["syntax"] = syntax.clone();
        }
        if let Some(background) = background.filter(|bg| bg.kind != crate::background::Kind::None) {
            payload["background"] = background.to_json();
        }
        format!("koko-theme-v1:{payload}")
    }
}

/// v1 `themeSlug`: lowercase, non-alphanumeric runs to `-`,
/// trimmed, 40 chars, never empty.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for ch in name.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out: String = out.trim_matches('-').chars().take(40).collect();
    let out = out.trim_end_matches('-');
    if out.is_empty() {
        "custom-theme".to_owned()
    } else {
        out.to_owned()
    }
}

/// `#rrggbb` lowercase (v1 seed spelling).
pub fn hex_string(rgb: u32) -> String {
    format!("#{rgb:06x}")
}

/// Strict v1 `isValidHex6` + parse: `#` then 6 hex digits.
pub fn parse_hex6(text: &str) -> Option<u32> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// Import-side hex cleanup (v1 `cleanHex`): 6-digit, 3-digit
/// doubled, or 8-digit with the alpha dropped.
fn clean_hex(value: Option<&Value>) -> Option<u32> {
    let text = value?.as_str()?.trim();
    if let Some(rgb) = parse_hex6(text) {
        return Some(rgb);
    }
    let hex = text.strip_prefix('#')?;
    if hex.len() == 3 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        let doubled: String = hex.chars().flat_map(|c| [c, c]).collect();
        return u32::from_str_radix(&doubled, 16).ok();
    }
    if hex.len() == 8 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return u32::from_str_radix(&hex[..6], 16).ok();
    }
    None
}

/// Default seed colors per variant (v1
/// `DEFAULT_CHROME_THEME_BY_VARIANT`): the tolerant-parse
/// fallback for missing/invalid custom seed colors.
fn default_seed(variant: Variant) -> [u32; 6] {
    match variant {
        Variant::Dark => [0x151515, 0xF1F0EA, 0xD8F795, 0x40C977, 0xFA423E, 0xAD7BF9],
        Variant::Light => [0xF1F0EA, 0x151515, 0x526D28, 0x00A240, 0xBA2623, 0x924FF7],
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Tolerant custom-theme parse (v1 `parseCustomThemeFile` +
/// `normalizeChromeTheme`): a seed object is required, bad
/// colors fall back to the variant defaults, name/id are
/// sanitized, syntax slots keep only valid hex entries.
fn parse_custom(value: &Value, fallback_name: &str) -> Option<ThemeDef> {
    let seed = value.get("seed")?.as_object()?;
    let variant = if value.get("variant").and_then(Value::as_str) == Some("light") {
        Variant::Light
    } else {
        Variant::Dark
    };
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(|| fallback_name.to_owned(), |name| truncate_chars(name, 48));
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map_or_else(|| slug(&name), slug);
    let defaults = default_seed(variant);
    let semantic = seed.get("semanticColors");
    let color = |key: &str, fallback: u32| clean_hex(seed.get(key)).unwrap_or(fallback);
    let semantic_color =
        |key: &str, fallback: u32| clean_hex(semantic.and_then(|s| s.get(key))).unwrap_or(fallback);
    let contrast = seed
        .get("contrast")
        .and_then(Value::as_f64)
        .filter(|c| c.is_finite())
        .map_or(0, |c| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "rounded and clamped to 0..=100 first"
            )]
            let clamped = c.round().clamp(0.0, 100.0) as u8;
            clamped
        });
    let mut seed_rest = Value::Object(seed.clone());
    if let Some(obj) = seed_rest.as_object_mut() {
        for key in ["surface", "ink", "accent", "contrast", "semanticColors"] {
            obj.remove(key);
        }
    }
    let syntax = value
        .get("syntax")
        .and_then(Value::as_object)
        .and_then(|slots| {
            let kept: serde_json::Map<String, Value> = slots
                .iter()
                .filter_map(|(key, slot)| {
                    let text = slot.as_str()?.trim();
                    parse_hex6(text).map(|_| (key.clone(), json!(text.to_lowercase())))
                })
                .collect();
            (!kept.is_empty()).then_some(Value::Object(kept))
        });
    Some(ThemeDef {
        id,
        name,
        description: value
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(|text| truncate_chars(text, 120)),
        variant,
        category: Category::Custom,
        builtin: false,
        surface: color("surface", defaults[0]),
        ink: color("ink", defaults[1]),
        accent: color("accent", defaults[2]),
        diff_added: semantic_color("diffAdded", defaults[3]),
        diff_removed: semantic_color("diffRemoved", defaults[4]),
        skill: semantic_color("skill", defaults[5]),
        contrast,
        custom_file: None,
        seed_rest,
        syntax,
    })
}

/// One imported theme (v1 `ImportedThemeResult`): the
/// definition, the backdrop a Koko share code carried, and
/// the detected format id (`koko`/`codex`/`vscode`/`zed`/
/// `ghostty`/`base16`) for the sheet's detected line.
#[derive(Debug)]
pub struct ImportedTheme {
    pub def: ThemeDef,
    pub background: Option<crate::background::Config>,
    pub format: &'static str,
}

fn imported_theme(def: ThemeDef, format: &'static str) -> ImportedTheme {
    ImportedTheme {
        def,
        background: None,
        format,
    }
}

/// v1 `FORMAT_LABEL` (ThemeStudioSheet): display name per
/// detected import format id.
pub fn format_label(format: &str) -> &'static str {
    match format {
        "codex" => "Codex",
        "vscode" => "VS Code",
        "zed" => "Zed",
        "ghostty" => "Ghostty",
        "base16" => "Base16",
        _ => "Koko",
    }
}

impl ImportedTheme {
    /// The import sheet's detected line (v1 `detected`):
    /// "Detected {format} {variant} theme{ with background}".
    pub fn detected_line(&self) -> String {
        format!(
            "Detected {} {} theme{}",
            format_label(self.format),
            self.def.variant.name(),
            if self.background.is_some() {
                " with background"
            } else {
                ""
            }
        )
    }
}

/// One seed color below its contrast minimum against the
/// surface (v1 `ContrastWarning` in catalog.ts).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastWarning {
    pub token: &'static str,
    /// WCAG ratio floored to one decimal (v1
    /// `Math.floor(ratio * 10) / 10`).
    pub ratio: f32,
    pub minimum: f32,
}

impl ContrastWarning {
    /// Per-token sheet line (v1): "{token}: {ratio}:1,
    /// needs {minimum}:1", JS number spelling (3, not 3.0).
    pub fn line(&self) -> String {
        let number = |value: f32| {
            if value.fract() == 0.0 {
                format!("{value:.0}")
            } else {
                format!("{value:.1}")
            }
        };
        format!(
            "{}: {}:1, needs {}:1",
            self.token,
            number(self.ratio),
            number(self.minimum)
        )
    }
}

/// Warning headline (v1 import sheet), singular/plural.
pub fn contrast_warning_headline(count: usize) -> String {
    if count == 1 {
        "One color is hard to read on this background".to_owned()
    } else {
        format!("{count} colors are hard to read on this background")
    }
}

impl ThemeDef {
    /// Per-token contrast check (v1 `themeContrastWarnings`):
    /// Text needs 4.5:1 vs surface; Accent/Added/Removed/
    /// Skills 3:1 (WCAG AA text / UI parts). Warnings only;
    /// import still commits, like v1.
    pub fn contrast_warnings(&self) -> Vec<ContrastWarning> {
        let checks = [
            ("Text", self.ink, 4.5),
            ("Accent", self.accent, 3.0),
            ("Added lines", self.diff_added, 3.0),
            ("Removed lines", self.diff_removed, 3.0),
            ("Skills", self.skill, 3.0),
        ];
        checks
            .into_iter()
            .filter_map(|(token, color, minimum)| {
                let ratio = contrast(color, self.surface);
                (ratio < minimum).then_some(ContrastWarning {
                    token,
                    ratio: (ratio * 10.0).floor() / 10.0,
                    minimum,
                })
            })
            .collect()
    }
}

/// Import a theme from pasted text (v1
/// `importThemeFromText`): Koko/Codex share codes, VS Code
/// JSON, Zed JSON, Ghostty config, base16 JSON/YAML, and
/// plain `themes/*.json` bodies. Error wording is v1's.
#[cfg(test)]
pub fn import_text(raw: &str) -> Result<ThemeDef, String> {
    import_text_full(raw).map(|imported| imported.def)
}

pub fn import_text_full(raw: &str) -> Result<ImportedTheme, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("Paste a theme share code, JSON file, or Ghostty config first.".to_owned());
    }
    if let Some(rest) = text.strip_prefix("koko-theme-v1:") {
        let rest = rest.trim();
        let json_text = if rest.starts_with('{') {
            rest.to_owned()
        } else {
            percent_decode(rest)
        };
        let value: Value = serde_json::from_str(&json_text)
            .map_err(|_| "The Koko theme code does not contain valid JSON.".to_owned())?;
        if !value.is_object() {
            return Err("Invalid Koko theme payload.".to_owned());
        }
        return import_koko(&value);
    }
    if let Some(rest) = text.strip_prefix("codex-theme-v1:") {
        let rest = rest.trim();
        let json_text = if rest.starts_with('{') {
            rest.to_owned()
        } else {
            percent_decode(rest)
        };
        let value: Value = serde_json::from_str(&json_text)
            .map_err(|_| "Theme share string does not contain valid JSON.".to_owned())?;
        let code_id = value
            .get("codeThemeId")
            .and_then(Value::as_str)
            .unwrap_or("codex")
            .to_owned();
        let theme = value.get("theme").cloned().unwrap_or_else(|| json!({}));
        let mut payload = json!({ "seed": theme });
        if let Some(variant) = value.get("variant") {
            payload["variant"] = variant.clone();
        }
        let mut def = import_koko(&payload)?.def;
        def.name = code_id
            .split('-')
            .map(|word| {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().collect::<String>() + chars.as_str()
                })
            })
            .collect::<Vec<_>>()
            .join(" ");
        def.id = slug(&code_id);
        return Ok(imported_theme(def, "codex"));
    }
    if text.starts_with('{') {
        // VS Code JSONC: strip full-line comments and
        // trailing commas lightly (v1 does the same).
        let stripped: String = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut cleaned = String::with_capacity(stripped.len());
        let mut chars = stripped.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == ',' {
                let mut lookahead = chars.clone();
                let next = loop {
                    match lookahead.next() {
                        Some(next) if next.is_whitespace() => {}
                        other => break other,
                    }
                };
                if matches!(next, Some('}' | ']')) {
                    continue;
                }
            }
            cleaned.push(ch);
        }
        let value: Value = serde_json::from_str(&cleaned)
            .map_err(|_| "Could not parse theme JSON. Check for syntax errors.".to_owned())?;
        if !value.is_object() {
            return Err("Theme JSON must be an object.".to_owned());
        }
        if value.get("seed").is_some_and(Value::is_object) {
            return import_koko(&value);
        }
        if value.get("themes").is_some_and(Value::is_array) {
            return import_zed(&value).map(|def| imported_theme(def, "zed"));
        }
        if value.get("colors").is_some_and(Value::is_object) {
            return import_vscode(&value).map(|def| imported_theme(def, "vscode"));
        }
        if value.get("base00").is_some_and(Value::is_string)
            && value.get("base05").is_some_and(Value::is_string)
        {
            let map: std::collections::HashMap<String, String> = value
                .as_object()
                .map(|obj| {
                    obj.iter()
                        .filter_map(|(key, val)| {
                            val.as_str().map(|val| (key.clone(), val.to_owned()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            return import_base16(&map).map(|def| imported_theme(def, "base16"));
        }
        return Err(
            "Unrecognized theme JSON format. Supported: Koko, VS Code, Zed, and Base16.".to_owned(),
        );
    }
    if let Some(def) = import_ghostty(text) {
        return Ok(imported_theme(def, "ghostty"));
    }
    if text.lines().any(|line| {
        line.trim_start()
            .strip_prefix("base00")
            .is_some_and(|rest| rest.trim_start().starts_with(':'))
    }) {
        let mut map = std::collections::HashMap::new();
        for line in text.lines() {
            if let Some((key, val)) = line.split_once(':') {
                let key = key.trim();
                if !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    let val = val
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .trim_matches(['\'', '"'])
                        .trim()
                        .to_owned();
                    map.insert(key.to_owned(), val);
                }
            }
        }
        return import_base16(&map).map(|def| imported_theme(def, "base16"));
    }
    Err(
        "Unrecognized theme format. Supported: Koko share code, Codex share code, VS Code JSON, Zed JSON, Ghostty, and Base16."
            .to_owned(),
    )
}

/// Koko payload core (v1 `parseKokoPayload`): surface/ink/
/// accent must be valid hex, unlike the tolerant file load.
fn import_koko(value: &Value) -> Result<ImportedTheme, String> {
    let seed = value
        .get("seed")
        .filter(|seed| seed.is_object())
        .ok_or_else(|| "Missing theme colors in Koko theme data.".to_owned())?;
    for key in ["surface", "ink", "accent"] {
        if clean_hex(seed.get(key)).is_none() {
            return Err(
                "Koko themes require valid 6-digit hex colors for surface, ink, and accent."
                    .to_owned(),
            );
        }
    }
    let mut def = parse_custom(value, "Custom theme").ok_or_else(|| {
        "Unrecognized theme JSON format. Supported: Koko, VS Code, Zed, and Base16.".to_owned()
    })?;
    if !matches!(
        value.get("variant").and_then(Value::as_str),
        Some("light" | "dark")
    ) {
        def.variant = infer_variant(def.surface, None);
    }
    if def.name.trim().is_empty() {
        def.name = "Custom theme".to_owned();
    }
    // A carried backdrop normalizes against the theme's
    // variant (v1 `normalizeBackgroundConfig`); the sheet
    // applies it on commit.
    let background = value
        .get("background")
        .filter(|bg| bg.is_object())
        .map(|bg| crate::background::Config::parse(bg, def.variant));
    Ok(ImportedTheme {
        def,
        background,
        format: "koko",
    })
}

/// Imported-theme constructor for the foreign-format
/// importers (v1 `importExport.ts`): custom category,
/// slug id, syntax slots as hex strings.
fn imported(name: String, variant: Variant, seed: [u32; 6], syntax: Vec<(&str, u32)>) -> ThemeDef {
    ThemeDef {
        id: slug(&name),
        name,
        description: None,
        variant,
        category: Category::Custom,
        builtin: false,
        surface: seed[0],
        ink: seed[1],
        accent: seed[2],
        diff_added: seed[3],
        diff_removed: seed[4],
        skill: seed[5],
        contrast: 0,
        custom_file: None,
        seed_rest: json!({}),
        syntax: (!syntax.is_empty()).then(|| {
            Value::Object(
                syntax
                    .into_iter()
                    .map(|(key, rgb)| (key.to_owned(), json!(hex_string(rgb))))
                    .collect(),
            )
        }),
    }
}

fn infer_variant(surface: u32, declared: Option<&str>) -> Variant {
    match declared {
        Some("light") => Variant::Light,
        Some("dark") => Variant::Dark,
        _ if luminance(surface) > 0.45 => Variant::Light,
        _ => Variant::Dark,
    }
}

fn clean_name(value: Option<&Value>, fallback: &str) -> String {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map_or_else(|| fallback.to_owned(), |name| truncate_chars(name, 48))
}

fn first_hex<'a>(values: impl IntoIterator<Item = Option<&'a Value>>) -> Option<u32> {
    values.into_iter().find_map(clean_hex)
}

/// v1 `parseVsCodeTheme`.
fn import_vscode(value: &Value) -> Result<ThemeDef, String> {
    let colors = value.get("colors");
    let get = |key: &str| colors.and_then(|c| c.get(key));
    let surface = first_hex([get("editor.background"), get("sideBar.background")]);
    let ink = first_hex([get("editor.foreground"), get("foreground")]);
    let (Some(surface), Some(ink)) = (surface, ink) else {
        return Err(
            "VS Code theme JSON is missing editor.background or editor.foreground.".to_owned(),
        );
    };
    let declared = match value.get("type").and_then(Value::as_str) {
        Some("light" | "vs") => Some("light"),
        Some("dark" | "vs-dark" | "hc-black") => Some("dark"),
        _ => None,
    };
    let variant = infer_variant(surface, declared);
    let dark = variant.is_dark();
    let accent = first_hex([
        get("button.background"),
        get("focusBorder"),
        get("textLink.foreground"),
        get("activityBarBadge.background"),
    ])
    // v1 keys this fallback off the surface luminance, not
    // the declared variant: a `type: "dark"` theme on a pale
    // editor background still gets the blue accent.
    .unwrap_or(if luminance(surface) > 0.45 {
        0x01_69CC
    } else {
        0xD8_F795
    });
    let diff_added = first_hex([
        get("gitDecoration.addedResourceForeground"),
        get("terminal.ansiGreen"),
    ])
    .unwrap_or(if dark { 0x40_C977 } else { 0x00_A240 });
    let diff_removed = first_hex([
        get("gitDecoration.deletedResourceForeground"),
        get("editorError.foreground"),
        get("terminal.ansiRed"),
    ])
    .unwrap_or(if dark { 0xFA_423E } else { 0xBA_2623 });
    let skill = first_hex([
        get("terminal.ansiMagenta"),
        get("symbolIcon.functionForeground"),
    ])
    .unwrap_or(accent);
    let mut syntax: Vec<(&str, u32)> = Vec::new();
    if let Some(tokens) = value.get("tokenColors").and_then(Value::as_array) {
        for entry in tokens {
            let Some(fg) = clean_hex(
                entry
                    .get("settings")
                    .and_then(|settings| settings.get("foreground")),
            ) else {
                continue;
            };
            let scopes: Vec<String> = match entry.get("scope") {
                Some(Value::Array(list)) => list
                    .iter()
                    .filter_map(|scope| scope.as_str().map(str::to_owned))
                    .collect(),
                Some(Value::String(scope)) => scope.split(',').map(str::to_owned).collect(),
                _ => Vec::new(),
            };
            for raw in scopes {
                let scope = raw.trim().to_lowercase();
                let slot = if scope.contains("comment") {
                    Some("comment")
                } else if scope == "keyword" || scope.starts_with("keyword.control") {
                    Some("keyword")
                } else if scope.starts_with("string") {
                    Some("string")
                } else if scope.starts_with("constant") {
                    Some("constant")
                } else if scope.starts_with("entity.name.type") || scope.starts_with("support.type")
                {
                    Some("entity")
                } else if scope.starts_with("entity.name.function") {
                    Some("fn")
                } else if scope.starts_with("entity.name.tag") {
                    Some("tag")
                } else {
                    None
                };
                if let Some(slot) = slot
                    && !syntax.iter().any(|(key, _)| *key == slot)
                {
                    syntax.push((slot, fg));
                }
            }
        }
    }
    Ok(imported(
        clean_name(value.get("name"), "VS Code theme"),
        variant,
        [surface, ink, accent, diff_added, diff_removed, skill],
        syntax,
    ))
}

/// v1 `parseZedTheme`.
fn import_zed(value: &Value) -> Result<ThemeDef, String> {
    let first = value
        .get("themes")
        .and_then(Value::as_array)
        .and_then(|list| list.iter().find(|item| item.is_object()));
    let style = first
        .and_then(|first| first.get("style"))
        .filter(|s| s.is_object());
    let (Some(first), Some(style)) = (first, style) else {
        return Err("Zed theme JSON is missing themes[0].style.".to_owned());
    };
    let get = |key: &str| style.get(key);
    let surface = first_hex([
        get("editor.background"),
        get("background"),
        get("surface.background"),
    ]);
    let ink = first_hex([get("text"), get("editor.foreground")]);
    let (Some(surface), Some(ink)) = (surface, ink) else {
        return Err("Zed theme JSON is missing background or text colors.".to_owned());
    };
    let variant = infer_variant(surface, first.get("appearance").and_then(Value::as_str));
    let dark = variant.is_dark();
    let accent = first_hex([
        get("text.accent"),
        get("border.focused"),
        get("element.selected"),
    ])
    .unwrap_or(if dark { 0xD8_F795 } else { 0x01_69CC });
    let diff_added = clean_hex(get("created")).unwrap_or(if dark { 0x40_C977 } else { 0x00_A240 });
    let diff_removed = first_hex([get("deleted"), get("error")]).unwrap_or(if dark {
        0xFA_423E
    } else {
        0xBA_2623
    });
    let skill = clean_hex(get("terminal.ansi.magenta")).unwrap_or(accent);
    let zed_syntax = style.get("syntax");
    let mut syntax: Vec<(&str, u32)> = Vec::new();
    for (slot, keys) in [
        ("comment", &["comment", "comment.doc"][..]),
        ("keyword", &["keyword"][..]),
        ("string", &["string"][..]),
        ("constant", &["constant", "number"][..]),
        ("entity", &["type"][..]),
        ("fn", &["function"][..]),
        ("tag", &["tag", "property"][..]),
    ] {
        if let Some(rgb) = keys.iter().find_map(|key| {
            clean_hex(
                zed_syntax
                    .and_then(|syntax| syntax.get(key))
                    .and_then(|entry| entry.get("color")),
            )
        }) {
            syntax.push((slot, rgb));
        }
    }
    Ok(imported(
        clean_name(first.get("name").or_else(|| value.get("name")), "Zed theme"),
        variant,
        [surface, ink, accent, diff_added, diff_removed, skill],
        syntax,
    ))
}

/// v1 `parseBase16Map` over a string map (JSON or YAML).
fn import_base16(map: &std::collections::HashMap<String, String>) -> Result<ThemeDef, String> {
    let get = |key: &str| {
        let raw = map.get(key)?.trim().trim_matches(['\'', '"']);
        clean_hex(Some(&json!(if raw.starts_with('#') {
            raw.to_owned()
        } else {
            format!("#{raw}")
        })))
    };
    let (Some(surface), Some(ink)) = (get("base00"), get("base05")) else {
        return Err("Base16 scheme is missing base00 or base05.".to_owned());
    };
    let variant = infer_variant(surface, None);
    let dark = variant.is_dark();
    let accent =
        get("base0D")
            .or_else(|| get("base0B"))
            .unwrap_or(if dark { 0xD8_F795 } else { 0x01_69CC });
    let diff_added = get("base0B").unwrap_or(if dark { 0x40_C977 } else { 0x00_A240 });
    let diff_removed = get("base08").unwrap_or(if dark { 0xFA_423E } else { 0xBA_2623 });
    let skill = get("base0E").unwrap_or(accent);
    let name = map
        .get("scheme")
        .or_else(|| map.get("name"))
        .map(|name| truncate_chars(name.trim(), 48))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Base16 theme".to_owned());
    let mut syntax: Vec<(&str, u32)> = Vec::new();
    for (slot, key) in [
        ("comment", "base03"),
        ("keyword", "base0E"),
        ("string", "base0B"),
        ("constant", "base09"),
        ("entity", "base0A"),
        ("fn", "base0D"),
        ("tag", "base0C"),
        ("invalid", "base08"),
    ] {
        if let Some(rgb) = get(key) {
            syntax.push((slot, rgb));
        }
    }
    Ok(imported(
        name,
        variant,
        [surface, ink, accent, diff_added, diff_removed, skill],
        syntax,
    ))
}

/// v1 `parseGhosttyConfig`; `None` when it is not one.
fn import_ghostty(text: &str) -> Option<ThemeDef> {
    let mut surface = None;
    let mut ink = None;
    let mut palette: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let (key, val) = (key.trim().to_lowercase(), val.trim());
        match key.as_str() {
            "background" => surface = clean_hex(Some(&json!(val))),
            "foreground" => ink = clean_hex(Some(&json!(val))),
            "palette" => {
                if let Some((index, hex)) = val.split_once('=')
                    && let Ok(index) = index.trim().parse::<u32>()
                    && let Some(rgb) = clean_hex(Some(&json!(hex.trim())))
                {
                    palette.insert(index, rgb);
                }
            }
            _ => {}
        }
    }
    let (surface, ink) = (surface?, ink?);
    let variant = infer_variant(surface, None);
    let dark = variant.is_dark();
    let pick = |keys: [u32; 2]| keys.iter().find_map(|key| palette.get(key).copied());
    let accent = pick([4, 12])
        .or_else(|| palette.get(&2).copied())
        .unwrap_or(if dark { 0xD8_F795 } else { 0x01_69CC });
    let diff_added = pick([2, 10]).unwrap_or(if dark { 0x40_C977 } else { 0x00_A240 });
    let diff_removed = pick([1, 9]).unwrap_or(if dark { 0xFA_423E } else { 0xBA_2623 });
    let skill = pick([5, 13]).unwrap_or(accent);
    Some(imported(
        "Ghostty theme".to_owned(),
        variant,
        [surface, ink, accent, diff_added, diff_removed, skill],
        Vec::new(),
    ))
}

/// Percent-decode a share payload (v1 `decodeURIComponent`
/// for the non-JSON form).
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(byte) =
                u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Palette extraction (v1 `theme/extractPalette.ts`):
/// balanced seeds from sampled pixels. PNG (8-bit,
/// non-interlaced) and SVG hex colors decode here like
/// v1; JPG has no v1 decoder either, so image match
/// names PNG/SVG in its error sentence.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "pixel counts and HSL percents are small and clamped"
)]
pub fn extract_seeds(pixels: &[(u8, u8, u8)], variant: Variant) -> [u32; 6] {
    let dark = variant.is_dark();
    let finalize = |hue: u16, accent_hsl: (u16, u8, u8)| -> [u32; 6] {
        let surface = if dark {
            hsl_to_hex(
                hue,
                (f32::from(accent_hsl.1) * 0.22).round().clamp(8.0, 20.0) as u8,
                9,
            )
        } else {
            hsl_to_hex(
                hue,
                (f32::from(accent_hsl.1) * 0.25).round().clamp(8.0, 22.0) as u8,
                95,
            )
        };
        let ink = ensure_contrast(
            if dark {
                hsl_to_hex(hue, 12, 94)
            } else {
                hsl_to_hex(hue, 18, 10)
            },
            surface,
            10.0,
        );
        let accent = ensure_contrast(
            hsl_to_hex(
                accent_hsl.0,
                accent_hsl.1.clamp(45, 82),
                if dark {
                    accent_hsl.2.clamp(60, 78)
                } else {
                    accent_hsl.2.clamp(30, 44)
                },
            ),
            surface,
            4.5,
        );
        [
            surface,
            ink,
            accent,
            if dark { 0x40_C977 } else { 0x00_8A38 },
            if dark { 0xFA_423E } else { 0xBA_2623 },
            ensure_contrast(
                hsl_to_hex((accent_hsl.0 + 150) % 360, 62, if dark { 72 } else { 42 }),
                surface,
                4.0,
            ),
        ]
    };
    if pixels.is_empty() {
        return finalize(80, (80, 70, if dark { 74 } else { 38 }));
    }
    let step = (pixels.len() / 2048).max(1);
    let mut buckets: std::collections::HashMap<u16, (u32, f32, [f32; 3])> =
        std::collections::HashMap::new();
    let mut all = [0_f32; 3];
    let mut count = 0_u32;
    for &(r, g, b) in pixels.iter().step_by(step) {
        all[0] += f32::from(r);
        all[1] += f32::from(g);
        all[2] += f32::from(b);
        count += 1;
        let hsl = hex_to_hsl(pack([f32::from(r), f32::from(g), f32::from(b)]));
        let entry = buckets.entry(hsl.0 / 20).or_insert((0, 0.0, [0.0; 3]));
        entry.0 += 1;
        entry.1 += f32::from(hsl.1);
        entry.2[0] += f32::from(r);
        entry.2[1] += f32::from(g);
        entry.2[2] += f32::from(b);
    }
    let avg = hex_to_hsl(pack([
        all[0] / count as f32,
        all[1] / count as f32,
        all[2] / count as f32,
    ]));
    let mut best = (avg.0, 58_u8, if dark { 70 } else { 38 });
    let mut best_score = -1.0_f32;
    for (n, sat_sum, sums) in buckets.values() {
        let score = (sat_sum / *n as f32) * (*n as f32).sqrt();
        if score > best_score {
            best_score = score;
            best = hex_to_hsl(pack([
                sums[0] / *n as f32,
                sums[1] / *n as f32,
                sums[2] / *n as f32,
            ]));
        }
    }
    finalize(avg.0, best)
}

/// Extracted custom theme from color stops (gradient/live
/// swatches, SVG hex colors).
pub fn extract_from_stops(stops: &[u32], variant: Variant, name: &str) -> ThemeDef {
    let pixels: Vec<(u8, u8, u8)> = stops
        .iter()
        .map(|rgb| {
            (
                u8::try_from(rgb >> 16 & 0xFF).unwrap_or(0),
                u8::try_from(rgb >> 8 & 0xFF).unwrap_or(0),
                u8::try_from(rgb & 0xFF).unwrap_or(0),
            )
        })
        .collect();
    imported(
        name.to_owned(),
        variant,
        extract_seeds(&pixels, variant),
        Vec::new(),
    )
}

/// SVG hex colors as stops (v1 `extractHexColorsFromSvg`:
/// `#rgb` and `#rrggbb` words).
pub fn svg_color_stops(svg: &str) -> Vec<u32> {
    let bytes = svg.as_bytes();
    let mut stops = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'#' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
            end += 1;
        }
        let word = &svg[start..end];
        // v1 regex takes 6 or 3 digits at a word boundary.
        let take = if word.len() >= 6 && (word.len() == 6 || !bytes[end].is_ascii_alphanumeric()) {
            Some(6)
        } else if word.len() == 3 {
            Some(3)
        } else {
            None
        };
        if let Some(take) = take {
            let hex = &word[..take];
            if take == 6 {
                if let Ok(rgb) = u32::from_str_radix(hex, 16) {
                    stops.push(rgb);
                }
            } else {
                let doubled: String = hex.chars().flat_map(|c| [c, c]).collect();
                if let Ok(rgb) = u32::from_str_radix(&doubled, 16) {
                    stops.push(rgb);
                }
            }
        }
        i = end.max(i + 1);
    }
    stops
}

/// PNG color stops (v1 `decodePngPixels` +
/// `extractThemeFromPixels` sampling): 8-bit non-interlaced
/// gray/gray+alpha/RGB/RGBA/indexed, every
/// `total/2048`-th pixel, alpha under 64 skipped. `None`
/// for anything else, like v1.
#[expect(
    clippy::cast_possible_truncation,
    reason = "decoder values are range-checked before casting"
)]
pub fn png_color_stops(bytes: &[u8]) -> Option<Vec<u32>> {
    if bytes.len() < 33 || bytes[..8] != [137, 80, 78, 71, 13, 10, 26, 10] {
        return None;
    }
    let (mut width, mut height, mut bit_depth, mut color_type, mut interlace) =
        (0_u32, 0_u32, 0_u8, 0_u8, 0_u8);
    let mut idat: Vec<u8> = Vec::new();
    let mut palette: &[u8] = &[];
    let mut at = 8_usize;
    while at + 8 <= bytes.len() {
        let len = usize::try_from(u32::from_be_bytes([
            bytes[at],
            bytes[at + 1],
            bytes[at + 2],
            bytes[at + 3],
        ]))
        .ok()?;
        let kind = &bytes[at + 4..at + 8];
        let data = bytes.get(at + 8..at + 8 + len)?;
        match kind {
            b"IHDR" if len >= 13 => {
                width = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
                height = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
                bit_depth = data[8];
                color_type = data[9];
                interlace = data[12];
            }
            b"PLTE" => palette = data,
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        at += 8 + len + 4;
    }
    if width == 0
        || height == 0
        || width > 8192
        || height > 8192
        || bit_depth != 8
        || interlace != 0
        || idat.is_empty()
    {
        return None;
    }
    let bpp = match color_type {
        6 => 4_usize,
        2 => 3,
        4 => 2,
        0 | 3 => 1,
        _ => return None,
    };
    if color_type == 3 && palette.is_empty() {
        return None;
    }
    let (width, height) = (width as usize, height as usize);
    let stride = width * bpp;
    let raw = inflate_zlib(&idat, height * (stride + 1))?;
    if raw.len() < height * (stride + 1) {
        return None;
    }
    let total = width * height;
    let step = (total / 2048).max(1);
    let mut stops = Vec::new();
    let mut prev = vec![0_u8; stride];
    let mut row = vec![0_u8; stride];
    for y in 0..height {
        let filter = raw[y * (stride + 1)];
        let src = &raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)];
        for x in 0..stride {
            let a = if x >= bpp { row[x - bpp] } else { 0 };
            let b = prev[x];
            let c = if x >= bpp { prev[x - bpp] } else { 0 };
            row[x] = match filter {
                0 => src[x],
                1 => src[x].wrapping_add(a),
                2 => src[x].wrapping_add(b),
                3 => src[x].wrapping_add(((u16::from(a) + u16::from(b)) >> 1) as u8),
                4 => src[x].wrapping_add(paeth(a, b, c)),
                _ => return None,
            };
        }
        for x in 0..width {
            if (y * width + x) % step != 0 {
                continue;
            }
            let px = &row[x * bpp..(x + 1) * bpp];
            let (r, g, b, alpha) = match color_type {
                6 => (px[0], px[1], px[2], px[3]),
                2 => (px[0], px[1], px[2], 255),
                4 => (px[0], px[0], px[0], px[1]),
                0 => (px[0], px[0], px[0], 255),
                _ => {
                    let pi = usize::from(px[0]) * 3;
                    (
                        palette.get(pi).copied().unwrap_or(0),
                        palette.get(pi + 1).copied().unwrap_or(0),
                        palette.get(pi + 2).copied().unwrap_or(0),
                        255,
                    )
                }
            };
            if alpha >= 64 {
                stops.push((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b));
            }
        }
        std::mem::swap(&mut prev, &mut row);
    }
    (!stops.is_empty()).then_some(stops)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "decoder values are range-checked before casting"
)]
fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let (a, b, c) = (i32::from(a), i32::from(b), i32::from(c));
    let p = a + b - c;
    let (pa, pb, pc) = ((p - a).abs(), (p - b).abs(), (p - c).abs());
    if pa <= pb && pa <= pc {
        a as u8
    } else if pb <= pc {
        b as u8
    } else {
        c as u8
    }
}

/// zlib inflate (RFC 1950/1951), the subset PNG IDAT
/// needs; output capped at `limit` bytes. v1 uses
/// `node:zlib`; the app carries no compression dep, so
/// this is the port. Adler-32 is not verified (chunk CRCs
/// are not either, matching v1's decoder).
#[expect(
    clippy::cast_possible_truncation,
    reason = "decoder values are range-checked before casting"
)]
fn inflate_zlib(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    if data.len() < 2 {
        return None;
    }
    let mut bits = Bits {
        data: &data[2..],
        at: 0,
    };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let last = bits.take(1)?;
        match bits.take(2)? {
            0 => {
                bits.align();
                let len = usize::from(u16::from(bits.byte()?) | (u16::from(bits.byte()?) << 8));
                let nlen = u16::from(bits.byte()?) | (u16::from(bits.byte()?) << 8);
                if len != usize::from(!nlen) || out.len() + len > limit {
                    return None;
                }
                for _ in 0..len {
                    out.push(bits.byte()?);
                }
            }
            kind @ (1 | 2) => {
                let (lit, dist) = if kind == 1 {
                    let mut lit_len = [8_u8; 288];
                    lit_len[144..256].fill(9);
                    lit_len[256..280].fill(7);
                    (Huffman::new(&lit_len)?, Huffman::new(&[5_u8; 32])?)
                } else {
                    dynamic_tables(&mut bits)?
                };
                loop {
                    let symbol = lit.decode(&mut bits)?;
                    match symbol {
                        0..=255 => {
                            out.push(symbol as u8);
                            if out.len() > limit {
                                return None;
                            }
                        }
                        256 => break,
                        257..=285 => {
                            let i = usize::from(symbol - 257);
                            let length = LENGTH_BASE[i] + bits.take(LENGTH_EXTRA[i])? as usize;
                            let d = usize::from(dist.decode(&mut bits)?);
                            if d >= 30 {
                                return None;
                            }
                            let distance = DIST_BASE[d] + bits.take(DIST_EXTRA[d])? as usize;
                            if distance > out.len() || out.len() + length > limit {
                                return None;
                            }
                            let start = out.len() - distance;
                            for k in 0..length {
                                let byte = out[start + k];
                                out.push(byte);
                            }
                        }
                        _ => return None,
                    }
                }
            }
            _ => return None,
        }
        if last == 1 {
            return Some(out);
        }
    }
}

const LENGTH_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> Option<u32> {
        let mut value = 0_u32;
        for i in 0..count {
            let byte = *self.data.get(self.at / 8)?;
            value |= u32::from((byte >> (self.at % 8)) & 1) << i;
            self.at += 1;
        }
        Some(value)
    }

    fn align(&mut self) {
        self.at = self.at.div_ceil(8) * 8;
    }

    fn byte(&mut self) -> Option<u8> {
        let byte = *self.data.get(self.at / 8)?;
        self.at += 8;
        Some(byte)
    }
}

/// Canonical Huffman decoder (counts + symbols sorted by
/// code, the zlib puff.c shape).
struct Huffman {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Option<Self> {
        let mut counts = [0_u16; 16];
        for &len in lengths {
            if len > 15 {
                return None;
            }
            counts[usize::from(len)] += 1;
        }
        if counts[0] as usize == lengths.len() {
            return None;
        }
        // Reject over-subscribed codes.
        let mut left = 1_i32;
        for &count in &counts[1..] {
            left <<= 1;
            left -= i32::from(count);
            if left < 0 {
                return None;
            }
        }
        let mut offsets = [0_u16; 16];
        for len in 1..15 {
            offsets[len + 1] = offsets[len] + counts[len];
        }
        let mut symbols = vec![0_u16; lengths.len() - counts[0] as usize];
        for (symbol, &len) in lengths.iter().enumerate() {
            if len != 0 {
                symbols[usize::from(offsets[usize::from(len)])] = u16::try_from(symbol).ok()?;
                offsets[usize::from(len)] += 1;
            }
        }
        Some(Self { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0_i32, 0_i32, 0_i32);
        for len in 1..16 {
            code |= bits.take(1)? as i32;
            let count = i32::from(self.counts[len]);
            if code - count < first {
                return self
                    .symbols
                    .get(usize::try_from(index + (code - first)).ok()?)
                    .copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "decoder values are range-checked before casting"
)]
fn dynamic_tables(bits: &mut Bits) -> Option<(Huffman, Huffman)> {
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let hlit = bits.take(5)? as usize + 257;
    let hdist = bits.take(5)? as usize + 1;
    let hclen = bits.take(4)? as usize + 4;
    if hlit > 288 || hdist > 32 {
        return None;
    }
    let mut code_len = [0_u8; 19];
    for &slot in ORDER.iter().take(hclen) {
        code_len[slot] = bits.take(3)? as u8;
    }
    let code_table = Huffman::new(&code_len)?;
    let mut lengths = vec![0_u8; hlit + hdist];
    let mut i = 0;
    while i < lengths.len() {
        match code_table.decode(bits)? {
            symbol @ 0..=15 => {
                lengths[i] = symbol as u8;
                i += 1;
            }
            16 => {
                if i == 0 {
                    return None;
                }
                let prev = lengths[i - 1];
                let repeat = 3 + bits.take(2)? as usize;
                if i + repeat > lengths.len() {
                    return None;
                }
                lengths[i..i + repeat].fill(prev);
                i += repeat;
            }
            17 => {
                let repeat = 3 + bits.take(3)? as usize;
                if i + repeat > lengths.len() {
                    return None;
                }
                i += repeat;
            }
            18 => {
                let repeat = 11 + bits.take(7)? as usize;
                if i + repeat > lengths.len() {
                    return None;
                }
                i += repeat;
            }
            _ => return None,
        }
    }
    if lengths[256] == 0 {
        return None;
    }
    Some((
        Huffman::new(&lengths[..hlit])?,
        Huffman::new(&lengths[hlit..])?,
    ))
}

/// v1 `hexToHsl`: hue 0..=360, saturation/lightness percent.
pub fn hex_to_hsl(rgb: u32) -> (u16, u8, u8) {
    let [r, g, b] = channels(rgb).map(|c| c / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded percents/degrees are in range"
    )]
    let pct = |v: f32| (v * 100.0).round() as u8;
    if d == 0.0 {
        return (0, 0, pct(l));
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < f32::EPSILON {
        ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "hue rounds into 0..=360"
    )]
    let hue = (h * 360.0).round() as u16;
    (hue, pct(s), pct(l))
}

/// v1 `hslToHex`.
pub fn hsl_to_hex(h: u16, s: u8, l: u8) -> u32 {
    let hn = f32::from(h % 360) / 360.0;
    let sn = f32::from(s.min(100)) / 100.0;
    let ln = f32::from(l.min(100)) / 100.0;
    if sn == 0.0 {
        let v = ln * 255.0;
        return pack([v, v, v]);
    }
    let q = if ln < 0.5 {
        ln * (1.0 + sn)
    } else {
        ln + sn - ln * sn
    };
    let p = 2.0 * ln - q;
    let hue = |t: f32| {
        let mut x = t;
        if x < 0.0 {
            x += 1.0;
        }
        if x > 1.0 {
            x -= 1.0;
        }
        if x < 1.0 / 6.0 {
            p + (q - p) * 6.0 * x
        } else if x < 0.5 {
            q
        } else if x < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - x) * 6.0
        } else {
            p
        }
    };
    pack([
        hue(hn + 1.0 / 3.0) * 255.0,
        hue(hn) * 255.0,
        hue(hn - 1.0 / 3.0) * 255.0,
    ])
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

/// Your message color (v1 fa16153 #2328,
/// `ownBubbleColor.ts`): per-device tint for
/// sent bubbles. `None` hex is Default (theme fill).
pub const OWN_BUBBLE_PRESETS: [(&str, &str, Option<u32>); 7] = [
    ("default", "Default", None),
    ("lime", "Lime", Some(0xD8_F795)),
    ("blue", "Blue", Some(0x7A_A2F7)),
    ("pink", "Pink", Some(0xFF_79C6)),
    ("violet", "Violet", Some(0xCB_A6F7)),
    ("amber", "Amber", Some(0xE6_B450)),
    ("teal", "Teal", Some(0x88_C0D0)),
];

/// v1 `normalizeOwnBubbleColor`: a plain `#rrggbb`
/// string (trimmed, any case) is a color; anything
/// else (null, non-string, malformed) is Default.
pub fn normalize_own_bubble_color(value: Option<&serde_json::Value>) -> Option<u32> {
    parse_hex6(value?.as_str()?)
}

/// v1 `ownBubblePresetFor`: preset by exact hex;
/// a custom hex matches none, `None` is Default.
pub fn own_bubble_preset_for(hex: Option<u32>) -> Option<(&'static str, &'static str)> {
    OWN_BUBBLE_PRESETS
        .iter()
        .find(|(_, _, preset)| *preset == hex)
        .map(|(id, label, _)| (*id, *label))
}

/// v1 `convergeOwnBubbleFill`: the chosen color itself
/// when the theme ink already reads on it at 4.5:1,
/// else mixed toward white (dark ink) or black (light
/// ink) in 1/40 steps until it does. Hue is kept;
/// text color never changes.
pub fn converge_own_bubble_fill(hex: u32, ink: u32) -> u32 {
    if contrast(ink, hex) >= 4.5 {
        return hex;
    }
    let target = if luminance(ink) > 0.35 {
        0x00_0000
    } else {
        0xFF_FFFF
    };
    for i in 1..=40_u8 {
        let candidate = mix(hex, target, f32::from(i) / 40.0);
        if contrast(ink, candidate) >= 4.5 {
            return candidate;
        }
    }
    target
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backgrounds {
    Preserve,
    Write,
}

/// Per-variant active theme ids + custom themes (v1
/// `theme/store.ts`): `theme-studio.json` version 1
/// `activeThemeIds` (the `backgrounds` half belongs to
/// `BackgroundState`; saves preserve the stored half, see
/// `save`) and one JSON file per custom
/// theme under `themes/`, all in this app's own root.
#[derive(Debug, Clone)]
pub struct ThemeState {
    pub dark_id: String,
    pub light_id: String,
    /// Custom themes from `themes/*.json`, name-sorted.
    pub custom: Vec<ThemeDef>,
    /// Last save failure, named in the picker.
    pub error: Option<String>,
    /// Persist selections to disk. Live state does; seeded
    /// scenes and tests turn it off so a pick never writes
    /// the real `theme-studio.json`.
    pub persist: bool,
    /// Untouched remainder of the loaded file (backgrounds).
    rest: Value,
    /// Test seam: app root override (never set live).
    root_override: Option<std::path::PathBuf>,
}

impl Default for ThemeState {
    fn default() -> Self {
        Self {
            dark_id: DEFAULT_ID.to_owned(),
            light_id: DEFAULT_ID.to_owned(),
            custom: Vec::new(),
            error: None,
            persist: true,
            rest: json!({}),
            root_override: None,
        }
    }
}

/// Atomic write like v1: tmp beside the target, rename.
fn atomic_write(path: &std::path::Path, text: &str) -> Result<(), String> {
    let root = path
        .parent()
        .ok_or_else(|| "no app data directory".to_owned())?;
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map_or_else(|| "theme".to_owned(), |n| n.to_string_lossy().into_owned());
    let tmp = root.join(format!(".{name}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// Launch-flag half of the broken-theme escape (v1
/// store.ts): `--reset-theme` in argv or
/// `KOKO_RESET_THEME=1` exactly.
pub fn reset_requested<'a>(args: impl IntoIterator<Item = &'a str>, env: Option<&str>) -> bool {
    env == Some("1") || args.into_iter().any(|arg| arg == "--reset-theme")
}

/// Whether a studio-sheet draft preview is overlaying the
/// active theme (v1 `previewThemes` non-empty), for
/// [`ThemeState::reset_to_default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewDraft {
    Active,
    None,
}

impl ThemeState {
    /// Themes for a variant: built-ins then customs (v1
    /// `listThemesForVariant`).
    pub fn list(&self, variant: Variant) -> Vec<ThemeDef> {
        list(variant)
            .into_iter()
            .map(ThemeDef::from)
            .chain(
                self.custom
                    .iter()
                    .filter(|def| def.variant == variant)
                    .cloned(),
            )
            .collect()
    }

    /// Resolved theme for a variant (v1 `findTheme`): a
    /// custom match first, then built-in, then default Koko.
    /// The studio sheet's live preview overlays this in the
    /// view (v1 `previewThemes`), never persisted.
    pub fn active(&self, variant: Variant) -> ThemeDef {
        let id = if variant.is_dark() {
            &self.dark_id
        } else {
            &self.light_id
        };
        if let Some(custom) = self
            .custom
            .iter()
            .find(|def| def.id == *id && def.variant == variant)
        {
            return custom.clone();
        }
        ThemeDef::from(find(id, variant))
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
            ..Self::default()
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

    fn default_root() -> Option<std::path::PathBuf> {
        crate::bundle::data_dir()
            .parent()
            .map(std::path::Path::to_path_buf)
    }

    fn root(&self) -> Option<std::path::PathBuf> {
        self.root_override.clone().or_else(Self::default_root)
    }

    fn path(&self) -> Option<std::path::PathBuf> {
        self.root().map(|root| root.join("theme-studio.json"))
    }

    fn themes_dir(&self) -> Option<std::path::PathBuf> {
        self.root().map(|root| root.join("themes"))
    }

    /// Loads live only (seeded scenes keep the default Koko
    /// theme); a missing/unreadable file is the defaults.
    /// Custom themes load even when the state file is bad
    /// (v1 `loadFromDisk`).
    pub fn load() -> Self {
        let mut state = Self::default()
            .path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .map_or_else(Self::default, |value| Self::parse(&value));
        state.custom = state.load_custom();
        // Broken-theme escape (v1 store.ts): launching with
        // `--reset-theme` or `KOKO_RESET_THEME=1` starts on
        // the default theme in both modes and persists that
        // choice, for a theme too broken to use the reset
        // chord. Custom themes/backgrounds are kept.
        let args: Vec<String> = std::env::args().collect();
        if reset_requested(
            args.iter().map(String::as_str),
            std::env::var("KOKO_RESET_THEME").ok().as_deref(),
        ) {
            state.dark_id = DEFAULT_ID.to_owned();
            state.light_id = DEFAULT_ID.to_owned();
            state.error = state.save().err();
        }
        state
    }

    /// Recovery from an unreadable theme (v1
    /// `resetThemesToDefault`): default theme in both
    /// modes, persisted; custom themes and backgrounds
    /// are kept so the broken one can be fixed/deleted
    /// after. `preview` is a live studio-sheet draft
    /// overlaying the active theme. Returns false (and
    /// writes nothing) when already default with no
    /// preview, like v1. The reset chord clears the sheet
    /// and passes Active when one was open.
    pub fn reset_to_default(&mut self, preview: PreviewDraft) -> bool {
        if self.dark_id == DEFAULT_ID
            && self.light_id == DEFAULT_ID
            && preview == PreviewDraft::None
        {
            return false;
        }
        self.dark_id = DEFAULT_ID.to_owned();
        self.light_id = DEFAULT_ID.to_owned();
        self.error = if self.persist {
            self.save().err()
        } else {
            None
        };
        true
    }

    /// `themes/*.json` (v1 `loadCustomThemes`): bad files
    /// skipped, sorted by name.
    fn load_custom(&self) -> Vec<ThemeDef> {
        let Some(dir) = self.themes_dir() else {
            return Vec::new();
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut items = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let fallback = path
                .file_stem()
                .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
            let parsed = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .and_then(|value| parse_custom(&value, &fallback));
            if let Some(mut def) = parsed {
                def.custom_file = Some(path);
                items.push(def);
            }
        }
        items.sort_by(|a, b| a.name.cmp(&b.name));
        items
    }

    /// Selects a theme for a variant and persists (v1
    /// `selectTheme`); failure is recorded for the picker
    /// instead of pretending the choice stuck. The in-memory
    /// choice still applies for the session.
    pub fn select(&mut self, variant: Variant, id: &str) {
        let target = self
            .custom
            .iter()
            .find(|def| def.id == id && def.variant == variant)
            .map_or_else(|| find(id, variant).id.to_owned(), |def| def.id.clone());
        if variant.is_dark() {
            self.dark_id = target;
        } else {
            self.light_id = target;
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
            self.save_writing_backgrounds().err()
        } else {
            None
        };
    }

    /// Saves a custom theme to `themes/` and activates it
    /// (v1 `saveCustomTheme(def, true)`, the only caller). The file write is real and atomic; a
    /// failure returns the reason and the sheet stays open.
    pub fn save_custom(&mut self, def: &ThemeDef) -> Result<ThemeDef, String> {
        let dir = self
            .themes_dir()
            .ok_or_else(|| "no app data directory".to_owned())?;
        let mut saved = def.clone();
        saved.id = slug(if def.id.is_empty() {
            &def.name
        } else {
            &def.id
        });
        saved.name = {
            let name = truncate_chars(def.name.trim(), 48);
            if name.is_empty() {
                "Custom theme".to_owned()
            } else {
                name
            }
        };
        saved.category = Category::Custom;
        saved.builtin = false;
        saved.description = def
            .description
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(|text| truncate_chars(text, 120));
        let file = match &def.custom_file {
            Some(file) if file.parent() == Some(dir.as_path()) => file.clone(),
            _ => dir.join(format!("{}-{}.json", saved.variant.name(), saved.id)),
        };
        saved.custom_file = Some(file.clone());
        let text = serde_json::to_string_pretty(&saved.file_json()).map_err(|e| e.to_string())?;
        atomic_write(&file, &text)?;
        // Also drop a same-file entry: flipping the base
        // mode on edit rewrites that file, so the old-variant
        // row must not linger (v1 leaves it until reload).
        self.custom.retain(|item| {
            !(item.id == saved.id && item.variant == saved.variant)
                && item.custom_file != saved.custom_file
        });
        self.custom.push(saved.clone());
        self.custom.sort_by(|a, b| a.name.cmp(&b.name));
        if saved.variant.is_dark() {
            self.dark_id = saved.id.clone();
        } else {
            self.light_id = saved.id.clone();
        }
        self.error = self.save().err();
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        Ok(saved)
    }

    /// Deletes a custom theme file (v1 `deleteCustomTheme`):
    /// a vanished file still detaches from memory; deleting
    /// the active theme resets that variant to default Koko.
    pub fn delete_custom(&mut self, id: &str, variant: Variant) -> bool {
        let Some(index) = self
            .custom
            .iter()
            .position(|def| def.id == id && def.variant == variant)
        else {
            return false;
        };
        let target = self.custom.remove(index);
        if let Some(file) = &target.custom_file {
            drop(std::fs::remove_file(file));
        }
        let active_id = if variant.is_dark() {
            &mut self.dark_id
        } else {
            &mut self.light_id
        };
        if *active_id == target.id {
            *active_id = DEFAULT_ID.to_owned();
            self.error = if self.persist {
                self.save().err()
            } else {
                None
            };
        }
        true
    }

    /// Read-modify-write: the `backgrounds` half is owned
    /// by `BackgroundState` (its own read-modify-write), so
    /// a theme save must not clobber a backdrop written
    /// since this state loaded. `clear_background` is the
    /// one writer that means to change that half.
    fn save(&self) -> Result<(), String> {
        self.save_inner(Backgrounds::Preserve)
    }

    fn save_writing_backgrounds(&self) -> Result<(), String> {
        self.save_inner(Backgrounds::Write)
    }

    fn save_inner(&self, backgrounds: Backgrounds) -> Result<(), String> {
        let path = self
            .path()
            .ok_or_else(|| "no app data directory".to_owned())?;
        let mut out = self.to_json();
        if backgrounds == Backgrounds::Preserve
            && let Some(stored) = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .and_then(|value| value.get("backgrounds").cloned())
        {
            out["backgrounds"] = stored;
        }
        let text = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
        atomic_write(&path, &text)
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
    fn theme_save_preserves_stored_backgrounds() {
        // BackgroundState writes the backgrounds half of the
        // same file; a later theme select must not clobber
        // it with the stale half captured at load.
        let root =
            std::env::temp_dir().join(format!("koko-rune-theme-test-bg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root");
        std::fs::write(
            root.join("theme-studio.json"),
            r#"{"version":1,"backgrounds":{"dark":{"kind":"gradient","angle":45}}}"#,
        )
        .expect("seed file");
        let mut state = ThemeState {
            root_override: Some(root.clone()),
            ..ThemeState::default()
        };
        state.select(Variant::Dark, "dracula");
        let out: Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("theme-studio.json")).expect("state file"),
        )
        .expect("state json");
        assert_eq!(out["activeThemeIds"]["dark"], "dracula");
        assert_eq!(out["backgrounds"]["dark"]["kind"], "gradient");
        assert_eq!(out["backgrounds"]["dark"]["angle"], 45);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn category_ids_match_v1() {
        assert_eq!(Category::Signature.id(), "signature");
    }

    #[test]
    fn slug_matches_v1() {
        assert_eq!(slug("Koko Carbon Custom"), "koko-carbon-custom");
        assert_eq!(slug("  --My Theme!!  "), "my-theme");
        assert_eq!(slug(""), "custom-theme");
        assert_eq!(slug("!!!"), "custom-theme");
        assert_eq!(slug(&"a".repeat(50)).len(), 40);
    }

    #[test]
    fn custom_parse_is_tolerant() {
        // Bad colors fall back to variant defaults, name/id
        // sanitize, syntax keeps only valid hex, seed extras
        // (fonts) survive a save roundtrip.
        let raw = json!({
            "id": "My Theme!",
            "name": "  My Theme  ",
            "variant": "light",
            "description": "  soft  ",
            "seed": {
                "surface": "#fafafa",
                "ink": "nope",
                "accent": "#0169cc",
                "contrast": 140,
                "fonts": { "ui": "Inter", "code": null },
                "semanticColors": { "diffAdded": "#00a240" },
            },
            "syntax": { "keyword": "#FF79C6", "string": "junk" },
        });
        let def = parse_custom(&raw, "fallback").expect("seed object parses");
        assert_eq!(def.id, "my-theme");
        assert_eq!(def.name, "My Theme");
        assert_eq!(def.variant, Variant::Light);
        assert_eq!(def.surface, 0xFAFAFA);
        assert_eq!(def.ink, 0x151515);
        assert_eq!(def.contrast, 100);
        assert_eq!(def.diff_removed, 0xBA2623);
        let out = def.file_json();
        assert_eq!(out["seed"]["fonts"]["ui"], "Inter");
        assert_eq!(out["seed"]["surface"], "#fafafa");
        assert_eq!(out["syntax"]["keyword"], "#ff79c6");
        assert!(out["syntax"].get("string").is_none());
        // No seed object, no theme (v1 skips the file).
        assert!(parse_custom(&json!({ "name": "x" }), "x").is_none());
        assert!(parse_custom(&json!("junk"), "x").is_none());
    }

    #[test]
    fn share_code_roundtrip() {
        let mut def = ThemeDef::from(find("catppuccin", Variant::Dark));
        def.name = "Mocha Custom".to_owned();
        def.id = slug(&def.name);
        def.contrast = 35;
        let code = def.share_string_with(None);
        assert!(code.starts_with("koko-theme-v1:"));
        let back = import_text(&code).expect("own share code imports");
        assert_eq!(back.id, "mocha-custom");
        assert_eq!(back.name, "Mocha Custom");
        assert_eq!(back.variant, Variant::Dark);
        assert_eq!(back.colors(), def.colors());
        assert_eq!(back.contrast, 35);
        assert!(!back.builtin);
        // Plain theme JSON imports too; variant infers from
        // a pale surface when undeclared.
        let plain = import_text(
            r##"{"name":"Paper","seed":{"surface":"#ffffff","ink":"#111111","accent":"#0169cc"}}"##,
        )
        .expect("theme JSON imports");
        assert_eq!(plain.variant, Variant::Light);
        // Errors name the problem, v1 wording.
        assert_eq!(
            import_text("hello").unwrap_err(),
            "Unrecognized theme format. Supported: Koko share code, Codex share code, VS Code JSON, Zed JSON, Ghostty, and Base16."
        );
        assert_eq!(
            import_text(r#"{"name":"x"}"#).unwrap_err(),
            "Unrecognized theme JSON format. Supported: Koko, VS Code, Zed, and Base16."
        );
        assert!(
            import_text(r##"{"seed":{"surface":"red","ink":"#111111","accent":"#0169cc"}}"##)
                .is_err()
        );
    }

    #[test]
    fn custom_save_load_delete_roundtrip() {
        let root =
            std::env::temp_dir().join(format!("koko-rune-theme-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut state = ThemeState {
            root_override: Some(root.clone()),
            ..ThemeState::default()
        };
        let mut def = ThemeDef::from(find("dracula", Variant::Dark));
        def.id = slug("My Dracula");
        def.name = "My Dracula".to_owned();
        def.contrast = 20;
        let saved = state.save_custom(&def).expect("save writes");
        assert_eq!(state.dark_id, "my-dracula");
        let file = root.join("themes/dark-my-dracula.json");
        assert_eq!(saved.custom_file.as_deref(), Some(file.as_path()));
        assert!(file.is_file());
        // Reload from disk: custom theme + active id survive,
        // a bad sibling file is skipped.
        std::fs::write(root.join("themes/broken.json"), "not json").expect("write broken");
        let mut reloaded = ThemeState {
            root_override: Some(root.clone()),
            ..ThemeState::parse(
                &serde_json::from_str(
                    &std::fs::read_to_string(root.join("theme-studio.json"))
                        .expect("state file written"),
                )
                .expect("state json parses"),
            )
        };
        reloaded.custom = reloaded.load_custom();
        assert_eq!(reloaded.custom.len(), 1);
        assert_eq!(reloaded.active(Variant::Dark).name, "My Dracula");
        assert_eq!(reloaded.active(Variant::Dark).contrast, 20);
        // Delete removes the file and resets the active id.
        assert!(reloaded.delete_custom("my-dracula", Variant::Dark));
        assert!(!file.exists());
        assert_eq!(reloaded.dark_id, "koko");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn custom_active_and_delete_reset() {
        let mut state = ThemeState {
            root_override: Some(std::env::temp_dir().join("koko-rune-theme-test-unused")),
            ..ThemeState::default()
        };
        let mut def = ThemeDef::from(find("dracula", Variant::Dark));
        def.id = "mine".to_owned();
        def.name = "Mine".to_owned();
        def.builtin = false;
        def.category = Category::Custom;
        state.custom.push(def);
        state.dark_id = "mine".to_owned();
        assert_eq!(state.active(Variant::Dark).name, "Mine");
        assert_eq!(state.list(Variant::Dark).len(), 30);
        assert_eq!(state.active(Variant::Light).name, "Koko Bone");
        // Delete resets the active variant.
        assert!(state.delete_custom("mine", Variant::Dark));
        assert_eq!(state.dark_id, "koko");
        assert!(!state.delete_custom("mine", Variant::Dark));
    }

    #[test]
    fn hsl_roundtrip() {
        assert_eq!(hex_to_hsl(0xFF0000), (0, 100, 50));
        assert_eq!(hsl_to_hex(0, 100, 50), 0xFF0000);
        assert_eq!(hsl_to_hex(120, 100, 25), 0x008000);
        // Integer HSL (v1) roundtrips only approximately.
        let (h, s, l) = hex_to_hsl(0xD8F795);
        let back = hsl_to_hex(h, s, l);
        for shift in [16, 8, 0] {
            let want: u32 = (0xD8F795 >> shift) & 0xFF;
            let got: u32 = (back >> shift) & 0xFF;
            assert!(want.abs_diff(got) <= 8, "{want} vs {got}");
        }
        assert_eq!(hex_to_hsl(0x808080).1, 0);
    }
    #[test]
    fn foreign_importers() {
        let vscode = import_text(
            r##"{"name":"Mine","type":"dark","colors":{"editor.background":"#101010","editor.foreground":"#eeeeee","button.background":"#ff0000"},"tokenColors":[{"scope":"keyword.control","settings":{"foreground":"#00ff00"}}]}"##,
        )
        .expect("vscode");
        assert_eq!(vscode.surface, 0x101010);
        assert_eq!(vscode.accent, 0xFF0000);
        assert_eq!(vscode.variant, Variant::Dark);
        // Accent fallback follows surface luminance, not the
        // declared type (v1 parseVsCodeTheme): dark type on a
        // pale background still gets blue, light on dark lime.
        let pale_dark = import_text(
            r##"{"name":"Pale","type":"dark","colors":{"editor.background":"#fafafa","editor.foreground":"#111111"}}"##,
        )
        .expect("vscode pale dark");
        assert_eq!(pale_dark.variant, Variant::Dark);
        assert_eq!(pale_dark.accent, 0x0169CC);
        let dark_light = import_text(
            r##"{"name":"Deep","type":"light","colors":{"editor.background":"#101010","editor.foreground":"#eeeeee"}}"##,
        )
        .expect("vscode dark light");
        assert_eq!(dark_light.variant, Variant::Light);
        assert_eq!(dark_light.accent, 0xD8F795);
        let zed = import_text(
            r##"{"themes":[{"name":"Z","appearance":"light","style":{"background":"#ffffff","text":"#111111","syntax":{"keyword":{"color":"#0000ff"}}}}]}"##,
        )
        .expect("zed");
        assert_eq!(zed.variant, Variant::Light);
        assert_eq!(zed.name, "Z");
        let ghostty =
            import_text("background = #101010\nforeground = #eeeeee\npalette = 4=#ff0000\n")
                .expect("ghostty");
        assert_eq!(ghostty.accent, 0xFF0000);
        let base16 = import_text(
            "scheme: \"Mine\"\nbase00: \"101010\"\nbase05: \"eeeeee\"\nbase0D: \"ff0000\"\n",
        )
        .expect("base16 yaml");
        assert_eq!(base16.accent, 0xFF0000);
        assert_eq!(base16.name, "Mine");
        let codex = import_text(
            r##"codex-theme-v1:{"codeThemeId":"tokyo-night","variant":"dark","theme":{"surface":"#101010","ink":"#eeeeee","accent":"#ff0000"}}"##,
        )
        .expect("codex");
        assert_eq!(codex.name, "Tokyo Night");
        assert!(import_text("nonsense").is_err());
        assert!(import_text("").is_err());
    }
    #[test]
    fn share_code_carries_background() {
        let def = ThemeDef::from(find("catppuccin", Variant::Dark));
        let mut bg = crate::background::Config::default_for(Variant::Dark);
        // kind none: omitted, like v1.
        assert!(!def.share_string_with(Some(&bg)).contains("background"));
        bg.kind = crate::background::Kind::Live;
        bg.live_preset = "deep-nebula".to_owned();
        bg.opacity = 70;
        let code = def.share_string_with(Some(&bg));
        let back = import_text_full(&code).expect("share code with background imports");
        assert_eq!(back.format, "koko");
        let carried = back.background.expect("background carried");
        assert_eq!(carried.kind, crate::background::Kind::Live);
        assert_eq!(carried.live_preset, "deep-nebula");
        assert_eq!(carried.opacity, 70);
        // Junk background values normalize, never error.
        let junk = import_text_full(
            r##"koko-theme-v1:{"name":"J","variant":"dark","seed":{"surface":"#101010","ink":"#eeeeee","accent":"#ff0000"},"background":{"kind":"live","opacity":999,"live":{"preset":"nope","speed":1}}}"##,
        )
        .expect("junk background normalizes");
        let carried = junk.background.expect("background present");
        assert_eq!(carried.opacity, 100);
        assert_eq!(carried.live_preset, "lime-aurora");
        assert_eq!(carried.live_speed, 25);
        // Missing seed names the problem in v1's sentence;
        // foreign formats report their own format id.
        assert_eq!(
            import_text("koko-theme-v1:{\"name\":\"x\"}").unwrap_err(),
            "Missing theme colors in Koko theme data."
        );
        let ghostty =
            import_text_full("background = #101010\nforeground = #eeeeee\n").expect("ghostty");
        assert_eq!(ghostty.format, "ghostty");
        assert!(ghostty.background.is_none());
    }

    #[test]
    fn contrast_warnings_and_detected_lines_match_v1() {
        // Every token at the surface color: ratio 1.0,
        // v1 order and minimums (Text 4.5, the rest 3).
        let mut def = ThemeDef::from(find("koko", Variant::Dark));
        def.ink = def.surface;
        def.accent = def.surface;
        def.diff_added = def.surface;
        def.diff_removed = def.surface;
        def.skill = def.surface;
        let warnings = def.contrast_warnings();
        assert_eq!(
            warnings.iter().map(|w| w.line()).collect::<Vec<_>>(),
            [
                "Text: 1:1, needs 4.5:1",
                "Accent: 1:1, needs 3:1",
                "Added lines: 1:1, needs 3:1",
                "Removed lines: 1:1, needs 3:1",
                "Skills: 1:1, needs 3:1",
            ]
        );
        assert_eq!(
            contrast_warning_headline(1),
            "One color is hard to read on this background"
        );
        assert_eq!(
            contrast_warning_headline(warnings.len()),
            "5 colors are hard to read on this background"
        );
        // Ratio floors to one decimal, never rounds up
        // past the minimum it failed.
        def.ink = 0x777777;
        def.surface = 0xFFFFFF;
        let text = def.contrast_warnings()[0];
        assert_eq!(text.token, "Text");
        assert!(text.ratio < 4.5 && text.ratio >= 4.4, "{}", text.ratio);
        // A readable seed warns about nothing.
        def.surface = 0xFFFFFF;
        def.ink = 0x000000;
        def.accent = 0x000000;
        def.diff_added = 0x000000;
        def.diff_removed = 0x000000;
        def.skill = 0x000000;
        assert!(def.contrast_warnings().is_empty());
        // Detected line per format (v1 FORMAT_LABEL),
        // variant and background suffix included.
        let line = |raw: &str| import_text_full(raw).expect("imports").detected_line();
        assert_eq!(
            line(
                r##"{"name":"Mine","type":"dark","colors":{"editor.background":"#101010","editor.foreground":"#eeeeee"}}"##
            ),
            "Detected VS Code dark theme"
        );
        assert_eq!(
            line(
                r##"{"themes":[{"name":"Z","appearance":"light","style":{"background":"#ffffff","text":"#111111"}}]}"##
            ),
            "Detected Zed light theme"
        );
        assert_eq!(
            line("background = #101010\nforeground = #eeeeee\n"),
            "Detected Ghostty dark theme"
        );
        assert_eq!(
            line("scheme: \"Mine\"\nbase00: \"101010\"\nbase05: \"eeeeee\"\n"),
            "Detected Base16 dark theme"
        );
        assert_eq!(
            line(
                r##"codex-theme-v1:{"codeThemeId":"tokyo-night","variant":"dark","theme":{"surface":"#101010","ink":"#eeeeee","accent":"#ff0000"}}"##
            ),
            "Detected Codex dark theme"
        );
        let mut bg = crate::background::Config::default_for(Variant::Dark);
        bg.kind = crate::background::Kind::Live;
        let code = ThemeDef::from(find("koko", Variant::Dark)).share_string_with(Some(&bg));
        assert_eq!(line(&code), "Detected Koko dark theme with background");
    }

    #[test]
    fn reset_escape_matches_v1() {
        assert!(reset_requested(["koko-rune", "--reset-theme"], None));
        assert!(reset_requested(["koko-rune"], Some("1")));
        assert!(!reset_requested(["koko-rune"], Some("true")));
        assert!(!reset_requested(["koko-rune", "--reset"], None));
        let mut state = ThemeState {
            persist: false,
            ..ThemeState::default()
        };
        // Already default, no preview: no-op, like v1.
        assert!(!state.reset_to_default(PreviewDraft::None));
        // A preview alone still resets (clears the draft
        // overlay's claim on the window).
        assert!(state.reset_to_default(PreviewDraft::Active));
        state.dark_id = "dracula".to_owned();
        state.light_id = "dracula".to_owned();
        assert!(state.reset_to_default(PreviewDraft::None));
        assert_eq!(state.dark_id, DEFAULT_ID);
        assert_eq!(state.light_id, DEFAULT_ID);
    }

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex vector"))
            .collect()
    }

    #[test]
    fn png_stops_decode_like_v1() {
        // 4x2 RGBA: transparent blue skipped (alpha < 64).
        let rgba = unhex(
            "89504e470d0a1a0a0000000d49484452000000040000000208060000007fa87d630000001a4944415478da63f8cfc0f0ff849c1c886260380124402c640c00f2160ec07f2675f00000000049454e44ae426082",
        );
        assert_eq!(
            png_color_stops(&rgba),
            Some(vec![
                0xFF0000, 0xC81E1E, 0x00C800, 0xFF0000, 0xFF0000, 0xFF0000, 0xFF0000
            ])
        );
        // Indexed + gray/alpha.
        let indexed = unhex(
            "89504e470d0a1a0a0000000d49484452000000030000000108030000002c3ee48600000006504c54450000ffffff0056de76a10000000c4944415478da63606064000000060002a6284a3e0000000049454e44ae426082",
        );
        assert_eq!(
            png_color_stops(&indexed),
            Some(vec![0x0000FF, 0xFFFF00, 0x0000FF])
        );
        let gray_alpha = unhex(
            "89504e470d0a1a0a0000000d49484452000000020000000108040000005e2bb7010000000d4944415478da6368f8ef200000059201d0f16f98c90000000049454e44ae426082",
        );
        assert_eq!(png_color_stops(&gray_alpha), Some(vec![0x808080]));
        // Not a PNG / truncated: None, like v1.
        assert_eq!(png_color_stops(b"\xff\xd8\xff jpeg"), None);
        assert_eq!(png_color_stops(&rgba[..40]), None);
        // SVG stops take #rgb and #rrggbb words only.
        assert_eq!(
            svg_color_stops(
                "<svg><rect fill=\"#f00\"/><circle fill=\"#00ff00\"/><path fill=\"#12345\"/></svg>"
            ),
            vec![0xFF0000, 0x00FF00]
        );
    }

    #[test]
    fn inflate_dynamic_and_stored_blocks() {
        // zlib stream (dynamic Huffman) over 2150 bytes of
        // repeated words; sum pins the exact output.
        let stream = unhex(
            "78da8d54016ec33008fc0a5fcbd628abb23552d4fe7f726ce0384337558d620c071c47b673b9ddd7c7f363f9dcb7f3783d6efbb11fdff79ff5f9b58ec7f23a8f7391eb7d1bfefd241ee6ee0da0fdae0339885d20a83bb5c4ed3fe0a5c4e9e16ed5ba5a805b078c15dda35a02c69368d4887e69744c5d2b5957a11d1d2bb9cc6ad826aab98986c436ea00019b3b9ec56720918758592cdf28b62ec768065b31167387a28637cd376846c98aea520b228b3391358cee26b9b93bb13b92504547d48092438dcd0e524dd6a3a59a999e3d94469f5d54155bbf23e9ace7c05aecc4352639332a0b1d988dd133e2134294a820371d64b5e2b13aba4c24cfab2995236f18ed0a8acba251c28cc4dd151c9bd8b315720ae344f9fb588c46706f111fb6d08f5357b34e268e240187eb79fc8c909f55047c4bd3c1ac4c3f5258b093b3fcc74ebc1561fe29559682be23a5f4914d7628a32326cfdb205454a4658953fbc737474a61c26a631528197fff05a8c36cd1",
        );
        let out = inflate_zlib(&stream, 4096).expect("dynamic inflate");
        assert_eq!(out.len(), 2150);
        assert_eq!(out.iter().map(|b| u32::from(*b)).sum::<u32>(), 224_419);
        assert!(out.starts_with(b"gradientbackgroundko"));
        // Over the cap: refused, not truncated.
        assert_eq!(inflate_zlib(&stream, 100), None);
        // Stored block.
        let stored = unhex("7801010500faff68656c6c6f00000000");
        assert_eq!(inflate_zlib(&stored, 16), Some(b"hello".to_vec()));
    }

    #[test]
    fn own_bubble_color_matches_v1() {
        // v1 ownBubbleColor.test.ts, inks bone/carbon.
        for (_, _, hex) in OWN_BUBBLE_PRESETS {
            let Some(hex) = hex else { continue };
            for ink in [0xF1_F0EA, 0x15_1515] {
                assert!(contrast(ink, converge_own_bubble_fill(hex, ink)) >= 4.5);
            }
        }
        // Strong blue softens paler under dark ink,
        // deepens under light ink; mid gray either way.
        let light = converge_own_bubble_fill(0x01_69CC, 0x15_1515);
        assert_ne!(light, 0x01_69CC);
        assert!(contrast(0x15_1515, light) >= 4.5);
        assert!(contrast(0xF1_F0EA, converge_own_bubble_fill(0x7A_A2F7, 0xF1_F0EA)) >= 4.5);
        for ink in [0xF1_F0EA, 0x15_1515] {
            assert!(contrast(ink, converge_own_bubble_fill(0x80_8080, ink)) >= 4.5);
        }
        // Already readable: left alone.
        assert_eq!(converge_own_bubble_fill(0xD8_F795, 0x15_1515), 0xD8_F795);
        assert_eq!(converge_own_bubble_fill(0x36_3F27, 0xF1_F0EA), 0x36_3F27);
        // Only a plain hex is a color.
        let norm = |v: serde_json::Value| normalize_own_bubble_color(Some(&v));
        assert_eq!(norm(serde_json::json!("#7AA2F7")), Some(0x7A_A2F7));
        assert_eq!(norm(serde_json::json!(" #7aa2f7 ")), Some(0x7A_A2F7));
        assert_eq!(norm(serde_json::Value::Null), None);
        assert_eq!(norm(serde_json::json!("blue")), None);
        assert_eq!(norm(serde_json::json!("#7aa2f")), None);
        assert_eq!(norm(serde_json::json!(42)), None);
        assert_eq!(normalize_own_bubble_color(None), None);
        // Presets match by hex, custom matches none.
        assert_eq!(own_bubble_preset_for(None), Some(("default", "Default")));
        assert_eq!(
            own_bubble_preset_for(Some(0xFF_79C6)),
            Some(("pink", "Pink"))
        );
        assert_eq!(own_bubble_preset_for(Some(0x01_69CC)), None);
    }

    #[test]
    fn extraction_seeds_are_balanced() {
        let def = extract_from_stops(&[0x10_140D, 0x1F_2B15, 0x36_4A1C], Variant::Dark, "Match");
        assert!(contrast(def.ink, def.surface) >= 9.0);
        assert!(contrast(def.accent, def.surface) >= 4.4);
        let empty = extract_seeds(&[], Variant::Light);
        assert!(contrast(empty[1], empty[0]) >= 9.0);
    }
}

//! Syntax + terminal palettes per color theme (v1
//! `theme/syntax.ts` at `8b581ff`): curated 9-slot syntax
//! palettes verbatim, derived slots for other themes, and
//! the derived ANSI terminal palette. The default Koko
//! theme returns `None` so existing palettes stay
//! byte-identical (seeded frames unchanged).

use crate::theme::{self, ThemeDef, Variant};

/// 9 syntax slots: fg, comment, keyword, string, constant,
/// entity, fn, tag, invalid (v1 `SyntaxSlots`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Syntax {
    pub fg: u32,
    pub comment: u32,
    pub keyword: u32,
    pub string: u32,
    pub constant: u32,
    pub entity: u32,
    pub func: u32,
    pub tag: u32,
    pub invalid: u32,
}

impl Syntax {
    const fn from_slots(s: [u32; 9]) -> Self {
        Self {
            fg: s[0],
            comment: s[1],
            keyword: s[2],
            string: s[3],
            constant: s[4],
            entity: s[5],
            func: s[6],
            tag: s[7],
            invalid: s[8],
        }
    }
}

use Variant::{Dark, Light};

/// v1 `CURATED_SYNTAX`, verbatim.
static CURATED: &[(&str, Variant, [u32; 9])] = &[
    (
        "catppuccin",
        Dark,
        [
            0xCDD6F4, 0x7F849C, 0xCBA6F7, 0xA6E3A1, 0xFAB387, 0xF9E2AF, 0x89B4FA, 0x94E2D5,
            0xF38BA8,
        ],
    ),
    (
        "catppuccin",
        Light,
        [
            0x4C4F69, 0x7C7F93, 0x8839EF, 0x40A02B, 0xFE640B, 0xDF8E1D, 0x1E66F5, 0x179299,
            0xD20F39,
        ],
    ),
    (
        "tokyo-night",
        Dark,
        [
            0xC0CAF5, 0x565F89, 0xBB9AF7, 0x9ECE6A, 0xFF9E64, 0xE0AF68, 0x7AA2F7, 0x7DCFFF,
            0xF7768E,
        ],
    ),
    (
        "dracula",
        Dark,
        [
            0xF8F8F2, 0x6272A4, 0xFF79C6, 0xF1FA8C, 0xBD93F9, 0xFFB86C, 0x50FA7B, 0x8BE9FD,
            0xFF5555,
        ],
    ),
    (
        "rose-pine",
        Dark,
        [
            0xE0DEF4, 0x908CAA, 0x3E8FB0, 0xF6C177, 0xEA9A97, 0x9CCFD8, 0xC4A7E7, 0xEB6F92,
            0xEB6F92,
        ],
    ),
    (
        "rose-pine",
        Light,
        [
            0x575279, 0x9893A5, 0x286983, 0xEA9D34, 0xD7827E, 0x56949F, 0x907AA9, 0xB4637A,
            0xB4637A,
        ],
    ),
    (
        "gruvbox",
        Dark,
        [
            0xEBDBB2, 0x928374, 0xFB4934, 0xB8BB26, 0xD3869B, 0xFABD2F, 0x8EC07C, 0xFE8019,
            0xCC241D,
        ],
    ),
    (
        "gruvbox",
        Light,
        [
            0x3C3836, 0x7C6F64, 0x9D0006, 0x79740E, 0x8F3F71, 0xB57614, 0x427B58, 0xAF3A03,
            0xCC241D,
        ],
    ),
    (
        "nord",
        Dark,
        [
            0xD8DEE9, 0x616E88, 0x81A1C1, 0xA3BE8C, 0xB48EAD, 0xEBCB8B, 0x88C0D0, 0x8FBCBB,
            0xBF616A,
        ],
    ),
    (
        "everforest",
        Dark,
        [
            0xD3C6AA, 0x859289, 0xE67E80, 0xA7C080, 0xD699B6, 0xDBBC7F, 0x7FBBB3, 0x83C092,
            0xE67E80,
        ],
    ),
    (
        "everforest",
        Light,
        [
            0x5C6A72, 0x829181, 0xF85552, 0x8DA101, 0xDF69BA, 0xDFA000, 0x3A94C5, 0x35A77C,
            0xF85552,
        ],
    ),
    (
        "solarized",
        Dark,
        [
            0x839496, 0x586E75, 0x859900, 0x2AA198, 0xD33682, 0xB58900, 0x268BD2, 0xCB4B16,
            0xDC322F,
        ],
    ),
    (
        "solarized",
        Light,
        [
            0x657B83, 0x93A1A1, 0x859900, 0x2AA198, 0xD33682, 0xB58900, 0x268BD2, 0xCB4B16,
            0xDC322F,
        ],
    ),
    (
        "night-owl",
        Dark,
        [
            0xD6DEEB, 0x637777, 0xC792EA, 0xECC48D, 0xF78C6C, 0xFFCB8B, 0x82AAFF, 0x7FDBCA,
            0xEF5350,
        ],
    ),
    (
        "ayu",
        Dark,
        [
            0xBFBDB6, 0x636A72, 0xFF8F40, 0xAAD94C, 0xD2A6FF, 0xFFB454, 0x59C2FF, 0x39BAE6,
            0xF07178,
        ],
    ),
    (
        "monokai",
        Dark,
        [
            0xF8F8F2, 0x75715E, 0xF92672, 0xE6DB74, 0xAE81FF, 0xFD971F, 0xA6E22E, 0x66D9EF,
            0xF92672,
        ],
    ),
    (
        "matrix",
        Dark,
        [
            0xB5F5C6, 0x3B6B4A, 0x00FF6A, 0x7EFFA8, 0x4DFF91, 0xA6FFC1, 0x00E676, 0x1DE9B6,
            0xFF5252,
        ],
    ),
    (
        "one",
        Dark,
        [
            0xABB2BF, 0x7F848E, 0xC678DD, 0x98C379, 0xD19A66, 0xE5C07B, 0x61AFEF, 0x56B6C2,
            0xE06C75,
        ],
    ),
    (
        "one",
        Light,
        [
            0x383A42, 0x7C7E86, 0xA626A4, 0x50A14F, 0x986801, 0xC18401, 0x4078F2, 0x0184BC,
            0xE45649,
        ],
    ),
    (
        "github",
        Dark,
        [
            0xE6EDF3, 0x8B949E, 0xFF7B72, 0xA5D6FF, 0x79C0FF, 0xFFA657, 0xD2A8FF, 0x7EE787,
            0xFFA198,
        ],
    ),
    (
        "github",
        Light,
        [
            0x1F2328, 0x6E7781, 0xCF222E, 0x0A3069, 0x0550AE, 0x953800, 0x8250DF, 0x116329,
            0x82071E,
        ],
    ),
];

fn curated(id: &str, variant: Variant) -> Option<Syntax> {
    CURATED
        .iter()
        .find(|(name, v, _)| *name == id && *v == variant)
        .map(|(_, _, slots)| Syntax::from_slots(*slots))
}

/// v1 `resolveSyntaxSlots`: curated, else GitHub base with
/// seed fg/string/invalid/keyword/fn. `None` for default.
pub fn syntax_slots(def: &ThemeDef) -> Option<Syntax> {
    if def.is_default_koko() {
        return None;
    }
    let mut slots = match curated(&def.id, def.variant) {
        Some(slots) => slots,
        None => {
            let mut base = curated("github", def.variant)?;
            base.fg = def.ink;
            base.string = def.diff_added;
            base.invalid = def.diff_removed;
            base.keyword = def.skill;
            base.func = def.accent;
            base
        }
    };
    // Custom themes may carry their own syntax slots
    // (v1 `definition.syntax`); they win over derivation.
    for (name, slot) in [
        ("fg", &mut slots.fg),
        ("comment", &mut slots.comment),
        ("keyword", &mut slots.keyword),
        ("string", &mut slots.string),
        ("constant", &mut slots.constant),
        ("entity", &mut slots.entity),
        ("fn", &mut slots.func),
        ("tag", &mut slots.tag),
        ("invalid", &mut slots.invalid),
    ] {
        if let Some(rgb) = def.syntax_slot(name) {
            *slot = rgb;
        }
    }
    Some(slots)
}

/// Derived ANSI terminal palette (v1
/// `deriveTerminalPalette`): foreground, cursor, and the
/// 16 ANSI colors. `None` for the default theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermPalette {
    pub foreground: u32,
    pub cursor: u32,
    pub ansi: [u32; 16],
}

pub fn terminal_palette(def: &ThemeDef) -> Option<TermPalette> {
    if def.is_default_koko() {
        return None;
    }
    let dark = def.variant.is_dark();
    let slots = syntax_slots(def)?;
    let mix = theme::mix;
    let warn = if dark { 0xF5_B44A } else { 0xB4_5309 };
    let dim_bg = mix(def.surface, def.ink, if dark { 0.12 } else { 0.10 });
    let bright_black = mix(def.surface, def.ink, 0.45);
    let white = mix(def.surface, def.ink, 0.88);
    let lift = |c: u32| mix(c, if dark { 0xFF_FFFF } else { 0x00_0000 }, 0.18);
    let (red, green, blue, magenta, cyan) = (
        def.diff_removed,
        def.diff_added,
        def.accent,
        def.skill,
        slots.tag,
    );
    Some(TermPalette {
        foreground: def.ink,
        cursor: def.accent,
        ansi: [
            if dark { dim_bg } else { def.ink },
            red,
            green,
            warn,
            blue,
            magenta,
            cyan,
            if dark { white } else { dim_bg },
            bright_black,
            lift(red),
            lift(green),
            lift(warn),
            lift(blue),
            lift(magenta),
            lift(cyan),
            if dark { def.ink } else { def.surface },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curated_and_derived_slots() {
        let mocha = &ThemeDef::from(theme::find("catppuccin", Variant::Dark));
        let slots = syntax_slots(mocha).expect("curated");
        assert_eq!(slots.keyword, 0xCB_A6F7);
        assert_eq!(slots.string, 0xA6_E3A1);
        // Non-curated theme derives from the GitHub base.
        let dracula_light = &ThemeDef::from(theme::find("koko-lime", Variant::Light));
        let derived = syntax_slots(dracula_light).expect("derived");
        assert_eq!(derived.fg, dracula_light.ink);
        assert_eq!(derived.func, dracula_light.accent);
        assert_eq!(derived.comment, 0x6E_7781);
        // Default Koko: no override, frames byte-identical.
        assert!(syntax_slots(&ThemeDef::from(theme::find("koko", Variant::Dark))).is_none());
        assert!(terminal_palette(&ThemeDef::from(theme::find("koko", Variant::Light))).is_none());
    }

    #[test]
    fn custom_syntax_slots_win_over_derivation() {
        let def = theme::import_text(
            r##"{"name":"Mine","variant":"dark","seed":{"surface":"#101010","ink":"#eeeeee","accent":"#0169cc"},"syntax":{"keyword":"#ff79c6"}}"##,
        )
        .expect("custom theme imports");
        let slots = syntax_slots(&def).expect("derived + overlay");
        assert_eq!(slots.keyword, 0xFF_79C6);
        assert_eq!(slots.fg, 0xEE_EEEE);
    }

    #[test]
    fn terminal_palette_derivation() {
        let mocha = &ThemeDef::from(theme::find("catppuccin", Variant::Dark));
        let pal = terminal_palette(mocha).expect("palette");
        assert_eq!(pal.foreground, mocha.ink);
        assert_eq!(pal.cursor, mocha.accent);
        assert_eq!(pal.ansi[1], mocha.diff_removed);
        assert_eq!(pal.ansi[2], mocha.diff_added);
        assert_eq!(pal.ansi[6], 0x94_E2D5); // catppuccin tag
        assert_eq!(pal.ansi[15], mocha.ink);
        let latte = &ThemeDef::from(theme::find("catppuccin", Variant::Light));
        let pal = terminal_palette(latte).expect("palette");
        assert_eq!(pal.ansi[0], latte.ink);
        assert_eq!(pal.ansi[15], latte.surface);
    }
}

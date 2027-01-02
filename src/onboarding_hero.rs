//! Onboarding hero (v1 `onboarding/Hero.tsx` at
//! `6b5042c`): Gargantua backdrop lockup, radial scrim,
//! ghost-md skip/connect row. No caption at this pin.

use rune::{Color, El, Icon, col, el, icon, row};

use crate::onboarding::{WIN_H, WIN_W, brand, canvas, finish, go};
use crate::rest::{ghost, open_add_machine};
use crate::{LOGO, State, Tokens, font, glyph, hue, label};

/// v1 `Hero.tsx` SUBLINE at `2f5f43a`: Grok Build
/// replaced Cursor in the agent list (the onboarding
/// parity drop vs `reference-2f5f43a`).
const SUBLINE: &str =
    "Claude Code, Codex, OpenCode, Grok Build, Antigravity, and ACP agents in one workbench.";

static SCRIM_ELLIPSE: Icon = glyph(
    "scrim-ellipse",
    r#"<ellipse cx="12" cy="12" rx="12" ry="12" fill="currentColor"/>"#,
);

/// v1 Hero radial scrim: 920x410 at left 180 / bottom 12
/// (padBottom 56 at 820 high, minus 44),
/// gradient centre (50%, 54%), alpha 0.94 -> 0.72 at 56%
/// -> 0 at the rim. Rune has no radial gradient fill, so
/// stacked ellipse layers cumulate to the same profile.
/// The 1.15 is measured: v1's gradient composites
/// stronger than its nominal stops against the 04b022b
/// refs (alpha fitted per radius bin; 1.08/1.11/1.22 all
/// score lower on both themes, docs/onboarding-r21.md).
fn scrim(t: Tokens) -> El {
    const N: usize = 28;
    let alpha = |r: f32| {
        let a = if r < 0.56 {
            0.94 - 0.22 * r / 0.56
        } else if r < 1.0 {
            0.72 * (1.0 - (r - 0.56) / 0.44)
        } else {
            0.0
        };
        (a * 1.15).min(0.97)
    };
    let (cx, cy) = (WIN_W / 2.0, WIN_H - 12.0 - 410.0 + 0.54 * 410.0);
    let mut root = el().size(WIN_W, WIN_H).absolute(0.0, 0.0);
    for i in (1..=N).rev() {
        #[expect(clippy::cast_precision_loss, reason = "layer count is tiny")]
        let s = i as f32 / N as f32;
        #[expect(clippy::cast_precision_loss, reason = "layer count is tiny")]
        let outer = alpha((i + 1) as f32 / N as f32);
        let delta = (alpha(s) - outer) / (1.0 - outer);
        let (w, h) = (920.0 * s, 410.0 * s);
        root = root.child(
            icon(&SCRIM_ELLIPSE, w)
                .size(w, h)
                .color(canvas(t, 0).alpha(delta))
                .absolute(cx - w / 2.0, cy - h / 2.0),
        );
    }
    root
}

pub(crate) fn hero(_s: &State, t: Tokens) -> El {
    let dark = t.dark;
    let cta_bg = if dark {
        hue(0x00D8_F795)
    } else {
        hue(0x0015_1515)
    };
    let cta_fg = if dark { hue(0x0014_1414) } else { Color::WHITE };
    let kbd_bg = if dark {
        hue(0x001E_2414)
    } else {
        hue(0x002C_2C2C)
    };
    let kbd_fg = if dark {
        hue(0x00D8_F795)
    } else {
        hue(0x00E5_E5E5)
    };
    col()
        .grow(1.0)
        .items_center()
        .justify_end()
        .pb(56.0)
        .px(32.0)
        // Radial scrim behind the lockup (v1 Hero): soft
        // canvas ellipse so ASCII recedes behind copy.
        .child(scrim(t))
        .child(icon(&LOGO, 32.0).color(brand(t)))
        .child(el().h(14.0))
        .child(
            label("Run coding agents in parallel.", 46.0, 700.0, t.text)
                .key("onboarding-headline")
                // Ref ink bbox x311-968; centred paint lands
                // 1px right (04b022b), ml(-2) recentres it.
                .ml(-2.0)
                .font(font(46.0, 700.0).lh(52.0)),
        )
        .child(el().h(12.0))
        .child(
            col()
                .w(680.0)
                .items_center()
                .child(label(SUBLINE, 15.5, 400.0, t.dim(0.57)).font(font(15.5, 400.0).lh(23.0))),
        )
        .child(el().h(28.0))
        .child(
            row()
                .key("onboarding-start")
                .role("button")
                .label("Set up Koko, press Enter")
                .h(44.0)
                .items_center()
                .gap(14.0)
                // Pill ink x553-726 vs ref 552-727:
                // +1 pad each side, contents unmoved.
                .pl(22.0)
                .pr(12.0)
                .radius(22.0)
                .fill(cta_bg)
                .hover(cta_bg.alpha(0.88))
                .on_press(|s: &mut State| go(s, 1))
                .child(label("Set up Koko", 14.5, 600.0, cta_fg))
                .child(
                    el().h(22.0)
                        .px(8.0)
                        .center()
                        .radius(6.0)
                        .fill(kbd_bg)
                        .child(label("Enter", 11.0, 500.0, kbd_fg)),
                ),
        )
        .child(el().h(14.0))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(ghost(
                    "onboarding-skip-hero",
                    "Skip to workspace",
                    t,
                    |s: &mut State| finish(s),
                ))
                .child(label("·", 12.0, 400.0, t.dim(0.45)).font(font(12.0, 400.0).lh(16.0)))
                .child(ghost(
                    "onboarding-connect",
                    "Connect to another machine",
                    t,
                    |s: &mut State| open_add_machine(s),
                )),
        )
}

#[cfg(test)]
mod tests {
    use super::SUBLINE;

    #[test]
    fn subline_names_grok_build_not_cursor() {
        // v1 Hero SUBLINE at 2f5f43a, verbatim.
        assert_eq!(
            SUBLINE,
            "Claude Code, Codex, OpenCode, Grok Build, Antigravity, and ACP agents in one workbench."
        );
    }
}

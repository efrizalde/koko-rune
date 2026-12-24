//! Onboarding hero (v1 `onboarding/Hero.tsx` at
//! `04b022b`): Gargantua backdrop lockup, radial scrim,
//! ghost-sm connect/skip row, reduced-motion caption.

use rune::{Color, El, Icon, col, el, icon, row};

use crate::onboarding::{WIN_H, WIN_W, brand, canvas, finish, go};
use crate::rest::open_add_machine;
use crate::{LOGO, State, Tokens, font, glyph, hue, label};

/// v1 kit `Button` ghost sm (kit/controls.ts CONTROL.sm):
/// h24, padX 8, label 12/500 lh16, radius 8, ink 68/70%.
/// The shared `ghost` is md-sized; the hero row is sm,
/// and its 4px height difference shifts the whole
/// bottom-anchored lockup.
fn hero_ghost(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .hover(t.wash(0.06))
        .on_press(on_press)
        .child(
            label(text, 12.0, 500.0, t.dim(if t.dark { 0.70 } else { 0.68 }))
                .font(font(12.0, 500.0).lh(16.0)),
        )
}

static SCRIM_ELLIPSE: Icon = glyph(
    "scrim-ellipse",
    r#"<ellipse cx="12" cy="12" rx="12" ry="12" fill="currentColor"/>"#,
);

/// v1 Hero radial scrim: 860x390 at left 210 / bottom 22,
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
    let (cx, cy) = (WIN_W / 2.0, WIN_H - 22.0 - 390.0 + 0.54 * 390.0);
    let mut root = el().size(WIN_W, WIN_H).absolute(0.0, 0.0);
    for i in (1..=N).rev() {
        #[expect(clippy::cast_precision_loss, reason = "layer count is tiny")]
        let s = i as f32 / N as f32;
        #[expect(clippy::cast_precision_loss, reason = "layer count is tiny")]
        let outer = alpha((i + 1) as f32 / N as f32);
        let delta = (alpha(s) - outer) / (1.0 - outer);
        let (w, h) = (860.0 * s, 390.0 * s);
        root = root.child(
            icon(&SCRIM_ELLIPSE, w)
                .size(w, h)
                .color(canvas(t, 0).alpha(delta))
                .absolute(cx - w / 2.0, cy - h / 2.0),
        );
    }
    root
}

pub(crate) fn hero(s: &State, t: Tokens) -> El {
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
    let caption = if s.rest.onboard_still {
        "ASCII still · Reduce Motion active"
    } else {
        "12 fps B-roll ASCII · pauses on Reduce Motion"
    };
    col()
        .grow(1.0)
        .items_center()
        .justify_end()
        .pb(64.0)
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
                .w(600.0)
                // Subline ink sits 2px right of the ref
                // (x357-922 vs 355-920); ml(-4) recentres
                // the centred column by 2.
                .ml(-4.0)
                .items_center()
                .child(
                    label(
                        "Claude Code, Codex, OpenCode, Cursor, Antigravity, and ACP agents in one quiet",
                        15.5,
                        400.0,
                        t.dim(0.57),
                    )
                    .font(font(15.5, 400.0).lh(23.0)),
                )
                .child(
                    label("workbench.", 15.5, 400.0, t.dim(0.57))
                        .font(font(15.5, 400.0).lh(23.0)),
                ),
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
                .pl(23.0)
                .pr(13.0)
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
                // Ghost ink 1px right of ref; ml(-2)
                // recentres the centred row by 1.
                .ml(-2.0)
                .gap(6.0)
                .child(hero_ghost(
                    "onboarding-connect",
                    "Connect to another machine",
                    t,
                    |s: &mut State| open_add_machine(s),
                ))
                .child(
                    label("·", 12.0, 400.0, t.dim(0.45))
                        .font(font(12.0, 400.0).lh(16.0)),
                )
                .child(hero_ghost(
                    "onboarding-skip-hero",
                    "Skip to workspace",
                    t,
                    |s: &mut State| finish(s),
                )),
        )
        // v1 Hero: caption pinned right 24 / bottom 18,
        // right-aligned whatever the copy width.
        .child(
            row()
                .w(WIN_W - 48.0)
                .justify_end()
                .child(
                    label(caption, 11.0, 400.0, t.dim(0.38))
                        .font(font(11.0, 400.0).lh(15.0)),
                )
                .absolute(24.0, WIN_H - 18.0 - 15.0),
        )
}

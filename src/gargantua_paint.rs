//! Gargantua paint (v1 Gargantua.tsx at 04b022b): backdrop, fixed block, banner.

use rune::{El, col, el, text};

use crate::gargantua::{
    BannerKind, Camera, MONO_ADVANCE, Stars, palette, render_camera, render_fixed, sample_banner,
    sample_broll, void_bg,
};
use crate::{Tokens, font};

fn layers_el(
    key: &str,
    layers: [String; 4],
    t: Tokens,
    font_size: f32,
    line_height: f32,
    width: f32,
    height: f32,
) -> El {
    let colors = palette(t);
    // GPUIX paints the line height rounded to whole px:
    // the backdrop's 15.2 lands at a 15.0 pitch in the
    // 04b022b refs (glyph rows drift +1px per ~80px
    // against a 15.2 paint, dx exact). Grid math keeps
    // the source 15.2; only the paint rounds.
    let paint_lh = line_height.round();
    let mut root = el().key(key.to_owned()).size(width, height);
    for (tier, content) in layers.into_iter().enumerate() {
        root = root.child(
            text(content)
                .font(font(font_size, 400.0).mono().lh(paint_lh))
                .color(colors[tier])
                .absolute(0.0, 0.0),
        );
    }
    root
}

/// Backdrop scene the shared canvas paints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BackdropMode {
    Hero,
    Agents,
}

/// Agents-core camera for a window (v1
/// `computeAgentsTargetCamera` over the orbital core).
pub(crate) fn agents_camera(width: f32, height: f32) -> Camera {
    let (cols, rows, cell_w, line_h, aspect) = backdrop_grid(width, height);
    let stage_h = (height - 52.0 - 70.0).max(460.0);
    let cx = (width / 2.0).round();
    let cy = 52.0 + (stage_h * 0.49).round();
    let inner_rx = (width * 0.21).round().min(248.0);
    let inner_ry = (stage_h * 0.28).round().min(182.0);
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let (cols_f, rows_f) = (cols as f32, rows as f32);
    let center_x = ((cx / cell_w) / cols_f - 0.5) * 2.0 * aspect;
    let center_y = ((cy / line_h) / rows_f - 0.5) * 2.0;
    let half_h = rows_f * line_h / 2.0;
    let zoom = (inner_rx * 0.64).min(inner_ry * 0.84) / (1.3 * half_h.max(1.0));
    Camera {
        center_x,
        center_y,
        zoom,
        tilt_rad: 6.0_f32.to_radians(),
        inclination: 0.05,
        disk_span: 1.5,
        disk_thick: 1.55,
        exposure: 1.06,
        swirl_morph: 0.0,
    }
}

/// Backdrop grid: cols, rows, cell width, line height,
/// aspect (v1 `GargantuaBackdrop` sizing).
fn backdrop_grid(width: f32, height: f32) -> (usize, usize, f32, f32, f32) {
    let (font_size, line_h) = if width < 1040.0 {
        (11.0, 13.0)
    } else {
        (13.0, 15.2)
    };
    let cell_w = font_size * MONO_ADVANCE;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "window dimensions are positive and bounded"
    )]
    let cols = ((width / cell_w).ceil() as usize + 2).min(210);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "window dimensions are positive and bounded"
    )]
    let rows = ((height / line_h).ceil() as usize + 1).min(72);
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let aspect = (cols as f32 * cell_w) / (rows as f32 * line_h);
    (cols, rows, cell_w, line_h, aspect)
}

/// Full-viewport backdrop (hero B-roll / agents core).
/// `elapsed`/`phase` freeze at 0 for the reduced-motion
/// still the reference captures paint.
pub(crate) fn backdrop_el(
    mode: BackdropMode,
    t: Tokens,
    width: f32,
    height: f32,
    elapsed: f32,
    phase: f32,
) -> El {
    let (cols, rows, _cell_w, line_h, aspect) = backdrop_grid(width, height);
    let font_size = if width < 1040.0 { 11.0 } else { 13.0 };
    let (camera, stars) = match mode {
        BackdropMode::Hero => (sample_broll(elapsed), Stars::Show),
        BackdropMode::Agents => (agents_camera(width, height), Stars::Hide),
    };
    let layers = render_camera(cols, rows, aspect, camera, phase, stars);
    layers_el(
        "onboarding-gargantua-backdrop",
        layers,
        t,
        font_size,
        line_h,
        width,
        height,
    )
    .absolute(0.0, 0.0)
}

/// Standalone fixed-grid block (v1 `Gargantua`).
#[expect(
    dead_code,
    reason = "update/network-intro banner host surfaces owed in rune; artwork ported"
)]
pub(crate) fn block_el(key: &str, t: Tokens, phase: f32) -> El {
    let (cols, rows, font_size, line_h) = (96_usize, 26_usize, 11.0_f32, 12.8_f32);
    let layers = render_fixed(cols, rows, phase, Stars::Show);
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let width = (cols as f32 * font_size * 0.62).ceil() + 8.0;
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let height = (rows as f32 * line_h).ceil() + 4.0;
    layers_el(key, layers, t, font_size, line_h, width, height)
}

/// Banner artwork (v1 `GargantuaBanner`): void fill +
/// breathing ASCII, clipped by the caller's radius.
#[expect(
    dead_code,
    reason = "update/network-intro banner host surfaces owed in rune; artwork ported"
)]
pub(crate) fn banner_el(
    key: &str,
    t: Tokens,
    width: f32,
    height: f32,
    kind: BannerKind,
    elapsed: f32,
    phase: f32,
) -> El {
    let (font_size, line_h) = match kind {
        BannerKind::Compact => (7.5, 8.6),
        BannerKind::Regular => (8.0, 9.2),
    };
    let cell_w = font_size * MONO_ADVANCE;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "banner dimensions are positive and bounded"
    )]
    let cols = ((width / cell_w).ceil() as usize + 2).clamp(24, 140);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "banner dimensions are positive and bounded"
    )]
    let rows = ((height / line_h).ceil() as usize + 1).clamp(8, 32);
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let (grid_w, grid_h) = (cols as f32 * cell_w, rows as f32 * line_h);
    let layers = render_camera(
        cols,
        rows,
        grid_w / grid_h,
        sample_banner(elapsed, kind),
        phase,
        Stars::Show,
    );
    let inner = layers_el(
        key,
        layers,
        t,
        font_size,
        line_h,
        grid_w.ceil() + 4.0,
        grid_h.ceil() + 2.0,
    )
    .absolute(
        ((width - grid_w) / 2.0).round(),
        ((height - grid_h) / 2.0).round(),
    );
    col().size(width, height).fill(void_bg(t)).child(inner)
}

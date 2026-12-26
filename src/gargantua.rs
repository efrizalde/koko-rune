//! Gargantua ASCII engine + paint (v1 `onboarding/
//! gargantuaEngine.ts` + `Gargantua.tsx` at `04b022b`):
//! the Interstellar black-hole backdrop shared by the
//! onboarding hero (4-angle B-roll) and the agents
//! Orbital Capture core, the fixed-grid block, and the
//! compact banner the update surface + network intro
//! paint instead of the deleted release artwork.
//! Every frame buckets glyphs into 4 NBSP-aligned
//! monospace layers, one per luminance tier. Pure math
//! ported 1:1; the seeded hero snap is the reduced-
//! motion still (elapsed 0, phase 0, B-roll shot 0).

use rune::Color;

use crate::{Tokens, hue};

pub(crate) const RAMP: &[u8] = b" .:-=+*#%@";
pub(crate) const TICK_MS: f32 = 80.0;
pub(crate) const PHASE_STEP: f32 = 0.24;
/// Monospace advance ratio for Geist Mono (v1 tuned).
pub(crate) const MONO_ADVANCE: f32 = 0.602;
const NBSP: char = '\u{a0}';
const RS: f32 = 0.345;

/// 4 luminance tiers, faint dust to photon-ring core.
pub(crate) fn palette(t: Tokens) -> [Color; 4] {
    if t.dark {
        [
            hue(0x003C_403A),
            hue(0x0086_9472),
            hue(0x00D8_F795),
            hue(0x00FF_FDF5),
        ]
    } else {
        [
            // Light tiers fitted -2G/+3B against the
            // 6b5042c onboarding-light ref ink mean
            // (ours ran greener and less blue).
            hue(0x00BD_BAB7),
            hue(0x0074_7C69),
            hue(0x0052_6B2B),
            hue(0x0014_1414),
        ]
    }
}

/// Banner void behind the ASCII (v1 `gargantuaVoidBg`).
#[expect(
    dead_code,
    reason = "banner host surfaces owed in rune; artwork ported"
)]
pub(crate) fn void_bg(t: Tokens) -> Color {
    if t.dark {
        hue(0x000B_0B0C)
    } else {
        hue(0x00EF_EAD8)
    }
}

/// Banner rim (v1 `gargantuaRimColor`, 8% ink).
#[expect(
    dead_code,
    reason = "banner host surfaces owed in rune; artwork ported"
)]
pub(crate) fn rim_color(t: Tokens) -> Color {
    if t.dark {
        Color::WHITE.alpha(0.08)
    } else {
        hue(0x0014_1414).alpha(0.08)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Camera {
    pub center_x: f32,
    pub center_y: f32,
    pub zoom: f32,
    pub tilt_rad: f32,
    pub inclination: f32,
    pub disk_span: f32,
    pub disk_thick: f32,
    pub exposure: f32,
    pub swirl_morph: f32,
}

#[expect(
    clippy::too_many_arguments,
    reason = "camera shot table mirrors v1 Camera fields"
)]
const fn cam(
    center_x: f32,
    center_y: f32,
    zoom: f32,
    tilt_deg: f32,
    inclination: f32,
    disk_span: f32,
    disk_thick: f32,
    exposure: f32,
) -> Camera {
    Camera {
        center_x,
        center_y,
        zoom,
        tilt_rad: tilt_deg * std::f32::consts::PI / 180.0,
        inclination,
        disk_span,
        disk_thick,
        exposure,
        swirl_morph: 0.0,
    }
}

/// 4 B-roll angles (v1 `BROLL_SHOTS`): start, end.
const SHOTS: [(Camera, Camera); 4] = [
    (
        cam(-0.05, -0.14, 1.32, 10.0, 0.08, 1.75, 1.08, 1.0),
        cam(0.04, -0.10, 1.44, 6.0, 0.14, 1.75, 1.08, 1.0),
    ),
    (
        cam(0.56, -0.04, 1.88, -9.0, 0.03, 1.85, 1.15, 1.02),
        cam(0.42, -0.10, 1.74, -6.0, 0.08, 1.85, 1.15, 1.02),
    ),
    (
        cam(-0.02, -0.16, 1.10, 15.0, 0.36, 1.65, 1.0, 0.98),
        cam(0.03, -0.12, 1.22, 11.0, 0.28, 1.65, 1.0, 0.98),
    ),
    (
        cam(-0.32, 0.14, 1.52, -12.0, -0.24, 1.75, 1.05, 0.98),
        cam(-0.16, 0.04, 1.40, -8.0, -0.15, 1.75, 1.05, 0.98),
    ),
];
const HOLD_SEC: f32 = 5.5;
const SWEEP_SEC: f32 = 1.8;
const STRIDE_SEC: f32 = HOLD_SEC + SWEEP_SEC;
pub(crate) const LOOP_SEC: f32 = STRIDE_SEC * 4.0;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
fn ease_in_cubic(t: f32) -> f32 {
    t * t * t
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
fn ease_out_back(t: f32, overshoot: f32) -> f32 {
    let c3 = overshoot + 1.0;
    let x = t - 1.0;
    1.0 + c3 * x * x * x + overshoot * x * x
}

fn lerp_camera(a: Camera, b: Camera, t: f32) -> Camera {
    Camera {
        center_x: lerp(a.center_x, b.center_x, t),
        center_y: lerp(a.center_y, b.center_y, t),
        zoom: lerp(a.zoom, b.zoom, t),
        tilt_rad: lerp(a.tilt_rad, b.tilt_rad, t),
        inclination: lerp(a.inclination, b.inclination, t),
        disk_span: lerp(a.disk_span, b.disk_span, t),
        disk_thick: lerp(a.disk_thick, b.disk_thick, t),
        exposure: lerp(a.exposure, b.exposure, t),
        swirl_morph: lerp(a.swirl_morph, b.swirl_morph, t),
    }
}

/// Continuous 4-shot B-roll camera at `elapsed` seconds.
#[expect(
    clippy::cast_precision_loss,
    reason = "grid and shot indices are small"
)]
pub(crate) fn sample_broll(elapsed: f32) -> Camera {
    let safe = if elapsed.is_finite() { elapsed } else { 0.0 };
    let wrapped = ((safe % LOOP_SEC) + LOOP_SEC) % LOOP_SEC;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "wrapped is in [0, LOOP_SEC), index in 0..4"
    )]
    let idx = (wrapped / STRIDE_SEC) as usize % SHOTS.len();
    let local = wrapped - idx as f32 * STRIDE_SEC;
    let (start, end) = SHOTS[idx];
    if local <= HOLD_SEC {
        return lerp_camera(start, end, (local / HOLD_SEC).clamp(0.0, 1.0));
    }
    let next = SHOTS[(idx + 1) % SHOTS.len()].0;
    let sweep = ease_in_out_cubic(((local - HOLD_SEC) / SWEEP_SEC).clamp(0.0, 1.0));
    lerp_camera(end, next, sweep)
}

/// Banner size class (v1 `compact` flag).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
pub(crate) enum BannerKind {
    Compact,
    Regular,
}

/// Calm ~18s breathing camera for banners.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
pub(crate) fn sample_banner(elapsed: f32, kind: BannerKind) -> Camera {
    let safe = if elapsed.is_finite() { elapsed } else { 0.0 };
    let w1 = (safe * 0.34).sin();
    let w2 = (safe * 0.22).cos();
    let (zoom, span) = match kind {
        BannerKind::Compact => (1.24, 1.75),
        BannerKind::Regular => (1.38, 2.05),
    };
    cam(
        w1 * 0.035,
        0.03 + w2 * 0.02,
        zoom + w1 * 0.035,
        7.0 + w2 * 2.2,
        0.08 + w1 * 0.04,
        span,
        1.12,
        1.02,
    )
}

/// Two-beat gravitational whip-collapse (hero <-> agents).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
pub(crate) fn sample_morph(from: Camera, to: Camera, raw_t: f32) -> Camera {
    let t = raw_t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    let knot_zoom = from.zoom.min(to.zoom) * 0.66;
    let peak = to.exposure.max(1.48);
    if t <= 0.46 {
        let k = t / 0.46;
        let center = ease_out_cubic(k);
        let collapse = ease_in_cubic(k * 0.72 + k.min(1.0) * 0.28);
        let swirl = ((std::f32::consts::PI / 2.0) * (t / 0.44).clamp(0.0, 1.0)).sin();
        let shape = ease_in_out_cubic(k * 0.65);
        return Camera {
            center_x: lerp(from.center_x, to.center_x, center),
            center_y: lerp(from.center_y, to.center_y, center),
            zoom: lerp(from.zoom, knot_zoom, collapse),
            tilt_rad: lerp(from.tilt_rad, to.tilt_rad, shape),
            inclination: lerp(from.inclination, to.inclination, shape),
            disk_span: lerp(from.disk_span, to.disk_span, shape),
            disk_thick: lerp(from.disk_thick, to.disk_thick, shape),
            exposure: lerp(from.exposure, peak, swirl),
            swirl_morph: swirl.clamp(0.0, 1.0),
        };
    }
    let k = (t - 0.46) / 0.54;
    let unwind = (1.0 - k / 0.78).max(0.0);
    let shape = ease_in_out_cubic(0.32 + k * 0.68);
    Camera {
        center_x: to.center_x,
        center_y: to.center_y,
        zoom: lerp(knot_zoom, to.zoom, ease_out_back(k, 1.45)),
        tilt_rad: lerp(from.tilt_rad, to.tilt_rad, shape),
        inclination: lerp(from.inclination, to.inclination, shape),
        disk_span: lerp(from.disk_span, to.disk_span, shape),
        disk_thick: lerp(from.disk_thick, to.disk_thick, shape),
        exposure: lerp(peak, to.exposure, ease_out_cubic((k / 0.7).clamp(0.0, 1.0))),
        swirl_morph: unwind * unwind * unwind,
    }
}

/// Whether the sparse star field paints (hero/banners).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stars {
    Show,
    Hide,
}

fn star_value(c: usize, r: usize, modulus: u32) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "cell indices are grid-bounded"
    )]
    let hash =
        ((c as u32).wrapping_mul(73_856_093) ^ (r as u32).wrapping_mul(19_349_663) ^ 4219) & 0xffff;
    if hash.is_multiple_of(modulus) {
        if modulus == 211 {
            if hash.is_multiple_of(5) { 0.16 } else { 0.115 }
        } else if hash.is_multiple_of(3) {
            0.15
        } else {
            0.11
        }
    } else {
        0.0
    }
}

/// Bucket one cell value into the 4 layers (v1 tiers).
fn push_cell(layers: &mut [String; 4], val: f32) {
    if val < 0.085 {
        for layer in layers.iter_mut() {
            layer.push(NBSP);
        }
        return;
    }
    let capped = val.min(1.0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "capped value maps into the 10-glyph ramp"
    )]
    let gi = ((capped * 9.0 + 0.35) as usize).min(9);
    let ch = char::from(RAMP[gi]);
    if ch == ' ' {
        for layer in layers.iter_mut() {
            layer.push(NBSP);
        }
        return;
    }
    let tier = if val >= 0.76 {
        3
    } else if val >= 0.46 {
        2
    } else if val >= 0.22 {
        1
    } else {
        0
    };
    for (i, layer) in layers.iter_mut().enumerate() {
        layer.push(if i == tier { ch } else { NBSP });
    }
}

/// One dynamic camera frame: 4 aligned layers.
#[expect(
    clippy::cast_precision_loss,
    reason = "grid and shot indices are small"
)]
pub(crate) fn render_camera(
    cols: usize,
    rows: usize,
    aspect: f32,
    camera: Camera,
    phase: f32,
    stars: Stars,
) -> [String; 4] {
    let mut layers = [String::new(), String::new(), String::new(), String::new()];
    let inv_zoom = 1.0 / camera.zoom.max(0.05);
    let (ct, st) = (camera.tilt_rad.cos(), camera.tilt_rad.sin());
    let inc = camera.inclination;
    let abs_inc = inc.abs();
    let disk_span = camera.disk_span.max(0.8);
    let inv_span = 1.0 / disk_span;
    let thick_mul = camera.disk_thick.max(0.4);
    let exposure = camera.exposure.max(0.2);
    let swirl = camera.swirl_morph.clamp(0.0, 1.0);
    let has_swirl = swirl > 0.002;
    let inclined = abs_inc > 0.08;
    let plane_blend = if inclined {
        ((abs_inc - 0.08) / 0.28).clamp(0.0, 1.0) * 0.65
    } else {
        0.0
    };
    let inv_plane_y = 1.0 / (abs_inc * 0.92 + 0.14).max(0.16);
    let top_bias = (1.0 + inc * 0.72).clamp(0.58, 1.38);
    let bot_bias = (1.0 - inc * 0.85).clamp(0.56, 1.36);
    let max_r2 = (disk_span + 0.55).powi(2);
    let (p24, p39, p16, p18, p45) = (
        phase * 2.4,
        phase * 3.9,
        phase * 1.6,
        phase * 1.8,
        phase * 4.5,
    );
    let pinch = 1.0 + 0.35 * swirl;
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let (cols_f, rows_f) = (cols as f32, rows as f32);
    for r in 0..rows {
        if r > 0 {
            for layer in layers.iter_mut() {
                layer.push('\n');
            }
        }
        let sy = ((r as f32 + 0.5) / rows_f - 0.5) * 2.0;
        for c in 0..cols {
            let sx = ((c as f32 + 0.5) / cols_f - 0.5) * 2.0 * aspect;
            let dx = (sx - camera.center_x) * inv_zoom;
            let dy = (sy - camera.center_y) * inv_zoom;
            let r2 = dx * dx + dy * dy;
            let star = if stars == Stars::Show {
                star_value(c, r, 211)
            } else {
                0.0
            };
            if r2 > max_r2 {
                push_cell(&mut layers, star);
                continue;
            }
            let (mut u, mut v) = (dx * ct + dy * st, -dx * st + dy * ct);
            let mut rad = r2.sqrt();
            let mut ang = v.atan2(u);
            let mut vortex = 0.0;
            if has_swirl {
                let twist = swirl * (4.6 / (rad + 0.34)) + swirl * 1.4;
                let (tw_c, tw_s) = (twist.cos(), twist.sin());
                let (su, sv) = ((u * tw_c - v * tw_s) * pinch, (u * tw_s + v * tw_c) * pinch);
                u = su;
                v = sv;
                rad *= pinch;
                ang = v.atan2(u);
                let ring = (rad - (0.38 + 0.14 * (1.0 - swirl))) / 0.14;
                let arm = 0.65 + 0.35 * (ang * 3.0 - rad * 9.0 + p45).sin();
                vortex = swirl * 1.05 * (-ring * ring).exp() * arm;
            }
            let abs_u = u.abs();
            let u_norm = abs_u * inv_span;
            let u2 = u * u;
            let v_front = v - (0.04 + inc * 0.42 * 0.16) * (-u2 * 2.78).exp();
            let thick = (0.044 + 0.036 * abs_u.min(1.4)) * thick_mul;
            let vd = v_front / thick;
            let radial_env = (-u_norm * u_norm * (0.72 + 0.46 * u_norm)).exp();
            let isco_d = (abs_u - 0.42) * 5.5556;
            let isco = 1.0 + 0.38 * (-isco_d * isco_d).exp();
            let doppler = 1.0 + 0.46 * (-u * 1.1765).clamp(-0.48, 1.0);
            let mut fb = (-vd * vd).exp() * radial_env * isco * doppler * 1.14;
            if inclined {
                let py = v * inv_plane_y * inv_span;
                let er = (u_norm * u_norm + py * py).sqrt();
                let ring_d = (er - 0.62) / 0.28;
                let disk = (-ring_d * ring_d).exp()
                    * if er > 0.22 { 1.0 } else { er * 4.5 }
                    * doppler
                    * plane_blend;
                if disk > fb {
                    fb = disk;
                }
            }
            let front = if fb > 0.03 {
                let s1 = 0.74 + 0.26 * (u * 8.5 - p24 + 1.8 * (v_front * 14.0).sin()).sin();
                let s2 = 0.84 + 0.16 * (u * 15.5 - p39 + abs_u * 3.2).cos();
                fb * s1 * s2
            } else {
                0.0
            };
            let mut val = if rad < RS {
                front * 0.96 + vortex * 0.55
            } else {
                let p_delta = (rad - (RS + 0.022)) / 0.033;
                let pb = (-p_delta * p_delta).exp();
                let v_rad = (rad - 0.56) * 3.125;
                let v_y = v * 2.857;
                let mut back = (-v_rad * v_rad).exp() * (-v_y * v_y).exp() * 0.24;
                if pb > 0.02 {
                    back = back.max(pb * (0.88 + 0.12 * (ang * 3.0 + p16).sin()));
                }
                if v < 0.12 {
                    let r_top = ((u * 0.9).powi(2) + ((v + 0.045) * 1.02).powi(2)).sqrt();
                    let arch_w = 0.118 * (1.0 + 0.25 * (-u2 * 3.333).exp());
                    let t_delta = (r_top - 0.47) / arch_w;
                    let tb = (-t_delta * t_delta).exp() * 0.96 * top_bias;
                    if tb > 0.02 {
                        back =
                            back.max(tb * (0.78 + 0.22 * (ang * 5.0 + r_top * 13.0 + p18).sin()));
                    }
                }
                if v > -0.06 {
                    let r_bot = ((u * 0.94).powi(2) + ((v - 0.035) * 1.12).powi(2)).sqrt();
                    let b_delta = (r_bot - 0.43) * 12.5;
                    let bb = (-b_delta * b_delta).exp() * 0.7 * bot_bias;
                    if bb > 0.02 {
                        back =
                            back.max(bb * (0.78 + 0.22 * (ang * 4.0 - r_bot * 11.0 + p16).cos()));
                    }
                }
                back *= 0.78 + 0.28 * (-u * 1.111).clamp(-0.4, 1.0);
                front.max(back) + 0.16 * front.min(back) + vortex
            };
            val *= exposure;
            if val < 0.06 && stars == Stars::Show && rad > 0.78 && star > 0.0 {
                val = star;
            }
            push_cell(&mut layers, val);
        }
    }
    layers
}

/// Fixed-grid frame (v1 LUT renderer, tilt 6°).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Gargantua banner/morph host surfaces owed in rune; engine ported and tested"
    )
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "grid and shot indices are small"
)]
pub(crate) fn render_fixed(cols: usize, rows: usize, phase: f32, stars: Stars) -> [String; 4] {
    let mut layers = [String::new(), String::new(), String::new(), String::new()];
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let aspect = cols as f32 / (rows as f32 * 2.04);
    let tilt = 6.0_f32.to_radians();
    let (ct, st) = (tilt.cos(), tilt.sin());
    let (p24, p39, p16, p18) = (phase * 2.4, phase * 3.9, phase * 1.6, phase * 1.8);
    #[expect(clippy::cast_precision_loss, reason = "grid dimensions are small")]
    let (cols_f, rows_f) = (cols as f32, rows as f32);
    for r in 0..rows {
        if r > 0 {
            for layer in layers.iter_mut() {
                layer.push('\n');
            }
        }
        let ny = ((r as f32 + 0.5) / rows_f - 0.5) * 2.0;
        for c in 0..cols {
            let nx = ((c as f32 + 0.5) / cols_f - 0.5) * 2.0 * aspect;
            let u = nx * ct + ny * st;
            let v = -nx * st + ny * ct;
            let rad = u.hypot(v);
            let ang = v.atan2(u);
            let abs_u = u.abs();
            let doppler = 1.0 + 0.46 * (-u / 0.85).clamp(-0.48, 1.0);
            let v_front = v - 0.04 * (-(u * u) / 0.36).exp();
            let thick = 0.044 + 0.036 * abs_u.min(1.4);
            let radial_env = (-(abs_u / 1.62).powf(2.35)).exp();
            let isco = 1.0 + 0.38 * (-((abs_u - 0.42) / 0.18).powi(2)).exp();
            let fb = (-(v_front / thick).powi(2)).exp() * radial_env * isco * doppler * 1.14;
            let front = if fb > 0.03 {
                let s1 = 0.74 + 0.26 * (u * 8.5 - p24 + 1.8 * (v_front * 14.0).sin()).sin();
                let s2 = 0.84 + 0.16 * (u * 15.5 - p39 + abs_u * 3.2).cos();
                fb * s1 * s2
            } else {
                0.0
            };
            let mut val = if rad < RS {
                front * 0.96
            } else {
                let pb = (-((rad - (RS + 0.022)) / 0.033).powi(2)).exp();
                let mut back =
                    (-((rad - 0.56) / 0.32).powi(2)).exp() * (-(v / 0.35).powi(2)).exp() * 0.24;
                if pb > 0.02 {
                    back = back.max(pb * (0.88 + 0.12 * (ang * 3.0 + p16).sin()));
                }
                if v < 0.1 {
                    let r_top = (u * 0.9).hypot((v + 0.045) * 1.02);
                    let arch_w = 0.118 * (1.0 + 0.25 * (-(u * u) / 0.3).exp());
                    let tb = (-((r_top - 0.47) / arch_w).powi(2)).exp() * 0.96;
                    if tb > 0.02 {
                        back =
                            back.max(tb * (0.78 + 0.22 * (ang * 5.0 + r_top * 13.0 + p18).sin()));
                    }
                }
                if v > -0.05 {
                    let r_bot = (u * 0.94).hypot((v - 0.035) * 1.12);
                    let bb = (-((r_bot - 0.43) / 0.08).powi(2)).exp() * 0.7;
                    if bb > 0.02 {
                        back =
                            back.max(bb * (0.78 + 0.22 * (ang * 4.0 - r_bot * 11.0 + p16).cos()));
                    }
                }
                back *= 0.78 + 0.28 * (-u / 0.9).clamp(-0.4, 1.0);
                front.max(back) + 0.16 * front.min(back)
            };
            if val < 0.06 && stars == Stars::Show && rad > 0.82 {
                let star = star_value(c, r, 137);
                if star > 0.0 {
                    val = star;
                }
            }
            push_cell(&mut layers, val);
        }
    }
    layers
}

const STREAM: [char; 5] = ['·', ':', '-', '=', '+'];

/// Stepped ASCII stream glyphs along an orbital tether.
pub(crate) fn tether_glyphs(tick: usize, count: usize) -> Vec<char> {
    (0..count)
        .map(|i| STREAM[(i + tick) % STREAM.len()])
        .collect()
}

/// Paint 4 layers as stacked mono text at (x, y).
#[cfg(test)]
mod tests {
    use super::*;

    fn shape(layers: &[String; 4], cols: usize, rows: usize) {
        for layer in layers {
            let lines: Vec<&str> = layer.split('\n').collect();
            assert_eq!(lines.len(), rows);
            for line in lines {
                assert_eq!(line.chars().count(), cols);
            }
        }
        // No two tiers light the same cell.
        let grids: Vec<Vec<char>> = layers
            .iter()
            .map(|layer| layer.chars().filter(|ch| *ch != '\n').collect())
            .collect();
        for i in 0..cols * rows {
            let lit = grids.iter().filter(|grid| grid[i] != NBSP).count();
            assert!(lit <= 1);
        }
    }

    #[test]
    fn fixed_layers_align_and_light() {
        let layers = render_fixed(60, 18, 0.0, Stars::Show);
        shape(&layers, 60, 18);
        let lit = layers
            .iter()
            .flat_map(|layer| layer.chars())
            .filter(|ch| *ch != NBSP && *ch != '\n')
            .count();
        assert!(lit > 120);
        assert_ne!(
            render_fixed(60, 18, 0.0, Stars::Show),
            render_fixed(60, 18, 1.2, Stars::Show)
        );
    }

    #[test]
    fn camera_layers_align() {
        let layers = render_camera(184, 60, 1.55, sample_broll(0.0), 0.0, Stars::Show);
        shape(&layers, 184, 60);
    }

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test step index is small")]
    fn broll_loops_and_stays_bounded() {
        let first = sample_broll(0.0);
        let wrapped = sample_broll(LOOP_SEC);
        assert!((wrapped.center_x - first.center_x).abs() < 0.00001);
        assert!((wrapped.zoom - first.zoom).abs() < 0.00001);
        for step in 0..120 {
            let camera = sample_broll(step as f32 * 0.37);
            assert!(camera.center_x.is_finite() && camera.center_y.is_finite());
            assert!(camera.zoom > 0.8);
            assert_eq!(camera.swirl_morph, 0.0);
        }
    }

    #[test]
    fn morph_endpoints_and_peak() {
        let from = sample_broll(0.0);
        let to = crate::gargantua_paint::agents_camera(1280.0, 820.0);
        assert_eq!(sample_morph(from, to, 0.0), from);
        assert_eq!(sample_morph(from, to, 1.0), to);
        let mid = sample_morph(from, to, 0.44);
        assert!(mid.swirl_morph > 0.95);
        assert!(mid.exposure > 1.4);
        assert!(sample_morph(from, to, 0.46).zoom < to.zoom);
        assert!(sample_morph(from, to, 0.8).zoom > to.zoom);
    }

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test step index is small")]
    fn banner_camera_calm() {
        for step in 0..60 {
            let camera = sample_banner(step as f32 * 0.5, BannerKind::Regular);
            assert!(camera.center_x.abs() <= 0.04);
            assert!((0.009..=0.051).contains(&camera.center_y));
            assert_eq!(camera.swirl_morph, 0.0);
        }
        let dialog = sample_banner(0.0, BannerKind::Regular);
        let compact = sample_banner(0.0, BannerKind::Compact);
        assert!(dialog.zoom > compact.zoom);
        assert!(dialog.disk_span > compact.disk_span);
    }

    #[test]
    fn tether_steps() {
        assert_eq!(tether_glyphs(0, 4), vec!['·', ':', '-', '=']);
        assert_eq!(tether_glyphs(1, 4), vec![':', '-', '=', '+']);
    }
}

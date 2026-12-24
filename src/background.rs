//! Window backdrops (v1 `background/model.ts` +
//! `background/liveEngine.ts` at `8b581ff`): per-variant
//! config persisted in `theme-studio.json` `backgrounds`,
//! gradient/live presets verbatim, tolerant normalization,
//! and the 64x36 live/gradient frame math. Rendering paints
//! the frame as a coarse cell grid under a readability
//! scrim (Rune has no canvas image layer at the pin);
//! image backdrops keep model/import/quota and paint their
//! extracted dominant tint until an image layer exists.

use serde_json::{Value, json};

use crate::theme::{self, Variant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    None,
    Gradient,
    Image,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Sidebar,
    Window,
    Draft,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub kind: Kind,
    pub scope: Scope,
    pub opacity: u32,
    pub scrim: u32,
    pub blur: u32,
    pub gradient_id: String,
    pub gradient_label: String,
    pub angle: u32,
    pub stops: Vec<u32>,
    pub image_path: Option<String>,
    pub image_label: String,
    pub image_fit: String,
    pub live_preset: String,
    pub live_speed: u32,
    pub live_intensity: u32,
    pub live_reactive: bool,
    pub live_pause_unfocused: bool,
}

/// Gradient presets per variant (v1 `GRADIENT_PRESETS`).
pub fn gradient_presets(variant: Variant) -> [(&'static str, &'static str, u32, [u32; 3]); 4] {
    if variant.is_dark() {
        [
            (
                "koko-lime-glow",
                "Koko Lime Glow",
                135,
                [0x10_140D, 0x1F_2B15, 0x36_4A1C],
            ),
            (
                "obsidian-mist",
                "Obsidian Mist",
                150,
                [0x0E_1116, 0x18_1C24, 0x26_2D3D],
            ),
            (
                "forest-night",
                "Forest Night",
                140,
                [0x0E_1612, 0x17_2920, 0x23_4232],
            ),
            (
                "dusk-ember",
                "Dusk Ember",
                130,
                [0x18_1214, 0x2B_1C20, 0x4A_2E22],
            ),
        ]
    } else {
        [
            (
                "koko-lime-glow",
                "Koko Lime Mist",
                135,
                [0xF6_F8F1, 0xE8_F0D8, 0xD8_E8B9],
            ),
            (
                "bone-horizon",
                "Bone Horizon",
                145,
                [0xF8_F7F3, 0xEC_EAE1, 0xDE_DCD0],
            ),
            (
                "morning-sage",
                "Morning Sage",
                140,
                [0xF3_F7F4, 0xE0_ECE4, 0xC9_DED2],
            ),
            (
                "paper-apricot",
                "Paper Apricot",
                130,
                [0xFA_F5F0, 0xF1_E4D6, 0xE6_CFBC],
            ),
        ]
    }
}

/// Live presets (v1 `LIVE_PRESETS` ids/names/descriptions).
pub static LIVE_PRESETS: &[(&str, &str, &str)] = &[
    (
        "lime-aurora",
        "Koko Lime Aurora",
        "Slow diagonal lime and sage bands.",
    ),
    (
        "carbon-mesh",
        "Theme Mesh",
        "Soft color orbs pulled from your theme.",
    ),
    (
        "liquid-ink",
        "Liquid Ink",
        "Gentle fluid folds tinted with accent.",
    ),
    (
        "deep-nebula",
        "Quiet Nebula",
        "Drifting mist with a soft glowing core.",
    ),
    ("warm-dusk", "Warm Horizon", "Low breathing horizon glow."),
    (
        "agent-pulse",
        "Living Workbench",
        "Calm at rest, drifts while agents run.",
    ),
];

impl Config {
    pub fn default_for(variant: Variant) -> Self {
        let preset = gradient_presets(variant)[0];
        Self {
            kind: Kind::None,
            scope: Scope::Window,
            opacity: 100,
            scrim: if variant.is_dark() { 68 } else { 74 },
            blur: 12,
            gradient_id: preset.0.to_owned(),
            gradient_label: preset.1.to_owned(),
            angle: preset.2,
            stops: preset.3.to_vec(),
            image_path: None,
            image_label: String::new(),
            image_fit: "cover".to_owned(),
            live_preset: "lime-aurora".to_owned(),
            live_speed: 100,
            live_intensity: 85,
            live_reactive: true,
            live_pause_unfocused: true,
        }
    }

    pub fn active(&self) -> bool {
        self.kind != Kind::None && (self.kind != Kind::Image || self.image_path.is_some())
    }

    /// Tolerant normalization (v1 `normalizeBackgroundConfig`).
    pub fn parse(value: &Value, variant: Variant) -> Self {
        let mut out = Self::default_for(variant);
        let Some(obj) = value.as_object() else {
            return out;
        };
        let clamp = |key: &str, lo: u32, hi: u32, fallback: u32| {
            obj.get(key)
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite())
                .map_or(fallback, |v| {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped to the u32 range first"
                    )]
                    let n = v.round().clamp(f64::from(lo), f64::from(hi)) as u32;
                    n
                })
        };
        out.kind = match obj.get("kind").and_then(Value::as_str) {
            Some("gradient") => Kind::Gradient,
            Some("image") => Kind::Image,
            Some("live") => Kind::Live,
            _ => Kind::None,
        };
        out.scope = match obj.get("scope").and_then(Value::as_str) {
            Some("sidebar") => Scope::Sidebar,
            Some("draft") => Scope::Draft,
            _ => Scope::Window,
        };
        out.opacity = clamp("opacity", 0, 100, out.opacity);
        out.scrim = clamp("scrimOpacity", 0, 95, out.scrim);
        out.blur = clamp("blur", 0, 40, out.blur);
        if let Some(grad) = obj.get("gradient").and_then(Value::as_object) {
            if let Some(id) = grad
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                out.gradient_id = id.trim().chars().take(48).collect();
            }
            if let Some(label) = grad
                .get("label")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                out.gradient_label = label.trim().chars().take(48).collect();
            }
            if let Some(angle) = grad
                .get("angle")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite())
            {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..=360 first"
                )]
                let n = angle.round().clamp(0.0, 360.0) as u32;
                out.angle = n;
            }
            if let Some(stops) = grad.get("stops").and_then(Value::as_array) {
                let parsed: Vec<u32> = stops
                    .iter()
                    .filter_map(|s| parse_hex(s.as_str()?))
                    .collect();
                if parsed.len() >= 2 {
                    out.stops = parsed.into_iter().take(3).collect();
                }
            }
        }
        if let Some(image) = obj.get("image").and_then(Value::as_object)
            && let Some(path) = image
                .get("path")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
        {
            out.image_path = Some(path.to_owned());
            out.image_label = image
                .get("label")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Custom image")
                .chars()
                .take(80)
                .collect();
            out.image_fit = match image.get("fit").and_then(Value::as_str) {
                Some(fit @ ("contain" | "fill")) => fit.to_owned(),
                _ => "cover".to_owned(),
            };
        }
        if out.kind == Kind::Image && out.image_path.is_none() {
            out.kind = Kind::None;
        }
        if let Some(live) = obj.get("live").and_then(Value::as_object) {
            if let Some(preset) = live.get("preset").and_then(Value::as_str)
                && LIVE_PRESETS.iter().any(|(id, _, _)| *id == preset)
            {
                out.live_preset = preset.to_owned();
            }
            let lclamp = |key: &str, lo: u32, hi: u32, fallback: u32| {
                live.get(key)
                    .and_then(Value::as_f64)
                    .filter(|v| v.is_finite())
                    .map_or(fallback, |v| {
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "clamped to the u32 range first"
                        )]
                        let n = v.round().clamp(f64::from(lo), f64::from(hi)) as u32;
                        n
                    })
            };
            out.live_speed = lclamp("speed", 25, 200, out.live_speed);
            out.live_intensity = lclamp("intensity", 10, 100, out.live_intensity);
            if let Some(v) = live.get("reactive").and_then(Value::as_bool) {
                out.live_reactive = v;
            }
            if let Some(v) = live.get("pauseWhenUnfocused").and_then(Value::as_bool) {
                out.live_pause_unfocused = v;
            }
        }
        out
    }

    pub fn to_json(&self) -> Value {
        let hex = |c: u32| format!("#{c:06x}");
        json!({
            "kind": match self.kind {
                Kind::None => "none",
                Kind::Gradient => "gradient",
                Kind::Image => "image",
                Kind::Live => "live",
            },
            "scope": match self.scope {
                Scope::Sidebar => "sidebar",
                Scope::Window => "window",
                Scope::Draft => "draft",
            },
            "opacity": self.opacity,
            "scrimOpacity": self.scrim,
            "blur": self.blur,
            "gradient": {
                "id": self.gradient_id,
                "label": self.gradient_label,
                "angle": self.angle,
                "stops": self.stops.iter().map(|c| hex(*c)).collect::<Vec<_>>(),
            },
            "image": self.image_path.as_ref().map(|path| json!({
                "path": path,
                "label": self.image_label,
                "fit": self.image_fit,
            })),
            "live": {
                "preset": self.live_preset,
                "speed": self.live_speed,
                "intensity": self.live_intensity,
                "reactive": self.live_reactive,
                "pauseWhenUnfocused": self.live_pause_unfocused,
            },
        })
    }
}

pub fn parse_hex(text: &str) -> Option<u32> {
    let body = text.trim().strip_prefix('#')?;
    if body.len() == 6 && body.chars().all(|c| c.is_ascii_hexdigit()) {
        u32::from_str_radix(body, 16).ok()
    } else {
        None
    }
}

/// Per-variant backdrop configs + persistence into the
/// `backgrounds` half of `theme-studio.json` (read-modify-
/// write preserving activeThemeIds and anything else).
#[derive(Debug, Clone)]
pub struct BackgroundState {
    pub dark: Config,
    pub light: Config,
    pub error: Option<String>,
}

impl Default for BackgroundState {
    fn default() -> Self {
        Self {
            dark: Config::default_for(Variant::Dark),
            light: Config::default_for(Variant::Light),
            error: None,
        }
    }
}

impl BackgroundState {
    pub fn get(&self, variant: Variant) -> &Config {
        if variant.is_dark() {
            &self.dark
        } else {
            &self.light
        }
    }

    pub fn get_mut(&mut self, variant: Variant) -> &mut Config {
        if variant.is_dark() {
            &mut self.dark
        } else {
            &mut self.light
        }
    }

    fn path() -> Option<std::path::PathBuf> {
        crate::bundle::data_dir()
            .parent()
            .map(|root| root.join("theme-studio.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            return Self::default();
        };
        let backgrounds = value.get("backgrounds");
        Self {
            dark: backgrounds.and_then(|b| b.get("dark")).map_or_else(
                || Config::default_for(Variant::Dark),
                |v| Config::parse(v, Variant::Dark),
            ),
            light: backgrounds.and_then(|b| b.get("light")).map_or_else(
                || Config::default_for(Variant::Light),
                |v| Config::parse(v, Variant::Light),
            ),
            error: None,
        }
    }

    pub fn save(&mut self) {
        self.error = self.save_inner().err();
    }

    fn save_inner(&self) -> Result<(), String> {
        let path = Self::path().ok_or_else(|| "no app data directory".to_owned())?;
        let root = path
            .parent()
            .ok_or_else(|| "no app data directory".to_owned())?;
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let mut value = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        value["version"] = json!(1);
        value["backgrounds"] = json!({
            "dark": self.dark.to_json(),
            "light": self.light.to_json(),
        });
        let tmp = root.join(format!(".theme-studio.json.tmp-{}", std::process::id()));
        let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
}

/// Image import limits (v1 `background/assets.ts`).
pub const IMAGE_MAX_BYTES: u64 = 25 * 1024 * 1024;
pub const IMAGE_QUOTA_BYTES: u64 = 100 * 1024 * 1024;

pub fn image_ext_ok(path: &std::path::Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "svg"
        )
    })
}

/// Copies an image into this app's `backgrounds/` storage
/// under the per-file and quota limits; returns the stored
/// path + label.
pub fn import_image(source: &std::path::Path) -> Result<(String, String), String> {
    if !image_ext_ok(source) {
        return Err("Choose a PNG, JPG, WebP, BMP, or SVG image.".to_owned());
    }
    let meta = std::fs::metadata(source).map_err(|e| e.to_string())?;
    if meta.len() > IMAGE_MAX_BYTES {
        return Err("That image is over the 25 MB background limit.".to_owned());
    }
    let root = crate::bundle::data_dir()
        .parent()
        .ok_or_else(|| "no app data directory".to_owned())?
        .join("backgrounds");
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let used: u64 = std::fs::read_dir(&root)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| e.metadata().ok())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0);
    if used + meta.len() > IMAGE_QUOTA_BYTES {
        return Err("Saved backgrounds are over the 100 MB quota. Delete one first.".to_owned());
    }
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("background.png")
        .to_owned();
    let mut dest = root.join(&name);
    let mut n = 1_u32;
    while dest.exists() {
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("background");
        let ext = source.extension().and_then(|e| e.to_str()).unwrap_or("png");
        dest = root.join(format!("{stem}-{n}.{ext}"));
        n += 1;
    }
    std::fs::copy(source, &dest).map_err(|e| e.to_string())?;
    Ok((dest.to_string_lossy().into_owned(), name))
}

/// Saved background images in storage (path, label).
pub fn saved_images() -> Vec<(String, String)> {
    let Some(root) = crate::bundle::data_dir()
        .parent()
        .map(|root| root.join("backgrounds"))
    else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = std::fs::read_dir(root)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| image_ext_ok(p))
                .map(|p| {
                    (
                        p.to_string_lossy().into_owned(),
                        p.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Custom image")
                            .to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

const BAYER: [[f32; 2]; 2] = [[-0.75, 0.25], [0.75, -0.25]];

fn channels(rgb: u32) -> [f32; 3] {
    let byte = |shift: u32| f32::from(u8::try_from((rgb >> shift) & 0xFF).unwrap_or(0));
    [byte(16), byte(8), byte(0)]
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "channels rounded and clamped to 0..=255 first"
)]
fn pack(ch: [f32; 3], dither: f32) -> u32 {
    let one = |v: f32| (v + dither).round().clamp(0.0, 255.0) as u32;
    (one(ch[0]) << 16) | (one(ch[1]) << 8) | one(ch[2])
}

fn add(base: &mut [f32; 3], tint: u32, weight: f32) {
    let tint = channels(tint);
    let w = weight.clamp(0.0, 1.0);
    for i in 0..3 {
        base[i] += (tint[i] - base[i]) * w;
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One backdrop frame as `width*height` packed RGB cells:
/// gradient (v1 `renderGradientFrame`) or live preset (v1
/// `renderLiveFrame`, same math, RGB instead of BGRA).
/// Image kind returns the surface tint frame.
#[expect(
    clippy::too_many_arguments,
    clippy::cast_precision_loss,
    reason = "frame geometry/config values are tiny (64x36 grid, percents)"
)]
pub fn frame(
    config: &Config,
    variant: Variant,
    surface: u32,
    accent: u32,
    skill: u32,
    time_sec: f32,
    agent_energy: f32,
    width: usize,
    height: usize,
) -> Vec<u32> {
    let dark = variant.is_dark();
    let inv_w = if width > 1 {
        1.0 / (width - 1) as f32
    } else {
        1.0
    };
    let inv_h = if height > 1 {
        1.0 / (height - 1) as f32
    } else {
        1.0
    };
    let mut out = Vec::with_capacity(width * height);
    if config.kind == Kind::Gradient {
        let stops = &config.stops;
        let rad = (config.angle as f32).to_radians();
        let (dx, dy) = (rad.sin(), -rad.cos());
        let span = (dx.abs() + dy.abs()).max(f32::EPSILON);
        for y in 0..height {
            for x in 0..width {
                let px = x as f32 * inv_w - 0.5;
                let py = y as f32 * inv_h - 0.5;
                let t = ((px * dx + py * dy) / span + 0.5).clamp(0.0, 1.0);
                let rgb = if stops.len() >= 3 {
                    if t <= 0.5 {
                        theme::mix(stops[0], stops[1], t * 2.0)
                    } else {
                        theme::mix(stops[1], stops[2], (t - 0.5) * 2.0)
                    }
                } else {
                    theme::mix(stops[0], stops[1], t)
                };
                out.push(pack(channels(rgb), BAYER[y & 1][x & 1]));
            }
        }
        return out;
    }
    // Live (and image fallback tint).
    let t = time_sec * (config.live_speed as f32 / 100.0);
    let energy = agent_energy.clamp(0.0, 1.0);
    let intensity = (config.live_intensity as f32 / 100.0 * (1.0 + energy * 0.35)).clamp(0.0, 1.0);
    let lifted = theme::mix(surface, accent, if dark { 0.16 } else { 0.12 });
    let deep_sage = if dark { 0x23_3815 } else { 0xCD_DFB2 };
    let lime_core = if dark { 0xD8_F795 } else { 0x65_8F24 };
    let nebula_blue = if dark { 0x26_445F } else { 0xC5_D7EC };
    let nebula_teal = if dark { 0x24_584C } else { 0xC0_DFD6 };
    let dusk_rose = if dark { 0x5A_3228 } else { 0xEB_D0C0 };
    let dusk_gold = if dark { 0xB6_8A4C } else { 0xDE_C089 };
    let blobs = [
        (
            0.25 + 0.22 * (t * 0.42).sin(),
            0.32 + 0.20 * (t * 0.35).cos(),
        ),
        (
            0.75 + 0.18 * (t * 0.31).cos(),
            0.28 + 0.22 * (t * 0.47).sin(),
        ),
        (
            0.62 + 0.24 * (t * 0.27 + 1.4).sin(),
            0.78 + 0.14 * (t * 0.39 + 0.8).cos(),
        ),
        (
            0.20 + 0.18 * (t * 0.51 + 2.1).cos(),
            0.72 + 0.18 * (t * 0.33 + 1.9).sin(),
        ),
    ];
    for y in 0..height {
        let ny = y as f32 * inv_h;
        for x in 0..width {
            let nx = x as f32 * inv_w;
            let mut c = channels(surface);
            match config.live_preset.as_str() {
                "carbon-mesh" => {
                    let weights = [(4.5, 3.8), (4.2, 4.2), (3.6, 4.6), (5.0, 3.8)];
                    let tints = [accent, skill, lifted, theme::mix(accent, skill, 0.5)];
                    let strengths = [
                        if dark { 0.30 } else { 0.24 },
                        if dark { 0.28 } else { 0.20 },
                        if dark { 0.45 } else { 0.35 },
                        if dark { 0.22 } else { 0.16 },
                    ];
                    for i in 0..4 {
                        let (bx, by) = blobs[i];
                        let d = (-(((nx - bx) * (nx - bx)) * weights[i].0
                            + ((ny - by) * (ny - by)) * weights[i].1))
                            .exp();
                        add(&mut c, tints[i], d * strengths[i] * intensity);
                    }
                }
                "liquid-ink" => {
                    let qx = nx * 2.8 + (ny * 3.1 + t * 0.42).sin() * 0.65;
                    let qy = ny * 2.4 + (nx * 2.9 - t * 0.37).cos() * 0.65;
                    let fold = (qx * 2.1 + (qy * 2.4 + t * 0.29).cos() * 1.4).sin()
                        * (qy * 1.7 - (qx * 1.9 - t * 0.34).sin() * 1.2).cos();
                    let v = fold * 0.5 + 0.5;
                    add(
                        &mut c,
                        lifted,
                        v * if dark { 0.55 } else { 0.45 } * intensity,
                    );
                    add(
                        &mut c,
                        accent,
                        smoothstep(0.62, 0.98, v) * if dark { 0.34 } else { 0.22 } * intensity,
                    );
                }
                "deep-nebula" => {
                    let f1 = (nx * 3.1 + t * 0.22).sin() * (ny * 2.5 - t * 0.19).cos() * 0.5 + 0.5;
                    let f2 = (nx * 4.7 - ny * 3.2 + t * 0.31).cos() * 0.5 + 0.5;
                    let cx = 0.52 + 0.16 * (t * 0.21).sin();
                    let cy = 0.46 + 0.14 * (t * 0.26).cos();
                    let core =
                        (-(((nx - cx) * (nx - cx)) * 5.2 + ((ny - cy) * (ny - cy)) * 4.4)).exp();
                    add(
                        &mut c,
                        nebula_blue,
                        f1 * if dark { 0.68 } else { 0.45 } * intensity,
                    );
                    add(
                        &mut c,
                        nebula_teal,
                        f2 * if dark { 0.42 } else { 0.32 } * intensity,
                    );
                    add(
                        &mut c,
                        accent,
                        core * if dark { 0.24 } else { 0.16 } * intensity,
                    );
                }
                "warm-dusk" => {
                    let breathe = 0.5 + 0.5 * (t * 0.48).sin();
                    let horizon = (-((ny - (0.78 - breathe * 0.06)) * 2.7).powi(2)).exp();
                    let arc = (-((nx - (0.5 + 0.18 * (t * 0.24).sin())) * 2.1).powi(2)).exp();
                    add(
                        &mut c,
                        dusk_rose,
                        smoothstep(0.0, 0.75, ny) * if dark { 0.58 } else { 0.40 } * intensity,
                    );
                    add(
                        &mut c,
                        dusk_gold,
                        horizon * arc * if dark { 0.46 } else { 0.32 } * intensity,
                    );
                }
                "agent-pulse" => {
                    let idle_glow = 0.08 + energy * 0.36;
                    let drift =
                        (nx * 3.6 - t * (0.28 + energy * 1.15) + ny * 1.8).sin() * 0.5 + 0.5;
                    let radial = (-(((nx - 0.5) * (nx - 0.5)) * 3.2
                        + ((ny - 0.5) * (ny - 0.5)) * 2.8))
                        .exp();
                    let pulse = 0.65 + 0.35 * (t * (0.7 + energy * 1.8)).sin();
                    add(
                        &mut c,
                        deep_sage,
                        (radial * 0.35 + drift * 0.22 * energy) * intensity,
                    );
                    add(
                        &mut c,
                        lime_core,
                        drift
                            * radial
                            * idle_glow
                            * pulse
                            * intensity
                            * if dark { 1.0 } else { 0.72 },
                    );
                }
                _ => {
                    // lime-aurora (default)
                    let warp =
                        (nx * 3.4 + t * 0.45 + (ny * 2.6 - t * 0.31).cos() * 1.1).sin() * 0.5 + 0.5;
                    let band =
                        ((nx * 0.85 - ny * 1.15) * 4.2 + t * 0.36 + warp * 1.8).sin() * 0.5 + 0.5;
                    let ribbon = smoothstep(0.32, 0.92, band);
                    let glow = smoothstep(0.2, 1.0, warp * 0.65 + (1.0 - ny) * 0.35).powf(1.6);
                    add(
                        &mut c,
                        deep_sage,
                        ribbon * if dark { 0.62 } else { 0.42 } * intensity,
                    );
                    add(
                        &mut c,
                        lime_core,
                        glow * ribbon * if dark { 0.36 } else { 0.22 } * intensity,
                    );
                }
            }
            out.push(pack(c, BAYER[y & 1][x & 1]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_clamps_and_falls_back() {
        let raw = json!({
            "kind": "live", "scope": "sidebar", "opacity": 250,
            "scrimOpacity": -5, "blur": 99,
            "gradient": {"id": "x", "label": "X", "angle": 720,
                         "stops": ["#112233", "junk", "#445566"]},
            "live": {"preset": "nope", "speed": 1000, "intensity": 5},
        });
        let config = Config::parse(&raw, Variant::Dark);
        assert_eq!(config.kind, Kind::Live);
        assert_eq!(config.scope, Scope::Sidebar);
        assert_eq!(config.opacity, 100);
        assert_eq!(config.scrim, 0);
        assert_eq!(config.blur, 40);
        assert_eq!(config.angle, 360);
        assert_eq!(config.stops, vec![0x11_2233, 0x44_5566]);
        assert_eq!(config.live_preset, "lime-aurora");
        assert_eq!(config.live_speed, 200);
        assert_eq!(config.live_intensity, 10);
        // Image without a path collapses to none (v1).
        let config = Config::parse(&json!({"kind": "image"}), Variant::Light);
        assert_eq!(config.kind, Kind::None);
        assert!(!config.active());
        // Roundtrip.
        let mut config = Config::default_for(Variant::Dark);
        config.kind = Kind::Gradient;
        let back = Config::parse(&config.to_json(), Variant::Dark);
        assert_eq!(back, config);
    }

    #[test]
    fn frames_are_deterministic_and_sized() {
        let mut config = Config::default_for(Variant::Dark);
        config.kind = Kind::Gradient;
        let a = frame(
            &config,
            Variant::Dark,
            0x15_1515,
            0xD8_F795,
            0xAD_7BF9,
            0.0,
            0.0,
            64,
            36,
        );
        assert_eq!(a.len(), 64 * 36);
        assert_eq!(
            a,
            frame(
                &config,
                Variant::Dark,
                0x15_1515,
                0xD8_F795,
                0xAD_7BF9,
                9.0,
                0.0,
                64,
                36
            )
        );
        config.kind = Kind::Live;
        for (preset, _, _) in LIVE_PRESETS {
            config.live_preset = (*preset).to_owned();
            let cells = frame(
                &config,
                Variant::Dark,
                0x15_1515,
                0xD8_F795,
                0xAD_7BF9,
                1.5,
                0.5,
                64,
                36,
            );
            assert_eq!(cells.len(), 64 * 36);
            assert!(cells.iter().any(|c| *c != 0x15_1515), "{preset} paints");
        }
    }

    #[test]
    fn image_ext_gate() {
        assert!(image_ext_ok(std::path::Path::new("a.PNG")));
        assert!(image_ext_ok(std::path::Path::new("a.webp")));
        assert!(!image_ext_ok(std::path::Path::new("a.gif")));
        assert!(!image_ext_ok(std::path::Path::new("a")));
    }
}

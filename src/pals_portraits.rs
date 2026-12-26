//! Bundled preset portraits (v1 `6b5042c`,
//! `pals/PalAvatar.tsx` `PRESET_PORTRAITS` +
//! `assets/pals/*`, byte-identical copies under
//! `assets/pals/`): Riri's WebP and the four starter
//! JPEGs, embedded in the single exe. Rendering is
//! v1 `PalAvatarView`'s image branch — cover-cropped
//! (`objectFit: cover`) to the avatar rect, clipped to
//! its corner radius, 1px rim (white 0.10 dark /
//! black 0.08 light), pointer-transparent by being a
//! plain paint element. Resolution is v1
//! `presetPortraitPath`: a known preset avatar wins,
//! else a known preset id (emoji-backed presets paint
//! their portrait before creation). Creating from a
//! non-Riri preset uploads these exact bytes after
//! create (v1 `readPresetPortrait`); Riri's preset
//! avatar travels as-is and the daemon's own bundled
//! portrait paints. Uploaded-avatar bytes
//! (`pals.avatar.get`) are a separate lane; until then
//! an image avatar paints the hue initial, except the
//! built-in Pal, whose instant fallback is Riri's
//! portrait exactly as v1 `PalAvatar`.

use std::sync::{Arc, OnceLock};

use rune::{Color, El, ImageCache, Pixels, SurfaceFit, el};

use crate::Tokens;
use crate::pals_rpc::PalAvatar;

/// One shipped portrait (v1 `PRESET_PORTRAITS` entry).
#[derive(Debug)]
pub struct PresetPortrait {
    /// Preset id (`riri`, `reviewer`, …).
    pub id: &'static str,
    /// Upload mime (v1 entry `mime`).
    pub mime: &'static str,
    /// The bundled file bytes, verbatim from v1.
    pub bytes: &'static [u8],
}

/// v1 `PRESET_PORTRAITS`, same ids and mimes.
pub static PRESET_PORTRAITS: [PresetPortrait; 5] = [
    PresetPortrait {
        id: "riri",
        mime: "image/webp",
        bytes: include_bytes!("../assets/pals/riri.webp"),
    },
    PresetPortrait {
        id: "reviewer",
        mime: "image/jpeg",
        bytes: include_bytes!("../assets/pals/reviewer.jpg"),
    },
    PresetPortrait {
        id: "researcher",
        mime: "image/jpeg",
        bytes: include_bytes!("../assets/pals/researcher.jpg"),
    },
    PresetPortrait {
        id: "writer",
        mime: "image/jpeg",
        bytes: include_bytes!("../assets/pals/writer.jpg"),
    },
    PresetPortrait {
        id: "planner",
        mime: "image/jpeg",
        bytes: include_bytes!("../assets/pals/planner.jpg"),
    },
];

/// The shipped portrait for a preset id, if any.
pub fn preset_portrait(id: &str) -> Option<&'static PresetPortrait> {
    PRESET_PORTRAITS.iter().find(|portrait| portrait.id == id)
}

/// v1 `presetPortraitPath`: the avatar's own preset
/// portrait first, then the preset id's (so an
/// emoji-backed preset still paints its portrait in
/// the create grid / picker until the avatar is
/// touched). Unknown ids paint no portrait.
pub fn portrait_id(avatar: Option<&PalAvatar>, preset_id: Option<&str>) -> Option<&'static str> {
    if let Some(PalAvatar::Preset { id }) = avatar
        && let Some(portrait) = preset_portrait(id)
    {
        return Some(portrait.id);
    }
    preset_id
        .and_then(preset_portrait)
        .map(|portrait| portrait.id)
}

/// v1 `readPresetPortrait`: the bundled bytes as an
/// upload (`mime`, base64) for `pals.avatar.set`
/// after creating from that preset; `None` for an
/// unknown id (v1 read failure settles the same).
pub fn read_preset_portrait(id: Option<&str>) -> Option<(String, String)> {
    let portrait = preset_portrait(id?)?;
    Some((
        portrait.mime.to_owned(),
        crate::terminal::base64_encode(portrait.bytes),
    ))
}

/// Decoded portraits, once: Rune's image cache with a
/// no-op waker (the bytes are embedded and decoded
/// synchronously on first paint via `wait`, so no
/// wake is ever owed; a decode failure leaves that
/// slot empty and the hue initial paints, v1's
/// broken-image fallback shape).
fn decoded() -> &'static [Option<Pixels>; 5] {
    static DECODED: OnceLock<[Option<Pixels>; 5]> = OnceLock::new();
    DECODED.get_or_init(|| {
        let cache = ImageCache::new(Arc::new(|| {}));
        PRESET_PORTRAITS.each_ref().map(|portrait| {
            let image = cache.load(Arc::<[u8]>::from(portrait.bytes));
            image.wait().ok().map(|_| image.pixels().clone())
        })
    })
}

/// The decoded pixels for a preset id, if shipped
/// and decodable.
pub fn pixels(id: &str) -> Option<Pixels> {
    let at = PRESET_PORTRAITS
        .iter()
        .position(|portrait| portrait.id == id)?;
    decoded()[at].clone()
}

/// The portrait paint (v1 `PalAvatarView` image
/// branch): `size` square, cover-cropped, clipped to
/// `radius`, 1px rim. `None` when the id ships no
/// portrait, so callers keep their emoji/initial
/// branches.
pub fn portrait_el(id: &str, size: f32, radius: f32, t: Tokens) -> Option<El> {
    let pixels = pixels(id)?;
    Some(
        el().size(size, size)
            .radius(radius)
            .border(
                1.0,
                if t.dark {
                    Color::WHITE.alpha(0.10)
                } else {
                    Color::BLACK.alpha(0.08)
                },
            )
            .pixels_fit(&pixels, SurfaceFit::Fill),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_portraits_match_v1_table() {
        let ids: Vec<&str> = PRESET_PORTRAITS.iter().map(|p| p.id).collect();
        assert_eq!(ids, ["riri", "reviewer", "researcher", "writer", "planner"]);
        for portrait in &PRESET_PORTRAITS {
            assert!(!portrait.bytes.is_empty(), "{}", portrait.id);
            if portrait.mime == "image/webp" {
                assert_eq!(&portrait.bytes[..4], b"RIFF", "{}", portrait.id);
                assert_eq!(&portrait.bytes[8..12], b"WEBP", "{}", portrait.id);
            } else {
                assert_eq!(portrait.mime, "image/jpeg");
                assert_eq!(&portrait.bytes[..3], [0xFF, 0xD8, 0xFF], "{}", portrait.id);
            }
        }
        assert!(preset_portrait("nope").is_none());
    }

    #[test]
    fn every_portrait_decodes_square() {
        for portrait in &PRESET_PORTRAITS {
            let pixels = pixels(portrait.id).expect("decodes");
            let (w, h) = pixels.size();
            assert_eq!(w, h, "{}", portrait.id);
            assert!(w >= 320, "{} is {w}x{h}", portrait.id);
        }
        assert!(pixels("nope").is_none());
    }

    #[test]
    fn resolution_is_v1_precedence() {
        let preset = PalAvatar::Preset {
            id: "writer".to_owned(),
        };
        let emoji = PalAvatar::Emoji {
            emoji: "\u{270d}\u{fe0f}".to_owned(),
        };
        let unknown = PalAvatar::Preset {
            id: "nope".to_owned(),
        };
        // Avatar preset wins over the preset id.
        assert_eq!(portrait_id(Some(&preset), Some("riri")), Some("writer"));
        // Emoji-backed preset paints via its id.
        assert_eq!(portrait_id(Some(&emoji), Some("writer")), Some("writer"));
        // Unknown avatar preset falls through to the id.
        assert_eq!(
            portrait_id(Some(&unknown), Some("planner")),
            Some("planner")
        );
        assert_eq!(portrait_id(Some(&emoji), None), None);
        assert_eq!(portrait_id(None, Some("nope")), None);
        assert_eq!(portrait_id(None, None), None);
    }

    #[test]
    fn read_preset_portrait_round_trips_bytes() {
        let (mime, data) = read_preset_portrait(Some("reviewer")).expect("shipped");
        assert_eq!(mime, "image/jpeg");
        let bytes = crate::terminal::base64_decode(&data).expect("base64");
        assert_eq!(bytes, preset_portrait("reviewer").expect("shipped").bytes);
        assert!(read_preset_portrait(Some("nope")).is_none());
        assert!(read_preset_portrait(None).is_none());
    }
}

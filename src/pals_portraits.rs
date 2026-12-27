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
//! portrait paints. Uploaded avatars ride
//! `pals.avatar.get` once per `pal_id:revision`
//! (v1 `store.ts` `avatarFile`, 200-entry cap, a
//! failed read is forgotten so the next list retries);
//! until the bytes land an image avatar paints the hue
//! initial, except the built-in Pal, whose instant
//! fallback is Riri's portrait exactly as v1
//! `PalAvatar`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use rune::{Color, El, ImageCache, Pixels, SurfaceFit, el};

use crate::Tokens;
use crate::pals_rpc::{PAL_AVATAR_MAX_BYTES, PalAvatar, PalAvatarImage};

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
        PRESET_PORTRAITS
            .each_ref()
            .map(|portrait| decode_pixels(portrait.bytes))
    })
}

/// Decode image bytes to pixels (v1
/// `storeImageBytes` preview / `avatarFile`):
/// synchronous via Rune's cache `wait`, `None` on a
/// decode failure (the hue initial paints, v1's
/// broken-image fallback shape).
pub fn decode_pixels(bytes: &[u8]) -> Option<Pixels> {
    let cache = ImageCache::new(Arc::new(|| {}));
    let image = cache.load(Arc::<[u8]>::from(bytes));
    image.wait().ok().map(|_| image.pixels().clone())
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
    Some(pixels_el(&pixels(id)?, size, radius, t))
}

/// The shared image-branch paint (preset or uploaded).
pub(crate) fn pixels_el(pixels: &Pixels, size: f32, radius: f32, t: Tokens) -> El {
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
        .pixels_fit(pixels, SurfaceFit::Fill)
}

/// Uploaded-avatar cache (v1 `avatarFiles`): decoded
/// pixels by `pal_id:revision`, insertion order for
/// the 200 cap, plus reads in flight so a list
/// re-fold never queues the same revision twice.
#[derive(Default)]
struct Uploaded {
    order: VecDeque<(String, u32)>,
    pixels: HashMap<(String, u32), Pixels>,
    in_flight: HashSet<(String, u32)>,
}

fn uploaded() -> &'static Mutex<Uploaded> {
    static UPLOADED: OnceLock<Mutex<Uploaded>> = OnceLock::new();
    UPLOADED.get_or_init(|| Mutex::new(Uploaded::default()))
}

/// Claim one `pals.avatar.get` read: true only when
/// this revision is neither decoded nor already in
/// flight (v1 reads once per revision).
pub fn claim_uploaded(pal_id: &str, revision: u32) -> bool {
    let key = (pal_id.to_owned(), revision);
    let mut cache = uploaded().lock().unwrap_or_else(|e| e.into_inner());
    if cache.pixels.contains_key(&key) || cache.in_flight.contains(&key) {
        return false;
    }
    cache.in_flight.insert(key);
    true
}

/// Settle a read with the daemon's bytes under the
/// requested revision (v1 keys the promise by the
/// revision it asked for): base64 + decode, cap the
/// cache at 200 evicting oldest. Undecodable or
/// oversize bytes settle as a failure (forgotten,
/// the fallback paints; v1's broken-image shape).
pub fn store_uploaded(pal_id: &str, revision: u32, image: &PalAvatarImage) {
    let key = (pal_id.to_owned(), revision);
    let decoded = crate::terminal::base64_decode(&image.data_base64)
        .filter(|bytes| !bytes.is_empty() && bytes.len() <= PAL_AVATAR_MAX_BYTES)
        .and_then(|bytes| decode_pixels(&bytes));
    let mut cache = uploaded().lock().unwrap_or_else(|e| e.into_inner());
    cache.in_flight.remove(&key);
    let Some(pixels) = decoded else { return };
    if cache.pixels.insert(key.clone(), pixels).is_none() {
        cache.order.push_back(key);
    }
    while cache.order.len() > 200 {
        if let Some(oldest) = cache.order.pop_front() {
            cache.pixels.remove(&oldest);
        }
    }
}

/// Settle a refused read: forgotten, so the next
/// list fold retries (v1 deletes the failed entry).
pub fn fail_uploaded(pal_id: &str, revision: u32) {
    uploaded()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .in_flight
        .remove(&(pal_id.to_owned(), revision));
}

/// The uploaded picture's paint, once decoded.
pub fn uploaded_el(pal_id: &str, revision: u32, size: f32, radius: f32, t: Tokens) -> Option<El> {
    let pixels = uploaded()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .pixels
        .get(&(pal_id.to_owned(), revision))?
        .clone();
    Some(pixels_el(&pixels, size, radius, t))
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
    fn uploaded_reads_once_per_revision_and_decodes() {
        let image = PalAvatarImage {
            mime: "image/jpeg".to_owned(),
            data_base64: crate::terminal::base64_encode(preset_portrait("writer").unwrap().bytes),
            revision: 7,
        };
        assert!(claim_uploaded("pal-up", 7));
        assert!(!claim_uploaded("pal-up", 7), "in flight");
        store_uploaded("pal-up", 7, &image);
        assert!(!claim_uploaded("pal-up", 7), "decoded");
        assert!(claim_uploaded("pal-up", 8), "new revision reads again");
        fail_uploaded("pal-up", 8);
        assert!(claim_uploaded("pal-up", 8), "failure is forgotten");
        fail_uploaded("pal-up", 8);
        // Garbage bytes settle as failure, never cached.
        assert!(claim_uploaded("pal-bad", 1));
        store_uploaded(
            "pal-bad",
            1,
            &PalAvatarImage {
                mime: "image/png".to_owned(),
                data_base64: crate::terminal::base64_encode(b"not an image"),
                revision: 1,
            },
        );
        assert!(claim_uploaded("pal-bad", 1));
        fail_uploaded("pal-bad", 1);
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

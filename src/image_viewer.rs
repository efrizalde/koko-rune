//! Read-image viewer (v1 WorkRun `FileChip` →
//! `ThreadImagePreview` → `ImageViewer` at
//! `7d6028d`): pressing a read-of-image member row
//! opens the picture over a 60% scrim, toolbar
//! pinned to the top (name + Close), the picture
//! fitted whole under it, never upscaled
//! (`lightboxRect`: 16 edge, 48 bar, 8 gap, 24 fit
//! pad). The saved result picture wins over the
//! file (a Read can outlive its temporary file);
//! otherwise the daemon's `/threads/{id}/image`
//! route serves the original, as written. Failure
//! paints v1's `ImageCard` words with Retry where
//! retrying can help. Morph/zoom/markup, Copy /
//! Download / Open-in-tab, gallery navigation,
//! reply-markdown images and attachment tiles are
//! not ported yet (docs/comp-r53.md).

use std::sync::Arc;

use rune::{Color, El, ImageCache, Pixels, SurfaceFit, col, el, row};

use crate::transcript::{ImageRead, ResultImage};
use crate::{State, Tokens, label};

/// One daemon image fetch (v1 `threadImageUrl` /
/// asset source): the thread file as written, or
/// the stored asset a result named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch {
    /// Thread the image belongs to.
    pub thread_id: String,
    /// Owning machine; `None` = local daemon.
    pub machine: Option<String>,
    /// File path as written; empty for an asset.
    pub path: String,
    /// Stored asset id; empty for a thread file.
    pub asset: String,
    /// An explicit user Retry: bypasses the media
    /// negative cache (v1 explicit action, #479). The
    /// open itself is the mount read Rune has (no
    /// inline thumbnail surface), so a remembered
    /// permanent miss serves it.
    pub explicit: bool,
}

/// What the open viewer shows.
#[derive(Debug)]
enum Phase {
    /// Fetch/decode in flight (v1 loading card).
    Loading,
    /// Decoded picture, fitted at paint.
    Ready(Pixels),
    /// v1 `imageFailure` words + whether Retry helps.
    Failed {
        /// HTTP status; 0 = transport/decode.
        status: u16,
        /// Reader-facing reason.
        reason: String,
    },
}

/// The open viewer (v1 `ThreadImagePreview` state).
#[derive(Debug)]
pub struct Viewer {
    /// File name in the toolbar (v1 label).
    label: String,
    /// Fetch that (re)loads it; `None` when the
    /// inline result already painted.
    fetch: Option<Fetch>,
    /// Saved-result fetch failed once: fall back to
    /// the file by path, as v1 `SavedPreview` does.
    fell_back: bool,
    phase: Phase,
}

impl Viewer {
    /// Open from a member row: inline result paints
    /// at once, asset/file fetch through the daemon.
    /// Returns the fetch to send, if any.
    pub fn open(
        read: &ImageRead,
        thread_id: String,
        machine: Option<String>,
    ) -> (Self, Option<Fetch>) {
        let label = read
            .path
            .trim_end_matches(['\\', '/'])
            .rsplit(['\\', '/'])
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("Image")
            .to_owned();
        let (fetch, phase) = match &read.result {
            Some(ResultImage::Inline(bytes)) => (None, decode(bytes.clone())),
            Some(ResultImage::Asset(id)) => (
                Some(Fetch {
                    thread_id,
                    machine,
                    path: read.path.clone(),
                    asset: id.clone(),
                    explicit: false,
                }),
                Phase::Loading,
            ),
            None => (
                Some(Fetch {
                    thread_id,
                    machine,
                    path: read.path.clone(),
                    asset: String::new(),
                    explicit: false,
                }),
                Phase::Loading,
            ),
        };
        let send = fetch.clone();
        (
            Self {
                label,
                fetch,
                fell_back: false,
                phase,
            },
            send,
        )
    }

    /// A fetch settled. A stale answer (viewer
    /// closed/reopened since) is dropped by the
    /// caller matching thread+path+asset. A failed
    /// saved-asset read falls back to the file once
    /// (v1 `SavedPreview` → `FilePreview`); returns
    /// that fallback fetch to send.
    pub fn settle(&mut self, result: Result<Vec<u8>, u16>) -> Option<Fetch> {
        match result {
            Ok(bytes) => {
                self.phase = decode(bytes);
                None
            }
            Err(status) => {
                if !self.fell_back
                    && let Some(fetch) = &mut self.fetch
                    && !fetch.asset.is_empty()
                    && !fetch.path.is_empty()
                {
                    self.fell_back = true;
                    fetch.asset.clear();
                    self.phase = Phase::Loading;
                    return Some(fetch.clone());
                }
                self.phase = Phase::Failed {
                    status,
                    reason: failure_reason(status).to_owned(),
                };
                None
            }
        }
    }

    /// Retry press (v1 card Retry): reload the same
    /// fetch; inline pictures have nothing to retry.
    pub fn retry(&mut self) -> Option<Fetch> {
        let fetch = self.fetch.as_mut()?;
        fetch.explicit = true;
        let fetch = fetch.clone();
        self.phase = Phase::Loading;
        Some(fetch)
    }

    /// Whether this viewer is waiting on `fetch`.
    pub fn wants(&self, fetch: &Fetch) -> bool {
        self.fetch.as_ref() == Some(fetch)
    }

    /// Spoken summary for the overlay root.
    fn spoken(&self) -> String {
        match &self.phase {
            Phase::Loading => format!("Loading image {}", self.label),
            Phase::Ready(_) => format!("Image preview {}", self.label),
            Phase::Failed { reason, .. } => format!("{}: {reason}", self.label),
        }
    }
}

/// Decode daemon/inline bytes (Rune `ImageCache`,
/// the portrait path); undecodable is v1's 415
/// shape, never a blank viewer.
fn decode(bytes: Vec<u8>) -> Phase {
    let cache = ImageCache::new(Arc::new(|| {}));
    let image = cache.load(Arc::<[u8]>::from(bytes));
    match image.wait() {
        Ok(_) => Phase::Ready(image.pixels().clone()),
        Err(_) => Phase::Failed {
            status: 415,
            reason: failure_reason(415).to_owned(),
        },
    }
}

/// v1 `imageFailure` words by daemon status.
pub fn failure_reason(status: u16) -> &'static str {
    match status {
        404 => "Image not found. Retry once the agent has saved it.",
        401 | 403 => {
            "This device cannot read images on that machine. Pair it again in Settings → Machines."
        }
        415 => "Not a PNG, JPEG, GIF, WebP or AVIF image.",
        413 => "Larger than 50 MB, so it is not shown.",
        _ => "Unable to load the image. Try again.",
    }
}

/// Retry helps only when the file may still appear
/// or the connection failed (v1 `LocalThreadImage`).
fn retryable(status: u16) -> bool {
    status == 404 || status == 0 || status >= 500
}

/// v1 `lightboxRect` at the default window: fitted
/// whole under the toolbar, never upscaled. The
/// overlay flex-shrinks it on a smaller window;
/// a larger window keeps this fit (no window size
/// reaches `view` yet).
fn fit_size(width: u32, height: u32) -> (f32, f32) {
    // Window 1280x820, EDGE 16 + BAR 48 + GAP 8 top,
    // FIT_PAD 24 around the picture.
    let room_w = 1280.0 - 2.0 * 24.0;
    let room_h = 820.0 - (16.0 + 48.0 + 8.0) - 2.0 * 24.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "image dimensions fit f32 paint precision"
    )]
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let scale = (room_w / w).min(room_h / h).min(1.0);
    ((w * scale).round().max(1.0), (h * scale).round().max(1.0))
}

/// Toolbar width (v1 `lightboxBar` at the default
/// window): as wide as the picture, 440..720.
fn bar_width(picture_w: f32) -> f32 {
    picture_w.clamp(440.0, 720.0)
}

/// The viewer overlay: scrim, toolbar, picture or
/// failure card. Backdrop press and Close dismiss;
/// Escape is the root key preview's nearer claim.
pub fn overlay(s: &State, t: Tokens) -> Option<El> {
    let viewer = s.image_viewer.as_ref()?;
    let (picture_w, body) = match &viewer.phase {
        Phase::Ready(pixels) => {
            let (w, h) = pixels.size();
            let (fw, fh) = fit_size(w, h);
            (
                fw,
                el().key("image-lightbox-picture")
                    .size(fw, fh)
                    .radius(12.0)
                    .border(
                        1.0,
                        if t.dark {
                            Color::WHITE.alpha(0.10)
                        } else {
                            Color::BLACK.alpha(0.08)
                        },
                    )
                    .pixels_fit(pixels, SurfaceFit::Fit)
                    .on_background_press(|_: &mut State| {}),
            )
        }
        Phase::Loading => (280.0, card(viewer, "Loading image", t, Retry::No)),
        Phase::Failed { status, reason } => (280.0, card(viewer, reason, t, Retry::of(*status))),
    };
    let bar = row()
        .key("image-lightbox-bar")
        .w(bar_width(picture_w))
        .h(48.0)
        .items_center()
        .gap(8.0)
        .px(16.0)
        .radius(12.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.18))
        .on_background_press(|_: &mut State| {})
        .child(
            label(&viewer.label, 13.0, 500.0, t.text)
                .truncate()
                .grow(1.0)
                .shrink(),
        )
        .child(
            el().key("image-lightbox-close")
                .role("button")
                .label("Close")
                .size(28.0, 28.0)
                .radius(7.0)
                .center()
                .hover(t.wash(0.06))
                .on_press(|s: &mut State| s.image_viewer = None)
                .child(label("×", 16.0, 400.0, t.dim(0.62))),
        );
    Some(
        col()
            .key("image-lightbox")
            .role("dialog")
            .label(viewer.spoken())
            .w_full()
            .h_full()
            .items_center()
            .gap(8.0)
            .pt(16.0)
            .fill(Color::BLACK.alpha(0.6))
            .on_background_press(|s: &mut State| s.image_viewer = None)
            .child(bar)
            .child(col().grow(1.0).w_full().center().items_center().child(body))
            .absolute(0.0, 0.0),
    )
}

/// Whether the failure card offers Retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Retry {
    /// Retry can help (404/transport/5xx).
    Yes,
    /// Retrying cannot help / still loading.
    No,
}

impl Retry {
    fn of(status: u16) -> Self {
        if retryable(status) {
            Self::Yes
        } else {
            Self::No
        }
    }
}

/// v1 `ImageCard`: 280 wide, caption, reason or
/// loading line, Retry when it can help.
fn card(viewer: &Viewer, reason: &str, t: Tokens, retry: Retry) -> El {
    let mut card = col()
        .key("image-lightbox-card")
        .w(280.0)
        .gap(8.0)
        .padding(12.0)
        .radius(12.0)
        .fill(t.content)
        .border(1.0, t.wash(0.10))
        .on_background_press(|_: &mut State| {})
        .child(label(&viewer.label, 13.0, 500.0, t.text).truncate())
        .child(
            label(reason, 12.0, 400.0, t.dim(0.62))
                .font(crate::font(12.0, 400.0).lh(16.0))
                .wrap(),
        );
    if retry == Retry::Yes {
        card = card.child(
            row()
                .key("image-lightbox-retry")
                .role("button")
                .label("Retry")
                .h(28.0)
                .items_center()
                .px(12.0)
                .radius(7.0)
                .fill(t.wash(0.06))
                .hover(t.wash(0.10))
                .on_press(|s: &mut State| {
                    if let Some(viewer) = &mut s.image_viewer
                        && let Some(fetch) = viewer.retry()
                    {
                        crate::send_image_fetch(s, fetch);
                    }
                })
                .child(label("Retry", 13.0, 500.0, t.text)),
        );
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &str, result: Option<ResultImage>) -> ImageRead {
        ImageRead {
            path: path.to_owned(),
            result,
        }
    }

    #[test]
    fn failure_words_and_retry_gate_match_v1() {
        assert_eq!(
            failure_reason(404),
            "Image not found. Retry once the agent has saved it."
        );
        assert!(failure_reason(403).contains("Pair it again"));
        assert_eq!(
            failure_reason(415),
            "Not a PNG, JPEG, GIF, WebP or AVIF image."
        );
        assert_eq!(
            failure_reason(413),
            "Larger than 50 MB, so it is not shown."
        );
        assert_eq!(failure_reason(0), "Unable to load the image. Try again.");
        assert!(retryable(404) && retryable(0) && retryable(503));
        assert!(!retryable(403) && !retryable(415) && !retryable(413));
    }

    #[test]
    fn fit_never_upscales_and_fits_the_room() {
        assert_eq!(fit_size(100, 50), (100.0, 50.0));
        // 4000x1000 into 1232x700 room: width-bound.
        assert_eq!(fit_size(4000, 1000), (1232.0, 308.0));
        // Tall: height-bound.
        assert_eq!(fit_size(500, 2000), (175.0, 700.0));
        assert_eq!(bar_width(100.0), 440.0);
        assert_eq!(bar_width(600.0), 600.0);
        assert_eq!(bar_width(1232.0), 720.0);
    }

    #[test]
    fn asset_failure_falls_back_to_the_file_once() {
        let (mut viewer, send) = Viewer::open(
            &read("shots/a.png", Some(ResultImage::Asset("abc".into()))),
            "t1".into(),
            None,
        );
        let send = send.expect("asset fetch");
        assert_eq!(send.asset, "abc");
        assert!(viewer.wants(&send));
        let fallback = viewer.settle(Err(404)).expect("file fallback");
        assert_eq!(fallback.asset, "");
        assert_eq!(fallback.path, "shots/a.png");
        // Second failure paints the card, no loop.
        assert!(viewer.settle(Err(404)).is_none());
        assert!(matches!(viewer.phase, Phase::Failed { status: 404, .. }));
        // Retry reloads the file fetch, explicitly, so it
        // bypasses the negative cache.
        let mut expected = fallback;
        expected.explicit = true;
        assert_eq!(viewer.retry(), Some(expected));
        assert!(matches!(viewer.phase, Phase::Loading));
    }

    #[test]
    fn inline_result_paints_without_a_fetch() {
        // A shipped portrait: bytes Rune decodes
        // in production, no fixture to drift.
        let png = crate::pals_portraits::preset_portrait("reviewer")
            .expect("shipped portrait")
            .bytes
            .to_vec();
        let (viewer, send) = Viewer::open(
            &read("a.png", Some(ResultImage::Inline(png))),
            "t1".into(),
            None,
        );
        assert!(send.is_none());
        assert!(matches!(viewer.phase, Phase::Ready(_)));
        // Garbage inline bytes fail as 415, not blank.
        let (viewer, _) = Viewer::open(
            &read("a.png", Some(ResultImage::Inline(b"nope".to_vec()))),
            "t1".into(),
            None,
        );
        assert!(matches!(viewer.phase, Phase::Failed { status: 415, .. }));
    }
}

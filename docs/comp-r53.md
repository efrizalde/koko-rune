# Composer/transcript r53 — read-image viewer

Lane `feat/comp-r53`, base `origin/main`
`4ac3d56` (r52 merge). Judge: koko `7d6028d`
= pin, re-verified latest main at lane start
(`gh api` main = `7d6028d…`), read as text
(`transcript/WorkRun.tsx` FileChip/resultImage,
`transcript/ThreadImage.tsx`,
`motion/ImageMorph.tsx` lightbox geometry,
`packages/koko-client/src/responseImages.ts`).
Audit of the named candidates: quote
persistence, declined-question variants and
Plan/Debug depth verified landed (r40/r42/
r46–r49, marker r49); queued-tray sections need
daemon data not held client-side; first-response
stall probe is client-liveness infra. Biggest
user-visible missing surface: the image viewer
— a read of an image was a dead label row, no
file-chip click, no preview at all. Scroll and
queue paths untouched.

## v1 record (7d6028d)

- A file chip naming an image opens the viewer
  wherever it is. For a Read, the saved result
  picture (`resultImage`: read kind, not failed,
  exactly one screenshot) wins over the file —
  a Read can outlive its temporary file; a
  failed saved-asset read falls back to the
  file. Otherwise the daemon serves the
  original at `/threads/{id}/image?path=…`
  (reference as written, `<…>` unwrapped), or
  `/assets/{id}` for stored bytes
  (`koko_media`, #298).
- Viewer: 60% scrim, toolbar pinned to the
  window top (16 edge, 48 bar, name + actions),
  picture fitted whole under it with 24 pad,
  never upscaled, radius 12. Escape/backdrop
  close. Failure paints the `ImageCard` (280
  wide, caption, `imageFailure` reason by
  status, Retry only for 404/transport/5xx).
- Result pictures come from `responseImages`:
  image parts (inline base64 / stored media),
  Claude's `file: {base64, type}` repeat deduped,
  imageGeneration/imageView arms, depth ≤ 10,
  ≤ 32, deduped by source.

## Ported

- `transcript::image_read`: a member row opens
  only when its activity is a read of an image;
  path as named (input/locations/title), saved
  result only on a clean settle with exactly
  one picture (`response_images` port above).
  Member row gains key/role/`Open {name}`/
  hover/press; seeded rows are not image reads,
  seeded paint unchanged.
- `src/image_viewer.rs`: scrim + toolbar
  (name, Close; width = picture clamped
  440–720, v1 `lightboxBar`) + fitted picture
  (`lightboxRect` geometry at the default
  1280×820 window, never upscaled, Rune
  `SurfaceFit::Fit`) or the failure/loading
  card with v1 words and Retry gate. Backdrop
  press, Close and Escape (root key preview,
  nearer than Escape-stop) dismiss. Inline
  results decode at once; asset failure falls
  back to the file once; stale fetch answers
  drop by exact fetch match.
- Daemon `Command::ImageFetch` /
  `Event::ImageFetched`: own-thread HTTP like
  the export fetch, relay grant + relay route
  for a remote thread's machine, status-only
  failure (0 = transport) for the v1 words,
  non-image/truncated bodies refused.

## Left (named, not hidden)

- Morph open/close, zoom/pan, markup, Copy /
  Download / Open-in-tab toolbar actions,
  gallery prev/next, focus restore: not ported.
- Only read-of-image rows open it; v1 opens
  from any image file chip (edit/write rows),
  reply-markdown images, user attachment tiles
  and composer attachment tiles — those
  surfaces have no clickable chip/tile here yet.
- Fit geometry is computed at the default
  window (no window size reaches `view`); a
  larger window keeps that fit, a smaller one
  flex-shrinks. No preview-thumbnail-then-
  original swap, no ETag recheck, no one-shot
  1.5s retry, no Reveal action on the card.
- Codex `contentItems`/`previewImage`
  transport unwrap in `responseImages` not
  ported; surface screenshots (computer-use)
  do not count as the result picture.
- Seeded scenes unchanged by construction (no
  seeded image read, viewer closed); no parity
  number claimed. Not release-ready: unsigned,
  no device test, scroll retest still pending.
- Gate: `cargo fmt --check` clean; local
  `cargo check` reached this crate and named
  two errors (both fixed), then disk quota
  under 12-lane contention blocked further
  local builds — CI on push is the gate of
  record (clippy + tests incl. new
  image_read / fetch-route / viewer units).

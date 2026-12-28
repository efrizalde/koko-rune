# Composer queued tray r57 — image thumb / paperclip trailing

Lane `feat/tray-r57`, base `origin/main` `b49f2c2`
(r55 merged). Judge: koko `a29d4c6`
(`ComposerTray.tsx` `QueuedRow`/`ImageCount`,
`packages/koko-client/src/composerTray.ts`
`queuedPreview`, Line `attachment-01` read as text).
Audit: move/edit/pause/remove/hover-Steer landed
r55; merge gate + confirmation is r56
(`feat/composer-r56` `e204a32`, not duplicated).
The owed tray tail taken here: image
thumbnail/paperclip trailing — rune painted a bare
`+{count}` at rest, wrong count and no picture.

## v1 record (a29d4c6)

- `queuedPreview.images` = inline `image` parts as
  data URLs; `imageCount` adds image attachments.
- Images-only row: glyph is the first inline image,
  16x16, radius 4, 1px ink-0.1 rim, cover; no
  trailing count.
- Words + images: trailing `ImageCount` — first
  inline image as a 14x14 thumb (radius 3, ink-0.1
  rim), else the paperclip glyph at 12, ink 0.45
  (image attachments carry no bytes); `+{count - 1}`
  at 12/0.45 only when count > 1; gap 3. It trades
  for the actions on hover/focus reveal (r55).

## Ported

- `features::queued_thumb_data`: first inline
  image's base64 data; attachments yield `None`.
- `queued_thumb`: decode once via the portrait
  path (`base64_decode` + `decode_pixels`), cached
  by row id + message hash (edited row re-reads),
  cap 32 oldest-out; undecodable falls back to
  paperclip/clock (v1 paints a broken img — named
  deviation).
- `queued_row`: images-only glyph thumb 16/r4;
  trailing thumb 14/r3 or Line `attachment-01`
  paperclip 12/0.45, `+{count - 1}` past one.
  Seeded `queued-tray{,-dark}` has no image rows,
  at-rest paint unchanged, no parity claimed.

## Left (named, not hidden)

- Merge gate/confirmation (r56 lane), reveal
  motion, Steer/edit tip + shortcut caps,
  subagent/task/helper tray sections, structured
  update previews (workflow glyph included), steer
  toasts.
- Not release-ready: unsigned, no device test,
  scroll retest still pending.
- Gate: `cargo fmt` clean; unit asserts in
  `queue_parse_preview_summary_and_steer_gate`
  (first-inline-only, attachment `None`) + Runtime
  `queued_image_rows_paint_thumb_or_paperclip_trailing`
  (thumb trailing, paperclip + `+1`, images-only
  glyph/no trailing) — targeted run skipped in
  lane (free RAM under the 500Mi floor); CI on
  push is the gate of record (clippy + full tests).

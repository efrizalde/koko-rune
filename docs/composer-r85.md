# Composer r85: read-only attachment text preview

Judge: koko `4dcaca7` (v0.5.8). Evidence:
`docs/composer-r84.md` remaining list ("read-only
`AttachmentTextPreview`") and v1 source at the pin
(`composer/AttachmentTextPreview.tsx`,
`packages/koko-client/src/textPreview.ts` + its
test, `composer/attachmentPreviewSpoken.ts`,
`composer/store.ts` `assetTextHead`). Rune had the
edit mode only: a ready chip whose bytes are not
local (restored/borrowed) offered no way to read
it at all. No seeded frame carries the preview,
so parity frames bound the surface, not this
slice.

## Gap (v1 behaviour)

- Opening a non-image attachment reads a bounded
  head (`GET /assets/{id}`, `Range:
  bytes=0-262143`): at most 256 KB, the full size
  from `Content-Range`, so a larger file previews
  its head and the footer says "Showing the first
  256 KB of 3 MB."; a whole file's footer is its
  byte size.
- Bytes with NULs in their head are binary
  whatever the name claimed ("This file doesn't
  look like text, so it can't preview."); decoding
  is lossy UTF-8 cut at a character boundary, so
  a partial fetch never ends mid-character.
- A failed load reads "Couldn't load this
  preview." with Try again; copy takes the shown
  text and Copied shows only once the write
  lands; Expand/Restore size; each settled state
  speaks by name, loading stays silent.

## Port

- `src/pasted_text.rs`: `textPreview.ts` 1:1
  (`TEXT_PREVIEW_BYTES`, `text_preview_range`,
  `text_preview_of`, `truncated_note`; `formatBytes`
  already ported) plus `attachmentPreviewSpoken`
  (`preview_spoken_line`).
- `src/daemon.rs` (shared file, additive):
  `Command::AssetTextHead` / `Event::AssetTextHead`
  — the ranged `GET /assets/{id}` on its own
  thread like an upload, chunked/short-body
  handling mirroring the image fetch, head capped
  at the bound, `Content-Range` total or the bytes
  in hand. Local endpoint only, as uploads are;
  the relay/machine leg v1's `assetsOwner` takes
  is owed with remote chips.
- Wiring (`src/main.rs`): a ready non-image chip
  with no local text carries a Preview button
  (local-text chips keep Edit); the dialog paints
  header (file glyph + name, copy, expand, close),
  mono scroll body, footer note, binary/failed/
  loading states with retry, and the spoken
  announcer. A settle naming another asset, or
  landing after close/reopen, drops. The preview
  stands the stray-typing redirect down like the
  editor does.

## Verification

`src/pasted_text.rs` tests are v1's
`textPreview.test.ts` cases (whole small file,
truncated never mid-character, NUL binary,
malformed UTF-8 replacement, bound/range/note
wording) plus the spoken lines;
`asset_text_head_parse_reads_range_total`
(`src/daemon.rs`) covers the range total, chunked
whole file, refusal and short body;
`restored_chip_opens_read_only_preview_and_settles`
(`src/main.rs`) covers open/fetch, stale drop,
truncated note, failed retry, binary, and the
local-text chip keeping its editor. Targeted
`cargo test` results are recorded in the lane
report; no parity number claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers): unchanged from r84.
- `@pastedN` inline token chip: unchanged from
  r84.
- Preview legs not built here: sent-message
  (transcript) chips, "Edit copy"/"Edit as draft"
  from the preview (needs the full `assetBytes`
  fetch), and the remote-machine relay leg.
- Stray guards with no Rune surface yet
  (read-only composer, transcript selection,
  request-card focus): unchanged from r84.

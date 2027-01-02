# Composer r90: duplicate picked/dropped files attach once

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
`apps/gpuix/src/composer/attached.ts` `fileKey` /
`newFiles` / `alreadyAttachedText` and its test,
wired in `Composer.tsx` `addFiles` — a file already
attached (or on its way) is not attached again,
however its path is spelled, and the refusal names
it ("one.png is already attached.", or "N files are
already attached."). Re-verified on current main
(`941b6d4`): Rune's chip carried no path and
`attach_paths` attached every pick, so attaching
the same file twice (picker, drop, or a repeated
path in one batch) made two chips and two uploads.
No seeded frame carries a duplicate pick, so parity
frames bound the surface, not this slice.

## Port

- `src/attached.rs`: `file_key` (v1 `fileKey`:
  canonical path when it exists, so symlinks and
  `.`/`..`/doubled separators collapse; lexical
  absolute otherwise, relative read from the working
  directory), `new_files` (v1 `newFiles`: fresh vs
  duplicates against attached + this batch, original
  spellings kept), `already_attached_text` (v1
  singular/plural). Tests carry v1's cases, symlink
  included.
- `src/main.rs`: the chip keeps its picked/dropped
  `path` (v1 attachment `path`); `attach_paths`
  dedupes against live non-failed chips — an
  uploading chip is v1's pending path — and names
  the duplicates in the notice. A failed chip holds
  nothing, so picking its file again retries (v1
  drops a failed upload from the list). Pastes keep
  `path: None`; their identity stays the hash.
  Wiring test: same file twice in one batch plus a
  same-named file elsewhere makes two chips and the
  named notice; a failed chip's file retries.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- The picked path is not persisted in the stored
  draft/stash (`StashedAttachment` has no path), so
  a chip restored after restart does not dedupe a
  re-pick of its file; in-session parked chips do.
- Tray sections beyond queued (subagents, tasks,
  helpers), `@pastedN` inline token chip,
  sent-message preview "Edit as draft", the
  remote-machine relay leg, rapid-press
  `effortPending`, picker refusals, and the
  new-chat background start: unchanged from r89.

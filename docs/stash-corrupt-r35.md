# Composer delta r35 — corrupt stash preservation

Closes the corrupt-file leftover named in
docs/composer-r32.md (owed under both the 3a8730e
pin and latest koko main). v1 recorded at
`6b5042c` (v0.5.0) via gh api:
`apps/gpuix/src/shell/persist.ts` +
`persist.test.ts`; not run locally. The persist
behavior is the same shape the r32 lane read at
3a8730e — this lane re-verified it at 6b5042c.

## v1 record (`readStateFile`)

- Missing file: first launch, reads empty, nothing
  created.
- File exists but does not parse as the saved
  shape (v1: a JSON object; rune's stash file: the
  entry array), or cannot be read at all: moved
  aside under a dated name
  (`<file>.corrupt-2026-12-10T21-45-30`, UTC,
  colons dashed) before any fresh write can
  replace it; reads empty.
- Only the newest 3 preserved copies are kept
  (`PRESERVED_KEEP`); pruning is best effort.
- The app tells the user once
  (`takeStateFileNotice`): title "Saved drafts
  could not be read", description naming the
  preserved path and that new drafts save
  normally.
- If the file cannot be moved aside, it is left
  untouched and nothing is written over it this
  session (`blocked`); the notice says drafts
  typed now are kept for this session only.

## Ported this lane

- `src/stash.rs`: `load_from_at` distinguishes
  missing (empty, silent) from unreadable /
  not-an-array (preserve). Preservation renames to
  `composer-stashes.json.corrupt-<stamp>`, prunes
  to the newest 3, and holds the one notice
  (`take_notice`, taken once). Rename failure
  sets `blocked`: `save_to` refuses with the
  reason named, so `persist_stashes` reports
  "could not be saved" instead of overwriting.
  Notice copy keeps v1's wording with "saved stash
  file" for v1's "saved UI state file" (rune's
  file holds only the stash).
- `src/main.rs` setup: after the live-only stash
  load, the notice (if any) lands on the notice
  pill once. Seeded scenes never load, so snaps
  are unchanged by construction.
- Tests port the v1 persist cases: missing reads
  as first launch, torn file moved aside with
  bytes intact and fresh save leaving it alone,
  not-an-array preserved the same way, prune
  keeps newest 3, unmovable file blocks saves
  with the left-untouched notice.

## Leftovers (honest)

- The other device-local prefs files (device
  prefs, appearance, themes, space prefs, usage
  prefs, diff comments, question drafts) still
  load-empty-and-replace on corruption; v1 keeps
  them all in the one preserved state file. Same
  treatment per file is its own slice.
- Per-environment stash file + attachment machine
  re-upload, composer paste secret catcher,
  message/file quote + reference chips, whole
  Folders dialog incl. `projects.roots.preview`:
  unchanged, own lanes.

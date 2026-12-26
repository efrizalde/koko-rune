# Pals create/settings/memory remaining (r40 lane)

Base: `origin/main` 885522e. v1 judge: koko `6b5042c`
v0.5.0. Owed lists read: `docs/pals-create-r38.md`,
`docs/pals-settings-r38.md`, `docs/pals-memory-r36.md`
(+ r37/r39 follow-ups). `memory.changed` list/scopes
re-reads (r37), the create dialog (r38) and the
settings drawer (r38) already landed; this lane
closes the biggest remaining pieces of those three
surfaces that fit one bounded slice.

## Landed

- **Memory scope picker** (Settings > Memory): the
  "Whose memories" select no longer cycles through
  scopes on press. It opens a picker menu listing
  every scope from `memory.scopes` (About you first,
  then each Pal) with its memory count, a
  "Memory off" note where disabled, and a check on
  the scope shown; picking a row remounts the saved
  list on that scope and reads it (`choose_scope`).
  Picking the scope already shown or an unknown key
  only closes the menu — the loaded list and any
  open editor stay put. Trigger press toggles.
  Seeded scene `settings-memory-scope`.
- **`memory.changed` editor follow**: a change
  notification for the open entry's scope now also
  re-reads the entry when the editor is clean, so
  another session's edit paints instead of going
  stale until a save conflict. A dirty (or saving /
  conflicted) editor keeps the user's text and
  meets the change as the existing save conflict,
  as before. List + scope-count re-reads unchanged
  (r37).
- **Pal settings picture upload** (Profile page):
  "Picture" field with Upload/Replace image, the
  create flow's file rules verbatim (PNG/JPEG/WebP
  by extension, under 5 MB, v1 refusals), queued as
  `pals.avatar.set` at the drawer's version.
  Busy-guarded (a second pick drops rather than
  queueing behind a version about to move; button
  paints "Uploading…"), settle adopts the newer
  Pal copy (version + image avatar, edits since
  base kept on top) and re-reads `pals.list` so
  the card paints it; a refusal paints
  "Couldn't set the Pal's picture: …" in the field
  and keeps the old avatar. Disconnect clears the
  busy guard. The emoji hint no longer claims
  upload is missing.

## Still owed (exact)

- Create: preset portrait bytes after create, PNG
  centre-square crop before upload (picked images
  go as-is in create and now settings alike), full
  model-picker popover, multi-computer create
  target, picked-image avatar preview bytes,
  drag-drop onto the preview.
- Settings: AvatarPicker preset portraits, model
  picker popover + account-instance picking +
  catalog reload, model display names in the pill,
  folder reveal in file manager (Copy still paints
  the path as a notice), Chat apps page named
  not-built. Picture upload assumes
  `pals.avatar.set` bumps the Pal version (the
  adopt guard); if a daemon answers the same
  version, the drawer keeps the old avatar paint
  until the list re-read moves it.
- Memory: scope menu is an in-flow floating panel
  under the card (no outside-press/Escape close;
  trigger toggle or a pick closes it) — the true
  anchored Select popover is still owed with the
  other settings selects. Delete confirm inline
  card, toast paint inline notice, Settings search
  entries (`memory-scope`/`memory-entries`) not
  wired.
- Parity % vs 6b5042c refs: no reference frame for
  these surfaces captured yet; seeded scenes are
  the capture target, no number claimed. Not
  release-ready: unsigned, no device test.

## Gate

CI linux green at 388d4bb (fmt `--check`, clippy
`--workspace --all-targets -D warnings`, full
`cargo test --workspace` incl. 3 new tests: scope
picker direct/same/unknown, `memory.changed`
clean-vs-dirty editor, avatar upload
queue/busy/settle/refusal; snaps). Local targeted
test run was stopped after CI went green — the
fresh worktree was still compiling dependencies
under lane contention (`CARGO_BUILD_JOBS=1`).
Seeded `settings-memory-scope` + `pal-settings`
snaps added to CI and eye-checked from the
artifact.

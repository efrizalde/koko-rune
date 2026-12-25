# Composer delta r32 — stash persistence + delete Undo

Finishes the r31 stash slice (`feat/composer-r31` 32d42dc,
docs/composer-r31.md) judged against v1 `3a8730e`
(`apps/gpuix/src/composer/stash.ts` + `shell/persist.ts`
read at that pin; repo pin on main still `04b022b`,
f568c48 landing in flight — stash behavior identical
at f568c48 and 3a8730e, verified by reading both).

## Audit of what r31 left incomplete

- Stash store was in-memory: every stashed prompt died
  with the window. v1 persists `koko.composer.stashes`
  on every add/remove (`publish` → `savePreference`)
  and loads at store creation.
- Delete named "Draft discarded" with no Undo
  (v1 `undoToast`).
- Still absent, verified in code this lane: whole
  project Folders dialog incl. `projects.roots.preview`
  existing-project flow (no roots surface anywhere in
  `src/`), composer paste secret catcher
  (`secret.rs` still only called from the terminal
  explain/fix hold in `rest.rs`), message/file quote
  chips, mention/reference chips in stash entries.

## Ported this lane

- `src/stash.rs` persistence: entries (text,
  attachments, quote chips with comments/intent/cwd/
  command/exit/omitted, thread id) serialize to
  own-KokoRune `composer-stashes.json` beside the
  other device-local prefs, never v1's `~/.koko`.
  Atomic temp-file + rename write (v1 persist);
  missing/corrupt file loads as an empty stash,
  malformed rows skipped, absent `quotes` (pre-chip
  entries, v1) reads as none, over-long file keeps
  its newest 100. Entry/quote id counters continue
  past loaded ids so nothing is reissued.
- Wiring (`src/main.rs`): load live-only in `setup`
  (seeded scenes keep an empty stash and write
  nothing — saves gate on a live client, same rule
  as onboarding completion); stash/restore/delete/
  undo all persist, and a failed write is named in
  the notice instead of pretending it stuck.
- Delete Undo: deleted entry + its place held, tray
  shows "Draft discarded · Undo · Dismiss" row even
  when the stash is now empty; Undo reinserts at the
  old position and persists; closing the tray or
  dismissing drops the offer (v1 toast expiry);
  a full stash refuses the Undo by name and keeps
  the offer.

## Leftovers (honest)

- Corrupt-file preservation: v1 persist moves an
  unreadable state file aside under a dated suffix
  and tells the user once; rune loads empty and the
  next change replaces the file.
- Per-environment stash files: v1 keys UI state per
  environment (remote `KOKO_URL` gets its own file);
  rune has one stash file in its own root, so a
  remote-override session shares the local stash
  (attachment asset ids may belong to another
  machine; v1 re-uploads on restore elsewhere —
  rune has no machine field on attachments yet).
- Composer paste secret catcher + held-key stash
  refusal, message/file quote chips, reference
  chips, whole Folders dialog: unchanged, own lanes.

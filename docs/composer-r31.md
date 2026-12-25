# Composer delta r31 — stash quote chips, secret catcher, folders

Judged against koko `f568c48` (main re-verified at lane start;
delta from `04b022b`, 113 commits). Record first, then port.

## Record: v1 delta vs rune before this lane

- **Stash quote chips (PR #1756).** v1 `StashEntry` gained
  `quotes?: Quote[]`: chips (comments included) ride the stash
  entry, clear from the composer on stash, restore with the
  prompt, refuse restore into another conversation
  ("That prompt has a quote for another conversation. Restore
  it there."), and a quote-only prompt previews its quote in
  the stash list. Rune had **no prompt stash at all** — only
  per-thread unsent drafts — and only terminal quote chips
  (message/file quotes still unported).
- **Secret catcher.** `apps/gpuix/src/composer/secretCatcher.ts`
  shrank 224 → 4 lines because the file **moved verbatim** to
  `packages/koko-client/src/secretCatcher.ts` (byte-identical,
  verified by diff; gpuix keeps a re-export shim so the phone's
  terminal explain hold shares it). No behavior was removed.
  Rune `src/secret.rs` already ports the catcher; its only
  caller is the terminal explain/fix hold. The composer paste
  catcher (held-key strip, store-to-env flow, stash refusal
  while a key is held) remains unported — pre-existing gap,
  unchanged by this delta.
- **Project folders (PR #1734/#1755).** v1 Folders dialog gained
  "Add a project…": pick existing same-machine projects, only
  each main folder joins, daemon preview refuses one that
  already reaches this project (`projects.roots.preview`,
  `existingProjectChoices`/`addExistingProjects` in
  `projectRoots.ts`, daemon `project_roots.rs` +82). Rune has
  **no project-roots/folders surface at all** — the whole
  dialog is missing, not just this flow. Not attempted here;
  it is its own lane.

## Ported this lane

- `src/stash.rs`: v1 stash store — 100-entry bound, full stash
  refuses instead of dropping the oldest, newest-first list,
  `stashPreview` (text → files → quote → "Empty prompt"),
  quote chips riding entries with comments, thread-fit check.
  Tests ported case-for-case from v1 `stash.test.ts`, including
  the new quote-only test.
- Composer wiring (`src/main.rs`, chord in `src/rest.rs`):
  ⌘⇧S stashes text + attachments + quote chips and clears the
  composer; refusals named with v1 copy (nothing to stash,
  uploading, full). Stashed-prompts tray above the pill
  (preview, timestamp/attachment meta, Restore, delete,
  "n of 100"), strip chip toggles it when non-empty. Restore
  stashes a draft in the way first and refuses a quote tied to
  another conversation, entry kept. Failed attachments ride
  name-only and restore as failed chips, never faked ready.

## Leftovers (honest)

- Stash persistence: v1 persists `koko.composer.stashes`;
  rune store is in-memory this lane.
- Mention/reference chips in stash entries (v1 `references`):
  rune composer has no reference-chip store to ride yet.
- Composer paste secret catcher + held-key stash refusal.
- Message/file quote chips (only terminal chips exist).
- Whole project Folders dialog incl. existing-project flow.
- Delete undo toast (v1 `undoToast`): delete names
  "Draft discarded" but offers no undo yet.

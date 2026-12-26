# Spoken results r44 (v1 9f61367 delta slice 10)

Base `origin/main` b5e628e, branch `feat/spoken-r44`.
Judge: v1 `9f61367` (v0.5.1) `*Spoken.ts` + tests, read
from source. Delta: `docs/v1-9f61367-delta.md`
"Accessibility spoken results — what is owed".

## Seam verdict: Rune has one

The delta doc guessed no live-region seam; that is wrong
at the pinned rune rev `447f8e0`:

- `El::role("status")` is a polite live region and
  `El::live_region(LiveRegion::Polite)` states it
  explicitly (rune-el a11y roles catalog: `status` =
  polite, `alert`/`log` also mapped).
- rune's default features include `accessibility`
  (a11y-tree + OS bridges), so the tree reaches the OS
  screen reader in the shipped build.
- Already in use: palette announcer in `src/rest.rs`
  (`palette_spoken`, ported r42, verified identical to
  v1 9f61367 `paletteSpoken.ts` case-for-case).

So there is no framework gap to name. The remaining debt
is per-surface wiring, not a seam.

## Ported (`src/spoken.rs`, pure + v1 tests verbatim)

28 v1 modules for surfaces koko-rune has; palette was
already done (above), so 29 of the delta's named set:

- Pickers: `modelPickerSpoken`, `kit/branchSpoken`,
  `environment/branchChoicesSpoken`,
  `settings/selectSpoken`, `settings/themePickerSpoken`
  (project picker is under dialogs in v1, below).
- Settings search: `settingsSpoken` — **wired**:
  zero-size `settings-announcer` status element in the
  settings nav (`src/settings.rs`), same pattern as the
  palette announcer, geometry unchanged.
- Dock (9): activity, agents, artifacts, diffFiles,
  linkedItems, map, projectPane, review, tasksPane.
- Dialogs (12 modules, 13 functions): addSecret,
  exportThread, foldersBrowser, folders, goal,
  groupProject, newProject, projectPicker,
  reportProblem, repositories (+addRepositories),
  snooze, worktreeCleanup.

Every v1 test case is ported with its expected string
verbatim (silence cases included). JS truthiness edges
kept: empty-string action/creating falls through,
repository name is the last `/` segment, one trailing
ellipsis stripped in groupProject, blockers may end on
an ellipsis in worktreeCleanup.

## Owed

- Announcer wiring for the 27 unwired lines: each
  surface adds the same zero-size
  `role("status")` + `live_region(Polite)` element fed
  by its `spoken.rs` function once its render state
  (counts/loading/empty text) is threaded through.
  Module carries an `expect(dead_code)` naming this.
- The other ~68 v1 spoken modules (composer completion,
  pals, settings pages, pulls, sidebar, terminal, …)
  arrive with their surfaces / later lanes; not ported
  blind, per the delta doc.
- No parity-number effect (invisible in seeded snaps);
  no screen-reader device test yet — behaviour claim is
  copy-exact by test, announcement itself unverified on
  Windows Narrator.

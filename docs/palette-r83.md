# Palette r83 (vs koko `4dcaca7` v0.5.8)

Base `e45db3e`, branch `feat/r83-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`); closes the last owed item in
`docs/palette-r82.md` that is not blocked on a missing
model.

## Landed

- **Non-thread meta paints v1's size and ink.** v1
  splits the trailing meta: the task key and the theme
  meta (Toggle theme's Switch to light/dark, the
  active preset's Active) are `Label size={10}`, the
  project path is `size={12}`, and all three are
  `muted(t, 0.79)`. koko-rune painted every non-thread
  meta at 12 in `dim(0.55)` — the task key and theme
  meta a size too large, and the ink the raw fraction
  instead of the muted ink scaled by it (stronger than
  v1, as thread meta already avoided). The paint arm
  now takes its size from `palette_meta_size` (Tasks /
  Themes 10, everything else 12 — Suggested and Notes
  carry no meta text, keys or nothing, so their size
  never paints) and its ink from `t.muted(0.79)`,
  matching the thread-meta arm beside it. Seeded
  palette scene unchanged: the visible Suggested rows
  carry keys or empty meta.

## Still owed (honest)

- Space tile is the initials arm only (no `logo`
  model); space caps ignore macOS/rebound chords.
- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no dialog yet —
  rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist (incl. v1's hardcoded `⌘N` on New note while
  on the notes page); pending-child arm of
  `canMarkUnread`.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone.
- Themes group still omits v1's Live background row
  (waits for the live backdrop slice).
- The breathing animation on WorkingGlyph is not
  painted (still glyph, as in the sidebar).
- Thread rows name no machine while the scope spans
  machines (federation slice, with the machine filter).

## Verification

`cargo fmt` on the touched file; new test
`palette_meta_sizes_are_v1s` (Tasks/Themes 10,
Projects/Suggested/Notes 12). Targeted test and clippy
results in the lane return; full gates left to CI per
lane rules (1.5 shared CPUs, 12 lanes).

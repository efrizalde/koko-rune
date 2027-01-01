# Palette r80 (vs koko `4dcaca7` v0.5.8)

Base `16f9f75`, branch `feat/r80-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`); r79's owed items are all blocked on
missing models (space logo, thread-switcher MRU,
folders/repositories dialog, notes/pulls pages,
pending-child signal, live backdrop, nav-history
thread ids), so this closes the next real gap found
beside them in `threadItems`.

## Landed

- **Thread-row trailing meta is v1's.** v1 paints, per
  thread row, the project name right-set in 96px at
  12 `muted(t, 0.79)` and `relativeTime(updated_at)`
  right-set in 40px at 10; archived rows lead with an
  Archived pill (18 tall, radius 9, hairline border,
  10px label) before the same pair. koko-rune painted
  the project name alone at 12 `dim(0.55)`, no time,
  no pill, and recents read "Recents" where v1
  `projectName` reads "Free chat". `PaletteItem` now
  carries `archived`; `palette_thread_meta` resolves
  (pill, project, `relative_when(updated_at)`) for
  Threads rows and the paint arm lays out v1's widths.
  Free-chat project threads and recents name "Free
  chat" in meta and keywords, as v1. Seeded palette
  scene unchanged: thread rows sit below the fold and
  seeded rows carry no `updated_at`.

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
`palette_thread_rows_carry_v1_trailing_meta` (project
row meta/keywords, recents Free chat, Suggested rows
carry none, archived row flags the pill with the same
project/time). Targeted test result in the lane
return; full gates left to CI per lane rules (1.5
shared CPUs, 12 lanes).

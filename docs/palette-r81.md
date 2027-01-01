# Palette r81 (vs koko `4dcaca7` v0.5.8)

Base `2b9ea82`, branch `feat/r81-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` plus
`kit/highlightRing.ts` at `4dcaca7` (via `gh api`);
r80's owed items are all blocked on missing models
(space logo, thread-switcher MRU, folders/repositories
dialog, notes/pulls pages, pending-child signal, live
backdrop, nav-history thread ids, federation), so this
closes the next real gap found beside them in the row
paint.

## Landed

- **Current rows paint v1's background.** v1 marks the
  open thread's row (`current: thread.id ===
  selectedId`, on active, archived, and message-hit
  rows alike) and the active theme preset
  (`current: def.id === activeThemeId`), and
  `rowHighlightStyle` paints highlighted and current
  rows the same `--sidebar-accent-active` wash, the
  2px ring only on the highlighted row, so Enter's row
  and the open thread stay tellable apart.
  koko-rune painted the wash on the highlight only;
  the open thread and active theme were
  indistinguishable from plain rows once scrolled to.
  `PaletteItem` now carries `current`, resolved by id
  against the selected thread (none on the new-chat
  surface, as v1's `selectedId`) and by catalog id for
  theme presets; the paint arm fills
  `highlighted || current` with the existing measured
  wash and keeps the ring highlight-only. Seeded
  palette scene unchanged: thread and theme rows sit
  below the fold.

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
`palette_current_rows_are_v1s` (exactly the open
thread + active theme current, archived row current
by id, new-chat surface keeps only the theme).
Targeted test result in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs, 12 lanes).

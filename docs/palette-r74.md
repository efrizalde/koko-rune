# Palette r74 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `1f92ca2`, branch `feat/r74-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), history rows; r73 doc named this gap.

## Landed

- **Go back row gating.** v1 lists `go-back` only when
  Settings is open (Back closes it) or back history can
  move (`canMoveNavHistory(history, -1, isNavEntryValid)`);
  koko-rune painted it unconditionally, a dead row on a
  fresh surface. It now gates in `palette_items_counted`:
  Settings open, or a `nav_back` entry naming a surface
  other than the current one (`go_back` skips
  current-surface entries, so a stack of only those
  cannot move and paints no row). The same
  movable-entry rule tightens `go-forward`, which
  previously painted for a current-surface-only forward
  stack its own action would skip.
- **Seeded palette scene keeps the row.** The palette
  ref paints Go back, so `seed_rest` scene 0 now seeds
  the previous thread as a back entry; the seeded snap
  rows are unchanged.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no
  folders/repositories dialog for an existing project
  here yet — rows would be dead, so not listed).
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread`.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork; space rows keep plus/pencil
  glyphs, not v1's `SpaceLogo`/`renameSpace` artwork,
  and their caps ignore macOS/rebound chords.
- History validity here is surface-identity only; v1
  `isNavEntryValid` also drops entries whose thread is
  gone — `NavEntry` carries a flat index, not a thread
  id, so that arm needs the history model first.

## Verification

`cargo fmt`; extended `palette_page_gating_matches_v1`
(no Go back empty/current-only, paints with a movable
entry and in Settings, Go forward hidden in Settings),
`palette_suggested_matches_v1_order_and_actions` seeds
a movable back entry for the ref order and asserts a
current-only forward entry paints no row. Targeted
test/clippy results in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs, 12 lanes).

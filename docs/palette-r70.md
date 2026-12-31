# Palette r70 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `83b0844`, branch `feat/r70-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), owed item in `docs/palette-r69.md`.

## Landed

- **Page gating for five Suggested rows.** v1 gates
  Toggle right sidebar off notes/tasks ("Notes and
  Tasks have no dock"), Split right on
  `selectedId && page === 'home'`, Mark thread unread
  on `selectedId && canMark && page === 'home'`
  (`canMarkUnread`, `threadAttention.ts`: no
  parent/subagent/archived/awaiting-approval/failed),
  Next thread needing attention on home, Copy surface
  on home/pulls. koko-rune painted all five
  unconditionally. Now gated in `palette_items`.
  Mapping honesty: notes/pulls have no page here
  (notes is a dock tab on home, pulls has no surface),
  so Tasks is the only dock-less page, Usage keeps the
  dock row as v1 does, and home is the only Copy
  surface page. The pending-child signal in
  `canMarkUnread` has no local equivalent and is not
  faked. Seeded palette scene (home, selected idle
  thread) is unchanged.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread, space switch/rename inside
  Suggested (ours paint as a separate Spaces group
  below Projects), project rename/add/add-group/clone/
  folders/repositories. Go back paints unconditionally
  here; v1 gates it on back history (or Settings
  open) — needs a seeded back entry, a `src/main.rs`
  seed change outside this lane.
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread`.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork.

## Verification

`cargo fmt --check` on the touched file; new test
`palette_page_gating_matches_v1` (home shows all five,
Tasks hides all five, Usage keeps dock only, new-chat
hides Split/Mark, pending/failed/archived hide Mark).
No snap re-capture: seeded scene unchanged by
construction. Full test/clippy left to CI per lane
rules (1.5 shared CPUs, 12 lanes).

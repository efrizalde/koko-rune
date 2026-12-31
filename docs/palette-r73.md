# Palette r73 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `8e90eed`, branch `feat/r73-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` at `4dcaca7`
(via `gh api`), Suggested conditional rows.

## Landed

- **Settle/Snooze/Split row gating.** v1 lists
  `settle-thread` only for a selected thread on home
  that is not a coordinator and not
  running/awaiting-approval/archived; `snooze-thread`
  only for a selected thread on home that is not
  archived (running keeps it, Wake flip included);
  `split` only with a selected thread on home.
  koko-rune painted Settle/Reopen unconditionally
  (Tasks page, new chat, coordinator, running,
  archived all showed it), Snooze/Wake on any page
  and for archived threads (its own comment already
  promised archived surfaces get no row), and Split
  whenever home was showing even with no thread
  behind the selection. All three now gate exactly
  as v1 in `palette_items_counted`
  (`Status::Pending` is the awaiting-approval arm,
  `coordinator_project_id` the coordinator arm).
  Seeded palette scene is unchanged: its selected
  thread is idle, plain, on home, so Settle/Snooze/
  Split keep their slots and caps.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Switch to recent thread (needs the thread-switcher
  MRU), project folders/repositories (no
  folders/repositories dialog for an existing project
  here yet — rows would be dead, so not listed).
  Go back paints unconditionally here; v1 gates it on
  back history (or Settings open) — needs a seeded
  back entry, a `src/main.rs` seed change outside
  this lane.
- Notes/pulls page gating proper, once those pages
  exist; pending-child arm of `canMarkUnread`.
- Close pane glyph is the plain `X`, not v1's custom
  `closePane` artwork; space rows keep plus/pencil
  glyphs, not v1's `SpaceLogo`/`renameSpace` artwork,
  and their caps ignore macOS/rebound chords.

## Verification

`cargo fmt` on the touched file (a pre-existing
`src/transcript.rs` fmt drift reverted, untouched);
extended test `palette_page_gating_matches_v1`
(archived hides Settle/Snooze/Wake, running and
awaiting hide Settle but keep Snooze, coordinator
hides Settle only, Tasks page and new chat hide
both, settled+running hides Reopen). Targeted
test/clippy results in the lane return; full gates
left to CI per lane rules (1.5 shared CPUs, 12 lanes).

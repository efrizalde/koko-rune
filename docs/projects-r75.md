# Round75 projects: Recents root sort + Activity header border

Lane `feat/r75-projects` off `a86dc7e`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`sidebar/model.ts` (free-chat branch),
`sidebar/rows.tsx` (`cardHeader`/`ActivityHeader`),
`liveProgress.ts` + `packages/koko-client/src/liveProgress.ts`
(`byRecentLiveDesktop`/`byRecentLive`), read as
text via gh api, plus `docs/projects-r74.md`
remaining items. No parity % claimed vs 4dcaca7.

## Gaps fixed (v1 evidence at 4dcaca7)

1. Recents root order. r74 left "Recents root
   order is still list order (v1 sorts
   `byRecentLiveDesktop` before the cap)".
   `recents_nested_rows` now sorts the shown
   roots most-recent-first before capping at
   `MAX_PROJECT_THREADS`, so the cap keeps the
   newest roots rather than the first listed,
   and a newly-updated root (with its nested
   children) rises to the top. This ports the
   persisted half of `byRecentLive`:
   `updated_at` descending, stable on ties
   (v1's tiebreak is the same field). Not
   ported: the live run anchor
   (`LiveProgress`/`effectiveUpdatedAt`) that
   raises a running/awaiting-approval thread
   above its persisted time on first activity
   of a run — no local event tracker feeds it
   yet, so a running free chat rises only when
   its persisted `updated_at` moves.
2. Activity section header border. Noted in
   r73/r74, untouched until now: the header's
   `border_sides([1, 1, 1, 0])` while open
   dropped its left border (CSS order
   top/right/bottom/left). v1 `cardHeader`
   keeps left/right/top at 1 open or shut and
   drops only the bottom while open; the
   header now paints `[1, 1, open ? 0 : 1, 1]`.

Checked, not changed: the project card block
in `main.rs` paints `[1, 1, 1, 0]` plus a
separate 1px left hairline overlay (ref-measured
inset), which is not the Activity header and
stays as measured.

## Remaining

- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker: first-activity
  anchoring, state-change re-anchor, clear on
  turn end/disconnect) feeding Recents (and
  every other recent-ordered list).
- Child hold/Leave + visibility window +
  start-stamp sort, local children list,
  omitted counts and settled-by-settledAt
  order (no `older_at` field locally),
  activity-working/monitoring signals,
  manual-settled distinction, hover prefetch,
  Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed
  (main.rs).
- Settings>Projects remaining fields as
  recorded in `docs/settings-projects-r67.md`
  (members/roots/task_prefix/coordinator
  parse, cleanup worktrees, add/clone header
  actions, skeleton).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `recents_rows_nest_only_under_capped_shown_roots`
extended — list order pinned to recency order
for the existing cap/nesting assertions, then
the capped-out 9th root made newest paints
first with its child and caps the oldest shown
root. fmt run on the touched file. Targeted
test result is recorded in the lane return;
full compile/test/clippy is on CI for this
branch, no CI-green claim.

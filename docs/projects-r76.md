# Round76 projects: nested siblings in launch order

Lane `feat/r76-projects` off `a44d9e3`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`packages/koko-client/src/subagents.ts`
(`visibleSubagentThreads`), `delegations.ts`
(`childStartedAt`/`descendantsOf`), read as text
via gh api, plus `docs/projects-r75.md` remaining
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r75 left "start-stamp sort" owed: nested children
painted in list order in Activity, the project
cards, and Recents. v1 sorts the visible children
by start stamp before nesting
(`visibleSubagentThreads`: `startedOf` ascending,
id tiebreak; Recents re-sorts siblings in
`descendantsOf` by `childStartedAt`), so launch
order is stable whatever the daemon list order
and a row never moves when its state changes.

- `daemon::ThreadRow` now parses
  `child_started_at` as v1 `childStartedAt`:
  `delegation.started_at`, else
  `subagent.started_at`, else `created_at`
  (empty when the wire carries none).
- `Thread` carries it through `apply_lists`;
  seed/plain rows stay empty.
- `activity_children`'s `direct` sorts siblings
  by `(child_started_at, id)`; an absent stamp
  reads as the epoch, as v1 `timeOf(null)` does.
  This covers Activity, project cards, and
  Recents, which all nest through it. One
  deliberate approximation: where v1's
  `visibleSubagentThreads` has no `created_at`
  fallback (a child with no clock sorts first),
  the parsed stamp falls back to `created_at`,
  matching `descendantsOf` exactly and keeping
  launch order for clockless children.

## Remaining

- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker), child hold/Leave +
  visibility window, local children list,
  omitted counts and settled-by-settledAt order
  (no `older_at` field locally),
  activity-working/monitoring signals (noticed
  this round: a Projects/Recents root with a
  working child still offers Settle; v1
  `busyRoots`/`busy` blocks it in `model.ts`,
  only Activity is wired), manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split,
  worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `nested_siblings_paint_in_launch_order`
(newest-first list, id tiebreak on a shared
stamp, grandchild under its parent) and
`parse_lists_decodes_sidebar_rows_and_head`
extended (delegation clock over subagent clock
over creation, empty when absent). fmt run on
the touched files; ohmyrust audit `--changed`:
0 errors (pre-existing warnings only). No local
compile (cold target, shared CPUs); full
compile/test/clippy is on CI for this branch,
no CI-green claim.

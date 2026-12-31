# Round68 sidebar: snoozed group, row cap, Recents fold

Lane `feat/r68-sidebar` off origin/main `ff431ce`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/model.ts`, `sidebar/rows.tsx`,
`sidebar/marks.tsx`, `sidebar/worktreeGroups.ts`,
`packages/koko-client/src/snooze.ts`,
`harnessSwitch.ts`) plus the landed
`parity/sidebar/reference-4dcaca7/` frames
(selected light/dark, 1280x820; sparse checkout
excludes `parity/`, frames read from git objects).
Seeded selected-row metrics, the next-turn label
(`nextTurnListLabel`, Projects row 11px/max 96,
aria order) and worktree clusters
(`worktreeClusters`/`WorktreeRow` ink) already
match the judge and were not redone; no parity
number vs `4dcaca7` exists yet, none claimed.

## Gaps fixed (v1 evidence at 4dcaca7)

- Snoozed group (`model.ts` `buildRows`,
  `rows.tsx` `SnoozedRow`): snoozed threads sat
  in the plain list; now they leave it for a
  per-project Snoozed disclosure after the
  worktree clusters and before Settled, closed
  until opened, rows in `compareSnoozed` order
  (soonest wake, indefinite last, then most
  recent). Awaiting-approval rows and any
  filter/bell list flat, as v1; snooze wins
  over settled. Fold state survives list
  refresh like the settled fold.
- Plain-list cap (`model.ts`
  `MAX_PROJECT_THREADS = 8`, `rows.tsx`
  `MoreRow`): a project painted every thread;
  now 8 top-level rows paint (a nested child
  rides with, and is cut with, its parent),
  the rest behind a ghost "Show N more" /
  "Show less" row. Worktree clusters, Snoozed
  and Settled are never capped; a filter/bell
  lists every match. Recents caps at 8 too
  (v1 slices free chats, no More row there).
- Recents fold (`rows.tsx` `RecentsHeader`,
  `model.ts` free-chat branch): the header was
  inert with a fixed chevron; press now folds
  it (chevron follows, filter/bell forces
  open), and the header also paints for a
  free-chat draft with no recents yet (bell
  narrowing excepted), as v1.
- Disclosure ink (`rows.tsx` `OlderRow`,
  `NoThreadsRow`): Settled wore a pack-blue
  chevron, `dim 0.52` label and a count v1
  never paints; now muted 0.65 chevron /
  muted 0.58 label, no count, matching the
  Snoozed and Worktree rows. "No threads yet"
  drops `dim 0.52` for v1 muted 0.48.

## Remaining

- Coordinator exemption from the Snoozed group
  and the settle cap (no local
  `coordinator_project_id` field on sidebar
  rows), omitted/older daemon paging behind
  Show more (`omitted` counts), snoozed/older
  fold persistence across relaunch, Activity
  children nesting and the r67 remainder list.
- Seeded scenes unchanged: no seed project
  passes 8 rows, none is snoozed, Recents
  starts open. Not release-ready: unsigned,
  no device test.

## Gate

Unit: `plain_list_cap_and_snoozed_group_match_v1`
(cap cut + child, snoozed partition, wake
order). fmt run; compile/test/clippy on CI
(memory-tight lane).

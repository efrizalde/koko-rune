# Round87 projects: settled child leaves after the recent window

Lane `feat/r87-projects` off `d63e6eb`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`packages/koko-client/src/subagents.ts`
(`visibleSubagentThreads`, `childClock`,
`SUBAGENT_SIDEBAR_RECENT_MS`), `apps/gpuix/src/
sidebar/rows.tsx` (`ChildRow` hold) and
`sidebar/model.ts` (`dismissedChildren`), read as
text via gh api, plus `docs/projects-r86.md`
remaining items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

The r86 remaining list named the child hold/
visibility window as needing the `completed_at`
clock beside the status word. It still did:
Rune listed every finished child until the
reader dismissed it by hand. v1
`visibleSubagentThreads` keeps a child only
while it works, while it is being viewed, or
while it settled less than 1500ms ago
(`SUBAGENT_SIDEBAR_RECENT_MS`); a child settled
longer ago was not seen finishing and its row
never appears. Dismissed and archived rows stay
gone, and an ancestor of a kept row is kept so
the kept row never jumps to the top level.

- `daemon::ThreadRow::child_completed_at`: the
  settle stamp, `subagent.completed_at` when a
  subagent record rides the row (v1 `childClock`
  gives that record the clock outright, no
  delegation fallback), else
  `delegation.completed_at`; empty otherwise.
  Rides into `Thread::child_completed_at` beside
  `child_status`, as that word does.
- `child_visible` (`src/projects.rs`): working,
  viewed, or settled within 1500ms (fractional
  ms kept) lists; dismissed/archived does not.
- `visible_children`: the visible rows plus
  their non-dismissed ancestor children; wired
  into Activity, Projects (`project_nested_rows`,
  orphan included) and Recents
  (`recents_nested_rows`) child collection, so
  a settled child leaves every surface at once
  and stops counting toward toggles/busy roots.

Known approximations: a child with no readable
settle stamp keeps listing (v1 drops a child
with no clock record; Rune cannot tell that
from a seed/plain row or an older daemon, and
hiding those would blank seeded scenes). The
600ms hold + Leave collapse animation is not
ported; the row leaves when the window ends.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface) still offers Settle
  where the stamp is absent; Projects/Recents root-row
  mark dim 0.6 (`src/main.rs` thread rows, shared).
- Live run anchor for recent-activity ordering,
  omitted counts in the remaining surfaces,
  monitoring signal, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split, project
  favicon plate on `ProjectMark`.
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `settled_child_leaves_after_the_recent_window`
(recent edge at 1499/1500ms, viewed/working stay,
archived gone, no-stamp fallback, ancestor keep,
dismissed ancestor, old orphan hidden) and the
`parse_lists` row assertions for the settle
stamp's precedence. fmt, clippy, and targeted
test results are recorded in the lane return; no
parity % claimed here beyond that evidence.

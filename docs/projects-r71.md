# Round71 projects: child Dismiss reveal + dismissed store

Lane `feat/r71-projects` off origin/main `5c0401f`.
Judge: koko v1 `4dcaca7` (v0.5.8), `sidebar/rows.tsx`
(`ChildRow`, `dismissChild`), `sidebar/model.ts`
(`dismissedChildren`), `nav/store.ts` (`dismissed`),
`motion/actionGlyphs.ts` (`dismissThread` =
`archive-x`, Line artwork) and koko-client
`subagents.ts` (`visibleSubagentThreads`), all read
as text via gh api, plus `docs/projects-r70.md` owed
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r68-r70 nested Activity children under their root
with folds, but a finished child row could never
leave by hand: no Dismiss reveal, no dismissed
store. v1 `ChildRow` reveals a single Dismiss
button (`archive-x`, 15px glyph, label/tooltip
"Dismiss", trailing inset right 2) on hover while
`canLeave` — not working, not selected, no nested
children — swapping out the result glyph. Pressing
records the id in nav `dismissed` (session-only,
starts empty); `visibleSubagentThreads` then drops
it from the list whole. `dismissedChildren` keeps
two exceptions: the child being viewed stays
listed, and a child that works again returns — a
dismissal ends its last run, not the child.

- `Ui.dismissed_children` is that store;
  `can_dismiss_child` / `child_dismissed` port the
  two predicates (working = Running/Pending, as
  r69's `child_working`).
- The child row reveals Dismiss on hover under
  `canLeave`; pressing records the dismissal and
  selects nothing.
- `activity_list` drops dismissed children before
  busy classification and tree building, so a
  dismissed row paints nowhere, counts in no
  toggle label, and moves no root — until viewed
  or working again.

Not ported here: the timed hold (600ms check hold
from `completed_at`, then the `Leave` collapse
that calls `dismissChild` on its own) and the
child visibility window around it
(`visibleSubagentThreads`: working / selected /
settled <1500ms — needs child start/completed
stamps Rune does not parse), tree rails,
Projects-view nested rows (main.rs `thread_row`,
which in v1 reads the same dismissed set).

## Remaining

- Child hold/Leave + visibility window + start-
  stamp sort, tree rails, local (non-remote)
  children list, omitted counts and
  settled-by-settledAt order (no `older_at` field
  locally), activity-working/monitoring signals,
  manual-settled distinction, hover prefetch,
  Reveal fade, `threads.unread.set`, card-press
  split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md` (members/roots/
  task_prefix/coordinator parse, cleanup worktrees,
  add/clone header actions, skeleton).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `dismissed_child_leaves_until_viewed_or_working`.
fmt run on the touched file; targeted test locally,
compile/clippy full gates on CI (shared CPU).

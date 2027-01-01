# Round77 projects: busy roots offer no Settle in Projects/Recents

Lane `feat/r77-projects` off `21914ef`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/model.ts` (`buildRows`),
`apps/gpuix/src/sidebar/rows.tsx` (hover reveal),
`apps/gpuix/src/sidebar/activity.ts`
(`activityRows`), and
`packages/koko-client/src/delegations.ts`
(`isChildWorking`), read as text via gh api, plus
`docs/projects-r76.md` remaining items. No parity %
claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r76 left "activity-working/monitoring signals"
owed, noting a Projects/Recents root with a
working child still offered Settle; only Activity
was wired. v1 blocks it in every view:

- Projects: `buildRows` collects
  `busyRoots = shownChildren.filter(isChildWorking)
  .map(child => child.parent_thread_id)` and
  `settleOf` returns no settle stamp for a busy
  root (settled rows still reopen first).
- Recents: the same over the visible descendants
  of the capped roots (`busy`).
- `rows.tsx` hover: snoozed wakes, else the
  settle/reopen stamp, else Archive outside
  Activity — so a busy Projects/Recents root
  offers Archive, not nothing. Activity
  (`activityRows` `canSettle`, same busy rule
  over the root walk) offers no second action.

`isChildWorking` is phases working/waiting,
which Rune's row status already spells
Running/Pending (`child_working`).

- `NestedRow` now carries `busy`: a direct child
  in the row's own list is working (v1 maps the
  working child's `parent_thread_id` only, so a
  working grandchild marks its own parent, not
  the root — unlike Activity's section signal,
  which walks to the root and is unchanged).
  `activity_children` stamps it for roots and
  descendants alike, so project cards and
  Recents, which both nest through it, agree.
- `hover_second_busy` no longer limits the busy
  block to Activity: busy + not snoozed/settled
  is `None` in Activity and `Archive` in
  Projects form. Snoozed (Wake) and settled
  (Reopen) still win first, as in v1.
- `hover_actions` takes the busy flag; its sole
  caller in `main.rs` (shared file, one call
  site) passes `nested.busy`. Rows painted
  without a `NestedRow` (Snoozed/Older groups)
  pass false, matching v1: snoozed rows wake
  and settled rows reopen regardless of busy.

Known approximation, unchanged from nesting
itself: busy reads children present in the
painted list, where v1 reads `nav.children` by
project; a working child filtered out of the
list does not block Settle here.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface, not this
  lane's file) still offers Settle for a busy
  root; v1's menu rides the same settle stamp.
- Coordinator hover in Projects still offers
  Settle; v1 `settleOf` returns undefined for a
  coordinator (Archive fallback), while Activity
  has no such check.
- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker), child hold/Leave +
  visibility window, local children list,
  omitted counts and settled-by-settledAt order
  (no `older_at` field locally), monitoring
  signal, manual-settled distinction, hover
  prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `busy_marks_direct_parent_only` (working
grandchild busies its parent, not the root; a
pending direct child busies the root) and
`working_descendant_moves_root_and_grandchild_attaches`
updated (busy Projects root now Archive, was
Settle). fmt run on the touched files. Targeted
test result is recorded in the lane return; full
compile/test/clippy is on CI for this branch, no
CI-green claim.

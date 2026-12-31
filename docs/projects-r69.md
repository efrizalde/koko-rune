# Round69 projects: working descendants move their root

Lane `feat/r69-projects` off origin/main `17815aa`.
Judge: koko v1 `4dcaca7` (v0.5.8), `sidebar/activity.ts`
read as text via gh api, plus `delegations.ts`
`isChildWorking`, `docs/refs-4dcaca7.md` (projects =
Settings revamp #2479, ported r67; remaining fields
need the `Project`/`ProjectRow` parse in main/daemon)
and `docs/projects-r68.md` owed items. No parity %
claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r68 attached direct children under their root, but
only direct ones, and the root classified as if the
children did not exist. v1 `activityRows` resolves
every visible child to its root through intermediate
children (16-hop cap, never promoted) and marks the
root `busy` while any descendant `isChildWorking`
(phases working/waiting = Rune Running/Pending):

- Grandchildren now paint under the root
  (`child_root_id` walk; a parent cycle or a chain
  past the cap attaches nowhere).
- A busy root lands in Working even when idle or
  settled; a failed busy root is blocked-Active.
  Snoozed (unless mentioned/pending) and pinned
  still win, in v1's order.
- A busy root offers no Settle hover action in
  Activity (v1 `canSettle` excludes `busy`); the
  pin stays, and the trailing reserve shrinks with
  the missing second action. Projects-view reveal
  is unchanged.

`activity_list` now collects children before
classifying roots, since busy is a whole-list signal.

## Remaining

- Child reveal Dismiss + dismissed-children store,
  children expand/collapse toggle and tree rails,
  local (non-remote) children list, omitted counts
  and settled-by-settledAt order (no `older_at` field
  locally), activity-working/monitoring signals,
  manual-settled distinction, hover prefetch, Reveal
  fade, `threads.unread.set`, card-press split,
  worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md` (members/roots/
  task_prefix/coordinator parse, cleanup worktrees,
  add/clone header actions, skeleton).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `working_descendant_moves_root_and_grandchild_attaches`.
fmt run; compile/test/clippy on CI (memory-tight lane).

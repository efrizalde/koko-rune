# Round70 projects: nested children fold, depth indent

Lane `feat/r70-projects` off origin/main `83b0844`.
Judge: koko v1 `4dcaca7` (v0.5.8), `sidebar/activity.ts`,
`sidebar/rows.tsx`, `sidebar/marks.tsx`, `nav/store.ts`
read as text via gh api, plus koko-client
`threadRows.ts` (`nestedThreadRows`) and
`subagents.ts` (`visibleSubagentThreads`), and
`docs/projects-r69.md` owed items. No parity %
claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r68/r69 attached every descendant under its root,
but painted them flat in list order at the depth-1
indent, with no way to fold a branch. v1 runs the
root + kids through `nestedThreadRows(kids,
sidebarExpanded, selected, () => true)`: depth-first
tree order, true depth, branches open until the
reader folds them, a folded branch's subtree hidden
and never promoted. `ChildRow` indents
`rowIndent(level) = 8 + 20 * level` (level capped
at 3); a root with children swaps its mark for the
disclosure chevron on hover (`showToggle`), a child
with children wears it always, on the parent stem.

- `activity_children` ports the row math: root
  facts + visible descendants (depth, direct child
  count, open), session-only `children_expanded`
  (v1 `sidebarExpanded`, absent = open in Activity).
- Child rows indent by depth; the toggle slot
  comes out of the indent so the mark never moves.
  Root toggle labels match v1 ("Collapse 2 nested
  threads of {title}"); child labels name agents /
  subagents as v1 does.
- Busy/section classification is unchanged: a
  folded working descendant still moves its root,
  as in v1 (busy reads every visible child, fold
  or not).

Not ported here: tree rails (`tree/Tree.tsx`
connectors), the child visibility window
(`visibleSubagentThreads`: working / selected /
settled <1500ms — needs child start/completed
stamps Rune does not parse) and its start-stamp
sort (children keep list order), Projects-view
nested rows (main.rs `thread_row`).

## Remaining

- Child reveal Dismiss + dismissed-children store,
  tree rails, local (non-remote) children list,
  omitted counts and settled-by-settledAt order (no
  `older_at` field locally), activity-working/
  monitoring signals, manual-settled distinction,
  hover prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded in
  `docs/settings-projects-r67.md` (members/roots/
  task_prefix/coordinator parse, cleanup worktrees,
  add/clone header actions, skeleton).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `nested_rows_fold_by_branch_and_keep_depth`.
fmt run on the touched file; compile/test/clippy
on CI (memory-tight lane, 12 lanes parallel).

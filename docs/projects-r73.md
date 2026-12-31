# Round73 projects: nested children in the Projects view

Lane `feat/r73-projects` off origin/main `8e90eed`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`sidebar/model.ts` (`buildRows`, `pushRow`,
`withTree`), `sidebar/rows.tsx` (`ThreadRow`
`showToggle`/`rowTree`, `ChildRow`, `ChildToggle`),
`sidebar/marks.tsx` (`rowIndent`), koko-client
`threadRows.ts` (`nestedThreadRows`) and
`subagents.ts` (`isChildThread`), all read as text
via gh api, plus `docs/projects-r72.md` owed items
and the `parity/r5/reference-4dcaca7/projects-*`
frames (no nested rows seeded there). No parity %
claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r68-r72 nested children under their root in
Activity, but the Projects view still painted a
nested (machine-tagged, parent-named) child as a
plain thread row 6px deeper: full-strength title,
status glyph, pin/archive hover reveal, no
connectors, no fold, and a dismissed child still
listed there. In v1 both views paint the same
`ChildRow` under its root — depth indent
`8 + 20 * depth`, quieter title, result glyph,
Dismiss-only reveal, tree connectors — the root
swaps its mark for the disclosure on hover and
leaves its stem below an open branch, a folded
branch hides its subtree, and the dismissed set
applies in both views.

- `project_nested_rows` (projects.rs) builds one
  Projects list's painted rows: roots in list
  order, children depth-first under their root
  (stored order between roots cannot strand a
  child), folded/dismissed branches hidden, a
  child whose parent is not in the list painting
  as an orphan child row at depth 0, connector
  facts (`last`/`rails`) on every row.
- The plain list, worktree clusters and the
  Settled group paint through it: children via
  `project_child_row` (the Activity child row
  shifted 8px so its mark hangs one indent right
  of the card's thread-row mark, stem under the
  root mark), roots via `thread_row` with their
  `NestedRow` for the hover toggle and the stem
  below. The plain-list cap counts painted
  top-level rows as before.
- The child row's machine badge is still absent
  (main.rs `machine_badge` is not shared with
  projects.rs yet), as in Activity.

Not ported here: local (non-remote) children in
the Projects list (still hidden at ingest),
Snoozed/Recents nested rows (still plain thread
rows), the timed hold + Leave collapse and child
visibility window, draw-in motion.

## Remaining

- Child hold/Leave + visibility window + start-
  stamp sort, local children list, omitted
  counts and settled-by-settledAt order (no
  `older_at` field locally), activity-working/
  monitoring signals, manual-settled distinction,
  hover prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md` (members/
  roots/task_prefix/coordinator parse, cleanup
  worktrees, add/clone header actions, skeleton).
- Noticed, not touched: the Activity section
  header's `border_sides([1, 1, 1, 0])` when open
  drops its left border (CSS order top/right/
  bottom/left); v1 `cardHeader` keeps
  `borderLeftWidth: 1` open or shut.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `project_rows_nest_children_under_roots`
(tree order from stored disorder, orphan depth 0,
folded root hides subtree, dismissed child
leaves, viewed dismissed child stays). fmt run
on the touched files. Targeted test result is
recorded in the lane return; full
compile/test/clippy is on CI for this branch, no
CI-green claim.

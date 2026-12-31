# Round72 projects: tree connectors for nested rows

Lane `feat/r72-projects` off origin/main `ea26ffd`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`tree/geometry.ts` (`flatTree`, `treeSegments`,
HAIRLINE/ELBOW/TICK_GAP), `tree/Tree.tsx`
(`treeLine`, hairline boxes), `sidebar/rows.tsx`
(`rowTree`, `ChildRow`/`ThreadRow` anchors),
`sidebar/model.ts` (`flatTree` over the row list,
rails bitmask), all read as text via gh api, plus
`docs/projects-r71.md` owed items. No parity %
claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r68-r71 nested Activity children with folds and
Dismiss, but painted no connectors: a child hung
in empty indent with nothing tying it to its
parent. v1 draws each row's slice of the tree:
outer stems that run on past the row, the branch
to the parent's stem (tee for a middle child,
the rounded elbow for the last, a break around
the chevron when the row has children of its
own), and the stem leaving below an open branch
from under its mark. The parent stem sits under
the parent's provider mark; each tick stops 3px
short of the child's mark glyph. Colour is
`treeLine` ink 0.22 light / 0.2 dark, a 0.5
hairline drawn as one side of a 2px box so it
snaps to one device pixel.

- `NestedRow` gains `last` + `rails`, computed in
  `activity_children` with v1's `flatTree` scan
  over the painted rows (a depth-0 row closes
  every level, so one root's group reads the same
  alone as in the whole sidebar list).
- `tree_segments` ports `rowTree` + `treeSegments`
  in Rune row coordinates: stem at `16 + 20 *
  level` (the child indent's mark centre, level
  capped at 3 as v1 `MAX_DEPTH`), anchor at the
  mark centre (23 root / 14 child), continuing
  pieces run through the 2px gap under the row
  so stems stay one hairline into the next row.
- Root and child rows paint the pieces over
  their fill, passive, after their content, as
  v1 `TreeLines` does. A folded or childless
  branch paints nothing below itself.

Not ported here: draw-in/leave motion
(`TreeMotion`, arrival stagger), the contrast
theme's 0.42 line (no Tokens contrast flag yet),
Projects-view nested rows (main.rs `thread_row`,
which in v1 wears the same connectors), the
timed hold + Leave collapse and child visibility
window from r71.

## Remaining

- Child hold/Leave + visibility window + start-
  stamp sort, local (non-remote) children list,
  omitted counts and settled-by-settledAt order
  (no `older_at` field locally), activity-
  working/monitoring signals, manual-settled
  distinction, hover prefetch, Reveal fade,
  `threads.unread.set`, card-press split,
  worktrees re-seed (main.rs).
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

Units: `tree_connectors_match_v1_geometry`
(elbow, toggle break + below stem, outer rail,
folded/childless root), connector facts asserted
in `nested_rows_fold_by_branch_and_keep_depth`.
fmt run on the touched file. The geometry test
also passed compiled standalone with rustc
(extracted pure logic, 1 passed), because local
`cargo clippy --tests -j2` starved under the
12-lane load and was killed after ~25 minutes
without a verdict; full compile/test/clippy is
on CI for this branch, no CI-green claim (main
clippy was unverified / possibly red at lane
start, and base clippy errors outside this
slice, if CI names any, are owed to their
lanes, not fixed here).

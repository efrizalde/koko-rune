# Round74 projects: nested children in Recents

Lane `feat/r74-projects` off origin/main `1f92ca2`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`sidebar/model.ts` (`buildRows` free-chat branch,
snoozed rows), `sidebar/rows.tsx` (`ThreadRow`
`showToggle`/`nested`, `ChildRow`), read as text
via gh api, plus `docs/projects-r73.md` owed items.
No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r73 nested children in the project cards and left
"Recents nested rows (still plain thread rows)".
Recents still painted a nested child as a plain
thread row 6px deeper, counted it against the
8-row cap, listed orphans, and ignored fold and
dismissal there. In v1 the free-chat branch caps
roots at `MAX_PROJECT_THREADS` first, then paints
each capped root's descendants as `ChildRow`s
(`descendantsOf`, depth-0 children dropped,
`defaultOpen: () => true`); the root swaps its
mark for the disclosure on hover but paints no
stem below (`nested: false`, `TreeLines` gated on
it), while the child rows carry the connectors.

- `recents_nested_rows` (projects.rs) builds the
  painted rows: first 8 shown roots in list
  order, children depth-first under their root,
  a child of a capped-out or absent root painting
  nowhere, folded/dismissed branches hidden (the
  same stores Activity and the cards read). A
  child rides under a shown root even when the
  filter/bell does not show the child itself,
  matching v1 children living outside the shown
  set. The header now paints only when a root
  (or a free-chat draft) does, so an orphan child
  alone no longer opens an empty Recents section.
- Recents paints children via `recents_child_row`
  (the Activity child row shifted 2px inside the
  list's 6px wrapper: root mark centre 24, child
  44, stem 24) and roots via `thread_row` with
  their `NestedRow` for the hover toggle.
  `thread_row` takes an explicit `stem` flag:
  project roots keep the stem below an open
  branch, Recents roots paint none.
- Checked, not changed: the Snoozed group stays
  plain thread rows — v1 `buildRows` snoozed rows
  carry `childCount: 0` and no children, so r73's
  "Snoozed still plain" was already v1-shaped;
  the stale comment saying otherwise is fixed.
- The child row's machine badge is still absent,
  as in Activity and the cards.

Not ported here: Recents root order is still
list order (v1 sorts `byRecentLiveDesktop` before
the cap), local (non-remote) children in Recents
(still hidden at ingest), the timed hold + Leave
collapse and child visibility window, draw-in
motion.

## Remaining

- Child hold/Leave + visibility window + start-
  stamp sort, local children list, omitted
  counts and settled-by-settledAt order (no
  `older_at` field locally), activity-working/
  monitoring signals, manual-settled distinction,
  hover prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs),
  Recents `byRecentLiveDesktop` root sort.
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md` (members/
  roots/task_prefix/coordinator parse, cleanup
  worktrees, add/clone header actions, skeleton).
- Noticed in r73, still not touched: the Activity
  section header's `border_sides([1, 1, 1, 0])`
  when open drops its left border (CSS order
  top/right/bottom/left); v1 `cardHeader` keeps
  `borderLeftWidth: 1` open or shut.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `recents_rows_nest_only_under_capped_shown_roots`
(cap before nesting, orphan and capped-out
root's child paint nowhere, unshown child rides
under a shown root, folded root hides subtree,
dismissed child leaves whole). fmt run on the
touched files. ohmyrust audit: 1 error, pre-
existing in untouched `src/settings.rs:9825`
(`PROD_UNWRAP`), none in the touched files.
Targeted test result is recorded in the lane
return; full compile/test/clippy is on CI for
this branch, no CI-green claim.

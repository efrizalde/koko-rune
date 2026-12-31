# Round70 sidebar: coordinator identity + exemption

Lane `feat/r70-sidebar` off origin/main `83b0844`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/model.ts` `buildRows`,
`sidebar/rows.tsx` `ProjectActions`/thread row,
`sidebar/marks.tsx` `CoordinatorMark`). No parity
number vs `4dcaca7` claimed; seeded scenes carry no
coordinator thread, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The owed coordinator exemption (r68/r69) had no
  field to read: `coordinator_project_id` was dropped
  at list parse, so a coordinator thread listed in
  daemon order, joined Snoozed/Settled like any
  thread, painted its raw title, and its project
  still offered Create coordinator.
- Now `daemon::ThreadRow` parses
  `coordinator_project_id` (blank drops) and
  `apply_lists` carries it onto the sidebar row and
  lists the coordinator first in its project (v1
  `buildRows` unshift; the rest keep daemon order).
- Exemption: `projects::snoozed_grouped` takes the
  coordinator flag (never groups), and Settled
  grouping skips it even with `older_at` on the wire
  (`settled_grouped` in the project card; plain list,
  count, disclosure and selected-open all read it).
  Settled ink no longer dims its title.
- Identity paint (v1 `rows.tsx`/`marks.tsx`): the row
  paints "Coordinator" (title and aria label) with
  the network mark at ink 0.76 in the provider-mark
  slot; the header Create-coordinator button paints
  only while the project has no coordinator (v1
  `hasCoordinator`). Mechanical `None` fills in
  `merged.rs`/`pals_ui.rs` test rows for the new
  field.

## Remaining

- Create-coordinator press still has no draft-purpose
  plumbing (v1 `newThread(id, 'coordinator')` →
  draft `purpose: 'coordinator'`; composer/send
  surface), thread-menu exclusions for coordinators
  (Never auto-settle, Migrate to project…), omitted/
  older daemon paging behind Show more (`omitted`
  counts), Activity children nesting and the r67
  remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `coordinator_lists_first_and_stays_plain`
(order + identity through `apply_lists`),
coordinator assert in
`plain_list_cap_and_snoozed_group_match_v1`, wire
parse asserts in
`parse_lists_decodes_sidebar_rows_and_head`.
rustfmt run on touched files; compile/test/clippy
on CI (memory-tight lane, no local suite).

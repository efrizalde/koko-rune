# Round77 sidebar: Activity Settled by settled stamp

Lane `feat/r77-sidebar` off origin/main `21914ef`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/activity.ts` `activityRows`,
`sidebar/model.ts` `buildRows`). No parity number
vs `4dcaca7` claimed; seeded scenes carry no settled
Activity rows, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- r67 left "settled-by-settledAt order" owed: the
  Activity Settled section listed in project/list
  order even while open, and `older_at` was dropped
  at list parse (only the `settled` bool rode), so
  no stamp existed to order by. v1 `activityRows`
  sorts an open Settled section by settledAt
  descending (manual mark `at`, else `older_at`);
  shut, it keeps list order behind its count.
- Now `daemon::ThreadRow` and the sidebar row carry
  `older_at` (blank/absent = empty), `apply_lists`
  prefers the daemon stamp and keeps a locally
  settled row's optimistic stamp until the daemon
  names one, and `settle_at` stamps/clears it like
  v1's manual mark, so a just-settled row leads at
  once. `activity_list` reorders Settled newest
  first only while `activity_settled_open`, stable
  for equal/missing stamps (missing reads oldest).
  Mechanical `older_at: String::new()` fills in
  `merged.rs`/`pals_ui.rs` test rows and main test
  rows for the new field; the `rest.rs` stamp is
  the one shared-file behaviour edit, justified
  above.
- Not changed: the Projects Settled group keeps
  list order, as v1's Older group does; a
  coordinator's manual-vs-`older_at` distinction in
  Activity (v1 exempts only the `inOlder` leg)
  still has no local field and stays owed — the
  settled bool still conflates the two.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts — the
  bounded first list + cursor merge it needs),
  manual-settled vs `older_at` distinction above,
  and the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `activity_settled_orders_by_settled_stamp`
in `src/projects.rs`; wire parse asserts beside
`keep_out_of_older` in
`parse_lists_decodes_sidebar_rows_and_head`.
Verification recorded in the lane report; full
compile/test/clippy on CI.

# Round79 sidebar: Settle stamp follows grouping, not the raw bool

Lane `feat/r79-sidebar` off origin/main `ffd21ee`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/model.ts` `buildRows` `settleOf`,
`sidebar/activity.ts` `activityRows`,
`sidebar/rows.tsx` dim/settleAction,
`nav/actions.ts` `setThreadSettled`). No parity
number vs `4dcaca7` claimed; seeded settled rows
group normally, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- r78 left settled ink and the hover/menu
  Settle-vs-Reopen stamp reading the raw `settled`
  bool. v1 stamps `reopen` only where the row is
  grouped settled: Projects `settleOf` reopens only
  an `olderIds` row (a filter/bell flat list has no
  Older group, a Snoozed-group row carries no
  stamp), Activity only a Settled-section row, and
  Recents alone reads raw `older_at`. `rows.tsx`
  dims on that same stamp (`settle === 'reopen'`).
  So a settled-but-exempt row (pinned,
  never-auto-settle, mentioned, unread, fresh
  failure, coordinator) painted dimmed with a
  Reopen hover/menu locally, where v1 paints it
  undimmed with Settle — and a settled coordinator
  in Activity stamped Reopen locally, Settle in v1.
- Now `projects::reopen_stamp` ports the stamp per
  form (Projects/Activity/Recents, flat under a
  filter/bell) and drives hover, menu and dim in
  both views; Activity `canSettle` also refuses a
  mentioned row, as v1. Pressing Settle on an
  exempt settled row settles in place
  (`rest::settle_at_to`, explicit direction; the
  palette toggle still reads the raw bool as v1
  `toggleThreadSettled`), and settling a failed row
  dismisses its claim at `last_seq` so it groups at
  once, as v1. The thread menu does not record its
  opening view, so an Activity-opened menu reads
  the Projects stamp (Recents rows are recognised
  by flat index and stamp raw).

## Remaining

- Manual-settled mark leg (r78): v1 Activity also
  settles a row via its `nav.settled` mark when the
  daemon answers without `older_at` (seq-matched,
  read, unmentioned, no attention filter); locally
  that mark still has no field, so such a row reads
  Active until the daemon stamp and the `inOlder`
  legs agree.
- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts — the
  bounded first list + cursor merge it needs), and
  the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: exempt-settled stamp cases in
`hover_second_matches_v1_reveal` (`src/projects.rs`:
never-auto-settle/unread/pinned settle again,
mentioned settles in Projects and is refused in
Activity, flat list never reopens, Recents raw,
coordinator Activity Settle) and the exempt menu
settle-in-place case in
`sidebar_thread_menu_acts_on_the_row_not_the_selection`
(`src/rest.rs`). Verification recorded in the lane
report; full compile/test/clippy on CI.

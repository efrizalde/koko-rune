# Round81 sidebar: Live activity + pending signals

Lane `feat/r81-sidebar` off origin/main `2b9ea82`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/model.ts` `buildRows`,
`sidebar/activity.ts` `activityRows`,
`sidebar/rows.tsx` `StatusGlyph`/`CollapsedStatus`,
`sidebar/statusLabel.ts`, `nav/remoteLive.ts`
`activityMaps`/`withRemote`, `nav/live.ts`,
`shared/state/sidebarOrganize.ts`
`threadMatchesFilter`, `packages/koko-client/src/`
`older.ts`/`threadAttention.ts`/`types.ts`). No
parity number vs `4dcaca7` claimed; seeded rows
carry no summaries, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The r67 remainder "failed+busy / activity-working
  / monitoring signals (no local fields)": the
  `threads.list` `activity` summaries were dropped
  at parse, so a thread with background work read
  idle everywhere — no Working section/filter, no
  working/monitoring glyph, Settle still offered —
  and a delegated agent waiting on the reader
  (`pending_child_request`) blocked nothing: the
  row could fold into Snoozed/Settled, wore no
  badge, and claimed no attention.
- Now `parse_lists` decodes the summaries
  (`state` working/monitoring, `pending_request` /
  `pending_child_request` approval/question; blank
  ids, unknown words and empty summaries drop) into
  `Lists.signals`, remote machines' riding
  `MachineLists`/`MergedLists`, and `apply_lists`
  folds them into `projects::Ui::activity`/`pending`
  whole per read, local ids winning (v1
  `activityMaps` + `withRemote`).
- Readers match v1: Activity sections (waiting
  blocks and wakes Snoozed, activity works, failed
  + activity is blocked-active), the Working filter
  (activity passes), Snoozed/Settled grouping (any
  waiting request holds the row out, v1 `buildRows`
  / `inOlder`), hover/menu Settle refusal
  (`canSettle` `!pending && !activity`; a settled
  row with activity still groups in Projects and
  reopens, as v1), the bell/palette/below-fold
  blocked claim for a waiting delegated agent (even
  through a settled row), the pending badge words
  ("Needs input" / "Pending approval" / "Pending")
  on root cue and child rows, glyph precedence
  (pending > working > failed > monitoring radar >
  unread > pinned) in both views, status words,
  recap suppression while background-working, and
  the folded project header's `CollapsedStatus`
  glyph. Shared-file edits are the signal plumbing
  only (`daemon.rs` parse, `merged.rs` carry,
  `main.rs` fold + row/header paint,
  `attention.rs`/`rest.rs`/`thread_cue.rs` readers).
- Named deviation: v1 re-reads activity on runtime
  task events between list reads (`live.ts`
  `scheduleActivity`, 600ms debounce); locally the
  signals refresh on the list reads the daemon
  client already makes, so a task starting between
  reads names itself at the next read, not sooner.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts — the
  bounded first list + cursor merge it needs), the
  activity re-read above, and the r67 remainder
  list (hover prefetch, Reveal fade, card-press
  split, worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `live_signals_match_v1_activity_and_pending`
(`src/projects.rs`: section/filter/grouping/hover/
glyph/badge/collapsed/merge), wire parse asserts in
`parse_lists_decodes_sidebar_rows_and_head`
(`src/daemon.rs`), status-label cases in
`thread_status_label_follows_glyph_precedence`
(`src/main.rs`). Verification recorded in the lane
report; full compile/test/clippy on CI.

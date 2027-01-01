# Round80 sidebar: Manual settled mark (`nav.settled`)

Lane `feat/r80-sidebar` off `16f9f75`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/activity.ts` `activityRows`,
`sidebar/model.ts` `buildRows` `settleOf`/Recents,
`nav/actions.ts` `setThreadSettled`/
`toggleThreadSettled`, `nav/store.ts`,
`nav/live.ts` prefs + `noteConfirmedThread`). No
parity number vs `4dcaca7` claimed; seeded rows
carry no marks, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- The r77–r79 remainder: v1 also settles a row via
  its `nav.settled` manual mark — written when the
  daemon's settle answer carries no `older_at` (a
  daemon too old for the field), persisted in prefs
  `settled` as `{seq, at}` — and locally that mark
  had no field, so a hand-settled never-auto-settle
  or coordinator row read Active in Activity, and
  after a relaunch against an old daemon nothing
  settled at all.
- Now `projects::Ui::settled_marks` carries the
  mark, persisted in sidebar prefs under v1's
  `settled` key/shape (junk drops on parse).
  Readers match v1 per form: Activity groups a
  live mark (seq-matched, read, unmentioned, no
  attention filter) into Settled even where
  `inOlder` exempts the row, and orders the open
  Settled section by the mark's `at` ahead of
  `older_at`; Projects/Recents stamp Reopen (dim +
  hover/menu) on the mark's mere presence, Projects
  even in a flat filter/bell list; the palette
  toggle reads presence too. Grouping in Projects
  stays `inOlder`-only, as v1.
- Lifecycle: recorded at the optimistic settle
  (hover/menu/palette, at the row's `last_seq`),
  deleted on reopen and on pin, dropped on a
  refused settle, and cleared by a list read that
  shows the daemon `older_at`, newer events past
  the mark, or a running/awaiting row (v1
  `noteConfirmedThread`). Named deviation: v1
  writes the mark only after the daemon answer
  proves no `older_at`; locally it is optimistic
  and the daemon stamp clears it on the next list
  read, so the settled state never waits on that
  answer — the observable grouping matches, the
  mark's brief overlap with a fresh daemon stamp
  does not paint differently. Pin-clear rides the
  press, not the list read, so a read racing the
  settle's own unpin cannot drop a just-made mark.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts — the
  bounded first list + cursor merge it needs), and
  the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `manual_settled_mark_matches_v1`
(`src/projects.rs`: live mark groups a
never-auto-settle row in Activity and stamps
Projects-flat/Recents, mentioned/attention/stale
marks group nothing but still stamp Projects,
prefs round-trip + junk drop). Verification
recorded in the lane report; full
compile/test/clippy on CI.

# Round78 sidebar: Settled grouping follows v1 `inOlder`

Lane `feat/r78-sidebar` off origin/main `86aba80`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`sidebar/model.ts` `buildRows`,
`sidebar/activity.ts` `activityRows`,
`packages/koko-client/src/older.ts` `inOlder`,
`threadAttention.ts` `attentionKind`). No parity
number vs `4dcaca7` claimed; seeded rows are
unsettled, so seeded paint is unchanged.

## Gap fixed (v1 evidence at 4dcaca7)

- Settled grouping read the `settled` bool alone
  (Projects: plus the coordinator exemption), so a
  daemon-settled row that still asks for the reader
  hid behind the Settled disclosure / Activity
  Settled section. v1 `inOlder` groups only a read
  idle row, or a failed row whose four-hour claim
  expired or was dismissed: pinned,
  `keep_out_of_older`, an unseen personal mention,
  running/awaiting-approval, unread idle
  (`attentionKind` done) and a fresh undismissed
  failure all stay in the main list, and the
  coordinator is exempt from the `older_at` leg in
  Activity too (it grouped there before).
- Now `projects::settled_grouped` ports `inOlder`
  whole (snoozed rows claim no attention, so their
  done/failed claim does not hold them out; Snoozed
  grouping still wins where it applies) and both
  the Projects card and `activity_section` read it,
  with the mention/dismissal signals they already
  carry. The pending-request signal has no local
  field yet; awaiting-approval status covers its
  own leg.

## Remaining

- Manual-settled mark leg (r77): v1 Activity also
  settles a hand-settled coordinator /
  never-auto-settle / fresh-failed row via its
  `nav.settled` mark (seq-matched, read, unmentioned);
  locally that mark still has no field, so such a
  row reads Active until the daemon stamp and the
  `inOlder` legs agree. Settled ink and the
  hover/menu Settle-vs-Reopen stamp for an exempt
  settled row likewise still read the bool.
- Create-coordinator draft-purpose plumbing
  (composer/send surface), omitted/older daemon
  paging behind Show more (`omitted` counts — the
  bounded first list + cursor merge it needs), and
  the r67 remainder list.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `settled_grouping_matches_v1_in_older` in
`src/projects.rs` (each exemption, failed
expiry/dismissal/revival, Activity Active for
mentioned/coordinator settled rows). Verification
recorded in the lane report; full
compile/test/clippy on CI.

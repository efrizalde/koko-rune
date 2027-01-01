# Round78 projects: coordinator hover offers Archive, not Settle

Lane `feat/r78-projects` off `86aba80`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/model.ts` (`buildRows`
`settleOf`), `apps/gpuix/src/sidebar/rows.tsx`
(hover reveal), and
`apps/gpuix/src/sidebar/activity.ts`
(`activityRows` `canSettle`), read as text via
gh api, plus `docs/projects-r77.md` remaining
items. No parity % claimed vs 4dcaca7.

## Gap fixed (v1 evidence at 4dcaca7)

r77 left "coordinator hover in Projects still
offers Settle" owed. v1 `settleOf` returns
undefined for a coordinator before the
older/settled reopen check, so a coordinator
carries no settle stamp in Projects whether
settled or not; `rows.tsx` hover then falls
through to Archive (snoozed still wakes first).
Activity's `canSettle` has no coordinator
check, so there it still settles/reopens.

- `hover_second_busy` (`src/projects.rs` only):
  after the snoozed/Wake case, a coordinator in
  Projects form is `Archive`. Busy, settled,
  running/pending, and Activity behavior are
  unchanged. Recents rows are free chats and
  never coordinators, so no Recents change.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface, not this
  lane's file) still offers Settle for a busy
  root; v1's menu rides the same settle stamp.
- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker), child hold/Leave +
  visibility window, local children list,
  omitted counts and settled-by-settledAt order,
  monitoring
  signal, manual-settled distinction, hover
  prefetch, Reveal fade, `threads.unread.set`,
  card-press split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `hover_second_matches_v1_reveal` extended
(coordinator Projects Archive idle and settled,
Wake when snoozed, Activity Settle/Reopen
unchanged). fmt run on the touched file.
Targeted test result is recorded in the lane
return; full compile/test/clippy is on CI for
this branch, no CI-green claim.

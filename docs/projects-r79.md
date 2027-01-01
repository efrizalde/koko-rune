# Round79 projects: a mention holds Activity's settle stamp and dim

Lane `feat/r79-projects` off `ffd21ee`.
Judge: koko v1 `4dcaca7` (v0.5.8),
`apps/gpuix/src/sidebar/activity.ts`
(`activityRows` `canSettle`, Settled section),
`apps/gpuix/src/sidebar/model.ts` (`buildRows`
`settleOf`, Recents stamp), and
`apps/gpuix/src/sidebar/rows.tsx` (hover reveal,
settled `dim`), read as text via gh api, plus
`docs/projects-r78.md` remaining items. No parity
% claimed vs 4dcaca7; no reference frames were
present in this checkout to eye-diff.

## Gap fixed (v1 evidence at 4dcaca7)

r78 left the monitoring signal and manual-settled
distinction owed; both still need wire/local
fields this lane does not own. The next gap with
its signal already local is the mention leg of
Activity's settle stamp, which Rune ignored:

- v1 `activityRows`: `canSettle` requires
  `!mentions[thread.id]`, and a mentioned row is
  held out of Settled (`inOlder`/manual legs both
  check mentions), so a mentioned group thread in
  Activity carries no settle stamp at all — hover
  is the pin alone, settled or not. `buildRows`
  `settleOf` and the Recents stamp have no mention
  check, so Projects still settles/reopens it.
  Snoozed still wakes first (`rows.tsx` reveal).
- v1 `rows.tsx` dim is `settle === 'reopen'`, so
  only Settled-section rows paint `settledInk`; a
  settled row held in Pinned/Active/Working by a
  pin, mention, or working child paints full ink,
  and rename undims like selection and hover.
  Rune dimmed on `th.settled` alone.

- `hover_second_mentioned` (`src/projects.rs`
  only): mentioned + Activity + not snoozed is
  `None` before the busy/settled legs;
  `hover_second_busy` stays as the unmentioned
  test wrapper and `hover_actions` keeps its
  signature, so the Projects caller in `main.rs`
  is untouched. `activity_row` passes
  its existing mention count to the hover cluster
  and the trailing reserve, so a mentioned row
  also stops reserving the second button's width.
- `activity_row` takes `settled_section` from its
  one caller and dims only there, undimmed by
  selection, hover, or rename.

## Remaining

- Context-menu Settle row (`src/rest.rs`
  `sidebar_menu_rows`, shared surface, not this
  lane's file) still offers Settle where the
  stamp is absent (busy root, coordinator in
  Projects, mentioned in Activity); v1's menu
  rides the same settle stamp.
- Live run anchor for recent-activity ordering
  (`LiveProgress` tracker), child hold/Leave +
  visibility window, local children list,
  omitted counts, monitoring signal (also blocks
  Settle and joins Working in v1; no local field),
  manual-settled distinction, hover prefetch,
  Reveal fade, `threads.unread.set`, card-press
  split, worktrees re-seed (main.rs).
- Settings>Projects remaining fields as recorded
  in `docs/settings-projects-r67.md`.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `hover_second_matches_v1_reveal` extended
(mentioned Activity `None` settled/idle/busy,
Projects Settle/Reopen unchanged, snoozed Wake
wins). fmt run on the touched file. Targeted
test result is recorded in the lane return; full
compile/test/clippy is on CI for this branch, no
CI-green claim.

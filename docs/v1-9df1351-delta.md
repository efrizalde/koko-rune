# v1 delta `8b581ff..9df1351`

17 commits (5 merges), 23 files. Latest main verified
2026-12-24 19:27 WIB: `9df1351fea01e33a70270113f2563670dce375ab`
(merge PR #1725, 2026-12-24T12:24:34Z). Version stays
0.4.4 (no version-file change in delta).

- PR #1719 claude steer completion: drivers preserve
  steered turns after tool diagnostics
  (`crates/koko-drivers/src/claude.rs` +61/-18); desktop
  transcript `running` rule: last turn only, not ended,
  thread running or (turn running and not continuation)
  (`Transcript.tsx` 1 line). User-visible: steered/
  continuation turns no longer show as still running.
- PR #1720 tool-activity line counts: shared counter in
  `packages/koko-client/src/toolDiff.ts` (+168/-16),
  `toolActivity.ts` slimmed; desktop `Turn.tsx`/
  `WorkRun.tsx` show edit line counts across providers
  (was provider-dependent). Mobile imports same counter.
  User-visible in transcript tool rows: +/- counts now
  present for every provider's edits.
- PR #1722 shield local dialogs: reconnect shield drops
  below local dialogs (What's new, crash/report) via
  `shieldPriority(card, localDialog)`; focus not pulled
  from them (`shell/Connection.tsx`, `shield.ts` + test).
  User-visible only while disconnected with such a
  dialog open.
- PR #1723 daemon macOS git stub: `koko-git` never
  spawns the macOS developer-tools git stub
  (`crates/koko-git/src/lib.rs` +240/-9, call sites in
  daemon files/github/note_staleness/settle). Daemon
  internal; bundled kokod picks it up via pin move.
  No wire change seen.
- PR #1725 mobile find queued sends: mobile find jump
  list includes queued/held sends (`findModel.ts`
  +55/-20, `FindInThread.tsx`). Mobile only; desktop
  find unchanged in this delta.

No seed/profile change; seeded capture scenes should be
unchanged except possibly transcript tool-row counts if
the fixture exercises non-Claude edits, and clock frames.

## Port owed (desktop, not in pin lane)

1. Edit line counts across providers in transcript tool
   rows — check rune counter vs new `toolDiff.ts`
   semantics (which tools/paths count, binary, renames).
2. Transcript running rule for continuation/steered
   turns (`!end && (threadRunning || (running &&
   !continuation))`).
3. Reconnect shield under local dialogs (What's new /
   crash / report) + focus retention.
4. Mobile find queued/held sends — mobile later, noted.
Daemon/driver/git-stub pieces ride the bundled-kokod
pin; no rune-side port.

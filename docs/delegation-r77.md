# r77 delegation remote finished-turn unread (judge koko 4dcaca7 v0.5.8)

Base `21914ef`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/remoteLive.ts` (a remote machine's
`turn_completed` with `stop_reason: completed` and
not `quiet` marks the thread unread in the same
`automaticUnread` record as a local finish, unless
the exact thread, id + machine, is open, the row is
unlisted, or it is a child; an idle compaction's
end passes silently via its own
`IdleCompactionTurns` follower, checked before the
switch), `nav/remoteLive.test.ts` ("a remote turn
that completes while another thread is open marks
it unread"; open/interrupted and quiet cases mark
nothing; a late end after archiving marks nothing),
`nav/live.ts` (the local rule this mirrors), and
`packages/koko-client/src/compaction.ts`
(`IdleCompactionTurns`: start remembered, capped
64, end consumed). Closes r76's owed remote
finished-turn unread: the relay socket dropped
`turn_completed` entirely, so a turn finishing on
another machine never marked its merged row unread
— and the persisted record, list seeding, and
frame sync were all local-only, so even a mark
could not have survived or cleared.

## Fixed

- **Remote finish on the relay socket**
  (`src/daemon.rs`): `remote_finished_of` names the
  thread only for a completed, non-quiet
  `turn_completed`; `idle_compaction_silent` is
  v1's follower (one for every other machine, cap
  64) checked before the fold, so a remote idle
  compaction's end marks nothing. The socket posts
  `Event::RemoteFinished` with its machine id.
- **One unread record** (`src/main.rs`): the event
  marks the listed row under that machine
  (top-level, unarchived, not the exact open
  thread) unread and inserts the id into the
  persisted `automaticUnread` set, exactly the
  local finish's record. List seeding of a newly
  listed row and the per-frame sync of present
  rows now cover remote top-level rows too (v1's
  record is id-keyed), so a remote mark reseeds
  after relaunch and reading the row clears it; a
  remote snooze wake's row mark now persists the
  same way. Shared-file edits are these two
  one-condition widenings plus the event arm.
- Tests: `remote_finished_names_only_completed_non_quiet_turns`
  (daemon: completed only, interrupted/quiet/blank/
  failed silent, idle start remembered and end
  consumed) and `remote_finished_marks_merged_row_unread`
  (main: listed remote row marks + persists,
  unlisted and child mark nothing, exact open
  thread stays read).

## Verification

- `rustfmt --edition 2024` on the touched files.
  Compile/test result recorded in the lane return;
  12 lanes on 1.5 shared CPUs, so CI on the pushed
  branch is the full gate. No parity number
  claimed; no seeded scene covers a remote finish.
  Not release-ready: unsigned, no device test.

## Owed

- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Problem-row fix buttons (r67).
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- Mention jump landing by `turn_id`/`message_id`
  (v1 `jumpToMention` + pin jump); the record now
  carries both, the local jump still lands by seq.
- Remote rows cannot be opened here, so a remote
  unread mark clears only when its row is read
  through whatever surface opens it; the mark
  itself now matches v1.

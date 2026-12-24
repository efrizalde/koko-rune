# Behavior lane r24 — archive + rename daemon writes

Base `50edf43` (origin/main), v1 judge `efrizalde/koko`
`04b022b` (v0.4.5, re-verified latest main at lane start).
Audit source: behaviors-left §1 (archive confirm and inline
rename were intent-only).

## v1 record

- Rename is `threads.update {thread_id, title}` (v1
  `nav/actions.ts` `updateThread`); there is no
  `threads.rename` RPC in either version.
- Archive is `threads.archive {thread_id}` (v1
  `archiveThread`), optionally with `seen_last_seq` from the
  listed row so unseen activity refuses it. The rune row
  model carries no per-thread `last_seq`, so the field is
  omitted (daemon treats it optional; older daemons ignore
  it). Naming it is owed with a row-seq model.
- Archiving the open thread leaves it on screen (v1).
- Rename success is silent in v1; failures toast.

## Landed (feat/behav-r24)

- `PaletteCall::Archive` / `PaletteCall::Rename` ride the
  existing palette outbox → daemon client path (same as
  settle/snooze/wake), with list refresh on success.
- Archive: palette command captures flat index + daemon id
  into the confirm dialog; confirm queues live, the sidebar
  row drops only on the daemon settle (open thread stays
  showing, selection clamps), a refusal keeps the row and
  the notice names it (`Archive failed: …`, incl. the
  new-activity refusal). Seeded/no-id rows drop locally.
  No Undo toast yet (no toast surface; notice pill only) —
  `threads.unarchive` Undo remains owed.
- Rename: optimistic title, live `threads.update {title}`
  queued; refusal or offline settle restores the previous
  title and names it (`Rename failed: …`). Unchanged/empty
  titles send nothing; seeded rows rename locally only.
  F2 entry still owed (palette command is the entry).
- Confirm dialog no longer records its intent twice (plain
  confirms pushed the intent in two branches).

## Gate

Unit test `archive_and_rename_queue_live_and_roll_back`
(seeded/live/unchanged/refusal/settle-drop), fake-daemon
`palette_session_against_fake_daemon` extended with rename
+ archive wire-param asserts, seeded rename scene test
updated (no intent recorded).

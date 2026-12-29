# Composer basics + protocol fields — r61 lane 11

Base `feat/pin-fcd3d08` (`032b233`), v1 text at
`fcd3d085dfb9362fca12b9713cb0e4eb4f1eea8f`.
Behaviors-r60 gaps 8 + 9 (delta slices 9, 6.2-6.4).
Pal mentions in the composer are lane 3's, untouched.

## Composer basics (slice 9)

- **Queue-a-follow-up returns at once** (v1
  `composer/store.ts` `queueChain`/`chainQueued`):
  queueing clears the composer immediately, the
  optimistic row joins the tray, and delivery runs
  in the background. Ordering chain verified and
  kept: the daemon client command FIFO
  (`pending.pop_front` + sequential `run_command`,
  preserved across reconnect) delivers in
  submission order, so queued follow-ups chain
  behind earlier sends and a plain send submitted
  after them cannot jump them. Settles fold in
  submission order (`send_order`), so a queue
  settle never clears a plain send's state or
  yanks the open thread. A queue reload keeps
  still-delivering optimistic rows (v1
  `loadQueue` + `queueing`); tray actions reveal
  only once `queue.add` answered (v1 waits for
  delivery). Failure drops the row and returns
  the words/chips appended, never overwriting a
  draft typed meanwhile.
- **Account-name hover on the model picker** (v1
  `accountTip`): a non-default instance's account
  name shows as the chip's hover tip (disabled
  while the picker is open) and joins the
  accessible label as account, model, effort.
  Accounts read once via `providers.accounts.list`
  when a non-default instance is picked; unknown
  or default shows nothing, never a guessed slug.
- **Attachment names preserve the extension** (v1
  `composer/attachmentName.ts` ported as
  `src/attachment_name.rs`, v1 test cases carried):
  stem truncates, short extension stays whole,
  ellipsis hugs the stem. Applied to composer
  attachment chips at the 202px/13px sent-chip
  budget.

## Protocol fields (slice 6.2-6.4)

- **`events.lagged` named-subscription resync**
  (v1 `client.ts`): local and per-machine relay
  subscription ids are stored from the subscribe
  answers; a lag naming this socket resyncs it
  alone (relay: drop + refetch that machine's
  lists, which re-subscribes), a lag naming a
  gone/other subscription does nothing, unnamed
  (older daemon) keeps the old all-resync +
  lists refresh.
- **`snooze_client_now`** (v1 `snoozePatch`):
  timed snoozes (preset + custom) carry the
  client clock reading the deadline was computed
  on; indefinite and Wake send none.
- **`skills_only` picker** (v1 Completion
  `skillsOnly = !mention`): the `$`/`/` skill
  picker sends `include_other_agents: true,
  skills_only: true`.

## Named gaps

- Failed queued delivery restores into the
  composer; v1's "Not sent" pending block with
  Retry/Edit is not ported. Away-machine outbox
  fallback for queue delivery likewise owed.
- Attachment-name fit is on composer chips;
  transcript audio/file chips do not use it yet.
- Account tip reads accounts once per session;
  an account renamed mid-session shows the old
  name until restart.

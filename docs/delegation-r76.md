# r76 delegation snooze wake on live event (judge koko 4dcaca7 v0.5.8)

Base `a44d9e3`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/live.ts` (`handleLiveEvent` folds
`thread_created`/`thread_updated` through
`upsertThread`, which notes `snooze_woke_at` at
once — even for a thread no list names yet, per
`live.test.ts` "a live thread update carries its
wake marker through the same path"; inbound
records and children, `isChildThread` =
subagent/delegation present, return before the
note), `nav/remoteLive.ts` (a remote machine's
thread event patches the merged lists, so its
wake reminds the same way), and
`packages/koko-client/src/subagents.ts`. Closes
r75's owed wake-on-`thread_updated`: the marker
was only noted on list reads, so the reminder
lagged the refresh the event itself triggered —
and a wake for a thread the lists did not name
never reminded at all.

## Fixed

- **Wake on the event** (`src/daemon.rs`):
  `snooze_wake_of` reads `(id, title, woke_at)`
  from a `thread_created`/`thread_updated` event's
  thread, skipping inbound/subagent/delegation
  threads and blank id/marker, exactly v1's
  early returns. Both sockets post it: the local
  daemon as `Event::SnoozeWake` with no machine,
  a relay socket with its machine id.
- **One reminder path** (`src/main.rs`): r75's
  list-read block is now `note_snooze_wakes`,
  shared by `apply_lists` and the new event arm,
  so once-per-snooze (`snoozeWokeSeen`), selected
  silent (id + machine), 8s toast, and unfocused
  local-only OS post behave identically whichever
  sighting comes first; the refresh after the
  event sees the same marker and stays silent.
  Row unread is now keyed by id + machine alone
  (v1's unread record is id-keyed), so a wake
  arriving before its row still marks the
  persisted `automaticUnread` record and the row
  paints unread when the refresh lands it.
- Tests: `snooze_wake_event_names_only_listed_threads`
  (daemon: kinds, inbound/child silence, blank
  marker) and
  `snooze_wake_event_reminds_before_any_list_read`
  (main: unlisted local wake marks + toasts once,
  repeat and same-id remote stay silent, remote
  wake toasts without the local record).

## Verification

- `rustfmt` on the touched files; `ohmyrust
  audit --changed` 0 errors. No local
  compile/test: 12 lanes on 1.5 shared CPUs, so
  CI on the pushed branch is the gate (recorded
  in the lane return). No parity number claimed;
  no seeded scene covers a wake marker. Not
  release-ready: unsigned, no device test.

## Owed

- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Problem-row fix buttons (r67).
- Remote machines' finished turns marking unread
  (v1 `remoteLive.ts` writes the same
  `automaticUnread` record); a remote wake now
  toasts + marks its row unread session-only, but
  the persisted record stays local-only, and remote
  rows cannot be opened here.
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- Mention jump landing by `turn_id`/`message_id`
  (v1 `jumpToMention` + pin jump); the record now
  carries both, the local jump still lands by seq.

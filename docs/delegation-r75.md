# r75 delegation snooze deadline wake (judge koko 4dcaca7 v0.5.8)

Base `a86dc7e`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/live.ts` (`noteSnoozeWake`: a deadline
wake `snooze_woke_at` resurfaces as unread with at
most one reminder per snooze, however many restarts
or list reads see the marker; the exact selected
thread, id + machine, records it silently; toast
`Snooze ended: {title}` 8s with Open; Prefs
`snoozeWokeSeen` in the same document as `unread`),
`nav/wake.ts` (`followSnoozeWakes` scans the listed
threads; `snoozeWakeOsNotice`: OS post only while
unfocused and never for another machine's thread,
id `snooze-woke:{id}:{woke_at}`, title the thread,
body `Snooze ended`), `nav/store.ts`
(`snoozeWokeSeen: Record<string, string>`), and
`shell/agentToasts.ts` (the wake notifier is not
gated by the agent-notification switches: it is the
user's own reminder). Closes r74's owed
`snoozeWokeSeen` persistence + deadline-wake
reminder: `snooze_woke_at` was not parsed at all,
so a timed snooze ending resurfaced the row with
no unread mark and no reminder, where v1 reminds
exactly once per snooze even across a relaunch.

## Fixed

- **Wake marker on the wire rows**
  (`src/daemon.rs`, `src/main.rs`): `ThreadRow` and
  the sidebar `Thread` carry `snooze_woke_at`
  (trimmed, blank reads absent), like v1's
  `threadKey` field. Test constructors in
  `src/merged.rs` / `src/pals_ui.rs` gain the field.
- **Once-per-snooze fold** (`src/attention.rs`):
  `note_snooze_wake` is v1's guard — true only the
  first time a thread's marker is seen, a later
  snooze's new marker notes again, blanks never do.
- **Persisted seen record** (`src/projects.rs`):
  `snoozeWokeSeen: {id: woke_at}` rides the
  existing `sidebar-prefs.json` load/persist path
  beside `unread` / `mentionReminders` /
  `attentionDismissals` (keys sorted via `BTreeMap`
  so the poll dedupe string is stable); blank ids
  and non-string markers drop on read. Seeded
  scenes still neither read nor write it.
- **Reminder on list reads** (`src/main.rs`
  `apply_lists`, v1 `followSnoozeWakes`): every
  listed thread carrying a marker is noted; a new
  marker on a non-selected thread marks its row
  unread (and the persisted `automaticUnread` set
  for a local thread), paints the 8s toast
  (`src/agent_toasts.rs` `show_snooze_wake`, id
  `snooze-woke:{id}:{woke_at}`, no body line like
  v1 — the toast card now skips an empty body), and
  posts the OS notice while unfocused, local
  threads only. The exact selected thread (id +
  machine) records silently. An OS click on
  `snooze-woke:…` opens the thread (the stamp's
  colons make the known-id prefix the parse).
- Tests: `snooze_wake_notes_once_per_marker`
  (attention), the r74 `attention_prefs_survive_relaunch`
  extended with `snoozeWokeSeen` round-trip + junk
  drop (projects), and
  `snooze_wake_reminds_once_and_selected_stays_silent`
  (main: selected silent, wake unread + 8s toast,
  same marker no repeat, new marker reminds again).

## Verification

- `cargo fmt` on the touched files; `ohmyrust
  audit --changed` 0 errors (195 pre-existing
  warnings repo-wide). No local
  compile/test: no shared target dir and 12 lanes
  on 1.5 CPUs, so CI on the pushed branch is the
  gate (recorded in the lane return). No parity
  number claimed; no seeded scene covers a wake
  marker. Not release-ready: unsigned, no device
  test.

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
- Wake markers arriving only on a `thread_updated`
  event between list reads (v1 `live.ts` notes the
  wake there too); here the next list read notes
  it, so the reminder can lag one refresh.

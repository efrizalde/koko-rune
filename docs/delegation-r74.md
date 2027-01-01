# r74 delegation attention prefs persistence (judge koko 4dcaca7 v0.5.8)

Base `1f92ca2`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/live.ts` (Prefs `mentionReminders` +
`attentionDismissals`, written in `persistPrefs`,
restored in `startLive` as
`parseMentionReminders(prefs.mentionReminders)` and
`prefs.attentionDismissals ?? {}`),
`nav/store.ts` (`attentionDismissals: Record<ThreadId,
number>`, "Dismiss all": the seq each waiting/failed
thread was dismissed at), and
`packages/koko-client/src/mentionReminders.ts`
(`MentionReminder` record incl. `turn_id` + `role`,
`parseMentionReminders` validation, total cap).
Closes r73's owed `attentionDismissals` /
`mentionReminders` persistence: both were session-only,
so quitting lost unsettled `@you` reminders and let
waved-off blocked/failed claims resurface, where v1
keeps both in the same prefs document as `unread`.

## Fixed

- **Persisted dismissals + reminders**
  (`src/projects.rs`): `prefs_json` writes
  `attentionDismissals: {id: seq}` (keys sorted so
  the poll dedupe string is stable) and
  `mentionReminders: [...]` (v1 keys and shapes)
  through the existing `sidebar-prefs.json`
  load/persist path, so every set/clear site (Dismiss
  all, reminder add/settle/dismiss-group) records on
  the next poll without its own save; seeded scenes
  still neither read nor write it. Dismissal junk
  (blank ids, non-integer seqs) drops on read.
- **Full reminder record** (`src/attention.rs`):
  `MentionReminder` gains v1's `turn_id` + `role`
  (`assistant` reply vs inbound `user` row), captured
  in `reminder_from_event` instead of dropped;
  `reminder_json`/`parse_reminders` mirror
  `parseMentionReminders` (malformed entries drop,
  non-array reads empty, newest 50 survive).
- Tests: `attention_prefs_survive_relaunch`
  (round-trip incl. turn/role, settle clears the
  record, junk drops) and
  `persisted_reminders_validate_like_v1` (round-trip,
  bad role/malformed drop, cap keeps newest).

## Verification

- `cargo fmt` on the touched files; targeted test
  and ohmyrust audit results recorded in the lane
  return; CI full gates on the pushed branch.
  No parity number claimed; no seeded scene covers
  relaunch prefs. Not release-ready: unsigned, no
  device test.

## Owed

- Warning-notice paint for the waiting-to-start
  line (r68; transcript lane).
- Problem-row fix buttons (r67).
- Remote machines' finished turns marking unread
  (v1 `remoteLive.ts` writes the same
  `automaticUnread` record); remote events do not
  reach this fold yet, and remote rows cannot be
  opened here.
- Daemon manual-unread marks
  (`threads.unread.set` with device id + read
  token, projects lane): until then the manual
  mark is this device's local record only, not
  synced, and another device's mark cannot show.
- `snoozeWokeSeen` persistence + deadline-wake
  reminder (same v1 Prefs document; no local
  `snooze_woke_at` handling yet).
- Mention jump landing by `turn_id`/`message_id`
  (v1 `jumpToMention` + pin jump); the record now
  carries both, the local jump still lands by seq.

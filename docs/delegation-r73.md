# r73 delegation unread persistence across relaunch (judge koko 4dcaca7 v0.5.8)

Base `8e90eed`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/store.ts` (`automaticUnread`: "this
device's own marks, kept with the nav prefs"),
`nav/live.ts` (Prefs `unread?: automaticUnread`,
written in `persistPrefs`, restored in `startLive`
as `automaticUnread: prefs.unread ?? {}`), and
`nav/manualUnread.ts` (the manual mark is the
daemon's; the local record is only the fallback
when the daemon lacks `threads.unread.set`).
Closes r72's owed unread persistence: r72 made a
finished turn mark its row unread, but the mark
was session-only, so quitting before reading it
lost the envelope, attention rank and below-fold
count v1 keeps.

## Fixed

- **Persisted finished-unseen marks**
  (`src/projects.rs`): `Ui::automatic_unread`, the
  relaunch record beside the fold sets, written
  to `sidebar-prefs.json` as `unread: {id: true}`
  (v1's prefs key and shape) through the existing
  prefs load/persist path; seeded scenes still
  neither read nor write it. Junk (non-true
  values, blank ids) drops on read, as the fold
  records do.
- **Seeding + sync** (`src/main.rs`): a newly
  listed local top-level row seeds `unread` from
  the record in `apply_lists`; a row already
  present keeps its session flag, so reading a
  thread never reseeds from a stale record. Poll
  syncs present local rows back into the record
  beside the card folds, so every set/clear site
  (live finish, select, sweep, settle, manual
  Mark unread) records without its own save, and
  a thread missing from a list keeps its mark
  like v1's prefs entries. The manual mark rides
  this record until `threads.unread.set` lands —
  v1's unsupported-daemon fallback, named in the
  field doc.
- Tests: `unread_prefs_survive_relaunch`
  (round-trip, present-row clear, absent thread
  kept, junk drops) and the seeding/clear
  assertions in
  `incomplete_thread_list_never_prunes_unnamed_rows`.

## Verification

- `cargo fmt` on the touched files; targeted test
  and ohmyrust audit results recorded in the lane
  return; CI full gates on the pushed branch.
  No parity number claimed; no seeded scene
  covers relaunch prefs. Not release-ready:
  unsigned, no device test.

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
- `attentionDismissals` / `mentionReminders`
  persistence (same v1 Prefs document, still
  session-only here).

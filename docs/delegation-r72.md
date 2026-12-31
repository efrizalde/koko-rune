# r72 delegation live unread mark + idle-compaction suppression (judge koko 4dcaca7 v0.5.8)

Base `ea26ffd`. v1 read at `4dcaca7` via `gh api`:
desktop `nav/live.ts` (header rule + `handleLiveEvent`:
the `IdleCompactionTurns.silent` gate runs before the
fold, and the `turn_completed` arm sets
`automaticUnread`), `nav/live.test.ts` ("a completed
quiet/unwatched turn marks attention once": completed
non-quiet marks, quiet and non-completed do not),
`nav/remoteLive.ts` (same rule per machine), client
`compaction.ts` (`IdleCompactionTurns`). Closes r71's
owed unread-mark suppression, which turned out to sit
on a bigger hole: the port never set `unread` from a
live event at all, only from palette/menu Mark unread,
so a turn finishing in another thread raised a toast
but left no envelope, no attention rank and no
below-fold count once the toast expired.

## Fixed

- **Live automatic unread** (`src/main.rs`
  `Event::Agent` arm, before the toast fold): a
  `turn_completed` with `stop_reason: "completed"` and
  not `quiet` marks the matching local top-level row
  unread (projects + recents), unless it is the open
  thread, a child (`parent_thread_id`), or archived,
  exactly v1's arm. A failed turn marks nothing; its
  status glyph already asks. Selecting the thread
  already cleared the mark, and list refreshes already
  carried it by thread id, so the mark now behaves
  like v1's `automaticUnread` for the session. Events
  are live-only (subscribe after `head_seq`), so no
  replay can resurrect a read mark.
- **Idle compactions stay read**: the fold asks
  `Toasts::idle_turn` (new, `src/agent_toasts.rs`)
  before `apply` forgets the turn, reusing r71's
  remembered set instead of a second `IdleCompactionTurns`
  copy. Their notice row says it, as in v1.
- Test: `finished_turn_marks_unread_except_idle_compaction`
  in `src/main.rs`: unwatched finish marks, open thread
  does not, quiet/interrupted/failed ends do not, idle
  compaction end does not and is forgotten, child and
  archived finishes do not.

## Verification

- `cargo fmt` on the touched files (only this lane's
  hunks moved); ohmyrust audit `--changed`: 0 errors.
  Targeted test and clippy results recorded in the
  lane return; CI full gates on the pushed branch.
  No parity number claimed;
  no seeded scene covers live unread. Not
  release-ready: unsigned, no device test.

## Owed

- Warning-notice paint for the waiting-to-start line
  (r68; transcript lane).
- Problem-row fix buttons (r67).
- Remote machines' finished turns marking unread (v1
  `remoteLive.ts`); remote events do not reach this
  fold yet, and remote rows cannot be opened here.
- Unread persistence across relaunch (v1 prefs
  `automaticUnread`) and the daemon manual-unread
  marks (`threads.unread.set`, projects lane): the
  mark is still session-only.

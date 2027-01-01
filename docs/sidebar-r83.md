# Round83 sidebar: Live activity re-read

Lane `feat/r83-sidebar` off origin/main `e45db3e`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`nav/live.ts` `handleLiveEvent`/
`scheduleActivity`/`refreshActivity`,
`ACTIVITY_DEBOUNCE_MS = 600`, `nav/remoteLive.ts`
`onEvent`/`scheduleRead`, `state.ts`
`refreshListActivity`). No parity number vs
`4dcaca7` claimed; seeded rows carry no live
events, so seeded paint is unchanged.

## Gap

- The r81/r82 remainder "the activity re-read":
  `threads.list` activity/pending summaries
  (r81) only refreshed on thread/project CRUD
  list reads (`refreshes_lists`). A runtime task
  starting or finishing, or an approval/question
  raised or resolved, between list reads named
  itself nowhere — Working section/filter,
  working/monitoring glyph, pending badge and
  Settle refusal all stayed stale until an
  unrelated list read. Same on other machines:
  their relay event stream only refetched on
  CRUD kinds.
- `thread_archived` also never folded: v1 clears
  the row's busy/needs-attention state at once,
  removes the row, and schedules the re-read
  that confirms the Archived count; locally the
  row and its signals waited for a later
  `thread_updated`/list read that may not come.

## Port

- `schedules_activity(kind)` in `src/daemon.rs`
  is v1's kind set: `approval_requested`,
  `user_input_requested`, `approval_resolved`,
  `runtime_task_started`, `runtime_task_updated`,
  `runtime_task_completed`, `thread_archived`.
  (v1's unarchive `scheduleActivity` needs no
  twin: `thread_updated` already re-reads the
  lists here, signals included.)
- Local: each such event resets a 600ms debounce
  (`ACTIVITY_DEBOUNCE`, v1 `clearTimeout` +
  `setTimeout`); the session loop then re-reads
  the lists through the cursor state (v1
  `refreshListActivity` → `refreshLists` on a
  cursor daemon; on a cursorless daemon v1 asks
  `threads.list {}` for summaries only, here the
  bounded full read folds rows+signals — same
  sidebar state, projects re-read too). An RPC
  refusal is swallowed (v1 `refreshActivity`
  catch: the next task change tries again); a
  transport loss still ends the session and the
  reconnect re-reads.
- Remote: the same kinds on a machine's relay
  stream reset that machine's own 600ms timer
  (v1 `scheduleRead` per machine); due machines
  join `remote_dirty`, so the existing sync
  refetches just that machine's lists, signals
  included, and posts the merged view.
- `thread_archived` folds at once, both sockets:
  the row leaves the held list (local cursor
  state / that machine's cached lists) and its
  signals clear, posting the lists immediately
  when either changed (v1 `publishActivity` +
  row removal); the debounced re-read then
  confirms the Archived count. Posting without
  a fresh read rides the last answer's
  projects/archived/completeness, now cached on
  the client (`lists_from` reads the cache).

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), remote-machine
  paging, nav-children removal on archive
  (UI-side children map), runtime-task agent
  child loads (`loadChildren` on
  `runtime_task_started` kind=agent), and the
  r67 remainder list (hover prefetch, Reveal
  fade, card-press split, worktrees re-seed).
  Show-current-thread reveal (`sidebar/reveal.ts`
  + header button) also absent locally; the
  crosshair glyph sits inert in the machine row.
- Not release-ready: unsigned, no device test.

## Gate

Unit: `activity_reread_kinds_match_v1` +
archived fold cases (`src/daemon.rs`).
Verification recorded in the lane report; full
compile/test/clippy on CI.

# Round82 sidebar: Bounded list + omitted paging

Lane `feat/r82-sidebar` off origin/main `2c0b3ae`.
Judge: koko v1 `4dcaca7` (v0.5.8), read as text via
gh api (`packages/koko-client/src/threadListCursor.ts`,
`types.ts` `ThreadsListParams`/`Result`,
`apps/gpuix/src/state.ts` `loadLists`/`loadMoreThreads`,
`sidebar/model.ts` `buildRows`, `sidebar/activity.ts`
`activityRows`, `sidebar/rows.tsx` `MoreRow`,
`Sidebar.tsx` `toggleMore`/`loadOlder`). No parity
number vs `4dcaca7` claimed; seeded rows carry no
omitted counts, so seeded paint is unchanged.
`startup-failed` (88.06/91.38) is not sidebar-owned
(dialogs/startup surface), left to its lane.

## Gap fixed (v1 evidence at 4dcaca7)

- The r81 remainder "omitted/older daemon paging
  behind Show more": every list read asked
  `threads.list {}` unbounded and dropped `omitted`,
  so a project with hundreds of settled threads
  loaded them all on every refresh, and no Show-more
  row ever named rows still on the daemon.
- Now the local client holds v1's cursor state per
  connection (`ThreadListState` in `src/daemon.rs`):
  first read `settled_limit: 25`, refreshes
  `since_seq` merging changed rows in place (archived
  changed rows leave, new rows first, changed rows'
  signals replaced or cleared), a daemon without
  `head_seq` answering the full list as before.
  Merged lists post whole to `apply_lists`, so
  downstream replace semantics stand; the merged set
  posts complete (deletions already folded), a
  cursorless daemon's own word stands.
- Show more pages: `Command::LoadMoreThreads` asks
  `{project_id, settled_limit: 50, settled_offset}`
  at the settled rows already loaded, folds the page
  (left count + offset update, cursor kept), then
  re-reads the lists (v1 `loadMoreThreads`). A
  refused page leaves the row standing for the next
  press, as v1's logged catch does.
- Readers match v1: Projects plain row counts
  cap-hidden + omitted unless a Settled group holds
  the omitted rows (then its own `Show N more` inside
  the open group; opened with rows left, the plain
  row offers those instead of Show less; press loads
  first and stays open, v1 `toggleMore`), Activity
  Settled counts omitted rows and paints one
  `Show N more · {project}` per project (Free chat
  named, plain list only), and hide-empty keeps a
  project whose rows are all still on the daemon
  (v1 `hasVisibleContent`).
- Named deviations: remote machines' lists stay
  unbounded relay reads (v1 hub paging for other
  machines not ported; omitted is local-only), and
  the activity re-read on runtime task events
  (r81 remainder) still rides list reads.

## Remaining

- Create-coordinator draft-purpose plumbing
  (composer/send surface), the activity re-read
  above, remote-machine paging, and the r67
  remainder list (hover prefetch, Reveal fade,
  card-press split, worktrees re-seed).
- Not release-ready: unsigned, no device test.

## Gate

Unit: `thread_list_cursor_matches_v1`
(`src/daemon.rs`: bounded fold, page, since merge,
cursorless), `more_counts_match_v1_build_rows` +
hide-empty omitted case (`src/projects.rs`).
Verification recorded in the lane report; full
compile/test/clippy on CI.

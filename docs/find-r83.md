# r83 find: Explorer file-search disk refresh (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`dock/Explorer.tsx` (disk poll) and
`dock/diskRefresh.ts` (`DISK_POLL_MS = 2000`,
`DISK_POLL_SEARCH_TICKS = 5`, `samePaths`). The
r82 remains were preview find-on-page (still
blocked on a Rune webview API) and Explorer
folder/thread-root scope (dock-wide, arrives with
folder scope). Auditing the Explorer search
surface against v1 turned up a smaller real gap
inside find's own surface: settled file-search
results never followed the checkout.

## Gap fixed

- **Stale file-search results.** v1 re-runs
  `files.search` every 5th 2s disk-poll tick (10s)
  while a query's results are on screen, so a
  branch hop, reset, or pull re-lists matches
  without retyping; search runs slower than
  listings because it rebuilds the daemon's file
  index. Ours only searched on query change — the
  non-explicit fetch, miss-window skip
  (`SearchSkipped`, #479), and daemon leg already
  existed, but nothing ever queued a timed
  refresh. Now the tick queues
  `Search{explicit: false}` every 10s while the
  Explorer shows settled results in files mode
  (text mode clears file results in v1, so it
  never refreshes), never overlapping an in-flight
  refresh (v1 poll `busy`), and `needs_tick` keeps
  the poll alive while results show.
- **Refresh settle semantics.** Same paths keep
  the painted state exactly as-is, error line
  included (v1 `samePaths` gate); different paths
  swap in under any standing error; a failed
  refresh keeps the painted results and raises no
  error line (v1 catch). A stale refresh (query
  moved on) still clears the in-flight mark so
  the next refresh can queue. Typed search stays
  explicit and always asks, as before.

## Checked, already matching / deviations

- The 10s cadence anchors on the first tick
  settled results show, where v1 anchors on
  Explorer mount (tick count); the interval and
  conditions match, the phase can differ by up to
  one interval after typing.
- Window visibility: v1 skips poll ticks while
  hidden; our tick has no visibility input, so a
  hidden window may refresh on the same cadence.
  The tree re-list half of v1's disk poll is the
  dock lane's surface and is not claimed here.
- Seeded scenes never settle a live search, so
  seeded frames are untouched. No parity
  re-measure; live surface, no seeded frame.

## Verification

- New test `file_search_results_refresh_on_disk_poll`:
  typed settle, no refresh before +10s, timed
  fetch is non-explicit, same paths stand, failed
  refresh keeps results with no error, different
  paths swap in, text mode never refreshes.
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/dock.rs` + this doc).

## Remains

- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.

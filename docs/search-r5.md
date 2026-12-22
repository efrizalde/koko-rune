# Search daemon wiring (R5)

Recorded from v1 `efrizalde/koko` `b482d8f` (v0.3.2):
`packages/koko-client/src/types.ts`
(`ThreadsSearchParams`/`ThreadSearchHit`,
`ThreadsFindParams`/`ThreadFindHit`),
`apps/gpuix/src/nav/Palette.tsx` + `nav/paletteTabs.ts` +
`nav/keys.ts`, `apps/gpuix/src/find/{FindBar,store,keys}.ts`.
Shapes live in `src/search_rpc.rs`; the daemon client
(`src/daemon.rs`, `task::serve`) runs them; `src/rest.rs`
renders. Seeded parity scenes (no client) never fetch and
paint the local fold as before this lane, so snaps are
unchanged.

## Recorded v1 behaviour

- Palette (⌘K toggles, sidebar search button): Active
  threads are the local list, label-filtered, never
  daemon-searched. Archived rows come from the daemons:
  `threads.search{all_projects:true, query|null,
  include_archived:true, archived_only:true, limit:40}`
  (titles and messages with a query, most recent first
  browsing without one), debounced 180ms with a query,
  immediate without; fetched on Archived/All, and on
  Active with a query for the tab counts
  (`paletteStatusCounts`: active/archived/all). Merge:
  archived only, no subagent/inbound, deduplicated,
  newest first, bounded 40 (`mergeArchivedPaletteThreads`).
  Archived tab lists archived threads only; All mixes
  both statuses in one Threads group. Empty states:
  `Loading archived threads…` until the answer for the
  current query lands, then `No archived threads.`
  browsing or `No matches. Try a thread title or a
  project name.` A search nobody answered stays uncached
  and retries on the next keystroke/tab switch. Opening
  an archived thread views it, never un-archives it.
  The dialog mounts per open (Active tab, empty query);
  ↑↓/Ctrl+N/P move the highlight (wrapping), Enter runs
  it, Ctrl+Tab/Ctrl+Shift+Tab step tabs (clamped),
  Escape closes.
- Find in thread (⌘F, Ctrl+F off macOS): `threads.find
  {thread_id, query, limit:500, from_at?, to_at?,
  offset?}` over the whole persisted history, tool
  results included, debounced 120ms. Criteria are the
  query and/or inclusive `YYYY-MM-DD` days; invalid day
  text never commits and paints invalid; a backwards
  range fails as `Check the dates` with no call. Count
  (`findCount`): failure headline, `Searching…`, `No
  results`, else `3 of 41` against the whole-history
  total (`+` when uncounted and truncated). Rows: role
  label (`You`/`Assistant`/`Assistant · reasoning`/`Tool
  input`/`Tool result`/`Tool`), date, snippet; 50 drawn
  at once, Show more reveals/loads the next page by
  offset. ⌘G/⇧⌘G and the prev/next buttons step,
  wrapping; stepping past the loaded page loads it.
  Stale answers drop by request identity; criteria
  edits clear when nothing is left to search for.

## Landed (feat/r5-search)

- `src/search_rpc.rs`: fetch/data shapes, wire params,
  parsers (archived merge, find page + role/date labels),
  day validation + inclusive range, v1 constants.
- `src/daemon.rs`: `Command::Search`/`Event::Search`
  through the session loop like dock fetches; queued
  searches coalesce per surface while disconnected;
  transport loss mid-search settles
  `connection lost while searching`, never faked.
- `src/rest.rs`: palette Archived/All rows + tab counts
  + loading/empty copy from `threads.search`; find bar
  rows/count/Showing/Show-more from `threads.find`
  (paging by offset, failed page keeps shown rows);
  debounce + stale-drop by query/criteria key in
  `tick`/`apply` (the dock pattern); keyboard entry on
  Rune `on_key_preview` at the root (⌘K, ⌘F, ⌘G/⇧⌘G,
  palette ↑↓/Ctrl+N/P/Ctrl+Tab, Escape, Enter in the
  palette/find fields). Archived rows open by daemon id.
- Fake-daemon frame tests (params asserted server-side,
  RPC error settle, drop settle) + rest tick/apply/key
  unit tests.

## Deviations / owed

- Date bounds spell UTC midnight; v1 spells local
  midnight converted to UTC. No timezone database in
  this build, so a day range can be off by the local
  offset. Same for find row dates (ISO date part, not
  the local day).
- All-tab Threads order: local rows then archived rows;
  v1 mixes by `updated_at`, which local rows do not
  carry in this app's model yet.
- A message-matched archived hit opens the thread
  plainly; v1 jumps to the matched message
  (`searchJumpTarget`, find-session seeding + probing).
  Picking a find result likewise only moves the index;
  transcript scroll/highlight of the match is owed.
- Palette machine scope is still the single local
  daemon (machines lane); notes group still owed.
- ⇧Enter find-back, F2 rename, tasks j/k/c/s/p keys
  still owed. Find field focus/select-all on ⌘F owed
  (no focus API used yet).

# r66 find: chat-history message search (#2325, v1 44e1640)

Find surface was 88.63 vs `reference-fa16153` (r62 land
measure, 48 frames). The fa16153 delta on this surface is
#2325: palette search now searches message history, not
just titles + archived threads. Daemon side ships in the
bundled kokod fa16153; this lane (carried from the unlanded r65 slice, reconciled onto origin/main d537b01) ports the Rune UI slice.

## v1 judge (fa16153)

- `packages/koko-client/src/threadHistorySearch.ts`
  `watchThreadHistory`: a query searches each status
  separately (`statuses: [false, true]`,
  `threads.search{all_projects, query, include_archived:
  archived, archived_only: archived, limit: 40}`),
  browsing reads archived only; 180 ms debounce with a
  term; results publish per request as they land, stale
  queries detach.
- `apps/gpuix/src/nav/Palette.tsx`: local title matches
  paint instantly; active message hits
  (`paletteMessageHits`: non-archived, no child/inbound,
  `matched_seq` present) upgrade the listed row in place
  (excerpt second line, jump to matched message) or
  append when unlisted (`activePaletteThreads`), keeping
  title ranking; archived rows carry the excerpt when
  `matched_seq` is present; title-only unlisted active
  hits do not list. Placeholder "Search threads,
  messages, notes, tasks, projects, and commands"; empty
  "No matches. Try a title, a message, or a project
  name."; loading "Searching messages" with a term,
  "Loading archived threads" browsing; tab counts are
  exactly each tab's thread rows.
- Excerpt paint: 12px muted, whitespace collapsed,
  truncated, under the label.

## Ported

- `src/search_rpc.rs`: `SearchFetch::History{query,
  status}` (statuses never coalesce), `HistoryRow`
  with `snippet` (message hits only), `parse_thread_history`
  per status.
- `src/rest.rs`: both statuses queued on a query
  (archived only browsing), per-status loads with
  stale-drop, message-hit upgrade/append in
  `palette_items_counted`, excerpt paint, v1
  placeholder/empty/loading/spoken copy, tab counts
  from counted rows on any tab. Opening a hit reuses
  the existing `jump_to_search_hit` find-session probe.
- `src/daemon.rs`: history fetch dispatch per status.

## Latest koko 44e1640 (checked this lane)

Reconciled onto origin/main d537b01 (pin 44e1640
v0.5.7; refs-5172639.md #2372, refs-44e1640.md has no
find delta). `Palette.tsx`, `paletteTabs.ts`,
`threadHistorySearch.ts`, `searchText.ts` read at
44e1640: history search as above; phrase matches across
collapsed whitespace with paragraph-break guard
(`searchText.ts` 2862d29) ported into palette
tier/highlight. Fixes over the dirty r63 slice: a
locally known thread whose title misses still lists
for its message hit (appended after title matches, v1
upgrade loop over `threadItems`); previous-query rows
never paint while the new key loads (v1 key mismatch);
Archived/All counts and the loading line wait for both
statuses to settle (v1 `historyLoaded` = done).

r66 adds the v1 request cache: settled answers (both
statuses; archived alone browsing) cache by query,
8 keys newest-last, failures never cached; retyping a
cached query repaints instantly with no debounce/fetch.

## Remains

- Multi-machine history search: v1 fans out per online
  machine and merges with machine meta; Rune searches
  the connected daemon only (existing machine-filter
  surface is separate).
- Find-frame parity (88.63 vs fa16153) not re-measured
  this lane, and no parity vs 44e1640 exists yet;
  seeded scenes do not paint history rows, only the
  placeholder copy moves toward the fa16153 frame.
- Not release-ready: unsigned, Grope device test
  pending.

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
- Jump + highlight (`find/{model,jump,mark,useFindJump}
  .ts`, `find/store.ts`): stepping (Enter/⇧Enter,
  ⌘G/⇧⌘G, prev/next) or picking a result publishes a
  `FindTarget{seq,part,itemId,occurrence,generation}`
  (`targetOf`: occurrence counts prior hits of the same
  part; generation bumps every jump so re-jumping to
  the same match scrolls again). First jump lands on
  the first hit at/after the reading row
  (`firstIndexFrom`; tail reader = last hit). The
  transcript pages older history in until the target
  block loads (`pageInTarget`, ≤400 pages, a page that
  brought nothing ends the walk), opens only the fold
  holding it at once, reveals its row (answer piece
  holding the match, folded code block expands first),
  and places the match a third down below the bar
  (`FIND_BAR_CLEARANCE` 56) unless already in view
  below the bar/above the composer. Every match of the
  searched query washes quietly over the whole
  transcript (`findWash`, only once searched with
  hits); the active match paints stronger in its block
  (`highlight{query,activeIndex}`). Closing the bar
  returns to the pre-open reading position unless the
  reader scrolled meanwhile. Matcher (`findRanges`):
  case-insensitive, non-overlapping, newline query
  never matches, NFD/grapheme-edge daemon mirror.
- Archived matched-message jump (`jumpToSearchHit`,
  #734): a message-matched palette hit seeds the find
  session with the search text, resolves the message
  through `threads.find` probing (first page, then last
  page, then binary search by seq; ≤24 probes,
  cancellable by newer navigation/criteria edits;
  message part only), then jumps/highlights exactly
  like an in-thread find. Unresolvable (removed/no
  longer matching/bad query) leaves the thread open
  with toast `Couldn't jump to the matched message` /
  `The thread is open, but that message could not be
  found. It may have been removed.`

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

## Landed (feat/r5-findjump)

- `src/search_rpc.rs`: jump core recorded from v1
  `find/model.ts` + `find/store.ts` — `FindTarget` +
  `target_of` (occurrence in part), `step_index`,
  `first_index_from`, `find_ranges`/`nth_match`/
  `matches_before`, `SearchJumpTarget` +
  `ArchivedRow::jump_target`, `resolve_search_hit`,
  `search_hit_page_direction`, `MAX_JUMP_PROBES` (24),
  `MAX_FIND_PAGES` (400), `FIND_BAR_CLEARANCE` (56).
- `src/transcript.rs`: turns carry `user_seq`/
  `assistant_seq` from `threads.get` entries (find
  identity); find wash + active highlight paint over
  user bubble, prose, heading, list, quote, table,
  code and diff lines (chrome never counts toward the
  active occurrence), active match stronger amber +
  ring, keyed `find-active`; scroll viewport
  `scroll_margin` = bar clearance; seam
  `view_with_find(FindMark{query,target,local_index})`,
  `jump_to_target(tx, turns, target)` (opens only the
  holding fold, reveals unless already in view),
  `turn_index_for_target`, `needs_older_page`.
  `view()` already paints from the open bar's
  query/index (local fold), so selecting/stepping
  repaints the active match with no call-site change;
  the seeded find scene's matches sit in unpainted
  turns, so its snap is unchanged.
- Unit tests: target occurrence/step/first-index,
  ranges (case, non-overlap, newline, folding byte
  map), search-jump probing, fold seqs, fold-open +
  older-page, wash/active keying, active-by-turn.

## Landed (feat/terminal-062)

- Find jump hookup, closing call-sites (1)-(3) below:
  `Rest` holds `find_searched` + `find_target` +
  generation; a settled first page lands via
  `first_index_from` (tail default — no reading row is
  tracked yet) and publishes `target_of`, paging
  landings/step/select re-publish with a fresh
  generation, criteria clear/thread switch/clear-button
  drop both. Result row, prev/next, field Enter and
  ⌘G/⇧⌘G take the handler `Tx` and reveal via
  `transcript::jump_to_target` (fold opens, active
  match scrolls into view; seeded local fold scrolls
  to its keyed highlight). `transcript::view` paints
  `Rest::find_mark()`: settled searched query + exact
  target live (wash only once searched with hits, an
  in-flight typed query washes nothing), typed query +
  local index in the seeded fold. Seeded find scene
  seeds searched+target to mirror a settled page; its
  hits sit in unpainted turns, snap unchanged by
  construction (not re-measured this lane).

## Landed (feat/palette-order-062)

Recorded from v1 `62b5248` `nav/Palette.tsx` +
`nav/paletteSearch.ts` + `nav/paletteTabs.ts`:
threads sort `updated_at` descending before tier
ranking (input order inside a tier is newest-first;
the 40-row browse slice is the 40 most recent, a
query ranks the full list), the All tab mixes active
+ archived by activity (`byPaletteActivity`, stable,
browse bounded 40), group order is Suggested /
Threads / Notes / Tasks / Projects / Themes, task
rows are newest-first bounded 50 with
key/spaced-key/status keywords, Notes carries v1's
New note / Capture note… (Ctrl+Shift+N caps) / Open
Notes commands with v1 keywords, Themes carries the
Toggle theme row (meta names the destination
variant, sun in dark / moon in light, flips mode +
settings theme slot). The UI `Thread` model already
carried `updated_at` (seeded rows empty, stable), so
no `main.rs` change was needed and the seeded
palette snap is unchanged by construction.

## Landed (feat/behav-r32)

- Archived-hit jump call-site (v1 latest main `3a8730e`
  `find/store.ts` `jumpToSearchHit` re-read; pin/refs
  still `04b022b`, delta in flight in a parallel lane):
  a message-matched palette archived row carries
  `row.jump_target(palette_query)`; pressing it opens
  the thread and seeds the find session with the search
  text, probing `threads.find` first page, then last
  page, then binary search by seq (uncounting daemon
  walks forward), bounded by `MAX_JUMP_PROBES` (24),
  message part only (`resolve_search_hit` /
  `search_hit_page_direction`). Resolve publishes the
  exact target and the poll reveals it once the turn is
  loaded; failure keeps the thread open on the first
  page with v1's `Couldn't jump to the matched message`
  copy on the notice pill. Criteria edits, closing the
  bar, and navigating to another thread cancel probing
  (v1 `criteriaChanged`/`cancelSearchJump(sExcept)`).
  The find window now carries `hitsOffset`: count names
  the rank inside a jump window, stepping prev loads
  the page before it (`selectPrev` prepend), wrapping
  forward from its end re-reads the first page
  (`replace`), and paging landings reveal their target.
  Title/browse hits still open plainly. Unit tests:
  first-page resolve, reasoning-only failure, last-page
  + binary probing, prev-page prepend, uncounted walk,
  probe failure, criteria-edit cancel, bad-query refuse.

## Deviations / owed

- Reading-row tracking so the first jump lands at/after
  it instead of the tail default, and ⇧Enter find-back
  (field submit cannot see shift; a root chord would
  steal composer shift+Enter while the bar is open).
- Placement centres the active match unless already
  visible (Rune `scroll_center_unless_visible_in`);
  v1 places it a third down below the bar. Wash/active
  colours are amber chosen here — v1's are gpuix
  native `highlight` defaults, not in v1 source.
- `find_ranges` folds per-char `to_lowercase`; v1's
  NFD/grapheme-edge mirror is not ported, so
  composed/decomposed accented spellings do not
  cross-match. `FindHit` does not parse `item_id`/
  `offset`/`length` (its literals live in `rest.rs`),
  so same-part grouping and search-hit resolution key
  on `seq`+`part` instead of `item_id`.
- Older-history paging (`pageInTarget`) has no daemon
  path yet (`threads.get` loads whole here);
  `needs_older_page`/`MAX_FIND_PAGES` are the seam.
  Closing-find reading-position restore, folded
  code-block expansion, and reasoning/tool raw-text
  painting (only diff lines render) still owed.

- Date bounds spell UTC midnight; v1 spells local
  midnight converted to UTC. No timezone database in
  this build, so a day range can be off by the local
  offset. Same for find row dates (ISO date part, not
  the local day).
- Palette machine scope is still the single local
  daemon (machines lane). Notes group rows (note
  titles newest-first, 50, open-note) still owed:
  the notes list + Notes-tab selection are private
  to `src/dock.rs` and there is no notes page, so
  the palette commands open the dock destination
  and New note / Capture note… record an intent +
  notice instead of opening v1's editor/quick-note
  overlays. A dock seam (`open_notes` + rows) or a
  notes page closes it. Space scoping (`inSpace`)
  of threads/notes/tasks/projects is likewise not
  ported in the palette.
- F2 rename, tasks j/k/c/s/p keys still owed. Find
  field focus/select-all on ⌘F owed (no focus API
  used yet).

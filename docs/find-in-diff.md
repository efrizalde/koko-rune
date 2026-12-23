# Find in diff (dock Changes)

Recorded from v1 `49fe0143281d34c0b9e910aac54c499b6442cd5e`
(0.4.3, latest main at lane start):
`apps/gpuix/src/dock/Diff.tsx` (DiffPane find state/effect,
FileDiff match block) + `diffPatch.test.ts` find cases
(`diffPatch.ts` itself was GitHub-API rate-limited during
the lane; the count/visible logic had already landed in
`src/dock_rpc.rs` from the delta-49f lanes, and the test
file pins the semantics: content lines only, headers never
count, blank query counts nothing, visible files only).
Named owed in `docs/v1-49fe014-delta.md` (e98b792: count
matches in visible files only).

## v1 behaviour recorded

- Find lives in DiffPane `all` mode (the Open-all diff
  tab), under Filter files: `SearchField` "Find in diff"
  (sm) + count label at right, 11px tertiary, shown only
  while searching (non-blank trimmed query). Aria announces
  "Searching." until the last patch lands, then the count.
- Patches load one file at a time via
  `threads.diff{thread_id, source, path, include_patch:true}`
  for the first `FIND_FILE_CAP` (100) visible text files
  (path-filtered list, binary skipped). A file that fails
  to load simply has no matches; the rest still load.
- `findTruncated` sticks once any loaded patch reports
  `patch_truncated`. Count text: `N match(es)`, plus
  ` in first 100 files` when visible text files exceed the
  cap, plus ` · some files truncated` when truncated.
- Matches count visible files only (e98b792): loaded
  patches outlive a path-filter change, so a filtered-out
  file must not add to the count, and the cap note bases
  on visible text files.
- A matched file unfolds: FileDiff paints
  `N match(es) in this file` (11px tertiary) + the first
  five matching lines (11px secondary, truncated) as
  `+`/`−`/space + trimmed text, above the patch body.
- Source picks (kind/turn/commit/base) and refresh
  (generation) clear loaded/failed patches; the query
  stays.

## Landed

- `src/dock_rpc.rs`: `DockFetch::FindPatch` +
  `DockData::FindPatch{patch, truncated}` +
  `parse_find_patch`; `find_in_patch` now returns
  `FindMatch{count, lines}` (kind + text per line, v1
  summary rows), `find_in_visible_patches` returns those,
  dead-code expects on the find helpers removed. Existing
  e98b792 test extended with line kind/text.
- `src/daemon.rs`: FindPatch arm runs the exact v1 frame;
  fake-daemon test asserts params and carries truncation.
- `src/dock.rs`: live Changes pane paints the Find in diff
  field under Filter files with the count label while
  searching; patches load sequentially (tick/apply driven,
  one in flight, stale source settles dropped by key,
  failed files skipped, binary never loads, cap 100
  visible text files); matched files paint the v1 summary
  block under their row. Refresh/source change clears
  loaded patches, query stays. Dock test covers sequential
  load, binary skip, failed file, visible-only count,
  source-change clear.
- Seeded parity scenes unchanged by construction: the
  seeded Changes scene is v1 list mode, which has no find
  row, so the field paints live only. No snap re-measured
  (nothing seeded moved).

## Residuals (honest)

- Placement: v1 puts find in the `all` diff tab; that tab
  (FileDiff patch bodies, unified/split renderers, Expand/
  Collapse, diff comments) is not ported yet, and Open all
  still opens the first file's editor. Here find sits in
  the Changes pane — the only diff view the port has — so
  the surface is reachable; when the all-diff tab lands,
  the field/count/summary move there and the list pane
  loses the row, matching v1 exactly.
- Match unfold shows the v1 summary block only; there is
  no patch body under it yet (same missing FileDiff), and
  no in-patch query highlighting (v1 split layout `query`
  marks).
- Aria "Searching." while patches load is not announced;
  the painted count is the partial total, as v1 paints.
- Group threads: v1 find reads the group file list; the
  port has no group diff rows yet, so find reads the same
  flat list the pane paints.

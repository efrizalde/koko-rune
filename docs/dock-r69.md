# Round 69 dock: Changes filter + find announcers

Lane `feat/r69-dock`, base `17815aa`, judge koko
`4dcaca7` (v0.5.8 = pin). Evidence: `docs/dock-r68.md`
owed list, v1 source at `4dcaca7` read as text via
gh api (`diffFilesSpoken.ts` + its test, `Diff.tsx`
header rows). No parity number vs `4dcaca7` exists
yet; none claimed here.

## Gap

r68 landed the repository filter and the Explorer
file-search announcer, but the Changes header itself
had no spoken result: the filter row comment claimed
"aria announces both" with no live region painted,
the shown count beside an empty filter was computed
over every changed file instead of the repository
scope, the open-all diff tab painted no shown-vs-total
label at all, and the find-in-diff count painted its
running total with no announcer — v1 speaks
"Searching." until the last patch lands instead of
announcing partial totals.

## Landed

- `diff_files_spoken` (v1 `diffFilesSpoken`): silent
  while browsing All (the segmented control announces
  its own selection) and before the changes load or on
  load error; narrowing by repository, path filter, or
  both speaks "<shown> of <total> files shown[ in
  <repo basename>]." Shown is the repository scope
  after the path filter (v1 `files`), total is every
  loaded file (v1 `allFiles`).
- Polite zero-size announcer (`diff-files-filter-
  announcer`) in both the Changes list and the open-all
  diff tab headers, live only; seeded scenes paint no
  announcer and unchanged counts.
- Shown-vs-total label (`diff-files-filter-count`,
  filtering and nothing shown) now reads the
  repository-scoped shown count in the list and paints
  in the diff tab too (v1 same header both modes); live
  it paints even at "0 of 0" before load, as v1.
- Find-in-diff spoken count (`diff-find-announcer`,
  v1 `diff-find-count` aria-label): silent idle,
  "Searching." while any of the first `FIND_FILE_CAP`
  visible text files still lacks a loaded/failed patch
  (v1 `findLoading`, reusing the find queue's own
  wanted-path check), then the same count text the
  visible label paints. Both panes.
- Tests: v1 `diffFilesSpoken.test.ts` cases plus find
  spoken idle/loading/settled, appended to
  `repo_filter_and_file_search_spoken_match_v1`.

## Owed still (named, not started)

- Archive entry tooltip + empty glyph, tab menu
  Duplicate/Mute and Open in main, dock resize/shared
  width, tab drag reorder, pointer-anchored tab menu,
  content-search spoken line (no content-search mode),
  group label in the files header (r68 list, unchanged).
- Base-picker announcer (v1 `branchSpoken` in the
  Diff base menu): next spoken surface in this pane.

Gate: `cargo fmt` applied; `cargo check` result in
the lane report. No full test/clippy run in-lane;
CI on push is the compile/clippy/test gate.
Not release-ready: unsigned, no device test.

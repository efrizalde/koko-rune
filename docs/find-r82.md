# r82 find: Explorer search text mode (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`dock/Explorer.tsx` (`ExplorerTree` text mode +
`SearchToggle` + `ContentResults`),
`dock/contentSearchStatus.ts`, and
`packages/koko-client/src/types.ts`
(`FILES_SEARCH_CONTENT_FEATURE =
"files.search_content.v1"`, `FileContentMatch`,
`FilesSearchContentResult`). The r78–r81 remains
named this as the biggest find gap still open:
explorer search was file-name only, so content
search — a whole v1 surface — was absent. Preview
find-on-page stays blocked on a webview API Rune
does not expose.

## Gap fixed

- **No Files/Text mode.** When the daemon
  advertises `files.search_content.v1` (v1
  `canText`), the Explorer now paints the mode row
  under the search field: `Files`/`Text` segmented
  sm (pad 9) and, in text mode, the `Aa` Match
  case / `Word` Whole word pressed toggles (h24,
  radius 7, selected fill, keyboard stops). An
  older daemon paints no row and keeps the plain
  file search, as v1. The field label/placeholder
  switch to `Search text` / `Search text…`.
- **No content search.** Text mode runs
  `files.search_content{project_id, query,
  case_sensitive, whole_word, limit:100,
  panel:"explorer-content:<thread>", cursor?}`
  after v1's 300ms debounce, chaining capped
  batches by cursor until done, the 1000-match cap
  (`CONTENT_MATCH_CAP`), or Stop. A new query,
  toggle, or mode switch supersedes the run
  (generation counter, v1 `contentRun`); late
  batches drop. Switching mode clears the other
  mode's results at once.
- **No results surface.** Matches paint grouped by
  file (path header, mono line number, mono line
  with the match span in text ink, weight 600, on
  the selected tint; UTF-16 match offsets
  converted to byte spans). The status line counts
  while streaming (`Searching… N matches`), then
  `N matches in M files` / `Showing first 1000
  matches` / `No matches`, with `· Skipped N
  binary, M large`; Stop stays while streaming.
  The status is a polite live region speaking v1's
  `contentSearchSpoken` (one `Searching.` until
  settle); the file-search announcer stands down
  in text mode. A failed run settles done+failed,
  streamed matches stand, and v1's error line
  offers Try again. A match row (keyboard stop,
  `path line N` label) opens the file as a kept
  tab with the caret on the match line (v1
  `openTab` line), landing on read adopt when the
  buffer is not there yet.

## Checked, already matching / deviations

- Seeded scenes never set the feature flag, so no
  mode row paints there and seeded frames are
  untouched. No parity re-measure; this is a live
  surface with no seeded frame.
- Scope: our Explorer searches the project only
  (no thread-root/folder scope yet, pre-existing),
  so the params carry no `thread_id`/`root_id`
  scope and the feature gate reads the local
  daemon's advertised features — the daemon our
  dock fetches actually ride. v1 gates per thread
  client and scopes to the chosen folder; that
  arrives with folder scope, not here.
- Tree keyboard/type-ahead over content results:
  v1 hides the tree in text mode with a query and
  the match rows are tab stops; ours matches.
  Arrow-key row navigation is absent in v1's
  ContentResults too.

## Verification

- New tests: content batch parse + UTF-16→byte
  match span (`dock_rpc`), spoken lines, and the
  run lifecycle — debounce, batch chaining, Stop
  dropping late batches, cap settling
  (`content_search_streams_caps_and_drops_stale_runs`).
- fmt/clippy/test outcome recorded in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only.

## Remains

- Preview find-on-page (`preview/FindBar.tsx`,
  #439) still absent: it searches inside the
  preview webview's isolated world, which Rune's
  browser pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- Not release-ready: unsigned, Grope device test
  pending.

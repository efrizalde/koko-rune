# r91 find: fresh search replaces a jump window (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/find/store.ts` + `find/model.ts`.

## Gap fixed

- In v1, `search(paneId)` without page options is a
  fresh criteria search wherever the bar sits: the
  settle replaces `hits` whole, resets `hitsOffset`
  to 0, moves `searched`/`searchedKey`, lands
  `index` via `firstIndexFrom`, and publishes the
  target; a failure settles `status: 'failed'` with
  the failure headline and no hits. Page settles
  (append, prepend before a jump window, wrap-forward
  `replace`) are the only ones that merge into the
  held page.
- Ours inferred the settle kind from the fetch
  offset against `find_hits_offset`. After a
  cross-thread search jump landed in a later window
  (`find_hits_offset > 0`), editing the query queued
  a fresh offset-0 search whose settle read as a
  prepend: the new first page was spliced onto the
  window's hits, `find_searched` stayed on the old
  query, and no target published. A fresh failure
  from the window likewise read as a failed page:
  the old hits stayed painted under the new query
  with no failure headline, and stepping walked
  them instead of retrying.
- Fix: the queued fetch's `FindPageMode` (fresh /
  page / replace, v1's `search` page options) is
  kept on the session (`find_mode`, replacing the
  `find_replace` bool) and the settle branches on
  it. A fresh queue also drops a superseded page's
  landing flags (`selectNext`/`selectPrev`), as
  v1's request-id guard drops its answer. Held-page
  count through an edit, stale-row hiding (r88),
  failed-search index keeping (r90), paging
  append/prepend, and wrap-forward replace are
  untouched.

## Verification

- New test
  `find_edit_after_jump_window_searches_fresh_like_v1`:
  lands in a jump window via the uncounting-daemon
  walk, edits the query, and asserts the fresh
  settle paints only the new page at offset 0 with
  the new searched query, tail-default index and
  target; and that a fresh failure from the window
  names itself, hides the held rows, and retries
  on step.
- No parity re-measure; live surface only, seeded
  find scene unchanged (no seeded jump window).
  fmt/test/clippy outcome in the lane report; CI
  on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/rest.rs`, this doc).

## Remains

- Preview find-on-page (`preview/FindBar.tsx`, #439)
  still absent: it searches inside the preview
  webview's isolated world, which Rune's browser
  pane does not expose yet.
- Explorer folder/thread-root scope (and with it
  per-thread feature gating) still absent.
- JS-only editor regex syntax (lookaround,
  backreferences) still reports `Bad pattern` where
  v1 matches (r87 remains).
- Not release-ready: unsigned, Grope device test
  pending.

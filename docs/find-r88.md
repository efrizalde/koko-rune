# r88 find: stale result rows hide while searching/failed (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/find/FindBar.tsx` and
`apps/gpuix/src/find/store.ts`. Recent find lanes
(r85–r87) closed editor-regex dialect slices; this
lane audited the in-thread bar against the same pin
and found its result rows diverging.

## Gap fixed

- **Stale rows repainted during a re-search, and
  stayed after a failure.** v1 paints rows only for
  the criteria a settle published:
  `hits = searchedCurrent ? session.hits : []`, and
  `store.ts` moves `searchedKey`/`hits` together on
  settle — a fresh search keeps the old hits for the
  count alone (`findCount` reads them while
  `searchedKey` lags), and a failed search clears
  `hits: []` outright. Prev/next disable off that
  same empty list, and Show more goes with it.
  Ours keyed the painted page off `find_key`, which
  moves at queue time, over a `Load` that keeps held
  data through loading/failure — so editing hid the
  rows, the 120 ms debounce brought the old query's
  rows back (clickable, stepping to stale hits,
  Show more armed), and a failure left them painted
  under the failure headline. Now
  `Rest::painted_find_page` in `src/rest.rs` gates
  the painted page on settled (not loading, not
  failed) for the current criteria; the held page
  still feeds the count exactly as before, and a
  further page loading keeps its settled rows
  painted, as v1's paging does.

## Checked, already matching

- Count held through an edit/debounce, `Searching…`
  only while the daemon looks, failure headline,
  Showing line gated on done, step-searches-unsearched
  and failed-retry, paging append/prepend/replace,
  render cap and the more row's click-vs-keyboard
  split, date commit/invalid paint, close deletes
  the session, reading-row first jump, grapheme/NFD
  ranges — all as v1, untouched.
- Seeded find scene still paints its seeded page
  (settled `Ready`, criteria keyed), so seeded
  frames are untouched. No parity re-measure; live
  surface, no seeded frame change.

## Verification

- New test `find_rows_hide_while_searching_or_failed_like_v1`
  in `src/rest.rs`: settled rows paint, paging keeps
  them, edit+debounce hides them while the held page
  remains for the count, failure keeps them hidden,
  retry settle repaints.
- fmt/test outcome recorded in the lane report; CI
  on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/rest.rs` + this doc). No shared files touched.

## Remains

- A failed cross-thread jump paints the first page
  with no active match in v1 (`index: -1`: no row
  fill, next step lands on the first hit); ours
  represents it as index 0, so row 0 paints active
  and next steps to the second hit. Next find lane.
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

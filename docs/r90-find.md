# r90 find: failed jump leaves no active match (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/find/store.ts` + `find/model.ts`. The
r88 remains named this slice: a failed cross-thread
jump settles in v1 with `index: -1` over the first
page, so no result row paints active and the next
step lands on the first hit (`stepIndex`: -1 is
before the first). Ours represented it as index 0:
row 0 painted active and next stepped to the second
hit.

## Gap fixed

- `Rest::find_index` is now `Option<usize>`, `None`
  being v1's `index: -1`, set everywhere v1 sets -1:
  session open on a new thread, close/drop, criteria
  cleared, jump seeded and failed (`fail_jump`), and
  a settle with no hits (fresh via
  `first_index_from`, wrap-forward `replace`). A
  failed fresh search keeps the held page's index, as
  before: its rows stay hidden (r88) and a step
  retries instead of stepping it. Stepping already spoke `Option`
  (`step_index`), so next from `None` lands on the
  first hit and prev wraps to the last, as v1.
- Paint follows: the active-row fill requires
  `Some(index)` (clamped as before), and the count
  still reads from the first hit with no active
  match (v1 `countLabel`'s `Math.max(0, index)`;
  `FindCount::index` is `Option` now). The seeded
  find scene seeds its settled page with the first
  hit active, so seeded frames are untouched.

## Checked, already matching

- Count held through an edit, stale-row hiding
  (r88), paging append/prepend index arithmetic
  (prepend keeps v1 `index + take`, -1 included),
  jump probing/resolve, wrap-forward replace, and
  the failure headline — untouched.
- No parity re-measure; live surface, seeded scene
  unchanged by construction (seeded index explicit).

## Verification

- `archived_hit_jump_probes_and_resolves` now asserts
  the failed jump leaves `find_index: None` and next
  lands on the first hit; `find_count` test covers
  the no-active count. fmt/test outcome in the lane
  report; CI on the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/rest.rs`, `src/search_rpc.rs`, one seeded
  test assert in `src/main.rs`, this doc).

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

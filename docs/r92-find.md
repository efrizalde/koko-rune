# r92 find: date-only jump reveals its row (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/find/store.ts`, `find/mark.ts`,
`find/jump.ts`, `find/useFindJump.ts`, `find/FindBar.tsx`.
The r88–r91 remains (preview find-on-page, explorer
scope, JS-only editor regex) are substrate/big; this
lane audited the in-thread bar against the same pin
and found its date-only jump diverging.

## Gap fixed

- A date range alone is criteria in v1
  (`hasFindCriteria`: keyword, dates, or both), and
  its settle publishes a target with `searched: ''`.
  No wash or active mark paints for it (`findWash`
  and `useFindMark` both read the searched query),
  but the jump still lands: `useFindJump` pages the
  target in, `findRowIndex` falls back to the turn's
  main row (no answer match for an empty query), and
  with no mark element to place third-down from, the
  row is revealed at the viewport top
  (`scrollToItem(index + lead, 0)`).
- Ours published the same target and owed the same
  reveal, but `jump_to_target` always went through
  the highlight placement: `find_mark` is `None` for
  an empty searched query, so the post-layout read
  judged the reveal stale and scrolled nothing. The
  first settle, stepping, and picking a result row
  all left the transcript where it was while the
  count and active row moved.
- Fix: `jump_to_target` takes the searched query;
  empty (date-only) reveals the turn's main row at
  the viewport top via `scroll_key_to(turn-{idx}, 0)`,
  v1's row reveal with no mark. The fold holding a
  non-message target still opens first, as v1's
  `useFindInside` does regardless of query. Keyword
  jumps keep the unless-visible third-down placement
  untouched.

## Checked, already matching

- Count/Showing through edits, stale-row hiding
  (r88), no-active-match index (r90), fresh-vs-page
  settles (r91), paging append/prepend/replace,
  jump probing, date commit/invalid paint, close
  deletes the session — untouched.
- No parity re-measure; live surface only, seeded
  find scene seeds a keyword page, so seeded frames
  are untouched.

## Verification

- New test `find_date_only_settle_reveals_its_row_like_v1`
  in `src/rest.rs`: date-only criteria queue, settle
  publishes the target with no mark, and the owed
  reveal asks for a scroll. The transcript jump test
  asserts the same at `jump_to_target` grain.
- fmt/test/clippy outcome in the lane report; CI on
  the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/rest.rs`, `src/transcript.rs`, this doc).

## Remains

- A keyword target whose block paints no mark
  (Markdown hid the match, result still loading)
  reveals its row at the top in v1; ours still asks
  for the missing highlight and scrolls nothing.
  Next find lane.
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

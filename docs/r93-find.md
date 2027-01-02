# r93 find: keyword jump with no mark reveals its row (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`apps/gpuix/src/find/useFindJump.ts` + `find/jump.ts`.
This is the first remain named in `docs/r92-find.md`.

## Gap fixed

- v1's jump is reveal-then-place: unless the marked
  element is already shown in view, `useFindJump`
  reveals the target's row (`findRowIndex`: an answer
  piece holding the match, else the turn's main row)
  at the viewport top (`scrollToItem(index + lead,
  0)`), then places third-down once the marked
  element reports bounds. A block with no text to
  mark — Markdown hid the match, its result still
  loading — never reports, so it stays at the top of
  the viewport (the code's own comment).
- Ours read the active highlight's post-layout
  geometry and, when it could not resolve, placed
  unconditionally via `scroll_key_center_at` on the
  `find-active` key. When no mark paints that key
  never exists, so the placement scrolled nothing:
  count and active row moved, transcript stayed.
  (An elided-but-painted mark resolved by key, which
  is why the unconditional place existed.)
- Fix: `scroll_to_active` takes the target's row
  (answer row for an answer-message target, else the
  main row, mirroring `findRowIndex` at this app's
  row grain). The first read holds still for a mark
  in view, else reveals the row at the top and reads
  again: a mark that now reports places third-down
  (even if the reveal put it in view, as v1's first
  placement attempt does), one that still does not
  report stays at the row top. The seeded local fold
  knows no row and keeps the unconditional place;
  date-only jumps (r92), stale-reveal identity, and
  the unknown-viewport centre-unless-visible stand-in
  are untouched.

## Verification

- `jump_opens_fold_and_needs_older_page_like_v1` now
  asserts the reveal decision (`find_scroll`): in
  view stays, off-view/unreported with a row reveals
  first, no row places, after the reveal a reporting
  mark places and a missing one stays.
- No parity re-measure; live surface only, seeded
  find scene seeds no jump, so seeded frames are
  untouched.
- fmt/test/clippy outcome in the lane report; CI on
  the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/transcript.rs`, one call site in
  `src/rest.rs`, this doc).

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
- Before the transcript reports a viewport height,
  a no-mark keyword jump still centre-unless-visible
  on the missing key and scrolls nothing.
- Not release-ready: unsigned, Grope device test
  pending.

# r94 find: jump before first scroll report reveals its row (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), `find/useFindJump.ts`
as read for r92/r93. This is the last in-thread
remain named in `docs/r93-find.md`. Seeded find
frames (94.17% dark / 94.26% light vs
`reference-4dcaca7`) were eye-checked first: the
find panel itself — input, count, date row, result
rows — already lands on the reference; the frame
residual is backdrop (sidebar/composer/transcript
scroll) and text AA, other surfaces' lanes. So this
lane took the largest remaining find-surface
divergence, which is behavioral.

## Gap fixed

- `transcript_viewport_h` is only set by a scroll
  report, so a keyword jump settled before the
  first one (open a thread, find, type) hit
  `scroll_to_active`'s unknown-viewport guard and
  centre-unless-visible'd the `find-active` key.
  When the target's block paints no mark (Markdown
  hid the match, its result still loading) that key
  never exists, so the jump scrolled nothing while
  count and active row moved — the r93 gap, still
  open on this path. With a mark it also centred
  instead of v1's unless-visible third-down place.
- Fix: the guard now stands in only for the
  row-less seeded local fold. A target with a known
  row goes through the post-layout read regardless;
  the read's own viewport rect supplies the height
  the scroll report has not, and with neither the
  decision still reveals the row first
  (`find_scroll` at height 0), so a no-mark target
  stays at its row top as in v1 and a reporting
  mark places third-down. Local-fold, date-only
  (r92), and known-viewport jumps are untouched.

## Verification

- `jump_opens_fold_and_needs_older_page_like_v1`
  now asserts the unknown-viewport decision: no
  mark and unprovable-in-view mark both reveal the
  row first, and a keyword jump at viewport 0
  lands.
- No parity re-measure; live surface only, seeded
  find scene seeds no jump, so seeded frames are
  untouched. Ref/ours find crops eye-checked equal
  at panel grain.
- fmt/test/clippy outcome in the lane report; CI on
  the branch is the full gate.
- No JS/TS or Python added; find surface only
  (`src/transcript.rs`, this doc).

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

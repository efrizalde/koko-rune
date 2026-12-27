# Terminal/find r47 (scroll-on-search vs 7d6028d)

Base `1b48e1e` (origin/main, r46 merged). Ref pin
`7d6028d` v0.5.1. Terminal 95.34 / find 95.505
surface means at r46; residual verified shared-chrome
+ glyph AA (docs/term-r46.md, docs/find-r46.md), so
this lane takes owed behaviour, no layout px chased.

## Audit (verified in code at 1b48e1e)

Already landed, not re-done: `terminals.visibility` /
`activity.set` votes, terminal notifications (OS post
unfocused + toast with Open terminal, setting-gated),
agent-CLI menu + keyboard nav, pane resize on window
resize, Paste from… submenu, cursor blink/inactive
outline, box/block glyph rects (r38-r46).

Still owed and named: reading-row tracking +
closing-find position restore + placement third-down
(no scroll-offset read / user-scroll signal in Rune
here; centre-unless-visible stands), older-history
paging seam (whole transcript loads via `threads.get`,
so jumps resolve; perf, not behaviour), folded code
expansion (code blocks paint unfolded here), UTC find
dates (no tz database), Ctrl+2 / Ctrl+Shift+- (no Rune
keyChar), SGR-pixels deviation.

Two scroll-on-search gaps were real and bounded:

- Thread find: a plain first-page settle published the
  target but never set `find_reveal`, so the transcript
  did not scroll to the first match. Every other landing
  (replace / prepend / append / search jump) set it. v1
  `store.ts` sets `target` on settle and `useFindJump`
  scrolls to it, first page included.
- Terminal find: v1 `Terminal.tsx` `onChange` runs
  `find(v, false, -1)` per keystroke, which scrolls the
  match into view (`scrollToItem`, follow off). Ours
  moved the match + Line label in tick but scrolled only
  on Enter / prev / next (doc'd deviation).

## Change

- `rest::apply` first-page branch sets
  `find_reveal = find_target.is_some()` like the other
  landings; the existing poll drain reveals once the
  turn is loaded.
- Terminal: tick records the keystroke match row in
  `term_find_reveal`; the main poll drains it through
  `take_term_find_reveal` (`scroll_into_view_in
  "terminal-scroll"`, same primitive Enter/prev/next
  use), because tick has no Tx — the `find_reveal`
  pattern. No match / empty query owes no scroll (v1
  `setMatch(-1)`); open/close/step clear an owed scroll
  so it cannot land after a newer action.
- Tests: find settle asserts reveal owed; terminal
  keystroke asserts reveal owed, drained once, and a
  no-match keystroke owes none.

Seeded terminal/find scenes type no query, so parity
is expected unchanged; measured from CI snaps below,
not assumed.

## Measured

CI gate + Δ8 re-measure recorded at lane end in the
lane report (linux fmt/clippy `-D warnings`/test/snaps;
terminal + find frames vs `reference-7d6028d`).
No parity gain claimed; the claim is the behaviour,
with no regression.

## Left (named, not hidden)

- Reading-row first jump, closing-find restore,
  third-down placement, folded code, local dates —
  substrate/owed as audited above.
- Agent menu "New terminal on…" machine submenu and
  Browser/Changes/PR/Review/Recap rows (r46 left list).
- Ctrl+2 / Ctrl+Shift+- keyChar, SGR-pixels deviation.
- Not release-ready: unsigned, no device test.

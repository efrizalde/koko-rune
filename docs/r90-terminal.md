# Terminal r90 (write notice once per outage)

Lane `feat/r90-terminal` off `941b6d4` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/writeNotice.ts`,
`writeNotice.test.ts`, and `Terminal.tsx` (fresh
notice per terminal mount, `recovered()` on each
successful write and on reconnect) read as text
at `4dcaca7`. No paint change, so no parity
snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

Rune named every settled input failure: typing
into a dead connection replaced the inline
`Terminal input failed: …` line on every
keystroke. V1 notifies once per outage (#495);
repeats stay quiet until a write succeeds or
the connection is live again, which re-arms it.

- Each `Session` carries the latch (v1
  `createWriteNotice` per terminal): the first
  failure of an outage sets the error line,
  repeats keep that first failure standing. The
  typed line still restores on every failure.
- A successful write re-arms that terminal; a
  `terminals.list` settling ok (the connection
  live again, v1's reconnect `recovered()`)
  re-arms every terminal.
- Switching tabs starts a fresh budget, as v1's
  screen remounts per tab; picking the tab
  already shown remounts nothing and keeps the
  latch. A failure settling for a terminal
  already gone stays silent, as v1's closed
  input stream suppresses `onError`.
- Rune has no toast surface in this lane, so
  the notice is the existing inline error line,
  latched; v1's toast wording/action is not
  ported here.

Test: `write_notice_once_per_outage_matches_v1`
(first/repeat, per-terminal budget, recovery by
success, tab-switch re-arm vs same-tab pick,
reconnect re-arm, gone terminal silent).

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push (result recorded in
  the lane report; CI is the heavy gate).

## Left (named, not hidden)

- Recheck r89: v1 `selection.ts` at `4dcaca7`
  reads `WORD_SEPARATORS = ' ()[]{}\',\"`'`
  byte for byte — the `\'` is an escaped quote,
  there is no backslash separator. Rune's set
  (r89) therefore diverges: a Windows path
  double-clicks one segment where v1 takes the
  whole run. Not fixed here (one gap per lane);
  it is the obvious next terminal slice.
- The suggested-command bar (v1 `suggestion.ts`
  + `terminal-suggestion`) is still absent: no
  marker registry, no bar, no key-ends clearing.
  It needs the transcript insert path threaded
  through, so it is its own slice.
- Notice naming has no machine name to append
  (r85). Dark glyph-weight AA (shared text);
  header icon fringe (dock paint). SGR
  blink/overline unpainted, as v1 paints neither.
- Not release-ready: unsigned, no device test.

# Terminal r82 (tab seeding, lone marks, OSC 133)

Lane `feat/r82-terminal` off `2c0b3ae` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`resize`, `print`, `shellMark`).
Seeded scenes use none of these forms, so no
parity snap; terminal was 94.89 at r81.

## Gap fixed (`src/terminal.rs` only)

The three behaviour items left named by r81.
Rune reset tab stops to every-8 on resize,
joined every combining mark to the previous
cell, and stamped OSC 133 edges v1 leaves
unmarked:

- Tab stops survive resize as they stand —
  custom stops, cleared stops and stops past
  the new edge included. New stops seed every
  8 from the last stop below the new `cols`
  (v1 `resize` tail + `prevStop`): a custom
  stop at 3 continues 11/19/27…, a stop at the
  old `cols` (pending-wrap HTS) is the phase,
  a stop exactly at the new `cols` seeds
  nothing, and no stop below seeds from 0, so
  CSI `3g` (now `tabs = []` as v1, not a fill)
  regains defaults on the next resize. Both
  buffers seed; the hidden alternate buffer is
  still recreated fresh on a normal-screen
  resize, as v1 does.
- A combining mark joins only while the join
  state stands (v1 `join = width === 0 &&
  previous !== 0`, cursor past column 0). A
  lone mark — start of line, or after any
  control sequence since the base glyph —
  prints as its own cell and advances one
  column, with glyph width 0 for the wrap
  check (at `x == cols` it lands past the
  edge, the next glyph wraps), the insert
  count (insert mode overwrites, inserts
  nothing) and the join state (a second lone
  mark is its own cell too).
- OSC 133 `C` on a blank first row pends
  nothing (v1 `start = -1`); `D` with no `;`
  marks nothing and still consumes the
  pending command (v1 `split < 0` returns
  after clearing it). `D;` remains exit
  code 0 (`Number("")`), as before.

Test: `resize_tab_seeding_lone_marks_osc133_match_v1`
(lone/joined/insert/pending-wrap marks, blank-
first-row C, bare D, `D;`, default/custom/
cleared/shrink/old-`cols`/alternate tab
seeding, tab key landing on seeded stops).

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push:
  `CARGO_BUILD_JOBS=2 cargo test --bin koko-rune
  resize_tab_seeding_lone_marks_osc133_match_v1`
  (result recorded in the lane report; CI is
  the heavy gate).

## Left (named, not hidden)

- Dark glyph-weight AA (shared text); header
  icon fringe (dock paint). SGR blink/overline
  unpainted, as v1 paints neither.
- OSC 133 `D` exit codes parse as `i32` only;
  v1 `Number(...)` also takes `0x10`, `1e2`,
  surrounding spaces and codes past `i32`.
- Not release-ready: unsigned, no device test.

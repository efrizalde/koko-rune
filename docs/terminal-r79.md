# Terminal r79 (pending-wrap cursor + DSR)

Lane `feat/r79-terminal` off `ffd21ee` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`csi` `@`/`I`/`Z`/`P`/`X`/`g`/`n`,
`escape` `H`, `control` `0x88`). No paint-token
change; cursor/tab state only, so no parity snap
(seeded scenes never park in pending wrap before
a tab or cell-edit sequence, and DSR is a reply,
not paint).

## Gap fixed (`src/terminal.rs` only)

First two items left by r78, one cursor cluster.
In pending wrap (`x == cols`, a full row just
printed) Rune clamped the cursor to `cols - 1`
before tab and cell-edit sequences where v1
does not, and DSR subtracted the origin margin:

- CSI `Z` (CBT) clamped then moved to the
  previous stop; v1 breaks without moving when
  `x >= cols`, as CSI `I` already did here. Both
  now guard on `x < cols` before stepping.
- CSI `g`, ESC `H`, and C1 `0x88` wrote the tab
  stop at `cols - 1`; v1 writes `buf.tabs[x]`
  raw, so in pending wrap the stop lands at
  index `cols` (the array grows) and the last
  column's stop is untouched. New `Grid::set_tab`
  is the one raw-column writer for all three.
- CSI `@`/`P` clamped only a local copy, leaving
  `x == cols` standing after acting on the last
  column; CSI `X` used `x == cols` and erased
  nothing. V1 calls `restrictCursor()` first in
  all three, so the cursor lands on `cols - 1`,
  acts there, and stays.
- DSR (`CSI 6n`) in origin mode answered
  `y + 1 - top`; v1 answers raw `y + 1`, the
  same row DECXCPR (`CSI ?6n`) already gave.

Test: `pending_wrap_cursor_and_dsr_match_v1`
(10-col grid filled to pending wrap: `I`/`Z`/`3Z`
do not move, `@`/`P`/`X` restrict to column 9
and blank it, HTS/C1-HTS set `tabs[10]` not
`tabs[9]`, CSI `g` clears `tabs[10]` leaving a
stop at 9 that a later tab still lands on, DSR
in origin mode over rows 2-4 answers raw `3;3`).

## Verification

- `rustfmt` on the touched file, clean.
- Targeted test attempted after push
  (`CARGO_BUILD_JOBS=2 cargo test --bin koko-rune
  pending_wrap_cursor_and_dsr_match_v1`) but did
  not finish locally: ~15 min with no output at
  load ~9, 12 lanes' cargo runs contending, no
  error seen — stopped it; the test is in the
  tree for CI, the heavy gate. Clippy likewise
  not run locally for the same reason.

## Left (named, not hidden)

- OSC 8 with no second `;` is inert in v1, Rune
  clears the link. `parseColor` also takes
  `#rgb`/`#rrrgggbbb` forms, Rune only `#rrggbb`.
- SGR 6 sets blink in Rune, v1 only 5; an invalid
  extended-colour mode (`38;7`) clears the colour
  in Rune, v1 leaves it and consumes the tail;
  `38;5;n` past 255 wraps (`& 0xff`) in v1,
  clamps in Rune.
- OSC 133 `D` with no exit code marks nothing in
  v1, Rune stamps 0; `C` on a blank first row
  pends nothing in v1, Rune pends row 0.
- A lone combining mark (no join) prints as its
  own cell and advances in v1; Rune joins the
  previous cell or drops it at column 0.
- Tab-stop storage across resize: v1 seeds new
  stops from the last existing stop (including
  one at the old `cols`), Rune resets to every
  8 on resize. Pre-existing, wider than this lane.
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

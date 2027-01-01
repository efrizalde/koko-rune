# Terminal r77 (erase-style blank rows)

Lane `feat/r77-terminal` off `21914ef`, rebased
onto `389e8bc` as sibling r77 lanes landed (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`blank`, `setPen` erase style,
`scrollRegion`, CSI `L`/`M`/`S`/`T`, escape `M`).
No paint-token change; the cells a scroll writes
now carry the background v1 writes, so no parity
snap (seeded scenes set no background before a
scroll).

## Gap fixed (`src/terminal.rs` only)

Every blank row Rune scrolled or spliced in was
empty (`blank_row` = no cells), so with a
background colour set (e.g. a full-screen program
painting `CSI 41m` then scrolling) the new row
painted the pane background where v1 paints the
erase background across the row. v1
`blank(this.erase, this.cols, wrapped)` — erase
style is back-color-erase, background only
(`setPen`) — is what `scrollRegion` (line feed /
index / print wrap), reverse index (`ESC M`),
CSI `S`, and CSI `L`/`M` insert. The one
asymmetry: CSI `T` inserts `blank(0, cols)`, so
its row stays empty even with a background set.
And v1 `blank` materializes cells only for a
non-zero style, so with no background set the
erase row is empty too.

- New `Grid::erase_blank_row(wrapped)`: a
  `blank_row` filled with `cols` blank cells in
  `erase_pen()` when a background is set, empty
  otherwise.
- `scroll_region`, `reverse_index`,
  `scroll_up_region`, and the IL/DL splice in
  `apply_csi` use it. `scroll_down_region` keeps
  `blank_row`, with the v1 `T` asymmetry named
  at the site. Buffer creation and resize blanks
  stay empty, as v1 `blank()` there.

Test: `erase_blank_rows_carry_background_like_v1`
(red bg + bold armed; line-feed scroll, RI, SU,
IL, DL rows filled with background-only cells,
SD row empty, no-background SU row empty).

## Verification

- `cargo fmt --check` clean. Targeted
  `cargo test --bin koko-rune
  erase_blank_rows_carry_background_like_v1`
  could not run: the crate does not compile on
  current main for reasons outside this lane
  (6 errors, all in `src/main.rs` /
  `src/settings.rs` — E0063 `ThreadRow` fields,
  E0308, E0502; none in `src/terminal.rs`).
  The test is in the tree for CI once main
  compiles again; full gates in CI (1.5 shared
  CPUs, 12 lanes compiling in parallel). No
  parity snap: cell style state, no paint
  change.

## Left (named, not hidden)

- Blank-cell style elsewhere in print: insert-mode
  printing inserts cells in the full pen style in
  v1 (`insertCells(..., this.style)`), Rune uses
  the erase pen; the orphaned wide-half blank
  after a print is full style in v1, default pen
  in Rune.
- DSR (`CSI 6n`) in origin mode: v1 answers raw
  `y + 1`, Rune subtracts the top margin.
- Pending-wrap column (`x == cols`): v1 CSI `I`/`Z`
  break without moving, CSI `g`/HTS set or clear
  the tab at `cols`; Rune clamps to `cols - 1`
  first. CSI `@`/`P`/`X` restrict the cursor in
  v1, Rune leaves `x` standing.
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
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

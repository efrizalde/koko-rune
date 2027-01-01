# Terminal r78 (print blank-cell style)

Lane `feat/r78-terminal` off `86aba80` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`print`, `insertCells`, CSI `@`).
No paint-token change; blank cells a print
writes now carry the style v1 writes, so no
parity snap (seeded scenes arm no pen before an
insert-mode print or wide overwrite).

## Gap fixed (`src/terminal.rs` only)

First item left by r77: blank-cell style in
print. Rune's `insert_cells` always used the
erase pen (background only), so insert-mode
printing blanked cells — a wide glyph cut at
the cursor or truncated at the right edge —
without the pen's foreground/attributes, where
v1 `print` calls
`insertCells(line, this.x, width - oldWidth, this.style)`,
the full pen. Only CSI `@` inserts in the
erase style (`insertCells(..., this.erase)`).
The orphaned wide second half left under the
cursor after a print likewise blanked to the
default pen in Rune; v1 `setCell`s it `NULL`
in `this.style`.

- `insert_cells` takes the blank `Pen` from
  its caller (v1's `style` parameter):
  insert-mode print passes the full pen,
  CSI `@` passes `erase_pen()`.
- The orphan blank in `print_char` uses the
  print pen instead of `Pen::default()`.

Test: `print_blank_cells_carry_full_pen_like_v1`
(red fg/bg + bold armed; insert-mode print
truncating a wide glyph at the edge blanks
full-pen, CSI `@` on the same row blanks
erase-only at both ends, wide-first-half
overwrite orphans a full-pen blank).

## Verification

- `cargo fmt` on the touched file, clean.
  Targeted test attempted after push but did
  not finish locally (load ~17, 12 lanes
  compiling on 1.5 shared CPUs; stopped in
  dependency compilation, no error seen) —
  the test is in the tree for CI, the heavy
  gate. No parity snap: cell style state, no
  paint change.

## Left (named, not hidden)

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

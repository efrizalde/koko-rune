# Terminal r73 (CSI `b` repeat preceding)

Lane `feat/r73-terminal` off main `8e90eed` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`print`, `csi`, `repeatPreceding`,
`control`, `escape`, `writeInner`). No paint change, so
no parity snap.

## Gap fixed (`src/terminal.rs` only)

The r72 leftover: CSI `b` repeated the raw last char
through the current charset, and `last_char` was never
cleared, so it repeated after cursor moves, SGR,
charset designates, OSC, or newlines. v1 carries
xterm's preceding join state instead:

1. **`joinWidth` replaces `last_char`.** `print` sets
   it to the printed glyph's width (a combining join
   keeps the base width); `control`, `escape`, OSC
   termination, and every CSI clear it, with `csi`
   capturing it first so only `b` reads it. DEL is
   ignored in ground state in v1 and keeps the join.
   DECALN fills cells directly in v1, so its `E`
   prints here clear the join again after.
2. **`repeatPreceding` reprints cell text.** The cell
   ending at the cursor (`x - width`) is read and its
   text reprinted `count` times through `print_char`:
   a DEC `q` cell repeats as U+2500, a Dutch `ij` cell
   repeats as separate `i`/`j` cells, and a wide glyph
   with a combining mark repeats whole. Chained CSI
   `b` keeps joining because the repeat's own prints
   set the join width again, as v1.

Test: `repeat_preceding_reprints_cell_text_only_when_joined`
(DEC cell text, `ij` cell/column count, wide+combining
cluster, chained repeat, DEL keeps join, and SGR /
cursor-move / designate / OSC / ESC / BEL / LF / no
preceding all repeat nothing).

## Verification

- Targeted fmt + test and clippy as reported in the
  lane return; full gates in CI. No parity snap: VT
  repeat state, no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows, outside this lane's file, left for a
  dock/rest lane (carried from r68-r72).
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

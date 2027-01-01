# Terminal r75 (DECALN direct fill)

Lane `feat/r75-terminal` off `a86dc7e` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`escape` case `'#8'`). No paint change
beyond the cells DECALN itself writes, so no parity
snap.

## Gap fixed (`src/terminal.rs` only)

The gap r74 named: Rune ran DECALN (`ESC #8`) by
printing `E` through `print_char` with the current
pen and left the scroll margins standing. That also
let the armed charset translate the fill, insert
mode shift it, and wrap/scroll fire at the edges,
and homed through `set_cursor`, so origin mode
landed the cursor on the top margin. v1 fills cells
directly; Rune now mirrors `escape` `'#8'`:

- Every row of the active buffer gets `cols` cells
  of `E` at style 0 (`Pen::default()`, width 1) and
  `wrapped` cleared. Row identity and OSC 133 exit
  marks ride along, as v1 rewrites only
  chars/styles/wrapped.
- The active buffer's scroll margins reset to the
  full screen (`top = 0`, `bottom = rows - 1`); in
  the alternate buffer the normal screen and its
  margins stand.
- The cursor homes to (0, 0) directly, not through
  origin-mode addressing.
- Pen, charset, insert mode and scrollback history
  are untouched, so the next print still uses the
  armed state.

Test: `decaln_fills_cells_directly_like_v1_escape`
(history + wrapped row + narrowed margins + origin
mode + red bold pen + DEC charset + insert mode
armed before `ESC #8`; style-0 fill, wrapped
cleared, margins reset, exit mark kept, cursor
(0, 0), history unchanged, next print still DEC
`q` in the armed pen inserted ahead of the `E`s;
alternate-buffer fill leaves the normal screen
standing).

## Verification

- Targeted fmt + test and clippy as reported in the
  lane return; full gates in CI. No parity snap:
  VT fill state, no paint change.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows, outside this lane's file, left for a
  dock/rest lane (carried from r68-r74).
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

# Terminal r76 (mouse row clamp = fitted rows)

Lane `feat/r76-terminal` off `a44d9e3` (judge koko
`4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/Terminal.tsx` read as text at
`4dcaca7` (`reportMouse`, wheel `terminalWheelCell`).
No paint change, so no parity snap.

## Gap fixed

The gap r68-r75 carried: all three mouse-report sites
in `src/rest.rs` (row drag down/move/up, wheel,
1003 any-motion hover) clamped the reported screen
row at `terminal::ROWS - 1` (23), the PTY create
height. The pane fit resizes the grid away from 24
(`fit_terminal(538, 800)` = 35 rows), so on a tall
pane clicks/wheel/hover on rows 24-34 all reported
row 23 to tracking programs, and on a short pane
reports could name rows past the screen. v1 clamps
to the fitted grid: `reportMouse` uses
`min(model.rows - 1, ...)` and the wheel passes
`model.rows` to `terminalWheelCell`.

- `src/terminal.rs`: `Session::rows()` (fitted grid
  rows, mirroring `cols()`) and
  `mouse_screen_row(paint_row, history_offset,
  grid_rows)` — history rows clamp to the screen
  top, bottom clamps at `grid_rows - 1`.
- `src/rest.rs`: the three sites capture
  `session.rows()` and call `mouse_screen_row`;
  no `terminal::ROWS` clamp remains there. The
  SGR-pixels (1016) `py` follows the corrected row.

Test: `mouse_screen_row_clamps_to_fitted_rows_like_v1`
(35-row session reports row 30 as itself, clamps
99 -> 34, history offset top-clamps and shifts;
10-row session clamps 20 -> 9).

## Verification

- Targeted fmt + test and clippy as reported in the
  lane return; full gates in CI. No parity snap:
  report bytes only, no paint change.

## Left (named, not hidden)

- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

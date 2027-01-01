# Terminal r80 (SGR blink + extended colour)

Lane `feat/r80-terminal` off `16f9f75` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`sgr`, `extractColor`, `color`). Pen
state only; seeded scenes use valid SGR, so no
parity snap.

## Gap fixed (`src/terminal.rs` only)

The SGR cluster left by r79. Rune set blink on
SGR 6, cleared the colour on an invalid or
truncated extended-colour sequence, clamped the
palette index, and let an invalid colon form eat
the next `;` param. V1 does none of that:

- Blink sets on SGR 5 only; 6 is inert.
- `extractColor` always produces a colour for
  modes 2/5: missing components read 0 (`38;5`
  is index 0, `38;2;10` is rgb(10,0,0)), the
  index wraps `& 0xff` (`38;5;300` is 44, not
  clamped 255), RGB clamps at 255.
- Any other mode (including bare `38`) leaves
  fg/bg/underline colour standing but still
  consumes its tail: up to five following params,
  six when the mode is 0 (v1's colour-space slot
  never opens, so the accumulator runs one
  longer). The param after the eaten tail runs.
- Colon forms keep that split: `38:7:1;3` leaves
  fg and the `3` still runs. `sgr_params` marks
  the already-consumed invalid colon mode with
  a `-1` sentinel for `extended_color` (real CSI
  params are digits, so `-1` cannot collide);
  valid colon forms flatten as before and now
  wrap/clamp through the same path.

Test: `sgr_blink_and_extended_colour_match_v1`
(6 inert / 5 blink, invalid mode keeps fg and
eats bold, five- and six-param tails, bare 38,
colon-invalid with following italic, missing
components, index wrap semicolon + colon, RGB
clamp, bg/underline invalid-mode keep).

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push:
  `CARGO_BUILD_JOBS=1 cargo test --bin koko-rune
  sgr_blink_and_extended_colour_match_v1`
  (result recorded in the lane report; CI is
  the heavy gate).

## Left (named, not hidden)

- OSC 8 with no second `;` is inert in v1, Rune
  clears the link. `parseColor` also takes
  `#rgb`/`#rrrgggbbb` forms, Rune only `#rrggbb`.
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

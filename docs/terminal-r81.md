# Terminal r81 (OSC 8 truncation + XParseColor)

Lane `feat/r81-terminal` off `2b9ea82` (judge
koko `4dcaca7` v0.5.8 = pin). Evidence: v1
`apps/gpuix/src/terminal/vt.ts` read as text at
`4dcaca7` (`oscCommand`, `parseColor`). Pen and
colour-override state only; seeded scenes use
valid OSC forms, so no parity snap.

## Gap fixed (`src/terminal.rs` only)

The first cluster left by r80. Rune cleared the
OSC 8 link on a truncated sequence and only
parsed `#rrggbb`; v1 does neither:

- OSC 8 with no second `;` (`ESC]8;id=1`, bare
  `ESC]8`) is inert and keeps the standing link
  (`at < 0` returns). Only `ESC]8;;` with an
  empty URI clears it, as before.
- `parseColor` hash forms take 3, 6, 9 or 12 hex
  digits (`#rgb`, `#rrggbb`, `#rrrgggbbb`,
  `#rrrrggggbbbb`); each channel scales by its
  digit count. Other lengths (2, 4, 5, 15, …)
  leave the colour standing.
- The `rgb:r/g/b` form now matches v1's regex:
  case-insensitive prefix, exactly three
  channels of 1-4 hex digits (a fifth digit, a
  missing channel or a fourth `/part` rejects
  the whole spec instead of being ignored), and
  channels round (`Math.round`) instead of
  truncating (`rgb:010/000/000` is 1, not 0).

Applies everywhere `parse_xcolor` runs: OSC 4
palette, OSC 10/11/12 fg/bg/cursor.

Test: `osc8_and_xcolor_match_v1` (truncated
OSC 8 keeps link, `;;` clears, hash 3/6/9/12,
invalid hash lengths inert, rgb rounding +
uppercase + malformed inert, OSC 4 hash form).

## Verification

- `rustfmt --edition 2024` on the touched file,
  clean. Committed and pushed before the test
  run, per lane rule.
- Targeted test after push:
  `CARGO_BUILD_JOBS=1 cargo test --bin koko-rune
  osc8_and_xcolor_match_v1`
  (result recorded in the lane report; CI is
  the heavy gate).

## Left (named, not hidden)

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

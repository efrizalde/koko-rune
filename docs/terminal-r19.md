# Terminal round 19: v1 metrics, underline styles, width table

Lane `feat/terminal-r19` from main `d7c3d4e`, refs
`reference-8b581ff`. Recorded from v1 `terminal/`
(`Terminal.tsx`, `vt.ts`, `underline.ts`, `palette.ts`,
`width.ts`, `fit.ts`).

## Parity paint

The pane painted 12px/400 mono with -0.22 tracking at
pl 25, cell math 7.2, foreground as a 0.67/0.70 alpha
wash. v1 is JetBrains Mono at `12 * CELL / 7.2` =
11.667px, weight 300 (bold 500), `CELL` 7, text 24px
from the dock edge (`PAD_X`), palette foreground at
full opacity. Ported those constants to the pane and
the embedded account terminal: font, pl 24 / pt 14
(first cap y113, ink x758-1142, both themes, matching
the refs), cell 7 in drag/wheel/pointer/selection/
cursor math, bold span weight 500, dim as the v1 0.5
blend, bold ANSI 0-7 foregrounds brightened to 8-15
(`drawBoldTextInBrightColors`, including the inverse
swap), selection `rgba(37,63,99,0.2)` light /
`rgba(180,203,255,0.25)` dark, cursor bar 1x21 /
underline 7x1 at the row foot / block 7x21 in the
palette cursor colour. The exit-mark gutter keeps its
absolute position after the pl shift.

Seeded Δ8 whole-frame vs `reference-8b581ff`, local
CPU painter, exact: light 95.1720 -> 95.2679, dark
94.8641 -> 94.9501, mean 95.0181 -> 95.1090
(+0.0909). Remaining pane residual is glyph family
(Geist Mono here, JetBrains Mono in v1) and AA.

## VT / wrap / exit marks

- Underline style and colour: `Pen.underline_style`
  (SGR `4:2`-`4:5`, 21 = double, 24 clears) and
  `Pen.underline_color` (SGR 58, 59 clears) were
  dropped before; now parsed (colon and semicolon
  forms) and painted as v1 `underlineRects` rects
  (double/curly/dotted/dashed/coloured) in the pane;
  the account terminal paints the coloured single
  underline. Hidden runs paint no underline (v1
  `drawnUnderline`). SGR 0 keeps the OSC 8 link, as
  v1 `sgr` does.
- Width table: `char_width` carried a coarse subset;
  now the full v1 `width.ts` zero/double ranges
  (144 + 14 ranges, binary search), so wrap points
  for Indic marks, variation selectors, angle
  brackets and the rest match xterm. A zero-width
  mark at the wrap edge joins the last cell (tested).
- Exit marks unchanged in behaviour (OSC 133 C/D,
  wrapped first row, reflow, erase rules from earlier
  lanes); gutter position preserved under the new pad.

Still owed: blink/overline paint (v1 paint does not
draw them either), box/block custom glyph rects
(v1 `glyphs.ts`), cursor blink/inactive outline,
paste-from menu. Not release-ready: unsigned, Grope
device test zero.

# r81 find: output/terminal find press + active paint (v1 4dcaca7)

Judge: koko `4dcaca7` (v0.5.8), read via `gh api`:
`kit/IconButton.tsx` + `kit/Button.tsx` +
`kit/controls.ts` (ghost hover ink 0.06, press
0.09; `iconButton.activeBg` = accent tint acc
0.11 light / 0.16 dark, `activeFg` = accentFg;
a lit IconButton keeps `activeBg` on hover and
press), and the find callers
(`transcript/OutputView.tsx` find toggle +
prev/next, `terminal/Terminal.tsx` ghost
previous/next/Close). The editor and thread find
bars already paint this (option toggles r69,
press washes on their helpers); the output and
terminal bars were the two find surfaces left
without it.

## Gaps fixed

- **Output find toggle lit ink-wash, not accent.**
  With find open, v1's toggle is an `active`
  IconButton: accent tint behind an accent glyph.
  Ours painted a neutral ink wash (0.08) behind a
  `text` glyph — the same neutral treatment as
  every toggle in that header. The shared
  `icon_btn` now paints the tint + `accent_fg`
  glyph for a lit toggle (find, wrap, expand —
  all v1 `active` IconButtons), and hover/press
  hold the tint instead of washing over it.
- **No press wash on output find buttons.** Prev/
  next (and the header buttons sharing the
  helper) hovered at ink 0.06 but never deepened
  under the pointer; v1 ghost press is 0.09.
  `press_fill` now carries it, gated off while
  disabled, as v1 gives a disabled button no
  hover/active paint.
- **Terminal find buttons likewise.** The ghost
  previous/next/Close hovered at 0.05 with no
  press state; they now hover 0.06 and press
  0.09, the `controls.ts` ghost pair the other
  find bars already use.

## Checked, already matching

- The copy button's copied fill is not v1
  `active` (its glyph swaps instead), so it
  keeps its plain wash and `text` ink; only
  toggles take the tint. Its check-glyph swap
  remains transcript surface, not find.
- Disabled output prev/next keep no hover, no
  press, no tab stop; keyboard stops, pressed
  states, lit glyphs (r75/r77/r78) unchanged.
- Rest paint changes only where a toggle is lit
  (toward v1); no seeded scene opens the output
  viewer or the terminal find bar, so seeded
  frames are untouched. No parity re-measure.

## Verification

- `cargo fmt -- src/output_view.rs src/rest.rs`
  and ohmyrust audit `--changed` outcome recorded
  in the lane report; CI on the branch is the
  full gate (clippy/test/snaps).
- No JS/TS or Python added; find surface only.

## Remains

- Explorer search text mode and preview
  find-on-page still absent (r78 remains).
- Kit IconButtons/Buttons outside the find bars
  still lack lit glyphs/labels, press washes,
  and active tints where their helpers do not
  paint them; the find helpers are the pattern.
- Not release-ready: unsigned, Grope device test
  pending.

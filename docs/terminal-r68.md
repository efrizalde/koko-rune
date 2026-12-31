# Terminal r68 (margin clamp, SU scrollback, OSC colour pairs)

Lane `feat/r68-terminal` off main `ff431ce` (judge koko
`4dcaca7` v0.5.8). Evidence: `parity/r5/reference-4dcaca7/
terminal-{light,dark}-1280x820.png` (manifest `v1_rev`
4dcaca7) plus v1 `terminal/{Terminal.tsx,vt.ts,keys.ts}`
read as text at `4dcaca7`. No terminal files moved in
44e1640..4dcaca7 (`docs/refs-4dcaca7.md` delta map has
no terminal lane), so these are residual gaps, not a
pin delta.

## Frame metrics (reference-4dcaca7, measured)

Terminal pane ink: first line y113-124, six lines to
y218-229, pitch 21px as painted (v1 `ROW` 21.5 in
`Terminal.tsx`, capture lands on 21; Rune paints 21 —
r60 already matched row for row, unchanged here).
Ink x758-1142 dark; pane bg dark `rgb(21,21,21)`,
light `rgb(241,240,234)`. Terminal-dark ink rows are
byte-identical in position to reference-44e1640
(113/133/154/176/197/218 starts both pins). No
metrics/ink token diff to fix; the dark glyph-weight
AA residual stands (shared text, r60).

## Gaps fixed (all `src/terminal.rs`)

1. **CSI A/B/E/F ignored scroll margins.** Rune
   clamped up/down to screen edges (origin mode
   aside); v1 `vt.ts` clamps a cursor inside the
   region at the region edge, full count outside.
   Now `move_cursor_vertical` ports that, and
   relative moves go through v1 `moveCursor`
   (restrict, then `setCursor`), including the
   origin-mode margin re-add xterm.js does
   (vt.test: region 2..4, `99B` -> row 3, `99A` ->
   row 2). CSI `e`/`C`/`D`/`G` share the same path.
2. **CSI S fed scrollback.** SU reused the
   line-feed scroll, so rows a program scrolled up
   with `CSI S` entered history and resurfaced on
   scrollback scroll; v1 splices inside the region
   only. New `scroll_up_region`, no `remember`.
3. **CSI r past-screen bottom was a no-op.**
   `CSI 2;999r` left margins untouched; v1 treats a
   missing/zero/past-screen bottom as the last row.
4. **OSC colour sequences took one slot only.**
   OSC 4 index;spec pairs after the first, OSC 104
   indices after the first, and successive OSC
   10;fg;bg;cursor specs were dropped; v1 loops
   all of them. Colour query answers now match v1
   `rgb16` + ST (`rgb:ffff/0000/0000 ESC\`), not
   8-bit + BEL.
5. **Soft reset cleared newline mode.** v1
   `softReset` leaves LNM alone; Rune cleared it,
   so `CSI 20h` + `CSI !p` lost CR-on-LF.

Test: `margin_clamp_scroll_up_and_osc_colour_pairs`
(margins, origin quirk, region bottom, SU history,
LNM, OSC pairs/slots/query bytes/104). One existing
OSC 4 query assertion updated to the v1 bytes.

## Left (named, not hidden)

- Mouse row clamp in `src/rest.rs` still caps at
  `terminal::ROWS` (24) instead of the session's
  fitted rows — rest.rs is shared with other r68
  lanes, left for a dock/rest lane.
- Title stack (`CSI 22/23 t`): second-param gate,
  cap 10, and empty-title push still diverge.
- Dark glyph-weight AA (shared text); header icon
  fringe (dock paint). SGR blink/overline unpainted,
  as v1 paints neither.
- Not release-ready: unsigned, no device test.

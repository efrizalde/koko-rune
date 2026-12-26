# Terminal r45 (custom glyph rects vs 9f61367)

Base `cf8b560` (origin/main, r44 merged). Ref pin
`9f61367` v0.5.1, Δ8/255 whole-frame 1280x820.
Baseline terminal 95.48 light / 95.18 dark
(surface 95.3300, r44 merged measure).

## Eye-compare: parity residual is AA-only

CI snaps at the r44 merge (`52008997251`, head
`b744974`) against `parity/r5/reference-9f61367/`,
eye-checked light and dark, region Δ8 via xtask
compare:

- Pane header (x732-1280, y42-92): 98.39 / 98.22.
- Pane text rows (y92-260): 92.03 / 91.32 — glyph
  rasterisation only; geometry, line extents and
  ink colour match by eye, ours the heavier fringe
  the r41 lane already measured optimal (ink alpha
  0.90/0.97, weight trials reverted as negatives).
- Empty pane (y260-820): 100.00 / 100.00.
- Rest of frame (x0-732): 93.41 / 93.01 — sidebar
  and centre transcript, other lanes' surfaces,
  carrying most of the frame's bad px.

No real ink/geometry/glyph diff left in the pane
at this pin, so this lane takes the owed terminal
behaviour instead, per the behaviours audit §6.

## Change: box/block custom glyph rects

Audit §6 still listed "box/block custom glyph
rects"; the blink/overline and cursor items beside
it are settled (v1 paints neither SGR blink nor
overline; cursor blink/inactive outline landed
r38). v1 judge `terminal/glyphs.ts` + the
`TerminalLine` overlay paint at `9f61367`, read as
text: U+2500-257F box drawing and U+2580-259F
blocks paint as rectangles filling the whole cell
(xterm `customGlyphs`), because a font glyph is
shorter than the row height and vertical lines /
blocks would gap between rows. Until now we
font-drew them, so TUI borders and block art
(TUIs, progress bars, `btop`-style output) broke
up between rows.

- `terminal::glyph_rects` / `is_custom_glyph` port
  `glyphs.ts` exactly: the 125-entry BOX weight
  table (U+2571-2573 diagonals absent, font-drawn),
  light 1px / heavy 3px / double paired strokes,
  eighths, half blocks, shade alpha 0.25/0.5/0.75,
  quadrants. Table generated from the v1 source,
  not hand-transcribed.
- `terminal::plain_and_glyphs` is the v1
  `TerminalLine` split: width-1 custom cells hold
  a space in the plain text, rects ride as
  overlays; hidden runs keep the font glyph
  (transparent) with no rects.
- Both painters wire it, since v1 embeds the same
  `Screen` in the account sheet: dock pane
  (`rest.rs`) and embedded login terminal
  (`main.rs`). Rect ink follows the span ink —
  resolved fg (bold-bright, inverse), dim at half
  alpha, default fg at the pane ink alpha
  0.90/0.97 (solid in the account terminal, whose
  text is solid), shade alpha multiplying. Rects
  paint over the text, under selection/find/cursor,
  as in v1. Row height is our 21 (v1 21.5,
  compensated elsewhere) so rects join row to row.
- One unit test porting v1 `glyphs.test.ts` plus
  the paint split (blanking, diagonal, hidden,
  double-stroke count).

Seeded terminal scenes are plain ASCII, so parity
is expected unchanged; measured below from CI
snaps, not assumed.

## Measured

CI `52011868034` linux green at `4174fe7`
(fmt + clippy `-D warnings` + test + snaps;
windows still in progress at report). Local
ohmyrust audit 0 errors / 96 warnings, exactly
the `cf8b560` baseline. Snaps from that run, Δ8
vs `reference-9f61367`: terminal light 95.48,
dark 95.18 — byte-identical PNGs to the r44
merge snaps, delta 0.00 on both frames, as
predicted for a behaviour-only slice (seeded
scene has no box/block glyphs). No parity gain
claimed; the claim is the glyph behaviour, with
no regression. Surface mean stays 95.3300,
4.6700 behind.

## Left (named, not hidden)

- Paste-from… submenu waits on the machines
  clipboard model; agent menu still has no
  "New terminal on…" machine submenu or
  Browser/Changes/PR/Review/Recap rows.
- Ctrl+2 / Ctrl+Shift+- have no Rune keyChar;
  find-bar scroll-per-keystroke and SGR-pixels
  deviations unchanged.
- Pane text residual stays glyph rasterisation
  (r41 negatives stand); no Δ8 gain claimed here.
- Not release-ready: unsigned, no device test.

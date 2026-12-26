# Round 39 dock parity (vs 6b5042c refs)

Lane `feat/dock-r39`, base main `aa1a9a0`.
Judge: `parity/dock/reference-6b5042c` (latest filed;
dock region byte-identical to 3a8730e except notes).
Δ8/255, seeded CI snaps: base run 51917298275 (main
`aa1a9a0`, linux green), lane runs 51918753287 /
51920175995 (linux green: fmt + clippy `-D warnings`
+ test; one intermediate run failed fmt only, fixed).
Dock region x726-1280 is the lane measure; whole
frame beside it.

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 92.8883/97.9367 | 92.9035/97.9623 |
| changes dark | 89.9869/97.6343 | 90.0067/97.6664 |
| history light | 92.7309/97.5731 | 92.7461/97.5986 |
| history dark | 89.7321/97.0457 | 89.7519/97.0778 |
| files light | 93.5327/99.4255 | 93.5478/99.4510 |
| files dark | 90.6733/99.2203 | 90.6931/99.2524 |
| editor light | 92.6964/97.4932 | 92.7115/97.5187 |
| editor dark | 89.4393/96.3692 | 89.4591/96.4013 |
| pulls light | 92.8965/97.9636 | 92.9117/97.9891 |
| pulls dark | 90.0355/97.7454 | 90.0554/97.7776 |
| previews light | 93.2075/98.6742 | 93.2227/98.6997 |
| previews dark | 90.3048/98.3688 | 90.3246/98.4010 |
| notes light | 92.6358/97.3532 | 92.6509/97.3787 |
| notes dark | 89.7014/96.9748 | 89.7212/97.0069 |

Dock mean (14 frames): whole 91.4615 -> 91.4790,
region 97.8413 -> 97.8701. Worst frame stays
editor-dark, region 96.3692 -> 96.4013. No frame
regressed; measured over all 48 filed 6b5042c
frames, no surface regressed either (per-image
93.6268 -> 93.6404; settings/onboarding/projects/
tasks/terminal/find/machines/palette identical or
+0.0002, the rest up with the dock).

Landed, each measured off the refs before editing:

- Titlebar panel glyphs were an 18x16 rect painting
  13x12 with half-pixel strokes; the refs paint
  14x14 (dock toggle x1240-1253 y16-29, divider
  x1248, split/left-panel the same), which is the
  square Lucide rect 3,3,18,18 with divider at 9/15
  — as dock.rs already had it. PANEL/PANEL_R/WINDOW
  in main.rs now square. Geometry alone: region
  mean +0.0143, every dock frame up.
- Chrome glyph ink re-stepped for the square
  glyphs' ~0.64 stroke coverage: dim 0.62/0.52
  painted split cores 120 dark / 156 light vs ref
  130/148, so `chrome()` is dim 0.70/0.58.
- Dock toggle glyph solid (alpha 0.85 was
  compensation for the old half-pixel rect): at
  0.85 cores painted 152/167/110 dark and
  97/150/200 light vs ref 179/203/126 and
  65/132/196; solid lands closer both themes.

Eye-checked editor-dark, changes-dark, history-dark,
notes-dark, pulls-dark side-by-side vs the refs:
layout, tabs, chips, gutter land on the reference;
toggle glyph now square like v1. Editor ink scaling
simulates optimal at k=1.0 both themes (gray and
all-ink), so no further alpha step is honest;
residual is text AA/LCD fringe. Not release-ready:
unsigned, no device test.

# Round 19 dock editor/history/changes (vs 8b581ff refs)

Lane `feat/dock-r19`, base main `d7c3d4e`. Local seeded
snaps `--scale 1`, Δ8 whole-frame 1280x820, light/dark,
against `parity/dock/reference-8b581ff`. Every change
measured; worse ones reverted (27 trials).

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 94.7783/93.8967 | 94.8749/93.9202 |
| dock-history | 94.7562/94.3053 | 94.8058/94.3053 |
| dock-changes | 94.9014/94.5155 | 94.9227/94.5192 |
| dock-files | 95.6068/95.1598 | 95.6096/95.1595 |
| dock-pulls | 94.8620/94.5065 | 94.8660/94.5057 |
| dock-previews | 94.8079/94.4552 | 94.8104/94.4552 |
| dock-notes | 95.5399/95.1508 | 95.5437/95.1508 |

Dock mean (14 frames, local) 94.8030 -> 94.8178;
bad px 763664 -> 761495. Guard losses are files-dark
+3 bad px and pulls-dark +8; every other frame at or
above base. (Local painter differs a step from CI
snaps; the round-17c CI dock mean was 94.725.)

Landed, measured:

- **Inactive tab ink was far too faint.** Dim
  0.32/0.38 painted #5f5f5f dark / #9a9a96 light
  against ref cores #9d9d99 / #6e6e6c; dim 0.58 both
  modes (0.62 dark / 0.62 light overshot).
- **Light primary ink alpha 0.98** in env/change/
  commit rows, 0.985 on the active tab and plain
  code: hinted solid stems sit a step over v1's
  LCD-spread cores on light. Dark alpha measured
  sharply worse, dark keeps solid text.
- **Light syntax hues a shade darker** than the
  Primer tokens (keyword #cc202c, variable #803000,
  constant #0853b4, entity #7f4cdb, comment
  #6a737c), gutter light dim 0.38 -> 0.36. Editor
  light +0.097 total with the tab/alpha work; a
  further hue step and both dark hue directions
  measured worse.
- **Generated chip 1px right** (`ml(1.0)`): ref chip
  x842-900, ours sat x841-899.
- **Small ink splits:** segmented inactive dark
  0.52 -> 0.54, search icon/placeholder dark down a
  step, section label dark 0.23 -> 0.21, env
  trailing dark 0.59 -> 0.56, folder/generated dark
  down a step, ref-chip label dark 0.50 -> 0.53,
  sliders light 0.575 -> 0.55, add/collapse light
  0.59 -> 0.56, close-x light 0.45 -> 0.42, HEAD
  label weight 600 -> 500, selected commit title
  500 -> 475.

Reverted after measuring worse: dark syntax alpha
0.97/0.99 and plain dim 0.93/0.945/0.96, dark syntax
hues both directions, breadcrumb dim 0.54/0.59/0.60
(0.57 is the optimum), caption/meta/subline dim
both directions from 0.31/0.30 dark, stat-ink hues
both directions, segmented thumb alpha 0.175/0.195,
HEAD/ref chip pad shifts, folder/generated/
placeholder/segmented light steps, section label
0.25. Editor dark remains the worst dock frame;
its residual is text AA/LCD fringe plus the shared
sidebar/transcript/composer columns in frame.

Eye-checked editor light and history light lane
snaps vs the 8b581ff refs: v1-like, inactive tab
weight on the ref, no clipping. Not release-ready:
unsigned, no device test.

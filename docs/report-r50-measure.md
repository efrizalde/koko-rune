# Report: r50 measure vs koko `7d6028d` — 2026-12-27

Lane `feat/measure-r50` off origin/main `3e9c4c7`
(r49 merged report; code head `f4c680e`). koko main
re-verified at lane start and end:
`7d6028db3a54f758dffb2b936c56197fc121367b` (v0.5.1)
= pin = refs = bundled kokod. No chase owed, no
stale-pin label on any number below.

## Exact re-measure vs 7d6028d refs

Seeded snaps from merged-main CI 52077690313 linux
`snaps` artifact at `f4c680e` (121 scenes; linux
success — fmt + clippy `-D warnings` + test 668 + 12
+ gates; windows still in progress at measure).
Refs: 48 PNGs `parity/*/reference-7d6028d/`
extracted via `git archive` (sparse checkout
excludes `parity/`). Δ8/255 whole-frame 1280x820,
48 frames, per-frame 2dp half-even, 18 surfaces —
same method as r48/r49, reproduced independently
this lane.

- **18-surface mean 96.4069% — 3.5931 behind**
- **per-image mean 96.0898% — 3.9102 behind**
- worst surface dock 95.1386, find 95.5400
  (95.71/95.37), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general
  95.8150 (95.94/95.69), settings-appearance
  96.1250 (96.19/96.06), picker 96.2750
  (96.42/96.13), palette 96.3300 (96.47/96.19),
  requests 96.5900 (96.72/96.46), machines
  96.5950 (96.71/96.48), onboarding 96.5950
  (96.96/96.23), schedules 96.6750
  (96.85/96.50), settings-agents 96.8050
  (96.99/96.62), settings-accounts 96.9650
  (97.05/96.88), tasks 96.9850 (97.07/96.90),
  sidebar 97.7300 (97.83/97.63), composer
  98.0150 (98.12/97.91).
- dock tabs light/dark: changes 95.34/94.95,
  history 95.14/94.66, files 95.94/95.55,
  editor 95.06/94.28 (worst frame
  dock-editor-dark), pulls 95.32/94.92,
  previews 95.64/95.21, notes 95.19/94.74.

Delta vs r49 merged (96.4069 / 96.0898, same refs,
same snaps): **+0.0000 / +0.0000** — this is an
independent reproduction of the merged measure,
every surface and frame matching
`docs/report-r49-merged.md`. No frames missing,
nothing projected or rounded up.

## Worst-surface audit: no clear small fix

Eye-judged dock-editor-dark and find-dark snaps
against their refs at full frame and 2x crops:
layout, content, counts, ages, classification and
chip/card geometry match v1; residual is glyph
stem solidity and LCD fringe (v1 subpixel vs Rune
HintedRgb), consistent with `docs/text-aa.md` and
the r49 dock audit (`docs/dock-r49.md`: ink-scale
k=1.0 optimal, shift (0,0), gamma worse).

New checks this lane, worst six surfaces
(find/projects/transcript/terminal/
settings-general/dock-editor, both themes):

- Region split on dock-editor-dark (5.72% bad):
  sidebar x<320 7.06%, transcript 320–730 7.38%,
  dock pane x>730 only 3.72% — the worst frame's
  deficit lives mostly in the shared
  sidebar/transcript text, not the dock pane.
  Densest band is the transcript paragraph +
  Edited-files card rows (text rows, no
  rule/border/card spike).
- Flat-flat audit (both sides locally constant,
  differ past Δ8): 124–199px per frame, and the
  dominant colour pairs are identical on every
  frame — ref LCD-fringe interiors
  (255,255,215)/(0,0,42) vs our gray
  (210,209,203)/(55,55,55), 124px — i.e. glyph
  interiors, not a token/fill/border step. No
  surface-local colour fix exists in this set.
- Inline-code chip (`orders_cas_conflict_total`):
  fill matches ref exactly (27,27,26 dark /
  233,232,226 light); ours is 219x18 vs ref
  207x19 — wider because mono glyph advance is
  wider, 1px shorter at the bottom edge. The
  height delta is a 6/255 fill-vs-bg step, inside
  Δ8, so painting it moves the score by zero;
  the width is glyph advance, the AA floor.

Conclusion: worst surfaces are at the text-AA
floor; no small paint item is clear, so none
shipped — an unmeasured tweak would be exactly
the slop the parity rules forbid. Docs-only lane.
Literal 100 unreachable under current Rune AA.
Not release-ready: unsigned, no device test,
windows zips still the `9e0bc2e` r48-merged
builds (bundled kokod `7d6028d`); refresh from
the `f4c680e` windows artifact still owed.

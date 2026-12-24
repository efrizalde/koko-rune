# Round 10 dock editor/history structural lane (vs 49fe014)

Base main `c7ba18e`, mean 95.7969 vs `reference-49fe014`.
Lane: dock editor/history (worst tabs). Local seeded
snaps `--scale 1`, Δ8 whole-frame 1280x820, light/dark.
Every change measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 92.86/92.59 | 92.94/92.59 |
| dock-history | 93.55/93.28 | 93.55/93.28 |

Guards: all 14 dock frames at/above base at 2dp
(files 94.91/94.70, changes 93.98/93.67, notes
94.71/94.46, pulls 94.03/93.83, previews
94.28/94.06 unchanged).

Measured structural mismatches, fixed:

- **Preview file tab label upright, ref italic.**
  `webhook.rs` tab ink slants in both refs;
  Explorer/Changes stay upright. File tab now paints
  italic until the buffer is dirty (v1 preview tab).
- **Explorer/file tab icon was list dots.** Ref is
  lucide list-tree (tree branches left of three
  bars). Redrawn; eye-checked against the ref crop.
- **Editor light syntax palette was older GitHub.**
  Saturated-pixel medians in the 49fe014 refs sit on
  Primer light: keyword #cf222e, variable #953800,
  constant #0969da, entity #8250df, comment #6e7781,
  string #0a3069. Editor light +0.08 with the tab
  fixes. Orange #e36209 back measured 92.92,
  #a35200 92.93, #953800 92.94.
- **Environment icons were laptop/doc.** Ref rows are
  monitor-smartphone (monitor + phone lower right)
  and book-marked (bookmark ribbon). Redrawn;
  history/changes dark bad-pixel count -20/-42.
- **Dark segmented thumb + tab stat hues.** Thumb
  alpha 0.16 -> 0.20 lands on ref #444a38 over the
  #232323 track (Current pill). Tab +205/-36 hues
  measured muted green/rose (#16aa6a/#bc2643 light,
  #2ab465/#ee2e22 dark), not the lime/red tokens.
  Both Δ8-neutral at 2dp (fills already inside Δ8),
  kept for exactness; guards unchanged.

Reverted after measuring worse: dark-dimmed syntax
palette (editor dark -0.15), dark entity #b392f0
alone (bad pixels +3), editor code weight 450
(no-op, mono single weight).

Eye-checked editor/history tab strip and environment
rows vs refs: v1-like, italic tab and icons now
match, no clipping. Residual is text AA/LCD fringe
(ref ink spreads wider, no solid cores; geometry
bands already exact ±1px). Not release-ready:
unsigned, no device test.

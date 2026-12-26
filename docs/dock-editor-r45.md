# Round 45 dock editor parity (vs 9f61367 refs)

Lane `feat/docked-r45`, base main `cf8b560`. Judge:
`parity/dock/reference-9f61367` (dock region identical
to the 6b5042c refs, 0px Δ8 diff, so r36-r42 editor
tuning still stands). Δ8/255 whole frame 1280x820,
seeded CI snaps: base run 52008997251 (b744974, docs
only to cf8b560), lane runs 52012243607 /
52013138948 / 52013985632 / final 52014758031. Dock region
x726-1280 beside whole frame.

Base reproduced exact: editor-dark 94.3060 whole /
96.4282 region (worst frame), editor-light 95.0526 /
97.5473, dock mean 95.0827 whole over 14 frames.

Eye-compare editor-dark/light vs refs: layout, tab
strip, breadcrumb, gutter and every code line bbox
land on the ref (per-line ink bbox identical, char
pitch identical, no token misclassified — per-word
ink medians differ only by stem coverage, dark
saturated cores ~30 under ref at identical hue).
Code band is 15133 of 16226 region fails dark;
tab strip 787, breadcrumb band 220, gutter 391,
scrollbar 3.

Landed:

- Editor header dots (`MORE`, editor-pane only)
  stroke split by theme: ref dots paint 16px ink vs
  ours 12px in both themes at stroke 3. Measured
  dots-box fails dark 20 -> 14 at 3.5, light 16 -> 13
  at 3.25; single-stroke steps regressed one theme
  (3.5 light 17, 3.25 dark 22, 3.75 dark 22/light 26),
  so dark 3.5 / light 3.25 like the dim-token splits.
  Final: editor-dark 94.3060 -> 94.3066 whole /
  96.4282 -> 96.4295 region (-6px), editor-light
  95.0526 -> 95.0529 / 97.5473 -> 97.5480 (-3px),
  dock mean 95.0827 -> 95.0827 (+0.0001), every
  other dock frame 0px change (no other tab paints
  it), eye-checked editor-dark vs the ref.

Simulated / measured and dropped:

- Ink scale, per-channel scale, gamma, saturation
  and value boosts, grayscale-fringe blend, blur /
  sharpen and integer shifts over the code band:
  all optimal at base both themes (saturation only
  gains on pre-masked core pixels, negative at
  source level). Per-class syntax scale likewise.
- Preview file-tab label weight: italic 500 paints
  404 ink / 322 core px dark vs ref 370/299, but 450
  snaps to the 500 face (measured no-op) and 400
  measured +19 dark / +16 light label-box fails and
  shifted the close x left (+24/+26 close-box).
  Extra ink is LCD fringe, not weight; stays 500.
- Tab close-x stroke 2.2 -> 2.5: dark -2px per dock
  frame, light +1..2px, net zero dock-wide; reverted.
- List-tree tab icon geometry (bars y64-73 ref vs
  y66-73 ours) re-profiled; size/stroke/spacing/mt
  steps were already measured worse in r11/r15/r40
  and ink-scale is flat, so no new step taken.

Residual stays text AA/LCD fringe: dark code ink
25386px vs ref 24103 at thinner cores (17261 vs
17661), the hinted-stem signature with no honest
alpha/weight/geometry step left. Editor-dark stays
the worst frame; the gain here is the one real
glyph diff (header dots), not AA chasing.

Gate: CI linux green (fmt + clippy `-D warnings` +
test + snaps) on lane runs; local fmt clean.
Not release-ready: unsigned, no device test.

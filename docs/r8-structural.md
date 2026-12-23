# Round 8 structural lane (vs 49fe014)

Base main `d24e5e2`, mean 95.39 vs `reference-49fe014`.
Lane: dock editor/history, settings-general, terminal,
projects. Local seeded snaps, Δ8 whole-frame 1280x820.

Measured structural mismatches (not AA), all fixed:

- **Settings-general dividers + card bottoms 1px early.**
  Text pitch was exact (title ink y230/310/390) but
  dividers painted y287/367/447 vs ref 288/368/448 and
  card bottoms 447/740/807 vs 448/741/808 — the 79.4px
  setting row + in-flow divider. General-pane sections
  now shift the divider down 1px without moving flow
  (`mt(1)/mb(-1)`) and pad the card 1px with section
  pad compensation. Scoped to the general pane:
  appearance/agents rows already paint on the ref line
  (global shift measured -0.26 on both, reverted).
  General 94.14/93.97 -> **94.79/94.62** (+0.65).
  Guards exact: appearance 95.41, agents 95.67,
  accounts 96.45. Reverted: first-section pad +1
  (94.72, Threads text drift), row pb 15.6 + overlay
  divider (94.41, agents -0.33).
- **Projects add-menu top 4px low, text 1px low.**
  Ref panel border y199, fill to y319, bottom 320;
  ours border 203 with shadow gradient above it.
  Panel moved to y199 with pt7/pb4, desc lh16 + gap2
  (desc pitch was 15 vs ref 16). Projects
  94.24/93.99 -> **94.36/94.15**. Sibling project
  scenes byte-identical vs committed snaps.
- **Editor gutter numbers too dark.** Dim 0.55 gave
  821 ink px <170 vs ref 385 (core ~125 vs ~150
  light); dim 0.42 both seeded and live gutter.
  Editor 92.42/92.11 -> 92.43/92.11.
- **History sliders glyph wrong.** Ours was the
  three-row variant; ref is two-row, knob left on top,
  right below, one-sided tracks (ink x1243-1254
  y437-448). History 93.12/92.76 -> 93.12/92.77.
- **Terminal**: dock region already 97.59, geometry
  exact; residual is text AA. No change.

Eye-checked general + projects popup vs refs: v1-like,
no clipping. Residual on all five surfaces is text
AA/LCD fringe (shift tests lose). Estimated mean
95.39 -> ~95.44 from this lane alone (general is
1/18 surfaces); full 48-frame re-measure owed at
merge/report. Not release-ready: unsigned, no
device test.

Merged with round8 parity-sweep8 (global divider shift
+ header pb10, general 94.95/94.79 alone): combined
general **95.20/95.05**, appearance 95.55, agents
95.75, accounts 96.76, projects 94.36/94.14,
editor 92.57, history 93.26, terminal 94.35.

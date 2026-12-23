# Round 9 dock/projects/terminal structural lane (vs 49fe014)

Base main `f5a3303`, mean 95.56 vs `reference-49fe014`
(pin lane re-measured 95.58 on the same tree).
Lane: dock editor/history, projects, terminal.
Local seeded snaps `--scale 1`, Δ8 whole-frame 1280x820,
light/dark. Every change measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 92.57/92.26 | 92.59/92.29 |
| dock-history | 93.26/92.90 | 93.28/92.98 |
| projects | 94.36/94.14 | 94.55/94.37 |
| terminal | 94.35/94.13 | 94.41/94.18 |

Guards (shared paint): dock files/changes/notes/pulls/
previews +0.01 each light+dark, sidebar-selected
97.17/97.04 -> 97.18/97.05, transcript light
94.87 -> 94.88. Estimated 18-surface mean +~0.02
(dock is one surface, projects/terminal their own);
full re-measure owed at merge/report.

Measured structural mismatches, fixed:

- **Projects add-menu content 1px left, icon 2px low.**
  Panel rect already exact (x277-562, y200-319 dark);
  icon ink x289 vs ref 290, title/desc x312-313 vs
  313-314, icon y215-226 vs 213-224. Item `pl9` (was
  px8), icon `mt0` (was mt2). Desc dim split by ink
  core: light 0.34 -> 0.38, dark 0.33 -> 0.42
  (dark core was 113 vs ref 125 on the 46 panel).
  Projects +0.19/+0.23 with the sidebar items below.
- **Sidebar thread MARK glyph 11px vs ref 12px.**
  Icon ink x77-87 y243-253 vs ref x76-87 y241-252;
  text x/y already exact. MARK 13 -> 14 in thread
  rows, rename row, and both titlebar marks.
  Pending trailing sat 2px left / 3px low
  (x226 y333 vs ref x228 y330): `ml2 mt-2`.
- **Dock tab label 1px high.** Explorer label ink
  y63-73 vs ref y65-75 at sweep8's `mt-1`; removing
  it lands y64-74 and every dock tab +0.01.
  `mt+1` on top measured neutral, reverted.
- **Editor gutter dim wrong both ways.** Core ~145
  light vs ref ~154, ~118 dark vs ref ~93 at dim
  0.42. Split light 0.38 / dark 0.32, seeded and
  live gutter. Code/gutter ink bands and line
  extents already exact (line 18 x808-1214 both).
- **History HEAD chip fill dark, meta/detail dim.**
  HEAD chip fill 29 vs ref 33 on dark (ref chips
  29 exact); `head_fill` #21211f dark. Commit meta
  dim dark 0.34 -> 0.29, detail dim dark -> 0.30
  (light kept: 0.32 measured -0.03). History scope
  segmented pad 7 -> 8 (Current pill x1177 vs
  ref x1175).
- **Terminal mono advance narrow, light ink dark.**
  Line extents 4-5px short over ~375px at tracking
  -0.3; -0.22 lands them (-0.16 measured -0.11,
  -0.25 flat). Light dim 0.70 -> 0.67 (core 89 vs
  ref 97; dark core exact, kept). Header label
  `mt1` (ink y63-71 vs ref y64-73; mt2 neutral).

Reverted after measuring worse: commit-row col
mt1/gap6 -> gap7 (history -0.30; subject ink y was
AA, not geometry), search-icon ml-1/mt-1
(history -0.06), dock icon-btn mt-1 (neutral),
add-menu icon dim 0.62 (projects light -0.02),
terminal tracking -0.16, menu desc dark 0.44.

Eye-checked editor/history/projects/terminal crops
vs refs: v1-like, no clipping. Residual on all
four surfaces is text AA/LCD fringe (ink counts
~88-90% of ref, shift tests lose) plus glyph
shapes. Not release-ready: unsigned, no device
test.

Merged with round9 sweep + pin lanes (origin/main
`2189705`, mean 95.7969): editor 92.86/92.59
(sweep9 alone 92.85/92.56), history 93.55/93.28,
projects 94.83/94.67, terminal 94.68/94.48,
files 94.91, changes 93.98 — every lane surface
at/above both bases.

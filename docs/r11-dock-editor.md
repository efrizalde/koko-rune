# Round 11 dock editor structural lane (vs 49fe014)

Base main `89bfa60` (koko main re-verified `49fe014`
0.4.3 at lane start). Local seeded snaps `--scale 1`,
Δ8 whole-frame 1280x820, light/dark. Every change
measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 92.96/92.61 | 93.12/92.77 |
| dock-history | 93.57/93.30 | 93.60/93.33 |
| dock-changes | 94.00/93.69 | 94.03/93.72 |
| dock-files | 94.98/94.72 | 95.00/94.75 |
| dock-pulls | 94.05/93.85 | 94.09/93.88 |
| dock-previews | 94.30/94.09 | 94.32/94.11 |
| dock-notes | 94.73/94.48 | 94.75/94.50 |

Dock mean (14 frames) 93.9534 -> 93.9987; every dock
guard at/above base.

Measured structural mismatches, fixed:

- **Gutter digits 11.5px sat a column right and a row
  short.** Ref two-digit numbers span x754-767 with a
  gap column at x760 and 9px digit height (y138-146
  line 1); ours spanned x755-767, 8px. Gutter is code
  size 12px mono (seeded, read-only and live), and the
  seeded row drops its -1 margin. Gutter bad pixels
  2772 -> 1505 light. (12px with the old margin
  measured worse, 92.93/92.57 — the margin was the
  other half.)
- **Operators `=`, `=>`, `?` painted plain.** Their
  ref ink medians sit on the keyword hue in both
  modes; `->`, `::`, `&` stay plain. Highlight now
  colours assignment/match-arm/try operators keyword
  red; unit test updated (body spans 3 -> 5).
- **Tab content 1px high, underline 2px wide.** Tab
  ink is y64-75 in the refs, ours y63-74; wrap pt
  9 -> 10 with gap 6 -> 5 keeps the underline row,
  and its inset mx 8 -> 9 lands on ref x858-963.
- **Italic preview label too wide.** `webhook.rs`
  spans x880-943 in the ref, x880-947 at upright
  13px advance; the italic preview label paints
  12.5px (to x944), which also puts the close x on
  ref x955-961.
- **Strip add/collapse 1px right, 1px low, too dark
  in light.** Strip pr 6 -> 7 and buttons mt -1 land
  ink on ref x1214-1257, y62-75; panel glyph is the
  lucide rect (y3 h18, was y4 h16 — ref ink 112px,
  ours 100); ink dim split 0.59 light / 0.71 dark
  for ref cores ~160 / ~119. Editor header pr 4 -> 5
  and more-button mt -1 likewise (ref x1247-1258,
  y109-110).

Reverted after measuring worse: tab icon 15px and
16px (dock mean down, files-dark -0.01 at 16),
tab-icon ink dimmed to ref core alpha (net flat,
pulls/previews/notes guards down), tab label mt 1
(no-op in the centred row).

Eye-checked editor light/dark vs refs: v1-like,
gutter/tab strip/operators now on ref geometry, no
clipping. Residual is text AA/LCD fringe (code ink
extents and pitch already exact; ref ink spreads
~13% wider with no solid cores) plus the shared
sidebar/transcript AA in the same frame. Not
release-ready: unsigned, no device test.

# Round 12 dock structural (vs 49fe014)

Base main `0a4badf` (koko main `49fe014` 0.4.3,
re-verified at lane start). Local seeded snaps
`--scale 1`, Δ8 whole-frame 1280x820, light/dark.
Every change measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 93.1220/92.7933 | 93.1220/92.7933 |
| dock-history | 93.6559/93.3602 | 93.7154/93.4260 |
| dock-changes | 94.0519/93.7369 | 94.1114/93.8025 |
| dock-files | 95.0023/94.7480 | 95.0023/94.7480 |
| dock-pulls | 94.0888/93.8867 | 94.1834/93.9849 |
| dock-previews | 94.3259/94.1107 | 94.3259/94.1107 |
| dock-notes | 94.7536/94.5051 | 94.7536/94.5051 |

Dock mean (14 frames) 94.0101 -> 94.0418; no guard
below base.

Landed, measured:

- **Diff-stat ink unified on the measured hues.**
  Tab stats already painted the ref hues (muted
  green/rose); change rows, the files header and
  pull rows still used the lime/red tokens.
  Extracted `stat_ink()` and used it in all four
  places (history/changes +0.06, pulls part of
  +0.09).
- **Section label ink 2px low in the refs.**
  Environment/Repository ink sits 2px below the
  label box top; `section_label` top offset +2
  both sizes (history/changes gain above).
- **Pull-row stats end x1252 in the refs**, 7px
  right of a symmetric px10 row: pull row
  pl10/pr3.
- **Links-kind segmented sat 2px low.** Ref track
  y105-128 top-aligned in the 28px header row;
  centered in ours at y107-130 (second row and
  list already exact). Segmented mt-2 in that row
  only (pulls +0.05 of the +0.09).

Audited from the cancelled worker's dirty diff and
dropped: tab wrap pt9/gap6 (re-measured, dock
-0.01/-0.02 every tab, same direction as r11b's
pt9.5/gap5.5), close glyph dim 0.45 -> 0.62
(ref ink mean is lighter light / darker dark =
lower alpha; dim 0.38 also tried, Δ8 neutral
±8px, reverted), issue-row pr3 (no issues ref to
measure against; pull-row pr3 kept, measured).

Eye-checked pulls light + history dark vs refs:
v1-like, segment/section/stat geometry on the
refs, no clipping. Residual is text AA/LCD fringe
(ref ink spreads wider with softer cores; editor
code and history subject bands are the densest)
plus shared sidebar/transcript AA in the same
frame. Not release-ready: unsigned, no device
test.

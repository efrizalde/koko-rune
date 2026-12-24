# Round 15 dock editor/history (vs 4f45f35 refs)

Lane `feat/dock-editor-r15`, base `origin/main`
`0238e8f`. Local seeded snaps `--scale 1`, Δ8
whole-frame 1280x820, light/dark, against
`parity/dock/reference-4f45f35`. Every change
measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 93.1923/92.8421 | 93.1923/92.8421 |
| dock-history | 93.8371/93.5413 | 93.8962/93.5996 |
| dock-changes | 94.2320/93.9270 | 94.2904/93.9855 |
| dock-files | 95.0818/94.8062 | 95.0818/94.8062 |
| dock-pulls | 94.2629/94.0429 | 94.2623/94.0430 |
| dock-previews | 94.4052/94.1687 | 94.4052/94.1687 |
| dock-notes | 94.8329/94.5632 | 94.8329/94.5632 |

Dock mean (14 frames) 94.1240 -> 94.1407. Pulls
light is -0.0006 (6 px, the PR glyph below);
no other guard below base.

Landed, measured:

- **Branch glyph was the wrong shape.** Ours painted
  circles top-left/bottom-left/bottom-right with a
  top bar; the refs have top-left/top-right/
  bottom-left with the curve dropping from the
  top-right circle. Redrawn, circle stroke 1 -> 1.8
  (env-main icon bad px 122 -> 99 light).
- **Pull-request section sat 1px low.** Label ink
  y363-373 and row y392-403 vs ref y362-372 /
  y391-402, divider line already exact at y346.
  Divider mb 5 -> 4, compensated below (Commit
  spacer h8 -> 9, changes divider mt 3 -> 4) so the
  source strip and divider line stay on their rows.
- **Segmented inactive ink too dark.** Core ~98
  light vs ref ~113; dim 0.62 -> 0.52 (0.50
  measured worse, 0.54/0.57 in between).
- **Environment glyphs on ref geometry.** Monitor
  shifted up 1.5 units (ink was 1px low), book
  bottom trimmed (ink ran 2px tall), commit glyph
  r3.2 -> 3.8, PR arrow tip raised to the
  top-circle line, sliders knobs r2.6 -> 3.8 on the
  ref centres (ink x1242-1255 y437-448), footer
  pencil stroke 1.4 -> 1.9, files-header right
  block pr 6 -> 8 with stats mt1 (ref stats ink
  x1149-1255 y795-805).

Reverted after measuring worse: editor light
blue/purple desaturation (editor light -0.033),
keyword/comment hue steps + plain-ink dim +
breadcrumb dim 0.54 + inactive-tab dim up
(editor -0.051/-0.053 as a batch), tab content
mt-0.5 and tab-icon mt-1 (dock-wide loss),
list-tree stroke 2.5, gutter dim step down,
search glyph shift/stroke, graph-lane width 1.6
(no Δ8 effect). Editor is at its measured ceiling
for these levers: geometry bands exact, residual
is text AA/LCD fringe (code ink area ~13% under
the refs at identical bbox) plus the shared
sidebar/transcript columns in the same frame.

Eye-checked history light and editor dark
side-by-side vs refs: v1-like, branch/PR/segment
geometry on the refs, no clipping. Not
release-ready: unsigned, no device test.

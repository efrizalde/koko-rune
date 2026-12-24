# Round 11 dock history/editor structural follow-up (vs 49fe014)

Base main `77d76f3` (koko main `49fe014` 0.4.3, exact
mean 95.92). Local seeded snaps `--scale 1`, Δ8
whole-frame 1280x820, light/dark. Every change
measured; worse ones reverted.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 93.1195/92.7743 | 93.1220/92.7933 |
| dock-history | 93.6023/93.3269 | 93.6559/93.3602 |
| dock-changes | 94.0297/93.7192 | 94.0519/93.7369 |
| dock-files | 95.0019/94.7470 | 95.0023/94.7480 |
| dock-pulls | 94.0861/93.8838 | 94.0888/93.8867 |
| dock-previews | 94.3246/94.1096 | 94.3259/94.1107 |
| dock-notes | 94.7523/94.5040 | 94.7536/94.5051 |

Dock mean (14 frames) 93.9987 -> 94.0101; every dock
guard at/above base.

Measured structural mismatches, fixed:

- **Diff-source segment text drifted -3px by Commit.**
  Thread ink x751-788 exact, Commit x1040-1082 vs ref
  x1042-1085; each segment sat ~0.6px narrow. Pad
  7.0 -> 7.3 on the diff-source segmented only.
- **Dark segmented thumb composited a step bright.**
  Alpha 0.20 painted #474d3a, ref thumb is #444a38;
  alpha 0.185 lands on the ref fill.
- **Ref chips sat 1px low, text 1px high.** Chip rect
  y544-559 / text y547-553 vs ref y543-558 / y548-554;
  chip mt-1 with label mt1.
- **Graph line stopped at the hollow node.** Ref lane
  ink runs full-height through the node (x752-753);
  the line now paints through it, ring 1.6 -> 1.9
  (ref flank columns carry 6 ink rows, ours 4).
- **Tab underline 1px left, 2px short.** mx9 painted
  x858-960, ref x859-962; ml10/mr7. Close x 11px
  painted y67-73 (15 ink px) vs ref y66-72 (33px):
  12.5px glyph mt-1. Editor more icon mt-2 (ref ink
  y109-110, ours y110-111).
- **Placeholder/meta ink a step dark.** Search
  placeholder dim 0.45 -> 0.41 (ref ink mean 181
  light / 93 dark, ours 173/99); commit meta and
  detail dim +0.01 both modes.
- **Dark plain code ink over the ref core.** Text
  token in dark measured editor-dark -0.019 vs
  dim 0.95; light keeps the text token (dim 0.95
  measured -0.027 light, 0.92/0.97 worse dark).

Reverted after measuring worse: tab wrap pt9.5/gap5.5
(dock mean -0.011), breadcrumb dim split 0.53/0.60
and gutter dim -0.03 (editor -0.009/-0.006), commit
subject weights 475/425 (history -0.33, advances
shift).

Eye-checked editor/history light vs refs: v1-like,
segment/chip/graph/tab geometry on the refs, no
clipping. Residual is text AA/LCD fringe (geometry
bands exact, ref ink spreads wider with softer
cores) plus shared sidebar/transcript AA in the
same frame. Not release-ready: unsigned, no device
test.

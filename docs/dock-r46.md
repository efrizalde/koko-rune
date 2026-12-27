# Round 46 dock parity (vs 7d6028d refs)

Lane `feat/dock-r46`, base origin/main `09a1116`.
Judge: `parity/dock/reference-7d6028d`. Δ8/255
whole frame 1280x820 beside dock region x726-1280,
seeded CI snaps: base run 52024287422 (`45cafa5`,
r45 merged), lane runs 52027696214 (notes ages) /
52028709853 (tab-icon probe, reverted). Base
reproduced exact first: editor-dark 94.3066 whole /
96.4295 region (worst frame), history-dark 94.6134,
notes-dark 94.7204, pulls-dark 94.9022,
changes-dark 94.9195; dock mean 95.1062 whole over
14 frames (95.1050 in the r45 report's per-frame
2dp rounding).

Eye-compare editor/history/notes/pulls/changes/
previews dark side-by-side vs refs, then measured:
no geometry step left at cell level. Integer-shift
simulation over 46x41 cells finds no cell with
>=60px shift gain in editor/history/notes/
previews/files (pulls y82 x818-910 shows dx+1 sim
gain ~150px/theme but ink bboxes are identical
ref vs ours — AA phase, not position). No row or
column carries >150 fails outside text rows (no
rule/border/card edge off). Flat fills are on-token
(<=1 channel: segmented pill, search field,
selected row, artifact card, pills; the dark pulls
pill sits 1px inset in the ref only, light matches
ours — capture variance, not a step). Global ink
scale is optimal at k=1.0 on every dock frame both
themes except previews-dark (k=1.03, -191px, but
diffuse across bands and the tab strip regresses —
no element token to move). Largest fail clusters
are all text-sized; ink/core counts per cluster
match within ~5%. Residual is the known text
AA/LCD-fringe floor (docs/text-aa.md), verified
again here rather than assumed.

Landed (content, measured neutral):

- Seeded notes ages: Pinned "Rollout order" and
  Recent "Webhook retry budget" still read `2w`;
  all four rows read `3w` in the 7d6028d refs
  (r45 fixed the other two rows against 9f61367).
  Now `3w`/`3w`. Measured: notes-dark 94.7204 ->
  94.7206 whole (-2 fails), notes-light 95.1316 ->
  95.1314 (+2 fails), region 97.3855 -> 97.3860 /
  97.7298 -> 97.7294; every other dock frame 0px
  change. The digit swap is Δ8-neutral because the
  age box fails are AA-dominated; kept because the
  content now matches the ref by eye, not for score.

Measured and reverted:

- Tab icons 14 -> 15px: ref tab-icon ink/core
  exceeds ours on DIFF/PR/CUBE/LIST_TREE (Changes
  icon core 70 vs 16 dark, ink 86 vs 86; CUBE ink
  99 vs 74; PR ink 90 vs 70; FEATHER already
  equal 57 vs 56). At 15px every dock frame
  regressed: dock mean 95.1062 -> 95.1036 whole,
  editor-dark +59 fails, editor-light +73, files
  +32/+41, worst otherwise previews-dark +33.
  Reverted; 14px stands. The ref's extra icon ink
  is stroke solidity at the same bbox, and size is
  not the honest lever for it.

Final dock numbers (base -> lane, whole/region):
changes 95.2987/98.1159 + 94.9195/97.8456,
history 95.1036/97.6651 + 94.6134/97.1383,
files 95.8973/99.4990 + 95.5450/99.2907,
editor 95.0529/97.5480 + 94.3066/96.4295,
pulls 95.2528/98.0177 + 94.9022/97.8044,
previews 95.5710/98.7450 + 95.1725/98.4303 all
unchanged; notes 95.1316 -> 95.1314 /
97.7298 -> 97.7294 light, 94.7204 -> 94.7206 /
97.3855 -> 97.3860 dark. Dock mean 95.1062 ->
95.1062. Nothing projected; editor-dark stays the
worst frame at the AA floor.

Gate: CI linux green (fmt + clippy `-D warnings` +
test + snaps) on both lane runs; local fmt check
clean; ohmyrust CLI not on PATH in this worktree,
so no local audit number is claimed. Windows job
still in progress at measure on both runs.
Not release-ready: unsigned, no device test.

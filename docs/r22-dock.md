# Round 22 dock geometry (vs 04b022b refs)

Lane `feat/dock-r22`, base origin/main `df14b40`.
Latest koko main re-verified `04b022b` (v0.4.5) at
lane start; pin/refs/bundled kokod are `04b022b`.
Local seeded snaps `--scale 1`, Δ8 whole-frame
1280x820, light/dark, against
`parity/dock/reference-04b022b`. Base local numbers
reproduced the r20 lane measure exactly.

| Surface | Base | Lane |
| --- | --- | --- |
| dock-editor | 94.8749/94.0669 | 94.8749/94.0669 |
| dock-history | 94.8343/94.3444 | 94.8950/94.3972 |
| dock-previews | 95.1737/94.7417 | 95.1737/94.7417 |
| dock-pulls | 94.9392/94.5855 | 94.9519/94.5960 |
| dock-changes | 95.0605/94.6536 | 95.0647/94.6580 |
| dock-notes | 95.5437/95.1508 | 95.5437/95.1508 |
| dock-files | 95.6096/95.1595 | 95.6096/95.1595 |

Dock mean (14 frames, local) 94.9099 -> 94.9203;
bad px 747963 -> 746450. No frame below base.

Eye first: editor/history already v1-like side by
side. Editor code geometry is exact (ink x786-1266,
line bands identical both themes) and an image-space
ink-alpha sweep (k 0.85-1.06) peaks at k=1.0, so
editor's residual is text AA/LCD fringe, not dock
geometry or ink. Band/extent diff found three
fixable 1px items:

- **History footer ink 1px high.** "2 files changed"
  ink y793-804 vs ref y794-805, while the same
  files_header in changes sits on ref y521 and the
  history detail row is aligned. Net-zero mt2/mb-1
  under Commit source (seeded + live): history
  +0.054/+0.046. Plain mt2 measured worse — it
  stretched the card bottom (diff from y715 across
  the frame) — and was replaced by the net-zero
  margin.
- **Segmented/search corners too round.** Track,
  thumb and search-field bboxes matched the refs
  but painted area was short (Commit pill 796 vs
  842 solid px; track corner y430 x748 vs ref
  x746). Track radius 11 -> 9, thumb 9 -> 7, search
  9 -> 7 (sm) / 8 (md): pulls +0.013/+0.011,
  changes +0.004/+0.004, files +0.032/+0.124,
  notes +0.001/0, history +0.007/+0.007 on top of
  the footer fix. Flat search radius 7 regressed
  files-dark and flat 8 regressed history-dark;
  the sm/md split keeps both.
- **Active-tab underline 1px narrow each side.**
  ml10/mr7 painted x859-962 vs ref x858-963;
  ml9/mr6 lands on the ref extent (4px, score
  unchanged at 4dp).

Dropped, measured negative: HEAD-chip +1px shift
(sim -12/-13 bad px), whole-band shifts of code/
commits/env/segmented labels (all worse), ink-alpha
scaling (k=1.0 optimal both tabs/themes).

Gate: `cargo fmt --check` clean locally, ohmyrust
audit --changed 0 errors (3 pre-existing warnings);
clippy/test could not finish locally (VM load ~17
from parallel lanes, linker starved) — branch CI
linux green is the gate, and the table above is
measured on its snaps artifact. Eye-checked history dark and editor
dark lane snaps vs the 04b022b refs: v1-like, no
clipping. Not release-ready: unsigned, no device
test.

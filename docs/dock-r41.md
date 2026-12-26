# Round 41 dock parity (vs 6b5042c refs)

Lane `feat/dock-r41`, base main `ef3c807` (docs-only
over merged `b6cfb29`). Judge:
`parity/dock/reference-6b5042c`. Δ8/255, seeded CI
snaps: base run 51943168722 (main `b6cfb29`), lane
run 51945925897 (linux green: fmt + clippy
`-D warnings` + test + snaps; windows still running
at measure time). Dock region x726-1280 is the lane
measure; whole frame beside it.

| Frame | Base whole/region | Lane whole/region |
| --- | --- | --- |
| changes light | 95.2413/97.9858 | 95.2435/97.9909 |
| changes dark | 94.8527/97.6906 | 94.8538/97.6933 |
| history light | 95.0839/97.6222 | 95.0861/97.6272 |
| history dark | 94.5979/97.1020 | 94.5991/97.1046 |
| files light | 95.8941/99.4939 | 95.8962/99.4990 |
| files dark | 95.5441/99.2881 | 95.5453/99.2907 |
| editor light | 95.0494/97.5423 | 95.0515/97.5473 |
| editor dark | 94.3052/96.4256 | 94.3063/96.4282 |
| pulls light | 95.2495/98.0127 | 95.2517/98.0177 |
| pulls dark | 94.9014/97.8018 | 94.9025/97.8044 |
| previews light | 95.5605/98.7233 | 95.5627/98.7283 |
| previews dark | 95.1706/98.4252 | 95.1718/98.4278 |
| notes light | 94.9888/97.4023 | 94.9909/97.4073 |
| notes dark | 94.5673/97.0311 | 94.5684/97.0338 |

Dock mean (14 frames): whole 95.0719 -> 95.0736,
region 97.8962 -> 97.9001. Worst frame stays
editor-dark, region 96.4256 -> 96.4282. No dock
frame regressed; pixel-diff over all 101 seeded
snaps shows only the 14 dock frames changed by this
lane (41px dark / 155px light each, the plus and
collapse glyphs) plus a pal-detail text line
(x1159-1231 y383-392) that differs between the two
CI runs and is not touched by this lane.

Landed, measured off the refs before editing with
per-box Δ8 ink-scale simulation:

- Dock-header plus ink dim 0.56/0.47 -> 0.59/0.50:
  ink scale 1.05 dark / 1.06 light cuts plus-box
  fails 18 -> 6 dark, 17 -> 4 light per frame. The
  r40 step down overshot once the panel glyphs
  around it settled.
- Dock-collapse panel light dim 0.50 -> 0.52 (ink
  scale 1.04 zeroes its box fails, 6 -> 0); dark
  0.64 already optimal.

Simulated and dropped as not positive: global and
per-region ink scaling (editor code/gutter/comments,
notes/history/changes/files/previews/pulls bodies,
dock header) all optimal at k=1.0 both themes;
tab icon, tab close, breadcrumb, env glyphs, tree
glyphs, rust icons, commit dots, notes dot/new-note,
search icon (dark-only 6px, shared field) likewise.
Editor residual stays text AA/LCD fringe: extra-ink
fails 2135 vs missing-ink 141 in editor-dark, the
hinted-stem signature, with no honest alpha step
left.

Eye-checked editor-dark and editor-light headers
side-by-side vs the refs: tabs, plus and collapse
glyphs land on the reference. ohmyrust CLI not on
PATH in this worktree; CI linux gate green. Not
release-ready: unsigned, no device test.

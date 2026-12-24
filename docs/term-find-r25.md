# Terminal + find parity r25 (vs koko `04b022b`)

Base `origin/main` `2962731` (96.2393% vs `04b022b`),
branch `feat/term-find-r25`. All numbers Δ8 whole-frame
1280x820 vs `parity/r5/reference-04b022b/`, local seeded
snaps `--scale 1`. Scope: `src/rest.rs` terminal/find
sections only.

Baseline reproduced locally first. Note the committed
`parity/terminal{,-dark}.png` predated the r24 sidebar
faint-ink merge (only projects/find were refreshed
there), so the local baseline already scored above the
committed frames: terminal 95.3719/95.0683 (mean
95.2201) vs committed 95.3067/94.9926 (95.1496). Find
snaps were byte-identical to committed: 95.5433/95.2333
(mean 95.3883).

## Diagnosis (measured before changing anything)

Geometry is exact on both surfaces: every subregion
shift test best dx0/dy0, ink bboxes on the ref (find
query/date/role/snippet, terminal lines/header), fills
exact, alpha-scale simulation optimum at 1.0 everywhere.
The residual is glyph-raster AA (docs/text-aa.md):
terminal screen text 7,337/7,988 bad px, find card
2,829/3,166, most of the rest the shared
sidebar/transcript behind them.

Fixable remainder was the terminal header trailing
icons: the `+` ink was 9x9 vs ref 10x10 (bad 43/46),
and the panel glyph rasterised paler than its ref core
(mean ink 188/84 vs ref 160/119 at dim 0.36/0.42; bad
129/137).

## Experiments (measured, reverted unless noted)

- Terminal mono weight 200-450 per line: byte-identical
  (face quantises); size 11.5-12.0 per line: all worse.
  Ink alpha light 0.90->0.93 / dark 0.97->0.94: worse
  (+51/+215 screen bad px).
- Find snippet/role/query weight 450/550: much worse
  (advance changes); 350/450: identical. Sizes
  11.85/12.15, query 13.15, date mono 11.85: worse.
  Dark text alpha 0.94, count dim 0.62, placeholder dim
  split, chevron/close/search dim, clear fill, active
  fill, find_btn icon 15/17: all worse or net-zero.
- Terminal glyph icon 14/15.5, close-x icon 13, panel
  icon 18.5, `+` 14.0/15.5, `+` alpha up: worse.

## Changes (`src/rest.rs`, terminal header only)

- `+` icon size 13 -> 14.5 (ink 10x10 on the ref).
- Panel icon dim 0.36/0.42 -> 0.45/0.52 (0.48/0.55
  measured slightly worse).
- `parity/terminal{,-dark}.png` refreshed from the
  local snaps (also picks up the r24 sidebar ink).
  Find unchanged, snaps byte-identical, no find edit
  landed — every find lever measured worse/net-zero.

## Parity (Δ8 vs 04b022b refs)

| surface | before L/D | after L/D | mean |
| --- | --- | --- | --- |
| terminal | 95.3719 / 95.0683 | 95.3750 / 95.0725 | 95.2201 -> **95.2238** |
| find | 95.5433 / 95.2333 | 95.5433 / 95.2333 | **95.3883** |

Terminal bad px 100,340 -> 100,263 across both frames
(header 435/520 -> 402/476; `+` 43/46 -> 36/36, panel
129/137 -> 103/103). Projected 18-surface mean gain
+0.0036/18 = +0.0002 (not re-measured whole).

Eye-checked terminal header/screen crops light vs ref
and find light/dark whole frames: v1-like, trailing
icons now carry ref weight, no clipping, no
placeholder UI.

## Gates

- `cargo fmt --check` clean
- `cargo clippy --workspace --all-targets -- -D warnings` clean
- `cargo test --workspace`: 297 + 11 passed, 0 failed
- ohmyrust audit --changed: 0 errors
- Local build hit disk quota in a fresh target dir;
  stale merged-lane target dirs (aa-r15, behav-r24,
  dock-r22/r23, findr22, parity-r24, tfp-r22,
  sweepr22) were deleted to free quota, per the
  r21/r22 precedent. Main checkout untouched.

Not release-ready: unsigned, no Grope device test.

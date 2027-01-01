# Parity r81 vs reference-4dcaca7

Build measured: `5eb28d2` (origin/main, r81 fully landed).
Judge: koko v1 `4dcaca7` v0.5.8 = pin = bundled kokod = refs
(`parity/*/reference-4dcaca7/`). No pin chase owed at measure time.

Method (same as r48-r53 and the pre-r68 measure): seeded headless snaps
rendered locally, `--snap --scene <scene> --scale 1`, scored per frame
with `xtask compare`, Δ8/255 per channel, whole-frame 1280x820,
per-frame 2dp. Determinism spot-checked: 5 re-rendered scenes
byte-identical.

## Headline (48 frames, 18 surfaces)

- Mean: **95.9037%** — 4.0963 behind
- Per-image: **95.5108%** — 4.4892 behind
- Delta vs last measure vs `reference-4dcaca7` (pre-r68,
  bdce83e+e79e653: 95.4859 / 94.8596): +0.4178 mean / +0.6512 per-image
- 60 frames incl. v052: per-image 92.8002% — 7.1998 behind
  (24-surface mean 92.4172%); v052 seed/scroll framing mismatches drag
  it, so the 48-frame set is the comparable headline.

## Per-surface (worst first, light/dark)

| Surface | Score | Light | Dark |
| --- | ---: | ---: | ---: |
| projects | 93.6600 | 93.66 | 93.66 |
| transcript | 94.1600 | 94.15 | 94.17 |
| requests | 94.2150 | 95.49 | 92.94 |
| find | 94.2250 | 94.27 | 94.18 |
| dock (14 frames) | 94.3321 | — | — |
| terminal | 94.8900 | 95.05 | 94.73 |
| settings-general | 95.8450 | 95.97 | 95.72 |
| palette | 96.0100 | 96.15 | 95.87 |
| settings-appearance | 96.1550 | 96.22 | 96.09 |
| picker | 96.3900 | 96.54 | 96.24 |
| onboarding | 96.5950 | 96.96 | 96.23 |
| machines | 96.6250 | 96.74 | 96.51 |
| schedules | 96.7050 | 96.88 | 96.53 |
| settings-accounts | 96.7950 | 96.88 | 96.71 |
| settings-agents | 96.8050 | 97.00 | 96.61 |
| tasks | 97.0200 | 97.10 | 96.94 |
| sidebar | 97.7150 | 97.88 | 97.55 |
| composer | 98.1250 | 98.23 | 98.02 |

Dock tabs light/dark: changes 94.51/94.24, history 94.30/93.95,
files 95.10/94.83, editor 94.23/93.56 (worst 48-set frame:
dock-editor-dark), pulls 94.49/94.20, previews 94.81/94.49,
notes 94.13/93.81. Best frame: composer-draft light 98.23.

v052 surfaces light/dark: usage-profile 72.71/72.39,
queued-tray 73.19/77.03, composer-skill-insert 83.51/78.63,
settings-storage 91.35/77.81, projects-worktrees 92.79/84.64,
startup-failed 88.06/91.38.

Every previously-worst surface improved vs pre-r68: projects
92.13→93.66, transcript 92.54→94.16, find 92.665→94.225,
dock 92.9807→94.3321, terminal 93.535→94.89. Composer-draft and
sidebar flat at the top.

## Visual gaps (eye-checked worst frames vs refs)

- projects (93.66): layout, menu, cards, rows land on the reference;
  residual is glyph AA — Rune text renders lighter/thinner than v1's
  LCD refs across the text-dense sidebar + transcript backdrop.
  No geometry defect spotted.
- requests-dark (92.94): layout/content identical at eye level; the
  approval card fill paints a tone step lighter than the ref's darker
  card, so a large flat area sits just over Δ8. Card tone, not layout.
- transcript / find / dock-editor-dark: same text-AA floor on dense
  text/code; dock editor is the densest frame in the set.
- v052 usage-profile (72.55): not a paint defect — ref captured
  scrolled to Most active/Activity/Subscription value, snap seeds at
  top. Seed/scroll framing mismatch, same class as other v052 drags.
- Literal 100 remains unreachable under current Rune glyph AA.

Not release-ready: unsigned, Grope device/scroll retest pending.

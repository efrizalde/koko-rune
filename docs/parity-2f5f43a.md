# Parity measure vs reference-2f5f43a

Build measured: `1f17aa2` (origin/main; CI run 53310687548
completed success, snaps artifact from that run, 157 scenes).
Judge: koko v1 `2f5f43a` v0.5.9 = pin = bundled kokod = refs
(`parity/*/reference-2f5f43a/`, landed `6763f2c`). koko main
re-verified `2f5f43af026a686b237b88588921f6031112b4f2` at
measure start and end; no pin chase owed. First figure
against this pin — the previous 95.9612 / 95.5535 (build
`8decc2a`) was vs `reference-4dcaca7` and stays labelled so.

Method (same as r48-r53, r81): seeded headless snaps from CI,
scored per frame with `xtask compare`, Δ8/255 per channel,
whole-frame 1280x820, per-frame 2dp. Frame mapping as
`docs/refs-r47.md` (rich-bottom→`transcript`,
draft→`composer-draft`, model-picker→`picker-open`, dock
tabs→`dock-<tab>`, sidebar selected→`sidebar-selected`,
r4/r5/v052 same-name; light unsuffixed, dark `-dark`).
Refs sparse-excluded in the checkout, extracted via
`git archive` to scratch. No frames missing.

## Headline (48 frames, 18 surfaces)

- Mean: **95.9190%** — 4.0810 behind
- Per-image: **95.4850%** — 4.5150 behind
- 60 frames incl. v052 (24 surfaces): mean 94.1999%
  (5.8001 behind), per-image 94.1965% (5.8035 behind).
  The 48-frame set stays the comparable headline; v052
  seed/scroll framing mismatches drag the 60.

Ref movement alone, same `1f17aa2` snaps scored against the
old `reference-4dcaca7` frames: 95.9526 / 95.5185 (48) and
94.2249 / 94.2232 (60). So chasing the pin cost −0.0336 mean /
−0.0335 per-image on the 48 set. 50/60 ref frames changed
bytes vs `4dcaca7`, but only 8 move score at 2dp: onboarding
light 96.96→96.48, dark 96.23→95.79; dock history
94.19→93.96 / 93.84→93.60; palette light 96.17→95.99;
picker 96.56→96.54 / 96.26→96.24; startup-failed dark
94.70→94.71. The rest is sub-Δ8 capture/AA noise. Against
the old refs the build itself moved −0.0086 / −0.0350 since
the `8decc2a` measure (95.9612 / 95.5535 vs `4dcaca7`).

## Per-surface (worst first, light/dark)

| Surface | Score | Light | Dark |
| --- | ---: | ---: | ---: |
| projects | 93.6700 | 93.67 | 93.67 |
| transcript | 94.1700 | 94.16 | 94.18 |
| dock (14 frames) | 94.1829 | — | — |
| find | 94.2350 | 94.28 | 94.19 |
| terminal | 94.7800 | 94.94 | 94.62 |
| requests | 95.2250 | 95.63 | 94.82 |
| settings-general | 95.8450 | 95.97 | 95.72 |
| palette | 95.9400 | 95.99 | 95.89 |
| onboarding | 96.1350 | 96.48 | 95.79 |
| settings-appearance | 96.1550 | 96.22 | 96.09 |
| picker | 96.3900 | 96.54 | 96.24 |
| machines | 96.6250 | 96.74 | 96.51 |
| schedules | 96.7100 | 96.89 | 96.53 |
| settings-accounts | 96.7950 | 96.88 | 96.71 |
| settings-agents | 96.8050 | 97.00 | 96.61 |
| tasks | 97.0200 | 97.10 | 96.94 |
| sidebar | 97.7150 | 97.88 | 97.55 |
| composer | 98.1450 | 98.25 | 98.04 |

Dock tabs light/dark: changes 94.39/94.12, history
93.96/93.60, files 94.98/94.72, editor 94.11/93.45 (worst
48-set frame: dock-editor-dark), pulls 94.37/94.09,
previews 94.69/94.38, notes 94.01/93.69. Best frame:
composer-draft light 98.25.

v052 surfaces light/dark: usage-profile 72.71/72.39,
composer-skill-insert 91.38/89.24, projects-worktrees
91.78/91.51, queued-tray 91.78/91.51, settings-storage
93.01/92.00, startup-failed 96.49/94.71.

## Visual gaps (eye-checked worst frames vs refs)

- onboarding: real v1 delta not yet ported — ref subtitle
  now reads "Claude Code, Codex, OpenCode, Grok Build,
  Antigravity, and ACP agents in one workbench."; the snap
  still says "…OpenCode, Cursor, Antigravity…". That copy
  swap is the onboarding drop above, not paint drift.
- projects (93.67) / dock-editor-dark (93.45) / transcript /
  find: layout, menu, cards, rows, gutter, tabs land on the
  reference; residual is glyph AA — Rune text renders
  lighter/thinner than v1's LCD refs on text-dense frames.
  No geometry defect spotted.
- usage-profile (72.55): not a paint defect — ref captured
  scrolled to Most active/Activity/Subscription value, snap
  seeds at the top (Daily cost/Breakdown). Seed/scroll
  framing mismatch, unchanged from the r81 note; scores
  identical to r81 (72.71/72.39).
- queued-tray and projects-worktrees are the same combined
  frame on both sides: the two ref PNGs are byte-identical
  (true in every pin back to `52d4680`) and the two seeded
  snaps are byte-identical too (worktrees expanded in the
  sidebar + queued tray above the composer in one frame).
  Kept in the denominator as in prior 60-frame figures, but
  it double-counts one frame; neither surface is judged on
  a frame of its own.
- Literal 100 remains unreachable under current Rune glyph AA.

Behavior gaps beside the percentage: the P1 delta from
`docs/v1-11d3987-delta.md` is not ported yet (new chat in
last-used project, drop files anywhere, PR Guide tab, model
selector ACP/Cursor fix, move sheet machine-only, remote
folder via SSH), plus the onboarding copy above. Not
release-ready: unsigned, Grope device/scroll retest pending.

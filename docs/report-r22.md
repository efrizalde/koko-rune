# Report: r22 measure+deliver vs koko `04b022b` — 2026-12-24

Latest koko main re-verified `04b022b` (v0.4.5) at lane
start and end; no chase owed. pin/refs/bundled kokod on main are `04b022b`.
Every number below is vs the `04b022b` refs.

Post-merge measure of main `df14b40` (merge
onboarding-r21 `b5ed4ab`: paint pitch, ghost sm, radial
scrim). The r21 report (docs/report-r21.md, `020c669`)
measured 95.7558 before that merge; this is the first
exact measure after it. Fresh worktree; dirty main
checkout untouched. CI 51615793119 on `df14b40`: linux
success (fmt, clippy `-D warnings`, tests, no-JS/Python
gate, snap capture); windows still in progress at
this lane's bound (see Windows zips).

## Exact measure vs 04b022b refs

Seeded snaps from CI 51615793119 linux `snaps` artifact
(69 scenes), Δ8 whole-frame 1280x820, 48 frames,
per-frame 2dp, vs `parity/*/reference-04b022b/`.
Cross-checks: the same measure over the pre-merge
committed `parity/*.png` reproduces the r21 numbers
exactly (95.7558 / 95.5440, every surface); onboarding
95.92/95.11 matches the lane doc's local
95.9248/95.1077 (docs/onboarding-r21.md); every other
surface is unchanged from r21 at 2dp. The parallel
finisher lane measured the same snaps unrounded
(docs/report-04b022b.md, `a817d5a`): 96.2065 /
95.8824 — the 0.0001/0.0003 delta is the 2dp
per-frame rounding in the r20/r21 method used here.

- **18-surface mean 96.2066% — 3.7934 behind**
- **per-image mean 95.8821% — 4.1179 behind**

Up from 95.7558 / 95.5440 at `14d1753` (same `04b022b`
refs): onboarding 87.4000 -> 95.5150 (light 87.57 ->
95.92, dark 87.23 -> 95.11), all other surfaces
unchanged. Onboarding is no longer the worst surface;
dock 94.9086 is, then terminal 95.1100, find 95.2450.

| surface | mean | light | dark |
|---|---:|---:|---:|
| composer | 97.7800 | 97.86 | 97.70 |
| sidebar | 97.6650 | 97.76 | 97.57 |
| settings-agents | 97.2600 | 97.42 | 97.10 |
| settings-accounts | 97.0300 | 97.12 | 96.94 |
| tasks | 96.9650 | 97.07 | 96.86 |
| schedules | 96.6600 | 96.83 | 96.49 |
| machines | 96.6300 | 96.75 | 96.51 |
| requests | 96.3850 | 96.50 | 96.27 |
| settings-appearance | 96.1600 | 96.23 | 96.09 |
| palette | 96.1550 | 96.30 | 96.01 |
| settings-general | 95.7850 | 95.92 | 95.65 |
| picker | 95.6450 | 95.75 | 95.54 |
| onboarding | 95.5150 | 95.92 | 95.11 |
| transcript | 95.4850 | 95.63 | 95.34 |
| projects | 95.3350 | 95.49 | 95.18 |
| find | 95.2450 | 95.41 | 95.08 |
| terminal | 95.1100 | 95.27 | 94.95 |
| dock | 94.9086 | — | — |

Dock tabs (mean, light/dark): files 95.3850
(95.61/95.16), notes 95.3450 (95.54/95.15), previews
94.9550 (95.17/94.74), changes 94.8550 (95.06/94.65),
pulls 94.7650 (94.94/94.59), history 94.5850
(94.83/94.34), editor 94.4700 (94.87/94.07, worst
frame editor-dark 94.07).

Eye-checked onboarding light and dark vs refs:
v1-like in both themes — Gargantua ASCII hero field
in phase, twin-K mark, "Run coding agents in
parallel.", subline, Set up Koko / Enter pill,
connect/skip ghosts, reduced-motion caption
right-pinned all land on the reference. Remaining
delta is glyph raster fringe, not layout.

`parity/onboarding.png` + `parity/onboarding-dark.png`
were refreshed byte-identical from the `df14b40` CI
snaps by the finisher lane (`a817d5a`, the only 2
tracked parity PNGs that changed); verified identical
to the snaps measured here.

## Windows zips

CI 51615793119 on `df14b40` windows was still in
progress at this lane's bound (16:28 UTC: linux
success; windows bundled-kokod build done 16:02:57
UTC, still on "Build previous kokod (v0.3.2) for
upgrade smoke" since 16:02:57 UTC, exe/package/
smoke/install steps pending). No green `df14b40`
windows artifact existed to refresh from, so the
zips are left exactly as the finisher lane refreshed
them from newest green main CI 51609868541 at
`14d1753` (linux + windows success, bundled kokod
`04b022b`), byte-identical, single-entry,
`unzip -t` clean (re-verified this lane):

- `~/workspace/koko-rune-windows-single.zip`
  54,217,070 B, sha256
  `a027c1a3adb9770ed9be2817fe9ba299acb201b1e9bf3a8d74dd9b5a4623b389`
  — exactly `koko-rune.exe` (137,797,120 B),
  double-click, bundled kokod auto-started, own
  KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  58,726,136 B, sha256
  `d9b35361d260b9ff067491cdb6324400360a30c678dae45150e094f47205cc35`
  — exactly `koko-rune-setup.exe` (59,260,754 B),
  per-user Inno Setup, no admin.

These zips are `14d1753`: they include
onboarding/picker/dock-r20 but not yet the
onboarding-r21 paint fix in `df14b40`. Zip refresh
from `df14b40` is owed when CI 51615793119 windows
goes green.

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% is not reachable (text AA/LCD
fringe + brand glyphs); do not promise it.

## Owed

- Dock 94.9086 is now the worst surface (editor tab
  94.4700); terminal 95.1100, find 95.2450 next.
- Onboarding banner artwork unmounted (no
  UpdateSurface/WhatsNew/NetworkIntro host yet);
  agent-detection detail rows simplified
  (docs/onboarding-04b.md).
- Zip refresh from `df14b40` when CI 51615793119
  windows goes green (see above).
- Grope's Windows device test; code signing decision.

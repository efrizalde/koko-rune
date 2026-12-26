# Deliver/measure r42 vs koko `6b5042c` — 2026-12-26

Latest efrizalde/koko main re-verified at lane
start and end: `6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`
(v0.5.0), unchanged. Pin/refs/bundled kokod all
`6b5042c`; no chase owed, nothing stale-pin.

## Exact re-measure at origin/main `4f67de0`

Seeded snaps from CI 51959679579 linux `snaps`
artifact at `4f67de08815c3957cd0f9a350d8f0c5373fea94a`
(linux success 14:15:05–14:18:23Z, 105 scenes).
Δ8/255 whole-frame 1280x820, 48 frames
(`reference-6b5042c`), per-frame 2dp, 18 surfaces —
same method as r40/r41; re-running it over the
`d4aa46a` snaps (CI 51958988811) reproduces the
r41 merged numbers exactly, every surface.

- **18-surface mean 96.3179% — 3.6821 behind**
- **per-image mean 96.0079% — 3.9921 behind**
- worst surface dock 95.0779, terminal 95.3400
  (95.49/95.19), find 95.5000 (95.65/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general 95.8300
  (95.96/95.70), settings-appearance 96.1400
  (96.21/96.07), picker 96.2200 (96.33/96.11),
  palette 96.2300 (96.28/96.18), requests 96.4100
  (96.52/96.30), machines 96.6100 (96.73/96.49),
  schedules 96.6650 (96.83/96.50),
  settings-agents 96.8150 (97.01/96.62), tasks
  96.9650 (97.07/96.86), settings-accounts 96.9800
  (97.07/96.89), onboarding 96.0100 (96.50/95.52),
  sidebar 97.6850 (97.77/97.60), composer 97.9500
  (98.02/97.88).
- dock tabs light/dark: changes 95.25/94.86,
  history 95.09/94.60, files 95.90/95.55, editor
  95.06/94.31 (worst frame dock-editor-dark),
  pulls 95.26/94.91, previews 95.57/95.17, notes
  94.99/94.57.

Identical to r41 merged at `d4aa46a`
(96.3179 / 96.0079): `4f67de0` is the docs-only
report commit on top, all 48 measured frames
score-identical. (Outside the 48, pal-detail
light/dark snaps differ byte-wise between the two
CI runs; not a measured surface, named not hidden.)
Eye-checked dock-editor-dark snap vs the
`6b5042c` ref: geometry/content on ref, residual
is text AA/glyph weight. No frames missing,
nothing projected or rounded up.

## Windows zips refreshed

First green windows CI containing the r41 merge:
run 51958988811 on `d4aa46a0a3fb560b53618604f314d6817b5ea0f6`
(r41 merged head, ancestor of `4f67de0`; linux +
windows success, windows 14:09:01–15:04:25Z).
The `4f67de0` run 51959679579 windows job was
still in progress when `d4aa46a` went green, and
`4f67de0` changes docs only, so the zips are
`d4aa46a` builds — named as such, not `4f67de0`.
Artifact `koko-windows` copied byte-identical
(sha256 matched) to:

- `~/workspace/koko-rune-windows-single.zip`
  58,741,135 B, sha256
  `23db64f381c97a0836e25d068cdbdc31aa8a2d5e01bc23a412cedd44ebd4d588`
  — exactly `koko-rune.exe` (149,391,360 B),
  double-click, bundled kokod auto-started, own
  KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  63,734,886 B, sha256
  `bfae1cf4e3cd097295fd64dbe81443d3a72a61e8879de1daa05a29cb5a7eba59`
  — exactly `koko-rune-setup.exe` (64,268,665 B),
  per-user Inno Setup, no admin.

Bundled kokod built in CI from pin
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`
(.github/workflows/ci.yml at `d4aa46a`, `ref:` line
verified); windows job smoke (embedded-kokod
extraction under own bin dir) green in that run.
Both zips `unzip -t` clean, single-entry, single
PE (`MZ`) payload each, PE certificate table
empty (unsigned). Supersedes the deliver-r41
zips from `ef3c807` (single `9da06209…`,
installer `39b92c81…`).

Unsigned (SmartScreen may warn), no Grope Windows
device test of this build — not release-ready.

# Report: r42 merged vs koko `6b5042c` — 2026-12-26

All 12 settled r42 lanes merged into main off
`4f67de0`: dock `6da53b7`, term `9cedbbb`, find
`e2e31f1`, req `a6d603d`, palsg `1b8f6b9`,
palsa `1d74c23`, behava `6ecbd30`, behavb
`330f302`, set `53368a7`, fed `11b89ff`, usage
`799a103`, deliver `278ed47`. Merged head
`fa2fe81` (`fa2fe811cd17e15c1185257fb1b85b858650a4b9`),
pushed to main.

Pin re-verified: koko main MOVED during the
round — now `3e34eee`
(`3e34eee766e40c1a18ac92aed310b02574af42bc`,
2026-12-26T17:10:28Z, 0.5.1 Muse-provider
revert), 326 commits ahead of the `6b5042c`
(v0.5.0) pin/refs/bundled kokod every r42 lane
measured against. This report's parity is
pin-labelled `6b5042c`, not latest; chase owed
next round (repin refs + bundled kokod to
`3e34eee` or newer, re-measure). Not hidden,
not dressed as latest.

Conflicts, resolved keeping both sides:

- term/find, palsa, fed vs earlier lanes,
  `docs/port-map.md`: all appended Round42 rows
  kept.
- behavb vs fed, `src/main.rs`: both
  `persist_quotes` (staged quote-chip
  persistence) and `apply_clipboard_paste`
  (clipboard send/paste) kept as separate fns;
  `poll` calls both.

Gate: local `cargo fmt --check` clean; local
clippy/test not run (machine memory-starved,
no free RAM) — CI linux is the gate, stated
plainly. CI 51980643180 on `fa2fe81`: linux
success (fmt + clippy `-D warnings` + test +
snaps 107 scenes, 17:11:57–17:15:43Z).

## Exact re-measure vs 6b5042c refs

Seeded snaps from CI 51980643180 linux `snaps`
artifact at `fa2fe81`. Δ8/255 whole-frame
1280x820, 48 frames, per-frame 2dp, 18
surfaces — same method as r40/r41.

- **18-surface mean 96.3265% — 3.6735 behind**
- **per-image mean 96.0167% — 3.9833 behind**
- worst surface dock 95.0871, terminal 95.3400
  (95.49/95.19), find 95.5000 (95.65/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general
  95.8300 (95.96/95.70), onboarding 96.0100
  (96.50/95.52), settings-appearance 96.1400
  (96.21/96.07), picker 96.2200 (96.33/96.11),
  palette 96.2300 (96.28/96.18), requests
  96.5500 (96.67/96.43), machines 96.6100
  (96.73/96.49), schedules 96.6650
  (96.83/96.50), settings-agents 96.8150
  (97.01/96.62), tasks 96.9650 (97.07/96.86),
  settings-accounts 96.9800 (97.07/96.89),
  sidebar 97.6900 (97.78/97.60), composer
  97.9500 (98.02/97.88).
- dock tabs light/dark: changes 95.25/94.86,
  history 95.09/94.60, files 95.90/95.55,
  editor 95.06/94.31 (worst frame
  dock-editor-dark), pulls 95.26/94.91,
  previews 95.57/95.18, notes 95.04/94.64.

Delta vs r41 merged at `4f67de0` (96.3179 /
96.0079): **+0.0086 mean, +0.0088 per-image**.
Requests 96.4100 -> 96.5500 (req lane card
geometry), dock 95.0779 -> 95.0871 (dock note
placeholder ink: notes +0.05/+0.07, previews
dark +0.01), sidebar 97.6850 -> 97.6900; all
other surfaces score-identical, no regressions.
Most r42 lanes were behaviour (terminal menu
nav, find/palette keys, Pals group plan edit +
uploaded avatar, intent wiring, quote-chip
persistence, window material, clipboard
send/paste, usage chart) with no seeded-frame
change. Eye-checked dock-editor-dark snap vs
the `6b5042c` ref: geometry/content on ref,
residual is text AA/glyph weight. No frames
missing, nothing projected or rounded up.

## Windows zips

Refreshed from green windows CI 51980643180 on
the merged head `fa2fe81` itself (linux +
windows success; windows 17:11:54–18:13:05Z).
Artifact `koko-windows` copied byte-identical
(sha256 matched) to:

- `~/workspace/koko-rune-windows-single.zip`
  58,880,389 B, sha256
  `a9955d630ff5fe5adb25333a49d74c958c0be236f8c8c751a2cdcfb9feb96226`
  — exactly `koko-rune.exe` (149,796,864 B),
  double-click, bundled kokod auto-started, own
  KokoRune data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  63,835,811 B, sha256
  `93bbf5990df27507fad2002f162619e87140d5c5a9d13425ad2bef5bf3d8e81e`
  — exactly `koko-rune-setup.exe`
  (64,369,764 B), per-user Inno Setup, no admin.

Bundled kokod built in CI from pin `6b5042c`
(.github/workflows/ci.yml at `fa2fe81`, `ref:`
line verified). Both zips `unzip -t` clean,
single-entry, single PE (`MZ`) payload each, PE
certificate table empty (unsigned). Supersedes
the deliver-r42 zips from `d4aa46a` (single
`23db64f3…`, installer `bfae1cf4…`). Main has
since moved past `fa2fe81` (r43 pin chase);
these zips are `fa2fe81` builds, named as such.

Unsigned (SmartScreen may warn), no Grope
Windows device test of this build — not
release-ready. Owed at merge time: koko chase
past `6b5042c` (since taken up by r43 pin
lanes on main), device test of this build.

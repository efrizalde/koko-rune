# Report: r51 measure+deliver vs koko `7d6028d` — 2026-12-27

Lane `feat/measure-r51` off origin/main `82dbaa8`
(r50 merged report; merged code head `0c26558`).
koko main re-verified at lane start and end:
`7d6028db3a54f758dffb2b936c56197fc121367b` (v0.5.1)
= pin = refs = bundled kokod. No chase owed, no
stale-pin label on any number below.

## Exact re-measure vs 7d6028d refs

Seeded snaps from merged-main CI 52090004229
(`main` at `82dbaa8`) linux `snaps` artifact
(125 scenes; linux success — fmt + clippy
`-D warnings` + test + gates). Refs: 48 PNGs
`parity/*/reference-7d6028d/`. Δ8/255 whole-frame
1280x820, 48 frames, per-frame 2dp half-even,
18 surfaces — same method as r48/r49/r50.

- **18-surface mean 96.4069% — 3.5931 behind**
- **per-image mean 96.0898% — 3.9102 behind**
- worst surface dock 95.1386, find 95.5400
  (95.71/95.37), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general
  95.8150 (95.94/95.69), settings-appearance
  96.1250 (96.19/96.06), picker 96.2750
  (96.42/96.13), palette 96.3300 (96.47/96.19),
  requests 96.5900 (96.72/96.46), machines
  96.5950 (96.71/96.48), onboarding 96.5950
  (96.96/96.23), schedules 96.6750
  (96.85/96.50), settings-agents 96.8050
  (96.99/96.62), settings-accounts 96.9650
  (97.05/96.88), tasks 96.9850 (97.07/96.90),
  sidebar 97.7300 (97.83/97.63), composer
  98.0150 (98.12/97.91).
- dock tabs light/dark: changes 95.34/94.95,
  history 95.14/94.66, files 95.94/95.55,
  editor 95.06/94.28 (worst frame
  dock-editor-dark), pulls 95.32/94.92,
  previews 95.64/95.21, notes 95.19/94.74.
  Best frame composer-draft 98.12.

Delta vs r50 measure at `f4c680e` (96.4069 /
96.0898, same refs): **+0.0000 / +0.0000** —
every one of the 48 frames scores identically
post-r50-merge. r50 lanes were behaviour work;
seeded paint unchanged, residual is the text-AA
floor (`docs/text-aa.md`). No frames missing,
nothing projected. Literal 100 unreachable
under current Rune AA.

## Windows zips refreshed from r50 merged head

CI 52090004229 on `82dbaa8` (main; contains
r50 merged code head `0c26558`, docs-only diff
on top): linux + windows both success —
windows incl. bundled-kokod build from pin
`7d6028d`, daemon smoke, kokod upgrade path,
silent install/uninstall. `koko-windows`
artifact installed on disk:

- `~/workspace/koko-rune-windows-single.zip`
  sha256 `86a4598e9cf490e8280a60522ee4f9f9cf5a3
  5e31c503672bede31f6ccfc72cf`, 60,583,629 B,
  single entry `koko-rune.exe` (154,658,304 B).
- `~/workspace/koko-rune-windows-installer.zip`
  sha256 `d64ed299bb4cc23ef631f7295f146870ab93
  6b58050b0a4f6a74f031576400b1`, 65,253,241 B,
  single entry `koko-rune-setup.exe`
  (65,786,555 B).

Bundled kokod `7d6028d`, unsigned (SmartScreen
expected). This clears the zip refresh owed
from the r50 merged head. Not release-ready:
unsigned, no device test.

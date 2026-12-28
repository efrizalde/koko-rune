# Report: r59 + pin 52d4680 landed, measured — 2026-12-29

Landing-only stage (no r60 lanes). Latest koko main
re-verified `52d4680` (v0.5.3) at start and end; no new
chase owed.

## Land

`feat/pin-52d4680` fast-forwarded to main, no force:
`2d39651..a0fed24` (merge/r59 + pin chase f0fc3ac +
48 reference-52d4680 frames a0fed24), then three
tools/refs-only v052 harness fixes on main: `09c13d1`
(dismiss Machines intro before filter click), `d3fd91c`
(queued-tray probe), `063c3cf` (usage scroll), `dcdfbd8`
(intro dismiss retry). Main head `dcdfbd8` before this
report.

CI: full green (linux + windows) on `a0fed24`, run
`52328818778`. Linux green on `09c13d1` (52402485736);
windows jobs for 09c13d1/d3fd91c/063c3cf/dcdfbd8 still
queued/running at report time (four CI runs competing;
shipped code unchanged since a0fed24 — only
tools/refs changed).

## Parity vs reference-52d4680 (48 frames)

Seeded snaps from CI 52402485736 linux `snaps` artifact
(157 scenes, head 09c13d1) vs the 48
`parity/*/reference-52d4680/` frames, Δ8/255 whole-frame
1280x820, per-frame 2dp, 18 surfaces — same method as
r53–r58:

- **18-surface mean 96.4853% — 3.5147 behind**
- **per-image mean 96.1965% — 3.8035 behind**
- worst dock 95.3300 (editor-dark 94.48 worst frame),
  find 95.6700, projects 95.7900, transcript 95.8450,
  settings-general 95.8550, terminal 95.8600;
  best composer 98.1350 (draft light 98.24 best frame),
  sidebar 97.8500.

vs r58 (96.4961/96.2044 vs reference-a29d4c6, stale
label): −0.0108/−0.0079 — the 52d4680 refs moved
slightly under the same paint; residual is still glyph
phase/weight text AA, literal 100 unreachable.
Eye-checked dock-editor-dark snap vs its 52d4680 ref:
layout/fills/geometry match, residual text AA + small
icon diffs. Behavior gaps beside the number: v1 Usage
page layout changed (chart + breakdown first, Most
active below; Rune scene still tiles+calendar in one
viewport), desktop delta of 74e7be7→52d4680 (+253
commits) not yet ported, Grope device/scroll retest
still pending. Not release-ready.

## Windows zips

Refreshed from green CI `52328818778` on `a0fed24`,
`koko-windows` artifact byte-identical (replaces stale
2026-12-28 builds bundling kokod a29d4c6):

- `~/workspace/koko-rune-windows-single.zip`
  61,635,241 B, sha256
  `b26bdd9f7b9ba4e4b5952152fa37efcba282e1eba13d2d4dd6149518e1d17141`
  — exactly one entry `koko-rune.exe` (157,964,288 B,
  PE MZ), double-click, bundled kokod `52d4680` (full
  pin string present in exe bytes, no a29d4c6), own
  KokoRune data/port/token. `unzip -t` clean.
- `~/workspace/koko-rune-windows-installer.zip`
  66,132,813 B, sha256
  `ccdb1f980eb617cae31a69acdbabc6afb177ac7289e6855ad635927eafbb481f`
  — exactly one entry `koko-rune-setup.exe`
  (66,665,836 B), per-user Inno Setup, no admin.
- Unsigned; SmartScreen will warn. Not device-tested.

## refs-v052: diagnosed, partially captured, still owed

Original failure 52325536830 (`filter-menu never
appeared`): fresh-config Machines intro modal covered
the window; capture clicked sidebar-filter before any
cleanFrame. Fixed 09c13d1. Then, serially:

- 52402485876: queued-tray probe required
  `composer-tray-label-queued`, which v1 never paints
  for a queued-only unheld tray (ComposerTray.tsx
  `unlabelled`). Probe now section + queued rows
  (d3fd91c).
- 52404838290: usage-profile below the fold in a
  virtual list; no `usage-calendar` testid in v1.
  Capture scrolls to the section (063c3cf). Framing
  still shallow (Most active at bottom edge) — scroll
  further before shot when finishing.
- 52405897995: intro dismiss click missed once;
  cleanFrame now retries (dcdfbd8).
- 52406709283: light projects-worktrees, queued-tray,
  composer-skill-insert, usage-profile captured; then
  Settings/Storage crashed in v1 against fakedaemon
  ("Something went wrong in this page", breadcrumb
  Settings / Storage; storage.stats/storage.worktrees/
  terminals.history.list RPCs served — shape mismatch
  vs 52d4680 to diagnose in xtask seed_v052/server).

Owed: settings-storage crash fix, startup-failed
(unreached), all dark frames, then land 12 v052 frames
under parity/v052/reference-52d4680 + manifest; parity
denominator stays 48 until then.

## Next

r60 (next heartbeat): 12 lanes — desktop delta port
74e7be7→52d4680 (Usage page layout first), finish
refs-v052, confirm windows CI green on current main.

# Report: r54 merged vs koko `a29d4c6` — 2026-12-28

Pin chase landed: pin, refs and bundled kokod are
`a29d4c69c679027fd5a746fcc98b6c1097970745` (v0.5.2),
re-verified still latest koko main at merge and at
report time. Every number and zip below is measured/
built against `a29d4c6`.

All 12 r54 lanes merged off origin/main `ed716f2`
(re-checked, unmoved): refs `86a381e` (includes pin
`933c575`), docs/v1-a29d4c6-delta `b37add9`, proto
`a69033f`, comp `f85b2fc`, tt `94e613d`, dock
`717eea7`, pals `5775df4`, set `c00c0bb`, side
`447c038`, term `92d131b`, onb `d1ae4c9`, deliver
`d43545e`. All 12 verified ancestors of the merged
head. Merged code head `fff8dff`, pushed to main;
this report lands on top.

Conflicts, both lanes kept: `docs/port-map.md` tail
on tt/set/onb/deliver (all Round54 rows kept, no
markers); `src/spoken.rs` dock × pals — both lanes
append-only vs base, spliced dock version + pals
announcer/Pals spoken block + Pals tests, combined
header. One merge fix: `fix(protocol)` clippy
cast-truncation in recap parse (`fff8dff`). Local
gate: fmt clean, clippy `--workspace --all-targets
-D warnings` clean; local `cargo test` hit disk
quota mid-compile (target deleted to recover), so
the test gate is CI linux below.

CI on merged head `fff8dff` (main): run
`52189975954` completed success — linux
23:44:33–23:49:59Z, windows 23:46:07–00:42:22Z
(2026-12-27/28), windows incl. bundled kokod built
from pin `a29d4c6`, daemon smoke with
`kokod_pin=a29d4c69c679027fd5a746fcc98b6c1097970745`
in the job log, kokod upgrade path, silent
install/uninstall, no-JS/TS/Python gate. Refs
workflows on main at `fff8dff` also success
(refs-r4 `52189975933`, refs-r5 `52189975938`,
refs-dock `52189975957`, refs-sidebar
`52189975942`, refs-r2 `52189975939`).

## Exact re-measure vs a29d4c6 refs

Seeded snaps from merged-main CI `52189975954`
linux `snaps` artifact (127 scenes). Refs: 48 PNGs
`parity/*/reference-a29d4c6/`. Δ8/255 whole-frame
1280x820, 48 frames, per-frame 2dp, 18 surfaces,
`xtask compare` per frame — same method as r48–r54
pre-merge.

- **18-surface mean 96.4077% — 3.5923 behind**
- **per-image mean 96.0904% — 3.9096 behind**
- worst surface dock 95.1386, find 95.5550
  (95.73/95.38), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general 95.8150
  (95.94/95.69), settings-appearance 96.1250
  (96.19/96.06), picker 96.2750 (96.42/96.13),
  palette 96.3300 (96.47/96.19), requests 96.5900
  (96.72/96.46), machines 96.5950 (96.71/96.48),
  onboarding 96.5950 (96.96/96.23), schedules
  96.6750 (96.85/96.50), settings-agents 96.8050
  (96.99/96.62), settings-accounts 96.9650
  (97.05/96.88), tasks 96.9850 (97.07/96.90),
  sidebar 97.7300 (97.83/97.63), composer 98.0150
  (98.12/97.91).
- dock tabs light/dark: changes 95.34/94.95,
  history 95.14/94.66, files 95.94/95.55,
  editor 95.06/94.28 (worst frame
  dock-editor-dark), pulls 95.32/94.92,
  previews 95.64/95.21, notes 95.19/94.74.
  Best frame composer-draft light 98.12.

Identical to the pre-merge exact (96.4077/96.0904,
`docs/refs-a29d4c6.md`) frame for frame: r54 lanes
were behaviour/protocol/spoken work, seeded paint
unchanged, residual is the text-AA floor
(`docs/text-aa.md`). Denominator caveat stands: the
48 seeded frames do not cover the new a29d4c6
surfaces (repo clone, Storage worktrees, sidebar
worktree groups, startup recovery, ...); those need
seeded scenes + refs. Literal 100 unreachable under
current Rune AA.

## Windows zips

Refreshed from CI `52189975954` on merged head
`fff8dff` — first green windows run at/after the
merged head. `koko-windows` artifact copied
byte-identical (sha256 matched before/after) to:

- `~/workspace/koko-rune-windows-single.zip`
  61,226,004 B, sha256
  `1701ae4c144279a49b5aea9887f5659611a99a7471d5686daa9fd7c5de8f41ce`
  — exactly `koko-rune.exe` (156,739,584 B),
  double-click, bundled kokod `a29d4c6`
  auto-started, own KokoRune data/port/token. The
  full `a29d4c69c679027fd5a746fcc98b6c1097970745`
  pin string is present in the exe bytes; the old
  `7d6028d` pin string is absent.
- `~/workspace/koko-rune-windows-installer.zip`
  65,740,649 B, sha256
  `4ca430a627ac4740dfa724f83c24c0622653600c0dc6dbc74b69a667cfecf600`
  — exactly `koko-rune-setup.exe` (66,273,739 B),
  per-user Inno Setup, no admin (payload
  compressed, pin string not plain in setup exe).

Supersedes the pre-a29 zips from `2b0d2b8` (single
`f5c10edb…` 60,915,988 B, installer `362f5268…`
65,456,200 B, bundled kokod `7d6028d` stale).
Unsigned (SmartScreen expected).

## Owed

- Grope device test of the a29d4c6-pin build
  (scroll verdict still pending from earlier).
- Seeded scenes + refs for the new a29d4c6
  surfaces; delta remainder per lane docs
  (`docs/v1-a29d4c6-delta.md`, `docs/*-r54.md`):
  update-surface host, CloneProject dialog,
  transcript PinAction + environment PinnedMessages,
  @ mentions/slash beside skills, hover Steer,
  attachment budget cap, FixPopover wiring, spoken
  announcer wiring on remaining surfaces.
- Text-AA residual (3.5923 behind) — glyph
  phase/weight floor, no literal 100.

Not release-ready: unsigned, no device test.

# Report: r21 merge vs koko `04b022b` — 2026-12-24

Latest koko main re-verified `04b022b` (v0.4.5) at lane
start; pin/refs/bundled kokod on main are `04b022b`.
Every number below is vs the `04b022b` refs.

Merged to main `14d1753` (from `acf9bda`, no conflicts,
fresh worktree; dirty main checkout untouched):
`feat/dock-r20` `b401781` (dock card/env/pulls 1px
geometry vs 04b022b refs, docs/r20-dock.md).
`feat/refs-9df1351` and `feat/deliver-r18` not merged
(stale, superseded).

Gate, local: `cargo fmt --check` clean, `cargo clippy
--workspace --all-targets -- -D warnings` clean.
Merged main CI 51609868541: linux success; windows
result below.

## Exact measure vs 04b022b refs

Seeded snaps from CI 51609868541 linux `snaps` artifact
(69 scenes), Δ8 whole-frame 1280x820, 48 frames,
per-frame 2dp, vs `parity/*/reference-04b022b/`.
Cross-check: every surface unchanged by this merge
reproduces the r20 measure (docs/report-r20.md)
exactly; dock frames match the lane doc's local numbers
at 2dp.

- **18-surface mean 95.7558% — 4.2442 behind**
- **per-image mean 95.5440% — 4.4560 behind**

Up from 95.7513 / 95.5208 at `acf9bda` (same `04b022b`
refs): dock 94.8293 -> 94.9086, all other surfaces
unchanged. Onboarding 87.4000 remains the worst surface
by a wide margin; next worst dock 94.9086.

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
| transcript | 95.4850 | 95.63 | 95.34 |
| projects | 95.3350 | 95.49 | 95.18 |
| find | 95.2450 | 95.41 | 95.08 |
| terminal | 95.1100 | 95.27 | 94.95 |
| dock | 94.9086 | — | — |
| onboarding | 87.4000 | 87.57 | 87.23 |

Dock tabs (mean, light/dark): files 95.3850
(95.61/95.16), notes 95.3450 (95.54/95.15), previews
94.9550 (95.17/94.74), changes 94.8550 (95.06/94.65),
pulls 94.7650 (94.94/94.59), history 94.5850
(94.83/94.34), editor 94.4700 (94.87/94.07, worst
non-onboarding frame editor-dark 94.07).

Eye-checked dock-previews light vs ref: v1-like —
Artifacts header, path well, twin artifact cards with
Preview/Open pills land on the reference; no clipping.

## CI + windows deliverables

Merged main `14d1753` CI 51609868541: linux success,
windows still in progress at report time (likewise
`f382aa4` 51605670238 and `acf9bda` 51608206009;
windows job runs ~50min building both kokods).
Zip refresh from `14d1753` owed when its windows
job goes green.

Windows zips refreshed from newest green main CI
51607278875 at `49113cd` (linux + windows success,
bundled kokod `04b022b` per ci.yml pin), artifact
`koko-windows`, byte-identical, single-entry,
`unzip -t` clean:

- `~/workspace/koko-rune-windows-single.zip`
  54,216,308 B, sha256
  `129463f119deb333b55ea74b05a8262af3212627883c99b6d69753321ba6146c`
  — exactly `koko-rune.exe` (137,793,536 B), double-click,
  bundled kokod auto-started, own KokoRune
  data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  58,727,847 B, sha256
  `73140d6fcb5c322d490c52e6cd83cd9de5c255ea72ce3bd99d7665f3f277e69a`
  — exactly `koko-rune-setup.exe` (59,262,710 B),
  per-user Inno Setup, no admin.

These zips are `49113cd`: they contain the
onboarding/picker merges but not yet the dock-r20
1px geometry in `14d1753` (the only `src/` diff).

`parity/*.png` refreshed byte-identical from the
`14d1753` CI snaps (10 changed: dock
changes/history/previews/pulls light+dark,
onboarding light+dark).

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% is not reachable (text AA/LCD
fringe + brand glyphs); do not promise it.

## Owed

- Onboarding ASCII raster/phase (87.40 surface, worth
  ~+0.47 on the mean if it reached ~95.9 like other
  surfaces); banner artwork unmounted (no
  UpdateSurface/WhatsNew/NetworkIntro host yet);
  agent-detection detail rows simplified
  (docs/onboarding-04b.md).
- Zip refresh from `14d1753` when CI 51609868541
  windows goes green.
- Grope's Windows device test; code signing decision.

# Report: r20 merge vs koko `04b022b` — 2026-12-24

Latest koko main re-verified `04b022b` (v0.4.5) at lane
start; pin/refs/bundled kokod on main are `04b022b`.
Every number below is vs the `04b022b` refs.

Merged to main `f382aa4` (from `1c5845b`, no conflicts,
fresh worktree; dirty main checkout untouched), in order:
`feat/onboarding-04b` `966f626` (Gargantua onboarding
redesign port, docs/onboarding-04b.md), `feat/worst-r19`
`850f538` (picker desc truncation, cap rhythm, effort
globe; base `d7c3d4e`, picker surface only — its numbers
were measured vs `8b581ff` refs, re-measured below vs
`04b022b`).

Gate, local: `cargo fmt --check` clean, `cargo clippy
--workspace --all-targets -- -D warnings` clean.
`cargo test --workspace` could not compile locally
(disk quota exceeded in this worktree's target/, not a
code failure; target/ deleted). Lane CI linux green:
onboarding 51602355894, worst-r19 51600205427 (windows
still in progress at merge). Merged main CI 51605670238:
linux success; windows result below.

## Exact measure vs 04b022b refs

Seeded snaps from CI 51605670238 linux `snaps` artifact
(69 scenes), Δ8 whole-frame 1280x820, 48 frames,
per-frame 2dp, vs `parity/*/reference-04b022b/`.
Cross-checks: every surface unchanged by this merge
reproduces the `1c5845b` measure in
docs/report-04b022b.md exactly; onboarding 87.57/87.23
and picker 95.75/95.54 match the lane docs.

- **18-surface mean 95.7513% — 4.2487 behind**
- **per-image mean 95.5208% — 4.4792 behind**

Up from 93.3397 / 93.7121 at `1c5845b` (same `04b022b`
refs): onboarding 44.0550 -> 87.4000 (light 0.94 ->
87.57, dark 87.17 -> 87.23), picker 95.5800 -> 95.6450
(light 95.69 -> 95.75, dark 95.47 -> 95.54); all other
surfaces unchanged at 2dp. Onboarding is now the worst
surface by a wide margin; next worst dock 94.8293.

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
| dock | 94.8293 | — | — |
| onboarding | 87.4000 | 87.57 | 87.23 |

Dock tabs (mean, light/dark): files 95.3850
(95.61/95.16), notes 95.3450 (95.54/95.15), changes
94.7200 (94.92/94.52), pulls 94.6900 (94.87/94.51),
previews 94.6350 (94.81/94.46), history 94.5600
(94.81/94.31), editor 94.4700 (94.87/94.07, worst
non-onboarding frame editor-dark 94.07).

Eye-checked onboarding light vs ref: v1-like — bone
void, Gargantua ASCII hero field, twin-K mark, "Run
coding agents in parallel.", Set up Koko / Enter pill,
connect/skip ghosts, reduced-motion caption all land
on the reference. Remaining delta is ASCII glyph
raster (ours slightly heavier/denser, Geist Mono vs
v1 mono) and cell phase; that is the 87.57.

## CI + windows deliverables

Merged main `f382aa4` CI 51605670238: linux success,
windows still in progress at report time (lane windows
51602355894 / 51600205427 likewise). Zip refresh from
`f382aa4` owed when its windows job goes green.

Windows zips refreshed from newest green main CI
51598490141 at `1c5845b` (linux + windows success,
bundled kokod `04b022b` per ci.yml pin), artifact
`koko-windows`, single-entry, `unzip -t` clean:

- `~/workspace/koko-rune-windows-single.zip`
  54,144,372 B, sha256
  `b2dd47e3e4e69d4708656ee34e2b728be82ff92d868c5974ae5be0b175dfe07c`
  — exactly `koko-rune.exe` (137,525,248 B), double-click,
  bundled kokod auto-started, own KokoRune
  data/port/token.
- `~/workspace/koko-rune-windows-installer.zip`
  58,688,894 B, sha256
  `e969f8a005b598d63adefae534b89ade345271a826ac2a8fd6da1760c08de027`
  — exactly `koko-rune-setup.exe` (59,223,438 B),
  per-user Inno Setup, no admin.

These zips are `1c5845b`, i.e. they do not yet contain
the onboarding/picker merges in `f382aa4`.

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
- `parity/*.png` refresh from the `f382aa4` snaps
  (main checkout still carries the dirty `1c5845b`
  refresh + untracked docs/report-04b022b.md with its
  PENDING-WINDOWS placeholder; not clobbered here).
- Grope's Windows device test; code signing decision.

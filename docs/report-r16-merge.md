# Report: round-16 merge (r15 lanes) — 2026-12-24

Merged to main `6f6c43e` (from `0238e8f`):
`feat/pin-5c88952-finish` `6afd63b` (pin 5c88952,
refs/kokod/harness), `feat/aa-r15` `519fec4`
(unhinted HintedRgb outlines, rune pin 447f8e0;
its windows CI 51548445718 success),
`feat/dock-editor-r15` `6d00295`,
`feat/pin-deliver-r15` `d3901f2`, and
`feat/worst-r15` `914cbdc` (clean worktree,
measured in its commit, CI 51550104322 linux +
windows success). One conflict, `docs/port-map.md`
lane rows — both kept. `feat/term-find-proj-r15`
`09b5fe5` is green (CI 51556708728) and measured
but was not in this merge list; still unmerged.

Gate on the merged build: `cargo fmt --check`
clean, `cargo clippy --workspace --all-targets --
-D warnings` clean, `cargo test --workspace`
261 + 11 passed, ohmyrust audit 0 errors
(53 warnings, normalized 96/100).

## Exact measure vs 5c88952 refs

Local seeded snaps from merged `6f6c43e`
(69 scenes, `--scale 1`), Δ8 whole-frame
1280x820, 48 frames, per-frame 2dp, vs
`parity/*/reference-5c88952/` (spot-checked with
`xtask compare`, dock-editor-dark 93.95):

- **18-surface mean 96.2295% — 3.7705 behind**
- **per-image mean 95.8525% — 4.1475 behind**

(up from 95.9803 / 95.5127 at `0238e8f`.)
Per surface: composer 97.780, sidebar 97.665,
settings-agents 97.260, settings-accounts
97.030, tasks 96.965, schedules 96.660,
machines 96.630, requests 96.385,
settings-appearance 96.315, palette 96.060,
settings-general 95.785, picker 95.580,
onboarding 96.540, transcript 95.390, projects
95.245, find 95.185, terminal 94.935, dock
94.7214 worst surface (files 95.305, notes
95.265, pulls 94.605, changes 94.600, previews
94.555, history 94.425, editor 94.295 worst
tab; editor-dark 93.95 worst frame).
Eye-checked sidebar-selected light and
dock-editor dark: v1-like, no clipping or
breakage. `parity/*.png` refreshed from these
snaps (62 tracked, all changed by the AA lane).

## Latest koko main moved again: 8b581ff

Koko main is no longer 5c88952. Latest verified
2026-12-24: `8b581ff47460bc4f7a1307dbdbca21e2eaa9c5f4`
(merge PR #1715, theme studio: color/custom
themes, window backdrops; audit
`docs/v1-8b581ff-theme-delta.md` on
`feat/theme-studio-port`). So the mean above is
exact vs 5c88952 refs, **not** vs latest main.

Chase in flight in parallel lanes, not in this
merge: `feat/refs-8b581ff` `6561455` (pin
5c88952 -> 8b581ff; all five refs workflows
success, but the r2 artifact is missing the
composer frames it captured — upload path) and
`feat/theme-studio-port` `1a66ccc` (audit slices
1-3: appearance pages, catalog, picker;
studio sheet/import-export/syntax+terminal
palettes/backdrops/palette group still owed).

Measured against the 8b581ff refs captured so
far (44/48 frames: sidebar, transcript, dock,
r4, r5), every frame scores identical to its
5c88952 score except two: settings-appearance
82.09 light / 72.21 dark (mean 77.15, was
96.315) — the appearance restructure this build
does not have yet — and dock editor-dark 93.80
(was 93.95; dock surface 94.7107). The composer
+ picker frames (4/48) are missing from the r2
artifact, so no fully exact 18-surface mean vs
8b581ff is claimed; holding composer/picker at
their 5c88952 scores (97.780 / 95.580, the delta
audit predicts no change there) gives
**95.1642% (4.8358 behind), per-image 95.0508%
(4.9492 behind)** vs latest main 8b581ff. The
next merge (refs-8b581ff + theme-studio-port,
composer refs re-captured, then re-measure)
owns the exact vs-latest number.

## CI + windows deliverables

Main CI 51561609231 at `6f6c43e`: linux +
windows both success. Windows zips refreshed
from its `koko-windows` artifact, byte-identical,
single-entry, `unzip -t` clean, no JS/TS/Python:

- `~/workspace/koko-rune-windows-single.zip`
  53,925,135 B, sha256
  `f0f09605045b7147a39d1c529a78c50399779ebea453ccb5dff658e77e14601f`
  — exactly `koko-rune.exe` (136,843,776 B),
  double-click, bundled kokod 5c88952 (0.4.4)
  embedded, own KokoRune data/port/token, v1
  `~/.koko` never read.
- `~/workspace/koko-rune-windows-installer.zip`
  58,549,738 B, sha256
  `9ba5d67c17a2bf2f0567e2dd4676e51e29d4ba0b80e4639a5fa4b03003ae3cb4`
  — exactly `koko-rune-setup.exe`
  (59,084,320 B), per-user, no admin, silent
  install/uninstall CI-tested.

The 62 refreshed `parity/*.png` are
byte-identical to the same run's linux `snaps`
artifact (69 PNGs).

Unsigned (SmartScreen may warn), Grope's Windows
device test still zero — not release-ready.
Literal 100.00% is not reachable (text AA/LCD
fringe + brand glyphs); do not promise it.

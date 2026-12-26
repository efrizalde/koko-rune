# Report: r41 merged vs koko `6b5042c` — 2026-12-26

All 11 settled r41 lanes merged into main off
`ef3c807`: requests `0a0686c`, dock `dddd4c4`,
term `4dbb014`, palsgrp `2e4bf47`, palsport
`b646325`, palsbanner `a1b9e54`, behavA `a8f6339`,
behavB `53bcfed`, sweep `297b8b7`, pals `da9d49f`,
deliver `bbaf312`. Merged head `d4aa46a`
(`d4aa46a0a3fb560b53618604f314d6817b5ea0f6`),
pushed to main. koko main re-verified `6b5042c`
(v0.5.0, `6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`)
at merge start and end; pin unchanged, no chase
owed, nothing stale-pin.

Conflicts, resolved keeping both sides:

- palsgrp vs palsport, `src/pals_ui.rs` module
  doc: group-settings sheet description kept,
  "portraits not bundled yet" replaced by
  palsport's bundled-assets line.
- palsbanner vs behavA, `docs/port-map.md`: both
  appended rows kept.
- palsport vs pals, `src/pals_create.rs` module
  doc: bundled portraits + upload (palsport) and
  PNG centre-square crop (pals) both landed, so
  both owed items dropped; multi-computer target
  and model-picker popover remain owed.

Gate fix on the merged tree (`d4aa46a`):
ohmyrust audit had 2 errors — silent `let _ =`
drops in pals' `pals_square_png::encode_png`
(now explicit empty return on the impossible
in-memory error) and a trivial waiver reason in
`pals_create::text_area` (pre-existing on
`ef3c807`, reworded). After: ohmyrust 0 errors /
94 warnings, `cargo fmt --check` clean, clippy
`--workspace --all-targets -D warnings` clean,
`cargo test --workspace` 534 + 12 passed.
CI 51958988811 on `d4aa46a` — linux success
(fmt + clippy + test + snaps, 105 scenes,
14:09:05–14:13:25Z); windows still in progress
at report time, so no windows claim for the
merged head yet.

## Exact re-measure vs 6b5042c refs

Seeded snaps from CI 51958988811 linux `snaps`
artifact at `d4aa46a`. Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp, 18 surfaces (same
method as r40; re-running it over the r40 merged
snaps reproduces 96.1292 / 95.8648 exactly,
every surface).

- **18-surface mean 96.3179% — 3.6821 behind**
- **per-image mean 96.0079% — 3.9921 behind**
- worst surface dock 95.0779, terminal 95.3400
  (95.49/95.19), find 95.5000 (95.65/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general
  95.8300, settings-appearance 96.1400, picker
  96.2200 (96.33/96.11), palette 96.2300
  (96.28/96.18), requests 96.4100 (96.52/96.30),
  machines 96.6100, schedules 96.6650,
  settings-agents 96.8150 (97.01/96.62), tasks
  96.9650, settings-accounts 96.9800, onboarding
  96.0100 (96.50/95.52), sidebar 97.6850
  (97.77/97.60), composer 97.9500 (98.02/97.88).
- dock tabs light/dark: changes 95.25/94.86,
  history 95.09/94.60, files 95.90/95.55, editor
  95.06/94.31 (worst dock frame editor-dark),
  pulls 95.26/94.91, previews 95.57/95.17, notes
  94.99/94.57.

Delta vs r40 merged at `ef3c807` (96.1292 /
95.8648): **+0.1887 mean, +0.1431 per-image**.
The jump is requests 93.1100 -> 96.4100
(+3.3000; empty Pals section seeded, the r40
report's named worst-surface fixture fix — lane
measured 96.4050 at exact precision, 96.4100
under the per-frame-2dp method). Smaller lifts:
onboarding 95.9500 -> 96.0100 (sweep hero ink),
palette +0.0100, terminal +0.0100, transcript
+0.0050, composer +0.0050, dock 95.0714 ->
95.0779 (dock glyph ink + sweep sidebar icons);
sidebar, picker, find, projects, machines,
schedules, tasks and all four settings surfaces
score-identical. No regressions. Eye-checked
requests-dark vs ref: Pals / No Pals yet section
now paints above Projects on ref geometry, card
geometry on ref, residual is text AA/glyph
shapes. No frames missing, nothing projected or
rounded up. Not release-ready: unsigned, no
device test of the merged build.

## Windows zips

Not refreshed from the merged head: windows CI
on `d4aa46a` was still in progress at report
time (started 14:09:01Z; recent windows jobs
run ~67 min). Workspace zips remain the
deliver-r41 refresh from green `ef3c807` CI
51943787576 (docs/deliver-r41.md): single
58,228,206 B sha256 `9da06209…` (exactly
`koko-rune.exe` 148,222,464 B), installer
63,309,598 B sha256 `39b92c81…` (exactly
`koko-rune-setup.exe` 63,843,269 B), bundled
kokod from pin `6b5042c`, unsigned (SmartScreen
may warn). Refresh from `d4aa46a` (or the
report head) owed once its windows job is
green; until then the zips predate the r41 lane
merges and must be named as `ef3c807` builds.

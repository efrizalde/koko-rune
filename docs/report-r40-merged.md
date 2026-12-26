# Report: r40 merged vs koko `6b5042c` — 2026-12-26

All 12 settled r40 lanes merged into main off
`885522e`: measure `9d74a77`, dock `ad42634`,
term `e632b49`, transcript `efa130f`, palsproj
`7ce267b`, palschat `2fa03ad`, palsset `d59d549`,
behavA `2e00002`, behavB `7d230bb`, onbset
`aeac00c`, find `9203607`, deliver `de36572`.
Merged head `b6cfb29`
(`b6cfb29fd75b53b99d182ba18bbe7b8426468cf2`),
pushed to main. koko main re-verified `6b5042c`
(v0.5.0, `6b5042ce0c87edec6bdc500f44cbbdac98d2bc85`)
at merge start and end; pin unchanged, no chase
owed. Every number below is vs the `6b5042c`
refs, nothing stale-pin.

Conflicts, resolved keeping both sides:

- term vs dock, `src/rest.rs` terminal panel
  glyph: term set `dim(0.52)` both themes (6b5042c
  iconSecondary cores), dock stepped panel ink
  down for its stroke 1.8 -> 2 coverage. Merged:
  panel `dim(0.47)` both themes (term core,
  dock coverage step), `+` stays `dim(0.52)`.
- palsproj vs transcript, `src/main.rs`
  `seed_pals_empty` overlap: union — palsproj
  seeds in `seed_transcript` (every sidebar-bearing
  scene incl. dock/palette backgrounds),
  transcript's `seed_transcript_ref` wrapper and
  composer/draft comments kept; flags idempotent.
- behavA vs palschat, new-chat handler: both
  `close_group()` and interaction restore kept.
- find vs transcript, seeded-Pals test: unioned
  seed list (transcript/draft/picker/composer/
  palette) under one test, scroll-row assert kept.

Gate: CI 51943168722 on `b6cfb29` — linux
success (fmt + clippy `-D warnings` + test +
snaps, 101 scenes); windows still in progress at
report time (started 11:46Z; the r40 deliver
windows job took ~68 min), so no windows claim
for the merged head yet.

## Exact re-measure vs 6b5042c refs

Seeded snaps from CI 51943168722 linux `snaps`
artifact at `b6cfb29`. Δ8 whole-frame 1280x820,
48 frames, per-frame 2dp, 18 surfaces (same
method as r39/r40-measure; re-running it over
the `885522e` snaps, CI 51932924890, reproduces
94.7585 / 93.9385 exactly, every surface).

- **18-surface mean 96.1292% — 3.8708 behind**
- **per-image mean 95.8648% — 4.1352 behind**
- worst surface requests 93.1100 (94.47/91.75 —
  worst frame requests-dark), dock 95.0714,
  terminal 95.3300 (95.48/95.18), find 95.5000
  (95.65/95.35), projects 95.6200 (95.76/95.48),
  transcript 95.6700 (95.80/95.54),
  settings-general 95.8300, onboarding 95.9500
  (96.38/95.52), settings-appearance 96.1400,
  picker 96.2200 (96.33/96.11), palette 96.2200
  (96.27/96.17), machines 96.6100, schedules
  96.6650, settings-agents 96.8150 (97.01/96.62),
  tasks 96.9650, settings-accounts 96.9800,
  sidebar 97.6850 (97.77/97.60), composer
  97.9450 (98.02/97.87).
- dock tabs light/dark: changes 95.24/94.85,
  history 95.08/94.60, files 95.89/95.54, editor
  95.05/94.31 (worst dock frame editor-dark),
  pulls 95.25/94.90, previews 95.56/95.17, notes
  94.99/94.57.

Delta vs r40 measure at `885522e` (94.7585 /
93.9385): **+1.3707 mean, +1.9263 per-image**.
The jump is the empty Pals section landing in
every sidebar-bearing seeded scene (palsproj +
transcript + find seeding union): dock
91.4786 -> 95.0714 (+3.5928), transcript
92.0900 -> 95.6700, composer 94.2550 -> 97.9450,
picker 92.5300 -> 96.2200, sidebar
94.3950 -> 97.6850, palette 93.5800 -> 96.2200;
plus onbset settings-agents 92.6400 -> 96.8150
(+4.1750, Cursor behind Grok Build, worst frame
88.66 -> 96.62). find/terminal/projects
+0.005..+0.01; schedules, settings-accounts/
appearance/general, machines, onboarding, tasks
score-identical. Only regression: requests
93.1200 -> 93.1100 (-0.01; 94.48 -> 94.47,
91.76 -> 91.75) — its seeded scene still omits
the empty Pals section the ref sidebar carries,
now the worst surface by 1.96; seeding it is the
named next fixture fix, not hidden. Eye-checked
requests-dark (card geometry on ref, sidebar
missing Pals section, Ask interaction chip now
painting), sidebar-selected-dark and
dock-editor-dark vs refs: Pals/No Pals yet above
Projects, rows on ref geometry, residual is text
AA/glyph shapes. No frames missing, nothing
projected or rounded up. Not release-ready:
unsigned, no device test of the merged build.

## Windows zips

Not refreshed from the merged head: windows CI
on `b6cfb29` was still in progress at report
time. Workspace zips remain the deliver-r40
refresh from green `885522e` CI 51932924890
(docs/deliver-r40.md): single 58,104,221 B
sha256 `39bd4225…`, installer 63,233,004 B
sha256 `9b4b19f3…`, bundled kokod from pin
`6b5042c`, unsigned (SmartScreen may warn).
Refresh from `b6cfb29` owed once its windows job
is green; until then the zips predate the r40
lane merges and must be named as `885522e`
builds.

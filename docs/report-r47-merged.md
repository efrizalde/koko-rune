# Report: r47 merged vs koko `7d6028d` — 2026-12-27

All 12 settled r47 lanes merged into main off
`1b48e1e` (origin/main re-checked before each
push, unmoved; every lane head matched dispatch
exactly; koko main re-verified still `7d6028d`,
latest, at merge start and at measure):
aa-layers `b0d43d8` (docs only, LCD-in-layers
lever measured dead), aa-sweep `91ed451` (rune
fork pin `8ed148e`, HintedRgb fit), aa-mono
`611c14f` (terminal JetBrains Mono), deliver
`2758614`, refs `81ec6df`, misc `f6d9c6f`, pal
`38973b1`, dock `d515bcf`, term `67495ee`, pals
`4abeba3`, set `706ad51`, fed `7d108d6`.
Merged head `284d49f`, three honest gate fixes
on top (`cf44c0e`, `b4ccb4f`, `d846233`), all
pushed to main; this report lands on top. Pin,
refs and bundled kokod are all `7d6028d`
(v0.5.1) — no stale-pin label owed, no chase
scope this round.

Conflicts: `docs/text-aa.md` tail (aa-layers vs
aa-sweep sections, unioned, both kept) and
`docs/port-map.md` tail on refs/dock/term/pals/
fed (union, all 6 Round47 rows kept, no
markers, no duplicate rows). Code auto-merged
clean throughout.

No-report lanes reviewed before merge: dock
(open-all diff tab, +1164 lines dock/dock_rpc/
daemon, port-map row matches diff, owed list
named: split layout, word-diff, hunk stage),
set (OMP profiles real, docs/set-r47.md audit
matches diff), fed (quick-add scope chip,
docs/fed-r47.md). Lane CI at merge: misc
52040410528 and set 52040667136 completed
success (linux + windows); dock 52041878158
linux clippy failure; fed 52039308927 linux
clippy failure, windows success.

Gate: local `cargo fmt --check` clean. First
merged CI 52046589169 on `cf44c0e`: linux
clippy failed — dock `map_or(0, |no| no)` x2
(`map_or_identity`), fixed in `b4ccb4f` after
local reproduction (home disk quota had to be
freed first: stale exact/rune cargo checkouts
deleted, cache only). The fed lane's clippy
error (doc list continuation, rest.rs scope
chip) was fixed pre-push in `cf44c0e`. Second
CI 52047762701 on `b4ccb4f`: clippy green,
`cargo test` failed one — fed
`quick_add_scope_chip_seeds_picks_and_submits`
never ran on its lane (clippy blocked it); the
seeded submit was blocked by `task_creating`
still set from the live submit. Fixed honestly
in `d846233`: test settles the live create
first, as the daemon settle does in production;
verified locally 1/1, full local suite
639 passed / that 1 failed before the fix.
Third CI 52049780056 on `d846233`: linux
success (fmt + clippy `-D warnings` + test +
no-JS/TS/Python gate + check-bundle + snaps
111 scenes).

## Exact re-measure vs 7d6028d refs

Seeded snaps from CI 52049780056 linux `snaps`
artifact at `d846233`. Δ8/255 whole-frame
1280x820, 48 frames vs `reference-7d6028d/`,
per-frame 2dp (half-even), 18 surfaces. Method
first reproduced exactly: r46 merged
96.3334 / 96.0267 over the `0f28fc3` snaps
(CI 52036366103), every surface matching the
r46 report.

- **18-surface mean 96.3685% — 3.6315 behind**
- **per-image mean 96.0610% — 3.9390 behind**
- worst surface dock 95.1386, find 95.5400
  (95.71/95.37), projects 95.6700 (95.84/95.50),
  transcript 95.7250 (95.89/95.56), terminal
  95.7500 (95.96/95.54), settings-general
  95.8150 (95.94/95.69), onboarding 95.9050
  (96.42/95.39), settings-appearance 96.1250
  (96.19/96.06), picker 96.2750 (96.42/96.13),
  palette 96.3300 (96.47/96.19), requests
  96.5900 (96.72/96.46), machines 96.5950
  (96.71/96.48), schedules 96.6750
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

Delta vs r46 merged (96.3334 / 96.0267, same
refs): **+0.0351 mean, +0.0343 per-image**.
Terminal +0.4100 surface (95.3400 → 95.7500,
JetBrains Mono, as the aa-mono lane measured);
dock +0.0322, composer +0.0650, sidebar
+0.0400, transcript +0.0500, picker +0.0500,
projects +0.0500, find +0.0350, requests
+0.0400, machines −0.0150, onboarding −0.1050,
settings-general/appearance/agents/accounts
−0.0150 each — the aa-sweep fit trades a few
settings/onboarding frames for broad small
gains; net positive on both means. Eye-checked
terminal-dark and dock-editor-dark: clean,
v1-like, no breakage; dock residual is still
text AA/glyph weight. No frames missing,
nothing projected or rounded up. Pin-labelled
`7d6028d`, latest koko main at measure. Not
release-ready: unsigned, no device test.

## Windows zips

Refresh owed if the merged-head windows job
(CI 52049780056 on `d846233`) is still in
progress at report: the zips on disk are the
deliver lane's green `1b48e1e` build (bundled
kokod `7d6028d`, unsigned) — not the r47
merged build, and not quoted as such. Hashes
re-verified on disk this lane:

- `~/workspace/koko-rune-windows-single.zip`
  60,160,778 B, sha256
  `45d1e52f1d13ce449190a0e60cd4d50f7f608f92b18756778a1536b1e7f8cb36`
  (one entry `koko-rune.exe`)
- `~/workspace/koko-rune-windows-installer.zip`
  64,935,811 B, sha256
  `9ae6c14086363ced14a0e8e876b341150e67fdbda5fcf2d1cde8f2216550a785`
  (one entry `koko-rune-setup.exe`)

Refresh from the `d846233` windows artifact
(`koko-windows`, bundled kokod `7d6028d`) once
that job is green. Unsigned (SmartScreen may
warn), no Grope Windows device test — not
release-ready.

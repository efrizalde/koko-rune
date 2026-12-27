# Report: r48 merged vs koko `7d6028d` — 2026-12-27

All 12 settled r48 lanes merged into main off
`f28121a` (origin/main re-checked before each
push, unmoved; every lane head matched dispatch
exactly; koko main re-verified still `7d6028d`,
latest, at merge start and at measure):
deliver `883048d`, dock `8072644`, find
`7b70f1e`, proj `ccc9207`, tt `8ce7b44`, pals
`af8f57a`, set `b9dd8b3`, fed `77a5b99`, comp
`f15b2a6`, theme `e2d7d3f`, tss `4c8e17a`,
audit `9d1fca7`. Merged head `ea5230c`, one
honest gate fix on top (`9e0bc2e`), pushed to
main; this report lands on top. Pin, refs and
bundled kokod are all `7d6028d` (v0.5.1) — no
stale-pin label owed, no chase scope this round.

Conflicts: `docs/port-map.md` tail only, on
find/proj/tt/pals/theme/audit — unioned, all 7
Round48 rows kept, no markers, no duplicates.
Set/fed/comp/tss lanes carry no port-map row
(their `docs/{set,fed,comp,tss}-r48.md` are the
record). Code auto-merged clean throughout
(30 files, +5228/−336 vs `f28121a`).

Gate: local `cargo fmt --check` clean. First
merged CI 52067536236 on `ea5230c`: linux fmt
green, clippy failed one — set lane
`cast_precision_loss` on the select-popover
item-aligned top (`settings.rs:7492`, option
index cast), fixed in `9e0bc2e` with the house
`#[expect(..., reason = "option index is
small")]`. Second CI 52067998968 on `9e0bc2e`:
linux success (fmt + clippy `-D warnings` +
test 654 + 12 passed + no-JS/TS/Python gate +
check-bundle + snaps 115 scenes). Comp/set
lanes' incomplete local test is settled by this
merged CI gate of record.

## Exact re-measure vs 7d6028d refs

Seeded snaps from CI 52067998968 linux `snaps`
artifact at `9e0bc2e`. Δ8/255 whole-frame
1280x820, 48 frames vs `reference-7d6028d/`,
per-frame 2dp (half-even), 18 surfaces. Method
first reproduced exactly: r47 merged
96.3685 / 96.0610 over the `d846233` snaps
(CI 52049780056), every surface matching the
r47 report.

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

Delta vs r47 merged (96.3685 / 96.0610, same
refs): **+0.0384 mean, +0.0288 per-image**.
The whole move is onboarding 95.9050 →
96.5950 (+0.6900; light 96.42 → 96.96, dark
95.39 → 96.23), the theme lane's palette fit,
exactly as dispatched. Every other surface is
frame-identical to r47 — dock split/word-diff,
find closing-restore, proj filter, tt fence,
pals onboarding, set select popovers, fed
update-all, comp queued-edit, tss move/Undo
are behaviour slices with seeded paint
untouched, gated by the 654 + 12 tests above,
not by parity movement. Eye-checked
onboarding light+dark: clean, v1-like, no
breakage. No frames missing, nothing projected
or rounded up. Pin-labelled `7d6028d`, latest
koko main at measure. Residual is still text
AA/glyph weight; literal 100 unreachable. Not
release-ready: unsigned, no device test.

## Windows zips

Refresh owed: the merged-head windows job
(CI 52067998968 on `9e0bc2e`) was still in
progress at report (bundled-kokod build step),
so no windows claim for the merged head yet.
The zips on disk are the deliver lane's green
`f28121a` build (bundled kokod `7d6028d`,
unsigned) — not the r48 merged build, and not
quoted as such. Hashes re-verified on disk
this lane:

- `~/workspace/koko-rune-windows-single.zip`
  60,418,354 B, sha256
  `87eba4ee012d45062a6bcc5074abe815f7acb79c6dc93c0c8e6b15e31001c764`
  (one entry `koko-rune.exe`)
- `~/workspace/koko-rune-windows-installer.zip`
  65,127,742 B, sha256
  `437d3b096f3cf51819ab06c1088cc31750811aa6eac0e083215097c15bf91970`
  (one entry `koko-rune-setup.exe`)

Refresh from the `9e0bc2e` windows artifact
(`koko-windows`, bundled kokod `7d6028d`) once
that job is green. Unsigned (SmartScreen may
warn), no Grope Windows device test — not
release-ready.

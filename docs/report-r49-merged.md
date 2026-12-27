# Report: r49 merged vs koko `7d6028d` — 2026-12-27

All 12 settled r49 lanes merged into main off
`53e4a79` (origin/main re-checked before each
push, unmoved; every lane head matched dispatch
exactly; koko main re-verified still `7d6028d`,
latest, at merge start and at measure):
deliver `358a668`, dock `619cb2c`, find
`545e498`, proj `1367d37`, tt `e959e26`, pals
`edf47d8`, set `ec5ceb2`, fed `adc2d9b`, comp
`f98d9dc`, theme `c76bf69`, tss `c71b607`,
audit `efe6815`. Merged head `0d2edec`, one
honest fix on top (`f4c680e`, below), pushed to
main; this report lands on top. Pin, refs and
bundled kokod are all `7d6028d` (v0.5.1) — no
stale-pin label owed, no chase scope this round.

Conflicts: `docs/port-map.md` tail only, on
dock/find/proj/tt/pals/theme/audit — unioned,
all 8 Round49 rows kept, no markers, no
duplicates. Set/fed/comp/tss lanes carry no
port-map row (their `docs/{set,fed,comp,tss}-r49.md`
are the record). Code auto-merged clean
throughout (25 files, +4025/−416 vs `53e4a79`
including the fix).

Gate: local `cargo fmt --check` clean. Merged
CI 52074418349 on `0d2edec` (linux queued
~25min behind lane runs): linux success (fmt +
clippy `-D warnings` + test + gates + snaps
121 scenes). Its snaps measured a parity
regression (below), fixed in `f4c680e`; CI
52077690313 on `f4c680e`: linux success (fmt +
clippy `-D warnings` + test 668 + 12 passed +
no-JS/TS/Python gate + check-bundle + snaps
121 scenes). Windows jobs on both heads still
in progress at report.

## Regression found and fixed

First merged measure: 96.3505 / 96.0190,
−0.0564 / −0.0708 vs r48, near-uniform ~0.11
drop on every surface painting the composer
strip. Cause: theme lane's zero-size footer
placeholders (add/permission/send) still eat
strip gap in attached/flat, shifting strip
icons +14px and the modes tab −14px vs refs
(pixel-diff band y757–793, dark-ink x-range
955→941). `f4c680e` only adds footer controls
when they paint (legacy); attached paint is
back to the r48 position exactly. Eye-checked
`composer-legacy` (one card, footer controls
inside) and `pals-drag` (ghost card over grid)
from the fixed snaps: clean, v1-like.

## Exact re-measure vs 7d6028d refs

Seeded snaps from CI 52077690313 linux `snaps`
artifact at `f4c680e`. Δ8/255 whole-frame
1280x820, 48 frames vs `reference-7d6028d/`,
per-frame 2dp (half-even), 18 surfaces. Method
first reproduced exactly: r48 merged
96.4069 / 96.0898 over the `9e0bc2e` snaps
(CI 52067998968), every surface matching the
r48 report.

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

Delta vs r48 merged (96.4069 / 96.0898, same
refs): **+0.0000 mean, +0.0000 per-image** —
all 48 parity frames byte-identical to r48
(110/115 old scenes identical; 5 pals scenes
moved with drag reorder, 6 new scenes:
composer-flat/legacy + pals-drag, light/dark).
This round is behaviour: find thread-switch
close, projects tag chips + Tags editor,
transcript interaction-mode marker, Pals card
drag reorder, muse model-name fallback +
onboarding rank, network/outbox push
following, Alt+Arrow queued move, composer
flat/legacy/translucent paint, structured
data.problem task copy, dock AA-floor audit
(no paint), behaviors audit. Gated by the
668 + 12 tests above, not parity movement.
No frames missing, nothing projected or
rounded up. Pin-labelled `7d6028d`, latest
koko main at measure. Residual is still text
AA/glyph weight; literal 100 unreachable. Not
release-ready: unsigned, no device test.

## Windows zips

Refresh owed: merged-head windows jobs
(CI 52074418349 on `0d2edec`, CI 52077690313
on `f4c680e`) were still in progress at report,
so no windows claim for the merged head yet.
The zips on disk are the deliver lane's green
`9e0bc2e` r48-merged builds (bundled kokod
`7d6028d`, unsigned) — not the r49 merged
build, and not quoted as such. Hashes
re-verified on disk this lane:

- `~/workspace/koko-rune-windows-single.zip`
  60,506,438 B, sha256
  `fa1df0ea321e5ce4fa1b1391cc6fa227d4207baa312110e609046c24a240f983`
  (one entry `koko-rune.exe`)
- `~/workspace/koko-rune-windows-installer.zip`
  65,155,415 B, sha256
  `5e6d426a63609c47a72afe3d13b803b9670b3c5c75e4579b995593ad7cc6c302`
  (one entry `koko-rune-setup.exe`)

Refresh from the `f4c680e` windows artifact
(`koko-windows`, bundled kokod `7d6028d`) once
that job is green. Unsigned (SmartScreen may
warn), no Grope Windows device test — not
release-ready.

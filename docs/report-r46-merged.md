# Report: r46 merged vs koko `7d6028d` — 2026-12-27

All 12 settled r46 lanes merged into main off
`09a1116` (origin/main re-checked before each
push, unmoved; every lane head matched dispatch
exactly; koko main re-verified still `7d6028d`,
latest, at merge and at measure): deliver
`10605ee`, dock `ed9e510`, term `3ceba01`, find
`d12d4ec`, comp `b2c16da`, set `ef0182e`, pals
`d5830a6`, fed `555a873`, tasks `3d2f75e`, misc
`d5c11f2`, pal `2255b67`, refs `943a053`.
Merged head `063e1ef`, clippy fix `0f28fc3` on
top, both pushed to main; this report lands on
top. Pin, refs and bundled kokod are all
`7d6028d` (v0.5.1) — no stale-pin label owed,
no chase scope this round.

Conflicts: `docs/port-map.md` tail only, on 10
of 12 merges (deliver fast-forwarded, set
auto-merged); resolved union, all 12 Round46
rows kept, no markers. Code auto-merged clean
throughout (main/rest/settings/daemon/features
touched by several lanes).

Destructive-path review (set factory reset):
erase target is the hardcoded own `app_root()`
(KokoRune root), never user input, never v1
`~/.koko`; `safe_to_erase` refuses relative
paths, filesystem root, and any folder
containing home or the exe; the reset marker is
create-new in temp, name-checked, one-use
(deleted on take), 2-minute TTL; section hidden
under `KOKO_URL`; two-step No/Yes then type
`reset` before Erase enables. Sound as merged.

Gate: local `cargo fmt --check` clean; local
clippy/test not run pre-push (CI is the gate,
which also covers comp/misc/tasks unfinished
local tests). First CI 52035591695 on
`063e1ef`: linux clippy `-D warnings` failed,
12 bin + 3 test errors — comp `drafts.rs`
`cast_sign_loss` x6, misc `export_thread.rs`
cast lints x5, tasks `space_key_on`
`fn_params_excessive_bools`, redundant test
clones (daemon/settings) + `field_reassign`
(settings test). Fixed honestly in `0f28fc3`:
`cast_unsigned()` (bit-identical hash), integer
tenths in `format_bytes` (half-up like v1
`toFixed(1)`/`Math.round`, u128 scaling),
`#[expect]` with reason on the platform seam,
test clones dropped / struct-init. Local
clippy `--workspace --all-targets -D warnings`
clean after the fix. CI 52036366103 on
`0f28fc3`: linux success (fmt + clippy
`-D warnings` + test + no-JS/TS/Python gate +
check-bundle + snaps 109 scenes).

## Exact re-measure vs 7d6028d refs

Seeded snaps from CI 52036366103 linux `snaps`
artifact at `0f28fc3`. Δ8/255 whole-frame
1280x820, 48 frames vs `reference-7d6028d/`,
per-frame 2dp, 18 surfaces. Method first
reproduced exactly: r45 merged 96.3308 /
96.0244 over the `45cafa5` snaps (CI
52024287422) vs `reference-7d6028d/`, every
surface matching the r45 report.

- **18-surface mean 96.3334% — 3.6666 behind**
- **per-image mean 96.0267% — 3.9733 behind**
- worst surface dock 95.1064, terminal 95.3400
  (95.49/95.19), find 95.5050 (95.66/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general
  95.8300 (95.96/95.70), onboarding 96.0100
  (96.50/95.52), settings-appearance 96.1400
  (96.21/96.07), picker 96.2250 (96.34/96.11),
  palette 96.3250 (96.47/96.18), requests
  96.5500 (96.67/96.43), machines 96.6100
  (96.73/96.49), schedules 96.6650
  (96.83/96.50), settings-agents 96.8150
  (97.01/96.62), tasks 96.9650 (97.07/96.86),
  settings-accounts 96.9800 (97.07/96.89),
  sidebar 97.6900 (97.78/97.60), composer
  97.9500 (98.02/97.88).
- dock tabs light/dark: changes 95.30/94.92,
  history 95.10/94.62, files 95.90/95.55,
  editor 95.05/94.31 (worst frame
  dock-editor-dark), pulls 95.25/94.90,
  previews 95.57/95.17, notes 95.13/94.72.

Delta vs r45 merged (96.3308 / 96.0244, same
refs): **+0.0026 mean, +0.0023 per-image** —
eleven frames +0.01 each (composer-dark,
picker-light, dock-history-dark,
dock-files-dark, requests both, find-light,
palette-light, terminal both, sidebar-light),
every other frame score-identical at 2dp. Most
r46 lanes were behaviour (factory reset, export
thread, draft hash, space keys, federation,
tasks/spaces/schedules) with no seeded-frame
change. Eye-checked dock-editor-dark against
the ref: geometry and content on ref, residual
is text AA/glyph weight. No frames missing,
nothing projected or rounded up. Pin-labelled
`7d6028d`, latest koko main at measure. Not
release-ready: unsigned, no device test.

## Windows zips

Refresh owed: the merged-head windows job
(CI 52036366103 on `0f28fc3`) was still in
progress at 01:17Z, inside the lane bound, so
the zips on disk are still the deliver lane's
green `45cafa5` build (bundled kokod
`7d6028d`, unsigned) — not the r46 merged
build, and not quoted as such. Hashes
re-verified on disk this lane:

- `~/workspace/koko-rune-windows-single.zip`
  60,018,176 B, sha256
  `456399403fe67ee82aef9751549fe58bf8c846c20ee7fd13717bc3b26222f5e6`
  (one entry `koko-rune.exe`)
- `~/workspace/koko-rune-windows-installer.zip`
  64,868,109 B, sha256
  `c0ddda9b3310434493a368dae5890df6e452d9c7adea3b10d9f6817c8c78571f`
  (one entry `koko-rune-setup.exe`)

Refresh from the `0f28fc3` windows artifact
(`koko-windows`, bundled kokod `7d6028d`) once
that job is green. Unsigned (SmartScreen may
warn), no Grope Windows device test — not
release-ready.

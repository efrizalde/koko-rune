# Report: r45 merged vs koko `7d6028d` — 2026-12-27

All 12 settled r45 lanes merged into main off
`cf8b560` (origin/main re-checked before each
push, unmoved; koko main re-verified still
`7d6028d`, latest, at merge and at measure):
pin `c40ce56`, refs `a5f45f8`, docked
`93f5db2`, docktabs `29bd016`, term `d1d3b80`,
comp `8c16a96`, set `482c8fd`, pals `a99dc2b`,
dockbeh `98d1d39`, fed `d543e45`, misc
`d32e5ad`, deliver `89fa6ed`. Merged head
`45cafa5`, pushed to main; this report lands
on top. Pin, refs and bundled kokod are all
`7d6028d` (v0.5.1) — no stale-pin label owed
this round.

Conflicts, resolved keeping both lanes:

- pin vs refs: both retargeted the five refs
  workflows + `tools/refs/` harness to
  `7d6028d`. Kept 7d6028d everywhere
  (cache key, artifact names, `reference-7d6028d/`
  dirs, `.gitignore` whitelist, bundled kokod
  `KOKOD_PIN` + ci.yml checkout ref from pin);
  workflow trigger branch set to `main`
  (main-appropriate, not a dead lane branch),
  so the merge push itself re-ran the capture
  workflows. `docs/refs-7d6028d.md` unioned:
  refs lane's filed-frames + first measure,
  pin lane's delta-audit / bundled-pin /
  protocol notes.
- pin vs set muse: auto-merged clean. One
  `muse_section`, one `MARK_MUSE`, pin's muse
  kind lists + set's Muse Code API-key
  section, no duplicates.
- docked vs docktabs (and dockbeh) `src/dock.rs`:
  auto-merged clean, all three lanes' steps kept.
- port-map: comp/set/dockbeh rows conflicted
  at the tail; all Round45 rows kept.

Gate: local `cargo fmt --check` clean,
ohmyrust audit 0 errors (96 warnings,
normalized 96/100); local clippy/test not run
(machine memory-starved) — CI is the gate,
stated plainly, which also gates comp's and
misc's unfinished local tests. First CI
52023803749 on `e26fc76`: linux clippy
`-D warnings` failed on one
`explicit_counter_loop` in comp's
`sync_stored_drafts`; fixed honestly with
`enumerate()` (same index semantics) in
`45cafa5`. CI 52024287422 on `45cafa5`: linux
success (fmt + clippy `-D warnings` + test +
snaps 107 scenes).

## Exact re-measure vs 7d6028d refs

Seeded snaps from CI 52024287422 linux `snaps`
artifact at `45cafa5`. Δ8/255 whole-frame
1280x820, 48 frames vs `reference-7d6028d/`,
per-frame 2dp, 18 surfaces. Method first
reproduced exactly: refs-lane measure
96.3295 / 96.0175 over the `b744974` snaps
(CI 52008997251) vs `reference-7d6028d/`, and
r44 merged 96.3242 / 96.0135 vs
`reference-9f61367/`.

- **18-surface mean 96.3308% — 3.6692 behind**
- **per-image mean 96.0244% — 3.9756 behind**
- worst surface dock 95.1050, terminal 95.3300
  (95.48/95.18), find 95.5000 (95.65/95.35),
  projects 95.6200 (95.76/95.48), transcript
  95.6750 (95.81/95.54), settings-general
  95.8300 (95.96/95.70), onboarding 96.0100
  (96.50/95.52), settings-appearance 96.1400
  (96.21/96.07), picker 96.2200 (96.33/96.11),
  palette 96.3200 (96.46/96.18), requests
  96.5400 (96.66/96.42), machines 96.6100
  (96.73/96.49), schedules 96.6650
  (96.83/96.50), settings-agents 96.8150
  (97.01/96.62), tasks 96.9650 (97.07/96.86),
  settings-accounts 96.9800 (97.07/96.89),
  sidebar 97.6850 (97.77/97.60), composer
  97.9450 (98.02/97.87).
- dock tabs light/dark: changes 95.30/94.92,
  history 95.10/94.61, files 95.90/95.54,
  editor 95.05/94.31 (worst frame
  dock-editor-dark), pulls 95.25/94.90,
  previews 95.57/95.17, notes 95.13/94.72.

Delta vs the refs lane's `b744974` measure vs
the same 7d6028d refs (96.3295 / 96.0175):
**+0.0013 mean, +0.0069 per-image**, all of it
dock (+0.0236 surface: changes +0.06/+0.07,
notes +0.09/+0.09, history +0.01/+0.01 from
the docked/docktabs steps); every other frame
score-identical at 2dp. Eye-checked
dock-editor-dark against the ref: geometry
and content on ref, residual is text
AA/glyph weight. No frames missing, nothing
projected or rounded up. Most r45 lanes were
behaviour (draft persistence, Muse settings,
group attachments, editor find/replace,
machine remove, tasks search, terminal box
glyphs) with no seeded-frame change.
Pin-labelled `7d6028d`, latest koko main at
measure. Not release-ready: unsigned, no
device test.

## Windows zips

Refresh owed: the merged-head windows job
(CI 52024287422 on `45cafa5`) was still in
`Build bundled kokod from pinned v1 rev` at
23:42Z, so the zips on disk are still the
deliver lane's green `b744974` build (bundled
kokod `9f61367`, unsigned) — not the r45
merged build, and not quoted as such:

- `~/workspace/koko-rune-windows-single.zip`
  59,204,854 B, sha256 `2d5f5196…`
- `~/workspace/koko-rune-windows-installer.zip`
  64,151,482 B, sha256 `70e70067…`

Refresh from the `45cafa5` windows artifact
(`koko-windows`, bundled kokod `7d6028d`)
once that job is green. Unsigned
(SmartScreen may warn), no Grope Windows
device test — not release-ready.

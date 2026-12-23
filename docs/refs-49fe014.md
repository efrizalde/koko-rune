# v1 reference captures at `49fe014` (v0.4.3)

Pin chase `141fec4` ->
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (koko main
2026-12-23T17:09:43Z, merge PR #1673, release 0.4.3;
verified still main 2026-12-24). Delta audit
`docs/v1-49fe014-delta.md`: 21 commits, 64 files, wire
change additive only (`result_unknown`,
`older_runs_exist`, both defaulted), seed shapes unchanged,
seed version strings 0.4.3. Desktop chrome that may move
seeded frames: changes multi-select (at rest in seed),
result-unknown transcript rows (none seeded), terminal
exit marks, schedules hidden-runs note (editor only), find
visible-count (interaction only). Same seeded
scenes/profiles as the 141fec4 captures; scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set. Old
`reference-141fec4/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; judging bars
re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. Vs 141fec4 the
FORK commit is unchanged (`a84c94ae`, verified at both
revs), so the guard alone would reuse the addon; cache key
`refs-addon-49fe014-v1` forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-49fe014` push (tools/refs/** +
xtask/** paths).

## Capture + re-measure 2026-12-24

All five refs workflows success on `feat/refs-49fe014`
(sidebar 51401016826, r2 51401017141, dock 51401017076,
r4 51401016892, r5 51401017010). Logs: sidebar/r4/r5
cache-miss on `refs-addon-49fe014-v1` + `building fork
addon for FORK commit a84c94ae…`; r2/dock restored that
same key with `fork addon stamp matches FORK commit
a84c94ae…`; every log `v1 at 49fe0143` — no stale
renderer. 48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-49fe014/`,
all `v1_rev` = full 49fe014 sha, 1280×820. Eye-checked
samples (sidebar light, dock changes light): seeded
content, dock tooltip artifact as before, no
WhatsNew/update dialog, no error toast, `Filter files`
row present, no multi-select bar at rest. 47/48 frames
byte-identical to `reference-141fec4/`; tasks-light
differs at Δ8 100.00 (clock-text only). So none of the
49fe014 desktop delta (multi-select, result-unknown,
terminal exit marks, hidden-runs note, find visible-count)
paints in the seeded frames — those owed items stay
unmeasured, ported by the sibling delta lanes.

Re-measure vs CI 51401016858 snaps (branch head 1a74ba0
= main 9cc2564 + pin bump; linux job success, windows
still running at measure time), Δ8, 48 frames, **vs
49fe014**: **18-surface mean 94.66** (94.6592 unrounded,
dock tabs one surface, 5.34 behind), per-image 93.95
(93.9508, 6.05 behind). Composer 96.94, sidebar 96.91,
onboarding 96.45, tasks 96.21, schedules 95.66,
settings-agents 95.19, settings-accounts 94.79, palette
94.74, settings-appearance 94.58, picker 94.56, requests
94.47, machines 94.24, transcript 94.19, find 93.45,
settings-general 93.42, terminal 93.27, projects 92.97,
dock 91.83 (files 93.59, previews 92.91, notes 92.68,
changes 92.21, pulls 92.12, editor 90.56, history 88.72
worst tab; history worst frame 88.18). Identical numbers
vs the 141fec4 refs on the same snaps, as the byte-diff
above predicts. Bundled kokod pin 49fe014 (0.4.3),
unsigned, no device test. Numbers are exact vs 49fe014,
which was verified still koko main at audit time; if
main moves, they stop being vs latest main and the next
chase is owed.

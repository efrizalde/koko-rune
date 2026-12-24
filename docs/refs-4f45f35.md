# v1 reference captures at `4f45f35` (v0.4.3)

Pin chase `49fe014` -> `d80a6a2` ->
`4f45f35b6b44cab0ce3e64782cbf95632a47c874` (koko main
moved again mid-lane, merge PR #1696; verified main
2026-12-24 at re-check). Delta audits
`docs/v1-d80a6a2-delta.md` (72 commits, 229 files) +
`docs/v1-4f45f35-delta.md` (5 commits, 9 files): wire
additive only, seed shapes unchanged, seed version
strings stay 0.4.3. Desktop chrome that may move seeded
frames is the d80a6a2 set (loading-mark sweep, file-editor
find/replace chrome, image Mark up button, composer queued
rows, usage token counts, glyph swaps); the 4f45f35
environment-menu change is interaction-only. Same seeded
scenes/profiles as the 49fe014 captures; scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set. Old
`reference-49fe014/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; judging bars
re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. FORK commit is
unchanged `a84c94ae` across 49fe014/d80a6a2/4f45f35, so
the guard alone would reuse the addon; cache key
`refs-addon-4f45f35-v1` forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-d80a6a2` push (tools/refs/** +
xtask/** paths; branch name predates the second move).

## Capture + re-measure 2026-12-24

All five refs workflows success on `feat/refs-d80a6a2`
at 272928f (sidebar 51526832738, r2 51526832687, dock
51526832591, r4 51526832655, r5 51526832661). Every log:
cache-miss on `refs-addon-4f45f35-v1`, `building fork
addon for FORK commit a84c94ae…`, `v1 at 4f45f35b` — no
stale renderer. 48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/
reference-4f45f35/`, all `v1_rev` = full 4f45f35 sha,
1280x820. Eye-checked samples (dock editor light,
transcript light): seeded content, dock tooltip artifact
as before, no WhatsNew/update dialog, no error toast, no
find/replace bar or Mark up button painting at rest in
the seeded editor frame. Vs `reference-49fe014/`: only
6/48 frames byte-identical, but every frame Δ8 99.99 or
100.00 against its predecessor — the d80a6a2 desktop
delta (loading marks, editor replace, image markup,
queued labels, glyphs) moves seeded pixels only at
clock/mark scale, so those owed items stay essentially
unmeasured by the seeded frames.

Re-measure vs the round-13 snaps in `parity/*.png`
(9a5be28, pre-delta-ports), Δ8, 48 frames, **vs
4f45f35**: **18-surface mean 95.9803** (95.98, 4.0197
behind), per-image 95.5127 (95.51, 4.4873 behind).
Composer 97.45, sidebar 97.445, settings-agents 96.995,
tasks 96.955, settings-accounts 96.86, schedules 96.755,
onboarding 96.535, machines 96.42, requests 96.20,
settings-appearance 96.015, palette 95.68,
settings-general 95.46, picker 95.345, transcript
95.145, projects 94.835, find 94.75, terminal 94.69,
dock 94.11 (files 94.945, notes 94.70, previews 94.285,
pulls 94.15, changes 94.025, history 93.64, editor
93.025 worst tab; editor-dark 92.85 worst frame).
Essentially the round-13 numbers (95.9833 vs 49fe014 on
the same snaps), as the 99.99 frame diffs predict.
Bundled kokod pin 4f45f35 (0.4.3), unsigned, no device
test.

Koko main moved again during capture: at filing time
latest is `5c889523ed4f3dfa008d4b44fd1492c7cb88a2c1`
(8 commits past 4f45f35: mobile find sent-message list
+ release bump 0.4.4). These numbers are exact vs
4f45f35, **not vs latest main**; the 5c88952 chase
(seed/version strings 0.4.4, refs, bundled kokod) is
owed next before any vs-latest number is quoted.

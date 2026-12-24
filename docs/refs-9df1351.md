# v1 reference captures at `9df1351` (v0.4.4)

Pin chase `8b581ff` ->
`9df1351fea01e33a70270113f2563670dce375ab` (koko main,
merge PR #1725 mobile find queued sends,
2026-12-24T12:24:34Z; verified main at lane start
2026-12-24 19:27 WIB, moved mid-round from 8b581ff).
Delta audit `docs/v1-9df1351-delta.md` (17 commits,
23 files): steered-turn completion, edit line counts
across providers, shield under local dialogs, daemon
macOS git stub, mobile find queued sends. No
seed/version change; version stays 0.4.4. Same seeded
scenes/profiles as the 8b581ff captures. Old
`reference-8b581ff/` dirs stay until the new gate is
accepted. Every Δ8 number resets against the new refs;
the previous mean (95.7109 vs 8b581ff refs, round17b)
is stale-pin once these land and must not be labelled
vs 9df1351 until re-measured below.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-9df1351` push (tools/refs/** +
xtask/** paths). Cache key `refs-addon-9df1351-v1`
forces a fresh fork-addon build.

## Capture + re-measure 2026-12-24

All five refs workflows success first attempt on
`feat/refs-9df1351` at 5eaec3e (sidebar 51585173791,
r2 51585173881, dock 51585173846, r4 51585173761,
r5 51585173801). 48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/
reference-9df1351/`, all `v1_rev` = full 9df1351 sha,
1280x820. Eye-checked transcript rich-bottom light:
edit counts (+205 -36 etc.) present, clean, no toast.
Vs `reference-8b581ff/`: 28/48 byte-identical; the 20
differing are clock/mark-scale noise (old-vs-new Δ8
100.00 at 2dp except dock editor-dark 99.67). No seeded
surface changed by this delta.

Re-measure vs snaps from this branch's CI 51585173737
linux success (69 scenes), Δ8, 48 frames, **vs
9df1351**: **18-surface mean 95.7057** (4.2943 behind),
per-image 95.4629 (4.5371 behind). Same snaps vs
8b581ff refs: 95.7051 / 95.4598 — so the round17b
95.7109 vs 8b581ff is stale-pin labelling only; the
pin move itself costs ~0. Worst surface
settings-appearance 86.876 (theme studio, parallel
lane), dock 94.7346, terminal 94.9392; best composer
97.7815, sidebar 97.6648. Bundled kokod pin 9df1351
(0.4.4), unsigned, no device test, not release-ready.

Note: koko main moved again to 93f0ef2 (PR #1724 read
image preview) during capture; chased in the next
commit on this branch.

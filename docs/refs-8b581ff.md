# v1 reference captures at `8b581ff` (v0.4.4)

Pin chase `5c88952` ->
`8b581ff47460bc4f7a1307dbdbca21e2eaa9c5f4` (koko main,
merge PR #1715 theme studio, 2026-12-24T09:12:48Z;
verified main at lane start 2026-12-24 16:52 WIB).
Delta audit `docs/v1-8b581ff-delta.md` (4 commits,
44 files, all `apps/gpuix/src/`): color themes, custom
themes, window backdrops. No daemon/wire/seed/version
change; version stays 0.4.4. Same seeded scenes/profiles
as the 5c88952 captures; scene/seed definitions stay in
the `docs/refs-*-b482d8f.md` set. Old
`reference-5c88952/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; the previous mean
(95.9803 18-surface vs 5c88952 refs) must not be
labelled vs 8b581ff until re-measured below. Theme-studio
surfaces are unported in this lane (parallel port lane),
so a parity drop there is expected and real.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-8b581ff` push (tools/refs/** +
xtask/** paths). Cache key `refs-addon-8b581ff-v1`
forces a fresh fork-addon build.

## Capture + re-measure 2026-12-24

All five refs workflows success on `feat/refs-8b581ff`
at 6561455 (sidebar 51560062663, r2 51560062662
attempt 2 — attempt 1 flaked on the network-intro
dismiss click in composer capture, dock 51560062741
attempt 2 — attempt 1 hung past 40min vs ~15min prior
and was cancelled, r4 51560062588, r5 51560062641).
48 PNGs + 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/
reference-8b581ff/`, all `v1_rev` = full 8b581ff sha,
1280x820. Eye-checked settings-appearance light: new
All/Theme/Background/Interface/Workspace tabs, Color
theme section (All (18), Koko Bone selected), clean, no
error toast. Vs `reference-5c88952/`: 37/48 frames
byte-identical; the 11 differing are the 2
settings-appearance frames (theme studio, real change)
plus 9 clock/mark-scale frames (dock editor-dark,
files/history/previews/pulls-light, tasks-dark,
projects-dark, machines-light, find-light).

Re-measure vs the tracked snaps in `parity/*.png`
(unchanged by this lane), Δ8, 48 frames, **vs 8b581ff**:
**18-surface mean 94.9216** (94.92, 5.0784 behind),
per-image 94.7160 (94.72, 5.2840 behind). Down from
95.9803 vs 5c88952 refs — the drop is almost entirely
settings-appearance 96.015 -> 76.970 (light 81.87,
dark 72.07, worst frames; theme-studio appearance page
unported, parallel port lane). Every other surface is
unchanged at 2dp except dock 94.110 -> 94.099 (editor
tab 93.025 -> 92.950). Composer 97.45, sidebar 97.445,
settings-agents 96.995, tasks 96.955,
settings-accounts 96.86, schedules 96.755, onboarding
96.535, machines 96.42, requests 96.20, palette 95.68,
settings-general 95.46, picker 95.345, transcript
95.145, projects 94.835, find 94.75, terminal 94.69,
dock 94.099 (files 94.945, notes 94.70, previews
94.285, pulls 94.15, changes 94.025, history 93.64,
editor 92.95 worst tab), settings-appearance 76.97
worst surface. Bundled kokod pin 8b581ff (0.4.4),
unsigned, no device test, not release-ready.

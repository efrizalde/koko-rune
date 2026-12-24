# v1 reference captures at `04b022b` (v0.4.5)

Pin chase `8b581ff` -> `93f0ef2` -> `b135e4b` ->
`04b022b1c907021d032c49e50e300ce0875c1948` (koko main,
merge PR #1727 release bump 0.4.5, 2026-12-24T13:04:44Z).
Main moved twice during this lane; each time the chase
moved before filing rather than presenting a stale pin
as latest. 93f0ef2 captures completed green and stay
unfiled in their CI artifacts (`docs/refs-93f0ef2.md`);
b135e4b captures were cancelled queued/in-progress
(`docs/refs-b135e4b.md`). Delta audits:
`docs/v1-93f0ef2-delta.md` (21 commits, 6 PRs, desktop
delta ported on this branch), `docs/v1-b135e4b-delta.md`
(6 commits, onboarding redesign + client first-response
probe; onboarding port is a parallel lane, its parity
drop expected and real), and the 04b022b release bump
(2 commits, 6 files: version 0.4.4 -> 0.4.5 in
Cargo.toml/lock, mobile manifests, CHANGELOG +
releaseHistory entry for the 8 updates above; no
behaviour change). Seed version strings move with it:
xtask fakedaemon `daemon.info`/`network.status`
version 0.4.5. Same seeded scenes/profiles otherwise.
Old `reference-8b581ff/` dirs stay until the new gate
is accepted, then delete in a separate commit. Every
Δ8 number resets against the new refs; the previous
mean (95.7056 18-surface vs 8b581ff refs, main
d7c3d4e) must not be labelled vs 04b022b until
re-measured below.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-04b022b` push (tools/refs/** +
xtask/** paths). Cache key `refs-addon-04b022b-v1`
forces a fresh fork-addon build.

## Capture + re-measure

All five refs workflows success on `feat/refs-04b022b`
at 6ecb2f3 (sidebar 51591494666, r2 51591494653, dock
51591494686, r4 51591494643, r5 51591494756). 48 PNGs
+ 6 manifests filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/
reference-04b022b/`, all `v1_rev` = full 04b022b sha,
1280x820. Eye-checked onboarding light: Gargantua
ASCII hero, "Run coding agents in parallel.", Set up
Koko / Enter pill, clean, no error toast; rune still
paints the old hero ("Start another task while your
agent works.", Get started). Vs `reference-8b581ff/`:
36/48 frames byte-identical; the 12 differing are the
2 onboarding frames (redesign, real change) plus 10
clock/mark-scale frames (dock changes/editor/files/
history/notes/previews/pulls-dark, notes-light,
machines-light, tasks-dark).

Re-measure vs CI snaps from 51591494829 linux success
at 6ecb2f3 (69 scenes, `--scale 1`), Δ8 whole-frame
1280x820, 48 frames, **vs 04b022b**:
**18-surface mean 92.8177** (92.82, 7.1823 behind),
per-image 93.3167 (93.32, 6.6833 behind). Down from
95.7056 vs 8b581ff refs — the drop is onboarding
96.535 -> 44.0547 (light 0.94, dark 87.17, worst
frames; the new light void background #F1F0EA vs
rune's neutral #F3F3F4 differs by 10 in the blue
channel, past the Δ8 gate on nearly every pixel, on
top of the new hero art/copy). Onboarding redesign
is unported, parallel port lane
(`docs/v1-b135e4b-delta.md`). Excluding onboarding,
the other 17 surfaces mean 95.6861. Composer 97.7815,
sidebar 97.6648, settings-agents 97.2612, settings-
accounts 97.0316, tasks 96.9629, schedules 96.6590,
machines 96.6301, requests 96.3878, palette 96.1544,
settings-general 95.7820, picker 95.5779, transcript
95.4846, projects 95.3369, find 95.2422, terminal
95.0181, dock 94.8135, settings-appearance 86.8760,
onboarding 44.0547 worst surface. Bundled kokod pin
04b022b (0.4.5), unsigned, no device test, not
release-ready.

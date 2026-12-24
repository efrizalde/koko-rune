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

Pending CI capture; record appended when filed.

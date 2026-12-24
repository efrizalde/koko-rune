# v1 reference captures at `b135e4b` (v0.4.4)

Pin chase `8b581ff` -> `93f0ef2` -> `b135e4b`:
`b135e4b84e31b5a1f0030b8368b61ef71d646384` (koko main,
merge PR #1726, 2026-12-24T12:49:03Z). The lane
started at 93f0ef2 (verified main 2026-12-24 19:38
WIB), captured all five refs workflows green there
(dock 51587003328, r2 51587003375, r5 51587003274,
sidebar 51587003297, r4 51587003420; 48 frames,
32/48 byte-identical to the 8b581ff refs), then main
moved to b135e4b before filing, so the pin chased
again rather than filing a stale pin as latest. The
93f0ef2 frames stay in those CI artifacts, unfiled.
Delta audits: `docs/v1-93f0ef2-delta.md` (21 commits,
6 PRs, desktop delta ported on this branch) and
`docs/v1-b135e4b-delta.md` (6 commits, onboarding
redesign + client first-response probe; onboarding
port is a parallel lane, its parity drop expected
and real). No seed/version change; version stays
0.4.4. Same seeded scenes/profiles as the 8b581ff
captures. Old `reference-8b581ff/` dirs stay until
the new gate is accepted, then delete in a separate
commit. Every Δ8 number resets against the new
refs; the previous mean (95.7056 18-surface vs
8b581ff refs, main d7c3d4e) must not be labelled vs
b135e4b until re-measured below.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-b135e4b` push (tools/refs/** +
xtask/** paths). Cache key `refs-addon-b135e4b-v1`
forces a fresh fork-addon build.

## Capture + re-measure

Superseded before capture: koko main moved to
`04b022b` (0.4.5 release bump) while these workflows
were queued; runs 51589984508/84516/84529/84530/84556
+ CI 51589984507 cancelled and the chase moved
(`docs/refs-04b022b.md`). No mean is quoted vs
b135e4b.

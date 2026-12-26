# v1 reference captures at `7d6028d` (v0.5.1)

Pin chase `9f61367` ->
`7d6028db3a54f758dffb2b936c56197fc121367b` (koko main,
merge PR #2058, 12 commits past `9f61367`, re-verified
latest main at lane start 2026-12-27). The 12 commits:
perf (Blood PNG avatar decode, transcript pane/search,
file-search keys) + Muse provider restore for 0.5.1 +
release-notes accounting. Muse restore touches
settings accounts/agents, onboarding, provider marks and
model naming, so frames may move; perf commits should
not. Bundled kokod pin is a parallel lane's; this lane
retargets only the five refs workflows + `tools/refs/`
harness (trigger branch `feat/refs-r45`, cache key
`refs-addon-7d6028d-v1`, artifact names `*-refs-7d6028d`,
`reference-7d6028d/` dirs, `.gitignore` whitelist).
Seed version strings stay 0.5.1. Parity vs `9f61367`
refs (r44 merged 96.3242 / 96.0135) is stale-pin from
this lane on; nothing is a 7d6028d number until captures
below complete and are re-measured.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5) on harness paths.
File the PNGs + manifests from the reviewed artifacts
under `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-7d6028d/`,
hash-compare every frame against `reference-9f61367/`,
eye-check any that moved, re-measure Δ8 vs CI snaps,
and record run ids + mean here before any number is
quoted vs 7d6028d.

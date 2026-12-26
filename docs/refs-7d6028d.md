# v1 reference captures at `7d6028d` (v0.5.1)

Pin chase `9f61367` ->
`7d6028db3a54f758dffb2b936c56197fc121367b` (koko main,
merge PR #2058; 12 commits past `9f61367`, same 0.5.1
release, re-verified latest main at lane start
2026-12-27). Delta audit: `docs/v1-7d6028d-delta.md`.
Bundled kokod pin (`src/bundle.rs` `KOKOD_PIN`,
`.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`) and the five refs workflows +
`tools/refs/` harness retarget to 7d6028d on
`feat/pin-r45` (trigger branch `feat/pin-r45`, cache
key `refs-addon-7d6028d-v1`, artifact names
`*-refs-7d6028d`, `reference-7d6028d/` dirs,
`.gitignore` whitelist added up front). Seed versions
and `APP_VERSION` stay 0.5.1. Spot-checked at the new
rev: v1 `PROTOCOL_VERSION` still 1. Parity vs
`9f61367` refs (96.3242 mean / 96.0135 per-image) is
stale-pin from this lane on; nothing is a 7d6028d
number until captures below complete and are
re-measured. Expected scene drift is small (perf +
Muse provider surfaces; seeded scenes name no muse
provider), a prediction to verify, not a number.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5) on harness
paths, plus CI (windows job proves bundled kokod
builds at 7d6028d). File the PNGs + manifests from the
reviewed artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-7d6028d/`,
eye-check, re-measure Δ8 vs CI snaps, and record run
ids + mean here before any number is quoted vs
7d6028d.

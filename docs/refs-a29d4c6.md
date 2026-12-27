# v1 reference captures at `a29d4c6` (v0.5.2)

Pin chase `7d6028d` ->
`a29d4c69c679027fd5a746fcc98b6c1097970745` (koko main,
360 commits past `7d6028d`, v0.5.1 -> v0.5.2,
re-verified latest main at lane start 2026-12-28).
Bundled kokod pin (`src/bundle.rs` `KOKOD_PIN`,
`.github/workflows/ci.yml` checkout ref,
`docs/bundled-kokod.md`) and the five refs workflows +
`tools/refs/` harness retarget to a29d4c6 on
`feat/pin-a29d4c6` (trigger branches
`[main, feat/pin-a29d4c6]`, cache key
`refs-addon-a29d4c6-v1`, artifact names
`*-refs-a29d4c6`, `reference-a29d4c6/` dirs,
`.gitignore` whitelist added up front). Spot-checked at
the new rev: workspace version 0.5.2, package `koko`
bin `kokod` still `crates/koko/src/bin/kokod.rs`,
`PROTOCOL_VERSION` still 1. The 360-commit delta itself
(UI/behaviour/RPC changes, release-history, seed/APP
versions) is not ported by this pin lane; it is owed
as delta lanes judged against these captures. Parity vs
`7d6028d` refs (96.4069 mean / 96.0898 per-image, r53)
is stale-pin from this lane on; nothing is an a29d4c6
number until captures below complete and are
re-measured.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5) on harness
paths, plus CI (windows job proves bundled kokod
builds at a29d4c6). File the PNGs + manifests from the
reviewed artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-a29d4c6/`,
eye-check, re-measure Δ8 vs CI snaps, and record run
ids + mean here before any number is quoted vs
a29d4c6. Capture harness may need scene/seed fixes at
the new rev (360 commits of v1 drift); failures are
recorded here, not silently retried into a number.

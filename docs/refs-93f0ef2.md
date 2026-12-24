# v1 reference captures at `93f0ef2` (v0.4.4)

Pin chase `8b581ff` ->
`93f0ef2566fe1a6571210f5c6392030e36190c8e` (koko main,
merge PR #1724, 2026-12-24T12:27:52Z; verified main at
lane start 2026-12-24 19:38 WIB). Delta audit
`docs/v1-93f0ef2-delta.md` (21 commits, 27 files,
6 PRs: steered-turn late reports, edit line counts
across providers, shield under local dialogs, daemon
macOS git stub, mobile find queued sends, Read saved
image preview). No seed/version change; version stays
0.4.4. Same seeded scenes/profiles as the 8b581ff
captures; scene/seed definitions stay in the
`docs/refs-*-b482d8f.md` set. Old
`reference-8b581ff/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; the previous mean
(95.7056 18-surface vs 8b581ff refs, main d7c3d4e)
must not be labelled vs 93f0ef2 until re-measured
below. None of the delta touches a seeded scene's
static paint (counts/continuation/shield/preview are
live-interaction paths), so refs are expected
near-identical; any drop is measured, not assumed.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-93f0ef2` push (tools/refs/** +
xtask/** paths). Cache key `refs-addon-93f0ef2-v1`
forces a fresh fork-addon build.

## Capture + re-measure

Captured green (dock 51587003328, r2 51587003375, r5
51587003274, sidebar 51587003297, r4 51587003420;
48 frames, 32/48 byte-identical to 8b581ff refs,
eye-checked clean), then superseded before filing:
koko main moved to `b135e4b` during the lane and the
chase moved with it (`docs/refs-b135e4b.md`). These
frames stay in the CI artifacts, unfiled; no mean is
quoted vs 93f0ef2.

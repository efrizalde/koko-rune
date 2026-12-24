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

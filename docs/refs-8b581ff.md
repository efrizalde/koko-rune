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

## Capture + re-measure

Pending: five refs workflows on `feat/refs-8b581ff`.
Results filed in a follow-up commit on this branch.

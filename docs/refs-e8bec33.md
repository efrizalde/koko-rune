# Pin chase: koko `e8bec33` (v0.5.4) — 2026-12-29

Latest koko main re-verified 2026-12-29 ~10:25 WIB:
`e8bec3326776771603ea7e4aba6678d70b91fec3` (merge PR
#2311, bump 0.5.4), +2 commits past pin `fcd3d08`.

## Delta audit (fcd3d08..e8bec33)

Release bump only: `45e785e` chore(release): bump to
0.5.4 + merge `e8bec33`. Files: `CHANGELOG.md`,
`Cargo.lock`, `Cargo.toml`,
`apps/gpuix/src/platform/releaseHistory.json` (0.5.4
entry prepended, prior 49 entries byte-identical),
`apps/mobile/app.json`, `apps/mobile/package.json`.
No desktop paint, protocol, or daemon behavior change;
the fcd3d08 desktop delta (agent browser per chat, Pal
tagging, grapheme batch — docs/refs-fcd3d08.md) is what
r61 lanes port.

## What moved together

- `src/bundle.rs` `KOKOD_PIN` -> `e8bec33` (v0.5.4);
  `.github/workflows/ci.yml` bundled-kokod checkout ref.
- `src/whats_new.rs` `APP_VERSION` 0.5.3 -> 0.5.4;
  `assets/release-history.json` copied verbatim from v1
  e8bec33 (50 entries, 0.5.4 first).
- `docs/bundled-kokod.md`, all six
  `tools/refs/capture-v1-*.sh` `V1_REV`, six refs
  workflows (header, trigger branch main, cache key
  `refs-addon-e8bec33-v1`, artifact `*-refs-e8bec33`),
  `tools/refs/README.md`, capture output dirs
  `reference-e8bec33/`, `.gitignore` whitelist added
  (fcd3d08 line kept).

## Refs / parity honesty

Parity 96.1371% per-image (48 frames, 3.8629 behind)
is measured vs `reference-fcd3d08` only. The
fcd3d08..e8bec33 delta is version strings + release
history, so frames should differ at most where a
version paints; that is a claim to verify, not assume:
refs re-capture at e8bec33 is triggered by this push
(tools/refs/** + workflow paths on main) and frames
must be compared/landed and parity re-measured with
the pin named before any vs-e8bec33 percentage is
claimed. Not release-ready: unsigned, Grope device +
scroll retest pending.

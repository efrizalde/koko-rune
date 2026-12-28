# Pin chase: koko `74e7be7` — 2026-12-28

Latest koko main re-verified 2026-12-28 ~10:45Z:
`74e7be7a99174d0623fcc649bb1d56e2dfcc3be3`, +2 commits
past pin `a29d4c69c679027fd5a746fcc98b6c1097970745`
(compare API ahead_by=2):

- `0dc17b5` "[security] fix(gitleaks): record mobile
  terminal bundle fingerprint" — `.gitleaksignore`
  +2 lines, the only file changed.
- `74e7be7` merge of PR #2213.

No app, daemon, protocol, UI, or version change:
v0.5.2 stands, kokod/UI code byte-identical to
`a29d4c6`. Nothing to port.

## What moved together

- `src/bundle.rs` `KOKOD_PIN` + module doc -> `74e7be7`.
- `.github/workflows/ci.yml` bundled-kokod checkout
  `ref:` + comment -> `74e7be7` (v0.3.2 upgrade-smoke
  pin untouched). Next green windows CI builds the
  bundled kokod from `74e7be7`; the daemon code is
  identical to `a29d4c6`, only the reported pin moves.
- `docs/bundled-kokod.md`, all six
  `tools/refs/capture-v1-*.sh` `V1_REV`, six refs
  workflows (header, trigger branch
  `feat/pin-74e7be7`, cache key
  `refs-addon-74e7be7-v1`, artifact `*-refs-74e7be7`),
  `tools/refs/README.md`, v052 capture target
  `parity/v052/reference-74e7be7/`, `.gitignore`
  whitelist for `reference-74e7be7` PNGs.

## Refs / parity honesty

The 48 reference frames stay under
`parity/*/reference-a29d4c6/` with their capture
manifests: that is where they were recorded, and
renaming would falsify provenance. Because the
`a29d4c6..74e7be7` delta touches no app code, those
frames are exactly what `74e7be7` renders, so they
remain the judge for the new pin. Parity measured
against them (r58: 96.4961 surface mean / 96.2044
per-image, 3.5039 / 3.7956 behind; see
`docs/report-r58.md`) is therefore the number vs
`74e7be7` app code, with frames recorded at
`a29d4c6` — stated, not relabelled.

Owed: dispatch `refs-v052` on main to capture the
six v0.5.2 surfaces at `74e7be7` and grow the
denominator honestly; Grope device test. Not
release-ready: unsigned, no device test.

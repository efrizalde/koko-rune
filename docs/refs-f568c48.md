# v1 reference captures at `f568c48` (v0.4.5)

Pin chase `04b022b` ->
`f568c48a088ddc6cb621a058edb413df64563601` (koko main,
merge PR #1763). Delta audit:
`docs/v1-f568c48-delta.md` (113 commits, 45 PRs;
version stays 0.4.5, seed strings unchanged, same
seeded scenes/profiles). Bundled kokod pin already
moved to f568c48 on `feat/pin-f568c48`; this branch
retargets the five refs workflows + `tools/refs/`
harness (trigger branch `feat/refs-f568c48`, cache
key `refs-addon-f568c48-v1`, `reference-f568c48/`
dirs). Old `reference-04b022b/` dirs stay until the
new gate is accepted, then delete in a separate
commit. Every parity number stays labelled vs
04b022b refs until captures below complete and are
re-measured — nothing here is a f568c48 number yet.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5). File the
48 PNGs + manifests from the reviewed artifacts
under `parity/{sidebar,transcript,composer,dock,r4,r5}/reference-f568c48/`,
eye-check, re-measure Δ8 vs CI snaps, and record
run ids + mean here before any number is quoted
vs f568c48.

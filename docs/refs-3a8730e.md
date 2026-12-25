# v1 reference captures at `3a8730e` (v0.4.6)

Pin chase `f568c48` ->
`3a8730e9bbb70a4644c31d86534159748ba04df5` (koko main,
merge PR #1780). Delta audit:
`docs/v1-3a8730e-delta.md` (19 commits, PRs #1759 /
#1777 / #1779 + 0.4.6 release bump; seed version
strings moved to 0.4.6). Bundled kokod pin and the
five refs workflows + `tools/refs/` harness retarget
to 3a8730e on `feat/pin-3a8730e` (trigger branch
`feat/pin-3a8730e`, cache key `refs-addon-3a8730e-v1`,
`reference-3a8730e/` dirs). Old `reference-04b022b/`
dirs stay until the new gate is accepted, then delete
in a separate commit. Every parity number stays
labelled vs 04b022b refs until captures below complete
and are re-measured — nothing here is a 3a8730e
number yet.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5). File the PNGs +
manifests from the reviewed artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-3a8730e/`,
eye-check, re-measure Δ8 vs CI snaps, and record run
ids + mean here before any number is quoted vs
3a8730e.

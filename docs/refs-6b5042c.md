# v1 reference captures at `6b5042c` (v0.5.0)

Pin chase `3a8730e` ->
`6b5042ce0c87edec6bdc500f44cbbdac98d2bc85` (koko main,
merge PR #1871). Delta audit:
`docs/v1-6b5042c-delta.md` (305 commits, Pals #1859 +
~90 PRs + 0.5.0 release bump; seed version strings
moved to 0.5.0). Bundled kokod pin and the five refs
workflows + `tools/refs/` harness retarget to 6b5042c
on `feat/pin-6b5042c` (trigger branch
`feat/pin-6b5042c`, cache key `refs-addon-6b5042c-v1`,
`reference-6b5042c/` dirs). `xtask` manifest dirs
derive `reference-<short7>` from `V1_REV` (same fix as
unmerged `feat/refs-r34` 12b2931, applied here so
capture can complete before that lane merges; merge
lane reconciles). Parity vs `3a8730e` refs is
stale-pin from this lane on; nothing is a 6b5042c
number until captures below complete and are
re-measured.

## Capture + re-measure

Pending: push of this branch triggers all five refs
workflows (sidebar, r2, dock, r4, r5) on harness
paths. File the PNGs + manifests from the reviewed
artifacts under
`parity/{sidebar,transcript,composer,dock,r4,r5}/reference-6b5042c/`,
eye-check (Pals nav/sidebar changes expected),
re-measure Δ8 vs CI snaps, and record run ids + mean
here before any number is quoted vs 6b5042c.

First capture round, push 271dd38, 2026-12-26:
refs-sidebar 51849331616 success, refs-r2
51849331426 success, refs-r4 51849331394 success,
refs-r5 51849331395 failure (dark scene:
`transcript-tail never appeared` in capture-r5 —
harness scene drift at v0.5.0, artifact still
uploaded; fix owed in refs lane), refs-dock
51849331467 + CI 51849331455 in progress at record
time. Frames not yet filed/re-measured; parity vs
3a8730e refs remains stale-pin.

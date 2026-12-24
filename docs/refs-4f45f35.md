# v1 reference captures at `4f45f35` (v0.4.3)

Pin chase `49fe014` -> `d80a6a2` ->
`4f45f35b6b44cab0ce3e64782cbf95632a47c874` (koko main
moved again mid-lane, merge PR #1696; verified main
2026-12-24 at re-check). Delta audits
`docs/v1-d80a6a2-delta.md` (72 commits, 229 files) +
`docs/v1-4f45f35-delta.md` (5 commits, 9 files): wire
additive only, seed shapes unchanged, seed version
strings stay 0.4.3. Desktop chrome that may move seeded
frames is the d80a6a2 set (loading-mark sweep, file-editor
find/replace chrome, image Mark up button, composer queued
rows, usage token counts, glyph swaps); the 4f45f35
environment-menu change is interaction-only. Same seeded
scenes/profiles as the 49fe014 captures; scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set. Old
`reference-49fe014/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; judging bars
re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. FORK commit is
unchanged `a84c94ae` across 49fe014/d80a6a2/4f45f35, so
the guard alone would reuse the addon; cache key
`refs-addon-4f45f35-v1` forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-d80a6a2` push (tools/refs/** +
xtask/** paths; branch name predates the second move).

## Capture + re-measure

Pending at pin-bump commit time. The superseded d80a6a2
capture (sidebar/r2/dock/r5 success, r4 in flight) was
not filed. Until the five refs workflows succeed at
4f45f35, artifacts are filed under
`parity/{sidebar,transcript,composer,dock,r4,r5}/
reference-4f45f35/`, and parity is re-measured against
them, all numbers stay labelled vs `reference-49fe014/`
(round13 exact mean 95.98 vs 49fe014 refs) — never as vs
latest main.

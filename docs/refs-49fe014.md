# v1 reference captures at `49fe014` (v0.4.3)

Pin chase `141fec4` ->
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (koko main
2026-12-23T17:09:43Z, merge PR #1673, release 0.4.3;
verified still main 2026-12-24). Delta audit
`docs/v1-49fe014-delta.md`: 21 commits, 64 files, wire
change additive only (`result_unknown`,
`older_runs_exist`, both defaulted), seed shapes unchanged,
seed version strings 0.4.3. Desktop chrome that may move
seeded frames: changes multi-select (at rest in seed),
result-unknown transcript rows (none seeded), terminal
exit marks, schedules hidden-runs note (editor only), find
visible-count (interaction only). Same seeded
scenes/profiles as the 141fec4 captures; scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set. Old
`reference-141fec4/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; judging bars
re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. Vs 141fec4 the
FORK commit is unchanged (`a84c94ae`, verified at both
revs), so the guard alone would reuse the addon; cache key
`refs-addon-49fe014-v1` forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-49fe014` push (tools/refs/** +
xtask/** paths).

Parity honesty until re-capture lands: the last measured
numbers (18-surface mean 94.65, per-image 93.95,
`docs/refs-141fec4.md`) are exact **vs 141fec4 refs
only** — not vs 49fe014, not vs latest main. Do not
present them as current-pin parity. Capture + re-measure
record lands here when the refs workflows return.

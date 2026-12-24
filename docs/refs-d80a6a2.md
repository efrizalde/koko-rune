# v1 reference captures at `d80a6a2` (v0.4.3)

Pin chase `49fe014` ->
`d80a6a22e8060f4bd1df13ad270eecd82406d10b` (koko main
2026-12-24T05:52:14Z, merge PR #1705; verified still main
2026-12-24 at lane start). Delta audit
`docs/v1-d80a6a2-delta.md`: 72 commits, 229 files, wire
change additive only (`projects.members.dismiss`,
`PendingMember.dismissed`, `root_id` git-action params,
`cache_write_1h_*`, all defaulted), seed shapes unchanged,
seed version strings stay 0.4.3. Desktop chrome that may
move seeded frames: loading-mark sweep (running/loading
marks at rest), file-editor find/replace chrome, image
Mark up button, composer queued rows, usage token counts,
glyph swaps (commit history, create schedule). Same seeded
scenes/profiles as the 49fe014 captures; scene/seed
definitions stay in the `docs/refs-*-b482d8f.md` set. Old
`reference-49fe014/` dirs stay until the new gate is
accepted, then delete in a separate commit. Every Δ8
number resets against the new refs; judging bars
re-derived by eye.

Fork-addon stamp guard (all five capture scripts): rebuild
unless `native/build/.refs-fork-commit` matches the
`native/FORK` commit in the v1 checkout. Vs 49fe014 the
FORK commit is unchanged (`a84c94ae`, verified at both
revs), so the guard alone would reuse the addon; cache key
`refs-addon-d80a6a2-v1` forces a fresh addon build
regardless. Capture logs must show the addon built for,
or stamp-matched to, `a84c94ae` — anything else
invalidates the capture.

Bundled kokod pin moves in the same commit:
`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`
checkout ref, `docs/bundled-kokod.md`. Refs workflows
trigger on `feat/refs-d80a6a2` push (tools/refs/** +
xtask/** paths).

## Capture + re-measure

Pending at pin-bump commit time. Until the five refs
workflows succeed on `feat/refs-d80a6a2`, the artifacts are
filed under `parity/{sidebar,transcript,composer,dock,r4,
r5}/reference-d80a6a2/`, and parity is re-measured against
them, all numbers stay labelled vs `reference-49fe014/`
(round13 exact mean 95.98 vs 49fe014 refs) — never as vs
latest main.

Superseded mid-lane: koko main moved to `4f45f35`
before filing; see `docs/refs-4f45f35.md`. The d80a6a2
artifacts were not filed.
